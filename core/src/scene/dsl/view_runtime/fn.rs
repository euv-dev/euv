use super::*;

/// Mounts a `view` container node with `Style::default()` in one monomorphic call.
///
/// # Returns
///
/// - `NodeId` - Created container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_view_default() -> NodeId {
    mount_view(Style::default())
}

/// Mounts a `view` container node with `style` in one monomorphic call.
///
/// # Arguments
///
/// - `Style` - Initial box style.
///
/// # Returns
///
/// - `NodeId` - Created container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_view(style: Style) -> NodeId {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_view(style),
            NodeId::default(),
        )
    })
}

/// Mounts a horizontal `row` flex container with default style in one monomorphic call.
///
/// # Returns
///
/// - `NodeId` - Created row container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_row_default() -> NodeId {
    mount_view(Style::default())
}

/// Mounts a horizontal `row` flex container enforcing `FlexDirection::Row` in one monomorphic call.
///
/// # Arguments
///
/// - `Style` - Base container style.
///
/// # Returns
///
/// - `NodeId` - Created row container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_row(mut style: Style) -> NodeId {
    let layout: &mut LayoutStyle = style.get_mut_layout();
    if layout.get_display() != Display::None {
        layout.set_display(Display::Flex);
    }
    layout.set_flex_direction(FlexDirection::Row);
    mount_view(style)
}

/// Mounts a vertical `column` flex container with default style in one monomorphic call.
///
/// # Returns
///
/// - `NodeId` - Created column container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_column_default() -> NodeId {
    let mut style: Style = Style::default();
    style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column);
    mount_view(style)
}

/// Mounts a vertical `column` flex container enforcing `FlexDirection::Column` in one monomorphic call.
///
/// # Arguments
///
/// - `Style` - Base container style.
///
/// # Returns
///
/// - `NodeId` - Created column container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_column(mut style: Style) -> NodeId {
    let layout: &mut LayoutStyle = style.get_mut_layout();
    if layout.get_display() != Display::None {
        layout.set_display(Display::Flex);
    }
    layout.set_flex_direction(FlexDirection::Column);
    mount_view(style)
}

/// Mounts a 2-column `grid` container with default style in one monomorphic call.
///
/// # Returns
///
/// - `NodeId` - Created grid container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_grid_default() -> NodeId {
    let mut style: Style = Style::default();
    style
        .get_mut_layout()
        .set_display(Display::Grid)
        .set_grid_columns(2);
    mount_view(style)
}

/// Mounts a `grid` container defaulting to 2 columns when `Display::Grid` was not explicitly set.
///
/// # Arguments
///
/// - `Style` - Base grid container style.
///
/// # Returns
///
/// - `NodeId` - Created grid container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_grid(mut style: Style) -> NodeId {
    let layout: &mut LayoutStyle = style.get_mut_layout();
    if layout.get_display() != Display::Grid && layout.get_display() != Display::None {
        layout.set_display(Display::Grid).set_grid_columns(2);
    }
    mount_view(style)
}

/// Mounts a vertical `scroll` container with default style in one monomorphic call.
///
/// # Returns
///
/// - `NodeId` - Created scroll container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_scroll_default() -> NodeId {
    let mut style: Style = Style::default();
    style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column);
    mount_scroll(style)
}

/// Mounts a `scroll` container with `style` in one monomorphic call.
///
/// # Arguments
///
/// - `Style` - Scroll container style.
///
/// # Returns
///
/// - `NodeId` - Created scroll container node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_scroll(style: Style) -> NodeId {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_scroll_view(style),
            NodeId::default(),
        )
    })
}

/// Mounts a `portal` overlay node with default style in one monomorphic call.
///
/// # Returns
///
/// - `NodeId` - Created portal node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_portal_default() -> NodeId {
    mount_portal(Style::default())
}

/// Mounts a `portal` overlay node with `style` in one monomorphic call.
///
/// # Arguments
///
/// - `Style` - Portal style.
///
/// # Returns
///
/// - `NodeId` - Created portal node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_portal(style: Style) -> NodeId {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_portal(style),
            NodeId::default(),
        )
    })
}

/// Mounts a logical `fragment` grouping node in one monomorphic call.
///
/// # Returns
///
/// - `NodeId` - Created fragment node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_fragment() -> NodeId {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_fragment(),
            NodeId::default(),
        )
    })
}

/// Mounts a static `text` node with `Style::default()` from a `&str` slice in one monomorphic call.
///
/// # Arguments
///
/// - `&str` - Static UTF-8 text content.
///
/// # Returns
///
/// - `NodeId` - Created text node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_plain_text_str(content: &str) -> NodeId {
    mount_text_str(content, Style::default())
}

/// Mounts a static `text` node with `style` from a `&str` slice in one monomorphic call.
///
/// # Arguments
///
/// - `&str` - Static UTF-8 text content.
/// - `Style` - Text style.
///
/// # Returns
///
/// - `NodeId` - Created text node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_text_str(content: &str, style: Style) -> NodeId {
    let owned_text: String = content.to_string();
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_text(owned_text, style),
            NodeId::default(),
        )
    })
}

/// Mounts an `input` leaf node from `state` and `style` in one monomorphic call.
///
/// # Arguments
///
/// - `InputNodeState` - Initial input node state.
/// - `Style` - Input style.
///
/// # Returns
///
/// - `NodeId` - Created input node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_input_node(state: InputNodeState, style: Style) -> NodeId {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_input(state, style),
            NodeId::default(),
        )
    })
}

/// Mounts an `image` leaf node from `buffer` and `style` in one monomorphic call.
///
/// # Arguments
///
/// - `ImageBuffer` - Decoded RGBA8 image buffer.
/// - `Style` - Image style.
///
/// # Returns
///
/// - `NodeId` - Created image node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_image_node(buffer: ImageBuffer, style: Style) -> NodeId {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_image(buffer, style),
            NodeId::default(),
        )
    })
}

/// Mounts a `canvas` leaf node with `style`, `caching`, and `painter` in one monomorphic call.
///
/// # Arguments
///
/// - `Style` - Canvas style.
/// - `CanvasCaching` - Fragment caching strategy.
/// - `CanvasDrawCallback` - Shared canvas draw callback.
///
/// # Returns
///
/// - `NodeId` - Created canvas node handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn mount_canvas_node(
    style: Style,
    caching: CanvasCaching,
    painter: CanvasDrawCallback,
) -> NodeId {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_canvas_with_caching(style, caching, painter),
            NodeId::default(),
        )
    })
}

/// Mounts a `slot` dynamic component slot in one monomorphic call.
///
/// # Arguments
///
/// - `String` - Slot identifier.
/// - `Style` - Slot wrapper style.
/// - `Option<DynamicUpdateHub>` - Optional explicit dynamic hub override.
/// - `DynamicSlotFallback` - Fallback builder closure.
///
/// # Returns
///
/// - `NodeId` - Mounted dynamic component slot node handle.
#[must_use]
pub(crate) fn mount_dynamic_slot(
    slot_id: String,
    style: Style,
    hub: Option<DynamicUpdateHub>,
    fallback: DynamicSlotFallback,
) -> NodeId {
    let mut slot: DynamicComponentSlot = DynamicComponentSlot::new(slot_id, fallback);
    let _: &mut DynamicComponentSlot = slot.set_style(style);
    if hub.is_some() {
        let _: &mut DynamicComponentSlot = slot.set_hub(hub);
    }
    Component::mount(slot)
}

/// Mounts a `page_slot` dynamic page slot in one monomorphic call.
///
/// # Arguments
///
/// - `String` - Page route key.
/// - `Style` - Slot wrapper style.
/// - `Option<DynamicUpdateHub>` - Optional explicit dynamic hub override.
/// - `DynamicSlotFallback` - Fallback builder closure.
///
/// # Returns
///
/// - `NodeId` - Mounted dynamic page slot node handle.
#[must_use]
pub(crate) fn mount_dynamic_page_slot(
    route: String,
    style: Style,
    hub: Option<DynamicUpdateHub>,
    fallback: DynamicSlotFallback,
) -> NodeId {
    let mut slot: DynamicPageSlot = DynamicPageSlot::new(route, fallback);
    let _: &mut DynamicPageSlot = slot.set_style(style);
    if hub.is_some() {
        let _: &mut DynamicPageSlot = slot.set_hub(hub);
    }
    Component::mount(slot)
}

/// Builds an empty fallback `DynamicSlotFallback` for `slot` and `page_slot` without duplicating closure AST per macro call site.
///
/// # Returns
///
/// - `DynamicSlotFallback` - Shared empty view fallback builder.
#[must_use]
pub(crate) fn empty_slot_fallback() -> DynamicSlotFallback {
    Rc::new(mount_view_default)
}

/// Mounts a full-width column wrapper used for multi-child `slot` and `page_slot` fallbacks.
///
/// # Returns
///
/// - `NodeId` - Mounted full-width column wrapper node.
#[must_use]
pub(crate) fn mount_slot_fallback_column() -> NodeId {
    let mut style: Style = Style::default();
    style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_width(Length::Percent(100.0));
    mount_view(style)
}

/// Appends a single child `NodeId` to `parent` in one monomorphic call.
///
/// # Arguments
///
/// - `NodeId` - Parent container node handle.
/// - `NodeId` - Child node handle to attach.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn append_view_child(parent: NodeId, child: NodeId) {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_child(parent, child);
            },
            (),
        );
    });
}

/// Appends a slice of `children` to `parent` in one monomorphic call.
///
/// # Arguments
///
/// - `NodeId` - Parent container node handle.
/// - `&[NodeId]` - Ordered child node handles to attach.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn append_view_children(parent: NodeId, children: &[NodeId]) {
    if children.is_empty() {
        return;
    }
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_children(parent, children);
            },
            (),
        );
    });
}

/// Mounts every item in `items` and appends the resulting slice to `parent`.
///
/// # Arguments
///
/// - `NodeId` - Parent container node handle.
/// - `Iter` - Iterable of mountable `Component` items.
pub(crate) fn mount_spread_into<Iter, Item>(parent: NodeId, items: Iter)
where
    Iter: IntoIterator<Item = Item>,
    Item: Component,
{
    let mounted: Vec<NodeId> = items.into_iter().map(Component::mount).collect();
    append_view_children(parent, &mounted);
}

/// Mounts every item in `items` and appends the resulting `NodeId`s into `batch`.
///
/// # Arguments
///
/// - `&mut Vec<NodeId>` - Target child accumulator.
/// - `Iter` - Iterable of mountable `Component` items.
pub(crate) fn extend_spread_into<Iter, Item>(batch: &mut Vec<NodeId>, items: Iter)
where
    Iter: IntoIterator<Item = Item>,
    Item: Component,
{
    batch.extend(items.into_iter().map(Component::mount));
}

/// Wraps an event closure into a `EventHandler` without emitting local helper functions at every `view!` call site.
///
/// # Arguments
///
/// - `HandlerFn` - Event callback closure receiving `&Event`.
///
/// # Returns
///
/// - `EventHandler` - Shared boxed event callback.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn into_ui_event_handler<HandlerFn>(handler: HandlerFn) -> EventHandler
where
    HandlerFn: FnMut(&Event) + 'static,
{
    Rc::new(RefCell::new(handler))
}

/// Wraps a canvas painter closure into a `CanvasDrawCallback` without emitting local helper functions at every `view!` call site.
///
/// # Arguments
///
/// - `PainterFn` - Canvas draw closure receiving `(Rect, &mut DisplayList)`.
///
/// # Returns
///
/// - `CanvasDrawCallback` - Shared boxed canvas painter callback.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn into_canvas_painter<PainterFn>(painter: PainterFn) -> CanvasDrawCallback
where
    PainterFn: FnMut(Rect, &mut DisplayList) + 'static,
{
    Rc::new(RefCell::new(painter))
}

/// Fast-path monomorphic helper attaching a single `on_click` handler, focusable flag, and pointer cursor onto `node`.
///
/// # Arguments
///
/// - `NodeId` - Target scene node handle.
/// - `EventHandler` - Click callback handler.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn bind_node_on_click(node: NodeId, handler: EventHandler) {
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(scene_node) = tree.get_node_mut(node) {
                    scene_node.get_mut_handlers().set_on_click(Some(handler));
                    scene_node.get_mut_interaction().set_focusable(true);
                    let paint: &mut PaintStyle = scene_node.get_mut_style().get_mut_paint();
                    if paint.get_cursor() == CursorIcon::Default {
                        paint.set_cursor(CursorIcon::Pointer);
                    }
                }
            },
            (),
        );
    });
}

/// Appends a single child `NodeId` to `parent` and returns `parent` for zero-local expression chaining.
///
/// # Arguments
///
/// - `NodeId` - Parent container node handle.
/// - `NodeId` - Child node handle to attach.
///
/// # Returns
///
/// - `NodeId` - Unmodified `parent` handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn finish_node_child(parent: NodeId, child: NodeId) -> NodeId {
    append_view_child(parent, child);
    parent
}

/// Appends a slice of `children` to `parent` and returns `parent` for zero-local expression chaining.
///
/// # Arguments
///
/// - `NodeId` - Parent container node handle.
/// - `&[NodeId]` - Ordered child node handles to attach.
///
/// # Returns
///
/// - `NodeId` - Unmodified `parent` handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn finish_node_children(parent: NodeId, children: &[NodeId]) -> NodeId {
    append_view_children(parent, children);
    parent
}

/// Attaches a single `on_click` handler onto `node` and returns `node` for zero-local expression chaining.
///
/// # Arguments
///
/// - `NodeId` - Target scene node handle.
/// - `EventHandler` - Click callback handler.
///
/// # Returns
///
/// - `NodeId` - Unmodified `node` handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn finish_node_on_click(node: NodeId, handler: EventHandler) -> NodeId {
    bind_node_on_click(node, handler);
    node
}

/// Applies `patch` onto `node` under one scene write lock and returns `node` for zero-local expression chaining.
///
/// # Arguments
///
/// - `NodeId` - Target scene node handle.
/// - `NodeInitPatch` - Accumulated event and accessibility modifiers.
///
/// # Returns
///
/// - `NodeId` - Unmodified `node` handle.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn finish_node_patch(node: NodeId, patch: NodeInitPatch) -> NodeId {
    apply_node_init_patch(node, patch);
    node
}

/// Applies all event handlers, focusability, and accessibility metadata in `patch` onto `node` under a single scene write lock.
///
/// # Arguments
///
/// - `NodeId` - Target scene node handle.
/// - `NodeInitPatch` - Accumulated event and accessibility modifiers.
pub(crate) fn apply_node_init_patch(node: NodeId, patch: NodeInitPatch) {
    let NodeInitPatch {
        focusable,
        on_click,
        on_change,
        on_scroll,
        on_pointer_down,
        on_pointer_move,
        on_pointer_up,
        on_pointer_enter,
        on_pointer_leave,
        on_key_down,
        on_focus,
        on_blur,
        a11y,
    } = patch;
    with_current_context(|context: &Context| {
        context.get_scene().with_write(
            |tree: &mut SceneTree| {
                let Some(scene_node) = tree.get_node_mut(node) else {
                    return;
                };
                if let Some(is_focusable) = focusable {
                    scene_node.get_mut_interaction().set_focusable(is_focusable);
                }
                if let Some(handler) = on_click {
                    scene_node.get_mut_handlers().set_on_click(Some(handler));
                    scene_node.get_mut_interaction().set_focusable(true);
                    let paint: &mut PaintStyle = scene_node.get_mut_style().get_mut_paint();
                    if paint.get_cursor() == CursorIcon::Default {
                        paint.set_cursor(CursorIcon::Pointer);
                    }
                }
                if let Some(handler) = on_change {
                    scene_node.get_mut_handlers().set_on_change(Some(handler));
                }
                if let Some(handler) = on_scroll {
                    scene_node.get_mut_handlers().set_on_scroll(Some(handler));
                }
                if let Some(handler) = on_pointer_down {
                    scene_node
                        .get_mut_handlers()
                        .set_on_pointer_down(Some(handler));
                    let paint: &mut PaintStyle = scene_node.get_mut_style().get_mut_paint();
                    if paint.get_cursor() == CursorIcon::Default {
                        paint.set_cursor(CursorIcon::Pointer);
                    }
                }
                if let Some(handler) = on_pointer_move {
                    scene_node
                        .get_mut_handlers()
                        .set_on_pointer_move(Some(handler));
                }
                if let Some(handler) = on_pointer_up {
                    scene_node
                        .get_mut_handlers()
                        .set_on_pointer_up(Some(handler));
                }
                if let Some(handler) = on_pointer_enter {
                    scene_node
                        .get_mut_handlers()
                        .set_on_pointer_enter(Some(handler));
                }
                if let Some(handler) = on_pointer_leave {
                    scene_node
                        .get_mut_handlers()
                        .set_on_pointer_leave(Some(handler));
                }
                if let Some(handler) = on_key_down {
                    scene_node.get_mut_handlers().set_on_key_down(Some(handler));
                    scene_node.get_mut_interaction().set_focusable(true);
                }
                if let Some(handler) = on_focus {
                    scene_node.get_mut_handlers().set_on_focus(Some(handler));
                    scene_node.get_mut_interaction().set_focusable(true);
                }
                if let Some(handler) = on_blur {
                    scene_node.get_mut_handlers().set_on_blur(Some(handler));
                }
                if let Some(props) = a11y {
                    scene_node.set_a11y(Some(props));
                }
            },
            (),
        );
    });
}
