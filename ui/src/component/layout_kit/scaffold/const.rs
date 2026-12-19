/// Default width of the 4px stretched heading accent bar in logical pixels.
pub(crate) const SCAFFOLD_ACCENT_BAR_WIDTH: f32 = 4.0;

/// Minimum height of the page heading accent bar in logical pixels.
pub(crate) const SCAFFOLD_HEADING_BAR_MIN_HEIGHT: f32 = 24.0;

/// Minimum height of the section heading accent bar in logical pixels.
pub(crate) const SECTION_HEADING_BAR_MIN_HEIGHT: f32 = 18.0;

/// Minimum logical width of the leading title column in `EuvSection` before trailing actions wrap onto a second line.
pub(crate) const SECTION_HEADING_LEAD_MIN_WIDTH: f32 = 140.0;

/// Default aspect ratio for `EuvGameViewportFrame` (`16:9`).
pub(crate) const GAME_VIEWPORT_DEFAULT_ASPECT: f32 = 16.0 / 9.0;

/// Default minimum height for `EuvGameViewportFrame` in logical pixels.
pub(crate) const GAME_VIEWPORT_DEFAULT_MIN_HEIGHT: f32 = 320.0;

/// Maximum inline height for `EuvGameViewportFrame` in logical pixels.
pub(crate) const GAME_VIEWPORT_MAX_INLINE_HEIGHT: f32 = 680.0;

/// Reserved viewport height for surrounding page chrome when sizing game stages.
pub(crate) const GAME_VIEWPORT_CHROME_RESERVE: f32 = 280.0;

/// Minimum logical width of the control column inside horizontal `EuvSettingRow`.
pub(crate) const SETTING_ROW_MIN_CONTROL_WIDTH: f32 = 120.0;

/// Maximum percentage width of the control column inside horizontal `EuvSettingRow` so the copy column never collapses to zero width.
pub(crate) const SETTING_ROW_MAX_CONTROL_PERCENT: f32 = 55.0;

/// Overlay stack registration name for `EuvGameViewportFrame` fullscreen portal.
pub(crate) const GAME_VIEWPORT_OVERLAY_NAME: &str = "EuvGameViewportFrameFullscreen";

/// Accessibility label for the `EuvSection` collapse toggle button.
pub(crate) const SECTION_TOGGLE_A11Y_LABEL: &str = "Toggle section visibility";

/// Collapsed indicator text rendered on a collapsible `EuvSection` toggle button.
pub(crate) const SECTION_LABEL_EXPAND: &str = "Expand";

/// Expanded indicator text rendered on a collapsible `EuvSection` toggle button.
pub(crate) const SECTION_LABEL_COLLAPSE: &str = "Collapse";

/// Default accessibility label for `EuvGameViewportFrame` when no title is provided.
pub(crate) const GAME_VIEWPORT_DEFAULT_LABEL: &str = "Interactive viewport stage";
