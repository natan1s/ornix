use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Errors that can occur during idempotency tracking.
#[derive(Debug, thiserror::Error)]
pub enum IdempotencyError {
    /// A storage error occurred.
    #[error("storage error: {0}")]
    StorageError(String),
}

/// An entry in the idempotency tracker.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdempotencyEntry {
    /// The operation key (typically a hash of the operation).
    pub key: String,
    /// The ID of the operation.
    pub operation_id: Uuid,
    /// The device that submitted the operation.
    pub device_id: Uuid,
    /// When this entry was recorded.
    pub recorded_at: chrono::DateTime<chrono::Utc>,
    /// The result of the operation (if completed).
    pub result: Option<serde_json::Value>,
}

/// Tracks idempotency keys to prevent duplicate operations.
///
/// When a device is offline, it may retry operations when it comes back
/// online. The idempotency tracker ensures that the same operation is
/// not processed twice.
#[derive(Debug, Default)]
pub struct IdempotencyTracker {
    /// In-memory store of idempotency entries.
    /// In a production system, this would be backed by Redis or a database.
    entries: HashMap<String, IdempotencyEntry>,
    /// Maximum age of entries before they are eligible for cleanup.
    max_age_hours: u32,
}

impl IdempotencyTracker {
    /// Create a new idempotency tracker.
    pub fn new(max_age_hours: u32) -> Self {
        Self {
            entries: HashMap::new(),
            max_age_hours,
        }
    }

    /// Check whether an operation with the given key has already been processed.
    ///
    /// Returns `true` if the operation is a duplicate.
    pub fn is_duplicate(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    /// Record an operation in the tracker.
    ///
    /// If the key already exists, this is a no-op (the operation is a duplicate).
    pub fn record_operation(
        &mut self,
        key: String,
        operation_id: Uuid,
        device_id: Uuid,
    ) -> Result<(), IdempotencyError> {
        if self.entries.contains_key(&key) {
            return Ok(());
        }

        let entry = IdempotencyEntry {
            key: key.clone(),
            operation_id,
            device_id,
            recorded_at: chrono::Utc::now(),
            result: None,
        };

        self.entries.insert(key, entry);
        Ok(())
    }

    /// Clean up old entries that are past the maximum age.
    ///
    /// Returns the number of entries removed.
    pub fn cleanup_old_entries(&mut self) -> usize {
        let cutoff = chrono::Utc::now() - chrono::Duration::hours(self.max_age_hours as i64);
        let before = self.entries.len();

        self.entries.retain(|_, entry| entry.recorded_at > cutoff);

        before - self.entries.len()
    }

    /// Get the number of tracked entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether the tracker is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
