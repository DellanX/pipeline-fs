use std::{fs::read_dir, path::{Path, PathBuf}, time::UNIX_EPOCH};

use crate::{payloads::FileDescription, store::AppState};

pub fn get_directory_entries(path: PathBuf) -> Vec<PathBuf> {
    let mut dir_entries: Vec<PathBuf> = vec![];
    if let Ok(entries) = read_dir(path) {
        for entry in entries {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                println!("Subdirectory: {}", entry.path().display());
                dir_entries.append(&mut get_directory_entries(entry.path()));
            } else {
                dir_entries.push(entry.path());
            }
        }
    }
    dir_entries
}

pub fn directory(state: &AppState, subpath: String) -> Vec<FileDescription> {
    vec![]
}

pub fn stat(state: &AppState, subpath: String) -> Vec<PathBuf> {
    state.config
        .read()
        .unwrap()
        .get_paths()
        .iter()
        .map(|p| p.join(subpath.clone()))
        .filter(|p| p.exists())
        .collect::<Vec<_>>()
}

pub fn file(state: &AppState, subpath: String) -> Option<FileDescription> {
    let path = find(state, subpath)?;
    let metadata = path.metadata().unwrap();

    Some(FileDescription {
        path: path.to_str().unwrap().to_string(),
        size: metadata.len(),
        modified: metadata.modified().unwrap().duration_since(UNIX_EPOCH).expect("Time should go forward").as_secs(),
        checksum: 0,
    })
}

pub fn exists(state: &AppState, subpath: String) -> bool {
    find(state, subpath).is_some()
}

pub fn find(state: &AppState, subpath: String) -> Option<PathBuf> {
    let config = state.config.read().unwrap();
    
    // TODO: Add support for tombstone files!
    let root_path = Path::new(&config.root.path).join(subpath.clone());
    if root_path.exists() {
        return Some(root_path);
    }
    
    let anchor_path = Path::new(&config.anchor.path).join(subpath.clone());
    if anchor_path.exists() {
        return Some(anchor_path);
    }

    for (_, node) in config.nodes.iter().enumerate() {
        let node_path = Path::new(&node.path).join(subpath.clone());
        if node_path.exists() {
            return Some(node_path);
        }
    }

    return None;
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