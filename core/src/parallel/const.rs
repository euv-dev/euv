/// Maximum total execution threads (caller plus background workers) managed by `EngineWorkerPool`.
pub const ENGINE_WORKER_MAX_THREADS: usize = 16;

/// Active adaptive spin-loop iterations executed by worker threads during animation, scrolling, or bulk layout.
pub const ENGINE_WORKER_SPIN_LIMIT_ACTIVE: u32 = 3_072;

/// Idle spin-loop iterations executed by worker threads when the frame loop is quiescent (`0` = immediate park).
pub const ENGINE_WORKER_SPIN_LIMIT_IDLE: u32 = 0;

/// Active spin-loop iterations executed by the calling thread waiting for worker completion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_CALLER_SPIN_LIMIT_ACTIVE: u32 = 3_072;

/// Idle spin-loop iterations executed by the calling thread before polling worker completion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_CALLER_SPIN_LIMIT_IDLE: u32 = 64;
/// Top bit of the completion word; the bounded worker count occupies only low bits.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_DISPATCH_WAITER: usize = 1_usize << (usize::BITS - 1);
/// Microsecond sleep between atomic worker wake-generation and completion polls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_POOL_POLL_INTERVAL_US: u64 = 50;
/// Maximum microsecond park interval for an idle worker before it rechecks dispatch state.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_WORKER_PARK_TIMEOUT_US: u64 = 100_000;

/// Atomic lifecycle value indicating the process-wide `EngineWorkerPool` has not been requested.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_POOL_UNINITIALIZED: usize = 0;

/// Atomic lifecycle value indicating the process-wide `EngineWorkerPool` is initializing asynchronously.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_POOL_SPAWNING: usize = 1;

/// Atomic lifecycle value indicating the process-wide `EngineWorkerPool` is warm and ready for dispatch.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_POOL_READY: usize = 2;

/// Thread name prefix assigned to persistent engine worker pool threads.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_WORKER_THREAD_PREFIX: &str = "euv-worker";

/// Thread name assigned to the one-shot asynchronous pool initializer thread.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE_POOL_INIT_THREAD_NAME: &str = "euv-worker-init";
