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

    /// The verification key is not available.
    #[error("verification key not available: {0}")]
    KeyNotAvailable(String),
}

/// Verify an artifact's checksum and signature.
///
/// This performs the same verification as the registry's verify module,
/// but on the agent side. The agent must independently verify all
/// artifacts before deploying them to prevent supply-chain attacks.
#[allow(dead_code)]
pub fn verify_artifact(
    data: &[u8],
    expected_sha256: &str,
    signature_hex: &str,
    public_key_hex: &str,
) -> Result<(), VerifyError> {
    // Step 1: Verify SHA-256 checksum.
    let actual = ornix_crypto::hash::sha256(data);
    let actual_hex = hex::encode(actual);

    if actual_hex != expected_sha256 {
        tracing::error!(
            expected = %expected_sha256,
            actual = %actual_hex,
            "artifact checksum verification failed"
        );
        return Err(VerifyError::ChecksumMismatch {
            expected: expected_sha256.to_string(),
            actual: actual_hex,
        });
    }

    tracing::debug!("artifact checksum verified");

    // Step 2: Verify Ed25519 signature.
    let pubkey_bytes =
        hex::decode(public_key_hex).map_err(|e| VerifyError::KeyNotAvailable(e.to_string()))?;
    let sig_bytes =
        hex::decode(signature_hex).map_err(|e| VerifyError::SignatureInvalid(e.to_string()))?;

    let verification_key = ornix_crypto::sign::VerificationKey::from_bytes(&pubkey_bytes)
        .map_err(|e| VerifyError::KeyNotAvailable(e.to_string()))?;

    verification_key
        .verify(data, &sig_bytes)
        .map_err(|e| VerifyError::SignatureInvalid(e.to_string()))?;

    tracing::info!("artifact signature verified");

    Ok(())
}
