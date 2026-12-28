//! Android SAF-мост. Компилируется только под Android (cfg на mod в lib.rs).
//! Пути здесь — content:// URI, а не файловые пути.
//!
//! ЧЕСТНОЕ ОГРАНИЧЕНИЕ: SAF не даёт атомарного no-clobber publish.
//! create_document возвращает ФАКТИЧЕСКОЕ имя (SAF переименовывает при коллизии).
//! Журнал ff-core здесь не используется: staging в приватном каталоге Android
//! может быть вычищен системой, а URI-документ живёт по своим правилам.
use serde::Deserialize;
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    AppHandle, Manager, Runtime,
};

const PACKAGE: &str = "com.fileforge.desktop";
const CHUNK_MAX: usize = 1024 * 1024;
const CHUNK_B64_MAX: usize = 1_398_104;

#[derive(Debug, Clone, Deserialize, serde::Serialize)]
pub struct SafEntry {
    pub uri: String,
    pub name: String,
    pub size: u64,
    #[serde(rename = "lastModified")]
    pub last_modified: u64,
    pub rel: String,
}

#[derive(Deserialize)]
struct Entries {
    entries: Vec<SafEntry>,
}

#[derive(Deserialize, serde::Serialize)]
pub struct BeginRead {
    pub id: String,
    pub size: u64,
}

#[derive(Deserialize, serde::Serialize)]
pub struct ReadNext {
    pub data: String,
    pub offset: u64,
    pub eof: bool,
    pub size: u64,
}

#[derive(Deserialize, serde::Serialize)]
pub struct CreatedDoc {
    pub id: String,
    pub uri: String,
    pub name: String,
}

#[derive(Deserialize)]
struct Written {
    written: u64,
}

#[derive(Deserialize, serde::Serialize)]
pub struct SavedDoc {
    pub uri: String,
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Deserialize)]
struct Aborted {
    value: bool,
}

pub struct Saf<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> Saf<R> {
    fn call<T: serde::de::DeserializeOwned>(
        &self,
        method: &str,
        payload: serde_json::Value,
    ) -> Result<T, String> {
        self.0
            .run_mobile_plugin(method, payload)
            .map_err(|e| format!("SAF {}: {}", method, e))
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("saf")
        .setup(|app, api| {
            let handle = api.register_android_plugin(PACKAGE, "SafPlugin")?;
            app.manage(Saf(handle));
            Ok(())
        })
        .build()
}

fn handle(app: &AppHandle) -> Result<tauri::State<'_, Saf<tauri::Wry>>, String> {
    app.try_state::<Saf<tauri::Wry>>()
        .ok_or_else(|| "SAF-плагин не зарегистрирован".to_string())
}

#[tauri::command]
pub fn saf_ping(app: AppHandle) -> Result<serde_json::Value, String> {
    handle(&app)?.call("ping", serde_json::json!({}))
}

#[tauri::command]
pub fn saf_pick_files(app: AppHandle, multiple: bool) -> Result<Vec<SafEntry>, String> {
    let result: Entries =
        handle(&app)?.call("pickFiles", serde_json::json!({ "multiple": multiple }))?;
    Ok(result.entries)
}

#[tauri::command]
pub fn saf_pick_tree(app: AppHandle) -> Result<Vec<SafEntry>, String> {
    let result: Entries = handle(&app)?.call("pickTree", serde_json::json!({}))?;
    Ok(result.entries)
}

#[tauri::command]
pub fn saf_begin_read(app: AppHandle, uri: String) -> Result<BeginRead, String> {
    if !uri.starts_with("content://") {
        return Err("ожидается content:// URI".into());
    }
    handle(&app)?.call("beginRead", serde_json::json!({ "uri": uri }))
}

#[tauri::command]
pub fn saf_read_next(app: AppHandle, id: String, len: usize) -> Result<ReadNext, String> {
    if len == 0 || len > CHUNK_MAX {
        return Err(format!("len вне диапазона 1..{}", CHUNK_MAX));
    }
    let result: ReadNext =
        handle(&app)?.call("readNext", serde_json::json!({ "id": id, "len": len }))?;
    if result.data.len() > CHUNK_B64_MAX {
        return Err("ответ превысил лимит base64".into());
    }
    Ok(result)
}

#[tauri::command]
pub fn saf_end_read(app: AppHandle, id: String) -> Result<bool, String> {
    handle(&app)?.call("endRead", serde_json::json!({ "id": id }))
}

#[tauri::command]
pub fn saf_create_document(
    app: AppHandle,
    name: String,
    mime: String,
) -> Result<CreatedDoc, String> {
    let safe = ff_core::sanitize::safe_filename(&name);
    if safe.is_empty() {
        return Err("имя документа пусто после санитизации".into());
    }
    let mime = if mime.trim().is_empty() {
        "application/octet-stream".to_string()
    } else {
        mime
    };
    handle(&app)?.call(
        "createDocument",
        serde_json::json!({ "name": safe, "mime": mime }),
    )
}

#[tauri::command]
pub fn saf_write_chunk(
    app: AppHandle,
    id: String,
    seq: u64,
    data_b64: String,
) -> Result<u64, String> {
    if data_b64.len() > CHUNK_B64_MAX {
        return Err("чанк превышает лимит base64".into());
    }
    let result: Written = handle(&app)?.call(
        "writeChunk",
        serde_json::json!({ "id": id, "seq": seq, "dataB64": data_b64 }),
    )?;
    Ok(result.written)
}

#[tauri::command]
pub fn saf_finish_write(app: AppHandle, id: String) -> Result<SavedDoc, String> {
    let result: SavedDoc = handle(&app)?.call("finishWrite", serde_json::json!({ "id": id }))?;
    if result.sha256.len() != 64 {
        return Err("SAF вернул некорректный SHA-256".into());
    }
    Ok(result)
}

#[tauri::command]
pub fn saf_abort_write(app: AppHandle, id: String) -> Result<bool, String> {
    let result: Aborted = handle(&app)?.call("abortWrite", serde_json::json!({ "id": id }))?;
    Ok(result.value)
}
