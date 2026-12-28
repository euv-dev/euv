use super::*;

/// Priority level tag displayed on a `EuvKanbanCard`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvKanbanPriority {
    /// Low priority backlog work.
    Low,
    /// Standard priority work.
    #[default]
    Medium,
    /// Elevated priority work.
    High,
    /// Critical urgent escalation.
    Urgent,
    /// Caller-supplied custom priority badge surface colors.
    Custom(SurfaceColors),
}
