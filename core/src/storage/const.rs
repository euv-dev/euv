/// Default key-value store namespace when the caller supplies an empty namespace string.
pub const KV_STORE_DEFAULT_NAMESPACE: &str = "default";

/// Subdirectory inside the platform user-data directory used by native `KeyValueStore::platform_default`.
pub const KV_STORE_DIR_NAME: &str = "euv-storage";

/// Prefix applied to browser `window.localStorage` keys for namespace isolation.
pub const KV_STORE_WEB_PREFIX: &str = "euv_kv";

/// File extension used for atomic JSON key-value store persistence on native platforms.
pub(crate) const KV_STORE_FILE_EXT: &str = "json";

#[cfg(not(target_arch = "wasm32"))]
/// Temporary file suffix used during atomic write-and-rename persistence on native platforms.
pub(crate) const KV_STORE_TMP_SUFFIX: &str = ".tmp";
