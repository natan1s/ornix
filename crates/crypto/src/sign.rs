use ring::signature::{Ed25519KeyPair, KeyPair as RingKeyPair, UnparsedPublicKey, ED25519};
use ring::rand::SystemRandom;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors that can occur during signing / verification.
#[derive(Debug, Error)]
pub enum SignError {
    /// Key generation failed.
    #[error("key generation failed: {0}")]
    KeyGenerationFailed(String),

    /// Signing failed.
    #[error("signing failed: {0}")]
    SignFailed(String),

    /// Verification failed (invalid signature).
    #[error("signature verification failed: {0}")]
    VerificationFailed(String),

    /// The provided key bytes are invalid.
    #[error("invalid key bytes: {0}")]
    InvalidKey(String),
}

/// An Ed25519 signing key (private + public).
///
/// `ring::signature::Ed25519KeyPair` does not implement `Clone`, so we store
/// the PKCS#8 bytes and reconstruct the key pair on demand.
#[derive(Debug, Clone)]
pub struct SigningKey {
    /// The PKCS#8 DER bytes of the key pair.
    pkcs8_bytes: Vec<u8>,
    /// The raw public key bytes (32 bytes), cached for quick access.
    public_key_bytes: Vec<u8>,
}

impl SigningKey {
    /// Get the underlying `Ed25519KeyPair`.
    fn key_pair(&self) -> Result<Ed25519KeyPair, SignError> {
        Ed25519KeyPair::from_pkcs8(&self.pkcs8_bytes)
            .map_err(|e| SignError::InvalidKey(e.to_string()))
    }

    /// Generate a new random Ed25519 signing key.
    pub fn generate() -> Result<Self, SignError> {
        let rng = SystemRandom::new();
        let doc = ring::signature::Ed25519KeyPair::generate_pkcs8(&rng)
            .map_err(|e| SignError::KeyGenerationFailed(e.to_string()))?;
        let key_pair = Ed25519KeyPair::from_pkcs8(doc.as_ref())
            .map_err(|e| SignError::KeyGenerationFailed(e.to_string()))?;
        let public_key_bytes = key_pair.public_key().as_ref().to_vec();
        Ok(Self {
            pkcs8_bytes: doc.as_ref().to_vec(),
            public_key_bytes,
        })
    }

    /// Create a signing key from PKCS#8 DER bytes.
    pub fn from_pkcs8(pkcs8_bytes: &[u8]) -> Result<Self, SignError> {
        let key_pair = Ed25519KeyPair::from_pkcs8(pkcs8_bytes)
            .map_err(|e| SignError::InvalidKey(e.to_string()))?;
        let public_key_bytes = key_pair.public_key().as_ref().to_vec();
        Ok(Self {
            pkcs8_bytes: pkcs8_bytes.to_vec(),
            public_key_bytes,
        })
    }

    /// Sign the given message and return the signature bytes.
    pub fn sign(&self, message: &[u8]) -> Vec<u8> {
        let key_pair = self.key_pair().expect("signing key should be valid");
        let sig = key_pair.sign(message);
        sig.as_ref().to_vec()
    }

    /// Get the public key bytes for this signing key.
    pub fn public_key(&self) -> &[u8] {
        &self.public_key_bytes
    }

    /// Export the PKCS#8 DER bytes for this key pair.
    pub fn to_pkcs8(&self) -> &[u8] {
        &self.pkcs8_bytes
    }
}

/// An Ed25519 verification key (public key only).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationKey {
    /// The raw public key bytes (32 bytes), hex-encoded for serialization.
    pub key_hex: String,
}

impl VerificationKey {
    /// Create a verification key from raw bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, SignError> {
        if bytes.len() != 32 {
            return Err(SignError::InvalidKey(
                "Ed25519 public key must be 32 bytes".into(),
            ));
        }
        Ok(Self {
            key_hex: hex::encode(bytes),
        })
    }

    /// Get the raw public key bytes.
    pub fn as_bytes(&self) -> Result<Vec<u8>, SignError> {
        hex::decode(&self.key_hex).map_err(|e| SignError::InvalidKey(e.to_string()))
    }

    /// Verify a signature against the given message.
    pub fn verify(&self, message: &[u8], signature: &[u8]) -> Result<(), SignError> {
        let pubkey_bytes = self.as_bytes()?;
        let pubkey = UnparsedPublicKey::new(&ED25519, pubkey_bytes);
        pubkey
            .verify(message, signature)
            .map_err(|e| SignError::VerificationFailed(e.to_string()))
    }
}

impl From<&SigningKey> for VerificationKey {
    fn from(signing_key: &SigningKey) -> Self {
        Self {
            key_hex: hex::encode(signing_key.public_key()),
        }
    }
}

/// A detached signature for an artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactSignature {
    /// The signature bytes (64 bytes for Ed25519), hex-encoded.
    pub signature_hex: String,
    /// The public key of the signer, hex-encoded.
    pub public_key_hex: String,
}

/// Sign an artifact (raw bytes) and return the detached signature.
pub fn sign_artifact(signing_key: &SigningKey, artifact_data: &[u8]) -> ArtifactSignature {
    let signature = signing_key.sign(artifact_data);
    ArtifactSignature {
        signature_hex: hex::encode(signature),
        public_key_hex: hex::encode(signing_key.public_key()),
    }
}

/// Verify an artifact's signature against the provided verification key.
pub fn verify_artifact_signature(
    verification_key: &VerificationKey,
    artifact_data: &[u8],
    signature: &ArtifactSignature,
) -> Result<(), SignError> {
    let sig_bytes =
        hex::decode(&signature.signature_hex).map_err(|e| SignError::InvalidKey(e.to_string()))?;
    verification_key.verify(artifact_data, &sig_bytes)
}
