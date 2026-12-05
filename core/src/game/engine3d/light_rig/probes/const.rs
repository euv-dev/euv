/// Default base cubemap face resolution in texels for `ReflectionProbe3D`.
pub const REFLECTION_PROBE_DEFAULT_FACE_SIZE: u32 = 16;

/// Default roughness mip chain count for `ReflectionProbe3D`.
pub const REFLECTION_PROBE_DEFAULT_MIP_COUNT: usize = 4;

/// Number of real L2 Spherical Harmonics bands stored per `Sh9Probe3D`.
pub const SH9_BAND_COUNT: usize = 9;

/// Number of faces in a standard 3D reflection cubemap (`+X, -X, +Y, -Y, +Z, -Z`).
pub(crate) const PROBE_CUBEMAP_FACES: usize = 6;

/// Default Hammersley sky-dome sample count when baking `LightProbeGrid3D`.
pub(crate) const PROBE_SH_DEFAULT_SKY_SAMPLES: u32 = 128;
