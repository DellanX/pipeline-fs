use std::path::Path;
use std::{convert::Infallible, path::PathBuf};

use axum::Json;
use axum::http::StatusCode;
use axum::response::IntoResponse;

use crate::config::pipeline::PipelineConfig;
use crate::payloads::{StageSpace, StagesResponse};
use crate::services::configuration::config_error_response;
use crate::services::filemeta::{directory_usage, directory_usage_summary, filesystem_space, total_capacity};

pub async fn get_stages(config_path: &Path) -> Result<impl IntoResponse, Infallible> {
    let config = match PipelineConfig::load_or_create(config_path) {
        Ok(config) => config,
        Err(error) => {
            return Ok(config_error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to read stage configuration: {error}"),
            ));
        }
    };

    let stages = config
        .nodes
        .iter()
        .enumerate()
        .map(|(index, stage)| stage_space(Some(index), PathBuf::from(stage.path.clone())))
        .collect::<Vec<_>>();

    let io_directory = None;
    let io_error = Some("IO directory is configured in system.io_directory.".to_string());

    let total_capacity = total_capacity(
        stages
            .iter()
            .chain(io_directory.iter())
            .filter(|space| space.filesystem_id.is_some() && space.total_bytes.is_some()),
    );
    let directory_usage = directory_usage_summary(stages.iter(), stages.len());
    let data = StagesResponse {
        stages,
        io_directory,
        io_error,
        total_capacity,
        directory_usage,
    };
    Ok(Json(data).into_response())
}

pub fn stage_space(index: Option<usize>, path: PathBuf) -> StageSpace {
    let (filesystem_id, total_bytes, used_bytes, available_bytes, error) =
        match filesystem_space(&path) {
            Ok((filesystem_id, total_bytes, used_bytes, available_bytes)) => (
                Some(filesystem_id),
                Some(total_bytes),
                Some(used_bytes),
                Some(available_bytes),
                None,
            ),
            Err(error) => (
                None,
                None,
                None,
                None,
                Some(format!("Unable to read filesystem space: {error}")),
            ),
        };

    let (directory_bytes, file_count, directory_error) = match directory_usage(&path) {
        Ok(usage) => (Some(usage.bytes), Some(usage.file_count), None),
        Err(error) => (
            None,
            None,
            Some(format!("Unable to read directory usage: {error}")),
        ),
    };

    let effective_capacity_bytes = total_bytes
        .zip(used_bytes)
        .zip(directory_bytes)
        .map(|((total, used), directory)| total.saturating_sub(used).saturating_add(directory));

    StageSpace {
        index,
        path,
        filesystem_id,
        total_bytes,
        used_bytes,
        available_bytes,
        directory_bytes,
        file_count,
        effective_capacity_bytes,
        error,
        directory_error,
    }
}