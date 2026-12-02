use std::{os::unix::fs::MetadataExt, path::PathBuf};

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

#[async_trait::async_trait]
impl S3 for PipelineFsS3 {
    async fn delete_object(&self, req: S3Request<DeleteObjectInput>) -> S3Result<S3Response<DeleteObjectOutput>> {
        let descriptor = files::file(&self.state, &req.input.key).unwrap();
        let finalroot = PathBuf::from(&self.state.config.read().unwrap().root.path);

        match descriptor.root == finalroot {
            true => {
                let path = descriptor.get_path();
                
                tokio::fs::remove_file(&path).await.unwrap();

                Ok(S3Response::new(DeleteObjectOutput{
                    ..Default::default()
                }))
            },
            _ => {
                let tombstone = files::file_description(&finalroot, &descriptor.get_path_str(), true).unwrap();
                let _ = tokio::fs::write(
                    tombstone.get_path(),
                    "test".to_string()
                )
                .await;

                Ok(S3Response::new(DeleteObjectOutput{
                    ..Default::default()
                }))
            }
        }

    }

    async fn get_object(&self, req: S3Request<GetObjectInput>) -> S3Result<S3Response<GetObjectOutput>> {
        let file = files::file(&self.state, &req.input.key);
        if file.is_none() {
            return Err(NoSuchKey.into());
        }
        let path = file.unwrap().get_path();
        let data = tokio::fs::read(&path).await.unwrap();
        let size = path.metadata().unwrap().size();

        // let size = path.metadata().unwrap().len();
        let stream = Some(StreamingBlob::from(bytes::Bytes::from(data)));

        Ok(S3Response::new(GetObjectOutput {
            content_length: Some(size as i64),
            body: stream,
            ..Default::default()
        }))
    }

    async fn head_bucket(&self, req: S3Request<HeadBucketInput>) -> S3Result<S3Response<HeadBucketOutput>> {
        let bucket = req.input.bucket;
        match bucket.as_str() {
            "root" => Ok(S3Response::new(HeadBucketOutput {
                ..Default::default()
            })),
            _ => Err(NoSuchBucket.into()),
        }
    }
    
    async fn head_object(&self, req: S3Request<HeadObjectInput>) -> S3Result<S3Response<HeadObjectOutput>> {
        let file = files::file(&self.state, &req.input.key.to_string());
        if file.is_none() {
            return Err(NoSuchKey.into());
        }
        let _file = file.unwrap();

        Ok(S3Response::new(HeadObjectOutput {
            content_length: Some(_file.size as i64),
            ..Default::default()
        }))
    }

    async fn list_buckets(&self, _req: S3Request<ListBucketsInput>) -> S3Result<S3Response<ListBucketsOutput>> {
        let mut output = ListBucketsOutput::default();

        let mut buckets = self
            .state
            .config
            .read()
            .unwrap()
            .nodes
            .iter()
            .map(|n| Bucket {
                name: Some(n.id.clone()),
                ..Default::default()
            })
            .collect::<Vec<_>>();
        buckets.push(Bucket {
                name: Some("root".into()),
                ..Default::default()
            });
        buckets.push(Bucket {
                name: Some("anchor".into()),
                ..Default::default()
            });

        output.buckets = buckets.into();

        Ok(S3Response::new(output))
    }

    async fn list_objects_v2(&self, req: S3Request<ListObjectsV2Input>) -> S3Result<S3Response<ListObjectsV2Output>> {
        let prefix = req.input.prefix.as_deref().unwrap_or("");
        let delimiter = req.input.delimiter.as_deref();
        let files = match delimiter {
            Some("/") => files::directory(&self.state, prefix),
            _ => files::directory_walk(&self.state, prefix),
        }
        .iter()
        .filter(|file|!file.directory)
        .map(|file|Object {
            key: Some(file.get_subpath_str()),
            size: Some(file.size as i64),
            last_modified: None,
            ..Default::default()
        })
        .collect::<Vec<_>>();
    
        let paths = match delimiter {
            Some("/") => files::directory(&self.state, prefix),
            _ => files::directory_walk(&self.state, prefix),
        }
        .iter()
        .filter(|file|file.directory)
        .map(|file|CommonPrefix {
            prefix: Some(file.get_subpath_str()),
            ..Default::default()
        })
        .collect::<Vec<_>>();


        let output = ListObjectsV2Output {
            common_prefixes: Some(paths.clone()),
            contents: Some(files.clone()),
            key_count: Some(files.len() as i32),
            is_truncated: Some(false),
            // com,
            ..Default::default()
        };

        Ok(S3Response::new(output))
    }

    async fn put_object(&self, req: S3Request<PutObjectInput>) -> S3Result<S3Response<PutObjectOutput>> {
        let root = PathBuf::from(&self.state.config.read().unwrap().root.path);
        let path = files::file_description(&root, &req.input.key, false).unwrap();
        
        let mut stream = req.input.body.unwrap();

        let mut data = Vec::new();
        
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.unwrap();
            data.extend_from_slice(&chunk);
        }

        let _ = tokio::fs::write(path.get_path(), data).await;

        Ok(S3Response::new(PutObjectOutput::default()))
    }
}