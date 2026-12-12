use axum::{Json, Router, routing::get};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::payloads::health::{HealthCapabilities, HealthResponse};

async fn health_check() -> Json<HealthResponse> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    Json(HealthResponse {
        status: "healthy",
        version: env!("CARGO_PKG_VERSION"),
        timestamp,
        capabilities: HealthCapabilities {
            config_endpoint: false,
            graph_v1: true,
            s3: true,
        },
    })
}

pub fn register_apiv1_routes() -> Router {
    Router::new().route("/health", get(health_check))
}
