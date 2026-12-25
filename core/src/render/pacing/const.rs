/// Default consecutive static frames tolerated before dropping cadence to `0 Hz` (zero timer wakeups).
pub const PACING_DEFAULT_IDLE_THRESHOLD_FRAMES: u32 = 6;

/// Default activity boost duration in milliseconds after pointer, keyboard, scroll, or animation input.
pub const PACING_DEFAULT_BOOST_WINDOW_MS: u64 = 250;

/// Consecutive frame budget overruns before stepping down one refresh-rate tier to eliminate stutter.
pub const PACING_OVERRUN_STEP_DOWN_COUNT: u32 = 4;

/// Consecutive fast frames below 65% of the next higher tier budget required to promote refresh rate back up.
pub const PACING_HEADROOM_STEP_UP_COUNT: u32 = 16;

/// EWMA alpha factor (`0.25`) smoothing per-frame rasterization time in microseconds.
pub(crate) const PACING_EWMA_ALPHA_NUM: u64 = 1;

/// EWMA denominator (`4`) corresponding to `0.25` weight for incoming frame times.
pub(crate) const PACING_EWMA_ALPHA_DEN: u64 = 4;

/// Maximum refresh rate permitted when OS low-power / battery-saver mode is active (`60 Hz`).
pub(crate) const PACING_LOW_POWER_MAX_HZ: u32 = 60;
