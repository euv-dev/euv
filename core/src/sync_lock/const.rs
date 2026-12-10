/// Microsecond backoff pause used while yielding on a contended `tokio::sync::RwLock` inside a `CurrentThread` Tokio runtime.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SAFE_RWLOCK_CURRENT_THREAD_BACKOFF_US: u64 = 50;
/// Maximum contention retries before a synchronous `CurrentThread` acquisition returns `None`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SAFE_RWLOCK_CURRENT_THREAD_MAX_ATTEMPTS: usize = 1024;
