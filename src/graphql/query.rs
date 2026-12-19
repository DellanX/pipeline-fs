use std::{collections::HashMap, path::Path};

use async_graphql::{Context, Object};

use crate::{config::pipeline::PipelineConfig, migration::PluginTypeInfo, payloads::{FileDescription, StorageDescription}, services::{filemeta, files}, store::AppState};


pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn version(&self) -> String {
        env!("CARGO_PKG_VERSION").to_string()
    }

    async fn config(&self, ctx: &Context<'_>) -> PipelineConfig {
        ctx.data:: <AppState>().unwrap()
            .config
            .read()
            .unwrap()
            .clone()
    }

    async fn filesystems(&self, ctx: &Context<'_>) -> Vec<StorageDescription> {
        let config = ctx.data::<AppState>().unwrap().config.read().unwrap();
        let mut paths: Vec<String> = vec![
            config.root.path.clone(),
            config.anchor.path.clone()];
        paths.extend(config.nodes.iter().map(|n|n.path.clone()));
        
        let filesystems = paths.iter().map(|path| {
            let storage = filemeta::storage_info(Path::new(path)).unwrap();
            (storage.id, storage)
        });

        let mut unique_filesystems: HashMap<u64, StorageDescription> = HashMap::new();
        unique_filesystems.extend(filesystems);
        unique_filesystems.into_values().collect()
    }

    async fn files_stack(&self, ctx: &Context<'_>, subpath: String) -> Vec<String> {
        files::get_stack(ctx.data:: <AppState>().unwrap(), &subpath)
            .iter()
            .map(|p| p.get_path_str())
            .collect::<Vec<_>>()
    }

    async fn files_directory_stack(&self, ctx: &Context<'_>, subpath: String) -> Vec<FileDescription> {
        files::directory_stack(ctx.data:: <AppState>().unwrap(), &subpath)
    }

    async fn files_directory_resolved(&self, ctx: &Context<'_>, subpath: String) -> Vec<FileDescription> {
        files::directory_resolved(ctx.data:: <AppState>().unwrap(), &subpath)
    }

    async fn files_directory(&self, ctx: &Context<'_>, subpath: String) -> Vec<FileDescription> {
        files::directory(ctx.data:: <AppState>().unwrap(), &subpath)
    }

    async fn files_file(&self, ctx: &Context<'_>, subpath: String) -> Option<FileDescription> {
        files::file(ctx.data:: <AppState>().unwrap(), &subpath)
    }

    async fn files_exist(&self, ctx: &Context<'_>, subpath: String) -> bool {
        files::exists(ctx.data:: <AppState>().unwrap(), &subpath)
    }

    async fn files_resolve_file(&self, ctx: &Context<'_>, subpath: String) -> Option<String> {
        match files::resolve_file(ctx.data:: <AppState>().unwrap(), &subpath) {
            Some(path) => Some(path.to_string_lossy().into_owned()),
            None => None
        }
    }

    async fn files_path(&self, ctx: &Context<'_>, subpath: String) -> Option<String> {
        match files::path(ctx.data:: <AppState>().unwrap(), &subpath) {
            Some(path) => Some(path.to_string_lossy().into_owned()),
            None => None
        }
    }

    async fn files_directory_walk(&self, ctx: &Context<'_>, subpath: String) -> Vec<FileDescription> {
        files::directory_walk(ctx.data:: <AppState>().unwrap(), &subpath)
    }

    /// Built-in/registered migration plugin types (triggers/conditions/actions).
    /// External injection is done by compiling a Rust plugin that registers types.
    async fn migration_plugin_types(&self, ctx: &Context<'_>) -> Vec<PluginTypeInfo> {
        ctx.data::<AppState>().unwrap().migration_registry.list_plugin_types()
    }
}