use async_graphql::SimpleObject;
use serde::{Deserialize, Serialize};

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
)]
pub struct TriggerConfig {
    pub trigger_type: Option<String>,
    pub parameters: Option<serde_json::Value>,
}

impl Default for TriggerConfig {
    fn default() -> Self {
        Self { trigger_type: None, parameters: None }
    }
}
