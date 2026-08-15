use std::path::Path;

/// Sanitize a filename by removing dangerous characters and path components.
///
/// This function:
/// - Removes path separators (`/`, `\`)
/// - Removes `..` components
/// - Removes null bytes
/// - Removes leading/trailing whitespace and dots
/// - Limits the filename length
pub fn sanitize_filename(raw: &str) -> String {
    let mut result = raw
        .replace('/', "")
        .replace('\\', "")
        .replace('\0', "")
        .replace("..", "");

    // Remove leading/trailing whitespace and dots.
    result = result.trim().trim_matches('.').to_string();

    // Limit the filename length to 255 characters.
    if result.len() > 255 {
        result = result[..255].to_string();
    }

    // If the result is empty after sanitization, provide a default.
    if result.is_empty() {
        result = "unnamed_file".to_string();
    }

    result
}

/// Validate that a path stays within the cache directory.
///
/// This prevents path traversal attacks by ensuring the canonical path
/// of the resolved file is within the cache root.
pub fn validate_cache_path(cache_dir: &Path, file_path: &Path) -> bool {
    // Resolve the full path.
    let full_path = cache_dir.join(file_path);

    // Check that the path doesn't contain `..` components.
    for component in file_path.components() {
        match component {
            std::path::Component::ParentDir => return false,
            std::path::Component::RootDir => return false,
            _ => {}
        }
    }

    // In a real implementation, we would also canonicalize the path
    // and verify it starts with the cache directory.
    is_path_within_cache_dir(cache_dir, &full_path)
}

/// Check whether a resolved path is within the cache directory.
///
/// This is a defense-in-depth check against path traversal.
pub fn is_path_within_cache_dir(cache_dir: &Path, resolved_path: &Path) -> bool {
    // If both paths exist on disk, compare their canonical forms.
    // For paths that don't exist yet, do a best-effort string comparison.
    if let (Ok(canonical_cache), Ok(canonical_resolved)) =
        (cache_dir.canonicalize(), resolved_path.canonicalize())
    {
        canonical_resolved.starts_with(&canonical_cache)
    } else {
        // Fallback: string-based comparison.
        // This is less reliable but works for paths that don't exist yet.
        let cache_str = cache_dir.to_string_lossy();
        let resolved_str = resolved_path.to_string_lossy();
        resolved_str.starts_with(cache_str.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_filename_removes_path_separators() {
        assert_eq!(sanitize_filename("foo/bar.txt"), "foobar.txt");
        assert_eq!(sanitize_filename("foo\\bar.txt"), "foobar.txt");
    }

    #[test]
    fn test_sanitize_filename_removes_traversal() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "etcpasswd");
    }

    #[test]
    fn test_sanitize_filename_removes_null_bytes() {
        assert_eq!(sanitize_filename("foo\0bar.txt"), "foobar.txt");
    }

    #[test]
    fn test_sanitize_filename_empty_input() {
        assert_eq!(sanitize_filename(""), "unnamed_file");
        assert_eq!(sanitize_filename("..."), "unnamed_file");
    }
}
