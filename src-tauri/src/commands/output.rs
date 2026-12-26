//! Native destination picker and opaque output-directory grants.
//! This module grants a handle only; it deliberately exposes no write command.

use crate::security::gates::AdmissionGates;
use crate::security::grants::{GrantDescriptor, GrantKind, GrantMetadata, GrantRegistry, GrantUse};
use crate::security::secure_path::open_selected_output_directory;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Manager, State, WebviewWindow};

const OUTPUT_DIRECTORY_GRANT_TTL: Duration = Duration::from_secs(10 * 60);

/// Opens the OS folder picker and returns only a window-bound opaque grant.
/// The selected path is consumed in the native process and never crosses IPC.
/// A selected directory is opened with create-child rights on its native handle,
/// while the selected directory and its ancestors are retained by native
/// handles. Rename remains allowed; future writes must be relative to the
/// retained destination handle.
#[tauri::command]
pub async fn pick_output_directory(
    window: WebviewWindow,
    app: AppHandle,
    grants: State<'_, GrantRegistry>,
    gates: State<'_, AdmissionGates>,
) -> Result<Option<GrantDescriptor>, String> {
    let picker_permit = gates
        .try_picker()
        .ok_or_else(|| "A native picker is already open".to_owned())?;
    let registry = grants.inner().clone();
    let app_handle = app.clone();
    let owner_window = window.label().to_owned();

    tauri::async_runtime::spawn_blocking(move || {
        let _picker_permit = picker_permit;
        let Some(selected_path) = rfd::FileDialog::new().pick_folder() else {
            return Ok(None);
        };

        // A native dialog may outlive its WebView. Never issue a late grant to
        // a destroyed window. The grant registry independently closes this race.
        if app_handle.get_webview_window(&owner_window).is_none() {
            return Ok(None);
        }

        let verified = open_selected_output_directory(&selected_path)
            .map_err(|_| "The selected destination folder cannot be opened safely on this filesystem".to_owned())?;
        let display_name = verified.display_name().to_owned();

        registry
            .issue(
                &owner_window,
                GrantMetadata {
                    display_name,
                    kind: GrantKind::OutputDirectory,
                    size_bytes: None,
                },
                [GrantUse::CopyDestination],
                OUTPUT_DIRECTORY_GRANT_TTL,
                Arc::new(verified),
            )
            .map(Some)
            .map_err(|_| "A secure destination permission could not be created".to_owned())
    })
    .await
    .map_err(|_| "The native destination picker task failed".to_owned())?
}

/// Revoke an unused destination grant when the user cancels or changes folders.
#[tauri::command]
pub fn revoke_output_directory(
    window: WebviewWindow,
    grants: State<'_, GrantRegistry>,
    grant_id: String,
) -> Result<bool, String> {
    grants
        .revoke(&grant_id, window.label())
        .map_err(|_| "The destination permission registry is unavailable".to_owned())
}
