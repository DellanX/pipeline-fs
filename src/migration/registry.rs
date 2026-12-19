use std::{collections::HashMap, sync::Arc};

use serde_json::json;

use crate::config::{action::ActionConfig, condition::{ConditionConfig, RunWhen}, trigger::TriggerConfig};

use super::types::{PluginTypeInfo, RunCause, TransferPlan};

#[derive(Debug, Clone)]
pub struct EvalContext {
    pub cause: RunCause,
    pub plan: TransferPlan,
    pub source_entries: u64,
    pub source_bytes: u64,
    pub latest_source_change_ms: Option<u128>,
    pub destination_free_bytes: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct ActionContext {
    pub cause: RunCause,
    pub plan: TransferPlan,
    pub phase: String, // pre|post
    pub result: Option<super::types::MigrationRunResult>,
}

pub trait ConditionHandler: Send + Sync {
    fn id(&self) -> &str;
    fn description(&self) -> &str;
    fn parameter_schema(&self) -> Option<serde_json::Value> { None }
    fn evaluate(&self, ctx: &EvalContext, params: Option<&serde_json::Value>) -> Result<(bool, String), String>;
}

pub trait ActionHandler: Send + Sync {
    fn id(&self) -> &str;
    fn description(&self) -> &str;
    fn supported_phases(&self) -> &'static [&'static str] { &["pre", "post"] }
    fn parameter_schema(&self) -> Option<serde_json::Value> { None }
    fn execute(&self, ctx: &ActionContext, params: Option<&serde_json::Value>) -> Result<(), String>;
}

pub trait TriggerTypeInfo: Send + Sync {
    fn id(&self) -> &str;
    fn description(&self) -> &str;
    fn parameter_schema(&self) -> Option<serde_json::Value> { None }
}

#[derive(Clone, Default)]
pub struct MigrationRegistry {
    triggers: HashMap<String, Arc<dyn TriggerTypeInfo>>,
    conditions: HashMap<String, Arc<dyn ConditionHandler>>,
    actions: HashMap<String, Arc<dyn ActionHandler>>,
}

impl MigrationRegistry {
    pub fn new() -> Self { Self::default() }

    pub fn register_trigger(&mut self, t: Arc<dyn TriggerTypeInfo>) { self.triggers.insert(t.id().to_string(), t); }
    pub fn register_condition(&mut self, c: Arc<dyn ConditionHandler>) { self.conditions.insert(c.id().to_string(), c); }
    pub fn register_action(&mut self, a: Arc<dyn ActionHandler>) { self.actions.insert(a.id().to_string(), a); }

    pub fn condition(&self, id: &str) -> Option<Arc<dyn ConditionHandler>> { self.conditions.get(id).cloned() }
    pub fn action(&self, id: &str) -> Option<Arc<dyn ActionHandler>> { self.actions.get(id).cloned() }

    pub fn list_plugin_types(&self) -> Vec<PluginTypeInfo> {
        let mut out = Vec::new();
        for t in self.triggers.values() {
            out.push(PluginTypeInfo { kind: "trigger".into(), id: t.id().to_string(), builtin: true, description: t.description().to_string(), parameter_schema: t.parameter_schema() });
        }
        for c in self.conditions.values() {
            out.push(PluginTypeInfo { kind: "condition".into(), id: c.id().to_string(), builtin: true, description: c.description().to_string(), parameter_schema: c.parameter_schema() });
        }
        for a in self.actions.values() {
            out.push(PluginTypeInfo { kind: "action".into(), id: a.id().to_string(), builtin: true, description: a.description().to_string(), parameter_schema: a.parameter_schema() });
        }
        out.sort_by(|a,b| (a.kind.as_str(), a.id.as_str()).cmp(&(b.kind.as_str(), b.id.as_str())));
        out
    }

    pub fn evaluate_conditions(&self, ctx: &EvalContext, conditions: &[ConditionConfig]) -> Result<(), String> {
        for c in conditions {
            if !c.enabled { continue; }
            if let Some(when) = &c.when { if !ctx.cause.matches(when) { continue; } }
            let Some(ctype) = c.condition_type.as_deref() else { continue; };
            let handler = self.condition(ctype).ok_or_else(|| format!("unknown condition type '{ctype}'"))?;
            let (pass, reason) = handler.evaluate(ctx, c.parameters.as_ref())?;
            if !pass { return Err(format!("condition '{ctype}' not satisfied: {reason}")); }
        }
        Ok(())
    }

    pub fn run_actions(&self, phase: &str, ctx: &ActionContext, actions: &[ActionConfig]) -> Result<(), String> {
        for a in actions {
            if !a.enabled { continue; }
            if let Some(when) = &a.when { if !ctx.cause.matches(when) { continue; } }
            let Some(atype) = a.action_type.as_deref() else { continue; };
            let handler = self.action(atype).ok_or_else(|| format!("unknown action type '{atype}'"))?;
            if !handler.supported_phases().iter().any(|p| *p == phase) {
                return Err(format!("action '{atype}' does not support phase '{phase}'"));
            }
            handler.execute(ctx, a.parameters.as_ref())?;
        }
        Ok(())
    }

    pub fn with_builtins() -> Self {
        let mut r = Self::new();
        // triggers (metadata/scheduling kinds)
        r.register_trigger(Arc::new(SimpleTrigger { id: "cron", desc: "Run on a cron expression", schema: Some(json!({"type":"object","properties":{"expression":{"type":"string"},"timezone":{"type":"string"}},"required":["expression"]})) }));
        r.register_trigger(Arc::new(SimpleTrigger { id: "schedule", desc: "Simple preset schedule (daily/hourly/weekly/monthly)", schema: Some(json!({"type":"object","properties":{"preset":{"type":"string"},"at":{"type":"string"},"weekday":{"type":"string"},"timezone":{"type":"string"}},"required":["preset"]})) }));
        r.register_trigger(Arc::new(SimpleTrigger { id: "interval", desc: "Run every fixed interval", schema: Some(json!({"type":"object","properties":{"every_seconds":{"type":"integer"},"every":{"type":"string"}}})) }));
        r.register_trigger(Arc::new(SimpleTrigger { id: "on_start", desc: "Run once after daemon start", schema: Some(json!({"type":"object","properties":{"delay_seconds":{"type":"integer"}}})) }));
        // conditions
        r.register_condition(Arc::new(SourceQuietCondition));
        r.register_condition(Arc::new(SourceNotEmptyCondition));
        r.register_condition(Arc::new(MinSourceBytesCondition));
        r.register_condition(Arc::new(DestinationAvailableCondition));
        r.register_condition(Arc::new(TimeWindowCondition));
        r.register_condition(Arc::new(PathMatchCondition));
        // actions
        r.register_action(Arc::new(LogAction));
        r.register_action(Arc::new(WebhookAction));
        r
    }
}

struct SimpleTrigger { id: &'static str, desc: &'static str, schema: Option<serde_json::Value> }
impl TriggerTypeInfo for SimpleTrigger {
    fn id(&self) -> &str { self.id }
    fn description(&self) -> &str { self.desc }
    fn parameter_schema(&self) -> Option<serde_json::Value> { self.schema.clone() }
}

fn get_u64(params: Option<&serde_json::Value>, key: &str) -> Option<u64> {
    params.and_then(|p| p.get(key)).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
}
fn get_str<'a>(params: Option<&'a serde_json::Value>, key: &str) -> Option<&'a str> {
    params.and_then(|p| p.get(key)).and_then(|v| v.as_str())
}
fn parse_duration_seconds(params: Option<&serde_json::Value>, key_seconds: &str, key_duration: &str) -> Option<u64> {
    if let Some(v) = get_u64(params, key_seconds) { return Some(v); }
    let s = get_str(params, key_duration)?;
    // very small parser: 30s, 15m, 2h, 1d
    let (num, unit) = s.trim().chars().partition::<String, _>(|c| c.is_ascii_digit());
    let n: u64 = num.parse().ok()?;
    let mult = match unit.trim().to_ascii_lowercase().as_str() { "s"|"sec"|"secs"|"second"|"seconds"|"" => 1, "m"|"min"|"mins"|"minute"|"minutes" => 60, "h"|"hr"|"hour"|"hours" => 3600, "d"|"day"|"days" => 86400, _ => return None };
    Some(n.saturating_mul(mult))
}

struct SourceQuietCondition;
impl ConditionHandler for SourceQuietCondition {
    fn id(&self) -> &str { "source_quiet" }
    fn description(&self) -> &str { "Passes when no source changes have been observed for quiet_for duration (changeset age)." }
    fn parameter_schema(&self) -> Option<serde_json::Value> { Some(json!({"type":"object","properties":{"quiet_for_seconds":{"type":"integer"},"quiet_for":{"type":"string"}}})) }
    fn evaluate(&self, ctx: &EvalContext, params: Option<&serde_json::Value>) -> Result<(bool, String), String> {
        let quiet = parse_duration_seconds(params, "quiet_for_seconds", "quiet_for").ok_or("source_quiet requires quiet_for_seconds or quiet_for")?;
        let Some(last) = ctx.latest_source_change_ms else { return Ok((true, "source empty / no changes observed".into())); };
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis();
        let age_ms = now.saturating_sub(last);
        let ok = age_ms >= (quiet as u128) * 1000;
        Ok((ok, format!("last change {}s ago (need {}s)", age_ms/1000, quiet)))
    }
}

struct SourceNotEmptyCondition;
impl ConditionHandler for SourceNotEmptyCondition {
    fn id(&self) -> &str { "source_not_empty" }
    fn description(&self) -> &str { "Passes when source has at least one migratable entry." }
    fn evaluate(&self, ctx: &EvalContext, _params: Option<&serde_json::Value>) -> Result<(bool, String), String> {
        Ok((ctx.source_entries > 0, format!("source entries={}", ctx.source_entries)))
    }
}

struct MinSourceBytesCondition;
impl ConditionHandler for MinSourceBytesCondition {
    fn id(&self) -> &str { "min_source_bytes" }
    fn description(&self) -> &str { "Passes when source total bytes >= bytes." }
    fn parameter_schema(&self) -> Option<serde_json::Value> { Some(json!({"type":"object","properties":{"bytes":{"type":"integer"}},"required":["bytes"]})) }
    fn evaluate(&self, ctx: &EvalContext, params: Option<&serde_json::Value>) -> Result<(bool, String), String> {
        let need = get_u64(params, "bytes").ok_or("min_source_bytes requires bytes")?;
        Ok((ctx.source_bytes >= need, format!("source bytes {} < need {}", ctx.source_bytes, need)))
    }
}

struct DestinationAvailableCondition;
impl ConditionHandler for DestinationAvailableCondition {
    fn id(&self) -> &str { "destination_available" }
    fn description(&self) -> &str { "Passes when destination free bytes >= min_free_bytes (if known)." }
    fn parameter_schema(&self) -> Option<serde_json::Value> { Some(json!({"type":"object","properties":{"min_free_bytes":{"type":"integer"}},"required":["min_free_bytes"]})) }
    fn evaluate(&self, ctx: &EvalContext, params: Option<&serde_json::Value>) -> Result<(bool, String), String> {
        let need = get_u64(params, "min_free_bytes").ok_or("destination_available requires min_free_bytes")?;
        match ctx.destination_free_bytes {
            Some(free) => Ok((free >= need, format!("dest free {} need {}", free, need))),
            None => Ok((true, "destination free space unknown; skipping".into())),
        }
    }
}

struct TimeWindowCondition;
impl ConditionHandler for TimeWindowCondition {
    fn id(&self) -> &str { "time_window" }
    fn description(&self) -> &str { "Passes when local time is within configured window. (simple hour-of-day check)" }
    fn parameter_schema(&self) -> Option<serde_json::Value> { Some(json!({"type":"object","properties":{"start_hour":{"type":"integer"},"end_hour":{"type":"integer"}}})) }
    fn evaluate(&self, _ctx: &EvalContext, params: Option<&serde_json::Value>) -> Result<(bool, String), String> {
        let start = get_u64(params, "start_hour").unwrap_or(0) as u32;
        let end = get_u64(params, "end_hour").unwrap_or(24) as u32;
        // Use local time approximation via chrono not available; fallback to UTC hour.
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
        let hour = ((now / 3600) % 24) as u32;
        let ok = if start <= end { hour >= start && hour < end } else { hour >= start || hour < end };
        Ok((ok, format!("utc_hour={hour} window={start}..{end}")))
    }
}

struct PathMatchCondition;
impl ConditionHandler for PathMatchCondition {
    fn id(&self) -> &str { "path_match" }
    fn description(&self) -> &str { "Entry-scope matcher (include/exclude globs). As an edge condition it passes; selection is applied by transfer engine." }
    fn parameter_schema(&self) -> Option<serde_json::Value> { Some(json!({"type":"object","properties":{"include":{"type":"array","items":{"type":"string"}},"exclude":{"type":"array","items":{"type":"string"}}}})) }
    fn evaluate(&self, _ctx: &EvalContext, _params: Option<&serde_json::Value>) -> Result<(bool, String), String> {
        Ok((true, "path_match applies to entry selection".into()))
    }
}

struct LogAction;
impl ActionHandler for LogAction {
    fn id(&self) -> &str { "log" }
    fn description(&self) -> &str { "Logs the migration event (structured via tracing/log)." }
    fn execute(&self, ctx: &ActionContext, _params: Option<&serde_json::Value>) -> Result<(), String> {
        log::info!("migration action log: phase={} edge={} kind={} trigger={:?}", ctx.phase, ctx.plan.edge_id, ctx.cause.kind, ctx.cause.trigger_id);
        Ok(())
    }
}

struct WebhookAction;
impl ActionHandler for WebhookAction {
    fn id(&self) -> &str { "webhook" }
    fn description(&self) -> &str { "POSTs migration context JSON to a sidecar/webhook URL. Built-in non-compiled integration point." }
    fn parameter_schema(&self) -> Option<serde_json::Value> { Some(json!({"type":"object","properties":{"url":{"type":"string"},"timeout_seconds":{"type":"integer"}},"required":["url"]})) }
    fn execute(&self, ctx: &ActionContext, params: Option<&serde_json::Value>) -> Result<(), String> {
        let url = get_str(params, "url").ok_or("webhook action requires url")?;
        let timeout = get_u64(params, "timeout_seconds").unwrap_or(10);
        let body = json!({
            "phase": ctx.phase,
            "cause": ctx.cause,
            "edge_id": ctx.plan.edge_id,
            "source": ctx.plan.source_key,
            "destination": ctx.plan.dest_key,
            "transfer": ctx.plan.transfer,
            "result": ctx.result,
        });
        // Minimal sync HTTP via std thread + blocking ureq-like not available; use curl if present.
        let payload = serde_json::to_string(&body).map_err(|e| e.to_string())?;
        let status = std::process::Command::new("curl")
            .args(["-sS", "-o", "/dev/null", "-w", "%{http_code}", "-X", "POST", "-H", "content-type: application/json", "--max-time", &timeout.to_string(), "--data-binary", &payload, url])
            .output();
        match status {
            Ok(out) => {
                let code = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if out.status.success() && code.starts_with('2') { Ok(()) }
                else { Err(format!("webhook {} returned code={} err={}", url, code, String::from_utf8_lossy(&out.stderr))) }
            }
            Err(e) => Err(format!("webhook execution failed (curl not available?): {e}")),
        }
    }
}

pub fn cause_matches(when: &Option<RunWhen>, cause: &RunCause) -> bool {
    match when { Some(w) => w.matches(&cause.kind, cause.trigger_id.as_deref(), cause.trigger_type.as_deref()), None => true }
}

// silence unused warning
fn _touch(_: &TriggerConfig) {}
