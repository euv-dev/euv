use super::*;

/// Timing and status record for one CLI execution step.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct StepTiming {
    /// Human-readable step or target label.
    pub(crate) label: String,
    /// Completion status badge.
    #[get(type(copy))]
    pub(crate) status: StatusBadge,
    /// Wall-clock duration in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u128,
    /// Optional artifact path, skip reason, or diagnostic note.
    pub(crate) detail: String,
}

/// Metrics returned after executing a child command via `run_command_streaming`.
#[derive(Clone, Debug, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub struct CommandRunMetrics {
    /// Executed program binary name.
    pub(crate) program: String,
    /// Forwarded argument vector.
    pub(crate) args: Vec<String>,
    /// Process exit status code (`0` on success).
    #[get(type(copy))]
    pub(crate) exit_code: i32,
    /// Wall-clock execution duration in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: u128,
}

/// Pure-Rust aligned terminal table builder for human-first CLI summaries.
#[derive(Clone, Debug, Default, Eq, Getter, PartialEq)]
pub struct TerminalTable {
    /// Column header labels.
    pub(crate) headers: Vec<String>,
    /// Data rows aligned against `headers`.
    pub(crate) rows: Vec<Vec<String>>,
}
