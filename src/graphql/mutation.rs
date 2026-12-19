use async_graphql::{Context, Object};

use crate::{config::{migration::MigrationConfig, mount::MountConfig, pipeline::PipelineConfig, policy::PolicyConfig, server::ServerConfig, stage::{StageConfig, StageData}}, migration::{MigrationRunResult, RunCause, manual, run_manual_migration}, store::AppState};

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

    /// Manually execute a migration for an edge, bypassing triggers/rules/conditions/actions.
    /// `edge_id` may be a configured edge id or "root->anchor" for the fixed ingress edge.
    async fn run_migration(
        &self,
        ctx: &Context<'_>,
        edge_id: String,
    ) -> async_graphql::Result<MigrationRunResult> {
        let state = ctx.data::<AppState>().unwrap().clone();
        tokio::task::spawn_blocking(move || manual::run_manual_migration(&state, &edge_id))
            .await
            .map_err(|e| async_graphql::Error::new(format!("migration task failed: {e}")))?
            .map_err(async_graphql::Error::new)
    }

    /// Run a migration edge with full evaluation (conditions + pre/post actions).
    /// cause_kind defaults to "api". Manual bypass remains available via runMigration.
    async fn run_migration_edge(
        &self,
        ctx: &Context<'_>,
        edge_id: String,
        cause_kind: Option<String>,
        trigger_id: Option<String>,
    ) -> async_graphql::Result<MigrationRunResult> {
        let state = ctx.data::<AppState>().unwrap().clone();
        let kind = cause_kind.unwrap_or_else(|| "api".to_string());
        let cause = RunCause { kind, trigger_id, trigger_type: None, upstream_edge_id: None };
        tokio::task::spawn_blocking(move || manual::run_edge(&state, &edge_id, &cause, None))
            .await
            .map_err(|e| async_graphql::Error::new(format!("migration task failed: {e}")))?
            .map_err(async_graphql::Error::new)
    }
}