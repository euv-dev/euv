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

/// Complete theme-synchronized visual specification for the floating long-press Copy / Select All selection toolbar and grab handles.
///
/// Mirrors floating overlay components (`EuvContextMenu`, `EuvDropdown`, `EuvPopover`) so palette, border, elevation shadow,
/// outer radius, concentric inner button radius, padding inset, spacing, and typography stay consistent across all themes and modes.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct TouchSelectionToolbarTheme {
    /// Elevated floating container background (`palette.card`).
    #[get(type(copy))]
    pub(crate) background: Color,
    /// Label foreground ink (`palette.card_foreground`).
    #[get(type(copy))]
    pub(crate) foreground: Color,
    /// Outer 1px hairline border color (`palette.border`).
    #[get(type(copy))]
    pub(crate) border: Color,
    /// Inter-action vertical hairline divider color (`palette.border`).
    #[get(type(copy))]
    pub(crate) divider: Color,
    /// Pressed/active button fill color (`palette.accent`).
    #[get(type(copy))]
    pub(crate) active_bg: Color,
    /// Pressed/active button label color (`palette.card_foreground`).
    #[get(type(copy))]
    pub(crate) active_fg: Color,
    /// Floating surface elevation shadow (`geometry.shadow_md`).
    #[get(type(copy))]
    pub(crate) shadow: Shadow,
    /// Fallback solid accent color for caret stems and teardrop handles (`palette.primary`).
    #[get(type(copy))]
    pub(crate) accent: Color,
    /// High-contrast inner core dot color inside teardrop handles (`palette.primary_foreground`).
    #[get(type(copy))]
    pub(crate) handle_core: Color,
    /// Outer container corner radius (`geometry.radius_lg`).
    #[get(type(copy))]
    pub(crate) outer_radius: f32,
    /// Concentric inner button corner radius (`concentric_radius(outer_radius, CONTROL_INSET)`).
    #[get(type(copy))]
    pub(crate) inner_radius: f32,
    /// Outer hairline border stroke width (`geometry.border_width`).
    #[get(type(copy))]
    pub(crate) border_width: f32,
    /// Uniform outer padding and inter-item spacing (`CONTROL_INSET`).
    #[get(type(copy))]
    pub(crate) inset: f32,
    /// Interactive action button height (`geometry.control_sm`).
    #[get(type(copy))]
    pub(crate) button_height: f32,
    /// Horizontal button inner padding (`SPACE_MD`).
    #[get(type(copy))]
    pub(crate) button_padding_x: f32,
    /// Action button label font size in logical pixels (`13.0`).
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Vertical clearance between selection bounds and floating toolbar (`SPACE_MD`).
    #[get(type(copy))]
    pub(crate) gap: f32,
    /// Minimum logical viewport clamping inset (`SPACE_SM`).
    #[get(type(copy))]
    pub(crate) margin: f32,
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
    /// Floating toolbar container bounding rectangle in logical viewport coordinates.
    #[get(type(copy))]
    pub(crate) toolbar_rect: Rect,
    /// Concentrically inset interactive Copy action rectangle inside `toolbar_rect`.
    #[get(type(copy))]
    pub(crate) copy_rect: Rect,
    /// Logical X coordinate of the 1px vertical hairline divider between Copy and Select All.
    #[get(type(copy))]
    pub(crate) divider_x: f32,
    /// Concentrically inset interactive Select All action rectangle inside `toolbar_rect`.
    #[get(type(copy))]
    pub(crate) select_all_rect: Rect,
    /// Whether the floating action toolbar is currently visible (`false` while dragging either handle).
    #[get(type(copy))]
    pub(crate) toolbar_visible: bool,
}
