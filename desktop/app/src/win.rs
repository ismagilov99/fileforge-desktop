#![cfg(windows)]
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows_sys::Win32::Storage::FileSystem::MoveFileExW;

fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// Атомарный no-clobber: MoveFileExW без MOVEFILE_REPLACE_EXISTING
/// отказывает, если цель уже существует. MOVEFILE_WRITE_THROUGH просит
/// довести переименование до диска до возврата.
pub fn publish_noreplace(stage: &Path, target: &Path) -> io::Result<()> {
    let a = wide(stage);
    let b = wide(target);
    const MOVEFILE_WRITE_THROUGH: u32 = 0x0000_0008;
    let ok = unsafe { MoveFileExW(a.as_ptr(), b.as_ptr(), MOVEFILE_WRITE_THROUGH) };
    if ok == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
