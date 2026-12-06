use super::*;

/// Precomputed 4096-entry gamma `0.4545` lookup table for lossless ocean RGBA8 encoding.
pub(crate) static FLUID_OCEAN_GAMMA_LUT: OnceLock<[u8; 4096]> = OnceLock::new();

/// Precomputed 4096-entry gamma `0.86` lookup table for lossless SPH liquid RGBA8 encoding.
pub(crate) static FLUID_SPH_GAMMA_LUT: OnceLock<[u8; 4096]> = OnceLock::new();
