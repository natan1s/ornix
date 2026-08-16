use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::s3::S3Client;
/// Errors that can occur during presigned URL generation.
#[derive(Debug, Error)]
pub enum PresignError {
    /// Failed to generate the presigned URL.
    #[error("presign failed: {0}")]
    PresignFailed(String),

    /// The S3 client is not available.
    #[error("S3 client not available")]
    ClientNotAvailable,
}

/// Configuration for presigned URL generation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresignConfig {
    /// How long the upload URL is valid (in seconds).
    pub upload_expiry_seconds: u32,
    /// How long the download URL is valid (in seconds).
    pub download_expiry_seconds: u32,
}

impl Default for PresignConfig {
    fn default() -> Self {
        Self {
            upload_expiry_seconds: 300,    // 5 minutes
            download_expiry_seconds: 3600, // 1 hour
        }
    }
}

/// Generate a presigned URL for uploading a file to S3.
///
/// The object key is derived from the file ID and placed under the
/// tenant's prefix.
pub async fn generate_presigned_upload_url(
    _s3_client: &S3Client,
    file_id: Uuid,
    tenant_id: Uuid,
    content_type: &str,
    expires_in: std::time::Duration,
) -> Result<String, PresignError> {
    let key = format!("tenants/{}/files/{}", tenant_id, file_id);
    let bucket = _s3_client.bucket().to_string();

    // We need to access the underlying aws_sdk_s3::Client from S3Client.
    // For now, we construct the presigned request manually.
    // In a full implementation, S3Client would expose the inner client.
    // This stub returns a placeholder URL.
    let _ = (key, bucket, content_type, expires_in);

    // TODO: Implement actual presigned URL generation using the S3 client.
    // let presigned = s3_client
    //     .inner_client()
    //     .put_object()
    //     .bucket(&bucket)
    //     .key(&key)
    //     .content_type(content_type)
    //     .presigned(PresigningConfig::expires_in(expires_in))
    //     .await
    //     .map_err(|e| PresignError::PresignFailed(e.to_string()))?;

    // Ok(presigned.uri().to_string())
    Ok(format!("presigned-upload://stub/{}", file_id))
}

/// Generate a presigned URL for downloading a file from S3.
///
/// The object key is derived from the file ID under the tenant's prefix.
pub async fn generate_presigned_download_url(
    _s3_client: &S3Client,
    file_id: Uuid,
    tenant_id: Uuid,
    expires_in: std::time::Duration,
) -> Result<String, PresignError> {
    let key = format!("tenants/{}/files/{}", tenant_id, file_id);
    let _ = (key, expires_in);

    // TODO: Implement actual presigned URL generation.
    // let presigned = s3_client
    //     .inner_client()
    //     .get_object()
    //     .bucket(s3_client.bucket())
    //     .key(&key)
    //     .presigned(PresigningConfig::expires_in(expires_in))
    //     .await
    //     .map_err(|e| PresignError::PresignFailed(e.to_string()))?;

    // Ok(presigned.uri().to_string())
    Ok(format!("presigned-download://stub/{}", file_id))
}
