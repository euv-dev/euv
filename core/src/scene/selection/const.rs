use super::*;

/// Default translucent selection highlight tint readable across Light and Dark themes.
pub(crate) const DEFAULT_TEXT_SELECTION_COLOR: Color = Color::rgba(59, 130, 246, 88);

/// Fallback solid accent color for mobile selection caret stems and teardrop handles.
pub(crate) const TOUCH_SELECTION_ACCENT_FALLBACK: Color = Color::rgba(59, 130, 246, 255);

/// Visual teardrop bulb radius in logical pixels for mobile selection handles.
pub(crate) const TOUCH_SELECTION_HANDLE_RADIUS_DP: f32 = 8.0;

/// Vertical caret stem thickness in logical pixels for mobile selection handles.
pub(crate) const TOUCH_SELECTION_HANDLE_STEM_WIDTH_DP: f32 = 2.0;

/// Generous circular hit-test radius in logical pixels (`44x44px` >= `36x36px` touch target) around each teardrop handle.
pub(crate) const TOUCH_SELECTION_HANDLE_HIT_RADIUS_DP: f32 = 22.0;

/// Vertical offset from the selection line bottom to the teardrop bulb center in logical pixels.
pub(crate) const TOUCH_SELECTION_HANDLE_DROP_OFFSET_DP: f32 = 10.0;

/// Slight outward horizontal offset for start/end teardrop bulbs so adjacent handles never collide on short words.
pub(crate) const TOUCH_SELECTION_HANDLE_SPREAD_X_DP: f32 = 4.0;

/// Logical height of the floating Copy / Select All capsule toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_HEIGHT_DP: f32 = 38.0;

/// Logical width of the Copy button inside the floating selection capsule toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_COPY_WIDTH_DP: f32 = 76.0;

/// Logical width of the Select All button inside the floating selection capsule toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_SELECT_ALL_WIDTH_DP: f32 = 104.0;

/// Vertical clearance between the selection boundary and the floating toolbar in logical pixels.
pub(crate) const TOUCH_SELECTION_TOOLBAR_GAP_DP: f32 = 12.0;

/// Minimum logical viewport edge inset when clamping the floating selection toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_MARGIN_DP: f32 = 8.0;

/// Corner radius of the pill-shaped floating selection toolbar capsule.
pub(crate) const TOUCH_SELECTION_TOOLBAR_RADIUS_DP: f32 = 19.0;

/// Font size in logical pixels for labels inside the floating selection toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_FONT_SIZE_DP: f32 = 13.0;

/// Extra hit padding in logical pixels for taps on the floating selection toolbar buttons.
pub(crate) const TOUCH_SELECTION_TOOLBAR_HIT_PADDING_DP: f32 = 4.0;

/// High-contrast dark surface fill for the floating mobile selection toolbar capsule.
pub(crate) const TOUCH_SELECTION_TOOLBAR_BG: Color = Color::rgba(24, 24, 27, 244);

/// Subtle translucent border framing the floating mobile selection toolbar capsule.
pub(crate) const TOUCH_SELECTION_TOOLBAR_BORDER: Color = Color::rgba(255, 255, 255, 42);

/// Vertical divider color separating Copy and Select All inside the floating toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_DIVIDER: Color = Color::rgba(255, 255, 255, 48);

/// Crisp label foreground color inside the floating mobile selection toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_TEXT: Color = Color::rgba(250, 250, 250, 255);

/// Soft elevation shadow color cast beneath the floating mobile selection toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_SHADOW: Color = Color::rgba(0, 0, 0, 72);

/// Subtle inner highlight color drawn inside teardrop handle bulbs for contrast on dark surfaces.
pub(crate) const TOUCH_SELECTION_HANDLE_CORE: Color = Color::rgba(255, 255, 255, 225);

/// Label rendered on the Copy action button of the floating mobile selection toolbar.
pub(crate) const TOUCH_SELECTION_LABEL_COPY: &str = "Copy";

/// Label rendered on the Select All action button of the floating mobile selection toolbar.
pub(crate) const TOUCH_SELECTION_LABEL_SELECT_ALL: &str = "Select All";
