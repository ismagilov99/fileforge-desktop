use crate::models::ZipRequest;
use crate::operations::zip;
use crate::operations::progress::emit_terminal;
use crate::state::TaskRegistry;
use tauri::{AppHandle, State};

#[tauri::command]
pub async fn create_zip(
    app: AppHandle,
    state: State<'_, TaskRegistry>,
    request: ZipRequest,
) -> Result<crate::models::OperationSummary, String> {
    let registry = state.inner().clone();
    let cancellation = registry.begin(&request.operation_id)?;
    let task_id = request.operation_id.clone();

    let app_for_worker = app.clone();
    let worker_result = tauri::async_runtime::spawn_blocking(move || {
        zip::execute(&app_for_worker, request, cancellation)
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
            Err(format!("Задача архивации завершилась аварийно: {error}"))
        }
    }
}
