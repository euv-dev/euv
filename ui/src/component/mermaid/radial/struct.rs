use super::*;

/// Pre-measured exterior callout entry for one slice in a Mermaid `pie` chart.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct PieCalloutItem {
    /// Original slice index in `MermaidPieChart::slices`.
    #[get(type(copy))]
    pub(crate) slice_idx: usize,
    /// Slice midpoint angle in radians.
    #[get(type(copy))]
    pub(crate) mid_angle: f32,
    /// Initial desired vertical center before collision relaxation.
    #[get(type(copy))]
    pub(crate) desired_y: f32,
    /// Final collision-relaxed vertical center coordinate.
    #[get(type(copy))]
    pub(crate) settled_y: f32,
    /// Total callout width including swatch and padding.
    #[get(type(copy))]
    pub(crate) box_w: f32,
    /// Total callout height enclosing wrapped label lines.
    #[get(type(copy))]
    pub(crate) box_h: f32,
    /// Pre-wrapped slice label and percentage text.
    pub(crate) wrapped: MermaidWrappedText,
    /// Slice categorical fill color.
    #[get(type(copy))]
    pub(crate) color: Color,
}
