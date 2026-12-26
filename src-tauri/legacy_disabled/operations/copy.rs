use crate::models::{CopyRequest, OperationSummary};
use crate::operations::plan::{build_plan, check_cancelled, ensure_output_outside_sources, FilePlan};
use crate::operations::progress::emit_progress;
use filetime::{set_file_mtime, FileTime};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use tauri::AppHandle;
use tempfile::NamedTempFile;

const BUFFER_SIZE: usize = 8 * 1024 * 1024;

pub fn execute(
    app: &AppHandle,
    request: CopyRequest,
    cancellation: Arc<AtomicBool>,
) -> Result<OperationSummary, String> {
    let started_at = Instant::now();
    let plan = build_plan(&request.source_paths, &cancellation)?;
    let destination = canonical_destination(&request.destination_directory)?;
    ensure_output_outside_sources(&plan, &destination)?;
    preflight_destination(&plan, &destination)?;

    let mut bytes_done = 0_u64;
    let mut files_done = 0_usize;
    let mut output_paths = Vec::new();
    let mut created_directories = HashSet::new();

    // Create only validated normal directory components. Never follow a symlink
    // found in the destination tree. Track only directories created by this task:
    // timestamps of pre-existing destination directories must not be overwritten.
    for item in plan.items.iter().filter(|item| item.is_directory) {
        check_cancelled(&cancellation)?;
        let target = safe_join(&destination, &item.relative)?;
        created_directories.extend(ensure_directory_tree(&destination, &target)?);
    }

    for item in plan.items.iter().filter(|item| !item.is_directory) {
        check_cancelled(&cancellation)?;
        let target = safe_join(&destination, &item.relative)?;
        let parent = target
            .parent()
            .ok_or_else(|| format!("Не удалось определить каталог результата: {}", target.display()))?;
        created_directories.extend(ensure_directory_tree(&destination, parent)?);

        atomic_copy_file(
            &item.source,
            &target,
            item.size,
            item.modified,
            &cancellation,
            |copied| {
                let overall = bytes_done.saturating_add(copied);
                emit_progress(
                    app,
                    &request.operation_id,
                    "running",
                    overall,
                    plan.total_bytes,
                    Some(item.relative.to_string_lossy().into_owned()),
                    files_done,
                    plan.file_count,
                    started_at,
                );
            },
        )?;

        bytes_done = bytes_done.saturating_add(item.size);
        files_done += 1;
        output_paths.push(target.to_string_lossy().into_owned());
        emit_progress(
            app,
            &request.operation_id,
            "running",
            bytes_done,
            plan.total_bytes,
            Some(item.relative.to_string_lossy().into_owned()),
            files_done,
            plan.file_count,
            started_at,
        );
    }

    // Directory mtimes are applied after all child writes, because creating files
    // changes parent-directory timestamps. Apply deepest directories first.
    for item in plan.items.iter().rev().filter(|item| item.is_directory) {
        check_cancelled(&cancellation)?;
        let target = safe_join(&destination, &item.relative)?;
        if created_directories.contains(&target) {
            if let Some(time) = item.modified {
                set_file_mtime(&target, FileTime::from_system_time(time))
                    .map_err(|error| format!("Не удалось сохранить дату папки {}: {error}", item.source.display()))?;
            }
        }
    }

    check_cancelled(&cancellation)?;
    emit_progress(
        app,
        &request.operation_id,
        "completed",
        bytes_done,
        plan.total_bytes,
        None,
        files_done,
        plan.file_count,
        started_at,
    );

    Ok(OperationSummary {
        operation_id: request.operation_id,
        output_paths,
        files_processed: plan.file_count,
        directories_processed: plan.directory_count,
        bytes_processed: bytes_done,
        sha256: None,
    })
}

fn canonical_destination(path: &str) -> Result<PathBuf, String> {
    let requested = PathBuf::from(path);
    let metadata = fs::symlink_metadata(&requested)
        .map_err(|error| format!("Не удалось проверить папку назначения {}: {error}", requested.display()))?;
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err("Папка назначения должна быть существующим обычным каталогом, не символической ссылкой.".to_owned());
    }
    fs::canonicalize(&requested)
        .map_err(|error| format!("Не удалось разрешить папку назначения: {error}"))
}

fn preflight_destination(plan: &FilePlan, destination: &Path) -> Result<(), String> {
    let required = plan
        .total_bytes
        .checked_add((plan.items.len() as u64).saturating_mul(4096))
        .ok_or_else(|| "Оценка требуемого места превысила диапазон u64.".to_owned())?;
    let available = fs2::available_space(destination)
        .map_err(|error| format!("Не удалось проверить свободное место: {error}"))?;
    if available < required {
        return Err(format!(
            "Недостаточно места для операции. Доступно: {available} байт; предварительно требуется: {required} байт.",
        ));
    }

    let mut seen_files = HashSet::new();
    for item in &plan.items {
        let target = safe_join(destination, &item.relative)?;
        let key = collision_key(&item.relative)?;
        if !seen_files.insert(key) {
            return Err(format!("Конфликт имён результата: {}", item.relative.display()));
        }
        if item.is_directory {
            if target.exists() && !target.is_dir() {
                return Err(format!("На месте папки уже существует файл: {}", target.display()));
            }
        } else if target.exists() {
            return Err(format!("Файл результата уже существует; перезапись запрещена: {}", target.display()));
        }
    }
    Ok(())
}

fn safe_join(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    if relative.is_absolute() {
        return Err("Абсолютный относительный путь запрещён.".to_owned());
    }
    let mut result = root.to_path_buf();
    for component in relative.components() {
        match component {
            Component::Normal(value) => result.push(value),
            _ => return Err(format!("Небезопасный путь назначения: {}", relative.display())),
        }
    }
    Ok(result)
}

fn ensure_directory_tree(root: &Path, target: &Path) -> Result<Vec<PathBuf>, String> {
    let relative = target
        .strip_prefix(root)
        .map_err(|_| "Путь папки результата вышел за пределы назначения.".to_owned())?;
    let mut current = root.to_path_buf();
    let mut created = Vec::new();

    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err("В пути назначения обнаружен недопустимый компонент.".to_owned());
        };
        current.push(name);
        match fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() || !metadata.is_dir() {
                    return Err(format!("Путь назначения содержит ссылку или не-каталог: {}", current.display()));
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir(&current)
                    .map_err(|create_error| format!("Не удалось создать папку {}: {create_error}", current.display()))?;
                created.push(current.clone());
            }
            Err(error) => return Err(format!("Не удалось проверить папку {}: {error}", current.display())),
        }
    }
    Ok(created)
}

fn atomic_copy_file<F>(
    source: &Path,
    target: &Path,
    expected_size: u64,
    modified: Option<std::time::SystemTime>,
    cancellation: &AtomicBool,
    mut on_progress: F,
) -> Result<(), String>
where
    F: FnMut(u64),
{
    if target.exists() {
        return Err(format!("Файл результата появился до записи; перезапись запрещена: {}", target.display()));
    }

    let mut input = File::open(source)
        .map_err(|error| format!("Не удалось открыть источник {}: {error}", source.display()))?;
    let initial_metadata = input
        .metadata()
        .map_err(|error| format!("Не удалось проверить источник {}: {error}", source.display()))?;
    if initial_metadata.len() != expected_size {
        return Err(format!("Источник изменился после предварительной проверки: {}", source.display()));
    }

    let parent = target.parent().ok_or_else(|| "У результата отсутствует родительский каталог.".to_owned())?;
    let mut temporary = NamedTempFile::new_in(parent)
        .map_err(|error| format!("Не удалось создать временный файл рядом с результатом: {error}"))?;

    let mut source_hasher = Sha256::new();
    let mut buffer = vec![0_u8; BUFFER_SIZE];
    let mut copied = 0_u64;

    loop {
        check_cancelled(cancellation)?;
        let read = input
            .read(&mut buffer)
            .map_err(|error| format!("Ошибка чтения {}: {error}", source.display()))?;
        if read == 0 {
            break;
        }
        temporary
            .write_all(&buffer[..read])
            .map_err(|error| format!("Ошибка записи временного файла для {}: {error}", target.display()))?;
        source_hasher.update(&buffer[..read]);
        copied = copied
            .checked_add(read as u64)
            .ok_or_else(|| "Счётчик обработанных байтов переполнен.".to_owned())?;
        on_progress(copied);
    }

    if copied != expected_size {
        return Err(format!("Размер источника изменился во время копирования: {}", source.display()));
    }
    let final_metadata = input
        .metadata()
        .map_err(|error| format!("Не удалось повторно проверить источник {}: {error}", source.display()))?;
    if final_metadata.len() != initial_metadata.len()
        || final_metadata.modified().ok() != initial_metadata.modified().ok()
    {
        return Err(format!("Источник изменялся во время копирования: {}", source.display()));
    }

    temporary
        .flush()
        .map_err(|error| format!("Не удалось сбросить буфер результата: {error}"))?;

    // Read back the staged bytes before publishing the destination name.
    let expected_digest = source_hasher.finalize();
    let mut staged = temporary
        .reopen()
        .map_err(|error| format!("Не удалось повторно открыть временный результат: {error}"))?;
    staged
        .seek(SeekFrom::Start(0))
        .map_err(|error| format!("Не удалось перемотать временный результат: {error}"))?;
    let mut staged_hasher = Sha256::new();
    loop {
        check_cancelled(cancellation)?;
        let read = staged
            .read(&mut buffer)
            .map_err(|error| format!("Не удалось проверить временный результат: {error}"))?;
        if read == 0 {
            break;
        }
        staged_hasher.update(&buffer[..read]);
    }
    if staged_hasher.finalize().as_slice() != expected_digest.as_slice() {
        return Err(format!("Контрольная сумма временного результата не совпала: {}", target.display()));
    }

    if let Some(time) = modified {
        set_file_mtime(temporary.path(), FileTime::from_system_time(time))
            .map_err(|error| format!("Не удалось сохранить дату файла {}: {error}", source.display()))?;
    }
    temporary
        .as_file()
        .sync_all()
        .map_err(|error| format!("Не удалось синхронизировать временный файл: {error}"))?;

    // A cancellation arriving during the read-back verification must still win
    // before the destination name becomes visible.
    check_cancelled(cancellation)?;
    temporary
        .persist_noclobber(target)
        .map_err(|error| format!("Не удалось атомарно опубликовать {} без перезаписи: {error}", target.display()))?;

    Ok(())
}

fn collision_key(path: &Path) -> Result<String, String> {
    let value = path
        .to_str()
        .ok_or_else(|| format!("Имя не представимо в UTF-8: {}", path.display()))?
        .replace('\\', "/");
    #[cfg(windows)]
    {
        Ok(value.to_lowercase())
    }
    #[cfg(not(windows))]
    {
        Ok(value)
    }
}
