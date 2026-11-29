/// Default maximum pending route pre-warm tasks allowed in queue.
pub const PREWARM_DEFAULT_MAX_TASKS: usize = 32;

/// Default maximum resident memory bytes retained for pre-warmed route artifacts (8 MiB).
pub const PREWARM_DEFAULT_MAX_MEMORY_BYTES: usize = 8 * 1024 * 1024;

/// Default maximum per-frame upload/decode bytes executed by `RoutePrewarmer::step_budgeted` (1 MiB).
pub const PREWARM_DEFAULT_MAX_UPLOAD_PER_FRAME: usize = 1024 * 1024;

/// Default per-frame time budget in microseconds reserved for speculative post-Frame-1 idle route pre-warming (0.5 ms).
pub const PREWARM_DEFAULT_STEP_BUDGET_US: u64 = 500;

/// OS thread name assigned to off-main-thread `BackgroundTask` workers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREWARM_BG_THREAD_NAME: &str = "euv-bg-task";
