//! Reviewed integration template. Merge with the current app setup; do not keep
//! legacy `copy_items` or `create_zip` commands that accept frontend path strings.
#![forbid(unsafe_op_in_unsafe_fn)]
use tauri::Manager;

mod commands;
pub mod security;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let grants = security::grants::GrantRegistry::default();
    let reaper = security::grants::GrantReaper::start(
        grants.clone(),
        std::time::Duration::from_secs(15),
    )?;

    let app = tauri::Builder::default()
        .manage(grants)
        .manage(reaper)
        .manage(security::gates::AdmissionGates::default())
        .manage(security::directory_broker::operation_registry::DirectoryOperationRegistry::default())
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                let state = window.state::<security::grants::GrantRegistry>();
                let _ = state.revoke_window(window.label());
                let operations = window.state::<security::directory_broker::operation_registry::DirectoryOperationRegistry>();
                let _ = operations.cancel_window(window.label());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::picker::pick_input_file,
            commands::picker::hash_granted_file,
            commands::picker::cancel_native_hash,
            commands::picker::revoke_file_grant,
            commands::directory::pick_input_directory,
            commands::directory::list_input_directory,
            commands::directory::cancel_directory_scan,
            commands::directory::revoke_input_directory,
            commands::output::pick_output_directory,
            commands::output::revoke_output_directory,
        ])
        .build(tauri::generate_context!())?;

    app.run(|app_handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            let operations = app_handle.state::<security::directory_broker::operation_registry::DirectoryOperationRegistry>();
            let _ = operations.cancel_all();
            let grants = app_handle.state::<security::grants::GrantRegistry>();
            let _ = grants.revoke_all();
        }
    });
    // Tauri's desktop App::run exits the process after RunEvent::Exit; grants
    // were explicitly revoked above, and the OS tears down the reaper thread.
    Ok(())
}
