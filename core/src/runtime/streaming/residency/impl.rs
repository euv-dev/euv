use super::*;

/// Default AAA desktop/mobile streaming budget presets for `AssetStreamBudget`.
impl Default for AssetStreamBudget {
    /// Creates an `AssetStreamBudget` initialized with `256 MiB` RAM, `128 MiB` VRAM, and `1.5 ms` / `4 MiB` per-frame caps.
    ///
    /// # Returns
    ///
    /// - `Self` - Default streaming budget configuration.
    fn default() -> Self {
        Self {
            ram_budget_bytes: ASSET_STREAM_DEFAULT_RAM_BUDGET_BYTES,
            vram_budget_bytes: ASSET_STREAM_DEFAULT_VRAM_BUDGET_BYTES,
            max_decode_us_per_frame: ASSET_STREAM_DEFAULT_MAX_DECODE_US,
            max_gpu_upload_bytes_per_frame: GPU_UPLOAD_BELT_MAX_BYTES_PER_FRAME,
            max_gpu_upload_us_per_frame: GPU_UPLOAD_BELT_MAX_TIME_US_PER_FRAME,
        }
    }
}
