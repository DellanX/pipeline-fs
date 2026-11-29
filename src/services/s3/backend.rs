use s3s::{
    S3, S3ErrorCode::{NoSuchBucket, NoSuchKey}, S3Request, S3Response, S3Result, dto::{
        Bucket, CommonPrefix, HeadBucketInput, HeadBucketOutput, HeadObjectInput, HeadObjectOutput, ListBucketsInput, ListBucketsOutput, ListObjectsV2Input, ListObjectsV2Output, Object, Timestamp
    }
};

use crate::{services::files, store::AppState};

#[derive(Clone)]
pub struct PipelineFsS3 {
    pub state: AppState,
}

#[async_trait::async_trait]
impl S3 for PipelineFsS3 {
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
}