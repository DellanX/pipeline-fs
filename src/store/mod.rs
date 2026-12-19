use std::{path::{Path, PathBuf}, sync::{Arc, RwLock}};

use crate::{config::pipeline::PipelineConfig, migration::{MigrationLockManager, registry::MigrationRegistry}};

#[derive(Clone)]
pub struct AppState {
    pub config_path: Arc<RwLock<PathBuf>>,
    pub config: Arc<RwLock<PipelineConfig>>,
    pub migration_locks: MigrationLockManager,
    pub migration_registry: Arc<MigrationRegistry>,
}

impl AppState {
    pub fn load_or_create(config_path: &Path) -> AppState {
        AppState {
            config_path: Arc::new(RwLock::new(config_path.to_path_buf())),
            config: Arc::new(RwLock::new(PipelineConfig::load_or_create(config_path).unwrap())),
            migration_locks: MigrationLockManager::new(),
            migration_registry: Arc::new(MigrationRegistry::with_builtins()),
        }
    }

    pub fn save(&self) -> &Self {
        let _ = self.config.read().unwrap().save(self.config_path.read().unwrap().as_path());
        self
    }

    pub fn mutate_config_optimistic<R>(
        &self,
        mutate: impl FnOnce(&mut PipelineConfig) -> R,
    ) -> R {
        let result = {
            let mut cfg = self.config.write().unwrap();
            mutate(&mut cfg)
        };

        self.save();
        result
    }

    pub fn mutate_config<R>(
        &self,
        mutate: impl FnOnce(&mut PipelineConfig),
        get: impl FnOnce(&PipelineConfig) -> R,
    ) -> R {
        {
            let mut cfg = self.config.write().unwrap();
            mutate(&mut cfg);
        }

        self.save();

        let cfg = self.config.read().unwrap();
        get(&cfg)
    }
}
