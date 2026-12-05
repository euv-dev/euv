use super::*;

/// Pre-measured layout metrics for one column in a Mermaid `timeline` diagram.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct TimelineColMetrics {
    /// Column logical width enclosing its period heading and all event cards.
    #[get(type(copy))]
    pub(crate) col_w: f32,
    /// Wrapped period heading lines.
    pub(crate) period_wrapped: MermaidWrappedText,
    /// Wrapped lines for every event item card in this column.
    pub(crate) item_wrapped: Vec<MermaidWrappedText>,
    /// Computed card height per event item in this column.
    pub(crate) item_heights: Vec<f32>,
}

/// Hierarchical layout node record used for bottom-up Mindmap subtree partitioning.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct MindmapTreeNode {
    /// Index of parent node (`None` for root nodes).
    #[get(type(copy))]
    pub(crate) parent: Option<usize>,
    /// Direct child node indices.
    pub(crate) children: Vec<usize>,
    /// Intrinsic measured node width.
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Intrinsic measured node height.
    #[get(type(copy))]
    pub(crate) height: f32,
    /// Total vertical subtree span required by this node and all descendants.
    #[get(type(copy))]
    pub(crate) subtree_span: f32,
    /// Pre-wrapped node label lines.
    pub(crate) wrapped: MermaidWrappedText,
}
