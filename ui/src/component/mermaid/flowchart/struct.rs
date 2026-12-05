use super::*;

/// Pre-classified edge routing metadata computed before flowchart node placement.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub(crate) struct FlowEdgePlan {
    /// Original edge index in `MermaidFlowchart::edges`.
    #[get(type(copy))]
    pub(crate) edge_idx: usize,
    /// Source node index.
    #[get(type(copy))]
    pub(crate) src_idx: usize,
    /// Target node index.
    #[get(type(copy))]
    pub(crate) dst_idx: usize,
    /// Source attachment face.
    #[get(type(copy))]
    pub(crate) src_face: MermaidNodeFace,
    /// Target attachment face.
    #[get(type(copy))]
    pub(crate) dst_face: MermaidNodeFace,
    /// Inter-rank gutter index (`0..=layer_count`) used by direct or exit channel.
    #[get(type(copy))]
    pub(crate) exit_gutter: usize,
    /// Inter-rank gutter index (`0..=layer_count`) used by entry channel on bypass routes.
    #[get(type(copy))]
    pub(crate) entry_gutter: usize,
    /// Track slot index within `exit_gutter`.
    #[get(type(copy))]
    pub(crate) exit_track: usize,
    /// Track slot index within `entry_gutter`.
    #[get(type(copy))]
    pub(crate) entry_track: usize,
    /// Outer bypass lane index (`Some(k)` for skip-rank, multi-rank back, or self-loop detours).
    #[get(type(copy))]
    pub(crate) bypass_lane: Option<usize>,
    /// Measured edge label pill width (`0.0` when unlabeled).
    #[get(type(copy))]
    pub(crate) label_w: f32,
    /// Measured edge label pill height (`0.0` when unlabeled).
    #[get(type(copy))]
    pub(crate) label_h: f32,
}

/// Complete resolved layout of a flowchart or state diagram ready for zero-overlap vector emission.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct FlowchartLayoutPlan {
    /// Per-node bounding boxes in local diagram coordinates.
    pub(crate) node_rects: Vec<Rect>,
    /// Per-node pre-wrapped label lines matching `node_rects`.
    pub(crate) node_labels: Vec<MermaidWrappedText>,
    /// Per-subgraph container bounding boxes (`None` when a subgraph has zero members).
    pub(crate) subgraph_rects: Vec<Option<Rect>>,
    /// Ordered edge plans for every valid edge in the graph.
    pub(crate) edge_plans: Vec<FlowEdgePlan>,
    /// Pre-wrapped edge label lines aligned with `edge_plans`.
    pub(crate) edge_labels: Vec<MermaidWrappedText>,
    /// Resolved orthogonal routes aligned with `edge_plans`.
    pub(crate) edge_routes: Vec<MermaidRoutedEdge>,
}
