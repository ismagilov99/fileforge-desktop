use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskSpaceInfo {
    pub path: String,
    pub available_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HashResult {
    pub path: String,
    pub algorithm: &'static str,
    pub digest_hex: String,
    pub bytes_read: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyRequest {
    pub operation_id: String,
    pub source_paths: Vec<String>,
    pub destination_directory: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZipRequest {
    pub operation_id: String,
    pub source_paths: Vec<String>,
    pub output_path: String,
    pub compression: CompressionMode,
    pub compression_level: u8,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompressionMode {
    Store,
    Deflate,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationProgress {
    pub operation_id: String,
    pub status: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub bytes_per_second: u64,
    pub eta_seconds: Option<u64>,
    pub current_item: Option<String>,
    pub items_done: usize,
    pub items_total: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OperationSummary {
    pub operation_id: String,
    pub output_paths: Vec<String>,
    pub files_processed: usize,
    pub directories_processed: usize,
    pub bytes_processed: u64,
    pub sha256: Option<String>,
}
