use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::sign::{SigningKey, VerificationKey, SignError};

/// A cryptographic key pair (Ed25519) associated with a principal.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyPair {
    /// Unique identifier for this key pair.
    pub id: Uuid,
    /// The principal this key pair belongs to (user, device, tenant, etc.).
    pub owner_id: Uuid,
    /// The public verification key (hex-encoded for storage).
    pub public_key_hex: String,
    /// The PKCS#8 DER bytes of the private key (hex-encoded).
    /// In production, this should be stored in a KMS or HSM.
    #[serde(skip_serializing)]
    pub private_key_hex: Option<String>,
    /// When this key pair was created.
    pub created_at: chrono::DateTime<chrono::Utc>,
}

impl KeyPair {
    /// Create a new key pair by generating a fresh Ed25519 key.
    pub fn generate(owner_id: Uuid) -> Result<Self, SignError> {
        let signing_key = SigningKey::generate()?;
        let public_key_hex = hex::encode(signing_key.public_key());
        Ok(Self {
            id: Uuid::now_v7(),
            owner_id,
            public_key_hex,
            private_key_hex: None, // TODO: store securely
            created_at: chrono::Utc::now(),
        })
    }

    /// Get the verification key for this key pair.
    pub fn verification_key(&self) -> Result<VerificationKey, SignError> {
        let bytes = hex::decode(&self.public_key_hex)
            .map_err(|e| SignError::InvalidKey(e.to_string()))?;
        VerificationKey::from_bytes(&bytes)
    }
}

/// Generate a new Ed25519 key pair for the given owner.
pub fn generate_key_pair(owner_id: Uuid) -> Result<KeyPair, SignError> {
    KeyPair::generate(owner_id)
}

/// A trait for storing and retrieving cryptographic keys.
///
/// Implementations might use a database, a KMS, or an in-memory store.
#[allow(async_fn_in_trait)]
pub trait KeyStore {
    /// Store a key pair.
    async fn save(&self, key_pair: &KeyPair) -> Result<(), KeyStoreError>;

    /// Retrieve a key pair by its ID.
    async fn get_by_id(&self, id: Uuid) -> Result<Option<KeyPair>, KeyStoreError>;

    /// Retrieve a key pair by the owner's ID.
    /// Returns the most recently created key pair for the owner.
    async fn get_by_owner(&self, owner_id: Uuid) -> Result<Option<KeyPair>, KeyStoreError>;

    /// Delete a key pair by its ID.
    async fn delete(&self, id: Uuid) -> Result<(), KeyStoreError>;

    /// List all key pairs for a given owner.
    async fn list_by_owner(&self, owner_id: Uuid) -> Result<Vec<KeyPair>, KeyStoreError>;
}

/// Errors that can occur in key store operations.
#[derive(Debug, thiserror::Error)]
pub enum KeyStoreError {
    /// A database or storage error occurred.
    #[error("storage error: {0}")]
    StorageError(String),

    /// The key pair was not found.
    #[error("key pair not found: {0}")]
    NotFound(Uuid),

    /// A cryptographic error occurred.
    #[error("crypto error: {0}")]
    CryptoError(#[from] SignError),
}
