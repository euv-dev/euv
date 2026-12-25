/// Default maximum tolerated latency or memory regression percentage for `euv bench --compare`.
pub const BENCH_DEFAULT_MAX_REGRESSION_PCT: u32 = 10;

/// JSON object key holding flat numeric benchmark metrics.
pub(crate) const BENCH_JSON_KEY_METRICS: &str = "metrics";

/// JSON object key holding verification suite objects in `VerifyProtocolReportV1`.
pub(crate) const BENCH_JSON_KEY_SUITES: &str = "suites";

/// JSON object key holding performance suite telemetry inside `suites`.
pub(crate) const BENCH_JSON_KEY_PERF: &str = "perf";

/// JSON object key holding measured numeric payload inside `MeasuredValue`.
pub(crate) const BENCH_JSON_KEY_VALUE: &str = "value";

/// Error message when a benchmark snapshot file does not exist.
pub(crate) const BENCH_ERR_MISSING_FILE: &str = "benchmark JSON file not found";

/// Error message when no comparable numeric metrics exist between baseline and current snapshots.
pub(crate) const BENCH_ERR_NO_METRICS: &str = "no overlapping numeric metrics to compare";

/// Pass badge printed in benchmark comparison summaries.
pub(crate) const BENCH_BADGE_PASS: &str = "PASS";

/// Regression failure badge printed in benchmark comparison summaries.
pub(crate) const BENCH_BADGE_FAIL: &str = "REGRESS";
