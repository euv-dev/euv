/// Default minimum TSR internal resolution scale factor (`50%` per axis = `4x` pixel reduction).
pub const TSR_MIN_SCALE: f32 = 0.50;

/// Default maximum TSR internal resolution scale factor (`100%` native).
pub const TSR_MAX_SCALE: f32 = 1.00;

/// Default UE5 TSR RCAS sharpening strength in `[0.0, 0.5]`.
pub const TSR_DEFAULT_SHARPNESS: f32 = 0.24;

/// Default consecutive under-budget frames required before the frame governor steps quality back up (prevents oscillation).
pub const GOVERNOR_DEFAULT_HYSTERESIS_FRAMES: u32 = 12;

/// Resolution quantization quantum (`2%`) avoiding constant framebuffer churn during dynamic resolution scaling.
pub(crate) const GOVERNOR_SCALE_QUANTUM: f32 = 0.02;

/// Relative depth discrepancy threshold triggering TSR disocclusion history rejection (`16%`).
pub(crate) const TSR_DISOCCLUSION_REL_DEPTH: f32 = 0.16;

/// Steady-state TSR temporal history blend weight when motion and disocclusion are minimal.
pub(crate) const TSR_BASE_HISTORY_WEIGHT: f32 = 0.76;

/// Reduced TSR temporal history blend weight under rapid camera or object screen motion.
pub(crate) const TSR_MOTION_HISTORY_WEIGHT: f32 = 0.44;

/// Parallel row-band grain for TSR temporal reconstruction passes.
pub(crate) const TSR_PARALLEL_ROW_GRAIN: usize = 16;
