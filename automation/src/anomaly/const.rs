use super::*;

/// Number of UI anomaly rules evaluated by the automation auditor.
pub const UI_ANOMALY_RULE_COUNT: usize = UiAnomalyRule::ALL.len();
/// Default minimum inset in logical pixels between a bordered rounded parent card and a nested bordered child panel/table.
pub const ANOMALY_DEFAULT_MIN_NESTED_INSET: f32 = 4.0;
/// Default WCAG 2.1 hard error contrast floor ratio (`3.0:1`).
pub const ANOMALY_DEFAULT_MIN_CONTRAST_ERROR: f32 = 3.0;
/// Default tolerance in logical pixels for safe-area collision checks.
pub const ANOMALY_DEFAULT_SAFE_AREA_TOLERANCE: f32 = 1.0;
/// Default tolerance in logical pixels for unscrollable `Overflow::Hidden` clipping checks.
pub const ANOMALY_DEFAULT_CLIP_OVERFLOW_TOLERANCE: f32 = 2.0;
/// Default maximum allowed height delta in logical pixels among sibling toolbar controls.
pub const ANOMALY_DEFAULT_MAX_CONTROL_HEIGHT_DELTA: f32 = 2.5;
/// Default WCAG 2.1 AA normal-body text contrast warning threshold (`4.5:1`).
pub const ANOMALY_DEFAULT_MIN_CONTRAST_NORMAL_TEXT: f32 = 4.5;
/// Default tolerance in logical pixels for normal-flow sibling overlap checks.
pub const ANOMALY_DEFAULT_SIBLING_OVERLAP_TOLERANCE: f32 = 1.0;
/// Default tolerance in logical pixels for child protrusion beyond a bordered parent card.
pub const ANOMALY_DEFAULT_EDGE_PROTRUSION_TOLERANCE: f32 = 1.0;
/// Default tolerance in logical pixels for painted display-list `TextRun` overlap checks.
pub const ANOMALY_DEFAULT_PAINTED_TEXT_OVERLAP_TOLERANCE: f32 = 2.0;
/// Default maximum vertical center drift in logical pixels among sibling toolbar controls in a single horizontal row.
pub const ANOMALY_DEFAULT_MAX_ROW_ALIGNMENT_DRIFT: f32 = 4.0;
/// Default maximum unexpected top blank void in logical pixels before content begins below top chrome.
pub const ANOMALY_DEFAULT_MAX_TOP_BLANK_VOID: f32 = 140.0;
/// Default maximum bounds drift in logical pixels tolerated across consecutive idle frames.
pub const ANOMALY_DEFAULT_IDLE_JITTER_TOLERANCE: f32 = 0.5;
/// Default per-channel RGBA8 tolerance used when comparing live and fresh-reference framebuffers for ghost pixels.
pub const ANOMALY_DEFAULT_GHOST_CHANNEL_TOLERANCE: u8 = 1;
/// Default maximum empty vertical interior void in logical pixels allowed inside a styled card.
pub const ANOMALY_DEFAULT_MAX_INTERIOR_BLANK_VOID: f32 = 200.0;
/// Default minimum fraction of card inner height a blank vertical span must occupy before flagging `InteriorBlankVoid`.
pub const ANOMALY_DEFAULT_MIN_INTERIOR_VOID_RATIO: f32 = 0.55;
/// Default maximum vertical gap in logical pixels between a single-line input and a stacked orphan action button directly beneath it.
pub const ANOMALY_DEFAULT_MAX_ORPHAN_INPUT_BTN_GAP: f32 = 20.0;
/// Default maximum viewport area fraction covered by a portal/overlay `DrawCommand::BackdropBlur` before flagging `ExcessiveBackdropBlur`.
pub const ANOMALY_DEFAULT_MAX_PORTAL_BLUR_AREA_RATIO: f32 = 0.25;
/// Default maximum allowed logical pixel drift between a scrollbar thumb edge and its visible clip boundary.
pub const ANOMALY_DEFAULT_MAX_SCROLLBAR_DRIFT: f32 = 4.0;
/// Default maximum allowed logical pixel drift of a scrollbar axis coordinate across perpendicular scroll positions.
pub const ANOMALY_DEFAULT_MAX_SCROLLBAR_INVARIANCE_DRIFT: f32 = 1.0;

pub(crate) const RULE_CODE_CONTRAST_FLOOR: &str = "contrast_floor";
pub(crate) const RULE_CODE_SIBLING_OVERLAP: &str = "sibling_overlap";
pub(crate) const RULE_CODE_EDGE_FLUSH_INSET: &str = "edge_flush_inset";
pub(crate) const RULE_CODE_SAFE_AREA_COLLISION: &str = "safe_area_collision";
pub(crate) const RULE_CODE_DUAL_SCROLL_REGION: &str = "dual_scroll_region";
pub(crate) const RULE_CODE_DISPLAY_LIST_Z_ORDER: &str = "display_list_z_order";
pub(crate) const RULE_CODE_PAINTED_TEXT_OVERLAP: &str = "painted_text_overlap";
pub(crate) const RULE_CODE_REACTIVE_RENDER_COHERENCY: &str = "reactive_render_coherency";
pub(crate) const RULE_CODE_SCROLL_TRAP_WITHOUT_CHAINING: &str = "scroll_trap_without_chaining";
pub(crate) const RULE_CODE_CLIPPED_OR_OVERFLOWING_CONTENT: &str = "clipped_or_overflowing_content";
pub(crate) const RULE_CODE_SIBLING_CONTROL_HEIGHT_PARITY: &str = "sibling_control_height_parity";
pub(crate) const RULE_CODE_VIEWPORT_HORIZONTAL_OVERFLOW: &str = "viewport_horizontal_overflow";
pub(crate) const RULE_CODE_ROW_CONTROL_ALIGNMENT_DRIFT: &str = "row_control_alignment_drift";
pub(crate) const RULE_CODE_TEXT_NATIVE_BOX_OVERFLOW: &str = "text_native_box_overflow";
pub(crate) const RULE_CODE_IDLE_LAYOUT_JITTER: &str = "idle_layout_jitter";
pub(crate) const RULE_CODE_STALE_GHOST_PIXELS: &str = "stale_ghost_pixels";
pub(crate) const RULE_CODE_INTERIOR_BLANK_VOID: &str = "interior_blank_void";
pub(crate) const RULE_CODE_EXCESSIVE_BLANK_VOID: &str = "excessive_blank_void";
pub(crate) const RULE_CODE_ORPHAN_INPUT_ACTION_BUTTON: &str = "orphan_input_action_button";
pub(crate) const RULE_CODE_FULLSCREEN_STATE_PARITY: &str = "fullscreen_state_parity";
pub(crate) const RULE_CODE_EXCESSIVE_BACKDROP_BLUR: &str = "excessive_backdrop_blur";
pub(crate) const RULE_CODE_OCCLUDED_INTERACTIVE_CONTROL: &str = "occluded_interactive_control";
pub(crate) const RULE_CODE_CONTINUOUS_DIRTY_FRAMES: &str = "continuous_dirty_frames";
pub(crate) const RULE_CODE_SCROLLBAR_ALIGNMENT_DRIFT: &str = "scrollbar_alignment_drift";
pub(crate) const CMD_LABEL_IMAGE: &str = "Image";
pub(crate) const CMD_LABEL_LINE: &str = "Line";
pub(crate) const CMD_LABEL_CIRCLE: &str = "Circle";
pub(crate) const CMD_LABEL_TRIANGLE: &str = "Triangle";
pub(crate) const CMD_LABEL_BACKDROP_BLUR: &str = "BackdropBlur";
pub(crate) const CMD_LABEL_SHARED_IMAGE: &str = "SharedImage";
pub(crate) const CMD_LABEL_SPRITE_REGION: &str = "SpriteRegion";
pub(crate) const CMD_LABEL_FILL_ROUNDED_RECT: &str = "FillRoundedRect";
pub(crate) const CMD_LABEL_LINEAR_GRADIENT_RECT: &str = "LinearGradientRect";
pub(crate) const CMD_LABEL_RADIAL_GRADIENT_RECT: &str = "RadialGradientRect";
pub(crate) const CMD_LABEL_CONIC_GRADIENT_RECT: &str = "ConicGradientRect";
pub(crate) const SEVERITY_LABEL_ERROR: &str = "ERROR";
pub(crate) const SEVERITY_LABEL_WARNING: &str = "WARNING";
pub(crate) const ERR_NO_FRAMEBUFFER: &str =
    "Reactive render coherency check requires an active software/readback RGBA framebuffer";
pub(crate) const ANOMALY_MIN_PARENT_CARD_W: f32 = 48.0;
pub(crate) const ANOMALY_MIN_PARENT_CARD_H: f32 = 32.0;
pub(crate) const ANOMALY_MIN_CHILD_PANEL_W: f32 = 24.0;
pub(crate) const ANOMALY_MIN_CHILD_PANEL_H: f32 = 16.0;
pub(crate) const ANOMALY_MAX_PILL_CONTROL_H: f32 = 64.0;
pub(crate) const ANOMALY_LARGE_TEXT_MIN_PX: f32 = 18.0;
pub(crate) const ANOMALY_LARGE_BOLD_MIN_PX: f32 = 14.0;
pub(crate) const ANOMALY_SCROLL_PROBE_DELTA: f32 = 120.0;
pub(crate) const ANOMALY_SCROLL_MOVED_EPS: f32 = 0.5;
pub(crate) const ANOMALY_OPAQUE_FILL_ALPHA: u8 = 180;
pub(crate) const ANOMALY_OPAQUE_LINE_MIN_WIDTH: f32 = 1.5;
pub(crate) const ANOMALY_CANVAS_LINE_MIN_ALPHA: u8 = 60;
pub(crate) const ANOMALY_SHIELD_FILL_ALPHA: u8 = 160;
pub(crate) const ANOMALY_CHROME_MIN_Z_INDEX: i32 = 50;
pub(crate) const ANOMALY_Z_ORDER_OVERLAP_TOL: f32 = 2.0;
pub(crate) const ANOMALY_CONTAINER_ROW: &str = "row";
pub(crate) const ANOMALY_CONTAINER_COLUMN: &str = "column";
pub(crate) const ANOMALY_VOID_LABEL_LEADING: &str = "leading";
pub(crate) const ANOMALY_VOID_LABEL_BETWEEN: &str = "between-items";
pub(crate) const ANOMALY_VOID_LABEL_TRAILING: &str = "trailing";
pub(crate) const ANOMALY_GHOST_FULL_VIEWPORT_LABEL: &str = "full-viewport";
pub(crate) const ANOMALY_ORPHAN_MAX_INPUT_H: f32 = 64.0;
pub(crate) const ANOMALY_ORPHAN_MAX_BUTTON_H: f32 = 52.0;
pub(crate) const ANOMALY_INTERIOR_VOID_MIN_CARD_W: f32 = 160.0;
pub(crate) const ANOMALY_INTERIOR_VOID_MIN_BG_ALPHA: u8 = 120;
pub(crate) const ANOMALY_INTERIOR_VOID_EXTRA_H: f32 = 60.0;
pub(crate) const ANOMALY_INTERIOR_VOID_MEDIA_MIN_SIDE: f32 = 64.0;
pub(crate) const ANOMALY_INTERIOR_VOID_MEDIA_MAJOR_SIDE: f32 = 96.0;
pub(crate) const ANOMALY_INTERIOR_VOID_EDITOR_MIN_H: f32 = 96.0;
pub(crate) const ANOMALY_INTERIOR_VOID_ROW_ALIGN_TOL: f32 = 4.0;
pub(crate) const ANOMALY_SCROLLBAR_MIN_VP_W: f32 = 900.0;
pub(crate) const ANOMALY_SCROLLBAR_MIN_VP_H: f32 = 540.0;
pub(crate) const ANOMALY_SCROLLBAR_RGB_R: u8 = 113;
pub(crate) const ANOMALY_SCROLLBAR_RGB_G: u8 = 113;
pub(crate) const ANOMALY_SCROLLBAR_RGB_B: u8 = 122;
pub(crate) const ANOMALY_SCROLLBAR_MIN_THUMB_ALPHA: u8 = 40;
pub(crate) const ANOMALY_INTERIOR_VOID_EXEMPT_ROLES: [A11yRole; 7] = [
    A11yRole::Window,
    A11yRole::Navigation,
    A11yRole::Dialog,
    A11yRole::ScrollView,
    A11yRole::Canvas,
    A11yRole::Menu,
    A11yRole::List,
];
