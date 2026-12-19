use async_graphql::{InputObject, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::config::{action::ActionConfig, condition::ConditionConfig, policy::PolicyConfig, trigger::TriggerConfig};

fn default_enabled() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, InputObject, PartialEq)]
#[graphql(input_name = "PushTransferConfigInput")]
pub struct PushTransferConfig {
    /// When this edge is invoked as a downstream "push" offload, run it.
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Wait for downstream offload to complete before transferring this edge.
    #[serde(default = "default_enabled")]
    pub wait: bool,
    #[serde(default = "default_push_timeout_secs")]
    pub timeout_seconds: u64,
    /// "abort" (default) or "continue"
    #[serde(default = "default_abort")]
    pub on_downstream_failure: String,
    #[serde(default = "default_max_depth")]
    pub max_depth: u32,
    /// When invoked by an upstream push, evaluate this edge's conditions.
    #[serde(default = "default_enabled")]
    pub evaluate_conditions: bool,
}
fn default_push_timeout_secs() -> u64 { 600 }
fn default_abort() -> String { "abort".to_string() }
fn default_max_depth() -> u32 { 8 }
impl Default for PushTransferConfig {
    fn default() -> Self {
        Self { enabled: true, wait: true, timeout_seconds: default_push_timeout_secs(), on_downstream_failure: default_abort(), max_depth: default_max_depth(), evaluate_conditions: true }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, InputObject, PartialEq)]
#[graphql(input_name = "TransferConfigInput")]
pub struct TransferConfig {
    /// "move" (default) or "copy"
    #[serde(default = "default_mode")]
    pub mode: String,
    /// "direct" (default) or "push" (cascade-then-transfer)
    #[serde(default = "default_strategy")]
    pub strategy: String,
    /// "overwrite" (default). Reserved for future conflict policies.
    #[serde(default = "default_conflict")]
    pub on_conflict: String,
    #[serde(default)]
    pub push: PushTransferConfig,
}
fn default_mode() -> String { "move".to_string() }
fn default_strategy() -> String { "direct".to_string() }
fn default_conflict() -> String { "overwrite".to_string() }
impl Default for TransferConfig {
    fn default() -> Self { Self { mode: default_mode(), strategy: default_strategy(), on_conflict: default_conflict(), push: PushTransferConfig::default() } }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, InputObject, PartialEq)]
#[graphql(input_name = "MigrationConfigInput")]
pub struct MigrationConfig {
    pub id: String,
    pub source: String,
    #[serde(default)]
    pub destination: String,
    #[serde(default)]
    pub triggers: Vec<TriggerConfig>,
    #[serde(default)]
    pub conditions: Vec<ConditionConfig>,
    /// Explicit transfer plan (mode/strategy). Defaults to move+direct.
    #[serde(default)]
    pub transfer: TransferConfig,
    /// Actions run before transfer (after lock+conditions). Failure aborts transfer.
    #[serde(default)]
    pub pre_actions: Vec<ActionConfig>,
    /// Actions run after successful transfer. Failure is reported, no rollback.
    #[serde(default)]
    pub post_actions: Vec<ActionConfig>,
    /// Deprecated alias for post_actions. Kept for backward compat with existing clients/configs.
    #[serde(default)]
    pub actions: Vec<ActionConfig>,
}

impl MigrationConfig {
    pub fn from_id(id: String) -> Self {
        let default_policy = PolicyConfig::default();
        Self {
            id: id.clone(),
            source: id,
            destination: String::new(),
            triggers: default_policy.triggers,
            conditions: default_policy.conditions,
            transfer: TransferConfig::default(),
            pre_actions: vec![],
            post_actions: vec![],
            actions: vec![],
        }
    }

    pub fn policy(&self) -> PolicyConfig {
        PolicyConfig { triggers: self.triggers.clone(), conditions: self.conditions.clone() }
    }

    /// Normalize deprecated `actions` into `post_actions`.
    pub fn normalized(mut self) -> Self {
        if !self.actions.is_empty() && self.post_actions.is_empty() {
            self.post_actions = self.actions.clone();
        }
        // keep actions mirrored for old clients
        if self.actions.is_empty() && !self.post_actions.is_empty() {
            self.actions = self.post_actions.clone();
        }
        self
    }

    pub fn effective_post_actions(&self) -> Vec<ActionConfig> {
        if !self.post_actions.is_empty() { return self.post_actions.clone(); }
        self.actions.clone()
    }
}

impl Default for MigrationConfig {
    fn default() -> Self { MigrationConfig::from_id("root".to_string()) }
}
