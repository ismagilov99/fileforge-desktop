#![cfg_attr(target_os = "android", allow(dead_code))]

//! Tauri-слой FileForge. Разрушительные операции по произвольному пути не
//! зарегистрированы: destructive shred отсутствует намеренно.
#[cfg(not(target_os = "android"))]
use base64::Engine;
#[cfg(not(target_os = "android"))]
use ff_core::sanitize;
use ff_core::{broker, hash, journal, policy};
#[cfg(not(target_os = "android"))]
use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "android"))]
use std::sync::{Arc, Mutex, OnceLock};
#[cfg(not(target_os = "android"))]
use std::time::{Duration, Instant};

use tauri::Manager;
#[cfg(not(target_os = "android"))]
use tauri_plugin_dialog::DialogExt;

#[cfg(not(target_os = "android"))]
mod fs_commands;
#[cfg(target_os = "android")]
mod mobile_saf;
#[cfg(windows)]
mod win;

#[cfg(not(target_os = "android"))]
const CHUNK_MAX: usize = 1024 * 1024;
#[cfg(not(target_os = "android"))]
const CHUNK_B64_MAX: usize = 1_398_104;
#[cfg(not(target_os = "android"))]
const MAX_SAVE_SESSIONS: usize = 4;
#[cfg(not(target_os = "android"))]
const SAVE_SESSION_TTL: Duration = Duration::from_secs(300);

fn ff_read_session_id() -> String {
    format!("read-{}", broker::new_id())
}

#[cfg(not(target_os = "android"))]
fn monotonic_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START
        .get_or_init(Instant::now)
        .elapsed()
        .as_millis()
        .min(u64::MAX as u128) as u64
}

/// Каталог самотеста удаляется при любом выходе, включая ошибку.
struct SelfTestDir(PathBuf);

impl Drop for SelfTestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(not(target_os = "android"))]
struct SaveState {
    target: PathBuf,
    stage: PathBuf,
    file: Option<std::fs::File>,
    hasher: hash::StreamHash,
    written: u64,
    next_seq: u64,
    last_access_ms: u64,
}

#[cfg(not(target_os = "android"))]
#[derive(Clone, Default)]
struct SaveSessions(Arc<Mutex<HashMap<String, Arc<Mutex<SaveState>>>>>);

fn publish(b: &broker::Broker, stage: &Path, target: &Path) -> std::io::Result<()> {
    b.validate_publish(stage, target)?;
    #[cfg(windows)]
    {
        win::publish_noreplace(stage, target)?;
        b.sync_root()
    }
    #[cfg(not(windows))]
    {
        b.publish(stage, target)
    }
}

fn journal_for(app: &tauri::AppHandle) -> Result<journal::Journal, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    journal::Journal::open(&dir).map_err(|e| e.to_string())
}

/// Закрыть сессию и убрать её staging. Если staging удалить не удалось,
/// Begin остаётся незакрытым: это кандидат для recovery, а не «отменено».
#[cfg(not(target_os = "android"))]
fn abandon(journal: &journal::Journal, id: &str, state: &mut SaveState) -> Result<(), String> {
    drop(state.file.take());
    let expected = format!("{}.part", id);
    let actual = state
        .stage
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    if actual != expected {
        return Err("имя staging не соответствует операции; оставлено для recovery".into());
    }
    match std::fs::symlink_metadata(&state.stage) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
            std::fs::remove_file(&state.stage)
                .map_err(|e| format!("staging не удалён, recovery обязателен: {}", e))?;
        }
        _ => return Err("staging не обычный файл; оставлено для recovery".into()),
    }
    journal
        .append(&journal::Record::Abort {
            id: id.to_string(),
            ts: ff_core::now_ts(),
        })
        .map_err(|e| format!("Abort не записан: {}", e))?;
    Ok(())
}

#[cfg(not(target_os = "android"))]
fn reap_expired(journal: &journal::Journal, map: &mut HashMap<String, Arc<Mutex<SaveState>>>) {
    let now = monotonic_ms();
    let ttl = SAVE_SESSION_TTL.as_millis().min(u64::MAX as u128) as u64;
    let expired: Vec<String> = map
        .iter()
        .filter(|(_, session)| {
            session
                .try_lock()
                .map(|state| now.saturating_sub(state.last_access_ms) > ttl)
                .unwrap_or(false)
        })
        .map(|(id, _)| id.clone())
        .collect();
    for id in expired {
        // Клонируем Arc, а не вынимаем его из map: guard заимствует локальный Arc,
        // поэтому обратного перемещения в map не требуется (E0505 невозможен).
        let Some(session) = map.get(&id).cloned() else {
            continue;
        };
        // Занятую сессию не трогаем: следующий вызов повторит уборку.
        let Ok(mut state) = session.try_lock() else {
            continue;
        };
        // Под блокировкой перепроверяем: сессию могли оживить после сбора списка.
        if now.saturating_sub(state.last_access_ms) <= ttl {
            continue;
        }
        map.remove(&id);
        // Ошибка abandon оставляет Begin незакрытым — это кандидат для reconcile.
        let _ = abandon(journal, &id, &mut state);
    }
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
async fn save_begin(
    app: tauri::AppHandle,
    sessions: tauri::State<'_, SaveSessions>,
    name: String,
) -> Result<serde_json::Value, String> {
    let safe = sanitize::safe_filename(&name);
    let dialog_app = app.clone();
    // Диалог блокирующий, поэтому он живёт в blocking-воркере, а не на main thread.
    let target = tauri::async_runtime::spawn_blocking(move || -> Result<PathBuf, String> {
        let picked = dialog_app
            .dialog()
            .file()
            .set_file_name(&safe)
            .blocking_save_file()
            .ok_or("отменено пользователем")?;
        picked.into_path().map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("save dialog worker failed: {}", e))??;

    let parent = target
        .parent()
        .ok_or("нет родительской папки")?
        .to_path_buf();
    let journal = journal_for(&app)?;
    let broker = broker::Broker::new(&parent).map_err(|e| e.to_string())?;
    let id = broker::new_id();
    let stage_hint = broker.stage_path(&id).map_err(|e| e.to_string())?;

    // Begin долговечен ДО того, как staging-файл может появиться на диске.
    journal
        .append(&journal::Record::Begin {
            id: id.clone(),
            target: target.display().to_string(),
            stage: stage_hint.display().to_string(),
            ts: ff_core::now_ts(),
        })
        .map_err(|e| e.to_string())?;

    let (stage, file) = match broker.create_stage(&id) {
        Ok(pair) => pair,
        Err(error) => {
            if stage_hint.exists() {
                return Err(format!(
                    "staging создан частично; остаток требует recovery: {}",
                    error
                ));
            }
            let _ = journal.append(&journal::Record::Abort {
                id,
                ts: ff_core::now_ts(),
            });
            return Err(format!("staging не создан: {}", error));
        }
    };

    let store = sessions.inner().clone();
    let mut map = store
        .0
        .lock()
        .map_err(|_| "save-session registry poisoned")?;
    reap_expired(&journal, &mut map);
    if map.len() >= MAX_SAVE_SESSIONS {
        drop(file);
        let _ = std::fs::remove_file(&stage);
        let _ = journal.append(&journal::Record::Abort {
            id,
            ts: ff_core::now_ts(),
        });
        return Err(format!(
            "достигнут лимит одновременных сохранений: {}",
            MAX_SAVE_SESSIONS
        ));
    }
    map.insert(
        id.clone(),
        Arc::new(Mutex::new(SaveState {
            target: target.clone(),
            stage,
            file: Some(file),
            hasher: hash::StreamHash::new(),
            written: 0,
            next_seq: 0,
            last_access_ms: monotonic_ms(),
        })),
    );
    Ok(serde_json::json!({ "id": id, "target": target.display().to_string() }))
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
fn save_chunk(
    app: tauri::AppHandle,
    sessions: tauri::State<'_, SaveSessions>,
    id: String,
    seq: u64,
    data_b64: String,
) -> Result<u64, String> {
    if data_b64.len() > CHUNK_B64_MAX {
        return Err("чанк превышает лимит 1 МиБ".into());
    }
    let data = base64::engine::general_purpose::STANDARD
        .decode(&data_b64)
        .map_err(|e| e.to_string())?;
    if data.len() > CHUNK_MAX {
        return Err("декодированный чанк превышает 1 МиБ".into());
    }
    let store = sessions.inner().clone();
    let session = {
        let map = store
            .0
            .lock()
            .map_err(|_| "save-session registry poisoned")?;
        map.get(&id)
            .cloned()
            .ok_or("сессия сохранения отсутствует или истекла")?
    };
    let mut state = session.lock().map_err(|_| "save-session lock poisoned")?;
    if seq != state.next_seq {
        // Нарушение порядка recoverable: сессия остаётся живой.
        return Err(format!(
            "чанк вне порядка: ожидался {}, получен {}",
            state.next_seq, seq
        ));
    }
    let write_result = {
        let file = state.file.as_mut().ok_or("сессия уже закрыта")?;
        file.write_all(&data)
    };
    let failure = match write_result {
        Ok(()) => state.hasher.update(&data).err().map(|e| e.to_string()),
        Err(error) => Some(error.to_string()),
    };
    if let Some(error) = failure {
        let journal = journal_for(&app)?;
        let _ = abandon(&journal, &id, &mut state);
        drop(state);
        if let Ok(mut map) = store.0.lock() {
            map.remove(&id);
        }
        return Err(format!("запись чанка не выполнена: {}", error));
    }
    state.written += data.len() as u64;
    state.next_seq += 1;
    state.last_access_ms = monotonic_ms();
    Ok(state.written)
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
fn save_finish(
    app: tauri::AppHandle,
    sessions: tauri::State<'_, SaveSessions>,
    id: String,
) -> Result<serde_json::Value, String> {
    let store = sessions.inner().clone();
    let session = {
        let mut map = store
            .0
            .lock()
            .map_err(|_| "save-session registry poisoned")?;
        map.remove(&id)
            .ok_or("сессия сохранения отсутствует или истекла")?
    };
    let mut state = session.lock().map_err(|_| "save-session lock poisoned")?;
    let file = state.file.take().ok_or("сессия уже закрыта")?;
    file.sync_all()
        .map_err(|e| format!("fsync не выполнен: {}", e))?;
    drop(file);
    let hasher = std::mem::replace(&mut state.hasher, hash::StreamHash::new());
    let (hex, size) = hasher.finish();

    let parent = state
        .target
        .parent()
        .ok_or("нет родительской папки")?
        .to_path_buf();
    let broker = broker::Broker::open_existing(&parent).map_err(|e| e.to_string())?;
    let journal = journal_for(&app)?;

    if let Err(error) = publish(&broker, &state.stage, &state.target) {
        // AlreadyExists = no-clobber ничего не закоммитил. Любая иная ошибка при
        // существующей цели — неоднозначный commit: staging и Begin сохраняются.
        if error.kind() != std::io::ErrorKind::AlreadyExists && state.target.exists() {
            return Err(format!(
                "цель существует после ошибки; commit неоднозначен, staging и Begin сохранены: {}",
                error
            ));
        }
        if let Err(cleanup) = std::fs::remove_file(&state.stage) {
            if cleanup.kind() != std::io::ErrorKind::NotFound {
                return Err(format!(
                    "публикация не выполнена; staging не очищен: {}; {}",
                    error, cleanup
                ));
            }
        }
        journal
            .append(&journal::Record::Abort {
                id: id.clone(),
                ts: ff_core::now_ts(),
            })
            .map_err(|e| {
                format!(
                    "публикация не выполнена: {}; Abort не записан: {}",
                    error, e
                )
            })?;
        return Err(format!("публикация не выполнена: {}", error));
    }

    journal
        .append(&journal::Record::Published {
            id,
            target: state.target.display().to_string(),
            ts: ff_core::now_ts(),
        })
        .map_err(|e| {
            format!(
                "файл опубликован, но подтверждение журнала не записано; требуется recovery: {}",
                e
            )
        })?;
    Ok(serde_json::json!({
        "path": state.target.display().to_string(),
        "sha256": hex,
        "size": size
    }))
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
fn save_abort(
    app: tauri::AppHandle,
    sessions: tauri::State<'_, SaveSessions>,
    id: String,
) -> Result<bool, String> {
    let store = sessions.inner().clone();
    let session = {
        let mut map = store
            .0
            .lock()
            .map_err(|_| "save-session registry poisoned")?;
        map.remove(&id)
    };
    match session {
        None => Ok(false),
        Some(session) => {
            let mut state = session.lock().map_err(|_| "save-session lock poisoned")?;
            let journal = journal_for(&app)?;
            abandon(&journal, &id, &mut state)?;
            Ok(true)
        }
    }
}

/// Reconcile незавершённых Begin. По умолчанию dry-run. Staging удаляется только
/// когда его идентичность доказана, а цель НЕ существует.
#[tauri::command]
fn recovery_reconcile(app: tauri::AppHandle, confirm: bool) -> Result<serde_json::Value, String> {
    let journal = journal_for(&app)?;
    let plan = journal.plan_recovery().map_err(|e| e.to_string())?;
    let mut items = Vec::new();
    for record in plan {
        let (id, target_text, stage_text) = match record {
            journal::Record::Begin {
                id, target, stage, ..
            } => (id, target, stage),
            _ => continue,
        };
        let stage = PathBuf::from(&stage_text);
        let target = PathBuf::from(&target_text);
        let mut item = serde_json::json!({
            "id": id, "target": target_text, "stage": stage_text,
            "action": "skipped", "reason": ""
        });
        let root = match stage.parent().and_then(|p| p.parent()) {
            Some(root) => root.to_path_buf(),
            None => {
                item["reason"] = "некорректный путь staging".into();
                items.push(item);
                continue;
            }
        };
        let stem = stage.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        if stem != id || !broker::Broker::valid_stage_id(&id) {
            item["reason"] = "имя staging не совпадает с ID операции".into();
            items.push(item);
            continue;
        }
        let broker = match broker::Broker::open_existing(&root) {
            Ok(b) => b,
            Err(error) => {
                item["reason"] = format!("staging недоступен: {}", error).into();
                items.push(item);
                continue;
            }
        };
        let expected = match broker.stage_path(&id) {
            Ok(path) => path,
            Err(error) => {
                item["reason"] = error.to_string().into();
                items.push(item);
                continue;
            }
        };
        if expected != stage {
            item["reason"] = "staging вне ожидаемого каталога".into();
            items.push(item);
            continue;
        }
        if target.exists() {
            item["reason"] = "цель существует: commit неоднозначен, нужна ручная проверка".into();
            items.push(item);
            continue;
        }
        match std::fs::symlink_metadata(&stage) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                if confirm {
                    journal
                        .append(&journal::Record::Abort {
                            id: id.clone(),
                            ts: ff_core::now_ts(),
                        })
                        .map_err(|e| e.to_string())?;
                    item["action"] = "closed".into();
                    item["reason"] = "staging отсутствовал".into();
                } else {
                    item["action"] = "candidate".into();
                    item["reason"] = "staging отсутствует".into();
                }
            }
            Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => {
                if confirm {
                    std::fs::remove_file(&stage).map_err(|e| e.to_string())?;
                    journal
                        .append(&journal::Record::Abort {
                            id: id.clone(),
                            ts: ff_core::now_ts(),
                        })
                        .map_err(|e| e.to_string())?;
                    item["action"] = "removed".into();
                } else {
                    item["action"] = "candidate".into();
                    item["reason"] = "сиротский staging".into();
                }
            }
            _ => item["reason"] = "staging не обычный файл".into(),
        }
        items.push(item);
    }
    Ok(serde_json::json!({ "confirmed": confirm, "items": items }))
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
async fn native_hash(
    g: tauri::State<'_, fs_commands::Grants>,
    sessions: tauri::State<'_, fs_commands::ReadSessions>,
    path: String,
) -> Result<serde_json::Value, String> {
    let grants = g.inner().clone();
    let permit = sessions.reserve_io()?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let file = fs_commands::open_granted_read(&grants, Path::new(&path))?;
        let before = file.metadata().map_err(|e| e.to_string())?;
        if before.len() > 9_007_199_254_740_991u64 {
            return Err("файл превышает безопасный диапазон размера JavaScript".to_string());
        }
        let (hex, size) = hash::sha256_reader(&file).map_err(|e| e.to_string())?;
        let after = file.metadata().map_err(|e| e.to_string())?;
        if before.len() != after.len() || before.modified().ok() != after.modified().ok() {
            return Err("файл изменился во время хеширования; результат отброшен".into());
        }
        Ok(serde_json::json!({ "algorithm": "SHA-256", "hex": hex, "size": size }))
    })
    .await
    .map_err(|e| format!("native hash worker failed: {}", e))?
}

#[tauri::command]
fn journal_list(app: tauri::AppHandle) -> Result<Vec<journal::Record>, String> {
    journal_for(&app)?.read_all().map_err(|e| e.to_string())
}

#[tauri::command]
fn recovery_plan(app: tauri::AppHandle) -> Result<Vec<journal::Record>, String> {
    journal_for(&app)?
        .plan_recovery()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn validate_timer(secs: u32) -> Result<u32, String> {
    policy::validate_timer(secs)
}

/// Последовательный happy-path самотест. Это НЕ доказательство восстановления
/// после аварии процесса или сбоя питания.
#[tauri::command]
fn native_selftest(app: tauri::AppHandle) -> Result<String, String> {
    let root = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let dir = root.join(format!("selftest-{}", broker::new_id()));
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let _cleanup = SelfTestDir(dir.clone());
    let mut report = Vec::new();
    let b = broker::Broker::new(&dir).map_err(|e| e.to_string())?;

    // Потоковая запись: пустой staging + упорядоченные чанки + инкрементальный SHA.
    let id = broker::new_id();
    let (stage, mut file) = b.create_stage(&id).map_err(|e| e.to_string())?;
    let mut hasher = hash::StreamHash::new();
    for part in [b"alpha".as_slice(), b"bravo".as_slice()] {
        file.write_all(part).map_err(|e| e.to_string())?;
        hasher.update(part).map_err(|e| e.to_string())?;
    }
    file.sync_all().map_err(|e| e.to_string())?;
    drop(file);
    let (hex, size) = hasher.finish();
    let target = dir.join("streamed.bin");
    publish(&b, &stage, &target).map_err(|e| e.to_string())?;
    if std::fs::read(&target).map_err(|e| e.to_string())? != b"alphabravo" || size != 10 {
        return Err("streaming: содержимое/размер не совпали".into());
    }
    if hex != hash::sha256_bytes(b"alphabravo") {
        return Err("streaming: SHA-256 не совпал".into());
    }
    report.push(format!(
        "streaming save: OK ({} байт, sha256 {}…)",
        size,
        &hex[..12]
    ));

    let stage2 = b
        .write_stage("t2", b"conflict")
        .map_err(|e| e.to_string())?;
    match publish(&b, &stage2, &target) {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            report.push("no-clobber: OK (конфликт отклонён)".into())
        }
        Err(e) => return Err(format!("no-clobber неверный код ошибки: {}", e)),
        Ok(()) => return Err("no-clobber: ПРОВАЛ — цель перезаписана".into()),
    }
    b.cleanup("t2").map_err(|e| e.to_string())?;

    let j = journal::Journal::open(&dir).map_err(|e| e.to_string())?;
    j.append(&journal::Record::Begin {
        id: "r1".into(),
        target: "x".into(),
        stage: "y".into(),
        ts: 1,
    })
    .map_err(|e| e.to_string())?;
    if j.plan_recovery().map_err(|e| e.to_string())?.len() != 1 {
        return Err("recovery: ожидался 1 незавершённый Begin".into());
    }
    j.append(&journal::Record::Published {
        id: "r1".into(),
        target: "x".into(),
        ts: 2,
    })
    .map_err(|e| e.to_string())?;
    if !j.plan_recovery().map_err(|e| e.to_string())?.is_empty() {
        return Err("recovery: план не очистился".into());
    }
    report.push("journal+recovery: OK".into());

    if broker::Broker::open_existing(&dir).is_err() {
        return Err("staging ownership: помеченный каталог отвергнут".into());
    }
    report.push("staging ownership: OK".into());

    let secret = dir.join("secret.bin");
    std::fs::write(&secret, b"secret").map_err(|e| e.to_string())?;
    ff_core::shred::shred(&secret, 3).map_err(|e| e.to_string())?;
    if secret.exists() {
        return Err("shred: файл остался".into());
    }
    report.push("shred: OK (best-effort overwrite + unlink)".into());

    let (abc, _) = hash::sha256_reader(std::io::Cursor::new(b"abc")).map_err(|e| e.to_string())?;
    if abc != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
        return Err("hash: вектор не совпал".into());
    }
    report.push("hash: OK (вектор abc)".into());
    Ok(report.join("\n"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default().plugin(tauri_plugin_dialog::init());

    #[cfg(not(target_os = "android"))]
    let builder = builder
        .manage(fs_commands::Grants::default())
        .manage(fs_commands::ReadSessions::default())
        .manage(SaveSessions::default())
        .invoke_handler(tauri::generate_handler![
            save_begin,
            save_chunk,
            save_finish,
            save_abort,
            recovery_reconcile,
            native_hash,
            journal_list,
            recovery_plan,
            validate_timer,
            native_selftest,
            fs_commands::native_pick_files,
            fs_commands::native_pick_folder,
            fs_commands::native_begin_read,
            fs_commands::native_read_next,
            fs_commands::native_end_read,
        ]);

    // Android: SAF вместо std::fs-пикеров. Save-путь появится в 6c.
    #[cfg(target_os = "android")]
    let builder = builder
        .plugin(mobile_saf::init())
        .invoke_handler(tauri::generate_handler![
            mobile_saf::saf_ping,
            mobile_saf::saf_pick_files,
            mobile_saf::saf_pick_tree,
            mobile_saf::saf_begin_read,
            mobile_saf::saf_read_next,
            mobile_saf::saf_end_read,
            mobile_saf::saf_create_document,
            mobile_saf::saf_write_chunk,
            mobile_saf::saf_finish_write,
            mobile_saf::saf_abort_write,
            journal_list,
            recovery_plan,
            validate_timer,
        ]);

    builder
        .run(tauri::generate_context!())
        .expect("ошибка запуска FileForge");
}
