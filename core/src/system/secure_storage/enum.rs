/// Structured error returned by encrypted `SecureStorage` operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SecureStorageError {
    /// Caller supplied an empty or whitespace-only secret key name.
    EmptyKey,
    /// Serialized envelope header, version, or length was malformed.
    InvalidEnvelope,
    /// Constant-time HMAC-SHA256 authentication tag verification failed (tampering or wrong key).
    AuthenticationFailed,
    /// Underlying filesystem read or write failed on native targets.
    IoError(String),
}
