/// Minimum sibling separation along the cross axis between two flowchart nodes.
pub(crate) const FLOW_MIN_CROSS_GAP: f32 = 38.0;
/// Additional cross-axis separation inserted between adjacent nodes in distinct subgraphs.
pub(crate) const FLOW_SUBGRAPH_CROSS_EXTRA: f32 = 44.0;
/// Baseline inter-rank gap between layers when edges carry no labels.
pub(crate) const FLOW_BASE_MAIN_GAP: f32 = 58.0;
/// Additional inter-rank clearance reserved when edges between layers carry labels.
pub(crate) const FLOW_LABELED_MAIN_EXTRA: f32 = 24.0;
/// Height of the reserved subgraph title header strip in logical pixels.
pub(crate) const FLOW_SUBGRAPH_HEADER_H: f32 = 26.0;
/// Horizontal padding between subgraph member bounds and subgraph frame border.
pub(crate) const FLOW_SUBGRAPH_PAD_X: f32 = 18.0;
/// Bottom padding between subgraph member bounds and subgraph frame border.
pub(crate) const FLOW_SUBGRAPH_PAD_BOT: f32 = 16.0;
/// Maximum single-line wrap width for flowchart edge labels.
pub(crate) const FLOW_EDGE_LABEL_MAX_W: f32 = 172.0;
/// Font size used for flowchart edge label pills.
pub(crate) const FLOW_EDGE_LABEL_FONT: f32 = 10.5;
/// Font size used for subgraph title headers.
pub(crate) const FLOW_SUBGRAPH_TITLE_FONT: f32 = 11.0;
