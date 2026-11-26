use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};


#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject
)]
#[graphql(input_name = "ServerConfigInput")]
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