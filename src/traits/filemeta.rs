use crate::payloads::StorageDescription;

pub trait FileMeta {
    fn filesystem(&self) -> u64;
    fn total_bytes(&self) -> u64;
    fn used_bytes(&self) -> u64;
    fn free_bytes(&self) -> u64;
    fn storage(&self) -> StorageDescription;
}