use std::path::PathBuf;

use s3s::{
    S3, S3ErrorCode::{NoSuchBucket, NoSuchKey}, S3Request, S3Response, S3Result, dto::{
        Bucket, CommonPrefix, DeleteObjectInput, DeleteObjectOutput, GetObjectInput, GetObjectOutput, HeadBucketInput, HeadBucketOutput, HeadObjectInput, HeadObjectOutput, ListBucketsInput, ListBucketsOutput, ListObjectsV2Input, ListObjectsV2Output, Object, PutObjectInput, PutObjectOutput, StreamingBlob
    }
};
use tokio_stream::StreamExt;
use tokio_util::bytes;

use crate::{services::files, store::AppState};

#[derive(Clone)]
pub struct PipelineFsS3 {
    pub state: AppState,
}

#[derive(Clone, Debug)]
struct BucketTarget {
    name: String,
    /// Root path for direct bucket access. None means aggregated (overlay) view.
    root: Option<PathBuf>,
    writable: bool,
    aggregated: bool,
}

fn normalize_prefix(prefix: &str) -> String {
    let p = prefix.trim_matches('/');
    if p.is_empty() { String::new() } else { p.to_string() }
}

impl PipelineFsS3 {

    fn resolve_bucket(&self, bucket: &str) -> Option<BucketTarget> {
        let config = self.state.config.read().unwrap();
        match bucket {
            "default" | "" => Some(BucketTarget {
                name: "default".to_string(),
                root: None,
                writable: true,
                aggregated: true,
            }),
            "root" => Some(BucketTarget {
                name: "root".to_string(),
                root: Some(PathBuf::from(&config.root.path)),
                writable: true,
                aggregated: false,
            }),
            "anchor" => Some(BucketTarget {
                name: "anchor".to_string(),
                root: Some(PathBuf::from(&config.anchor.path)),
                writable: false,
                aggregated: false,
            }),
            _ => {
                let node_id = bucket.strip_prefix("stage-").unwrap_or(bucket);
                config.nodes.iter().find(|n| n.id == node_id || n.id == bucket).map(|n| BucketTarget {
                    name: format!("stage-{}", n.id),
                    root: Some(PathBuf::from(&n.path)),
                    writable: false,
                    aggregated: false,
                })
            }
        }
    }

    fn root_stage_path(&self) -> PathBuf {
        PathBuf::from(&self.state.config.read().unwrap().root.path)
    }

    fn list_dir_entries(&self, target: &BucketTarget, prefix: &str, delimiter: Option<&str>) -> (Vec<Object>, Vec<CommonPrefix>) {
        if target.aggregated {
            let entries = match delimiter {
                Some("/") => files::directory(&self.state, prefix),
                _ => files::directory_walk(&self.state, prefix),
            };
            let mut files_out = Vec::new();
            let mut dirs_out = Vec::new();
            for entry in entries {
                let key = entry.get_subpath_str();
                // hide internal tombstone store from the aggregated/default bucket
                if key == ".pipelinefs" || key.starts_with(".pipelinefs/") {
                    continue;
                }
                if entry.directory {
                    let mut p = key;
                    if !p.ends_with('/') { p.push('/'); }
                    dirs_out.push(CommonPrefix { prefix: Some(p), ..Default::default() });
                } else {
                    files_out.push(Object {
                        key: Some(key),
                        size: Some(entry.size as i64),
                        last_modified: None,
                        ..Default::default()
                    });
                }
            }
            dirs_out.sort_by(|a,b| a.prefix.cmp(&b.prefix));
            dirs_out.dedup_by(|a,b| a.prefix == b.prefix);
            files_out.sort_by(|a,b| a.key.cmp(&b.key));
            return (files_out, dirs_out);
        }

        let root = target.root.clone().unwrap_or_else(|| self.root_stage_path());
        let clean = normalize_prefix(prefix);
        let base = if clean.is_empty() { root.clone() } else { root.join(&clean) };
        if !base.exists() || !base.is_dir() {
            return (Vec::new(), Vec::new());
        }
        let mut files_out = Vec::new();
        let mut dirs_out = Vec::new();

        if delimiter == Some("/") {
            if let Ok(rd) = std::fs::read_dir(&base) {
                for item in rd.flatten() {
                    let name = item.file_name().to_string_lossy().to_string();
                    let rel = if clean.is_empty() { name.clone() } else { format!("{}/{}", clean, name) };
                    let meta = match item.metadata() { Ok(m) => m, Err(_) => continue };
                    if meta.is_dir() {
                        dirs_out.push(CommonPrefix { prefix: Some(format!("{}/", rel)), ..Default::default() });
                    } else if meta.is_file() {
                        files_out.push(Object {
                            key: Some(rel),
                            size: Some(meta.len() as i64),
                            last_modified: None,
                            ..Default::default()
                        });
                    }
                }
            }
        } else {
            fn walk(base: &PathBuf, root: &PathBuf, files_out: &mut Vec<Object>, dirs_out: &mut Vec<CommonPrefix>) {
                if let Ok(rd) = std::fs::read_dir(base) {
                    for item in rd.flatten() {
                        let path = item.path();
                        let meta = match item.metadata() { Ok(m) => m, Err(_) => continue };
                        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
                        if meta.is_dir() {
                            dirs_out.push(CommonPrefix { prefix: Some(format!("{}/", rel.trim_end_matches('/'))), ..Default::default() });
                            walk(&path, root, files_out, dirs_out);
                        } else if meta.is_file() {
                            files_out.push(Object {
                                key: Some(rel),
                                size: Some(meta.len() as i64),
                                last_modified: None,
                                ..Default::default()
                            });
                        }
                    }
                }
            }
            walk(&base, &root, &mut files_out, &mut dirs_out);
        }

        files_out.sort_by(|a,b| a.key.cmp(&b.key));
        dirs_out.sort_by(|a,b| a.prefix.cmp(&b.prefix));
        dirs_out.dedup_by(|a,b| a.prefix == b.prefix);
        (files_out, dirs_out)
    }
}

#[async_trait::async_trait]
impl S3 for PipelineFsS3 {
    async fn delete_object(&self, req: S3Request<DeleteObjectInput>) -> S3Result<S3Response<DeleteObjectOutput>> {
        let target = self.resolve_bucket(&req.input.bucket).ok_or(s3s::S3ErrorCode::NoSuchBucket)?;
        if !target.writable {
            return Err(s3s::S3ErrorCode::AccessDenied.into());
        }
        let key = normalize_prefix(&req.input.key);
        if key.is_empty() {
            return Err(s3s::S3ErrorCode::InvalidRequest.into());
        }

        let finalroot = self.root_stage_path();

        if target.aggregated {
            // Resolve in aggregated view to know if this is a dir/file that exists.
            let descriptor = files::file(&self.state, &key);
            let is_dir = descriptor.as_ref().map(|d| d.directory).unwrap_or(false)
                || !files::directory(&self.state, &key).is_empty();

            // Remove any root-side artifact (file or directory contents).
            let root_path = finalroot.join(&key);
            if root_path.is_file() || root_path.is_symlink() {
                tokio::fs::remove_file(&root_path).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
            } else if root_path.is_dir() {
                tokio::fs::remove_dir_all(&root_path).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
            }

            // Determine if lower stages contain this key (file/dir) so we must hide it.
            let needs_tombstone = if let Some(ref d) = descriptor {
                d.root != finalroot || {
                    let config = self.state.config.read().unwrap();
                    config.get_paths().into_iter().skip(1).any(|p| p.join(&key).exists())
                }
            } else {
                // Not visible (maybe already tombstoned/missing) or it's a dir-only in lower stages.
                let config = self.state.config.read().unwrap();
                config.get_paths().into_iter().skip(1).any(|p| p.join(&key).exists())
            };

            let tombstone_path = files::get_tombstone_path(&finalroot, &key);
            if needs_tombstone {
                // Tombstone must be a FILE marker (files service ignores directory tombstones).
                if tombstone_path.is_dir() {
                    tokio::fs::remove_dir_all(&tombstone_path).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
                }
                if let Some(parent) = tombstone_path.parent() {
                    tokio::fs::create_dir_all(parent).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
                }
                tokio::fs::write(&tombstone_path, b"tombstone").await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
            } else {
                // Nothing in lower stages; remove stale tombstone file/dir if present.
                if tombstone_path.is_file() || tombstone_path.is_symlink() {
                    let _ = tokio::fs::remove_file(&tombstone_path).await;
                } else if tombstone_path.is_dir() {
                    let _ = tokio::fs::remove_dir_all(&tombstone_path).await;
                }
            }

            // For directories, also remove nested tombstones inside this key that are no longer
            // reachable (the parent tombstone file hides the whole subtree). Best-effort cleanup.
            if is_dir {
                // The tombstone file at `key` now masks the directory; nested markers under
                // tombstones/<key>/ are harmless because resolution checks the parent tombstone,
                // but leaving a directory where we need a file would conflict (handled above).
            }

            return Ok(S3Response::new(DeleteObjectOutput{ ..Default::default() }));
        }

        // Direct root-bucket delete: remove file/dir in root only (no overlay tombstone logic).
        let root = target.root.unwrap_or_else(|| finalroot.clone());
        let path = root.join(&key);
        if path.is_file() || path.is_symlink() {
            tokio::fs::remove_file(&path).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
        } else if path.is_dir() {
            tokio::fs::remove_dir_all(&path).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
        }
        let tombstone_path = files::get_tombstone_path(&root, &key);
        if tombstone_path.is_file() || tombstone_path.is_symlink() {
            let _ = tokio::fs::remove_file(&tombstone_path).await;
        } else if tombstone_path.is_dir() {
            let _ = tokio::fs::remove_dir_all(&tombstone_path).await;
        }

        Ok(S3Response::new(DeleteObjectOutput{ ..Default::default() }))
    }

    async fn get_object(&self, req: S3Request<GetObjectInput>) -> S3Result<S3Response<GetObjectOutput>> {
        let target = self.resolve_bucket(&req.input.bucket).ok_or(s3s::S3ErrorCode::NoSuchBucket)?;
        let key = normalize_prefix(&req.input.key);
        let path = if target.aggregated {
            files::file(&self.state, &key).ok_or(s3s::S3ErrorCode::NoSuchKey)?.get_path()
        } else {
            let root = target.root.unwrap();
            let p = root.join(&key);
            if !p.is_file() { return Err(NoSuchKey.into()); }
            p
        };
        let data = tokio::fs::read(&path).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
        let size = data.len() as i64;
        Ok(S3Response::new(GetObjectOutput {
            content_length: Some(size),
            body: Some(StreamingBlob::from(bytes::Bytes::from(data))),
            ..Default::default()
        }))
    }

    async fn head_bucket(&self, req: S3Request<HeadBucketInput>) -> S3Result<S3Response<HeadBucketOutput>> {
        if self.resolve_bucket(&req.input.bucket).is_some() {
            Ok(S3Response::new(HeadBucketOutput { ..Default::default() }))
        } else {
            Err(NoSuchBucket.into())
        }
    }

    async fn head_object(&self, req: S3Request<HeadObjectInput>) -> S3Result<S3Response<HeadObjectOutput>> {
        let target = self.resolve_bucket(&req.input.bucket).ok_or(s3s::S3ErrorCode::NoSuchBucket)?;
        let key = normalize_prefix(&req.input.key);
        let size = if target.aggregated {
            let f = files::file(&self.state, &key).ok_or(s3s::S3ErrorCode::NoSuchKey)?;
            f.size as i64
        } else {
            let root = target.root.unwrap();
            let p = root.join(&key);
            let meta = std::fs::metadata(&p).map_err(|_| s3s::S3ErrorCode::NoSuchKey)?;
            if !meta.is_file() { return Err(NoSuchKey.into()); }
            meta.len() as i64
        };
        Ok(S3Response::new(HeadObjectOutput {
            content_length: Some(size),
            ..Default::default()
        }))
    }

    async fn list_buckets(&self, _req: S3Request<ListBucketsInput>) -> S3Result<S3Response<ListBucketsOutput>> {
        let config = self.state.config.read().unwrap();
        let mut buckets: Vec<Bucket> = Vec::new();
        buckets.push(Bucket { name: Some("default".into()), ..Default::default() });
        buckets.push(Bucket { name: Some("root".into()), ..Default::default() });
        buckets.push(Bucket { name: Some("anchor".into()), ..Default::default() });
        for n in &config.nodes {
            buckets.push(Bucket { name: Some(format!("stage-{}", n.id)), ..Default::default() });
        }
        Ok(S3Response::new(ListBucketsOutput { buckets: Some(buckets), ..Default::default() }))
    }

    async fn list_objects_v2(&self, req: S3Request<ListObjectsV2Input>) -> S3Result<S3Response<ListObjectsV2Output>> {
        let target = self.resolve_bucket(&req.input.bucket).ok_or(s3s::S3ErrorCode::NoSuchBucket)?;
        let prefix_raw = req.input.prefix.as_deref().unwrap_or("");
        let prefix = normalize_prefix(prefix_raw);
        let delimiter = req.input.delimiter.as_deref();

        let (files_out, dirs_out) = self.list_dir_entries(&target, &prefix, delimiter);
        let key_count = (files_out.len() + dirs_out.len()) as i32;
        Ok(S3Response::new(ListObjectsV2Output {
            name: Some(target.name.clone()),
            prefix: Some(prefix_raw.to_string()),
            delimiter: req.input.delimiter.clone(),
            common_prefixes: if dirs_out.is_empty() { None } else { Some(dirs_out) },
            contents: if files_out.is_empty() { None } else { Some(files_out) },
            key_count: Some(key_count),
            is_truncated: Some(false),
            max_keys: req.input.max_keys,
            ..Default::default()
        }))
    }

    async fn put_object(&self, req: S3Request<PutObjectInput>) -> S3Result<S3Response<PutObjectOutput>> {
        let target = self.resolve_bucket(&req.input.bucket).ok_or(s3s::S3ErrorCode::NoSuchBucket)?;
        if !target.writable {
            return Err(s3s::S3ErrorCode::AccessDenied.into());
        }

        let raw_key = req.input.key.clone();
        let key = normalize_prefix(&raw_key);
        if key.is_empty() {
            return Err(s3s::S3ErrorCode::InvalidRequest.into());
        }

        // Writes to default (aggregated) or root go to the root (upper) stage.
        let root = self.root_stage_path();
        let path = root.join(&key);

        if raw_key.ends_with('/') {
            tokio::fs::create_dir_all(&path).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
            let tombstone_path = files::get_tombstone_path(&root, &key);
            if tombstone_path.is_file() || tombstone_path.is_symlink() {
                let _ = tokio::fs::remove_file(&tombstone_path).await;
            } else if tombstone_path.is_dir() {
                let _ = tokio::fs::remove_dir_all(&tombstone_path).await;
            }
            // Clear parent directory tombstones that would hide this path.
            let mut parent = std::path::PathBuf::from(&key);
            while let Some(p) = parent.parent() {
                let ps = p.to_string_lossy().to_string();
                if ps.is_empty() { break; }
                let pt = files::get_tombstone_path(&root, &ps);
                if pt.is_file() || pt.is_symlink() { let _ = tokio::fs::remove_file(&pt).await; }
                parent = p.to_path_buf();
            }
            return Ok(S3Response::new(PutObjectOutput::default()));
        }

        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;
        }

        let mut data = Vec::new();
        if let Some(mut stream) = req.input.body {
            while let Some(chunk) = stream.next().await {
                let chunk = chunk.map_err(|_| s3s::S3ErrorCode::InternalError)?;
                data.extend_from_slice(&chunk);
            }
        }

        tokio::fs::write(&path, &data).await.map_err(|_| s3s::S3ErrorCode::InternalError)?;

        // Clear tombstone for this exact key so the new object is visible.
        let tombstone_path = files::get_tombstone_path(&root, &key);
        if tombstone_path.is_file() || tombstone_path.is_symlink() {
            let _ = tokio::fs::remove_file(&tombstone_path).await;
        } else if tombstone_path.is_dir() {
            // Shouldn't happen for a file marker, but clean up.
            let _ = tokio::fs::remove_dir_all(&tombstone_path).await;
        }

        // Also clear parent directory tombstone files that would hide this path.
        // A folder delete creates a tombstone FILE at the folder key; removing it would
        // resurrect all lower-stage siblings. So when clearing a parent folder tombstone,
        // preserve sibling deletions by tombstoning other lower-stage entries under it.
        {
            let key_norm = key.clone();
            let mut parent = PathBuf::from(&key_norm);
            while let Some(p) = parent.parent() {
                let ps = p.to_string_lossy().to_string();
                if ps.is_empty() { break; }
                let pt = files::get_tombstone_path(&root, &ps);
                if pt.is_file() || pt.is_symlink() {
                    // Materialize tombstones for lower-stage siblings that would be unhidden.
                    let lower_roots: Vec<PathBuf> = {
                        let config = self.state.config.read().unwrap();
                        config.get_paths().into_iter().skip(1).collect()
                    };
                    for lr in lower_roots {
                        let base = lr.join(&ps);
                        if !base.exists() { continue; }
                        let mut stack: Vec<PathBuf> = vec![base];
                        while let Some(cur) = stack.pop() {
                            let meta = match std::fs::symlink_metadata(&cur) { Ok(m) => m, Err(_) => continue };
                            if meta.is_dir() {
                                if let Ok(rd) = std::fs::read_dir(&cur) {
                                    for child in rd.flatten() { stack.push(child.path()); }
                                }
                                continue;
                            }
                            if !meta.is_file() { continue; }
                            let rel = match cur.strip_prefix(&lr) {
                                Ok(r) => r.to_string_lossy().replace('\\', "/"),
                                Err(_) => continue,
                            };
                            let rel_norm = rel.trim_matches('/').to_string();
                            if rel_norm.is_empty() { continue; }
                            // Skip the key being created and its ancestors/descendants on that path.
                            if key_norm == rel_norm || key_norm.starts_with(&(rel_norm.clone() + "/")) || rel_norm.starts_with(&(key_norm.clone() + "/")) {
                                continue;
                            }
                            let child_tomb = files::get_tombstone_path(&root, &rel_norm);
                            if !child_tomb.exists() {
                                if let Some(tp) = child_tomb.parent() { let _ = std::fs::create_dir_all(tp); }
                                let _ = std::fs::write(&child_tomb, b"tombstone");
                            }
                        }
                    }
                    let _ = tokio::fs::remove_file(&pt);
                }
                parent = p.to_path_buf();
            }
        }

        Ok(S3Response::new(PutObjectOutput::default()))
    }
}
