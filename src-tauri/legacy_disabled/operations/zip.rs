use crate::models::{CompressionMode, OperationSummary, ZipRequest};
use crate::operations::plan::{archive_entry_name, build_plan, check_cancelled, ensure_output_outside_sources};
use crate::operations::progress::emit_progress;
use filetime::FileTime;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use tauri::AppHandle;
use tempfile::NamedTempFile;
use time::OffsetDateTime;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

const BUFFER_SIZE: usize = 8 * 1024 * 1024;

pub fn execute(
    app: &AppHandle,
    request: ZipRequest,
    cancellation: Arc<AtomicBool>,
) -> Result<OperationSummary, String> {
    if matches!(request.compression, CompressionMode::Deflate)
        && !(1..=9).contains(&request.compression_level)
    {
        return Err("Уровень сжатия DEFLATE должен быть от 1 до 9.".to_owned());
    }

    let started_at = Instant::now();
    let plan = build_plan(&request.source_paths, &cancellation)?;
    let output = resolve_output_file(&request.output_path)?;
    ensure_output_outside_sources(&plan, &output)?;
    preflight_space(&plan, &output, request.compression)?;

    let parent = output.parent().ok_or_else(|| "У ZIP-файла отсутствует папка назначения.".to_owned())?;
    let temporary = NamedTempFile::new_in(parent)
        .map_err(|error| format!("Не удалось создать временный ZIP рядом с результатом: {error}"))?;
    let file = temporary
        .reopen()
        .map_err(|error| format!("Не удалось открыть временный ZIP: {error}"))?;
    let mut writer = ZipWriter::new(file);
    // No product name, timestamp, comment or application-specific manifest is added.
    writer.set_comment("");

    let method = match request.compression {
        CompressionMode::Store => CompressionMethod::Stored,
        CompressionMode::Deflate => CompressionMethod::Deflated,
    };
    let level = match request.compression {
        CompressionMode::Store => None,
        CompressionMode::Deflate => Some(request.compression_level as i64),
    };

    let mut bytes_done = 0_u64;
    let mut files_done = 0_usize;
    let mut directories_done = 0_usize;
    let mut buffer = vec![0_u8; BUFFER_SIZE];

    for item in &plan.items {
        check_cancelled(&cancellation)?;
        let entry_name = archive_entry_name(&item.relative, item.is_directory)?;
        let (modified, unix_modified) = zip_timestamp(item.modified)?;
        let options = SimpleFileOptions::default()
            .compression_method(method)
            .compression_level(level)
            .last_modified_time(modified)
            .large_file(item.size >= u32::MAX as u64)
            .with_extended_timestamp(Some(unix_modified), None, None)
            .map_err(|error| format!("Не удалось добавить точную временную метку ZIP: {error}"))?;

        if item.is_directory {
            writer
                .add_directory(entry_name, options)
                .map_err(|error| format!("Не удалось добавить папку в ZIP: {error}"))?;
            directories_done += 1;
            continue;
        }

        let mut source = File::open(&item.source)
            .map_err(|error| format!("Не удалось открыть {}: {error}", item.source.display()))?;
        let initial_metadata = source
            .metadata()
            .map_err(|error| format!("Не удалось прочитать метаданные {}: {error}", item.source.display()))?;
        if initial_metadata.len() != item.size {
            return Err(format!("Источник изменился после предварительной проверки: {}", item.source.display()));
        }

        writer
            .start_file(entry_name.clone(), options)
            .map_err(|error| format!("Не удалось начать запись элемента {entry_name}: {error}"))?;
        let mut file_bytes = 0_u64;

        loop {
            check_cancelled(&cancellation)?;
            let read = source
                .read(&mut buffer)
                .map_err(|error| format!("Ошибка чтения {}: {error}", item.source.display()))?;
            if read == 0 {
                break;
            }
            writer
                .write_all(&buffer[..read])
                .map_err(|error| format!("Ошибка записи элемента {entry_name} в ZIP: {error}"))?;
            file_bytes = file_bytes
                .checked_add(read as u64)
                .ok_or_else(|| "Счётчик размера ZIP переполнен.".to_owned())?;
            emit_progress(
                app,
                &request.operation_id,
                "running",
                bytes_done.saturating_add(file_bytes),
                plan.total_bytes,
                Some(entry_name.clone()),
                files_done,
                plan.file_count,
                started_at,
            );
        }

        let final_metadata = source
            .metadata()
            .map_err(|error| format!("Не удалось повторно проверить {}: {error}", item.source.display()))?;
        if file_bytes != item.size
            || final_metadata.len() != initial_metadata.len()
            || final_metadata.modified().ok() != initial_metadata.modified().ok()
        {
            return Err(format!("Источник изменялся во время архивации: {}", item.source.display()));
        }
        bytes_done = bytes_done.saturating_add(file_bytes);
        files_done += 1;
    }

    check_cancelled(&cancellation)?;
    let finished_file = writer
        .finish()
        .map_err(|error| format!("Не удалось завершить ZIP-каталог: {error}"))?;
    finished_file
        .sync_all()
        .map_err(|error| format!("Не удалось синхронизировать ZIP: {error}"))?;
    drop(finished_file);

    // Read the complete archive back. zip-rs verifies per-entry CRC while the
    // compressed stream is consumed; a corrupt/truncated archive is never published.
    verify_archive(temporary.path(), &cancellation)?;
    let archive_sha256 = hash_path(temporary.path(), &cancellation)?;
    // Do not publish if cancellation was requested during the potentially long
    // CRC/read-back or SHA-256 verification pass.
    check_cancelled(&cancellation)?;
    temporary
        .persist_noclobber(&output)
        .map_err(|error| format!("Не удалось опубликовать ZIP без перезаписи: {error}"))?;

    emit_progress(
        app,
        &request.operation_id,
        "completed",
        plan.total_bytes,
        plan.total_bytes,
        None,
        files_done,
        plan.file_count,
        started_at,
    );

    Ok(OperationSummary {
        operation_id: request.operation_id,
        output_paths: vec![output.to_string_lossy().into_owned()],
        files_processed: files_done,
        directories_processed: directories_done,
        bytes_processed: plan.total_bytes,
        sha256: Some(archive_sha256),
    })
}

fn resolve_output_file(path: &str) -> Result<PathBuf, String> {
    let requested = PathBuf::from(path);
    let file_name = requested
        .file_name()
        .ok_or_else(|| "Не задано имя выходного ZIP-файла.".to_owned())?;
    let file_name_text = file_name
        .to_str()
        .ok_or_else(|| "Имя ZIP-файла не представимо в UTF-8.".to_owned())?;
    crate::operations::plan::validate_relative_path(Path::new(file_name_text))?;
    let extension_is_zip = Path::new(file_name_text)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("zip"));
    if !extension_is_zip {
        return Err("Для операции создания ZIP укажи имя файла с расширением .zip".to_owned());
    }
    let parent = requested
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let canonical_parent = fs::canonicalize(parent)
        .map_err(|error| format!("Папка назначения недоступна: {error}"))?;
    if !canonical_parent.is_dir() {
        return Err("Папка назначения не является каталогом.".to_owned());
    }
    let output = canonical_parent.join(file_name);
    if output.exists() {
        return Err(format!("Выходной файл уже существует; перезапись запрещена: {}", output.display()));
    }
    Ok(output)
}

fn preflight_space(
    plan: &crate::operations::plan::FilePlan,
    output: &Path,
    compression: CompressionMode,
) -> Result<(), String> {
    let parent = output.parent().ok_or_else(|| "У результата отсутствует папка назначения.".to_owned())?;
    // The compressed stream can be slightly larger than incompressible input.
    // Reserve 1% for DEFLATE expansion, at least 1 MiB for ZIP structures and
    // 4 KiB per item. This is a conservative preflight estimate, not a reservation:
    // the filesystem can still run out of space while the operation is running.
    let deflate_margin = match compression {
        CompressionMode::Store => 0,
        CompressionMode::Deflate => (plan.total_bytes / 100).max(1024 * 1024),
    };
    let required = plan
        .total_bytes
        .checked_add(deflate_margin)
        .and_then(|value| value.checked_add(1024 * 1024))
        .and_then(|value| value.checked_add((plan.items.len() as u64).saturating_mul(4096)))
        .ok_or_else(|| "Оценка требуемого места превысила диапазон u64.".to_owned())?;
    let available = fs2::available_space(parent)
        .map_err(|error| format!("Не удалось проверить свободное место: {error}"))?;
    if available < required {
        return Err(format!(
            "Недостаточно места для ZIP. Доступно: {available} байт; консервативная оценка: {required} байт.",
        ));
    }
    Ok(())
}

fn zip_timestamp(modified: Option<std::time::SystemTime>) -> Result<(DateTime, u32), String> {
    let Some(system_time) = modified else {
        return Err("Операционная система не предоставила дату изменения источника.".to_owned());
    };
    let file_time = FileTime::from_system_time(system_time);
    let unix_seconds = file_time.unix_seconds();
    let extended_seconds = u32::try_from(unix_seconds).map_err(|_| {
        "ZIP Extended Timestamp поддерживает Unix-время только в диапазоне 1970–2106; исходную дату нельзя сохранить без потери.".to_owned()
    })?;
    let offset = OffsetDateTime::from_unix_timestamp(unix_seconds)
        .map_err(|error| format!("Не удалось преобразовать дату файла: {error}"))?;
    // DOS time is a compatibility fallback (2-second precision, 1980–2107).
    // The Extended Timestamp extra field below preserves mtime to one second
    // for the broader 1970–2106 range supported by that ZIP field.
    let dos_time = DateTime::try_from(offset).unwrap_or(DateTime::DEFAULT);
    Ok((dos_time, extended_seconds))
}

fn verify_archive(path: &Path, cancellation: &AtomicBool) -> Result<(), String> {
    let file = File::open(path)
        .map_err(|error| format!("Не удалось повторно открыть временный ZIP: {error}"))?;
    let mut archive = ZipArchive::new(file)
        .map_err(|error| format!("Созданный ZIP не прошёл проверку структуры: {error}"))?;
    let mut sink = std::io::sink();
    let mut buffer = vec![0_u8; BUFFER_SIZE];
    let count = archive.len();

    for index in 0..count {
        check_cancelled(cancellation)?;
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Не удалось проверить ZIP-запись #{index}: {error}"))?;
        if !entry.is_dir() {
            loop {
                check_cancelled(cancellation)?;
                let read = entry
                    .read(&mut buffer)
                    .map_err(|error| format!("Проверка CRC/потока ZIP-записи #{index} не прошла: {error}"))?;
                if read == 0 {
                    break;
                }
                sink.write_all(&buffer[..read])
                    .map_err(|error| format!("Не удалось обработать проверочный поток ZIP-записи #{index}: {error}"))?;
            }
        }
    }
    Ok(())
}

fn hash_path(path: &Path, cancellation: &AtomicBool) -> Result<String, String> {
    let mut file = File::open(path)
        .map_err(|error| format!("Не удалось открыть ZIP для SHA-256: {error}"))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; BUFFER_SIZE];
    loop {
        check_cancelled(cancellation)?;
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("Не удалось вычислить SHA-256 ZIP: {error}"))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

#[cfg(test)]
mod tests {
    use super::zip_timestamp;
    use std::time::{Duration, UNIX_EPOCH};
    use zip::DateTime;

    #[test]
    fn zip_timestamp_uses_extended_field_range_for_pre_dos_dates() {
        let source_time = UNIX_EPOCH + Duration::from_secs(12_345);
        let (dos, extended) = zip_timestamp(Some(source_time)).expect("timestamp");
        assert_eq!(dos, DateTime::DEFAULT);
        assert_eq!(extended, 12_345);
    }

    #[test]
    fn zip_timestamp_rejects_dates_not_representable_by_extended_timestamp() {
        let source_time = UNIX_EPOCH - Duration::from_secs(1);
        assert!(zip_timestamp(Some(source_time)).is_err());
        assert!(zip_timestamp(None).is_err());
    }
}
