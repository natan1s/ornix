use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Errors that can occur during sync queue operations.
#[derive(Debug, thiserror::Error)]
pub enum SyncQueueError {
    /// A database error occurred.
    #[error("database error: {0}")]
    DatabaseError(String),

    /// The operation was not found.
    #[error("sync operation not found: {0}")]
    NotFound(Uuid),

    /// A conflict was detected.
    #[error("conflict detected for operation {0}")]
    Conflict(Uuid),

    /// Maximum retries exceeded.
    #[error("maximum retries exceeded for operation {0}")]
    MaxRetriesExceeded(Uuid),
}

/// The status of a sync operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    /// The operation is waiting to be processed.
    Pending,
    /// The operation is currently being processed.
    InProgress,
    /// The operation completed successfully.
    Completed,
    /// The operation failed and may be retried.
    Failed,
    /// A conflict was detected and needs resolution.
    ConflictDetected,
    /// The operation was cancelled.
    Cancelled,
}

/// The type of sync operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationType {
    /// Create a new entity.
    Create,
    /// Update an existing entity.
    Update,
    /// Delete an entity.
    Delete,
    /// Upload a file.
    FileUpload,
    /// Download a file.
    FileDownload,
}

/// A single operation in the sync queue.
///
/// Each operation represents a change that a device wants to sync to the
/// server. The queue ensures that operations are processed in order and
/// that conflicts are detected.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOperation {
    /// Unique identifier for this operation.
    pub operation_id: Uuid,
    /// The device that submitted this operation.
    pub device_id: Uuid,
    /// The user who initiated this operation.
    pub user_id: Uuid,
    /// The tenant this operation belongs to.
    pub tenant_id: Uuid,
    /// The ID of the entity being synced.
    pub entity_id: Uuid,
    /// The version of the entity at the time of the operation.
    pub entity_version: u64,
    /// The type of operation.
    pub operation_type: OperationType,
    /// When this operation was created on the device.
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// The serialized operation payload.
    pub payload: serde_json::Value,
    /// How many times we've tried to process this operation.
    pub retry_count: u32,
    /// The current status of this operation.
    pub sync_status: SyncStatus,
}

impl SyncOperation {
    /// Create a new sync operation.
    pub fn new(
        device_id: Uuid,
        user_id: Uuid,
        tenant_id: Uuid,
        entity_id: Uuid,
        entity_version: u64,
        operation_type: OperationType,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            operation_id: Uuid::now_v7(),
            device_id,
            user_id,
            tenant_id,
            entity_id,
            entity_version,
            operation_type,
            timestamp: chrono::Utc::now(),
            payload,
            retry_count: 0,
            sync_status: SyncStatus::Pending,
        }
    }

    /// Whether this operation can be retried.
    pub fn can_retry(&self, max_retries: u32) -> bool {
        self.retry_count < max_retries && self.sync_status == SyncStatus::Failed
    }
}

/// The sync queue manages pending operations from all devices.
///
/// Operations are processed in order, with conflict detection
/// applied when multiple devices modify the same entity.
#[derive(Debug)]
pub struct SyncQueue {
    /// Maximum number of retries before an operation is permanently failed.
    max_retries: u32,
}

impl SyncQueue {
    /// Create a new sync queue.
    pub fn new(max_retries: u32) -> Self {
        Self { max_retries }
    }

    /// Get the maximum number of retries.
    pub fn max_retries(&self) -> u32 {
        self.max_retries
    }
}

/// Enqueue a sync operation for processing.
///
/// In a full implementation, this would persist the operation to the database.
pub async fn enqueue(operation: SyncOperation) -> Result<SyncOperation, SyncQueueError> {
    tracing::debug!(
        operation_id = %operation.operation_id,
        device_id = %operation.device_id,
        "enqueued sync operation"
    );
    Ok(operation)
}

/// Dequeue the next pending operation for processing.
///
/// In a full implementation, this would query the database for the oldest
/// pending operation.
pub async fn dequeue(
    tenant_id: Uuid,
) -> Result<Option<SyncOperation>, SyncQueueError> {
    let _ = tenant_id;
    // TODO: Implement database query.
    Ok(None)
}

/// Mark a sync operation as completed.
pub async fn mark_completed(operation_id: Uuid) -> Result<(), SyncQueueError> {
    tracing::debug!(operation_id = %operation_id, "marked sync operation as completed");
    Ok(())
}

/// Mark a sync operation as failed and increment its retry count.
pub async fn mark_failed(operation_id: Uuid) -> Result<(), SyncQueueError> {
    tracing::debug!(operation_id = %operation_id, "marked sync operation as failed");
    Ok(())
}
