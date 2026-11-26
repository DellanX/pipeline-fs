use axum::response::Html;

use async_graphql::http::{
    playground_source,
    GraphQLPlaygroundConfig,
};

pub async fn graphql_playground() -> Html<String> {
    Html(
        playground_source(
            GraphQLPlaygroundConfig::new(
                "/graph/v1/graphql",
            ),
        )
    )
}