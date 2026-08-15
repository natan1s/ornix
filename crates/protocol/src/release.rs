use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The full release manifest describing everything needed to deploy
/// a specific version of the Ornix platform.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseManifest {
    /// The release information.
    pub release: ReleaseInfo,
    /// The channel this release belongs to.
    pub channel: ChannelInfo,
    /// The core server component.
    pub core: CoreComponent,
    /// ERP modules included in this release.
    pub modules: Vec<ModuleComponent>,
    /// Database migrations.
    pub database: DatabaseComponent,
    /// Runtime requirements.
    pub runtime: RuntimeInfo,
    /// Security information (signatures, checksums).
    pub security: SecurityInfo,
}

/// Information about a release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    /// The semver version string.
    pub version: String,
    /// The release channel.
    pub channel: String,
    /// When this release was published.
    pub published_at: chrono::DateTime<chrono::Utc>,
    /// The release notes (markdown).
    pub release_notes: Option<String>,
    /// Whether this is a mandatory update.
    pub mandatory: bool,
    /// Minimum supported version for upgrade.
    pub min_upgrade_from: Option<String>,
}

/// Information about a release channel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelInfo {
    /// The channel name (e.g., "stable", "beta", "nightly").
    pub name: String,
    /// Human-readable description of the channel.
    pub description: String,
    /// Whether this channel receives automatic updates.
    pub auto_update: bool,
}

/// The core server component of a release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreComponent {
    /// The artifact for the core server.
    pub artifact: ArtifactManifest,
    /// The minimum supported agent version.
    pub min_agent_version: Option<String>,
}

/// An ERP module component in a release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleComponent {
    /// The module identifier (e.g., "accounting", "inventory").
    pub id: String,
    /// The human-readable module name.
    pub name: String,
    /// The module version.
    pub version: String,
    /// The artifact for this module.
    pub artifact: ArtifactManifest,
    /// Whether this module is enabled by default.
    pub default_enabled: bool,
    /// Dependencies on other modules.
    pub dependencies: Vec<String>,
}

/// Database migration component.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseComponent {
    /// The migration artifact.
    pub artifact: ArtifactManifest,
    /// The schema version this migration brings.
    pub target_schema_version: u64,
    /// The minimum schema version required before applying.
    pub min_schema_version: u64,
    /// Whether this migration is destructive (requires backup).
    pub destructive: bool,
    /// Estimated migration time in seconds.
    pub estimated_duration_secs: u64,
}

/// Runtime requirements for a release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeInfo {
    /// Minimum Rust version required.
    pub min_rust_version: Option<String>,
    /// Minimum Node.js version required (for desktop/mobile apps).
    pub min_node_version: Option<String>,
    /// Required environment variables.
    pub required_env_vars: Vec<String>,
    /// Required services (e.g., "postgres", "nats", "redis").
    pub required_services: Vec<String>,
}

/// Security information for a release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityInfo {
    /// The Ed25519 public key used to sign the release artifacts (hex-encoded).
    pub signing_public_key: String,
    /// The fingerprint of the signing key.
    pub signing_key_fingerprint: String,
    /// Whether this release has been signed.
    pub is_signed: bool,
    /// CVEs addressed in this release.
    pub cve_fixes: Vec<String>,
}

/// An artifact manifest describing a downloadable file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactManifest {
    /// Unique identifier for this artifact.
    pub id: Uuid,
    /// The artifact filename.
    pub name: String,
    /// The artifact type (e.g., "binary", "wasm", "docker-image").
    pub artifact_type: String,
    /// The target platform (e.g., "linux/amd64", "darwin/arm64").
    pub platform: String,
    /// The SHA-256 checksum of the artifact.
    pub checksum_sha256: String,
    /// The Ed25519 signature of the artifact (hex-encoded).
    pub signature: String,
    /// The size of the artifact in bytes.
    pub size_bytes: u64,
    /// The download URL for the artifact.
    pub download_url: String,
}
