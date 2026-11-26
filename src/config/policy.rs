use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::config::{condition::ConditionConfig, trigger::TriggerConfig};

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject,
)]
#[graphql(input_name = "PolicyConfigInput")]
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
