use serde::{Deserialize, Serialize};

use crate::queue::SyncOperation;

/// How a sync conflict should be resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictResolution {
    /// Merge both versions automatically.
    Merge,
    /// Keep the server version (discard the client change).
    KeepServer,
    /// Keep the client version (overwrite the server).
    KeepClient,
    /// Require manual resolution by a user.
    Manual,
}

/// A detected conflict between a client operation and the server state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncConflict {
    /// The operation that caused the conflict.
    pub operation: SyncOperation,
    /// The version on the server.
    pub server_version: u64,
    /// The version the client expected.
    pub client_expected_version: u64,
    /// The server's current data for the entity.
    pub server_data: serde_json::Value,
    /// The client's proposed data for the entity.
    pub client_data: serde_json::Value,
    /// The resolution strategy (if decided).
    pub resolution: Option<ConflictResolution>,
}

/// Detects conflicts between client operations and server state.
///
/// A conflict occurs when a client tries to modify an entity whose
/// server version has changed since the client last synced.
#[derive(Debug)]
pub struct ConflictDetector {
    /// The default conflict resolution strategy.
    default_resolution: ConflictResolution,
}

impl ConflictDetector {
    /// Create a new conflict detector with the given default resolution.
    pub fn new(default_resolution: ConflictResolution) -> Self {
        Self { default_resolution }
    }

    /// Get the default resolution strategy.
    pub fn default_resolution(&self) -> ConflictResolution {
        self.default_resolution
    }
}

/// Detect whether a sync operation conflicts with the current server state.
///
/// A conflict exists when the client's expected version does not match
/// the server's current version for the entity.
pub fn detect_conflict(
    operation: &SyncOperation,
    server_version: u64,
) -> Option<SyncConflict> {
    if operation.entity_version != server_version {
        Some(SyncConflict {
            operation: operation.clone(),
            server_version,
            client_expected_version: operation.entity_version,
            server_data: serde_json::Value::Null,
            client_data: operation.payload.clone(),
            resolution: None,
        })
    } else {
        None
    }
}

/// Resolve a conflict using the given strategy.
///
/// Returns the resolved data (the winning version).
pub fn resolve_conflict(
    conflict: &SyncConflict,
    resolution: ConflictResolution,
) -> serde_json::Value {
    match resolution {
        ConflictResolution::KeepServer => conflict.server_data.clone(),
        ConflictResolution::KeepClient => conflict.client_data.clone(),
        ConflictResolution::Merge => {
            // In a full implementation, this would perform a field-level merge.
            // For now, we prefer the server version as a safe default.
            conflict.server_data.clone()
        }
        ConflictResolution::Manual => {
            // Manual resolution requires user input; return the server data
            // as a placeholder until the user decides.
            conflict.server_data.clone()
        }
    }
}
