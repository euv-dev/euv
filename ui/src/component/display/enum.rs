use super::*;

/// Semantic tone for `EuvBadge` and `EuvAlert`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvTone {
    /// Neutral default tone.
    #[default]
    Neutral,
    /// Brand primary emphasis tone.
    Primary,
    /// Positive success tone.
    Success,
    /// Caution warning tone.
    Warning,
    /// Error / destructive tone.
    Destructive,
    /// Caller-supplied custom `(bg, fg, border)` surface colors.
    Custom(SurfaceColors),
}
