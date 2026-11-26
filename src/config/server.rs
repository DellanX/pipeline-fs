use async_graphql::SimpleObject;
use serde::{Deserialize, Serialize};


#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
)]
pub struct ServerConfig {
    pub port: Option<u16>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            port: None,
        }
    }
}