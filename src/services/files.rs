use std::{collections::HashSet, path::PathBuf, time::UNIX_EPOCH};

use crate::{payloads::FileDescription, store::AppState};


pub fn get_tombstone_path(root: &PathBuf, subpath: &str) -> PathBuf {
    let clean = normalize_subpath(subpath);
    let mut p = root.join(".pipelinefs").join("tombstones");
    if !clean.is_empty() {
        p = p.join(clean);
    }
    p
}

fn normalize_subpath(subpath: &str) -> String {
    subpath.trim_matches('/').trim_start_matches("./").to_string()
}

fn is_internal_pipeline_path(path: &PathBuf) -> bool {
    path.components().next().map(|c| c.as_os_str() == ".pipelinefs").unwrap_or(false)
}

pub fn directory_walk(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    let mut entries = Vec::new();

    // Avoid infinite recursion if the root is ever resolved as a child of itself.
    let root_key = PathBuf::from(normalize_subpath(subpath));

    for entry in directory(state, subpath) {
        if entry.subpath == root_key {
            continue;
        }
        entries.push(entry.clone());

        if entry.directory {
            entries.extend(
                directory_walk(
                    state,
                    entry.subpath.to_string_lossy().as_ref(),
                )
            );
        }
    }

    entries
}

pub fn directory(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    directory_resolved(state, subpath)
        .into_iter()
        .filter(|entry| !entry.tombstone)
        .filter(|entry| !is_internal_pipeline_path(&entry.subpath))
        .collect()
}

pub fn directory_resolved(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    let entries = directory_stack(state, subpath);
    let subpath_buf = PathBuf::from(normalize_subpath(subpath));

    //
    // Resolve the requested object itself.
    //
    let parent =
        entries.iter()
            .find(|entry| entry.subpath == subpath_buf);

    match parent {
        Some(entry) if entry.tombstone => {
            return Vec::new();
        }

        Some(entry) if !entry.directory => {
            return Vec::new();
        }

        _ => {}
    }

    // If the directory itself is tombstoned in any higher/visible stage, hide it.
    if !subpath_buf.as_os_str().is_empty() && is_tombstoned_anywhere(state, &subpath_buf.to_string_lossy()) {
        return Vec::new();
    }

    //
    // Resolve children.
    //
    let mut seen = HashSet::new();

    entries
        .into_iter()
        .filter(|entry| {
            entry.subpath != subpath_buf
        })
        .filter(|entry| {
            // Hide entries that have a tombstone anywhere in the stack (including parent-dir tombstones).
            let key = entry.subpath.to_string_lossy();
            !is_tombstoned_anywhere(state, &key)
        })
        .filter(|entry| {
            seen.insert(entry.subpath.clone())
        })
        .collect()
}

pub fn directory_stack(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    let config = state.config.read().unwrap();
    let mut entries = Vec::new();

    for root in config.get_paths() {

        //
        // Stage tombstones first
        //
        let tombstone_dir = get_tombstone_path(&root, subpath);
        entries.extend(file_description(&root, subpath, true));

        if let Ok(children) = std::fs::read_dir(&tombstone_dir) {
            for child in children.flatten() {
                let logical_subpath = PathBuf::from(subpath)
                    .join(child.file_name());

                entries.extend(
                    file_description(
                        &root,
                        logical_subpath.to_string_lossy().as_ref(),
                        true,
                    )
                );
            }
        }

        //
        // Then stage files
        //
        let directory = root.join(subpath);
        entries.extend(file_description(&root, subpath, false));

        if let Ok(children) = std::fs::read_dir(&directory) {
            for child in children.flatten() {
                let logical_subpath = PathBuf::from(subpath)
                    .join(child.file_name());

                // Skip children hidden by a tombstone file in this same stage
                // (including parent-directory tombstones).
                let child_key = logical_subpath.to_string_lossy().to_string();
                if is_tombstoned_in_root(&root, &child_key) {
                    continue;
                }

                entries.extend(
                    file_description(
                        &root,
                        logical_subpath.to_string_lossy().as_ref(),
                        false,
                    )
                );
            }
        }
    }

    entries
}

fn is_tombstoned_in_root(root: &PathBuf, subpath: &str) -> bool {
    let clean = normalize_subpath(subpath);
    if clean.is_empty() {
        return false;
    }
    let mut cur = PathBuf::from(&clean);
    loop {
        let t = get_tombstone_path(root, &cur.to_string_lossy());
        if t.is_file() {
            return true;
        }
        if !cur.pop() { break; }
    }
    false
}

fn is_tombstoned_anywhere(state: &AppState, subpath: &str) -> bool {
    let clean = normalize_subpath(subpath);
    if clean.is_empty() {
        return false;
    }
    let config = state.config.read().unwrap();
    for root in config.get_paths() {
        if is_tombstoned_in_root(&root, &clean) {
            return true;
        }
    }
    false
}

pub fn get_stack(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    let config = state.config.read().unwrap();
    let mut entries = Vec::new();

    for root in config.get_paths() {
        entries.extend(
            file_description(&root, subpath, true)
        );

        entries.extend(
            file_description(&root, subpath, false)
        );
    }

    entries
}

pub fn file(state: &AppState, subpath: &str) -> Option<FileDescription> {
    file_description(&resolve_file(state, subpath)?, subpath, false)
}

pub fn path(state: &AppState, subpath: &str) -> Option<PathBuf> {
    let desc  = file_description(&resolve_file(state, subpath)?, subpath, false)?;
    Some(desc.get_path())
}

pub fn file_description(
    root: &PathBuf,
    subpath: &str,
    tombstone: bool,
) -> Option<FileDescription> {
    let is_root_path = subpath.is_empty() || subpath == "." || subpath == "/";

    let path = if tombstone {
        get_tombstone_path(root, subpath)
    } else if is_root_path {
        root.clone()
    } else {
        root.join(subpath)
    };

    let metadata = path.metadata().ok()?;

    // Tombstones are file markers. A directory at a tombstone path is just a
    // parent container created for nested tombstones (e.g. tombstones/subdir/
    // exists because tombstones/subdir/file.txt was deleted) and must NOT be
    // interpreted as "the whole directory/path is deleted". This also prevents
    // the tombstones base dir from masking the browse root ("").
    if tombstone && metadata.is_dir() {
        return None;
    }

    Some(FileDescription {
        root: root.clone(),
        subpath: PathBuf::from(if is_root_path { "" } else { subpath }),

        tombstone,
        directory: metadata.is_dir(),

        size: metadata.len(),
        modified: metadata
            .modified()
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_secs(),

        checksum: 0,
    })
}

pub fn exists(state: &AppState, subpath: &str) -> bool {
    resolve_file(state, subpath).is_some() 
}

pub fn resolve_file(state: &AppState, subpath: &str) -> Option<PathBuf> {
    let config = state.config.read().unwrap();
    let clean = normalize_subpath(subpath);

    for root in config.get_paths() {
        // A tombstone file at the exact path OR at any parent directory hides this path.
        let mut blocked = false;
        let mut cur = PathBuf::from(&clean);
        loop {
            let t = get_tombstone_path(&root, &cur.to_string_lossy());
            if t.is_file() {
                blocked = true;
                break;
            }
            if !cur.pop() { break; }
        }
        // Also check the empty/root marker only if explicitly present as file (handled above for non-empty).
        if blocked {
            return None;
        }

        let candidate = if clean.is_empty() { root.clone() } else { root.join(&clean) };
        if candidate.exists() {
            return Some(root.clone());
        }
    }
    None
}

// directory
// file
// exists
// find
// 
// reesolveFile
// locateFile
// effectiveDirectory
// 
// previewRule
// explainFile
// pendingTransitions
// 
// touuchFile
// mkdir
// deleteFile
// 
// seedTestFiles
pub fn seed_test_files() { }