use async_graphql::SimpleObject;
use serde::{Deserialize, Serialize};

use crate::config::{condition::ConditionConfig, trigger::TriggerConfig};

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject
)]
pub struct PolicyConfig {
    pub triggers: Vec<TriggerConfig>,
    pub conditions: Vec<ConditionConfig>
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            triggers: vec![],
            conditions: vec![],
        }
    }
}
