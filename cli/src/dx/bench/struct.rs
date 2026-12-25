use super::*;

/// Per-metric comparison delta between a baseline benchmark snapshot and the current run.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct BenchMetricDelta {
    /// Canonical metric key name.
    pub(crate) metric: String,
    /// Baseline reference value.
    #[get(type(copy))]
    pub(crate) baseline: f64,
    /// Current measured value.
    #[get(type(copy))]
    pub(crate) current: f64,
    /// Percentage change relative to `baseline` (positive = slower/higher).
    #[get(type(copy))]
    pub(crate) delta_pct: f64,
    /// `true` when `delta_pct` exceeded the allowed regression ceiling.
    #[get(type(copy))]
    pub(crate) regressed: bool,
}

/// Structured regression gate report returned by `euv bench --compare`.
#[derive(Clone, Debug, Deserialize, Getter, New, PartialEq, Serialize)]
pub struct BenchCompareReport {
    /// Baseline benchmark JSON path.
    pub(crate) baseline_path: PathBuf,
    /// Current benchmark JSON path.
    pub(crate) current_path: PathBuf,
    /// Configured maximum allowed positive regression percentage.
    #[get(type(copy))]
    pub(crate) max_regression_pct: f64,
    /// `true` when every overlapping metric remained within the regression ceiling.
    #[get(type(copy))]
    pub(crate) passed: bool,
    /// Lexicographically sorted per-metric comparison deltas.
    pub(crate) deltas: Vec<BenchMetricDelta>,
}
