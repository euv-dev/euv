/// Logical pixel width and height of the canonical 24x24 vector fullscreen icon canvas.
pub const FULLSCREEN_BTN_ICON_SIZE: f32 = 16.0;

/// Canonical accessible label for entering fullscreen mode.
pub const FULLSCREEN_BTN_ENTER_LABEL: &str = "Fullscreen";

/// Canonical accessible label for exiting fullscreen mode.
pub const FULLSCREEN_BTN_EXIT_LABEL: &str = "Exit Fullscreen";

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
