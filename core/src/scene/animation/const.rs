/// Maximum internal physics substep duration in seconds (`2ms` / 500Hz) guaranteeing unconditional spring stability.
pub(crate) const SPRING_MAX_SUBSTEP_SECS: f32 = 0.002;

/// Maximum clamped frame delta accepted by spring and keyframe integrators in seconds.
pub(crate) const SPRING_MAX_DT_SECS: f32 = 0.1;

/// Encoded atomic value for `ReducedMotion::System`.
pub(crate) const REDUCED_MOTION_SYSTEM: u8 = 0;

/// Encoded atomic value for `ReducedMotion::Enabled`.
pub(crate) const REDUCED_MOTION_ENABLED: u8 = 1;

/// Encoded atomic value for `ReducedMotion::Disabled`.
pub(crate) const REDUCED_MOTION_DISABLED: u8 = 2;

/// Minimum layout displacement in logical pixels required for `FlipSnapshot::play` to launch an invert-play transition.
pub(crate) const FLIP_MIN_DELTA_PX: f32 = 0.5;
