use std::{os::unix::fs::MetadataExt, path::Path};

use crate::payloads::StorageDescription;

pub fn device_id(path: &Path) -> u64 {
    let meta = storage_info(path);
    meta.unwrap().id
}

pub fn total_bytes(path: &Path) -> u64 {
    let meta = storage_info(path);
    meta.unwrap().total_bytes
}

pub fn used_bytes(path: &Path) -> u64 {
    let meta: Result<StorageDescription, std::io::Error> = storage_info(path);
    meta.unwrap().used_bytes
}

pub fn free_bytes(path: &Path) -> u64 {
    let meta = storage_info(path);
    meta.unwrap().free_bytes
}

#[cfg(unix)]
pub fn storage_info(path: &Path) -> std::io::Result<StorageDescription> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let filesystem_id = std::fs::metadata(path)?.dev();
    let path = CString::new(path.as_os_str().as_bytes())
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    let mut stats = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    let result = unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }

    let stats = unsafe { stats.assume_init() };
    let block_size = stats.f_frsize as u64;
    let total_bytes = (stats.f_blocks as u64).saturating_mul(block_size);
    let free_bytes = (stats.f_bfree as u64).saturating_mul(block_size);
    let available_bytes = (stats.f_bavail as u64).saturating_mul(block_size);
    Ok(StorageDescription {
        id: filesystem_id,

        used_bytes: total_bytes.saturating_sub(free_bytes),
        free_bytes: available_bytes,
        total_bytes: total_bytes,
    })
}

#[cfg(not(unix))]
pub fn filesystem_space(_path: &Path) -> std::io::Result<(u64, u64, u64, u64)> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "filesystem space reporting is not supported on this platform",
    ))
}