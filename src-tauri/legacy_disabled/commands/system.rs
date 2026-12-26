use crate::models::DiskSpaceInfo;
use std::path::PathBuf;

#[tauri::command]
pub async fn get_disk_space(path: Option<String>) -> Result<DiskSpaceInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut probe = match path {
            Some(path) => PathBuf::from(path),
            None => std::env::current_dir().map_err(|error| error.to_string())?,
        };

        if probe.is_file() {
            probe = probe
                .parent()
                .ok_or_else(|| "Не удалось определить родительский каталог файла.".to_owned())?
                .to_path_buf();
        }

        let canonical = std::fs::canonicalize(&probe)
            .map_err(|error| format!("Не удалось определить файловую систему для {}: {error}", probe.display()))?;
        if !canonical.is_dir() {
            return Err("Путь для проверки свободного места не является каталогом.".to_owned());
        }

        let available_bytes = fs2::available_space(&canonical)
            .map_err(|error| format!("Не удалось получить свободное место: {error}"))?;
        let total_bytes = fs2::total_space(&canonical)
            .map_err(|error| format!("Не удалось получить общий размер файловой системы: {error}"))?;

        Ok(DiskSpaceInfo {
            path: canonical.to_string_lossy().into_owned(),
            available_bytes,
            total_bytes,
        })
    })
    .await
    .map_err(|error| format!("Проверка диска завершилась аварийно: {error}"))?
}
