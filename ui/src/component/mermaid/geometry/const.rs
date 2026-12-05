/// Outer safe viewport margin reserved around every rendered Mermaid diagram in logical pixels.
pub(crate) const MERMAID_VIEWPORT_MARGIN: f32 = 20.0;
/// Minimum outer safe margin preserved even on ultra-compact mobile viewports.
pub(crate) const MERMAID_MIN_VIEWPORT_MARGIN: f32 = 16.0;
/// Conservative horizontal glyph advance multiplier guarding against platform font variance.
pub(crate) const MERMAID_TEXT_SAFETY_SCALE: f32 = 1.06;
/// Fixed horizontal epsilon added to measured single-line text extents.
pub(crate) const MERMAID_TEXT_SAFETY_PAD: f32 = 2.0;
/// Vertical line-height multiplier relative to font size for multi-line Mermaid labels.
pub(crate) const MERMAID_LINE_HEIGHT_RATIO: f32 = 1.32;
/// Filled arrowhead tip-to-base length in logical pixels.
pub(crate) const MERMAID_ARROW_LEN: f32 = 9.0;
/// Filled arrowhead base half-width in logical pixels.
pub(crate) const MERMAID_ARROW_HALF_W: f32 = 4.6;
/// Minimum external clearance kept between an arrowhead tip and its target node perimeter.
pub(crate) const MERMAID_ARROW_NODE_CLEARANCE: f32 = 2.5;
/// Minimum center-to-center spacing between adjacent edge ports on the same node face.
pub(crate) const MERMAID_PORT_MIN_SPACING: f32 = 18.0;
/// Minimum normalized slot coordinate along a multi-port node face.
pub(crate) const MERMAID_PORT_RANGE_MIN: f32 = 0.18;
/// Maximum normalized slot coordinate along a multi-port node face.
pub(crate) const MERMAID_PORT_RANGE_MAX: f32 = 0.82;
/// Center-to-center spacing between parallel orthogonal routing lanes.
pub(crate) const MERMAID_LANE_GAP: f32 = 18.0;
/// Minimum clearance kept between any edge label pill and every node bounding box.
pub(crate) const MERMAID_LABEL_NODE_PAD: f32 = 4.0;
/// Minimum clearance kept between any two placed edge label pills or text annotations.
pub(crate) const MERMAID_LABEL_LABEL_PAD: f32 = 5.0;
/// Minimum clearance kept between any edge label pill and every arrowhead marker.
pub(crate) const MERMAID_LABEL_ARROW_PAD: f32 = 4.0;
/// Horizontal padding inside an edge label pill box.
pub(crate) const MERMAID_LABEL_PILL_PAD_X: f32 = 8.0;
/// Vertical padding inside an edge label pill box.
pub(crate) const MERMAID_LABEL_PILL_PAD_Y: f32 = 4.0;
/// Maximum inscribed rectangle ratio for diamond shapes (`tw/W + th/H <= 0.86`).
pub(crate) const MERMAID_DIAMOND_INSC_RATIO: f32 = 0.86;
/// Aspect ratio weight governing diamond width relative to height.
pub(crate) const MERMAID_DIAMOND_ASPECT: f32 = 1.75;
/// Reserved top and bottom ellipse cap height for cylindrical database nodes.
pub(crate) const MERMAID_CYLINDER_CAP_H: f32 = 12.0;
/// Horizontal inset for subroutine double-border inner side stripes.
pub(crate) const MERMAID_SUBROUTINE_STRIPE_X: f32 = 10.0;
/// Lowercase HTML `<br>` break tag normalized inside Mermaid labels.
pub(crate) const MERMAID_BR_TAG_LOWER: &str = "<br>";
/// Self-closing HTML `<br/>` break tag normalized inside Mermaid labels.
pub(crate) const MERMAID_BR_TAG_SELF: &str = "<br/>";
/// Spaced self-closing HTML `<br />` break tag normalized inside Mermaid labels.
pub(crate) const MERMAID_BR_TAG_SPACED: &str = "<br />";
/// Uppercase HTML `<BR>` break tag normalized inside Mermaid labels.
pub(crate) const MERMAID_BR_TAG_UPPER: &str = "<BR>";
/// Uppercase self-closing HTML `<BR/>` break tag normalized inside Mermaid labels.
pub(crate) const MERMAID_BR_TAG_UPPER_SELF: &str = "<BR/>";
/// Escaped `\n` sequence normalized inside Mermaid labels.
pub(crate) const MERMAID_ESCAPED_NEWLINE: &str = "\\n";
