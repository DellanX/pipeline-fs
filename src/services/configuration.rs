
use std::convert::Infallible;
use std::path::Path;

use crate::config::pipeline::PipelineConfig;
use crate::payloads::ConfigError;
use axum::Json;
use axum::body::Body;
use axum::http::{Response, StatusCode};
use axum::response::IntoResponse;

pub fn config_error_response(_: StatusCode, message: String) -> Response<Body> {
    Json(ConfigError { error: message }).into_response()
}

pub async fn get_config(config_path: &Path) -> Result<impl IntoResponse, Infallible> {
    match PipelineConfig::load_or_create(config_path) {
        Ok(config) => Ok(Json(&config).into_response()),
        Err(error) => Ok(config_error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to read configuration: {error}"),
        )),
    }
}

pub async fn update_config(
    config_path: &Path,
    config: Json<PipelineConfig>,
) -> Result<impl IntoResponse, Infallible> {
    match PipelineConfig::save(&config, config_path) {
        Ok(config) => Ok(Json(&config).into_response()),
        Err(error) => Ok(config_error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Failed to read configuration: {error}"),
        )),
    }
}