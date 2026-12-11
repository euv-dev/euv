/// Maximum detached virtual-list nodes batched before scene-graph recycling.
pub(crate) const VIRTUAL_LIST_RECYCLE_BATCH_MAX: usize = 8;

/// Maximum detached virtual-list nodes batched when rows contain nested children.
pub(crate) const VIRTUAL_LIST_RECYCLE_BATCH_COMPACT: usize = 4;

/// Default minimum column width in logical pixels for `EuvTable`.
pub(crate) const TABLE_COL_MIN_WIDTH: f32 = 96.0;

/// Maximum automatic column width in logical pixels before long prose wraps cleanly without ellipsis.
pub(crate) const TABLE_COL_MAX_WIDTH: f32 = 460.0;

/// Extra horizontal padding allowance added to measured table cell text width in logical pixels.
pub(crate) const TABLE_CELL_H_PAD_ALLOWANCE: f32 = 38.0;

/// Default maximum inline preview height in logical pixels for vertically scrollable `EuvTable` viewports.
pub(crate) const TABLE_INLINE_MAX_HEIGHT: f32 = 360.0;

/// Header font size in logical pixels for `EuvTable`.
pub(crate) const TABLE_HEADER_FONT_SIZE: f32 = 12.0;

/// Body cell font size in logical pixels for `EuvTable`.
pub(crate) const TABLE_BODY_FONT_SIZE: f32 = 13.0;

/// Toolbar label prefix displayed in the `EuvTable` header bar.
pub(crate) const TABLE_HEADER_TITLE: &str = "Table";

/// Accessibility label for the `EuvTable` fullscreen toggle button.
pub(crate) const TABLE_BUTTON_FULLSCREEN: &str = "Fullscreen";

/// Accessibility label for the `EuvTable` fullscreen modal close button.
pub(crate) const TABLE_BUTTON_CLOSE: &str = "Close";

/// Overlay stack identifier for the `EuvTable` fullscreen modal portal.
pub(crate) const TABLE_FULLSCREEN_OVERLAY_NAME: &str = "EuvTableFullscreen";
