/// Logical pixel width and height of the canonical 24x24 vector fullscreen icon canvas.
pub const FULLSCREEN_BTN_ICON_SIZE: f32 = 16.0;

/// Canonical accessible label for entering fullscreen mode.
pub const FULLSCREEN_BTN_ENTER_LABEL: &str = "Fullscreen";

/// Canonical accessible label for exiting fullscreen mode.
pub const FULLSCREEN_BTN_EXIT_LABEL: &str = "Exit Fullscreen";

/// Unified auto-reset delay in milliseconds before a clicked Copy button reverts from checkmark back to Copy.
pub const COPY_FEEDBACK_RESET_MS: u64 = 1_800;

/// Starting scale multiplier for fullscreen portal enter transitions (strictly `1.0` so `PaintPass` occlusion culling activates on Frame 0).
pub const FULLSCREEN_PORTAL_ENTER_SCALE: f32 = 1.0;

/// Target scale multiplier for fullscreen portal exit transitions (strictly `1.0` to avoid full-viewport resize repaint storms).
pub const FULLSCREEN_PORTAL_EXIT_SCALE: f32 = 1.0;

/// Transition duration in seconds for lightweight inner fullscreen content fade-in (`140ms`).
pub const FULLSCREEN_PORTAL_TRANSITION_SECS: f32 = 0.14;

/// Minimum hit-target height in logical pixels for the prominent fullscreen exit pill button.
pub const FULLSCREEN_EXIT_BTN_MIN_HEIGHT: f32 = 36.0;

/// Minimum hit-target width in logical pixels for the prominent fullscreen exit pill button.
pub const FULLSCREEN_EXIT_BTN_MIN_WIDTH: f32 = 36.0;

/// Visible pill text label rendered beside the crisp close icon on `EuvFullscreenButton::exit`.
pub const FULLSCREEN_EXIT_BTN_TEXT: &str = "Exit";

/// Concise keyboard shortcut hint label displayed in fullscreen modal headers.
pub const FULLSCREEN_ESC_HINT: &str = "Esc";

/// Starting opacity for lightweight inner fullscreen content fade-in while the outer portal shell remains strictly opaque (`1.0`).
pub(crate) const FULLSCREEN_PORTAL_CONTENT_ENTER_OPACITY: f32 = 0.88;

/// Minimum border thickness in logical pixels for the high-contrast fullscreen exit pill button.
pub(crate) const FULLSCREEN_EXIT_BORDER_MIN_WIDTH: f32 = 1.5;

/// Minimum keyboard focus-ring width in logical pixels for fullscreen buttons.
pub(crate) const FULLSCREEN_FOCUS_RING_MIN_WIDTH: f32 = 2.0;

/// Horizontal gap in logical pixels between the close icon and `"Exit"` text inside the exit pill button.
pub(crate) const FULLSCREEN_EXIT_ICON_TEXT_GAP: f32 = 6.0;

/// Alpha overlay weight (`0..=255`) mixed from foreground onto border for high-contrast exit button borders.
pub(crate) const FULLSCREEN_EXIT_BORDER_CONTRAST_ALPHA: u8 = 96;

/// Normalized square icon coordinate grid dimension matching `EuvEChart` toolbox icons.
pub(crate) const FULLSCREEN_BTN_GRID_UNITS: f32 = 24.0;

/// Minimum inscribed icon square side length in logical pixels.
pub(crate) const FULLSCREEN_BTN_MIN_SIDE: f32 = 8.0;

/// Vector stroke width ratio relative to the inscribed icon square side length.
pub(crate) const FULLSCREEN_BTN_STROKE_RATIO: f32 = 0.095;

/// Minimum clamped vector stroke width in logical pixels.
pub(crate) const FULLSCREEN_BTN_STROKE_MIN: f32 = 1.3;

/// Maximum clamped vector stroke width in logical pixels.
pub(crate) const FULLSCREEN_BTN_STROKE_MAX: f32 = 2.0;

/// Corner bracket rounding ratio relative to stroke width.
pub(crate) const FULLSCREEN_BTN_ARM_RADIUS_RATIO: f32 = 0.45;

/// Minimum clamped corner bracket rounding radius in logical pixels.
pub(crate) const FULLSCREEN_BTN_ARM_RADIUS_MIN: f32 = 0.5;
