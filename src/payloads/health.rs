use serde::Serialize;

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub version: &'static str,
    pub timestamp: u64,
    pub capabilities: HealthCapabilities,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthCapabilities {
    pub config_endpoint: bool,
    pub graph_v1: bool,
    pub s3: bool,
}
