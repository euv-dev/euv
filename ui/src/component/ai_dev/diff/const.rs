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
/// Left gutter bar thickness marking added and removed diff lines in logical pixels.
pub(crate) const DIFF_GUTTER_ACCENT_WIDTH: f32 = 3.0;
/// Line-number gutter column width in logical pixels.
pub(crate) const DIFF_GUTTER_WIDTH: f32 = 38.0;
/// Diff sign (`+` / `-`) indicator column width in logical pixels.
pub(crate) const DIFF_SIGN_WIDTH: f32 = 18.0;
/// Exact fixed pinned gutter column width in logical pixels for single-column Unified mode (`accent + dual line numbers + padding/gap + sign`).
pub(crate) const DIFF_UNIFIED_GUTTER_COL_WIDTH: f32 = 109.0;
/// Exact fixed pinned gutter column width in logical pixels for each Side-by-Side pane (`accent + single line number + padding + sign`).
pub(crate) const DIFF_SIDE_GUTTER_COL_WIDTH: f32 = 67.0;
/// Uniform VS Code diff code row minimum height in logical pixels aligned with `EuvCodeBlock`.
pub(crate) const DIFF_LINE_HEIGHT: f32 = 22.0;
/// Code line height multiplier aligned with `EuvCodeBlock`.
pub(crate) const DIFF_CODE_LINE_HEIGHT: f32 = 1.62;
/// Row tint opacity for legacy `diff_line_colors` helper.
pub(crate) const DIFF_ROW_TINT_ALPHA: u8 = 36;
/// Inline word highlight tint opacity for legacy `diff_line_colors` helper.
pub(crate) const DIFF_WORD_TINT_ALPHA: u8 = 76;
/// Diagonal hatch spacing in logical pixels for unmatched Side-by-Side diff filler cells (`diffEditor.diagonalFill`).
pub(crate) const DIFF_DIAGONAL_STEP_PX: f32 = 8.0;
/// Diagonal hatch stroke width in logical pixels for unmatched Side-by-Side diff filler cells.
pub(crate) const DIFF_DIAGONAL_STROKE_PX: f32 = 1.0;
/// Minimum available logical width in pixels required for `DiffViewMode::Auto` to render two-column Side-by-Side layout before collapsing to single-column Unified.
pub(crate) const DIFF_SIDE_BY_SIDE_MIN_WIDTH: f32 = 760.0;
/// Inner interactive height in logical pixels for a collapsed unchanged hunk bar.
pub(crate) const DIFF_COLLAPSE_ROW_HEIGHT: f32 = 28.0;
/// Total height in logical pixels for a collapsed unchanged hunk bar including its 1px top and bottom borders.
pub(crate) const DIFF_COLLAPSE_TOTAL_HEIGHT: f32 = 30.0;
/// Bottom padding reserved below diff code rows so the single pane horizontal scrollbar never overlaps the last line of code.
pub(crate) const DIFF_HSCROLL_BOTTOM_PAD: f32 = 8.0;
/// Four-space expansion applied to horizontal tab characters inside rendered diff code spans.
pub(crate) const DIFF_TAB_SPACES: &str = "    ";
