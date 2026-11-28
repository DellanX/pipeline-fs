use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::config::mount::MountConfig;

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    InputObject,
)]
pub struct StageData {
    pub mode: Option<String>,
    pub path: Option<String>,
    pub name: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject,
)]
#[graphql(input_name = "StageConfigInput")]
pub struct StageConfig {
    pub id: String,
    pub mode: String,
    pub path: String,
    pub name: String,
    pub tags: Vec<String>,
}

impl StageData {
    pub fn to_config(&self, id: String) -> StageConfig {
        let fallback = StageConfig::from_id(id.clone());
        StageConfig {
            id: id,
            mode: self.mode.clone().unwrap_or(fallback.mode).clone(),
            path: self.path.clone().unwrap_or(fallback.path).clone(),
            name: self.name.clone().unwrap_or(fallback.name).clone(),
            tags: self.tags.clone().unwrap_or(fallback.tags).clone(),
        }
    }
}

impl StageConfig {
    pub fn from_id(id: String) -> Self {
        let config = MountConfig::from_id(id.clone());

        Self {
            id: id.clone(),
            mode: "stage".to_string(),
            path: config.path,
            name: config.name,
            tags: config.tags,
        }
    }

    pub fn mount_config(&self) -> MountConfig {
        MountConfig { path: self.path.clone(), name: self.name.clone(), tags: self.tags.clone() }
    }
}

impl Default for StageConfig {
    fn default() -> Self {
        let rand = "rand".to_string();
        StageConfig::from_id(rand)
    }
}
