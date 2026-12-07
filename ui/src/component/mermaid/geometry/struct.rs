use super::*;

/// Measured multi-line wrapped Mermaid text block with exact per-line advances.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct MermaidWrappedText {
    /// Ordered wrapped text lines.
    pub(crate) lines: Vec<String>,
    /// Measured logical pixel width of each line in `lines`.
    pub(crate) line_widths: Vec<f32>,
    /// Maximum line width across all wrapped lines.
    #[get(type(copy))]
    pub(crate) max_line_w: f32,
    /// Single-line vertical advance in logical pixels.
    #[get(type(copy))]
    pub(crate) line_height: f32,
    /// Combined vertical height across all wrapped lines.
    #[get(type(copy))]
    pub(crate) total_h: f32,
}

/// Port attachment record assigned to one endpoint of an edge on a node face.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub(crate) struct MermaidPortSlot {
    /// Edge index owning this endpoint.
    #[get(type(copy))]
    pub(crate) edge_idx: usize,
    /// `true` for the outgoing source endpoint, `false` for the incoming target endpoint.
    #[get(type(copy))]
    pub(crate) is_source: bool,
    /// Attached cardinal node face.
    #[get(type(copy))]
    pub(crate) face: MermaidNodeFace,
    /// Sort coordinate along the face axis minimizing local crossings.
    #[get(type(copy))]
    pub(crate) sort_key: f32,
    /// Assigned normalized slot fraction in `[0.18, 0.82]` (`0.5` when sole port).
    #[get(type(copy))]
    pub(crate) fraction: f32,
}

/// Global 2D obstacle registry guaranteeing zero overlap between placed labels, nodes, headers, and arrowheads.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct MermaidOccupiedRects {
    /// Registered node boxes and subgraph header obstacles.
    pub(crate) nodes: Vec<Rect>,
    /// Registered arrowhead and UML/ER endpoint marker bounding boxes.
    pub(crate) arrowheads: Vec<Rect>,
    /// Registered placed edge label pills and text annotations.
    pub(crate) labels: Vec<Rect>,
    /// Registered routed connector segments tagged by owning `edge_idx` so edge labels sit cleanly on their own edge while avoiding foreign edges.
    pub(crate) segments: Vec<(usize, Point, Point)>,
}

/// Resolved orthogonal route geometry for one graph edge.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct MermaidRoutedEdge {
    /// Ordered polyline vertices from source perimeter point to target perimeter point.
    pub(crate) points: Vec<Point>,
    /// Start endpoint marker setback along the outgoing stub.
    #[get(type(copy))]
    pub(crate) start_setback: f32,
    /// End endpoint marker setback along the incoming stub.
    #[get(type(copy))]
    pub(crate) end_setback: f32,
}

/// Request parameters for routing a single orthogonal edge between two shaped nodes.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub(crate) struct MermaidRouteRequest {
    /// Source node index in the node rectangle slice.
    #[get(type(copy))]
    pub(crate) src_idx: usize,
    /// Target node index in the node rectangle slice.
    #[get(type(copy))]
    pub(crate) dst_idx: usize,
    /// Source node geometric shape.
    #[get(type(copy))]
    pub(crate) src_shape: MermaidNodeShape,
    /// Target node geometric shape.
    #[get(type(copy))]
    pub(crate) dst_shape: MermaidNodeShape,
    /// Source attachment face.
    #[get(type(copy))]
    pub(crate) src_face: MermaidNodeFace,
    /// Target attachment face.
    #[get(type(copy))]
    pub(crate) dst_face: MermaidNodeFace,
    /// Source face slot fraction in `[0.18, 0.82]`.
    #[get(type(copy))]
    pub(crate) src_frac: f32,
    /// Target face slot fraction in `[0.18, 0.82]`.
    #[get(type(copy))]
    pub(crate) dst_frac: f32,
    /// Preferred intermediate orthogonal channel coordinate (`x` for horizontal flow, `y` for vertical flow).
    #[get(type(copy))]
    pub(crate) channel_coord: f32,
    /// Guaranteed node-free exit gutter coordinate adjacent to the source rank.
    #[get(type(copy))]
    pub(crate) exit_channel: f32,
    /// Guaranteed node-free entry gutter coordinate adjacent to the target rank.
    #[get(type(copy))]
    pub(crate) entry_channel: f32,
    /// Dedicated outer bypass coordinate used for skip-rank, back-edge, or obstacle-avoiding detours.
    #[get(type(copy))]
    pub(crate) bypass_coord: f32,
    /// `true` when the primary flow axis is horizontal (`LR`/`RL`).
    #[get(type(copy))]
    pub(crate) horiz: bool,
    /// `true` when the edge must detour through `bypass_coord` outside intermediate ranks.
    #[get(type(copy))]
    pub(crate) use_bypass: bool,
}
