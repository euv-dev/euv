use super::*;

/// Status indicator badge emitted in human-readable CLI summaries and tables.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum StatusBadge {
    /// Step or check succeeded.
    Pass,
    /// Step was skipped because prerequisites were unavailable or opted out.
    Skip,
    /// Step or check failed.
    Fail,
    /// Step completed with non-fatal warnings.
    Warn,
    /// Informational status line.
    Info,
}
