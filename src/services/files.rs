use std::{path::PathBuf, time::UNIX_EPOCH};

use crate::{payloads::FileDescription, store::AppState};

pub fn get_tombstone_path(root: &PathBuf, subpath: &str) -> PathBuf {
    root.join(".pipelinefs").join("tombstones").join(subpath)
}

pub fn has_tombstone(root: PathBuf, subpath: &str) -> bool {
    get_tombstone_path(&root, subpath).exists()
}

pub fn is_tombstone(root: &PathBuf, candidate: &PathBuf) -> bool {
    let tombstone_root = root
        .join(".pipelinefs")
        .join("tombstones");

    candidate.starts_with(tombstone_root)
}

pub fn directory_raw(
    state: &AppState,
    subpath: &str,
) -> Vec<FileDescription> {
    let config = state.config.read().unwrap();
    let mut entries = Vec::new();

    for root in config.get_paths() {

        //
        // Stage tombstones first
        //
        let tombstone_dir =
            get_tombstone_path(&root, subpath);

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

pub fn stat(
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
    file_description(&find(state, subpath)?, subpath, false)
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
    find(state, subpath).is_some()
}

pub fn find(state: &AppState, subpath: &str) -> Option<PathBuf> {
    let config = state.config.read().unwrap();

    for root in config.get_paths() {
        let tombstone = root
            .join(".pipelinefs")
            .join("tombstones")
            .join(subpath);

        if tombstone.exists() {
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