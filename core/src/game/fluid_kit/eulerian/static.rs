use super::*;

/// Precomputed 4096-entry gamma `0.88` tone-encoding lookup table for fast lossless MAC fluid shading.
pub(crate) static MAC_GAMMA_LUT: OnceLock<[u8; 4096]> = OnceLock::new();
