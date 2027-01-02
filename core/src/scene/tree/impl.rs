use super::*;

/// Forward iteration over a node's direct children via intrusive `next_sibling` links.
impl Iterator for SceneChildIter<'_> {
    type Item = NodeId;

    /// Advances to the next direct child in O(1) with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable child iterator.
    ///
    /// # Returns
    ///
    /// - `Option<Self::Item>` - Next child handle or `None` when exhausted.
    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            meta,
            topology,
            head,
            tail,
            remaining,
        } = self;
        if *remaining == 0 || *head == NODE_INDEX_NONE {
            return None;
        }
        let idx: u32 = *head;
        *remaining -= 1;
        if *remaining == 0 || idx == *tail {
            *head = NODE_INDEX_NONE;
            *tail = NODE_INDEX_NONE;
        } else {
            *head = topology[idx as usize].get_next_sibling();
        }
        let generation: u32 = meta[idx as usize].get_generation();
        Some(NodeId::new(idx, generation))
    }

    /// Returns exact lower and upper bounds on remaining children.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Child iterator reference.
    ///
    /// # Returns
    ///
    /// - `(usize, Option<usize>)` - Exact remaining child count bounds.
    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let Self { remaining, .. } = *self;
        (remaining, Some(remaining))
    }
}

/// Reverse iteration over a node's direct children via intrusive `prev_sibling` links.
impl DoubleEndedIterator for SceneChildIter<'_> {
    /// Advances backward from the last child in O(1) with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable child iterator.
    ///
    /// # Returns
    ///
    /// - `Option<Self::Item>` - Previous child handle from the back or `None` when exhausted.
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let Self {
            meta,
            topology,
            head,
            tail,
            remaining,
        } = self;
        if *remaining == 0 || *tail == NODE_INDEX_NONE {
            return None;
        }
        let idx: u32 = *tail;
        *remaining -= 1;
        if *remaining == 0 || idx == *head {
            *head = NODE_INDEX_NONE;
            *tail = NODE_INDEX_NONE;
        } else {
            *tail = topology[idx as usize].get_prev_sibling();
        }
        let generation: u32 = meta[idx as usize].get_generation();
        Some(NodeId::new(idx, generation))
    }
}

/// Exact-length marker for `SceneChildIter`.
impl ExactSizeIterator for SceneChildIter<'_> {}

/// Default scene tree with a pre-created root `View` node.
impl Default for SceneTree {
    /// Allocates a new `SceneTree` containing a root container node.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized scene tree.
    fn default() -> Self {
        let root_style: Style = Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0));
        let root_compact: CompactPaintStyle =
            CompactPaintStyle::from_paint(root_style.paint_ref(), EFFECT_ID_NONE);
        let root_sigs: (u64, u64) = compute_style_sigs(&root_style);
        let root_node: SceneNode = SceneNode::new(1, NodeKind::View, root_style);
        let init_cap: usize = 64;
        let mut nodes: Vec<SceneNode> = Vec::with_capacity(init_cap);
        nodes.push(root_node);
        let mut meta: Vec<NodeMeta> = Vec::with_capacity(init_cap);
        meta.push(NodeMeta::new(1, NODE_FLAG_ALIVE, DIRTY_ALL));
        let mut topology: Vec<NodeTopology> = Vec::with_capacity(init_cap);
        topology.push(NodeTopology::default());
        let mut compact_paints: Vec<CompactPaintStyle> = Vec::with_capacity(init_cap);
        compact_paints.push(root_compact);
        let mut paint_epochs: Vec<u32> = Vec::with_capacity(init_cap);
        paint_epochs.push(0);
        let mut subtree_paint_epochs: Vec<u64> = Vec::with_capacity(init_cap);
        subtree_paint_epochs.push(1);
        let mut node_mutation_epochs: Vec<u32> = Vec::with_capacity(init_cap);
        node_mutation_epochs.push(1);
        let mut style_sigs: Vec<(u64, u64)> = Vec::with_capacity(init_cap);
        style_sigs.push(root_sigs);
        let mut subtree_bounds: Vec<Rect> = Vec::with_capacity(init_cap);
        subtree_bounds.push(Rect::default());
        let mut subtree_bounds_gen: Vec<u32> = Vec::with_capacity(init_cap);
        subtree_bounds_gen.push(0);
        Self {
            nodes,
            meta,
            topology,
            compact_paints,
            effect_table: EffectTable::default(),
            free_list: Vec::new(),
            live_count: 1,
            live_lifecycle_count: 0,
            root: NodeId::new(0, 1),
            focus: FocusManager::default(),
            revision: 1,
            topology_revision: 1,
            transitions: Vec::new(),
            caret_visible: true,
            portal_nodes: Vec::new(),
            scroll_nodes: Vec::new(),
            dirty_paint_nodes: Vec::new(),
            full_damage_pending: true,
            layout_damage_pending: true,
            full_damage_overflow: false,
            created_since_damage: 0,
            extra_logical_damage: Vec::new(),
            text_selection: None,
            text_selection_spans: Vec::new(),
            touch_selection_active: false,
            touch_selection_dragging: false,
            touch_selection_input_node: None,
            touch_selection_theme: TouchSelectionToolbarTheme::default(),
            touch_selection_pressed: None,
            backdrop_blur_nodes: Vec::new(),
            layout_invalidations: 1,
            last_collect_composite_only: false,
            theme_entries: HashMap::new(),
            paint_epochs,
            subtree_paint_epochs,
            subtree_paint_clock: 1,
            node_mutation_epochs,
            serial_layout_epoch: 0,
            style_sigs,
            has_stale_hidden_dirty: false,
            pending_scroll_into_view: Vec::new(),
            active_webview_node: None,
            scrollbars_suppressed: false,
            keyboard_inset_height: 0.0,
            keyboard_viewport_height: 0.0,
            keyboard_safe_top: 0.0,
            keyboard_avoidance_pending: false,
            keyboard_lifted_overlay: None,
            subtree_bounds,
            subtree_bounds_gen,
            spatial_indices: HashMap::new(),
            dirty_layout_nodes: Vec::new(),
            dirty_layout_overflow: true,
            paint_only_revision: 0,
            pending_interaction_events: Vec::new(),
            error_boundaries: HashMap::new(),
            replace_keep_stamps: Vec::new(),
            replace_keep_epoch: 0,
            replace_old_scratch: Vec::new(),
            dispose_stack_scratch: Vec::new(),
        }
    }
}

/// Generation-guarded theme ownership and origin snapshot bookkeeping for in-place theme remaps.
impl SceneTree {
    /// Returns the live generation of `id`, or `None` when the handle is stale or disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Live generation when `id` refers to an alive node.
    fn live_generation(&self, id: NodeId) -> Option<u32> {
        let meta: &NodeMeta = self.get_meta().get(id.as_usize())?;
        ((meta.get_flags() & NODE_FLAG_ALIVE) != 0 && meta.get_generation() == id.get_generation())
            .then_some(id.get_generation())
    }

    /// Returns the generation-validated theme entry for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<ThemeNodeEntry>` - Entry when present and belonging to the live generation.
    fn theme_entry(&self, id: NodeId) -> Option<ThemeNodeEntry> {
        let generation: u32 = self.live_generation(id)?;
        let Self { theme_entries, .. } = self;
        theme_entries
            .get(&id.get_index())
            .copied()
            .filter(|entry: &ThemeNodeEntry| entry.get_generation() == generation)
    }

    /// Updates (or creates) the generation-validated theme entry for `id` via `apply`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Mutation applied to the fresh or existing entry.
    fn update_theme_entry<CallbackFn>(&mut self, id: NodeId, apply: CallbackFn)
    where
        CallbackFn: FnOnce(&mut ThemeNodeEntry),
    {
        let Some(generation) = self.live_generation(id) else {
            return;
        };
        let Self { theme_entries, .. } = self;
        let entry: &mut ThemeNodeEntry = theme_entries
            .entry(id.get_index())
            .or_insert_with(|| ThemeNodeEntry::new(generation, false, None));
        if entry.get_generation() != generation {
            *entry = ThemeNodeEntry::new(generation, false, None);
        }
        apply(entry);
    }

    /// Marks `id` as reactively theme-owned by its component so generic in-place theme remaps skip its paint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `bool` - Whether the component owns the node's themed paint.
    pub fn set_theme_owned(&mut self, id: NodeId, owned: bool) {
        if !owned && self.theme_entry(id).is_none() {
            return;
        }
        self.update_theme_entry(id, |entry: &mut ThemeNodeEntry| {
            entry.set_owned(owned);
        });
    }

    /// Returns whether `id` is reactively theme-owned by its component.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when generic theme remaps must skip `id`.
    #[must_use]
    pub fn is_theme_owned(&self, id: NodeId) -> bool {
        self.theme_entry(id)
            .is_some_and(|entry: ThemeNodeEntry| entry.get_owned())
    }

    /// Returns the theme-origin paint snapshot recorded for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<ThemeBaseline>` - Recorded origin snapshot, if any.
    #[must_use]
    pub fn theme_baseline(&self, id: NodeId) -> Option<ThemeBaseline> {
        self.theme_entry(id)
            .and_then(|entry: ThemeNodeEntry| entry.get_baseline())
    }

    /// Records (or clears) the theme-origin paint snapshot for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `Option<ThemeBaseline>` - Origin snapshot to store, or `None` to clear.
    pub fn set_theme_baseline(&mut self, id: NodeId, baseline: Option<ThemeBaseline>) {
        if baseline.is_none() && self.theme_entry(id).is_none() {
            return;
        }
        self.update_theme_entry(id, |entry: &mut ThemeNodeEntry| {
            entry.set_baseline(baseline);
        });
    }
}

/// Core retained scene graph mutation and traversal operations.
impl SceneTree {
    /// Registers or removes a backdrop-blur effect radius on `id` for effect-dependency damage propagation and paint emission.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target scene node handle.
    /// - `f32` - Gaussian backdrop blur radius in logical pixels (`<= 0.0` removes backdrop blur).
    pub fn set_backdrop_blur(&mut self, id: NodeId, blur_radius: f32) {
        if self.get_node(id).is_none() {
            return;
        }
        let clamped: f32 = if blur_radius.is_finite() {
            blur_radius.clamp(0.0, 96.0)
        } else {
            0.0
        };
        let prev_radius: f32 = self.backdrop_blur_radius(id);
        if (prev_radius - clamped).abs() <= 0.001 {
            return;
        }
        if prev_radius > 0.0 {
            self.record_node_logical_damage(id);
        }
        let blurs: &mut Vec<(NodeId, f32)> = self.get_mut_backdrop_blur_nodes();
        if clamped <= 0.0 {
            blurs.retain(|entry: &(NodeId, f32)| entry.0 != id);
        } else if let Some(slot) = blurs
            .iter_mut()
            .find(|entry: &&mut (NodeId, f32)| entry.0 == id)
        {
            slot.1 = clamped;
        } else {
            blurs.push((id, clamped));
        }
        let paint_copy: Option<PaintStyle> =
            self.get_node(id).map(|node: &SceneNode| *node.paint_ref());
        if let Some(paint) = paint_copy {
            self.sync_node_compact_paint(id.as_usize(), &paint, clamped);
        }
        self.mark_dirty(id, DIRTY_PAINT);
    }

    /// Returns the configured backdrop-blur radius in logical pixels for `id` (`0.0` when unset).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `f32` - Active backdrop-blur radius in logical pixels.
    #[must_use]
    pub fn backdrop_blur_radius(&self, id: NodeId) -> f32 {
        for &(nid, radius) in self.get_backdrop_blur_nodes().iter() {
            if nid == id {
                return radius;
            }
        }
        0.0
    }

    /// Returns `true` when at least one live node has an active backdrop-blur effect.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether backdrop-blur effect dependency tracking is active.
    #[must_use]
    pub fn has_backdrop_blur_nodes(&self) -> bool {
        !self.get_backdrop_blur_nodes().is_empty()
    }

    /// Expands `damage` to include every visible backdrop-blur node whose sampling region intersects any damaged rect (fixpoint propagation).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `&mut DamageRegion` - Active physical damage region to expand.
    /// - `f32` - Active display scale factor.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of backdrop-blur nodes added to `damage` due to overlapping underlying mutations.
    pub fn propagate_effect_damage(&self, damage: &mut DamageRegion, scale: f32) -> usize {
        if damage.get_full_damage() || self.get_backdrop_blur_nodes().is_empty() {
            return 0;
        }
        let clamped_scale: f32 = scale.max(0.5);
        let blur_count: usize = self.get_backdrop_blur_nodes().len();
        let mut dirtied: Vec<bool> = vec![false; blur_count];
        let mut total_added: usize = 0;
        let mut changed: bool = true;
        while changed && !damage.get_full_damage() {
            changed = false;
            if damage.bounds_rect().is_none() {
                break;
            }
            for (idx, &(nid, blur_radius)) in self.get_backdrop_blur_nodes().iter().enumerate() {
                if dirtied[idx] || blur_radius <= 0.0 || !self.is_node_visible(nid) {
                    continue;
                }
                let Some(screen_rect) = self.node_screen_bounds(nid) else {
                    continue;
                };
                if screen_rect.get_width() <= 0.0 || screen_rect.get_height() <= 0.0 {
                    continue;
                }
                let sigma: f32 = (blur_radius * 0.5).max(0.75);
                let halo: f32 = (sigma * 3.0).ceil() + 2.0;
                let sample_logical: Rect = Rect::new(
                    screen_rect.get_x() - halo,
                    screen_rect.get_y() - halo,
                    screen_rect.get_width() + halo * 2.0,
                    screen_rect.get_height() + halo * 2.0,
                );
                let sample_phys: Rect =
                    Self::scale_logical_to_phys_rect(sample_logical, clamped_scale);
                let output_phys: Rect = Self::scale_logical_to_phys_rect(
                    Rect::new(
                        screen_rect.get_x() - 2.0,
                        screen_rect.get_y() - 2.0,
                        screen_rect.get_width() + 4.0,
                        screen_rect.get_height() + 4.0,
                    ),
                    clamped_scale,
                );
                let (rects, count): ([Rect; 8], usize) =
                    damage.normalized_rects(u32::MAX, u32::MAX);
                let overlaps: bool = rects
                    .iter()
                    .take(count)
                    .any(|rect_bounds: &Rect| rect_bounds.intersect(sample_phys).is_some());
                if overlaps {
                    damage.add_rect(output_phys);
                    dirtied[idx] = true;
                    total_added += 1;
                    changed = true;
                }
            }
        }
        total_added
    }

    /// Computes surgical effect-dependency damage across visible backdrop-blur nodes and `extra_portals`, expanding ONLY intersecting or dirty regions by `ceil(2.0 * blur_radius)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `&mut DirtyRectSet` - Active multi-rect dirty set in physical pixels.
    /// - `&[PortalBackdropRegion]` - Visible top-layer portal descriptors in logical coordinates.
    /// - `u32` - Physical viewport width in pixels.
    /// - `u32` - Physical viewport height in pixels.
    /// - `f32` - Active display scale factor.
    /// - `f32` - Area coverage threshold in `(0.1..=1.0]` promoting to `FullFrame`.
    ///
    /// # Returns
    ///
    /// - `EffectDamageReport` - Counts of expanded/skipped regions and whether full-frame escalation occurred.
    pub fn effect_dependency_damage(
        &self,
        dirty_set: &mut DirtyRectSet,
        extra_portals: &[PortalBackdropRegion],
        viewport_w: u32,
        viewport_h: u32,
        scale: f32,
        full_ratio_threshold: f32,
    ) -> EffectDamageReport {
        let mut overflow_scratch: Vec<PortalBackdropRegion> = Vec::new();
        self.effect_dependency_damage_with_scratch(
            dirty_set,
            extra_portals,
            (viewport_w, viewport_h),
            scale,
            full_ratio_threshold,
            &mut overflow_scratch,
        )
    }

    /// Expands `dirty_set` for visible backdrop-blur nodes and `extra_portals`, reusing `overflow_scratch` when region counts exceed the stack fast-path.
    ///
    /// # Arguments
    ///
    /// - `&mut DirtyRectSet` - Accumulated physical dirty rectangles for the frame.
    /// - `&[PortalBackdropRegion]` - Extra visible top-layer portal backdrop descriptors.
    /// - `(u32, u32)` - Surface physical `(width, height)` in pixels.
    /// - `f32` - Logical-to-physical scale factor.
    /// - `f32` - Area coverage threshold in `(0.1..=1.0]` promoting to `FullFrame`.
    /// - `&mut Vec<PortalBackdropRegion>` - Caller-owned reusable overflow buffer eliminating heap churn above `EFFECT_DAMAGE_INLINE_REGION_CAPACITY`.
    ///
    /// # Returns
    ///
    /// - `EffectDamageReport` - Counts of expanded/skipped regions and whether full-frame escalation occurred.
    pub(crate) fn effect_dependency_damage_with_scratch(
        &self,
        dirty_set: &mut DirtyRectSet,
        extra_portals: &[PortalBackdropRegion],
        viewport: (u32, u32),
        scale: f32,
        full_ratio_threshold: f32,
        overflow_scratch: &mut Vec<PortalBackdropRegion>,
    ) -> EffectDamageReport {
        let (viewport_w, viewport_h): (u32, u32) = viewport;
        if dirty_set.get_full_frame() {
            return EffectDamageReport::new(
                0,
                extra_portals.len() + self.get_backdrop_blur_nodes().len(),
                true,
            );
        }
        let blur_nodes: &[(NodeId, f32)] = self.get_backdrop_blur_nodes().as_slice();
        if blur_nodes.is_empty() {
            return dirty_set.apply_effect_dependency_damage(
                extra_portals,
                viewport_w,
                viewport_h,
                scale,
                full_ratio_threshold,
            );
        }
        let region_capacity: usize = extra_portals.len().saturating_add(blur_nodes.len());
        let mut combined_inline: [PortalBackdropRegion; EFFECT_DAMAGE_INLINE_REGION_CAPACITY] =
            [PortalBackdropRegion::default(); EFFECT_DAMAGE_INLINE_REGION_CAPACITY];
        let combined: &mut [PortalBackdropRegion] =
            if region_capacity <= EFFECT_DAMAGE_INLINE_REGION_CAPACITY {
                &mut combined_inline[..region_capacity]
            } else {
                overflow_scratch.clear();
                overflow_scratch.resize(region_capacity, PortalBackdropRegion::default());
                overflow_scratch.as_mut_slice()
            };
        combined[..extra_portals.len()].copy_from_slice(extra_portals);
        let mut combined_len: usize = extra_portals.len();
        for &(nid, blur_radius) in blur_nodes.iter() {
            if blur_radius <= 0.0 || !self.is_node_visible(nid) {
                continue;
            }
            if let Some(screen_rect) = self.node_screen_bounds(nid)
                && screen_rect.get_width() > 0.0
                && screen_rect.get_height() > 0.0
            {
                let is_dirty: bool = self
                    .get_node(nid)
                    .map(|scene_node: &SceneNode| scene_node.get_dirty().get_bits() != DIRTY_NONE)
                    .unwrap_or(false);
                combined[combined_len] =
                    PortalBackdropRegion::new(screen_rect, blur_radius, is_dirty);
                combined_len += 1;
            }
        }
        dirty_set.apply_effect_dependency_damage(
            &combined[..combined_len],
            viewport_w,
            viewport_h,
            scale,
            full_ratio_threshold,
        )
    }

    /// Returns the incrementally maintained slice of live `NodeKind::Portal` and `Position::Fixed` nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `&[NodeId]` - Live top-layer portal and fixed-position node handles.
    #[must_use]
    #[inline(always)]
    pub fn portal_nodes(&self) -> &[NodeId] {
        let Self { portal_nodes, .. } = self;
        portal_nodes.as_slice()
    }

    /// Returns `true` when at least one live `NodeKind::Portal` or `Position::Fixed` node is registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether any top-layer portal or fixed node exists in the scene.
    #[must_use]
    #[inline(always)]
    pub fn has_portal_nodes(&self) -> bool {
        let Self { portal_nodes, .. } = self;
        !portal_nodes.is_empty()
    }

    /// Synchronizes `id` membership in `portal_nodes` and `NODE_FLAG_IS_PORTAL` whenever a top-layer node is created, mutated, or disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `bool` - Whether the node currently qualifies as a `Portal` or `Position::Fixed` top-layer node.
    fn sync_portal_registration(&mut self, id: NodeId, is_portal: bool) {
        if let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
            let next: u16 = if is_portal {
                meta.get_flags() | NODE_FLAG_IS_PORTAL
            } else {
                meta.get_flags() & !NODE_FLAG_IS_PORTAL
            };
            let _: &mut NodeMeta = meta.set_flags(next);
        }
        let portals: &mut Vec<NodeId> = self.get_mut_portal_nodes();
        if is_portal {
            if !portals.contains(&id) {
                portals.push(id);
            }
        } else if !portals.is_empty() {
            portals.retain(|existing: &NodeId| *existing != id);
        }
    }

    /// Returns the incrementally maintained slice of live `Overflow::Scroll` container nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `&[NodeId]` - Live scroll container node handles.
    #[must_use]
    #[inline(always)]
    pub fn scroll_nodes(&self) -> &[NodeId] {
        let Self { scroll_nodes, .. } = self;
        scroll_nodes.as_slice()
    }

    /// Returns `true` when at least one live `Overflow::Scroll` container is registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether any scroll container exists in the scene.
    #[must_use]
    #[inline(always)]
    pub fn has_scroll_nodes(&self) -> bool {
        let Self { scroll_nodes, .. } = self;
        !scroll_nodes.is_empty()
    }

    /// Synchronizes `id` membership in `scroll_nodes` and `NODE_FLAG_IS_SCROLL_CONTAINER`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `bool` - Whether the node currently uses `Overflow::Scroll`.
    fn sync_scroll_registration(&mut self, id: NodeId, is_scroll: bool) {
        if let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
            let next: u16 = if is_scroll {
                meta.get_flags() | NODE_FLAG_IS_SCROLL_CONTAINER
            } else {
                meta.get_flags() & !NODE_FLAG_IS_SCROLL_CONTAINER
            };
            let _: &mut NodeMeta = meta.set_flags(next);
        }
        let scrolls: &mut Vec<NodeId> = self.get_mut_scroll_nodes();
        if is_scroll {
            if !scrolls.contains(&id) {
                scrolls.push(id);
            }
        } else if !scrolls.is_empty() {
            scrolls.retain(|existing: &NodeId| *existing != id);
        }
    }

    /// Synchronizes the 32-byte `CompactPaintStyle` and sparse `EffectTable` slot for node index `idx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Node arena slot index.
    /// - `&PaintStyle` - Current paint style reference.
    /// - `f32` - Active backdrop blur radius in logical pixels.
    fn sync_node_compact_paint(&mut self, idx: usize, paint: &PaintStyle, blur: f32) {
        let prev_effect_id: u32 = self
            .get_compact_paints()
            .get(idx)
            .map(CompactPaintStyle::get_effect_id)
            .unwrap_or(EFFECT_ID_NONE);
        let entry: PaintEffectEntry = PaintEffectEntry::from_paint_and_blur(paint, blur);
        let next_effect_id: u32 = self.get_mut_effect_table().update(prev_effect_id, entry);
        let compact: CompactPaintStyle = CompactPaintStyle::from_paint(paint, next_effect_id);
        if let Some(slot) = self.get_mut_compact_paints().get_mut(idx) {
            *slot = compact;
        }
    }

    /// Returns the 32-byte `CompactPaintStyle` stored in dense SoA for live node `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<&CompactPaintStyle>` - Borrowed 32-byte compact paint style if live.
    #[must_use]
    #[inline(always)]
    pub fn compact_paint(&self, id: NodeId) -> Option<&CompactPaintStyle> {
        let idx: usize = id.as_usize();
        let meta: &NodeMeta = self.get_meta().get(idx)?;
        if (meta.get_flags() & NODE_FLAG_ALIVE) == 0 || meta.get_generation() != id.get_generation()
        {
            return None;
        }
        self.get_compact_paints().get(idx)
    }

    /// Returns the sparse `PaintEffectEntry` for `id` in O(1) (`None` when `effect_id == EFFECT_ID_NONE`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<&PaintEffectEntry>` - Borrowed rare paint effect entry if active.
    #[must_use]
    #[inline(always)]
    pub fn paint_effect(&self, id: NodeId) -> Option<&PaintEffectEntry> {
        let effect_id: u32 = self.compact_paint(id)?.get_effect_id();
        self.get_effect_table().get(effect_id)
    }

    /// Returns a shared reference to the sparse `EffectTable` owned by this scene tree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `&EffectTable` - Borrowed sparse effect table.
    #[must_use]
    #[inline(always)]
    pub fn effect_table(&self) -> &EffectTable {
        self.get_effect_table()
    }

    /// Returns whether live node `id` has lazily allocated cold `NodeExtras` metadata.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `NODE_FLAG_HAS_EXTRAS` is set on `id`.
    #[must_use]
    #[inline(always)]
    pub fn has_extras(&self, id: NodeId) -> bool {
        let Some(node) = self.get_node(id) else {
            return false;
        };
        node.has_extras()
    }

    /// Returns whether live container `id` has at least one direct child with a non-zero `z_index` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `NODE_FLAG_HAS_NONZERO_Z_CHILD` is set on `id`.
    #[must_use]
    #[inline(always)]
    pub fn has_nonzero_z_child(&self, id: NodeId) -> bool {
        let idx: usize = id.as_usize();
        let Some(meta) = self.get_meta().get(idx) else {
            return false;
        };
        (meta.get_flags() & NODE_FLAG_ALIVE) != 0
            && meta.get_generation() == id.get_generation()
            && (meta.get_flags() & NODE_FLAG_HAS_NONZERO_Z_CHILD) != 0
    }

    /// Returns whether live node `id` has any attached `Lifecycle` observer in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `NODE_FLAG_HAS_LIFECYCLE` is set on `id`.
    #[must_use]
    #[inline(always)]
    pub fn has_lifecycle(&self, id: NodeId) -> bool {
        let idx: usize = id.as_usize();
        let Some(meta) = self.get_meta().get(idx) else {
            return false;
        };
        (meta.get_flags() & NODE_FLAG_ALIVE) != 0
            && meta.get_generation() == id.get_generation()
            && (meta.get_flags() & NODE_FLAG_HAS_LIFECYCLE) != 0
    }

    /// Returns whether live node `id` owns attached disposal cleanups or an owner tag in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `NODE_FLAG_HAS_CLEANUP` is set on `id`.
    #[must_use]
    #[inline(always)]
    pub fn has_cleanup(&self, id: NodeId) -> bool {
        let idx: usize = id.as_usize();
        let Some(meta) = self.get_meta().get(idx) else {
            return false;
        };
        (meta.get_flags() & NODE_FLAG_ALIVE) != 0
            && meta.get_generation() == id.get_generation()
            && (meta.get_flags() & NODE_FLAG_HAS_CLEANUP) != 0
    }

    /// Returns a zero-allocation double-ended iterator over the direct children of `parent`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    ///
    /// # Returns
    ///
    /// - `SceneChildIter<'_>` - Zero-alloc forward/reverse iterator over direct children.
    #[must_use]
    #[inline(always)]
    pub fn children_iter(&self, parent: NodeId) -> SceneChildIter<'_> {
        let idx: usize = parent.as_usize();
        let valid: bool = self.get_meta().get(idx).is_some_and(|meta: &NodeMeta| {
            (meta.get_flags() & NODE_FLAG_ALIVE) != 0
                && meta.get_generation() == parent.get_generation()
        });
        if !valid {
            return SceneChildIter {
                meta: self.get_meta().as_slice(),
                topology: self.get_topology().as_slice(),
                head: NODE_INDEX_NONE,
                tail: NODE_INDEX_NONE,
                remaining: 0,
            };
        }
        let topo: NodeTopology = self.get_topology()[idx];
        SceneChildIter {
            meta: self.get_meta().as_slice(),
            topology: self.get_topology().as_slice(),
            head: topo.get_first_child(),
            tail: topo.get_last_child(),
            remaining: topo.get_child_count() as usize,
        }
    }

    /// Visits every direct child of `parent` in paint order with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    /// - `CallbackFn` - Visitor callback invoked with each child `NodeId`.
    #[inline]
    pub fn for_each_child<CallbackFn>(&self, parent: NodeId, mut visit: CallbackFn)
    where
        CallbackFn: FnMut(NodeId),
    {
        for child_id in self.children_iter(parent) {
            visit(child_id);
        }
    }

    /// Visits every direct child of `parent` in reverse paint order with zero heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    /// - `CallbackFn` - Visitor callback invoked with each child `NodeId` back-to-front.
    #[inline]
    pub fn for_each_child_rev<CallbackFn>(&self, parent: NodeId, mut visit: CallbackFn)
    where
        CallbackFn: FnMut(NodeId),
    {
        for child_id in self.children_iter(parent).rev() {
            visit(child_id);
        }
    }

    /// Returns the number of direct children attached to `parent` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    ///
    /// # Returns
    ///
    /// - `usize` - Direct child count (`0` for leaves or stale handles).
    #[must_use]
    #[inline(always)]
    pub fn child_count(&self, parent: NodeId) -> usize {
        let idx: usize = parent.as_usize();
        let Some(meta) = self.get_meta().get(idx) else {
            return 0;
        };
        if (meta.get_flags() & NODE_FLAG_ALIVE) == 0
            || meta.get_generation() != parent.get_generation()
        {
            return 0;
        }
        self.get_topology()[idx].get_child_count() as usize
    }

    /// Returns `true` when `parent` is live and has at least one direct child in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `parent` has any direct children.
    #[must_use]
    #[inline(always)]
    pub fn has_children(&self, parent: NodeId) -> bool {
        self.child_count(parent) > 0
    }

    /// Returns the first direct child of `parent` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - First child handle if present.
    #[must_use]
    #[inline(always)]
    pub fn first_child(&self, parent: NodeId) -> Option<NodeId> {
        let idx: usize = parent.as_usize();
        let meta: &NodeMeta = self.get_meta().get(idx)?;
        if (meta.get_flags() & NODE_FLAG_ALIVE) == 0
            || meta.get_generation() != parent.get_generation()
        {
            return None;
        }
        let first: u32 = self.get_topology()[idx].get_first_child();
        if first == NODE_INDEX_NONE {
            None
        } else {
            Some(NodeId::new(
                first,
                self.get_meta()[first as usize].get_generation(),
            ))
        }
    }

    /// Returns the last direct child of `parent` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Last child handle if present.
    #[must_use]
    #[inline(always)]
    pub fn last_child(&self, parent: NodeId) -> Option<NodeId> {
        let idx: usize = parent.as_usize();
        let meta: &NodeMeta = self.get_meta().get(idx)?;
        if (meta.get_flags() & NODE_FLAG_ALIVE) == 0
            || meta.get_generation() != parent.get_generation()
        {
            return None;
        }
        let last: u32 = self.get_topology()[idx].get_last_child();
        if last == NODE_INDEX_NONE {
            None
        } else {
            Some(NodeId::new(
                last,
                self.get_meta()[last as usize].get_generation(),
            ))
        }
    }

    /// Returns the next sibling after `id` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Child node handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Next sibling handle if present.
    #[must_use]
    #[inline(always)]
    pub fn next_sibling(&self, id: NodeId) -> Option<NodeId> {
        let idx: usize = id.as_usize();
        let meta: &NodeMeta = self.get_meta().get(idx)?;
        if (meta.get_flags() & NODE_FLAG_ALIVE) == 0 || meta.get_generation() != id.get_generation()
        {
            return None;
        }
        let next: u32 = self.get_topology()[idx].get_next_sibling();
        if next == NODE_INDEX_NONE {
            None
        } else {
            Some(NodeId::new(
                next,
                self.get_meta()[next as usize].get_generation(),
            ))
        }
    }

    /// Returns the previous sibling before `id` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Child node handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Previous sibling handle if present.
    #[must_use]
    #[inline(always)]
    pub fn prev_sibling(&self, id: NodeId) -> Option<NodeId> {
        let idx: usize = id.as_usize();
        let meta: &NodeMeta = self.get_meta().get(idx)?;
        if (meta.get_flags() & NODE_FLAG_ALIVE) == 0 || meta.get_generation() != id.get_generation()
        {
            return None;
        }
        let prev: u32 = self.get_topology()[idx].get_prev_sibling();
        if prev == NODE_INDEX_NONE {
            None
        } else {
            Some(NodeId::new(
                prev,
                self.get_meta()[prev as usize].get_generation(),
            ))
        }
    }

    /// Collects the direct children of `parent` into an owned `Vec<NodeId>` snapshot for callers that must mutate outside a borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Parent container node handle.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Snapshot of ordered direct children.
    #[must_use]
    pub fn children_vec(&self, parent: NodeId) -> Vec<NodeId> {
        self.children_iter(parent).collect()
    }

    /// Returns `true` when `candidate` equals `root` or descends from `root` in O(depth) with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Candidate descendant node handle.
    /// - `NodeId` - Ancestor subtree root handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `candidate` lies inside the subtree rooted at `root`.
    #[must_use]
    pub fn is_in_subtree(&self, candidate: NodeId, root: NodeId) -> bool {
        Self::is_in_subtree_arena(candidate, root, self.get_meta(), self.get_topology())
    }

    /// Checks subtree membership directly against dense arena slices without allocating.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Candidate descendant node handle.
    /// - `NodeId` - Ancestor subtree root handle.
    /// - `&[NodeMeta]` - Dense node metadata used for liveness and generation checks.
    /// - `&[NodeTopology]` - Dense parent links used for bounded ancestor traversal.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `candidate` equals `root` or descends from it.
    fn is_in_subtree_arena(
        candidate: NodeId,
        root: NodeId,
        meta: &[NodeMeta],
        topology: &[NodeTopology],
    ) -> bool {
        if candidate == root {
            return true;
        }
        let mut cursor_idx: usize = candidate.as_usize();
        let Some(start_meta) = meta.get(cursor_idx) else {
            return false;
        };
        if (start_meta.get_flags() & NODE_FLAG_ALIVE) == 0
            || start_meta.get_generation() != candidate.get_generation()
        {
            return false;
        }
        let root_idx: u32 = root.get_index();
        let root_gen: u32 = root.get_generation();
        let max_hops: usize = topology.len();
        let mut hops: usize = 0;
        while hops < max_hops {
            let parent_idx: u32 = topology[cursor_idx].get_parent();
            if parent_idx == NODE_INDEX_NONE {
                return false;
            }
            if parent_idx == root_idx && meta[parent_idx as usize].get_generation() == root_gen {
                return true;
            }
            cursor_idx = parent_idx as usize;
            hops += 1;
        }
        false
    }

    /// Recomputes `NODE_FLAG_HAS_NONZERO_Z_CHILD` on `parent_idx` from its current direct children.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Parent slot index.
    fn recompute_nonzero_z_child(&mut self, parent_idx: usize) {
        let mut any_nonzero: bool = false;
        let mut cur: u32 = self.get_topology()[parent_idx].get_first_child();
        while cur != NODE_INDEX_NONE {
            let ci: usize = cur as usize;
            if self.get_nodes()[ci].layout_ref().effective_z_index() != 0 {
                any_nonzero = true;
                break;
            }
            cur = self.get_topology()[ci].get_next_sibling();
        }
        if let Some(meta) = self.get_mut_meta().get_mut(parent_idx) {
            let next: u16 = if any_nonzero {
                meta.get_flags() | NODE_FLAG_HAS_NONZERO_Z_CHILD
            } else {
                meta.get_flags() & !NODE_FLAG_HAS_NONZERO_Z_CHILD
            };
            let _: &mut NodeMeta = meta.set_flags(next);
        }
    }

    /// Updates `NODE_FLAG_HAS_NONZERO_Z_CHILD` on `parent_idx` when a child's `z_index` changes from `prev_z` to `next_z`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Parent slot index.
    /// - `i32` - Child's previous `z_index`.
    /// - `i32` - Child's updated `z_index`.
    fn sync_parent_nonzero_z(&mut self, parent_idx: usize, prev_z: i32, next_z: i32) {
        if next_z != 0 {
            if let Some(meta) = self.get_mut_meta().get_mut(parent_idx) {
                let next: u16 = meta.get_flags() | NODE_FLAG_HAS_NONZERO_Z_CHILD;
                let _: &mut NodeMeta = meta.set_flags(next);
            }
        } else if prev_z != 0 {
            self.recompute_nonzero_z_child(parent_idx);
        }
    }

    /// Detaches `child_idx` from `parent_idx` in O(1) via intrusive doubly-linked sibling pointers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Parent slot index.
    /// - `usize` - Child slot index currently attached to `parent_idx`.
    fn unlink_child_at(&mut self, parent_idx: usize, child_idx: usize) {
        let child_topo: NodeTopology = self.get_topology()[child_idx];
        if child_topo.get_parent() != parent_idx as u32 {
            return;
        }
        let prev: u32 = child_topo.get_prev_sibling();
        let next: u32 = child_topo.get_next_sibling();
        let topo: &mut Vec<NodeTopology> = self.get_mut_topology();
        if prev != NODE_INDEX_NONE {
            let _: &mut NodeTopology = topo[prev as usize].set_next_sibling(next);
        } else {
            let _: &mut NodeTopology = topo[parent_idx].set_first_child(next);
        }
        if next != NODE_INDEX_NONE {
            let _: &mut NodeTopology = topo[next as usize].set_prev_sibling(prev);
        } else {
            let _: &mut NodeTopology = topo[parent_idx].set_last_child(prev);
        }
        let next_count: u32 = topo[parent_idx].get_child_count().saturating_sub(1);
        let _: &mut NodeTopology = topo[parent_idx].set_child_count(next_count);
        let _: &mut NodeTopology = topo[child_idx]
            .set_parent(NODE_INDEX_NONE)
            .set_prev_sibling(NODE_INDEX_NONE)
            .set_next_sibling(NODE_INDEX_NONE);
        let _: &mut SceneNode = self.get_mut_nodes()[child_idx].set_parent(None);
        let child_z: i32 = self.get_nodes()[child_idx].layout_ref().get_z_index();
        if child_z != 0 {
            self.recompute_nonzero_z_child(parent_idx);
        }
        let next_topo_rev: u64 = self.get_topology_revision().wrapping_add(1);
        let _: &mut Self = self.set_topology_revision(next_topo_rev);
    }

    /// Links an unattached `child_idx` at the tail of `parent_idx` in O(1) via intrusive doubly-linked sibling pointers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Parent slot index.
    /// - `NodeId` - Parent node handle.
    /// - `usize` - Unattached child slot index.
    fn link_child_tail_at(&mut self, parent_idx: usize, parent_id: NodeId, child_idx: usize) {
        let child_u32: u32 = child_idx as u32;
        let topo: &mut Vec<NodeTopology> = self.get_mut_topology();
        let tail: u32 = topo[parent_idx].get_last_child();
        let _: &mut NodeTopology = topo[child_idx]
            .set_parent(parent_idx as u32)
            .set_prev_sibling(tail)
            .set_next_sibling(NODE_INDEX_NONE);
        if tail != NODE_INDEX_NONE {
            let _: &mut NodeTopology = topo[tail as usize].set_next_sibling(child_u32);
        } else {
            let _: &mut NodeTopology = topo[parent_idx].set_first_child(child_u32);
        }
        let next_count: u32 = topo[parent_idx].get_child_count().saturating_add(1);
        let _: &mut NodeTopology = topo[parent_idx]
            .set_last_child(child_u32)
            .set_child_count(next_count);
        let _: &mut SceneNode = self.get_mut_nodes()[child_idx].set_parent(Some(parent_id));
        if self.get_nodes()[child_idx].layout_ref().effective_z_index() != 0 {
            let next_flags: u16 =
                self.get_meta()[parent_idx].get_flags() | NODE_FLAG_HAS_NONZERO_Z_CHILD;
            let _: &mut NodeMeta = self.get_mut_meta()[parent_idx].set_flags(next_flags);
        }
        let next_topo_rev: u64 = self.get_topology_revision().wrapping_add(1);
        let _: &mut Self = self.set_topology_revision(next_topo_rev);
    }

    /// Links an unattached `child_idx` immediately before `before_u32` (or at tail when `before_u32 == NODE_INDEX_NONE`) in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Parent slot index.
    /// - `NodeId` - Parent node handle.
    /// - `u32` - Existing sibling slot to insert before, or `NODE_INDEX_NONE` for tail insertion.
    /// - `usize` - Unattached child slot index.
    fn link_child_before_at(
        &mut self,
        parent_idx: usize,
        parent_id: NodeId,
        before_u32: u32,
        child_idx: usize,
    ) {
        if before_u32 == NODE_INDEX_NONE {
            self.link_child_tail_at(parent_idx, parent_id, child_idx);
            return;
        }
        let child_u32: u32 = child_idx as u32;
        let before_idx: usize = before_u32 as usize;
        let topo: &mut Vec<NodeTopology> = self.get_mut_topology();
        let prev_u32: u32 = topo[before_idx].get_prev_sibling();
        let _: &mut NodeTopology = topo[child_idx]
            .set_parent(parent_idx as u32)
            .set_prev_sibling(prev_u32)
            .set_next_sibling(before_u32);
        let _: &mut NodeTopology = topo[before_idx].set_prev_sibling(child_u32);
        if prev_u32 != NODE_INDEX_NONE {
            let _: &mut NodeTopology = topo[prev_u32 as usize].set_next_sibling(child_u32);
        } else {
            let _: &mut NodeTopology = topo[parent_idx].set_first_child(child_u32);
        }
        let next_count: u32 = topo[parent_idx].get_child_count().saturating_add(1);
        let _: &mut NodeTopology = topo[parent_idx].set_child_count(next_count);
        let _: &mut SceneNode = self.get_mut_nodes()[child_idx].set_parent(Some(parent_id));
        if self.get_nodes()[child_idx].layout_ref().effective_z_index() != 0 {
            let next_flags: u16 =
                self.get_meta()[parent_idx].get_flags() | NODE_FLAG_HAS_NONZERO_Z_CHILD;
            let _: &mut NodeMeta = self.get_mut_meta()[parent_idx].set_flags(next_flags);
        }
        let next_topo_rev: u64 = self.get_topology_revision().wrapping_add(1);
        let _: &mut Self = self.set_topology_revision(next_topo_rev);
    }

    /// Detaches all direct children from `parent_idx` without disposing them, clearing `HAS_NONZERO_Z_CHILD`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Parent slot index.
    fn unlink_all_children_at(&mut self, parent_idx: usize) {
        let mut cur: u32 = self.get_topology()[parent_idx].get_first_child();
        let _: &mut NodeTopology = self.get_mut_topology()[parent_idx]
            .set_first_child(NODE_INDEX_NONE)
            .set_last_child(NODE_INDEX_NONE)
            .set_child_count(0);
        let cleared: u16 = self.get_meta()[parent_idx].get_flags() & !NODE_FLAG_HAS_NONZERO_Z_CHILD;
        let _: &mut NodeMeta = self.get_mut_meta()[parent_idx].set_flags(cleared);
        while cur != NODE_INDEX_NONE {
            let ci: usize = cur as usize;
            let next: u32 = self.get_topology()[ci].get_next_sibling();
            let _: &mut NodeTopology = self.get_mut_topology()[ci]
                .set_parent(NODE_INDEX_NONE)
                .set_prev_sibling(NODE_INDEX_NONE)
                .set_next_sibling(NODE_INDEX_NONE);
            let _: &mut SceneNode = self.get_mut_nodes()[ci].set_parent(None);
            cur = next;
        }
        let next_topo_rev: u64 = self.get_topology_revision().wrapping_add(1);
        let _: &mut Self = self.set_topology_revision(next_topo_rev);
    }

    /// Reorders or filters `parent`'s direct children to match `new_children` without disposing detached nodes, returning `true` if modified.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node handle.
    /// - `&[NodeId]` - Desired ordered child handles.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the parent's child sequence changed.
    pub fn set_children_detached(&mut self, parent: NodeId, new_children: &[NodeId]) -> bool {
        if self.get_node(parent).is_none() {
            return false;
        }
        if self.child_count(parent) == new_children.len()
            && self.children_iter(parent).eq(new_children.iter().copied())
        {
            return false;
        }
        self.clear_subtree_hover(parent);
        let parent_idx: usize = parent.as_usize();
        if !self.get_full_damage_pending() {
            let old_count: usize = self.get_topology()[parent_idx].get_child_count() as usize;
            let keep_set: Option<HashSet<NodeId>> = if old_count > 64 && new_children.len() > 64 {
                Some(new_children.iter().copied().collect())
            } else {
                None
            };
            let mut cur_child: u32 = self.get_topology()[parent_idx].get_first_child();
            while cur_child != NODE_INDEX_NONE {
                let child_slot: usize = cur_child as usize;
                let next_child: u32 = self
                    .get_topology()
                    .get(child_slot)
                    .map_or(NODE_INDEX_NONE, NodeTopology::get_next_sibling);
                let old_id_opt: Option<NodeId> =
                    self.get_nodes()
                        .get(child_slot)
                        .and_then(|node: &SceneNode| {
                            if node.get_alive() {
                                Some(NodeId::new(cur_child, node.get_generation()))
                            } else {
                                None
                            }
                        });
                if let Some(old_child) = old_id_opt {
                    let is_kept: bool = match keep_set.as_ref() {
                        Some(set) => set.contains(&old_child),
                        None => new_children.contains(&old_child),
                    };
                    if !is_kept {
                        self.record_subtree_logical_damage(old_child);
                        if self.get_full_damage_pending() {
                            break;
                        }
                    }
                }
                cur_child = next_child;
            }
        }
        self.unlink_all_children_at(parent_idx);
        for child in new_children.iter().copied() {
            if child == parent || self.get_node(child).is_none() {
                continue;
            }
            let child_idx: usize = child.as_usize();
            let prev_parent: u32 = self.get_topology()[child_idx].get_parent();
            if prev_parent != NODE_INDEX_NONE {
                let prev_parent_id: Option<NodeId> = self
                    .get_nodes()
                    .get(child_idx)
                    .and_then(SceneNode::parent_id);
                if prev_parent as usize != parent_idx {
                    self.record_subtree_logical_damage(child);
                }
                self.unlink_child_at(prev_parent as usize, child_idx);
                if let Some(old_parent_id) = prev_parent_id
                    && old_parent_id != parent
                {
                    self.mark_dirty(old_parent_id, DIRTY_CHILDREN_CHANGE_MASK);
                }
            }
            self.link_child_tail_at(parent_idx, parent, child_idx);
        }
        let dirty_child: u16 = DIRTY_CHILDREN | DIRTY_PAINT;
        self.mark_dirty(parent, DIRTY_LAYOUT | dirty_child);
        true
    }

    /// Replaces `old_child` under `parent` with `new_child` in O(1) without shifting sibling storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node handle.
    /// - `NodeId` - Existing direct child handle to detach.
    /// - `NodeId` - Replacement child handle to splice in place.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `old_child` was replaced by `new_child`.
    pub fn replace_child(&mut self, parent: NodeId, old_child: NodeId, new_child: NodeId) -> bool {
        if old_child == new_child || new_child == parent {
            return false;
        }
        if self.get_node(parent).is_none()
            || self.get_node(old_child).is_none()
            || self.get_node(new_child).is_none()
        {
            return false;
        }
        let parent_idx: usize = parent.as_usize();
        let old_idx: usize = old_child.as_usize();
        let new_idx: usize = new_child.as_usize();
        if self.get_topology()[old_idx].get_parent() != parent_idx as u32 {
            return false;
        }
        self.record_subtree_logical_damage(old_child);
        self.clear_subtree_hover(old_child);
        let prev_parent: u32 = self.get_topology()[new_idx].get_parent();
        if prev_parent != NODE_INDEX_NONE {
            let prev_parent_id: Option<NodeId> =
                self.get_nodes().get(new_idx).and_then(SceneNode::parent_id);
            if prev_parent as usize != parent_idx {
                self.record_subtree_logical_damage(new_child);
            }
            self.unlink_child_at(prev_parent as usize, new_idx);
            if let Some(old_parent_id) = prev_parent_id
                && old_parent_id != parent
            {
                self.mark_dirty(old_parent_id, DIRTY_CHILDREN_CHANGE_MASK);
            }
        }
        let old_topo: NodeTopology = self.get_topology()[old_idx];
        let prev: u32 = old_topo.get_prev_sibling();
        let next: u32 = old_topo.get_next_sibling();
        let new_u32: u32 = new_idx as u32;
        let topo: &mut Vec<NodeTopology> = self.get_mut_topology();
        if prev != NODE_INDEX_NONE {
            let _: &mut NodeTopology = topo[prev as usize].set_next_sibling(new_u32);
        } else {
            let _: &mut NodeTopology = topo[parent_idx].set_first_child(new_u32);
        }
        if next != NODE_INDEX_NONE {
            let _: &mut NodeTopology = topo[next as usize].set_prev_sibling(new_u32);
        } else {
            let _: &mut NodeTopology = topo[parent_idx].set_last_child(new_u32);
        }
        let _: &mut NodeTopology = topo[new_idx]
            .set_parent(parent_idx as u32)
            .set_prev_sibling(prev)
            .set_next_sibling(next);
        let _: &mut NodeTopology = topo[old_idx]
            .set_parent(NODE_INDEX_NONE)
            .set_prev_sibling(NODE_INDEX_NONE)
            .set_next_sibling(NODE_INDEX_NONE);
        let _: &mut SceneNode = self.get_mut_nodes()[old_idx].set_parent(None);
        let _: &mut SceneNode = self.get_mut_nodes()[new_idx].set_parent(Some(parent));
        let old_z: i32 = self.get_nodes()[old_idx].layout_ref().effective_z_index();
        let new_z: i32 = self.get_nodes()[new_idx].layout_ref().effective_z_index();
        self.sync_parent_nonzero_z(parent_idx, old_z, new_z);
        let next_topo_rev: u64 = self.get_topology_revision().wrapping_add(1);
        let _: &mut Self = self.set_topology_revision(next_topo_rev);
        self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
        true
    }

    /// Allocates a new node of `kind` with initial `style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeKind` - Semantic node kind.
    /// - `Style` - Initial style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Generation-checked node handle.
    pub fn create_node(&mut self, kind: NodeKind, style: Style) -> NodeId {
        let is_portal: bool = matches!(kind, NodeKind::Portal)
            || style.layout_ref().get_position() == Position::Fixed;
        let is_scroll: bool = matches!(kind, NodeKind::ScrollView)
            || style.layout_ref().get_overflow() == Overflow::Scroll;
        let mut init_flags: u16 = NODE_FLAG_ALIVE;
        if is_portal {
            init_flags |= NODE_FLAG_IS_PORTAL;
        }
        if is_scroll {
            init_flags |= NODE_FLAG_IS_SCROLL_CONTAINER;
        }
        let effect_entry: PaintEffectEntry =
            PaintEffectEntry::from_paint_and_blur(style.paint_ref(), 0.0);
        let effect_id: u32 = self.get_mut_effect_table().insert(effect_entry);
        let compact_paint: CompactPaintStyle =
            CompactPaintStyle::from_paint(style.paint_ref(), effect_id);
        let init_sigs: (u64, u64) = compute_style_sigs(&style);
        let id: NodeId = if let Some(index) = self.get_mut_free_list().pop() {
            let slot_idx: usize = index as usize;
            let slot: &mut SceneNode = &mut self.get_mut_nodes()[slot_idx];
            let next_gen: u32 = slot.get_generation().wrapping_add(1).max(1);
            *slot = SceneNode::new(next_gen, kind, style);
            self.get_mut_meta()[slot_idx] = NodeMeta::new(next_gen, init_flags, DIRTY_ALL);
            self.get_mut_topology()[slot_idx] = NodeTopology::default();
            self.get_mut_compact_paints()[slot_idx] = compact_paint;
            if let Some(ep) = self.get_mut_paint_epochs().get_mut(slot_idx) {
                *ep = ep.wrapping_add(1);
            }
            {
                let Self {
                    subtree_paint_epochs,
                    subtree_paint_clock,
                    ..
                } = self;
                *subtree_paint_clock = subtree_paint_clock.wrapping_add(1).max(1);
                if let Some(sep) = subtree_paint_epochs.get_mut(slot_idx) {
                    *sep = *subtree_paint_clock;
                }
            }
            if let Some(ep) = self.get_mut_node_mutation_epochs().get_mut(slot_idx) {
                *ep = ep.wrapping_add(1).max(1);
            }
            if let Some(sigs) = self.get_mut_style_sigs().get_mut(slot_idx) {
                *sigs = init_sigs;
            }
            {
                let Self {
                    subtree_bounds,
                    subtree_bounds_gen,
                    spatial_indices,
                    ..
                } = self;
                if let Some(sb) = subtree_bounds.get_mut(slot_idx) {
                    *sb = Rect::default();
                }
                if let Some(sg) = subtree_bounds_gen.get_mut(slot_idx) {
                    *sg = 0;
                }
                if !spatial_indices.is_empty() {
                    let _: Option<SpatialChildIndex> = spatial_indices.remove(&index);
                }
            }
            NodeId::new(index, next_gen)
        } else {
            let index: u32 = self.get_nodes().len() as u32;
            self.get_mut_nodes().push(SceneNode::new(1, kind, style));
            self.get_mut_meta()
                .push(NodeMeta::new(1, init_flags, DIRTY_ALL));
            self.get_mut_topology().push(NodeTopology::default());
            self.get_mut_compact_paints().push(compact_paint);
            self.get_mut_paint_epochs().push(0);
            {
                let Self {
                    subtree_paint_epochs,
                    subtree_paint_clock,
                    ..
                } = self;
                subtree_paint_epochs.push(*subtree_paint_clock);
            }
            self.get_mut_node_mutation_epochs().push(1);
            self.get_mut_style_sigs().push(init_sigs);
            {
                let Self {
                    subtree_bounds,
                    subtree_bounds_gen,
                    ..
                } = self;
                subtree_bounds.push(Rect::default());
                subtree_bounds_gen.push(0);
            }
            NodeId::new(index, 1)
        };
        if is_portal {
            self.get_mut_portal_nodes().push(id);
            self.set_full_damage_pending(true);
            self.clear_dirty_paint_queue();
        }
        if is_scroll {
            self.get_mut_scroll_nodes().push(id);
        }
        let next_live: usize = self.get_live_count().saturating_add(1);
        self.set_live_count(next_live);
        let next_created: usize = self.get_created_since_damage().saturating_add(1);
        self.set_created_since_damage(next_created);
        let next_topo_rev: u64 = self.get_topology_revision().wrapping_add(1);
        let _: &mut Self = self.set_topology_revision(next_topo_rev);
        self.set_layout_damage_pending(true);
        self.set_layout_invalidations(self.get_layout_invalidations().saturating_add(1));
        if next_created > DIRTY_PAINT_FULL_THRESHOLD {
            self.set_full_damage_pending(true);
            self.set_full_damage_overflow(true);
            self.clear_dirty_paint_queue();
        } else if !self.get_full_damage_pending() {
            if self.get_dirty_paint_nodes().len() >= DIRTY_PAINT_FULL_THRESHOLD {
                self.set_full_damage_pending(true);
                self.set_full_damage_overflow(true);
                self.clear_dirty_paint_queue();
            } else {
                self.get_mut_dirty_paint_nodes().push(id);
                if let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
                    let next_flags: u16 = meta.get_flags() | NODE_FLAG_IN_DIRTY_PAINT_QUEUE;
                    let _: &mut NodeMeta = meta.set_flags(next_flags);
                }
            }
        }
        let next_rev: u64 = self.get_revision().wrapping_add(1);
        self.set_revision(next_rev);
        notify_frame_needed();
        id
    }

    /// Creates a container `View` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Style` - Initial box style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created node handle.
    pub fn create_view(&mut self, style: Style) -> NodeId {
        self.create_node(NodeKind::View, style)
    }

    /// Creates a `Text` node holding `content`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `String` - Initial UTF-8 text.
    /// - `Style` - Initial text and box style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created text node handle.
    pub fn create_text(&mut self, content: String, style: Style) -> NodeId {
        self.create_node(NodeKind::Text(content), style)
    }

    /// Creates an editable `Input` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `InputNodeState` - Initial input state.
    /// - `Style` - Initial input style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created input node handle.
    pub fn create_input(&mut self, state: InputNodeState, style: Style) -> NodeId {
        self.create_node(NodeKind::Input(Box::new(state)), style)
    }

    /// Creates an `Image` node displaying `buffer`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `ImageBuffer` - Decoded RGBA8 image buffer.
    /// - `Style` - Initial image style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created image node handle.
    pub fn create_image(&mut self, buffer: ImageBuffer, style: Style) -> NodeId {
        self.create_node(NodeKind::Image(Box::new(buffer)), style)
    }

    /// Creates a `ScrollView` container with `Overflow::Scroll`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Style` - Initial scroll container style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created scroll view handle.
    pub fn create_scroll_view(&mut self, style: Style) -> NodeId {
        self.create_node(NodeKind::ScrollView, style.overflow(Overflow::Scroll))
    }

    /// Creates a custom `Canvas` node bound to `painter` using `CanvasCaching::DynamicPerFrame`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Style` - Initial canvas style.
    /// - `CanvasDrawCallback` - Draw callback invoked on each paint pass.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created canvas node handle.
    pub fn create_canvas(&mut self, style: Style, painter: CanvasDrawCallback) -> NodeId {
        self.create_canvas_with_caching(style, CanvasCaching::DynamicPerFrame, painter)
    }

    /// Creates a custom `Canvas` node bound to `painter` with an explicit `CanvasCaching` policy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Style` - Initial canvas style.
    /// - `CanvasCaching` - Fragment caching strategy (`DynamicPerFrame` or `RetainedStatic`).
    /// - `CanvasDrawCallback` - Draw callback invoked on paint.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created canvas node handle.
    pub fn create_canvas_with_caching(
        &mut self,
        style: Style,
        caching: CanvasCaching,
        painter: CanvasDrawCallback,
    ) -> NodeId {
        let id: NodeId = self.create_node(NodeKind::Canvas(caching), style);
        if let Some(node) = self.get_node_mut(id) {
            node.set_canvas_painter(Some(painter));
        }
        if let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
            let next: u16 = meta.get_flags() | NODE_FLAG_HAS_EXTRAS;
            let _: &mut NodeMeta = meta.set_flags(next);
        }
        id
    }

    /// Creates an overlay `Portal` node rendered in the top stacking context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Style` - Initial portal style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created portal node handle.
    pub fn create_portal(&mut self, style: Style) -> NodeId {
        self.create_node(NodeKind::Portal, style)
    }

    /// Creates a logical `Fragment` grouping node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created fragment node handle.
    pub fn create_fragment(&mut self) -> NodeId {
        self.create_node(NodeKind::Fragment, Style::default())
    }

    /// Returns an immutable reference to a live node matching `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Node handle.
    ///
    /// # Returns
    ///
    /// - `Option<&SceneNode>` - Live node reference if valid.
    #[must_use]
    pub fn get_node(&self, id: NodeId) -> Option<&SceneNode> {
        let node: &SceneNode = self.get_nodes().get(id.as_usize())?;
        if node.get_alive() && node.get_generation() == id.get_generation() {
            Some(node)
        } else {
            None
        }
    }

    /// Returns a mutable reference to a live node matching `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Node handle.
    ///
    /// # Returns
    ///
    /// - `Option<&mut SceneNode>` - Mutable live node reference if valid.
    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut SceneNode> {
        let node: &mut SceneNode = self.get_mut_nodes().get_mut(id.as_usize())?;
        if node.get_alive() && node.get_generation() == id.get_generation() {
            Some(node)
        } else {
            None
        }
    }

    /// Returns total count of live scene nodes in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of live nodes in the arena.
    #[must_use]
    #[inline(always)]
    pub fn live_node_count(&self) -> usize {
        self.get_live_count()
    }

    /// Returns `true` when `candidate_ancestor` equals `node` or appears along `node`'s ancestor chain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Retained scene tree.
    /// - `NodeId` - Candidate ancestor node handle.
    /// - `NodeId` - Descendant node handle to walk upward from.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when attaching `candidate_ancestor` under `node` would form a cycle.
    #[must_use]
    pub fn is_ancestor_of(&self, candidate_ancestor: NodeId, node: NodeId) -> bool {
        if candidate_ancestor == node {
            return true;
        }
        if let Some(topo) = self.get_topology().get(candidate_ancestor.as_usize())
            && topo.get_child_count() == 0
        {
            return false;
        }
        let max_steps: usize = self.get_nodes().len();
        let mut cursor: Option<NodeId> = Some(node);
        let mut steps: usize = 0;
        while let Some(current) = cursor {
            if steps > max_steps {
                return true;
            }
            if current == candidate_ancestor {
                return true;
            }
            cursor = self.get_node(current).and_then(SceneNode::parent_id);
            steps += 1;
        }
        false
    }

    /// Appends `child` to `parent` in O(1) via intrusive sibling links and marks layout and paint dirty upward, rejecting cyclic attachments.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node.
    /// - `NodeId` - Child node to attach.
    pub fn append_child(&mut self, parent: NodeId, child: NodeId) {
        if parent == child
            || self.get_node(parent).is_none()
            || self.get_node(child).is_none()
            || self.is_ancestor_of(child, parent)
        {
            return;
        }
        let parent_idx: usize = parent.as_usize();
        let child_idx: usize = child.as_usize();
        let prev_parent: Option<NodeId> = self.get_nodes()[child_idx].parent_id();
        if let Some(old_parent) = prev_parent {
            if old_parent != parent {
                self.record_subtree_logical_damage(child);
            }
            self.unlink_child_at(old_parent.as_usize(), child_idx);
            if old_parent != parent {
                self.mark_dirty(old_parent, DIRTY_CHILDREN_CHANGE_MASK);
            }
        }
        self.link_child_tail_at(parent_idx, parent, child_idx);
        self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
    }

    /// Appends multiple `children` to `parent` in a single dirty-marking pass with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node.
    /// - `&[NodeId]` - Ordered child nodes to append.
    pub fn append_children(&mut self, parent: NodeId, children: &[NodeId]) {
        if children.is_empty() || self.get_node(parent).is_none() {
            return;
        }
        let parent_idx: usize = parent.as_usize();
        let mut attached_any: bool = false;
        for child in children.iter().copied() {
            if child == parent
                || self.get_node(child).is_none()
                || self.is_ancestor_of(child, parent)
            {
                continue;
            }
            let child_idx: usize = child.as_usize();
            let prev_parent: Option<NodeId> = self.get_nodes()[child_idx].parent_id();
            if let Some(old_parent) = prev_parent {
                if old_parent != parent {
                    self.record_subtree_logical_damage(child);
                }
                self.unlink_child_at(old_parent.as_usize(), child_idx);
                if old_parent != parent {
                    self.mark_dirty(old_parent, DIRTY_CHILDREN_CHANGE_MASK);
                }
            }
            self.link_child_tail_at(parent_idx, parent, child_idx);
            attached_any = true;
        }
        if attached_any {
            self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
        }
    }

    /// Inserts `child` into `parent` at zero-based child position `index` (clamped to `child_count`), rejecting cyclic attachments.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node.
    /// - `usize` - Target insertion index.
    /// - `NodeId` - Child node to insert.
    pub fn insert_child(&mut self, parent: NodeId, index: usize, child: NodeId) {
        if parent == child
            || self.get_node(parent).is_none()
            || self.get_node(child).is_none()
            || self.is_ancestor_of(child, parent)
        {
            return;
        }
        let parent_idx: usize = parent.as_usize();
        let child_idx: usize = child.as_usize();
        let prev_parent: Option<NodeId> = self.get_nodes()[child_idx].parent_id();
        if let Some(old_parent) = prev_parent {
            if old_parent != parent {
                self.record_subtree_logical_damage(child);
            }
            self.unlink_child_at(old_parent.as_usize(), child_idx);
            if old_parent != parent {
                self.mark_dirty(old_parent, DIRTY_CHILDREN_CHANGE_MASK);
            }
        }
        let count: usize = self.get_topology()[parent_idx].get_child_count() as usize;
        if index >= count {
            self.link_child_tail_at(parent_idx, parent, child_idx);
            self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
            return;
        }
        let mut target_u32: u32 = self.get_topology()[parent_idx].get_first_child();
        let mut step: usize = 0;
        while step < index && target_u32 != NODE_INDEX_NONE {
            target_u32 = self.get_topology()[target_u32 as usize].get_next_sibling();
            step += 1;
        }
        if target_u32 == NODE_INDEX_NONE {
            self.link_child_tail_at(parent_idx, parent, child_idx);
            self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
            return;
        }
        let child_u32: u32 = child_idx as u32;
        let target_idx: usize = target_u32 as usize;
        let prev_u32: u32 = self.get_topology()[target_idx].get_prev_sibling();
        {
            let topo: &mut Vec<NodeTopology> = self.get_mut_topology();
            let _: &mut NodeTopology = topo[child_idx]
                .set_parent(parent_idx as u32)
                .set_prev_sibling(prev_u32)
                .set_next_sibling(target_u32);
            let _: &mut NodeTopology = topo[target_idx].set_prev_sibling(child_u32);
            if prev_u32 != NODE_INDEX_NONE {
                let _: &mut NodeTopology = topo[prev_u32 as usize].set_next_sibling(child_u32);
            } else {
                let _: &mut NodeTopology = topo[parent_idx].set_first_child(child_u32);
            }
            let next_count: u32 = topo[parent_idx].get_child_count().saturating_add(1);
            let _: &mut NodeTopology = topo[parent_idx].set_child_count(next_count);
        }
        let _: &mut SceneNode = self.get_mut_nodes()[child_idx].set_parent(Some(parent));
        if self.get_nodes()[child_idx].layout_ref().effective_z_index() != 0 {
            let next_flags: u16 =
                self.get_meta()[parent_idx].get_flags() | NODE_FLAG_HAS_NONZERO_Z_CHILD;
            let _: &mut NodeMeta = self.get_mut_meta()[parent_idx].set_flags(next_flags);
        }
        let next_topo_rev: u64 = self.get_topology_revision().wrapping_add(1);
        let _: &mut Self = self.set_topology_revision(next_topo_rev);
        self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
    }

    /// Detaches direct `child` from `parent` without disposing `child`, returning `true` if detached.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node.
    /// - `NodeId` - Direct child node to detach.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `child` was a live direct child of `parent` and was unlinked.
    pub fn remove_child(&mut self, parent: NodeId, child: NodeId) -> bool {
        if self.get_node(parent).is_none() || self.get_node(child).is_none() {
            return false;
        }
        let child_idx: usize = child.as_usize();
        if self.get_nodes()[child_idx].parent_id() != Some(parent) {
            return false;
        }
        self.record_subtree_logical_damage(child);
        self.clear_subtree_hover(child);
        self.unlink_child_at(parent.as_usize(), child_idx);
        self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
        true
    }

    /// Detaches and disposes all direct children of `parent`, running cleanups and lifecycle hooks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node whose children should be cleared.
    pub fn clear_children(&mut self, parent: NodeId) {
        let (cleanups, observers, owner_tags): DisposedSubtreePayload =
            self.clear_children_collect(parent);
        finalize_disposed_subtree(cleanups, observers, owner_tags);
    }

    /// Detaches and disposes all direct children of `parent`, returning collected cleanups, lifecycle observers, and owner tags for post-borrow finalization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Parent container node whose children should be cleared.
    ///
    /// # Returns
    ///
    /// - `DisposedSubtreePayload` - Collected cleanups, lifecycle observers, and owner scope tags.
    pub(crate) fn clear_children_collect(&mut self, parent: NodeId) -> DisposedSubtreePayload {
        if self.get_node(parent).is_none() {
            return (Vec::new(), Vec::new(), Vec::new());
        }
        let mut children: Vec<NodeId> = Vec::new();
        self.collect_children_into(parent, &mut children);
        if children.is_empty() {
            return (Vec::new(), Vec::new(), Vec::new());
        }
        let mut cleanups: Vec<Box<dyn FnOnce()>> = Vec::new();
        let mut observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = Vec::new();
        let mut owner_tags: Vec<u64> = Vec::new();
        for child in children.into_iter() {
            self.dispose_subtree_collect_into(
                child,
                &mut cleanups,
                &mut observers,
                &mut owner_tags,
            );
        }
        self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
        (cleanups, observers, owner_tags)
    }

    /// Registers a click handler on `node_id`, marks it focusable, and sets pointer cursor when default.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Click callback closure.
    pub fn on_click<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_click(Some(handler));
            node.get_mut_interaction().set_focusable(true);
            let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
            if paint.get_cursor() == CursorIcon::Default {
                paint.set_cursor(CursorIcon::Pointer);
            }
        }
    }

    /// Registers a value-change handler on an `Input` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target input node handle.
    /// - `CallbackFn` - Change callback closure.
    pub fn on_change<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_change(Some(handler));
        }
    }

    /// Registers a hover handler on `node_id` invoked on both `PointerEnter` and `PointerLeave`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Hover callback closure.
    pub fn on_hover<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        let leave_handler: EventHandler = handler.clone();
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_pointer_enter(Some(handler));
            node.get_mut_handlers()
                .set_on_pointer_leave(Some(leave_handler));
        }
    }

    /// Registers a keyboard key-down handler on `node_id` and marks it focusable.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Key-down callback closure.
    pub fn on_key<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_key_down(Some(handler));
            node.get_mut_interaction().set_focusable(true);
        }
    }

    /// Registers a scroll handler on a scrollable container node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target scroll container handle.
    /// - `CallbackFn` - Scroll callback closure.
    pub fn on_scroll<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_scroll(Some(handler));
        }
    }

    /// Registers a focus-gained handler on `node_id` and marks it focusable.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Focus callback closure.
    pub fn on_focus<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_focus(Some(handler));
            node.get_mut_interaction().set_focusable(true);
        }
    }

    /// Registers a focus-lost handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Blur callback closure.
    pub fn on_blur<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_blur(Some(handler));
        }
    }

    /// Registers a pointer-down handler on `node_id` and sets pointer cursor when default.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-down callback closure.
    pub fn on_pointer_down<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_pointer_down(Some(handler));
            let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
            if paint.get_cursor() == CursorIcon::Default {
                paint.set_cursor(CursorIcon::Pointer);
            }
        }
    }

    /// Registers a pointer-move handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-move callback closure.
    pub fn on_pointer_move<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_pointer_move(Some(handler));
        }
    }

    /// Registers a pointer-up handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-up callback closure.
    pub fn on_pointer_up<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_pointer_up(Some(handler));
        }
    }

    /// Registers a pointer-cancel handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-cancel callback closure.
    pub fn on_pointer_cancel<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_pointer_cancel(Some(handler));
        }
    }

    /// Registers a pointer-enter handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-enter callback closure.
    pub fn on_pointer_enter<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_pointer_enter(Some(handler));
        }
    }

    /// Registers a pointer-leave handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-leave callback closure.
    pub fn on_pointer_leave<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_pointer_leave(Some(handler));
        }
    }

    /// Registers a context-menu handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Context-menu callback closure.
    pub fn on_context_menu<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_handlers().set_on_context_menu(Some(handler));
        }
    }

    /// Configures whether `node_id` participates in keyboard focus navigation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `bool` - Whether keyboard focus is enabled.
    pub fn set_focusable(&mut self, node_id: NodeId, focusable: bool) {
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_interaction().set_focusable(focusable);
        }
    }

    /// Attaches semantic accessibility properties to `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `A11yProps` - Accessibility properties to attach.
    pub fn set_a11y(&mut self, node_id: NodeId, props: A11yProps) {
        if let Some(node) = self.get_node_mut(node_id) {
            node.set_a11y(Some(props));
        }
    }

    /// Sets or clears the hover paint override on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `Option<PaintStyle>` - Optional hover paint style override.
    pub fn set_hover_style(&mut self, node_id: NodeId, hover_style: Option<PaintStyle>) {
        if let Some(node) = self.get_node_mut(node_id) {
            node.set_hover_style(hover_style);
        }
    }

    /// Collects direct children of `parent` into reusable `out` without allocating when capacity suffices.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Parent container node.
    /// - `&mut Vec<NodeId>` - Reusable output buffer cleared and populated in child order.
    fn collect_children_into(&self, parent: NodeId, out: &mut Vec<NodeId>) {
        out.clear();
        out.extend(self.children_iter(parent));
    }

    /// Stamps live `new_children` into `replace_keep_stamps` under a fresh monotonic epoch for zero-alloc O(1) membership checks.
    ///
    /// # Arguments
    ///
    /// - `&[NodeId]` - Replacement ordered child handles.
    ///
    /// # Returns
    ///
    /// - `u32` - Active generation epoch written into `replace_keep_stamps` for every live replacement child.
    pub(crate) fn stamp_keep_nodes(&mut self, new_children: &[NodeId]) -> u32 {
        let needed: usize = self.get_nodes().len();
        let epoch: u32 = {
            let Self {
                replace_keep_stamps,
                replace_keep_epoch,
                ..
            } = self;
            if replace_keep_stamps.len() < needed {
                replace_keep_stamps.resize(needed, 0);
            }
            let mut next_epoch: u32 = replace_keep_epoch.wrapping_add(1);
            if next_epoch == 0 {
                replace_keep_stamps.fill(0);
                next_epoch = 1;
            }
            *replace_keep_epoch = next_epoch;
            next_epoch
        };
        for &child in new_children.iter() {
            if self.get_node(child).is_some() {
                let idx: usize = child.as_usize();
                let Self {
                    replace_keep_stamps,
                    ..
                } = self;
                if let Some(slot) = replace_keep_stamps.get_mut(idx) {
                    *slot = epoch;
                }
            }
        }
        epoch
    }

    /// Returns `true` when `child`'s arena slot carries the active keep `epoch` in `replace_keep_stamps`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Candidate previous child handle.
    /// - `u32` - Active generation epoch returned by `stamp_keep_nodes`.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `child` is retained in the replacement child list.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn is_node_keep_stamped(&self, child: NodeId, epoch: u32) -> bool {
        let Self {
            replace_keep_stamps,
            ..
        } = self;
        replace_keep_stamps
            .get(child.as_usize())
            .is_some_and(|&stamp: &u32| stamp == epoch)
    }

    /// Replaces all children of `parent` with `new_children` via O(delta) common-prefix/suffix intrusive splice, disposing removed subtrees cleanly.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Parent container node.
    /// - `&[NodeId]` - Replacement ordered children slice.
    pub fn replace_children(&mut self, parent: NodeId, new_children: &[NodeId]) {
        if self.get_node(parent).is_none() {
            return;
        }
        let parent_idx: usize = parent.as_usize();
        let old_count: usize = self.get_topology()[parent_idx].get_child_count() as usize;
        let new_len: usize = new_children.len();
        let mut prefix_len: usize = 0;
        let mut cur_u32: u32 = self.get_topology()[parent_idx].get_first_child();
        while prefix_len < new_len && cur_u32 != NODE_INDEX_NONE {
            let cand: NodeId = new_children[prefix_len];
            let ci: usize = cur_u32 as usize;
            if cand.as_usize() == ci
                && self.get_meta()[ci].get_generation() == cand.get_generation()
            {
                prefix_len += 1;
                cur_u32 = self.get_topology()[ci].get_next_sibling();
            } else {
                break;
            }
        }
        if prefix_len == old_count && prefix_len == new_len {
            return;
        }
        let max_suffix: usize = (old_count - prefix_len).min(new_len - prefix_len);
        let mut suffix_len: usize = 0;
        let mut suffix_first_u32: u32 = NODE_INDEX_NONE;
        let mut tail_u32: u32 = self.get_topology()[parent_idx].get_last_child();
        while suffix_len < max_suffix && tail_u32 != NODE_INDEX_NONE {
            let cand: NodeId = new_children[new_len - 1 - suffix_len];
            let ti: usize = tail_u32 as usize;
            if cand.as_usize() == ti
                && self.get_meta()[ti].get_generation() == cand.get_generation()
            {
                suffix_first_u32 = tail_u32;
                suffix_len += 1;
                tail_u32 = self.get_topology()[ti].get_prev_sibling();
            } else {
                break;
            }
        }
        let old_mid_count: usize = old_count - prefix_len - suffix_len;
        let new_mid: &[NodeId] = &new_children[prefix_len..new_len - suffix_len];
        let mut old_mid: Vec<NodeId> = {
            let Self {
                replace_old_scratch,
                ..
            } = self;
            take(replace_old_scratch)
        };
        old_mid.clear();
        old_mid.reserve(old_mid_count);
        let mut walk_u32: u32 = cur_u32;
        for _ in 0..old_mid_count {
            if walk_u32 == NODE_INDEX_NONE {
                break;
            }
            let wi: usize = walk_u32 as usize;
            old_mid.push(NodeId::new(walk_u32, self.get_meta()[wi].get_generation()));
            walk_u32 = self.get_topology()[wi].get_next_sibling();
        }
        if new_mid.is_empty() {
            for &old_child in old_mid.iter() {
                self.dispose_subtree(old_child);
            }
        } else if old_mid.len() > REPLACE_CHILDREN_LINEAR_MAX
            && new_mid.len() > REPLACE_CHILDREN_LINEAR_MAX
        {
            let keep_epoch: u32 = self.stamp_keep_nodes(new_mid);
            for &old_child in old_mid.iter() {
                if !self.is_node_keep_stamped(old_child, keep_epoch) {
                    self.dispose_subtree(old_child);
                }
            }
        } else {
            for &old_child in old_mid.iter() {
                if !new_mid.contains(&old_child) {
                    self.dispose_subtree(old_child);
                }
            }
        }
        for &old_child in old_mid.iter() {
            let oi: usize = old_child.as_usize();
            if self.get_node(old_child).is_some()
                && self.get_topology()[oi].get_parent() == parent_idx as u32
            {
                self.unlink_child_at(parent_idx, oi);
            }
        }
        old_mid.clear();
        {
            let Self {
                replace_old_scratch,
                ..
            } = self;
            *replace_old_scratch = old_mid;
        }
        for &child in new_mid.iter() {
            if child == parent
                || self.get_node(child).is_none()
                || self.is_ancestor_of(child, parent)
            {
                continue;
            }
            let child_idx: usize = child.as_usize();
            let prev_parent: u32 = self.get_topology()[child_idx].get_parent();
            if prev_parent != NODE_INDEX_NONE {
                if child_idx as u32 == suffix_first_u32 {
                    suffix_first_u32 = self.get_topology()[child_idx].get_next_sibling();
                }
                let prev_parent_id: Option<NodeId> = self
                    .get_nodes()
                    .get(child_idx)
                    .and_then(SceneNode::parent_id);
                if prev_parent as usize != parent_idx {
                    self.record_subtree_logical_damage(child);
                }
                self.unlink_child_at(prev_parent as usize, child_idx);
                if let Some(old_parent_id) = prev_parent_id
                    && old_parent_id != parent
                {
                    self.mark_dirty(old_parent_id, DIRTY_CHILDREN_CHANGE_MASK);
                }
            }
            self.link_child_before_at(parent_idx, parent, suffix_first_u32, child_idx);
        }
        self.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
    }

    /// Returns `true` when `prev` and `next` paint styles differ solely in `transform` or non-zero-crossing `opacity`.
    ///
    /// # Arguments
    ///
    /// - `&PaintStyle` - Previous paint style reference.
    /// - `&PaintStyle` - Candidate replacement paint style reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the change qualifies for the composite-only pass without repainting node contents.
    #[inline]
    fn is_composite_only_paint_change(prev: &PaintStyle, next: &PaintStyle) -> bool {
        let same_static: bool = prev.background_color() == next.background_color()
            && prev.background_gradient() == next.background_gradient()
            && prev.get_border() == next.get_border()
            && prev.get_radius() == next.get_radius()
            && prev.box_shadow() == next.box_shadow()
            && prev.focus_ring_border() == next.focus_ring_border()
            && prev.get_cursor() == next.get_cursor()
            && prev.get_pointer_events() == next.get_pointer_events();
        let same_vis: bool = (prev.get_opacity() > 0.0) == (next.get_opacity() > 0.0);
        let composite_changed: bool = prev.get_transform() != next.get_transform()
            || (prev.get_opacity() - next.get_opacity()).abs() > 0.0001;
        same_static && same_vis && composite_changed
    }

    /// Computes the minimal dirty bitmask and optional portal update comparing `prev` and `next` styles by reference.
    ///
    /// # Arguments
    ///
    /// - `&Style` - Previous compiled style reference.
    /// - `&Style` - Candidate replacement style reference.
    /// - `bool` - Whether the target node is already `NodeKind::Portal`.
    ///
    /// # Returns
    ///
    /// - `(u16, Option<bool>)` - Tuple `(dirty_mask, portal_update)`; `dirty_mask == DIRTY_NONE` on no-op writes.
    #[inline]
    fn diff_style_change(prev: &Style, next: &Style, is_portal_kind: bool) -> (u16, Option<bool>) {
        let layout_changed: bool = prev.layout_ref() != next.layout_ref();
        let text_metrics_changed: bool = !prev.text_ref().same_layout_metrics(next.text_ref());
        if layout_changed || text_metrics_changed {
            let prev_fixed: bool = prev.layout_ref().get_position() == Position::Fixed;
            let next_fixed: bool = next.layout_ref().get_position() == Position::Fixed;
            let portal_update: Option<bool> = if !is_portal_kind && prev_fixed != next_fixed {
                Some(next_fixed)
            } else {
                None
            };
            let layout_bits: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            let visual_bits: u16 = DIRTY_TEXT | DIRTY_PAINT;
            let mask: u16 = layout_bits | visual_bits;
            return (mask, portal_update);
        }
        let paint_changed: bool = prev.paint_ref() != next.paint_ref();
        let text_visual_changed: bool = prev.text_ref() != next.text_ref();
        if paint_changed && !text_visual_changed {
            if Self::is_composite_only_paint_change(prev.paint_ref(), next.paint_ref()) {
                return (DIRTY_COMPOSITE, None);
            }
            return (DIRTY_PAINT, None);
        }
        if paint_changed || text_visual_changed {
            (DIRTY_PAINT, None)
        } else {
            (DIRTY_NONE, None)
        }
    }

    /// Returns `true` when transitioning from `prev` to `next` paint style can shrink shadows, borders, transforms, or hide children.
    ///
    /// # Arguments
    ///
    /// - `&PaintStyle` - Previous paint style reference.
    /// - `&PaintStyle` - Replacement paint style reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node's pre-mutation conservative bounds must be snapshotted before overwriting style.
    #[inline]
    fn needs_pre_paint_damage(prev: &PaintStyle, next: &PaintStyle) -> bool {
        let shadow_changed: bool = prev.box_shadow() != next.box_shadow();
        let transform_changed: bool = prev.get_transform() != next.get_transform();
        let border_shrank: bool = prev.get_border().get_width() > next.get_border().get_width();
        let focus_removed: bool =
            prev.focus_ring_border().is_some() && next.focus_ring_border().is_none();
        let opacity_toggled_zero: bool = (prev.get_opacity() > 0.001)
            != (next.get_opacity() > 0.001)
            || (prev.get_opacity() > 0.0) != (next.get_opacity() > 0.0);
        let flag_value: bool = shadow_changed || transform_changed;
        let is_matched: bool = border_shrank || focus_removed;
        let ab: bool = flag_value || is_matched;
        ab || opacity_toggled_zero
    }

    /// Applies a pre-diffed `Style` change to `id`, updating registries, compact paint, transforms, and dirty flags without redundant style hashing.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    /// - `&Style` - Previous style snapshot prior to mutation.
    /// - `Style` - Replacement compiled style.
    /// - `(bool, bool, bool, u32)` - Tuple `(is_portal_kind, is_scroll_kind, has_children, parent_idx)`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `next` differed from `prev` and dirty flags were applied.
    fn commit_style_change(
        &mut self,
        id: NodeId,
        prev: &Style,
        next: Style,
        node_flags: (bool, bool, bool, u32),
    ) -> bool {
        let (is_portal_kind, is_scroll_kind, has_children, parent_idx): (bool, bool, bool, u32) =
            node_flags;
        let (dirty_mask, portal_update): (u16, Option<bool>) =
            Self::diff_style_change(prev, &next, is_portal_kind);
        if dirty_mask == DIRTY_NONE {
            return false;
        }
        let prev_scroll: bool =
            is_scroll_kind || prev.layout_ref().get_overflow() == Overflow::Scroll;
        let next_scroll: bool =
            is_scroll_kind || next.layout_ref().get_overflow() == Overflow::Scroll;
        let scroll_update: Option<bool> = if prev_scroll != next_scroll {
            Some(next_scroll)
        } else {
            None
        };
        let pre_paint: bool = Self::needs_pre_paint_damage(prev.paint_ref(), next.paint_ref());
        let display_hiding: bool = prev.layout_ref().get_display() != Display::None
            && next.layout_ref().get_display() == Display::None;
        let position_changed: bool =
            prev.layout_ref().get_position() != next.layout_ref().get_position();
        let overflow_tightened: bool = prev.layout_ref().get_overflow() == Overflow::Visible
            && next.layout_ref().get_overflow() != Overflow::Visible;
        let transform_changed: bool =
            prev.paint_ref().get_transform() != next.paint_ref().get_transform();
        let opacity_changed: bool =
            prev.paint_ref().get_opacity().to_bits() != next.paint_ref().get_opacity().to_bits();
        let opacity_toggled_zero: bool = (prev.paint_ref().get_opacity() > 0.001)
            != (next.paint_ref().get_opacity() > 0.001)
            || (prev.paint_ref().get_opacity() > 0.0) != (next.paint_ref().get_opacity() > 0.0);
        let subtree_damage_needed: bool = has_children
            && (display_hiding
                || position_changed
                || overflow_tightened
                || transform_changed
                || opacity_toggled_zero
                || (opacity_changed && prev.layout_ref().get_overflow() == Overflow::Visible));
        let layout_changed_pre: bool = display_hiding || position_changed;
        let single_damage_pre: bool = pre_paint || layout_changed_pre;
        if subtree_damage_needed {
            self.record_subtree_logical_damage(id);
        } else if single_damage_pre || overflow_tightened {
            self.record_node_logical_damage(id);
        }
        let hiding_now: bool = next.layout_ref().get_display() == Display::None
            || next.paint_ref().get_opacity() <= 0.001
            || next.paint_ref().get_pointer_events() == PointerEvents::None;
        let prev_z: i32 = prev.layout_ref().effective_z_index();
        let next_z: i32 = next.layout_ref().effective_z_index();
        let next_paint: PaintStyle = *next.paint_ref();
        let layout_or_text_changed: bool = (dirty_mask & (DIRTY_LAYOUT | DIRTY_TEXT)) != 0;
        let next_sigs: Option<(u64, u64)> = if layout_or_text_changed {
            Some(compute_style_sigs(&next))
        } else {
            None
        };
        if let Some(node) = self.get_node_mut(id) {
            node.set_style(next);
        }
        if let Some(sigs) = next_sigs
            && let Some(slot_sigs) = self.get_mut_style_sigs().get_mut(id.as_usize())
        {
            *slot_sigs = sigs;
        }
        let blur: f32 = self.backdrop_blur_radius(id);
        self.sync_node_compact_paint(id.as_usize(), &next_paint, blur);
        if transform_changed {
            self.invalidate_subtree_bounds_upward(id);
        }
        if prev_z != next_z && parent_idx != NODE_INDEX_NONE {
            self.sync_parent_nonzero_z(parent_idx as usize, prev_z, next_z);
        }
        if hiding_now {
            self.clear_subtree_hover(id);
        }
        if let Some(is_portal) = portal_update {
            self.sync_portal_registration(id, is_portal);
        }
        if let Some(is_scroll) = scroll_update {
            self.sync_scroll_registration(id, is_scroll);
        }
        self.mark_dirty_inner(id, dirty_mask, false, false);
        true
    }

    /// Replaces the compiled `Style` of `id`, marking layout or paint dirty only when changed.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    /// - `Style` - Replacement compiled style.
    pub fn set_style(&mut self, id: NodeId, style: Style) {
        let has_children: bool = self.has_children(id);
        let prev_opt: Option<(Style, bool, bool, u32)> =
            self.get_node(id).map(|node: &SceneNode| {
                (
                    *node.style_ref(),
                    matches!(node.get_kind(), NodeKind::Portal),
                    matches!(node.get_kind(), NodeKind::ScrollView),
                    self.get_topology()[id.as_usize()].get_parent(),
                )
            });
        let Some((prev, is_portal_kind, is_scroll_kind, parent_idx)) = prev_opt else {
            return;
        };
        let _: bool = self.commit_style_change(
            id,
            &prev,
            style,
            (is_portal_kind, is_scroll_kind, has_children, parent_idx),
        );
    }

    /// Mutates a node's `Style` in place and marks the minimal dirty mask (`DIRTY_PAINT` vs layout) only if changed.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - In-place style mutator closure receiving `&mut Style`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the node existed and its style changed.
    pub fn mutate_style<CallbackFn>(&mut self, id: NodeId, mutator: CallbackFn) -> bool
    where
        CallbackFn: FnOnce(&mut Style),
    {
        let has_children: bool = self.has_children(id);
        let prev_opt: Option<(Style, bool, bool, u32)> =
            self.get_node(id).map(|node: &SceneNode| {
                (
                    *node.style_ref(),
                    matches!(node.get_kind(), NodeKind::Portal),
                    matches!(node.get_kind(), NodeKind::ScrollView),
                    self.get_topology()[id.as_usize()].get_parent(),
                )
            });
        let Some((prev, is_portal_kind, is_scroll_kind, parent_idx)) = prev_opt else {
            return false;
        };
        let mut next: Style = prev;
        mutator(&mut next);
        self.commit_style_change(
            id,
            &prev,
            next,
            (is_portal_kind, is_scroll_kind, has_children, parent_idx),
        )
    }

    /// Returns `true` when `layout` declares definite non-`Auto` width and height without scroll overflow, so text mutations only dirty paint.
    ///
    /// # Arguments
    ///
    /// - `&LayoutStyle` - Target text node layout style.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when changing text characters cannot alter the node's laid-out box dimensions.
    #[must_use]
    fn has_definite_text_box(layout: &LayoutStyle) -> bool {
        matches!(
            layout.get_width(),
            Length::Number(_)
                | Length::Percent(_)
                | Length::ViewportWidth(_)
                | Length::ViewportHeight(_)
        ) && matches!(
            layout.get_height(),
            Length::Number(_)
                | Length::Percent(_)
                | Length::ViewportWidth(_)
                | Length::ViewportHeight(_)
        ) && layout.get_overflow() != Overflow::Scroll
    }

    /// Surgically updates the UTF-8 string of a `NodeKind::Text` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target text node handle.
    /// - `String` - Replacement text string.
    pub fn set_text(&mut self, id: NodeId, text: String) {
        let pre_damage: bool = self.get_node(id).is_some_and(|node: &SceneNode| {
            let layout: &LayoutStyle = node.style_ref().layout_ref();
            let lb: LayoutBox = node.get_layout_box();
            let rb: Rect = lb.get_bounds();
            let cs: Size = lb.get_content_size();
            matches!(node.get_kind(), NodeKind::Text(current) if *current != text)
                && Self::has_definite_text_box(layout)
                && layout.get_overflow() == Overflow::Visible
                && node.style_ref().text_ref().get_overflow() != TextOverflow::Clip
                && (cs.get_width() > rb.get_width() || cs.get_height() > rb.get_height())
        });
        if pre_damage {
            self.record_node_logical_damage(id);
        }
        let (changed, fixed_size): (bool, bool) = match self.get_node_mut(id) {
            Some(node) => {
                let layout: &LayoutStyle = node.style_ref().layout_ref();
                let text_ov: TextOverflow = node.style_ref().text_ref().get_overflow();
                let ov_visible: bool = layout.get_overflow() == Overflow::Visible;
                let has_fixed: bool = Self::has_definite_text_box(layout);
                let clear_cs: bool = has_fixed
                    && (text_ov == TextOverflow::Wrap || text.as_bytes().contains(&b'\n'));
                let mut clear_from_old: bool = false;
                let did_change: bool = match node.get_mut_kind() {
                    NodeKind::Text(current) => {
                        if *current == text {
                            false
                        } else {
                            clear_from_old = has_fixed && current.as_bytes().contains(&b'\n');
                            *current = text;
                            true
                        }
                    }
                    _ => false,
                };
                if did_change && (clear_cs || clear_from_old) {
                    let _: &mut LayoutBox =
                        node.get_mut_layout_box().set_content_size(Size::default());
                }
                let keep_fixed: bool = has_fixed && !(ov_visible && pre_damage);
                (did_change, keep_fixed)
            }
            None => (false, false),
        };
        if changed {
            let mask: u16 = if fixed_size {
                DIRTY_PAINT
            } else {
                DIRTY_TEXT_CHANGE_MASK
            };
            self.mark_dirty_inner(id, mask, false, false);
        }
    }

    /// Replaces the RGBA8 pixel buffer of an `Image` node (or converts a placeholder node to `NodeKind::Image`) and dirties layout and paint.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    /// - `ImageBuffer` - Decoded RGBA8 image buffer.
    pub fn set_image(&mut self, id: NodeId, buffer: ImageBuffer) {
        let changed: bool = match self.get_node_mut(id) {
            Some(node) => match node.get_mut_kind() {
                NodeKind::Image(existing) => {
                    if **existing == buffer {
                        false
                    } else {
                        **existing = buffer;
                        true
                    }
                }
                kind_slot => {
                    *kind_slot = NodeKind::Image(Box::new(buffer));
                    true
                }
            },
            None => false,
        };
        if changed {
            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            self.mark_dirty_inner(id, dirty_l | DIRTY_PAINT, false, false);
            notify_frame_needed();
        }
    }

    /// Replaces the UTF-8 contents of a `NodeKind::Text` node in place from a borrowed `&str`, reusing existing `String` capacity with zero allocation.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target text node handle.
    /// - `&str` - Replacement text slice.
    pub fn set_text_str(&mut self, id: NodeId, text: &str) {
        let pre_damage: bool = self.get_node(id).is_some_and(|node: &SceneNode| {
            let layout: &LayoutStyle = node.style_ref().layout_ref();
            let lb: LayoutBox = node.get_layout_box();
            let rb: Rect = lb.get_bounds();
            let cs: Size = lb.get_content_size();
            matches!(node.get_kind(), NodeKind::Text(current) if current.as_str() != text)
                && Self::has_definite_text_box(layout)
                && layout.get_overflow() == Overflow::Visible
                && node.style_ref().text_ref().get_overflow() != TextOverflow::Clip
                && (cs.get_width() > rb.get_width() || cs.get_height() > rb.get_height())
        });
        if pre_damage {
            self.record_node_logical_damage(id);
        }
        let (changed, fixed_size): (bool, bool) = match self.get_node_mut(id) {
            Some(node) => {
                let layout: &LayoutStyle = node.style_ref().layout_ref();
                let text_ov: TextOverflow = node.style_ref().text_ref().get_overflow();
                let ov_visible: bool = layout.get_overflow() == Overflow::Visible;
                let has_fixed: bool = Self::has_definite_text_box(layout);
                let clear_cs: bool = has_fixed
                    && (text_ov == TextOverflow::Wrap || text.as_bytes().contains(&b'\n'));
                let mut clear_from_old: bool = false;
                let did_change: bool = match node.get_mut_kind() {
                    NodeKind::Text(current) => {
                        if current.as_str() == text {
                            false
                        } else {
                            clear_from_old = has_fixed && current.as_bytes().contains(&b'\n');
                            current.clear();
                            current.push_str(text);
                            true
                        }
                    }
                    _ => false,
                };
                if did_change && (clear_cs || clear_from_old) {
                    let _: &mut LayoutBox =
                        node.get_mut_layout_box().set_content_size(Size::default());
                }
                let keep_fixed: bool = has_fixed && !(ov_visible && pre_damage);
                (did_change, keep_fixed)
            }
            None => (false, false),
        };
        if changed {
            let mask: u16 = if fixed_size {
                DIRTY_PAINT
            } else {
                DIRTY_TEXT_CHANGE_MASK
            };
            self.mark_dirty_inner(id, mask, false, false);
        }
    }

    /// Mutates a `NodeKind::Text` node's backing `String` buffer directly in place via `mutate` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target text node handle.
    /// - `CallbackFn` - Closure writing the updated text into the existing `&mut String` buffer.
    pub fn mutate_text<CallbackFn>(&mut self, id: NodeId, mutate: CallbackFn)
    where
        CallbackFn: FnOnce(&mut String),
    {
        let pre_damage: bool = self.get_node(id).is_some_and(|node: &SceneNode| {
            let layout: &LayoutStyle = node.style_ref().layout_ref();
            let lb: LayoutBox = node.get_layout_box();
            let rb: Rect = lb.get_bounds();
            let cs: Size = lb.get_content_size();
            Self::has_definite_text_box(layout)
                && layout.get_overflow() == Overflow::Visible
                && node.style_ref().text_ref().get_overflow() != TextOverflow::Clip
                && (cs.get_width() > rb.get_width() || cs.get_height() > rb.get_height())
        });
        if pre_damage {
            self.record_node_logical_damage(id);
        }
        let (updated, fixed_size): (bool, bool) = match self.get_node_mut(id) {
            Some(node) => {
                let layout: &LayoutStyle = node.style_ref().layout_ref();
                let text_ov: TextOverflow = node.style_ref().text_ref().get_overflow();
                let ov_visible: bool = layout.get_overflow() == Overflow::Visible;
                let has_fixed: bool = Self::has_definite_text_box(layout);
                let mut clear_from_nl: bool = false;
                let did_update: bool = match node.get_mut_kind() {
                    NodeKind::Text(current) => {
                        let old_nl: bool = has_fixed && current.as_bytes().contains(&b'\n');
                        mutate(current);
                        clear_from_nl =
                            old_nl || (has_fixed && current.as_bytes().contains(&b'\n'));
                        true
                    }
                    _ => false,
                };
                if did_update && has_fixed && (text_ov == TextOverflow::Wrap || clear_from_nl) {
                    let _: &mut LayoutBox =
                        node.get_mut_layout_box().set_content_size(Size::default());
                }
                let keep_fixed: bool = has_fixed && !(ov_visible && pre_damage);
                (did_update, keep_fixed)
            }
            None => (false, false),
        };
        if updated {
            let mask: u16 = if fixed_size {
                DIRTY_PAINT
            } else {
                DIRTY_TEXT_CHANGE_MASK
            };
            self.mark_dirty_inner(id, mask, false, false);
        }
    }

    /// Updates scroll offset on a scroll container without triggering full subtree re-layout.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scroll container handle.
    /// - `Point` - New scroll offset clamped to content bounds.
    pub fn set_scroll_offset(&mut self, id: NodeId, offset: Point) {
        let kb_allowance: f32 = self.scroll_keyboard_bottom_allowance(id);
        let (changed, is_input_node): (bool, bool) = match self.get_node_mut(id) {
            Some(node) => {
                let is_input: bool = matches!(node.get_kind(), NodeKind::Input(_));
                let layout_box: LayoutBox = node.get_layout_box();
                let unlaid_out: bool = layout_box.get_content_size().get_width() <= 0.0
                    && layout_box.get_content_size().get_height() <= 0.0
                    && layout_box.get_content_bounds().get_width() <= 0.0
                    && layout_box.get_content_bounds().get_height() <= 0.0;
                let clamped: Point = if unlaid_out || node.virtual_scroll_metrics().is_some() {
                    Point::new(offset.get_x().max(0.0), offset.get_y().max(0.0))
                } else {
                    let max_x: f32 = (layout_box.get_content_size().get_width()
                        - layout_box.get_content_bounds().get_width())
                    .max(0.0);
                    let max_y: f32 = (layout_box.get_content_size().get_height()
                        - layout_box.get_content_bounds().get_height())
                    .max(0.0)
                        + kb_allowance;
                    Point::new(
                        offset.get_x().clamp(0.0, max_x),
                        offset.get_y().clamp(0.0, max_y),
                    )
                };
                if layout_box.get_scroll_offset() == clamped {
                    (false, is_input)
                } else {
                    node.get_mut_layout_box().set_scroll_offset(clamped);
                    (true, is_input)
                }
            }
            None => (false, false),
        };
        if changed {
            let base_bits: u16 = DIRTY_SCROLL | DIRTY_COMPOSITE;
            let dirty_bits: u16 = if is_input_node {
                base_bits | DIRTY_PAINT
            } else {
                base_bits
            };
            self.mark_dirty_inner(id, dirty_bits, false, false);
        }
    }

    /// Schedules `target` to be scrolled into its nearest ancestor `ScrollView` viewport once laid out and visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target descendant node to reveal inside its scroll container.
    pub fn request_scroll_into_view(&mut self, target: NodeId) {
        if self.live_generation(target).is_none() {
            return;
        }
        let target_parent: Option<NodeId> = self.get_node(target).and_then(SceneNode::parent_id);
        let mut retained: Vec<NodeId> = take(self.get_mut_pending_scroll_into_view());
        retained.retain(|existing: &NodeId| {
            *existing != target
                && self.live_generation(*existing).is_some()
                && (target_parent.is_none()
                    || self.get_node(*existing).and_then(SceneNode::parent_id) != target_parent)
        });
        retained.push(target);
        let _: &mut Self = self.set_pending_scroll_into_view(retained);
        self.mark_dirty(target, DIRTY_COMPOSITE);
    }

    /// Resolves pending `request_scroll_into_view` targets immediately after `LayoutEngine` finishes computing bounds.
    ///
    /// Targets inside currently hidden (`Display::None`) subtrees remain queued until their container becomes visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one scroll container's offset changed.
    pub fn flush_scroll_into_view_requests(&mut self) -> bool {
        if self.get_pending_scroll_into_view().is_empty() {
            return false;
        }
        let requests: Vec<NodeId> = take(self.get_mut_pending_scroll_into_view());
        let mut any_scrolled: bool = false;
        for target in requests.into_iter() {
            if self.live_generation(target).is_none() {
                continue;
            }
            if !self.is_node_visible(target) {
                self.get_mut_pending_scroll_into_view().push(target);
                continue;
            }
            let Some(target_node) = self.get_node(target) else {
                continue;
            };
            let target_raw: Rect = target_node.get_layout_box().get_bounds();
            if target_raw.get_height() <= 0.0 && target_raw.get_width() <= 0.0 {
                self.get_mut_pending_scroll_into_view().push(target);
                continue;
            }
            let mut scroll_ancestor: Option<NodeId> = None;
            let mut cursor: Option<NodeId> = target_node.parent_id();
            while let Some(parent_id) = cursor {
                if let Some(parent_node) = self.get_node(parent_id) {
                    if matches!(parent_node.get_kind(), NodeKind::ScrollView)
                        || parent_node.style_ref().layout_ref().get_overflow() == Overflow::Scroll
                    {
                        scroll_ancestor = Some(parent_id);
                        break;
                    }
                    cursor = parent_node.parent_id();
                } else {
                    break;
                }
            }
            let Some(scroll_id) = scroll_ancestor else {
                continue;
            };
            let Some(scroll_node) = self.get_node(scroll_id) else {
                continue;
            };
            let scroll_box: LayoutBox = scroll_node.get_layout_box();
            let view_rect: Rect = scroll_box.get_content_bounds();
            if view_rect.get_height() <= 1.0 {
                self.get_mut_pending_scroll_into_view().push(target);
                continue;
            }
            let current_scroll: Point = scroll_box.get_scroll_offset();
            let visible_top: f32 = target_raw.get_y() - current_scroll.get_y();
            let visible_bottom: f32 = target_raw.bottom() - current_scroll.get_y();
            if visible_top < view_rect.get_y() || visible_bottom > view_rect.bottom() {
                let offset_in_content: f32 = target_raw.get_y() - view_rect.get_y();
                let centered_scroll_y: f32 = offset_in_content
                    - (view_rect.get_height() - target_raw.get_height()).max(0.0) * 0.5;
                let before_offset: Point = current_scroll;
                self.set_scroll_offset(
                    scroll_id,
                    Point::new(current_scroll.get_x(), centered_scroll_y),
                );
                let after_offset: Point = self
                    .get_node(scroll_id)
                    .map(|node_ref: &SceneNode| node_ref.get_layout_box().get_scroll_offset())
                    .unwrap_or(before_offset);
                if after_offset != before_offset {
                    any_scrolled = true;
                }
            }
        }
        any_scrolled
    }

    /// Returns temporary extra bottom scroll allowance in logical dp for `scroll_id` while a soft keyboard overlaps its viewport bottom.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scroll container handle.
    ///
    /// # Returns
    ///
    /// - `f32` - Temporary bottom scroll allowance (`0.0` when keyboard is hidden or does not overlap `scroll_id`).
    #[must_use]
    pub fn scroll_keyboard_bottom_allowance(&self, scroll_id: NodeId) -> f32 {
        let kb_h: f32 = self.get_keyboard_inset_height();
        let vp_h: f32 = self.get_keyboard_viewport_height();
        if kb_h <= 0.0 || vp_h <= 0.0 {
            return 0.0;
        }
        let Some(scroll_rect) = self.node_screen_bounds(scroll_id) else {
            return 0.0;
        };
        if scroll_rect.get_height() <= 1.0 {
            return 0.0;
        }
        let kb_top: f32 = (vp_h - kb_h).max(0.0);
        let overlap: f32 = (scroll_rect.bottom() - kb_top).max(0.0);
        if overlap > 0.0 {
            overlap + KEYBOARD_INPUT_BOTTOM_CLEARANCE_DP
        } else {
            0.0
        }
    }

    /// Updates active soft-keyboard inset geometry on `SceneTree`, scheduling focused-input revelation after layout or cleanly re-clamping scroll offsets when hidden.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `bool` - Whether the soft keyboard is currently visible.
    /// - `f32` - Soft keyboard height in logical dp.
    /// - `f32` - Current logical viewport height in dp.
    /// - `f32` - Current top safe-area inset in logical dp.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when keyboard geometry changed and a post-layout avoidance frame is required.
    pub fn set_keyboard_inset(
        &mut self,
        visible: bool,
        height: f32,
        viewport_h: f32,
        safe_top: f32,
    ) -> bool {
        let next_h: f32 = if visible && height.is_finite() && height > 0.0 {
            height
        } else {
            0.0
        };
        let next_vp: f32 = if viewport_h.is_finite() && viewport_h > 0.0 {
            viewport_h
        } else {
            self.get_keyboard_viewport_height()
        };
        let next_top: f32 = if safe_top.is_finite() && safe_top >= 0.0 {
            safe_top
        } else {
            0.0
        };
        let geometry_changed: bool = self.get_keyboard_inset_height() != next_h
            || self.get_keyboard_viewport_height() != next_vp
            || self.get_keyboard_safe_top() != next_top;
        if !geometry_changed {
            return false;
        }
        let _: &mut Self = self
            .set_keyboard_inset_height(next_h)
            .set_keyboard_viewport_height(next_vp)
            .set_keyboard_safe_top(next_top);
        if next_h <= 0.0 {
            let _: &mut Self = self.set_keyboard_avoidance_pending(false);
            let restored: bool = self.restore_keyboard_lifted_overlay();
            let clamped: bool = clamp_tree_scroll_offsets(self);
            return restored || clamped;
        }
        let _: &mut Self = self.set_keyboard_avoidance_pending(true);
        true
    }

    /// Marks keyboard visibility adjustment pending so the newly focused editable input clears the active soft keyboard after layout.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    pub fn request_keyboard_avoidance(&mut self) {
        if self.get_keyboard_inset_height() > 0.0 {
            let _: &mut Self = self.set_keyboard_avoidance_pending(true);
        }
    }

    /// Restores any temporary vertical translate lift previously applied to a bottom-anchored overlay panel for keyboard avoidance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an overlay node transform was restored.
    fn restore_keyboard_lifted_overlay(&mut self) -> bool {
        let prev_lifted: Option<(NodeId, f32)> = {
            let Self {
                keyboard_lifted_overlay,
                ..
            } = self;
            keyboard_lifted_overlay.take()
        };
        let Some((overlay_id, lift_dp)) = prev_lifted else {
            return false;
        };
        if lift_dp.abs() <= 0.01 {
            return false;
        }
        let restored: bool = if let Some(node) = self.get_node_mut(overlay_id) {
            let cur_tf: Transform2D = node.style_ref().paint_ref().get_transform();
            let _: &mut PaintStyle =
                node.get_mut_style()
                    .get_mut_paint()
                    .set_transform(Transform2D::new(
                        cur_tf.get_translate_x(),
                        cur_tf.get_translate_y() + lift_dp,
                        cur_tf.get_scale_x(),
                        cur_tf.get_scale_y(),
                        cur_tf.get_rotation_rad(),
                    ));
            true
        } else {
            false
        };
        if restored {
            self.mark_dirty(overlay_id, DIRTY_COMPOSITE | DIRTY_PAINT);
        }
        restored
    }

    /// Resolves the outer visual bounding rectangle of a focused input control (expanding to its styled border/focus wrapper when present).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Focused `NodeKind::Input` handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Screen-space logical bounding box of the focused input control.
    fn focused_input_visual_rect(&self, focused_id: NodeId) -> Option<Rect> {
        let mut control_rect: Rect = self.node_screen_bounds(focused_id)?;
        if control_rect.get_height() <= 0.0 && control_rect.get_width() <= 0.0 {
            return Some(control_rect);
        }
        if let Some(parent_id) = self.get_node(focused_id).and_then(SceneNode::parent_id)
            && let Some(parent_node) = self.get_node(parent_id)
            && !matches!(
                parent_node.get_kind(),
                NodeKind::ScrollView | NodeKind::Portal
            )
            && parent_node.style_ref().layout_ref().get_overflow() != Overflow::Scroll
        {
            let paint_ref: &PaintStyle = parent_node.style_ref().paint_ref();
            let has_chrome: bool = paint_ref.get_border().get_width() > 0.0
                || paint_ref.background_color().is_some()
                || paint_ref.get_radius().max_radius() > 0.0;
            if has_chrome
                && let Some(parent_rect) = self.node_screen_bounds(parent_id)
                && parent_rect.get_height() >= control_rect.get_height()
                && parent_rect.get_height() <= control_rect.get_height() + 36.0
            {
                control_rect = parent_rect;
            }
        }
        Some(control_rect)
    }

    /// Computes the vertical displacement needed to keep `rect` within `[top, bottom]` without pushing its bottom edge past `bottom`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Focused input rectangle in screen coordinates.
    /// - `f32` - Minimum allowed top coordinate.
    /// - `f32` - Maximum allowed bottom coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Signed vertical shift in logical pixels (positive shifts upward).
    #[must_use]
    fn keyboard_avoidance_shift(rect: Rect, top: f32, bottom: f32) -> f32 {
        if rect.bottom() > bottom {
            rect.bottom() - bottom
        } else if rect.get_y() < top {
            let pull_down: f32 = rect.get_y() - top;
            let room_below: f32 = (bottom - rect.bottom()).max(0.0);
            pull_down.max(-room_below)
        } else {
            0.0
        }
    }

    /// Scrolls ancestor `ScrollView`s (or lifts a bottom-anchored overlay panel) so the focused editable input clears the active soft keyboard by `16dp` and top safe-area by `12dp`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any scroll offset or overlay transform changed.
    pub fn ensure_focused_input_visible_above_keyboard(&mut self) -> bool {
        let kb_h: f32 = self.get_keyboard_inset_height();
        let vp_h: f32 = self.get_keyboard_viewport_height();
        if kb_h <= 0.0 || vp_h <= 0.0 {
            let _: &mut Self = self.set_keyboard_avoidance_pending(false);
            return self.restore_keyboard_lifted_overlay();
        }
        let Some(focused_id) = self.get_focus().focused_node() else {
            let _: &mut Self = self.set_keyboard_avoidance_pending(false);
            return self.restore_keyboard_lifted_overlay();
        };
        let is_editable: bool = self.get_node(focused_id).is_some_and(|node: &SceneNode| {
            matches!(node.get_kind(), NodeKind::Input(input_el) if !input_el.get_disabled())
                && self.is_node_structurally_visible(focused_id)
        });
        if !is_editable {
            let _: &mut Self = self.set_keyboard_avoidance_pending(false);
            return self.restore_keyboard_lifted_overlay();
        }
        let prev_lifted: Option<(NodeId, f32)> = {
            let Self {
                keyboard_lifted_overlay,
                ..
            } = self;
            keyboard_lifted_overlay.take()
        };
        if let Some((prev_id, prev_dp)) = prev_lifted
            && prev_dp.abs() > 0.01
            && let Some(node) = self.get_node_mut(prev_id)
        {
            let cur_tf: Transform2D = node.style_ref().paint_ref().get_transform();
            let _: &mut PaintStyle =
                node.get_mut_style()
                    .get_mut_paint()
                    .set_transform(Transform2D::new(
                        cur_tf.get_translate_x(),
                        cur_tf.get_translate_y() + prev_dp,
                        cur_tf.get_scale_x(),
                        cur_tf.get_scale_y(),
                        cur_tf.get_rotation_rad(),
                    ));
        }
        let mut changed: bool = false;
        let Some(mut control_rect) = self.focused_input_visual_rect(focused_id) else {
            if let Some((prev_id, prev_dp)) = prev_lifted
                && prev_dp.abs() > 0.01
            {
                self.mark_dirty(prev_id, DIRTY_COMPOSITE | DIRTY_PAINT);
                return true;
            }
            return false;
        };
        if control_rect.get_height() <= 0.0 && control_rect.get_width() <= 0.0 {
            if let Some((prev_id, prev_dp)) = prev_lifted
                && prev_dp.abs() > 0.01
                && let Some(node) = self.get_node_mut(prev_id)
            {
                let cur_tf: Transform2D = node.style_ref().paint_ref().get_transform();
                let _: &mut PaintStyle =
                    node.get_mut_style()
                        .get_mut_paint()
                        .set_transform(Transform2D::new(
                            cur_tf.get_translate_x(),
                            cur_tf.get_translate_y() - prev_dp,
                            cur_tf.get_scale_x(),
                            cur_tf.get_scale_y(),
                            cur_tf.get_rotation_rad(),
                        ));
                let Self {
                    keyboard_lifted_overlay,
                    ..
                } = self;
                *keyboard_lifted_overlay = Some((prev_id, prev_dp));
            }
            let _: &mut Self = self.set_keyboard_avoidance_pending(true);
            return false;
        }
        let visible_top: f32 = self.get_keyboard_safe_top() + KEYBOARD_INPUT_TOP_CLEARANCE_DP;
        let raw_bottom: f32 = vp_h - kb_h - KEYBOARD_INPUT_BOTTOM_CLEARANCE_DP;
        let visible_bottom: f32 = raw_bottom.max(visible_top + control_rect.get_height().min(48.0));
        let mut remaining_shift: f32 =
            Self::keyboard_avoidance_shift(control_rect, visible_top, visible_bottom);
        let mut scroll_ancestors: Vec<NodeId> = Vec::new();
        let mut overlay_candidate: Option<NodeId> = None;
        let mut nearest_non_full_panel: Option<NodeId> = None;
        let root_id: NodeId = self.get_root();
        let mut cursor: Option<NodeId> = self.get_node(focused_id).and_then(SceneNode::parent_id);
        while let Some(ancestor_id) = cursor {
            let Some(ancestor_node) = self.get_node(ancestor_id) else {
                break;
            };
            let anc_layout: &LayoutStyle = ancestor_node.style_ref().layout_ref();
            let anc_h: f32 = ancestor_node.get_layout_box().get_bounds().get_height();
            let anc_is_full: bool = anc_h >= vp_h - 4.0;
            if matches!(ancestor_node.get_kind(), NodeKind::ScrollView)
                || anc_layout.get_overflow() == Overflow::Scroll
            {
                scroll_ancestors.push(ancestor_id);
            }
            if overlay_candidate.is_none() {
                let is_overlay_host: bool = matches!(ancestor_node.get_kind(), NodeKind::Portal)
                    || matches!(
                        anc_layout.get_position(),
                        Position::Fixed | Position::Absolute
                    );
                if is_overlay_host {
                    overlay_candidate = if anc_is_full {
                        nearest_non_full_panel.or(Some(ancestor_id))
                    } else {
                        Some(ancestor_id)
                    };
                } else if !anc_is_full && anc_h > 0.5 && ancestor_id != root_id {
                    nearest_non_full_panel = Some(ancestor_id);
                }
            }
            cursor = ancestor_node.parent_id();
        }
        for scroll_id in scroll_ancestors.into_iter() {
            let Some(scroll_node) = self.get_node(scroll_id) else {
                continue;
            };
            let before_off: Point = scroll_node.get_layout_box().get_scroll_offset();
            let scroll_bounds: Rect = self.node_screen_bounds(scroll_id).unwrap_or_default();
            if scroll_bounds.get_height() <= 1.0 {
                continue;
            }
            let container_top: f32 = scroll_bounds.get_y().max(visible_top);
            let container_bottom: f32 = visible_bottom
                .min(scroll_bounds.bottom() - KEYBOARD_INPUT_BOTTOM_CLEARANCE_DP)
                .max(container_top + control_rect.get_height().min(48.0));
            let local_shift: f32 =
                Self::keyboard_avoidance_shift(control_rect, container_top, container_bottom);
            let mut desired_shift: f32 = if local_shift.abs() > 0.5 {
                local_shift
            } else {
                remaining_shift
            };
            if desired_shift > 0.0 {
                let max_up_before_top: f32 = (control_rect.get_y() - container_top).max(0.0);
                if control_rect.get_height() <= (container_bottom - container_top).max(0.0) {
                    desired_shift = desired_shift.min(max_up_before_top);
                }
            }
            if desired_shift.abs() <= 0.5 {
                continue;
            }
            self.set_scroll_offset(
                scroll_id,
                Point::new(before_off.get_x(), before_off.get_y() + desired_shift),
            );
            let after_off: Point = self
                .get_node(scroll_id)
                .map(|node_ref: &SceneNode| node_ref.get_layout_box().get_scroll_offset())
                .unwrap_or(before_off);
            let actual_delta: f32 = after_off.get_y() - before_off.get_y();
            if actual_delta.abs() > 0.1 {
                changed = true;
                control_rect = Rect::new(
                    control_rect.get_x(),
                    control_rect.get_y() - actual_delta,
                    control_rect.get_width(),
                    control_rect.get_height(),
                );
                remaining_shift =
                    Self::keyboard_avoidance_shift(control_rect, visible_top, visible_bottom);
            }
        }
        let mut next_lifted: Option<(NodeId, f32)> = None;
        if remaining_shift > 0.5 {
            let panel_id: NodeId = overlay_candidate.unwrap_or(root_id);
            let max_lift: f32 = (control_rect.get_y() - visible_top).max(0.0);
            let lift_dp: f32 = remaining_shift.min(max_lift);
            if lift_dp > 0.5 {
                next_lifted = Some((panel_id, lift_dp));
            }
        }
        let steady_same_lift: bool = matches!(
            (prev_lifted, next_lifted),
            (Some((prev_id, prev_dp)), Some((next_id, next_dp)))
                if prev_id == next_id && (next_dp - prev_dp).abs() <= 0.5
        );
        if steady_same_lift && let Some((prev_id, prev_dp)) = prev_lifted {
            if let Some(panel_mut) = self.get_node_mut(prev_id) {
                let cur_tf: Transform2D = panel_mut.style_ref().paint_ref().get_transform();
                let _: &mut PaintStyle =
                    panel_mut
                        .get_mut_style()
                        .get_mut_paint()
                        .set_transform(Transform2D::new(
                            cur_tf.get_translate_x(),
                            cur_tf.get_translate_y() - prev_dp,
                            cur_tf.get_scale_x(),
                            cur_tf.get_scale_y(),
                            cur_tf.get_rotation_rad(),
                        ));
            }
            let Self {
                keyboard_lifted_overlay,
                ..
            } = self;
            *keyboard_lifted_overlay = Some((prev_id, prev_dp));
        } else {
            if let Some((prev_id, prev_dp)) = prev_lifted
                && prev_dp.abs() > 0.01
            {
                self.mark_dirty(prev_id, DIRTY_COMPOSITE | DIRTY_PAINT);
                changed = true;
            }
            if let Some((panel_id, lift_dp)) = next_lifted
                && let Some(panel_mut) = self.get_node_mut(panel_id)
            {
                let cur_tf: Transform2D = panel_mut.style_ref().paint_ref().get_transform();
                let _: &mut PaintStyle =
                    panel_mut
                        .get_mut_style()
                        .get_mut_paint()
                        .set_transform(Transform2D::new(
                            cur_tf.get_translate_x(),
                            cur_tf.get_translate_y() - lift_dp,
                            cur_tf.get_scale_x(),
                            cur_tf.get_scale_y(),
                            cur_tf.get_rotation_rad(),
                        ));
                let Self {
                    keyboard_lifted_overlay,
                    ..
                } = self;
                *keyboard_lifted_overlay = Some((panel_id, lift_dp));
                self.mark_dirty(panel_id, DIRTY_COMPOSITE | DIRTY_PAINT);
                changed = true;
            }
        }
        let _: &mut Self = self.set_keyboard_avoidance_pending(false);
        changed
    }

    /// Records virtualized scroll progress `(scroll_y, content_height)` on `id` for overlay scrollbar rendering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target virtualized scroll container.
    /// - `f32` - Active virtual vertical scroll offset in logical pixels.
    /// - `f32` - Full virtualized content height in logical pixels.
    pub fn set_virtual_scroll(&mut self, id: NodeId, scroll_y: f32, content_height: f32) {
        let mut changed: bool = false;
        let mut prev_metrics: Option<(f32, f32)> = None;
        let next_metrics: (f32, f32) = (scroll_y.max(0.0), content_height.max(1.0));
        let mut scrollbar_bounds: Option<(Rect, f32, f32)> = None;
        if let Some(node) = self.get_node_mut(id) {
            let prev: Option<(f32, f32)> = node.virtual_scroll_metrics();
            prev_metrics = prev;
            let next: Option<(f32, f32)> = Some(next_metrics);
            if prev != next {
                changed = true;
                node.set_virtual_scroll(next);
                let raw_b: Rect = node.get_layout_box().get_bounds();
                let border_width: f32 = node.style_ref().paint_ref().get_border().get_width();
                let view_h: f32 = node
                    .get_layout_box()
                    .get_content_bounds()
                    .get_height()
                    .max(1.0);
                if raw_b.get_width() > 0.0 && raw_b.get_height() > 0.0 {
                    scrollbar_bounds = Some((raw_b, border_width, view_h));
                }
            }
        }
        if changed {
            self.bump_node_mutation_epoch(id.as_usize());
            if let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
                let next_flags: u16 = meta.get_flags() | NODE_FLAG_HAS_EXTRAS;
                let _: &mut NodeMeta = meta.set_flags(next_flags);
            }
            let show_scrollbar: bool = self
                .get_node(self.get_root())
                .map(|scene_node: &SceneNode| {
                    let rb: Rect = scene_node.get_layout_box().get_bounds();
                    rb.get_width().min(rb.get_height()) >= 540.0
                })
                .unwrap_or(true);
            if !show_scrollbar {
                let next_rev: u64 = self.get_revision().wrapping_add(1);
                self.set_revision(next_rev);
            } else if let Some((raw_b, bloom_width, view_h)) = scrollbar_bounds
                && let Some(screen_b) = self.node_screen_bounds(id)
                && screen_b.get_width() > 0.0
                && screen_b.get_height() > 0.0
            {
                let inner_y: f32 = screen_b.get_y() + bloom_width;
                let inner_h: f32 = (raw_b.get_height() - bloom_width * 2.0).max(1.0);
                let track_y: f32 = inner_y + 3.0;
                let track_h: f32 = (inner_h - 6.0).max(16.0);
                let n_max_sy: f32 = (next_metrics.1 - view_h).max(0.0);
                let n_ratio: f32 = (view_h / next_metrics.1.max(view_h)).clamp(0.0, 1.0);
                let n_thumb_h: f32 = (track_h * n_ratio).clamp(20.0_f32.min(track_h), track_h);
                let n_frac: f32 = if n_max_sy > 1.0 {
                    (next_metrics.0 / n_max_sy).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let ny0: f32 = track_y + (track_h - n_thumb_h) * n_frac;
                let ny1: f32 = ny0 + n_thumb_h;
                let (y0, y1): (f32, f32) = match prev_metrics {
                    Some((py, ph)) => {
                        let p_max_sy: f32 = (ph - view_h).max(0.0);
                        let p_ratio: f32 = (view_h / ph.max(view_h)).clamp(0.0, 1.0);
                        let p_thumb_h: f32 =
                            (track_h * p_ratio).clamp(20.0_f32.min(track_h), track_h);
                        let p_frac: f32 = if p_max_sy > 1.0 {
                            (py / p_max_sy).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let py0: f32 = track_y + (track_h - p_thumb_h) * p_frac;
                        let py1: f32 = py0 + p_thumb_h;
                        (py0.min(ny0) - 4.0, py1.max(ny1) + 4.0)
                    }
                    None => (screen_b.get_y(), screen_b.bottom()),
                };
                let clamped_y0: f32 = y0.max(screen_b.get_y());
                let clamped_y1: f32 = y1.min(screen_b.bottom());
                let strip_x: f32 = (screen_b.right() - bloom_width - 12.0).max(screen_b.get_x());
                let strip_w: f32 = (screen_b.right() - strip_x + 2.0).max(1.0);
                let strip_rect: Rect = Rect::new(
                    strip_x,
                    clamped_y0,
                    strip_w,
                    (clamped_y1 - clamped_y0).max(1.0),
                );
                if !self.get_full_damage_pending() {
                    if self.get_extra_logical_damage().len() >= DIRTY_PAINT_FULL_THRESHOLD {
                        self.set_full_damage_pending(true);
                        self.set_full_damage_overflow(true);
                        self.get_mut_extra_logical_damage().clear();
                    } else {
                        self.get_mut_extra_logical_damage().push(strip_rect);
                    }
                }
                let next_rev: u64 = self.get_revision().wrapping_add(1);
                self.set_revision(next_rev);
            } else {
                self.mark_dirty_paint_only(id, DIRTY_SCROLL | DIRTY_COMPOSITE);
            }
        }
    }

    /// Returns the active embedded WebView body viewport node handle, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Active embedded WebView content container node handle.
    #[must_use]
    pub fn active_webview_node(&self) -> Option<NodeId> {
        let Self {
            active_webview_node,
            ..
        } = self;
        *active_webview_node
    }

    /// Registers or clears the active embedded WebView viewport node synchronized with the native host overlay.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Option<NodeId>` - Embedded WebView content container node handle, or `None` to clear.
    pub fn set_active_webview_node(&mut self, node: Option<NodeId>) {
        let Self {
            active_webview_node,
            ..
        } = self;
        *active_webview_node = node;
    }

    /// Computes the effective composed opacity of `id` across itself and all live ancestors (`0.0` when hidden).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective opacity clamped to `0.0..=1.0`.
    #[must_use]
    pub fn node_effective_opacity(&self, id: NodeId) -> f32 {
        let mut combined_alpha: f32 = 1.0;
        let mut cursor: Option<NodeId> = Some(id);
        while let Some(node_id) = cursor {
            let Some(scene_node) = self.get_node(node_id) else {
                return 0.0;
            };
            let style: &Style = scene_node.style_ref();
            if style.layout_ref().get_display() == Display::None {
                return 0.0;
            }
            combined_alpha *= style.paint_ref().get_opacity().clamp(0.0, 1.0);
            if combined_alpha <= 0.001 {
                return 0.0;
            }
            cursor = scene_node.parent_id();
        }
        combined_alpha.clamp(0.0, 1.0)
    }

    /// Computes screen-space logical bounds for `id` after applying ancestor scroll offsets and transforms.
    ///
    /// Returns `Some(Rect::default())` when `id` or any ancestor has `Display::None`, preserving zero-area semantics even when descendants retain warm layout caches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Screen-space rectangle if the node is alive.
    #[must_use]
    pub fn node_screen_bounds(&self, id: NodeId) -> Option<Rect> {
        let node: &SceneNode = self.get_node(id)?;
        let (off, tx, ty, sx, sy): (Point, f32, f32, f32, f32) =
            match self.node_scroll_and_transform(node) {
                Some(vals) => vals,
                None => return Some(Rect::default()),
            };
        let raw: Rect = node.get_layout_box().get_bounds();
        Some(Rect::new(
            raw.get_x() - off.get_x() + tx,
            raw.get_y() - off.get_y() + ty,
            raw.get_width() * sx,
            raw.get_height() * sy,
        ))
    }

    /// Computes logical painted bounds matching `DisplayListCompiler` and `shifted_node_bounds`, accumulating ancestor scroll/translation offsets and centering the node's own scale.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Painted logical rectangle if the node is alive, or `Some(Rect::default())` when hidden by `Display::None`.
    #[must_use]
    pub fn node_painted_bounds(&self, id: NodeId) -> Option<Rect> {
        let node: &SceneNode = self.get_node(id)?;
        let (off, tx, ty, _, _): (Point, f32, f32, f32, f32) =
            match self.node_scroll_and_transform(node) {
                Some(vals) => vals,
                None => return Some(Rect::default()),
            };
        let own_tf: Transform2D = node.style_ref().paint_ref().get_transform();
        let raw: Rect = node.get_layout_box().get_bounds();
        let sx: f32 = own_tf.get_scale_x();
        let sy: f32 = own_tf.get_scale_y();
        let scaled_w: f32 = raw.get_width() * sx;
        let scaled_h: f32 = raw.get_height() * sy;
        let scale_dx: f32 = (raw.get_width() - scaled_w) * 0.5;
        let scale_dy: f32 = (raw.get_height() - scaled_h) * 0.5;
        Some(Rect::new(
            raw.get_x() - off.get_x() + tx + scale_dx,
            raw.get_y() - off.get_y() + ty + scale_dy,
            scaled_w,
            scaled_h,
        ))
    }

    /// Computes the logical screen-space caret rectangle `(x, y, width, height)` for a `NodeKind::Input` node, accounting for content bounds, leading clearance, alignment, pre-edit cursor, single-line pan, inner scroll, and ancestor scroll/transforms.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target `NodeKind::Input` node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Logical screen-space caret anchor rectangle, or `None` when the node is missing, hidden, or not an input.
    #[must_use]
    pub fn input_caret_screen_rect(&self, node_id: NodeId) -> Option<Rect> {
        let node: &SceneNode = self.get_node(node_id)?;
        let NodeKind::Input(input_state) = node.get_kind() else {
            return None;
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let outer: Rect = layout_box.get_bounds();
        let content_rect: Rect = layout_box.get_content_bounds();
        let screen_outer: Rect = self.node_screen_bounds(node_id)?;
        let (_, _, _, sx_scale, sy_scale): (Point, f32, f32, f32, f32) =
            self.node_scroll_and_transform(node)?;
        let scale_x: f32 = if sx_scale.is_finite() && sx_scale > 0.0 {
            sx_scale
        } else {
            1.0
        };
        let scale_y: f32 = if sy_scale.is_finite() && sy_scale > 0.0 {
            sy_scale
        } else {
            1.0
        };
        let content_x: f32 =
            screen_outer.get_x() + (content_rect.get_x() - outer.get_x()) * scale_x;
        let content_y: f32 =
            screen_outer.get_y() + (content_rect.get_y() - outer.get_y()) * scale_y;
        let mut text_style: TextStyle = node.style_ref().get_text();
        let line_h: f32 = (text_style.get_font_size() * text_style.get_line_height()).max(1.0);
        let content_h_unscaled: f32 = content_rect.get_height().max(0.0);
        let content_w_unscaled: f32 = content_rect.get_width().max(0.0);
        let max_caret_h: f32 = if content_h_unscaled > 4.0 {
            content_h_unscaled - 2.0
        } else {
            content_h_unscaled.max(12.0)
        };
        let min_caret_h: f32 = text_style
            .get_font_size()
            .min(max_caret_h)
            .max(8.0_f32.min(max_caret_h));
        let caret_h: f32 = (text_style.get_font_size() * 1.18)
            .min(max_caret_h)
            .max(min_caret_h);
        let is_focused: bool = self.get_focus().focused_node() == Some(node_id);
        let raw_val: &str = input_state.get_value().as_str();
        let mut split_at: usize =
            snap_grapheme_boundary(raw_val, input_state.get_caret()).min(raw_val.len());
        while split_at > 0 && !raw_val.is_char_boundary(split_at) {
            split_at -= 1;
        }
        let preedit_str: &str = input_state.get_preedit().as_str();
        let has_preedit: bool =
            is_focused && !input_state.get_password() && !preedit_str.is_empty();
        let (full_display, full_caret_byte): (Cow<'_, str>, usize) = if has_preedit {
            let mut pe_end: usize = input_state
                .get_preedit_cursor()
                .map(|(_, end_b): (usize, usize)| end_b.min(preedit_str.len()))
                .unwrap_or(preedit_str.len());
            while pe_end > 0 && !preedit_str.is_char_boundary(pe_end) {
                pe_end -= 1;
            }
            let mut full: String = String::with_capacity(raw_val.len() + preedit_str.len());
            full.push_str(&raw_val[..split_at]);
            full.push_str(preedit_str);
            full.push_str(&raw_val[split_at..]);
            (Cow::Owned(full), split_at + pe_end)
        } else {
            (Cow::Borrowed(raw_val), split_at)
        };
        let is_bidi: bool =
            !input_state.get_password() && text_has_bidi_or_complex(full_display.as_ref());
        let clearance: f32 = if content_w_unscaled > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0 {
            INPUT_LEADING_CARET_CLEARANCE_PX
        } else {
            0.0
        };
        let text_avail_w: f32 = (content_w_unscaled - clearance).max(0.0);
        let input_scroll: Point = node.layout_box_ref().get_scroll_offset();
        let input_scroll_x: f32 = if input_scroll.get_x().is_finite() {
            input_scroll.get_x().max(0.0)
        } else {
            0.0
        };
        let input_scroll_y: f32 = if input_scroll.get_y().is_finite() {
            input_scroll.get_y().max(0.0)
        } else {
            0.0
        };
        let (local_x, local_y): (f32, f32) = if is_bidi {
            let (caret_w, line_w, y_off): (f32, f32, f32) =
                InputNodeState::bidi_caret_offset_in_box(
                    full_display.as_ref(),
                    full_caret_byte,
                    text_style,
                    (text_avail_w, caret_h, input_state.get_multiline()),
                );
            let align_x: f32 = line_aligned_origin_x(
                Rect::new(0.0, 0.0, text_avail_w, 0.0),
                line_w,
                text_style.get_align(),
            );
            if input_state.get_multiline() {
                (
                    (clearance - input_scroll_x + align_x + caret_w).clamp(0.0, content_w_unscaled),
                    (-input_scroll_y + y_off).clamp(0.0, (content_h_unscaled - caret_h).max(0.0)),
                )
            } else {
                let pan_offset: f32 = if is_focused && text_avail_w > 8.0 {
                    let visible_limit: f32 = (text_avail_w - 6.0).max(1.0);
                    (caret_w - visible_limit).max(0.0)
                } else {
                    0.0
                };
                let eff_pan_x: f32 = pan_offset.max(input_scroll_x);
                let raw_y: f32 = ((content_h_unscaled - caret_h) * 0.5).max(0.0);
                (
                    (clearance - eff_pan_x + align_x + caret_w).clamp(0.0, content_w_unscaled),
                    raw_y,
                )
            }
        } else if input_state.get_multiline() {
            let caret_prefix: String = if input_state.get_password() {
                "*".repeat(InputNodeState::grapheme_count(&raw_val[..split_at]))
            } else {
                full_display[..full_caret_byte].to_string()
            };
            let layout: TextLayoutResult = DeterministicTextMeasurer.measure(
                caret_prefix.as_str(),
                text_style,
                Some(text_avail_w.max(1.0)),
            );
            let line_idx: usize = layout.get_lines().len().saturating_sub(1);
            let mut last_line_empty: bool = true;
            let mut last_w: f32 = if let Some(last_line) = layout.get_lines().last() {
                last_line_empty = last_line.get_text().is_empty();
                let mut acc: f32 = last_line.get_width();
                let raw_tail: &str = caret_prefix
                    .rsplit('\n')
                    .next()
                    .unwrap_or(caret_prefix.as_str());
                let is_trailing_ws: fn(&char) -> bool =
                    |ch: &char| matches!(*ch, ' ' | '\t' | '\u{3000}' | '\u{00A0}');
                let raw_ws: usize = raw_tail.chars().rev().take_while(is_trailing_ws).count();
                let line_ws: usize = last_line
                    .get_text()
                    .chars()
                    .rev()
                    .take_while(is_trailing_ws)
                    .count();
                let missing_ws: usize = raw_ws.saturating_sub(line_ws);
                for ws_ch in raw_tail.chars().rev().take(missing_ws) {
                    acc += measure_effective_glyph_advance_phys(ws_ch, text_style, 1.0);
                    if ws_ch != ' ' && ws_ch != '\t' {
                        acc += text_style.get_letter_spacing();
                    }
                }
                acc
            } else {
                0.0
            };
            if caret_prefix.ends_with('\n') {
                last_w = 0.0;
            }
            let align_x: f32 = match text_style.get_align() {
                TextAlign::Left => 0.0,
                TextAlign::Center => ((text_avail_w - last_w) * 0.5).max(0.0),
                TextAlign::Right => (text_avail_w - last_w).max(0.0),
            };
            let origin_x: f32 = if caret_prefix.is_empty() || caret_prefix.ends_with('\n') {
                0.0
            } else {
                clearance - input_scroll_x
            };
            let eff_line_idx: usize = if caret_prefix.ends_with('\n') && !last_line_empty {
                line_idx + 1
            } else {
                line_idx
            };
            let raw_y: f32 = -input_scroll_y
                + (eff_line_idx as f32) * line_h
                + ((line_h - caret_h) * 0.5).max(0.0);
            (
                (origin_x + align_x + last_w).clamp(0.0, content_w_unscaled),
                raw_y.clamp(0.0, (content_h_unscaled - caret_h).max(0.0)),
            )
        } else {
            let caret_prefix: String = if input_state.get_password() {
                "*".repeat(InputNodeState::grapheme_count(&raw_val[..split_at]))
            } else {
                full_display[..full_caret_byte].to_string()
            };
            text_style.set_overflow(TextOverflow::Clip);
            let caret_w: f32 = DeterministicTextMeasurer
                .measure_size(caret_prefix.as_str(), text_style, None)
                .get_width();
            let pan_offset: f32 = if is_focused && !caret_prefix.is_empty() && text_avail_w > 8.0 {
                let visible_limit: f32 = (text_avail_w - 6.0).max(1.0);
                if caret_w > visible_limit {
                    caret_w - visible_limit
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let eff_pan_x: f32 = pan_offset.max(input_scroll_x);
            let align_x: f32 = match text_style.get_align() {
                TextAlign::Left => 0.0,
                TextAlign::Center => ((text_avail_w - caret_w) * 0.5).max(0.0),
                TextAlign::Right => (text_avail_w - caret_w).max(0.0),
            };
            let origin_x: f32 = if caret_prefix.is_empty() {
                0.0
            } else {
                clearance - eff_pan_x
            };
            let raw_y: f32 = ((content_h_unscaled - caret_h) * 0.5).max(0.0);
            (
                (origin_x + align_x + caret_w).clamp(0.0, content_w_unscaled),
                raw_y,
            )
        };
        Some(Rect::new(
            content_x + local_x * scale_x,
            content_y + local_y * scale_y,
            2.0,
            (caret_h * scale_y).max(8.0),
        ))
    }

    /// Scrolls a multiline `Overflow::Scroll` `NodeKind::Input` vertically so its active caret (including inline `preedit`) stays inside the visible content viewport.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target `NodeKind::Input` node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the input's vertical scroll offset changed.
    pub fn ensure_input_caret_visible(&mut self, node_id: NodeId) -> bool {
        let next_scroll: Option<Point> = (|| -> Option<Point> {
            let node: &SceneNode = self.get_node(node_id)?;
            if !node.get_alive() || node.layout_ref().get_overflow() != Overflow::Scroll {
                return None;
            }
            let NodeKind::Input(input_state) = node.get_kind() else {
                return None;
            };
            if !input_state.get_multiline() {
                return None;
            }
            let layout_box: &LayoutBox = node.layout_box_ref();
            let content_rect: Rect = layout_box.get_content_bounds();
            let view_w: f32 = content_rect.get_width();
            let view_h: f32 = content_rect.get_height();
            if view_w <= 0.0 || view_h <= 0.0 {
                return None;
            }
            let clearance: f32 = if view_w > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0 {
                INPUT_LEADING_CARET_CLEARANCE_PX
            } else {
                0.0
            };
            let wrap_w: f32 = (view_w - clearance).max(1.0);
            let style: TextStyle = node.style_ref().get_text();
            let line_h: f32 = (style.get_font_size() * style.get_line_height()).max(1.0);
            let caret_h: f32 = (style.get_font_size() * 1.18).min(line_h).max(1.0);
            let include_preedit: bool = self.get_focus().focused_node() == Some(node_id);
            let prefix: String = input_state.caret_prefix_with_preedit(include_preedit);
            let measured: TextLayoutResult =
                DeterministicTextMeasurer.measure(prefix.as_str(), style, Some(wrap_w));
            let line_idx: usize = measured.get_lines().len().saturating_sub(1);
            let caret_top: f32 = (line_idx as f32) * line_h + ((line_h - caret_h) * 0.5).max(0.0);
            let caret_bottom: f32 = caret_top + caret_h;
            let cur_scroll: Point = layout_box.get_scroll_offset();
            let scroll_x: f32 = cur_scroll.get_x().max(0.0);
            let scroll_y: f32 = cur_scroll.get_y().max(0.0);
            let max_y: f32 =
                (layout_box.get_content_size().get_height().max(caret_bottom) - view_h).max(0.0);
            let target_y: f32 = if caret_top < scroll_y {
                caret_top.max(0.0)
            } else if caret_bottom > scroll_y + view_h {
                (caret_bottom - view_h).max(0.0)
            } else {
                scroll_y
            }
            .clamp(0.0, max_y);
            if (target_y - scroll_y).abs() <= SCROLL_DELTA_EPS {
                return None;
            }
            Some(Point::new(scroll_x, target_y))
        })();
        let Some(offset) = next_scroll else {
            return false;
        };
        if let Some(node) = self.get_node_mut(node_id) {
            node.get_mut_layout_box().set_scroll_offset(offset);
        }
        let base_bits: u16 = DIRTY_SCROLL | DIRTY_COMPOSITE;
        self.mark_dirty_inner(node_id, base_bits | DIRTY_PAINT, false, false);
        true
    }

    /// Computes accumulated ancestor scroll offset and combined 2D transform for `node` in a single ancestor walk.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `&SceneNode` - Borrowed target scene node.
    ///
    /// # Returns
    ///
    /// - `Option<(Point, f32, f32, f32, f32)>` - Tuple `(scroll_offset, tx, ty, scale_x, scale_y)`, or `None` when `node` or any ancestor has `Display::None`.
    #[inline]
    fn node_scroll_and_transform(&self, node: &SceneNode) -> Option<(Point, f32, f32, f32, f32)> {
        let style: &Style = node.style_ref();
        if style.layout_ref().get_display() == Display::None {
            return None;
        }
        let transform_val: Transform2D = style.paint_ref().get_transform();
        let mut tx: f32 = transform_val.get_translate_x();
        let mut ty: f32 = transform_val.get_translate_y();
        let mut sx_scale: f32 = transform_val.get_scale_x();
        let mut sy_scale: f32 = transform_val.get_scale_y();
        let start_top_layer: bool = matches!(node.get_kind(), NodeKind::Portal)
            || style.layout_ref().get_position() == Position::Fixed;
        let mut stop_transform: bool = start_top_layer;
        let mut scroll_x: f32 = 0.0;
        let mut scroll_y: f32 = 0.0;
        let mut cursor: Option<NodeId> = node.parent_id();
        while let Some(pid) = cursor {
            if let Some(pnode) = self.get_node(pid) {
                let pstyle: &Style = pnode.style_ref();
                if pstyle.layout_ref().get_display() == Display::None {
                    return None;
                }
                if !stop_transform {
                    let ptr: Transform2D = pstyle.paint_ref().get_transform();
                    tx += ptr.get_translate_x();
                    ty += ptr.get_translate_y();
                    sx_scale *= ptr.get_scale_x();
                    sy_scale *= ptr.get_scale_y();
                    let off: Point = pnode.get_layout_box().get_scroll_offset();
                    scroll_x += off.get_x();
                    scroll_y += off.get_y();
                    let parent_top_layer: bool = matches!(pnode.get_kind(), NodeKind::Portal)
                        || pstyle.layout_ref().get_position() == Position::Fixed;
                    if parent_top_layer {
                        stop_transform = true;
                    }
                }
                cursor = pnode.parent_id();
            } else {
                break;
            }
        }
        Some((Point::new(scroll_x, scroll_y), tx, ty, sx_scale, sy_scale))
    }

    /// Computes the visible screen-space clip rectangle for a scroll container's scrollbar tracks, clamping `inner_rect` to `viewport_size` and same-layer clipping ancestors without crossing `Portal` or `Position::Fixed` top-layer barriers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scroll container handle.
    /// - `Rect` - Inner screen-space rectangle of the scroll container (outer bounds inset by border width).
    /// - `Size` - Active logical viewport size.
    ///
    /// # Returns
    ///
    /// - `Rect` - Clamped visible clip rectangle in logical screen coordinates (`width == 0.0` or `height == 0.0` when clipped away).
    #[must_use]
    pub fn scrollbar_visible_clip(
        &self,
        node_id: NodeId,
        inner_rect: Rect,
        viewport_size: Size,
    ) -> Rect {
        let mut vis_left: f32 = inner_rect.get_x().max(0.0);
        let mut vis_top: f32 = inner_rect.get_y().max(0.0);
        let mut vis_right: f32 = inner_rect.right().min(viewport_size.get_width().max(0.0));
        let mut vis_bottom: f32 = inner_rect.bottom().min(viewport_size.get_height().max(0.0));
        let Some(node) = self.get_node(node_id) else {
            return Rect::new(
                vis_left,
                vis_top,
                (vis_right - vis_left).max(0.0),
                (vis_bottom - vis_top).max(0.0),
            );
        };
        let is_self_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
            || node.style_ref().layout_ref().get_position() == Position::Fixed;
        if !is_self_barrier {
            let mut clip_walk: Option<NodeId> = node.parent_id();
            while let Some(anc_id) = clip_walk {
                let Some(anc) = self.get_node(anc_id) else {
                    break;
                };
                if matches!(
                    anc.style_ref().layout_ref().get_overflow(),
                    Overflow::Hidden | Overflow::Scroll
                ) && let Some(anc_rect) = self.node_painted_bounds(anc_id)
                {
                    let anc_bw: f32 = anc.style_ref().paint_ref().get_border().get_width();
                    vis_left = vis_left.max(anc_rect.get_x() + anc_bw);
                    vis_top = vis_top.max(anc_rect.get_y() + anc_bw);
                    vis_right = vis_right.min(anc_rect.right() - anc_bw);
                    vis_bottom = vis_bottom.min(anc_rect.bottom() - anc_bw);
                }
                let anc_is_barrier: bool = matches!(anc.get_kind(), NodeKind::Portal)
                    || anc.style_ref().layout_ref().get_position() == Position::Fixed;
                if anc_is_barrier {
                    break;
                }
                clip_walk = anc.parent_id();
            }
        }
        Rect::new(
            vis_left,
            vis_top,
            (vis_right - vis_left).max(0.0),
            (vis_bottom - vis_top).max(0.0),
        )
    }

    /// Returns `true` when `parent_id` contains a visible same-layer horizontal-scrolling descendant whose bottom-right edge reaches `vis_rect`'s bottom-right corner within `12.0dp`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Container node whose subtree is inspected.
    /// - `Rect` - Visible clip rectangle of the enclosing vertical scroll container.
    /// - `usize` - Remaining recursion depth budget.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a same-layer horizontal scrollbar occupies the bottom-right corner of `vis_rect`.
    #[must_use]
    fn has_bottom_right_h_scroll_descendant(
        &self,
        parent_id: NodeId,
        vis_rect: Rect,
        depth_left: usize,
    ) -> bool {
        if depth_left == 0 {
            return false;
        }
        for cid in self.children_iter(parent_id) {
            let Some(child) = self.get_node(cid) else {
                continue;
            };
            if !child.get_alive() {
                continue;
            }
            let c_style: &Style = child.style_ref();
            let c_layout: &LayoutStyle = c_style.layout_ref();
            if c_layout.get_display() == Display::None || c_style.paint_ref().get_opacity() <= 0.001
            {
                continue;
            }
            if matches!(child.get_kind(), NodeKind::Portal)
                || c_layout.get_position() == Position::Fixed
            {
                continue;
            }
            if matches!(
                child.get_kind(),
                NodeKind::Text(_) | NodeKind::Input(_) | NodeKind::Image(_) | NodeKind::Canvas(_)
            ) {
                continue;
            }
            let Some(c_rect) = self.node_screen_bounds(cid) else {
                continue;
            };
            if c_rect.bottom() < vis_rect.bottom() - 12.0
                || c_rect.get_y() > vis_rect.bottom()
                || c_rect.right() < vis_rect.right() - 12.0
            {
                continue;
            }
            if c_layout.get_overflow() == Overflow::Scroll {
                let c_lb: LayoutBox = child.get_layout_box();
                let c_view_w: f32 = c_lb.get_content_bounds().get_width().max(1.0);
                let c_total_w: f32 = c_lb.get_content_size().get_width();
                let c_has_h: bool = (c_total_w - c_view_w).max(0.0) > 1.0
                    && c_rect.get_width() > 24.0
                    && c_rect.get_height() >= 16.0;
                if c_has_h && c_rect.get_y() < vis_rect.bottom() - 12.0 {
                    return true;
                }
                continue;
            }
            if self.has_bottom_right_h_scroll_descendant(cid, vis_rect, depth_left - 1) {
                return true;
            }
        }
        false
    }

    /// Computes vertical and horizontal bottom-right corner clearance insets `(v_corner_inset, h_corner_inset)` for a scroll container, preventing overlap both for dual-axis scrollbars and for nested V/H scroll containers sharing a bottom-right corner.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scroll container handle.
    /// - `Rect` - Visible clip rectangle returned by `scrollbar_visible_clip`.
    /// - `bool` - Whether this container has an active vertical scrollbar.
    /// - `bool` - Whether this container has an active horizontal scrollbar.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Tuple `(v_corner_inset, h_corner_inset)` in logical pixels.
    #[must_use]
    pub fn scrollbar_corner_insets(
        &self,
        node_id: NodeId,
        vis_rect: Rect,
        has_v_bar: bool,
        has_h_bar: bool,
    ) -> (f32, f32) {
        if has_v_bar && has_h_bar {
            return (6.0, 6.0);
        }
        let mut v_inset: f32 = 0.0;
        let mut h_inset: f32 = 0.0;
        if has_h_bar
            && !has_v_bar
            && let Some(node) = self.get_node(node_id)
        {
            let self_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                || node.style_ref().layout_ref().get_position() == Position::Fixed;
            if !self_barrier {
                let mut cur: Option<NodeId> = node.parent_id();
                while let Some(anc_id) = cur {
                    let Some(anc) = self.get_node(anc_id) else {
                        break;
                    };
                    if anc.style_ref().layout_ref().get_overflow() == Overflow::Scroll
                        && let Some(anc_rect) = self.node_screen_bounds(anc_id)
                    {
                        let anc_bw: f32 = anc.style_ref().paint_ref().get_border().get_width();
                        let anc_inner_right: f32 = anc_rect.right() - anc_bw;
                        let anc_lb: LayoutBox = anc.get_layout_box();
                        let anc_view_h: f32 = anc_lb.get_content_bounds().get_height().max(1.0);
                        let anc_total_h: f32 = anc
                            .virtual_scroll_metrics()
                            .map(|(_, vh): (f32, f32)| vh)
                            .unwrap_or_else(|| anc_lb.get_content_size().get_height());
                        let anc_has_v: bool = (anc_total_h - anc_view_h).max(0.0) > 1.0
                            && anc_rect.get_height() > 24.0;
                        if anc_has_v && (anc_inner_right - vis_rect.right()).abs() <= 10.0 {
                            h_inset = 8.0;
                            break;
                        }
                    }
                    let anc_barrier: bool = matches!(anc.get_kind(), NodeKind::Portal)
                        || anc.style_ref().layout_ref().get_position() == Position::Fixed;
                    if anc_barrier {
                        break;
                    }
                    cur = anc.parent_id();
                }
            }
        }
        if has_v_bar
            && !has_h_bar
            && self.has_bottom_right_h_scroll_descendant(node_id, vis_rect, 4)
        {
            v_inset = 8.0;
        }
        (v_inset, h_inset)
    }

    /// Computes a conservative logical screen-space paint rectangle for `id` including ancestor scroll, transform, border, focus ring, and `3 * sigma` shadow halo.
    ///
    /// Returns `None` when a non-axis-aligned rotation or ancestor scale requires a safe full-viewport fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Conservative logical screen bounds, `Some(Rect::default())` when unmeasured, or `None` for unsafe fallback.
    #[must_use]
    pub(crate) fn node_conservative_logical_rect(&self, id: NodeId) -> Option<Rect> {
        let node: &SceneNode = self.get_node(id)?;
        let layout_box: LayoutBox = node.get_layout_box();
        let mut raw_bounds: Rect = layout_box.get_bounds();
        if raw_bounds.get_width() <= 0.0 || raw_bounds.get_height() <= 0.0 {
            return Some(Rect::default());
        }
        let style: &Style = node.style_ref();
        let paint: &PaintStyle = style.paint_ref();
        let transform_val: Transform2D = paint.get_transform();
        if transform_val.get_rotation_rad().abs() > 0.0001
            || transform_val.get_scale_x() <= 0.0
            || transform_val.get_scale_y() <= 0.0
        {
            return None;
        }
        let border_w: f32 = paint.get_border().get_width();
        let focus_pad: f32 = if paint.focus_ring_border().is_some() {
            12.0
        } else {
            0.0
        };
        let mut margin: f32 = if border_w > 0.0 {
            10.0_f32.max(border_w + 6.0).max(focus_pad)
        } else {
            4.0_f32.max(focus_pad)
        };
        if matches!(node.get_kind(), NodeKind::Text(_) | NodeKind::Input(_)) {
            let text_style: &TextStyle = style.text_ref();
            margin = margin.max(text_style.get_font_size() * 0.5 + 4.0);
            if style.layout_ref().get_overflow() == Overflow::Visible
                && text_style.get_overflow() != TextOverflow::Clip
            {
                let cb: Rect = layout_box.get_content_bounds();
                if cb.get_width() > 0.0 && cb.get_height() > 0.0 {
                    raw_bounds = raw_bounds.union(cb);
                }
                let cs: Size = layout_box.get_content_size();
                if cs.get_width() > 0.0 && cs.get_height() > 0.0 {
                    let ref_rect: Rect = if cb.get_width() > 0.0 { cb } else { raw_bounds };
                    let extra_w: f32 = (cs.get_width() - ref_rect.get_width()).max(0.0);
                    let origin_x: f32 = match text_style.get_align() {
                        TextAlign::Left => ref_rect.get_x(),
                        TextAlign::Center => ref_rect.get_x() - extra_w * 0.5,
                        TextAlign::Right => ref_rect.get_x() - extra_w,
                    };
                    let origin_y: f32 = if cb.get_height() > 0.0 {
                        cb.get_y()
                    } else {
                        raw_bounds.get_y()
                    };
                    raw_bounds = raw_bounds.union(Rect::new(
                        origin_x,
                        origin_y,
                        cs.get_width(),
                        cs.get_height(),
                    ));
                }
            }
        }
        if let Some(shadow) = paint.box_shadow() {
            let blur_sigma: f32 = (shadow.get_blur_radius().max(0.5) * 0.5).clamp(0.75, 48.0);
            let blur_pad: f32 = (blur_sigma * 3.0).ceil() + 4.0;
            let spread: f32 = shadow.get_spread_radius().max(0.0);
            let off_max: f32 = shadow.get_offset_x().abs().max(shadow.get_offset_y().abs());
            margin = margin.max(blur_pad + spread + off_max + 4.0);
        }
        let backdrop_blur: f32 = self.backdrop_blur_radius(id);
        if backdrop_blur > 0.0 {
            let sigma: f32 = (backdrop_blur * 0.5).max(0.75);
            let blur_halo: f32 = (sigma * 3.0).ceil() + 4.0;
            margin = margin.max(blur_halo);
        }
        let tx: f32 = transform_val.get_translate_x();
        let ty: f32 = transform_val.get_translate_y();
        let sx: f32 = transform_val.get_scale_x();
        let sy: f32 = transform_val.get_scale_y();
        let base_rect: Rect = Rect::new(
            raw_bounds.get_x() - margin,
            raw_bounds.get_y() - margin,
            raw_bounds.get_width() + margin * 2.0,
            raw_bounds.get_height() + margin * 2.0,
        );
        let shifted_x: bool = tx != 0.0 || sx != 1.0;
        let shifted_y: bool = ty != 0.0 || sy != 1.0;
        let mut cur_rect: Rect = if shifted_x || shifted_y {
            let scale_pad_x: f32 = ((sx - 1.0).abs() * raw_bounds.get_width()).max(0.0);
            let scale_pad_y: f32 = ((sy - 1.0).abs() * raw_bounds.get_height()).max(0.0);
            let shifted_rect: Rect = Rect::new(
                raw_bounds.get_x() + tx - margin - scale_pad_x,
                raw_bounds.get_y() + ty - margin - scale_pad_y,
                raw_bounds.get_width() * sx + (margin + scale_pad_x) * 2.0,
                raw_bounds.get_height() * sy + (margin + scale_pad_y) * 2.0,
            );
            base_rect.union(shifted_rect)
        } else {
            base_rect
        };
        let start_top_layer: bool = matches!(node.get_kind(), NodeKind::Portal)
            || style.layout_ref().get_position() == Position::Fixed;
        let mut cursor: Option<NodeId> = node.parent_id();
        while let Some(pid) = cursor {
            let Some(pnode) = self.get_node(pid) else {
                break;
            };
            let pstyle: &Style = pnode.style_ref();
            let ptr: Transform2D = pstyle.paint_ref().get_transform();
            if ptr.get_rotation_rad().abs() > 0.0001
                || (ptr.get_scale_x() - 1.0).abs() > 0.001
                || (ptr.get_scale_y() - 1.0).abs() > 0.001
            {
                return None;
            }
            if !start_top_layer {
                let off: Point = pnode.get_layout_box().get_scroll_offset();
                cur_rect = Rect::new(
                    cur_rect.get_x() - off.get_x(),
                    cur_rect.get_y() - off.get_y(),
                    cur_rect.get_width(),
                    cur_rect.get_height(),
                );
                let p_ov: Overflow = pstyle.layout_ref().get_overflow();
                if matches!(p_ov, Overflow::Hidden | Overflow::Scroll) {
                    let pb: Rect = pnode.get_layout_box().get_bounds();
                    if pb.get_width() > 0.0 && pb.get_height() > 0.0 {
                        let clip_box: Rect = Rect::new(
                            pb.get_x() - 1.0,
                            pb.get_y() - 1.0,
                            pb.get_width() + 2.0,
                            pb.get_height() + 2.0,
                        );
                        match cur_rect.intersect(clip_box) {
                            Some(clipped) => cur_rect = clipped,
                            None => return Some(Rect::default()),
                        }
                    }
                }
            }
            let ptx: f32 = ptr.get_translate_x();
            let pty: f32 = ptr.get_translate_y();
            if ptx != 0.0 || pty != 0.0 {
                cur_rect = Rect::new(
                    cur_rect.get_x() + ptx,
                    cur_rect.get_y() + pty,
                    cur_rect.get_width(),
                    cur_rect.get_height(),
                );
            }
            let parent_top_layer: bool = matches!(pnode.get_kind(), NodeKind::Portal)
                || pstyle.layout_ref().get_position() == Position::Fixed;
            if parent_top_layer {
                break;
            }
            cursor = pnode.parent_id();
        }
        Some(cur_rect)
    }

    /// Converts a conservative logical screen rectangle into an exact outward-rounded physical pixel rectangle.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Conservative logical screen rectangle.
    /// - `f32` - Active display scale factor.
    ///
    /// # Returns
    ///
    /// - `Rect` - Physical pixel rectangle guaranteed to enclose all covered pixels.
    #[must_use]
    pub(crate) fn scale_logical_to_phys_rect(logical: Rect, scale: f32) -> Rect {
        let x0: f32 = (logical.get_x() * scale).floor();
        let y0: f32 = (logical.get_y() * scale).floor();
        let x1: f32 = (logical.right() * scale).ceil();
        let y1: f32 = (logical.bottom() * scale).ceil();
        Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
    }

    /// Records the current conservative logical bounds of `id` into `extra_logical_damage` prior to destructive mutation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target scene node handle.
    fn record_node_logical_damage(&mut self, id: NodeId) {
        if self.get_full_damage_pending() {
            return;
        }
        let rect_opt: Option<Rect> = self.node_conservative_logical_rect(id);
        match rect_opt {
            Some(rect) => {
                if rect.get_width() <= 0.0 || rect.get_height() <= 0.0 {
                    return;
                }
                if self.get_extra_logical_damage().len() >= DIRTY_PAINT_FULL_THRESHOLD {
                    self.set_full_damage_pending(true);
                    self.set_full_damage_overflow(true);
                    self.get_mut_extra_logical_damage().clear();
                } else {
                    self.get_mut_extra_logical_damage().push(rect);
                }
            }
            None => {
                self.set_full_damage_pending(true);
            }
        }
    }

    /// Records pre-mutation conservative logical bounds for every live laid-out node in the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Subtree root handle.
    fn record_subtree_logical_damage(&mut self, root: NodeId) {
        if self.get_full_damage_pending() || self.get_node(root).is_none() {
            return;
        }
        let root_idx: usize = root.as_usize();
        let mut cur_idx: usize = root_idx;
        let mut visited: usize = 0;
        loop {
            visited += 1;
            if visited > DIRTY_PAINT_FULL_THRESHOLD {
                self.set_full_damage_pending(true);
                self.set_full_damage_overflow(true);
                self.get_mut_extra_logical_damage().clear();
                return;
            }
            let cur_info: Option<(NodeId, Rect)> =
                self.get_nodes().get(cur_idx).and_then(|node: &SceneNode| {
                    if node.get_alive() {
                        Some((
                            NodeId::new(cur_idx as u32, node.get_generation()),
                            node.layout_box_ref().get_bounds(),
                        ))
                    } else {
                        None
                    }
                });
            if let Some((cur_id, raw_bounds)) = cur_info
                && raw_bounds.get_width() > 0.0
                && raw_bounds.get_height() > 0.0
            {
                self.record_node_logical_damage(cur_id);
                if self.get_full_damage_pending() {
                    return;
                }
            }
            let first_child: u32 = self
                .get_topology()
                .get(cur_idx)
                .map_or(NODE_INDEX_NONE, NodeTopology::get_first_child);
            if first_child != NODE_INDEX_NONE {
                cur_idx = first_child as usize;
                continue;
            }
            loop {
                if cur_idx == root_idx {
                    return;
                }
                let (next_sib, parent_u32): (u32, u32) = self
                    .get_topology()
                    .get(cur_idx)
                    .map_or((NODE_INDEX_NONE, NODE_INDEX_NONE), |topo: &NodeTopology| {
                        (topo.get_next_sibling(), topo.get_parent())
                    });
                if next_sib != NODE_INDEX_NONE {
                    cur_idx = next_sib as usize;
                    break;
                }
                if parent_u32 == NODE_INDEX_NONE {
                    return;
                }
                cur_idx = parent_u32 as usize;
            }
        }
    }

    /// Starts or smoothly retargets a paint/transform transition on `transition.get_node()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeTransition` - Transition specification to run.
    pub fn start_transition(&mut self, mut transition: NodeTransition) {
        if ReducedMotion::is_active() {
            let end_tx: f32 = transition.get_to_tx();
            let end_ty: f32 = transition.get_to_ty();
            let end_scale: f32 = transition.get_to_scale();
            let total_span: f32 = transition.get_delay() + transition.get_duration();
            let _: &mut NodeTransition = transition.set_from_tx(end_tx);
            let _: &mut NodeTransition = transition.set_from_ty(end_ty);
            let _: &mut NodeTransition = transition.set_from_scale(end_scale);
            let _: &mut NodeTransition = transition.set_elapsed(total_span);
        }
        let target: NodeId = transition.get_node();
        let had_active: bool = self
            .get_transitions()
            .iter()
            .any(|transform_val: &NodeTransition| transform_val.get_node() == target);
        self.get_mut_transitions()
            .retain(|object_transform: &NodeTransition| object_transform.get_node() != target);
        if had_active && let Some(node) = self.get_node(target) {
            let paint: PaintStyle = node.style_ref().get_paint();
            let transform_val_primary: Transform2D = paint.get_transform();
            let cur_op: f32 = paint.get_opacity();
            let cur_tx: f32 = transform_val_primary.get_translate_x();
            let cur_ty: f32 = transform_val_primary.get_translate_y();
            let cur_sc: f32 = transform_val_primary.get_scale_x();
            let full_dist: f32 = (transition.get_to_tx() - transition.get_from_tx())
                .hypot(transition.get_to_ty() - transition.get_from_ty())
                .max((transition.get_to_opacity() - transition.get_from_opacity()).abs() * 100.0);
            let rem_dist: f32 = (transition.get_to_tx() - cur_tx)
                .hypot(transition.get_to_ty() - cur_ty)
                .max((transition.get_to_opacity() - cur_op).abs() * 100.0);
            if full_dist > 0.01 {
                let ratio: f32 = (rem_dist / full_dist).clamp(0.20, 1.0);
                transition.set_duration((transition.get_duration() * ratio).max(0.05));
            }
            transition.set_from_opacity(cur_op);
            transition.set_from_tx(cur_tx);
            transition.set_from_ty(cur_ty);
            transition.set_from_scale(cur_sc);
        }
        self.record_node_logical_damage(target);
        let (opacity, transform): (f32, Transform2D) = transition.sample();
        let mut unhidden: bool = false;
        let mut transform_changed: bool = false;
        if let Some(node) = self.get_node_mut(target) {
            let style: &mut Style = node.get_mut_style();
            if !transition.get_hide_on_complete()
                && style.layout_ref().get_display() == Display::None
            {
                style.get_mut_layout().set_display(Display::Flex);
                unhidden = true;
            }
            transform_changed = style.paint_ref().get_transform() != transform;
            style.get_mut_paint().set_opacity(opacity);
            style.get_mut_paint().set_transform(transform);
        }
        if transform_changed {
            self.invalidate_subtree_bounds_upward(target);
        }
        if unhidden {
            let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            self.mark_dirty(target, layout_dirty | DIRTY_PAINT);
        } else {
            self.mark_dirty(target, DIRTY_COMPOSITE);
        }
        self.get_mut_transitions().push(transition);
    }

    /// Advances all active transitions by `dt_secs` and returns `true` if any node updated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `f32` - Elapsed frame time in seconds.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether at least one transition ticked on this frame.
    pub fn tick_transitions(&mut self, dt_secs: f32) -> bool {
        let len: usize = self.get_transitions().len();
        if len == 0 {
            return false;
        }
        let step: f32 = dt_secs.clamp(1.0e-6, 0.05);
        let mut any_updated: bool = false;
        let mut write_idx: usize = 0;
        for read_idx in 0..len {
            let target: NodeId = self.get_transitions()[read_idx].get_node();
            if self.get_node(target).is_none() {
                continue;
            }
            let (done, sample_opt, hide): (bool, Option<(f32, Transform2D)>, bool) = {
                let transform_val: &mut NodeTransition = &mut self.get_mut_transitions()[read_idx];
                let total_span: f32 = transform_val.get_delay() + transform_val.get_duration();
                let prev_elapsed: f32 = transform_val.get_elapsed();
                let next_elapsed: f32 = (prev_elapsed + step).min(total_span);
                transform_val.set_elapsed(next_elapsed);
                let is_done: bool = transform_val.is_complete();
                let in_hold: bool =
                    prev_elapsed > 0.0 && next_elapsed <= transform_val.get_delay() && !is_done;
                if in_hold {
                    (is_done, None, false)
                } else {
                    let sampled: (f32, Transform2D) = transform_val.sample();
                    let should_hide: bool = is_done && transform_val.get_hide_on_complete();
                    (is_done, Some(sampled), should_hide)
                }
            };
            if let Some((opacity, transform)) = sample_opt {
                self.record_node_logical_damage(target);
                let mut is_portal_hide: bool = false;
                let mut was_absolute_hide: bool = false;
                let mut transform_changed: bool = false;
                if let Some(node) = self.get_node_mut(target) {
                    is_portal_hide = hide && matches!(node.get_kind(), NodeKind::Portal);
                    let style: &mut Style = node.get_mut_style();
                    was_absolute_hide =
                        hide && style.get_layout().get_position() == Position::Absolute;
                    transform_changed = style.paint_ref().get_transform() != transform;
                    style.get_mut_paint().set_opacity(opacity);
                    style.get_mut_paint().set_transform(transform);
                    if hide {
                        style.get_mut_layout().set_display(Display::None);
                    }
                }
                if transform_changed {
                    self.invalidate_subtree_bounds_upward(target);
                }
                if hide {
                    self.clear_subtree_hover(target);
                    if self
                        .active_webview_node()
                        .is_some_and(|webview_id: NodeId| self.is_in_subtree(webview_id, target))
                    {
                        self.set_active_webview_node(None);
                        let _: bool = close_webview_sheet_bridge();
                    }
                    let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    self.mark_dirty(target, layout_dirty | DIRTY_PAINT);
                    if is_portal_hide || was_absolute_hide {
                        self.set_full_damage_pending(true);
                        self.clear_dirty_paint_queue();
                    }
                } else {
                    self.mark_dirty_paint_only(target, DIRTY_COMPOSITE);
                }
                any_updated = true;
            }
            if !done {
                if write_idx != read_idx {
                    self.get_mut_transitions().swap(write_idx, read_idx);
                }
                write_idx += 1;
            }
        }
        self.get_mut_transitions().truncate(write_idx);
        any_updated
    }

    /// Clears transient hover, pressed, and focus flags within `root`'s subtree in O(depth) using `FocusManager` ancestor checks, queueing `PointerLeave`, `PointerCancel`, and `Blur` callbacks for safe outside-borrow dispatch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Root node being hidden, detached, or disposed.
    pub fn clear_subtree_hover(&mut self, root: NodeId) {
        let hovered_opt: Option<NodeId> = self.get_focus().hovered_node();
        let mut cleared_leave_nodes: Vec<NodeId> = Vec::new();
        if let Some(hovered_id) = hovered_opt
            && self.is_in_subtree(hovered_id, root)
        {
            let prev_tint_target: Option<NodeId> =
                PaintPass::resolve_hover_tint_target(self, hovered_opt);
            self.get_mut_focus().set_hovered(None);
            let mut walk: Option<NodeId> = Some(hovered_id);
            while let Some(cur) = walk {
                let mut dirty_paint: bool = false;
                let mut leave_handler: Option<EventHandler> = None;
                let next_parent: Option<NodeId> = if let Some(node) = self.get_node_mut(cur) {
                    if node.get_interaction().get_hovered() {
                        node.get_mut_interaction().set_hovered(false);
                        dirty_paint = node.hover_paint().is_some()
                            || node.style_ref().layout_ref().get_overflow() == Overflow::Scroll;
                        leave_handler = node.get_handlers().handler_for(&EventKind::PointerLeave);
                        cleared_leave_nodes.push(cur);
                    }
                    node.parent_id()
                } else {
                    None
                };
                if let Some(handler) = leave_handler {
                    let Self {
                        pending_interaction_events,
                        ..
                    } = self;
                    pending_interaction_events
                        .push((handler, Event::new(cur, EventKind::PointerLeave)));
                }
                if dirty_paint {
                    self.mark_dirty_paint_only(cur, DIRTY_PAINT);
                }
                walk = next_parent;
            }
            if let Some(tint_id) = prev_tint_target {
                self.mark_dirty_paint_only(tint_id, DIRTY_PAINT);
            }
        }
        let pressed_opt: Option<NodeId> = self.get_focus().pressed_node();
        if let Some(pressed_id) = pressed_opt
            && self.is_in_subtree(pressed_id, root)
        {
            self.get_mut_focus().set_pressed(None);
            let mut cancel_event: Option<(EventHandler, Event)> = None;
            if let Some(node) = self.get_node_mut(pressed_id) {
                node.get_mut_interaction().set_pressed(false);
                if let Some(handler) = node.get_handlers().handler_for(&EventKind::PointerCancel) {
                    cancel_event =
                        Some((handler, Event::new(pressed_id, EventKind::PointerCancel)));
                } else if !cleared_leave_nodes.contains(&pressed_id)
                    && let Some(handler) = node.get_handlers().handler_for(&EventKind::PointerLeave)
                {
                    cancel_event = Some((handler, Event::new(pressed_id, EventKind::PointerLeave)));
                }
            }
            if let Some(ev) = cancel_event {
                let Self {
                    pending_interaction_events,
                    ..
                } = self;
                pending_interaction_events.push(ev);
            }
            self.mark_dirty_paint_only(pressed_id, DIRTY_PAINT);
        }
        let focused_opt: Option<NodeId> = self.get_focus().focused_node();
        if let Some(focused_id) = focused_opt
            && self.is_in_subtree(focused_id, root)
        {
            self.get_mut_focus().set_focused(None);
            let mut blur_event: Option<(EventHandler, Event)> = None;
            if let Some(node) = self.get_node_mut(focused_id) {
                node.get_mut_interaction().set_focused(false);
                if let Some(handler) = node.get_handlers().handler_for(&EventKind::Blur) {
                    blur_event = Some((handler, Event::new(focused_id, EventKind::Blur)));
                }
            }
            if let Some(ev) = blur_event {
                let Self {
                    pending_interaction_events,
                    ..
                } = self;
                pending_interaction_events.push(ev);
            }
            self.mark_dirty_paint_only(focused_id, DIRTY_PAINT);
        }
    }

    /// Drains any deferred interaction teardown callbacks (`PointerLeave`, `PointerCancel`, `Blur`) queued by subtree hide/detach/dispose operations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `Vec<(EventHandler, Event)>` - Ordered callbacks ready to invoke outside any tree borrow.
    pub(crate) fn take_pending_interaction_events(&mut self) -> Vec<(EventHandler, Event)> {
        let Self {
            pending_interaction_events,
            ..
        } = self;
        if pending_interaction_events.is_empty() {
            Vec::new()
        } else {
            take(pending_interaction_events)
        }
    }

    /// Returns `true` when at least one scene-tree error boundary is mounted (`0` overhead when empty).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether any error boundary is currently registered.
    #[must_use]
    #[inline(always)]
    pub fn has_error_boundaries(&self) -> bool {
        let Self {
            error_boundaries, ..
        } = self;
        !error_boundaries.is_empty()
    }

    /// Returns the number of currently registered live scene-tree error boundaries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Active error boundary count.
    #[must_use]
    pub fn error_boundary_count(&self) -> usize {
        let Self {
            error_boundaries, ..
        } = self;
        error_boundaries.len()
    }

    /// Returns read-only `(node_id, name, telemetry, last_fault)` snapshots for all live non-disposed error boundaries, sorted by `NodeId::get_index()`.
    ///
    /// # Returns
    ///
    /// - `Vec<(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)>` - Ordered active error boundary snapshots.
    #[must_use]
    pub fn error_boundary_snapshots(
        &self,
    ) -> Vec<(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)> {
        let Self {
            error_boundaries, ..
        } = self;
        let mut snapshots: Vec<(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)> =
            Vec::with_capacity(error_boundaries.len());
        for (&node_id, tripper) in error_boundaries.iter() {
            if tripper.is_disposed() {
                continue;
            }
            let ErrorBoundaryTripper { boundary, .. } = tripper.as_ref();
            if let Ok(guard) = boundary.try_borrow() {
                snapshots.push((
                    node_id,
                    guard.get_name().clone(),
                    guard.telemetry(),
                    guard.last_fault().cloned(),
                ));
            }
        }
        snapshots.sort_by_key(
            |entry: &(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)| {
                entry.0.get_index()
            },
        );
        snapshots
    }

    /// Registers an error boundary tripper on `host`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree reference.
    /// - `NodeId` - Host node identifier.
    /// - `Rc<ErrorBoundaryTripper>` - Enclosing boundary tripper.
    pub fn register_error_boundary(&mut self, host: NodeId, tripper: Rc<ErrorBoundaryTripper>) {
        if self.live_generation(host).is_none() {
            tripper.mark_disposed();
            return;
        }
        let Self {
            error_boundaries, ..
        } = self;
        let _: Option<Rc<ErrorBoundaryTripper>> = error_boundaries.insert(host, tripper);
    }

    /// Unregisters the error boundary attached to `host` and marks its tripper disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree reference.
    /// - `NodeId` - Host node identifier.
    pub fn unregister_error_boundary(&mut self, host: NodeId) {
        let Self {
            error_boundaries, ..
        } = self;
        if let Some(removed) = error_boundaries.remove(&host) {
            removed.mark_disposed();
        }
    }

    /// Walks up the intrusive parent chain from `target` to locate its innermost enclosing error boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Descendant or boundary host node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<Rc<ErrorBoundaryTripper>>` - Innermost enclosing boundary tripper, if any.
    #[must_use]
    pub fn find_enclosing_error_boundary(
        &self,
        target: NodeId,
    ) -> Option<Rc<ErrorBoundaryTripper>> {
        let Self {
            error_boundaries,
            meta,
            topology,
            ..
        } = self;
        if error_boundaries.is_empty() {
            return None;
        }
        let max_steps: usize = topology.len().max(1);
        let mut current: NodeId = target;
        for _ in 0..max_steps {
            if let Some(tripper) = error_boundaries.get(&current) {
                return Some(tripper.clone());
            }
            let idx: usize = current.as_usize();
            let Some(node_meta) = meta.get(idx) else {
                break;
            };
            if (node_meta.get_flags() & NODE_FLAG_ALIVE) == 0
                || node_meta.get_generation() != current.get_generation()
            {
                break;
            }
            let parent_idx: u32 = topology[idx].get_parent();
            if parent_idx == NODE_INDEX_NONE {
                break;
            }
            let p_usize: usize = parent_idx as usize;
            let Some(parent_meta) = meta.get(p_usize) else {
                break;
            };
            current = NodeId::new(parent_idx, parent_meta.get_generation());
        }
        None
    }

    /// Returns `true` while one or more node transitions are still running.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether animations are active.
    #[must_use]
    pub fn has_active_transitions(&self) -> bool {
        !self.get_transitions().is_empty()
    }

    /// Attaches a `Lifecycle` hook observer onto `id` for mount, activate, freeze, resume, unmount, and destroy dispatch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target scene node handle.
    /// - `Rc<dyn Lifecycle>` - Shared lifecycle hook observer.
    pub fn attach_lifecycle(&mut self, id: NodeId, hook: Rc<dyn Lifecycle>) {
        let attached: bool = if let Some(node) = self.get_node_mut(id) {
            node.add_lifecycle(hook);
            true
        } else {
            false
        };
        if attached {
            if let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
                let add_flags: u16 = NODE_FLAG_HAS_EXTRAS + NODE_FLAG_HAS_LIFECYCLE;
                let next_flags: u16 = meta.get_flags() | add_flags;
                let _: &mut NodeMeta = meta.set_flags(next_flags);
            }
            let next_lc: usize = self.get_live_lifecycle_count().saturating_add(1);
            self.set_live_lifecycle_count(next_lc);
        }
    }

    /// Collects all `(NodeId, Rc<dyn Lifecycle>)` observers in the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Subtree root handle.
    ///
    /// # Returns
    ///
    /// - `Vec<(NodeId, Rc<dyn Lifecycle>)>` - Ordered observers in pre-order traversal.
    #[must_use]
    pub fn collect_subtree_lifecycles(&self, root: NodeId) -> Vec<(NodeId, Rc<dyn Lifecycle>)> {
        if self.get_live_lifecycle_count() == 0 {
            return Vec::new();
        }
        let mut out: Vec<(NodeId, Rc<dyn Lifecycle>)> = Vec::new();
        let mut stack: Vec<NodeId> = vec![root];
        while let Some(current) = stack.pop() {
            let idx: usize = current.as_usize();
            let Some(meta) = self.get_meta().get(idx) else {
                continue;
            };
            if (meta.get_flags() & NODE_FLAG_ALIVE) == 0
                || meta.get_generation() != current.get_generation()
            {
                continue;
            }
            if (meta.get_flags() & NODE_FLAG_HAS_LIFECYCLE) != 0 {
                for hook in self.get_nodes()[idx].lifecycle_observers().into_iter() {
                    out.push((current, hook));
                }
            }
            for child in self.children_iter(current).rev() {
                stack.push(child);
            }
        }
        out
    }

    /// Collects all `Lifecycle` observers attached to visible (`Display != None`) nodes across the entire tree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `Vec<(NodeId, Rc<dyn Lifecycle>)>` - Visible `(node, lifecycle)` observer pairs in pre-order.
    #[must_use]
    pub fn collect_visible_lifecycles(&self) -> Vec<(NodeId, Rc<dyn Lifecycle>)> {
        if self.get_live_lifecycle_count() == 0 {
            return Vec::new();
        }
        let mut out: Vec<(NodeId, Rc<dyn Lifecycle>)> = Vec::new();
        let mut stack: Vec<NodeId> = vec![self.get_root()];
        while let Some(current) = stack.pop() {
            if let Some(node) = self.get_node(current) {
                if node.layout_ref().get_display() == Display::None {
                    continue;
                }
                if (self.get_meta()[current.as_usize()].get_flags() & NODE_FLAG_HAS_LIFECYCLE) != 0
                {
                    for hook in node.lifecycle_observers().into_iter() {
                        out.push((current, hook));
                    }
                }
                for child in self.children_iter(current).rev() {
                    stack.push(child);
                }
            }
        }
        out
    }

    /// Collects all opaque owner tags attached to nodes within the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Subtree root handle.
    ///
    /// # Returns
    ///
    /// - `Vec<u64>` - Owner tags discovered within `root`.
    #[must_use]
    pub fn collect_subtree_owner_tags(&self, root: NodeId) -> Vec<u64> {
        let mut out: Vec<u64> = Vec::new();
        let mut stack: Vec<NodeId> = vec![root];
        while let Some(current) = stack.pop() {
            let idx: usize = current.as_usize();
            let Some(meta) = self.get_meta().get(idx) else {
                continue;
            };
            if (meta.get_flags() & NODE_FLAG_ALIVE) == 0
                || meta.get_generation() != current.get_generation()
            {
                continue;
            }
            if (meta.get_flags() & NODE_FLAG_HAS_CLEANUP) != 0
                && let Some(tag) = self.get_nodes()[idx].owner_tag()
            {
                out.push(tag);
            }
            for child in self.children_iter(current).rev() {
                stack.push(child);
            }
        }
        out
    }

    /// Cancels any active paint/transform transitions targeting nodes within the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Subtree root handle.
    pub fn cancel_subtree_transitions(&mut self, root: NodeId) {
        if self.get_transitions().is_empty() {
            return;
        }
        let Self {
            transitions,
            meta,
            topology,
            ..
        }: &mut Self = self;
        transitions.retain(|transform_val: &NodeTransition| {
            !Self::is_in_subtree_arena(transform_val.get_node(), root, meta, topology)
        });
    }

    /// Cancels only active transitions targeting the single node `node_id` without disturbing descendant animation timelines.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    pub fn cancel_node_transitions(&mut self, node_id: NodeId) {
        if self.get_transitions().is_empty() {
            return;
        }
        self.get_mut_transitions()
            .retain(|transform_val: &NodeTransition| transform_val.get_node() != node_id);
    }

    /// Attaches an imperative cleanup closure to `id` so it automatically executes when `id` is disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - One-shot cleanup callback.
    pub fn attach_cleanup<CallbackFn>(&mut self, id: NodeId, cleanup: CallbackFn)
    where
        CallbackFn: FnOnce() + 'static,
    {
        self.attach_boxed_cleanup(id, Box::new(cleanup));
    }

    /// Attaches a boxed imperative cleanup callback to `id` so it executes when `id` is disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `Box<dyn FnOnce()>` - Boxed cleanup callback.
    pub fn attach_boxed_cleanup(&mut self, id: NodeId, cleanup: Box<dyn FnOnce()>) {
        let attached: bool = if let Some(node) = self.get_node_mut(id) {
            node.add_boxed_cleanup(cleanup);
            true
        } else {
            false
        };
        if attached && let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
            let add_flags: u16 = NODE_FLAG_HAS_EXTRAS + NODE_FLAG_HAS_CLEANUP;
            let next_flags: u16 = meta.get_flags() | add_flags;
            let _: &mut NodeMeta = meta.set_flags(next_flags);
        }
    }

    /// Associates or clears an opaque owner tag on live node `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target node handle.
    /// - `Option<u64>` - Opaque owner tag or `None` to clear.
    pub fn set_owner_tag(&mut self, id: NodeId, tag: Option<u64>) {
        let updated_flags: Option<u16> = if let Some(node) = self.get_node_mut(id) {
            let _: &mut SceneNode = node.set_owner_tag(tag);
            Some(node.get_node_flags())
        } else {
            None
        };
        if let Some(node_flags) = updated_flags
            && let Some(meta) = self.get_mut_meta().get_mut(id.as_usize())
        {
            let clear_bits: u16 = NODE_FLAG_HAS_EXTRAS + NODE_FLAG_HAS_CLEANUP;
            let next_flags: u16 = (meta.get_flags() & !clear_bits) | (node_flags & clear_bits);
            let _: &mut NodeMeta = meta.set_flags(next_flags);
        }
    }

    /// Returns the optional opaque owner tag attached to live node `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Attached owner tag if present.
    #[must_use]
    pub fn owner_tag(&self, id: NodeId) -> Option<u64> {
        self.get_node(id).and_then(SceneNode::owner_tag)
    }

    /// Returns the monotonic per-node paint invalidation epoch for `id` in O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `u32` - Wrapping monotonic paint epoch incremented on every paint/layout/content invalidation.
    #[must_use]
    #[inline(always)]
    pub(crate) fn node_paint_epoch(&self, id: NodeId) -> u32 {
        self.get_paint_epochs()
            .get(id.as_usize())
            .copied()
            .unwrap_or(0)
    }

    /// Increments the monotonic mutation epoch of `arena_index` when layout or visual state changes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Dense arena slot index of the modified node.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn bump_node_mutation_epoch(&mut self, arena_index: usize) {
        if let Some(epoch) = self.get_mut_node_mutation_epochs().get_mut(arena_index) {
            *epoch = epoch.wrapping_add(1);
        }
    }

    /// Increments `serial_layout_epoch` after a serial layout pass computes nodes or clears dirty layout flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn bump_serial_layout_epoch(&mut self) {
        let next_epoch: u64 = self.get_serial_layout_epoch().wrapping_add(1);
        self.set_serial_layout_epoch(next_epoch);
    }

    /// Returns `true` when the root node currently carries any layout-pass dirty flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the root node requires a layout pass.
    #[must_use]
    #[inline(always)]
    pub(crate) fn root_has_layout_dirty(&self) -> bool {
        let root_id: NodeId = self.get_root();
        self.get_node(root_id).is_some_and(|root_node: &SceneNode| {
            root_node.get_dirty().intersects(DIRTY_LAYOUT_PASS_MASK)
        })
    }

    /// Clears `dirty_paint_nodes` while resetting `NODE_FLAG_IN_DIRTY_PAINT_QUEUE` on every queued slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    fn clear_dirty_paint_queue(&mut self) {
        let Self {
            dirty_paint_nodes,
            meta,
            ..
        } = self;
        for nid in dirty_paint_nodes.drain(..) {
            if let Some(slot_meta) = meta.get_mut(nid.as_usize()) {
                let next_flags: u16 = slot_meta.get_flags() & !NODE_FLAG_IN_DIRTY_PAINT_QUEUE;
                let _: &mut NodeMeta = slot_meta.set_flags(next_flags);
            }
        }
    }

    /// Marks `id` with `mask` and propagates subtree dirty bits to ancestors in O(depth), early-breaking on already-dirty dense metadata.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mutated node handle.
    /// - `u16` - Dirty flag bits to set.
    pub fn mark_dirty(&mut self, id: NodeId, mask: u16) {
        self.mark_dirty_inner(id, mask, true, true);
    }

    /// Marks `id` with non-layout dirty bits `mask`, bypassing style-signature hashing and layout registry scans.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mutated node handle.
    /// - `u16` - Paint, scroll, or composite dirty flag bits.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn mark_dirty_paint_only(&mut self, id: NodeId, mask: u16) {
        self.mark_dirty_inner(id, mask, false, false);
    }

    /// Internal dirty-flag propagator with opt-in style signature diffing and registry synchronization.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mutated node handle.
    /// - `u16` - Dirty flag bits to set.
    /// - `bool` - When `true`, recomputes `compute_style_sigs` to detect direct `get_node_mut` style edits.
    /// - `bool` - When `true`, synchronizes portal/scroll/nonzero-z registries if `DIRTY_LAYOUT` is set.
    fn mark_dirty_inner(
        &mut self,
        id: NodeId,
        mut mask: u16,
        check_style_sigs: bool,
        check_registries: bool,
    ) {
        let node_idx: usize = id.as_usize();
        if check_style_sigs
            && let Some(cur_sigs) = self
                .get_node(id)
                .map(|node: &SceneNode| compute_style_sigs(node.style_ref()))
            && let Some(slot_sigs) = self.get_mut_style_sigs().get_mut(node_idx)
        {
            let prev_sigs: (u64, u64) = *slot_sigs;
            if cur_sigs != prev_sigs {
                *slot_sigs = cur_sigs;
                if cur_sigs.0 != prev_sigs.0 {
                    mask |= DIRTY_LAYOUT | DIRTY_PAINT;
                }
                if cur_sigs.1 != prev_sigs.1 {
                    mask |= DIRTY_TEXT | DIRTY_LAYOUT;
                    mask |= DIRTY_PAINT;
                }
            }
        }
        let check_layout_registries: bool = check_registries && (mask & DIRTY_LAYOUT) != 0;
        let (mut parent_opt, portal_state, scroll_state, nonzero_z_state): (
            Option<NodeId>,
            Option<bool>,
            Option<bool>,
            Option<bool>,
        ) = match self.get_node_mut(id) {
            Some(node) => {
                node.get_mut_dirty().insert(mask);
                let (portal_opt, scroll_opt, nz_z_opt): (Option<bool>, Option<bool>, Option<bool>) =
                    if check_layout_registries {
                        let is_portal: bool = matches!(node.get_kind(), NodeKind::Portal)
                            || node.layout_ref().get_position() == Position::Fixed;
                        let is_scroll: bool = matches!(node.get_kind(), NodeKind::ScrollView)
                            || node.layout_ref().get_overflow() == Overflow::Scroll;
                        let has_nz_z: bool = node.layout_ref().effective_z_index() != 0;
                        (Some(is_portal), Some(is_scroll), Some(has_nz_z))
                    } else {
                        (None, None, None)
                    };
                (node.parent_id(), portal_opt, scroll_opt, nz_z_opt)
            }
            None => return,
        };
        if (mask & (DIRTY_PAINT | DIRTY_FULL_DAMAGE_MASK)) != 0
            && let Some(epoch) = self.get_mut_paint_epochs().get_mut(node_idx)
        {
            *epoch = epoch.wrapping_add(1);
        }
        if mask != DIRTY_NONE {
            self.bump_subtree_paint_epoch_at(node_idx);
            self.bump_node_mutation_epoch(node_idx);
        }
        let prev_meta_flags: u16 = if let Some(meta) = self.get_mut_meta().get_mut(node_idx) {
            let next_dirty: u16 = meta.get_dirty() | mask;
            let _: &mut NodeMeta = meta.set_dirty(next_dirty);
            meta.get_flags()
        } else {
            0
        };
        if let Some(is_portal) = portal_state {
            let was_portal: bool = (prev_meta_flags & NODE_FLAG_IS_PORTAL) != 0;
            if is_portal != was_portal {
                self.sync_portal_registration(id, is_portal);
            }
        }
        if let Some(is_scroll) = scroll_state {
            let was_scroll: bool = (prev_meta_flags & NODE_FLAG_IS_SCROLL_CONTAINER) != 0;
            if is_scroll != was_scroll {
                self.sync_scroll_registration(id, is_scroll);
            }
        }
        if let Some(has_nz_z) = nonzero_z_state
            && let Some(parent_id) = parent_opt
        {
            let parent_idx: usize = parent_id.as_usize();
            if has_nz_z {
                if let Some(meta) = self.get_mut_meta().get_mut(parent_idx) {
                    let next_flags: u16 = meta.get_flags() | NODE_FLAG_HAS_NONZERO_Z_CHILD;
                    let _: &mut NodeMeta = meta.set_flags(next_flags);
                }
            } else if self.has_nonzero_z_child(parent_id) {
                self.recompute_nonzero_z_child(parent_idx);
            }
        }
        if (mask & DIRTY_FULL_DAMAGE_MASK) != 0 {
            self.set_layout_damage_pending(true);
            self.set_layout_invalidations(self.get_layout_invalidations().saturating_add(1));
            self.enqueue_dirty_layout_node(id, prev_meta_flags);
        } else if mask != DIRTY_NONE {
            let next_paint_only: u64 = self.get_paint_only_revision().wrapping_add(1);
            let _: &mut Self = self.set_paint_only_revision(next_paint_only);
        }
        let visual_mask: u16 = DIRTY_PAINT + DIRTY_SCROLL + DIRTY_COMPOSITE;
        if !self.get_full_damage_pending()
            && (mask & visual_mask) != 0
            && (prev_meta_flags & NODE_FLAG_IN_DIRTY_PAINT_QUEUE) == 0
        {
            if self.get_dirty_paint_nodes().len() >= DIRTY_PAINT_FULL_THRESHOLD {
                self.set_full_damage_pending(true);
                self.set_full_damage_overflow(true);
                self.clear_dirty_paint_queue();
            } else {
                self.get_mut_dirty_paint_nodes().push(id);
                if let Some(meta) = self.get_mut_meta().get_mut(node_idx) {
                    let next_flags: u16 = meta.get_flags() | NODE_FLAG_IN_DIRTY_PAINT_QUEUE;
                    let _: &mut NodeMeta = meta.set_flags(next_flags);
                }
            }
        }
        let mut ancestor_mask: u16 = DIRTY_NONE;
        if (mask & DIRTY_ANCESTOR_LAYOUT_TRIGGER) != 0 {
            ancestor_mask |= DIRTY_SUBTREE_LAYOUT;
        }
        if (mask & DIRTY_ANCESTOR_PAINT_TRIGGER) != 0 {
            ancestor_mask |= DIRTY_SUBTREE_PAINT;
        }
        if (mask & DIRTY_ANCESTOR_COMPOSITE_TRIGGER) != 0 {
            ancestor_mask |= DIRTY_SUBTREE_COMPOSITE;
        }
        if ancestor_mask != DIRTY_NONE {
            let root_has_mask: bool = {
                let root_id: NodeId = self.get_root();
                self.get_meta()
                    .get(root_id.as_usize())
                    .map(|root_meta: &NodeMeta| {
                        root_meta.get_generation() == root_id.get_generation()
                            && (root_meta.get_dirty() & ancestor_mask) == ancestor_mask
                    })
                    .unwrap_or(true)
            };
            let can_early_break: bool = root_has_mask && !self.get_has_stale_hidden_dirty();
            while let Some(ancestor_id) = parent_opt {
                let ancestor_idx: usize = ancestor_id.as_usize();
                if can_early_break
                    && let Some(meta) = self.get_meta().get(ancestor_idx)
                    && meta.get_generation() == ancestor_id.get_generation()
                    && (meta.get_dirty() & ancestor_mask) == ancestor_mask
                {
                    break;
                }
                if let Some(ancestor) = self.get_node_mut(ancestor_id) {
                    let already: bool =
                        (ancestor.get_dirty().get_bits() & ancestor_mask) == ancestor_mask;
                    ancestor.get_mut_dirty().insert(ancestor_mask);
                    parent_opt = ancestor.parent_id();
                    if let Some(meta) = self.get_mut_meta().get_mut(ancestor_idx) {
                        let next_dirty: u16 = meta.get_dirty() | ancestor_mask;
                        let _: &mut NodeMeta = meta.set_dirty(next_dirty);
                    }
                    if already && can_early_break {
                        break;
                    }
                } else {
                    break;
                }
            }
        }
        let next_rev: u64 = self.get_revision().wrapping_add(1);
        self.set_revision(next_rev);
        notify_frame_needed();
    }

    /// Returns the monotonic subtree paint epoch for `id` in O(1) for clean-subtree `PaintFragmentCache` validation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target container handle.
    ///
    /// # Returns
    ///
    /// - `u64` - Current monotonic subtree epoch (`0` if out of bounds).
    #[must_use]
    #[inline(always)]
    pub(crate) fn subtree_paint_epoch(&self, id: NodeId) -> u64 {
        let Self {
            subtree_paint_epochs,
            ..
        } = self;
        subtree_paint_epochs
            .get(id.as_usize())
            .copied()
            .unwrap_or(0)
    }

    /// Bumps the monotonic `subtree_paint_epochs` stamp for `node_idx` and all ancestors in amortized O(1).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Starting node arena index.
    #[inline]
    pub(crate) fn bump_subtree_paint_epoch_at(&mut self, node_idx: usize) {
        let Self {
            subtree_paint_epochs,
            subtree_paint_clock,
            topology,
            ..
        } = self;
        let stamp: u64 = subtree_paint_clock.wrapping_add(1).max(1);
        *subtree_paint_clock = stamp;
        let mut cur: u32 = node_idx as u32;
        let limit: usize = subtree_paint_epochs.len();
        let mut steps: usize = 0;
        while cur != NODE_INDEX_NONE && (cur as usize) < limit && steps <= limit {
            let ci: usize = cur as usize;
            if subtree_paint_epochs[ci] == stamp {
                break;
            }
            subtree_paint_epochs[ci] = stamp;
            cur = topology[ci].get_parent();
            steps += 1;
        }
    }

    /// Returns `true` when `id` and every ancestor up to the root are alive, attached, non-`Display::None`, and visibly opaque.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node is visibly rendered in the scene.
    #[must_use]
    pub fn is_node_visible(&self, id: NodeId) -> bool {
        let root: NodeId = self.get_root();
        let mut cursor: Option<NodeId> = Some(id);
        while let Some(cur) = cursor {
            let Some(node) = self.get_node(cur) else {
                return false;
            };
            let style: &Style = node.style_ref();
            if style.get_layout().get_display() == Display::None
                || style.get_paint().get_opacity() <= 0.001
            {
                return false;
            }
            if cur == root {
                return true;
            }
            cursor = node.parent_id();
        }
        false
    }

    /// Returns `true` when `id` and every ancestor up to the root are alive, attached, and non-`Display::None` (ignoring transient zero opacity during fade-in transitions).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node is structurally mounted and displayed in the scene.
    #[must_use]
    pub fn is_node_structurally_visible(&self, id: NodeId) -> bool {
        let root: NodeId = self.get_root();
        let mut cursor: Option<NodeId> = Some(id);
        while let Some(cur) = cursor {
            let Some(node) = self.get_node(cur) else {
                return false;
            };
            if node.style_ref().get_layout().get_display() == Display::None {
                return false;
            }
            if cur == root {
                return true;
            }
            cursor = node.parent_id();
        }
        false
    }

    /// Returns `true` when `id` and every ancestor up to the scene root are alive, visible, and accept pointer events (`PointerEvents != None`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node can actively participate in pointer and scroll interaction.
    #[must_use]
    pub fn is_node_interactive(&self, id: NodeId) -> bool {
        let root: NodeId = self.get_root();
        let mut cursor: Option<NodeId> = Some(id);
        while let Some(cur) = cursor {
            let Some(node) = self.get_node(cur) else {
                return false;
            };
            let style: &Style = node.style_ref();
            if style.get_layout().get_display() == Display::None
                || style.get_paint().get_opacity() <= 0.001
                || style.get_paint().get_pointer_events() == PointerEvents::None
            {
                return false;
            }
            if cur == root {
                return true;
            }
            cursor = node.parent_id();
        }
        false
    }

    /// Collects the tight physical damage region from dirty paint/scroll nodes in O(dirty) and clears paint dirty flags.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `f32` - Active display scale factor.
    ///
    /// # Returns
    ///
    /// - `DamageRegion` - Minimal damaged region, full damage on structural/layout change, or clean when idle.
    pub fn collect_paint_damage(&mut self, scale: f32) -> DamageRegion {
        let (damage, _): (DamageRegion, bool) = self.collect_surgical_paint_damage(scale, false);
        damage
    }

    /// Collects tight physical paint/scroll/removed-node damage while optionally deferring layout bounds diffing to `LayoutEngine`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `f32` - Active display scale factor.
    /// - `bool` - When `true`, allows surgical pre/post-layout damage diffing instead of promoting all layout mutations to full redraw.
    ///
    /// # Returns
    ///
    /// - `(DamageRegion, bool)` - Collected damage region and whether a layout pass is still pending.
    pub(crate) fn collect_surgical_paint_damage(
        &mut self,
        scale: f32,
        allow_partial_layout: bool,
    ) -> (DamageRegion, bool) {
        let clear_mask: u16 = DIRTY_PAINT_CLEAR_MASK;
        let layout_pending: bool = self.get_layout_damage_pending();
        let no_paint_nodes: bool = self.get_dirty_paint_nodes().is_empty();
        let no_extra: bool = self.get_extra_logical_damage().is_empty();
        if !self.get_full_damage_pending() && !layout_pending && no_paint_nodes && no_extra {
            self.set_created_since_damage(0);
            self.set_last_collect_composite_only(false);
            return (DamageRegion::default(), false);
        }
        let mut full: bool =
            self.get_full_damage_pending() || (!allow_partial_layout && layout_pending);
        let mut saw_paint_or_layout: bool = layout_pending;
        let mut saw_composite_or_scroll: bool = false;
        let mut region: DamageRegion = DamageRegion::default();
        if !full {
            let extra_len: usize = self.get_extra_logical_damage().len();
            for item_index in 0..extra_len {
                let logical_rect: Rect = self.get_extra_logical_damage()[item_index];
                if logical_rect.get_width() > 0.0 && logical_rect.get_height() > 0.0 {
                    region.add_rect(Self::scale_logical_to_phys_rect(logical_rect, scale));
                }
            }
            let dirty_len: usize = self.get_dirty_paint_nodes().len();
            let visual_mask: u16 = DIRTY_PAINT + DIRTY_SCROLL + DIRTY_COMPOSITE;
            for outer_index in 0..dirty_len {
                let nid: NodeId = self.get_dirty_paint_nodes()[outer_index];
                let Some(node) = self.get_node(nid) else {
                    continue;
                };
                let bits: u16 = node.get_dirty().get_bits();
                let has_layout_bits: bool = (bits & DIRTY_LAYOUT_PASS_MASK) != 0;
                if (bits & (DIRTY_PAINT | DIRTY_LAYOUT_PASS_MASK)) != 0 {
                    saw_paint_or_layout = true;
                }
                if (bits & (DIRTY_COMPOSITE | DIRTY_SCROLL)) != 0 {
                    saw_composite_or_scroll = true;
                }
                if !allow_partial_layout && (bits & DIRTY_FULL_DAMAGE_MASK) != 0 {
                    full = true;
                    break;
                }
                if (bits & DIRTY_SCROLL) != 0 && has_layout_bits {
                    full = true;
                    break;
                }
                if (bits & visual_mask) == 0 {
                    continue;
                }
                let raw_bounds: Rect = node.get_layout_box().get_bounds();
                if raw_bounds.get_width() > 0.0 && raw_bounds.get_height() > 0.0 {
                    match self.node_conservative_logical_rect(nid) {
                        Some(logical_rect) => {
                            region.add_rect(Self::scale_logical_to_phys_rect(logical_rect, scale));
                        }
                        None => {
                            full = true;
                            break;
                        }
                    }
                } else if (bits & (DIRTY_PAINT | DIRTY_COMPOSITE)) != 0
                    && !has_layout_bits
                    && node.style_ref().layout_ref().get_display() != Display::None
                {
                    full = true;
                    break;
                }
            }
        }
        self.set_last_collect_composite_only(
            !full && !layout_pending && !saw_paint_or_layout && saw_composite_or_scroll,
        );
        self.set_layout_damage_pending(false);
        self.set_created_since_damage(0);
        self.get_mut_extra_logical_damage().clear();
        if !full {
            self.clear_tracked_dirty_paint_nodes(clear_mask);
            return (region, layout_pending);
        }
        let needs_arena_scan: bool =
            self.get_full_damage_pending() || self.get_full_damage_overflow();
        self.set_full_damage_pending(false);
        if !needs_arena_scan {
            self.clear_tracked_dirty_paint_nodes(clear_mask);
            return (DamageRegion::full(), layout_pending);
        }
        self.clear_dirty_paint_queue();
        let node_count: usize = self.get_nodes().len();
        for idx in 0..node_count {
            let should_clear: bool = {
                let node: &SceneNode = &self.get_nodes()[idx];
                node.get_alive() && (node.get_dirty().get_bits() & clear_mask) != 0
            };
            if should_clear {
                self.get_mut_nodes()[idx].get_mut_dirty().remove(clear_mask);
                if let Some(meta) = self.get_mut_meta().get_mut(idx) {
                    let next_dirty: u16 = meta.get_dirty() & !clear_mask;
                    let _: &mut NodeMeta = meta.set_dirty(next_dirty);
                }
            }
        }
        (DamageRegion::full(), layout_pending)
    }

    /// Clears paint/composite dirty flags strictly on tracked dirty-paint queue entries and their dirty ancestor chains in O(dirty) time.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `u16` - Bitmask of node dirty flags to remove.
    fn clear_tracked_dirty_paint_nodes(&mut self, clear_mask: u16) {
        let dirty_len: usize = self.get_dirty_paint_nodes().len();
        let ancestor_clear: u16 = DIRTY_SUBTREE_PAINT | DIRTY_SUBTREE_COMPOSITE;
        for step_index in 0..dirty_len {
            let nid: NodeId = self.get_dirty_paint_nodes()[step_index];
            let (alive_match, mut parent_opt): (bool, Option<NodeId>) = match self.get_node_mut(nid)
            {
                Some(node) => {
                    node.get_mut_dirty().remove(clear_mask);
                    (true, node.parent_id())
                }
                None => (false, None),
            };
            if alive_match
                && let Some(meta) = self.get_mut_meta().get_mut(nid.get_index() as usize)
                && meta.get_generation() == nid.get_generation()
            {
                let next_dirty: u16 = meta.get_dirty() & !clear_mask;
                let next_flags: u16 = meta.get_flags() & !NODE_FLAG_IN_DIRTY_PAINT_QUEUE;
                let _: &mut NodeMeta = meta.set_dirty(next_dirty).set_flags(next_flags);
            }
            while let Some(ancestor_id) = parent_opt {
                let ancestor_idx: usize = ancestor_id.get_index() as usize;
                if let Some(ancestor) = self.get_node_mut(ancestor_id) {
                    if (ancestor.get_dirty().get_bits() & ancestor_clear) == 0 {
                        break;
                    }
                    ancestor.get_mut_dirty().remove(ancestor_clear);
                    parent_opt = ancestor.parent_id();
                } else {
                    break;
                }
                if let Some(meta) = self.get_mut_meta().get_mut(ancestor_idx) {
                    let next_dirty: u16 = meta.get_dirty() & !ancestor_clear;
                    let _: &mut NodeMeta = meta.set_dirty(next_dirty);
                }
            }
        }
        self.get_mut_dirty_paint_nodes().clear();
    }

    /// Consumes and returns whether the most recent dirty-paint accumulation overflowed `DIRTY_PAINT_FULL_THRESHOLD`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if dirty paint nodes overflowed into full damage.
    pub(crate) fn take_full_damage_overflow(&mut self) -> bool {
        let was_overflow: bool = self.get_full_damage_overflow();
        self.set_full_damage_overflow(false);
        was_overflow
    }

    /// Recursively detaches and recycles `id`, returning all attached cleanups and `Lifecycle` observers for borrow-safe finalization.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Subtree root handle to dispose.
    ///
    /// # Returns
    ///
    /// - `DisposedSubtreePayload` - Collected cleanups and lifecycle observers to finalize outside any borrow.
    pub fn dispose_subtree_collect(&mut self, id: NodeId) -> DisposedSubtreePayload {
        let mut cleanups: Vec<Box<dyn FnOnce()>> = Vec::new();
        let mut observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = Vec::new();
        let mut owner_tags: Vec<u64> = Vec::new();
        self.dispose_subtree_collect_into(id, &mut cleanups, &mut observers, &mut owner_tags);
        (cleanups, observers, owner_tags)
    }

    /// Recursively detaches and recycles `id`, appending attached cleanups, `Lifecycle` observers, and owner scope tags into caller buffers while reusing `dispose_stack_scratch`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Subtree root handle to dispose.
    /// - `&mut Vec<Box<dyn FnOnce()>>` - Destination buffer receiving attached disposal cleanups.
    /// - `&mut Vec<(NodeId, Rc<dyn Lifecycle>)>` - Destination buffer receiving lifecycle observers.
    /// - `&mut Vec<u64>` - Destination buffer receiving raw owner scope tags.
    pub(crate) fn dispose_subtree_collect_into(
        &mut self,
        id: NodeId,
        cleanups: &mut Vec<Box<dyn FnOnce()>>,
        observers: &mut Vec<(NodeId, Rc<dyn Lifecycle>)>,
        owner_tags: &mut Vec<u64>,
    ) {
        if id == self.get_root() || self.get_node(id).is_none() {
            return;
        }
        self.record_subtree_logical_damage(id);
        self.cancel_subtree_transitions(id);
        self.clear_subtree_hover(id);
        let root_parent: u32 = self.get_topology()[id.as_usize()].get_parent();
        if root_parent != NODE_INDEX_NONE {
            self.unlink_child_at(root_parent as usize, id.as_usize());
        }
        let mut stack: Vec<NodeId> = {
            let Self {
                dispose_stack_scratch,
                ..
            } = self;
            take(dispose_stack_scratch)
        };
        stack.clear();
        stack.push(id);
        while let Some(current) = stack.pop() {
            let cur_idx: usize = current.as_usize();
            let mut next_child: u32 = self.get_topology()[cur_idx].get_first_child();
            let mut removed_lifecycles: usize = 0;
            let (was_alive, prev_flags): (bool, u16) = match self.get_node_mut(current) {
                Some(node) => {
                    node.set_alive(false);
                    node.set_kind(NodeKind::View);
                    if node.has_extras() {
                        if let Some(tag) = node.owner_tag() {
                            owner_tags.push(tag);
                        }
                        cleanups.extend(node.take_cleanups());
                        let drained: Vec<Rc<dyn Lifecycle>> = node.take_lifecycles();
                        removed_lifecycles = drained.len();
                        for hook in drained.into_iter() {
                            observers.push((current, hook));
                        }
                        node.clear_extras();
                    }
                    node.set_parent(None);
                    let next_gen: u32 = node.get_generation().wrapping_add(1).max(1);
                    node.set_generation(next_gen);
                    (true, self.get_meta()[cur_idx].get_flags())
                }
                None => (false, 0),
            };
            if !was_alive {
                continue;
            }
            while next_child != NODE_INDEX_NONE {
                let ci: usize = next_child as usize;
                let sibling: u32 = self.get_topology()[ci].get_next_sibling();
                let child_gen: u32 = self.get_meta()[ci].get_generation();
                stack.push(NodeId::new(next_child, child_gen));
                next_child = sibling;
            }
            let next_gen: u32 = self.get_nodes()[cur_idx].get_generation();
            self.get_mut_meta()[cur_idx] = NodeMeta::new(next_gen, 0, DIRTY_NONE);
            self.get_mut_topology()[cur_idx] = NodeTopology::default();
            let prev_effect_id: u32 = self.get_compact_paints()[cur_idx].get_effect_id();
            if prev_effect_id != EFFECT_ID_NONE {
                self.get_mut_effect_table().remove(prev_effect_id);
                let _: &mut CompactPaintStyle =
                    self.get_mut_compact_paints()[cur_idx].set_effect_id(EFFECT_ID_NONE);
            }
            let next_live: usize = self.get_live_count().saturating_sub(1);
            self.set_live_count(next_live);
            if removed_lifecycles > 0 {
                let next_lc: usize = self
                    .get_live_lifecycle_count()
                    .saturating_sub(removed_lifecycles);
                self.set_live_lifecycle_count(next_lc);
            }
            if (prev_flags & NODE_FLAG_IS_PORTAL) != 0 && !self.portal_nodes().is_empty() {
                self.sync_portal_registration(current, false);
            }
            if (prev_flags & NODE_FLAG_IS_SCROLL_CONTAINER) != 0 && !self.scroll_nodes().is_empty()
            {
                self.sync_scroll_registration(current, false);
            }
            if !self.get_backdrop_blur_nodes().is_empty() {
                self.get_mut_backdrop_blur_nodes()
                    .retain(|entry: &(NodeId, f32)| entry.0 != current);
            }
            {
                let Self {
                    error_boundaries, ..
                } = self;
                if !error_boundaries.is_empty()
                    && let Some(removed_tripper) = error_boundaries.remove(&current)
                {
                    removed_tripper.mark_disposed();
                }
            }
            if self.active_webview_node() == Some(current) {
                self.set_active_webview_node(None);
                let _: bool = close_webview_sheet_bridge();
            }
            if let Some((lifted_id, _)) = {
                let Self {
                    keyboard_lifted_overlay,
                    ..
                } = self;
                *keyboard_lifted_overlay
            } && lifted_id == current
            {
                let Self {
                    keyboard_lifted_overlay,
                    ..
                } = self;
                *keyboard_lifted_overlay = None;
            }
            if self.get_focus().focused_node() == Some(current) {
                self.get_mut_focus().set_focused(None);
            }
            if self.get_focus().hovered_node() == Some(current) {
                self.get_mut_focus().set_hovered(None);
            }
            if self.get_focus().pressed_node() == Some(current) {
                self.get_mut_focus().set_pressed(None);
            }
            let sel_hits_current: bool =
                self.text_selection().is_some_and(|sel: SelectionState| {
                    sel.get_anchor_node() == current || sel.get_focus_node() == current
                }) || self
                    .text_selection_spans_ref()
                    .iter()
                    .any(|&(nid, _, _): &(NodeId, usize, usize)| nid == current);
            if sel_hits_current {
                self.set_text_selection(None);
            }
            {
                let Self {
                    subtree_bounds,
                    subtree_bounds_gen,
                    spatial_indices,
                    ..
                } = self;
                if let Some(sb) = subtree_bounds.get_mut(cur_idx) {
                    *sb = Rect::default();
                }
                if let Some(sg) = subtree_bounds_gen.get_mut(cur_idx) {
                    *sg = 0;
                }
                if !spatial_indices.is_empty() {
                    let _: Option<SpatialChildIndex> = spatial_indices.remove(&current.get_index());
                }
            }
            self.get_mut_free_list().push(current.get_index());
        }
        stack.clear();
        {
            let Self {
                dispose_stack_scratch,
                ..
            } = self;
            *dispose_stack_scratch = stack;
        }
        if root_parent != NODE_INDEX_NONE {
            let Self {
                spatial_indices, ..
            } = self;
            if !spatial_indices.is_empty() {
                let _: Option<SpatialChildIndex> = spatial_indices.remove(&root_parent);
            }
        }
        self.set_dirty_layout_overflow(true);
    }

    /// Resets the arena to an empty root node and detaches all owned payloads for borrow-safe `App::drop` teardown.
    ///
    /// # Returns
    ///
    /// - `SceneDropPayload` - Detached scopes, lifecycle observers, extras, interaction events, error boundaries, and WebView flag.
    pub(crate) fn clear_for_drop(&mut self) -> SceneDropPayload {
        let Self {
            nodes,
            meta,
            topology,
            compact_paints,
            effect_table,
            free_list,
            live_count,
            live_lifecycle_count,
            root,
            focus,
            revision,
            topology_revision,
            transitions,
            portal_nodes,
            scroll_nodes,
            dirty_paint_nodes,
            full_damage_pending,
            layout_damage_pending,
            full_damage_overflow,
            created_since_damage,
            extra_logical_damage,
            text_selection,
            text_selection_spans,
            touch_selection_active,
            touch_selection_dragging,
            touch_selection_input_node,
            touch_selection_pressed,
            backdrop_blur_nodes,
            theme_entries,
            paint_epochs,
            subtree_paint_epochs,
            node_mutation_epochs,
            style_sigs,
            has_stale_hidden_dirty,
            pending_scroll_into_view,
            active_webview_node,
            keyboard_avoidance_pending,
            keyboard_lifted_overlay,
            subtree_bounds,
            subtree_bounds_gen,
            spatial_indices,
            dirty_layout_nodes,
            dirty_layout_overflow,
            pending_interaction_events,
            error_boundaries,
            replace_keep_stamps,
            replace_keep_epoch,
            replace_old_scratch,
            dispose_stack_scratch,
            ..
        } = self;
        let mut payload: SceneDropPayload = SceneDropPayload::default();
        let root_idx: usize = root.as_usize();
        let root_gen: u32 = root.get_generation();
        for (idx, node) in nodes.iter_mut().enumerate() {
            if let Some(mut ext) = node.take_extras() {
                if let Some(tag) = ext.owner_tag.take() {
                    payload.owner_tags.push(tag);
                }
                if !ext.cleanups.is_empty() {
                    payload.cleanups.extend(take(&mut ext.cleanups));
                }
                if !ext.lifecycles.is_empty() {
                    let node_id: NodeId = NodeId::new(idx as u32, node.get_generation());
                    for hook in take(&mut ext.lifecycles).into_iter() {
                        payload.observers.push((node_id, hook));
                    }
                }
                payload.extras.push(*ext);
            }
            node.set_kind(NodeKind::View);
            node.set_parent(None);
            node.set_interaction(InteractionState::default());
            let is_root: bool = idx == root_idx;
            let next_gen: u32 = if is_root {
                root_gen
            } else {
                node.set_alive(false);
                let bumped: u32 = node.get_generation().wrapping_add(1).max(1);
                node.set_generation(bumped);
                bumped
            };
            let flags: u16 = if is_root { NODE_FLAG_ALIVE } else { 0 };
            let dirty: u16 = if is_root { DIRTY_ALL } else { DIRTY_NONE };
            meta[idx] = NodeMeta::new(next_gen, flags, dirty);
            topology[idx] = NodeTopology::default();
            let _: &mut CompactPaintStyle = compact_paints[idx].set_effect_id(EFFECT_ID_NONE);
            subtree_bounds[idx] = Rect::default();
            subtree_bounds_gen[idx] = 0;
        }
        let keep_len: usize = root_idx.saturating_add(1);
        nodes.truncate(keep_len);
        meta.truncate(keep_len);
        topology.truncate(keep_len);
        compact_paints.truncate(keep_len);
        paint_epochs.truncate(keep_len);
        subtree_paint_epochs.truncate(keep_len);
        node_mutation_epochs.truncate(keep_len);
        style_sigs.truncate(keep_len);
        subtree_bounds.truncate(keep_len);
        subtree_bounds_gen.truncate(keep_len);
        free_list.clear();
        for idx in 0..root_idx {
            free_list.push(idx as u32);
        }
        *effect_table = EffectTable::default();
        *live_count = 1;
        *live_lifecycle_count = 0;
        *focus = FocusManager::default();
        *revision = revision.wrapping_add(1);
        *topology_revision = topology_revision.wrapping_add(1);
        transitions.clear();
        portal_nodes.clear();
        scroll_nodes.clear();
        dirty_paint_nodes.clear();
        *full_damage_pending = true;
        *layout_damage_pending = true;
        *full_damage_overflow = false;
        *created_since_damage = 0;
        extra_logical_damage.clear();
        *text_selection = None;
        text_selection_spans.clear();
        *touch_selection_active = false;
        *touch_selection_dragging = false;
        *touch_selection_input_node = None;
        *touch_selection_pressed = None;
        backdrop_blur_nodes.clear();
        theme_entries.clear();
        *has_stale_hidden_dirty = false;
        pending_scroll_into_view.clear();
        payload.had_webview = active_webview_node.take().is_some();
        *keyboard_avoidance_pending = false;
        *keyboard_lifted_overlay = None;
        spatial_indices.clear();
        dirty_layout_nodes.clear();
        *dirty_layout_overflow = true;
        payload.interaction_events = take(pending_interaction_events);
        payload.error_boundaries = take(error_boundaries);
        replace_keep_stamps.clear();
        *replace_keep_epoch = 0;
        replace_old_scratch.clear();
        dispose_stack_scratch.clear();
        payload
    }

    /// Stores the computed conservative `subtree_bounds` for arena slot `idx` and generation `node_gen`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Node arena index.
    /// - `u32` - Live `NodeId::generation` matching `idx`.
    /// - `Rect` - Conservative subtree bounding box in unscrolled layout space.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn store_subtree_bounds(&mut self, idx: usize, node_gen: u32, bounds: Rect) {
        let Self {
            subtree_bounds,
            subtree_bounds_gen,
            ..
        } = self;
        if idx >= subtree_bounds.len() {
            let next_len: usize = idx + 1;
            subtree_bounds.resize(next_len, Rect::default());
            subtree_bounds_gen.resize(next_len, 0);
        }
        subtree_bounds[idx] = bounds;
        subtree_bounds_gen[idx] = node_gen;
    }

    /// Pre-sizes `subtree_bounds` and `subtree_bounds_gen` to at least `arena_len` and returns raw mutable slice pointers for parallel writeback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `usize` - Minimum arena slot length to guarantee.
    ///
    /// # Returns
    ///
    /// - `(*mut Rect, *mut u32, usize)` - Raw `(subtree_bounds_ptr, subtree_bounds_gen_ptr, len)` tuple.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn prepare_parallel_subtree_bounds(
        &mut self,
        arena_len: usize,
    ) -> (*mut Rect, *mut u32, usize) {
        let Self {
            subtree_bounds,
            subtree_bounds_gen,
            ..
        } = self;
        if subtree_bounds.len() < arena_len {
            subtree_bounds.resize(arena_len, Rect::default());
        }
        if subtree_bounds_gen.len() < arena_len {
            subtree_bounds_gen.resize(arena_len, 0);
        }
        let len: usize = subtree_bounds.len().min(subtree_bounds_gen.len());
        (
            subtree_bounds.as_mut_ptr(),
            subtree_bounds_gen.as_mut_ptr(),
            len,
        )
    }

    /// Reads the cached `SceneTree`-owned `subtree_bounds` for `id`, valid across paint and scroll mutations.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Cached conservative subtree bounds in unscrolled layout space when valid.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn subtree_bounds_for(&self, id: NodeId) -> Option<Rect> {
        let idx: usize = id.as_usize();
        let Self {
            subtree_bounds,
            subtree_bounds_gen,
            ..
        } = self;
        if idx < subtree_bounds_gen.len()
            && subtree_bounds_gen[idx] != 0
            && subtree_bounds_gen[idx] == id.get_generation()
        {
            Some(subtree_bounds[idx])
        } else {
            None
        }
    }

    /// Translates `SceneTree`-owned `subtree_bounds` for `id` by `(dx, dy)` in O(1).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node handle.
    /// - `f32` - Horizontal shift in logical pixels.
    /// - `f32` - Vertical shift in logical pixels.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn translate_subtree_bounds(&mut self, id: NodeId, dx: f32, dy: f32) {
        let idx: usize = id.as_usize();
        let Self {
            subtree_bounds,
            subtree_bounds_gen,
            ..
        } = self;
        if idx < subtree_bounds_gen.len()
            && subtree_bounds_gen[idx] != 0
            && subtree_bounds_gen[idx] == id.get_generation()
        {
            let next_x: f32 = subtree_bounds[idx].get_x() + dx;
            let next_y: f32 = subtree_bounds[idx].get_y() + dy;
            subtree_bounds[idx].set_x(next_x);
            subtree_bounds[idx].set_y(next_y);
        }
    }

    /// Invalidates cached `subtree_bounds` and enclosing `SpatialChildIndex` entries from `id` upward after a transform change.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mutated node handle.
    pub(crate) fn invalidate_subtree_bounds_upward(&mut self, id: NodeId) {
        let mut cursor: Option<NodeId> = Some(id);
        let mut first: bool = true;
        while let Some(cur) = cursor {
            let idx: usize = cur.as_usize();
            let next_parent: Option<NodeId> = self.get_node(cur).and_then(SceneNode::parent_id);
            let Self {
                subtree_bounds_gen,
                spatial_indices,
                ..
            } = self;
            if let Some(slot) = subtree_bounds_gen.get_mut(idx) {
                *slot = 0;
            }
            if !first && !spatial_indices.is_empty() {
                let _: Option<SpatialChildIndex> = spatial_indices.remove(&cur.get_index());
            }
            first = false;
            cursor = next_parent;
        }
    }

    /// Removes any cached `SpatialChildIndex` for `container_id`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Container node handle.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn remove_spatial_child_index(&mut self, container_id: NodeId) {
        let Self {
            spatial_indices, ..
        } = self;
        if !spatial_indices.is_empty() {
            let _: Option<SpatialChildIndex> = spatial_indices.remove(&container_id.get_index());
        }
    }

    /// Builds or updates in-place an O(log N) monotonic `SpatialChildIndex` for large containers (`child_count >= SPATIAL_INDEX_MIN_CHILDREN`).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Laid-out container node handle.
    /// - `bool` - `true` when any direct child has non-zero `z_index`.
    pub(crate) fn rebuild_spatial_child_index(
        &mut self,
        container_id: NodeId,
        has_nonzero_z: bool,
    ) {
        let child_count: usize = self.child_count(container_id);
        if has_nonzero_z || child_count < SPATIAL_INDEX_MIN_CHILDREN {
            self.remove_spatial_child_index(container_id);
            return;
        }
        let Some((parent_bounds, preferred_axis)) =
            self.get_node(container_id).map(|node: &SceneNode| {
                let layout: &LayoutStyle = node.style_ref().layout_ref();
                let axis: u8 = if layout.get_display() == Display::Flex
                    && matches!(layout.get_flex_direction(), FlexDirection::Row)
                    && layout.get_flex_wrap() != FlexWrap::Wrap
                {
                    SPATIAL_AXIS_X
                } else {
                    SPATIAL_AXIS_Y
                };
                (node.get_layout_box().get_bounds(), axis)
            })
        else {
            self.remove_spatial_child_index(container_id);
            return;
        };
        let topo_rev: u64 = self.get_topology_revision();
        let container_key: u32 = container_id.get_index();
        let container_gen: u32 = container_id.get_generation();
        let mut index_buf: SpatialChildIndex = {
            let Self {
                spatial_indices, ..
            } = self;
            spatial_indices.remove(&container_key).unwrap_or_default()
        };
        index_buf.child_ids.clear();
        index_buf.starts.clear();
        index_buf.prefix_max_ends.clear();
        let mut built_axis: Option<u8> = None;
        let candidate_axes: [u8; 2] = if preferred_axis == SPATIAL_AXIS_X {
            [SPATIAL_AXIS_X, SPATIAL_AXIS_Y]
        } else {
            [SPATIAL_AXIS_Y, SPATIAL_AXIS_X]
        };
        let mut max_paint_halo: f32 = 0.0;
        let mut disqualified: bool = false;
        for &axis in candidate_axes.iter() {
            index_buf.child_ids.clear();
            index_buf.starts.clear();
            index_buf.prefix_max_ends.clear();
            let base_origin: f32 = if axis == SPATIAL_AXIS_Y {
                parent_bounds.get_y()
            } else {
                parent_bounds.get_x()
            };
            let mut prev_start: f32 = f32::NEG_INFINITY;
            let mut running_max_end: f32 = f32::NEG_INFINITY;
            let mut monotonic: bool = true;
            max_paint_halo = 0.0;
            for cid in self.children_iter(container_id) {
                let Some(cnode) = self.get_node(cid) else {
                    continue;
                };
                let c_layout: &LayoutStyle = cnode.style_ref().layout_ref();
                if c_layout.get_display() == Display::None {
                    continue;
                }
                if c_layout.get_z_index() != 0
                    || matches!(cnode.get_kind(), NodeKind::Portal)
                    || c_layout.get_position() == Position::Fixed
                {
                    disqualified = true;
                    monotonic = false;
                    break;
                }
                let child_sb: Rect = self.subtree_bounds_for(cid).unwrap_or_else(|| {
                    shifted_node_bounds(
                        cnode.get_layout_box().get_bounds(),
                        Point::default(),
                        cnode.style_ref().paint_ref().get_transform(),
                    )
                });
                let (rel_start, rel_end): (f32, f32) = if axis == SPATIAL_AXIS_Y {
                    (
                        child_sb.get_y() - base_origin,
                        child_sb.bottom() - base_origin,
                    )
                } else {
                    (
                        child_sb.get_x() - base_origin,
                        child_sb.right() - base_origin,
                    )
                };
                if rel_start < prev_start {
                    monotonic = false;
                    break;
                }
                prev_start = rel_start;
                if rel_end > running_max_end {
                    running_max_end = rel_end;
                }
                let paint_ref: &PaintStyle = cnode.style_ref().paint_ref();
                let shadow_halo: f32 = paint_ref.box_shadow().map_or(0.0, |shadow: Shadow| {
                    shadow.get_blur_radius()
                        + shadow.get_spread_radius().max(0.0)
                        + shadow.get_offset_x().abs().max(shadow.get_offset_y().abs())
                });
                let focus_halo: f32 = paint_ref
                    .focus_ring_border()
                    .map_or(0.0, |ring: Border| ring.get_width() + 2.0);
                let child_halo: f32 = shadow_halo.max(focus_halo);
                if child_halo > max_paint_halo {
                    max_paint_halo = child_halo;
                }
                index_buf.child_ids.push(cid);
                index_buf.starts.push(rel_start);
                index_buf.prefix_max_ends.push(running_max_end);
            }
            if disqualified {
                break;
            }
            if monotonic && index_buf.child_ids.len() >= SPATIAL_INDEX_MIN_CHILDREN {
                built_axis = Some(axis);
                break;
            }
        }
        if let Some(axis) = built_axis {
            index_buf.node_gen = container_gen;
            index_buf.topology_revision = topo_rev;
            index_buf.axis = axis;
            index_buf.max_paint_halo = max_paint_halo;
            let Self {
                spatial_indices, ..
            } = self;
            let _: Option<SpatialChildIndex> = spatial_indices.insert(container_key, index_buf);
        }
    }

    /// Builds or updates an O(log N) monotonic `SpatialChildIndex` directly from dense BFS/SoA slices without linked-list traversal or `SceneNode` loads.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Laid-out container node handle.
    /// - `bool` - `true` when any direct child has non-zero `z_index`.
    /// - `&[u32]` - Contiguous arena slot indices of direct children in paint order from `FlatBfsTopology`.
    /// - `&[NodeId]` - Dense arena-indexed `NodeId` table from `SceneLayoutSoa`.
    /// - `&[LayoutStyle]` - Dense arena-indexed `LayoutStyle` table from `SceneLayoutSoa`.
    /// - `&[SoaNodeKindTag]` - Dense arena-indexed `SoaNodeKindTag` table from `SceneLayoutSoa`.
    pub(crate) fn rebuild_spatial_child_index_from_bfs(
        &mut self,
        container_id: NodeId,
        has_nonzero_z: bool,
        child_slots: &[u32],
        node_ids: &[NodeId],
        layout_styles: &[LayoutStyle],
        node_kinds: &[SoaNodeKindTag],
    ) {
        if has_nonzero_z || child_slots.len() < SPATIAL_INDEX_MIN_CHILDREN {
            self.remove_spatial_child_index(container_id);
            return;
        }
        let container_slot: usize = container_id.as_usize();
        let Some(parent_layout) = layout_styles.get(container_slot).copied() else {
            self.remove_spatial_child_index(container_id);
            return;
        };
        let Some(parent_bounds) = self
            .get_node(container_id)
            .map(|node: &SceneNode| node.get_layout_box().get_bounds())
        else {
            self.remove_spatial_child_index(container_id);
            return;
        };
        let preferred_axis: u8 = if parent_layout.get_display() == Display::Flex
            && matches!(parent_layout.get_flex_direction(), FlexDirection::Row)
            && parent_layout.get_flex_wrap() != FlexWrap::Wrap
        {
            SPATIAL_AXIS_X
        } else {
            SPATIAL_AXIS_Y
        };
        let topo_rev: u64 = self.get_topology_revision();
        let container_key: u32 = container_id.get_index();
        let container_gen: u32 = container_id.get_generation();
        let mut index_buf: SpatialChildIndex = {
            let Self {
                spatial_indices, ..
            } = self;
            spatial_indices.remove(&container_key).unwrap_or_default()
        };
        index_buf.child_ids.clear();
        index_buf.starts.clear();
        index_buf.prefix_max_ends.clear();
        index_buf.child_ids.reserve(child_slots.len());
        index_buf.starts.reserve(child_slots.len());
        index_buf.prefix_max_ends.reserve(child_slots.len());
        let mut built_axis: Option<u8> = None;
        let candidate_axes: [u8; 2] = if preferred_axis == SPATIAL_AXIS_X {
            [SPATIAL_AXIS_X, SPATIAL_AXIS_Y]
        } else {
            [SPATIAL_AXIS_Y, SPATIAL_AXIS_X]
        };
        let mut max_paint_halo: f32 = 0.0;
        let mut disqualified: bool = false;
        let compact_paints: &[CompactPaintStyle] = self.get_compact_paints().as_slice();
        let effect_table: &EffectTable = self.get_effect_table();
        let Self {
            subtree_bounds,
            subtree_bounds_gen,
            ..
        } = &*self;
        let sub_bounds: &[Rect] = subtree_bounds.as_slice();
        let sub_gen: &[u32] = subtree_bounds_gen.as_slice();
        for &axis in candidate_axes.iter() {
            index_buf.child_ids.clear();
            index_buf.starts.clear();
            index_buf.prefix_max_ends.clear();
            let base_origin: f32 = if axis == SPATIAL_AXIS_Y {
                parent_bounds.get_y()
            } else {
                parent_bounds.get_x()
            };
            let mut prev_start: f32 = f32::NEG_INFINITY;
            let mut running_max_end: f32 = f32::NEG_INFINITY;
            let mut monotonic: bool = true;
            max_paint_halo = 0.0;
            for &c_slot_u32 in child_slots.iter() {
                let c_slot: usize = c_slot_u32 as usize;
                let c_layout: LayoutStyle = layout_styles[c_slot];
                if c_layout.get_display() == Display::None {
                    continue;
                }
                if c_layout.get_z_index() != 0
                    || node_kinds[c_slot] == SoaNodeKindTag::Portal
                    || c_layout.get_position() == Position::Fixed
                {
                    disqualified = true;
                    monotonic = false;
                    break;
                }
                let cid: NodeId = node_ids[c_slot];
                let child_sb: Rect = if c_slot < sub_gen.len()
                    && sub_gen[c_slot] != 0
                    && sub_gen[c_slot] == cid.get_generation()
                {
                    sub_bounds[c_slot]
                } else if let Some(cnode) = self.get_node(cid) {
                    shifted_node_bounds(
                        cnode.get_layout_box().get_bounds(),
                        Point::default(),
                        cnode.style_ref().paint_ref().get_transform(),
                    )
                } else {
                    continue;
                };
                let (rel_start, rel_end): (f32, f32) = if axis == SPATIAL_AXIS_Y {
                    (
                        child_sb.get_y() - base_origin,
                        child_sb.bottom() - base_origin,
                    )
                } else {
                    (
                        child_sb.get_x() - base_origin,
                        child_sb.right() - base_origin,
                    )
                };
                if rel_start < prev_start {
                    monotonic = false;
                    break;
                }
                prev_start = rel_start;
                if rel_end > running_max_end {
                    running_max_end = rel_end;
                }
                let effect_id: u32 = compact_paints
                    .get(c_slot)
                    .map_or(EFFECT_ID_NONE, CompactPaintStyle::get_effect_id);
                if effect_id != EFFECT_ID_NONE
                    && let Some(effect) = effect_table.get(effect_id)
                {
                    let shadow_halo: f32 = effect.box_shadow().map_or(0.0, |shadow: Shadow| {
                        shadow.get_blur_radius()
                            + shadow.get_spread_radius().max(0.0)
                            + shadow.get_offset_x().abs().max(shadow.get_offset_y().abs())
                    });
                    let focus_halo: f32 = effect
                        .focus_ring_border()
                        .map_or(0.0, |ring: Border| ring.get_width() + 2.0);
                    let child_halo: f32 = shadow_halo.max(focus_halo);
                    if child_halo > max_paint_halo {
                        max_paint_halo = child_halo;
                    }
                }
                index_buf.child_ids.push(cid);
                index_buf.starts.push(rel_start);
                index_buf.prefix_max_ends.push(running_max_end);
            }
            if disqualified {
                break;
            }
            if monotonic && index_buf.child_ids.len() >= SPATIAL_INDEX_MIN_CHILDREN {
                built_axis = Some(axis);
                break;
            }
        }
        if let Some(axis) = built_axis {
            index_buf.node_gen = container_gen;
            index_buf.topology_revision = topo_rev;
            index_buf.axis = axis;
            index_buf.max_paint_halo = max_paint_halo;
            let Self {
                spatial_indices, ..
            } = self;
            let _: Option<SpatialChildIndex> = spatial_indices.insert(container_key, index_buf);
        }
    }

    /// Returns the valid `SpatialChildIndex` for `container_id` when live and synchronized with `topology_revision`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Container node handle.
    ///
    /// # Returns
    ///
    /// - `Option<&SpatialChildIndex>` - Valid monotonic spatial index for O(log N) queries, if built.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn spatial_child_index(&self, container_id: NodeId) -> Option<&SpatialChildIndex> {
        let Self {
            spatial_indices,
            topology_revision,
            ..
        } = self;
        let idx: &SpatialChildIndex = spatial_indices.get(&container_id.get_index())?;
        if idx.node_gen == container_id.get_generation()
            && idx.topology_revision == *topology_revision
            && !idx.child_ids.is_empty()
        {
            Some(idx)
        } else {
            None
        }
    }

    /// Returns a zero-allocation `&[NodeId]` slice of direct children intersecting `content_visible_rect` (in unscrolled layout space) in O(log N) for spatially indexed containers.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Container node handle.
    /// - `Rect` - Visible viewport/clip rectangle in unscrolled layout coordinates (i.e. screen clip shifted by `+child_scroll`).
    ///
    /// # Returns
    ///
    /// - `Option<&[NodeId]>` - Contiguous paint-ordered superset of visible direct children, or `None` when the container is not spatially indexed.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn spatial_visible_children(
        &self,
        container_id: NodeId,
        content_visible_rect: Rect,
    ) -> Option<&[NodeId]> {
        let index: &SpatialChildIndex = self.spatial_child_index(container_id)?;
        let container_node: &SceneNode = self.get_node(container_id)?;
        let transform: Transform2D = container_node.style_ref().paint_ref().get_transform();
        if transform.get_scale_x() != 1.0 || transform.get_scale_y() != 1.0 {
            return None;
        }
        let parent_bounds: Rect = container_node.get_layout_box().get_bounds();
        let halo: f32 = index.max_paint_halo;
        let (rel_min, rel_max): (f32, f32) = if index.axis == SPATIAL_AXIS_Y {
            (
                content_visible_rect.get_y() - parent_bounds.get_y() - halo,
                content_visible_rect.bottom() - parent_bounds.get_y() + halo,
            )
        } else {
            (
                content_visible_rect.get_x() - parent_bounds.get_x() - halo,
                content_visible_rect.right() - parent_bounds.get_x() + halo,
            )
        };
        let end: usize = index
            .starts
            .partition_point(|&start_coord: &f32| start_coord <= rel_max);
        let start: usize =
            index.prefix_max_ends[..end].partition_point(|&max_end: &f32| max_end < rel_min);
        Some(&index.child_ids[start..end])
    }

    /// Enqueues `id` into `dirty_layout_nodes` (deduped via `NODE_FLAG_IN_DIRTY_LAYOUT_QUEUE`) or trips `dirty_layout_overflow`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Dirty layout node handle.
    /// - `u16` - Previous `NodeMeta::flags` snapshot for `id`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    fn enqueue_dirty_layout_node(&mut self, id: NodeId, prev_meta_flags: u16) {
        if self.get_dirty_layout_overflow()
            || (prev_meta_flags & NODE_FLAG_IN_DIRTY_LAYOUT_QUEUE) != 0
        {
            return;
        }
        if self.get_dirty_layout_nodes().len() >= DIRTY_LAYOUT_QUEUE_MAX {
            self.set_dirty_layout_overflow(true);
            self.clear_dirty_layout_queue_entries();
            return;
        }
        self.get_mut_dirty_layout_nodes().push(id);
        if let Some(meta) = self.get_mut_meta().get_mut(id.as_usize()) {
            let next_flags: u16 = meta.get_flags() | NODE_FLAG_IN_DIRTY_LAYOUT_QUEUE;
            let _: &mut NodeMeta = meta.set_flags(next_flags);
        }
    }

    /// Clears `NODE_FLAG_IN_DIRTY_LAYOUT_QUEUE` bits and empties `dirty_layout_nodes` without altering `dirty_layout_overflow`.
    fn clear_dirty_layout_queue_entries(&mut self) {
        let len: usize = self.get_dirty_layout_nodes().len();
        for idx in 0..len {
            let nid: NodeId = self.get_dirty_layout_nodes()[idx];
            if let Some(meta) = self.get_mut_meta().get_mut(nid.as_usize()) {
                let next_flags: u16 = meta.get_flags() & !NODE_FLAG_IN_DIRTY_LAYOUT_QUEUE;
                let _: &mut NodeMeta = meta.set_flags(next_flags);
            }
        }
        self.get_mut_dirty_layout_nodes().clear();
    }

    /// Resets `dirty_layout_nodes` and `dirty_layout_overflow` after a completed layout pass.
    pub(crate) fn clear_dirty_layout_queue(&mut self) {
        self.clear_dirty_layout_queue_entries();
        self.set_dirty_layout_overflow(false);
    }

    /// Recursively removes and disposes `id`, recycling all arena slots, running lifecycle hooks, and executing cleanups.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Subtree root handle to dispose.
    pub fn dispose_subtree(&mut self, id: NodeId) {
        let (cleanups, observers, owner_tags): DisposedSubtreePayload =
            self.dispose_subtree_collect(id);
        finalize_disposed_subtree(cleanups, observers, owner_tags);
    }

    /// Updates keyboard focus to `target`, emitting `Blur` and `Focus` events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Option<NodeId>` - Newly focused node, or `None` to clear focus.
    ///
    /// # Returns
    ///
    /// - `Vec<(EventHandler, Event)>` - Callbacks to invoke outside the tree borrow.
    pub fn update_focus(&mut self, target: Option<NodeId>) -> Vec<(EventHandler, Event)> {
        let prev: Option<NodeId> = self.get_focus().focused_node();
        if prev == target {
            return Vec::new();
        }
        let mut callbacks: Vec<(EventHandler, Event)> = Vec::new();
        if let Some(old_id) = prev {
            let mut had_preedit: bool = false;
            if let Some(old_node) = self.get_node_mut(old_id) {
                old_node.get_mut_interaction().set_focused(false);
                if let NodeKind::Input(input_state) = old_node.get_mut_kind() {
                    had_preedit = !input_state.get_preedit().is_empty()
                        || input_state.get_preedit_cursor().is_some();
                    let _: &mut InputNodeState = input_state
                        .set_preedit(String::new())
                        .set_preedit_cursor(None);
                }
                if let Some(handler) = old_node.get_handlers().handler_for(&EventKind::Blur) {
                    callbacks.push((handler, Event::new(old_id, EventKind::Blur)));
                }
            }
            if had_preedit {
                let mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                self.mark_dirty(old_id, mask | DIRTY_TEXT);
            } else {
                self.mark_dirty_paint_only(old_id, DIRTY_PAINT);
            }
        }
        self.get_mut_focus().set_focused(target);
        if let Some(new_id) = target {
            if let Some(new_node) = self.get_node_mut(new_id) {
                new_node.get_mut_interaction().set_focused(true);
                if let Some(handler) = new_node.get_handlers().handler_for(&EventKind::Focus) {
                    callbacks.push((handler, Event::new(new_id, EventKind::Focus)));
                }
            }
            self.mark_dirty_paint_only(new_id, DIRTY_PAINT);
        }
        callbacks
    }

    /// Resolves the effective `TextSelectMode` for `id`, inheriting from ancestors until an explicit mode is encountered (`TextSelectMode::None` by default).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `TextSelectMode` - Effective text selection and copy mode for `id`.
    #[must_use]
    pub fn effective_text_select_mode(&self, id: NodeId) -> TextSelectMode {
        let mut cursor: Option<NodeId> = Some(id);
        while let Some(cur) = cursor {
            let Some(node) = self.get_node(cur) else {
                return TextSelectMode::None;
            };
            if let Some(mode) = node.style_ref().text_ref().text_select_mode() {
                return mode;
            }
            cursor = node.parent_id();
        }
        TextSelectMode::None
    }

    /// Resolves whether `id` allows interactive text selection (`effective_text_select_mode(id) != TextSelectMode::None`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `id` resolves to `TextSelectMode::SelectAndCopy` or `TextSelectMode::All`.
    #[must_use]
    pub fn is_node_selectable(&self, id: NodeId) -> bool {
        self.effective_text_select_mode(id) != TextSelectMode::None
    }

    /// Walks ancestors from `id` to locate the outermost contiguous container sharing its non-`None` `TextSelectMode` without crossing a `Portal`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Starting node handle.
    ///
    /// # Returns
    ///
    /// - `Option<(NodeId, TextSelectMode)>` - Scope container root and active non-`None` mode.
    #[must_use]
    pub(crate) fn selectable_scope_root(&self, id: NodeId) -> Option<(NodeId, TextSelectMode)> {
        let target_mode: TextSelectMode = self.effective_text_select_mode(id);
        if target_mode == TextSelectMode::None {
            return None;
        }
        let mut scope: NodeId = id;
        loop {
            let cur_node: &SceneNode = self.get_node(scope)?;
            if matches!(cur_node.get_kind(), NodeKind::Portal) {
                break;
            }
            let Some(parent_id) = cur_node.parent_id() else {
                break;
            };
            if self.effective_text_select_mode(parent_id) != target_mode {
                break;
            }
            scope = parent_id;
        }
        Some((scope, target_mode))
    }

    /// Collects all visible live selectable `NodeKind::Text` nodes in reading (DFS pre-order) order inside `id`'s selectable scope, skipping any opt-out (`TextSelectMode::None`) or differently configured descendants.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Anchor or hit node inside a selectable container.
    ///
    /// # Returns
    ///
    /// - `Vec<NodeId>` - Ordered selectable text node handles within the same scope.
    #[must_use]
    pub(crate) fn selectable_scope_text_nodes(&self, id: NodeId) -> Vec<NodeId> {
        let Some((scope_root, target_mode)) = self.selectable_scope_root(id) else {
            return Vec::new();
        };
        let mut out: Vec<NodeId> = Vec::new();
        let mut stack: Vec<NodeId> = vec![scope_root];
        while let Some(cid) = stack.pop() {
            let Some(node) = self.get_node(cid) else {
                continue;
            };
            if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
                continue;
            }
            if cid != scope_root {
                if matches!(node.get_kind(), NodeKind::Portal) {
                    continue;
                }
                if node
                    .style_ref()
                    .text_ref()
                    .text_select_mode()
                    .is_some_and(|matrix_elems: TextSelectMode| matrix_elems != target_mode)
                {
                    continue;
                }
            }
            if matches!(node.get_kind(), NodeKind::Text(_)) {
                out.push(cid);
            } else {
                let start_len: usize = stack.len();
                stack.extend(self.children_iter(cid));
                stack[start_len..].reverse();
            }
        }
        out
    }

    /// Computes the logical screen-space text content rectangle for a `NodeKind::Text` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target text node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Logical screen-space content bounding rectangle.
    #[must_use]
    pub(crate) fn text_node_screen_content_rect(&self, node_id: NodeId) -> Option<Rect> {
        let node: &SceneNode = self.get_node(node_id)?;
        let computed_box: LayoutBox = node.get_layout_box();
        let outer: Rect = computed_box.get_bounds();
        let content_rect: Rect = computed_box.get_content_bounds();
        let screen_outer: Rect = self.node_screen_bounds(node_id).unwrap_or(outer);
        Some(Rect::new(
            screen_outer.get_x() + (content_rect.get_x() - outer.get_x()),
            screen_outer.get_y() + (content_rect.get_y() - outer.get_y()),
            content_rect.get_width(),
            content_rect.get_height(),
        ))
    }

    /// Returns `true` when `cur_id` sits on a distinct visual line/row from `prev_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Previous text node handle.
    /// - `NodeId` - Next text node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a newline separator belongs between `prev_id` and `cur_id`.
    #[must_use]
    fn is_new_visual_row(&self, prev_id: NodeId, cur_id: NodeId) -> bool {
        let prev_rect: Option<Rect> = self.text_node_screen_content_rect(prev_id);
        let cur_rect: Option<Rect> = self.text_node_screen_content_rect(cur_id);
        if let (Some(pr), Some(cr)) = (prev_rect, cur_rect)
            && pr.get_height() > 0.0
            && cr.get_height() > 0.0
        {
            let prev_cy: f32 = pr.get_y() + pr.get_height() * 0.5;
            let cur_cy: f32 = cr.get_y() + cr.get_height() * 0.5;
            let threshold: f32 = (pr.get_height().min(cr.get_height()) * 0.5).max(4.0);
            return (cur_cy - prev_cy).abs() > threshold;
        }
        let prev_parent: Option<NodeId> = self.get_node(prev_id).and_then(SceneNode::parent_id);
        let cur_parent: Option<NodeId> = self.get_node(cur_id).and_then(SceneNode::parent_id);
        if let (Some(pp), Some(cp)) = (prev_parent, cur_parent)
            && pp == cp
            && let Some(pnode) = self.get_node(pp)
            && pnode.style_ref().get_layout().get_flex_direction() == FlexDirection::Row
        {
            return false;
        }
        true
    }

    /// Resolves the ordered per-node `(node_id, start_char, end_char)` spans covered by `selection`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `SelectionState` - Active selection endpoints.
    ///
    /// # Returns
    ///
    /// - `Vec<(NodeId, usize, usize)>` - Ordered per-node character spans.
    #[must_use]
    fn resolve_selection_spans(&self, selection: SelectionState) -> Vec<(NodeId, usize, usize)> {
        if selection.is_empty() {
            return Vec::new();
        }
        if selection.is_single_node() {
            let nid: NodeId = selection.get_anchor_node();
            let Some(node) = self.get_node(nid) else {
                return Vec::new();
            };
            let NodeKind::Text(content) = node.get_kind() else {
                return Vec::new();
            };
            let len: usize = content.chars().count();
            let (raw_s, raw_e): (usize, usize) = selection.ordered_range();
            let start_c: usize = raw_s.min(len);
            let end_c: usize = raw_e.min(len);
            return if start_c < end_c {
                vec![(nid, start_c, end_c)]
            } else {
                Vec::new()
            };
        }
        let anchor_id: NodeId = selection.get_anchor_node();
        let focus_id: NodeId = selection.get_focus_node();
        let nodes: Vec<NodeId> = self.selectable_scope_text_nodes(anchor_id);
        let anchor_pos: Option<usize> = nodes
            .iter()
            .position(|target_node_id: &NodeId| *target_node_id == anchor_id);
        let focus_pos: Option<usize> = nodes
            .iter()
            .position(|element_id: &NodeId| *element_id == focus_id);
        let (Some(a_pos), Some(f_pos)) = (anchor_pos, focus_pos) else {
            return Vec::new();
        };
        let (start_pos, start_ch, end_pos, end_ch): (usize, usize, usize, usize) = if a_pos <= f_pos
        {
            (
                a_pos,
                selection.get_anchor_char(),
                f_pos,
                selection.get_focus_char(),
            )
        } else {
            (
                f_pos,
                selection.get_focus_char(),
                a_pos,
                selection.get_anchor_char(),
            )
        };
        let mut spans: Vec<(NodeId, usize, usize)> =
            Vec::with_capacity(end_pos.saturating_sub(start_pos) + 1);
        for (idx, &nid) in nodes.iter().enumerate().take(end_pos + 1).skip(start_pos) {
            let Some(node) = self.get_node(nid) else {
                continue;
            };
            let NodeKind::Text(content) = node.get_kind() else {
                continue;
            };
            let len: usize = content.chars().count();
            let source_val: usize = if idx == start_pos {
                start_ch.min(len)
            } else {
                0
            };
            let event_ref: usize = if idx == end_pos { end_ch.min(len) } else { len };
            if source_val < event_ref || (idx > start_pos && idx < end_pos) {
                spans.push((nid, source_val, event_ref));
            }
        }
        spans
    }

    /// Returns the precomputed per-node selection spans slice for fast render-time highlight queries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `&[(NodeId, usize, usize)]` - Precomputed selected node character ranges.
    #[must_use]
    pub(crate) fn text_selection_spans_ref(&self) -> &[(NodeId, usize, usize)] {
        let Self {
            text_selection_spans,
            ..
        } = self;
        text_selection_spans.as_slice()
    }

    /// Returns the highlighted `(start_char, end_char)` character range for `id` if it participates in the active selection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target text node handle.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, usize)>` - Non-empty ordered character range for `id`, or `None`.
    #[must_use]
    pub(crate) fn text_selection_range_for(&self, id: NodeId) -> Option<(usize, usize)> {
        let spans: &[(NodeId, usize, usize)] = self.text_selection_spans_ref();
        if spans.is_empty() {
            return None;
        }
        for &(nid, source_val, event_ref) in spans.iter() {
            if nid == id {
                return if source_val < event_ref {
                    Some((source_val, event_ref))
                } else {
                    None
                };
            }
        }
        None
    }

    /// Returns `true` when `id` equals `ancestor` or has `ancestor` in its parent chain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Candidate descendant handle.
    /// - `NodeId` - Candidate ancestor handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `id` lies within `ancestor`'s subtree.
    #[must_use]
    pub(crate) fn is_descendant_of(&self, id: NodeId, ancestor: NodeId) -> bool {
        let mut cursor: Option<NodeId> = Some(id);
        while let Some(cur) = cursor {
            if cur == ancestor {
                return true;
            }
            cursor = self.get_node(cur).and_then(SceneNode::parent_id);
        }
        false
    }

    /// Resolves the effective text selection highlight color for `id`, inheriting from ancestors or falling back to default tint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Target text node handle.
    ///
    /// # Returns
    ///
    /// - `Color` - Selection highlight fill color.
    #[must_use]
    pub fn effective_selection_color(&self, id: NodeId) -> Color {
        let mut cursor: Option<NodeId> = Some(id);
        while let Some(cur) = cursor {
            let Some(node) = self.get_node(cur) else {
                break;
            };
            if let Some(color) = node.style_ref().text_ref().selection_color() {
                return color;
            }
            cursor = node.parent_id();
        }
        let accent: Color = self.get_touch_selection_theme().get_accent();
        let max_ch: u8 = accent
            .get_red()
            .max(accent.get_green())
            .max(accent.get_blue());
        let min_ch: u8 = accent
            .get_red()
            .min(accent.get_green())
            .min(accent.get_blue());
        let has_chroma: bool = max_ch.saturating_sub(min_ch) >= 28;
        if accent.get_alpha() > 0 && has_chroma {
            Color::rgba(accent.get_red(), accent.get_green(), accent.get_blue(), 88)
        } else {
            DEFAULT_TEXT_SELECTION_COLOR
        }
    }

    /// Returns the active text selection state, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `Option<SelectionState>` - Current selection state.
    #[must_use]
    pub fn text_selection(&self) -> Option<SelectionState> {
        let Self { text_selection, .. } = self;
        *text_selection
    }

    /// Updates the active text selection state, recomputes all spanned text node ranges, and marks every previously and newly selected node dirty for repaint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `Option<SelectionState>` - Replacement selection state (`None` clears selection).
    pub fn set_text_selection(&mut self, selection: Option<SelectionState>) {
        let prev: Option<SelectionState> = self.text_selection();
        if prev == selection {
            return;
        }
        let mut dirty_ids: Vec<NodeId> =
            Vec::with_capacity(self.text_selection_spans_ref().len() + 4);
        for &(nid, _, _) in self.text_selection_spans_ref().iter() {
            dirty_ids.push(nid);
        }
        if let Some(old_sel) = prev {
            dirty_ids.push(old_sel.get_anchor_node());
            if !old_sel.is_single_node() {
                dirty_ids.push(old_sel.get_focus_node());
            }
        }
        let next_spans: Vec<(NodeId, usize, usize)> = selection
            .map(|sel: SelectionState| self.resolve_selection_spans(sel))
            .unwrap_or_default();
        for &(nid, _, _) in next_spans.iter() {
            dirty_ids.push(nid);
        }
        if let Some(new_sel) = selection {
            dirty_ids.push(new_sel.get_anchor_node());
            if !new_sel.is_single_node() {
                dirty_ids.push(new_sel.get_focus_node());
            }
        }
        let Self {
            text_selection,
            text_selection_spans,
            touch_selection_active,
            touch_selection_dragging,
            touch_selection_input_node,
            ..
        } = self;
        *text_selection = selection;
        *text_selection_spans = next_spans;
        if selection.is_none() && touch_selection_input_node.is_none() {
            *touch_selection_active = false;
            *touch_selection_dragging = false;
        }
        for nid in dirty_ids.into_iter() {
            self.mark_dirty_paint_only(nid, DIRTY_PAINT);
        }
    }

    /// Returns the `NodeKind::Input` handle currently targeted by mobile touch selection, if any.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Active touch-selected input node handle.
    #[must_use]
    pub fn touch_selection_input_node(&self) -> Option<NodeId> {
        let Self {
            touch_selection_input_node,
            ..
        } = self;
        *touch_selection_input_node
    }

    /// Assigns the `NodeKind::Input` handle targeted by mobile touch selection.
    ///
    /// # Arguments
    ///
    /// - `Option<NodeId>` - Input node handle (`None` for `NodeKind::Text` or inactive touch selection).
    pub fn set_touch_selection_input_node(&mut self, node_id: Option<NodeId>) {
        let Self {
            touch_selection_input_node,
            ..
        } = self;
        *touch_selection_input_node = node_id;
    }

    /// Returns `true` when mobile touch-selection handles and floating action toolbar mode are active.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether mobile touch selection overlay mode is active.
    #[must_use]
    pub fn is_touch_selection_active(&self) -> bool {
        self.get_touch_selection_active()
    }

    /// Returns the currently pressed floating touch-selection toolbar action, if any.
    ///
    /// # Returns
    ///
    /// - `Option<TouchSelectionToolbarAction>` - Active press, or `None` once released.
    #[must_use]
    pub fn touch_selection_pressed(&self) -> Option<TouchSelectionToolbarAction> {
        let Self {
            touch_selection_pressed,
            ..
        } = self;
        *touch_selection_pressed
    }

    /// Updates the currently pressed floating touch-selection toolbar action for concentric press feedback.
    ///
    /// # Arguments
    ///
    /// - `Option<TouchSelectionToolbarAction>` - Pressed action, or `None` on release.
    pub fn set_touch_selection_pressed(&mut self, action: Option<TouchSelectionToolbarAction>) {
        let Self {
            touch_selection_pressed,
            ..
        } = self;
        if *touch_selection_pressed != action {
            *touch_selection_pressed = action;
            if self.get_touch_selection_active() {
                let root: NodeId = self.get_root();
                self.mark_dirty_paint_only(root, DIRTY_PAINT);
            }
        }
    }

    /// Dismisses mobile touch-selection handles, floating toolbar, and any active text or input selection.
    pub fn dismiss_touch_selection(&mut self) {
        let input_node: Option<NodeId> = self.touch_selection_input_node();
        let was_active: bool = self.get_touch_selection_active();
        let _: &mut Self = self.set_touch_selection_active(false);
        let _: &mut Self = self.set_touch_selection_dragging(false);
        self.set_touch_selection_input_node(None);
        self.set_touch_selection_pressed(None);
        if let Some(input_id) = input_node {
            let cleared: bool = self
                .get_node_mut(input_id)
                .and_then(|node: &mut SceneNode| match node.get_mut_kind() {
                    NodeKind::Input(state) => Some(state.clear_selection()),
                    _ => None,
                })
                .unwrap_or(false);
            if cleared || was_active {
                self.mark_dirty(input_id, DIRTY_PAINT | DIRTY_TEXT);
            }
        }
        self.clear_text_selection();
        if was_active {
            let next_paint_rev: u64 = self.get_paint_only_revision().wrapping_add(1);
            let _: &mut Self = self.set_paint_only_revision(next_paint_rev);
            let _: &mut Self = self.set_full_damage_pending(true);
        }
    }

    /// Returns normalized document-order `(start_node, start_char, end_node, end_char)` endpoints for the active `NodeKind::Text` selection.
    ///
    /// # Returns
    ///
    /// - `Option<(NodeId, usize, NodeId, usize)>` - Ordered leading and trailing selection endpoints.
    #[must_use]
    pub(crate) fn ordered_text_selection_endpoints(
        &self,
    ) -> Option<(NodeId, usize, NodeId, usize)> {
        let sel: SelectionState = self.text_selection()?;
        if sel.is_empty() {
            return None;
        }
        if sel.is_single_node() {
            let (s, e): (usize, usize) = sel.ordered_range();
            let nid: NodeId = sel.get_anchor_node();
            return Some((nid, s, nid, e));
        }
        let anchor_id: NodeId = sel.get_anchor_node();
        let focus_id: NodeId = sel.get_focus_node();
        let nodes: Vec<NodeId> = self.selectable_scope_text_nodes(anchor_id);
        let a_pos: usize = nodes.iter().position(|id: &NodeId| *id == anchor_id)?;
        let f_pos: usize = nodes.iter().position(|id: &NodeId| *id == focus_id)?;
        if a_pos <= f_pos {
            Some((
                anchor_id,
                sel.get_anchor_char(),
                focus_id,
                sel.get_focus_char(),
            ))
        } else {
            Some((
                focus_id,
                sel.get_focus_char(),
                anchor_id,
                sel.get_anchor_char(),
            ))
        }
    }

    /// Compares two `(NodeId, usize)` text positions in document order within `scope_anchor`'s selectable scope (`-1`, `0`, or `1`).
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Scope anchor node handle.
    /// - `(NodeId, usize)` - First `(node_id, char_index)` position.
    /// - `(NodeId, usize)` - Second `(node_id, char_index)` position.
    ///
    /// # Returns
    ///
    /// - `i8` - `-1` if `lhs < rhs`, `0` if equal, `1` if `lhs > rhs`.
    #[must_use]
    pub(crate) fn compare_text_positions(
        &self,
        scope_anchor: NodeId,
        lhs: (NodeId, usize),
        rhs: (NodeId, usize),
    ) -> i8 {
        if lhs.0 == rhs.0 {
            if lhs.1 < rhs.1 {
                return -1;
            }
            if lhs.1 > rhs.1 {
                return 1;
            }
            return 0;
        }
        let nodes: Vec<NodeId> = self.selectable_scope_text_nodes(scope_anchor);
        let lhs_pos: Option<usize> = nodes.iter().position(|id: &NodeId| *id == lhs.0);
        let rhs_pos: Option<usize> = nodes.iter().position(|id: &NodeId| *id == rhs.0);
        match (lhs_pos, rhs_pos) {
            (Some(a), Some(b)) if a < b => -1,
            (Some(a), Some(b)) if a > b => 1,
            _ => 0,
        }
    }

    /// Computes screen-space content rect, laid-out text run rect, typography style, and display text for a `NodeKind::Input`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target `NodeKind::Input` node handle.
    ///
    /// # Returns
    ///
    /// - `Option<(Rect, Rect, TextStyle, String)>` - `(screen_content, run_rect, text_style, rendered_text)` when valid.
    #[must_use]
    pub(crate) fn input_node_text_layout_rect(
        &self,
        node_id: NodeId,
    ) -> Option<(Rect, Rect, TextStyle, String)> {
        let node: &SceneNode = self.get_node(node_id)?;
        let NodeKind::Input(input_state) = node.get_kind() else {
            return None;
        };
        if input_state.get_value().is_empty() {
            return None;
        }
        let screen_content: Rect = self.text_node_screen_content_rect(node_id)?;
        let mut text_style: TextStyle = node.style_ref().get_text();
        let line_h: f32 = (text_style.get_font_size() * text_style.get_line_height()).max(1.0);
        let rendered_text: String = if input_state.get_password() {
            "*".repeat(InputNodeState::grapheme_count(
                input_state.get_value().as_str(),
            ))
        } else {
            input_state.get_value().to_string()
        };
        let clearance: f32 = if screen_content.get_width() > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0
        {
            INPUT_LEADING_CARET_CLEARANCE_PX
        } else {
            0.0
        };
        let text_origin_x: f32 = screen_content.get_x() + clearance;
        let text_avail_w: f32 = (screen_content.get_width() - clearance).max(0.0);
        let is_focused: bool = self.get_focus().focused_node() == Some(node_id);
        let single_line_pan_offset: f32 =
            if !input_state.get_multiline() && is_focused && text_avail_w > 8.0 {
                let caret_prefix: &str =
                    input_state.caret_prefix_for_display(rendered_text.as_str());
                let caret_width: f32 = DeterministicTextMeasurer
                    .measure_size(caret_prefix, text_style, None)
                    .get_width();
                let visible_limit: f32 = (text_avail_w - 6.0).max(1.0);
                if caret_width > visible_limit {
                    caret_width - visible_limit
                } else {
                    0.0
                }
            } else {
                0.0
            };
        let input_scroll: Point = node.layout_box_ref().get_scroll_offset();
        let input_scroll_x: f32 = if input_scroll.get_x().is_finite() {
            input_scroll.get_x().max(0.0)
        } else {
            0.0
        };
        let input_scroll_y: f32 = if input_scroll.get_y().is_finite() {
            input_scroll.get_y().max(0.0)
        } else {
            0.0
        };
        let run_rect: Rect = if input_state.get_multiline() {
            let content_h: f32 = node
                .layout_box_ref()
                .get_content_size()
                .get_height()
                .max(screen_content.get_height());
            Rect::new(
                text_origin_x - input_scroll_x,
                screen_content.get_y() - input_scroll_y,
                text_avail_w,
                content_h,
            )
        } else {
            text_style.set_overflow(TextOverflow::Clip);
            let eff_pan_x: f32 = single_line_pan_offset.max(input_scroll_x);
            let v_off: f32 = ((screen_content.get_height() - line_h) * 0.5).max(0.0);
            Rect::new(
                text_origin_x - eff_pan_x,
                screen_content.get_y() + v_off,
                text_avail_w,
                line_h,
            )
        };
        Some((screen_content, run_rect, text_style, rendered_text))
    }

    /// Computes logical screen-space start/end handle and floating toolbar geometry for an active mobile touch selection.
    ///
    /// # Arguments
    ///
    /// - `Size` - Active logical viewport size.
    ///
    /// # Returns
    ///
    /// - `Option<TouchSelectionOverlayGeometry>` - Resolved overlay geometry when touch selection mode is active with a non-empty span.
    #[must_use]
    pub fn compute_touch_selection_overlay(
        &self,
        viewport: Size,
    ) -> Option<TouchSelectionOverlayGeometry> {
        if !self.get_touch_selection_active() {
            return None;
        }
        let toolbar_visible: bool = !self.get_touch_selection_dragging();
        if let Some(input_id) = self.touch_selection_input_node() {
            let node: &SceneNode = self.get_node(input_id)?;
            let NodeKind::Input(input_state) = node.get_kind() else {
                return None;
            };
            let sel_range: (usize, usize) = input_state.selection_char_range()?;
            let (screen_content, run_rect, text_style, rendered_text): (
                Rect,
                Rect,
                TextStyle,
                String,
            ) = self.input_node_text_layout_rect(input_id)?;
            let rects: Vec<Rect> = compute_text_selection_rects(
                rendered_text.as_str(),
                text_style,
                run_rect,
                sel_range,
            );
            let first_raw: Rect = *rects.first()?;
            let last_raw: Rect = *rects.last()?;
            let min_x: f32 = screen_content.get_x();
            let max_x: f32 = screen_content.right().max(min_x);
            let clamped_first_x: f32 = first_raw.get_x().clamp(min_x, max_x);
            let clamped_first_r: f32 = first_raw.right().clamp(clamped_first_x, max_x);
            let clamped_last_x: f32 = last_raw.get_x().clamp(min_x, max_x);
            let clamped_last_r: f32 = last_raw.right().clamp(clamped_last_x, max_x);
            let first_rect: Rect = Rect::new(
                clamped_first_x,
                first_raw.get_y(),
                (clamped_first_r - clamped_first_x).max(1.0),
                first_raw.get_height(),
            );
            let last_rect: Rect = Rect::new(
                clamped_last_x,
                last_raw.get_y(),
                (clamped_last_r - clamped_last_x).max(1.0),
                last_raw.get_height(),
            );
            let theme: TouchSelectionToolbarTheme = self.get_touch_selection_theme();
            let raw_sel: Color = self.effective_selection_color(input_id);
            let accent: Color = if raw_sel == DEFAULT_TEXT_SELECTION_COLOR {
                theme.get_accent()
            } else {
                selection_accent_from_highlight(raw_sel)
            };
            return Some(build_touch_selection_overlay_geometry(
                first_rect,
                last_rect,
                accent,
                viewport,
                toolbar_visible,
                &theme,
            ));
        }
        let spans: &[(NodeId, usize, usize)] = self.text_selection_spans_ref();
        if spans.is_empty() {
            return None;
        }
        let mut first_rect: Option<Rect> = None;
        let mut last_rect: Option<Rect> = None;
        let mut accent_node: Option<NodeId> = None;
        for &(nid, s, e) in spans.iter() {
            if s >= e {
                continue;
            }
            let Some(node) = self.get_node(nid) else {
                continue;
            };
            let NodeKind::Text(content) = node.get_kind() else {
                continue;
            };
            let Some(screen_rect) = self.text_node_screen_content_rect(nid) else {
                continue;
            };
            let tstyle: TextStyle = node.style_ref().get_text();
            let rects: Vec<Rect> =
                compute_text_selection_rects(content.as_str(), tstyle, screen_rect, (s, e));
            if let Some(&first_r) = rects.first() {
                if first_rect.is_none() {
                    first_rect = Some(first_r);
                    accent_node = Some(nid);
                }
                if let Some(&last_r) = rects.last() {
                    last_rect = Some(last_r);
                }
            }
        }
        let f_rect: Rect = first_rect?;
        let l_rect: Rect = last_rect?;
        let theme: TouchSelectionToolbarTheme = self.get_touch_selection_theme();
        let raw_sel: Color = self.effective_selection_color(accent_node.unwrap_or(self.get_root()));
        let accent: Color = if raw_sel == DEFAULT_TEXT_SELECTION_COLOR {
            theme.get_accent()
        } else {
            selection_accent_from_highlight(raw_sel)
        };
        Some(build_touch_selection_overlay_geometry(
            f_rect,
            l_rect,
            accent,
            viewport,
            toolbar_visible,
            &theme,
        ))
    }

    /// Returns `true` when `pos` falls inside any currently highlighted selection rectangle (text or input).
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical pointer coordinates.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `pos` lies over the active selection highlight.
    #[must_use]
    pub(crate) fn is_point_inside_active_selection(&self, pos: Point) -> bool {
        let pad: f32 = 4.0;
        if let Some(input_id) = self.touch_selection_input_node() {
            if let Some(node) = self.get_node(input_id)
                && let NodeKind::Input(input_state) = node.get_kind()
                && let Some(sel_range) = input_state.selection_char_range()
                && let Some((_, run_rect, text_style, rendered_text)) =
                    self.input_node_text_layout_rect(input_id)
            {
                let rects: Vec<Rect> = compute_text_selection_rects(
                    rendered_text.as_str(),
                    text_style,
                    run_rect,
                    sel_range,
                );
                for rect in rects.iter() {
                    if pos.get_x() >= rect.get_x() - pad
                        && pos.get_x() <= rect.right() + pad
                        && pos.get_y() >= rect.get_y() - pad
                        && pos.get_y() <= rect.bottom() + pad
                    {
                        return true;
                    }
                }
            }
            return false;
        }
        for &(nid, s, e) in self.text_selection_spans_ref().iter() {
            if s >= e {
                continue;
            }
            let Some(node) = self.get_node(nid) else {
                continue;
            };
            let NodeKind::Text(content) = node.get_kind() else {
                continue;
            };
            let Some(screen_rect) = self.text_node_screen_content_rect(nid) else {
                continue;
            };
            let tstyle: TextStyle = node.style_ref().get_text();
            let rects: Vec<Rect> =
                compute_text_selection_rects(content.as_str(), tstyle, screen_rect, (s, e));
            for rect in rects.iter() {
                if pos.get_x() >= rect.get_x() - pad
                    && pos.get_x() <= rect.right() + pad
                    && pos.get_y() >= rect.get_y() - pad
                    && pos.get_y() <= rect.bottom() + pad
                {
                    return true;
                }
            }
        }
        false
    }

    /// Clears any active text selection and repaints all previously selected nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    pub fn clear_text_selection(&mut self) {
        self.set_text_selection(None);
    }

    /// Extracts the active selected UTF-8 text, optionally requiring the selection to reside inside `container`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `Option<NodeId>` - Optional ancestor container constraint.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Extracted selected text with `\n` inserted between distinct visual rows.
    #[must_use]
    fn extract_selected_text_filtered(&self, container: Option<NodeId>) -> Option<String> {
        let sel: SelectionState = self.text_selection()?;
        if sel.is_empty() {
            return None;
        }
        if let Some(root) = container
            && !self.is_descendant_of(sel.get_anchor_node(), root)
        {
            return None;
        }
        let spans: &[(NodeId, usize, usize)] = self.text_selection_spans_ref();
        if spans.is_empty() {
            return None;
        }
        if spans.len() == 1 {
            let (nid, source_val, event_ref): (NodeId, usize, usize) = spans[0];
            if let Some(root) = container
                && !self.is_descendant_of(nid, root)
            {
                return None;
            }
            let node: &SceneNode = self.get_node(nid)?;
            let NodeKind::Text(content) = node.get_kind() else {
                return None;
            };
            let extracted: &str = extract_char_range(content.as_str(), source_val, event_ref);
            return if extracted.is_empty() {
                None
            } else {
                Some(extracted.to_string())
            };
        }
        let mut out: String = String::new();
        let mut prev_emitted_node: Option<NodeId> = None;
        let last_span_idx: usize = spans.len().saturating_sub(1);
        for (idx, &(nid, scale_val, error_val)) in spans.iter().enumerate() {
            if let Some(root) = container
                && !self.is_descendant_of(nid, root)
            {
                continue;
            }
            let Some(node) = self.get_node(nid) else {
                continue;
            };
            let NodeKind::Text(content) = node.get_kind() else {
                continue;
            };
            let part: &str = extract_char_range(content.as_str(), scale_val, error_val);
            let is_middle_empty: bool = part.is_empty() && idx > 0 && idx < last_span_idx;
            if part.is_empty() && !is_middle_empty {
                continue;
            }
            if let Some(prev_id) = prev_emitted_node
                && self.is_new_visual_row(prev_id, nid)
            {
                out.push('\n');
            }
            out.push_str(part);
            prev_emitted_node = Some(nid);
        }
        if out.is_empty() { None } else { Some(out) }
    }

    /// Returns the currently selected UTF-8 substring across one or more live text nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Selected text string, or `None` when no text is selected.
    #[must_use]
    pub fn get_selected_text(&self) -> Option<String> {
        if let Some(focused) = self.get_focus().focused_node()
            && let Some(node) = self.get_node(focused)
            && let NodeKind::Input(state) = node.get_kind()
            && let Some(input_sel) = state.selected_text()
        {
            return Some(input_sel.to_string());
        }
        self.extract_selected_text_filtered(None)
    }

    /// Returns the currently selected UTF-8 substring only when the active selection lies inside `container`'s subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Container root node handle.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Selected text within `container`, or `None`.
    #[must_use]
    pub fn get_selected_text_within(&self, container: NodeId) -> Option<String> {
        self.extract_selected_text_filtered(Some(container))
    }

    /// Selects all selectable text across `id`'s active selectable container scope (excluding `TextSelectMode::None` descendants).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Target text or selectable container node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one non-empty selectable text node was selected.
    pub fn select_all_text(&mut self, id: NodeId) -> bool {
        if !self.is_node_selectable(id) {
            return false;
        }
        let nodes: Vec<NodeId> = self.selectable_scope_text_nodes(id);
        let Some(&first_id) = nodes.first() else {
            return false;
        };
        let Some(&last_id) = nodes.last() else {
            return false;
        };
        let last_len: usize = self
            .get_node(last_id)
            .and_then(|node: &SceneNode| {
                if let NodeKind::Text(content) = node.get_kind() {
                    Some(content.chars().count())
                } else {
                    None
                }
            })
            .unwrap_or(0);
        if nodes.len() == 1 && last_len == 0 {
            return false;
        }
        self.set_text_selection(Some(SelectionState::new(first_id, 0, last_id, last_len)));
        true
    }

    /// Selects the full visual row containing selectable text node `id` (used for triple-click across multi-span lines).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scene tree.
    /// - `NodeId` - Clicked selectable text node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a non-empty visual line selection was applied.
    pub(crate) fn select_line_text(&mut self, id: NodeId) -> bool {
        if !self.is_node_selectable(id) {
            return false;
        }
        let nodes: Vec<NodeId> = self.selectable_scope_text_nodes(id);
        let Some(pos) = nodes
            .iter()
            .position(|target_node_id: &NodeId| *target_node_id == id)
        else {
            return false;
        };
        let mut start_idx: usize = pos;
        while start_idx > 0 && !self.is_new_visual_row(nodes[start_idx - 1], id) {
            start_idx -= 1;
        }
        let mut end_idx: usize = pos;
        while end_idx + 1 < nodes.len() && !self.is_new_visual_row(id, nodes[end_idx + 1]) {
            end_idx += 1;
        }
        let first_id: NodeId = nodes[start_idx];
        let last_id: NodeId = nodes[end_idx];
        let last_len: usize = self
            .get_node(last_id)
            .and_then(|node: &SceneNode| {
                if let NodeKind::Text(content) = node.get_kind() {
                    Some(content.chars().count())
                } else {
                    None
                }
            })
            .unwrap_or(0);
        if first_id == last_id && last_len == 0 {
            return false;
        }
        self.set_text_selection(Some(SelectionState::new(first_id, 0, last_id, last_len)));
        true
    }

    /// Hit-tests `pos` across all selectable `NodeKind::Text` nodes in `anchor_or_hit`'s scope, resolving exact or nearest visual row and character index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene tree reference.
    /// - `NodeId` - Anchor text node or selectable container node.
    /// - `Point` - Screen-space logical pointer coordinates.
    ///
    /// # Returns
    ///
    /// - `Option<(NodeId, usize)>` - Resolved `(node_id, char_index)` within the selectable scope.
    #[must_use]
    pub(crate) fn hit_test_selectable_scope(
        &self,
        anchor_or_hit: NodeId,
        pos: Point,
    ) -> Option<(NodeId, usize)> {
        let nodes: Vec<NodeId> = self.selectable_scope_text_nodes(anchor_or_hit);
        if nodes.is_empty() {
            return None;
        }
        let mut rects: Vec<(NodeId, Rect, TextStyle, usize)> = Vec::with_capacity(nodes.len());
        let mut overall_min_y: f32 = f32::INFINITY;
        let mut overall_max_y: f32 = f32::NEG_INFINITY;
        for &nid in nodes.iter() {
            let Some(node) = self.get_node(nid) else {
                continue;
            };
            let NodeKind::Text(content) = node.get_kind() else {
                continue;
            };
            let Some(rect) = self.text_node_screen_content_rect(nid) else {
                continue;
            };
            let tstyle: TextStyle = node.style_ref().get_text();
            if pos.get_x() >= rect.get_x()
                && pos.get_x() <= rect.right()
                && pos.get_y() >= rect.get_y()
                && pos.get_y() <= rect.bottom()
            {
                let ch: usize = hit_test_text_char(content.as_str(), tstyle, rect, pos);
                return Some((nid, ch));
            }
            if rect.get_y() < overall_min_y {
                overall_min_y = rect.get_y();
            }
            if rect.bottom() > overall_max_y {
                overall_max_y = rect.bottom();
            }
            rects.push((nid, rect, tstyle, content.chars().count()));
        }
        if rects.is_empty() {
            return None;
        }
        if pos.get_y() < overall_min_y - 4.0 {
            return Some((rects[0].0, 0));
        }
        if pos.get_y() > overall_max_y + 4.0 {
            let last: (NodeId, Rect, TextStyle, usize) = rects[rects.len() - 1];
            return Some((last.0, last.3));
        }
        let mut min_dy: f32 = f32::INFINITY;
        for &(_, rect, _, _) in rects.iter() {
            let dy: f32 = if pos.get_y() < rect.get_y() {
                rect.get_y() - pos.get_y()
            } else if pos.get_y() > rect.bottom() {
                pos.get_y() - rect.bottom()
            } else {
                0.0
            };
            if dy < min_dy {
                min_dy = dy;
            }
        }
        let mut best: Option<(NodeId, Rect, TextStyle, f32, f32)> = None;
        for &(nid, rect, tstyle, _) in rects.iter() {
            let dy: f32 = if pos.get_y() < rect.get_y() {
                rect.get_y() - pos.get_y()
            } else if pos.get_y() > rect.bottom() {
                pos.get_y() - rect.bottom()
            } else {
                0.0
            };
            if dy > min_dy + 2.0 {
                continue;
            }
            let dx: f32 = if pos.get_x() < rect.get_x() {
                rect.get_x() - pos.get_x()
            } else if pos.get_x() > rect.right() {
                pos.get_x() - rect.right()
            } else {
                0.0
            };
            let better: bool = match best {
                None => true,
                Some((_, _, _, b_dx, b_dy)) => dx < b_dx || (dx == b_dx && dy < b_dy),
            };
            if better {
                best = Some((nid, rect, tstyle, dx, dy));
            }
        }
        let (best_nid, best_rect, best_style, _, _): (NodeId, Rect, TextStyle, f32, f32) = best?;
        let best_node: &SceneNode = self.get_node(best_nid)?;
        let NodeKind::Text(content) = best_node.get_kind() else {
            return None;
        };
        if !pos.get_x().is_finite()
            || !pos.get_y().is_finite()
            || !best_rect.get_y().is_finite()
            || !best_rect.get_height().is_finite()
        {
            return None;
        }
        let min_y: f32 = best_rect.get_y() + 0.5;
        let max_y: f32 = (best_rect.bottom() - 0.5).max(min_y);
        let clamped_y: f32 = pos.get_y().clamp(min_y, max_y);
        let ch: usize = hit_test_text_char(
            content.as_str(),
            best_style,
            best_rect,
            Point::new(pos.get_x(), clamped_y),
        );
        Some((best_nid, ch))
    }
}

/// RAII depth-tracking methods for `SceneBorrowGuard`.
impl SceneBorrowGuard {
    /// Increments the thread-local `SceneTree` borrow depth and returns a guard that decrements it on drop.
    ///
    /// # Returns
    ///
    /// - `Self` - Active borrow depth guard.
    #[inline(always)]
    pub(crate) fn enter() -> Self {
        let _: Result<(), _> = SCENE_BORROW_DEPTH.try_with(|depth: &Cell<u32>| {
            depth.set(depth.get().saturating_add(1));
        });
        Self
    }
}

/// Decrements the thread-local `SceneTree` borrow depth on scope exit.
impl Drop for SceneBorrowGuard {
    /// Decrements the active thread-local `SceneTree` borrow counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    #[inline(always)]
    fn drop(&mut self) {
        let _: Result<(), _> = SCENE_BORROW_DEPTH.try_with(|depth: &Cell<u32>| {
            depth.set(depth.get().saturating_sub(1));
        });
    }
}

/// Restores the suspended `ACTIVE_MOUNT_TREE` entry on closure exit or unwind.
impl Drop for MountBatchRestoreGuard {
    /// Reinstates `saved` into `ACTIVE_MOUNT_TREE` when present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    #[inline(always)]
    fn drop(&mut self) {
        let Self { saved } = self;
        if let Some(entry) = saved.take() {
            let _: Result<(), _> =
                ACTIVE_MOUNT_TREE.try_with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| {
                    slot.set(Some(entry));
                });
        }
    }
}

/// Restores the outer `ACTIVE_MOUNT_TREE` slot when `SceneHandle::with_mount_batch` exits or unwinds.
impl Drop for MountBatchOuterGuard {
    /// Restores `previous` into `ACTIVE_MOUNT_TREE`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    #[inline(always)]
    fn drop(&mut self) {
        let Self { previous } = self;
        let _: Result<(), _> =
            ACTIVE_MOUNT_TREE.try_with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| {
                slot.set(*previous);
            });
    }
}

/// Shared scene handle operations enabling surgical reactive node updates.
impl SceneHandle {
    /// Creates a new `SceneHandle` wrapping a fresh `SceneTree`.
    ///
    /// # Returns
    ///
    /// - `Self` - Shared scene handle.
    #[must_use]
    pub fn new_tree() -> Self {
        let inner: Rc<SceneHandleInner> = Rc::new(SceneHandleInner {
            tree: RefCell::new(SceneTree::default()),
            has_deferred: Cell::new(false),
            has_error_boundaries: Cell::new(false),
            has_pending_interactions: Cell::new(false),
            deferred_writes: RefCell::new(Vec::new()),
        });
        let weak_inner: Weak<SceneHandleInner> = Rc::downgrade(&inner);
        let _: Result<(), _> =
            LAST_AMBIENT_SCENE.try_with(|slot: &RefCell<Weak<SceneHandleInner>>| {
                if let Ok(mut guard) = slot.try_borrow_mut() {
                    *guard = weak_inner;
                }
            });
        Self { inner }
    }

    /// Returns `true` when at least one scene-tree error boundary is currently mounted (1-cycle zero-borrow check).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether any error boundary is active in this scene.
    #[must_use]
    #[inline(always)]
    pub fn has_error_boundaries(&self) -> bool {
        let Self { inner } = self;
        inner.has_error_boundaries.get()
    }

    /// Registers an error boundary tripper on `host` and raises the fast-path `has_error_boundaries` flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Boundary host container node.
    /// - `Rc<ErrorBoundaryTripper>` - Tripper invoked when a descendant panics.
    pub fn register_error_boundary(&self, host: NodeId, tripper: Rc<ErrorBoundaryTripper>) {
        let Self { inner } = self;
        inner.has_error_boundaries.set(true);
        self.mutate(move |tree: &mut SceneTree| {
            tree.register_error_boundary(host, tripper);
        });
    }

    /// Unregisters the error boundary on `host` and clears `has_error_boundaries` when no boundaries remain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Boundary host container node.
    pub fn unregister_error_boundary(&self, host: NodeId) {
        let remaining: bool = self.with_write(
            |tree: &mut SceneTree| {
                tree.unregister_error_boundary(host);
                tree.has_error_boundaries()
            },
            true,
        );
        let Self { inner } = self;
        inner.has_error_boundaries.set(remaining);
    }

    /// Resolves the innermost enclosing scene error boundary for `target` without allocating.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Descendant or boundary host node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<Rc<ErrorBoundaryTripper>>` - Enclosing boundary tripper if `target` sits inside a boundary.
    #[must_use]
    pub fn find_enclosing_error_boundary(
        &self,
        target: NodeId,
    ) -> Option<Rc<ErrorBoundaryTripper>> {
        if !self.has_error_boundaries() {
            return None;
        }
        self.with_read(
            |tree: &SceneTree| tree.find_enclosing_error_boundary(target),
            None,
        )
    }

    /// Returns `true` when re-entrant scene mutations are queued awaiting flush.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether deferred scene mutations are pending.
    #[must_use]
    #[inline(always)]
    pub fn has_deferred_writes(&self) -> bool {
        let Self { inner } = self;
        inner.has_deferred.get()
    }

    /// Executes all queued re-entrant scene mutations under an already-held mutable `SceneTree` borrow.
    ///
    /// # Arguments
    ///
    /// - `&SceneHandleInner` - Shared scene storage holding the deferred queue.
    /// - `&mut SceneTree` - Active mutable scene tree borrow.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of deferred mutations executed.
    fn drain_deferred_locked(inner: &SceneHandleInner, tree: &mut SceneTree) -> usize {
        let mut executed: usize = 0;
        for _ in 0..MAX_FLUSH_ITERATIONS {
            let batch: Vec<DeferredSceneWrite> = match inner.deferred_writes.try_borrow_mut() {
                Ok(mut queue) => {
                    inner.has_deferred.set(false);
                    if queue.is_empty() {
                        break;
                    }
                    take(&mut *queue)
                }
                Err(_) => break,
            };
            for op in batch.into_iter() {
                op(tree);
                executed = executed.saturating_add(1);
            }
            if !inner.has_deferred.get() {
                break;
            }
        }
        inner
            .has_pending_interactions
            .set(!tree.pending_interaction_events.is_empty());
        executed
    }

    /// Executes any pending re-entrant scene mutations queued while `SceneTree` was borrowed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of deferred mutations executed (`0` if queue is empty or tree is still borrowed).
    pub fn flush_deferred_writes(&self) -> usize {
        let Self { inner } = self;
        if !inner.has_deferred.get() {
            return 0;
        }
        let executed: usize = match inner.tree.try_borrow_mut() {
            Ok(mut guard) => {
                let _depth: SceneBorrowGuard = SceneBorrowGuard::enter();
                Self::drain_deferred_locked(inner, &mut guard)
            }
            Err(_) => return 0,
        };
        if !is_scene_borrowed() && !panicking() && has_deferred_effect_flush() {
            self.flush_after_outer_borrow();
        }
        executed
    }

    /// Checks whether deferred writes or deferred reactive effects need flushing after an outer borrow drops.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    #[inline(always)]
    fn finish_outer_borrow(&self) {
        if is_scene_borrowed() || panicking() {
            return;
        }
        let Self { inner } = self;
        if !inner.has_deferred.get() && !has_deferred_effect_flush() {
            return;
        }
        self.flush_after_outer_borrow();
    }

    /// Drains interleaved deferred scene writes and deferred reactive effect flushes once no `SceneTree` borrow is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    #[cold]
    fn flush_after_outer_borrow(&self) {
        let Self { inner } = self;
        for _ in 0..MAX_FLUSH_ITERATIONS {
            let drained_writes: usize = if inner.has_deferred.get() {
                match inner.tree.try_borrow_mut() {
                    Ok(mut guard) => {
                        let _depth: SceneBorrowGuard = SceneBorrowGuard::enter();
                        Self::drain_deferred_locked(inner, &mut guard)
                    }
                    Err(_) => 0,
                }
            } else {
                0
            };
            let flushed_updates: bool = if take_deferred_effect_flush() {
                core_after_scene_borrow_release();
                true
            } else {
                false
            };
            if drained_writes == 0 && !flushed_updates && !inner.has_deferred.get() {
                break;
            }
        }
    }

    /// Mutates the underlying `SceneTree` immediately when unborrowed (zero allocations) or queues `operation` re-entrantly until the outer borrow unwinds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `CallbackFn` - Guaranteed-delivery scene mutation closure.
    pub fn mutate<CallbackFn>(&self, operation: CallbackFn)
    where
        CallbackFn: FnOnce(&mut SceneTree) + 'static,
    {
        let Self { inner } = self;
        let inner_addr: usize = Rc::as_ptr(inner) as usize;
        let batch_hit: Option<(usize, NonNull<SceneTree>)> =
            ACTIVE_MOUNT_TREE.with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| {
                if let Some((active_addr, _ptr)) = slot.get()
                    && active_addr == inner_addr
                {
                    slot.take()
                } else {
                    None
                }
            });
        if let Some((addr, mut tree_ptr)) = batch_hit {
            let _restore: MountBatchRestoreGuard = MountBatchRestoreGuard {
                saved: Some((addr, tree_ptr)),
            };
            let tree_mut: &mut SceneTree = unsafe { tree_ptr.as_mut() };
            operation(tree_mut);
            return;
        }
        let ran_inline: bool = {
            match inner.tree.try_borrow_mut() {
                Ok(mut guard) => {
                    let _depth: SceneBorrowGuard = SceneBorrowGuard::enter();
                    operation(&mut guard);
                    if inner.has_deferred.get() {
                        let _: usize = Self::drain_deferred_locked(inner, &mut guard);
                    } else {
                        inner
                            .has_pending_interactions
                            .set(!guard.pending_interaction_events.is_empty());
                    }
                    true
                }
                Err(_) => {
                    if let Ok(mut queue) = inner.deferred_writes.try_borrow_mut() {
                        queue.push(Box::new(operation));
                        inner.has_deferred.set(true);
                    }
                    notify_frame_needed();
                    false
                }
            }
        };
        if ran_inline {
            self.finish_outer_borrow();
        }
    }

    /// Returns `true` when deferred interaction teardown callbacks are queued inside `SceneTree` (1-cycle zero-borrow check).
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `take_pending_interaction_events` has callbacks to drain.
    #[must_use]
    #[inline(always)]
    pub(crate) fn has_pending_interaction_events(&self) -> bool {
        let Self { inner } = self;
        inner.has_pending_interactions.get()
    }

    /// Drains any deferred interaction teardown callbacks queued inside the retained `SceneTree`.
    ///
    /// # Returns
    ///
    /// - `Vec<(EventHandler, Event)>` - Ordered callbacks ready to invoke outside any tree borrow.
    pub(crate) fn take_pending_interaction_events(&self) -> Vec<(EventHandler, Event)> {
        let Self { inner } = self;
        if !inner.has_pending_interactions.get() {
            return Vec::new();
        }
        self.with_write(SceneTree::take_pending_interaction_events, Vec::new())
    }

    /// Updates virtualized scroll metrics `(scroll_y, content_height)` on `id` for accurate scrollbar thumbs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target virtualized scroll container.
    /// - `f32` - Active virtual vertical scroll offset in logical pixels.
    /// - `f32` - Total virtualized content height in logical pixels.
    pub fn set_virtual_scroll(&self, id: NodeId, scroll_y: f32, content_height: f32) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_virtual_scroll(id, scroll_y, content_height);
        });
    }

    /// Computes screen-space logical bounds for `id` subtracting ancestor scroll offsets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Screen-space bounds if the node is alive.
    #[must_use]
    pub fn node_screen_bounds(&self, id: NodeId) -> Option<Rect> {
        self.with_read(|tree: &SceneTree| tree.node_screen_bounds(id), None)
    }

    /// Starts or replaces a smooth paint/transform transition on the target node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeTransition` - Transition specification to run.
    pub fn start_transition(&self, transition: NodeTransition) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.start_transition(transition);
        });
    }

    /// Marks `id` dirty with `mask` for incremental repainting.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `u16` - Dirty flag bits.
    pub fn mark_dirty(&self, id: NodeId, mask: u16) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.mark_dirty(id, mask);
        });
    }

    /// Replaces all children of `parent` via O(delta) common-prefix/suffix intrusive splice and finalizes disposed cleanups and `Lifecycle` hooks outside the tree borrow.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Parent container node.
    /// - `&[NodeId]` - Replacement ordered children slice.
    pub fn replace_children_safe(&self, parent: NodeId, new_children: &[NodeId]) {
        let (cleanups, observers, owner_tags): DisposedSubtreePayload = self.with_write(
            |tree: &mut SceneTree| {
                if tree.get_node(parent).is_none() {
                    return (Vec::new(), Vec::new(), Vec::new());
                }
                let parent_idx: usize = parent.as_usize();
                let old_count: usize = tree.get_topology()[parent_idx].get_child_count() as usize;
                let new_len: usize = new_children.len();
                let mut prefix_len: usize = 0;
                let mut cur_u32: u32 = tree.get_topology()[parent_idx].get_first_child();
                while prefix_len < new_len && cur_u32 != NODE_INDEX_NONE {
                    let cand: NodeId = new_children[prefix_len];
                    let ci: usize = cur_u32 as usize;
                    if cand.as_usize() == ci
                        && tree.get_meta()[ci].get_generation() == cand.get_generation()
                    {
                        prefix_len += 1;
                        cur_u32 = tree.get_topology()[ci].get_next_sibling();
                    } else {
                        break;
                    }
                }
                if prefix_len == old_count && prefix_len == new_len {
                    return (Vec::new(), Vec::new(), Vec::new());
                }
                let max_suffix: usize = (old_count - prefix_len).min(new_len - prefix_len);
                let mut suffix_len: usize = 0;
                let mut suffix_first_u32: u32 = NODE_INDEX_NONE;
                let mut tail_u32: u32 = tree.get_topology()[parent_idx].get_last_child();
                while suffix_len < max_suffix && tail_u32 != NODE_INDEX_NONE {
                    let cand: NodeId = new_children[new_len - 1 - suffix_len];
                    let ti: usize = tail_u32 as usize;
                    if cand.as_usize() == ti
                        && tree.get_meta()[ti].get_generation() == cand.get_generation()
                    {
                        suffix_first_u32 = tail_u32;
                        suffix_len += 1;
                        tail_u32 = tree.get_topology()[ti].get_prev_sibling();
                    } else {
                        break;
                    }
                }
                let old_mid_count: usize = old_count - prefix_len - suffix_len;
                let new_mid: &[NodeId] = &new_children[prefix_len..new_len - suffix_len];
                let mut old_mid: Vec<NodeId> = {
                    let SceneTree {
                        replace_old_scratch,
                        ..
                    } = tree;
                    take(replace_old_scratch)
                };
                old_mid.clear();
                old_mid.reserve(old_mid_count);
                let mut walk_u32: u32 = cur_u32;
                for _ in 0..old_mid_count {
                    if walk_u32 == NODE_INDEX_NONE {
                        break;
                    }
                    let wi: usize = walk_u32 as usize;
                    old_mid.push(NodeId::new(walk_u32, tree.get_meta()[wi].get_generation()));
                    walk_u32 = tree.get_topology()[wi].get_next_sibling();
                }
                let mut all_cleanups: Vec<Box<dyn FnOnce()>> = Vec::new();
                let mut all_obs: Vec<(NodeId, Rc<dyn Lifecycle>)> = Vec::new();
                let mut all_owner_tags: Vec<u64> = Vec::new();
                if new_mid.is_empty() {
                    for &old_child in old_mid.iter() {
                        tree.dispose_subtree_collect_into(
                            old_child,
                            &mut all_cleanups,
                            &mut all_obs,
                            &mut all_owner_tags,
                        );
                    }
                } else if old_mid.len() > REPLACE_CHILDREN_LINEAR_MAX
                    && new_mid.len() > REPLACE_CHILDREN_LINEAR_MAX
                {
                    let keep_epoch: u32 = tree.stamp_keep_nodes(new_mid);
                    for &old_child in old_mid.iter() {
                        if !tree.is_node_keep_stamped(old_child, keep_epoch) {
                            tree.dispose_subtree_collect_into(
                                old_child,
                                &mut all_cleanups,
                                &mut all_obs,
                                &mut all_owner_tags,
                            );
                        }
                    }
                } else {
                    for &old_child in old_mid.iter() {
                        if !new_mid.contains(&old_child) {
                            tree.dispose_subtree_collect_into(
                                old_child,
                                &mut all_cleanups,
                                &mut all_obs,
                                &mut all_owner_tags,
                            );
                        }
                    }
                }
                for &old_child in old_mid.iter() {
                    let oi: usize = old_child.as_usize();
                    if tree.get_node(old_child).is_some()
                        && tree.get_topology()[oi].get_parent() == parent_idx as u32
                    {
                        tree.unlink_child_at(parent_idx, oi);
                    }
                }
                old_mid.clear();
                {
                    let SceneTree {
                        replace_old_scratch,
                        ..
                    } = tree;
                    *replace_old_scratch = old_mid;
                }
                for &child in new_mid.iter() {
                    if child == parent || tree.get_node(child).is_none() {
                        continue;
                    }
                    let child_idx: usize = child.as_usize();
                    let prev_parent: u32 = tree.get_topology()[child_idx].get_parent();
                    if prev_parent != NODE_INDEX_NONE {
                        if child_idx as u32 == suffix_first_u32 {
                            suffix_first_u32 = tree.get_topology()[child_idx].get_next_sibling();
                        }
                        let prev_parent_id: Option<NodeId> = tree
                            .get_nodes()
                            .get(child_idx)
                            .and_then(SceneNode::parent_id);
                        if prev_parent as usize != parent_idx {
                            tree.record_subtree_logical_damage(child);
                        }
                        tree.unlink_child_at(prev_parent as usize, child_idx);
                        if let Some(old_parent_id) = prev_parent_id
                            && old_parent_id != parent
                        {
                            tree.mark_dirty(old_parent_id, DIRTY_CHILDREN_CHANGE_MASK);
                        }
                    }
                    tree.link_child_before_at(parent_idx, parent, suffix_first_u32, child_idx);
                }
                tree.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
                (all_cleanups, all_obs, all_owner_tags)
            },
            (Vec::new(), Vec::new(), Vec::new()),
        );
        finalize_disposed_subtree(cleanups, observers, owner_tags);
    }

    /// Immediately tears down a fullscreen or modal `Portal`'s mounted subtree, hides the portal, marks full damage, and wakes the frame pump.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle.
    /// - `NodeId` - Portal node handle to dismiss immediately.
    pub fn dismiss_portal_immediate(&self, portal: NodeId) {
        self.replace_children_safe(portal, &[]);
        self.with_write(
            |tree: &mut SceneTree| {
                tree.cancel_subtree_transitions(portal);
                tree.clear_subtree_hover(portal);
                if let Some(node) = tree.get_node_mut(portal) {
                    let computed_style: &mut Style = node.get_mut_style();
                    computed_style.get_mut_layout().set_display(Display::None);
                    computed_style
                        .get_mut_paint()
                        .set_pointer_events(PointerEvents::None)
                        .set_opacity(0.0);
                }
                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                tree.mark_dirty(portal, dirty_l | DIRTY_PAINT);
                tree.set_full_damage_pending(true);
                tree.clear_dirty_paint_queue();
            },
            (),
        );
        notify_frame_needed();
    }

    /// Removes `child` from `parent`, disposes its subtree, and invokes `on_unmount`/`on_destroy` outside any scene borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Parent container handle.
    /// - `NodeId` - Child subtree root handle to remove and destroy.
    pub fn remove_and_dispose_child(&self, parent: NodeId, child: NodeId) {
        let (cleanups, observers, owner_tags): DisposedSubtreePayload = self.with_write(
            |tree: &mut SceneTree| {
                let out: DisposedSubtreePayload = tree.dispose_subtree_collect(child);
                tree.mark_dirty(parent, DIRTY_CHILDREN_CHANGE_MASK);
                out
            },
            (Vec::new(), Vec::new(), Vec::new()),
        );
        finalize_disposed_subtree(cleanups, observers, owner_tags);
    }

    /// Mutates a node's `Style` in place under one write lock, marking only minimal dirty flags when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - In-place style mutator closure receiving `&mut Style`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the node existed and its style changed.
    pub fn mutate_style<CallbackFn>(&self, id: NodeId, mutator: CallbackFn) -> bool
    where
        CallbackFn: FnOnce(&mut Style),
    {
        self.with_write(|tree: &mut SceneTree| tree.mutate_style(id, mutator), false)
    }

    /// Freezes a subtree visually (`Display::None`), cancels its transitions, and dispatches `Lifecycle::on_freeze` outside any scene borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Subtree root handle to freeze.
    pub fn freeze_subtree(&self, root: NodeId) {
        request_cancel_scroll_inertia();
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self.with_write(
            |tree: &mut SceneTree| {
                let obs: Vec<(NodeId, Rc<dyn Lifecycle>)> = tree.collect_subtree_lifecycles(root);
                tree.cancel_subtree_transitions(root);
                let changed: bool = if let Some(node) = tree.get_node_mut(root) {
                    let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                    if layout.get_display() == Display::None {
                        false
                    } else {
                        layout.set_display(Display::None);
                        true
                    }
                } else {
                    false
                };
                if changed {
                    tree.record_subtree_logical_damage(root);
                    tree.clear_subtree_hover(root);
                    tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                }
                obs
            },
            Vec::new(),
        );
        dispatch_lifecycle_freeze(&observers);
    }

    /// Freezes a subtree immediately for lifecycle/effects while animating its visual exit to `Display::None`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Subtree root handle to freeze and animate out.
    /// - `NodeTransition` - Exit transition specification (`hide_on_complete` is enforced).
    pub fn freeze_subtree_animated(&self, root: NodeId, exit_transition: NodeTransition) {
        request_cancel_scroll_inertia();
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self.with_write(
            |tree: &mut SceneTree| {
                let obs: Vec<(NodeId, Rc<dyn Lifecycle>)> = tree.collect_subtree_lifecycles(root);
                tree.cancel_subtree_transitions(root);
                let mut demoted_fixed: bool = false;
                let mut prev_z: i32 = 0;
                if let Some(node) = tree.get_node_mut(root) {
                    let is_portal: bool = matches!(node.get_kind(), NodeKind::Portal);
                    let computed_style: &mut Style = node.get_mut_style();
                    prev_z = computed_style.layout_ref().get_z_index();
                    demoted_fixed =
                        !is_portal && computed_style.layout_ref().get_position() == Position::Fixed;
                    computed_style
                        .get_mut_layout()
                        .set_position(Position::Absolute)
                        .set_top(Some(0.0))
                        .set_right(Some(0.0))
                        .set_bottom(None)
                        .set_left(Some(0.0))
                        .set_z_index(0);
                    computed_style
                        .get_mut_paint()
                        .set_pointer_events(PointerEvents::None);
                }
                if prev_z != 0 {
                    let parent_idx: u32 = tree.get_topology()[root.as_usize()].get_parent();
                    if parent_idx != NODE_INDEX_NONE {
                        tree.sync_parent_nonzero_z(parent_idx as usize, prev_z, 0);
                    }
                }
                tree.clear_subtree_hover(root);
                if demoted_fixed {
                    tree.sync_portal_registration(root, false);
                }
                let mut hide_transition: NodeTransition = exit_transition;
                let _: &mut NodeTransition = hide_transition.set_hide_on_complete(true);
                tree.start_transition(hide_transition);
                tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                obs
            },
            Vec::new(),
        );
        dispatch_lifecycle_freeze(&observers);
    }

    /// Resumes a previously frozen subtree (`Display::Flex`) and dispatches `Lifecycle::on_resume` outside any scene borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Subtree root handle to resume.
    pub fn resume_subtree(&self, root: NodeId) {
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self.with_write(
            |tree: &mut SceneTree| {
                let mut unhidden: bool = false;
                if let Some(node) = tree.get_node_mut(root) {
                    let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                    if layout.get_display() == Display::None {
                        layout.set_display(Display::Flex);
                        unhidden = true;
                    }
                }
                if unhidden {
                    tree.mark_dirty(root, DIRTY_LAYOUT | DIRTY_PAINT);
                } else {
                    tree.mark_dirty(root, DIRTY_PAINT);
                }
                tree.collect_subtree_lifecycles(root)
            },
            Vec::new(),
        );
        dispatch_lifecycle_resume(&observers);
    }

    /// Dispatches `Lifecycle::on_activate` across all observers in the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Subtree root handle becoming active.
    pub fn activate_subtree(&self, root: NodeId) {
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self.with_read(
            |tree: &SceneTree| tree.collect_subtree_lifecycles(root),
            Vec::new(),
        );
        dispatch_lifecycle_activate(&observers);
    }

    /// Dispatches `Lifecycle::on_update` across all observers in the subtree rooted at `root`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Subtree root handle receiving updates.
    pub fn update_subtree(&self, root: NodeId) {
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self.with_read(
            |tree: &SceneTree| tree.collect_subtree_lifecycles(root),
            Vec::new(),
        );
        dispatch_lifecycle_update(&observers);
    }

    /// Dispatches `SystemEvent::Appear` to all `Lifecycle` observers and owner-tagged hooks within `root`'s subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Page or component subtree root handle becoming visible.
    pub fn emit_subtree_appear(&self, root: NodeId) {
        let has_hooks: bool = has_any_system_event_listeners();
        let (observers, owner_tags): SubtreeLifecycleTargets = self.with_read(
            |tree: &SceneTree| {
                if tree.get_live_lifecycle_count() == 0 && !has_hooks {
                    return (Vec::new(), Vec::new());
                }
                let obs: Vec<(NodeId, Rc<dyn Lifecycle>)> = if tree.get_live_lifecycle_count() > 0 {
                    tree.collect_subtree_lifecycles(root)
                } else {
                    Vec::new()
                };
                let tags: Vec<u64> = if has_hooks {
                    tree.collect_subtree_owner_tags(root)
                } else {
                    Vec::new()
                };
                (obs, tags)
            },
            (Vec::new(), Vec::new()),
        );
        if observers.is_empty() && owner_tags.is_empty() {
            return;
        }
        let system_event: SystemEvent = SystemEvent::Appear;
        if !observers.is_empty() {
            dispatch_lifecycle_system_event(&observers, &system_event);
        }
        if !owner_tags.is_empty() {
            dispatch_system_event_to_owner_tags(&owner_tags, &system_event);
        }
    }

    /// Dispatches `SystemEvent::Disappear` to all `Lifecycle` observers and owner-tagged hooks within `root`'s subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Page or component subtree root handle ceasing to be visible.
    pub fn emit_subtree_disappear(&self, root: NodeId) {
        let has_hooks: bool = has_any_system_event_listeners();
        let (observers, owner_tags): SubtreeLifecycleTargets = self.with_read(
            |tree: &SceneTree| {
                if tree.get_live_lifecycle_count() == 0 && !has_hooks {
                    return (Vec::new(), Vec::new());
                }
                let obs: Vec<(NodeId, Rc<dyn Lifecycle>)> = if tree.get_live_lifecycle_count() > 0 {
                    tree.collect_subtree_lifecycles(root)
                } else {
                    Vec::new()
                };
                let tags: Vec<u64> = if has_hooks {
                    tree.collect_subtree_owner_tags(root)
                } else {
                    Vec::new()
                };
                (obs, tags)
            },
            (Vec::new(), Vec::new()),
        );
        if observers.is_empty() && owner_tags.is_empty() {
            return;
        }
        let system_event: SystemEvent = SystemEvent::Disappear;
        if !observers.is_empty() {
            dispatch_lifecycle_system_event(&observers, &system_event);
        }
        if !owner_tags.is_empty() {
            dispatch_system_event_to_owner_tags(&owner_tags, &system_event);
        }
    }

    /// Returns `true` if any node transition is currently active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether animations are running.
    #[must_use]
    pub fn has_active_transitions(&self) -> bool {
        self.with_read(SceneTree::has_active_transitions, false)
    }

    /// Returns the currently selected text substring across the retained scene, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Active selected UTF-8 text.
    #[must_use]
    pub fn get_selected_text(&self) -> Option<String> {
        self.with_read(SceneTree::get_selected_text, None)
    }

    /// Returns the currently selected UTF-8 text when the active selection lies inside `container`'s subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Container root node handle.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Active selected UTF-8 text inside `container`.
    #[must_use]
    pub fn get_selected_text_within(&self, container: NodeId) -> Option<String> {
        self.with_read(
            |tree: &SceneTree| tree.get_selected_text_within(container),
            None,
        )
    }

    /// Clears any active text selection across the retained scene.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    pub fn clear_text_selection(&self) {
        self.mutate(SceneTree::clear_text_selection);
    }

    /// Returns `true` when mobile touch-selection handles and floating action toolbar mode are active.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether mobile touch selection mode is active.
    #[must_use]
    pub fn is_touch_selection_active(&self) -> bool {
        self.with_read(SceneTree::is_touch_selection_active, false)
    }

    /// Computes logical screen-space handle and toolbar geometry for an active mobile touch selection.
    ///
    /// # Arguments
    ///
    /// - `Size` - Active logical viewport size.
    ///
    /// # Returns
    ///
    /// - `Option<TouchSelectionOverlayGeometry>` - Resolved overlay geometry when active.
    #[must_use]
    pub fn touch_selection_overlay(&self, viewport: Size) -> Option<TouchSelectionOverlayGeometry> {
        self.with_read(
            |tree: &SceneTree| tree.compute_touch_selection_overlay(viewport),
            None,
        )
    }

    /// Dismisses mobile touch-selection handles, floating toolbar, and any active text or input selection.
    pub fn dismiss_touch_selection(&self) {
        self.mutate(SceneTree::dismiss_touch_selection);
    }

    /// Amortizes `RefCell` borrows and deferred flush checks across an entire component mount subtree under one outer borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle.
    /// - `CallbackFn` - Mount closure whose nested `with_write`/`with_read`/`mutate` calls reuse the single outer borrow.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value produced by `operation`.
    pub fn with_mount_batch<CallbackFn, ReturnValue>(&self, operation: CallbackFn) -> ReturnValue
    where
        CallbackFn: FnOnce() -> ReturnValue,
    {
        let Self { inner } = self;
        let inner_addr: usize = Rc::as_ptr(inner) as usize;
        let already_batched: bool =
            ACTIVE_MOUNT_TREE.with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| {
                slot.get()
                    .is_some_and(|(active_addr, _): (usize, NonNull<SceneTree>)| {
                        active_addr == inner_addr
                    })
            });
        if already_batched {
            return operation();
        }
        let result: ReturnValue = {
            match inner.tree.try_borrow_mut() {
                Ok(mut guard) => {
                    let _depth: SceneBorrowGuard = SceneBorrowGuard::enter();
                    let tree_ptr: NonNull<SceneTree> = NonNull::from(&mut *guard);
                    let prev_slot: Option<(usize, NonNull<SceneTree>)> = ACTIVE_MOUNT_TREE.with(
                        |slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| {
                            slot.replace(Some((inner_addr, tree_ptr)))
                        },
                    );
                    let out: ReturnValue = {
                        let _outer_guard: MountBatchOuterGuard = MountBatchOuterGuard {
                            previous: prev_slot,
                        };
                        operation()
                    };
                    if inner.has_deferred.get() {
                        let _: usize = Self::drain_deferred_locked(inner, &mut guard);
                    } else {
                        inner
                            .has_pending_interactions
                            .set(!guard.pending_interaction_events.is_empty());
                    }
                    out
                }
                Err(_) => return operation(),
            }
        };
        self.finish_outer_borrow();
        result
    }

    /// Executes `operation` with immutable access to the underlying `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle.
    /// - `CallbackFn` - Reader closure.
    /// - `ReturnValue` - Fallback if re-entrantly borrowed.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Closure result or fallback.
    pub fn with_read<CallbackFn, ReturnValue>(
        &self,
        operation: CallbackFn,
        fallback: ReturnValue,
    ) -> ReturnValue
    where
        CallbackFn: FnOnce(&SceneTree) -> ReturnValue,
    {
        let Self { inner } = self;
        let inner_addr: usize = Rc::as_ptr(inner) as usize;
        let batch_hit: Option<(usize, NonNull<SceneTree>)> =
            ACTIVE_MOUNT_TREE.with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| {
                if let Some((active_addr, _ptr)) = slot.get()
                    && active_addr == inner_addr
                {
                    slot.take()
                } else {
                    None
                }
            });
        if let Some((addr, tree_ptr)) = batch_hit {
            let _restore: MountBatchRestoreGuard = MountBatchRestoreGuard {
                saved: Some((addr, tree_ptr)),
            };
            let tree_ref: &SceneTree = unsafe { tree_ptr.as_ref() };
            return operation(tree_ref);
        }
        let result: ReturnValue = {
            match inner.tree.try_borrow() {
                Ok(guard) => {
                    let _depth: SceneBorrowGuard = SceneBorrowGuard::enter();
                    operation(&guard)
                }
                Err(_) => return fallback,
            }
        };
        self.finish_outer_borrow();
        result
    }

    /// Executes `operation` with mutable access to the underlying `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle.
    /// - `CallbackFn` - Mutation closure.
    /// - `ReturnValue` - Fallback if re-entrantly borrowed.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Closure result or fallback.
    pub fn with_write<CallbackFn, ReturnValue>(
        &self,
        operation: CallbackFn,
        fallback: ReturnValue,
    ) -> ReturnValue
    where
        CallbackFn: FnOnce(&mut SceneTree) -> ReturnValue,
    {
        let Self { inner } = self;
        let inner_addr: usize = Rc::as_ptr(inner) as usize;
        let batch_hit: Option<(usize, NonNull<SceneTree>)> =
            ACTIVE_MOUNT_TREE.with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| {
                if let Some((active_addr, _ptr)) = slot.get()
                    && active_addr == inner_addr
                {
                    slot.take()
                } else {
                    None
                }
            });
        if let Some((addr, mut tree_ptr)) = batch_hit {
            let _restore: MountBatchRestoreGuard = MountBatchRestoreGuard {
                saved: Some((addr, tree_ptr)),
            };
            let tree_mut: &mut SceneTree = unsafe { tree_ptr.as_mut() };
            return operation(tree_mut);
        }
        let result: ReturnValue = {
            match inner.tree.try_borrow_mut() {
                Ok(mut guard) => {
                    let _depth: SceneBorrowGuard = SceneBorrowGuard::enter();
                    let out: ReturnValue = operation(&mut guard);
                    if inner.has_deferred.get() {
                        let _: usize = Self::drain_deferred_locked(inner, &mut guard);
                    } else {
                        inner
                            .has_pending_interactions
                            .set(!guard.pending_interaction_events.is_empty());
                    }
                    out
                }
                Err(_) => return fallback,
            }
        };
        self.finish_outer_borrow();
        result
    }

    /// Replaces the compiled `Style` of `node_id` imperatively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `Style` - Replacement compiled style.
    pub fn set_style(&self, node_id: NodeId, style: Style) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_style(node_id, style);
        });
    }

    /// Replaces the text payload of a `Text` node imperatively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target text node handle.
    /// - `String` - Replacement text string.
    pub fn set_text(&self, node_id: NodeId, text: String) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_text(node_id, text);
        });
    }

    /// Replaces the decoded RGBA8 image buffer of an `Image` node imperatively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target image node handle.
    /// - `ImageBuffer` - Replacement decoded RGBA8 buffer.
    pub fn set_image(&self, node_id: NodeId, buffer: ImageBuffer) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_image(node_id, buffer);
        });
    }

    /// Updates the inner pixel scroll offset of `node_id` imperatively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target scroll container handle.
    /// - `Point` - New logical scroll offset `(x, y)`.
    pub fn set_scroll_offset(&self, node_id: NodeId, offset: Point) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_scroll_offset(node_id, offset);
        });
    }

    /// Appends `child` to `parent` imperatively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Parent container node handle.
    /// - `NodeId` - Child node handle to append.
    pub fn append_child(&self, parent: NodeId, child: NodeId) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.append_child(parent, child);
        });
    }

    /// Inserts `child` into `parent` at `index` imperatively.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Parent container node handle.
    /// - `usize` - Target zero-based child index.
    /// - `NodeId` - Child node handle to insert.
    pub fn insert_child(&self, parent: NodeId, index: usize, child: NodeId) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.insert_child(parent, index, child);
        });
    }

    /// Detaches direct `child` from `parent` without disposing `child`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Parent container node handle.
    /// - `NodeId` - Direct child node handle to detach.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `child` was detached from `parent`.
    pub fn remove_child(&self, parent: NodeId, child: NodeId) -> bool {
        self.with_write(
            |tree: &mut SceneTree| tree.remove_child(parent, child),
            false,
        )
    }

    /// Detaches and disposes all direct children of `parent`, executing cleanups and lifecycle hooks outside the tree borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Parent container node handle.
    pub fn clear_children(&self, parent: NodeId) {
        let (cleanups, observers, owner_tags): DisposedSubtreePayload = self.with_write(
            |tree: &mut SceneTree| tree.clear_children_collect(parent),
            (Vec::new(), Vec::new(), Vec::new()),
        );
        finalize_disposed_subtree(cleanups, observers, owner_tags);
    }

    /// Attaches an imperative disposal cleanup callback to `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - One-shot cleanup callback executed when `id` is disposed.
    pub fn attach_cleanup<CallbackFn>(&self, id: NodeId, cleanup: CallbackFn)
    where
        CallbackFn: FnOnce() + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.attach_cleanup(id, cleanup);
        });
    }

    /// Sets or clears an opaque owner tag on `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `Option<u64>` - Opaque owner tag or `None` to clear.
    pub fn set_owner_tag(&self, id: NodeId, tag: Option<u64>) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_owner_tag(id, tag);
        });
    }

    /// Registers a click handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Click callback closure.
    pub fn on_click<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_click(node_id, callback);
        });
    }

    /// Registers a change handler on an `Input` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target input node handle.
    /// - `CallbackFn` - Change callback closure.
    pub fn on_change<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_change(node_id, callback);
        });
    }

    /// Registers a hover handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Hover callback closure.
    pub fn on_hover<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_hover(node_id, callback);
        });
    }

    /// Registers a key-down handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Key-down callback closure.
    pub fn on_key<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_key(node_id, callback);
        });
    }

    /// Registers a scroll handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target scroll container handle.
    /// - `CallbackFn` - Scroll callback closure.
    pub fn on_scroll<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_scroll(node_id, callback);
        });
    }

    /// Registers a focus-gained handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Focus callback closure.
    pub fn on_focus<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_focus(node_id, callback);
        });
    }

    /// Registers a focus-lost handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Blur callback closure.
    pub fn on_blur<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_blur(node_id, callback);
        });
    }

    /// Registers a pointer-down handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-down callback closure.
    pub fn on_pointer_down<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_pointer_down(node_id, callback);
        });
    }

    /// Registers a pointer-move handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-move callback closure.
    pub fn on_pointer_move<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_pointer_move(node_id, callback);
        });
    }

    /// Registers a pointer-up handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-up callback closure.
    pub fn on_pointer_up<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_pointer_up(node_id, callback);
        });
    }

    /// Registers a pointer-cancel handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-cancel callback closure.
    pub fn on_pointer_cancel<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_pointer_cancel(node_id, callback);
        });
    }

    /// Registers a pointer-enter handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-enter callback closure.
    pub fn on_pointer_enter<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_pointer_enter(node_id, callback);
        });
    }

    /// Registers a pointer-leave handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-leave callback closure.
    pub fn on_pointer_leave<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_pointer_leave(node_id, callback);
        });
    }

    /// Registers a context-menu handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Context-menu callback closure.
    pub fn on_context_menu<CallbackFn>(&self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.mutate(move |tree: &mut SceneTree| {
            tree.on_context_menu(node_id, callback);
        });
    }

    /// Configures keyboard focusability on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `bool` - Whether keyboard focus is enabled.
    pub fn set_focusable(&self, node_id: NodeId, focusable: bool) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_focusable(node_id, focusable);
        });
    }

    /// Attaches semantic accessibility properties to `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `A11yProps` - Semantic accessibility properties.
    pub fn set_a11y(&self, node_id: NodeId, props: A11yProps) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_a11y(node_id, props);
        });
    }

    /// Sets or clears the hover paint override on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scene handle reference.
    /// - `NodeId` - Target node handle.
    /// - `Option<PaintStyle>` - Optional hover paint style.
    pub fn set_hover_style(&self, node_id: NodeId, hover_style: Option<PaintStyle>) {
        self.mutate(move |tree: &mut SceneTree| {
            tree.set_hover_style(node_id, hover_style);
        });
    }

    /// Returns `true` when any `SceneTree` borrow is currently active on the current thread.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a `SceneTree` read or write guard is active.
    #[must_use]
    #[inline(always)]
    pub fn is_thread_borrowed() -> bool {
        is_scene_borrowed()
    }

    /// Records that an attached update engine deferred flushing until the active `SceneTree` borrow exits.
    #[inline(always)]
    pub fn defer_flush_while_borrowed() {
        defer_effect_flush_while_borrowed();
    }

    /// Returns `true` when a deferred update flush is queued for the current thread.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a deferred flush is pending.
    #[must_use]
    #[inline(always)]
    pub fn has_deferred_flush() -> bool {
        has_deferred_effect_flush()
    }

    /// Consumes and clears the thread-local deferred update flush flag.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a deferred flush flag was set and consumed.
    #[must_use]
    #[inline(always)]
    pub fn take_deferred_flush() -> bool {
        take_deferred_effect_flush()
    }

    /// Executes `operation` under a single outer `SceneTree` write borrow for the ambient or most recently active scene on this thread.
    ///
    /// # Arguments
    ///
    /// - `&mut dyn FnMut()` - Multi-effect flush closure whose scene writes coalesce under one borrow.
    pub fn with_ambient_batch(operation: &mut dyn FnMut()) {
        let already_batched: bool = ACTIVE_MOUNT_TREE
            .try_with(|slot: &Cell<Option<(usize, NonNull<SceneTree>)>>| slot.get().is_some())
            .unwrap_or(false);
        if already_batched {
            operation();
            return;
        }
        let scene_opt: Option<Self> = ACTIVE_CONTEXT
            .try_with(|slot: &RefCell<Option<Context>>| {
                slot.try_borrow()
                    .ok()
                    .and_then(|borrowed: Ref<'_, Option<Context>>| {
                        borrowed
                            .as_ref()
                            .map(|ctx: &Context| ctx.get_scene().clone())
                    })
            })
            .ok()
            .flatten()
            .or_else(|| {
                LAST_AMBIENT_SCENE
                    .try_with(|slot: &RefCell<Weak<SceneHandleInner>>| {
                        slot.try_borrow()
                            .ok()
                            .and_then(|weak_ref: Ref<'_, Weak<SceneHandleInner>>| {
                                weak_ref.upgrade()
                            })
                            .map(|inner: Rc<SceneHandleInner>| Self { inner })
                    })
                    .ok()
                    .flatten()
            });
        if let Some(scene) = scene_opt {
            scene.with_mount_batch(operation);
        } else {
            operation();
        }
    }

    /// Resets thread-local scene borrow tracking and deferred flush state.
    pub fn reset_thread_borrow_state() {
        let _: Result<(), _> =
            LAST_AMBIENT_SCENE.try_with(|slot: &RefCell<Weak<SceneHandleInner>>| {
                if let Ok(mut guard) = slot.try_borrow_mut() {
                    *guard = Weak::new();
                }
            });
        reset_scene_borrow_state();
    }

    /// Creates a non-owning `WeakSceneHandle` without incrementing the strong reference count.
    ///
    /// # Returns
    ///
    /// - `WeakSceneHandle` - Weak handle referencing the same backing `SceneTree`.
    #[must_use]
    pub fn downgrade(&self) -> WeakSceneHandle {
        let Self { inner } = self;
        WeakSceneHandle {
            inner: Rc::downgrade(inner),
        }
    }

    /// Returns the number of strong `SceneHandle` references sharing this scene graph.
    ///
    /// # Returns
    ///
    /// - `usize` - Active strong reference count.
    #[must_use]
    pub fn strong_count(&self) -> usize {
        let Self { inner } = self;
        Rc::strong_count(inner)
    }

    /// Clears the retained scene graph, deferred writes, and error boundaries during `App::drop` to break reference cycles safely.
    pub(crate) fn clear_for_drop(&self) {
        let Self { inner } = self;
        inner.has_error_boundaries.set(false);
        Self::discard_deferred_writes(inner);
        let payload: SceneDropPayload = match inner.tree.try_borrow_mut() {
            Ok(mut guard) => guard.clear_for_drop(),
            Err(_) => return,
        };
        let SceneDropPayload {
            cleanups,
            observers,
            owner_tags,
            extras,
            interaction_events,
            error_boundaries,
            had_webview,
        } = payload;
        for tripper in error_boundaries.values() {
            tripper.mark_disposed();
        }
        drop(error_boundaries);
        drop(interaction_events);
        drop(extras);
        if had_webview {
            let _: bool = close_webview_sheet_bridge();
        }
        finalize_disposed_subtree(cleanups, observers, owner_tags);
        Self::discard_deferred_writes(inner);
    }

    /// Discards any queued deferred scene writes outside the queue `RefCell` borrow.
    ///
    /// # Arguments
    ///
    /// - `&SceneHandleInner` - Shared scene storage holding the deferred write queue.
    fn discard_deferred_writes(inner: &SceneHandleInner) {
        if !inner.has_deferred.replace(false) {
            return;
        }
        let mut dropped: Vec<DeferredSceneWrite> = Vec::new();
        if let Ok(mut queue) = inner.deferred_writes.try_borrow_mut() {
            dropped = take(&mut *queue);
        }
        drop(dropped);
    }
}

/// Non-owning upgrade and safe forwarding helpers on `WeakSceneHandle`.
impl WeakSceneHandle {
    /// Attempts to upgrade this weak handle into a strong `SceneHandle`.
    ///
    /// # Returns
    ///
    /// - `Option<SceneHandle>` - Upgraded strong handle, or `None` once all strong owners have dropped.
    #[must_use]
    pub fn upgrade(&self) -> Option<SceneHandle> {
        let Self { inner } = self;
        inner
            .upgrade()
            .map(|strong: Rc<SceneHandleInner>| SceneHandle { inner: strong })
    }

    /// Executes a read-only scene operation if the scene is still alive, returning `fallback` otherwise.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Read-only scene closure.
    /// - `ReturnValue` - Value returned when the scene has dropped or cannot be borrowed.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Closure result or `fallback`.
    pub fn with_read<CallbackFn, ReturnValue>(
        &self,
        operation: CallbackFn,
        fallback: ReturnValue,
    ) -> ReturnValue
    where
        CallbackFn: FnOnce(&SceneTree) -> ReturnValue,
    {
        match self.upgrade() {
            Some(scene) => scene.with_read(operation, fallback),
            None => fallback,
        }
    }

    /// Executes a mutable scene operation if the scene is still alive, returning `fallback` otherwise.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Mutable scene closure.
    /// - `ReturnValue` - Value returned when the scene has dropped or cannot be borrowed.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Closure result or `fallback`.
    pub fn with_write<CallbackFn, ReturnValue>(
        &self,
        operation: CallbackFn,
        fallback: ReturnValue,
    ) -> ReturnValue
    where
        CallbackFn: FnOnce(&mut SceneTree) -> ReturnValue,
    {
        match self.upgrade() {
            Some(scene) => scene.with_write(operation, fallback),
            None => fallback,
        }
    }

    /// Applies or defers a scene mutation if the scene is still alive, acting as a no-op otherwise.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Guaranteed-delivery scene mutation closure.
    pub fn mutate<CallbackFn>(&self, operation: CallbackFn)
    where
        CallbackFn: FnOnce(&mut SceneTree) + 'static,
    {
        if let Some(scene) = self.upgrade() {
            scene.mutate(operation);
        }
    }

    /// Marks `id` dirty with `mask` if the scene is still alive, acting as a no-op otherwise.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node identifier.
    /// - `u16` - Dirty flag bitmask to propagate.
    pub fn mark_dirty(&self, id: NodeId, mask: u16) {
        if let Some(scene) = self.upgrade() {
            scene.mark_dirty(id, mask);
        }
    }

    /// Returns logical screen bounds of `id` if the scene is still alive and the node exists.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target scene node identifier.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Resolved screen bounds, or `None` when dropped or missing.
    #[must_use]
    pub fn node_screen_bounds(&self, id: NodeId) -> Option<Rect> {
        self.upgrade()
            .and_then(|scene: SceneHandle| scene.node_screen_bounds(id))
    }

    /// Detaches and disposes `child` under `parent` if the scene is still alive, acting as a no-op otherwise.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Parent container node identifier.
    /// - `NodeId` - Child subtree root identifier to remove and dispose.
    pub fn remove_and_dispose_child(&self, parent: NodeId, child: NodeId) {
        if let Some(scene) = self.upgrade() {
            scene.remove_and_dispose_child(parent, child);
        }
    }
}

/// Default inline-first active touch buffer holding zero contacts without heap allocation.
impl Default for ActiveTouchBuffer {
    /// Creates an empty active touch buffer with zero heap allocation.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty active touch buffer.
    fn default() -> Self {
        Self {
            inline: [(0, Point::new(0.0, 0.0)); 8],
            inline_len: 0,
            overflow: Vec::new(),
        }
    }
}

/// Inline-first sorted touch buffer operations avoiding heap allocation for up to 8 active pointers.
impl ActiveTouchBuffer {
    /// Returns whether no active touch contacts are currently stored.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active touch buffer reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when zero contacts are stored.
    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        let Self {
            inline_len,
            overflow,
            ..
        } = self;
        *inline_len == 0 && overflow.is_empty()
    }

    /// Borrows the live contact slice from either inline storage or heap overflow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active touch buffer reference.
    ///
    /// # Returns
    ///
    /// - `&[(u64, Point)]` - Slice of active contacts.
    #[must_use]
    pub(crate) fn as_slice(&self) -> &[(u64, Point)] {
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        if overflow.is_empty() {
            &inline[..usize::from(*inline_len)]
        } else {
            overflow.as_slice()
        }
    }

    /// Clones the stored contacts into an owned vector for public snapshot readers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Active touch buffer reference.
    ///
    /// # Returns
    ///
    /// - `Vec<(u64, Point)>` - Cloned active contact list.
    #[must_use]
    pub(crate) fn to_vec(&self) -> Vec<(u64, Point)> {
        self.as_slice().to_vec()
    }

    /// Replaces stored contacts from an owned vector, returning `true` only when the sequence changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable active touch buffer.
    /// - `Vec<(u64, Point)>` - New contact sequence.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the stored contacts changed.
    pub(crate) fn replace_from_vec(&mut self, value: Vec<(u64, Point)>) -> bool {
        if self.as_slice() == value.as_slice() {
            return false;
        }
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        let count: usize = value.len();
        if count <= inline.len() {
            let mut next_inline: [(u64, Point); 8] = [(0, Point::new(0.0, 0.0)); 8];
            next_inline[..count].copy_from_slice(value.as_slice());
            *inline = next_inline;
            *inline_len = count as u8;
            overflow.clear();
        } else {
            *inline = [(0, Point::new(0.0, 0.0)); 8];
            *inline_len = 0;
            *overflow = value;
        }
        true
    }

    /// Replaces stored contacts from an arbitrary iterator sorted by pointer identifier without allocating for `<= 8` touches.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable active touch buffer.
    /// - `Iter` - Iterator yielding `(pointer_id, position)` contact pairs.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the sorted contact sequence changed.
    pub(crate) fn update_from_iter_sorted<Iter>(&mut self, iter: Iter) -> bool
    where
        Iter: IntoIterator<Item = (u64, Point)>,
    {
        let mut next_inline: [(u64, Point); 8] = [(0, Point::new(0.0, 0.0)); 8];
        let mut count: usize = 0;
        let mut next_overflow: Vec<(u64, Point)> = Vec::new();
        for entry in iter {
            if !next_overflow.is_empty() {
                next_overflow.push(entry);
            } else if count < next_inline.len() {
                next_inline[count] = entry;
                count += 1;
            } else {
                next_overflow.reserve(next_inline.len() + 1);
                next_overflow.extend_from_slice(&next_inline);
                next_overflow.push(entry);
            }
        }
        if next_overflow.is_empty() {
            next_inline[..count].sort_unstable_by_key(|item: &(u64, Point)| item.0);
            if self.as_slice() == &next_inline[..count] {
                return false;
            }
            let Self {
                inline,
                inline_len,
                overflow,
            } = self;
            *inline = next_inline;
            *inline_len = count as u8;
            overflow.clear();
            return true;
        }
        next_overflow.sort_unstable_by_key(|item: &(u64, Point)| item.0);
        if self.as_slice() == next_overflow.as_slice() {
            return false;
        }
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        *inline = [(0, Point::new(0.0, 0.0)); 8];
        *inline_len = 0;
        *overflow = next_overflow;
        true
    }
}

/// Default imperative state values for a freshly created `Context`.
impl Default for ContextState {
    /// Creates default imperative context state matching desktop baseline defaults.
    ///
    /// # Returns
    ///
    /// - `Self` - Default imperative context state.
    fn default() -> Self {
        Self {
            breakpoint: Breakpoint::Expanded,
            viewport_size: Size::new(1200.0, 800.0),
            theme_mode: ThemeMode::Light,
            system_prefers_dark: false,
            safe_area: SafeAreaInsets::default(),
            gesture: None,
            swipe_drag_offset: 0.0,
            system_back: 0,
            fps_limit: None,
            live_fps: 60.0,
            present_fps: 0.0,
            is_idle: true,
            display_refresh_rate: 60.0,
            active_touches: ActiveTouchBuffer::default(),
            exit_requested: false,
            app_state: AppState::Active,
            network_status: NetworkStatus::Online,
            keyboard_visible: false,
            keyboard_height: 0.0,
            orientation: ScreenOrientation::Landscape,
            low_power_mode: false,
            locale: DEFAULT_SYSTEM_LOCALE.to_string(),
            window_focused: true,
            immersive_fullscreen: false,
            device_motion: DeviceMotionSample::default(),
            deep_link: None,
        }
    }
}

/// Internal listener notification helpers on `ContextShared`.
impl ContextShared {
    /// Notifies all registered imperative change listeners that `field` changed outside any `RefCell` borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared context state.
    /// - `ContextStateField` - Field discriminant that changed.
    pub(crate) fn notify_state_change(&self, field: ContextStateField) {
        let mut single_listener: Option<ContextStateChangeCallback> = None;
        let mut many_listeners: Vec<ContextStateChangeCallback> = Vec::new();
        {
            let Self {
                state_listeners, ..
            } = self;
            if let Ok(entries) = state_listeners.try_borrow() {
                match entries.as_slice() {
                    [] => {}
                    [only] => {
                        single_listener = Some(Rc::clone(&only.1));
                    }
                    slice => {
                        many_listeners.reserve(slice.len());
                        for entry in slice.iter() {
                            many_listeners.push(Rc::clone(&entry.1));
                        }
                    }
                }
            }
        }
        if let Some(listener) = single_listener {
            listener(field);
            return;
        }
        for listener in many_listeners.into_iter() {
            listener(field);
        }
    }

    /// Updates a single state field inside `ContextState`, notifying listeners when `mutate` reports a change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared context state.
    /// - `ContextStateField` - Field discriminant being mutated.
    /// - `CallbackFn` - Mutator returning `true` when the stored value changed.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the field changed.
    pub(crate) fn update_field<CallbackFn>(
        &self,
        field: ContextStateField,
        mutate: CallbackFn,
    ) -> bool
    where
        CallbackFn: FnOnce(&mut ContextState) -> bool,
    {
        let changed: bool = {
            let Self { state, .. } = self;
            match state.try_borrow_mut() {
                Ok(mut guard) => mutate(&mut guard),
                Err(_) => false,
            }
        };
        if changed {
            self.notify_state_change(field);
        }
        changed
    }

    /// Reads a projection from `ContextState` safely without panicking on borrow conflict.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared context state.
    /// - `CallbackFn` - Projection closure reading `&ContextState`.
    /// - `ReturnValue` - Fallback value if the state cell is mutably borrowed.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Projected value or `fallback`.
    pub(crate) fn read_state<CallbackFn, ReturnValue>(
        &self,
        read_fn: CallbackFn,
        fallback: ReturnValue,
    ) -> ReturnValue
    where
        CallbackFn: FnOnce(&ContextState) -> ReturnValue,
    {
        let Self { state, .. } = self;
        state
            .try_borrow()
            .map(|guard: Ref<'_, ContextState>| read_fn(&guard))
            .unwrap_or(fallback)
    }

    /// Explicitly updates immersive fullscreen state and balanced entry depth on `ContextShared`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared context state.
    /// - `bool` - `true` to enable immersive fullscreen; `false` to exit.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when immersive fullscreen state changed.
    pub(crate) fn set_immersive_fullscreen_state(&self, enabled: bool) -> bool {
        let Self {
            fullscreen_depth, ..
        } = self;
        if enabled {
            if fullscreen_depth.get() == 0 {
                fullscreen_depth.set(1);
            }
        } else {
            fullscreen_depth.set(0);
        }
        let changed: bool = self.update_field(
            ContextStateField::ImmersiveFullscreen,
            |state: &mut ContextState| {
                if state.immersive_fullscreen == enabled {
                    false
                } else {
                    state.immersive_fullscreen = enabled;
                    true
                }
            },
        );
        if changed {
            notify_frame_needed();
        }
        changed
    }
}

/// Non-owning state synchronization helpers on `WeakContextState`.
impl WeakContextState {
    /// Returns `true` when the underlying `Context` is still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the owning `ContextShared` still exists.
    #[must_use]
    pub fn is_alive(&self) -> bool {
        let Self { shared } = self;
        shared.strong_count() > 0
    }

    /// Reads `breakpoint` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<Breakpoint>` - Current breakpoint when the context is alive.
    #[must_use]
    pub fn breakpoint(&self) -> Option<Breakpoint> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.breakpoint)
    }

    /// Reads `viewport_size` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<Size>` - Current logical viewport size when alive.
    #[must_use]
    pub fn viewport_size(&self) -> Option<Size> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.viewport_size)
    }

    /// Reads `theme_mode` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<ThemeMode>` - Current theme mode when alive.
    #[must_use]
    pub fn theme_mode(&self) -> Option<ThemeMode> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.theme_mode)
    }

    /// Reads `system_prefers_dark` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Current OS dark preference when alive.
    #[must_use]
    pub fn system_prefers_dark(&self) -> Option<bool> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.system_prefers_dark)
    }

    /// Reads `safe_area` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<SafeAreaInsets>` - Current safe-area insets when alive.
    #[must_use]
    pub fn safe_area(&self) -> Option<SafeAreaInsets> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.safe_area)
    }

    /// Reads `gesture` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<Option<GestureEvent>>` - Latest gesture event when alive.
    #[must_use]
    pub fn gesture(&self) -> Option<Option<GestureEvent>> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.gesture)
    }

    /// Reads `swipe_drag_offset` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Current horizontal swipe drag offset when alive.
    #[must_use]
    pub fn swipe_drag_offset(&self) -> Option<f32> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.swipe_drag_offset)
    }

    /// Reads `system_back` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Current system-back counter when alive.
    #[must_use]
    pub fn system_back(&self) -> Option<u64> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.system_back)
    }

    /// Reads `fps_limit` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<Option<u32>>` - Current optional FPS cap when alive.
    #[must_use]
    pub fn fps_limit(&self) -> Option<Option<u32>> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.fps_limit)
    }

    /// Reads `live_fps` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Current live FPS when alive.
    #[must_use]
    pub fn live_fps(&self) -> Option<f32> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.live_fps)
    }

    /// Reads `present_fps` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Current presented FPS when alive.
    #[must_use]
    pub fn present_fps(&self) -> Option<f32> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.present_fps)
    }

    /// Reads `is_idle` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Current idle state when alive.
    #[must_use]
    pub fn is_idle(&self) -> Option<bool> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.is_idle)
    }

    /// Reads `display_refresh_rate` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Current display refresh rate when alive.
    #[must_use]
    pub fn display_refresh_rate(&self) -> Option<f32> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.display_refresh_rate)
    }

    /// Reads `active_touches` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<(u64, Point)>>` - Current active touch list when alive.
    #[must_use]
    pub fn active_touches(&self) -> Option<Vec<(u64, Point)>> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.active_touches.to_vec())
    }

    /// Reads `exit_requested` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Current exit-requested flag when alive.
    #[must_use]
    pub fn exit_requested(&self) -> Option<bool> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.exit_requested)
    }

    /// Reads `app_state` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<AppState>` - Current application lifecycle state when alive.
    #[must_use]
    pub fn app_state(&self) -> Option<AppState> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.app_state)
    }

    /// Reads `network_status` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<NetworkStatus>` - Current network reachability status when alive.
    #[must_use]
    pub fn network_status(&self) -> Option<NetworkStatus> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.network_status)
    }

    /// Reads `keyboard_visible` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Current keyboard visibility flag when alive.
    #[must_use]
    pub fn keyboard_visible(&self) -> Option<bool> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.keyboard_visible)
    }

    /// Reads `keyboard_height` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Current keyboard height when alive.
    #[must_use]
    pub fn keyboard_height(&self) -> Option<f32> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.keyboard_height)
    }

    /// Reads `orientation` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<ScreenOrientation>` - Current screen orientation when alive.
    #[must_use]
    pub fn orientation(&self) -> Option<ScreenOrientation> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.orientation)
    }

    /// Reads `low_power_mode` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Current low-power mode flag when alive.
    #[must_use]
    pub fn low_power_mode(&self) -> Option<bool> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.low_power_mode)
    }

    /// Reads `locale` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Current BCP-47 locale tag when alive.
    #[must_use]
    pub fn locale(&self) -> Option<String> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.locale.clone())
    }

    /// Reads `window_focused` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Current window focus state when alive.
    #[must_use]
    pub fn window_focused(&self) -> Option<bool> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.window_focused)
    }

    /// Reads `is_immersive_fullscreen` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Current immersive fullscreen flag when alive.
    #[must_use]
    pub fn is_immersive_fullscreen(&self) -> Option<bool> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.immersive_fullscreen)
    }

    /// Reads `device_motion` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<DeviceMotionSample>` - Current 6-DOF motion sample when alive.
    #[must_use]
    pub fn device_motion(&self) -> Option<DeviceMotionSample> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.device_motion)
    }

    /// Reads `deep_link` from the owning `Context` without reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    ///
    /// # Returns
    ///
    /// - `Option<Option<DeepLinkEvent>>` - Latest deep-link event when alive.
    #[must_use]
    pub fn deep_link(&self) -> Option<Option<DeepLinkEvent>> {
        let Self { shared } = self;
        let strong: Rc<ContextShared> = shared.upgrade()?;
        strong
            .state
            .try_borrow()
            .ok()
            .map(|state: Ref<'_, ContextState>| state.deep_link.clone())
    }

    /// Updates `breakpoint` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `Breakpoint` - New responsive breakpoint.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_breakpoint(&self, value: Breakpoint) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::Breakpoint, |state: &mut ContextState| {
            if state.breakpoint == value {
                false
            } else {
                state.breakpoint = value;
                true
            }
        })
    }

    /// Updates `viewport_size` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `Size` - New logical viewport size.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_viewport_size(&self, value: Size) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::ViewportSize,
            |state: &mut ContextState| {
                if state.viewport_size == value {
                    false
                } else {
                    state.viewport_size = value;
                    true
                }
            },
        )
    }

    /// Updates `theme_mode` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `ThemeMode` - New theme mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_theme_mode(&self, value: ThemeMode) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::ThemeMode, |state: &mut ContextState| {
            if state.theme_mode == value {
                false
            } else {
                state.theme_mode = value;
                true
            }
        })
    }

    /// Updates `system_prefers_dark` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `bool` - Whether the host OS prefers Dark mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_system_prefers_dark(&self, value: bool) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::SystemPrefersDark,
            |state: &mut ContextState| {
                if state.system_prefers_dark == value {
                    false
                } else {
                    state.system_prefers_dark = value;
                    true
                }
            },
        )
    }

    /// Updates `safe_area` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `SafeAreaInsets` - New safe-area insets.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_safe_area(&self, value: SafeAreaInsets) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::SafeArea, |state: &mut ContextState| {
            if state.safe_area == value {
                false
            } else {
                state.safe_area = value;
                true
            }
        })
    }

    /// Updates `gesture` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `Option<GestureEvent>` - New gesture event payload.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_gesture(&self, value: Option<GestureEvent>) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::Gesture, |state: &mut ContextState| {
            if state.gesture == value {
                false
            } else {
                state.gesture = value;
                true
            }
        })
    }

    /// Updates `swipe_drag_offset` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `f32` - New horizontal swipe offset in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_swipe_drag_offset(&self, value: f32) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::SwipeDragOffset,
            |state: &mut ContextState| {
                if state.swipe_drag_offset.to_bits() == value.to_bits() {
                    false
                } else {
                    state.swipe_drag_offset = value;
                    true
                }
            },
        )
    }

    /// Updates `system_back` counter on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `u64` - New monotonic system-back counter.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_system_back(&self, value: u64) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::SystemBack, |state: &mut ContextState| {
            if state.system_back == value {
                false
            } else {
                state.system_back = value;
                true
            }
        })
    }

    /// Updates `fps_limit` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `Option<u32>` - Optional FPS cap.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_fps_limit(&self, value: Option<u32>) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::FpsLimit, |state: &mut ContextState| {
            if state.fps_limit == value {
                false
            } else {
                state.fps_limit = value;
                true
            }
        })
    }

    /// Updates `live_fps` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `f32` - Smoothed rendered FPS.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_live_fps(&self, value: f32) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::LiveFps, |state: &mut ContextState| {
            if state.live_fps.to_bits() == value.to_bits() {
                false
            } else {
                state.live_fps = value;
                true
            }
        })
    }

    /// Updates `present_fps` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `f32` - Active presented FPS.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_present_fps(&self, value: f32) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::PresentFps, |state: &mut ContextState| {
            if state.present_fps.to_bits() == value.to_bits() {
                false
            } else {
                state.present_fps = value;
                true
            }
        })
    }

    /// Updates `is_idle` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `bool` - Whether the frame loop is idle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_is_idle(&self, value: bool) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::IsIdle, |state: &mut ContextState| {
            if state.is_idle == value {
                false
            } else {
                state.is_idle = value;
                true
            }
        })
    }

    /// Updates `display_refresh_rate` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `f32` - Display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_display_refresh_rate(&self, value: f32) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::DisplayRefreshRate,
            |state: &mut ContextState| {
                if state.display_refresh_rate.to_bits() == value.to_bits() {
                    false
                } else {
                    state.display_refresh_rate = value;
                    true
                }
            },
        )
    }

    /// Updates `active_touches` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `Vec<(u64, Point)>` - Active touch contacts snapshot.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_active_touches(&self, value: Vec<(u64, Point)>) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::ActiveTouches,
            |state: &mut ContextState| state.active_touches.replace_from_vec(value),
        )
    }

    /// Updates `exit_requested` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `bool` - Whether exit is requested.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_exit_requested(&self, value: bool) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::ExitRequested,
            |state: &mut ContextState| {
                if state.exit_requested == value {
                    false
                } else {
                    state.exit_requested = value;
                    true
                }
            },
        )
    }

    /// Updates `app_state` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `AppState` - New canonical application lifecycle state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_app_state(&self, value: AppState) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::AppState, |state: &mut ContextState| {
            if state.app_state == value {
                false
            } else {
                state.app_state = value;
                true
            }
        })
    }

    /// Updates `network_status` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `NetworkStatus` - New network reachability status.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_network_status(&self, value: NetworkStatus) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::NetworkStatus,
            |state: &mut ContextState| {
                if state.network_status == value {
                    false
                } else {
                    state.network_status = value;
                    true
                }
            },
        )
    }

    /// Updates `keyboard_visible` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `bool` - Whether the soft keyboard is visible.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_keyboard_visible(&self, value: bool) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::KeyboardVisible,
            |state: &mut ContextState| {
                if state.keyboard_visible == value {
                    false
                } else {
                    state.keyboard_visible = value;
                    true
                }
            },
        )
    }

    /// Updates `keyboard_height` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `f32` - Soft keyboard height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_keyboard_height(&self, value: f32) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::KeyboardHeight,
            |state: &mut ContextState| {
                if state.keyboard_height.to_bits() == value.to_bits() {
                    false
                } else {
                    state.keyboard_height = value;
                    true
                }
            },
        )
    }

    /// Updates `orientation` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `ScreenOrientation` - New screen orientation.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_orientation(&self, value: ScreenOrientation) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::Orientation,
            |state: &mut ContextState| {
                if state.orientation == value {
                    false
                } else {
                    state.orientation = value;
                    true
                }
            },
        )
    }

    /// Updates `low_power_mode` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `bool` - Whether OS low-power mode is enabled.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_low_power_mode(&self, value: bool) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::LowPowerMode,
            |state: &mut ContextState| {
                if state.low_power_mode == value {
                    false
                } else {
                    state.low_power_mode = value;
                    true
                }
            },
        )
    }

    /// Updates `locale` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `String` - New BCP-47 locale tag.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_locale(&self, value: String) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::Locale, |state: &mut ContextState| {
            if state.locale == value {
                false
            } else {
                state.locale = value;
                true
            }
        })
    }

    /// Updates `window_focused` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `bool` - Whether the primary window is focused.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_window_focused(&self, value: bool) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::WindowFocused,
            |state: &mut ContextState| {
                if state.window_focused == value {
                    false
                } else {
                    state.window_focused = value;
                    true
                }
            },
        )
    }

    /// Updates `immersive_fullscreen` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `bool` - Whether immersive fullscreen is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_immersive_fullscreen(&self, value: bool) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.set_immersive_fullscreen_state(value)
    }

    /// Updates `device_motion` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `DeviceMotionSample` - New 6-DOF motion sample.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_device_motion(&self, value: DeviceMotionSample) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(
            ContextStateField::DeviceMotion,
            |state: &mut ContextState| {
                if state.device_motion == value {
                    false
                } else {
                    state.device_motion = value;
                    true
                }
            },
        )
    }

    /// Updates `deep_link` on the owning `Context` if still alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Weak context state handle.
    /// - `Option<DeepLinkEvent>` - Latest deep link event.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_deep_link(&self, value: Option<DeepLinkEvent>) -> bool {
        let Self { shared } = self;
        let Some(strong) = shared.upgrade() else {
            return false;
        };
        strong.update_field(ContextStateField::DeepLink, |state: &mut ContextState| {
            if state.deep_link == value {
                false
            } else {
                state.deep_link = value;
                true
            }
        })
    }
}

/// High-level imperative building and platform state helpers on `Context`.
impl Context {
    /// Creates a new pure imperative `Context` with zero reactive signal allocations.
    ///
    /// # Arguments
    ///
    /// - `SceneHandle` - Shared scene handle.
    /// - `PlatformKind` - Active platform kind.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed imperative build context.
    #[must_use]
    pub fn new(scene: SceneHandle, platform: PlatformKind) -> Self {
        Self {
            scene,
            platform,
            dynamic_hub: DynamicUpdateHub::default(),
            shared: Rc::new(ContextShared {
                state: RefCell::new(ContextState::default()),
                next_listener_id: Cell::new(0),
                state_listeners: RefCell::new(Vec::new()),
                extensions: RefCell::new(HashMap::new()),
                fullscreen_depth: Cell::new(0),
                clock_ms: Cell::new(0),
                next_timer_id: Cell::new(0),
                pending_timers: RefCell::new(Vec::new()),
                storage: RefCell::new(PlatformStorageHandle::in_memory()),
            }),
        }
    }

    /// Creates a non-owning `WeakContextState` handle referencing this context's shared state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `WeakContextState` - Weak state handle for cycle-free external bridges.
    #[must_use]
    pub fn downgrade_state(&self) -> WeakContextState {
        let Self { shared, .. } = self;
        WeakContextState {
            shared: Rc::downgrade(shared),
        }
    }

    /// Registers an imperative listener invoked whenever any `ContextStateField` mutates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `CallbackFn` - Listener receiving the mutated `ContextStateField`.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique listener identifier accepted by `off_state_change`.
    pub fn on_state_change<CallbackFn>(&self, listener: CallbackFn) -> u64
    where
        CallbackFn: Fn(ContextStateField) + 'static,
    {
        let Self { shared, .. } = self;
        let id: u64 = shared.next_listener_id.get().wrapping_add(1).max(1);
        shared.next_listener_id.set(id);
        let callback: ContextStateChangeCallback = Rc::new(listener);
        if let Ok(mut listeners) = shared.state_listeners.try_borrow_mut() {
            listeners.push((id, callback));
        }
        id
    }

    /// Unregisters a previously registered `on_state_change` listener by identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `u64` - Listener identifier returned by `on_state_change`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching listener was removed.
    pub fn off_state_change(&self, id: u64) -> bool {
        let Self { shared, .. } = self;
        if let Ok(mut listeners) = shared.state_listeners.try_borrow_mut() {
            let before: usize = listeners.len();
            listeners.retain(|entry: &(u64, ContextStateChangeCallback)| entry.0 != id);
            return listeners.len() != before;
        }
        false
    }

    /// Retrieves or lazily initializes a typed per-context extension value without holding the extension-map borrow during `init`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `CallbackFn` - Initializer invoked once if no extension of type `ExtType` is attached yet.
    ///
    /// # Returns
    ///
    /// - `Rc<ExtType>` - Shared handle to the attached typed extension.
    #[must_use]
    pub fn get_or_init_extension<ExtType, CallbackFn>(&self, init: CallbackFn) -> Rc<ExtType>
    where
        ExtType: 'static,
        CallbackFn: FnOnce() -> ExtType,
    {
        let Self { shared, .. } = self;
        let type_id: TypeId = TypeId::of::<ExtType>();
        let existing: Option<Rc<ExtType>> = shared.extensions.try_borrow().ok().and_then(
            |map: Ref<'_, HashMap<TypeId, Rc<dyn Any>>>| {
                map.get(&type_id)
                    .and_then(|entry: &Rc<dyn Any>| Rc::clone(entry).downcast::<ExtType>().ok())
            },
        );
        if let Some(found) = existing {
            return found;
        }
        let created: Rc<ExtType> = Rc::new(init());
        if let Ok(mut map) = shared.extensions.try_borrow_mut() {
            if let Some(raced) = map
                .get(&type_id)
                .and_then(|entry: &Rc<dyn Any>| Rc::clone(entry).downcast::<ExtType>().ok())
            {
                return raced;
            }
            let cloned: Rc<ExtType> = Rc::clone(&created);
            let erased: Rc<dyn Any> = cloned;
            let _: Option<Rc<dyn Any>> = map.insert(type_id, erased);
        }
        created
    }

    /// Returns the current responsive viewport `Breakpoint`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Breakpoint` - Active viewport breakpoint.
    #[must_use]
    pub fn breakpoint(&self) -> Breakpoint {
        core_on_context_state_read(self, ContextStateField::Breakpoint);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.breakpoint,
            Breakpoint::Expanded,
        )
    }

    /// Updates the responsive viewport `Breakpoint`, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `Breakpoint` - New viewport breakpoint.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the breakpoint changed.
    pub fn set_breakpoint(&self, value: Breakpoint) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::Breakpoint, |state: &mut ContextState| {
            if state.breakpoint == value {
                false
            } else {
                state.breakpoint = value;
                true
            }
        })
    }

    /// Returns the current logical viewport dimensions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Size` - Active logical viewport size.
    #[must_use]
    pub fn viewport_size(&self) -> Size {
        core_on_context_state_read(self, ContextStateField::ViewportSize);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.viewport_size,
            Size::new(1200.0, 800.0),
        )
    }

    /// Updates the current logical viewport dimensions, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `Size` - New logical viewport size.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when viewport dimensions changed.
    pub fn set_viewport_size(&self, value: Size) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::ViewportSize,
            |state: &mut ContextState| {
                if state.viewport_size == value {
                    false
                } else {
                    state.viewport_size = value;
                    true
                }
            },
        )
    }

    /// Returns the active application `ThemeMode`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active light or dark theme mode.
    #[must_use]
    pub fn theme_mode(&self) -> ThemeMode {
        core_on_context_state_read(self, ContextStateField::ThemeMode);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.theme_mode, ThemeMode::Light)
    }

    /// Updates the active application `ThemeMode`, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `ThemeMode` - Replacement theme mode.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the theme mode changed.
    pub fn set_theme_mode(&self, value: ThemeMode) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::ThemeMode, |state: &mut ContextState| {
            if state.theme_mode == value {
                false
            } else {
                state.theme_mode = value;
                true
            }
        })
    }

    /// Returns whether the host OS currently prefers Dark appearance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the host OS is in Dark appearance; `false` for Light.
    #[must_use]
    pub fn system_prefers_dark(&self) -> bool {
        core_on_context_state_read(self, ContextStateField::SystemPrefersDark);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.system_prefers_dark, false)
    }

    /// Updates the host OS dark-mode preference flag, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `bool` - `true` for Dark appearance; `false` for Light.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the flag changed.
    pub fn set_system_prefers_dark(&self, value: bool) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::SystemPrefersDark,
            |state: &mut ContextState| {
                if state.system_prefers_dark == value {
                    false
                } else {
                    state.system_prefers_dark = value;
                    true
                }
            },
        )
    }

    /// Returns the active display `SafeAreaInsets` in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `SafeAreaInsets` - Active safe-area insets.
    #[must_use]
    pub fn safe_area(&self) -> SafeAreaInsets {
        core_on_context_state_read(self, ContextStateField::SafeArea);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.safe_area,
            SafeAreaInsets::default(),
        )
    }

    /// Updates the active display `SafeAreaInsets`, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `SafeAreaInsets` - Updated safe-area insets.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the insets changed.
    pub fn set_safe_area(&self, value: SafeAreaInsets) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::SafeArea, |state: &mut ContextState| {
            if state.safe_area == value {
                false
            } else {
                state.safe_area = value;
                true
            }
        })
    }

    /// Returns the most recently recognized cross-platform `GestureEvent`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Option<GestureEvent>` - Latest gesture payload.
    #[must_use]
    pub fn gesture(&self) -> Option<GestureEvent> {
        core_on_context_state_read(self, ContextStateField::Gesture);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.gesture, None)
    }

    /// Updates the latest recognized cross-platform `GestureEvent`, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `Option<GestureEvent>` - Gesture payload to publish.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the gesture payload changed.
    pub fn set_gesture(&self, value: Option<GestureEvent>) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::Gesture, |state: &mut ContextState| {
            if state.gesture == value {
                false
            } else {
                state.gesture = value;
                true
            }
        })
    }

    /// Returns the live horizontal touch-swipe drag displacement in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active swipe drag offset (`0.0` when idle).
    #[must_use]
    pub fn swipe_drag_offset(&self) -> f32 {
        core_on_context_state_read(self, ContextStateField::SwipeDragOffset);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.swipe_drag_offset, 0.0)
    }

    /// Updates the live horizontal touch-swipe drag displacement, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `f32` - Horizontal swipe offset in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the offset changed.
    pub fn set_swipe_drag_offset(&self, value: f32) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::SwipeDragOffset,
            |state: &mut ContextState| {
                if state.swipe_drag_offset.to_bits() == value.to_bits() {
                    false
                } else {
                    state.swipe_drag_offset = value;
                    true
                }
            },
        )
    }

    /// Returns the monotonic system-back trigger counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `u64` - System-back trigger count.
    #[must_use]
    pub fn system_back(&self) -> u64 {
        core_on_context_state_read(self, ContextStateField::SystemBack);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.system_back, 0)
    }

    /// Updates the monotonic system-back counter, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `u64` - New counter value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the counter changed.
    pub fn set_system_back(&self, value: u64) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::SystemBack, |state: &mut ContextState| {
            if state.system_back == value {
                false
            } else {
                state.system_back = value;
                true
            }
        })
    }

    /// Returns the optional target FPS cap (`None` = unlimited).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Active FPS limit cap.
    #[must_use]
    pub fn fps_limit(&self) -> Option<u32> {
        core_on_context_state_read(self, ContextStateField::FpsLimit);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.fps_limit, None)
    }

    /// Updates the optional target FPS cap, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `Option<u32>` - Optional FPS limit (`None` = unlimited).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the FPS cap changed.
    pub fn set_fps_limit(&self, value: Option<u32>) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::FpsLimit, |state: &mut ContextState| {
            if state.fps_limit == value {
                false
            } else {
                state.fps_limit = value;
                true
            }
        })
    }

    /// Returns the smoothed live rendered FPS telemetry value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Smoothed rendered frames per second.
    #[must_use]
    pub fn live_fps(&self) -> f32 {
        core_on_context_state_read(self, ContextStateField::LiveFps);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.live_fps, 60.0)
    }

    /// Updates the smoothed live rendered FPS telemetry value, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `f32` - Smoothed rendered FPS.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_live_fps(&self, value: f32) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::LiveFps, |state: &mut ContextState| {
            if state.live_fps.to_bits() == value.to_bits() {
                false
            } else {
                state.live_fps = value;
                true
            }
        })
    }

    /// Returns the idle-aware active presented FPS telemetry value (`0.0` while idle).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active presented frames per second.
    #[must_use]
    pub fn present_fps(&self) -> f32 {
        core_on_context_state_read(self, ContextStateField::PresentFps);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.present_fps, 0.0)
    }

    /// Updates the idle-aware active presented FPS telemetry value, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `f32` - Active presented FPS.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the value changed.
    pub fn set_present_fps(&self, value: f32) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::PresentFps, |state: &mut ContextState| {
            if state.present_fps.to_bits() == value.to_bits() {
                false
            } else {
                state.present_fps = value;
                true
            }
        })
    }

    /// Returns whether the frame loop is currently idle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when skipping clean frames.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        core_on_context_state_read(self, ContextStateField::IsIdle);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.is_idle, true)
    }

    /// Updates the idle state flag, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `bool` - Whether the frame loop is idle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the flag changed.
    pub fn set_is_idle(&self, value: bool) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::IsIdle, |state: &mut ContextState| {
            if state.is_idle == value {
                false
            } else {
                state.is_idle = value;
                true
            }
        })
    }

    /// Returns the native hardware display refresh rate in Hertz.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Display refresh rate in Hertz.
    #[must_use]
    pub fn display_refresh_rate(&self) -> f32 {
        core_on_context_state_read(self, ContextStateField::DisplayRefreshRate);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.display_refresh_rate, 60.0)
    }

    /// Updates the native hardware display refresh rate in Hertz, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `f32` - Display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the rate changed.
    pub fn set_display_refresh_rate(&self, value: f32) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::DisplayRefreshRate,
            |state: &mut ContextState| {
                if state.display_refresh_rate.to_bits() == value.to_bits() {
                    false
                } else {
                    state.display_refresh_rate = value;
                    true
                }
            },
        )
    }

    /// Returns the live snapshot of currently active touch/pointer contacts `(pointer_id, position)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Vec<(u64, Point)>` - Cloned active touch contact snapshot.
    #[must_use]
    pub fn active_touches(&self) -> Vec<(u64, Point)> {
        core_on_context_state_read(self, ContextStateField::ActiveTouches);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.active_touches.to_vec(),
            Vec::new(),
        )
    }

    /// Returns whether any active touch contacts are currently recorded without cloning or reactive tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one touch contact is active.
    #[must_use]
    pub(crate) fn has_active_touches(&self) -> bool {
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| !state.active_touches.is_empty(),
            false,
        )
    }

    /// Updates the live active touch contacts from an iterator sorted by pointer identifier without allocating for `<= 8` contacts.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `Iter` - Iterator yielding `(pointer_id, position)` contact pairs.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the active contacts changed.
    pub(crate) fn update_active_touches_from_iter<Iter>(&self, iter: Iter) -> bool
    where
        Iter: IntoIterator<Item = (u64, Point)>,
    {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::ActiveTouches,
            |state: &mut ContextState| state.active_touches.update_from_iter_sorted(iter),
        )
    }

    /// Updates the live active touch/pointer contacts snapshot, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `Vec<(u64, Point)>` - New active touch contact list.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the active contacts changed.
    pub fn set_active_touches(&self, value: Vec<(u64, Point)>) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::ActiveTouches,
            |state: &mut ContextState| state.active_touches.replace_from_vec(value),
        )
    }

    /// Returns whether graceful application termination has been requested.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when exit has been requested.
    #[must_use]
    pub fn exit_requested(&self) -> bool {
        core_on_context_state_read(self, ContextStateField::ExitRequested);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.exit_requested, false)
    }

    /// Updates the graceful exit requested flag, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `bool` - Whether exit is requested.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the flag changed.
    pub fn set_exit_requested(&self, value: bool) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::ExitRequested,
            |state: &mut ContextState| {
                if state.exit_requested == value {
                    false
                } else {
                    state.exit_requested = value;
                    true
                }
            },
        )
    }

    /// Returns the canonical cross-platform application lifecycle state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `AppState` - Current lifecycle state (`Active`, `Inactive`, `Background`, `Terminated`).
    #[must_use]
    pub fn app_state(&self) -> AppState {
        core_on_context_state_read(self, ContextStateField::AppState);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.app_state, AppState::Active)
    }

    /// Updates the canonical application lifecycle state, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `AppState` - Updated application lifecycle state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the state changed.
    pub fn set_app_state(&self, value: AppState) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::AppState, |state: &mut ContextState| {
            if state.app_state == value {
                false
            } else {
                state.app_state = value;
                true
            }
        })
    }

    /// Returns the live host network reachability status.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `NetworkStatus` - Current network reachability status.
    #[must_use]
    pub fn network_status(&self) -> NetworkStatus {
        core_on_context_state_read(self, ContextStateField::NetworkStatus);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.network_status,
            NetworkStatus::Online,
        )
    }

    /// Updates the live host network reachability status, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `NetworkStatus` - Updated network status.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the status changed.
    pub fn set_network_status(&self, value: NetworkStatus) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::NetworkStatus,
            |state: &mut ContextState| {
                if state.network_status == value {
                    false
                } else {
                    state.network_status = value;
                    true
                }
            },
        )
    }

    /// Returns whether the soft virtual keyboard / IME is currently visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the soft keyboard is visible.
    #[must_use]
    pub fn keyboard_visible(&self) -> bool {
        core_on_context_state_read(self, ContextStateField::KeyboardVisible);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.keyboard_visible, false)
    }

    /// Updates soft virtual keyboard visibility, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `bool` - Whether the soft keyboard is visible.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when visibility changed.
    pub fn set_keyboard_visible(&self, value: bool) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::KeyboardVisible,
            |state: &mut ContextState| {
                if state.keyboard_visible == value {
                    false
                } else {
                    state.keyboard_visible = value;
                    true
                }
            },
        )
    }

    /// Returns the current soft virtual keyboard height in logical pixels (`0.0` when hidden).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Keyboard height in logical pixels.
    #[must_use]
    pub fn keyboard_height(&self) -> f32 {
        core_on_context_state_read(self, ContextStateField::KeyboardHeight);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.keyboard_height, 0.0)
    }

    /// Updates the soft virtual keyboard height, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `f32` - Keyboard height in logical pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the height changed.
    pub fn set_keyboard_height(&self, value: f32) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::KeyboardHeight,
            |state: &mut ContextState| {
                if state.keyboard_height.to_bits() == value.to_bits() {
                    false
                } else {
                    state.keyboard_height = value;
                    true
                }
            },
        )
    }

    /// Returns the current screen or window orientation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `ScreenOrientation` - Active orientation.
    #[must_use]
    pub fn orientation(&self) -> ScreenOrientation {
        core_on_context_state_read(self, ContextStateField::Orientation);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.orientation,
            ScreenOrientation::Landscape,
        )
    }

    /// Updates the screen or window orientation, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `ScreenOrientation` - Updated orientation.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when orientation changed.
    pub fn set_orientation(&self, value: ScreenOrientation) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::Orientation,
            |state: &mut ContextState| {
                if state.orientation == value {
                    false
                } else {
                    state.orientation = value;
                    true
                }
            },
        )
    }

    /// Returns whether host OS battery saver / low-power mode is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when low-power mode is active.
    #[must_use]
    pub fn low_power_mode(&self) -> bool {
        core_on_context_state_read(self, ContextStateField::LowPowerMode);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.low_power_mode, false)
    }

    /// Updates the host OS low-power mode flag, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `bool` - Whether low-power mode is active.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the flag changed.
    pub fn set_low_power_mode(&self, value: bool) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::LowPowerMode,
            |state: &mut ContextState| {
                if state.low_power_mode == value {
                    false
                } else {
                    state.low_power_mode = value;
                    true
                }
            },
        )
    }

    /// Returns the active OS/browser preferred BCP-47 locale tag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `String` - Cloned BCP-47 locale string.
    #[must_use]
    pub fn locale(&self) -> String {
        core_on_context_state_read(self, ContextStateField::Locale);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.locale.clone(),
            DEFAULT_SYSTEM_LOCALE.to_string(),
        )
    }

    /// Updates the active BCP-47 locale tag, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `String` - Updated locale tag.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the locale changed.
    pub fn set_locale(&self, value: String) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::Locale, |state: &mut ContextState| {
            if state.locale == value {
                false
            } else {
                state.locale = value;
                true
            }
        })
    }

    /// Returns whether the primary application window currently holds input focus.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when focused.
    #[must_use]
    pub fn window_focused(&self) -> bool {
        core_on_context_state_read(self, ContextStateField::WindowFocused);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.window_focused, true)
    }

    /// Updates primary window focus state, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `bool` - Whether the window is focused.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when focus state changed.
    pub fn set_window_focused(&self, value: bool) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::WindowFocused,
            |state: &mut ContextState| {
                if state.window_focused == value {
                    false
                } else {
                    state.window_focused = value;
                    true
                }
            },
        )
    }

    /// Returns the live screen-aligned 6-DOF device motion sensor sample.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `DeviceMotionSample` - Current motion sample.
    #[must_use]
    pub fn device_motion(&self) -> DeviceMotionSample {
        core_on_context_state_read(self, ContextStateField::DeviceMotion);
        let Self { shared, .. } = self;
        shared.read_state(
            |state: &ContextState| state.device_motion,
            DeviceMotionSample::default(),
        )
    }

    /// Updates the live 6-DOF device motion sensor sample, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `DeviceMotionSample` - Updated motion sample.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the sample changed.
    pub fn set_device_motion(&self, value: DeviceMotionSample) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(
            ContextStateField::DeviceMotion,
            |state: &mut ContextState| {
                if state.device_motion == value {
                    false
                } else {
                    state.device_motion = value;
                    true
                }
            },
        )
    }

    /// Returns the most recently received deep link event, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Option<DeepLinkEvent>` - Cloned deep link event payload.
    #[must_use]
    pub fn deep_link(&self) -> Option<DeepLinkEvent> {
        core_on_context_state_read(self, ContextStateField::DeepLink);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.deep_link.clone(), None)
    }

    /// Updates the latest received deep link event, notifying listeners when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `Option<DeepLinkEvent>` - New deep link event or `None` to clear.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the deep link changed.
    pub fn set_deep_link(&self, value: Option<DeepLinkEvent>) -> bool {
        let Self { shared, .. } = self;
        shared.update_field(ContextStateField::DeepLink, |state: &mut ContextState| {
            if state.deep_link == value {
                false
            } else {
                state.deep_link = value;
                true
            }
        })
    }

    /// Returns a cloned handle to the active cross-platform persistent key-value storage backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloned persistent storage handle.
    #[must_use]
    pub fn storage_handle(&self) -> PlatformStorageHandle {
        let Self { shared, .. } = self;
        shared
            .storage
            .try_borrow()
            .map(|guard: Ref<'_, PlatformStorageHandle>| guard.clone())
            .unwrap_or_default()
    }

    /// Replaces the active cross-platform persistent key-value storage handle bound to this context.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `PlatformStorageHandle` - Storage handle provided by the platform backend or test harness.
    pub fn set_storage(&self, storage: PlatformStorageHandle) {
        let Self { shared, .. } = self;
        if let Ok(mut guard) = shared.storage.try_borrow_mut() {
            *guard = storage;
        }
    }

    /// Reads a UTF-8 value persisted under `key` from cross-platform local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `&str` - Non-empty preference key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Persisted value when present; `None` if missing or when `key` is empty.
    #[must_use]
    pub fn storage_get(&self, key: &str) -> Option<String> {
        if key.is_empty() {
            return None;
        }
        let handle: PlatformStorageHandle = self.storage_handle();
        handle.get(key)
    }

    /// Persists a UTF-8 `value` under `key` in cross-platform local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `&str` - Non-empty preference key.
    /// - `&str` - UTF-8 value to persist.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when persisted successfully; `false` when `key` is empty or the backend rejected the write.
    pub fn storage_set(&self, key: &str, value: &str) -> bool {
        if key.is_empty() {
            return false;
        }
        let handle: PlatformStorageHandle = self.storage_handle();
        handle.set(key, value).is_ok()
    }

    /// Removes `key` from cross-platform local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `&str` - Non-empty preference key to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when removed successfully; `false` when `key` is empty or the backend rejected the removal.
    pub fn storage_remove(&self, key: &str) -> bool {
        if key.is_empty() {
            return false;
        }
        let handle: PlatformStorageHandle = self.storage_handle();
        handle.remove(key).is_ok()
    }

    /// Clears all persisted key-value entries from cross-platform local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when cleared successfully; `false` on backend error.
    pub fn storage_clear(&self) -> bool {
        let handle: PlatformStorageHandle = self.storage_handle();
        handle.clear().is_ok()
    }

    /// Reads whether immersive fullscreen mode is currently active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` while immersive fullscreen is active.
    #[must_use]
    pub fn is_immersive_fullscreen(&self) -> bool {
        core_on_context_state_read(self, ContextStateField::ImmersiveFullscreen);
        let Self { shared, .. } = self;
        shared.read_state(|state: &ContextState| state.immersive_fullscreen, false)
    }

    /// Explicitly sets immersive fullscreen state across UI chrome and OS system bars.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `bool` - `true` to enter immersive fullscreen; `false` to exit and restore bars.
    pub fn set_immersive_fullscreen(&self, enabled: bool) {
        let Self { shared, .. } = self;
        let _: bool = shared.set_immersive_fullscreen_state(enabled);
    }

    /// Increments the nested immersive fullscreen entry count and activates fullscreen mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    pub fn enter_immersive_fullscreen(&self) {
        let Self { shared, .. } = self;
        let next: u32 = shared.fullscreen_depth.get().saturating_add(1);
        shared.fullscreen_depth.set(next);
        let changed: bool = shared.update_field(
            ContextStateField::ImmersiveFullscreen,
            |state: &mut ContextState| {
                if state.immersive_fullscreen {
                    false
                } else {
                    state.immersive_fullscreen = true;
                    true
                }
            },
        );
        if changed {
            notify_frame_needed();
        }
    }

    /// Decrements the nested immersive fullscreen entry count and restores bars when the count reaches zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    pub fn exit_immersive_fullscreen(&self) {
        let Self { shared, .. } = self;
        let next: u32 = shared.fullscreen_depth.get().saturating_sub(1);
        shared.fullscreen_depth.set(next);
        if next == 0 {
            let changed: bool = shared.update_field(
                ContextStateField::ImmersiveFullscreen,
                |state: &mut ContextState| {
                    if !state.immersive_fullscreen {
                        false
                    } else {
                        state.immersive_fullscreen = false;
                        true
                    }
                },
            );
            if changed {
                notify_frame_needed();
            }
        }
    }

    /// Dispatches a page-level `SystemEvent::Appear` to all currently active non-frozen hooks and visible observers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    pub fn emit_page_appear(&self) {
        let system_event: SystemEvent = SystemEvent::Appear;
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self
            .get_scene()
            .with_read(SceneTree::collect_visible_lifecycles, Vec::new());
        dispatch_lifecycle_system_event(&observers, &system_event);
        dispatch_system_event_listeners(&system_event);
    }

    /// Dispatches a page-level `SystemEvent::Disappear` to all currently active non-frozen hooks and visible observers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    pub fn emit_page_disappear(&self) {
        let system_event: SystemEvent = SystemEvent::Disappear;
        let observers: Vec<(NodeId, Rc<dyn Lifecycle>)> = self
            .get_scene()
            .with_read(SceneTree::collect_visible_lifecycles, Vec::new());
        dispatch_lifecycle_system_event(&observers, &system_event);
        dispatch_system_event_listeners(&system_event);
    }

    /// Dispatches `SystemEvent::Appear` strictly to `Lifecycle` components and scoped hooks within `root`'s subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `NodeId` - Routed page or component subtree root handle becoming active.
    pub fn emit_subtree_appear(&self, root: NodeId) {
        self.get_scene().emit_subtree_appear(root);
    }

    /// Dispatches `SystemEvent::Disappear` strictly to `Lifecycle` components and scoped hooks within `root`'s subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `NodeId` - Routed page or component subtree root handle becoming hidden.
    pub fn emit_subtree_disappear(&self, root: NodeId) {
        self.get_scene().emit_subtree_disappear(root);
    }

    /// Returns the monotonic runtime elapsed clock in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Elapsed runtime time in milliseconds.
    #[must_use]
    pub fn elapsed_ms(&self) -> u64 {
        let Self { shared, .. } = self;
        shared.clock_ms.get()
    }

    /// Advances the context's monotonic runtime clock by `delta_ms` milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `u64` - Milliseconds elapsed since the previous frame.
    pub(crate) fn advance_clock_ms(&self, delta_ms: u64) {
        let Self { shared, .. } = self;
        shared
            .clock_ms
            .set(shared.clock_ms.get().saturating_add(delta_ms));
    }

    /// Schedules a one-shot callback to run after `delay_ms` milliseconds across Native, Mobile, WebAssembly, and Headless runtimes with zero busy-spinning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `u64` - Delay in milliseconds (clamped to `>= 1`).
    /// - `CallbackFn` - One-shot closure invoked outside any scene or timer borrow once due.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique timeout identifier accepted by `cancel_timeout`.
    pub fn schedule_timeout<CallbackFn>(&self, delay_ms: u64, callback: CallbackFn) -> u64
    where
        CallbackFn: FnOnce() + 'static,
    {
        let Self { shared, .. } = self;
        let clamped_delay: u64 = delay_ms.max(1);
        let timer_id: u64 = shared.next_timer_id.get().wrapping_add(1).max(1);
        shared.next_timer_id.set(timer_id);
        let due_wall_ms: u64 = context_monotonic_wall_ms().saturating_add(clamped_delay);
        let due_clock_ms: u64 = shared.clock_ms.get().saturating_add(clamped_delay);
        if let Ok(mut timers) = shared.pending_timers.try_borrow_mut() {
            timers.push(ContextTimeoutEntry {
                id: timer_id,
                due_wall_ms,
                due_clock_ms,
                callback: Box::new(callback),
            });
        }
        notify_frame_needed();
        timer_id
    }

    /// Cancels a previously scheduled one-shot timeout if it has not yet fired.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `u64` - Timeout identifier returned by `schedule_timeout` (`0` is a no-op).
    pub fn cancel_timeout(&self, timer_id: u64) {
        if timer_id == 0 {
            return;
        }
        let Self { shared, .. } = self;
        if let Ok(mut timers) = shared.pending_timers.try_borrow_mut() {
            timers.retain(|entry: &ContextTimeoutEntry| entry.id != timer_id);
        }
    }

    /// Returns the remaining delay in milliseconds until the earliest pending timeout expires, or `None` when no timeouts are queued.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Milliseconds until the next timeout wakes (`>= 1`, or `0` if already due), else `None`.
    #[must_use]
    pub fn next_timeout_delay_ms(&self) -> Option<u64> {
        let Self { shared, .. } = self;
        let timers: Ref<'_, Vec<ContextTimeoutEntry>> = shared.pending_timers.try_borrow().ok()?;
        if timers.is_empty() {
            return None;
        }
        let wall_now: u64 = context_monotonic_wall_ms();
        let clock_now: u64 = shared.clock_ms.get();
        let mut min_rem: u64 = u64::MAX;
        for entry in timers.iter() {
            let wall_rem: u64 = entry.due_wall_ms.saturating_sub(wall_now);
            let clock_rem: u64 = entry.due_clock_ms.saturating_sub(clock_now);
            min_rem = min_rem.min(wall_rem.min(clock_rem));
        }
        Some(min_rem)
    }

    /// Drains and invokes all pending timeouts whose wall-clock or logical-clock deadline has elapsed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of due timeout callbacks invoked.
    pub fn drain_due_timeouts(&self) -> usize {
        let Self { shared, .. } = self;
        let wall_now: u64 = context_monotonic_wall_ms();
        let clock_now: u64 = shared.clock_ms.get();
        let mut due_callbacks: Vec<ContextTimeoutCallback> = Vec::new();
        if let Ok(mut timers) = shared.pending_timers.try_borrow_mut() {
            if timers.is_empty() {
                return 0;
            }
            let mut remaining: Vec<ContextTimeoutEntry> = Vec::with_capacity(timers.len());
            for entry in timers.drain(..) {
                if wall_now >= entry.due_wall_ms || clock_now >= entry.due_clock_ms {
                    due_callbacks.push(entry.callback);
                } else {
                    remaining.push(entry);
                }
            }
            *timers = remaining;
        }
        let fired_count: usize = due_callbacks.len();
        if fired_count > 0 {
            with_context(self.clone(), || {
                for callback in due_callbacks.into_iter() {
                    callback();
                }
            });
            notify_frame_needed();
        }
        fired_count
    }

    /// Requests graceful OS-level application termination across all platforms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    pub fn request_exit(&self) {
        let _: bool = self.set_exit_requested(true);
        let _: bool = dispatch_native_action(NATIVE_ACTION_EXIT, "", "");
    }

    /// Copies `text` to the host OS or browser clipboard via native clipboard hooks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Context reference.
    /// - `&str` - UTF-8 text string to copy.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a native or host clipboard bridge accepted `text`.
    pub fn copy_to_clipboard(&self, text: &str) -> bool {
        write_system_clipboard(text)
    }

    /// Creates a `View` node with the given style.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `Style` - Initial style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created node handle.
    pub fn view(&mut self, style: Style) -> NodeId {
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_view(style),
            NodeId::default(),
        )
    }

    /// Creates a `Text` node with static initial text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `String` - Text content.
    /// - `Style` - Text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created node handle.
    pub fn text(&mut self, content: String, style: Style) -> NodeId {
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_text(content, style),
            NodeId::default(),
        )
    }

    /// Creates a `ScrollView` node with the given style.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `Style` - Scroll container style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created scroll view handle.
    pub fn scroll_view(&mut self, style: Style) -> NodeId {
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_scroll_view(style),
            NodeId::default(),
        )
    }

    /// Creates an `Input` node with initial state and style.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `InputNodeState` - Initial input state.
    /// - `Style` - Input style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created input handle.
    pub fn input(&mut self, state: InputNodeState, style: Style) -> NodeId {
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_input(state, style),
            NodeId::default(),
        )
    }

    /// Creates an `Image` node with decoded RGBA8 pixel data.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `ImageBuffer` - Image buffer.
    /// - `Style` - Image style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created image handle.
    pub fn image(&mut self, buffer: ImageBuffer, style: Style) -> NodeId {
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_image(buffer, style),
            NodeId::default(),
        )
    }

    /// Creates a `Canvas` node bound to a custom draw callback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `Style` - Canvas style.
    /// - `CallbackFn` - Draw callback receiving node bounds and mutable `DisplayList`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created canvas handle.
    pub fn canvas<CallbackFn>(&mut self, style: Style, painter: CallbackFn) -> NodeId
    where
        CallbackFn: FnMut(Rect, &mut DisplayList) + 'static,
    {
        self.canvas_with_caching(style, CanvasCaching::DynamicPerFrame, painter)
    }

    /// Creates a `Canvas` node bound to a custom draw callback with an explicit `CanvasCaching` strategy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `Style` - Canvas style.
    /// - `CanvasCaching` - Fragment caching strategy (`DynamicPerFrame` or `RetainedStatic`).
    /// - `CallbackFn` - Draw callback receiving node bounds and mutable `DisplayList`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created canvas handle.
    pub fn canvas_with_caching<CallbackFn>(
        &mut self,
        style: Style,
        caching: CanvasCaching,
        painter: CallbackFn,
    ) -> NodeId
    where
        CallbackFn: FnMut(Rect, &mut DisplayList) + 'static,
    {
        let callback_fn: CanvasDrawCallback = Rc::new(RefCell::new(painter));
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_canvas_with_caching(style, caching, callback_fn),
            NodeId::default(),
        )
    }

    /// Creates an overlay `Portal` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `Style` - Portal style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created portal handle.
    pub fn portal(&mut self, style: Style) -> NodeId {
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_portal(style),
            NodeId::default(),
        )
    }

    /// Creates a transparent logical `Fragment` grouping container for sibling nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Created fragment handle.
    pub fn fragment(&mut self) -> NodeId {
        self.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_fragment(),
            NodeId::default(),
        )
    }

    /// Appends `child` to `parent`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Parent container.
    /// - `NodeId` - Child node.
    pub fn append(&mut self, parent: NodeId, child: NodeId) {
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_child(parent, child);
            },
            (),
        );
    }

    /// Appends a slice of `children` to `parent` under a single scene write lock and dirty pass.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Parent container.
    /// - `&[NodeId]` - Ordered child node slice.
    pub fn append_many(&mut self, parent: NodeId, children: &[NodeId]) {
        if children.is_empty() {
            return;
        }
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.append_children(parent, children);
            },
            (),
        );
    }

    /// Registers a pointer-enter handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-enter callback closure.
    pub fn on_pointer_enter<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_pointer_enter(Some(handler));
                }
            },
            (),
        );
    }

    /// Registers a pointer-leave handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-leave callback closure.
    pub fn on_pointer_leave<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_pointer_leave(Some(handler));
                }
            },
            (),
        );
    }

    /// Registers a focus-gained handler on `node_id` and marks it focusable.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Focus callback closure receiving `EventKind::Focus`.
    pub fn on_focus<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_focus(Some(handler));
                    node.get_mut_interaction().set_focusable(true);
                }
            },
            (),
        );
    }

    /// Registers a focus-lost handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Blur callback closure receiving `EventKind::Blur`.
    pub fn on_blur<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_blur(Some(handler));
                }
            },
            (),
        );
    }

    /// Configures whether `node_id` participates in keyboard focus navigation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `bool` - Whether keyboard focus is enabled.
    pub fn set_focusable(&mut self, node_id: NodeId, focusable: bool) {
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_interaction().set_focusable(focusable);
                }
            },
            (),
        );
    }

    /// Registers a click handler on `node_id` and sets pointer cursor automatically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node.
    /// - `CallbackFn` - Click callback closure.
    pub fn on_click<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_click(Some(handler));
                    node.get_mut_interaction().set_focusable(true);
                    let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
                    if paint.get_cursor() == CursorIcon::Default {
                        paint.set_cursor(CursorIcon::Pointer);
                    }
                }
            },
            (),
        );
    }

    /// Registers a secondary right-click context-menu handler on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node.
    /// - `CallbackFn` - Context-menu callback closure receiving `EventKind::ContextMenu(Point)`.
    pub fn on_context_menu<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_context_menu(Some(handler));
                }
            },
            (),
        );
    }

    /// Registers a change handler on an `Input` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target input node.
    /// - `CallbackFn` - Change callback closure.
    pub fn on_change<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_change(Some(handler));
                }
            },
            (),
        );
    }

    /// Attaches semantic accessibility properties to `node_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target scene node.
    /// - `A11yProps` - Semantic role, label, hint, and state metadata.
    pub fn set_a11y(&mut self, node_id: NodeId, props: A11yProps) {
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.set_a11y(Some(props));
                }
            },
            (),
        );
    }

    /// Registers a scroll handler on a scrollable container node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target scroll container node.
    /// - `CallbackFn` - Scroll callback closure receiving `EventKind::Scroll(delta)`.
    pub fn on_scroll<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_scroll(Some(handler));
                }
            },
            (),
        );
    }

    /// Registers a pointer-down handler on `node_id` for draggable interactive controls.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-down callback closure.
    pub fn on_pointer_down<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_pointer_down(Some(handler));
                    let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
                    if paint.get_cursor() == CursorIcon::Default {
                        paint.set_cursor(CursorIcon::Pointer);
                    }
                }
            },
            (),
        );
    }

    /// Registers a pointer-move handler on `node_id` receiving captured drag coordinates while pressed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-move callback closure.
    pub fn on_pointer_move<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_pointer_move(Some(handler));
                }
            },
            (),
        );
    }

    /// Registers a pointer-up handler on `node_id` invoked when drag capture releases.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-up callback closure.
    pub fn on_pointer_up<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_pointer_up(Some(handler));
                }
            },
            (),
        );
    }

    /// Registers a pointer-cancel handler on `node_id` invoked when OS or gesture arbitration cancels a press.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Pointer-cancel callback closure receiving `EventKind::PointerCancel`.
    pub fn on_pointer_cancel<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_pointer_cancel(Some(handler));
                }
            },
            (),
        );
    }

    /// Registers a hover handler on `node_id` invoked on both `PointerEnter` and `PointerLeave`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Hover callback closure receiving `EventKind::PointerEnter` or `PointerLeave`.
    pub fn on_hover<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        let leave_handler: EventHandler = handler.clone();
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_pointer_enter(Some(handler));
                    node.get_mut_handlers()
                        .set_on_pointer_leave(Some(leave_handler));
                }
            },
            (),
        );
    }

    /// Registers a keyboard key-down handler on `node_id` and marks it focusable.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target node handle.
    /// - `CallbackFn` - Key-down callback closure receiving `EventKind::KeyDown`.
    pub fn on_key<CallbackFn>(&mut self, node_id: NodeId, callback: CallbackFn)
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let handler: EventHandler = Rc::new(RefCell::new(callback));
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    node.get_mut_handlers().set_on_key_down(Some(handler));
                    node.get_mut_interaction().set_focusable(true);
                }
            },
            (),
        );
    }

    /// Records virtualized scroll progress on `node_id` so the overlay scrollbar tracks accurately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target virtualized scroll container.
    /// - `f32` - Active virtual vertical scroll offset in logical pixels.
    /// - `f32` - Full virtualized content height in logical pixels.
    pub fn set_virtual_scroll(&mut self, node_id: NodeId, scroll_y: f32, content_height: f32) {
        self.get_scene()
            .set_virtual_scroll(node_id, scroll_y, content_height);
    }

    /// Sets the concrete inner pixel scroll offset on `node_id` (used by virtualized lists for sub-pixel alignment).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeId` - Target scroll container.
    /// - `Point` - Scroll offset `(x, y)` in logical pixels.
    pub fn set_scroll_offset(&mut self, node_id: NodeId, offset: Point) {
        self.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(node_id, offset);
            },
            (),
        );
    }

    /// Starts a smooth paint/transform transition on `transition.get_node()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Build context.
    /// - `NodeTransition` - Transition specification.
    pub fn start_transition(&mut self, transition: NodeTransition) {
        self.get_scene().start_transition(transition);
    }

    /// Discards all pending one-shot timeout callbacks outside the timer queue `RefCell` borrow.
    pub(crate) fn clear_pending_timers(&self) {
        let Self { shared, .. } = self;
        let mut dropped: Vec<ContextTimeoutEntry> = Vec::new();
        if let Ok(mut timers) = shared.pending_timers.try_borrow_mut() {
            dropped = take(&mut *timers);
        }
        drop(dropped);
    }
}

/// Restores the previously bound ambient `Context` when leaving scope.
impl Drop for ContextGuard {
    /// Restores the saved thread-local `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable scope guard being dropped.
    fn drop(&mut self) {
        let Self { previous } = self;
        let restored: Option<Context> = previous.take();
        let _: Result<(), _> = ACTIVE_CONTEXT.try_with(|slot: &RefCell<Option<Context>>| {
            if let Ok(mut guard) = slot.try_borrow_mut() {
                *guard = restored;
            }
        });
    }
}

/// `NodeRefTarget` implementation storing a `NodeId` directly into a mutable local binding.
impl NodeRefTarget for NodeId {
    /// Assigns `id` to `self`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target `NodeId` slot.
    /// - `NodeId` - Mounted node handle.
    fn bind_node_ref(&mut self, id: NodeId) {
        *self = id;
    }
}

/// `NodeRefTarget` implementation storing a `NodeId` into an `Option<NodeId>`.
impl NodeRefTarget for Option<NodeId> {
    /// Assigns `Some(id)` to `self`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target optional `NodeId` slot.
    /// - `NodeId` - Mounted node handle.
    fn bind_node_ref(&mut self, id: NodeId) {
        *self = Some(id);
    }
}

/// `NodeRefTarget` implementation storing a `NodeId` into a `Cell<NodeId>`.
impl NodeRefTarget for Cell<NodeId> {
    /// Sets `self` to `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target `Cell<NodeId>`.
    /// - `NodeId` - Mounted node handle.
    fn bind_node_ref(&mut self, id: NodeId) {
        self.set(id);
    }
}

/// `NodeRefTarget` implementation storing a `NodeId` into a shared `Rc<Cell<NodeId>>`.
impl NodeRefTarget for Rc<Cell<NodeId>> {
    /// Sets the shared cell value to `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target shared `Cell<NodeId>`.
    /// - `NodeId` - Mounted node handle.
    fn bind_node_ref(&mut self, id: NodeId) {
        self.set(id);
    }
}

/// `NodeRefTarget` implementation storing a `NodeId` into a `Cell<Option<NodeId>>`.
impl NodeRefTarget for Cell<Option<NodeId>> {
    /// Sets `self` to `Some(id)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target `Cell<Option<NodeId>>`.
    /// - `NodeId` - Mounted node handle.
    fn bind_node_ref(&mut self, id: NodeId) {
        self.set(Some(id));
    }
}

/// `NodeRefTarget` implementation storing a `NodeId` into a shared `Rc<Cell<Option<NodeId>>>`.
impl NodeRefTarget for Rc<Cell<Option<NodeId>>> {
    /// Sets the shared cell value to `Some(id)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Target shared `Cell<Option<NodeId>>`.
    /// - `NodeId` - Mounted node handle.
    fn bind_node_ref(&mut self, id: NodeId) {
        self.set(Some(id));
    }
}

/// `TextNodeContent` implementation mounting an owned `String` as a static text node.
impl TextNodeContent for String {
    /// Mounts a static text scene node from this `String`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Owned text string.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self, style)
    }

    /// Mounts a static text scene node from this `String` using the ambient `Context` without cloning it.
    ///
    /// # Arguments
    ///
    /// - `Self` - Owned text string.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        with_current_context(|ctx: &Context| {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| tree.create_text(self, style),
                NodeId::default(),
            )
        })
    }
}

/// `TextNodeContent` implementation mounting a string slice as a static text node.
impl TextNodeContent for &str {
    /// Mounts a static text scene node from this `&str`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed text slice.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self.to_string(), style)
    }

    /// Mounts a static text scene node from this `&str` using the ambient `Context` without cloning it.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed text slice.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        let owned: String = self.to_string();
        with_current_context(|ctx: &Context| {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| tree.create_text(owned, style),
                NodeId::default(),
            )
        })
    }
}

/// `TextNodeContent` implementation mounting a borrowed `&String` as a static text node.
impl TextNodeContent for &String {
    /// Mounts a static text scene node from this `&String`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed string reference.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self.clone(), style)
    }

    /// Mounts a static text scene node from this `&String` using the ambient `Context` without cloning it.
    ///
    /// # Arguments
    ///
    /// - `Self` - Borrowed string reference.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        let owned: String = self.clone();
        with_current_context(|ctx: &Context| {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| tree.create_text(owned, style),
                NodeId::default(),
            )
        })
    }
}

/// `TextNodeContent` implementation mounting a `Cow<str>` as a static text node.
impl TextNodeContent for Cow<'_, str> {
    /// Mounts a static text scene node from this `Cow<str>`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Copy-on-write string value.
    /// - `&mut Context` - Active scene build context.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_content(self, ctx: &mut Context, style: Style) -> NodeId {
        ctx.text(self.into_owned(), style)
    }

    /// Mounts a static text scene node from this `Cow<str>` using the ambient `Context` without cloning it.
    ///
    /// # Arguments
    ///
    /// - `Self` - Copy-on-write string value.
    /// - `Style` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted text node handle.
    fn mount_text_current(self, style: Style) -> NodeId {
        let owned: String = self.into_owned();
        with_current_context(|ctx: &Context| {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| tree.create_text(owned, style),
                NodeId::default(),
            )
        })
    }
}

/// Static associated API wrappers on `Context`.
impl Context {
    /// Runs `operation` with `ctx` bound as the active ambient `Context`, restoring any previous context on exit.
    ///
    /// # Arguments
    ///
    /// - `Context` - Framework context to bind during `operation`.
    /// - `CallbackFn` - Closure executing declarative UI construction (`view!` or components).
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value returned by `operation`.
    pub fn with<CallbackFn, ReturnValue>(ctx: Context, operation: CallbackFn) -> ReturnValue
    where
        CallbackFn: FnOnce() -> ReturnValue,
    {
        with_context(ctx, operation)
    }

    /// Returns a cloned handle to the active ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `Context` - Currently bound ambient framework context.
    #[must_use]
    pub fn current() -> Context {
        current_context()
    }

    /// Returns `true` when an ambient `Context` is currently bound on this thread.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `with_context` or `App::mount` is active.
    #[must_use]
    pub fn has() -> bool {
        has_context()
    }

    /// Returns the active `PlatformKind` from the ambient `Context`.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - Execution platform kind.
    #[must_use]
    pub fn current_platform() -> PlatformKind {
        current_platform()
    }

    /// Returns a monotonic wall-clock timestamp in milliseconds portable across Native and WebAssembly targets.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic elapsed wall-clock milliseconds.
    #[must_use]
    pub fn monotonic_wall_ms() -> u64 {
        context_monotonic_wall_ms()
    }

    /// Invokes `operation` with a shared reference to the ambient `Context` without cloning `Context` when bound.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure receiving `&Context`.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value returned by `operation`.
    pub fn with_current<CallbackFn, ReturnValue>(operation: CallbackFn) -> ReturnValue
    where
        CallbackFn: FnOnce(&Context) -> ReturnValue,
    {
        with_current_context(operation)
    }

    /// Converts any string-like value into an owned `String` for declarative `view!` macro expansion.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - String-like text value implementing `Into<String>`.
    ///
    /// # Returns
    ///
    /// - `String` - Owned UTF-8 text string.
    #[must_use]
    pub fn into_text<ValueType>(value: ValueType) -> String
    where
        ValueType: Into<String>,
    {
        into_text(value)
    }

    /// Registers a zero-allocation platform frame-wakeup callback invoked whenever reactive or scene state dirties an idle frame loop.
    ///
    /// # Arguments
    ///
    /// - `fn()` - Wakeup callback requesting the next host VSync or `requestAnimationFrame` presentation.
    pub fn register_frame_wakeup(hook: fn()) {
        register_frame_wakeup(hook)
    }

    /// Marks that pending reactive or scene updates require presentation and invokes the registered wakeup hook on idle-to-dirty edges.
    #[inline(always)]
    pub fn notify_frame_needed() {
        notify_frame_needed()
    }

    /// Atomically consumes and clears the pending frame-wakeup flag before rendering a frame.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one reactive or scene invalidation occurred since the previous take.
    #[must_use]
    #[inline(always)]
    pub fn take_frame_needed() -> bool {
        take_frame_needed()
    }

    /// Returns whether a reactive or scene invalidation has marked a new frame as needed without consuming the flag.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a new frame presentation has been requested.
    #[must_use]
    #[inline(always)]
    pub fn is_frame_needed() -> bool {
        is_frame_needed()
    }

    /// Requests that the active application immediately cancel ongoing touch-fling inertia and smooth-scroll momentum.
    pub fn request_cancel_scroll_inertia() {
        request_cancel_scroll_inertia()
    }

    /// Requests that the active desktop application toggle OS window maximization (filling the screen work area or restoring prior size without entering fullscreen space).
    pub fn request_toggle_window_maximize() {
        request_toggle_window_maximize()
    }

    /// Consumes and returns whether a desktop window maximize toggle request is pending.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a maximize toggle request was pending and consumed.
    #[must_use]
    pub fn take_toggle_window_maximize_request() -> bool {
        take_toggle_window_maximize_request()
    }

    /// Inserts a decoded RGBA8 `ImageBuffer` into the thread-local network image cache under `url`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical resolved image URL or asset path.
    /// - `ImageBuffer` - Decoded RGBA8 image buffer.
    pub fn cache_network_image(url: &str, buffer: ImageBuffer) {
        cache_network_image(url, buffer)
    }

    /// Looks up a previously decoded `ImageBuffer` for `url` in O(1) without triggering network I/O.
    ///
    /// # Arguments
    ///
    /// - `&str` - Canonical resolved image URL or asset path.
    ///
    /// # Returns
    ///
    /// - `Option<ImageBuffer>` - Cached RGBA8 image buffer when available.
    #[must_use]
    pub fn cached_network_image(url: &str) -> Option<ImageBuffer> {
        cached_network_image(url)
    }

    /// Clears all entries from the thread-local decoded network image cache and pending waiter registry.
    pub fn clear_network_image_cache() {
        clear_network_image_cache()
    }

    /// Requests a decoded RGBA8 `ImageBuffer` for `url`, invoking `on_ready` immediately on cache hit or asynchronously once decoded on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Resolved asset URL or path to load.
    /// - `NetworkImageCallback` - Callback receiving `Some(ImageBuffer)` on success or `None` on failure.
    pub fn request_network_image(url: &str, on_ready: NetworkImageCallback) {
        request_network_image(url, on_ready)
    }
}

/// Extended static associated API wrappers on `Context`.
impl Context {
    /// Unregisters any active platform frame-wakeup callback.
    pub fn clear_frame_wakeup() {
        clear_frame_wakeup()
    }

    /// Finalizes an in-flight network image fetch for `url`, caching successful buffers and notifying all waiting callbacks.
    ///
    /// # Arguments
    ///
    /// - `&str` - Resolved image URL key.
    /// - `Option<ImageBuffer>` - Decoded RGBA8 buffer on success, or `None` on load failure.
    pub fn complete_network_image_load(url: &str, result: Option<ImageBuffer>) {
        complete_network_image_load(url, result)
    }
}
