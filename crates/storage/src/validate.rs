use serde::{Deserialize, Serialize};

/// Maximum allowed file size in bytes (50 MB).
pub const MAX_FILE_SIZE: u64 = 50 * 1024 * 1024;

/// The result of validating a file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileValidationResult {
    /// Whether the file passed all validation checks.
    pub is_valid: bool,
    /// The detected MIME type (based on magic bytes).
    pub detected_mime_type: Option<String>,
    /// The claimed MIME type (from the Content-Type header).
    pub claimed_mime_type: Option<String>,
    /// The file extension.
    pub extension: Option<String>,
    /// The file size in bytes.
    pub size_bytes: u64,
    /// List of validation errors, if any.
    pub errors: Vec<String>,
}

impl FileValidationResult {
    /// Create a successful validation result.
    pub fn valid(
        detected_mime_type: String,
        claimed_mime_type: String,
        extension: String,
        size_bytes: u64,
    ) -> Self {
        Self {
            is_valid: true,
            detected_mime_type: Some(detected_mime_type),
            claimed_mime_type: Some(claimed_mime_type),
            extension: Some(extension),
            size_bytes,
            errors: Vec::new(),
        }
    }

    /// Create a failed validation result with the given errors.
    pub fn invalid(errors: Vec<String>) -> Self {
        Self {
            is_valid: false,
            detected_mime_type: None,
            claimed_mime_type: None,
            extension: None,
            size_bytes: 0,
            errors,
        }
    }
}

/// Whitelist of allowed MIME types.
const ALLOWED_MIME_TYPES: &[&str] = &[
    "application/pdf",
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/svg+xml",
    "text/plain",
    "text/csv",
    "application/json",
    "application/zip",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.ms-excel",
    "application/vnd.openxmlformats-officedocument.presentationml.presentation",
];

/// Whitelist of allowed file extensions (lowercase, without dot).
const ALLOWED_EXTENSIONS: &[&str] = &[
    "pdf", "png", "jpg", "jpeg", "gif", "webp", "svg", "txt", "csv", "json", "zip", "xlsx", "docx",
    "xls", "pptx", "doc", "ppt",
];

/// Known magic byte signatures for MIME type detection.
struct MagicSignature {
    /// The offset where the signature starts.
    offset: usize,
    /// The expected bytes at that offset.
    bytes: &'static [u8],
    /// The MIME type this signature indicates.
    mime_type: &'static str,
}

const MAGIC_SIGNATURES: &[MagicSignature] = &[
    MagicSignature {
        offset: 0,
        bytes: b"%PDF",
        mime_type: "application/pdf",
    },
    MagicSignature {
        offset: 0,
        bytes: b"\x89PNG",
        mime_type: "image/png",
    },
    MagicSignature {
        offset: 0,
        bytes: b"\xFF\xD8\xFF",
        mime_type: "image/jpeg",
    },
    MagicSignature {
        offset: 0,
        bytes: b"GIF87a",
        mime_type: "image/gif",
    },
    MagicSignature {
        offset: 0,
        bytes: b"GIF89a",
        mime_type: "image/gif",
    },
    MagicSignature {
        offset: 0,
        bytes: b"RIFF",
        mime_type: "image/webp",
    },
    MagicSignature {
        offset: 0,
        bytes: b"PK\x03\x04",
        mime_type: "application/zip",
    },
];

/// Validate the MIME type of a file by checking its magic bytes.
///
/// Returns the detected MIME type if a known signature is found.
pub fn validate_mime_type(data: &[u8]) -> Option<String> {
    for sig in MAGIC_SIGNATURES {
        if data.len() > sig.offset + sig.bytes.len() {
            if &data[sig.offset..sig.offset + sig.bytes.len()] == sig.bytes {
                return Some(sig.mime_type.to_string());
            }
        }
    }
    None
}

/// Validate a file extension against the whitelist.
///
/// Returns `true` if the extension is allowed.
pub fn validate_file_extension(extension: &str) -> bool {
    let ext_lower = extension.trim_start_matches('.').to_lowercase();
    ALLOWED_EXTENSIONS.contains(&ext_lower.as_str())
}

/// Validate a file's MIME type against the whitelist.
///
/// Returns `true` if the MIME type is allowed.
pub fn is_mime_type_allowed(mime_type: &str) -> bool {
    ALLOWED_MIME_TYPES.contains(&mime_type)
}
