use async_graphql::{Enum, SimpleObject};
use serde::{Deserialize, Serialize};

use crate::config::{action::ActionConfig, condition::ConditionConfig, migration::TransferConfig, trigger::TriggerConfig};

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, PartialEq, Eq)]
pub struct RunCause {
    pub kind: String, // manual | scheduled | push | startup | api
    pub trigger_id: Option<String>,
    pub trigger_type: Option<String>,
    pub upstream_edge_id: Option<String>,
}

impl RunCause {
    pub fn manual() -> Self { Self { kind: "manual".into(), trigger_id: None, trigger_type: None, upstream_edge_id: None } }
    pub fn push(upstream_edge_id: String) -> Self { Self { kind: "push".into(), trigger_id: None, trigger_type: None, upstream_edge_id: Some(upstream_edge_id) } }
    pub fn scheduled(t: &TriggerConfig) -> Self { Self { kind: "scheduled".into(), trigger_id: t.id.clone(), trigger_type: t.trigger_type.clone(), upstream_edge_id: None } }
    pub fn startup(t: &TriggerConfig) -> Self { Self { kind: "startup".into(), trigger_id: t.id.clone(), trigger_type: t.trigger_type.clone(), upstream_edge_id: None } }
    pub fn matches(&self, when: &crate::config::condition::RunWhen) -> bool {
        when.matches(&self.kind, self.trigger_id.as_deref(), self.trigger_type.as_deref())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, SimpleObject, Default)]
pub struct MigrationRunResult {
    pub edge_id: String,
    pub source: String,
    pub destination: String,
    pub cause_kind: String,
    pub trigger_id: Option<String>,
    pub mode: String,
    pub strategy: String,
    pub copied_files: u64,
    pub copied_dirs: u64,
    pub tombstones_copied: u64,
    pub tombstones_removed: u64,
    pub source_entries_removed: u64,
    pub skipped_changed: u64,
    pub skipped_condition: bool,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TransferPlan {
    pub edge_id: String,
    pub source_key: String,
    pub dest_key: String,
    pub source_path: String,
    pub dest_path: String,
    pub transfer: TransferConfig,
    pub conditions: Vec<ConditionConfig>,
    pub pre_actions: Vec<ActionConfig>,
    pub post_actions: Vec<ActionConfig>,
}

#[derive(Debug, Clone, SimpleObject, Serialize, Deserialize)]
pub struct PluginTypeInfo {
    pub kind: String, // trigger|condition|action
    pub id: String,
    pub builtin: bool,
    pub description: String,
    pub parameter_schema: Option<serde_json::Value>,
}
