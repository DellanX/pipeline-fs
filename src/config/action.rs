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
#[graphql(input_name = "ActionConfigInput")]
pub struct ActionConfig {
    pub action_type: Option<String>,
    pub parameters: Option<serde_json::Value>,
}

impl Default for ActionConfig {
    fn default() -> Self {
        Self { action_type: None, parameters: None }
    }
}
