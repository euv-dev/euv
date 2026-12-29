use super::*;

/// Optional process-wide custom HTTPS transport callback registered by mobile hosts, downstream apps, or tests.
pub(crate) static EXTERNAL_RELEASE_HTTP_HANDLER: RwLock<Option<ReleaseHttpHandler>> =
    RwLock::const_new(None);

/// Optional runtime host `ReleaseTarget` override installed inside `guest-wasm` from `GuestHostInit`.
pub(crate) static GUEST_HOST_TARGET_OVERRIDE: RwLock<Option<ReleaseTarget>> =
    RwLock::const_new(None);

/// Monotonic sequence counter guaranteeing unique temporary download filenames across same-millisecond requests.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
pub(crate) static CURL_TEMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Per-destination serialization locks preventing concurrent workers from racing on `<dest>.part` or `<dest>.headers`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static DOWNLOAD_DEST_LOCKS: OnceLock<RwLock<HashMap<PathBuf, Arc<RwLock<()>>>>> =
    OnceLock::new();

/// Process-wide test lock serializing parallel unit tests that install custom `EXTERNAL_RELEASE_HTTP_HANDLER` callbacks.
#[cfg(test)]
pub(crate) static EXTERNAL_HTTP_TEST_LOCK: RwLock<()> = RwLock::const_new(());
