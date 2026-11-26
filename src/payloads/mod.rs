use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub timestamp: u64,
    pub capabilities: Capabilities,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StageSpace {
    pub index: Option<usize>,
    pub path: PathBuf,
    pub filesystem_id: Option<u64>,
    pub total_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub directory_bytes: Option<u64>,
    pub file_count: Option<u64>,
    pub effective_capacity_bytes: Option<u64>,
    pub error: Option<String>,
    pub directory_error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapacitySummary {
    pub filesystem_count: usize,
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub available_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryUsageSummary {
    pub configured_directory_count: usize,
    pub scanned_directory_count: usize,
    pub file_count: u64,
    pub total_bytes: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StagesResponse {
    pub stages: Vec<StageSpace>,
    pub io_directory: Option<StageSpace>,
    pub io_error: Option<String>,
    pub total_capacity: CapacitySummary,
    pub directory_usage: DirectoryUsageSummary,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    pub health_endpoint: bool,
    pub config_endpoint: bool,
    pub stages_endpoint: bool,
    pub files_endpoint: bool,
    pub migrate_endpoint: bool,
    pub events_endpoint: bool,
    pub policies_endpoint: bool,
}

#[derive(Serialize)]
pub struct ConfigError {
    pub error: String,
}

pub struct DirectoryUsage {
    pub bytes: u64,
    pub file_count: u64,
}
