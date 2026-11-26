use axum::Router;

use crate::{graphql::{handler::graphql_handler, playground::graphql_playground, schema::create_schema}, store::AppState};

pub fn register_graph_v1_routes(
    config: AppState
) -> Router {
    let schema = create_schema(config.clone());

    Router::new()
        .with_state(config.clone())
        .route(
            "/graphql",
            axum::routing::post(graphql_handler),
        )
        .route(
            "/playground",
            axum::routing::get(graphql_playground),
        )
        .with_state(schema)           
}