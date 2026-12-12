use async_graphql::{Context, Object};

use crate::{config::{migration::MigrationConfig, mount::MountConfig, pipeline::PipelineConfig, policy::PolicyConfig, server::ServerConfig, stage::{StageConfig, StageData}}, store::AppState};

pub struct MutationRoot;

#[Object]
impl MutationRoot {
    async fn update_config(
        &self,
        ctx: &Context<'_>,
        input: PipelineConfig,
    ) -> PipelineConfig {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                *cfg = input.clone();
                input.clone()
            })
    }

    async fn update_server(
        &self,
        ctx: &Context<'_>,
        input: ServerConfig,
    ) -> ServerConfig {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.update_server(input)
            })
    }

    async fn update_root(
        &self,
        ctx: &Context<'_>,
        input: MountConfig
    ) -> MountConfig {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(
                |cfg| {
                    cfg.update_root(input)
                })
    }

    async fn update_anchor(
        &self,
        ctx: &Context<'_>,
        input: MountConfig
    ) -> MountConfig {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.update_anchor(input)
            })
    }

    async fn update_anchor_policy(
        &self,
        ctx: &Context<'_>,
        input: PolicyConfig
    ) -> PolicyConfig {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.update_anchor_policy(input)
            })
    }

    async fn create_stage(
        &self,
        ctx: &Context<'_>,
        input: StageData
    ) -> StageConfig {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.create_stage(input)
            })
    }

    async fn update_stage(
        &self,
        ctx: &Context<'_>,
        input: StageConfig
    ) -> Option<StageConfig> {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.update_stage(input)
            })
    }

    async fn delete_stage(
        &self,
        ctx: &Context<'_>,
        input: String
    ) -> Option<StageConfig> {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.delete_stage(input)
            })
    }

    async fn create_migration(
        &self,
        ctx: &Context<'_>,
        input: MigrationConfig
    ) -> MigrationConfig {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.create_migration(input)
            })
    }

    async fn update_migration(
        &self,
        ctx: &Context<'_>,
        input: MigrationConfig
    ) -> Option<MigrationConfig> {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.update_migration(input)
            })
    }

    async fn delete_migration(
        &self,
        ctx: &Context<'_>,
        input: String
    ) -> Option<MigrationConfig> {
        ctx.data::<AppState>()
            .unwrap()
            .mutate_config_optimistic(|cfg| {
                cfg.delete_migration(input)
            })
    }
}