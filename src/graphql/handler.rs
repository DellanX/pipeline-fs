use axum::extract::State;
use async_graphql_axum::{
    GraphQLRequest,
    GraphQLResponse,
};

use crate::graphql::schema::PipelineSchema;

pub async fn graphql_handler(
    State(schema): State<PipelineSchema>,
    req: GraphQLRequest,
) -> GraphQLResponse {
    schema.execute(req.into_inner())
        .await
        .into()
}