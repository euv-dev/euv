use super::*;

/// Completion status recorded for one concrete target inside a multi-platform build pipeline run.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum TargetBuildStatus {
    /// Target built, verified, and packaged without errors.
    Passed,
    /// Target skipped cleanly under `--skip-unavailable` because host OS or SDK prerequisites are missing.
    SkippedUnavailable,
    /// Target failed during compilation, packaging, or verification.
    Failed,
}
