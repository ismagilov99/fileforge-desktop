// Re-export only the Windows-only primitives required by the parent broker.
// The FFI and record validation are centralized in secure_path/windows.rs.
pub(super) use crate::security::secure_path::windows::{
    enumerate_directory, open_relative_component, query_metadata,
    EnumeratedName, OpenedObject, VerifiedFile,
};
