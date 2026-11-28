use std::{fs::read_dir, path::{Path, PathBuf}, time::UNIX_EPOCH};

use crate::{payloads::FileDescription, store::AppState};

pub fn get_directory_entries(path: &PathBuf) -> Vec<PathBuf> {
    let mut dir_entries: Vec<PathBuf> = vec![];
    if let Ok(entries) = read_dir(path) {
        for entry in entries {
            let entry = entry.unwrap();
            dir_entries.push(entry.path());
        }
    }
    dir_entries
}

pub fn directory(state: &AppState, subpath: String) -> Vec<FileDescription> {
    stat(state, subpath)
        .iter()
        .map(get_directory_entries)
        .flatten()
        .map(file_description)
        .filter(|p|p.is_some())
        .map(|p|p.unwrap())
        .collect::<Vec<_>>()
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
    file_description(find(state, subpath)?)
}

pub fn file_description(path: PathBuf) -> Option<FileDescription> {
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
    state.config
        .read()
        .unwrap()
        .get_paths()
        .iter()
        .map(|p|p.join(subpath.clone()))
        .filter(|p|p.exists())
        .next()
        .clone()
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