use super::*;

/// Recursive walk state shared across concentric `Sunburst` rings.
#[derive(Debug)]
pub(crate) struct SunburstWalk<'a> {
    /// Enclosing plot bounds for strict label containment.
    pub(crate) plot: Rect,
    /// Center coordinate of the sunburst diagram.
    pub(crate) center: Point,
    /// Innermost hollow start radius.
    pub(crate) inner_r: f32,
    /// Radial ring width per hierarchy level.
    pub(crate) ring_step: f32,
    /// Half angular padding between adjacent sibling wedges in radians.
    pub(crate) pad_rad: f32,
    /// Whether text labels are rendered inside large sectors.
    pub(crate) show_labels: bool,
    /// Active series metadata.
    pub(crate) meta: SeriesMeta<'a>,
    /// Shared frame context carrying global `OccupiedLabels`.
    pub(crate) frame: &'a ChartDrawFrame<'a>,
    /// Incrementing hit index across recursive branches.
    pub(crate) hit_idx: usize,
    /// Target hit-test output vector.
    pub(crate) hits: &'a mut Vec<EuvChartDatumHit>,
}

/// Candidate exterior pie slice callout scheduled for monotonic vertical collision relaxation.
#[derive(Clone, Debug)]
pub(crate) struct PieCalloutCandidate {
    /// Slice percentage in `[0.0, 100.0]` used for priority retention when overcrowded.
    pub(crate) pct: f32,
    /// Slice center angle in radians.
    pub(crate) mid_rad: f32,
    /// Outer rim anchor point on the slice circumference.
    pub(crate) rim: Point,
    /// Natural unrelaxed vertical label center in logical pixels.
    pub(crate) natural_y: f32,
    /// Measured fitted display string.
    pub(crate) text: String,
    /// Measured text box width in logical pixels.
    pub(crate) box_w: f32,
    /// Measured text box height in logical pixels.
    pub(crate) box_h: f32,
}

/// Candidate exterior funnel stage callout routed to the right column for narrow trapezoids.
#[derive(Clone, Debug)]
pub(crate) struct FunnelCalloutCandidate {
    /// Right-edge anchor midpoint on the narrow funnel trapezoid.
    pub(crate) anchor: Point,
    /// Natural vertical top Y coordinate before relaxation.
    pub(crate) natural_top_y: f32,
    /// Fitted display string.
    pub(crate) text: String,
    /// Measured text box width in logical pixels.
    pub(crate) box_w: f32,
    /// Measured text box height in logical pixels.
    pub(crate) box_h: f32,
}
