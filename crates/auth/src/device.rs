use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AuthError;
use crate::AuthResult;

/// A device certificate for machine-to-machine authentication.
///
/// Devices (agents running on edge nodes) are registered with a
/// certificate that allows them to authenticate without user interaction.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceCertificate {
    /// Unique device identifier.
    pub device_id: String,
    /// Tenant that owns the device.
    pub tenant_id: Uuid,
    /// Node the device is associated with.
    pub node_id: Uuid,
    /// Public key fingerprint for verification.
    pub public_key_fingerprint: String,
    /// Device hardware fingerprint.
    pub hardware_fingerprint: Option<String>,
    /// Certificate issue time.
    pub issued_at: chrono::DateTime<chrono::Utc>,
    /// Certificate expiration time.
    pub expires_at: chrono::DateTime<chrono::Utc>,
}

/// Device registration request.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRegistrationRequest {
    pub tenant_id: Uuid,
    pub node_id: Uuid,
    pub public_key: String,
    pub hardware_fingerprint: Option<String>,
    pub hostname: Option<String>,
    pub os_info: Option<String>,
}

/// Device registration result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceRegistrationResult {
    pub device_id: String,
    pub certificate: DeviceCertificate,
    pub signed_token: String,
}

/// Register a new device and issue a device certificate.
///
/// In production, this would:
/// 1. Validate the registration request
/// 2. Store the device public key in the database
/// 3. Issue a signed device certificate
/// 4. Return the certificate and signed token
pub fn register_device(request: DeviceRegistrationRequest) -> AuthResult<DeviceRegistrationResult> {
    let device_id = format!("device_{}", Uuid::now_v7());
    let now = chrono::Utc::now();

    let certificate = DeviceCertificate {
        device_id: device_id.clone(),
        tenant_id: request.tenant_id,
        node_id: request.node_id,
        public_key_fingerprint: fingerprint_public_key(&request.public_key),
        hardware_fingerprint: request.hardware_fingerprint,
        issued_at: now,
        expires_at: now + chrono::Duration::days(365),
    };

    // In production, this would be a signed JWT or X.509 certificate
    let signed_token = format!("dev_{device_id}_{}", Uuid::now_v7());

    Ok(DeviceRegistrationResult {
        device_id,
        certificate,
        signed_token,
    })
}

/// Verify a device certificate and token.
///
/// In production, this would:
/// 1. Verify the certificate signature
/// 2. Check the certificate hasn't expired
/// 3. Verify the device is still registered and not revoked
/// 4. Return the device identity
pub fn verify_device(certificate: &DeviceCertificate, token: &str) -> AuthResult<DeviceIdentity> {
    // Check certificate expiration
    if certificate.expires_at < chrono::Utc::now() {
        return Err(AuthError::DeviceVerificationFailed);
    }

    // In production, verify the token signature and match it to the certificate
    if !token.starts_with("dev_") {
        return Err(AuthError::DeviceVerificationFailed);
    }

    Ok(DeviceIdentity {
        device_id: certificate.device_id.clone(),
        tenant_id: certificate.tenant_id,
        node_id: certificate.node_id,
    })
}

/// Verified device identity.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceIdentity {
    pub device_id: String,
    pub tenant_id: Uuid,
    pub node_id: Uuid,
}

/// Compute a SHA-256 fingerprint of a public key (stub).
fn fingerprint_public_key(public_key: &str) -> String {
    // In production, this would compute a proper SHA-256 fingerprint
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    public_key.hash(&mut hasher);
    format!("sha256:{:016x}", hasher.finish())
}
