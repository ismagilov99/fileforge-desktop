use crate::models::{CopyRequest, HashResult};
use crate::operations::{copy, hash};
use crate::operations::progress::emit_terminal;
use crate::state::TaskRegistry;
use rfd::AsyncFileDialog;
use std::path::PathBuf;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn pick_files() -> Option<Vec<String>> {
    let selected = AsyncFileDialog::new().pick_files().await?;
    Some(
        selected
            .into_iter()
            .map(|file| file.path().to_string_lossy().into_owned())
            .collect(),
    )
}

#[tauri::command]
pub async fn pick_folder() -> Option<String> {
    let selected = AsyncFileDialog::new().pick_folder().await?;
    Some(selected.path().to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn pick_zip_save_path() -> Option<String> {
    let selected = AsyncFileDialog::new()
        .add_filter("ZIP archive", &["zip"])
        .save_file()
        .await?;
    Some(selected.path().to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn hash_file(
    app: AppHandle,
    state: State<'_, TaskRegistry>,
    operation_id: String,
    path: String,
) -> Result<HashResult, String> {
    let registry = state.inner().clone();
    let cancellation = registry.begin(&operation_id)?;
    let task_id = operation_id.clone();

    let app_for_worker = app.clone();
    let worker_result = tauri::async_runtime::spawn_blocking(move || {
        hash::sha256_file(&app_for_worker, &task_id, PathBuf::from(path), cancellation)
    })
    .await;

    registry.finish(&operation_id);
    match worker_result {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(message)) => {
            let status = if message.contains("Операция отменена") { "cancelled" } else { "failed" };
            emit_terminal(&app, &operation_id, status);
            Err(message)
        }
        Err(error) => {
            emit_terminal(&app, &operation_id, "failed");
            Err(format!("Задача SHA-256 завершилась аварийно: {error}"))
        }
    }
}

#[tauri::command]
pub async fn copy_items(
    app: AppHandle,
    state: State<'_, TaskRegistry>,
    request: CopyRequest,
) -> Result<crate::models::OperationSummary, String> {
    let registry = state.inner().clone();
    let cancellation = registry.begin(&request.operation_id)?;
    let task_id = request.operation_id.clone();

    let app_for_worker = app.clone();
    let worker_result = tauri::async_runtime::spawn_blocking(move || {
        copy::execute(&app_for_worker, request, cancellation)
    })
    .await;

    registry.finish(&task_id);
    match worker_result {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(message)) => {
            let status = if message.contains("Операция отменена") { "cancelled" } else { "failed" };
            emit_terminal(&app, &task_id, status);
            Err(message)
        }
        Err(error) => {
            emit_terminal(&app, &task_id, "failed");
            Err(format!("Задача копирования завершилась аварийно: {error}"))
        }
    }
}

#[tauri::command]
pub fn cancel_operation(
    state: State<'_, TaskRegistry>,
    operation_id: String,
) -> Result<bool, String> {
    state.cancel(&operation_id)
}
