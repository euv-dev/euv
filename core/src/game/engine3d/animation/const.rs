/// Maximum number of skeletal joints uploaded per skin palette to GPU buffers.
pub const SKIN_MAX_BONES: usize = 256;

/// Minimum absolute morph target weight required to trigger sparse shape-key evaluation.
pub(crate) const MORPH_WEIGHT_EPSILON: f32 = 1.0e-5;

/// Minimum bone influence weight included in linear-blend and dual-quaternion skinning.
pub(crate) const SKIN_WEIGHT_EPSILON: f32 = 1.0e-6;

/// Minimum timestamp span preventing division by zero during keyframe interpolation.
pub(crate) const ANIM_MIN_SPAN_SECS: f32 = 1.0e-6;
