use thiserror::Error;

/// Errors that can occur during artifact verification.
#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum VerifyError {
    /// The checksum does not match.
    #[error("checksum mismatch: expected {expected}, got {actual}")]
    ChecksumMismatch { expected: String, actual: String },

    /// The signature is invalid.
    #[error("signature verification failed: {0}")]
    SignatureInvalid(String),

    /// The artifact data is corrupt or incomplete.
    #[error("artifact corrupt: {0}")]
    Corrupt(String),

    /// The verification key is not available.
    #[error("verification key not available: {0}")]
    KeyNotAvailable(String),
}

/// Result of verifying an artifact.
#[derive(Debug)]
#[allow(dead_code)]
pub struct VerificationResult {
    /// Whether the checksum was verified.
    pub checksum_valid: bool,
    /// Whether the signature was verified.
    pub signature_valid: bool,
    /// The algorithm used for checksum verification.
    pub checksum_algorithm: String,
}

/// Verify an artifact's SHA-256 checksum.
///
/// Returns `Ok(())` if the checksum matches, or an error with details.
#[allow(dead_code)]
pub fn verify_checksum(data: &[u8], expected_sha256: &str) -> Result<(), VerifyError> {
    let actual = ornix_crypto::hash::sha256(data);
    let actual_hex = hex::encode(actual);

    if actual_hex == expected_sha256 {
        tracing::debug!(
            checksum = %expected_sha256,
            size = data.len(),
            "artifact checksum verified"
        );
        Ok(())
    } else {
        tracing::warn!(
            expected = %expected_sha256,
            actual = %actual_hex,
            "artifact checksum mismatch"
        );
        Err(VerifyError::ChecksumMismatch {
            expected: expected_sha256.to_string(),
            actual: actual_hex,
        })
    }
}

/// Verify an artifact's Ed25519 signature.
///
/// This uses the `ornix_crypto::sign` module to verify the signature
/// against the provided public key.
#[allow(dead_code)]
pub fn verify_signature(
    data: &[u8],
    signature_hex: &str,
    public_key_hex: &str,
) -> Result<(), VerifyError> {
    let pubkey_bytes =
        hex::decode(public_key_hex).map_err(|e| VerifyError::KeyNotAvailable(e.to_string()))?;
    let sig_bytes =
        hex::decode(signature_hex).map_err(|e| VerifyError::SignatureInvalid(e.to_string()))?;

    let verification_key = ornix_crypto::sign::VerificationKey::from_bytes(&pubkey_bytes)
        .map_err(|e| VerifyError::KeyNotAvailable(e.to_string()))?;

    verification_key
        .verify(data, &sig_bytes)
        .map_err(|e| VerifyError::SignatureInvalid(e.to_string()))?;

    tracing::debug!(
        public_key = %public_key_hex,
        "artifact signature verified"
    );

    Ok(())
}

/// Perform full artifact verification (checksum + signature).
#[allow(dead_code)]
pub fn verify_artifact(
    data: &[u8],
    expected_sha256: &str,
    signature_hex: &str,
    public_key_hex: &str,
) -> Result<VerificationResult, VerifyError> {
    // Verify checksum first.
    verify_checksum(data, expected_sha256)?;

    // Then verify signature.
    verify_signature(data, signature_hex, public_key_hex)?;

    Ok(VerificationResult {
        checksum_valid: true,
        signature_valid: true,
        checksum_algorithm: "sha256".to_string(),
    })
}
