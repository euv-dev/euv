/// Control height, typography, and horizontal padding preset for `EuvInput`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvInputSize {
    /// Compact single-line input matching `ThemeGeometry::control_sm`.
    Sm,
    /// Standard single-line input matching `ThemeGeometry::control_md` (default).
    #[default]
    Md,
    /// Prominent single-line input matching `ThemeGeometry::control_lg`.
    Lg,
}
