use super::*;

/// Short native write block in stereo frames (5 ms at 48 kHz).
pub(crate) const PCM_BLOCK_FRAMES: usize = 240;

/// Idle grace period allowing the device queue to finish the last sound before closing.
pub(crate) const PCM_IDLE_GRACE: Duration = Duration::from_millis(180);

/// Maximum interval without accepting even one frame before replacing a stalled device.
pub(crate) const PCM_WRITE_TIMEOUT: Duration = Duration::from_millis(500);

/// Delay between device probes after an output route change.
pub(crate) const PCM_REOPEN_DELAY: Duration = Duration::from_millis(250);

/// Bound on the blocking explicit native-open API, never used by the game loop.
pub(crate) const PCM_OPEN_TIMEOUT: Duration = Duration::from_secs(2);

/// Maximum number of explicit native opens that may be running or awaiting a late join.
pub(crate) const PCM_STARTUP_LIMIT: usize = 4;

/// Nonblocking backpressure wait used when no stereo frame fits in the device queue.
pub(crate) const PCM_WAIT: Duration = Duration::from_millis(2);

/// Worker name for platform diagnostics.
pub(crate) const PCM_WORKER_NAME: &str = "euv-game-audio";
