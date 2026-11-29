/// Default minimum dwell time in milliseconds between presentation cadence transitions to prevent oscillation.
pub const FALLBACK_DEFAULT_MIN_DWELL_MS: u64 = 1_500;

/// Default consecutive frame-budget overruns required before stepping down presentation cadence.
pub const FALLBACK_DEFAULT_OVERRUN_STREAK: u32 = 30;

/// Default consecutive under-budget frames required before stepping presentation cadence back up.
pub const FALLBACK_DEFAULT_RECOVERY_STREAK: u32 = 120;

/// Default fraction of the next higher cadence tier's frame budget required to safely step cadence upward.
pub const FALLBACK_DEFAULT_RECOVERY_RATIO: f32 = 0.72;

/// Default maximum bounded GPU recovery attempts before cleanly switching to the full CPU reference backend.
pub const FALLBACK_MAX_RECOVERY_ATTEMPTS: u32 = 2;

/// Ordered display-compatible presentation cadence tiers in Hertz (highest to lowest, 480Hz down to 30Hz).
pub const FALLBACK_CADENCE_TIERS_HZ: [f32; 9] =
    [480.0, 360.0, 240.0, 180.0, 144.0, 120.0, 90.0, 60.0, 30.0];

/// Cache retention fraction applied under moderate memory pressure or transient frame overruns.
pub(crate) const FALLBACK_MODERATE_RETAIN_RATIO: f32 = 0.50;

/// Cache retention fraction applied under critical memory pressure (prefetch disabled, cold tiles evicted).
pub(crate) const FALLBACK_CRITICAL_RETAIN_RATIO: f32 = 0.25;
