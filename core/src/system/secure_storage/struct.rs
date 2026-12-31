use super::*;

/// Single authenticated ciphertext record stored inside `SecureStorage`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct SecureStorageEntry {
    /// Unique 96-bit ChaCha20 nonce for this entry.
    #[get(type(copy))]
    pub(crate) nonce: [u8; 12],
    /// ChaCha20-encrypted payload bytes.
    pub(crate) ciphertext: Vec<u8>,
    /// Encrypt-then-MAC HMAC-SHA256 authentication tag over header, nonce, AAD, and ciphertext.
    #[get(type(copy))]
    pub(crate) tag: [u8; 32],
    /// Logical timestamp in milliseconds when the entry was last updated.
    #[get(type(copy))]
    pub(crate) updated_ms: u64,
}

/// Time-bounded plaintext cache entry accelerating repeated reads without re-decrypting.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SecureCacheRecord {
    /// Cached decrypted bytes zeroed on eviction or `zeroize_cache`.
    pub(crate) plaintext: Vec<u8>,
    /// Exclusive expiration timestamp in milliseconds.
    pub(crate) expires_at_ms: u64,
}

/// Snapshot of `SecureStorage` occupancy and TTL cache hit/miss telemetry.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct SecureStorageStats {
    /// Total encrypted entries stored in the vault.
    #[get(type(copy))]
    pub(crate) entry_count: usize,
    /// Currently resident TTL plaintext cache entries.
    #[get(type(copy))]
    pub(crate) cached_entries: usize,
    /// Cumulative plaintext cache hits avoiding decryption.
    #[get(type(copy))]
    pub(crate) cache_hits: u64,
    /// Cumulative cache misses requiring verified ChaCha20 + HMAC-SHA256 decryption.
    #[get(type(copy))]
    pub(crate) cache_misses: u64,
    /// Active TTL duration in milliseconds.
    #[get(type(copy))]
    pub(crate) ttl_ms: u64,
}

/// Cross-platform Encrypt-then-MAC (`ChaCha20` + `HMAC-SHA256`) credential vault with TTL read cache and OS keychain bridge.
#[derive(Clone, Data, Debug)]
pub struct SecureStorage {
    /// Application or domain namespace bound into key derivation and AAD.
    pub(crate) namespace: String,
    /// Derived 256-bit ChaCha20 encryption subkey.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) enc_key: [u8; 32],
    /// Derived 256-bit HMAC-SHA256 authentication subkey.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) mac_key: [u8; 32],
    /// Plaintext read cache TTL in milliseconds (`0` disables caching).
    #[get(type(copy))]
    pub(crate) ttl_ms: u64,
    /// Monotonic counter mixed into deterministic unique per-write nonces.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) nonce_counter: u64,
    /// Ordered encrypted entries keyed by logical credential name.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) entries: BTreeMap<String, SecureStorageEntry>,
    /// Bounded TTL plaintext cache preventing hot-path decryption jitter.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cache: HashMap<String, SecureCacheRecord>,
    /// Cumulative TTL cache hits.
    #[get(type(copy))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cache_hits: u64,
    /// Cumulative TTL cache misses.
    #[get(type(copy))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cache_misses: u64,
    /// Whether the most recent OS keychain dispatch was accepted by an active native OS bridge.
    #[get(type(copy))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) os_backed: bool,
}
