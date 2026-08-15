use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// An event waiting to be published, stored in the outbox table.
/// This implements the transactional outbox pattern: events are written to the
/// same database transaction as the aggregate change, then a background worker
/// publishes them to the event bus.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutboxEvent {
    /// Unique identifier for this outbox event.
    pub event_id: Uuid,
    /// The tenant that owns this event.
    pub tenant_id: Uuid,
    /// The type of aggregate that produced this event (e.g., "user", "order").
    pub aggregate_type: String,
    /// The ID of the aggregate instance.
    pub aggregate_id: Uuid,
    /// The specific event type (e.g., "user.created", "order.confirmed").
    pub event_type: String,
    /// The serialized event payload.
    pub payload: serde_json::Value,
    /// When this event was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// When this event was successfully published (null if not yet published).
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
    /// How many times we've attempted to publish this event.
    pub retry_count: u32,
}

impl OutboxEvent {
    /// Create a new outbox event.
    pub fn new(
        tenant_id: Uuid,
        aggregate_type: impl Into<String>,
        aggregate_id: Uuid,
        event_type: impl Into<String>,
        payload: serde_json::Value,
    ) -> Self {
        Self {
            event_id: Uuid::now_v7(),
            tenant_id,
            aggregate_type: aggregate_type.into(),
            aggregate_id,
            event_type: event_type.into(),
            payload,
            created_at: chrono::Utc::now(),
            published_at: None,
            retry_count: 0,
        }
    }

    /// Mark this event as published.
    pub fn mark_published(&mut self) {
        self.published_at = Some(chrono::Utc::now());
    }

    /// Increment the retry counter.
    pub fn increment_retry(&mut self) {
        self.retry_count += 1;
    }

    /// Whether this event has been published.
    pub fn is_published(&self) -> bool {
        self.published_at.is_some()
    }
}

/// A trait for writing events to the outbox.
///
/// Implementations should write to the same database transaction as the
/// aggregate change to ensure atomicity.
#[allow(async_fn_in_trait)]
pub trait OutboxWriter {
    /// Write a new event to the outbox.
    async fn write(&self, event: OutboxEvent) -> Result<(), OutboxError>;

    /// Fetch unpublished events that are ready to be published.
    async fn fetch_pending(&self, limit: u32) -> Result<Vec<OutboxEvent>, OutboxError>;

    /// Mark an event as published.
    async fn mark_published(&self, event_id: Uuid) -> Result<(), OutboxError>;

    /// Increment the retry count for an event.
    async fn increment_retry(&self, event_id: Uuid) -> Result<(), OutboxError>;

    /// Delete old published events (cleanup).
    async fn delete_published_before(
        &self,
        cutoff: chrono::DateTime<chrono::Utc>,
    ) -> Result<u64, OutboxError>;
}

/// Errors that can occur during outbox operations.
#[derive(Debug, thiserror::Error)]
pub enum OutboxError {
    /// A database error occurred.
    #[error("database error: {0}")]
    DatabaseError(String),

    /// Serialization failed.
    #[error("serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
}
