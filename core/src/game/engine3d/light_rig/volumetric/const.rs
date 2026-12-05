/// Default horizontal froxel resolution for `VolumetricFogVolume3D`.
pub const VOLUMETRIC_DEFAULT_FROXEL_NX: usize = 16;

/// Default vertical froxel resolution for `VolumetricFogVolume3D`.
pub const VOLUMETRIC_DEFAULT_FROXEL_NY: usize = 9;

/// Default depth froxel slice count for `VolumetricFogVolume3D`.
pub const VOLUMETRIC_DEFAULT_FROXEL_NZ: usize = 32;

/// Maximum Mie anisotropy `|g|` preventing denominator singularity in Henyey-Greenstein phase evaluation.
pub(crate) const VOLUMETRIC_MAX_ANISOTROPY: f32 = 0.95;

/// Minimum extinction threshold below which analytical step integration reduces to linear scattering.
pub(crate) const VOLUMETRIC_MIN_EXTINCTION: f32 = 1.0e-6;
