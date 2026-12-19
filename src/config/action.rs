use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::config::condition::RunWhen;

fn default_enabled() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, InputObject, Default, PartialEq)]
#[graphql(input_name = "ActionConfigInput")]
pub struct ActionConfig {
    pub id: Option<String>,
    pub action_type: Option<String>,
    pub parameters: Option<serde_json::Value>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Optional run-cause filter.
    pub when: Option<RunWhen>,
}
