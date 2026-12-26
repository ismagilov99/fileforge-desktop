use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct PlannedItem {
    pub source: PathBuf,
    pub relative: PathBuf,
    pub is_directory: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

#[derive(Debug, Clone)]
pub struct FilePlan {
    pub items: Vec<PlannedItem>,
    pub roots: Vec<PathBuf>,
    pub total_bytes: u64,
    pub file_count: usize,
    pub directory_count: usize,
}

pub fn build_plan(source_paths: &[String], cancellation: &AtomicBool) -> Result<FilePlan, String> {
    if source_paths.is_empty() {
        return Err("Не выбраны файлы или папки.".to_owned());
    }

    let mut plan = FilePlan {
        items: Vec::new(),
        roots: Vec::new(),
        total_bytes: 0,
        file_count: 0,
        directory_count: 0,
    };
    let mut names = HashSet::new();

    // Input order is the canonical user order. Each selected folder is traversed
    // in deterministic lexical order; no parallel enumeration may reorder entries.
    for raw_path in source_paths {
        check_cancelled(cancellation)?;
        let requested = PathBuf::from(raw_path);
        let link_metadata = fs::symlink_metadata(&requested)
            .map_err(|error| format!("Не удалось прочитать {}: {error}", requested.display()))?;
        if link_metadata.file_type().is_symlink() {
            return Err(format!("Символическая ссылка не принимается как источник: {}", requested.display()));
        }

        let canonical = fs::canonicalize(&requested)
            .map_err(|error| format!("Не удалось разрешить путь {}: {error}", requested.display()))?;
        let file_name = canonical
            .file_name()
            .ok_or_else(|| format!("Не удалось определить имя источника: {}", canonical.display()))?;
        let relative = PathBuf::from(file_name);
        plan.roots.push(canonical.clone());
        collect_node(&canonical, relative, &mut plan, &mut names, cancellation)?;
    }

    if plan.items.is_empty() {
        return Err("Выбранные источники не содержат файлов или папок.".to_owned());
    }

    validate_file_directory_conflicts(&plan)?;
    Ok(plan)
}

/// Rejects trees that cannot be represented consistently by common Windows
/// filesystems and archive extractors (for example a file `docs` plus
/// `docs/readme.txt`). This is checked on every host so archives remain portable.
fn validate_file_directory_conflicts(plan: &FilePlan) -> Result<(), String> {
    let file_keys = plan
        .items
        .iter()
        .filter(|item| !item.is_directory)
        .map(|item| collision_key(&item.relative))
        .collect::<Result<std::collections::BTreeSet<_>, _>>()?;

    for item in &plan.items {
        let key = collision_key(&item.relative)?;
        let mut ancestor = item.relative.parent();
        while let Some(path) = ancestor {
            if !path.as_os_str().is_empty() && file_keys.contains(&collision_key(path)?) {
                return Err(format!(
                    "Конфликт структуры: файл является родительской папкой другого элемента ({})",
                    item.relative.display()
                ));
            }
            ancestor = path.parent();
        }

        if !item.is_directory {
            let prefix = format!("{key}/");
            if file_keys
                .range(prefix.clone()..)
                .next()
                .is_some_and(|candidate| candidate.starts_with(&prefix))
            {
                return Err(format!(
                    "Конфликт структуры: файл одновременно используется как папка ({})",
                    item.relative.display()
                ));
            }
        }
    }
    Ok(())
}

fn collect_node(
    source: &Path,
    relative: PathBuf,
    plan: &mut FilePlan,
    names: &mut HashSet<String>,
    cancellation: &AtomicBool,
) -> Result<(), String> {
    check_cancelled(cancellation)?;
    validate_relative_path(&relative)?;

    let metadata = fs::symlink_metadata(source)
        .map_err(|error| format!("Не удалось прочитать метаданные {}: {error}", source.display()))?;

    if metadata.file_type().is_symlink() {
        return Err(format!("Внутри выбранного дерева обнаружена символическая ссылка: {}", source.display()));
    }

    let relative_key = collision_key(&relative)?;
    if !names.insert(relative_key) {
        return Err(format!("В выбранных источниках повторяется путь: {}", relative.display()));
    }

    if metadata.is_dir() {
        plan.directory_count += 1;
        plan.items.push(PlannedItem {
            source: source.to_path_buf(),
            relative: relative.clone(),
            is_directory: true,
            size: 0,
            modified: metadata.modified().ok(),
        });

        let mut children = fs::read_dir(source)
            .map_err(|error| format!("Не удалось прочитать папку {}: {error}", source.display()))?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| format!("Не удалось перечислить папку {}: {error}", source.display()))?;
        children.sort_by(|left, right| left.file_name().cmp(&right.file_name()));

        for child in children {
            check_cancelled(cancellation)?;
            let child_name = child
                .file_name()
                .ok_or_else(|| format!("У элемента отсутствует имя: {}", child.display()))?;
            collect_node(&child, relative.join(child_name), plan, names, cancellation)?;
        }
    } else if metadata.is_file() {
        plan.file_count += 1;
        plan.total_bytes = plan
            .total_bytes
            .checked_add(metadata.len())
            .ok_or_else(|| "Общий размер выбранных данных превышает диапазон u64.".to_owned())?;
        plan.items.push(PlannedItem {
            source: source.to_path_buf(),
            relative,
            is_directory: false,
            size: metadata.len(),
            modified: metadata.modified().ok(),
        });
    } else {
        return Err(format!("Специальные файловые объекты не поддерживаются: {}", source.display()));
    }

    Ok(())
}

pub fn validate_relative_path(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() || path.is_absolute() {
        return Err("Обнаружен пустой или абсолютный относительный путь.".to_owned());
    }

    for component in path.components() {
        match component {
            Component::Normal(value) => {
                let text = value
                    .to_str()
                    .ok_or_else(|| format!("Имя не может быть безопасно представлено в UTF-8: {}", path.display()))?;
                if text.is_empty() || text.chars().any(|character| character.is_control()) {
                    return Err(format!("Имя содержит недопустимые управляющие символы: {}", path.display()));
                }
                validate_portable_component(text, path)?;
            }
            _ => return Err(format!("Недопустимый компонент относительного пути: {}", path.display())),
        }
    }

    Ok(())
}


/// Applies Windows filename rules on every platform because FileForge archives
/// are expected to move between Windows, Android and other operating systems.
fn validate_portable_component(value: &str, full_path: &Path) -> Result<(), String> {
    if value.chars().any(|character| matches!(character, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')) {
        return Err(format!("Имя несовместимо с Windows-файловой системой: {}", full_path.display()));
    }
    if value.ends_with('.') || value.ends_with(' ') {
        return Err(format!("Имя не должно заканчиваться точкой или пробелом: {}", full_path.display()));
    }

    let device_stem = value
        .split('.')
        .next()
        .unwrap_or(value)
        .trim_end_matches(|character| character == ' ' || character == '.')
        .to_ascii_uppercase();
    let reserved = matches!(
        device_stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (device_stem.len() == 4
        && (device_stem.starts_with("COM") || device_stem.starts_with("LPT"))
        && device_stem.as_bytes()[3].is_ascii_digit()
        && device_stem.as_bytes()[3] != b'0');

    if reserved {
        return Err(format!("Имя совпадает с зарезервированным устройством Windows: {}", full_path.display()));
    }
    Ok(())
}

pub fn archive_entry_name(path: &Path, is_directory: bool) -> Result<String, String> {
    validate_relative_path(path)?;
    let mut parts = Vec::new();
    for component in path.components() {
        let Component::Normal(value) = component else {
            return Err(format!("Недопустимый путь внутри архива: {}", path.display()));
        };
        parts.push(
            value
                .to_str()
                .ok_or_else(|| format!("Имя не кодируется в UTF-8: {}", path.display()))?,
        );
    }
    let mut name = parts.join("/");
    if is_directory {
        name.push('/');
    }
    Ok(name)
}

pub fn ensure_output_outside_sources(plan: &FilePlan, output: &Path) -> Result<(), String> {
    for root in &plan.roots {
        if output == root || output.starts_with(root) {
            return Err("Результат нельзя сохранять внутрь выбранного источника: это может включить сам результат в обработку.".to_owned());
        }
    }
    Ok(())
}

fn collision_key(path: &Path) -> Result<String, String> {
    let name = path
        .to_str()
        .ok_or_else(|| format!("Путь не кодируется в UTF-8: {}", path.display()))?
        .replace('\\', "/");

    // Portability rule: archives and copied trees must not contain names that
    // collide on a case-insensitive destination (notably default Windows NTFS).
    // This is intentionally conservative on case-sensitive hosts.
    Ok(name.to_lowercase())
}

pub fn check_cancelled(cancellation: &AtomicBool) -> Result<(), String> {
    if cancellation.load(Ordering::Acquire) {
        Err("Операция отменена пользователем.".to_owned())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{archive_entry_name, build_plan, collision_key, validate_file_directory_conflicts, FilePlan, PlannedItem};
    use std::fs;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn preserves_selected_source_order_and_sorts_folder_children() {
        let temp = tempfile::tempdir().expect("tempdir");
        let folder = temp.path().join("folder");
        fs::create_dir_all(&folder).expect("create folder");
        fs::write(folder.join("z.txt"), b"z").expect("write z");
        fs::write(folder.join("a.txt"), b"a").expect("write a");
        let second = temp.path().join("second.txt");
        fs::write(&second, b"2").expect("write second");

        let plan = build_plan(
            &vec![folder.to_string_lossy().into_owned(), second.to_string_lossy().into_owned()],
            &AtomicBool::new(false),
        )
        .expect("plan");

        let names = plan
            .items
            .iter()
            .filter(|item| !item.is_directory)
            .map(|item| item.relative.to_string_lossy().replace('\\', "/"))
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["folder/a.txt", "folder/z.txt", "second.txt"]);
    }

    #[test]
    fn collision_keys_are_portable_across_case_sensitive_hosts() {
        let upper = collision_key(std::path::Path::new("Folder/FILE.txt")).unwrap();
        let lower = collision_key(std::path::Path::new("folder/file.TXT")).unwrap();
        assert_eq!(upper, lower);
    }

    #[test]
    fn rejects_file_directory_prefix_conflicts() {
        // Construct an adversarial virtual tree: this shape cannot exist on one
        // local filesystem, but can arrive from multiple archive/source roots.
        let plan = FilePlan {
            items: vec![
                PlannedItem {
                    source: std::path::PathBuf::from("source/docs"),
                    relative: std::path::PathBuf::from("docs"),
                    is_directory: false,
                    size: 4,
                    modified: None,
                },
                PlannedItem {
                    source: std::path::PathBuf::from("source/readme"),
                    relative: std::path::PathBuf::from("docs/readme.txt"),
                    is_directory: false,
                    size: 4,
                    modified: None,
                },
            ],
            roots: vec![],
            total_bytes: 8,
            file_count: 2,
            directory_count: 0,
        };
        assert!(validate_file_directory_conflicts(&plan).is_err());
    }

    #[test]
    fn archive_entry_names_are_relative_and_normalized() {
        assert_eq!(archive_entry_name(std::path::Path::new("folder/file.txt"), false).unwrap(), "folder/file.txt");
        assert!(archive_entry_name(std::path::Path::new("../escape.txt"), false).is_err());
        assert!(archive_entry_name(std::path::Path::new("/absolute.txt"), false).is_err());
    }

    #[test]
    fn rejects_windows_reserved_and_ambiguous_names_on_all_platforms() {
        assert!(archive_entry_name(std::path::Path::new("CON.txt"), false).is_err());
        assert!(archive_entry_name(std::path::Path::new("folder/name:stream"), false).is_err());
        assert!(archive_entry_name(std::path::Path::new("folder/trailing."), false).is_err());
        assert!(archive_entry_name(std::path::Path::new("folder/normal.txt"), false).is_ok());
    }
}
