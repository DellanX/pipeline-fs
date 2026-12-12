use std::path::PathBuf;

use async_graphql::{ComplexObject, SimpleObject};
use serde::{Deserialize, Serialize};

pub mod health;

#[derive(SimpleObject, Serialize, Deserialize)]
#[graphql(complex)]
pub struct StorageDescription {
    pub id: u64,

    pub used_bytes: u64,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

#[ComplexObject]
impl StorageDescription {
    pub async fn used_pct(&self) -> f64 {
        (100 * self.used_bytes) as f64 / (self.total_bytes as f64)
    }
}

#[derive(SimpleObject, Clone, Debug)]
#[graphql(complex)]
pub struct FileDescription {
    #[graphql(skip)]
    pub root: PathBuf,
    #[graphql(skip)]
    pub subpath: PathBuf,

    pub tombstone: bool,
    pub directory: bool,

    pub size: u64,
    pub modified: u64,
    pub checksum: u64,
}

impl FileDescription {
    pub fn get_path(&self) -> PathBuf {
        if self.tombstone {
            self.root
                .join(".pipelinefs")
                .join("tombstones")
                .join(&self.subpath)
        } else {
            self.root.join(&self.subpath)
        }
    }
    
    pub fn get_root_str(&self) -> String {
        self.root.to_string_lossy().into_owned()
    }
    
    pub fn get_subpath_str(&self) -> String {
        self.subpath.to_string_lossy().into_owned()
    }

    pub fn get_path_str(&self) -> String {
        self.get_path().to_string_lossy().into_owned()
    }
}

#[ComplexObject]
impl FileDescription {
    pub async fn path(&self) -> String {
        self.get_path_str()
    }

    pub async fn root(&self) -> String {
        self.get_root_str()
    }

    pub async fn subpath(&self) -> String {
        self.get_subpath_str()
    }
}
