use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

fn default_enabled() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, InputObject, Default, PartialEq)]
#[graphql(input_name = "TriggerConfigInput")]
pub struct TriggerConfig {
    /// Stable identifier for this trigger (used by run cause / when filters).
    pub id: Option<String>,
    pub trigger_type: Option<String>,
    pub parameters: Option<serde_json::Value>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}
