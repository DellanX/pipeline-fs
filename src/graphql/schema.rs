use async_graphql::{
    EmptySubscription,
    Schema,
};

use crate::store::AppState;

use super::{
    query::QueryRoot,
    mutation::MutationRoot,
};

pub type PipelineSchema =
    Schema<
        QueryRoot,
        MutationRoot,
        EmptySubscription,
    >;

pub fn create_schema(config: &AppState) -> PipelineSchema {
    Schema::build(
        QueryRoot,
        MutationRoot,
        EmptySubscription,
    )
    .data(config.clone())
    .finish()
}