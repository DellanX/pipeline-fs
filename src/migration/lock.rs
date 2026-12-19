use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NodeLockRecord {
    pub node_key: String,
    pub owner: String,
    pub acquired_at_ms: u64,
    pub expires_at_ms: u64,
    pub timeout_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockError {
    pub message: String,
}

impl LockError {
    pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } }
}

impl std::fmt::Display for LockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}", self.message) }
}
impl std::error::Error for LockError {}

#[derive(Clone, Default)]
pub struct MigrationLockManager {
    inner: Arc<Mutex<LockState>>,
}

#[derive(Default)]
struct LockState {
    nodes: HashMap<String, NodeLockRecord>, // node_key -> record
    waiters: HashMap<String, VecDeque<u64>>, // node_key -> waiter ids (FIFO, in-memory)
    next_waiter: u64,
}

pub struct LockGuard {
    manager: MigrationLockManager,
    pub owner: String,
    pub keys: Vec<String>,
    pub timeout: Duration,
}

impl Drop for LockGuard {
    fn drop(&mut self) {
        let _ = self.manager.release(&self.owner, &self.keys);
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

fn lock_file_path(node_root: &PathBuf) -> PathBuf {
    node_root.join(".pipelinefs").join("lock.json")
}

fn read_file_lock(node_root: &PathBuf) -> Option<NodeLockRecord> {
    let path = lock_file_path(node_root);
    let data = fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

fn write_file_lock(node_root: &PathBuf, rec: &NodeLockRecord) -> Result<(), LockError> {
    let path = lock_file_path(node_root);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| LockError::new(format!("failed to create lock dir {}: {e}", parent.display())))?;
    }
    let tmp = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(rec).map_err(|e| LockError::new(e.to_string()))?;
    fs::write(&tmp, body).map_err(|e| LockError::new(format!("failed to write lock file {}: {e}", tmp.display())))?;
    fs::rename(&tmp, &path).map_err(|e| LockError::new(format!("failed to persist lock file {}: {e}", path.display())))?;
    Ok(())
}

fn remove_file_lock_if_owner(node_root: &PathBuf, owner: &str) {
    let path = lock_file_path(node_root);
    if let Some(rec) = read_file_lock(node_root) {
        if rec.owner != owner && rec.expires_at_ms > now_ms() {
            return;
        }
    }
    let _ = fs::remove_file(path);
}

impl MigrationLockManager {
    pub fn new() -> Self { Self::default() }

    /// Normalize/validate keys: ignore root, dedupe, deterministic order.
    pub fn normalize_keys(keys: impl IntoIterator<Item = String>) -> Vec<String> {
        let mut out: Vec<String> = keys.into_iter().filter(|k| k != "root" && !k.is_empty()).collect();
        out.sort();
        out.dedup();
        out
    }

    /// Fail-fast acquisition for manual migrations.
    pub fn try_acquire(
        &self,
        node_roots: &HashMap<String, PathBuf>,
        keys: &[String],
        owner: &str,
        timeout: Duration,
    ) -> Result<LockGuard, LockError> {
        let keys = Self::normalize_keys(keys.iter().cloned());
        if keys.is_empty() {
            return Ok(LockGuard { manager: self.clone(), owner: owner.to_string(), keys, timeout });
        }
        let mut state = self.inner.lock().unwrap();
        let now = now_ms();
        // Clean expired in-memory locks.
        state.nodes.retain(|_, r| r.expires_at_ms > now);

        for key in &keys {
            let root = node_roots.get(key).ok_or_else(|| LockError::new(format!("unknown node key '{key}'")))?;
            // Respect existing in-memory lock.
            if let Some(rec) = state.nodes.get(key) {
                if rec.owner != owner && rec.expires_at_ms > now {
                    return Err(LockError::new(format!("node '{key}' is locked by another migration (owner {}, expires_at_ms {})", rec.owner, rec.expires_at_ms)));
                }
            }
            // Respect persisted file lock (crash recovery / visibility).
            if let Some(rec) = read_file_lock(root) {
                if rec.node_key == *key && rec.owner != owner && rec.expires_at_ms > now {
                    // Import into memory so we don't miss it.
                    state.nodes.insert(key.clone(), rec.clone());
                    return Err(LockError::new(format!("node '{key}' is locked by another migration (owner {}, expires_at_ms {})", rec.owner, rec.expires_at_ms)));
                }
            }
        }

        let expires_at_ms = now + timeout.as_millis() as u64;
        let mut acquired: Vec<String> = Vec::new();
        for key in &keys {
            let root = node_roots.get(key).unwrap();
            let rec = NodeLockRecord {
                node_key: key.clone(),
                owner: owner.to_string(),
                acquired_at_ms: now,
                expires_at_ms,
                timeout_secs: timeout.as_secs().max(1),
            };
            if let Err(e) = write_file_lock(root, &rec) {
                // rollback
                for k in &acquired {
                    state.nodes.remove(k);
                    if let Some(r) = node_roots.get(k) { remove_file_lock_if_owner(r, owner); }
                }
                return Err(e);
            }
            state.nodes.insert(key.clone(), rec.clone());
            acquired.push(key.clone());
        }
        Ok(LockGuard { manager: self.clone(), owner: owner.to_string(), keys, timeout })
    }

    /// Queueing acquisition for triggered migrations (FIFO, in-process).
    /// This is simple polling/wakeup via condvar-less sleep loop to keep deps minimal.
    pub fn acquire_queued(
        &self,
        node_roots: &HashMap<String, PathBuf>,
        keys: &[String],
        owner: &str,
        timeout: Duration,
    ) -> Result<LockGuard, LockError> {
        let keys = Self::normalize_keys(keys.iter().cloned());
        if keys.is_empty() {
            return Ok(LockGuard { manager: self.clone(), owner: owner.to_string(), keys, timeout });
        }
        let waiter_id = {
            let mut state = self.inner.lock().unwrap();
            let id = state.next_waiter;
            state.next_waiter += 1;
            for k in &keys { state.waiters.entry(k.clone()).or_default().push_back(id); }
            id
        };
        loop {
            let attempt = {
                let mut state = self.inner.lock().unwrap();
                let now = now_ms();
                state.nodes.retain(|_, r| r.expires_at_ms > now);
                let mut ready = true;
                for k in &keys {
                    let front = state.waiters.get(k).and_then(|q| q.front()).copied();
                    if front != Some(waiter_id) { ready = false; break; }
                    if let Some(rec) = state.nodes.get(k) {
                        if rec.owner != owner && rec.expires_at_ms > now { ready = false; break; }
                    }
                    if let Some(root) = node_roots.get(k) {
                        if let Some(rec) = read_file_lock(root) {
                            if rec.owner != owner && rec.expires_at_ms > now { ready = false; break; }
                        }
                    }
                }
                if ready {
                    // remove waiter ids from fronts
                    for k in &keys {
                        if let Some(q) = state.waiters.get_mut(k) {
                            if q.front() == Some(&waiter_id) { q.pop_front(); }
                            if q.is_empty() { state.waiters.remove(k); }
                        }
                    }
                    true
                } else {
                    false
                }
            };
            if attempt {
                // Now take via try_acquire; if it races, loop again.
                match self.try_acquire(node_roots, &keys, owner, timeout) {
                    Ok(g) => return Ok(g),
                    Err(_) => {
                        std::thread::sleep(Duration::from_millis(200));
                        continue;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    pub fn extend(&self, node_roots: &HashMap<String, PathBuf>, owner: &str, keys: &[String], timeout: Duration) -> Result<(), LockError> {
        let keys = Self::normalize_keys(keys.iter().cloned());
        let mut state = self.inner.lock().unwrap();
        let now = now_ms();
        for key in &keys {
            match state.nodes.get(key) {
                Some(rec) if rec.owner == owner => {}
                _ => return Err(LockError::new(format!("cannot extend lock for '{key}': not owned by {owner}"))),
            }
            let root = node_roots.get(key).ok_or_else(|| LockError::new(format!("unknown node key '{key}'")))?;
            let rec = NodeLockRecord {
                node_key: key.clone(),
                owner: owner.to_string(),
                acquired_at_ms: state.nodes.get(key).map(|r| r.acquired_at_ms).unwrap_or(now),
                expires_at_ms: now + timeout.as_millis() as u64,
                timeout_secs: timeout.as_secs().max(1),
            };
            write_file_lock(root, &rec)?;
            state.nodes.insert(key.clone(), rec);
        }
        Ok(())
    }

    pub fn release(&self, owner: &str, keys: &[String]) -> Result<(), LockError> {
        let keys = Self::normalize_keys(keys.iter().cloned());
        let mut state = self.inner.lock().unwrap();
        for key in &keys {
            let owned = state.nodes.get(key).map(|r| r.owner == owner).unwrap_or(false);
            if owned {
                state.nodes.remove(key);
            }
        }
        Ok(())
    }

    pub fn release_with_roots(&self, node_roots: &HashMap<String, PathBuf>, owner: &str, keys: &[String]) {
        let keys = Self::normalize_keys(keys.iter().cloned());
        let mut state = self.inner.lock().unwrap();
        for key in &keys {
            let owned = state.nodes.get(key).map(|r| r.owner == owner).unwrap_or(false)
                || state.nodes.get(key).is_none();
            if owned {
                state.nodes.remove(key);
            }
            if let Some(root) = node_roots.get(key) {
                remove_file_lock_if_owner(root, owner);
            }
        }
    }
}

impl LockGuard {
    pub fn release_with_roots(mut self, node_roots: &HashMap<String, PathBuf>) {
        self.manager.release_with_roots(node_roots, &self.owner, &self.keys);
        self.keys.clear(); // prevent Drop double-release side effects
    }
}
