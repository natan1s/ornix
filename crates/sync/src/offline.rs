use serde::{Deserialize, Serialize};

/// The current network status of the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NetworkStatus {
    /// The device is online with a stable connection.
    Online,
    /// The device is online but on a metered connection.
    Metered,
    /// The device is online but the connection is poor.
    Unstable,
    /// The device is offline.
    Offline,
}

impl NetworkStatus {
    /// Whether the device can sync data.
    pub fn can_sync(&self) -> bool {
        matches!(self, NetworkStatus::Online | NetworkStatus::Metered | NetworkStatus::Unstable)
    }

    /// Whether the device should sync large files.
    pub fn can_sync_large_files(&self) -> bool {
        matches!(self, NetworkStatus::Online)
    }
}

/// Detects the current network status of the device.
///
/// This is used by the sync system to decide whether to attempt
/// syncing operations or queue them for later.
#[derive(Debug)]
pub struct OfflineDetector {
    /// The last known network status.
    current_status: NetworkStatus,
}

impl OfflineDetector {
    /// Create a new offline detector.
    pub fn new() -> Self {
        Self {
            current_status: NetworkStatus::Online,
        }
    }

    /// Get the current network status.
    pub fn current_status(&self) -> NetworkStatus {
        self.current_status
    }

    /// Check whether the device is currently online.
    pub fn is_online(&self) -> bool {
        self.current_status.can_sync()
    }

    /// Called when the network status changes.
    ///
    /// In a full implementation, this would be triggered by platform-specific
    /// network monitoring APIs.
    pub fn on_network_change(&mut self, new_status: NetworkStatus) {
        let old_status = self.current_status;
        self.current_status = new_status;

        if old_status != new_status {
            tracing::info!(
                old_status = ?old_status,
                new_status = ?new_status,
                "network status changed"
            );
        }
    }
}

impl Default for OfflineDetector {
    fn default() -> Self {
        Self::new()
    }
}
