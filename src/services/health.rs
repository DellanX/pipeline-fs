use std::convert::Infallible;

use axum::{Json, response::IntoResponse};

use crate::payloads::{Capabilities, HealthResponse};

pub async fn health_check() -> Result<impl IntoResponse, Infallible> {
    let response = HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        capabilities: Capabilities {
            health_endpoint: true,
            config_endpoint: false,
            stages_endpoint: false,
            files_endpoint: false,
            migrate_endpoint: false,
            events_endpoint: false,
            policies_endpoint: false,
        },
    };

    Ok(Json(&response).into_response())
}