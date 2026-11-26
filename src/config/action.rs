use async_graphql::SimpleObject;
use serde::{Deserialize, Serialize};

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
)]
pub struct ActionConfig {
    pub action_type: Option<String>,
    pub parameters: Option<serde_json::Value>,
}

impl Default for ActionConfig {
    fn default() -> Self {
        Self { action_type: None, parameters: None }
    }
}
