use super::*;

/// 64-bit FNV-1a offset basis used for deterministic cross-platform pixel hashing.
pub(crate) const FNV1A_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;

/// 64-bit FNV-1a prime multiplier.
pub(crate) const FNV1A_PRIME: u64 = 0x0000_0100_0000_01B3;

/// Tile width in pixels for deterministic incremental framebuffer hashing (`128 px = 512 bytes = 4 x 128B blocks`).
pub(crate) const FB_HASH_TILE_W: u32 = 128;

/// Tile height in pixels for deterministic incremental framebuffer hashing (`16 rows = 8 KiB per full tile`).
pub(crate) const FB_HASH_TILE_H: u32 = 16;

/// Compile-time 1 KB lookup table normalizing sRGB-encoded `u8` channels into the canonical straight-alpha blend domain shared with every GPU backend.
pub(crate) const SRGB_TO_LIN_LUT: [f32; 256] = build_srgb_to_lin_lut();

/// Compile-time 8 KB lookup table converting the normalized canonical blend domain `[0.0, 1.0]` into Q12.4 sRGB (`sRGB * 16`) for dithered compositing.
pub(crate) const LIN_TO_SRGB_Q4_LUT: [u16; 4096] = build_lin_to_srgb_q4_lut();

/// 0.32 fixed-point horizontal IGN phase increment `round(0.06711056 * 2^32)` for branchless incremental dithering.
pub(crate) const IGN_X_STEP_U32: u32 = 288_237_642;

/// 0.32 fixed-point vertical IGN phase increment `round(0.00583715 * 2^32)` for branchless incremental dithering.
pub(crate) const IGN_Y_STEP_U32: u32 = 25_070_371;

/// 6.26 fixed-point IGN hash multiplier `round(52.982918 * 2^26)` producing exact 4-bit dither values via `(phase * mul) >> 54`.
pub(crate) const IGN_MUL_Q26: u64 = 3_555_623_499;

/// Maximum safe single-axis physical render surface dimension (`16384 px`, matching Metal/Vulkan/D3D12 2D limits).
pub(crate) const RENDER_MAX_SURFACE_DIM: u32 = 16_384;

/// Maximum safe physical render surface pixel count (`64M` pixels = `256 MiB` RGBA8, exceeding 8K UHD while preventing runaway OOM aborts).
pub(crate) const RENDER_MAX_SURFACE_PIXELS: usize = 67_108_864;

/// Minimum supported physical DPI scale factor enforced at the renderer boundary.
pub(crate) const RENDER_MIN_SCALE_FACTOR: f32 = 0.25;

/// Maximum supported physical DPI scale factor enforced at the renderer boundary.
pub(crate) const RENDER_MAX_SCALE_FACTOR: f32 = 16.0;
