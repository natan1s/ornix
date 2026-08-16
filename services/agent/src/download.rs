use thiserror::Error;
use uuid::Uuid;

use crate::config::AgentConfig;

/// Errors that can occur during artifact download.
#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum DownloadError {
    /// The artifact was not found in the registry.
    #[error("artifact not found: {0}")]
    NotFound(String),

    /// The download failed due to a network error.
    #[error("network error: {0}")]
    NetworkError(String),

    /// The download failed because the disk is full.
    #[error("disk full: {0}")]
    DiskFull(String),

    /// The checksum verification failed after download.
    #[error("checksum mismatch after download")]
    ChecksumMismatch,

    /// An I/O error occurred.
    #[error("I/O error: {0}")]
    IoError(String),
}

/// Download an artifact from the registry.
///
/// This downloads the artifact for the given release version and
/// saves it to the local artifact directory. The download is
/// verified against the expected checksum.
#[allow(dead_code)]
pub async fn download_artifact(
    config: &AgentConfig,
    release_id: Uuid,
    artifact_name: &str,
) -> Result<Vec<u8>, DownloadError> {
    tracing::info!(
        release_id = %release_id,
        artifact = %artifact_name,
        "downloading artifact from registry"
    );

    // Use the registry client to download the artifact.
    let registry_config = ornix_registry_client::client::RegistryConfig {
        base_url: config.registry_url.clone(),
        api_key: None,
        timeout_secs: 300, // 5 minutes for large artifacts
        verify_signatures: true,
    };

    let client = ornix_registry_client::client::RegistryClient::new(registry_config)
        .map_err(|e| DownloadError::NetworkError(e.to_string()))?;

    // Get the artifact info first.
    let artifact_info =
        client.get_artifact(release_id, artifact_name).await.map_err(|e| match e {
            ornix_registry_client::client::RegistryError::NotFound(_) => {
                DownloadError::NotFound(artifact_name.to_string())
            },
            ornix_registry_client::client::RegistryError::NetworkError(msg) => {
                DownloadError::NetworkError(msg)
            },
            other => DownloadError::NetworkError(other.to_string()),
        })?;

    // Download the actual bytes.
    let data = client
        .download_artifact(&artifact_info.download_url)
        .await
        .map_err(|e| DownloadError::NetworkError(e.to_string()))?;

    // Verify the checksum.
    let actual_checksum = ornix_crypto::hash::sha256(&data);
    let actual_hex = hex::encode(actual_checksum);

    if actual_hex != artifact_info.checksum_sha256 {
        tracing::error!(
            expected = %artifact_info.checksum_sha256,
            actual = %actual_hex,
            "checksum mismatch after download"
        );
        return Err(DownloadError::ChecksumMismatch);
    }

    tracing::info!(
        artifact = %artifact_name,
        size = data.len(),
        "artifact downloaded and verified"
    );

    Ok(data)
}
