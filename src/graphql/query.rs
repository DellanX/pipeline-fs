use async_graphql::{Context, Object};

use crate::{config::pipeline::PipelineConfig, store::AppState};

pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    async fn config(&self, ctx: &Context<'_>) -> PipelineConfig {
        let state = ctx.data::<AppState>().unwrap();

        state
            .config
            .read()
            .unwrap()
            .clone()
    }

    
}