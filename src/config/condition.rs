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
#[graphql(input_name = "ConditionConfigInput")]
pub struct ConditionConfig {
    pub condition_type: Option<String>,
    pub parameters: Option<serde_json::Value>,
}

impl Default for ConditionConfig {
    fn default() -> Self {
        Self { condition_type: None, parameters: None }
    }
}
