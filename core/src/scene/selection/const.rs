use super::*;

/// Default translucent selection highlight tint readable across Light and Dark themes.
pub(crate) const DEFAULT_TEXT_SELECTION_COLOR: Color = Color::rgba(59, 130, 246, 88);

/// Fallback solid accent color for mobile selection caret stems and teardrop handles.
pub(crate) const TOUCH_SELECTION_ACCENT_FALLBACK: Color = Color::rgba(24, 24, 27, 255);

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

/// Uniform inner inset padding and inter-item spacing in logical pixels (`CONTROL_INSET = 4.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_INSET_DP: f32 = 4.0;

/// Inner interactive button height in logical pixels (`control_sm = 30.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_BUTTON_HEIGHT_DP: f32 = 30.0;

/// Horizontal padding inside each toolbar action button in logical pixels (`SPACE_MD = 12.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_BUTTON_PADDING_X_DP: f32 = 12.0;

/// Logical width of the Copy button inside the floating selection toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_COPY_WIDTH_DP: f32 = 64.0;

/// Logical width of the Select All button inside the floating selection toolbar.
pub(crate) const TOUCH_SELECTION_TOOLBAR_SELECT_ALL_WIDTH_DP: f32 = 92.0;

/// Structural hairline divider width in logical pixels (`border_width = 1.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_DIVIDER_WIDTH_DP: f32 = 1.0;

/// Structural outer border width in logical pixels (`border_width = 1.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_BORDER_WIDTH_DP: f32 = 1.0;

/// Vertical clearance between the selection boundary and the floating toolbar in logical pixels (`SPACE_MD = 12.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_GAP_DP: f32 = 12.0;

/// Minimum logical viewport edge inset when clamping the floating selection toolbar (`SPACE_SM = 8.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_MARGIN_DP: f32 = 8.0;

/// Outer corner radius of the floating selection toolbar (`radius_lg = 8.0`, matching `EuvContextMenu` / `EuvPopover`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_RADIUS_DP: f32 = 8.0;

/// Concentric inner button corner radius (`concentric_radius(radius_lg, CONTROL_INSET) = 4.0`).
pub(crate) const TOUCH_SELECTION_TOOLBAR_INNER_RADIUS_DP: f32 = 4.0;

/// Font size in logical pixels for labels inside the floating selection toolbar (matching menu items).
pub(crate) const TOUCH_SELECTION_TOOLBAR_FONT_SIZE_DP: f32 = 13.0;

/// Extra hit padding in logical pixels for taps on the floating selection toolbar buttons.
pub(crate) const TOUCH_SELECTION_TOOLBAR_HIT_PADDING_DP: f32 = 4.0;

/// Default elevated card surface fill aligned with project Neutral Light `palette.card`.
pub(crate) const TOUCH_SELECTION_TOOLBAR_BG: Color = Color::rgba(255, 255, 255, 255);

/// Default structural 1px border aligned with project Neutral Light `palette.border`.
pub(crate) const TOUCH_SELECTION_TOOLBAR_BORDER: Color = Color::rgba(228, 228, 231, 255);

/// Default vertical hairline divider aligned with project Neutral Light `palette.border`.
pub(crate) const TOUCH_SELECTION_TOOLBAR_DIVIDER: Color = Color::rgba(228, 228, 231, 255);

/// Default label foreground ink aligned with project Neutral Light `palette.card_foreground`.
pub(crate) const TOUCH_SELECTION_TOOLBAR_TEXT: Color = Color::rgba(9, 9, 11, 255);

/// Default pressed/active item surface aligned with project Neutral Light `palette.accent`.
pub(crate) const TOUCH_SELECTION_TOOLBAR_ACTIVE_BG: Color = Color::rgba(244, 244, 245, 255);

/// Default floating elevation shadow color aligned with project Light `geometry.shadow_md`.
pub(crate) const TOUCH_SELECTION_TOOLBAR_SHADOW_COLOR: Color = Color::rgba(0, 0, 0, 28);

/// Default inner highlight dot color inside teardrop handle bulbs aligned with `palette.primary_foreground`.
pub(crate) const TOUCH_SELECTION_HANDLE_CORE: Color = Color::rgba(250, 250, 250, 255);

/// Label rendered on the Copy action button of the floating mobile selection toolbar.
pub(crate) const TOUCH_SELECTION_LABEL_COPY: &str = "Copy";

/// Label rendered on the Select All action button of the floating mobile selection toolbar.
pub(crate) const TOUCH_SELECTION_LABEL_SELECT_ALL: &str = "Select All";
