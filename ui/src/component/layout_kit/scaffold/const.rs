/// Default width of the 4px stretched heading accent bar in logical pixels.
pub(crate) const SCAFFOLD_ACCENT_BAR_WIDTH: f32 = 4.0;

/// Minimum height of the page heading accent bar in logical pixels.
pub(crate) const SCAFFOLD_HEADING_BAR_MIN_HEIGHT: f32 = 24.0;

/// Minimum height of the section heading accent bar in logical pixels.
pub(crate) const SECTION_HEADING_BAR_MIN_HEIGHT: f32 = 18.0;

/// Default aspect ratio for `EuvGameViewportFrame` (`16:9`).
pub(crate) const GAME_VIEWPORT_DEFAULT_ASPECT: f32 = 16.0 / 9.0;

/// Default minimum height for `EuvGameViewportFrame` in logical pixels.
pub(crate) const GAME_VIEWPORT_DEFAULT_MIN_HEIGHT: f32 = 320.0;

/// Maximum inline height for `EuvGameViewportFrame` in logical pixels.
pub(crate) const GAME_VIEWPORT_MAX_INLINE_HEIGHT: f32 = 680.0;

/// Reserved viewport height for surrounding page chrome when sizing game stages.
pub(crate) const GAME_VIEWPORT_CHROME_RESERVE: f32 = 280.0;

/// Square logical pixel size of the viewport fullscreen toggle button.
pub(crate) const GAME_VIEWPORT_FS_BTN_SIZE: f32 = 36.0;

/// Logical pixel size of the vector icon inside the fullscreen toggle button.
pub(crate) const GAME_VIEWPORT_FS_ICON_SIZE: f32 = 16.0;

/// Minimum logical width of the control column inside horizontal `EuvSettingRow`.
pub(crate) const SETTING_ROW_MIN_CONTROL_WIDTH: f32 = 120.0;

/// Overlay stack registration name for `EuvGameViewportFrame` fullscreen portal.
pub(crate) const GAME_VIEWPORT_OVERLAY_NAME: &str = "EuvGameViewportFrameFullscreen";

/// Accessibility label for the `EuvSection` collapse toggle button.
pub(crate) const SECTION_TOGGLE_A11Y_LABEL: &str = "Toggle section visibility";

/// Collapsed indicator text rendered on a collapsible `EuvSection` toggle button.
pub(crate) const SECTION_LABEL_EXPAND: &str = "Expand";

/// Expanded indicator text rendered on a collapsible `EuvSection` toggle button.
pub(crate) const SECTION_LABEL_COLLAPSE: &str = "Collapse";

/// Accessibility label for the button entering `EuvGameViewportFrame` fullscreen mode.
pub(crate) const GAME_VIEWPORT_ENTER_FS_LABEL: &str = "Enter fullscreen viewport";

/// Accessibility label for the button exiting `EuvGameViewportFrame` fullscreen mode.
pub(crate) const GAME_VIEWPORT_EXIT_FS_LABEL: &str = "Exit fullscreen viewport";

/// Default accessibility label for `EuvGameViewportFrame` when no title is provided.
pub(crate) const GAME_VIEWPORT_DEFAULT_LABEL: &str = "Interactive viewport stage";
