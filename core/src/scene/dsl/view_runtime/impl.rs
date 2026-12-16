use super::*;

/// Builder methods for `NodeInitPatch` consumed by `view!` procedural macro expansions.
impl NodeInitPatch {
    /// Sets explicit keyboard focusability on the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `bool` - Whether keyboard focus is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_focusable(mut self, focusable: bool) -> Self {
        let _: &mut Self = self.set_focusable(Some(focusable));
        self
    }

    /// Attaches an `on_click` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Click event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_click(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_click(Some(handler));
        self
    }

    /// Attaches an `on_change` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Change event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_change(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_change(Some(handler));
        self
    }

    /// Attaches an `on_scroll` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Scroll event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_scroll(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_scroll(Some(handler));
        self
    }

    /// Attaches an `on_pointer_down` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Pointer-down event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_pointer_down(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_pointer_down(Some(handler));
        self
    }

    /// Attaches an `on_pointer_move` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Pointer-move event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_pointer_move(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_pointer_move(Some(handler));
        self
    }

    /// Attaches an `on_pointer_up` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Pointer-up event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_pointer_up(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_pointer_up(Some(handler));
        self
    }

    /// Attaches an `on_pointer_enter` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Pointer-enter event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_pointer_enter(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_pointer_enter(Some(handler));
        self
    }

    /// Attaches an `on_pointer_leave` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Pointer-leave event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_pointer_leave(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_pointer_leave(Some(handler));
        self
    }

    /// Attaches a unified `on_hover` handler invoked on both `PointerEnter` and `PointerLeave`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Hover event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_hover(mut self, handler: EventHandler) -> Self {
        let leave_handler: EventHandler = Rc::clone(&handler);
        let _: &mut Self = self
            .set_on_pointer_enter(Some(handler))
            .set_on_pointer_leave(Some(leave_handler));
        self
    }

    /// Attaches an `on_key` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Key-down event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_key(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_key_down(Some(handler));
        self
    }

    /// Attaches an `on_focus` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Focus event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_focus(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_focus(Some(handler));
        self
    }

    /// Attaches an `on_blur` callback handler to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `EventHandler` - Blur event callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_on_blur(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_blur(Some(handler));
        self
    }

    /// Attaches semantic `A11yProps` accessibility metadata to the target node.
    ///
    /// # Arguments
    ///
    /// - `Self` - Patch builder.
    /// - `A11yProps` - Accessibility role, label, hint, and state metadata.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated patch builder.
    #[must_use]
    #[inline(always)]
    pub fn with_a11y(mut self, props: A11yProps) -> Self {
        let _: &mut Self = self.set_a11y(Some(props));
        self
    }
}

/// Static associated API wrappers on `NodeInitPatch`.
impl NodeInitPatch {
    /// Mounts a `view` container node with `Style::default()` in one monomorphic call.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created container node handle.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn mount_view_default() -> NodeId {
        mount_view_default()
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
    pub fn mount_view(style: Style) -> NodeId {
        mount_view(style)
    }

    /// Mounts a horizontal `row` flex container with default style in one monomorphic call.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created row container node handle.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn mount_row_default() -> NodeId {
        mount_row_default()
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
    pub fn mount_row(style: Style) -> NodeId {
        mount_row(style)
    }

    /// Mounts a vertical `column` flex container with default style in one monomorphic call.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created column container node handle.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn mount_column_default() -> NodeId {
        mount_column_default()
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
    pub fn mount_column(style: Style) -> NodeId {
        mount_column(style)
    }

    /// Mounts a 2-column `grid` container with default style in one monomorphic call.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created grid container node handle.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn mount_grid_default() -> NodeId {
        mount_grid_default()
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
    pub fn mount_grid(style: Style) -> NodeId {
        mount_grid(style)
    }

    /// Mounts a vertical `scroll` container with default style in one monomorphic call.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created scroll container node handle.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn mount_scroll_default() -> NodeId {
        mount_scroll_default()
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
    pub fn mount_scroll(style: Style) -> NodeId {
        mount_scroll(style)
    }

    /// Mounts a `portal` overlay node with default style in one monomorphic call.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created portal node handle.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn mount_portal_default() -> NodeId {
        mount_portal_default()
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
    pub fn mount_portal(style: Style) -> NodeId {
        mount_portal(style)
    }

    /// Mounts a logical `fragment` grouping node in one monomorphic call.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created fragment node handle.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn mount_fragment() -> NodeId {
        mount_fragment()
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
    pub fn mount_plain_text_str(content: &str) -> NodeId {
        mount_plain_text_str(content)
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
    pub fn mount_text_str(content: &str, style: Style) -> NodeId {
        mount_text_str(content, style)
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
    pub fn mount_input_node(state: InputNodeState, style: Style) -> NodeId {
        mount_input_node(state, style)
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
    pub fn mount_image_node(buffer: ImageBuffer, style: Style) -> NodeId {
        mount_image_node(buffer, style)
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
    pub fn mount_canvas_node(
        style: Style,
        caching: CanvasCaching,
        painter: CanvasDrawCallback,
    ) -> NodeId {
        mount_canvas_node(style, caching, painter)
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
    pub fn mount_dynamic_slot(
        slot_id: String,
        style: Style,
        hub: Option<DynamicUpdateHub>,
        fallback: DynamicSlotFallback,
    ) -> NodeId {
        mount_dynamic_slot(slot_id, style, hub, fallback)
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
    pub fn mount_dynamic_page_slot(
        route: String,
        style: Style,
        hub: Option<DynamicUpdateHub>,
        fallback: DynamicSlotFallback,
    ) -> NodeId {
        mount_dynamic_page_slot(route, style, hub, fallback)
    }

    /// Builds an empty fallback `DynamicSlotFallback` for `slot` and `page_slot` without duplicating closure AST per macro call site.
    ///
    /// # Returns
    ///
    /// - `DynamicSlotFallback` - Shared empty view fallback builder.
    #[must_use]
    pub fn empty_slot_fallback() -> DynamicSlotFallback {
        empty_slot_fallback()
    }

    /// Mounts a full-width column wrapper used for multi-child `slot` and `page_slot` fallbacks.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted full-width column wrapper node.
    #[must_use]
    pub fn mount_slot_fallback_column() -> NodeId {
        mount_slot_fallback_column()
    }

    /// Appends a single child `NodeId` to `parent` in one monomorphic call.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Parent container node handle.
    /// - `NodeId` - Child node handle to attach.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn append_view_child(parent: NodeId, child: NodeId) {
        append_view_child(parent, child)
    }

    /// Appends a slice of `children` to `parent` in one monomorphic call.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Parent container node handle.
    /// - `&[NodeId]` - Ordered child node handles to attach.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub fn append_view_children(parent: NodeId, children: &[NodeId]) {
        append_view_children(parent, children)
    }

    /// Mounts every item in `items` and appends the resulting slice to `parent`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Parent container node handle.
    /// - `Iter` - Iterable of mountable `Component` items.
    pub fn mount_spread_into<Iter, Item>(parent: NodeId, items: Iter)
    where
        Iter: IntoIterator<Item = Item>,
        Item: Component,
    {
        mount_spread_into(parent, items)
    }

    /// Mounts every item in `items` and appends the resulting `NodeId`s into `batch`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<NodeId>` - Target child accumulator.
    /// - `Iter` - Iterable of mountable `Component` items.
    pub fn extend_spread_into<Iter, Item>(batch: &mut Vec<NodeId>, items: Iter)
    where
        Iter: IntoIterator<Item = Item>,
        Item: Component,
    {
        extend_spread_into(batch, items)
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
    pub fn into_ui_event_handler<HandlerFn>(handler: HandlerFn) -> EventHandler
    where
        HandlerFn: FnMut(&Event) + 'static,
    {
        into_ui_event_handler(handler)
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
    pub fn into_canvas_painter<PainterFn>(painter: PainterFn) -> CanvasDrawCallback
    where
        PainterFn: FnMut(Rect, &mut DisplayList) + 'static,
    {
        into_canvas_painter(painter)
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
    pub fn finish_node_child(parent: NodeId, child: NodeId) -> NodeId {
        finish_node_child(parent, child)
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
    pub fn finish_node_children(parent: NodeId, children: &[NodeId]) -> NodeId {
        finish_node_children(parent, children)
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
    pub fn finish_node_on_click(node: NodeId, handler: EventHandler) -> NodeId {
        finish_node_on_click(node, handler)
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
    pub fn finish_node_patch(node: NodeId, patch: NodeInitPatch) -> NodeId {
        finish_node_patch(node, patch)
    }
}
