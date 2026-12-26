//! Replace Stage 01's `secure_file/mod.rs` with this compatibility facade.
//! The old path-based `secure_file/windows.rs` implementation must be deleted
//! from the active build. All picker-selected files must use secure_path.
pub use crate::security::secure_path::{FileIdentity, VerifiedFile};
use std::io;
use std::path::Path;

pub fn open_picker_selected_file(path: &Path) -> io::Result<VerifiedFile> {
    crate::security::secure_path::open_selected_file(path)
}
