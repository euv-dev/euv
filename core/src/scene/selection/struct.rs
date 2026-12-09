use super::*;

/// Active single-node or cross-node character-range text selection targeting live selectable `NodeKind::Text` nodes.
#[derive(Clone, Copy, Data, Debug, Eq, New, PartialEq)]
pub struct SelectionState {
    /// Scene node where the selection anchor started.
    #[get(type(copy))]
    pub(crate) anchor_node: NodeId,
    /// Inclusive character index inside `anchor_node` where selection started.
    #[get(type(copy))]
    pub(crate) anchor_char: usize,
    /// Active scene node where selection currently ends.
    #[get(type(copy))]
    pub(crate) focus_node: NodeId,
    /// Active character index inside `focus_node` where selection currently ends.
    #[get(type(copy))]
    pub(crate) focus_char: usize,
}

/// Computed logical screen-space geometry for active mobile touch selection handles and floating Copy / Select All toolbar.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct TouchSelectionOverlayGeometry {
    /// Logical X coordinate of the leading selection edge caret stem.
    #[get(type(copy))]
    pub(crate) start_x: f32,
    /// Top logical Y coordinate of the leading selection line.
    #[get(type(copy))]
    pub(crate) start_top_y: f32,
    /// Bottom logical Y coordinate of the leading selection line.
    #[get(type(copy))]
    pub(crate) start_bottom_y: f32,
    /// Logical center point of the leading teardrop grab handle bulb.
    #[get(type(copy))]
    pub(crate) start_handle_center: Point,
    /// Logical X coordinate of the trailing selection edge caret stem.
    #[get(type(copy))]
    pub(crate) end_x: f32,
    /// Top logical Y coordinate of the trailing selection line.
    #[get(type(copy))]
    pub(crate) end_top_y: f32,
    /// Bottom logical Y coordinate of the trailing selection line.
    #[get(type(copy))]
    pub(crate) end_bottom_y: f32,
    /// Logical center point of the trailing teardrop grab handle bulb.
    #[get(type(copy))]
    pub(crate) end_handle_center: Point,
    /// Solid theme-accent color used for caret stems and teardrop grab handles.
    #[get(type(copy))]
    pub(crate) accent_color: Color,
    /// Floating capsule toolbar bounding rectangle in logical viewport coordinates.
    #[get(type(copy))]
    pub(crate) toolbar_rect: Rect,
    /// Interactive Copy action rectangle inside `toolbar_rect`.
    #[get(type(copy))]
    pub(crate) copy_rect: Rect,
    /// Interactive Select All action rectangle inside `toolbar_rect`.
    #[get(type(copy))]
    pub(crate) select_all_rect: Rect,
    /// Whether the floating action toolbar is currently visible (`false` while dragging either handle).
    #[get(type(copy))]
    pub(crate) toolbar_visible: bool,
}
