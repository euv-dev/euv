use super::*;

/// Paint-only opacity and 2D transform transition animated per frame without re-running layout.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct NodeTransition {
    /// Target retained scene node being animated.
    #[get(type(copy))]
    pub(crate) node: NodeId,
    /// Elapsed animation time in seconds.
    #[get(type(copy))]
    pub(crate) elapsed: f32,
    /// Optional delay in seconds before interpolation starts (holds `from_*` values).
    #[get(type(copy))]
    pub(crate) delay: f32,
    /// Total transition duration in seconds.
    #[get(type(copy))]
    pub(crate) duration: f32,
    /// Timing curve evaluated over normalized progress `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) easing: Easing,
    /// Initial opacity value at `t = 0.0`.
    #[get(type(copy))]
    pub(crate) from_opacity: f32,
    /// Target opacity value at `t = 1.0`.
    #[get(type(copy))]
    pub(crate) to_opacity: f32,
    /// Initial horizontal translation offset in logical pixels.
    #[get(type(copy))]
    pub(crate) from_tx: f32,
    /// Target horizontal translation offset in logical pixels.
    #[get(type(copy))]
    pub(crate) to_tx: f32,
    /// Initial vertical translation offset in logical pixels.
    #[get(type(copy))]
    pub(crate) from_ty: f32,
    /// Target vertical translation offset in logical pixels.
    #[get(type(copy))]
    pub(crate) to_ty: f32,
    /// Initial uniform scale factor.
    #[get(type(copy))]
    pub(crate) from_scale: f32,
    /// Target uniform scale factor.
    #[get(type(copy))]
    pub(crate) to_scale: f32,
    /// When `true`, sets `Display::None` on `node` once the exit animation completes.
    #[get(type(copy))]
    pub(crate) hide_on_complete: bool,
}

/// Physical parameters of a damped harmonic oscillator driving `SpringState`.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct SpringConfig {
    /// Hookean spring stiffness constant (`k > 0`).
    #[get(type(copy))]
    pub(crate) stiffness: f32,
    /// Viscous damping coefficient (`c > 0`).
    #[get(type(copy))]
    pub(crate) damping: f32,
    /// Oscillator mass (`m > 0`).
    #[get(type(copy))]
    pub(crate) mass: f32,
    /// Position epsilon below which the spring snaps to rest.
    #[get(type(copy))]
    pub(crate) rest_delta: f32,
    /// Velocity epsilon below which the spring snaps to rest.
    #[get(type(copy))]
    pub(crate) rest_velocity: f32,
}

/// Velocity-preserving damped harmonic spring state supporting smooth mid-flight retargeting across 60–480Hz.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct SpringState {
    /// Current animated scalar position.
    #[get(type(copy))]
    pub(crate) value: f32,
    /// Target equilibrium scalar value.
    #[get(type(copy))]
    pub(crate) target: f32,
    /// Instantaneous velocity in units per second (preserved across `retarget`).
    #[get(type(copy))]
    pub(crate) velocity: f32,
    /// Oscillator physical parameters.
    #[get(type(copy))]
    pub(crate) config: SpringConfig,
}

/// Single normalized control point inside a multi-stop `KeyframeTrack`.
#[derive(Clone, Copy, Data, Debug, New, PartialEq)]
pub struct KeyframeStop {
    /// Normalized timeline offset clamped into `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) offset: f32,
    /// Scalar value emitted at `offset`.
    #[get(type(copy))]
    pub(crate) value: f32,
    /// Easing curve applied across the segment leading into the next stop.
    #[get(type(copy))]
    pub(crate) easing: Easing,
}

/// Multi-stop eased keyframe animation track supporting one-shot, looping, and ping-pong playback.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct KeyframeTrack {
    /// Monotonically ordered keyframe stops sorted by `offset`.
    pub(crate) stops: Vec<KeyframeStop>,
    /// Single-cycle playback duration in seconds (`>= 0.001`).
    #[get(type(copy))]
    pub(crate) duration: f32,
    /// Repetition behavior when `elapsed` exceeds `duration`.
    #[get(type(copy))]
    pub(crate) repeat: KeyframeRepeat,
    /// Accumulated playback time in seconds.
    #[get(type(copy))]
    pub(crate) elapsed: f32,
}

/// Pre-layout node geometry snapshot powering zero-relayout First-Last-Invert-Play (FLIP) transitions.
#[derive(Clone, Debug, Default, Getter, PartialEq)]
pub struct FlipSnapshot {
    /// Captured `(NodeId, Rect)` pre-layout positions.
    pub(crate) entries: Vec<(NodeId, Rect)>,
}
