use super::*;

/// Optional focus accessor helpers for `RetainedScrollLayer`.
impl RetainedScrollLayer {
    /// Returns the saved focused descendant node handle, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Retained scroll layer reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Saved focused node handle.
    #[must_use]
    pub fn focused_node(&self) -> Option<NodeId> {
        let Self { focused_node, .. } = self;
        *focused_node
    }
}

/// Bounded retained scroll-layer capture, restoration, and target-page pre-warming for `RetainedLayerRegistry`.
impl RetainedLayerRegistry {
    /// Creates an empty `RetainedLayerRegistry`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty retained layer registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns a cloned snapshot of the retained layer record for `route_key`, if registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry reference.
    /// - `&str` - Canonical route path.
    ///
    /// # Returns
    ///
    /// - `Option<RetainedScrollLayer>` - Retained layer snapshot when present.
    #[must_use]
    pub fn get_layer(&self, route_key: &str) -> Option<RetainedScrollLayer> {
        self.get_entries().get(route_key).cloned()
    }

    /// Removes a retained layer entry when its page is explicitly destroyed (`PageRetention::Destroy`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry.
    /// - `&str` - Canonical route path.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an entry was removed.
    pub fn remove_layer(&mut self, route_key: &str) -> bool {
        self.get_mut_entries().remove(route_key).is_some()
    }

    /// Captures a leaving page's scroll offsets, focused descendant, and active descendant animation timelines without resetting them.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&str` - Canonical route path of the leaving page.
    /// - `NodeId` - Outer `ScrollView` wrapper node handle.
    /// - `f64` - Current page animation timeline clock in seconds.
    ///
    /// # Returns
    ///
    /// - `RetainedScrollLayer` - Captured retained layer snapshot.
    pub fn capture_page_state(
        &mut self,
        tree: &mut SceneTree,
        route_key: &str,
        wrapper: NodeId,
        timeline_secs: f64,
    ) -> RetainedScrollLayer {
        let tick: u64 = self.bump_touch_clock();
        let primary_scroll: Point = tree
            .get_node(wrapper)
            .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_scroll_offset())
            .unwrap_or_default();
        let mut nested_scrolls: Vec<(NodeId, Point)> = Vec::new();
        let mut subtree_ids: HashSet<NodeId> = HashSet::new();
        let mut stack: Vec<NodeId> = vec![wrapper];
        while let Some(cur) = stack.pop() {
            if !subtree_ids.insert(cur) {
                continue;
            }
            if let Some(node) = tree.get_node(cur) {
                if cur != wrapper
                    && nested_scrolls.len() < RETAINED_NESTED_SCROLL_CAP
                    && node.get_style().get_layout().get_overflow() == Overflow::Scroll
                {
                    let off: Point = node.get_layout_box().get_scroll_offset();
                    nested_scrolls.push((cur, off));
                }
                for child in tree.children_iter(cur) {
                    stack.push(child);
                }
            }
        }
        let focused_in_page: Option<NodeId> = tree
            .get_focus()
            .focused_node()
            .filter(|fid: &NodeId| subtree_ids.contains(fid));
        let mut suspended: Vec<NodeTransition> = Vec::new();
        tree.get_mut_transitions()
            .retain(|transform_val: &NodeTransition| {
                let target: NodeId = transform_val.get_node();
                if target != wrapper && subtree_ids.contains(&target) {
                    if suspended.len() < RETAINED_TRANSITION_CAP {
                        suspended.push(*transform_val);
                    }
                    false
                } else {
                    true
                }
            });
        let existing_meta: Option<(u64, u64, u64, usize, usize, f64)> = self
            .get_entries()
            .get(route_key)
            .map(|event_ref: &RetainedScrollLayer| {
                (
                    event_ref.get_layer_generation(),
                    event_ref.get_reuse_count(),
                    event_ref.get_prewarm_count(),
                    event_ref.get_prewarmed_layout_nodes(),
                    event_ref.get_prewarmed_glyph_strings(),
                    event_ref.get_animation_timeline_secs(),
                )
            });
        let (generation, reuse_count, prewarm_count, warmed_nodes, warmed_glyphs, prev_tl): (
            u64,
            u64,
            u64,
            usize,
            usize,
            f64,
        ) = match existing_meta {
            Some(matrix_elems)
                if self.get_entries().get(route_key).is_some_and(
                    |error_val: &RetainedScrollLayer| error_val.get_wrapper_node() == wrapper,
                ) =>
            {
                matrix_elems
            }
            _ => (self.allocate_generation(), 0, 0, 0, 0, 0.0),
        };
        let preserved_timeline: f64 = if timeline_secs > prev_tl {
            timeline_secs
        } else {
            prev_tl
        };
        let record: RetainedScrollLayer = RetainedScrollLayer {
            route_key: route_key.to_string(),
            wrapper_node: wrapper,
            layer_generation: generation,
            scroll_offset: primary_scroll,
            nested_scroll_offsets: nested_scrolls,
            focused_node: focused_in_page,
            animation_timeline_secs: preserved_timeline,
            suspended_transitions: suspended,
            reuse_count,
            prewarm_count,
            prewarmed_layout_nodes: warmed_nodes,
            prewarmed_glyph_strings: warmed_glyphs,
            last_used_tick: tick,
        };
        self.evict_oldest_if_full(route_key);
        let _: Option<RetainedScrollLayer> = self
            .get_mut_entries()
            .insert(route_key.to_string(), record.clone());
        record
    }

    /// Restores a frozen page's retained scroll offsets, input focus, and suspended animation timelines when switching back to `route_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `&str` - Canonical route path of the entering page.
    ///
    /// # Returns
    ///
    /// - `Option<RetainedScrollLayer>` - Updated retained layer snapshot after reuse, or `None` when not cached.
    pub fn restore_page_state(
        &mut self,
        tree: &mut SceneTree,
        route_key: &str,
    ) -> Option<RetainedScrollLayer> {
        let tick: u64 = self.bump_touch_clock();
        let entry_clone: RetainedScrollLayer = self.get_entries().get(route_key)?.clone();
        let wrapper: NodeId = entry_clone.get_wrapper_node();
        if tree.get_node(wrapper).is_none() {
            let _: Option<RetainedScrollLayer> = self.get_mut_entries().remove(route_key);
            return None;
        }
        let cur_scroll: Point = tree
            .get_node(wrapper)
            .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_scroll_offset())
            .unwrap_or_default();
        let saved_scroll: Point = entry_clone.get_scroll_offset();
        if (cur_scroll.get_x() - saved_scroll.get_x()).abs() > 0.01
            || (cur_scroll.get_y() - saved_scroll.get_y()).abs() > 0.01
        {
            tree.set_scroll_offset(wrapper, saved_scroll);
        }
        for &(nid, off) in entry_clone.get_nested_scroll_offsets().iter() {
            if let Some(node) = tree.get_node(nid) {
                let now_off: Point = node.get_layout_box().get_scroll_offset();
                if (now_off.get_x() - off.get_x()).abs() > 0.01
                    || (now_off.get_y() - off.get_y()).abs() > 0.01
                {
                    tree.set_scroll_offset(nid, off);
                }
            }
        }
        if let Some(fid) = entry_clone.focused_node()
            && let Some(node) = tree.get_node(fid)
            && !matches!(node.get_kind(), NodeKind::Input(_))
        {
            tree.get_mut_focus().set_focused(Some(fid));
        }
        for transform_val in entry_clone.get_suspended_transitions().iter().copied() {
            if tree.get_node(transform_val.get_node()).is_some() {
                tree.start_transition(transform_val);
            }
        }
        let next_reuse: u64 = entry_clone.get_reuse_count().saturating_add(1);
        let Self {
            entries,
            total_reuse_hits,
            ..
        } = self;
        *total_reuse_hits = total_reuse_hits.saturating_add(1);
        if let Some(slot) = entries.get_mut(route_key) {
            slot.set_reuse_count(next_reuse);
            slot.set_last_used_tick(tick);
            slot.get_mut_suspended_transitions().clear();
            return Some(slot.clone());
        }
        None
    }

    /// Pre-warms layout node inspection, glyph text samples, and retained scroll layer registration for `route_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry.
    /// - `&SceneTree` - Scene tree containing the target page wrapper.
    /// - `&str` - Canonical route path being pre-warmed.
    /// - `NodeId` - Target page outer wrapper node handle.
    /// - `&[&str]` - Additional representative text labels to warm into glyph shaping caches.
    ///
    /// # Returns
    ///
    /// - `PagePrewarmReport` - Summary of warmed nodes, glyphs, and retained scroll layer reuse.
    pub fn prewarm_page_resources(
        &mut self,
        tree: &SceneTree,
        route_key: &str,
        wrapper: NodeId,
        sample_texts: &[&str],
    ) -> PagePrewarmReport {
        let tick: u64 = self.bump_touch_clock();
        let mut nodes_warmed: usize = 0;
        let mut scroll_layers: usize = 0;
        let mut glyph_strings: usize = sample_texts
            .iter()
            .filter(|source_val: &&&str| !source_val.is_empty())
            .count();
        let mut stack: Vec<NodeId> = vec![wrapper];
        let mut visited: HashSet<NodeId> = HashSet::new();
        while let Some(cur) = stack.pop() {
            if !visited.insert(cur) {
                continue;
            }
            if let Some(node) = tree.get_node(cur) {
                nodes_warmed += 1;
                if node.get_style().get_layout().get_overflow() == Overflow::Scroll {
                    scroll_layers += 1;
                }
                if let NodeKind::Text(content) = node.get_kind()
                    && !content.is_empty()
                {
                    glyph_strings += 1;
                }
                for child in tree.children_iter(cur) {
                    stack.push(child);
                }
            }
        }
        let existing_same_wrapper: bool = self
            .get_entries()
            .get(route_key)
            .is_some_and(|event_ref: &RetainedScrollLayer| event_ref.get_wrapper_node() == wrapper);
        let generation: u64 = if existing_same_wrapper {
            self.get_entries()
                .get(route_key)
                .map(|error_val: &RetainedScrollLayer| error_val.get_layer_generation())
                .unwrap_or_else(|| self.allocate_generation())
        } else {
            self.allocate_generation()
        };
        let scroll_off: Point = tree
            .get_node(wrapper)
            .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_scroll_offset())
            .unwrap_or_default();
        self.evict_oldest_if_full(route_key);
        let Self {
            entries,
            total_prewarms,
            ..
        } = self;
        *total_prewarms = total_prewarms.saturating_add(1);
        if let Some(existing) = entries.get_mut(route_key)
            && existing.get_wrapper_node() == wrapper
        {
            existing.set_prewarm_count(existing.get_prewarm_count().saturating_add(1));
            existing.set_prewarmed_layout_nodes(nodes_warmed);
            existing.set_prewarmed_glyph_strings(glyph_strings);
            existing.set_last_used_tick(tick);
        } else {
            let entry: RetainedScrollLayer = RetainedScrollLayer {
                route_key: route_key.to_string(),
                wrapper_node: wrapper,
                layer_generation: generation,
                scroll_offset: scroll_off,
                nested_scroll_offsets: Vec::new(),
                focused_node: None,
                animation_timeline_secs: 0.0,
                suspended_transitions: Vec::new(),
                reuse_count: 0,
                prewarm_count: 1,
                prewarmed_layout_nodes: nodes_warmed,
                prewarmed_glyph_strings: glyph_strings,
                last_used_tick: tick,
            };
            let _: Option<RetainedScrollLayer> = entries.insert(route_key.to_string(), entry);
        }
        PagePrewarmReport {
            route_key: route_key.to_string(),
            layout_nodes_warmed: nodes_warmed,
            glyph_strings_warmed: glyph_strings,
            retained_layer_reused: existing_same_wrapper,
            scroll_layers_preserved: scroll_layers.max(1),
        }
    }

    /// Allocates the next monotonic layer generation identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly assigned non-zero layer generation.
    fn allocate_generation(&mut self) -> u64 {
        let Self {
            next_generation, ..
        } = self;
        *next_generation = next_generation.saturating_add(1);
        *next_generation
    }

    /// Advances and returns the monotonic LRU touch clock.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry.
    ///
    /// # Returns
    ///
    /// - `u64` - Updated monotonic touch tick.
    fn bump_touch_clock(&mut self) -> u64 {
        let Self { touch_clock, .. } = self;
        *touch_clock = touch_clock.saturating_add(1);
        *touch_clock
    }

    /// Evicts the least recently used entry when capacity reaches `RETAINED_LAYER_MAX_ENTRIES`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable registry.
    /// - `&str` - Incoming route key excluded from eviction.
    fn evict_oldest_if_full(&mut self, keep_key: &str) {
        if self.get_entries().len() < RETAINED_LAYER_MAX_ENTRIES
            || self.get_entries().contains_key(keep_key)
        {
            return;
        }
        let oldest_key: Option<String> = self
            .get_entries()
            .iter()
            .filter(|(entry_index, _): &(&String, &RetainedScrollLayer)| {
                entry_index.as_str() != keep_key
            })
            .min_by_key(|(_, item_val): &(&String, &RetainedScrollLayer)| {
                item_val.get_last_used_tick()
            })
            .map(|(axis_index, _): (&String, &RetainedScrollLayer)| axis_index.clone());
        if let Some(key) = oldest_key {
            let _: Option<RetainedScrollLayer> = self.get_mut_entries().remove(&key);
        }
    }
}
