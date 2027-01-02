pub(crate) const STEP_MINUS: &str = "-";
pub(crate) const STEP_PLUS: &str = "+";
/// Accessible label for `EuvNumberInput`'s editable numeric field.
pub(crate) const NUMBER_INPUT_A11Y_LABEL: &str = "Number input";
pub(crate) const STAR_FILLED: &str = "*";
pub(crate) const TAG_ADD_LABEL: &str = "Add";
pub(crate) const TAG_DEFAULT_PLACEHOLDER: &str = "Add tag...";
pub(crate) const TIME_HOUR_LABEL: &str = "HH";
pub(crate) const TIME_MIN_LABEL: &str = "MM";
pub(crate) const TIME_PRESETS: [(u8, u8); 4] = [(9, 0), (12, 30), (18, 0), (21, 0)];
pub(crate) const SELECT_OVERLAY_NAME: &str = "EuvSelect";
pub(crate) const SELECT_TRIGGER_A11Y: &str = "Select";
pub(crate) const SLIDER_A11Y_LABEL: &str = "Slider";
pub(crate) const SLIDER_TRACK_HEIGHT: f32 = 6.0;
pub(crate) const SLIDER_THUMB_RADIUS: f32 = 9.0;
pub(crate) const SLIDER_THUMB_RING_WIDTH: f32 = 2.5;
pub(crate) const SLIDER_PCT_EPS: f32 = 0.001;
pub(crate) const RADIO_RING_SIZE: f32 = 18.0;
pub(crate) const RADIO_RING_BORDER_WIDTH: f32 = 1.5;
pub(crate) const RADIO_DOT_SIZE: f32 = 8.0;
pub(crate) const COLOR_PICKER_DEFAULTS: [u32; 10] = [
    0x18181B, 0x2563EB, 0x0EA5E9, 0x10B981, 0x22C55E, 0xEAB308, 0xF97316, 0xEF4444, 0xEC4899,
    0x8B5CF6,
];
/// Precomputed unit-circle `(cos, sin, is_outer)` coordinates for the 10 vertices of a 5-point `EuvRating` star.
pub(crate) const RATING_STAR_UNIT_VERTS: [(f32, f32, bool); 10] = [
    (0.0, -1.0, true),
    (0.587_785_24, -0.809_017, false),
    (0.951_056_54, -0.309_017, true),
    (0.951_056_54, 0.309_017, false),
    (0.587_785_24, 0.809_017, true),
    (0.0, 1.0, false),
    (-0.587_785_24, 0.809_017, true),
    (-0.951_056_54, 0.309_017, false),
    (-0.951_056_54, -0.309_017, true),
    (-0.587_785_24, -0.809_017, false),
];
