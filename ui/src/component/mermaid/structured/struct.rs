use super::*;

/// Pre-planned orthogonal routing record for a class or ER relationship edge.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub(crate) struct StructuredEdgePlan {
    /// Original relationship index.
    #[get(type(copy))]
    pub(crate) rel_idx: usize,
    /// Source entity/class index.
    #[get(type(copy))]
    pub(crate) src_idx: usize,
    /// Target entity/class index.
    #[get(type(copy))]
    pub(crate) dst_idx: usize,
    /// Source box attachment face.
    #[get(type(copy))]
    pub(crate) src_face: MermaidNodeFace,
    /// Target box attachment face.
    #[get(type(copy))]
    pub(crate) dst_face: MermaidNodeFace,
    /// Exit inter-layer gutter index.
    #[get(type(copy))]
    pub(crate) exit_gutter: usize,
    /// Entry inter-layer gutter index.
    #[get(type(copy))]
    pub(crate) entry_gutter: usize,
    /// Track index in `exit_gutter`.
    #[get(type(copy))]
    pub(crate) exit_track: usize,
    /// Track index in `entry_gutter`.
    #[get(type(copy))]
    pub(crate) entry_track: usize,
    /// Optional outer bypass lane index for skip-rank, multi-rank back, or self-loop connectors.
    #[get(type(copy))]
    pub(crate) bypass_lane: Option<usize>,
    /// Measured relationship label pill width (`0.0` when unlabeled).
    #[get(type(copy))]
    pub(crate) label_w: f32,
    /// Measured relationship label pill height (`0.0` when unlabeled).
    #[get(type(copy))]
    pub(crate) label_h: f32,
}

/// Complete layered layout result shared by `classDiagram` and `erDiagram` renderers.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct StructuredGraphLayout {
    /// Per-box bounding rectangles in local coordinates.
    pub(crate) box_rects: Vec<Rect>,
    /// Ordered edge plans for every valid relationship.
    pub(crate) edge_plans: Vec<StructuredEdgePlan>,
    /// Pre-wrapped relationship labels aligned with `edge_plans`.
    pub(crate) edge_labels: Vec<MermaidWrappedText>,
    /// Resolved obstacle-free orthogonal routes aligned with `edge_plans`.
    pub(crate) edge_routes: Vec<MermaidRoutedEdge>,
}
