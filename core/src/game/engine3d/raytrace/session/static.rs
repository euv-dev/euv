use super::*;

/// Precomputed 4096-entry IEC 61966-2-1 linear-to-sRGB lookup table eliminating per-pixel `powf` calls.
pub(crate) static RT_SRGB_LUT: OnceLock<[u8; 4096]> = OnceLock::new();
