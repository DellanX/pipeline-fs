use axum::{Router, http::{HeaderValue, Method}};
use tower_http::cors::CorsLayer;

use crate::store::AppState;

pub mod apiv1;
pub mod ui;
pub mod graphv1;
pub mod s3;

pub async fn serve_routes(state: &AppState){
    let allowed_origins = state
        .config
        .read()
        .unwrap()
        .server
        .allowed_cors_origins();

    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|origin| match origin.parse::<HeaderValue>() {
            Ok(value) => Some(value),
            Err(_) => {
                eprintln!("Ignoring invalid CORS origin: {origin}");
                None
            }
        })
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::HEAD,
            Method::OPTIONS,
        ])
        .allow_headers(tower_http::cors::Any);

    let router = Router::new()
        .nest("/api/v1", apiv1::register_apiv1_routes())
        .nest("/graph/v1", graphv1::register_graph_v1_routes(state))
        .nest_service("/s3", s3::register_s3_routes(state))
        .fallback_service(ui::register_ui_routes())
        .layer(cors);
    
    let port = state.config.read().unwrap().server.port.unwrap_or(8081);
    let listener = tokio::net::TcpListener::bind(&format!("0.0.0.0:{}", port))
        .await
        .unwrap();
    axum::serve(listener, router.into_make_service())
        .await
        .unwrap();
}
