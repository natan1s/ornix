use aws_sdk_s3::Client;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during S3 operations.
#[derive(Debug, Error)]
pub enum S3Error {
    /// The S3 upload failed.
    #[error("upload failed: {0}")]
    UploadFailed(String),

    /// The S3 download failed.
    #[error("download failed: {0}")]
    DownloadFailed(String),

    /// The S3 delete failed.
    #[error("delete failed: {0}")]
    DeleteFailed(String),

    /// The requested object was not found.
    #[error("object not found: {0}")]
    NotFound(String),

    /// A permission or access error.
    #[error("access denied: {0}")]
    AccessDenied(String),
}

/// Configuration for the S3 client.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct S3Config {
    /// The S3 bucket name for system-level files.
    pub bucket: String,
    /// Optional endpoint URL (for MinIO, LocalStack, etc.).
    pub endpoint_url: Option<String>,
    /// AWS region.
    pub region: String,
}

/// A client for interacting with S3 at the system level only.
///
/// Tenant-scoped operations should go through the shared cache / relay
/// modules rather than directly through this client.
#[derive(Debug, Clone)]
pub struct S3Client {
    /// The underlying AWS SDK S3 client.
    client: Client,
    /// Configuration for the S3 client.
    config: S3Config,
}

impl S3Client {
    /// Create a new S3 client from an existing SDK client and config.
    pub fn new(client: Client, config: S3Config) -> Self {
        Self { client, config }
    }

    /// Create a new S3 client from config, building the SDK client internally.
    pub async fn from_config(config: S3Config) -> Result<Self, S3Error> {
        let mut builder = aws_sdk_s3::Config::builder().region(aws_sdk_s3::config::Region::new(
            config.region.clone(),
        ));

        if let Some(endpoint) = &config.endpoint_url {
            builder = builder
                .endpoint_url(endpoint)
                .force_path_style(true);
        }

        let sdk_config = aws_sdk_s3::Config::from(builder.build());
        let client = Client::from_conf(sdk_config);
        Ok(Self { client, config })
    }

    /// Upload a system-level file to S3.
    ///
    /// The key is constructed from the file ID to ensure uniqueness.
    pub async fn upload_system_file(
        &self,
        file_id: Uuid,
        data: Vec<u8>,
        content_type: &str,
    ) -> Result<(), S3Error> {
        let key = format!("system/{}", file_id);

        self.client
            .put_object()
            .bucket(&self.config.bucket)
            .key(&key)
            .content_type(content_type)
            .body(data.into())
            .send()
            .await
            .map_err(|e| S3Error::UploadFailed(e.to_string()))?;

        tracing::debug!(key = %key, "uploaded system file");
        Ok(())
    }

    /// Download a system-level file from S3.
    ///
    /// Returns the raw bytes of the file.
    pub async fn download_system_file(&self, file_id: Uuid) -> Result<Vec<u8>, S3Error> {
        let key = format!("system/{}", file_id);

        let output = self
            .client
            .get_object()
            .bucket(&self.config.bucket)
            .key(&key)
            .send()
            .await
            .map_err(|e| {
                if e.to_string().contains("NoSuchKey") || e.to_string().contains("404") {
                    S3Error::NotFound(key.clone())
                } else {
                    S3Error::DownloadFailed(e.to_string())
                }
            })?;

        let bytes = output
            .body
            .collect()
            .await
            .map_err(|e| S3Error::DownloadFailed(e.to_string()))?
            .into_bytes()
            .to_vec();

        tracing::debug!(key = %key, size = bytes.len(), "downloaded system file");
        Ok(bytes)
    }

    /// Delete a system-level file from S3.
    pub async fn delete_system_file(&self, file_id: Uuid) -> Result<(), S3Error> {
        let key = format!("system/{}", file_id);

        self.client
            .delete_object()
            .bucket(&self.config.bucket)
            .key(&key)
            .send()
            .await
            .map_err(|e| S3Error::DeleteFailed(e.to_string()))?;

        tracing::debug!(key = %key, "deleted system file");
        Ok(())
    }

    /// Get the bucket name.
    pub fn bucket(&self) -> &str {
        &self.config.bucket
    }

    /// Get the S3 config.
    pub fn config(&self) -> &S3Config {
        &self.config
    }
}
