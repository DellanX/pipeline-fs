use std::{
    collections::HashMap,
    fs,
    io,
    path::{Path, PathBuf},
    time::{Duration, UNIX_EPOCH},
};

use async_graphql::SimpleObject;
use serde::{Deserialize, Serialize};

use crate::{services::files, store::AppState};

use super::lock::MigrationLockManager;

#[derive(Debug, Clone, SimpleObject, Serialize, Deserialize)]
pub struct MigrationRunResult {
    pub edge_id: String,
    pub source: String,
    pub destination: String,
    pub copied_files: u64,
    pub copied_dirs: u64,
    pub tombstones_copied: u64,
    pub tombstones_removed: u64,
    pub source_entries_removed: u64,
    pub skipped_changed: u64,
    pub errors: Vec<String>,
}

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

fn stages_after(config: &crate::config::pipeline::PipelineConfig, dest_key: &str) -> Vec<PathBuf> {
    let mounts = config.get_stage_mounts();
    let dest_path = config.mount_for_key(dest_key).map(|m| m.path).unwrap_or_default();
    let mut seen = false;
    let mut out = Vec::new();
    for m in mounts {
        let p = m.path.clone();
        if seen {
            out.push(PathBuf::from(&p));
        }
        if p == dest_path {
            seen = true;
        }
    }
    out
}

fn has_real_entry_under(root: &Path, subpath: &str) -> bool {
    let clean = normalize_subpath(subpath);
    let p = if clean.is_empty() { root.to_path_buf() } else { root.join(&clean) };
    if p.is_file() || p.is_symlink() { return true; }
    if p.is_dir() {
        // any real descendant
        let mut stack = vec![p];
        while let Some(cur) = stack.pop() {
            if let Ok(rd) = fs::read_dir(&cur) {
                for e in rd.flatten() {
                    let path = e.path();
                    // skip .pipelinefs
                    if let Ok(rel) = path.strip_prefix(root) {
                        if is_internal(rel) { continue; }
                    }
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
        if has_real_entry_under(&root, subpath) {
            return true;
        }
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
            if meta.is_dir() {
                walk(&path, root, out);
                out.push(path); // dir after children
            } else {
                out.push(path);
            }
        }
    }
    if source_root.exists() {
        walk(source_root, source_root, &mut out);
    }
    // sort by depth desc then path for stable child-before-parent behavior
    out.sort_by(|a,b| {
        let da = a.components().count();
        let db = b.components().count();
        db.cmp(&da).then_with(|| a.cmp(b))
    });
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
            if meta.is_dir() {
                walk(&path, base, out);
            } else if meta.is_file() {
                if let Ok(rel) = path.strip_prefix(base) {
                    let key = rel.to_string_lossy().replace('\\', "/");
                    out.push((key, path));
                }
            }
        }
    }
    if base.exists() { walk(&base, &base, &mut out); }
    out.sort_by(|a,b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0))); // deeper first
    out
}

pub fn run_manual_migration(state: &AppState, edge_id: &str) -> Result<MigrationRunResult, String> {
    let (resolved_edge_id, source_key, dest_key, source_path, dest_path) = resolve_edge(state, edge_id)?;
    let src_root = PathBuf::from(&source_path);
    let dst_root = PathBuf::from(&dest_path);
    if !src_root.exists() { return Err(format!("source path does not exist: {}", src_root.display())); }
    if !dst_root.exists() { fs::create_dir_all(&dst_root).map_err(|e| format!("failed to create destination root: {e}"))?; }

    // Lock non-root nodes involved (node is single-use).
    let lock_keys = MigrationLockManager::normalize_keys([source_key.clone(), dest_key.clone()]);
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
    let owner = format!("manual-{}", uuid::Uuid::new_v4());
    let guard = locks.try_acquire(&roots, &lock_keys, &owner, timeout).map_err(|e| e.message)?;
    let _guard = guard; // dropped at end

    let mut report = MigrationRunResult {
        edge_id: resolved_edge_id,
        source: source_key.clone(),
        destination: dest_key.clone(),
        copied_files: 0,
        copied_dirs: 0,
        tombstones_copied: 0,
        tombstones_removed: 0,
        source_entries_removed: 0,
        skipped_changed: 0,
        errors: Vec::new(),
    };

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
                    // remove source dir if empty (never remove stage root)
                    if src_path != src_root {
                        if fs::remove_dir(&src_path).is_ok() { report.source_entries_removed += 1; }
                    }
                }
                Err(e) => report.errors.push(format!("mkdir {}: {e}", dst_path.display())),
            }
            continue;
        }

        // file/symlink: copy then verify then delete
        let before = snap(&src_path);
        if !before.exists || !before.is_file {
            // skip non-regular files for now (symlinks/devices) - could be extended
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

        // delete source only after verified copy
        if source_key == "root" {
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

    // 2) tombstone markers
    for (subpath, tomb_path) in collect_tombstone_markers(&src_root) {
        let needed_below = tombstone_needed_below_destination(state, &dest_key, &subpath);
        let dst_tomb = files::get_tombstone_path(&dst_root, &subpath);
        if needed_below {
            // copy marker to destination, verify, then delete source marker
            if let Err(e) = copy_file_atomic(&tomb_path, &dst_tomb) {
                report.errors.push(format!("copy tombstone {}: {e}", subpath));
                continue;
            }
            if !dst_tomb.is_file() {
                report.errors.push(format!("verify tombstone failed for {}", subpath));
                continue;
            }
            report.tombstones_copied += 1;
            match fs::remove_file(&tomb_path) {
                Ok(_) => { report.tombstones_removed += 1; report.source_entries_removed += 1; }
                Err(e) => report.errors.push(format!("remove source tombstone {}: {e}", subpath)),
            }
        } else {
            // destination is boundary: delete both source and dest tombstones
            match fs::remove_file(&tomb_path) {
                Ok(_) => { report.tombstones_removed += 1; report.source_entries_removed += 1; }
                Err(e) => report.errors.push(format!("remove source tombstone {}: {e}", subpath)),
            }
            if dst_tomb.is_file() || dst_tomb.is_symlink() {
                let _ = fs::remove_file(&dst_tomb);
                report.tombstones_removed += 1;
            } else if dst_tomb.is_dir() {
                let _ = fs::remove_dir_all(&dst_tomb);
            }
        }
        if let Some(parent) = tomb_path.parent() {
            // only clean inside tombstone tree
            let stop = src_root.join(".pipelinefs").join("tombstones");
            remove_empty_dirs_upwards(parent, &stop);
        }
    }

    // release locks explicitly (removes file locks too)
    locks.release_with_roots(&roots, &owner, &lock_keys);
    std::mem::forget(_guard);

    Ok(report)
}
