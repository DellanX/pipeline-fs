use std::{
    collections::HashMap,
    fs,
    io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

use crate::{config::migration::TransferConfig, services::files, store::AppState};

use super::lock::MigrationLockManager;
use super::registry::{ActionContext, EvalContext, MigrationRegistry};
use super::types::{MigrationRunResult, RunCause, TransferPlan};

#[derive(Debug)]
struct FileSnapshot {
    exists: bool,
    is_file: bool,
    len: u64,
    modified_ms: Option<u128>,
    #[cfg(unix)]
    dev: u64,
    #[cfg(unix)]
    ino: u64,
}

fn snap(path: &Path) -> FileSnapshot {
    match fs::symlink_metadata(path) {
        Ok(m) => {
            let modified_ms = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis());
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                FileSnapshot { exists: true, is_file: m.is_file(), len: m.len(), modified_ms, dev: m.dev(), ino: m.ino() }
            }
            #[cfg(not(unix))]
            {
                FileSnapshot { exists: true, is_file: m.is_file(), len: m.len(), modified_ms }
            }
        }
        Err(_) => FileSnapshot { exists: false, is_file: false, len: 0, modified_ms: None, #[cfg(unix)] dev: 0, #[cfg(unix)] ino: 0 },
    }
}

fn unchanged(before: &FileSnapshot, after: &FileSnapshot) -> bool {
    if !before.exists || !after.exists || !before.is_file || !after.is_file { return false; }
    #[cfg(unix)]
    { return before.dev == after.dev && before.ino == after.ino && before.len == after.len && before.modified_ms == after.modified_ms; }
    #[cfg(not(unix))]
    { before.len == after.len && before.modified_ms == after.modified_ms }
}

fn normalize_subpath(subpath: &str) -> String {
    subpath.trim_matches('/').trim_start_matches("./").to_string()
}

fn is_internal(rel: &Path) -> bool {
    rel.components().next().map(|c| c.as_os_str() == ".pipelinefs").unwrap_or(false)
}

fn ensure_parent(path: &Path) -> io::Result<()> {
    if let Some(p) = path.parent() { fs::create_dir_all(p)?; }
    Ok(())
}

fn copy_file_atomic(src: &Path, dst: &Path) -> io::Result<()> {
    ensure_parent(dst)?;
    let tmp = dst.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    fs::copy(src, &tmp)?;
    // best-effort metadata copy
    if let Ok(meta) = fs::metadata(src) {
        let _ = fs::set_permissions(&tmp, meta.permissions());
    }
    fs::rename(&tmp, dst)?;
    Ok(())
}

fn remove_empty_dirs_upwards(start: &Path, stop: &Path) {
    let mut cur = start.to_path_buf();
    loop {
        if cur == stop { break; }
        match fs::remove_dir(&cur) {
            Ok(_) => {}
            Err(_) => break,
        }
        if !cur.pop() { break; }
    }
}

pub fn resolve_edge(state: &AppState, edge_id: &str) -> Result<(String, String, String, String, String), String> {
    let cfg = state.config.read().unwrap();
    let (source_key, dest_key, resolved_edge_id) = if edge_id == "root->anchor" || edge_id == "anchor" || edge_id == "ingress" {
        ("root".to_string(), "anchor".to_string(), "root->anchor".to_string())
    } else {
        let edge = cfg.edges.iter().find(|e| e.id == edge_id).ok_or_else(|| format!("unknown edge '{edge_id}'"))?;
        (cfg.resolve_stage_key(&edge.source).ok_or_else(|| format!("unknown edge source '{}'", edge.source))?,
         cfg.resolve_stage_key(&edge.destination).ok_or_else(|| format!("unknown edge destination '{}'", edge.destination))?,
         edge.id.clone())
    };
    let src = cfg.mount_for_key(&source_key).ok_or_else(|| format!("unknown source stage '{source_key}'"))?;
    let dst = cfg.mount_for_key(&dest_key).ok_or_else(|| format!("unknown destination stage '{dest_key}'"))?;
    if source_key == dest_key { return Err("source and destination must differ".to_string()); }
    Ok((resolved_edge_id, source_key, dest_key, src.path, dst.path))
}

pub fn resolve_plan(state: &AppState, edge_id: &str, transfer_override: Option<TransferConfig>) -> Result<TransferPlan, String> {
    let (resolved_edge_id, source_key, dest_key, source_path, dest_path) = resolve_edge(state, edge_id)?;
    let cfg = state.config.read().unwrap();
    let (transfer, conditions, pre_actions, post_actions) = if resolved_edge_id == "root->anchor" {
        let t = transfer_override.unwrap_or_default();
        (t, cfg.anchor_policy.conditions.clone(), vec![], vec![])
    } else {
        let edge = cfg.edges.iter().find(|e| e.id == resolved_edge_id).ok_or_else(|| format!("unknown edge '{edge_id}'"))?;
        let t = transfer_override.unwrap_or_else(|| edge.transfer.clone());
        (t, edge.conditions.clone(), edge.pre_actions.clone(), edge.effective_post_actions())
    };
    Ok(TransferPlan { edge_id: resolved_edge_id, source_key, dest_key, source_path, dest_path, transfer, conditions, pre_actions, post_actions })
}

fn stages_after(config: &crate::config::pipeline::PipelineConfig, dest_key: &str) -> Vec<PathBuf> {
    let mounts = config.get_stage_mounts();
    let dest_path = config.mount_for_key(dest_key).map(|m| m.path).unwrap_or_default();
    let mut seen = false;
    let mut out = Vec::new();
    for m in mounts {
        let p = m.path.clone();
        if seen { out.push(PathBuf::from(&p)); }
        if p == dest_path { seen = true; }
    }
    out
}

fn has_real_entry_under(root: &Path, subpath: &str) -> bool {
    let clean = normalize_subpath(subpath);
    let p = if clean.is_empty() { root.to_path_buf() } else { root.join(&clean) };
    if p.is_file() || p.is_symlink() { return true; }
    if p.is_dir() {
        let mut stack = vec![p];
        while let Some(cur) = stack.pop() {
            if let Ok(rd) = fs::read_dir(&cur) {
                for e in rd.flatten() {
                    let path = e.path();
                    if let Ok(rel) = path.strip_prefix(root) { if is_internal(rel) { continue; } }
                    if let Ok(meta) = e.metadata() {
                        if meta.is_file() || meta.is_symlink() { return true; }
                        if meta.is_dir() { stack.push(path); }
                    }
                }
            }
        }
    }
    false
}

fn tombstone_needed_below_destination(state: &AppState, dest_key: &str, subpath: &str) -> bool {
    let config = state.config.read().unwrap();
    for root in stages_after(&config, dest_key) {
        if has_real_entry_under(&root, subpath) { return true; }
    }
    false
}

fn collect_real_entries(source_root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(base: &Path, root: &Path, out: &mut Vec<PathBuf>) {
        let rd = match fs::read_dir(base) { Ok(r) => r, Err(_) => return };
        for e in rd.flatten() {
            let path = e.path();
            let rel = match path.strip_prefix(root) { Ok(r) => r.to_path_buf(), Err(_) => continue };
            if is_internal(&rel) { continue; }
            let meta = match fs::symlink_metadata(&path) { Ok(m) => m, Err(_) => continue };
            if meta.is_dir() { walk(&path, root, out); out.push(path); } else { out.push(path); }
        }
    }
    if source_root.exists() { walk(source_root, source_root, &mut out); }
    out.sort_by(|a,b| { let da = a.components().count(); let db = b.components().count(); db.cmp(&da).then_with(|| a.cmp(b)) });
    out
}

fn collect_tombstone_markers(source_root: &Path) -> Vec<(String, PathBuf)> {
    let base = source_root.join(".pipelinefs").join("tombstones");
    let mut out = Vec::new();
    fn walk(cur: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
        let rd = match fs::read_dir(cur) { Ok(r) => r, Err(_) => return };
        for e in rd.flatten() {
            let path = e.path();
            let meta = match fs::symlink_metadata(&path) { Ok(m) => m, Err(_) => continue };
            if meta.is_dir() { walk(&path, base, out); }
            else if meta.is_file() {
                if let Ok(rel) = path.strip_prefix(base) {
                    let key = rel.to_string_lossy().replace('\\', "/");
                    out.push((key, path));
                }
            }
        }
    }
    if base.exists() { walk(&base, &base, &mut out); }
    out.sort_by(|a,b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
    out
}

fn scan_source_stats(source_root: &Path) -> (u64, u64, Option<u128>) {
    let mut entries = 0u64;
    let mut bytes = 0u64;
    let mut latest: Option<u128> = None;
    for p in collect_real_entries(source_root) {
        if let Ok(m) = fs::symlink_metadata(&p) {
            if m.is_file() { bytes = bytes.saturating_add(m.len()); entries += 1; }
            else if m.is_dir() { entries += 1; }
            if let Some(modified) = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis()) {
                latest = Some(latest.map(|c| c.max(modified)).unwrap_or(modified));
            }
        }
    }
    // include tombstones as changes/entries
    for (_k, p) in collect_tombstone_markers(source_root) {
        entries += 1;
        if let Ok(m) = fs::symlink_metadata(&p) {
            if let Some(modified) = m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis()) {
                latest = Some(latest.map(|c| c.max(modified)).unwrap_or(modified));
            }
        }
    }
    (entries, bytes, latest)
}

fn destination_free_bytes(path: &Path) -> Option<u64> {
    // best-effort: use statvfs on unix
    #[cfg(unix)]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let c = CString::new(path.as_os_str().as_bytes()).ok()?;
        unsafe {
            let mut s: libc::statvfs = std::mem::zeroed();
            if libc::statvfs(c.as_ptr(), &mut s) == 0 {
                let free = (s.f_bavail as u64).saturating_mul(s.f_frsize as u64);
                return Some(free);
            }
        }
        None
    }
    #[cfg(not(unix))]
    { let _ = path; None }
}

fn empty_report(plan: &TransferPlan, cause: &RunCause) -> MigrationRunResult {
    MigrationRunResult {
        edge_id: plan.edge_id.clone(), source: plan.source_key.clone(), destination: plan.dest_key.clone(),
        cause_kind: cause.kind.clone(), trigger_id: cause.trigger_id.clone(),
        mode: plan.transfer.mode.clone(), strategy: plan.transfer.strategy.clone(),
        copied_files: 0, copied_dirs: 0, tombstones_copied: 0, tombstones_removed: 0,
        source_entries_removed: 0, skipped_changed: 0, skipped_condition: false, errors: vec![],
    }
}

pub fn run_manual_migration(state: &AppState, edge_id: &str) -> Result<MigrationRunResult, String> {
    // Manual migration bypasses triggers/conditions/actions by design.
    let plan = resolve_plan(state, edge_id, Some(TransferConfig { mode: "move".into(), strategy: "direct".into(), on_conflict: "overwrite".into(), push: Default::default() }))?;
    run_transfer(state, &plan, &RunCause::manual(), false)
}

pub fn run_edge(state: &AppState, edge_id: &str, cause: &RunCause, transfer_override: Option<TransferConfig>) -> Result<MigrationRunResult, String> {
    let plan = resolve_plan(state, edge_id, transfer_override)?;
    let registry = MigrationRegistry::with_builtins();
    // strategy: push => cascade then transfer
    if plan.transfer.strategy == "push" {
        run_with_push_cascade(state, &registry, &plan, cause, 0, &mut vec![])?;
    }
    run_transfer(state, &plan, cause, true)
}

fn run_with_push_cascade(state: &AppState, _registry: &MigrationRegistry, plan: &TransferPlan, _cause: &RunCause, depth: u32, stack: &mut Vec<String>) -> Result<(), String> {
    let push = &plan.transfer.push;
    if !push.enabled { return Ok(()); }
    if depth > push.max_depth { return Err(format!("push cascade max_depth exceeded at edge {}", plan.edge_id)); }
    if stack.contains(&plan.edge_id) { return Err(format!("push cascade cycle detected at edge {}", plan.edge_id)); }
    stack.push(plan.edge_id.clone());

    // Find downstream edges from destination (outbound). Deterministic config order.
    let downstream: Vec<String> = {
        let cfg = state.config.read().unwrap();
        cfg.edges.iter().filter(|e| {
            cfg.resolve_stage_key(&e.source).as_deref() == Some(plan.dest_key.as_str())
        }).map(|e| e.id.clone()).collect()
    };

    for down_id in downstream {
        let down_plan = resolve_plan(state, &down_id, None)?;
        let down_cause = RunCause::push(plan.edge_id.clone());

        // Cascade then transfer: if downstream is itself a push strategy, offload its
        // downstreams first (recursively) so the far end is emptied before this edge moves.
        if down_plan.transfer.strategy == "push" {
            run_with_push_cascade(state, _registry, &down_plan, &down_cause, depth + 1, stack)?;
        }

        // Run downstream edge as a normal migration (acquires/releases its own locks).
        let res = run_transfer(state, &down_plan, &down_cause, down_plan.transfer.push.evaluate_conditions);
        match res {
            Ok(r) => {
                if !r.errors.is_empty() && push.on_downstream_failure != "continue" {
                    return Err(format!("downstream edge {} failed: {}", down_id, r.errors.join("; ")));
                }
                if r.skipped_condition {
                    log::info!("downstream push edge {} skipped by condition: {:?}", down_id, r.errors);
                }
            }
            Err(e) => {
                if push.on_downstream_failure == "continue" {
                    log::warn!("downstream push edge {} failed but continuing: {e}", down_id);
                } else {
                    return Err(format!("downstream push edge {} failed: {e}", down_id));
                }
            }
        }
    }
    stack.pop();
    Ok(())
}

fn run_transfer(state: &AppState, plan: &TransferPlan, cause: &RunCause, evaluate: bool) -> Result<MigrationRunResult, String> {
    let src_root = PathBuf::from(&plan.source_path);
    let dst_root = PathBuf::from(&plan.dest_path);
    if !src_root.exists() { return Err(format!("source path does not exist: {}", src_root.display())); }
    if !dst_root.exists() { fs::create_dir_all(&dst_root).map_err(|e| format!("failed to create destination root: {e}"))?; }

    let registry = MigrationRegistry::with_builtins();
    // Conditions (edge-gating) are read-only checks before taking transfer locks.
    if evaluate {
        let (entries, bytes, latest) = scan_source_stats(&src_root);
        let dest_free = destination_free_bytes(&dst_root);
        let ctx = EvalContext { cause: cause.clone(), plan: plan.clone(), source_entries: entries, source_bytes: bytes, latest_source_change_ms: latest, destination_free_bytes: dest_free };
        if let Err(reason) = registry.evaluate_conditions(&ctx, &plan.conditions) {
            let mut r = empty_report(plan, cause);
            r.skipped_condition = true;
            r.errors.push(reason);
            return Ok(r);
        }
    }

    // Lock non-root nodes involved (node is single-use).
    let lock_keys = MigrationLockManager::normalize_keys([plan.source_key.clone(), plan.dest_key.clone()]);
    let mut roots: HashMap<String, PathBuf> = HashMap::new();
    {
        let cfg = state.config.read().unwrap();
        for k in &lock_keys {
            let m = cfg.mount_for_key(k).ok_or_else(|| format!("unknown node key '{k}'"))?;
            roots.insert(k.clone(), PathBuf::from(m.path));
        }
    }
    let timeout = Duration::from_secs(state.config.read().unwrap().server.migration_lock_timeout());
    let locks = state.migration_locks.clone();
    let owner = format!("migration-{}", uuid::Uuid::new_v4());
    let guard = locks.try_acquire(&roots, &lock_keys, &owner, timeout).map_err(|e| e.message)?;
    let _guard = guard;

    // Pre-actions run after lock + conditions, before any bytes move.
    if evaluate {
        let actx = ActionContext { cause: cause.clone(), plan: plan.clone(), phase: "pre".into(), result: None };
        registry.run_actions("pre", &actx, &plan.pre_actions).map_err(|e| format!("pre_action failed: {e}"))?;
    }

    let mut report = empty_report(plan, cause);
    let copy_mode = plan.transfer.mode == "copy";

    // 1) real entries
    for src_path in collect_real_entries(&src_root) {
        let rel = match src_path.strip_prefix(&src_root) { Ok(r) => r.to_path_buf(), Err(_) => continue };
        if is_internal(&rel) { continue; }
        let dst_path = dst_root.join(&rel);
        let meta = match fs::symlink_metadata(&src_path) { Ok(m) => m, Err(e) => { report.errors.push(format!("stat {}: {e}", src_path.display())); continue; } };

        if meta.is_dir() {
            match fs::create_dir_all(&dst_path) {
                Ok(_) => {
                    let _ = fs::set_permissions(&dst_path, meta.permissions());
                    report.copied_dirs += 1;
                    // remove source dir if empty (never remove stage root), only in move mode and non-root
                    if !copy_mode && plan.source_key != "root" && src_path != src_root {
                        if fs::remove_dir(&src_path).is_ok() { report.source_entries_removed += 1; }
                    }
                }
                Err(e) => report.errors.push(format!("mkdir {}: {e}", dst_path.display())),
            }
            continue;
        }

        let before = snap(&src_path);
        if !before.exists || !before.is_file {
            // skip non-regular files for now
            continue;
        }
        if let Err(e) = copy_file_atomic(&src_path, &dst_path) {
            report.errors.push(format!("copy {} -> {}: {e}", src_path.display(), dst_path.display()));
            continue;
        }
        let after_dst = snap(&dst_path);
        if !after_dst.exists || !after_dst.is_file || after_dst.len != before.len {
            report.errors.push(format!("verify failed for {}", dst_path.display()));
            continue;
        }
        report.copied_files += 1;

        if !copy_mode {
            if plan.source_key == "root" {
                let after_src = snap(&src_path);
                if unchanged(&before, &after_src) {
                    match fs::remove_file(&src_path) {
                        Ok(_) => { report.source_entries_removed += 1; }
                        Err(e) => report.errors.push(format!("remove source {}: {e}", src_path.display())),
                    }
                } else {
                    report.skipped_changed += 1;
                }
            } else {
                match fs::remove_file(&src_path) {
                    Ok(_) => { report.source_entries_removed += 1; }
                    Err(e) => report.errors.push(format!("remove source {}: {e}", src_path.display())),
                }
            }
            if let Some(parent) = src_path.parent() {
                remove_empty_dirs_upwards(parent, &src_root);
            }
        }
    }

    // 2) tombstone markers
    for (subpath, tomb_path) in collect_tombstone_markers(&src_root) {
        let needed_below = tombstone_needed_below_destination(state, &plan.dest_key, &subpath);
        let dst_tomb = files::get_tombstone_path(&dst_root, &subpath);
        if needed_below {
            if let Err(e) = copy_file_atomic(&tomb_path, &dst_tomb) {
                report.errors.push(format!("copy tombstone {}: {e}", subpath));
                continue;
            }
            if !dst_tomb.is_file() {
                report.errors.push(format!("verify tombstone failed for {}", subpath));
                continue;
            }
            report.tombstones_copied += 1;
            if !copy_mode {
                match fs::remove_file(&tomb_path) {
                    Ok(_) => { report.tombstones_removed += 1; report.source_entries_removed += 1; }
                    Err(e) => report.errors.push(format!("remove source tombstone {}: {e}", subpath)),
                }
            }
        } else {
            // destination is boundary: delete both source and dest tombstones (only in move mode)
            if !copy_mode {
                match fs::remove_file(&tomb_path) {
                    Ok(_) => { report.tombstones_removed += 1; report.source_entries_removed += 1; }
                    Err(e) => report.errors.push(format!("remove source tombstone {}: {e}", subpath)),
                }
                if dst_tomb.is_file() || dst_tomb.is_symlink() { let _ = fs::remove_file(&dst_tomb); report.tombstones_removed += 1; }
                else if dst_tomb.is_dir() { let _ = fs::remove_dir_all(&dst_tomb); }
            }
            // in copy mode, boundary tombstones are left as-is (no-op)
        }
        if !copy_mode {
            if let Some(parent) = tomb_path.parent() {
                let stop = src_root.join(".pipelinefs").join("tombstones");
                remove_empty_dirs_upwards(parent, &stop);
            }
        }
    }

    // release locks explicitly (removes file locks too)
    locks.release_with_roots(&roots, &owner, &lock_keys);
    std::mem::forget(_guard);

    if evaluate && report.errors.is_empty() {
        let actx = ActionContext { cause: cause.clone(), plan: plan.clone(), phase: "post".into(), result: Some(report.clone()) };
        if let Err(e) = registry.run_actions("post", &actx, &plan.post_actions) {
            report.errors.push(format!("post_action failed: {e}"));
        }
    }

    Ok(report)
}
