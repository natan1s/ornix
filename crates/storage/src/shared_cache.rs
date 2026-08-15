use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;
use uuid::Uuid;

/// Errors that can occur in the shared file cache.
#[derive(Debug, Error)]
pub enum CacheError {
    /// An I/O error occurred.
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),

    /// The cached file was not found.
    #[error("cache entry not found: {0}")]
    NotFound(Uuid),

    /// The cache entry has expired.
    #[error("cache entry expired: {0}")]
    Expired(Uuid),

    /// The cache is full and cannot accept new entries.
    #[error("cache full")]
    CacheFull,

    /// A serialization error occurred.
    #[error("serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
}

/// A single entry in the shared file cache.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry {
    /// Unique identifier for this cache entry.
    pub id: Uuid,
    /// The file ID being cached.
    pub file_id: Uuid,
    /// The tenant that owns this file.
    pub tenant_id: Uuid,
    /// Path to the cached file on disk.
    pub path: PathBuf,
    /// Size of the cached file in bytes.
    pub size_bytes: u64,
    /// MIME type of the file.
    pub content_type: String,
    /// SHA-256 checksum of the cached file.
    pub checksum: String,
    /// When this entry was cached.
    pub cached_at: chrono::DateTime<chrono::Utc>,
    /// When this entry expires (grace period).
    pub expires_at: chrono::DateTime<chrono::Utc>,
    /// How many times this file has been accessed.
    pub access_count: u64,
    /// When this file was last accessed.
    pub last_accessed_at: chrono::DateTime<chrono::Utc>,
}

impl CacheEntry {
    /// Whether this entry has expired.
    pub fn is_expired(&self) -> bool {
        self.expires_at < chrono::Utc::now()
    }

    /// Record an access to this entry.
    pub fn record_access(&mut self) {
        self.access_count += 1;
        self.last_accessed_at = chrono::Utc::now();
    }
}

/// A local disk cache for shared files.
///
/// Files that are shared between devices (e.g., via the file relay) are
/// cached locally so that subsequent downloads don't need to hit S3 again.
#[derive(Debug)]
pub struct SharedFileCache {
    /// Root directory for the cache.
    cache_dir: PathBuf,
    /// Maximum total size of the cache in bytes.
    max_size_bytes: u64,
    /// Grace period in hours before entries expire.
    grace_period_hours: u32,
}

impl SharedFileCache {
    /// Create a new shared file cache.
    pub fn new(cache_dir: PathBuf, max_size_bytes: u64, grace_period_hours: u32) -> Self {
        Self {
            cache_dir,
            max_size_bytes,
            grace_period_hours,
        }
    }

    /// Cache a file, writing it to disk.
    pub async fn cache_file(
        &self,
        file_id: Uuid,
        tenant_id: Uuid,
        data: &[u8],
        content_type: &str,
        checksum: &str,
    ) -> Result<CacheEntry, CacheError> {
        let relative_path = format!("tenants/{}/{}", tenant_id, file_id);
        let full_path = self.cache_dir.join(&relative_path);

        // Create parent directories.
        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        // Write the file.
        tokio::fs::write(&full_path, data).await?;

        let now = chrono::Utc::now();
        let expires_at = now + chrono::Duration::hours(self.grace_period_hours as i64);

        let entry = CacheEntry {
            id: Uuid::now_v7(),
            file_id,
            tenant_id,
            path: full_path,
            size_bytes: data.len() as u64,
            content_type: content_type.to_string(),
            checksum: checksum.to_string(),
            cached_at: now,
            expires_at,
            access_count: 1,
            last_accessed_at: now,
        };

        tracing::debug!(file_id = %file_id, size = data.len(), "cached file");
        Ok(entry)
    }

    /// Get a cached file by its ID.
    pub async fn get_cached_file(&self, file_id: Uuid) -> Result<Option<CacheEntry>, CacheError> {
        // In a full implementation, this would look up the cache entry
        // from a metadata store (SQLite, file-based index, etc.).
        let _ = file_id;
        Ok(None)
    }

    /// Remove a cached file.
    pub async fn remove_cached_file(&self, entry: &CacheEntry) -> Result<(), CacheError> {
        if entry.path.exists() {
            tokio::fs::remove_file(&entry.path).await?;
        }
        tracing::debug!(file_id = %entry.file_id, "removed cached file");
        Ok(())
    }

    /// Get the cache directory.
    pub fn cache_dir(&self) -> &PathBuf {
        &self.cache_dir
    }

    /// Get the maximum cache size.
    pub fn max_size(&self) -> u64 {
        self.max_size_bytes
    }
}
