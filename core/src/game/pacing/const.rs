/// Default maximum number of in-flight frames allowed before applying pacing backpressure.
pub const PACING_DEFAULT_MAX_IN_FLIGHT: u32 = 2;
/// Minimum clamped display refresh rate in Hz.
pub const PACING_MIN_DISPLAY_HZ: f32 = 24.0;
/// Maximum clamped display refresh rate in Hz (supports 240Hz / 360Hz / 480Hz / 540Hz+ hardware displays).
pub const PACING_MAX_DISPLAY_HZ: f32 = 1000.0;
/// Upper bound on a single VSync simulation delta in seconds to guard against debugger or suspend stalls.
pub const PACING_MAX_FRAME_DT_SECS: f32 = 0.25;
/// Nanoseconds per second used for monotonic VSync timestamp arithmetic.
pub(crate) const NS_PER_SEC_F64: f64 = 1_000_000_000.0;
