/// Subdivision segments used for Catmull-Rom smooth line curves per control span.
pub(crate) const DRAW_CURVE_SEGMENTS: usize = 10;

/// Subdivision segments used for quadratic and cubic Bézier arcs.
pub(crate) const DRAW_BEZIER_SEGMENTS: usize = 18;

/// Maximum arc segments per full 360-degree sweep for wedges, gauges, and sunbursts.
pub(crate) const DRAW_ARC_FULL_STEPS: usize = 96;

/// Default dash length in logical pixels for dashed reference lines.
pub(crate) const DRAW_DASH_LEN: f32 = 5.0;

/// Default gap length in logical pixels for dashed reference lines.
pub(crate) const DRAW_GAP_LEN: f32 = 4.0;

/// Relative arrowhead barb spread angle in radians (~26 degrees).
pub(crate) const DRAW_ARROW_ANGLE_RAD: f32 = 0.45;

/// Ellipsis suffix appended when truncating oversized labels to fit constrained bounds.
pub(crate) const DRAW_ELLIPSIS: &str = "...";

/// Horizontal safety padding in logical pixels added to measured single-line text boxes.
pub(crate) const DRAW_TEXT_PAD_X: f32 = 2.0;

/// Line-height multiplier relative to font size for tight unclipped single-line chart labels.
pub(crate) const DRAW_TEXT_HEIGHT_RATIO: f32 = 1.32;

/// Fraction of arrowhead length pulled back along the shaft so stroke caps never poke past the tip.
pub(crate) const DRAW_ARROW_SHAFT_PULLBACK: f32 = 0.78;
