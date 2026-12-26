use crate::models::OperationProgress;
use std::time::Instant;
use tauri::{AppHandle, Emitter};

pub const PROGRESS_EVENT: &str = "fileforge://progress";

pub fn emit_progress(
    app: &AppHandle,
    operation_id: &str,
    status: &str,
    bytes_done: u64,
    bytes_total: u64,
    current_item: Option<String>,
    items_done: usize,
    items_total: usize,
    started_at: Instant,
) {
    let elapsed = started_at.elapsed().as_secs_f64().max(0.001);
    let bytes_per_second = (bytes_done as f64 / elapsed).min(u64::MAX as f64) as u64;
    let remaining = bytes_total.saturating_sub(bytes_done);
    let eta_seconds = if bytes_per_second == 0 {
        None
    } else {
        Some(remaining / bytes_per_second)
    };

    let payload = OperationProgress {
        operation_id: operation_id.to_owned(),
        status: status.to_owned(),
        bytes_done,
        bytes_total,
        bytes_per_second,
        eta_seconds,
        current_item,
        items_done,
        items_total,
    };

    // The operation must continue even if the UI listener is temporarily absent.
    let _ = app.emit(PROGRESS_EVENT, payload);
}

/// Emits a terminal failure/cancellation state even when the worker exits before
/// producing its normal final progress event. The UI should keep the last running
/// progress snapshot and use this event only to close the operation state.
pub fn emit_terminal(app: &AppHandle, operation_id: &str, status: &str) {
    let payload = OperationProgress {
        operation_id: operation_id.to_owned(),
        status: status.to_owned(),
        bytes_done: 0,
        bytes_total: 0,
        bytes_per_second: 0,
        eta_seconds: None,
        current_item: None,
        items_done: 0,
        items_total: 0,
    };
    let _ = app.emit(PROGRESS_EVENT, payload);
}
