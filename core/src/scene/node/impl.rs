use super::*;

/// Detached default for `NodeTopology` with all link indices set to `NODE_INDEX_NONE`.
impl Default for NodeTopology {
    /// Creates an unattached leaf `NodeTopology` entry.
    ///
    /// # Returns
    ///
    /// - `Self` - Detached topology slot.
    #[inline(always)]
    fn default() -> Self {
        Self {
            parent: NODE_INDEX_NONE,
            first_child: NODE_INDEX_NONE,
            last_child: NODE_INDEX_NONE,
            next_sibling: NODE_INDEX_NONE,
            prev_sibling: NODE_INDEX_NONE,
            child_count: 0,
        }
    }
}

/// Safe optional accessors for `SceneNode`.
impl SceneNode {
    /// Creates an initialized live `SceneNode` with `generation` and `kind`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Slot generation tag.
    /// - `NodeKind` - Semantic node kind.
    /// - `Style` - Initial compiled style.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed scene node marked dirty for initial layout and paint.
    #[must_use]
    pub fn new(generation: u32, kind: NodeKind, style: Style) -> Self {
        let focusable: bool = matches!(kind, NodeKind::Input(_));
        Self {
            generation,
            alive: true,
            node_flags: NODE_FLAG_ALIVE,
            kind,
            style,
            layout_box: LayoutBox::default(),
            last_constraint: None,
            dirty: DirtyFlags::all(),
            parent: None,
            interaction: InteractionState::new(focusable, false, false, false),
            extras: None,
        }
    }

    /// Returns whether this node has lazily allocated cold optional metadata (`NodeExtras`), gated by `NODE_FLAG_HAS_EXTRAS`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when cold metadata has been allocated.
    #[must_use]
    #[inline(always)]
    pub(crate) fn has_extras(&self) -> bool {
        (self.get_node_flags() & NODE_FLAG_HAS_EXTRAS) != 0
    }

    /// Lazily allocates and returns a mutable reference to `NodeExtras`, raising `NODE_FLAG_HAS_EXTRAS`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut NodeExtras` - Mutable reference to boxed cold metadata.
    #[inline]
    fn extras_mut(&mut self) -> &mut NodeExtras {
        let next_flags: u16 = self.get_node_flags() | NODE_FLAG_HAS_EXTRAS;
        let _: &mut Self = self.set_node_flags(next_flags);
        let Self { extras, .. } = self;
        extras.get_or_insert_with(Box::default)
    }

    /// Removes and returns any lazily allocated cold metadata while clearing extras flags.
    ///
    /// # Returns
    ///
    /// - `Option<Box<NodeExtras>>` - Detached cold metadata box if present.
    pub(crate) fn take_extras(&mut self) -> Option<Box<NodeExtras>> {
        let extras_bits: u16 =
            NODE_FLAG_HAS_EXTRAS + NODE_FLAG_HAS_LIFECYCLE + NODE_FLAG_HAS_CLEANUP;
        let cleared: u16 = self.get_node_flags() & !extras_bits;
        let _: &mut Self = self.set_node_flags(cleared);
        let Self { extras, .. } = self;
        extras.take()
    }

    /// Drops any lazily allocated cold metadata on node disposal and clears extras flags.
    #[inline(always)]
    pub(crate) fn clear_extras(&mut self) {
        let _: Option<Box<NodeExtras>> = self.take_extras();
    }

    /// Returns a shared reference to the compiled `Style` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `&Style` - Borrowed compiled style reference.
    #[must_use]
    #[inline(always)]
    pub fn style_ref(&self) -> &Style {
        let Self { style, .. } = self;
        style
    }

    /// Returns a shared reference to the compiled `LayoutStyle` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `&LayoutStyle` - Borrowed layout style reference.
    #[must_use]
    #[inline(always)]
    pub fn layout_ref(&self) -> &LayoutStyle {
        self.style_ref().layout_ref()
    }

    /// Returns a shared reference to the compiled `PaintStyle` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `&PaintStyle` - Borrowed paint style reference.
    #[must_use]
    #[inline(always)]
    pub fn paint_ref(&self) -> &PaintStyle {
        self.style_ref().paint_ref()
    }

    /// Returns a shared reference to the compiled `TextStyle` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `&TextStyle` - Borrowed typography style reference.
    #[must_use]
    #[inline(always)]
    pub fn text_ref(&self) -> &TextStyle {
        self.style_ref().text_ref()
    }

    /// Returns a shared reference to the computed `LayoutBox` without copying by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `&LayoutBox` - Borrowed layout geometry reference.
    #[must_use]
    #[inline(always)]
    pub fn layout_box_ref(&self) -> &LayoutBox {
        let Self { layout_box, .. } = self;
        layout_box
    }

    /// Returns the optional parent `NodeId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Parent node handle if attached.
    #[must_use]
    #[inline(always)]
    pub fn parent_id(&self) -> Option<NodeId> {
        let Self { parent, .. } = self;
        *parent
    }

    /// Returns a shared reference to the node's `EventHandlers` without allocating `NodeExtras`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `&EventHandlers` - Borrowed event handler table (shared empty table when unallocated).
    #[must_use]
    #[inline(always)]
    pub fn get_handlers(&self) -> &EventHandlers {
        let Self { extras, .. } = self;
        match extras {
            Some(ext) => ext.get_handlers(),
            None => EMPTY_EVENT_HANDLERS_REF,
        }
    }

    /// Returns a mutable reference to the node's `EventHandlers`, allocating `NodeExtras` lazily.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut EventHandlers` - Mutable event handler table.
    #[inline]
    pub fn get_mut_handlers(&mut self) -> &mut EventHandlers {
        self.extras_mut().get_mut_handlers()
    }

    /// Replaces the node's `EventHandlers`, avoiding allocation when setting an empty table on a plain node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `EventHandlers` - Replacement event handler collection.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_handlers(&mut self, value: EventHandlers) -> &mut Self {
        if !self.has_extras() && value.is_empty() {
            return self;
        }
        let _: &mut NodeExtras = self.extras_mut().set_handlers(value);
        self
    }

    /// Returns the optional hover paint style override.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<PaintStyle>` - Hover paint style if registered.
    #[must_use]
    #[inline(always)]
    pub fn hover_paint(&self) -> Option<PaintStyle> {
        let Self { extras, .. } = self;
        extras
            .as_deref()
            .and_then(|ext: &NodeExtras| ext.hover_style)
    }

    /// Sets the optional hover paint style override.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Option<PaintStyle>` - Hover paint override or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_hover_style(&mut self, value: Option<PaintStyle>) -> &mut Self {
        if !self.has_extras() && value.is_none() {
            return self;
        }
        let _: &mut NodeExtras = self.extras_mut().set_hover_style(value);
        self
    }

    /// Returns a mutable reference to the optional hover paint style slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut Option<PaintStyle>` - Mutable hover paint override slot.
    #[inline]
    pub fn get_mut_hover_style(&mut self) -> &mut Option<PaintStyle> {
        self.extras_mut().get_mut_hover_style()
    }

    /// Sets the optional reconciliation key for keyed list items.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Option<String>` - Reconciliation key or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_key(&mut self, value: Option<String>) -> &mut Self {
        if !self.has_extras() && value.is_none() {
            return self;
        }
        let _: &mut NodeExtras = self.extras_mut().set_key(value);
        self
    }

    /// Returns a mutable reference to the optional reconciliation key slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut Option<String>` - Mutable reconciliation key slot.
    #[inline]
    pub fn get_mut_key(&mut self) -> &mut Option<String> {
        self.extras_mut().get_mut_key()
    }

    /// Returns whether this node carries attached cleanup callbacks or an owner tag in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `NODE_FLAG_HAS_CLEANUP` is set.
    #[must_use]
    #[inline(always)]
    pub fn has_cleanup(&self) -> bool {
        (self.get_node_flags() & NODE_FLAG_HAS_CLEANUP) != 0
    }

    /// Attaches a boxed one-shot cleanup callback invoked when this node is disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Box<dyn FnOnce()>` - Cleanup callback to execute on disposal.
    #[inline]
    pub fn add_boxed_cleanup(&mut self, cleanup: Box<dyn FnOnce()>) {
        self.extras_mut().get_mut_cleanups().push(cleanup);
        let next_flags: u16 = self.get_node_flags() | NODE_FLAG_HAS_CLEANUP;
        let _: &mut Self = self.set_node_flags(next_flags);
    }

    /// Attaches a one-shot cleanup callback invoked when this node is disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `CallbackFn` - Cleanup closure executed on disposal.
    #[inline]
    pub fn add_cleanup<CallbackFn>(&mut self, cleanup: CallbackFn)
    where
        CallbackFn: FnOnce() + 'static,
    {
        self.add_boxed_cleanup(Box::new(cleanup));
    }

    /// Removes and returns all attached cleanup callbacks during node disposal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `Vec<Box<dyn FnOnce()>>` - Drained cleanup callbacks in registration order.
    #[inline]
    pub(crate) fn take_cleanups(&mut self) -> Vec<Box<dyn FnOnce()>> {
        let Self { extras, .. } = self;
        let (drained, still_has_owner): (Vec<Box<dyn FnOnce()>>, bool) = match extras.as_deref_mut()
        {
            Some(ext) => {
                let items: Vec<Box<dyn FnOnce()>> = if ext.cleanups.is_empty() {
                    Vec::new()
                } else {
                    take(ext.get_mut_cleanups())
                };
                (items, ext.owner_tag.is_some())
            }
            None => (Vec::new(), false),
        };
        if !still_has_owner {
            let cleared: u16 = self.get_node_flags() & !NODE_FLAG_HAS_CLEANUP;
            let _: &mut Self = self.set_node_flags(cleared);
        }
        drained
    }

    /// Returns the optional opaque owner tag attached to this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Attached owner tag if set.
    #[must_use]
    #[inline(always)]
    pub fn owner_tag(&self) -> Option<u64> {
        let Self { extras, .. } = self;
        extras.as_deref().and_then(|ext: &NodeExtras| ext.owner_tag)
    }

    /// Sets or clears the optional opaque owner tag on this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Option<u64>` - Opaque owner tag or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_owner_tag(&mut self, value: Option<u64>) -> &mut Self {
        if !self.has_extras() && value.is_none() {
            return self;
        }
        let has_remaining_cleanup: bool = {
            let ext: &mut NodeExtras = self.extras_mut();
            let _: &mut NodeExtras = ext.set_owner_tag(value);
            value.is_some() || !ext.cleanups.is_empty()
        };
        let next_flags: u16 = if has_remaining_cleanup {
            self.get_node_flags() | NODE_FLAG_HAS_CLEANUP
        } else {
            self.get_node_flags() & !NODE_FLAG_HAS_CLEANUP
        };
        let _: &mut Self = self.set_node_flags(next_flags);
        self
    }

    /// Returns a cloned handle to the custom canvas painter if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<CanvasDrawCallback>` - Custom canvas callback if set.
    #[must_use]
    #[inline(always)]
    pub fn canvas_callback(&self) -> Option<CanvasDrawCallback> {
        let Self { extras, .. } = self;
        extras
            .as_deref()
            .and_then(|ext: &NodeExtras| ext.canvas_painter.clone())
    }

    /// Sets the optional custom 2D canvas draw callback on this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Option<CanvasDrawCallback>` - Custom canvas painter or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_canvas_painter(&mut self, value: Option<CanvasDrawCallback>) -> &mut Self {
        if !self.has_extras() && value.is_none() {
            return self;
        }
        let _: &mut NodeExtras = self.extras_mut().set_canvas_painter(value);
        self
    }

    /// Returns a mutable reference to the optional custom canvas painter slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut Option<CanvasDrawCallback>` - Mutable canvas painter slot.
    #[inline]
    pub fn get_mut_canvas_painter(&mut self) -> &mut Option<CanvasDrawCallback> {
        self.extras_mut().get_mut_canvas_painter()
    }

    /// Borrows the optional explicit semantic accessibility metadata attached to this node without cloning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&A11yProps>` - Borrowed accessibility metadata if explicitly configured (`None` in O(1) when `extras` is absent).
    #[must_use]
    #[inline(always)]
    pub fn a11y_props_ref(&self) -> Option<&A11yProps> {
        let Self { extras, .. } = self;
        extras
            .as_deref()
            .and_then(|ext: &NodeExtras| ext.a11y.as_ref())
    }

    /// Returns the optional explicit semantic accessibility metadata attached to this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<A11yProps>` - Cloned accessibility metadata if explicitly configured.
    #[must_use]
    #[inline(always)]
    pub fn a11y_props(&self) -> Option<A11yProps> {
        self.a11y_props_ref().cloned()
    }

    /// Sets the optional semantic accessibility metadata on this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Option<A11yProps>` - Accessibility metadata or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_a11y(&mut self, value: Option<A11yProps>) -> &mut Self {
        if !self.has_extras() && value.is_none() {
            return self;
        }
        let _: &mut NodeExtras = self.extras_mut().set_a11y(value);
        self
    }

    /// Returns a mutable reference to the optional accessibility metadata slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut Option<A11yProps>` - Mutable accessibility metadata slot.
    #[inline]
    pub fn get_mut_a11y(&mut self) -> &mut Option<A11yProps> {
        self.extras_mut().get_mut_a11y()
    }

    /// Returns the optional virtualized scroll metrics `(scroll_y, total_content_height)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32)>` - Virtual scroll position and full content height when configured.
    #[must_use]
    #[inline(always)]
    pub fn virtual_scroll_metrics(&self) -> Option<(f32, f32)> {
        let Self { extras, .. } = self;
        extras
            .as_deref()
            .and_then(|ext: &NodeExtras| ext.virtual_scroll)
    }

    /// Sets the optional virtualized scroll metrics `(scroll_y, total_content_height)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Option<(f32, f32)>` - Virtual scroll metrics or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_virtual_scroll(&mut self, value: Option<(f32, f32)>) -> &mut Self {
        if !self.has_extras() && value.is_none() {
            return self;
        }
        let _: &mut NodeExtras = self.extras_mut().set_virtual_scroll(value);
        self
    }

    /// Returns a mutable reference to the optional virtualized scroll metrics slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut Option<(f32, f32)>` - Mutable virtual scroll metrics slot.
    #[inline]
    pub fn get_mut_virtual_scroll(&mut self) -> &mut Option<(f32, f32)> {
        self.extras_mut().get_mut_virtual_scroll()
    }

    /// Returns the cached layout constraint if previously laid out.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Option<AvailableSpace>` - Last layout constraint.
    #[must_use]
    #[inline(always)]
    pub(crate) fn cached_constraint(&self) -> Option<AvailableSpace> {
        let Self {
            last_constraint, ..
        } = self;
        *last_constraint
    }

    /// Registers a `Lifecycle` observer on this scene node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Rc<dyn Lifecycle>` - Shared lifecycle hook observer.
    #[inline]
    pub fn add_lifecycle(&mut self, hook: Rc<dyn Lifecycle>) {
        self.extras_mut().get_mut_lifecycles().push(hook);
        let next_flags: u16 = self.get_node_flags() | NODE_FLAG_HAS_LIFECYCLE;
        let _: &mut Self = self.set_node_flags(next_flags);
    }

    /// Returns a mutable reference to the lifecycle observer vector.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<Rc<dyn Lifecycle>>` - Mutable lifecycle observer list.
    #[inline]
    pub fn get_mut_lifecycles(&mut self) -> &mut Vec<Rc<dyn Lifecycle>> {
        self.extras_mut().get_mut_lifecycles()
    }

    /// Replaces the lifecycle observer vector on this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    /// - `Vec<Rc<dyn Lifecycle>>` - Replacement lifecycle observers.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable scene node for chaining.
    #[inline]
    pub fn set_lifecycles(&mut self, value: Vec<Rc<dyn Lifecycle>>) -> &mut Self {
        if !self.has_extras() && value.is_empty() {
            return self;
        }
        let _: &mut NodeExtras = self.extras_mut().set_lifecycles(value);
        self
    }

    /// Returns cloned handles to all `Lifecycle` observers attached to this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene node reference.
    ///
    /// # Returns
    ///
    /// - `Vec<Rc<dyn Lifecycle>>` - Attached lifecycle observers.
    #[must_use]
    #[inline]
    pub fn lifecycle_observers(&self) -> Vec<Rc<dyn Lifecycle>> {
        let Self { extras, .. } = self;
        match extras.as_deref() {
            Some(ext) if !ext.lifecycles.is_empty() => ext.lifecycles.clone(),
            _ => Vec::new(),
        }
    }

    /// Removes and returns all `Lifecycle` observers attached to this node during disposal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene node.
    ///
    /// # Returns
    ///
    /// - `Vec<Rc<dyn Lifecycle>>` - Drained lifecycle observers.
    #[inline]
    pub(crate) fn take_lifecycles(&mut self) -> Vec<Rc<dyn Lifecycle>> {
        let cleared: u16 = self.get_node_flags() & !NODE_FLAG_HAS_LIFECYCLE;
        let _: &mut Self = self.set_node_flags(cleared);
        let Self { extras, .. } = self;
        match extras.as_deref_mut() {
            Some(ext) if !ext.lifecycles.is_empty() => take(ext.get_mut_lifecycles()),
            _ => Vec::new(),
        }
    }
}
