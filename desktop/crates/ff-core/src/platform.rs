//! Платформенные границы: приватность каталогов, удаление по дескриптору,
//! классификация отказа публикации.

use std::fs::File;
use std::io;
use std::path::Path;

/// Windows: явный защищённый DACL. Unix: приватность задаётся в ядре через
/// уже открытый no-follow directory handle.
pub(crate) fn harden_directory(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        win::harden_directory(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

pub(crate) fn verify_directory_private(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        win::verify_directory_private(path)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

/// Удалить объект, идентичность которого подтверждена открытым handle.
/// На Windows handle ОБЯЗАН быть открыт с DELETE access — путь не разрешается
/// повторно, поэтому подмена имени не может перенаправить удаление.
pub(crate) fn delete_open_file(path: &Path, opened: &File) -> io::Result<()> {
    #[cfg(windows)]
    {
        let _ = path;
        win::delete_by_handle(opened)
    }
    #[cfg(unix)]
    {
        uniximp::delete_via_dirfd(path, opened)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = opened;
        std::fs::remove_file(path)
    }
}

/// Отказ hard-link публикации: неподдерживаемая ФС — не «конфликт цели» и не
/// повод переключаться на check-then-rename.
pub(crate) fn classify_link_error(error: io::Error) -> io::Error {
    let unsupported = match error.raw_os_error() {
        #[cfg(unix)]
        Some(95) | Some(18) | Some(30) | Some(31) => true,
        #[cfg(windows)]
        Some(50) | Some(1) | Some(19) | Some(21) => true,
        _ => false,
    };
    if unsupported {
        io::Error::new(
            error.kind(),
            format!(
                "файловая система не поддерживает атомарную публикацию без перезаписи (hard link): {}. {}",
                error, publish_failure_hint()
            ),
        )
    } else {
        error
    }
}

pub(crate) fn publish_failure_hint() -> &'static str {
    "Выберите локальную папку на NTFS (Windows), ext4/XFS/Btrfs (Linux) или APFS (macOS). \
Сетевые, FAT/exFAT и облачные папки могут не поддерживать жёсткие ссылки; \
небезопасный fallback на перезапись намеренно отсутствует."
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::fs::{self, OpenOptions};
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;

    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, HANDLE};
    use windows_sys::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        GetSecurityInfo, SetSecurityInfo, SE_FILE_OBJECT,
    };
    use windows_sys::Win32::Security::{
        GetSecurityDescriptorControl, GetSecurityDescriptorDacl, GetTokenInformation, TokenUser,
        ACL, DACL_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR,
        TOKEN_QUERY, TOKEN_USER,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        FileDispositionInfo, SetFileInformationByHandle, FILE_DISPOSITION_INFO,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, READ_CONTROL, WRITE_DAC,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    const SDDL_REVISION_1: u32 = 1;
    const SE_DACL_PROTECTED: u16 = 0x1000;

    fn wide(text: &str) -> Vec<u16> {
        std::ffi::OsStr::new(text)
            .encode_wide()
            .chain(Some(0))
            .collect()
    }

    /// SID текущего пользователя: явный ACE вместо наследуемых Users/Everyone.
    fn current_user_sid_string() -> io::Result<String> {
        unsafe {
            let mut token: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut needed: u32 = 0;
            GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
            if needed == 0 {
                CloseHandle(token);
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "token user size unavailable",
                ));
            }
            let mut buffer = vec![0u8; needed as usize];
            let ok = GetTokenInformation(
                token,
                TokenUser,
                buffer.as_mut_ptr() as *mut core::ffi::c_void,
                needed,
                &mut needed,
            );
            CloseHandle(token);
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            let user = &*(buffer.as_ptr() as *const TOKEN_USER);
            let mut sid_text: *mut u16 = std::ptr::null_mut();
            if ConvertSidToStringSidW(user.User.Sid, &mut sid_text) == 0 {
                return Err(io::Error::last_os_error());
            }
            let mut length = 0usize;
            while *sid_text.add(length) != 0 {
                length += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(sid_text, length));
            LocalFree(sid_text as *mut core::ffi::c_void);
            Ok(text)
        }
    }

    fn open_directory(path: &Path, access: u32) -> io::Result<File> {
        OpenOptions::new()
            .access_mode(access)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path)
    }

    fn dacl_is_protected(handle: HANDLE) -> io::Result<bool> {
        unsafe {
            let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
            let status = GetSecurityInfo(
                handle,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                &mut descriptor,
            );
            if status != 0 {
                return Err(io::Error::from_raw_os_error(status as i32));
            }
            let mut control: u16 = 0;
            let mut revision: u32 = 0;
            let ok = GetSecurityDescriptorControl(descriptor, &mut control, &mut revision);
            LocalFree(descriptor);
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(control & SE_DACL_PROTECTED != 0)
        }
    }

    pub(super) fn harden_directory(path: &Path) -> io::Result<()> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "expected a real directory",
            ));
        }
        let directory = open_directory(path, READ_CONTROL | WRITE_DAC)?;
        let sid = current_user_sid_string()?;
        // SYSTEM и Administrators сохранены для обслуживания/backup.
        // PROTECTED_DACL отсекает наследуемые ACE родительской папки.
        let sddl = format!("D:P(A;OICI;GA;;;SY)(A;OICI;GA;;;BA)(A;OICI;GA;;;{sid})");
        unsafe {
            let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide(&sddl).as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                std::ptr::null_mut(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let mut present: i32 = 0;
            let mut dacl: *mut ACL = std::ptr::null_mut();
            let mut defaulted: i32 = 0;
            let ok = GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted);
            if ok == 0 || present == 0 || dacl.is_null() {
                LocalFree(descriptor);
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "SDDL produced no DACL",
                ));
            }
            let status = SetSecurityInfo(
                directory.as_raw_handle() as HANDLE,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                dacl,
                std::ptr::null_mut(),
            );
            LocalFree(descriptor);
            if status != 0 {
                return Err(io::Error::from_raw_os_error(status as i32));
            }
        }
        if !dacl_is_protected(directory.as_raw_handle() as HANDLE)? {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "directory DACL is still inheritable; refusing to stage private data here",
            ));
        }
        Ok(())
    }

    pub(super) fn verify_directory_private(path: &Path) -> io::Result<()> {
        let meta = fs::symlink_metadata(path)?;
        if !meta.is_dir() || meta.file_type().is_symlink() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "expected a real directory",
            ));
        }
        let directory = open_directory(path, READ_CONTROL)?;
        if !dacl_is_protected(directory.as_raw_handle() as HANDLE)? {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "existing staging/journal directory inherits parent ACL; not private",
            ));
        }
        Ok(())
    }

    /// Истинное handle-based удаление: операция作用于 уже проверенный объект.
    /// Путь повторно НЕ открывается, поэтому подмена имени после проверки
    /// не может удалить другой файл.
    pub(super) fn delete_by_handle(opened: &File) -> io::Result<()> {
        let disposition = FILE_DISPOSITION_INFO { DeleteFile: 1 };
        let ok = unsafe {
            SetFileInformationByHandle(
                opened.as_raw_handle() as HANDLE,
                FileDispositionInfo,
                &disposition as *const FILE_DISPOSITION_INFO as *const core::ffi::c_void,
                core::mem::size_of::<FILE_DISPOSITION_INFO>() as u32,
            )
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            return Err(io::Error::new(
                error.kind(),
                format!(
                    "handle-based delete failed (handle must be opened with DELETE access): {}",
                    error
                ),
            ));
        }
        Ok(())
    }
}

#[cfg(unix)]
mod uniximp {
    use super::*;

    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub(super) fn delete_via_dirfd(path: &Path, opened: &File) -> io::Result<()> {
        use std::fs;
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
        use std::os::unix::io::AsRawFd;

        let parent = path
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
        let name = path
            .file_name()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
        // Родитель закрепляется дескриптором: его подмена не перенаправит unlink.
        let directory = fs::OpenOptions::new()
            .custom_flags(libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
            .open(parent)?;
        let path_meta = fs::symlink_metadata(path)?;
        let file_meta = opened.metadata()?;
        if path_meta.file_type().is_symlink()
            || path_meta.dev() != file_meta.dev()
            || path_meta.ino() != file_meta.ino()
            || path_meta.nlink() != 1
            || file_meta.nlink() != 1
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "path identity changed or file has hard links; refusing unlink",
            ));
        }
        let c_name = std::ffi::CString::new(name.as_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "file name contains NUL"))?;
        if unsafe { libc::unlinkat(directory.as_raw_fd(), c_name.as_ptr(), 0) } != 0 {
            return Err(io::Error::last_os_error());
        }
        File::open(parent)?.sync_all()?;
        Ok(())
    }

    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    pub(super) fn delete_via_dirfd(path: &Path, opened: &File) -> io::Result<()> {
        use std::fs;
        use std::os::unix::fs::MetadataExt;
        let path_meta = fs::symlink_metadata(path)?;
        let file_meta = opened.metadata()?;
        if path_meta.file_type().is_symlink()
            || path_meta.dev() != file_meta.dev()
            || path_meta.ino() != file_meta.ino()
            || path_meta.nlink() != 1
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "path identity changed; refusing unlink",
            ));
        }
        fs::remove_file(path)?;
        if let Some(parent) = path.parent() {
            File::open(parent)?.sync_all()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, OpenOptions};

    #[test]
    fn unsupported_filesystem_failure_is_explained() {
        #[cfg(unix)]
        let code = 95;
        #[cfg(windows)]
        let code = 50;
        #[cfg(not(any(unix, windows)))]
        let code = 1;
        let classified = classify_link_error(io::Error::from_raw_os_error(code));
        #[cfg(any(unix, windows))]
        assert!(classified.to_string().contains("hard link"));
        assert!(!publish_failure_hint().is_empty());
    }

    #[test]
    fn unrelated_error_is_not_relabelled() {
        let original = io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        let classified = classify_link_error(original);
        assert_eq!(classified.kind(), io::ErrorKind::PermissionDenied);
    }

    #[cfg(windows)]
    #[test]
    fn staging_directory_dacl_is_protected_from_inheritance() {
        let dir = crate::tmp("platform-dacl");
        harden_directory(&dir).unwrap();
        verify_directory_private(&dir).unwrap();
        fs::remove_dir_all(&dir).ok();
    }

    #[cfg(windows)]
    #[test]
    fn handle_delete_removes_file() {
        use std::os::windows::fs::OpenOptionsExt;
        const GENERIC_READ: u32 = 0x8000_0000;
        const GENERIC_WRITE: u32 = 0x4000_0000;
        const DELETE: u32 = 0x0001_0000;

        let dir = crate::tmp("platform-handle-delete");
        let target = dir.join("test.bin");
        fs::write(&target, b"test data").unwrap();
        let opened = OpenOptions::new()
            .write(true)
            .access_mode(GENERIC_READ | GENERIC_WRITE | DELETE)
            .open(&target)
            .unwrap();
        delete_open_file(&target, &opened).unwrap();
        drop(opened);
        assert!(
            !target.exists(),
            "файл должен быть удалён после закрытия handle"
        );
        fs::remove_dir_all(&dir).ok();
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    #[test]
    fn dirfd_unlink_removes_named_entry() {
        let dir = crate::tmp("platform-dirfd");
        let target = dir.join("data.bin");
        fs::write(&target, b"payload").unwrap();
        let opened = OpenOptions::new().write(true).open(&target).unwrap();
        delete_via_dirfd(&target, &opened).unwrap();
        drop(opened);
        assert!(!target.exists());
        fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn delete_refuses_hardlinked_file() {
        let dir = crate::tmp("platform-hardlink");
        let target = dir.join("data.bin");
        let second = dir.join("second.bin");
        fs::write(&target, b"payload").unwrap();
        fs::hard_link(&target, &second).unwrap();
        let opened = OpenOptions::new().write(true).open(&target).unwrap();
        assert!(delete_open_file(&target, &opened).is_err());
        assert!(target.exists());
        fs::remove_dir_all(&dir).ok();
    }
}
