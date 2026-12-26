use crate::models::HashResult;
use crate::operations::plan::check_cancelled;
use crate::operations::progress::emit_progress;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;
use tauri::AppHandle;

const BUFFER_SIZE: usize = 4 * 1024 * 1024;

pub fn sha256_file(
    app: &AppHandle,
    operation_id: &str,
    path: PathBuf,
    cancellation: std::sync::Arc<AtomicBool>,
) -> Result<HashResult, String> {
    let link_metadata = fs::symlink_metadata(&path)
        .map_err(|error| format!("Не удалось проверить {}: {error}", path.display()))?;
    if link_metadata.file_type().is_symlink() || !link_metadata.is_file() {
        return Err("Для SHA-256 выбери обычный файл, не символическую ссылку или специальный объект.".to_owned());
    }
    let mut file = File::open(&path)
        .map_err(|error| format!("Не удалось открыть {}: {error}", path.display()))?;
    let initial_metadata = file
        .metadata()
        .map_err(|error| format!("Не удалось прочитать метаданные {}: {error}", path.display()))?;
    if !initial_metadata.is_file() {
        return Err("Для вычисления SHA-256 нужно выбрать обычный файл.".to_owned());
    }
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; BUFFER_SIZE];
    let mut bytes_read = 0_u64;
    let started_at = Instant::now();

    loop {
        check_cancelled(&cancellation)?;
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("Ошибка чтения {}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        bytes_read = bytes_read
            .checked_add(read as u64)
            .ok_or_else(|| "Размер файла превысил диапазон u64.".to_owned())?;
        emit_progress(
            app,
            operation_id,
            "running",
            bytes_read,
            initial_metadata.len(),
            Some(path.file_name().unwrap_or_default().to_string_lossy().into_owned()),
            0,
            1,
            started_at,
        );
    }

    let final_metadata = file
        .metadata()
        .map_err(|error| format!("Не удалось повторно проверить файл {}: {error}", path.display()))?;
    if bytes_read != initial_metadata.len()
        || final_metadata.len() != initial_metadata.len()
        || final_metadata.modified().ok() != initial_metadata.modified().ok()
    {
        return Err("Файл изменился во время вычисления контрольной суммы. Результат не выдан.".to_owned());
    }

    check_cancelled(&cancellation)?;
    let digest_hex = hex::encode(hasher.finalize());
    emit_progress(app, operation_id, "completed", bytes_read, bytes_read, None, 1, 1, started_at);

    Ok(HashResult {
        path: path.to_string_lossy().into_owned(),
        algorithm: "SHA-256",
        digest_hex,
        bytes_read,
    })
}
