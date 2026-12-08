use super::*;

/// Minimum internal optical framebuffer dimension in pixels.
pub const FLUID_RENDER_MIN_DIM: u32 = 160;

/// Hardware safety upper bound per axis for native 1:1 physical optical fluid surfaces (`16384px`, lossless up to 16K).
pub const FLUID_RENDER_MAX_DIM: u32 = 16_384;

/// Minimum explicit user-configured optical resolution scale multiplier (`0.25x`).
pub const FLUID_MIN_RESOLUTION_SCALE: f32 = 0.25;

/// Maximum explicit user-configured optical resolution scale multiplier (`2.0x` supersampling).
pub const FLUID_MAX_RESOLUTION_SCALE: f32 = 2.0;

/// Default lossless optical resolution scale multiplier (`1.0x` native 1:1 physical pixels).
pub const FLUID_DEFAULT_RESOLUTION_SCALE: f32 = 1.0;

/// Pre-baked spherical primary storm-cloud sky LUT width in texels (`256x128` fits in L2 cache while analytical sun & coastal horizon remain full-res).
pub(crate) const SKY_LUT_W: usize = 256;

/// Pre-baked spherical primary storm-cloud sky LUT height in texels.
pub(crate) const SKY_LUT_H: usize = 128;

/// Pre-baked hemi-octahedral 360-degree ocean-reflection sky LUT width in texels.
pub(crate) const REFL_LUT_W: usize = 64;

/// Pre-baked hemi-octahedral 360-degree ocean-reflection sky LUT height in texels.
pub(crate) const REFL_LUT_H: usize = 64;

/// Cloud drift interpolation window in seconds between incrementally baked spherical sky LUT keyframes (`1.20s` keyframes smoothly cross-faded every frame for zero periodic pop and minimal per-frame bake cost).
pub(crate) const SKY_LUT_REFRESH_INTERVAL_SECS: f32 = 1.20;

/// Number of primary spherical sky LUT rows baked per frame single-threaded into the background staging keyframe (`128 / 2 = 64` frames < `72` frames at 60Hz).
pub(crate) const SKY_LUT_ROWS_PER_FRAME: usize = 2;

/// Number of hemi-octahedral reflection LUT rows baked per frame single-threaded into the background staging keyframe.
pub(crate) const REFL_LUT_ROWS_PER_FRAME: usize = 1;

/// Reciprocal of `pi` (`1 / pi`) for branchless range reduction in `fast_cos`.
pub(crate) const FAST_TRIG_INV_PI: f32 = 1.0 / PI;

/// Number of entries in the L1-resident ACES filmic + sRGB gamma LUT (`0..=1024`).
pub(crate) const ACES_LUT_SIZE: usize = 1025;

/// Rational hyperbolic knee mapping linear HDR radiance `[0, inf)` onto `[0, 1]` for the ACES+sRGB LUT.
pub(crate) const ACES_LUT_KNEE: f32 = 0.38;

/// Reciprocal of `pi / 2` (`2 / pi`) for fast branchless polynomial `fast_sin_cos` range reduction.
pub(crate) const FAST_TRIG_INV_HALF_PI: f32 = 2.0 / PI;

/// Half-pi (`pi / 2`) for fast branchless polynomial `fast_sin_cos` range reduction.
pub(crate) const FAST_TRIG_HALF_PI: f32 = FRAC_PI_2;

/// Maximum internal scalar field grid width for PBF interactive wake extraction.
pub(crate) const FLUID_FIELD_MAX_W: usize = 128;

/// Maximum internal scalar field grid height for PBF interactive wake extraction.
pub(crate) const FLUID_FIELD_MAX_H: usize = 96;

/// Minimum internal scalar field grid dimension.
pub(crate) const FLUID_FIELD_MIN_DIM: usize = 48;

/// Schlick Fresnel base normal-incidence reflectance for air-water (`((1.333 - 1) / (1.333 + 1))^2 ≈ 0.0204`).
pub(crate) const WATER_FRESNEL_F0: f32 = 0.0204;

/// Parallel worker band height in output scanlines balancing LPT work-stealing with low atomic overhead across heterogeneous near-water and sky rows.
pub(crate) const FLUID_RENDER_BAND_ROWS: usize = 8;

/// Perspective camera focal length matching a natural ~50mm cinematic ocean lens.
pub(crate) const OCEAN_CAMERA_FOCAL: f32 = 1.62;

/// Perspective camera height above mean ocean surface in meters.
pub(crate) const OCEAN_CAMERA_HEIGHT_M: f32 = 1.42;

/// Default normalized screen Y coordinate of the open-sea horizon (`54.5%` from top).
pub(crate) const OCEAN_HORIZON_V: f32 = 0.545;

/// Sun azimuth X offset in camera ray space placing the sun slightly left of center.
pub(crate) const OCEAN_SUN_RAW_X: f32 = -0.30;

/// Sun elevation Y component in camera ray space placing the sunlit golden-day sun cleanly above the horizon mist.
pub(crate) const OCEAN_SUN_RAW_Y: f32 = 0.205;

/// Sun depth Z component in camera ray space.
pub(crate) const OCEAN_SUN_RAW_Z: f32 = 1.62;

/// Eight multi-scale irrational-angle isotropic Gerstner-trochoidal ocean wave trains `(dir_x, dir_z, freq, amp, speed)` tuned for crisscrossing glassy emerald swells and organic broken sun-glitter ripples.
pub(crate) const OCEAN_WAVE_SPECTRUM: [[f32; 5]; 8] = [
    [0.2419, 0.9703, 0.56, 0.245, 0.84],
    [-0.5592, 0.8290, 0.94, 0.172, 1.12],
    [0.7986, 0.6018, 1.58, 0.114, 1.48],
    [-0.9455, 0.3256, 2.63, 0.072, 1.92],
    [0.5299, 0.8480, 4.38, 0.045, 2.46],
    [-0.7880, -0.6157, 7.21, 0.028, 3.08],
    [0.7314, -0.6820, 11.85, 0.018, 3.82],
    [-0.3746, 0.9272, 19.30, 0.0105, 4.68],
];

/// Precomputed suffix sums of unresolved high-frequency Gerstner wave slope variance (`0.10 * (amp * freq)^2`) for O(1) Nyquist early-break.
pub(crate) const OCEAN_WAVE_TAIL_RMS: [f32; 8] = [
    0.0279432, 0.0260608, 0.0234468, 0.0202025, 0.0166168, 0.0127320, 0.0086564, 0.0041067,
];

/// Precomputed per-octave Gerstner slope variance terms (`0.10 * (amp * freq)^2`) hoisted out of the hot water pixel loop.
pub(crate) const OCEAN_WAVE_RMS_SQ: [f32; 8] = [
    0.0018824, 0.0026140, 0.0032443, 0.0035857, 0.0038848, 0.0040756, 0.0045497, 0.0041067,
];

/// Precomputed per-octave frequency-scaled wave direction vectors `(dir_x * freq, dir_z * freq)` eliminating two multiplications per octave.
pub(crate) const OCEAN_WAVE_DIR_FREQ: [[f32; 2]; 8] = [
    [0.2419 * 0.56, 0.9703 * 0.56],
    [-0.5592 * 0.94, 0.8290 * 0.94],
    [0.7986 * 1.58, 0.6018 * 1.58],
    [-0.9455 * 2.63, 0.3256 * 2.63],
    [0.5299 * 4.38, 0.8480 * 4.38],
    [-0.7880 * 7.21, -0.6157 * 7.21],
    [0.7314 * 11.85, -0.6820 * 11.85],
    [-0.3746 * 19.30, 0.9272 * 19.30],
];

/// Precomputed per-octave wave slope scale (`amp * freq`) hoisted out of the hot water pixel loop.
pub(crate) const OCEAN_WAVE_AMP_FREQ: [f32; 8] = [
    0.245 * 0.56,
    0.172 * 0.94,
    0.114 * 1.58,
    0.072 * 2.63,
    0.045 * 4.38,
    0.028 * 7.21,
    0.018 * 11.85,
    0.0105 * 19.30,
];

/// Precomputed per-octave wave curvature scale (`amp * freq * freq`) hoisted out of the hot water pixel loop.
pub(crate) const OCEAN_WAVE_AMP_FREQ2: [f32; 8] = [
    0.245 * 0.56 * 0.56,
    0.172 * 0.94 * 0.94,
    0.114 * 1.58 * 1.58,
    0.072 * 2.63 * 2.63,
    0.045 * 4.38 * 4.38,
    0.028 * 7.21 * 7.21,
    0.018 * 11.85 * 11.85,
    0.0105 * 19.30 * 19.30,
];

/// Total number of watertight 3D origami paper boat triangles projected per frame.
pub(crate) const BOAT_TRI_COUNT: usize = 20;

/// Number of 3D vertices defining the symmetric watertight folded origami paper boat mesh.
pub(crate) const BOAT_VERT_COUNT: usize = 15;

/// Perspective near-plane depth in meters used for hardware depth-buffer encoding of maritime 3D geometry.
pub(crate) const BOAT_DEPTH_NEAR_M: f32 = 1.0;

/// Perspective far-plane depth in meters used for hardware depth-buffer encoding of maritime 3D geometry.
pub(crate) const BOAT_DEPTH_FAR_M: f32 = 64.0;

/// Local 3D origami paper boat vertices `[x_length, y_up, z_camera]` in meters (`-z` faces the camera).
pub(crate) const BOAT_LOCAL_VERTS: [[f32; 3]; BOAT_VERT_COUNT] = [
    [-1.50, 0.56, 0.00],
    [1.50, 0.60, 0.00],
    [-0.86, -0.02, -0.28],
    [0.00, -0.02, -0.30],
    [0.86, -0.02, -0.28],
    [0.00, 0.38, -0.58],
    [-0.86, -0.02, 0.28],
    [0.00, -0.02, 0.30],
    [0.86, -0.02, 0.28],
    [0.00, 0.38, 0.58],
    [0.02, 1.38, 0.00],
    [-0.60, 0.28, 0.00],
    [0.60, 0.28, 0.00],
    [0.00, 0.24, -0.26],
    [0.00, 0.24, 0.26],
];

/// Watertight origami paper boat triangle index list `(i0, i1, i2, facet_kind)` where `facet_kind`: `0=outer_left`, `1=center_flap_left`, `2=sail_left`, `3=inner_cavity`, `4=outer_right`, `5=sail_right`, `6=center_flap_right`.
pub(crate) const BOAT_TRIANGLES: [(usize, usize, usize, u8); BOAT_TRI_COUNT] = [
    (11, 13, 10, 2),
    (13, 12, 10, 5),
    (14, 11, 10, 2),
    (12, 14, 10, 5),
    (0, 5, 11, 3),
    (5, 13, 11, 3),
    (5, 12, 13, 3),
    (5, 1, 12, 3),
    (0, 11, 9, 3),
    (9, 11, 14, 3),
    (9, 14, 12, 3),
    (12, 1, 9, 3),
    (0, 2, 5, 0),
    (2, 3, 5, 1),
    (3, 4, 5, 6),
    (5, 4, 1, 4),
    (6, 0, 9, 0),
    (7, 6, 9, 1),
    (8, 7, 9, 6),
    (1, 8, 9, 4),
];

/// Total number of 3D coastal channel marker buoy triangles projected per frame.
pub(crate) const BUOY_TRI_COUNT: usize = 36;

/// Number of 3D vertices defining the watertight coastal navigation marker buoy mesh.
pub(crate) const BUOY_VERT_COUNT: usize = 21;

/// Local 3D coastal navigation marker buoy vertices `[x, y_up, z]` in meters (watertight 4-sided maritime float, white collar band, steel mast, and glowing amber lantern cap).
pub(crate) const BUOY_LOCAL_VERTS: [[f32; 3]; BUOY_VERT_COUNT] = [
    [-0.42, -0.18, -0.42],
    [0.42, -0.18, -0.42],
    [0.42, -0.18, 0.42],
    [-0.42, -0.18, 0.42],
    [-0.38, 0.24, -0.38],
    [0.38, 0.24, -0.38],
    [0.38, 0.24, 0.38],
    [-0.38, 0.24, 0.38],
    [-0.28, 0.54, -0.28],
    [0.28, 0.54, -0.28],
    [0.28, 0.54, 0.28],
    [-0.28, 0.54, 0.28],
    [-0.09, 0.72, -0.09],
    [0.09, 0.72, -0.09],
    [0.09, 0.72, 0.09],
    [-0.09, 0.72, 0.09],
    [-0.07, 1.24, -0.07],
    [0.07, 1.24, -0.07],
    [0.07, 1.24, 0.07],
    [-0.07, 1.24, 0.07],
    [0.00, 1.52, 0.00],
];

/// Coastal navigation marker buoy triangle index list `(i0, i1, i2, part_kind)` where `part_kind`: `10=red_float`, `11=white_band`, `12=dark_mast`, `13=amber_beacon`.
pub(crate) const BUOY_TRIANGLES: [(usize, usize, usize, u8); BUOY_TRI_COUNT] = [
    (0, 1, 5, 10),
    (0, 5, 4, 10),
    (1, 2, 6, 10),
    (1, 6, 5, 10),
    (2, 3, 7, 10),
    (2, 7, 6, 10),
    (3, 0, 4, 10),
    (3, 4, 7, 10),
    (4, 5, 9, 11),
    (4, 9, 8, 11),
    (5, 6, 10, 11),
    (5, 10, 9, 11),
    (6, 7, 11, 11),
    (6, 11, 10, 11),
    (7, 4, 8, 11),
    (7, 8, 11, 11),
    (8, 9, 13, 10),
    (8, 13, 12, 10),
    (9, 10, 14, 10),
    (9, 14, 13, 10),
    (10, 11, 15, 10),
    (10, 15, 14, 10),
    (11, 8, 12, 10),
    (11, 12, 15, 10),
    (12, 13, 17, 12),
    (12, 17, 16, 12),
    (13, 14, 18, 12),
    (13, 18, 17, 12),
    (14, 15, 19, 12),
    (14, 19, 18, 12),
    (15, 12, 16, 12),
    (15, 16, 19, 12),
    (16, 17, 20, 13),
    (17, 18, 20, 13),
    (18, 19, 20, 13),
    (19, 16, 20, 13),
];

/// Luminance threshold above which HDR sun and wave glitter radiance enters the quarter-res optical bloom buffer.
pub(crate) const OCEAN_BLOOM_THRESHOLD: f32 = 1.35;

/// Camera horizon vertical damping rate in Hertz decoupling ocean horizon pitch from transient PBF particle slosh.
pub(crate) const FLUID_CAM_HORIZON_DAMP_HZ: f32 = 2.5;

/// Maximum gentle steady-state fill-level horizon offset (`±0.012` normalized height) preventing particle bounce from shaking the horizon.
pub(crate) const FLUID_CAM_MAX_FILL_SHIFT: f32 = 0.012;

/// Camera horizon roll damping rate in Hertz for smooth dt-invariant gyroscope and virtual-tilt horizon tracking.
pub(crate) const FLUID_CAM_ROLL_DAMP_HZ: f32 = 7.5;

/// Camera roll angular deadband in radians suppressing handheld MEMS accelerometer micro-tremor on the horizon.
pub(crate) const FLUID_CAM_ROLL_DEADBAND_RAD: f32 = 0.0015;

/// Ocean wave agitation damping rate in Hertz preventing transient PBF velocity spikes from twitching wave heights and boat heave.
pub(crate) const FLUID_CAM_AGITATION_DAMP_HZ: f32 = 3.5;

/// Sailboat horizontal and angular sway damping rate in Hertz isolating the rendered boat from 60Hz PBF particle impact jitter.
pub(crate) const FLUID_CAM_BOAT_SWAY_DAMP_HZ: f32 = 6.0;
