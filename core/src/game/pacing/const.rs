/// Default maximum number of in-flight frames allowed before applying pacing backpressure.
pub const PACING_DEFAULT_MAX_IN_FLIGHT: u32 = 2;
/// Default display refresh rate in Hz when no platform display mode has been reported yet.
pub const PACING_DEFAULT_DISPLAY_HZ: f32 = 120.0;
/// Minimum clamped display refresh rate in Hz.
pub const PACING_MIN_DISPLAY_HZ: f32 = 24.0;
/// Maximum clamped display refresh rate in Hz (supports 240Hz / 360Hz / 480Hz / 540Hz+ hardware displays).
pub const PACING_MAX_DISPLAY_HZ: f32 = 1000.0;
/// Upper bound on a single VSync simulation delta in seconds to guard against debugger or suspend stalls.
pub const PACING_MAX_FRAME_DT_SECS: f32 = 0.25;
/// Default fixed simulation step duration in nanoseconds (`60Hz` = `16_666_667 ns`) used for `sim_dt_ns <= 2 * fixed_step_ns` clamping.
pub const PACING_DEFAULT_FIXED_STEP_NS: u64 = 16_666_667;

/// Minimum allowed fixed simulation step duration in nanoseconds (`1000Hz`).
pub(crate) const PACING_MIN_FIXED_STEP_NS: u64 = 1_000_000;
/// Maximum multiplier of `fixed_step_ns` permitted per VSync simulation step (`<= 2 * fixed_step_ns`).
pub(crate) const PACING_MAX_SIM_DT_MULT: u64 = 2;
/// Maximum clamped frame delta in nanoseconds matching `PACING_MAX_FRAME_DT_SECS`.
pub(crate) const PACING_MAX_FRAME_DT_NS: u64 = 250_000_000;
/// Nanoseconds per second used for monotonic VSync timestamp arithmetic.
pub(crate) const NS_PER_SEC_F64: f64 = 1_000_000_000.0;
