//! ff-core — переносимое ядро FileForge.
//! Публикация атомарна по no-clobber контракту; shred — только best-effort.
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub(crate) mod platform;

pub fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

fn io_err(e: serde_json::Error) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, e)
}

#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0000_0400;
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

/// Идентичность файла через стабильный Win32 API.
/// MetadataExt::{volume_serial_number,file_index,number_of_links} остаются
/// unstable (rust issue #63010) и не используются.
#[cfg(windows)]
fn win_file_info(
    file: &File,
) -> io::Result<windows_sys::Win32::Storage::FileSystem::BY_HANDLE_FILE_INFORMATION> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::HANDLE;
    use windows_sys::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION,
    };
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { core::mem::zeroed() };
    if unsafe { GetFileInformationByHandle(file.as_raw_handle() as HANDLE, &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info)
}

#[cfg(windows)]
fn open_verify_handle(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
}

/// Открытый handle должен быть обычным файлом без reparse/hardlink, и путь
/// после открытия обязан указывать на тот же объект (volume + file index).
#[cfg(windows)]
fn assert_windows_handle_matches_path(path: &Path, file: &File) -> io::Result<()> {
    use std::os::windows::fs::MetadataExt;
    let info = win_file_info(file)?;
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0 || info.nNumberOfLinks != 1 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "file is a reparse point or has hard links",
        ));
    }
    let after = fs::symlink_metadata(path)?;
    if !after.is_file() || after.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "path type/reparse attribute changed after opening",
        ));
    }
    let verify = open_verify_handle(path)?;
    let vinfo = win_file_info(&verify)?;
    if vinfo.dwVolumeSerialNumber != info.dwVolumeSerialNumber
        || vinfo.nFileIndexHigh != info.nFileIndexHigh
        || vinfo.nFileIndexLow != info.nFileIndexLow
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "path identity changed while opening",
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn secure_private_directory(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
    let before = fs::symlink_metadata(path)?;
    if before.file_type().is_symlink() || !before.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "expected a real directory",
        ));
    }
    let mut options = OpenOptions::new();
    options
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC);
    let directory = options.open(path)?;
    let opened = directory.metadata()?;
    let after = fs::symlink_metadata(path)?;
    let uid = unsafe { libc::geteuid() };
    if opened.uid() != uid
        || before.dev() != opened.dev()
        || before.ino() != opened.ino()
        || after.file_type().is_symlink()
        || after.dev() != opened.dev()
        || after.ino() != opened.ino()
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "directory owner/identity changed while securing it",
        ));
    }
    directory.set_permissions(fs::Permissions::from_mode(0o700))?;
    if directory.metadata()?.permissions().mode() & 0o077 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "directory could not be restricted to owner-only access",
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn verify_private_directory(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
    let before = fs::symlink_metadata(path)?;
    if before.file_type().is_symlink() || !before.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "expected a real directory",
        ));
    }
    let mut options = OpenOptions::new();
    options
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC);
    let directory = options.open(path)?;
    let opened = directory.metadata()?;
    let after = fs::symlink_metadata(path)?;
    let uid = unsafe { libc::geteuid() };
    if opened.uid() != uid
        || before.dev() != opened.dev()
        || before.ino() != opened.ino()
        || after.file_type().is_symlink()
        || after.dev() != opened.dev()
        || after.ino() != opened.ino()
        || opened.permissions().mode() & 0o077 != 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "existing staging directory is not private or changed identity",
        ));
    }
    Ok(())
}

pub mod sanitize {
    fn clean_segment(input: &str) -> String {
        let mut out: String = input
            .chars()
            .map(|c| {
                if ":*?\"<>|".contains(c) || c == '/' || c == '\\' || c.is_control() {
                    '_'
                } else {
                    c
                }
            })
            .collect();
        while out.ends_with('.') || out.ends_with(' ') {
            out.pop();
        }
        let base = out
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end_matches([' ', '.'])
            .trim()
            .to_ascii_uppercase();
        let reserved = matches!(
            base.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        ) || (base.len() == 4
            && (base.starts_with("COM") || base.starts_with("LPT"))
            && base.as_bytes()[3].is_ascii_digit()
            && base.as_bytes()[3] != b'0')
            || (base.chars().count() == 4
                && (base.starts_with("COM") || base.starts_with("LPT"))
                && matches!(base.chars().nth(3), Some('¹' | '²' | '³')));
        if reserved {
            out.insert(0, '_');
        }
        // Лимит имени Windows считается в UTF-16 code units, не в Rust chars.
        let mut bounded = String::new();
        let mut utf16_units = 0usize;
        for ch in out.chars() {
            let units = ch.len_utf16();
            if utf16_units + units > 180 {
                break;
            }
            bounded.push(ch);
            utf16_units += units;
        }
        while bounded.ends_with('.') || bounded.ends_with(' ') {
            bounded.pop();
        }
        if bounded.is_empty() {
            "unnamed".to_string()
        } else {
            bounded
        }
    }

    /// Относительный путь архива; результат всё равно разрешать только под
    /// доверенным extraction root.
    pub fn safe_name(input: &str) -> String {
        input
            .replace('\\', "/")
            .split('/')
            .filter(|part| !part.is_empty() && *part != "." && *part != "..")
            .map(clean_segment)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    }

    /// Имя для Save Dialog: только basename, никогда относительный путь.
    pub fn safe_filename(input: &str) -> String {
        let normalized = input.replace('\\', "/");
        let basename = normalized
            .rsplit('/')
            .find(|part| !part.is_empty() && *part != "." && *part != "..")
            .unwrap_or("");
        let cleaned = clean_segment(basename);
        if cleaned.is_empty() {
            "unnamed".to_string()
        } else {
            cleaned
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn traversal_is_neutralized() {
            assert_eq!(safe_name("../../etc/passwd"), "etc/passwd");
            assert_eq!(safe_name("a\\..\\b"), "a/b");
            assert_eq!(safe_name("C:/x"), "C_/x");
            assert_eq!(safe_name(".."), "");
        }
        #[test]
        fn save_name_is_a_basename_only() {
            assert_eq!(safe_filename("../../folder/report.txt"), "report.txt");
            assert_eq!(safe_filename("C:\\temp\\CON.txt"), "_CON.txt");
            assert_eq!(safe_filename("CONIN$.txt"), "_CONIN$.txt");
            assert_eq!(safe_filename("COM¹.log"), "_COM¹.log");
            assert_eq!(safe_filename("../.."), "unnamed");
            assert!(!safe_filename("a/b\\c.txt").contains('/'));
        }
        #[test]
        fn windows_trailing_dot_and_space_are_removed() {
            assert_eq!(safe_filename("report. "), "report");
            let long = format!("{}.", "a".repeat(179));
            assert_eq!(safe_filename(&long), "a".repeat(179));
            assert!(safe_filename(&"😀".repeat(200)).encode_utf16().count() <= 180);
        }
    }
}

pub mod policy {
    pub const TIMER_MIN: u32 = 5;
    pub const TIMER_MAX: u32 = 2_592_000;
    pub const MIN_SHRED_PASSES: u32 = 1;
    pub const MAX_SHRED_PASSES: u32 = 7;

    #[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum Policy {
        AfterExit,
        Timer,
        AfterExtract,
    }

    pub fn validate_timer(secs: u32) -> Result<u32, String> {
        if !(TIMER_MIN..=TIMER_MAX).contains(&secs) {
            Err(format!(
                "таймер вне диапазона {}..={} с",
                TIMER_MIN, TIMER_MAX
            ))
        } else {
            Ok(secs)
        }
    }

    pub fn validate_passes(passes: u32) -> Result<u32, String> {
        if !(MIN_SHRED_PASSES..=MAX_SHRED_PASSES).contains(&passes) {
            Err(format!(
                "число проходов вне диапазона {}..={}",
                MIN_SHRED_PASSES, MAX_SHRED_PASSES
            ))
        } else {
            Ok(passes)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn timer_bounds() {
            assert!(validate_timer(4).is_err());
            assert!(validate_timer(5).is_ok());
            assert!(validate_timer(TIMER_MAX).is_ok());
            assert!(validate_timer(TIMER_MAX + 1).is_err());
        }
        #[test]
        fn shred_pass_bounds() {
            assert!(validate_passes(0).is_err());
            assert!(validate_passes(1).is_ok());
            assert!(validate_passes(MAX_SHRED_PASSES).is_ok());
            assert!(validate_passes(MAX_SHRED_PASSES + 1).is_err());
        }
    }
}

pub mod journal {
    use super::*;
    use fs2::FileExt;
    use std::collections::HashSet;
    use std::io::BufRead;

    const MAX_RECORD_BYTES: usize = 1024 * 1024;
    const MAX_JOURNAL_BYTES: u64 = 64 * 1024 * 1024;

    #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(tag = "kind", rename_all = "snake_case")]
    pub enum Record {
        Begin {
            id: String,
            target: String,
            stage: String,
            ts: u64,
        },
        Published {
            id: String,
            target: String,
            ts: u64,
        },
        Shred {
            path: String,
            passes: u32,
            ts: u64,
        },
        ShredBegin {
            id: String,
            path: String,
            passes: u32,
            ts: u64,
        },
        ShredComplete {
            id: String,
            path: String,
            passes: u32,
            ts: u64,
        },
        Abort {
            id: String,
            ts: u64,
        },
    }

    pub struct Journal {
        path: PathBuf,
        lock_path: PathBuf,
    }

    impl Journal {
        pub fn open(dir: &Path) -> io::Result<Self> {
            fs::create_dir_all(dir)?;
            let meta = fs::symlink_metadata(dir)?;
            if meta.file_type().is_symlink() || !meta.is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "journal directory must be a real directory",
                ));
            }
            #[cfg(unix)]
            secure_private_directory(dir)?;
            #[cfg(windows)]
            crate::platform::harden_directory(dir)?;
            Ok(Self {
                path: dir.join("journal.jsonl"),
                lock_path: dir.join("journal.lock"),
            })
        }

        fn open_regular(path: &Path, write: bool, append: bool, create: bool) -> io::Result<File> {
            let before = match fs::symlink_metadata(path) {
                Ok(meta) => {
                    if meta.file_type().is_symlink() || !meta.is_file() {
                        return Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            format!("journal entry is not a regular file: {}", path.display()),
                        ));
                    }
                    Some(meta)
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => None,
                Err(error) => return Err(error),
            };
            if before.is_none() && !create {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("journal file not found: {}", path.display()),
                ));
            }
            let mut options = OpenOptions::new();
            options
                .read(true)
                .write(write)
                .append(append)
                .create(create)
                .truncate(false);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options
                    .custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK)
                    .mode(0o600);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.custom_flags(crate::FILE_FLAG_OPEN_REPARSE_POINT);
            }
            let file = options.open(path)?;
            let opened = file.metadata()?;
            if !opened.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "journal handle is not a regular file",
                ));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if opened.nlink() != 1 {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "journal file must not have hard links",
                    ));
                }
                if let Some(old) = &before {
                    if old.dev() != opened.dev() || old.ino() != opened.ino() {
                        return Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            "journal path identity changed while opening",
                        ));
                    }
                }
                let after = fs::symlink_metadata(path)?;
                if after.file_type().is_symlink()
                    || after.dev() != opened.dev()
                    || after.ino() != opened.ino()
                {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "journal path identity changed after opening",
                    ));
                }
            }
            #[cfg(windows)]
            crate::assert_windows_handle_matches_path(path, &file)?;
            Ok(file)
        }

        fn acquire_lock(&self) -> io::Result<File> {
            let lock = Self::open_regular(&self.lock_path, true, false, true)?;
            FileExt::lock_exclusive(&lock)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let opened = lock.metadata()?;
                let current = fs::symlink_metadata(&self.lock_path)?;
                if current.file_type().is_symlink()
                    || opened.dev() != current.dev()
                    || opened.ino() != current.ino()
                {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "journal lock path identity changed",
                    ));
                }
            }
            #[cfg(windows)]
            crate::assert_windows_handle_matches_path(&self.lock_path, &lock)?;
            Ok(lock)
        }

        fn repair_torn_tail_locked(&self) -> io::Result<()> {
            match fs::symlink_metadata(&self.path) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
                Err(error) => return Err(error),
                Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "journal path is not a regular file",
                    ));
                }
                Ok(_) => {}
            }
            let mut file = Self::open_regular(&self.path, true, false, false)?;
            let len = file.metadata()?.len();
            if len == 0 {
                return Ok(());
            }
            file.seek(SeekFrom::End(-1))?;
            let mut last = [0u8; 1];
            file.read_exact(&mut last)?;
            if last[0] == b'\n' {
                return Ok(());
            }
            let mut cursor = len;
            let mut keep = 0u64;
            let mut window = vec![0u8; 4096];
            while cursor > 0 {
                let start = cursor.saturating_sub(window.len() as u64);
                let count = (cursor - start) as usize;
                file.seek(SeekFrom::Start(start))?;
                file.read_exact(&mut window[..count])?;
                if let Some(index) = window[..count].iter().rposition(|b| *b == b'\n') {
                    keep = start + index as u64 + 1;
                    break;
                }
                cursor = start;
            }
            let tail_len = len - keep;
            if tail_len > MAX_RECORD_BYTES as u64 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "unterminated journal tail exceeds 1 MiB; manual recovery required",
                ));
            }
            if tail_len > 0 {
                let mut tail = vec![0u8; tail_len as usize];
                file.seek(SeekFrom::Start(keep))?;
                file.read_exact(&mut tail)?;
                if serde_json::from_slice::<Record>(&tail).is_ok() {
                    file.seek(SeekFrom::End(0))?;
                    file.write_all(b"\n")?;
                    return file.sync_all();
                }
                let parent = self.path.parent().unwrap_or_else(|| Path::new("."));
                let quarantine = parent.join(format!(
                    "journal.torn-{}-{}.bin",
                    std::process::id(),
                    now_nanos()
                ));
                let mut quarantine_options = OpenOptions::new();
                quarantine_options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    quarantine_options.mode(0o600);
                }
                let mut q = quarantine_options.open(&quarantine)?;
                q.write_all(&tail)?;
                q.sync_all()?;
                #[cfg(unix)]
                File::open(parent)?.sync_all()?;
            }
            file.set_len(keep)?;
            file.sync_all()
        }

        fn read_all_locked(&self) -> io::Result<Vec<Record>> {
            self.repair_torn_tail_locked()?;
            let journal_meta = match fs::symlink_metadata(&self.path) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
                Err(error) => return Err(error),
                Ok(meta) if meta.file_type().is_symlink() || !meta.is_file() => {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "journal path is not a regular file",
                    ));
                }
                Ok(meta) => meta,
            };
            if journal_meta.len() > MAX_JOURNAL_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "journal exceeds 64 MiB; archive/compact before reading",
                ));
            }
            let file = Self::open_regular(&self.path, false, false, false)?;
            let mut reader = std::io::BufReader::new(file);
            let mut out = Vec::new();
            loop {
                let mut line = Vec::new();
                let count = (&mut reader)
                    .take((MAX_RECORD_BYTES + 1) as u64)
                    .read_until(b'\n', &mut line)?;
                if count == 0 {
                    break;
                }
                if count > MAX_RECORD_BYTES || line.last() != Some(&b'\n') {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "journal record exceeds 1 MiB or is unterminated",
                    ));
                }
                line.pop();
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                if line.iter().all(|b| b.is_ascii_whitespace()) {
                    continue;
                }
                let record: Record = serde_json::from_slice(&line).map_err(|e| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("journal record {}: {}", out.len() + 1, e),
                    )
                })?;
                out.push(record);
            }
            Ok(out)
        }

        pub fn append(&self, record: &Record) -> io::Result<()> {
            let _lock = self.acquire_lock()?;
            self.repair_torn_tail_locked()?;
            let mut line = serde_json::to_string(record).map_err(io_err)?;
            line.push('\n');
            if line.len() > MAX_RECORD_BYTES {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "journal record exceeds 1 MiB",
                ));
            }
            let (current_len, existed) = match fs::metadata(&self.path) {
                Ok(meta) => (meta.len(), true),
                Err(error) if error.kind() == io::ErrorKind::NotFound => (0, false),
                Err(error) => return Err(error),
            };
            if current_len.saturating_add(line.len() as u64) > MAX_JOURNAL_BYTES {
                return Err(io::Error::other(
                    "journal reached 64 MiB; archive/compact before new filesystem operations",
                ));
            }
            let mut f = Self::open_regular(&self.path, true, true, true)?;
            f.write_all(line.as_bytes())?;
            f.sync_all()?;
            drop(f);
            if !existed {
                #[cfg(unix)]
                if let Some(parent) = self.path.parent() {
                    File::open(parent)?.sync_all()?;
                }
            }
            Ok(())
        }

        pub fn read_all(&self) -> io::Result<Vec<Record>> {
            let _lock = self.acquire_lock()?;
            self.read_all_locked()
        }

        pub fn plan_recovery(&self) -> io::Result<Vec<Record>> {
            let _lock = self.acquire_lock()?;
            let records = self.read_all_locked()?;
            let mut completed_save = HashSet::new();
            let mut completed_shred = HashSet::new();
            for record in &records {
                match record {
                    Record::Published { id, .. } | Record::Abort { id, .. } => {
                        completed_save.insert(id.clone());
                    }
                    Record::ShredComplete { id, .. } => {
                        completed_shred.insert(id.clone());
                    }
                    _ => {}
                }
            }
            Ok(records
                .into_iter()
                .filter(|record| match record {
                    Record::Begin { id, .. } => !completed_save.contains(id),
                    Record::ShredBegin { id, .. } => !completed_shred.contains(id),
                    _ => false,
                })
                .collect())
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::thread;
        #[test]
        fn append_read_recovery_and_shred_lifecycle() {
            let dir = crate::tmp("journal");
            let j = Journal::open(&dir).unwrap();
            j.append(&Record::Begin {
                id: "save-a".into(),
                target: "t".into(),
                stage: "s".into(),
                ts: 1,
            })
            .unwrap();
            assert_eq!(j.plan_recovery().unwrap().len(), 1);
            j.append(&Record::Published {
                id: "save-a".into(),
                target: "t".into(),
                ts: 2,
            })
            .unwrap();
            assert!(j.plan_recovery().unwrap().is_empty());
            j.append(&Record::ShredBegin {
                id: "shred-a".into(),
                path: "p".into(),
                passes: 3,
                ts: 3,
            })
            .unwrap();
            assert_eq!(j.plan_recovery().unwrap().len(), 1);
            j.append(&Record::Abort {
                id: "shred-a".into(),
                ts: 4,
            })
            .unwrap();
            assert_eq!(j.plan_recovery().unwrap().len(), 1);
            j.append(&Record::ShredComplete {
                id: "shred-a".into(),
                path: "p".into(),
                passes: 3,
                ts: 5,
            })
            .unwrap();
            assert!(j.plan_recovery().unwrap().is_empty());
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn torn_tail_is_quarantined_and_append_can_continue() {
            let dir = crate::tmp("journal-tail");
            let j = Journal::open(&dir).unwrap();
            j.append(&Record::Abort {
                id: "a".into(),
                ts: 1,
            })
            .unwrap();
            OpenOptions::new()
                .append(true)
                .open(dir.join("journal.jsonl"))
                .unwrap()
                .write_all(b"{partial-json")
                .unwrap();
            assert_eq!(j.read_all().unwrap().len(), 1);
            j.append(&Record::Abort {
                id: "b".into(),
                ts: 2,
            })
            .unwrap();
            assert_eq!(j.read_all().unwrap().len(), 2);
            assert!(fs::read_dir(&dir).unwrap().any(|e| {
                e.unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with("journal.torn-")
            }));
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn valid_json_without_trailing_newline_is_preserved() {
            let dir = crate::tmp("journal-valid-tail");
            let j = Journal::open(&dir).unwrap();
            j.append(&Record::Abort {
                id: "first".into(),
                ts: 1,
            })
            .unwrap();
            let complete = serde_json::to_vec(&Record::Abort {
                id: "second".into(),
                ts: 2,
            })
            .unwrap();
            OpenOptions::new()
                .append(true)
                .open(dir.join("journal.jsonl"))
                .unwrap()
                .write_all(&complete)
                .unwrap();
            let records = j.read_all().unwrap();
            assert_eq!(records.len(), 2);
            assert!(matches!(&records[1], Record::Abort { id, .. } if id == "second"));
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn malformed_complete_record_is_not_silently_ignored() {
            let dir = crate::tmp("journal-corrupt");
            fs::write(dir.join("journal.jsonl"), b"{broken}\n").unwrap();
            let j = Journal::open(&dir).unwrap();
            assert_eq!(j.read_all().unwrap_err().kind(), io::ErrorKind::InvalidData);
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn concurrent_appends_are_serialized_across_journal_handles() {
            let dir = crate::tmp("journal-concurrent");
            let mut workers = Vec::new();
            for worker in 0..6 {
                let path = dir.clone();
                workers.push(thread::spawn(move || {
                    let j = Journal::open(&path).unwrap();
                    for n in 0..40 {
                        j.append(&Record::Abort {
                            id: format!("{}-{}", worker, n),
                            ts: n,
                        })
                        .unwrap();
                    }
                }));
            }
            for worker in workers {
                worker.join().unwrap();
            }
            assert_eq!(Journal::open(&dir).unwrap().read_all().unwrap().len(), 240);
            fs::remove_dir_all(&dir).ok();
        }
    }
}

pub mod broker {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static ID_COUNTER: AtomicU64 = AtomicU64::new(0);

    pub fn new_id() -> String {
        let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("{}-{}-{}", now_nanos(), std::process::id(), seq)
    }

    fn valid_id(id: &str) -> bool {
        !id.is_empty()
            && id.len() <= 80
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    }

    const STAGING_MARKER: &str = ".fileforge-staging-v1";
    const STAGING_MARKER_CONTENT: &[u8] = b"FileForge staging v1\n";

    pub struct Broker {
        root: PathBuf,
    }

    impl Broker {
        pub fn new(root: &Path) -> io::Result<Self> {
            fs::create_dir_all(root)?;
            let canonical_root = fs::canonicalize(root)?;
            let staging = canonical_root.join(".ff-staging");
            let mut created_here = false;
            match fs::symlink_metadata(&staging) {
                Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {}
                Ok(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "staging root must be a real directory",
                    ))
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    #[cfg(unix)]
                    let creation = {
                        use std::os::unix::fs::DirBuilderExt;
                        let mut builder = fs::DirBuilder::new();
                        builder.mode(0o700).create(&staging)
                    };
                    #[cfg(not(unix))]
                    let creation = fs::create_dir(&staging);
                    match creation {
                        Ok(()) => created_here = true,
                        Err(create_error)
                            if create_error.kind() == io::ErrorKind::AlreadyExists => {}
                        Err(create_error) => return Err(create_error),
                    }
                }
                Err(error) => return Err(error),
            }
            let staging_meta = fs::symlink_metadata(&staging)?;
            if !staging_meta.is_dir() || staging_meta.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging root changed or is a link",
                ));
            }
            if created_here {
                #[cfg(unix)]
                secure_private_directory(&staging)?;
                #[cfg(windows)]
                crate::platform::harden_directory(&staging)?;
            } else {
                #[cfg(unix)]
                verify_private_directory(&staging)?;
                #[cfg(windows)]
                crate::platform::verify_directory_private(&staging)?;
            }
            let staging_real = fs::canonicalize(&staging)?;
            if staging_real.parent() != Some(canonical_root.as_path()) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging root escaped broker root",
                ));
            }
            let marker = staging_real.join(STAGING_MARKER);
            if created_here {
                let mut marker_options = OpenOptions::new();
                marker_options.write(true).create_new(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    marker_options.mode(0o600);
                }
                let mut marker_file = marker_options.open(&marker)?;
                marker_file.write_all(STAGING_MARKER_CONTENT)?;
                marker_file.sync_all()?;
                drop(marker_file);
                #[cfg(unix)]
                File::open(&staging_real)?.sync_all()?;
            } else {
                let marker_meta = fs::symlink_metadata(&marker).map_err(|_| {
                    io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "existing .ff-staging is not owned/marked by FileForge; refusing to adopt it",
                    )
                })?;
                if marker_meta.file_type().is_symlink() || !marker_meta.is_file() {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "staging ownership marker is not a regular file",
                    ));
                }
                if fs::read(&marker)? != STAGING_MARKER_CONTENT {
                    return Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "staging ownership marker is invalid",
                    ));
                }
            }
            Ok(Self {
                root: canonical_root,
            })
        }

        /// Открыть существующий помеченный staging БЕЗ создания чего-либо.
        pub fn open_existing(root: &Path) -> io::Result<Self> {
            let canonical_root = fs::canonicalize(root)?;
            let staging = canonical_root.join(".ff-staging");
            let meta = fs::symlink_metadata(&staging)?;
            if !meta.is_dir() || meta.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging root must be a real directory",
                ));
            }
            #[cfg(unix)]
            verify_private_directory(&staging)?;
            #[cfg(windows)]
            crate::platform::verify_directory_private(&staging)?;
            let staging_real = fs::canonicalize(&staging)?;
            if staging_real.parent() != Some(canonical_root.as_path()) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging root escaped broker root",
                ));
            }
            let marker = staging_real.join(STAGING_MARKER);
            let marker_meta = fs::symlink_metadata(&marker)?;
            if marker_meta.file_type().is_symlink()
                || !marker_meta.is_file()
                || fs::read(&marker)? != STAGING_MARKER_CONTENT
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging ownership marker is invalid",
                ));
            }
            Ok(Self {
                root: canonical_root,
            })
        }

        pub fn staging_dir(&self) -> PathBuf {
            self.root.join(".ff-staging")
        }

        pub fn staging_marker() -> (&'static str, &'static [u8]) {
            (STAGING_MARKER, STAGING_MARKER_CONTENT)
        }

        pub fn valid_stage_id(id: &str) -> bool {
            valid_id(id)
        }

        pub fn stage_path(&self, id: &str) -> io::Result<PathBuf> {
            if !valid_id(id) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "invalid staging id",
                ));
            }
            Ok(self.staging_dir().join(format!("{}.part", id)))
        }

        /// Создать пустой stage эксклюзивно; вызывающий дописывает чанки.
        pub fn create_stage(&self, id: &str) -> io::Result<(PathBuf, File)> {
            let path = self.stage_path(id)?;
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let file = options.open(&path)?;
            #[cfg(unix)]
            if let Err(error) = File::open(self.staging_dir()).and_then(|dir| dir.sync_all()) {
                drop(file);
                let _ = fs::remove_file(&path);
                return Err(error);
            }
            Ok((path, file))
        }

        pub fn write_stage(&self, id: &str, data: &[u8]) -> io::Result<PathBuf> {
            let (path, mut file) = self.create_stage(id)?;
            let result = (|| {
                file.write_all(data)?;
                file.sync_all()?;
                Ok::<(), io::Error>(())
            })();
            drop(file);
            if let Err(error) = result {
                let _ = fs::remove_file(&path);
                return Err(error);
            }
            Ok(path)
        }

        pub fn validate_publish(&self, stage: &Path, target: &Path) -> io::Result<()> {
            let staging_path = self.staging_dir();
            let staging_meta = fs::symlink_metadata(&staging_path)?;
            if !staging_meta.is_dir() || staging_meta.file_type().is_symlink() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging root is not a real directory",
                ));
            }
            let staging = fs::canonicalize(&staging_path)?;
            if staging.parent() != Some(self.root.as_path()) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging root escaped broker root",
                ));
            }
            let marker = staging.join(STAGING_MARKER);
            let marker_meta = fs::symlink_metadata(&marker)?;
            if marker_meta.file_type().is_symlink()
                || !marker_meta.is_file()
                || fs::read(&marker)? != STAGING_MARKER_CONTENT
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "staging ownership marker is invalid",
                ));
            }
            let stage_meta = fs::symlink_metadata(stage)?;
            if stage_meta.file_type().is_symlink() || !stage_meta.is_file() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "stage must be a regular non-symlink file",
                ));
            }
            let stage_real = fs::canonicalize(stage)?;
            if stage_real.parent() != Some(staging.as_path())
                || !fs::metadata(&stage_real)?.is_file()
            {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "stage is outside staging directory",
                ));
            }
            let target_parent = target.parent().ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidInput, "target has no parent")
            })?;
            if fs::canonicalize(target_parent)? != self.root {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "target must be directly inside broker root",
                ));
            }
            if fs::symlink_metadata(target).is_ok() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "target already exists",
                ));
            }
            Ok(())
        }

        pub fn sync_root(&self) -> io::Result<()> {
            #[cfg(unix)]
            {
                File::open(self.staging_dir())?.sync_all()?;
                File::open(&self.root)?.sync_all()?;
            }
            Ok(())
        }

        /// Атомарный no-clobber через hard link; при неподдерживаемой ФС —
        /// fail-closed, без check-then-rename.
        pub fn publish(&self, stage: &Path, target: &Path) -> io::Result<()> {
            self.validate_publish(stage, target)?;
            fs::hard_link(stage, target).map_err(crate::platform::classify_link_error)?;
            fs::remove_file(stage)?;
            self.sync_root()
        }

        pub fn cleanup(&self, id: &str) -> io::Result<()> {
            let path = self.stage_path(id)?;
            match fs::symlink_metadata(&path) {
                Ok(meta) if meta.file_type().is_symlink() || meta.is_file() => {
                    fs::remove_file(path)
                }
                Ok(_) => Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "staging entry is not a regular file",
                )),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn publish_conflict_cleanup() {
            let dir = crate::tmp("broker");
            let broker = Broker::new(&dir).unwrap();
            let stage = broker.write_stage("x", b"payload").unwrap();
            let target = dir.join("out.bin");
            broker.publish(&stage, &target).unwrap();
            assert_eq!(fs::read(&target).unwrap(), b"payload");
            let stage2 = broker.write_stage("y", b"other").unwrap();
            assert_eq!(
                broker.publish(&stage2, &target).unwrap_err().kind(),
                io::ErrorKind::AlreadyExists
            );
            broker.cleanup("y").unwrap();
            assert!(!broker.stage_path("y").unwrap().exists());
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn stage_id_cannot_escape_or_overwrite() {
            let dir = crate::tmp("broker-id");
            let broker = Broker::new(&dir).unwrap();
            assert!(broker.write_stage("../escape", b"bad").is_err());
            broker.write_stage("same-id", b"first").unwrap();
            assert_eq!(
                broker.write_stage("same-id", b"second").unwrap_err().kind(),
                io::ErrorKind::AlreadyExists
            );
            assert_eq!(
                fs::read(broker.stage_path("same-id").unwrap()).unwrap(),
                b"first"
            );
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn open_existing_never_creates_and_rejects_foreign() {
            let dir = crate::tmp("broker-open-existing");
            assert!(Broker::open_existing(&dir).is_err());
            assert!(!dir.join(".ff-staging").exists());
            fs::create_dir(dir.join(".ff-staging")).unwrap();
            assert!(Broker::open_existing(&dir).is_err());
            let owned = crate::tmp("broker-owned");
            Broker::new(&owned).unwrap();
            assert!(Broker::open_existing(&owned).is_ok());
            fs::remove_dir_all(&dir).ok();
            fs::remove_dir_all(&owned).ok();
        }
        #[test]
        fn create_stage_is_exclusive_and_empty() {
            let dir = crate::tmp("broker-create-stage");
            let broker = Broker::new(&dir).unwrap();
            let (path, mut file) = broker.create_stage("stream-1").unwrap();
            assert_eq!(fs::metadata(&path).unwrap().len(), 0);
            file.write_all(b"alpha").unwrap();
            file.sync_all().unwrap();
            drop(file);
            assert!(broker.create_stage("stream-1").is_err());
            assert_eq!(fs::read(&path).unwrap(), b"alpha");
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn validate_publish_rejects_target_outside_root() {
            let dir = crate::tmp("broker-root");
            let outside = crate::tmp("broker-outside");
            let broker = Broker::new(&dir).unwrap();
            let stage = broker.write_stage("x", b"payload").unwrap();
            assert_eq!(
                broker
                    .validate_publish(&stage, &outside.join("target"))
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::PermissionDenied
            );
            fs::remove_dir_all(&dir).ok();
            fs::remove_dir_all(&outside).ok();
        }
        #[test]
        fn concurrent_publish_never_clobbers_target() {
            use std::sync::{Arc, Barrier};
            use std::thread;
            let dir = crate::tmp("broker-race");
            let broker = Arc::new(Broker::new(&dir).unwrap());
            let barrier = Arc::new(Barrier::new(2));
            let target = dir.join("race.bin");
            let mut workers = Vec::new();
            for (id, payload) in [("race-a", &b"alpha"[..]), ("race-b", &b"bravo"[..])] {
                let b = Arc::clone(&broker);
                let gate = Arc::clone(&barrier);
                let out = target.clone();
                workers.push(thread::spawn(move || {
                    let stage = b.write_stage(id, payload).unwrap();
                    gate.wait();
                    b.publish(&stage, &out).is_ok()
                }));
            }
            let successes = workers
                .into_iter()
                .map(|w| w.join().unwrap())
                .filter(|ok| *ok)
                .count();
            assert_eq!(successes, 1);
            let published = fs::read(&target).unwrap();
            assert!(published == b"alpha" || published == b"bravo");
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn broker_refuses_to_adopt_foreign_staging_directory() {
            let dir = crate::tmp("broker-foreign-stage");
            fs::create_dir(dir.join(".ff-staging")).unwrap();
            fs::write(dir.join(".ff-staging/user-data.txt"), b"do not touch").unwrap();
            assert!(Broker::new(&dir).is_err());
            assert_eq!(
                fs::read(dir.join(".ff-staging/user-data.txt")).unwrap(),
                b"do not touch"
            );
            fs::remove_dir_all(&dir).ok();
        }
        #[cfg(unix)]
        #[test]
        fn broker_rejects_staging_symlink() {
            let dir = crate::tmp("broker-stage-link");
            let outside = crate::tmp("broker-stage-outside");
            std::os::unix::fs::symlink(&outside, dir.join(".ff-staging")).unwrap();
            assert!(Broker::new(&dir).is_err());
            fs::remove_dir_all(&dir).ok();
            fs::remove_dir_all(&outside).ok();
        }
    }
}

pub mod hash {
    use super::*;
    use sha2::{Digest, Sha256};

    /// Инкрементальный SHA-256 для чанковой записи.
    pub struct StreamHash {
        hasher: Sha256,
        total: u64,
    }

    impl StreamHash {
        pub fn new() -> Self {
            Self {
                hasher: Sha256::new(),
                total: 0,
            }
        }
        pub fn update(&mut self, bytes: &[u8]) -> io::Result<()> {
            self.hasher.update(bytes);
            self.total = self.total.checked_add(bytes.len() as u64).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "input length overflow")
            })?;
            Ok(())
        }
        pub fn finish(self) -> (String, u64) {
            (format!("{:x}", self.hasher.finalize()), self.total)
        }
    }

    impl Default for StreamHash {
        fn default() -> Self {
            Self::new()
        }
    }

    pub fn sha256_reader<R: Read>(mut reader: R) -> io::Result<(String, u64)> {
        let mut hasher = StreamHash::new();
        let mut buffer = [0u8; 65536];
        loop {
            let count = match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(count) => count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            };
            hasher.update(&buffer[..count])?;
        }
        Ok(hasher.finish())
    }

    pub fn sha256_bytes(bytes: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        format!("{:x}", hasher.finalize())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        struct ShortReader<'a> {
            data: &'a [u8],
        }
        impl Read for ShortReader<'_> {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                if self.data.is_empty() {
                    return Ok(0);
                }
                let count = out.len().min(1).min(self.data.len());
                out[..count].copy_from_slice(&self.data[..count]);
                self.data = &self.data[count..];
                Ok(count)
            }
        }
        #[test]
        fn abc_vector_and_short_reads() {
            let expected = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
            assert_eq!(sha256_bytes(b"abc"), expected);
            let (actual, size) = sha256_reader(ShortReader { data: b"abc" }).unwrap();
            assert_eq!(actual, expected);
            assert_eq!(size, 3);
        }
        #[test]
        fn stream_hash_matches_reader() {
            let mut h = StreamHash::new();
            h.update(b"a").unwrap();
            h.update(b"bc").unwrap();
            let (hex, size) = h.finish();
            assert_eq!(hex, sha256_bytes(b"abc"));
            assert_eq!(size, 3);
        }
    }
}

pub mod shred {
    use super::*;

    /// Windows: handle ОБЯЗАН иметь DELETE access, иначе handle-based unlink
    /// невозможен и пришлось бы повторно разрешать путь (TOCTOU).
    fn open_no_follow(path: &Path) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            const GENERIC_READ: u32 = 0x8000_0000;
            const GENERIC_WRITE: u32 = 0x4000_0000;
            const DELETE: u32 = 0x0001_0000;
            options
                .custom_flags(crate::FILE_FLAG_OPEN_REPARSE_POINT)
                .access_mode(GENERIC_READ | GENERIC_WRITE | DELETE);
        }
        options.open(path)
    }

    #[cfg(unix)]
    fn validate_open_file(path: &Path, file: &File) -> io::Result<()> {
        use std::os::unix::fs::MetadataExt;
        let path_meta = fs::symlink_metadata(path)?;
        let file_meta = file.metadata()?;
        if path_meta.file_type().is_symlink() || !path_meta.is_file() || !file_meta.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "shred accepts regular non-symlink files only",
            ));
        }
        if path_meta.nlink() != 1 || file_meta.nlink() != 1 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "shred refuses files with hard links",
            ));
        }
        if path_meta.dev() != file_meta.dev() || path_meta.ino() != file_meta.ino() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "file identity changed during open",
            ));
        }
        Ok(())
    }

    #[cfg(windows)]
    fn validate_open_file(path: &Path, file: &File) -> io::Result<()> {
        crate::assert_windows_handle_matches_path(path, file)
    }

    #[cfg(not(any(unix, windows)))]
    fn validate_open_file(_path: &Path, _file: &File) -> io::Result<()> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "safe shred is not implemented for this platform",
        ))
    }

    /// Best-effort overwrite + unlink; не гарантированная физическая sanitization.
    pub fn shred(path: &Path, passes: u32) -> io::Result<()> {
        let passes = crate::policy::validate_passes(passes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let before = fs::symlink_metadata(path)?;
        if before.file_type().is_symlink() || !before.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "shred accepts regular files only",
            ));
        }
        let mut file = open_no_follow(path)?;
        validate_open_file(path, &file)?;
        let len = file.metadata()?.len();
        for pass in 0..passes {
            file.seek(SeekFrom::Start(0))?;
            file.set_len(len)?;
            let mut left = len;
            while left > 0 {
                let chunk = left.min(65536) as usize;
                let mut block = vec![0u8; chunk];
                match pass {
                    0 => {}
                    1 => block.fill(0xFF),
                    _ => getrandom::getrandom(&mut block)
                        .map_err(|e| io::Error::other(format!("OS random source failed: {}", e)))?,
                }
                file.write_all(&block)?;
                left -= chunk as u64;
            }
            file.sync_all()?;
        }
        crate::platform::delete_open_file(path, &file)?;
        drop(file);
        #[cfg(unix)]
        {
            if let Some(parent) = path.parent() {
                File::open(parent)?.sync_all()?;
            }
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn shred_removes_regular_file() {
            let dir = crate::tmp("shred");
            let path = dir.join("secret.bin");
            fs::write(&path, b"top secret data").unwrap();
            shred(&path, 3).unwrap();
            assert!(!path.exists());
            fs::remove_dir_all(&dir).ok();
        }
        #[test]
        fn shred_rejects_invalid_pass_count() {
            let dir = crate::tmp("shred-passes");
            let path = dir.join("secret.bin");
            fs::write(&path, b"secret").unwrap();
            assert!(shred(&path, 0).is_err());
            assert!(shred(&path, crate::policy::MAX_SHRED_PASSES + 1).is_err());
            assert!(path.exists());
            fs::remove_dir_all(&dir).ok();
        }
        #[cfg(unix)]
        #[test]
        fn shred_rejects_symlink_and_hardlink() {
            let dir = crate::tmp("shred-links");
            let original = dir.join("original.bin");
            let hard = dir.join("hard.bin");
            let sym = dir.join("sym.bin");
            fs::write(&original, b"secret").unwrap();
            fs::hard_link(&original, &hard).unwrap();
            std::os::unix::fs::symlink(&original, &sym).unwrap();
            assert!(shred(&original, 1).is_err());
            assert!(shred(&sym, 1).is_err());
            assert_eq!(fs::read(&original).unwrap(), b"secret");
            fs::remove_dir_all(&dir).ok();
        }
    }
}

#[cfg(test)]
pub(crate) fn tmp(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "ffcore-{}-{}-{}-{}",
        tag,
        std::process::id(),
        now_nanos(),
        TMP_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&p).unwrap();
    p
}
