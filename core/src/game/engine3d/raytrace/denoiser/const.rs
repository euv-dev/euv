use super::*;

/// Default number of À-Trous wavelet spatial passes in `SvgfDenoiser` (steps `1, 2, 4, 8`).
pub const SVGF_DEFAULT_ITERATIONS: u32 = 4;

/// Maximum supported À-Trous wavelet pass count (steps `1, 2, 4, 8, 16`).
pub const SVGF_MAX_ITERATIONS: u32 = 5;

/// Default normal-similarity exponent `phi_normal` preserving geometric creases.
pub const SVGF_DEFAULT_PHI_NORMAL: f32 = 64.0;

/// Default linear-depth edge-stopping sensitivity `phi_depth`.
pub const SVGF_DEFAULT_PHI_DEPTH: f32 = 1.0;

/// Default luminance variance edge-stopping sensitivity `phi_luma`.
pub const SVGF_DEFAULT_PHI_LUMA: f32 = 4.0;

/// One-dimensional half B3-spline À-Trous kernel weights `[center, +/-1, +/-2]`.
pub(crate) const SVGF_ATROUS_KERNEL_1D: [f32; 3] = [3.0 / 8.0, 1.0 / 4.0, 1.0 / 16.0];

/// Three-by-three Gaussian kernel weights used to stabilize variance estimates before edge-stopping.
pub(crate) const SVGF_VARIANCE_KERNEL_3X3: [f32; 3] = [1.0 / 4.0, 1.0 / 8.0, 1.0 / 16.0];

/// Minimum albedo floor avoiding division amplification when albedo demodulation is enabled.
pub(crate) const SVGF_ALBEDO_DEMOD_FLOOR: f32 = 0.03;

/// Small epsilon guarding edge-stopping denominators.
pub(crate) const SVGF_EPSILON: f32 = 1.0e-4;

/// Precomputed Euclidean offset lengths for the 5x5 À-Trous tap grid `[-2..=2] x [-2..=2]`.
pub(crate) const SVGF_ATROUS_STEP_DIST: [[f32; 3]; 3] = [
    [0.0, 1.0, 2.0],
    [1.0, SQRT_2, 2.236_068],
    [2.0, 2.236_068, 2.828_427],
];
