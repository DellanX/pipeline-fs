use async_graphql::{Context, Object};

use crate::{config::{pipeline::PipelineConfig, server::ServerConfig}, store::AppState};

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn update_config(
        &self,
        ctx: &Context<'_>,
        input: PipelineConfig,
    ) -> PipelineConfig {
       let state = ctx.data::<AppState>().unwrap();

        let mut _config = state.config.write().unwrap();
        *_config = input.clone(); input.clone()
    }

    async fn update_server(
        &self,
        ctx: &Context<'_>,
        input: ServerConfig,
    ) -> ServerConfig {
        ctx.data::<AppState>()
            .unwrap()
            .config
            .write()
            .unwrap()
            .update_server(input)
            .clone()
    }
}