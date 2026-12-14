use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::config::{
    action::ActionConfig,
    condition::ConditionConfig,
    policy::PolicyConfig,
    trigger::TriggerConfig
};

pub struct MigrationData {
    pub source: Option<String>,
    pub destination: Option<String>,
    pub triggers: Option<Vec<TriggerConfig>>,
    pub conditions: Option<Vec<ConditionConfig>>,
    pub actions: Option<Vec<ActionConfig>>,
}

impl MigrationData {
    pub fn to_config(&self, id: String) -> MigrationConfig {
        let fallback = MigrationConfig::default();
        MigrationConfig {
            id: id,
            source: self.source.clone().unwrap_or(fallback.source),
            destination: self.destination.clone().unwrap_or(fallback.destination),
            triggers: self.triggers.clone().unwrap_or(fallback.triggers),
            conditions: self.conditions.clone().unwrap_or(fallback.conditions),
            actions: self.actions.clone().unwrap_or(fallback.actions),
        }
    }
}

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
    pub id: String,
    pub source: String,
    #[serde(default)]
    pub destination: String,
    pub triggers: Vec<TriggerConfig>,
    pub conditions: Vec<ConditionConfig>,
    pub actions: Vec<ActionConfig>
}

impl MigrationConfig {
    pub fn from_id(id: String) -> Self {
        let default_policy = PolicyConfig::default();
        Self {
            id: id.to_string(),
            source: id.to_string(),
            destination: String::new(),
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
