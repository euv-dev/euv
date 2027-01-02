/// Thread name prefix for persistent 3D parallel rendering workers.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_WORKER_PREFIX: &str = "euv-3d";

/// macOS `QOS_CLASS_USER_INTERACTIVE` priority value (`0x21`) keeping real-time 3D workers on P-cores ahead of background tasks.
#[cfg(target_os = "macos")]
pub(crate) const MACOS_QOS_CLASS_USER_INTERACTIVE: u32 = 0x21;

/// Maximum total 3D renderer threads (caller plus background workers) in `Engine3dWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_WORKER_MAX_THREADS: usize = 24;

/// Spin iterations before an idle 3D worker parks on `x86_64` (calibrated for ~140-cycle `PAUSE` latency to avoid post-frame core starvation).
#[cfg(all(not(target_arch = "wasm32"), target_arch = "x86_64"))]
pub(crate) const ENGINE3D_WORKER_SPIN_LIMIT: u32 = 2_048;

/// Spin iterations before an idle 3D worker parks on non-`x86_64` native targets (`ARM64` `YIELD`).
#[cfg(all(not(target_arch = "wasm32"), not(target_arch = "x86_64")))]
pub(crate) const ENGINE3D_WORKER_SPIN_LIMIT: u32 = 16_384;

/// Extended spin-loop iterations performed by the calling thread before polling worker completion.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_CALLER_SPIN_LIMIT: u32 = 16_384;
/// High-bit marker stored alongside the outstanding-worker count while the caller is parked.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_CALLER_PARKED_FLAG: usize = 1_usize << (usize::BITS - 1);
/// Mask selecting the outstanding-worker count from the combined completion state.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_CALLER_COMPLETION_MASK: usize = !ENGINE3D_CALLER_PARKED_FLAG;
/// Microsecond sleep between atomic 3D worker wake-generation and completion polls.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_POOL_POLL_INTERVAL_US: u64 = 15;
/// Diagnostic prefix emitted after cleanup when caller draining observed secondary panics.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_SECONDARY_PANIC_REPORT: &str =
    "[euv-3d] secondary panics during caller drain: ";

/// Maximum coarse probe grid width (`gw`) handled in L1-stack single-row streaming denoising (`<= 2048px` wide viewports at `rt_step = 4`).
pub(crate) const PROBE_ROW_STACK_CAP: usize = 512;

/// Maximum pixel dimension for L1-resident stack tile rasterization buffers (`64x64`).
pub(crate) const ENGINE3D_TILE_MAX_PX: usize = 64;

/// Maximum tangent edge-walk radius in pixels for morphological silhouette anti-aliasing.
pub(crate) const MLAA_MAX_WALK_STEPS: usize = 8;

/// Bilinear value-noise X corner lane offsets `[0, 1, 0, 1]` for zero-spill ARM64 NEON hashing.
#[cfg(target_arch = "aarch64")]
pub(crate) const SKY_NOISE_DX_OFF: [u32; 4] = [0, 1, 0, 1];

/// Bilinear value-noise Y corner lane offsets `[0, 0, 1, 1]` for zero-spill ARM64 NEON hashing.
#[cfg(target_arch = "aarch64")]
pub(crate) const SKY_NOISE_DY_OFF: [u32; 4] = [0, 0, 1, 1];

/// Sequential 4-lane index vector `[0.0, 1.0, 2.0, 3.0]` for zero-spill ARM64 NEON span evaluation.
#[cfg(target_arch = "aarch64")]
pub(crate) const LANE_IDX_0123: [f32; 4] = [0.0, 1.0, 2.0, 3.0];

/// Precomputed reciprocal table `1.0 / span` for MLAA edge-span lengths `0..=16`, eliminating scalar float division per edge pixel.
pub(crate) const MLAA_INV_SPAN_16: [f32; 17] = [
    1.0,
    1.0,
    1.0 / 2.0,
    1.0 / 3.0,
    1.0 / 4.0,
    1.0 / 5.0,
    1.0 / 6.0,
    1.0 / 7.0,
    1.0 / 8.0,
    1.0 / 9.0,
    1.0 / 10.0,
    1.0 / 11.0,
    1.0 / 12.0,
    1.0 / 13.0,
    1.0 / 14.0,
    1.0 / 15.0,
    1.0 / 16.0,
];

/// Precomputed reciprocal table `1.0 / contrast` for MLAA subpixel anti-aliasing contrast values `0..=255`, eliminating scalar float division per edge pixel.
pub(crate) const MLAA_RECIP_CONTRAST: [f32; 256] = {
    let mut table: [f32; 256] = [1.0; 256];
    let mut idx: usize = 1;
    while idx < 256 {
        table[idx] = 1.0 / (idx as f32);
        idx += 1;
    }
    table
};

/// 16-tap Vogel-disk blue-noise tangent offsets for frame-rotated soft-shadow ray penumbras.
pub(crate) const SOFT_SHADOW_RING_16: [(f32, f32); 16] = [
    (0.005, 0.004),
    (-0.009, 0.007),
    (0.004, -0.013),
    (0.014, 0.006),
    (-0.015, -0.009),
    (-0.002, 0.018),
    (0.017, -0.011),
    (-0.020, 0.005),
    (0.009, 0.019),
    (0.011, -0.019),
    (-0.019, -0.013),
    (-0.008, 0.021),
    (0.022, 0.002),
    (-0.014, -0.018),
    (-0.003, -0.022),
    (0.016, 0.016),
];

/// 16-direction Fibonacci hemisphere blue-noise jitter vectors rotated across frames for silky Lumen GI convergence.
pub(crate) const GI_HEMI_RING_16: [[f32; 3]; 16] = [
    [0.38, 0.52, -0.24],
    [-0.34, 0.56, 0.28],
    [0.24, 0.48, 0.36],
    [-0.28, 0.50, -0.34],
    [0.44, 0.42, 0.16],
    [-0.42, 0.44, -0.18],
    [0.14, 0.60, -0.40],
    [-0.16, 0.58, 0.42],
    [0.36, 0.46, 0.30],
    [-0.38, 0.48, -0.28],
    [0.26, 0.54, -0.32],
    [-0.22, 0.52, 0.38],
    [0.46, 0.38, -0.14],
    [-0.44, 0.40, 0.16],
    [0.18, 0.56, 0.38],
    [-0.18, 0.58, -0.36],
];

/// Minimum frustum-visible object count activating the 8-way parallel geometry front-end.
pub(crate) const GEOM_PARALLEL_MIN_OBJECTS: usize = 48;

/// Fixed worker chunk count for deterministic strided parallel geometry projection and triangle setup.
pub(crate) const GEOM_PARALLEL_CHUNKS: usize = 24;

/// Target mid-gray normalized luminance for UE5-style eye-adaptation auto-exposure.
pub(crate) const AUTO_EXPOSURE_TARGET_LUMA: f32 = 0.38;

/// Lower clamp bound for smooth eye-adaptation exposure multiplier.
pub(crate) const AUTO_EXPOSURE_MIN: f32 = 0.80;

/// Upper clamp bound for smooth eye-adaptation exposure multiplier.
pub(crate) const AUTO_EXPOSURE_MAX: f32 = 1.38;

/// Per-frame eye-adaptation smoothing blend weight.
pub(crate) const AUTO_EXPOSURE_ADAPT_RATE: f32 = 0.08;

/// 8-tap Halton(2, 3) subpixel jitter pattern centered in `[-0.35, +0.35]` pixels for temporal super-sampling (TAA).
pub(crate) const HALTON_JITTER_8: [(f32, f32); 8] = [
    (0.0, 0.0),
    (-0.25, 0.166_667),
    (0.25, -0.166_667),
    (-0.125, -0.333_333),
    (0.125, 0.333_333),
    (-0.312_5, -0.055_556),
    (0.312_5, 0.055_556),
    (-0.062_5, 0.277_778),
];

/// Pre-baked hemi-octahedral 3D atmospheric sky dome LUT width in texels.
pub(crate) const SKY3D_LUT_W: usize = 160;

/// Pre-baked hemi-octahedral 3D atmospheric sky dome LUT height in texels.
pub(crate) const SKY3D_LUT_H: usize = 160;

/// Number of entries in the 3D L1-resident ACES filmic + sRGB gamma LUT (`0..=1024`).
pub(crate) const ACES3D_LUT_SIZE: usize = 1025;

/// Rational knee constant mapping linear HDR radiance onto `[0, 1]` for the 3D ACES+sRGB LUT.
pub(crate) const ACES3D_LUT_KNEE: f32 = 0.42;

/// 5-octave directional ocean wave spectrum `[dir_x, dir_z, freq, amp, speed]` for the coastal island water boundary.
pub(crate) const OCEAN3D_WAVE_SPECTRUM: [[f32; 5]; 5] = [
    [0.84, 0.54, 0.24, 0.22, 1.35],
    [-0.58, 0.81, 0.42, 0.14, 1.85],
    [0.32, -0.95, 0.78, 0.085, 2.45],
    [-0.89, -0.45, 1.38, 0.048, 3.10],
    [0.65, -0.76, 2.35, 0.026, 3.85],
];

/// Upper cap for initial main `shaded_tris` and `raster_tris_scratch` reservations on WebAssembly builds.
#[cfg(target_arch = "wasm32")]
pub(crate) const ENGINE3D_SHADED_RESERVE_CAP: usize = 49_152;

/// Upper cap for initial main `shaded_tris` and `raster_tris_scratch` reservations on native builds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_NATIVE_SHADED_RESERVE_CAP: usize = 40_960;

/// Upper cap for initial main `smooth_tris` reservation on WebAssembly builds using Principled BSDF or smooth shading.
#[cfg(target_arch = "wasm32")]
pub(crate) const ENGINE3D_SMOOTH_RESERVE_CAP: usize = 24_576;

/// Upper cap for initial main `smooth_tris` reservation on native builds using Principled BSDF or smooth shading.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_NATIVE_SMOOTH_RESERVE_CAP: usize = 24_576;

/// Minimum per-chunk triangle scratch reservation for parallel geometry front-end workers.
pub(crate) const ENGINE3D_CHUNK_TRI_MIN_CAP: usize = 512;

/// Maximum per-chunk triangle scratch reservation on WebAssembly builds.
#[cfg(target_arch = "wasm32")]
pub(crate) const ENGINE3D_CHUNK_TRI_MAX_CAP: usize = 8_192;

/// Maximum per-chunk triangle scratch reservation on native builds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_NATIVE_CHUNK_TRI_MAX_CAP: usize = 16_384;

/// Maximum per-chunk smooth triangle scratch reservation on WebAssembly builds.
#[cfg(target_arch = "wasm32")]
pub(crate) const ENGINE3D_CHUNK_SMOOTH_MAX_CAP: usize = 4_096;

/// Maximum per-chunk smooth triangle scratch reservation on native builds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_NATIVE_CHUNK_SMOOTH_MAX_CAP: usize = 8_192;

/// Maximum per-chunk projected vertex scratch reservation on WebAssembly builds.
#[cfg(target_arch = "wasm32")]
pub(crate) const ENGINE3D_CHUNK_VERT_RESERVE_CAP: usize = 4_096;

/// Maximum initial reservation for `tile_tri_indices_scratch` on WebAssembly builds.
#[cfg(target_arch = "wasm32")]
pub(crate) const ENGINE3D_TILE_INDICES_RESERVE_CAP: usize = 524_288;

/// Maximum initial reservation for `tile_tri_indices_scratch` on native builds.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ENGINE3D_NATIVE_TILE_INDICES_RESERVE_CAP: usize = 1_048_576;

/// Maximum CPU software rasterizer width in pixels when running inside `guest-wasm`.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const ENGINE3D_GUEST_WASM_MAX_W: u32 = 320;

/// Maximum CPU software rasterizer height in pixels when running inside `guest-wasm`.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
pub(crate) const ENGINE3D_GUEST_WASM_MAX_H: u32 = 180;
