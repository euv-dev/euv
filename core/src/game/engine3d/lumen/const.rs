/// Power-of-two slot capacity of the UE5 Lumen World-Space Radiance Cache hash table.
pub const LUMEN_RADIANCE_CACHE_SLOTS: usize = 8_192;

/// Near-cascade spatial hash cell size in meters for detailed indoor/street indirect bounce.
pub const LUMEN_NEAR_VOXEL_METERS: f32 = 1.5;

/// Far-cascade spatial hash cell size in meters for city-scale multi-bounce radiance.
pub const LUMEN_FAR_VOXEL_METERS: f32 = 6.0;

/// Distance threshold in meters switching between near and far Lumen Radiance Cache cascades.
pub const LUMEN_NEAR_CASCADE_RADIUS_M: f32 = 42.0;

/// Linear probe window length in open-addressed cache lookups keeping worst-case latency strictly O(1).
pub(crate) const LUMEN_CACHE_PROBE_WINDOW: usize = 4;

/// Maximum accumulated temporal weight per radiance cache cell before exponential moving average steady state.
pub(crate) const LUMEN_MAX_TEMPORAL_WEIGHT: f32 = 12.0;

/// Maximum frame age before an unrefreshed radiance cell may be evicted on hash collision.
pub(crate) const LUMEN_STALE_FRAME_AGE: u32 = 60;

/// Multiplicative hash mixing constant for deterministic 64-bit spatial key hashing.
pub(crate) const LUMEN_HASH_MIX_A: u64 = 0x9E37_79B9_7F4A_7C15;

/// Secondary multiplicative hash mixing constant for avalanche bit dispersion.
pub(crate) const LUMEN_HASH_MIX_B: u64 = 0xBF58_476D_1CE4_E5B9;
