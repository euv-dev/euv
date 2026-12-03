/// Default particle capacity for a UE5 Niagara 3D SoA particle pool.
pub const NIAGARA_DEFAULT_CAPACITY: usize = 2_048;

/// Maximum billboard radius in screen pixels when splatting 3D Niagara particles.
pub(crate) const NIAGARA_MAX_BILLBOARD_RADIUS_PX: f32 = 24.0;

/// Minimum camera-space depth clipping threshold for 3D Niagara particles.
pub(crate) const NIAGARA_NEAR_CLIP_M: f32 = 0.25;

/// Deterministic LCG multiplier for zero-allocation Niagara particle bursts.
pub(crate) const NIAGARA_RNG_MULT: u64 = 6_364_136_223_846_793_005;

/// Deterministic LCG increment for zero-allocation Niagara particle bursts.
pub(crate) const NIAGARA_RNG_INC: u64 = 1_442_695_040_888_963_407;
