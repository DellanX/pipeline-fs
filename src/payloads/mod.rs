use async_graphql::{ComplexObject, SimpleObject};
use serde::{Deserialize, Serialize};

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

#[derive(SimpleObject)]
pub struct FileDescription {
    pub path: String,
    pub size: u64,
    pub modified: u64,
    pub checksum: u64,
}
