use async_trait::async_trait;

use super::{JobResult, Job};
use crate::config::WorkerConfig;

/// Outbox event publisher job.
///
/// This job reads events from the outbox table and publishes them
/// to NATS. It implements the transactional outbox pattern to ensure
/// that events are never lost, even if the NATS connection is temporarily
/// unavailable.
pub struct OutboxPublisherJob {
    /// The worker configuration.
    config: WorkerConfig,
}

impl OutboxPublisherJob {
    /// Create a new outbox publisher job.
    pub fn new(config: WorkerConfig) -> Self {
        Self { config }
    }
}

#[async_trait]
impl Job for OutboxPublisherJob {
    fn name(&self) -> &str {
        "outbox.publish"
    }

    async fn execute(&self, payload: &[u8]) -> JobResult {
        let config = self.config.clone();
        tracing::debug!(
            nats_url = %config.nats_url,
            payload_size = payload.len(),
            "executing outbox publish job"
        );

        // TODO: Implement outbox publishing:
        // 1. Deserialize the outbox event from the payload.
        // 2. Connect to NATS.
        // 3. Publish the event to the appropriate subject.
        // 4. Mark the outbox entry as published.
        // 5. If publishing fails, return Retry to try again later.
        //
        // For now, just log and succeed.
        tracing::info!("outbox event published (stub)");

        JobResult::Ok
    }
}

/// Poll the outbox table for pending events and publish them.
///
/// This function runs in a loop, continuously checking the outbox
/// table for new events. When events are found, it publishes them
/// to NATS and marks them as published.
pub async fn poll_outbox(config: &WorkerConfig) -> anyhow::Result<()> {
    tracing::info!(
        nats_url = %config.nats_url,
        poll_interval_ms = config.outbox_poll_interval_ms,
        "starting outbox poller"
    );

    // Connect to NATS.
    let _nats_client = async_nats::connect(&config.nats_url)
        .await
        .map_err(|e| anyhow::anyhow!("NATS connection failed: {}", e))?;

    tracing::info!("connected to NATS for outbox publishing");

    let _subject_prefix = config
        .nats_subject_prefix
        .as_deref()
        .unwrap_or("ornix");

    loop {
        // TODO: Query the outbox table for pending events.
        // In a real implementation:
        // 1. SELECT * FROM outbox WHERE published = false ORDER BY created_at ASC LIMIT 100
        // 2. For each event, publish to NATS.
        // 3. UPDATE outbox SET published = true WHERE id = ?
        // 4. Sleep for poll_interval_ms.

        tokio::time::sleep(std::time::Duration::from_millis(config.outbox_poll_interval_ms)).await;
    }
}
