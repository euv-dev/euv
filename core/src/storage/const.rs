/// Default key-value store namespace when the caller supplies an empty namespace string.
pub const KV_STORE_DEFAULT_NAMESPACE: &str = "default";

/// Subdirectory inside the platform user-data directory used by native `KeyValueStore::platform_default`.
pub const KV_STORE_DIR_NAME: &str = "euv-storage";

/// Prefix applied to browser `window.localStorage` keys for namespace isolation.
pub const KV_STORE_WEB_PREFIX: &str = "euv_kv";

/// File extension used for atomic JSON key-value store persistence on native platforms.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_STORE_FILE_EXT: &str = "json";

/// Canonical binary opcode for guest host storage `GET` operations (matches `APP_GUEST_STORAGE_OP_GET`).
#[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const KV_GUEST_STORAGE_OP_GET: u8 = 1;

/// Canonical binary opcode for guest host storage `SET` operations (matches `APP_GUEST_STORAGE_OP_SET`).
#[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const KV_GUEST_STORAGE_OP_SET: u8 = 2;

/// Canonical binary opcode for guest host storage `REMOVE` operations (matches `APP_GUEST_STORAGE_OP_REMOVE`).
#[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const KV_GUEST_STORAGE_OP_REMOVE: u8 = 3;

/// Canonical binary opcode for guest host storage `CLEAR` operations (matches `APP_GUEST_STORAGE_OP_CLEAR`).
#[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const KV_GUEST_STORAGE_OP_CLEAR: u8 = 4;

/// Environment override for persistent cross-platform `KeyValueStore` data directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_ENV_EUV_DATA_DIR: &str = "EUV_DATA_DIR";

/// Environment variable providing Android app persistent `filesDir` when exported by the host bridge.
#[cfg(target_os = "android")]
pub(crate) const KV_ENV_ANDROID_FILES_DIR: &str = "EUV_ANDROID_FILES_DIR";

/// Environment variable for XDG base user data directory on Unix/Linux.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_ENV_XDG_DATA_HOME: &str = "XDG_DATA_HOME";

/// Environment variable for roaming AppData directory on Windows.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_ENV_APPDATA: &str = "APPDATA";

/// Environment variable for local AppData directory on Windows.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_ENV_LOCALAPPDATA: &str = "LOCALAPPDATA";

/// Environment variable for user home directory on Unix/macOS/iOS/Android.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_ENV_HOME: &str = "HOME";

/// Environment variable for user profile directory on Windows.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_ENV_USERPROFILE: &str = "USERPROFILE";

/// Unix hidden local base directory segment under `HOME`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_UNIX_LOCAL_DIR: &str = ".local";

/// Unix user data share directory segment under `.local/`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_UNIX_SHARE_DIR: &str = "share";

/// Apple Library directory name under `HOME` on macOS and iOS.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const KV_APPLE_LIBRARY_DIR: &str = "Library";

/// Apple Application Support directory name under `Library/` on macOS and iOS.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const KV_APPLE_APP_SUPPORT_DIR: &str = "Application Support";

/// Temporary file suffix used during atomic write-and-rename persistence on native platforms.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const KV_STORE_TMP_SUFFIX: &str = ".tmp";
