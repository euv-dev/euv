/// Semantic outcome status rendered by `EuvResult`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvResultStatus {
    /// Positive completion or verification outcome.
    Success,
    /// Neutral informational outcome.
    #[default]
    Info,
    /// Attention or cautionary outcome.
    Warning,
    /// Failure or error outcome.
    Error,
}
