/// Marker text shown inside a checked checkbox box.
pub const CHECKBOX_MARK: &str = "x";

/// `EuvSwitch` pill track width in logical pixels.
pub const SWITCH_TRACK_WIDTH: f32 = 44.0;

/// `EuvSwitch` pill track height in logical pixels.
pub const SWITCH_TRACK_HEIGHT: f32 = 24.0;

/// Uniform inset between the `EuvSwitch` track edge and its thumb on all four sides.
pub const SWITCH_TRACK_INSET: f32 = 2.0;

/// `EuvSwitch` circular thumb diameter (`track height - 2 * inset`).
pub const SWITCH_THUMB_SIZE: f32 = SWITCH_TRACK_HEIGHT - SWITCH_TRACK_INSET * 2.0;

/// `EuvCheckbox` indicator box edge length in logical pixels.
pub const CHECKBOX_BOX_SIZE: f32 = 18.0;

/// Maximum `EuvCheckbox` corner radius so the rounded-square box never reads as a circular radio.
pub const CHECKBOX_MAX_RADIUS: f32 = 5.0;
