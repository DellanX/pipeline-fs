use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

fn default_enabled() -> bool { true }

/// Optional filter: condition/action applies only when the run cause matches.
/// Empty/missing fields mean "match any".
#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, InputObject, Default, PartialEq)]
#[graphql(input_name = "RunWhenInput")]
pub struct RunWhen {
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub trigger_ids: Vec<String>,
    #[serde(default)]
    pub trigger_types: Vec<String>,
}

impl RunWhen {
    pub fn matches(&self, kind: &str, trigger_id: Option<&str>, trigger_type: Option<&str>) -> bool {
        (self.kinds.is_empty() || self.kinds.iter().any(|k| k == kind))
            && (self.trigger_ids.is_empty() || trigger_id.map(|id| self.trigger_ids.iter().any(|t| t == id)).unwrap_or(false))
            && (self.trigger_types.is_empty() || trigger_type.map(|t| self.trigger_types.iter().any(|x| x == t)).unwrap_or(false))
    }
    pub fn is_empty(&self) -> bool { self.kinds.is_empty() && self.trigger_ids.is_empty() && self.trigger_types.is_empty() }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, InputObject, Default, PartialEq)]
#[graphql(input_name = "ConditionConfigInput")]
pub struct ConditionConfig {
    pub id: Option<String>,
    pub condition_type: Option<String>,
    pub parameters: Option<serde_json::Value>,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Optional run-cause filter.
    pub when: Option<RunWhen>,
}
