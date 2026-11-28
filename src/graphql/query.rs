use std::{collections::HashMap, path::Path, vec};

use async_graphql::{Context, Object};

use crate::{config::pipeline::PipelineConfig, payloads::StorageDescription, services::filemeta, store::AppState};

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
}