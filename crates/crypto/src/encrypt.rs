use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors that can occur during encryption / decryption.
#[derive(Debug, Error)]
pub enum EncryptError {
    /// The encryption key is invalid (wrong length, etc.).
    #[error("invalid encryption key: {0}")]
    InvalidKey(String),

    /// The nonce could not be generated.
    #[error("nonce generation failed: {0}")]
    NonceError(String),

    /// Encryption failed.
    #[error("encryption failed: {0}")]
    EncryptFailed(String),

    /// Decryption failed (wrong key, corrupted data, etc.).
    #[error("decryption failed: {0}")]
    DecryptFailed(String),
}

/// The output of an AES-256-GCM encryption operation.
/// The nonce must be stored alongside the ciphertext so that decryption
/// can succeed later.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedData {
    /// The 96-bit nonce used for encryption (raw bytes, base64-encoded in JSON).
    #[serde(with = "serde_bytes")]
    pub nonce: Vec<u8>,

    /// The ciphertext including the 16-byte GCM authentication tag.
    #[serde(with = "serde_bytes")]
    pub ciphertext: Vec<u8>,
}

/// Encrypt `plaintext` using AES-256-GCM with the given 32-byte key.
///
/// Returns the `EncryptedData` containing the nonce and ciphertext.
pub fn encrypt(key: &[u8], plaintext: &[u8]) -> Result<EncryptedData, EncryptError> {
    if key.len() != 32 {
        return Err(EncryptError::InvalidKey(
            "AES-256-GCM requires a 32-byte key".into(),
        ));
    }

    let unbound_key = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|e| EncryptError::InvalidKey(e.to_string()))?;
    let less_safe_key = LessSafeKey::new(unbound_key);

    let nonce_bytes: [u8; 12] = ring::rand::generate(&ring::rand::SystemRandom::new())
        .map_err(|e| EncryptError::NonceError(e.to_string()))?
        .expose();

    let nonce = Nonce::assume_unique_for_key(nonce_bytes);
    let mut in_out = plaintext.to_vec();
    let tag = less_safe_key
        .seal_in_place_separate_tag(nonce, Aad::empty(), &mut in_out)
        .map_err(|e| EncryptError::EncryptFailed(e.to_string()))?;

    // Append the authentication tag to the ciphertext.
    in_out.extend_from_slice(tag.as_ref());

    Ok(EncryptedData {
        nonce: nonce_bytes.to_vec(),
        ciphertext: in_out,
    })
}

/// Decrypt `encrypted_data` using AES-256-GCM with the given 32-byte key.
///
/// Returns the decrypted plaintext bytes.
pub fn decrypt(key: &[u8], encrypted_data: &EncryptedData) -> Result<Vec<u8>, EncryptError> {
    if key.len() != 32 {
        return Err(EncryptError::InvalidKey(
            "AES-256-GCM requires a 32-byte key".into(),
        ));
    }

    if encrypted_data.nonce.len() != 12 {
        return Err(EncryptError::NonceError(
            "Nonce must be exactly 12 bytes".into(),
        ));
    }

    let unbound_key = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|e| EncryptError::InvalidKey(e.to_string()))?;
    let less_safe_key = LessSafeKey::new(unbound_key);

    let nonce_bytes: [u8; 12] = encrypted_data
        .nonce
        .as_slice()
        .try_into()
        .map_err(|_| EncryptError::NonceError("invalid nonce length".into()))?;
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    let mut in_out = encrypted_data.ciphertext.clone();
    let plaintext = less_safe_key
        .open_in_place(nonce, Aad::empty(), &mut in_out)
        .map_err(|e| EncryptError::DecryptFailed(e.to_string()))?;

    Ok(plaintext.to_vec())
}

/// Helper module for serializing `Vec<u8>` as hex in JSON.
mod serde_bytes {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(data: &Vec<u8>, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&hex::encode(data))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        let s = String::deserialize(d)?;
        hex::decode(&s).map_err(serde::de::Error::custom)
    }
}
