use std::path::Path;

use async_graphql::{ComplexObject, InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::{payloads::StorageDescription, services, traits::filemeta::FileMeta};


#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject,
)]
#[graphql(complex)]
#[graphql(input_name = "MountConfigInput")]
pub struct MountConfig {
    pub path: String,
    pub name: String,
    pub tags: Vec<String>,
}

impl FileMeta for MountConfig {
    fn total_bytes(&self) -> u64 {
        services::filemeta::total_bytes(&Path::new(&self.path))
    }
    fn free_bytes(&self) -> u64 {
        services::filemeta::free_bytes(&Path::new(&self.path))
    }
    fn used_bytes(&self) -> u64 {
        services::filemeta::used_bytes(&Path::new(&self.path))
    }
    fn filesystem(&self) -> u64 {
        services::filemeta::device_id(&Path::new(&self.path))
    }
    fn storage(&self) -> StorageDescription {
        services::filemeta::storage_info(&Path::new(&self.path)).unwrap()
    }
}

#[ComplexObject]
impl MountConfig {
    async fn total_bytes(&self) -> u64 {
        FileMeta::total_bytes(self)
    }
    async fn used_bytes(&self) -> u64 {
        FileMeta::used_bytes(self)
    }
    async fn free_bytes(&self) -> u64 {
        FileMeta::free_bytes(self)
    }
    async fn filesystem(&self) -> u64 {
        FileMeta::filesystem(self)
    }
    async fn storage(&self) -> StorageDescription {
        FileMeta::storage(self)
    }
}

impl MountConfig {
    pub fn from_id(id: String) -> Self {
        Self {
            path: ("/opt/pipelinefs/".to_string() + &id).to_string(),
            name: id.clone(),
            tags: vec![],
        }
    }
}

impl Default for MountConfig {
    fn default() -> Self {
        // TODO: Generate a Random String!
        return MountConfig::from_id("rand".to_owned());
    }
}
