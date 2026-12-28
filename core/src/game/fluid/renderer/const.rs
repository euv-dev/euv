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

/// Perspective camera height above mean ocean surface in meters allowing tall dramatic swells beneath the lens.
pub(crate) const OCEAN_CAMERA_HEIGHT_M: f32 = 1.95;

/// Default normalized screen Y coordinate of the open-sea horizon (`54.5%` from top).
pub(crate) const OCEAN_HORIZON_V: f32 = 0.545;

/// World Z distance of the floating origami paper boat in meters.
pub(crate) const OCEAN_BOAT_WORLD_Z: f32 = 7.40;

/// World Z distance of the floating coastal navigation marker buoy in meters.
pub(crate) const OCEAN_BUOY_WORLD_Z: f32 = 17.5;

/// Sun azimuth X offset in camera ray space placing the sun slightly left of center.
pub(crate) const OCEAN_SUN_RAW_X: f32 = -0.30;

/// Sun elevation Y component in camera ray space placing the low golden-hour sun cleanly above the horizon to sculpt deep wave contrast.
pub(crate) const OCEAN_SUN_RAW_Y: f32 = 0.168;

/// Sun depth Z component in camera ray space.
pub(crate) const OCEAN_SUN_RAW_Z: f32 = 1.62;

/// Eight multi-scale directional Gerstner-Stokes open-ocean swell trains `(dir_x, dir_z, k_rad_m, amp_m, omega_rad_s)` obeying deep-water gravity-capillary dispersion `omega = sqrt(g * k + (sigma / rho) * k^3)` with JONSWAP high-frequency steepness roll-off.
pub(crate) const OCEAN_WAVE_SPECTRUM: [[f32; 5]; 8] = [
    [0.2756, 0.9613, 0.18, 0.3800, 1.329],
    [-0.4067, 0.9135, 0.32, 0.2500, 1.772],
    [0.6947, 0.7193, 0.56, 0.1550, 2.344],
    [-0.7431, 0.6691, 0.96, 0.0880, 3.069],
    [0.9272, 0.3746, 1.64, 0.0420, 4.011],
    [-0.9272, 0.3746, 2.80, 0.0190, 5.241],
    [0.9703, -0.2419, 4.78, 0.0085, 6.848],
    [-0.9613, -0.2756, 8.15, 0.0038, 8.944],
];

/// Per-octave Gerstner horizontal orbital steepness factors `Q_i` bounded so `sum(Q_i * k_i * A_i) = 0.259 < 0.85` (strictly positive Jacobian with zero self-folding loops).
pub(crate) const OCEAN_WAVE_GERSTNER_Q: [f32; 8] = [0.74, 0.68, 0.60, 0.50, 0.40, 0.32, 0.24, 0.18];

/// Precomputed suffix sums of unresolved high-frequency Gerstner wave slope variance (`0.10 * (amp * freq)^2`) for O(1) Nyquist early-break.
pub(crate) const OCEAN_WAVE_TAIL_RMS: [f32; 8] = [
    0.0035934, 0.0031256, 0.0024856, 0.0017322, 0.0010185, 0.0005440, 0.0002610, 0.0000959,
];

/// Precomputed per-octave Gerstner slope variance terms (`0.10 * (amp * freq)^2`) hoisted out of the hot water pixel loop.
pub(crate) const OCEAN_WAVE_RMS_SQ: [f32; 8] = [
    0.0004679, 0.0006400, 0.0007534, 0.0007137, 0.0004744, 0.0002830, 0.0001651, 0.0000959,
];

/// Precomputed per-octave frequency-scaled wave direction vectors `(dir_x * freq, dir_z * freq)` eliminating two multiplications per octave.
pub(crate) const OCEAN_WAVE_DIR_FREQ: [[f32; 2]; 8] = [
    [0.2756 * 0.18, 0.9613 * 0.18],
    [-0.4067 * 0.32, 0.9135 * 0.32],
    [0.6947 * 0.56, 0.7193 * 0.56],
    [-0.7431 * 0.96, 0.6691 * 0.96],
    [0.9272 * 1.64, 0.3746 * 1.64],
    [-0.9272 * 2.80, 0.3746 * 2.80],
    [0.9703 * 4.78, -0.2419 * 4.78],
    [-0.9613 * 8.15, -0.2756 * 8.15],
];

/// Precomputed per-octave wave slope scale (`amp * freq`) hoisted out of the hot water pixel loop.
pub(crate) const OCEAN_WAVE_AMP_FREQ: [f32; 8] = [
    0.3800 * 0.18,
    0.2500 * 0.32,
    0.1550 * 0.56,
    0.0880 * 0.96,
    0.0420 * 1.64,
    0.0190 * 2.80,
    0.0085 * 4.78,
    0.0038 * 8.15,
];

/// Precomputed per-octave wave curvature scale (`amp * freq * freq`) hoisted out of the hot water pixel loop.
pub(crate) const OCEAN_WAVE_AMP_FREQ2: [f32; 8] = [
    0.3800 * 0.18 * 0.18,
    0.2500 * 0.32 * 0.32,
    0.1550 * 0.56 * 0.56,
    0.0880 * 0.96 * 0.96,
    0.0420 * 1.64 * 1.64,
    0.0190 * 2.80 * 2.80,
    0.0085 * 4.78 * 4.78,
    0.0038 * 8.15 * 8.15,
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
