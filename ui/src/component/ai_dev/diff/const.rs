/// Default title for the left / previous file revision.
pub(crate) const DIFF_DEFAULT_OLD_TITLE: &str = "Original";
/// Default title for the right / updated file revision.
pub(crate) const DIFF_DEFAULT_NEW_TITLE: &str = "Modified";
/// Label for the Unified diff view mode toggle button.
pub(crate) const DIFF_BTN_UNIFIED: &str = "Unified";
/// Label for the Side-by-Side diff view mode toggle button.
pub(crate) const DIFF_BTN_SIDE_BY_SIDE: &str = "Side-by-Side";
/// Accessible label for the diff viewer root container.
pub(crate) const DIFF_A11Y_ROOT: &str = "Code diff viewer";
/// Label shown when both inputs are identical.
pub(crate) const DIFF_EMPTY_IDENTICAL: &str = "No differences found";
/// Default number of context lines retained around each changed hunk.
pub(crate) const DIFF_DEFAULT_CONTEXT_LINES: usize = 3;
/// Width of the stretched heading left accent bar in logical pixels.
pub(crate) const DIFF_ACCENT_BAR_WIDTH: f32 = 4.0;
/// Line-number gutter column width in logical pixels.
pub(crate) const DIFF_GUTTER_WIDTH: f32 = 38.0;
/// Row tint opacity for added and removed background washes.
pub(crate) const DIFF_ROW_TINT_ALPHA: u8 = 36;
/// Inline word highlight tint opacity for changed token spans.
pub(crate) const DIFF_WORD_TINT_ALPHA: u8 = 76;
/// Maximum DP cell budget before falling back to linear prefix/suffix matching on massive inputs.
pub(crate) const DIFF_MAX_DP_CELLS: usize = 160_000;
