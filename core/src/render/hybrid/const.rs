/// Maximum viewport coverage fraction (`35%`) for which sparse CPU-effect tiles + GPU compositing can yield net positive gain.
pub const HYBRID_MAX_SPARSE_COVERAGE_RATIO: f64 = 0.35;
/// Minimum composite overhead in milliseconds assumed when uploading and compositing sparse CPU tiles onto the GPU.
pub const HYBRID_MIN_COMPOSITE_OVERHEAD_MS: f64 = 0.05;
/// Default RGBA8 bytes per pixel used for tight sparse-tile upload accounting.
pub const HYBRID_RGBA8_BYTES_PER_PIXEL: usize = 4;
