use std::path::Path;

use crate::payloads::{CapacitySummary, DirectoryUsage, DirectoryUsageSummary, StageSpace};

pub fn directory_usage(path: &Path) -> std::io::Result<DirectoryUsage> {
    let mut usage = DirectoryUsage {
        bytes: 0,
        file_count: 0,
    };

    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            let child_usage = directory_usage(&entry.path())?;
            usage.bytes = usage.bytes.saturating_add(child_usage.bytes);
            usage.file_count = usage.file_count.saturating_add(child_usage.file_count);
        } else if file_type.is_file() {
            usage.bytes = usage
                .bytes
                .saturating_add(file_space_usage(&entry.metadata()?));
            usage.file_count = usage.file_count.saturating_add(1);
        }
    }

    Ok(usage)
}

#[cfg(unix)]
pub fn file_space_usage(metadata: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;

    metadata.blocks().saturating_mul(512)
}

#[cfg(not(unix))]
pub fn file_space_usage(metadata: &std::fs::Metadata) -> u64 {
    metadata.len()
}

pub fn directory_usage_summary<'a>(
    spaces: impl Iterator<Item = &'a StageSpace>,
    configured_directory_count: usize,
) -> DirectoryUsageSummary {
    spaces.fold(
        DirectoryUsageSummary {
            configured_directory_count,
            scanned_directory_count: 0,
            file_count: 0,
            total_bytes: 0,
        },
        |mut summary, space| {
            if let (Some(bytes), Some(file_count)) = (space.directory_bytes, space.file_count) {
                summary.scanned_directory_count += 1;
                summary.total_bytes = summary.total_bytes.saturating_add(bytes);
                summary.file_count = summary.file_count.saturating_add(file_count);
            }
            summary
        },
    )
}

pub fn total_capacity<'a>(spaces: impl Iterator<Item = &'a StageSpace>) -> CapacitySummary {
    let mut filesystems = std::collections::BTreeMap::new();
    for space in spaces {
        if let (Some(id), Some(total), Some(used), Some(available)) = (
            space.filesystem_id,
            space.total_bytes,
            space.used_bytes,
            space.available_bytes,
        ) {
            filesystems.entry(id).or_insert((total, used, available));
        }
    }

    filesystems.values().fold(
        CapacitySummary {
            filesystem_count: filesystems.len(),
            total_bytes: 0,
            used_bytes: 0,
            available_bytes: 0,
        },
        |mut total, (capacity, used, available)| {
            total.total_bytes = total.total_bytes.saturating_add(*capacity);
            total.used_bytes = total.used_bytes.saturating_add(*used);
            total.available_bytes = total.available_bytes.saturating_add(*available);
            total
        },
    )
}

#[cfg(unix)]
pub fn filesystem_space(path: &Path) -> std::io::Result<(u64, u64, u64, u64)> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;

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
    Ok((
        filesystem_id,
        total_bytes,
        total_bytes.saturating_sub(free_bytes),
        available_bytes,
    ))
}

#[cfg(not(unix))]
pub fn filesystem_space(_path: &Path) -> std::io::Result<(u64, u64, u64, u64)> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "filesystem space reporting is not supported on this platform",
    ))
}