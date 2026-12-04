/// Default decoded asset RAM ceiling (`256 MiB`).
pub const ASSET_STREAM_DEFAULT_RAM_BUDGET_BYTES: usize = 256 * 1024 * 1024;

/// Default resident GPU VRAM ceiling (`128 MiB`).
pub const ASSET_STREAM_DEFAULT_VRAM_BUDGET_BYTES: usize = 128 * 1024 * 1024;

/// Default cooperative main-thread decode ceiling per frame (`1.5 ms`).
pub const ASSET_STREAM_DEFAULT_MAX_DECODE_US: u64 = 1_500;
