/// Maximum GPU upload payload allowed in a single frame (`4 MiB`).
pub const GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME: usize = 4 * 1024 * 1024;

/// Maximum CPU time allowed for GPU staging uploads in a single frame (`1.5 ms`).
pub const GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME: u64 = 1_500;
