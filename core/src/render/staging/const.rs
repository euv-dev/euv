/// Maximum GPU upload payload allowed in a single frame (`4 MiB`).
pub const GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME: usize = 4 * 1024 * 1024;

/// Maximum CPU time allowed for GPU staging uploads in a single frame (`1.5 ms`).
pub const GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME: u64 = 1_500;

/// Number of fence-gated staging ring slots in the triple-buffered upload belt.
pub const GPU_UPLOAD_BELT_RING_SLOTS: usize = 3;

/// Default per-slot staging ring capacity in bytes (`4 MiB`).
pub const GPU_UPLOAD_BELT_RING_SLOT_BYTES: usize = 4 * 1024 * 1024;

/// Estimated minimum CPU staging cost divisor (`64 KiB` per microsecond unit when clock resolution is coarse).
pub(crate) const GPU_UPLOAD_BELT_BYTES_PER_US_FLOOR: usize = 65_536;
