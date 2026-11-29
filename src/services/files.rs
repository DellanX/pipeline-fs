use std::{collections::HashSet, path::PathBuf, time::UNIX_EPOCH};

use crate::{payloads::FileDescription, store::AppState};


pub fn get_tombstone_path(root: &PathBuf, subpath: &str) -> PathBuf {
    root.join(".pipelinefs").join("tombstones").join(subpath)
}

pub fn directory_walk(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    let mut entries = Vec::new();

    for entry in directory(state, subpath) {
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
        .collect()
}

pub fn directory_resolved(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    let entries = directory_stack(state, subpath);
    let subpath_buf = PathBuf::from(subpath);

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
    let path = if tombstone {
        get_tombstone_path(root, subpath)
    } else {
        root.join(subpath)
    };

    let metadata = path.metadata().ok()?;

    Some(FileDescription {
        root: root.clone(),
        subpath: PathBuf::from(subpath),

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

    for root in config.get_paths() {
        let tombstone = root
            .join(".pipelinefs")
            .join("tombstones")
            .join(subpath);

        if tombstone.is_file() {
            return None;
        }

        if root.join(subpath).exists() {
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