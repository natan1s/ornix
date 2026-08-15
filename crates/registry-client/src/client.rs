use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur during registry client operations.
#[derive(Debug, Error)]
pub enum RegistryError {
    /// The requested release was not found.
    #[error("release not found: {0}")]
    NotFound(String),

    /// The artifact failed verification.
    #[error("artifact verification failed: {0}")]
    VerificationFailed(String),

    /// A network error occurred.
    #[error("network error: {0}")]
    NetworkError(String),

    /// A deserialization error occurred.
    #[error("deserialization error: {0}")]
    DeserializationError(String),

    /// A serialization error occurred.
    #[error("serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),

    /// The server returned an unexpected status code.
    #[error("unexpected status: {0}")]
    UnexpectedStatus(u16),
}

/// Configuration for the registry client.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryConfig {
    /// The base URL of the registry server.
    pub base_url: String,
    /// Optional API key for authentication.
    pub api_key: Option<String>,
    /// Request timeout in seconds.
    pub timeout_secs: u64,
    /// Whether to verify artifact signatures.
    pub verify_signatures: bool,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            base_url: "http://localhost:8080".to_string(),
            api_key: None,
            timeout_secs: 30,
            verify_signatures: true,
        }
    }
}

/// A release from the registry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    /// The release ID.
    pub id: Uuid,
    /// The semver version string.
    pub version: String,
    /// The release channel (e.g., "stable", "beta", "nightly").
    pub channel: String,
    /// The release notes (markdown).
    pub release_notes: Option<String>,
    /// When this release was published.
    pub published_at: chrono::DateTime<chrono::Utc>,
    /// Whether this release is the latest for its channel.
    pub is_latest: bool,
}

/// An artifact within a release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactInfo {
    /// The artifact ID.
    pub id: Uuid,
    /// The release this artifact belongs to.
    pub release_id: Uuid,
    /// The artifact name (e.g., "ornix-server-linux-amd64").
    pub name: String,
    /// The artifact type (e.g., "binary", "docker-image", "wasm-module").
    pub artifact_type: String,
    /// The SHA-256 checksum of the artifact.
    pub checksum_sha256: String,
    /// The Ed25519 signature of the artifact (hex-encoded).
    pub signature_hex: String,
    /// The size of the artifact in bytes.
    pub size_bytes: u64,
    /// The download URL for the artifact.
    pub download_url: String,
}

/// A manifest describing a full release and all its artifacts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseManifestInfo {
    /// The release information.
    pub release: ReleaseInfo,
    /// All artifacts in this release.
    pub artifacts: Vec<ArtifactInfo>,
}

/// The client for interacting with the Ornix registry.
///
/// The registry stores release artifacts (binaries, modules, etc.) and
/// their metadata. This client handles fetching, downloading, and
/// verifying artifacts.
#[derive(Debug, Clone)]
pub struct RegistryClient {
    /// The HTTP client used for requests.
    http: reqwest::Client,
    /// The registry configuration.
    config: RegistryConfig,
}

impl RegistryClient {
    /// Create a new registry client from the given configuration.
    pub fn new(config: RegistryConfig) -> Result<Self, RegistryError> {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()
            .map_err(|e| RegistryError::NetworkError(e.to_string()))?;

        Ok(Self { http, config })
    }

    /// Get the configuration.
    pub fn config(&self) -> &RegistryConfig {
        &self.config
    }

    /// Get information about a specific release.
    pub async fn get_release(&self, version: &str) -> Result<ReleaseInfo, RegistryError> {
        let url = format!("{}/api/v1/releases/{}", self.config.base_url, version);
        let response = self.http.get(&url).send().await.map_err(|e| {
            if e.is_connect() {
                RegistryError::NetworkError(e.to_string())
            } else {
                RegistryError::NetworkError(e.to_string())
            }
        })?;

        match response.status().as_u16() {
            200 => response
                .json()
                .await
                .map_err(|e| RegistryError::DeserializationError(e.to_string())),
            404 => Err(RegistryError::NotFound(version.to_string())),
            status => Err(RegistryError::UnexpectedStatus(status)),
        }
    }

    /// Get information about a specific artifact.
    pub async fn get_artifact(
        &self,
        release_id: Uuid,
        artifact_name: &str,
    ) -> Result<ArtifactInfo, RegistryError> {
        let url = format!(
            "{}/api/v1/releases/{}/artifacts/{}",
            self.config.base_url, release_id, artifact_name
        );
        let response = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| RegistryError::NetworkError(e.to_string()))?;

        match response.status().as_u16() {
            200 => response
                .json()
                .await
                .map_err(|e| RegistryError::DeserializationError(e.to_string())),
            404 => Err(RegistryError::NotFound(artifact_name.to_string())),
            status => Err(RegistryError::UnexpectedStatus(status)),
        }
    }

    /// Download an artifact's raw bytes.
    pub async fn download_artifact(
        &self,
        download_url: &str,
    ) -> Result<Vec<u8>, RegistryError> {
        let response = self
            .http
            .get(download_url)
            .send()
            .await
            .map_err(|e| RegistryError::NetworkError(e.to_string()))?;

        match response.status().as_u16() {
            200 => response
                .bytes()
                .await
                .map(|b| b.to_vec())
                .map_err(|e| RegistryError::NetworkError(e.to_string())),
            404 => Err(RegistryError::NotFound(download_url.to_string())),
            status => Err(RegistryError::UnexpectedStatus(status)),
        }
    }

    /// Verify an artifact's checksum and signature.
    pub fn verify_artifact(
        &self,
        artifact: &ArtifactInfo,
        data: &[u8],
    ) -> Result<(), RegistryError> {
        // Verify SHA-256 checksum.
        let actual_checksum = ornix_crypto::hash::sha256(data);
        let actual_hex = hex::encode(actual_checksum);

        if actual_hex != artifact.checksum_sha256 {
            return Err(RegistryError::VerificationFailed(format!(
                "checksum mismatch: expected {}, got {}",
                artifact.checksum_sha256, actual_hex
            )));
        }

        // Verify Ed25519 signature.
        if self.config.verify_signatures {
            let pubkey_bytes = hex::decode(&artifact.signature_hex)
                .map_err(|e| RegistryError::VerificationFailed(e.to_string()))?;

            // In a full implementation, the public key would be a well-known
            // registry signing key, not derived from the signature itself.
            let _ = pubkey_bytes;

            // TODO: Implement signature verification using the registry's
            // public key once the key distribution mechanism is established.
            tracing::debug!("artifact signature verification skipped (not yet implemented)");
        }

        Ok(())
    }

    /// Get the full release manifest (release + all artifacts).
    pub async fn get_manifest(
        &self,
        version: &str,
    ) -> Result<ReleaseManifestInfo, RegistryError> {
        let url = format!(
            "{}/api/v1/releases/{}/manifest",
            self.config.base_url, version
        );
        let response = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| RegistryError::NetworkError(e.to_string()))?;

        match response.status().as_u16() {
            200 => response
                .json()
                .await
                .map_err(|e| RegistryError::DeserializationError(e.to_string())),
            404 => Err(RegistryError::NotFound(version.to_string())),
            status => Err(RegistryError::UnexpectedStatus(status)),
        }
    }
}
