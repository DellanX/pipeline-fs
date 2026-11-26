use tower_http::services::ServeDir;

pub fn register_ui_routes() -> ServeDir {
    ServeDir::new("ui/dist")
        .append_index_html_on_directories(true)
}