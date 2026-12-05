/// Default vertical scroll threshold in logical pixels before `EuvBackToTop` appears.
pub(crate) const BACK_TO_TOP_DEFAULT_THRESHOLD: f32 = 240.0;

/// Logical pixel size of the vector up-arrow glyph inside `EuvBackToTop`.
pub(crate) const BACK_TO_TOP_ICON_SIZE: f32 = 16.0;

/// Bottom/right edge inset in logical pixels for floating `EuvBackToTop`.
pub(crate) const BACK_TO_TOP_EDGE_OFFSET: f32 = 20.0;

/// Width in logical pixels of the left active rail inside `EuvAnchorNav`.
pub(crate) const ANCHOR_NAV_RAIL_WIDTH: f32 = 3.0;

/// Horizontal indent step per nesting depth inside `EuvAnchorNav`.
pub(crate) const ANCHOR_NAV_INDENT_STEP: f32 = 12.0;

/// Default diagonal angle in degrees for `EuvWatermark`.
pub(crate) const WATERMARK_DEFAULT_ANGLE_DEG: f32 = -24.0;

/// Default watermark opacity in `[0.0, 1.0]`.
pub(crate) const WATERMARK_DEFAULT_OPACITY: f32 = 0.14;

/// Default horizontal tile spacing in logical pixels for `EuvWatermark`.
pub(crate) const WATERMARK_DEFAULT_SPACING_X: f32 = 180.0;

/// Default vertical tile spacing in logical pixels for `EuvWatermark`.
pub(crate) const WATERMARK_DEFAULT_SPACING_Y: f32 = 110.0;

/// Default watermark font size in logical pixels.
pub(crate) const WATERMARK_DEFAULT_FONT_SIZE: f32 = 14.0;

/// Minimum allowed watermark tile horizontal spacing in logical pixels.
pub(crate) const WATERMARK_MIN_SPACING_X: f32 = 64.0;

/// Minimum allowed watermark tile vertical spacing in logical pixels.
pub(crate) const WATERMARK_MIN_SPACING_Y: f32 = 40.0;

/// Default label and accessibility text for `EuvBackToTop`.
pub(crate) const BACK_TO_TOP_DEFAULT_LABEL: &str = "Back to top";

/// Default heading title for `EuvAnchorNav` when none is specified.
pub(crate) const ANCHOR_NAV_DEFAULT_TITLE: &str = "On This Page";

/// Accessibility label for `EuvToolbar`.
pub(crate) const TOOLBAR_A11Y_LABEL: &str = "Action toolbar";

/// Accessibility label for `EuvActionBar`.
pub(crate) const ACTION_BAR_A11Y_LABEL: &str = "Action bar";

/// Accessibility label for `EuvAffix`.
pub(crate) const AFFIX_A11Y_LABEL: &str = "Pinned container";

/// Accessibility label for `EuvWatermark`.
pub(crate) const WATERMARK_A11Y_LABEL: &str = "Decorative watermark overlay";
