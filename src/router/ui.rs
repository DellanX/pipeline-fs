use axum::Router;
use tower_http::services::{ServeDir, ServeFile};

pub fn register_ui_routes() -> Router {
    let serve_dir = ServeDir::new("ui/dist")
        .not_found_service(ServeFile::new("ui/dist/index.html"));

    Router::new().fallback_service(serve_dir)
}
