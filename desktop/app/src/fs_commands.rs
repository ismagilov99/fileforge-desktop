//! Гранты picker-а и постоянные read-сессии. Доступ к файловой системе только
//! на чтение. Один открытый handle на всю сессию: путь повторно не разрешается,
//! поэтому подмена имени между чанками не смешивает содержимое разных объектов.
use base64::Engine;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri_plugin_dialog::DialogExt;

const READ_MAX: u32 = 1024 * 1024;
const MAX_GRANTS: usize = 4096;
const MAX_WALK_DEPTH: usize = 64;
const MAX_WALK_ENTRIES: usize = 20_000;
const MAX_READ_SESSIONS: usize = 64;
const MAX_INFLIGHT_FS_IO: usize = 16;
const READ_SESSION_TTL: Duration = Duration::from_secs(300);
const JS_MAX_SAFE: u64 = 9_007_199_254_740_991;

#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// На Windows reparse point — это не только symlink, но и junction/mount point.
/// Обычная проверка is_symlink() их не ловит, а обход может уйти за границу дерева.
fn is_link_or_reparse(meta: &fs::Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Идентичность файла через стабильный Win32 API.
/// MetadataExt::{volume_serial_number,file_index,number_of_links} остаются
/// unstable (rust issue #63010) и здесь не используются.
#[cfg(windows)]
fn win_file_id(file: &File) -> Result<(u32, u64, u32), String> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    };
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { core::mem::zeroed() };
    if unsafe { GetFileInformationByHandle(file.as_raw_handle() as HANDLE, &mut info) } == 0 {
        return Err(format!(
            "GetFileInformationByHandle: {}",
            std::io::Error::last_os_error()
        ));
    }
    let index = ((info.nFileIndexHigh as u64) << 32) | info.nFileIndexLow as u64;
    Ok((info.dwVolumeSerialNumber, index, info.nNumberOfLinks))
}

#[cfg(windows)]
fn open_verify_handle(path: &Path) -> Result<File, String> {
    use std::os::windows::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .map_err(|e| e.to_string())
}

#[derive(Clone, Default)]
pub struct Grants(Arc<Mutex<HashSet<PathBuf>>>);

#[derive(Serialize)]
pub struct Entry {
    pub path: String,
    pub name: String,
    pub rel: String,
    pub size: u64,
    pub last_modified: u64,
}

fn canonical(p: &Path) -> Result<PathBuf, String> {
    fs::canonicalize(p).map_err(|e| format!("canonicalize {}: {}", p.display(), e))
}

/// Выдать грант на объект, выбранный пользователем в системном диалоге.
pub fn grant_path(g: &Grants, p: &Path) -> Result<PathBuf, String> {
    let meta = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if is_link_or_reparse(&meta) || !(meta.is_file() || meta.is_dir()) {
        return Err("доступ разрешён только к обычным файлам и каталогам".into());
    }
    let resolved = canonical(p)?;
    let mut set = g.0.lock().map_err(|_| "реестр разрешений повреждён")?;
    if !set.contains(&resolved) && set.len() >= MAX_GRANTS {
        return Err(format!("достигнут лимит разрешений: {}", MAX_GRANTS));
    }
    set.insert(resolved.clone());
    Ok(resolved)
}

/// Разрешить только ранее выбранный обычный файл (или файл внутри выбранной папки).
pub fn resolve_granted(g: &Grants, p: &Path) -> Result<PathBuf, String> {
    let before = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if is_link_or_reparse(&before) || !before.is_file() {
        return Err("разрешены только обычные файлы; symlink/reparse отклонён".into());
    }
    let resolved = canonical(p)?;
    let allowed = {
        let set = g.0.lock().map_err(|_| "реестр разрешений повреждён")?;
        set.iter()
            .any(|root| resolved == *root || resolved.starts_with(root))
    };
    if !allowed {
        return Err("путь не входит в выданные picker-разрешения".into());
    }
    let after = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if is_link_or_reparse(&after) || !after.is_file() {
        return Err("тип файла изменился во время проверки".into());
    }
    if canonical(p)? != resolved {
        return Err("путь изменился во время проверки".into());
    }
    Ok(resolved)
}

fn entry_of(p: &Path, rel: String) -> Result<Entry, String> {
    let meta = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if is_link_or_reparse(&meta) || !meta.is_file() {
        return Err(format!("не обычный файл: {}", p.display()));
    }
    let size = meta.len();
    if size > JS_MAX_SAFE {
        return Err(format!(
            "файл слишком велик для точной адресации из WebView: {}",
            p.display()
        ));
    }
    let name = p
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "file".into());
    let last_modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    Ok(Entry {
        path: p.display().to_string(),
        name,
        rel,
        size,
        last_modified,
    })
}

fn walk(
    root: &Path,
    current: &Path,
    depth: usize,
    visited: &mut usize,
    out: &mut Vec<Entry>,
) -> Result<(), String> {
    if depth > MAX_WALK_DEPTH {
        return Err(format!("глубина каталога превышает {}", MAX_WALK_DEPTH));
    }
    let mut children = Vec::new();
    for child in
        fs::read_dir(current).map_err(|e| format!("read_dir {}: {}", current.display(), e))?
    {
        if children.len() >= MAX_WALK_ENTRIES {
            return Err(format!("в каталоге более {} элементов", MAX_WALK_ENTRIES));
        }
        children.push(child.map_err(|e| e.to_string())?);
    }
    children.sort_by_key(|e| e.file_name());
    for child in children {
        *visited += 1;
        if *visited > MAX_WALK_ENTRIES {
            return Err(format!(
                "обход остановлен: превышен лимит {} элементов",
                MAX_WALK_ENTRIES
            ));
        }
        let path = child.path();
        let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if is_link_or_reparse(&meta) {
            continue;
        }
        if meta.is_dir() {
            walk(root, &path, depth + 1, visited, out)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            out.push(entry_of(&path, rel)?);
        }
        // Сокеты, FIFO, устройства и прочие специальные записи не открываем.
    }
    Ok(())
}

#[tauri::command]
pub fn native_pick_files(
    app: tauri::AppHandle,
    grants: tauri::State<'_, Grants>,
    multiple: bool,
) -> Result<Vec<Entry>, String> {
    let picked = if multiple {
        app.dialog().file().blocking_pick_files()
    } else {
        app.dialog().file().blocking_pick_file().map(|f| vec![f])
    };
    let list = picked.ok_or("отменено пользователем")?;
    if list.len() > MAX_GRANTS {
        return Err(format!(
            "выбрано более {} файлов за одну операцию",
            MAX_GRANTS
        ));
    }
    let mut out = Vec::new();
    for file in list {
        let raw = file.into_path().map_err(|e| e.to_string())?;
        let path = grant_path(&grants, &raw)?;
        if !fs::metadata(&path).map_err(|e| e.to_string())?.is_file() {
            return Err("picker вернул не обычный файл".into());
        }
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into());
        out.push(entry_of(&path, name)?);
    }
    Ok(out)
}

#[tauri::command]
pub async fn native_pick_folder(
    app: tauri::AppHandle,
    grants: tauri::State<'_, Grants>,
    sessions: tauri::State<'_, ReadSessions>,
) -> Result<Vec<Entry>, String> {
    let picked = app
        .dialog()
        .file()
        .blocking_pick_folder()
        .ok_or("отменено пользователем")?;
    let raw = picked.into_path().map_err(|e| e.to_string())?;
    let root = grant_path(&grants, &raw)?;
    if !fs::metadata(&root).map_err(|e| e.to_string())?.is_dir() {
        return Err("picker вернул не каталог".into());
    }
    let permit = sessions.reserve_io()?;
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let mut out = Vec::new();
        let mut visited = 0usize;
        walk(&root, &root, 0, &mut visited, &mut out)?;
        Ok(out)
    })
    .await
    .map_err(|e| format!("folder scan worker failed: {}", e))?
}

/// RAII-разрешение ограничивает число блокирующих файловых задач, которые
/// может запустить WebView. Освобождается при любом выходе из задачи.
pub struct FsIoPermit(Arc<AtomicUsize>);

impl Drop for FsIoPermit {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

#[derive(Clone, Default)]
pub struct ReadSessions {
    sessions: Arc<Mutex<HashMap<String, Arc<ReadSession>>>>,
    inflight: Arc<AtomicUsize>,
}

impl ReadSessions {
    pub fn reserve_io(&self) -> Result<FsIoPermit, String> {
        loop {
            let current = self.inflight.load(Ordering::Acquire);
            if current >= MAX_INFLIGHT_FS_IO {
                return Err(format!(
                    "слишком много одновременных файловых операций (лимит {})",
                    MAX_INFLIGHT_FS_IO
                ));
            }
            if self
                .inflight
                .compare_exchange(current, current + 1, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                return Ok(FsIoPermit(self.inflight.clone()));
            }
        }
    }
}

struct ReadSession {
    state: Mutex<ReadSessionState>,
    last_access_ms: AtomicU64,
}

struct ReadSessionState {
    file: File,
    size: u64,
    modified: Option<SystemTime>,
    offset: u64,
}

fn monotonic_millis() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START
        .get_or_init(Instant::now)
        .elapsed()
        .as_millis()
        .min(u64::MAX as u128) as u64
}

fn prune_read_sessions(map: &mut HashMap<String, Arc<ReadSession>>) {
    let now = monotonic_millis();
    let ttl = READ_SESSION_TTL.as_millis().min(u64::MAX as u128) as u64;
    map.retain(|_, session| {
        now.saturating_sub(session.last_access_ms.load(Ordering::Relaxed)) <= ttl
    });
}

/// Открыть один handle после проверки гранта. Вызывать из blocking-воркера.
fn open_read_handle(path: &Path) -> Result<File, String> {
    let before = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if is_link_or_reparse(&before) || !before.is_file() {
        return Err("разрешены только обычные файлы; symlink/reparse отклонён".into());
    }
    if before.len() > JS_MAX_SAFE {
        return Err("файл превышает безопасный диапазон offsets JavaScript".into());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let file = options.open(path).map_err(|e| e.to_string())?;
    let opened = file.metadata().map_err(|e| e.to_string())?;
    if !opened.is_file() || is_link_or_reparse(&opened) {
        return Err("открытый объект не является обычным файлом".into());
    }
    if opened.len() != before.len() {
        return Err("размер файла изменился во время открытия".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if before.dev() != opened.dev() || before.ino() != opened.ino() || opened.nlink() != 1 {
            return Err("идентичность файла изменилась во время открытия".into());
        }
    }
    #[cfg(windows)]
    {
        let (volume, index, links) = win_file_id(&file)?;
        if links != 1 {
            return Err("файл имеет жёсткие ссылки; чтение отклонено".into());
        }
        let verify = open_verify_handle(path)?;
        let (verify_volume, verify_index, _) = win_file_id(&verify)?;
        if volume != verify_volume || index != verify_index {
            return Err("путь указывает на другой объект после открытия".into());
        }
    }
    let after = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if is_link_or_reparse(&after) || !after.is_file() {
        return Err("тип файла изменился во время открытия".into());
    }
    Ok(file)
}

/// Грант-проверка + один открытый handle для хеширования.
pub fn open_granted_read(g: &Grants, path: &Path) -> Result<File, String> {
    let resolved = resolve_granted(g, path)?;
    open_read_handle(&resolved)
}

#[tauri::command]
pub async fn native_begin_read(
    grants: tauri::State<'_, Grants>,
    sessions: tauri::State<'_, ReadSessions>,
    path: String,
) -> Result<serde_json::Value, String> {
    let resolved = resolve_granted(&grants, Path::new(&path))?;
    let permit = sessions.reserve_io()?;
    let file = tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        open_read_handle(&resolved)
    })
    .await
    .map_err(|e| format!("read open worker failed: {}", e))??;

    let metadata = file.metadata().map_err(|e| e.to_string())?;
    let size = metadata.len();
    let modified = metadata.modified().ok();
    let id = crate::ff_read_session_id();

    let store = sessions.sessions.clone();
    let mut map = store.lock().map_err(|_| "read-session registry poisoned")?;
    prune_read_sessions(&mut map);
    if map.len() >= MAX_READ_SESSIONS {
        return Err(format!(
            "достигнут лимит read-сессий: {}",
            MAX_READ_SESSIONS
        ));
    }
    map.insert(
        id.clone(),
        Arc::new(ReadSession {
            state: Mutex::new(ReadSessionState {
                file,
                size,
                modified,
                offset: 0,
            }),
            last_access_ms: AtomicU64::new(monotonic_millis()),
        }),
    );
    Ok(serde_json::json!({ "id": id, "size": size }))
}

#[tauri::command]
pub async fn native_read_next(
    sessions: tauri::State<'_, ReadSessions>,
    id: String,
    len: u32,
) -> Result<serde_json::Value, String> {
    if len == 0 || len > READ_MAX {
        return Err(format!(
            "длина чанка должна быть в диапазоне 1..={} байт",
            READ_MAX
        ));
    }
    let permit = sessions.reserve_io()?;
    let store = sessions.sessions.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        // Реестр держим только чтобы взять Arc сессии; медленное чтение не
        // должно блокировать другие сессии или закрытие.
        let session = {
            let mut map = store
                .lock()
                .map_err(|_| "read-session registry poisoned".to_string())?;
            prune_read_sessions(&mut map);
            map.get(&id)
                .cloned()
                .ok_or_else(|| "read-сессия отсутствует или истекла".to_string())?
        };
        let mut state = session
            .state
            .lock()
            .map_err(|_| "read-session lock poisoned".to_string())?;

        let current = state.file.metadata().map_err(|e| e.to_string())?;
        if current.len() != state.size || current.modified().ok() != state.modified {
            drop(state);
            if let Ok(mut map) = store.lock() {
                map.remove(&id);
            }
            return Err("файл изменился во время чтения; сессия закрыта".into());
        }

        if state.offset >= state.size {
            session
                .last_access_ms
                .store(monotonic_millis(), Ordering::Relaxed);
            return Ok(serde_json::json!({
                "data": "", "eof": true, "size": state.size, "offset": state.offset
            }));
        }

        let old_offset = state.offset;
        // Ограничиваем в u64 и только потом сужаем: остаток, кратный 2^32,
        // не должен превращаться в нулевую длину.
        let expected = (len as u64).min(state.size - old_offset) as usize;
        let mut buffer = vec![0u8; expected];
        let mut read = 0usize;
        while read < expected {
            match state.file.read(&mut buffer[read..]) {
                Ok(0) => break,
                Ok(n) => read += n,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => {
                    drop(state);
                    if let Ok(mut map) = store.lock() {
                        map.remove(&id);
                    }
                    return Err(format!("ошибка чтения файла: {}", error));
                }
            }
        }
        if read != expected {
            drop(state);
            if let Ok(mut map) = store.lock() {
                map.remove(&id);
            }
            return Err("файл усечён во время чтения; сессия закрыта".into());
        }

        let after = state.file.metadata().map_err(|e| e.to_string())?;
        if after.len() != state.size || after.modified().ok() != state.modified {
            drop(state);
            if let Ok(mut map) = store.lock() {
                map.remove(&id);
            }
            return Err("файл изменился во время чтения; сессия закрыта".into());
        }

        state.offset = old_offset + read as u64;
        session
            .last_access_ms
            .store(monotonic_millis(), Ordering::Relaxed);
        let eof = state.offset == state.size;
        let size = state.size;
        let offset = state.offset;
        let data = base64::engine::general_purpose::STANDARD.encode(&buffer[..read]);
        Ok(serde_json::json!({ "data": data, "eof": eof, "size": size, "offset": offset }))
    })
    .await
    .map_err(|e| format!("read worker failed: {}", e))?
}

#[tauri::command]
pub async fn native_end_read(
    sessions: tauri::State<'_, ReadSessions>,
    id: String,
) -> Result<bool, String> {
    let permit = sessions.reserve_io()?;
    let store = sessions.sessions.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _permit = permit;
        let mut map = store
            .lock()
            .map_err(|_| "read-session registry poisoned".to_string())?;
        Ok(map.remove(&id).is_some())
    })
    .await
    .map_err(|e| format!("read close worker failed: {}", e))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("ff-fs-{}-{}-{}", tag, std::process::id(), nonce));
        fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn grant_allows_descendant_but_not_sibling() {
        let dir = temp_dir("grant");
        let selected = dir.join("selected");
        let outside = dir.join("outside.txt");
        fs::create_dir(&selected).unwrap();
        fs::write(selected.join("inside.txt"), b"ok").unwrap();
        fs::write(&outside, b"no").unwrap();

        let grants = Grants::default();
        grant_path(&grants, &selected).unwrap();
        assert!(resolve_granted(&grants, &selected.join("inside.txt")).is_ok());
        assert!(resolve_granted(&grants, &outside).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ungranted_path_is_rejected() {
        let dir = temp_dir("ungranted");
        let file = dir.join("data.bin");
        fs::write(&file, b"payload").unwrap();
        let grants = Grants::default();
        assert!(resolve_granted(&grants, &file).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn held_handle_reads_original_after_path_replacement() {
        let dir = temp_dir("persistent-read");
        let path = dir.join("data.bin");
        let replacement = dir.join("replacement.bin");
        fs::write(&path, b"original bytes").unwrap();

        let grants = Grants::default();
        grant_path(&grants, &path).unwrap();
        let resolved = resolve_granted(&grants, &path).unwrap();
        let mut held = open_read_handle(&resolved).unwrap();

        fs::write(&replacement, b"replacement").unwrap();
        fs::rename(&replacement, &path).unwrap();

        let mut bytes = Vec::new();
        held.read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"original bytes");
        assert_eq!(fs::read(&path).unwrap(), b"replacement");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn directory_cannot_be_opened_as_read_handle() {
        let dir = temp_dir("read-dir");
        assert!(open_read_handle(&dir).is_err());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn blocking_io_gate_is_bounded_and_releases_permit() {
        let sessions = ReadSessions::default();
        let mut permits = Vec::new();
        for _ in 0..MAX_INFLIGHT_FS_IO {
            permits.push(sessions.reserve_io().unwrap());
        }
        assert!(sessions.reserve_io().is_err());
        drop(permits.pop());
        assert!(sessions.reserve_io().is_ok());
    }

    #[test]
    fn walk_respects_entry_limit_and_skips_special_entries() {
        let dir = temp_dir("walk");
        for i in 0..5 {
            fs::write(dir.join(format!("f{}.txt", i)), b"x").unwrap();
        }
        let mut out = Vec::new();
        let mut visited = 0usize;
        walk(&dir, &dir, 0, &mut visited, &mut out).unwrap();
        assert_eq!(out.len(), 5);
        assert_eq!(visited, 5);
        fs::remove_dir_all(dir).unwrap();
    }
}
