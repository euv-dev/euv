use super::*;

/// Static associated API wrappers on `DynamicCrypto`.
impl DynamicCrypto {
    /// Computes the FIPS 180-4 SHA-256 digest of `data`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Arbitrary input byte slice.
    ///
    /// # Returns
    ///
    /// - `[u8; 32]` - Raw 32-byte SHA-256 digest.
    #[must_use]
    pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
        sha256_bytes(data)
    }

    /// Computes the lowercase hexadecimal SHA-256 digest of `data`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Input payload bytes.
    ///
    /// # Returns
    ///
    /// - `String` - 64-character lowercase SHA-256 hex string.
    #[must_use]
    pub fn sha256_hex(data: &[u8]) -> String {
        sha256_hex(data)
    }

    /// Validates whether `candidate` is a canonical 64-character lowercase hexadecimal SHA-256 digest.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate digest string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `candidate` is strictly 64 lowercase hex characters.
    #[must_use]
    pub fn is_valid_sha256_hex(candidate: &str) -> bool {
        is_valid_sha256_hex(candidate)
    }

    /// Compares two byte slices in constant time without short-circuiting on mismatched bytes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Left byte slice.
    /// - `&[u8]` - Right byte slice.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when lengths and every byte match.
    #[must_use]
    pub fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
        constant_time_eq(left, right)
    }
}
