use ring::hmac;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A key used for HMAC computation.
#[derive(Debug, Clone)]
pub struct HmacKey {
    /// The raw key bytes. Wrapped so we don't accidentally log it.
    key: hmac::Key,
}

impl HmacKey {
    /// Generate a new random HMAC key.
    pub fn generate() -> Self {
        let rng = ring::rand::SystemRandom::new();
        let key = hmac::Key::generate(hmac::HMAC_SHA256, &rng)
            .expect("HMAC key generation should not fail");
        Self { key }
    }

    /// Create an HMAC key from existing bytes.
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let key = hmac::Key::new(hmac::HMAC_SHA256, bytes);
        Self { key }
    }

    /// Compute the HMAC tag for the given data.
    pub fn compute(&self, data: &[u8]) -> Vec<u8> {
        hmac::sign(&self.key, data).as_ref().to_vec()
    }

    /// Verify the HMAC tag for the given data.
    pub fn verify(&self, data: &[u8], tag: &[u8]) -> bool {
        hmac::verify(&self.key, data, tag).is_ok()
    }
}

/// Compute an HMAC-SHA256 tag using the provided key.
pub fn compute_hmac(key: &HmacKey, data: &[u8]) -> Vec<u8> {
    key.compute(data)
}

/// Verify an HMAC-SHA256 tag using the provided key.
pub fn verify_hmac(key: &HmacKey, data: &[u8], tag: &[u8]) -> bool {
    key.verify(data, tag)
}

/// An integrity token that can be attached to a file to prove it has not been
/// tampered with. Combines a file identifier with an HMAC tag.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileIntegrityToken {
    /// Unique identifier for this token.
    pub token_id: Uuid,
    /// The file this token protects.
    pub file_id: Uuid,
    /// The HMAC tag (hex-encoded for serialization).
    pub hmac_tag: String,
    /// Timestamp when the token was generated.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl FileIntegrityToken {
    /// Create a new integrity token for a file.
    pub fn new(file_id: Uuid, key: &HmacKey, data: &[u8]) -> Self {
        let tag = key.compute(data);
        Self {
            token_id: Uuid::now_v7(),
            file_id,
            hmac_tag: hex::encode(tag),
            created_at: chrono::Utc::now(),
        }
    }

    /// Verify this token against the provided data and key.
    pub fn verify(&self, key: &HmacKey, data: &[u8]) -> bool {
        let tag_bytes = match hex::decode(&self.hmac_tag) {
            Ok(t) => t,
            Err(_) => return false,
        };
        key.verify(data, &tag_bytes)
    }
}
