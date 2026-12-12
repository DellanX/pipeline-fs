use axum::{Router, http::{HeaderValue, Method}};
use tower_http::cors::CorsLayer;

use crate::store::AppState;

pub mod apiv1;
pub mod ui;
pub mod graphv1;
pub mod s3;

pub async fn serve_routes(state: &AppState){
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:5173"
                .parse::<HeaderValue>()
                .unwrap(),
        ])
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
        ])
        .allow_headers(tower_http::cors::Any);

    let router = Router::new()
        .nest("/api/v1", apiv1::register_apiv1_routes())
        .nest("/graph/v1", graphv1::register_graph_v1_routes(state))
        .nest("/s3", s3::register_s3_routes(state))
        .fallback_service(ui::register_ui_routes())
        .layer(cors);
    
    let port = state.config.read().unwrap().server.port.unwrap_or(8080);
    let listener = tokio::net::TcpListener::bind(&format!("0.0.0.0:{}", port))
        .await
        .unwrap();
    axum::serve(listener, router.into_make_service())
        .await
        .unwrap();
}