use axum::{Router, error_handling::HandleError, http::StatusCode};
use s3s::{HttpError, service::S3ServiceBuilder};

use crate::{services::s3::backend, store::AppState};

pub fn register_s3_routes(state: &AppState) -> Router {
    let s3_service = S3ServiceBuilder::new(backend::PipelineFsS3 { state: state.clone() }).build();
    
    let service = HandleError::new(
        s3_service,
        |_err: HttpError| async move {
            StatusCode::INTERNAL_SERVER_ERROR
        },
    );
    
    Router::new().fallback_service(service)
}
