use super::*;

/// Parsed options configuring an `euv verify` protocol execution.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct VerifyCliOptions {
    /// Suite filter to run (`All`, `Ui`, `Interaction`, `Perf`, `Visual`, `ThreeD`).
    #[get(type(copy))]
    pub(crate) suite: VerifySuiteFilter,
    /// Optional explicit baseline JSON file path.
    #[get(skip)]
    pub(crate) baseline: Option<PathBuf>,
    /// Optional live `DevAutomationBridge` HTTP base URL.
    #[get(skip)]
    pub(crate) live_url: Option<String>,
    /// Optional output path where pretty JSON report will be written.
    #[get(skip)]
    pub(crate) json_out: Option<PathBuf>,
    /// Abort remaining suites on the first suite failure.
    #[get(type(copy))]
    pub(crate) fail_fast: bool,
    /// Print raw JSON report to stdout instead of the tabular summary.
    #[get(type(copy))]
    pub(crate) json: bool,
}
