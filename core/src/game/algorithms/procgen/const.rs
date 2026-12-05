/// Maximum number of distinct tiles supported by compact 128-bit WFC masks.
pub(crate) const WFC_MAX_TILES: usize = 128;

/// 2D Simplex skew factor `0.5 * (sqrt(3) - 1)`.
pub(crate) const SIMPLEX_F2: f32 = 0.366_025_42;

/// 2D Simplex unskew factor `(3 - sqrt(3)) / 6`.
pub(crate) const SIMPLEX_G2: f32 = 0.211_324_87;

/// 3D Simplex skew factor `1 / 3`.
pub(crate) const SIMPLEX_F3: f32 = 1.0 / 3.0;

/// 3D Simplex unskew factor `1 / 6`.
pub(crate) const SIMPLEX_G3: f32 = 1.0 / 6.0;

/// Default central finite-difference step for curl noise derivatives.
pub(crate) const CURL_DEFAULT_EPS: f32 = 1e-3;

/// Default Bridson candidate sample count per active point in Poisson-disk sampling.
pub(crate) const POISSON_DEFAULT_K: usize = 30;

/// Default backtracking budget for `WfcSolver2D`.
pub(crate) const WFC_DEFAULT_BACKTRACKS: usize = 4096;
