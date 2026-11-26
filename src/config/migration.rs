use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::config::{
    action::ActionConfig,
    condition::ConditionConfig,
    policy::PolicyConfig,
    trigger::TriggerConfig
};

#[derive(
    Debug,
    Clone,
    Serialize,
    Deserialize,
    SimpleObject,
    InputObject,
)]
#[graphql(input_name = "MigrationConfigInput")]
pub struct MigrationConfig {
    pub source: String,
    pub triggers: Vec<TriggerConfig>,
    pub conditions: Vec<ConditionConfig>,
    pub actions: Vec<ActionConfig>
}

impl MigrationConfig {
    pub fn from_id(id: String) -> Self {
        let default_policy = PolicyConfig::default();
        Self {
            source: id.to_string(),
            triggers: default_policy.triggers,
            conditions: default_policy.conditions,
            actions: vec![],
        }
    }
    
    pub fn policy(&self) -> PolicyConfig {
        PolicyConfig { triggers: self.triggers.clone(), conditions: self.conditions.clone() }
    }
}

impl Default for MigrationConfig {
    fn default() -> Self {
        return MigrationConfig::from_id("root".to_string())
    }
}
