use super::*;

/// Control height, typography, and horizontal padding preset for `EuvInput`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum EuvInputSize {
    /// Compact single-line input matching `ThemeGeometry::control_sm`.
    Sm,
    /// Standard single-line input matching `ThemeGeometry::control_md` (default).
    #[default]
    Md,
    /// Prominent single-line input matching `ThemeGeometry::control_lg`.
    Lg,
    /// Caller-supplied custom input geometry metrics.
    Custom(CustomInputMetrics),
}
