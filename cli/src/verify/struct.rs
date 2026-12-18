use super::*;

/// Parsed options configuring an `euv verify` protocol execution.
#[derive(Clone, Data, Debug, Default, PartialEq)]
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
    /// Optional previous-round report JSON file path for hard observable metric diffing.
    #[get(skip)]
    pub(crate) compare: Option<PathBuf>,
    /// Sweep all 7 canonical responsive viewports under strict zero-warning auditing.
    #[get(type(copy))]
    pub(crate) viewports: bool,
    /// Abort remaining suites on the first suite failure.
    #[get(type(copy))]
    pub(crate) fail_fast: bool,
    /// Print raw JSON report to stdout instead of the tabular summary.
    #[get(type(copy))]
    pub(crate) json: bool,
    /// Query `GET /ai/diagnostics` from `--live-url` and print pretty JSON.
    #[get(type(copy))]
    pub(crate) diagnostics: bool,
    /// Send a raw `AiSchemaRequest` JSON body to `POST /ai/query` on `--live-url`.
    #[get(skip)]
    pub(crate) query: Option<String>,
}
