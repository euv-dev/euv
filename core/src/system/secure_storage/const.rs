/// Wire format magic header identifying encrypted `SecureStorage` envelopes (`"EUVK"`).
pub const SECURE_STORAGE_MAGIC: [u8; 4] = *b"EUVK";

/// Current wire envelope version for encrypted `SecureStorage` persistence.
pub const SECURE_STORAGE_VERSION: u8 = 1;

/// Default plaintext TTL cache duration in milliseconds (`30` seconds) avoiding repeated decryption on hot reads.
pub const SECURE_STORAGE_DEFAULT_TTL_MS: u64 = 30_000;

/// Iteration count for HMAC-SHA256 passphrase key derivation (`4096` rounds).
pub const SECURE_STORAGE_PBKDF_ROUNDS: u32 = 4_096;

/// RFC 8439 ChaCha20 initial diagonal state constants (`"expand 32-byte k"`).
pub(crate) const CHACHA20_CONSTANTS: [u32; 4] =
    [0x6170_7865, 0x3320_646E, 0x7962_2D32, 0x6B20_6574];

/// SHA-256 HMAC block size in bytes per RFC 2104 (`64` bytes).
pub(crate) const HMAC_SHA256_BLOCK_BYTES: usize = 64;

/// RFC 2104 inner pad byte (`0x36`).
pub(crate) const SECURE_HMAC_IPAD_BYTE: u8 = 0x36;

/// RFC 2104 outer pad byte (`0x5C`).
pub(crate) const SECURE_HMAC_OPAD_BYTE: u8 = 0x5C;

/// Domain separation label for deriving the encryption subkey.
pub(crate) const SECURE_DOMAIN_ENC: &[u8] = b"euv.secure.enc.v1:";

/// Domain separation label for deriving the authentication subkey.
pub(crate) const SECURE_DOMAIN_MAC: &[u8] = b"euv.secure.mac.v1:";

/// Domain separation label for deriving per-entry nonces.
pub(crate) const SECURE_DOMAIN_NONCE: &[u8] = b"euv.secure.nonce.v1:";

/// Domain separation label for passphrase key stretching.
pub(crate) const SECURE_DOMAIN_KDF: &[u8] = b"euv.secure.kdf.v1:";

/// Error text when a `SecureStorage` key is empty.
pub(crate) const ERR_SECURE_EMPTY_KEY: &str = "secure storage key must not be empty";

/// Error text when an encrypted envelope is truncated or has an invalid header.
pub(crate) const ERR_SECURE_INVALID_ENVELOPE: &str = "invalid or truncated secure storage envelope";

/// Error text when HMAC-SHA256 authentication tag verification fails.
pub(crate) const ERR_SECURE_AUTH_FAILED: &str = "secure storage authentication tag mismatch";

/// Native action verb indicating a keychain entry update.
pub(crate) const KEYCHAIN_VERB_SET: &str = "set";

/// Native action verb indicating a keychain entry removal.
pub(crate) const KEYCHAIN_VERB_DELETE: &str = "delete";
