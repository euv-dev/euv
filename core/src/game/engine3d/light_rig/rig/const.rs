/// Maximum number of Cascaded Shadow Map slices supported by `CsmCascadeSplits`.
pub const CSM_MAX_CASCADES: usize = 4;

/// Default horizontal cluster tile count for `ForwardPlusLightGrid`.
pub const FORWARD_PLUS_DEFAULT_NX: usize = 16;

/// Default vertical cluster tile count for `ForwardPlusLightGrid`.
pub const FORWARD_PLUS_DEFAULT_NY: usize = 9;

/// Default exponential depth slice count for `ForwardPlusLightGrid`.
pub const FORWARD_PLUS_DEFAULT_NZ: usize = 24;

/// Default maximum local lights stored per frustum cluster in `ForwardPlusLightGrid`.
pub const FORWARD_PLUS_DEFAULT_MAX_LIGHTS_PER_CLUSTER: usize = 32;

/// Default maximum local lights tracked per frame by `ForwardPlusLightGrid`.
pub const FORWARD_PLUS_DEFAULT_MAX_LOCAL_LIGHTS: usize = 512;

/// Minimum supported color temperature in Kelvin for Planckian RGB conversion.
pub(crate) const KELVIN_MIN: f32 = 1_000.0;

/// Maximum supported color temperature in Kelvin for Planckian RGB conversion.
pub(crate) const KELVIN_MAX: f32 = 40_000.0;

/// Minimum physical light source radius in meters stabilizing inverse-square falloff.
pub(crate) const MIN_SOURCE_RADIUS: f32 = 0.01;

/// Default QMC sample count for `EmissiveMeshLight3D` direct lighting evaluation.
pub(crate) const EMISSIVE_DEFAULT_SAMPLES: u32 = 16;
