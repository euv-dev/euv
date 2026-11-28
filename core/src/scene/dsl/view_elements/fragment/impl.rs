use super::*;

/// Zero-cost IDE Go-to-Definition schema anchors for `FragmentElement`.
impl FragmentElement {
    /// Schema anchor for built-in `view!` element `fragment` — Transparent sibling fragment grouping container.
    pub const fn element() {}

    /// Binds a reactive `move || -> Vec<NodeId>` closure managing dynamic child nodes.
    pub const fn bind_children() {}

    /// Captures the created `NodeId` into a mutable local binding or `NodeRefTarget`.
    pub const fn node_ref() {}
}
