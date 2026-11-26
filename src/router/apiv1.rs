use axum::Router;
use axum::routing::{get, put};

use crate::services::configuration::{get_config, update_config};
use crate::services::health::health_check;

pub fn register_api_v1_routes(config_path: String) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .route("/config", get({
            let value = config_path.clone();
            move || get_config(value.clone())
        }))
        .route("/config", put({
            let value = config_path.clone();
            move |body| update_config(value.clone(), body)
        }))
}
