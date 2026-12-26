//! Secure local-drive path broker.
//!
//! A user-selected path is parsed once. The filesystem is then traversed one
//! component at a time from an already-open volume-root handle. No child path is
//! concatenated or re-resolved by the OS.

#[cfg(windows)]
#[allow(unsafe_code)]
pub(crate) mod windows;
#[cfg(not(windows))]
mod unsupported;

use std::io;
use std::path::Path;

#[cfg(windows)]
pub use windows::{FileIdentity, OpenObjectMetadata, VerifiedDirectory, VerifiedFile};
#[cfg(not(windows))]
pub use unsupported::{FileIdentity, OpenObjectMetadata, VerifiedDirectory, VerifiedFile};

/// Strongly typed output-directory capability. It cannot be confused with a
/// read-only input directory or an app-cache directory at grant issuance time.
#[derive(Debug)]
pub struct VerifiedOutputDirectory {
    inner: VerifiedDirectory,
}

impl VerifiedOutputDirectory {
    pub(crate) fn new(inner: VerifiedDirectory) -> Self {
        Self { inner }
    }

    pub fn identity(&self) -> FileIdentity {
        self.inner.identity()
    }

    pub fn display_name(&self) -> &str {
        self.inner.display_name()
    }

    /// Borrow the already-verified Windows directory handle for the native
    /// Output Broker. The raw handle is valid only while `self` is alive and
    /// must never cross the Tauri IPC boundary. Callers must use handle-relative
    /// NT operations and must not reopen the selected path string.
    #[cfg(windows)]
    pub(crate) fn raw_handle(&self) -> *mut std::ffi::c_void {
        self.inner.raw_handle()
    }
}

/// Securely opens a picker-selected directory through handle-relative components.
pub fn open_selected_directory(path: &Path) -> io::Result<VerifiedDirectory> {
    #[cfg(windows)] { return windows::open_selected_directory(path); }
    #[cfg(not(windows))] { unsupported::open_selected_directory(path) }
}

/// Open a user-selected destination directory with handle-relative create rights.
/// Unsupported platforms fail closed; this is a grant substrate, not a writer.
pub fn open_selected_output_directory(path: &Path) -> io::Result<VerifiedOutputDirectory> {
    #[cfg(windows)] { return windows::open_selected_output_directory(path).map(VerifiedOutputDirectory::new); }
    #[cfg(not(windows))] { unsupported::open_selected_output_directory(path).map(VerifiedOutputDirectory::new) }
}

/// Securely create or open a local directory from its volume root. On Windows,
/// every component is opened relative to a pinned handle; other targets fail closed.
pub fn ensure_local_directory(path: &Path) -> io::Result<VerifiedDirectory> {
    #[cfg(windows)] { return windows::ensure_local_directory(path); }
    #[cfg(not(windows))] { unsupported::ensure_local_directory(path) }
}

/// Securely opens a picker-selected regular file through handle-relative components.
pub fn open_selected_file(path: &Path) -> io::Result<VerifiedFile> {
    #[cfg(windows)] { return windows::open_selected_file(path); }
    #[cfg(not(windows))] { unsupported::open_selected_file(path) }
}

/// Compatibility shim for the Stage 01 picker adapter. Replace Stage 01's
/// `secure_file` implementation with the re-export shown in APPLY_MAP.md.
pub fn open_picker_selected_file(path: &Path) -> io::Result<VerifiedFile> {
    open_selected_file(path)
}

/// Opens an application-controlled scratch/cache directory for child creation.
/// Must never be exposed as an IPC command or used for user-selected input.
pub fn open_internal_writable_directory(path: &Path) -> io::Result<VerifiedDirectory> {
    #[cfg(windows)] { return windows::open_internal_writable_directory(path); }
    #[cfg(not(windows))] { unsupported::open_internal_writable_directory(path) }
}

/// Query free bytes available to the current user on the volume containing a path.
/// This is used only for preflight/resource protection, never as a path authority.
#[cfg(windows)]
pub(crate) fn available_space_bytes(path: &Path) -> io::Result<u64> {
    windows::available_space_bytes(path)
}

#[cfg(not(windows))]
pub(crate) fn available_space_bytes(_path: &Path) -> io::Result<u64> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Free-space query is available only on Windows"))
}
