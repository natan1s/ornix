use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::queue::SyncOperation;

/// Errors that can occur during operation integrity checks.
#[derive(Debug, thiserror::Error)]
pub enum IntegrityError {
    /// The signature is invalid.
    #[error("invalid signature: {0}")]
    InvalidSignature(String),

    /// The operation has been tampered with.
    #[error("operation tampered: {0}")]
    Tampered(String),

    /// A cryptographic error occurred.
    #[error("crypto error: {0}")]
    CryptoError(String),
}

/// A signature that verifies the integrity of a sync operation.
///
/// This ensures that operations have not been tampered with during
/// transit between the device and the server.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationSignature {
    /// The ID of the operation this signature covers.
    pub operation_id: Uuid,
    /// The Ed25519 signature bytes (hex-encoded).
    pub signature_hex: String,
    /// The public key of the signer (hex-encoded).
    pub public_key_hex: String,
    /// When this signature was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl OperationSignature {
    /// Create a new operation signature.
    pub fn new(
        operation_id: Uuid,
        signature_hex: String,
        public_key_hex: String,
    ) -> Self {
        Self {
            operation_id,
            signature_hex,
            public_key_hex,
            created_at: chrono::Utc::now(),
        }
    }
}

/// Sign a sync operation using the device's Ed25519 signing key.
///
/// In a full implementation, this would:
/// 1. Serialize the operation deterministically
/// 2. Sign the serialized bytes with the device's private key
/// 3. Return the signature
pub fn sign_operation(
    operation: &SyncOperation,
    signing_key: &ornix_crypto::sign::SigningKey,
) -> Result<OperationSignature, IntegrityError> {
    let payload = serde_json::to_vec(operation)
        .map_err(|e| IntegrityError::CryptoError(e.to_string()))?;

    let signature = signing_key.sign(&payload);
    let public_key_hex = hex::encode(signing_key.public_key());

    Ok(OperationSignature::new(
        operation.operation_id,
        hex::encode(signature),
        public_key_hex,
    ))
}

/// Verify the signature of a sync operation.
///
/// In a full implementation, this would:
/// 1. Look up the device's public key
/// 2. Serialize the operation deterministically
/// 3. Verify the signature against the public key
pub fn verify_operation_signature(
    operation: &SyncOperation,
    signature: &OperationSignature,
) -> Result<(), IntegrityError> {
    let payload = serde_json::to_vec(operation)
        .map_err(|e| IntegrityError::CryptoError(e.to_string()))?;

    let sig_bytes = hex::decode(&signature.signature_hex)
        .map_err(|e| IntegrityError::InvalidSignature(e.to_string()))?;
    let pubkey_bytes = hex::decode(&signature.public_key_hex)
        .map_err(|e| IntegrityError::InvalidSignature(e.to_string()))?;

    let verification_key = ornix_crypto::sign::VerificationKey::from_bytes(&pubkey_bytes)
        .map_err(|e| IntegrityError::InvalidSignature(e.to_string()))?;

    verification_key
        .verify(&payload, &sig_bytes)
        .map_err(|e| IntegrityError::InvalidSignature(e.to_string()))?;

    Ok(())
}
