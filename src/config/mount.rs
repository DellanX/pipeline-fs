use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};


#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject,
)]
#[graphql(input_name = "MountConfigInput")]
pub struct MountConfig {
    pub path: String,
    pub name: String,
    pub tags: Vec<String>,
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
