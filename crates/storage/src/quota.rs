use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Errors that can occur during quota operations.
#[derive(Debug, thiserror::Error)]
pub enum QuotaError {
    /// The tenant's storage quota has been exceeded.
    #[error("storage quota exceeded for tenant {0}: used {1} bytes, limit {2} bytes")]
    QuotaExceeded(Uuid, u64, u64),

    /// A database error occurred.
    #[error("database error: {0}")]
    DatabaseError(String),

    /// The tenant was not found.
    #[error("tenant not found: {0}")]
    TenantNotFound(Uuid),
}

/// The storage quota for a tenant.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantStorageQuota {
    /// The tenant this quota applies to.
    pub tenant_id: Uuid,
    /// Maximum storage allowed in bytes.
    pub limit_bytes: u64,
    /// Current storage used in bytes.
    pub used_bytes: u64,
    /// Maximum number of files allowed.
    pub max_files: u32,
    /// Current number of files stored.
    pub file_count: u32,
    /// When this quota was last recalculated.
    pub last_calculated_at: chrono::DateTime<chrono::Utc>,
}

impl TenantStorageQuota {
    /// Create a new storage quota with the default limits.
    pub fn new(tenant_id: Uuid, limit_bytes: u64, max_files: u32) -> Self {
        Self {
            tenant_id,
            limit_bytes,
            used_bytes: 0,
            max_files,
            file_count: 0,
            last_calculated_at: chrono::Utc::now(),
        }
    }

    /// Whether the tenant has exceeded their storage quota.
    pub fn is_exceeded(&self) -> bool {
        self.used_bytes >= self.limit_bytes
    }

    /// The remaining storage in bytes.
    pub fn remaining_bytes(&self) -> u64 {
        self.limit_bytes.saturating_sub(self.used_bytes)
    }

    /// The usage as a fraction (0.0 to 1.0).
    pub fn usage_fraction(&self) -> f64 {
        if self.limit_bytes == 0 {
            1.0
        } else {
            self.used_bytes as f64 / self.limit_bytes as f64
        }
    }
}

/// Check whether a tenant can upload a file of the given size.
///
/// Returns `Ok(())` if the upload is within quota, or an error if it would
/// exceed the tenant's storage limit.
pub fn check_quota(quota: &TenantStorageQuota, additional_bytes: u64) -> Result<(), QuotaError> {
    if quota.used_bytes + additional_bytes > quota.limit_bytes {
        return Err(QuotaError::QuotaExceeded(
            quota.tenant_id,
            quota.used_bytes,
            quota.limit_bytes,
        ));
    }
    Ok(())
}

/// Record a file upload, updating the quota usage.
pub fn record_upload(quota: &mut TenantStorageQuota, file_size: u64) {
    quota.used_bytes += file_size;
    quota.file_count += 1;
    quota.last_calculated_at = chrono::Utc::now();
}

/// Get the current storage usage for a tenant.
///
/// In a full implementation, this would query the database for the actual
/// current usage. For now, it returns the stored quota values.
pub fn get_usage(quota: &TenantStorageQuota) -> (u64, u32) {
    (quota.used_bytes, quota.file_count)
}
