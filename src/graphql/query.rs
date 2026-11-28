use std::{collections::HashMap, path::Path};

use async_graphql::{Context, Object};

use crate::{config::pipeline::PipelineConfig, payloads::{FileDescription, StorageDescription}, services::{filemeta, files}, store::AppState};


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

    async fn files_stat(&self, ctx: &Context<'_>, subpath: String) -> Vec<String> {
        let state = ctx.data::<AppState>().unwrap();
        files::stat(state, subpath).iter().map(|p| p.to_string_lossy().into_owned()).collect::<Vec<_>>()
    }

    async fn files_directory(&self, ctx: &Context<'_>, subpath: String) -> Vec<FileDescription> {
        let state = ctx.data::<AppState>().unwrap();
        files::directory(state, subpath)
    }

    async fn files_file(&self, ctx: &Context<'_>, subpath: String) -> Option<FileDescription> {
        let state = ctx.data::<AppState>().unwrap();
        files::file(state, subpath)
    }

    async fn files_exist(&self, ctx: &Context<'_>, subpath: String) -> bool {
        let state = ctx.data::<AppState>().unwrap();
        files::exists(state, subpath)
    }

    async fn files_find(&self, ctx: &Context<'_>, subpath: String) -> Option<String> {
        let state = ctx.data::<AppState>().unwrap();
        match files::find(state, subpath) {
            Some(path) => Some(path.to_string_lossy().into_owned()),
            None => None
        }
    }
}