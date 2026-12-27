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

/// Total number of watertight 3D sculpted coastal sport yacht triangles projected per frame.
pub(crate) const BOAT_TRI_COUNT: usize = 96;

/// Number of 3D vertices defining the symmetric watertight coastal sport yacht mesh.
pub(crate) const BOAT_VERT_COUNT: usize = 54;

/// Perspective near-plane depth in meters used for hardware depth-buffer encoding of maritime 3D geometry.
pub(crate) const BOAT_DEPTH_NEAR_M: f32 = 1.0;

/// Perspective far-plane depth in meters used for hardware depth-buffer encoding of maritime 3D geometry.
pub(crate) const BOAT_DEPTH_FAR_M: f32 = 64.0;

/// Local 3D coastal sport yacht vertices `[x_length, y_up, z_camera]` in meters (`-z` faces the camera).
pub(crate) const BOAT_LOCAL_VERTS: [[f32; 3]; BOAT_VERT_COUNT] = [
    [-1.32, -0.05, 0.00],
    [-1.44, 0.18, 0.00],
    [-1.50, 0.42, 0.00],
    [-0.84, -0.11, 0.00],
    [-0.84, 0.06, -0.30],
    [-0.84, 0.36, -0.38],
    [-0.84, 0.06, 0.30],
    [-0.84, 0.36, 0.38],
    [-0.06, -0.13, 0.00],
    [-0.06, 0.05, -0.46],
    [-0.06, 0.34, -0.52],
    [-0.06, 0.05, 0.46],
    [-0.06, 0.34, 0.52],
    [0.70, -0.11, 0.00],
    [0.70, 0.05, -0.44],
    [0.70, 0.31, -0.48],
    [0.70, 0.05, 0.44],
    [0.70, 0.31, 0.48],
    [1.34, -0.06, 0.00],
    [1.34, 0.06, -0.38],
    [1.34, 0.29, -0.42],
    [1.34, 0.06, 0.38],
    [1.34, 0.29, 0.42],
    [-0.84, 0.20, -0.34],
    [-0.06, 0.19, -0.49],
    [0.70, 0.17, -0.46],
    [1.34, 0.17, -0.40],
    [-0.84, 0.20, 0.34],
    [-0.06, 0.19, 0.49],
    [0.70, 0.17, 0.46],
    [1.34, 0.17, 0.40],
    [-0.84, 0.38, 0.00],
    [-0.24, 0.36, 0.00],
    [0.86, 0.29, -0.30],
    [0.86, 0.29, 0.30],
    [1.34, 0.29, 0.00],
    [-0.30, 0.36, -0.30],
    [-0.30, 0.36, 0.30],
    [0.14, 0.35, -0.38],
    [0.14, 0.35, 0.38],
    [0.68, 0.32, -0.34],
    [0.68, 0.32, 0.34],
    [-0.02, 0.66, -0.22],
    [-0.02, 0.66, 0.22],
    [0.32, 0.70, -0.27],
    [0.32, 0.70, 0.27],
    [0.76, 0.65, -0.24],
    [0.76, 0.65, 0.24],
    [0.38, 0.68, -0.26],
    [0.38, 0.68, 0.26],
    [0.52, 0.88, -0.17],
    [0.52, 0.88, 0.17],
    [0.56, 0.91, 0.00],
    [0.60, 1.06, 0.00],
];

/// Watertight coastal sport yacht triangle index list `(i0, i1, i2, facet_kind)` where `facet_kind`: `0=port_navy_hull`, `1=white_topside`, `2=tinted_bridge_glass`, `3=shaded_cockpit_well`, `4=stbd_navy_hull_transom`, `5=white_cabin_roof_arch`, `6=teak_deck`, `7=mast_beacon`.
pub(crate) const BOAT_TRIANGLES: [(usize, usize, usize, u8); BOAT_TRI_COUNT] = [
    (0, 3, 4, 0),
    (0, 4, 1, 0),
    (1, 4, 23, 0),
    (3, 8, 9, 0),
    (3, 9, 4, 0),
    (4, 9, 24, 0),
    (4, 24, 23, 0),
    (8, 13, 14, 0),
    (8, 14, 9, 0),
    (9, 14, 25, 0),
    (9, 25, 24, 0),
    (13, 18, 19, 0),
    (13, 19, 14, 0),
    (14, 19, 26, 0),
    (14, 26, 25, 0),
    (1, 23, 2, 1),
    (2, 23, 5, 1),
    (23, 24, 10, 1),
    (23, 10, 5, 1),
    (24, 25, 15, 1),
    (24, 15, 10, 1),
    (25, 26, 20, 1),
    (25, 20, 15, 1),
    (0, 6, 3, 4),
    (0, 1, 6, 4),
    (1, 27, 6, 4),
    (3, 11, 8, 4),
    (3, 6, 11, 4),
    (6, 28, 11, 4),
    (6, 27, 28, 4),
    (8, 16, 13, 4),
    (8, 11, 16, 4),
    (11, 29, 16, 4),
    (11, 28, 29, 4),
    (13, 21, 18, 4),
    (13, 16, 21, 4),
    (16, 30, 21, 4),
    (16, 29, 30, 4),
    (1, 2, 27, 8),
    (2, 7, 27, 8),
    (27, 12, 28, 8),
    (27, 7, 12, 8),
    (28, 17, 29, 8),
    (28, 12, 17, 8),
    (29, 22, 30, 8),
    (29, 17, 22, 8),
    (18, 19, 26, 4),
    (18, 26, 21, 4),
    (26, 20, 35, 4),
    (26, 35, 30, 4),
    (21, 26, 30, 4),
    (30, 35, 22, 4),
    (2, 5, 31, 6),
    (2, 31, 7, 6),
    (5, 10, 36, 6),
    (5, 36, 31, 6),
    (31, 36, 32, 6),
    (31, 32, 37, 6),
    (31, 37, 7, 6),
    (7, 37, 12, 6),
    (10, 15, 38, 6),
    (15, 40, 38, 6),
    (12, 39, 17, 6),
    (17, 39, 41, 6),
    (15, 20, 33, 6),
    (20, 35, 33, 6),
    (33, 35, 34, 6),
    (34, 35, 22, 6),
    (17, 34, 22, 6),
    (15, 33, 40, 3),
    (40, 33, 34, 3),
    (40, 34, 41, 3),
    (41, 34, 17, 3),
    (36, 37, 43, 2),
    (36, 43, 42, 2),
    (36, 42, 44, 2),
    (36, 44, 38, 2),
    (38, 44, 46, 2),
    (38, 46, 40, 2),
    (37, 45, 43, 2),
    (37, 39, 45, 2),
    (39, 47, 45, 2),
    (39, 41, 47, 2),
    (40, 46, 47, 2),
    (40, 47, 41, 2),
    (42, 43, 45, 5),
    (42, 45, 44, 5),
    (44, 45, 47, 5),
    (44, 47, 46, 5),
    (48, 46, 50, 5),
    (48, 50, 44, 5),
    (49, 51, 47, 5),
    (49, 45, 51, 5),
    (50, 51, 52, 5),
    (50, 52, 53, 7),
    (52, 51, 53, 7),
];

/// Total number of 3D octagonal coastal channel marker buoy triangles projected per frame.
pub(crate) const BUOY_TRI_COUNT: usize = 88;

/// Number of 3D vertices defining the watertight octagonal maritime channel marker buoy mesh.
pub(crate) const BUOY_VERT_COUNT: usize = 49;

/// Local 3D coastal navigation marker buoy vertices `[x, y_up, z]` in meters (rounded 8-sided maritime float, white collar band, steel lattice mast, and glowing amber Fresnel beacon).
pub(crate) const BUOY_LOCAL_VERTS: [[f32; 3]; BUOY_VERT_COUNT] = [
    [0.46, -0.22, 0.00],
    [0.325, -0.22, -0.325],
    [0.00, -0.22, -0.46],
    [-0.325, -0.22, -0.325],
    [-0.46, -0.22, 0.00],
    [-0.325, -0.22, 0.325],
    [0.00, -0.22, 0.46],
    [0.325, -0.22, 0.325],
    [0.48, 0.24, 0.00],
    [0.339, 0.24, -0.339],
    [0.00, 0.24, -0.48],
    [-0.339, 0.24, -0.339],
    [-0.48, 0.24, 0.00],
    [-0.339, 0.24, 0.339],
    [0.00, 0.24, 0.48],
    [0.339, 0.24, 0.339],
    [0.40, 0.54, 0.00],
    [0.283, 0.54, -0.283],
    [0.00, 0.54, -0.40],
    [-0.283, 0.54, -0.283],
    [-0.40, 0.54, 0.00],
    [-0.283, 0.54, 0.283],
    [0.00, 0.54, 0.40],
    [0.283, 0.54, 0.283],
    [0.22, 0.74, 0.00],
    [0.156, 0.74, -0.156],
    [0.00, 0.74, -0.22],
    [-0.156, 0.74, -0.156],
    [-0.22, 0.74, 0.00],
    [-0.156, 0.74, 0.156],
    [0.00, 0.74, 0.22],
    [0.156, 0.74, 0.156],
    [0.11, 1.24, 0.00],
    [0.078, 1.24, -0.078],
    [0.00, 1.24, -0.11],
    [-0.078, 1.24, -0.078],
    [-0.11, 1.24, 0.00],
    [-0.078, 1.24, 0.078],
    [0.00, 1.24, 0.11],
    [0.078, 1.24, 0.078],
    [0.14, 1.38, 0.00],
    [0.099, 1.38, -0.099],
    [0.00, 1.38, -0.14],
    [-0.099, 1.38, -0.099],
    [-0.14, 1.38, 0.00],
    [-0.099, 1.38, 0.099],
    [0.00, 1.38, 0.14],
    [0.099, 1.38, 0.099],
    [0.00, 1.60, 0.00],
];

/// Coastal navigation marker buoy triangle index list `(i0, i1, i2, part_kind)` where `part_kind`: `10=red_float`, `11=white_band`, `12=dark_mast`, `13=amber_beacon`.
pub(crate) const BUOY_TRIANGLES: [(usize, usize, usize, u8); BUOY_TRI_COUNT] = [
    (0, 1, 9, 10),
    (0, 9, 8, 10),
    (1, 2, 10, 10),
    (1, 10, 9, 10),
    (2, 3, 11, 10),
    (2, 11, 10, 10),
    (3, 4, 12, 10),
    (3, 12, 11, 10),
    (4, 5, 13, 10),
    (4, 13, 12, 10),
    (5, 6, 14, 10),
    (5, 14, 13, 10),
    (6, 7, 15, 10),
    (6, 15, 14, 10),
    (7, 0, 8, 10),
    (7, 8, 15, 10),
    (8, 9, 17, 11),
    (8, 17, 16, 11),
    (9, 10, 18, 11),
    (9, 18, 17, 11),
    (10, 11, 19, 11),
    (10, 19, 18, 11),
    (11, 12, 20, 11),
    (11, 20, 19, 11),
    (12, 13, 21, 11),
    (12, 21, 20, 11),
    (13, 14, 22, 11),
    (13, 22, 21, 11),
    (14, 15, 23, 11),
    (14, 23, 22, 11),
    (15, 8, 16, 11),
    (15, 16, 23, 11),
    (16, 17, 25, 10),
    (16, 25, 24, 10),
    (17, 18, 26, 10),
    (17, 26, 25, 10),
    (18, 19, 27, 10),
    (18, 27, 26, 10),
    (19, 20, 28, 10),
    (19, 28, 27, 10),
    (20, 21, 29, 10),
    (20, 29, 28, 10),
    (21, 22, 30, 10),
    (21, 30, 29, 10),
    (22, 23, 31, 10),
    (22, 31, 30, 10),
    (23, 16, 24, 10),
    (23, 24, 31, 10),
    (24, 25, 33, 12),
    (24, 33, 32, 12),
    (25, 26, 34, 12),
    (25, 34, 33, 12),
    (26, 27, 35, 12),
    (26, 35, 34, 12),
    (27, 28, 36, 12),
    (27, 36, 35, 12),
    (28, 29, 37, 12),
    (28, 37, 36, 12),
    (29, 30, 38, 12),
    (29, 38, 37, 12),
    (30, 31, 39, 12),
    (30, 39, 38, 12),
    (31, 24, 32, 12),
    (31, 32, 39, 12),
    (32, 33, 41, 13),
    (32, 41, 40, 13),
    (33, 34, 42, 13),
    (33, 42, 41, 13),
    (34, 35, 43, 13),
    (34, 43, 42, 13),
    (35, 36, 44, 13),
    (35, 44, 43, 13),
    (36, 37, 45, 13),
    (36, 45, 44, 13),
    (37, 38, 46, 13),
    (37, 46, 45, 13),
    (38, 39, 47, 13),
    (38, 47, 46, 13),
    (39, 32, 40, 13),
    (39, 40, 47, 13),
    (40, 41, 48, 13),
    (41, 42, 48, 13),
    (42, 43, 48, 13),
    (43, 44, 48, 13),
    (44, 45, 48, 13),
    (45, 46, 48, 13),
    (46, 47, 48, 13),
    (47, 40, 48, 13),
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
