//! Tauri v2 command adapter. Merge these handlers into the reviewed command surface.
//! No command receives a source path from JavaScript.

use crate::security::directory_broker::{DirectoryBroker, DirectoryPage, DirectoryScanProgress};
use crate::security::gates::AdmissionGates;
use crate::security::grants::{GrantDescriptor, GrantKind, GrantMetadata, GrantRegistry, GrantUse};
use crate::security::directory_broker::operation_registry::DirectoryOperationRegistry;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

const DIRECTORY_GRANT_TTL: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryPickResponse {
    pub grant: GrantDescriptor,
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub directories_scanned: u64,
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub files_discovered: u64,
    #[serde(serialize_with = "crate::security::serialization::u64_as_decimal")]
    pub total_bytes: u64,
}

/// Opens the OS directory picker, scans the selected directory in a blocking
/// worker and returns only an opaque window-bound grant + aggregate counters.
#[tauri::command]
pub async fn pick_input_directory(
    window: WebviewWindow,
    app: AppHandle,
    grants: State<'_, GrantRegistry>,
    gates: State<'_, AdmissionGates>,
    operations: State<'_, DirectoryOperationRegistry>,
    operation_id: String,
) -> Result<Option<DirectoryPickResponse>, String> {
    let owner = window.label().to_owned();
    let cancellation = operations.begin(&owner, &operation_id)?;
    let _operation_guard = OperationGuard { registry: operations.inner().clone(), owner: owner.clone(), operation_id: operation_id.clone() };
    let picker_permit = gates.try_picker().ok_or_else(|| "A native picker is already open".to_owned())?;
    let selected = tauri::async_runtime::spawn_blocking(move || {
        let _permit = picker_permit;
        rfd::FileDialog::new().pick_folder()
    }).await.map_err(|_| "Native folder picker task failed".to_owned())?;
    let Some(selected_path) = selected else { return Ok(None); };
    if cancellation.load(std::sync::atomic::Ordering::Acquire) {
        return Err("Directory scan cancelled".to_owned());
    }
    let scan_permit = gates.try_directory_scan().ok_or_else(|| "A directory scan is already running".to_owned())?;
    let cache_root = app.path().app_cache_dir().map_err(|_| "Application cache directory is unavailable".to_owned())?;
    // Securely create missing cache components from the local volume root;
    // never use create_dir_all or follow a reparse point. This handle is held
    // through scanning and grant creation, pinning the cache path against rename.
    let _cache_root_handle = crate::security::secure_path::ensure_local_directory(&cache_root)
        .map_err(|_| "Application cache directory could not be created or opened safely".to_owned())?;

    let scan_path: PathBuf = selected_path.clone();
    let operation_for_worker = operation_id.clone();
    let app_for_worker = app.clone();
    let owner_for_worker = owner.clone();
    let worker_cancel = Arc::clone(&cancellation);
    let broker = tauri::async_runtime::spawn_blocking(move || {
        let _scan_permit = scan_permit;
        DirectoryBroker::scan_selected_directory(
            &scan_path,
            &cache_root,
            &worker_cancel,
            operation_for_worker,
            |progress: DirectoryScanProgress| {
                // Progress is a capability-scoped event: never broadcast one
                // window's operation metadata to unrelated WebViews.
                let _ = app_for_worker.emit_to(
                    owner_for_worker.as_str(),
                    "fileforge://directory-scan-progress",
                    progress,
                );
            },
        )
    }).await.map_err(|_| "Directory scan worker failed".to_owned())?
      .map_err(|_| "The selected folder could not be scanned safely; check permissions, filesystem support and concurrent changes".to_owned())?;
    if !operations.complete(&owner, &operation_id)? {
        return Err("Directory scan cancelled".to_owned());
    }
    if app.get_webview_window(&owner).is_none() {
        return Ok(None);
    }

    let summary = broker.summary();
    let display_name = broker.display_name().to_owned();
    let grant = grants.issue(
        &owner,
        GrantMetadata { display_name, kind: GrantKind::InputDirectory, size_bytes: Some(summary.total_bytes) },
        [GrantUse::EnumerateDirectory],
        DIRECTORY_GRANT_TTL,
        Arc::new(broker),
    ).map_err(|_| "A secure directory permission could not be created".to_owned())?;

    Ok(Some(DirectoryPickResponse {
        grant,
        directories_scanned: summary.directories_scanned,
        files_discovered: summary.files_discovered,
        total_bytes: summary.total_bytes,
    }))
}

#[tauri::command]
pub async fn list_input_directory(
    window: WebviewWindow,
    grants: State<'_, GrantRegistry>,
    grant_id: String,
    after_sequence: String,
    page_size: u32,
) -> Result<DirectoryPage, String> {
    let after_sequence = parse_sequence_cursor(&after_sequence)?;
    let broker = grants.acquire::<DirectoryBroker>(
        &grant_id,
        window.label(),
        GrantUse::EnumerateDirectory,
        GrantKind::InputDirectory,
    ).map_err(|_| "Directory permission is invalid, expired or not authorized".to_owned())?;
    tauri::async_runtime::spawn_blocking(move || broker.page(after_sequence, page_size))
        .await
        .map_err(|_| "Directory manifest page task failed".to_owned())?
        .map_err(|_| "Directory manifest is unavailable or incomplete".to_owned())
}

#[tauri::command]
pub fn cancel_directory_scan(
    window: WebviewWindow,
    operations: State<'_, DirectoryOperationRegistry>,
    operation_id: String,
) -> Result<bool, String> {
    operations.cancel(window.label(), &operation_id)
}

#[tauri::command]
pub fn revoke_input_directory(
    window: WebviewWindow,
    grants: State<'_, GrantRegistry>,
    grant_id: String,
) -> Result<bool, String> {
    grants.revoke(&grant_id, window.label())
        .map_err(|_| "Directory permission registry is unavailable".to_owned())
}

struct OperationGuard {
    registry: DirectoryOperationRegistry,
    owner: String,
    operation_id: String,
}

impl Drop for OperationGuard {
    fn drop(&mut self) { self.registry.finish(&self.owner, &self.operation_id); }
}

/// Parse an opaque decimal pagination cursor without accepting signs, whitespace,
/// exponent notation or values outside SQLite's positive signed 64-bit range.
fn parse_sequence_cursor(value: &str) -> Result<i64, String> {
    if value.is_empty()
        || value.len() > 19
        || !value.bytes().all(|byte| byte.is_ascii_digit())
        || (value.len() > 1 && value.starts_with('0'))
    {
        return Err("Directory cursor must be a canonical positive decimal integer".to_owned());
    }
    let parsed = value.parse::<i64>()
        .map_err(|_| "Directory cursor exceeds the supported range".to_owned())?;
    if parsed < 1 {
        return Err("Directory cursor must be positive".to_owned());
    }
    Ok(parsed)
}

#[cfg(test)]
mod cursor_tests {
    use super::parse_sequence_cursor;

    #[test]
    fn cursor_accepts_the_full_positive_sqlite_i64_range() {
        assert_eq!(parse_sequence_cursor("1").unwrap(), 1);
        assert_eq!(parse_sequence_cursor("9007199254740993").unwrap(), 9_007_199_254_740_993);
        assert_eq!(parse_sequence_cursor("9223372036854775807").unwrap(), i64::MAX);
    }

    #[test]
    fn cursor_rejects_noncanonical_or_out_of_range_values() {
        for invalid in ["", "0", "-1", "+1", " 1", "1.0", "1e3", "9223372036854775808", "0001"] {
            assert!(parse_sequence_cursor(invalid).is_err(), "accepted cursor: {invalid}");
        }
    }
}
