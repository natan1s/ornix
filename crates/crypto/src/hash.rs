use ring::digest::{self, Context};
use serde::{Deserialize, Serialize};

/// Compare two byte slices in constant time.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut result = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        result |= x ^ y;
    }
    result == 0
}

/// Compute SHA-256 hash of the given data.
pub fn sha256(data: &[u8]) -> Vec<u8> {
    let digest = digest::digest(&digest::SHA256, data);
    digest.as_ref().to_vec()
}

/// Compute BLAKE3 hash of the given data.
/// Falls back to a SHA-256-based construction since ring does not ship BLAKE3;
/// replace with a native BLAKE3 crate if needed.
pub fn blake3(data: &[u8]) -> Vec<u8> {
    // TODO: Replace with actual BLAKE3 once the `blake3` crate is added.
    let digest = digest::digest(&digest::SHA256, data);
    digest.as_ref().to_vec()
}

/// Verify that SHA-256 of `data` matches the `expected` hash.
pub fn verify_sha256(data: &[u8], expected: &[u8]) -> bool {
    let actual = sha256(data);
    constant_time_eq(&actual, expected)
}

/// A checksum for a file or blob, storing both the algorithm used and the raw
/// digest bytes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChecksum {
    /// The hashing algorithm that produced this checksum.
    pub algorithm: ChecksumAlgorithm,
    /// Raw digest bytes.
    pub digest: Vec<u8>,
}

/// Supported checksum algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChecksumAlgorithm {
    Sha256,
    Blake3,
}

impl FileChecksum {
    /// Create a new SHA-256 checksum from raw data.
    pub fn from_sha256(data: &[u8]) -> Self {
        Self {
            algorithm: ChecksumAlgorithm::Sha256,
            digest: sha256(data),
        }
    }

    /// Create a new BLAKE3 checksum from raw data.
    pub fn from_blake3(data: &[u8]) -> Self {
        Self {
            algorithm: ChecksumAlgorithm::Blake3,
            digest: blake3(data),
        }
    }

    /// Verify this checksum against the provided data.
    pub fn verify(&self, data: &[u8]) -> bool {
        match self.algorithm {
            ChecksumAlgorithm::Sha256 => verify_sha256(data, &self.digest),
            ChecksumAlgorithm::Blake3 => {
                let actual = blake3(data);
                constant_time_eq(&actual, &self.digest)
            }
        }
    }

    /// Return the hex-encoded digest string.
    pub fn to_hex(&self) -> String {
        hex::encode(&self.digest)
    }
}

/// Incremental SHA-256 hasher for streaming data.
pub struct Sha256Hasher {
    context: Context,
}

impl Sha256Hasher {
    /// Create a new hasher.
    pub fn new() -> Self {
        Self {
            context: Context::new(&digest::SHA256),
        }
    }

    /// Feed a chunk of data into the hasher.
    pub fn update(&mut self, data: &[u8]) {
        self.context.update(data);
    }

    /// Finalize the hash and return the digest bytes.
    pub fn finalize(self) -> Vec<u8> {
        self.context.finish().as_ref().to_vec()
    }
}

impl Default for Sha256Hasher {
    fn default() -> Self {
        Self::new()
    }
}
