use super::*;

pub(crate) const EMPTY_ICON_GLYPH: &str = "[ ]";
/// Fixed uniform VS Code Explorer row height in logical pixels for `EuvTree`.
pub(crate) const TREE_ROW_HEIGHT: f32 = 28.0;
/// Square bounding side length in logical pixels for native vector tree disclosure chevrons.
pub(crate) const TREE_CHEVRON_SIZE: f32 = 16.0;
/// Horizontal indentation step per depth level in logical pixels for `EuvTree`.
pub(crate) const TREE_INDENT_STEP: f32 = 16.0;
/// Combined chevron box width plus inline gap so leaf labels align cleanly with branch labels.
pub(crate) const TREE_CHEVRON_SLOT_WIDTH: f32 = TREE_CHEVRON_SIZE + SPACE_XS;

/// Precomputed `(cos, sin, alpha)` table for the 8 radial spokes rendered by `EuvSpinner`.
pub(crate) const SPINNER_SPOKES: [(f32, f32, f32); 8] = [
    (1.0, 0.0, 0.22 + 0.78 * (1.0 / 8.0)),
    (FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.22 + 0.78 * (2.0 / 8.0)),
    (0.0, 1.0, 0.22 + 0.78 * (3.0 / 8.0)),
    (-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.22 + 0.78 * (4.0 / 8.0)),
    (-1.0, 0.0, 0.22 + 0.78 * (5.0 / 8.0)),
    (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.22 + 0.78 * (6.0 / 8.0)),
    (0.0, -1.0, 0.22 + 0.78 * (7.0 / 8.0)),
    (FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 1.0),
];
