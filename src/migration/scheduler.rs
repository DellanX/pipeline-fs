use std::{collections::HashMap, time::{Duration, Instant}};

use chrono::{Datelike, Local, Timelike};
use tokio::time::sleep;

use crate::{config::trigger::TriggerConfig, store::AppState};

use super::{manual::run_edge, types::RunCause};

fn parse_every_seconds(t: &TriggerConfig) -> Option<u64> {
    let p = t.parameters.as_ref()?;
    if let Some(v) = p.get("every_seconds").and_then(|v| v.as_u64()) { return Some(v.max(1)); }
    if let Some(s) = p.get("every").and_then(|v| v.as_str()) {
        let (num, unit) = s.trim().chars().partition::<String, _>(|c| c.is_ascii_digit());
        let n: u64 = num.parse().ok()?;
        let mult = match unit.trim().to_ascii_lowercase().as_str() { "s"|"sec"|"secs"|"second"|"seconds"|"" => 1, "m"|"min"|"mins"|"minute"|"minutes" => 60, "h"|"hr"|"hour"|"hours" => 3600, "d"|"day"|"days" => 86400, _ => return None };
        return Some((n*mult).max(1));
    }
    None
}

fn parse_delay_seconds(t: &TriggerConfig) -> u64 {
    let p = t.parameters.as_ref();
    p.and_then(|p| p.get("delay_seconds").and_then(|v| v.as_u64()))
        .or_else(|| p.and_then(|p| p.get("delay").and_then(|v| v.as_str()).and_then(|s| {
            let (num, unit) = s.trim().chars().partition::<String, _>(|c| c.is_ascii_digit());
            let n: u64 = num.parse().ok()?;
            let mult = match unit.trim().to_ascii_lowercase().as_str() { "s"|"" => 1, "m" => 60, "h" => 3600, _ => return None };
            Some(n*mult)
        }))).unwrap_or(0)
}

fn parse_hhmm(s: &str) -> Option<(u32,u32)> {
    let mut it = s.trim().split(':');
    let h: u32 = it.next()?.parse().ok()?;
    let m: u32 = it.next().unwrap_or("0").parse().ok()?;
    if h>23 || m>59 { return None; }
    Some((h,m))
}

fn next_schedule_fire(t: &TriggerConfig, now: chrono::DateTime<Local>) -> Option<chrono::DateTime<Local>> {
    let p = t.parameters.as_ref()?;
    let preset = p.get("preset").and_then(|v| v.as_str())?.to_ascii_lowercase();
    let at = p.get("at").and_then(|v| v.as_str()).unwrap_or("00:00");
    let (hh, mm) = parse_hhmm(at)?;
    let base = now.with_second(0)?.with_nanosecond(0)?;
    let mut candidate = base.with_hour(hh)?.with_minute(mm)?;
    match preset.as_str() {
        "hourly" => {
            let minute = mm;
            candidate = base.with_minute(minute)?;
            if candidate <= now { candidate = candidate + chrono::Duration::hours(1); }
            Some(candidate)
        }
        "daily" => {
            if candidate <= now { candidate = candidate + chrono::Duration::days(1); }
            Some(candidate)
        }
        "weekly" => {
            let weekday = p.get("weekday").and_then(|v| v.as_str()).unwrap_or("mon").to_ascii_lowercase();
            let target = match weekday.as_str() { "mon"=>0,"tue"=>1,"wed"=>2,"thu"=>3,"fri"=>4,"sat"=>5,"sun"=>6,_=>0 } as i64;
            let cur = now.weekday().num_days_from_monday() as i64;
            let mut delta = (target - cur + 7) % 7;
            let mut cand = (now.date_naive() + chrono::Duration::days(delta)).and_hms_opt(hh, mm, 0)?;
            let mut cand = cand.and_local_timezone(Local).single()?;
            if cand <= now { cand = cand + chrono::Duration::days(7); }
            Some(cand)
        }
        "monthly" => {
            let day = p.get("day_of_month").and_then(|v| v.as_u64()).unwrap_or(1) as u32;
            let (y, m) = (now.year(), now.month());
            let mk = |y:i32,m:u32| {
                let d = day.min(28); // safe simple default
                chrono::NaiveDate::from_ymd_opt(y,m,d)?.and_hms_opt(hh,mm,0)?.and_local_timezone(Local).single()
            };
            let mut cand = mk(y,m)?;
            if cand <= now {
                let (ny, nm) = if m == 12 { (y+1,1) } else { (y,m+1) };
                cand = mk(ny,nm)?;
            }
            Some(cand)
        }
        _ => None,
    }
}

fn next_cron_fire(expression: &str, now: chrono::DateTime<Local>) -> Option<chrono::DateTime<Local>> {
    // Minimal 5-field cron support: "m h dom mon dow" with */N, *, or exact number.
    // This is intentionally small/safe; complex cron can be added via plugin/cron crate later.
    let parts: Vec<&str> = expression.split_whitespace().collect();
    if parts.len() != 5 { return None; }
    fn field_matches(part: &str, value: u32, min: u32) -> bool {
        if part == "*" { return true; }
        if let Some(rest) = part.strip_prefix("*/") { if let Ok(n) = rest.parse::<u32>() { return n>0 && (value - min) % n == 0; } }
        if let Ok(n) = part.parse::<u32>() { return n == value; }
        // comma list
        if part.contains(',') { return part.split(',').any(|x| x.parse::<u32>().ok() == Some(value)); }
        false
    }
    // search next 366 days minute-by-minute (coarse but simple/safe)
    let mut cand = now.with_second(0)?.with_nanosecond(0)? + chrono::Duration::minutes(1);
    for _ in 0..(366*24*60) {
        let m = cand.minute();
        let h = cand.hour();
        let dom = cand.day();
        let mon = cand.month();
        let dow = cand.weekday().num_days_from_sunday(); // 0 sun
        let dom_match = field_matches(parts[2], dom, 1);
        let dow_match = field_matches(parts[4], dow, 0);
        let day_ok = if parts[2] == "*" || parts[4] == "*" { dom_match && dow_match } else { dom_match || dow_match };
        if field_matches(parts[0], m, 0) && field_matches(parts[1], h, 0) && day_ok && field_matches(parts[3], mon, 1) {
            return Some(cand);
        }
        cand = cand + chrono::Duration::minutes(1);
    }
    None
}

pub fn start_scheduler(state: AppState) {
    tokio::spawn(async move {
        // simple scheduler loop: compute next fire per (edge,trigger) and sleep until nearest
        let mut next: HashMap<String, chrono::DateTime<Local>> = HashMap::new();
        let mut ran_on_start: HashMap<String, bool> = HashMap::new();
        loop {
            let (edges, anchor_policy) = {
                let cfg = state.config.read().unwrap();
                (cfg.edges.clone(), (cfg.anchor_policy.triggers.clone(), cfg.anchor_policy.conditions.clone()))
            };
            let now = Local::now();
            let mut nearest: Option<(String, String, TriggerConfig, chrono::DateTime<Local>)> = None; // (edge_id, key, trigger, when)

            // fixed ingress root->anchor uses anchor_policy triggers
            for (i, t) in anchor_policy.0.iter().enumerate() {
                if !t.enabled { continue; }
                let ttype = t.trigger_type.clone().unwrap_or_default();
                let key = format!("root->anchor::{}::{}", t.id.clone().unwrap_or_else(|| i.to_string()), ttype);
                let fire_at = match ttype.as_str() {
                    "on_start" => {
                        if *ran_on_start.get(&key).unwrap_or(&false) { None }
                        else { Some(now + chrono::Duration::seconds(parse_delay_seconds(t) as i64)) }
                    }
                    "interval" => {
                        if let Some(dt) = next.get(&key).cloned() { Some(dt) } else { parse_every_seconds(t).map(|s| now + chrono::Duration::seconds(s as i64)) }
                    }
                    "schedule" => next.get(&key).cloned().or_else(|| next_schedule_fire(t, now)),
                    "cron" => {
                        let expr = t.parameters.as_ref().and_then(|p| p.get("expression")).and_then(|v| v.as_str()).unwrap_or("");
                        next.get(&key).cloned().or_else(|| next_cron_fire(expr, now))
                    }
                    _ => None,
                };
                if let Some(fire_at) = fire_at {
                    next.entry(key.clone()).or_insert(fire_at);
                    let when = *next.get(&key).unwrap();
                    if nearest.as_ref().map(|n| when < n.3).unwrap_or(true) {
                        nearest = Some(("root->anchor".to_string(), key.clone(), t.clone(), when));
                    }
                }
            }

            for edge in &edges {
                for (i, t) in edge.triggers.iter().enumerate() {
                    if !t.enabled { continue; }
                    let ttype = t.trigger_type.clone().unwrap_or_default();
                    let key = format!("{}::{}::{}", edge.id, t.id.clone().unwrap_or_else(|| i.to_string()), ttype);
                    let fire_at = match ttype.as_str() {
                        "on_start" => {
                            if *ran_on_start.get(&key).unwrap_or(&false) { None }
                            else { Some(now + chrono::Duration::seconds(parse_delay_seconds(t) as i64)) }
                        }
                        "interval" => {
                            if let Some(dt) = next.get(&key).cloned() { Some(dt) } else { parse_every_seconds(t).map(|s| now + chrono::Duration::seconds(s as i64)) }
                        }
                        "schedule" => next.get(&key).cloned().or_else(|| next_schedule_fire(t, now)),
                        "cron" => {
                            let expr = t.parameters.as_ref().and_then(|p| p.get("expression")).and_then(|v| v.as_str()).unwrap_or("");
                            next.get(&key).cloned().or_else(|| next_cron_fire(expr, now))
                        }
                        _ => None,
                    };
                    if let Some(fire_at) = fire_at {
                        next.entry(key.clone()).or_insert(fire_at);
                        let when = *next.get(&key).unwrap();
                        if nearest.as_ref().map(|n| when < n.3).unwrap_or(true) {
                            nearest = Some((edge.id.clone(), key.clone(), t.clone(), when));
                        }
                    }
                }
            }

            let Some((edge_id, key, trigger, when)) = nearest else {
                sleep(Duration::from_secs(30)).await;
                continue;
            };

            let now2 = Local::now();
            if when > now2 {
                let dur = (when - now2).to_std().unwrap_or(Duration::from_secs(1));
                sleep(std::cmp::min(dur, Duration::from_secs(30))).await;
                continue;
            }

            // due: run
            let cause = if trigger.trigger_type.as_deref() == Some("on_start") { RunCause::startup(&trigger) } else { RunCause::scheduled(&trigger) };
            log::info!("scheduler: firing edge={} trigger={:?} type={:?}", edge_id, trigger.id, trigger.trigger_type);
            let st = state.clone();
            let edge_for_task = edge_id.clone();
            // run in blocking task (filesystem heavy)
            let _ = tokio::task::spawn_blocking(move || {
                match run_edge(&st, &edge_for_task, &cause, None) {
                    Ok(r) => log::info!("scheduled migration edge={} kind={} copied={} removed={} skipped_changed={} skipped_condition={} errors={}", r.edge_id, r.cause_kind, r.copied_files, r.source_entries_removed, r.skipped_changed, r.skipped_condition, r.errors.len()),
                    Err(e) => log::warn!("scheduled migration edge={} failed: {}", edge_for_task, e),
                }
            }).await;

            // compute next occurrence
            ran_on_start.insert(key.clone(), true);
            let ttype = trigger.trigger_type.clone().unwrap_or_default();
            let next_when = match ttype.as_str() {
                "interval" => parse_every_seconds(&trigger).map(|s| Local::now() + chrono::Duration::seconds(s as i64)),
                "schedule" => next_schedule_fire(&trigger, Local::now()),
                "cron" => {
                    let expr = trigger.parameters.as_ref().and_then(|p| p.get("expression")).and_then(|v| v.as_str()).unwrap_or("");
                    next_cron_fire(expr, Local::now())
                }
                _ => None,
            };
            if let Some(nw) = next_when { next.insert(key, nw); } else { next.remove(&key); }
        }
    });
}
