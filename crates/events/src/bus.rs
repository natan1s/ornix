use async_nats::Client;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::broadcast;
use tracing;

use crate::types::DomainEvent;

/// Errors that can occur during event bus operations.
#[derive(Debug, Error)]
pub enum EventBusError {
    /// Failed to publish an event.
    #[error("publish failed: {0}")]
    PublishFailed(String),

    /// Failed to subscribe to a subject.
    #[error("subscribe failed: {0}")]
    SubscribeFailed(String),

    /// Failed to deserialize an event.
    #[error("deserialization failed: {0}")]
    DeserializationFailed(String),

    /// The event bus is not connected.
    #[error("not connected")]
    NotConnected,
}

/// Configuration for the event bus.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventBusConfig {
    /// NATS server URL.
    pub nats_url: String,
    /// Optional prefix for all subjects (e.g., "ornix").
    pub subject_prefix: Option<String>,
}

/// A message received from the event bus.
#[derive(Debug, Clone)]
pub struct EventMessage {
    /// The NATS subject the message was received on.
    pub subject: String,
    /// The deserialized domain event.
    pub event: DomainEvent,
    /// The raw payload bytes.
    pub payload: Vec<u8>,
}

/// The central event bus that wraps NATS for publishing and subscribing to
/// domain events.
#[derive(Debug, Clone)]
pub struct EventBus {
    /// The NATS client used for publishing.
    client: Client,
    /// Optional prefix for all subjects.
    subject_prefix: Option<String>,
    /// A local broadcast channel for intra-process event distribution.
    local_tx: broadcast::Sender<EventMessage>,
}

impl EventBus {
    /// Create a new `EventBus` from an existing NATS client.
    pub fn new(client: Client, subject_prefix: Option<String>) -> Self {
        let (local_tx, _) = broadcast::channel(1024);
        Self {
            client,
            subject_prefix,
            local_tx,
        }
    }

    /// Connect to NATS and create the event bus.
    pub async fn connect(config: EventBusConfig) -> Result<Self, EventBusError> {
        let client = async_nats::connect(&config.nats_url)
            .await
            .map_err(|e| EventBusError::PublishFailed(e.to_string()))?;
        Ok(Self::new(client, config.subject_prefix))
    }

    /// Build the full subject string, optionally prefixing.
    fn full_subject(&self, subject: &str) -> String {
        match &self.subject_prefix {
            Some(prefix) => format!("{}.{}", prefix, subject),
            None => subject.to_string(),
        }
    }

    /// Publish a domain event to the given subject.
    pub async fn publish(
        &self,
        subject: &str,
        event: &DomainEvent,
    ) -> Result<(), EventBusError> {
        let full_subject = self.full_subject(subject);
        let payload = serde_json::to_vec(event)
            .map_err(|e| EventBusError::PublishFailed(e.to_string()))?;

        self.client
            .publish(full_subject.clone(), payload.into())
            .await
            .map_err(|e| EventBusError::PublishFailed(e.to_string()))?;

        tracing::debug!(subject = %full_subject, "published event");

        // Also broadcast locally for intra-process subscribers.
        let _ = self.local_tx.send(EventMessage {
            subject: full_subject,
            event: event.clone(),
            payload: Vec::new(),
        });

        Ok(())
    }

    /// Subscribe to a subject and return a stream of messages.
    pub async fn subscribe(
        &self,
        subject: &str,
    ) -> Result<async_nats::Subscriber, EventBusError> {
        let full_subject = self.full_subject(subject);
        let subscriber = self
            .client
            .subscribe(full_subject.clone())
            .await
            .map_err(|e| EventBusError::SubscribeFailed(e.to_string()))?;

        tracing::debug!(subject = %full_subject, "subscribed to subject");
        Ok(subscriber)
    }

    /// Start the event bus (perform any initialization, health checks, etc.).
    pub async fn start(&self) -> Result<(), EventBusError> {
        tracing::info!("event bus started");
        Ok(())
    }

    /// Get a receiver for the local broadcast channel.
    pub fn local_subscribe(&self) -> broadcast::Receiver<EventMessage> {
        self.local_tx.subscribe()
    }
}
