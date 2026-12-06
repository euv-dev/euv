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
/// Uniform VS Code diff code row minimum height in logical pixels aligned with `EuvCodeBlock`.
pub(crate) const DIFF_LINE_HEIGHT: f32 = 22.0;
/// Code line height multiplier aligned with `EuvCodeBlock`.
pub(crate) const DIFF_CODE_LINE_HEIGHT: f32 = 1.62;
/// Row tint opacity for added and removed background washes.
pub(crate) const DIFF_ROW_TINT_ALPHA: u8 = 36;
/// Gutter tint opacity for added and removed line-number columns in VS Code diff view.
pub(crate) const DIFF_GUTTER_TINT_ALPHA: u8 = 50;
/// Inline word highlight tint opacity for changed token spans.
pub(crate) const DIFF_WORD_TINT_ALPHA: u8 = 76;
/// Subtle blank filler tint opacity for unmatched Side-by-Side diff rows.
pub(crate) const DIFF_BLANK_TINT_ALPHA: u8 = 38;
/// Maximum DP cell budget before falling back to linear prefix/suffix matching on massive inputs.
pub(crate) const DIFF_MAX_DP_CELLS: usize = 160_000;
/// File extension suffix for Rust source files.
pub(crate) const DIFF_EXT_RS: &str = ".rs";
/// File extension suffix for JSON source files.
pub(crate) const DIFF_EXT_JSON: &str = ".json";
/// File extension suffix for TOML configuration files.
pub(crate) const DIFF_EXT_TOML: &str = ".toml";
/// File extension suffix for YAML configuration files.
pub(crate) const DIFF_EXT_YAML: &str = ".yaml";
/// Short file extension suffix for YAML configuration files.
pub(crate) const DIFF_EXT_YML: &str = ".yml";
/// File extension suffix for unified diff files.
pub(crate) const DIFF_EXT_DIFF: &str = ".diff";
/// File extension suffix for patch files.
pub(crate) const DIFF_EXT_PATCH: &str = ".patch";
/// Canonical display badge for Rust code diffs.
pub(crate) const DIFF_LANG_RUST_BADGE: &str = "RUST";
/// Canonical display badge for JSON code diffs.
pub(crate) const DIFF_LANG_JSON_BADGE: &str = "JSON";
/// Canonical display badge for TOML code diffs.
pub(crate) const DIFF_LANG_TOML_BADGE: &str = "TOML";
/// Canonical display badge for YAML code diffs.
pub(crate) const DIFF_LANG_YAML_BADGE: &str = "YAML";
/// Canonical display badge for unified diff text.
pub(crate) const DIFF_LANG_DIFF_BADGE: &str = "DIFF";
