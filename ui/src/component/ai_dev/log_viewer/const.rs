/// Placeholder for the log substring search input.
pub(crate) const LOG_SEARCH_PLACEHOLDER: &str = "Filter logs by message or source...";
/// Filter chip label for Trace entries.
pub(crate) const LOG_LVL_TRACE: &str = "TRACE";
/// Filter chip label for Debug entries.
pub(crate) const LOG_LVL_DEBUG: &str = "DEBUG";
/// Filter chip label for Info entries.
pub(crate) const LOG_LVL_INFO: &str = "INFO";
/// Filter chip label for Warn entries.
pub(crate) const LOG_LVL_WARN: &str = "WARN";
/// Filter chip label for Error entries.
pub(crate) const LOG_LVL_ERROR: &str = "ERROR";
/// Fallback chip label for `LogLevel::Custom` when the caller supplies an empty tag.
pub(crate) const LOG_LVL_CUSTOM: &str = "CUSTOM";
/// Toggle label when auto-following the log tail is active.
pub(crate) const LOG_BTN_FOLLOWING: &str = "Following";
/// Toggle label when auto-following is paused.
pub(crate) const LOG_BTN_PAUSED: &str = "Paused";
/// Button label to copy visible filtered logs.
pub(crate) const LOG_BTN_COPY: &str = "Copy";
/// Button label shown transiently after copying filtered logs.
pub(crate) const LOG_BTN_COPIED: &str = "Copied";
/// Button label to clear the log buffer.
pub(crate) const LOG_BTN_CLEAR: &str = "Clear";
/// Empty state text when no logs match current filters.
pub(crate) const LOG_EMPTY_TEXT: &str = "No log entries match active filters";
/// Accessible label for the log viewer region.
pub(crate) const LOG_A11Y_ROOT: &str = "Virtualized streaming log console";
/// Default log viewport height in logical pixels.
pub(crate) const LOG_DEFAULT_VIEWPORT_HEIGHT: f32 = 320.0;
/// Default fixed height per virtualized log row in logical pixels.
pub(crate) const LOG_DEFAULT_ROW_HEIGHT: f32 = 26.0;
/// Minimum fixed height per virtualized log row in logical pixels ensuring crisp single-line badges.
pub(crate) const LOG_MIN_ROW_HEIGHT: f32 = 24.0;
/// Compact level pill width in logical pixels for aligned virtualized log rows.
pub(crate) const LOG_BADGE_WIDTH: f32 = 46.0;
/// Compact level pill height in logical pixels centered inside each virtualized log row.
pub(crate) const LOG_BADGE_HEIGHT: f32 = 18.0;
/// Extra overscan rows materialized above and below the visible log window.
pub(crate) const LOG_DEFAULT_OVERSCAN: usize = 4;
/// Width of the timestamp column in logical pixels.
pub(crate) const LOG_TS_COL_WIDTH: f32 = 74.0;
/// Width of the source module column in logical pixels.
pub(crate) const LOG_SRC_COL_WIDTH: f32 = 76.0;
/// Stretched heading accent bar width in logical pixels.
pub(crate) const LOG_ACCENT_BAR_WIDTH: f32 = 4.0;
/// Upward scroll delta threshold that automatically pauses follow-tail.
pub(crate) const LOG_SCROLL_UNPIN_THRESHOLD: f32 = -1.0;
