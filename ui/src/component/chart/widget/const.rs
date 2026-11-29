/// Overlay stack name for the `EuvEChart` fullscreen inspection modal.
pub(crate) const ECHART_FULLSCREEN_OVERLAY_NAME: &str = "EuvEChartFullscreen";

/// Accessible label for the Toolbox restore icon button.
pub(crate) const ECHART_BTN_RESTORE: &str = "Restore";

/// Accessible label for the Toolbox magic-type switcher icon button.
pub(crate) const ECHART_BTN_MAGIC_TYPE: &str = "Magic Type";

/// Accessible label for the Toolbox data-view toggle icon button.
pub(crate) const ECHART_BTN_DATA_VIEW: &str = "Data View";

/// Accessible label for the Toolbox fullscreen toggle icon button.
pub(crate) const ECHART_BTN_FULLSCREEN: &str = "Fullscreen";

/// Accessible label for the fullscreen overlay close icon button.
pub(crate) const ECHART_BTN_CLOSE: &str = "Close";

/// Default chart fullscreen header title when no `EuvChartTitle` is configured.
pub(crate) const ECHART_DEFAULT_MODAL_TITLE: &str = "Chart Inspector";

/// Inline DataView heading displayed when tabular inspection is active.
pub(crate) const ECHART_DATA_VIEW_TITLE: &str = "Data View";

/// Accessible label for the fullscreen chart zoom-out button.
pub(crate) const ECHART_BTN_ZOOM_OUT: &str = "Zoom Out";

/// Accessible label for the fullscreen chart zoom-reset button.
pub(crate) const ECHART_BTN_ZOOM_RESET: &str = "Reset Zoom";

/// Accessible label for the fullscreen chart zoom-in button.
pub(crate) const ECHART_BTN_ZOOM_IN: &str = "Zoom In";

/// Symbol displayed on the fullscreen chart zoom-out button.
pub(crate) const ECHART_ZOOM_MINUS: &str = "-";

/// Symbol displayed on the fullscreen chart zoom-in button.
pub(crate) const ECHART_ZOOM_PLUS: &str = "+";

/// Initial zoom label displayed on the fullscreen chart reset button.
pub(crate) const ECHART_ZOOM_INIT_LABEL: &str = "100%";

/// Minimum interactive zoom multiplier in fullscreen chart inspection.
pub(crate) const ECHART_ZOOM_MIN: f32 = 0.75;

/// Maximum interactive zoom multiplier in fullscreen chart inspection.
pub(crate) const ECHART_ZOOM_MAX: f32 = 2.5;

/// Zoom multiplier step applied per fullscreen chart zoom click.
pub(crate) const ECHART_ZOOM_STEP: f32 = 0.25;

/// Minimum logical inspection width in pixels for the fullscreen chart canvas.
pub(crate) const ECHART_MODAL_MIN_WIDTH: f32 = 640.0;

/// Minimum logical inspection height in pixels for the fullscreen chart canvas.
pub(crate) const ECHART_MODAL_MIN_HEIGHT: f32 = 460.0;

/// Standard fullscreen modal open/close transition duration in seconds.
pub(crate) const ECHART_MODAL_FADE_SECS: f32 = 0.30;

/// Maximum logical height in pixels for the inline scrollable DataView table container.
pub(crate) const ECHART_DATA_VIEW_MAX_HEIGHT: f32 = 260.0;

/// Minimum logical column width in pixels for DataView table cells so headers and values never crush.
pub(crate) const ECHART_DATA_VIEW_MIN_COL_W: f32 = 96.0;

/// Maximum logical column width in pixels for DataView table cells.
pub(crate) const ECHART_DATA_VIEW_MAX_COL_W: f32 = 220.0;
