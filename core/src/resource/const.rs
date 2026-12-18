/// Idle bitmask value for [`ResourceActivityFlag`] when no background media or asset work is running.
pub const RESOURCE_ACTIVITY_IDLE: u8 = 0;

/// Bitmask flag indicating background asset or file loading is active.
pub const RESOURCE_ACTIVITY_LOADING: u8 = 1 << 0;

/// Bitmask flag indicating audio or media playback is active off the UI thread.
pub const RESOURCE_ACTIVITY_PLAYING: u8 = 1 << 1;

/// Bitmask flag indicating microphone or media capture is active off the UI thread.
pub const RESOURCE_ACTIVITY_RECORDING: u8 = 1 << 2;

/// Bitmask flag indicating off-thread neural/media decoding or synthesis is active.
pub const RESOURCE_ACTIVITY_DECODING: u8 = 1 << 3;

/// Default frame-loop polling interval in milliseconds for calm background status checks (avoids 120Hz/240Hz hot polling).
pub const RESOURCE_DEFAULT_POLL_INTERVAL_MS: u64 = 120;

/// Default maximum microsecond UI-thread budget per frame spent committing queued background resource completions.
pub const RESOURCE_DEFAULT_FRAME_COMMIT_BUDGET_US: u64 = 1500;

/// Default maximum background resource completions drained per UI frame before deferring to the next vsync.
pub const RESOURCE_DEFAULT_MAX_EVENTS_PER_FRAME: usize = 32;

/// Maximum background worker threads spawned by [`ResourceIsolationPool`] so physical cores remain free for the UI render pipeline.
pub const RESOURCE_ISOLATION_MAX_WORKERS: usize = 4;

/// Maximum park interval in milliseconds while idle resource workers await a wake notification.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const RESOURCE_WORKER_PARK_TIMEOUT_MS: u64 = 250;

/// Apple Darwin `QOS_CLASS_UTILITY` value for media/resource workers below UI interactive priority.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const DARWIN_QOS_CLASS_UTILITY: u32 = 0x11;

/// Apple Darwin `QOS_CLASS_BACKGROUND` value for bulk background indexing and disk scans.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const DARWIN_QOS_CLASS_BACKGROUND: u32 = 0x09;

/// Windows `THREAD_PRIORITY_BELOW_NORMAL` priority level for isolated media/resource workers.
#[cfg(windows)]
pub(crate) const WIN32_THREAD_PRIORITY_BELOW_NORMAL: i32 = -1;

/// Windows `THREAD_PRIORITY_LOWEST` priority level for bulk background indexing and disk scans.
#[cfg(windows)]
pub(crate) const WIN32_THREAD_PRIORITY_LOWEST: i32 = -2;

/// POSIX `PRIO_PROCESS` selector passed to `setpriority` (adjusts the calling NPTL thread on Linux and Android).
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const POSIX_PRIO_PROCESS: i32 = 0;

/// POSIX nice increment applied to media and interactive resource workers on Linux and Android.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const POSIX_NICE_MEDIA: i32 = 4;

/// POSIX nice increment applied to bulk background resource workers on Linux and Android.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const POSIX_NICE_BACKGROUND: i32 = 10;
