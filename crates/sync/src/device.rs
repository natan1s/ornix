use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// The status of a registered device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceStatus {
    /// The device is currently online.
    Online,
    /// The device is offline.
    Offline,
    /// The device has been suspended.
    Suspended,
    /// The device has been de-registered.
    Deactivated,
}

/// A device identity in the sync system.
///
/// Each device that connects to the Ornix system is assigned a unique
/// identity so that sync operations can be tracked per-device.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceIdentity {
    /// Unique identifier for this device.
    pub device_id: Uuid,
    /// The user who owns this device.
    pub user_id: Uuid,
    /// The tenant this device belongs to.
    pub tenant_id: Uuid,
    /// A human-readable name for the device (e.g., "iPhone 15 Pro").
    pub device_name: String,
    /// The type of device (e.g., "desktop", "mobile", "tablet").
    pub device_type: String,
    /// The current status of the device.
    pub status: DeviceStatus,
    /// The last time this device was seen online.
    pub last_seen_at: Option<chrono::DateTime<chrono::Utc>>,
    /// When this device was registered.
    pub registered_at: chrono::DateTime<chrono::Utc>,
}

impl DeviceIdentity {
    /// Create a new device identity.
    pub fn new(
        user_id: Uuid,
        tenant_id: Uuid,
        device_name: String,
        device_type: String,
    ) -> Self {
        Self {
            device_id: generate_device_id(),
            user_id,
            tenant_id,
            device_name,
            device_type,
            status: DeviceStatus::Online,
            last_seen_at: Some(chrono::Utc::now()),
            registered_at: chrono::Utc::now(),
        }
    }

    /// Whether this device is currently online.
    pub fn is_online(&self) -> bool {
        self.status == DeviceStatus::Online
    }

    /// Record a heartbeat from this device.
    pub fn record_heartbeat(&mut self) {
        self.last_seen_at = Some(chrono::Utc::now());
        if self.status == DeviceStatus::Offline {
            self.status = DeviceStatus::Online;
        }
    }
}

/// Register a new device in the sync system.
///
/// Returns the device identity with a generated device ID.
pub fn register_device(
    user_id: Uuid,
    tenant_id: Uuid,
    device_name: String,
    device_type: String,
) -> DeviceIdentity {
    DeviceIdentity::new(user_id, tenant_id, device_name, device_type)
}

/// Generate a unique device ID.
///
/// Uses UUID v7 for time-ordered identifiers.
pub fn generate_device_id() -> Uuid {
    Uuid::now_v7()
}
