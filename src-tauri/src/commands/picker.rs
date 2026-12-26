//! Narrow picker -> verified handle -> opaque grant -> hash flow.
//! No frontend-supplied path is accepted by either command.

#[cfg(test)]
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::security::gates::AdmissionGates;
use crate::security::grants::{GrantDescriptor, GrantKind, GrantMetadata, GrantRegistry, GrantUse};
use crate::security::directory_broker::operation_registry::DirectoryOperationRegistry;
use crate::security::secure_file::{open_picker_selected_file, VerifiedFile};

const INPUT_GRANT_TTL: Duration = Duration::from_secs(10 * 60);
const HASH_CHUNK_BYTES: usize = 1024 * 1024;

/// Opens the native OS picker and returns a window-bound opaque grant.
/// The picker path never crosses the IPC boundary.
#[tauri::command]
pub async fn pick_input_file(
    window: WebviewWindow,
    app: AppHandle,
    grants: State<'_, GrantRegistry>,
    gates: State<'_, AdmissionGates>,
) -> Result<Option<GrantDescriptor>, String> {
    let picker_permit = gates
        .try_picker()
        .ok_or_else(|| "A native file picker is already open".to_owned())?;
    let registry = grants.inner().clone();
    let app_handle = app.clone();
    let owner_window = window.label().to_owned();

    tauri::async_runtime::spawn_blocking(move || {
        let _picker_permit = picker_permit;
        let Some(selected_path) = rfd::FileDialog::new().pick_file() else {
            return Ok(None);
        };
        // A native dialog may outlive its WebView. Never issue a grant to a
        // window that was destroyed while the OS picker was open.
        if app_handle.get_webview_window(&owner_window).is_none() {
            return Ok(None);
        }

        let display_name = selected_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Selected file".to_owned());

        let verified = open_picker_selected_file(&selected_path)
            .map_err(|_| "The selected file could not be opened safely".to_owned())?;
        let size_bytes = verified.size_bytes_at_open();

        registry
            .issue(
                &owner_window,
                GrantMetadata {
                    display_name,
                    kind: GrantKind::InputFile,
                    size_bytes: Some(size_bytes),
                },
                [GrantUse::HashInput],
                INPUT_GRANT_TTL,
                Arc::new(verified),
            )
            .map(Some)
            .map_err(|_| "A secure file permission could not be created".to_owned())
    })
    .await
    .map_err(|_| "The native file picker task failed".to_owned())?
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HashResult {
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub bytes_processed: u64,
    pub sha256: String,
}

/// Consumes the one-shot grant and hashes the already-open handle.
/// The frontend cannot choose or change a filesystem path.
#[tauri::command]
pub async fn hash_granted_file(
    window: WebviewWindow,
    grants: State<'_, GrantRegistry>,
    gates: State<'_, AdmissionGates>,
    operations: State<'_, DirectoryOperationRegistry>,
    grant_id: String,
    operation_id: String,
) -> Result<HashResult, String> {
    let owner = window.label().to_owned();
    let cancellation = operations.begin(&owner, &operation_id)?;
    let _operation_guard = HashOperationGuard {
        registry: operations.inner().clone(),
        owner: owner.clone(),
        operation_id: operation_id.clone(),
    };
    let hash_permit = gates
        .try_hash()
        .ok_or_else(|| "The native operation capacity is currently full".to_owned())?;
    let verified = grants
        .acquire_once::<VerifiedFile>(
            &grant_id,
            &owner,
            GrantUse::HashInput,
            GrantKind::InputFile,
        )
        .map_err(|_| "The file permission is invalid, expired, or not authorized".to_owned())?;
    let worker_cancellation = Arc::clone(&cancellation);

    let result = tauri::async_runtime::spawn_blocking(move || {
        let _hash_permit = hash_permit;
        hash_verified_file(&verified, &worker_cancellation)
    })
    .await
    .map_err(|_| "The hash operation task failed".to_owned())?;
    if !operations.complete(&owner, &operation_id)? {
        return Err("Hash operation cancelled".to_owned());
    }
    result
}

#[tauri::command]
pub fn cancel_native_hash(
    window: WebviewWindow,
    operations: State<'_, DirectoryOperationRegistry>,
    operation_id: String,
) -> Result<bool, String> {
    operations.cancel(window.label(), &operation_id)
}

struct HashOperationGuard {
    registry: DirectoryOperationRegistry,
    owner: String,
    operation_id: String,
}

impl Drop for HashOperationGuard {
    fn drop(&mut self) {
        self.registry.finish(&self.owner, &self.operation_id);
    }
}


#[cfg(windows)]
fn hash_verified_file(verified: &VerifiedFile, cancellation: &AtomicBool) -> Result<HashResult, String> {
    check_hash_cancelled(cancellation)?;
    let before = verified.refresh_metadata()
        .map_err(|_| "The selected file metadata could not be verified".to_owned())?;
    let opened = verified.metadata();
    if before.identity != opened.identity
        || before.size_bytes != opened.size_bytes
        || before.last_write_time_100ns != opened.last_write_time_100ns
        || before.change_time_100ns != opened.change_time_100ns
        || before.attributes != opened.attributes
    {
        return Err("The selected file changed before hashing; select it again".to_owned());
    }
    // Use the verified wrapper's serialized explicit-offset API. Windows
    // seek_read updates the shared file cursor, so VerifiedFile guards the
    // seek/read pair with an internal mutex and does not expose raw File access.
    let result = hash_verified_file_at(verified, cancellation)?;
    check_hash_cancelled(cancellation)?;
    let after = verified.refresh_metadata()
        .map_err(|_| "The selected file metadata could not be rechecked".to_owned())?;
    if result.bytes_processed != before.size_bytes
        || after.identity != before.identity
        || after.size_bytes != before.size_bytes
        || after.last_write_time_100ns != before.last_write_time_100ns
        || after.change_time_100ns != before.change_time_100ns
        || after.attributes != before.attributes
    {
        return Err("The selected file changed while hashing; the digest was discarded".to_owned());
    }
    Ok(result)
}

#[cfg(not(windows))]
fn hash_verified_file(_verified: &VerifiedFile, _cancellation: &AtomicBool) -> Result<HashResult, String> {
    Err("Secure file hashing is available only on Windows".to_owned())
}

#[cfg(windows)]
fn hash_verified_file_at(
    verified: &VerifiedFile,
    cancellation: &AtomicBool,
) -> Result<HashResult, String> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; HASH_CHUNK_BYTES];
    let mut offset = 0u64;

    loop {
        check_hash_cancelled(cancellation)?;
        let read = verified
            .read_at(&mut buffer, offset)
            .map_err(|_| "The selected file could not be read".to_owned())?;
        if read == 0 {
            break;
        }
        offset = offset
            .checked_add(read as u64)
            .ok_or_else(|| "File size counter overflow".to_owned())?;
        hasher.update(&buffer[..read]);
    }

    Ok(HashResult {
        bytes_processed: offset,
        sha256: hex::encode(hasher.finalize()),
    })
}

#[cfg(test)]
fn hash_reader(mut reader: impl Read, cancellation: &AtomicBool) -> Result<HashResult, String> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; HASH_CHUNK_BYTES];
    let mut bytes_processed = 0u64;

    loop {
        check_hash_cancelled(cancellation)?;
        let read = reader
            .read(&mut buffer)
            .map_err(|_| "The selected file could not be read".to_owned())?;
        if read == 0 {
            break;
        }
        bytes_processed = bytes_processed
            .checked_add(read as u64)
            .ok_or_else(|| "File size counter overflow".to_owned())?;
        hasher.update(&buffer[..read]);
    }

    Ok(HashResult {
        bytes_processed,
        sha256: hex::encode(hasher.finalize()),
    })
}

fn check_hash_cancelled(cancellation: &AtomicBool) -> Result<(), String> {
    if cancellation.load(Ordering::Acquire) {
        Err("Hash operation cancelled".to_owned())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn hashes_known_sha256_vector() {
        let cancellation = AtomicBool::new(false);
        let result = hash_reader(Cursor::new(b"abc"), &cancellation).expect("hash should succeed");
        assert_eq!(result.bytes_processed, 3);
        assert_eq!(
            result.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn cancellation_stops_hash_before_reading() {
        let cancellation = AtomicBool::new(true);
        assert_eq!(hash_reader(Cursor::new(b"not read"), &cancellation).unwrap_err(), "Hash operation cancelled");
    }

    #[test]
    fn hashes_empty_input() {
        let cancellation = AtomicBool::new(false);
        let result = hash_reader(Cursor::new(b""), &cancellation).expect("hash should succeed");
        assert_eq!(result.bytes_processed, 0);
        assert_eq!(
            result.sha256,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}


/// Releases a selected-file capability when the user removes it from the UI.
#[tauri::command]
pub fn revoke_file_grant(
    window: WebviewWindow,
    grants: State<'_, GrantRegistry>,
    grant_id: String,
) -> Result<bool, String> {
    grants
        .revoke(&grant_id, window.label())
        .map_err(|_| "The file permission registry is unavailable".to_owned())
}
