use super::*;

/// Core layout solver, split cache management, and spatial hit-testing operations for `LayoutEngine`.
impl LayoutEngine {
    /// Computes layout for the entire `tree` within `viewport`, skipping clean cached subtrees.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine.
    /// - `&mut SceneTree` - Retained scene tree to lay out.
    /// - `Size` - Logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `LayoutStats` - Computed vs cached subtree counts.
    pub fn compute(&mut self, tree: &mut SceneTree, viewport: Size) -> LayoutStats {
        let Self {
            track_damage,
            damage_fallback,
            layout_snapshots,
            ..
        } = self;
        *track_damage = false;
        *damage_fallback = LAYOUT_FALLBACK_NONE;
        layout_snapshots.clear();
        if layout_snapshots.capacity() < DIRTY_PAINT_FULL_THRESHOLD {
            layout_snapshots.reserve(DIRTY_PAINT_FULL_THRESHOLD);
        }
        let safe_viewport: Size = sanitize_layout_viewport(viewport);
        self.compute_inner(tree, safe_viewport)
    }

    /// Computes layout for `tree` while recording pre/post-layout conservative bounds diffs into a tight `LayoutDamageReport`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine.
    /// - `&mut SceneTree` - Retained scene tree to lay out.
    /// - `Size` - Logical viewport dimensions.
    /// - `f32` - Active display scale factor for outward-rounded physical damage rects.
    ///
    /// # Returns
    ///
    /// - `(LayoutStats, LayoutDamageReport)` - Layout pass stats and surgical physical damage or fallback cause.
    pub(crate) fn compute_with_damage(
        &mut self,
        tree: &mut SceneTree,
        viewport: Size,
        scale: f32,
    ) -> (LayoutStats, LayoutDamageReport) {
        let safe_viewport: Size = sanitize_layout_viewport(viewport);
        let safe_scale: f32 = sanitize_layout_scale(scale);
        let root_space: AvailableSpace = AvailableSpace::root(safe_viewport);
        let parallel_bypass_fast_path: bool =
            self.should_bypass_damage_for_parallel_pass(tree, root_space);
        {
            let Self {
                track_damage,
                damage_fallback,
                layout_snapshots,
                split_cache,
                ..
            } = self;
            *track_damage = !parallel_bypass_fast_path;
            *damage_fallback = if parallel_bypass_fast_path {
                LAYOUT_FALLBACK_OVERFLOW
            } else {
                LAYOUT_FALLBACK_NONE
            };
            layout_snapshots.clear();
            if !parallel_bypass_fast_path {
                split_cache.begin_snapshot_pass();
            }
        }
        let stats: LayoutStats = self.compute_inner(tree, safe_viewport);
        let fallback_after: u8 = {
            let Self {
                track_damage,
                damage_fallback,
                ..
            } = self;
            *track_damage = false;
            *damage_fallback
        };
        if fallback_after != LAYOUT_FALLBACK_NONE {
            let Self {
                layout_snapshots, ..
            } = self;
            layout_snapshots.clear();
            return (
                stats,
                LayoutDamageReport {
                    damage: DamageRegion::full(),
                    fallback_kind: fallback_after,
                },
            );
        }
        let mut damage: DamageRegion = DamageRegion::default();
        let mut final_fallback: u8 = LAYOUT_FALLBACK_NONE;
        let Self {
            layout_snapshots, ..
        } = self;
        for snap in layout_snapshots.iter().copied() {
            let Some(node) = tree.get_node(snap.id) else {
                continue;
            };
            let layout_box: LayoutBox = node.get_layout_box();
            let new_bounds: Rect = layout_box.get_bounds();
            let new_content_bounds: Rect = layout_box.get_content_bounds();
            let new_content_size: Size = layout_box.get_content_size();
            let bounds_changed: bool = !layout_rect_approx_eq(snap.old_bounds, new_bounds);
            let content_changed: bool =
                !layout_rect_approx_eq(snap.old_content_bounds, new_content_bounds);
            let is_scroll_box: bool =
                node.style_ref().layout_ref().get_overflow() == Overflow::Scroll;
            let scroll_content_changed: bool =
                is_scroll_box && !layout_size_approx_eq(snap.old_content_size, new_content_size);
            let geom_changed: bool = bounds_changed || content_changed;
            if !geom_changed && !scroll_content_changed {
                continue;
            }
            let is_portal_or_fixed: bool = matches!(node.get_kind(), NodeKind::Portal)
                || node.style_ref().layout_ref().get_position() == Position::Fixed;
            if is_portal_or_fixed && tree.backdrop_blur_radius(snap.id) > 0.0 {
                final_fallback = LAYOUT_FALLBACK_PORTAL;
                break;
            }
            let border_halo: f32 = node.style_ref().paint_ref().get_border().get_width()
                + node
                    .style_ref()
                    .paint_ref()
                    .box_shadow()
                    .map_or(0.0, |shadow_spec: Shadow| {
                        shadow_spec.get_blur_radius()
                            + shadow_spec.get_spread_radius().max(0.0)
                            + shadow_spec
                                .get_offset_x()
                                .abs()
                                .max(shadow_spec.get_offset_y().abs())
                    })
                + 2.0;
            if snap.has_old_screen {
                let expanded_old_screen: Rect = Rect::new(
                    snap.old_screen.get_x() - border_halo,
                    snap.old_screen.get_y() - border_halo,
                    snap.old_screen.get_width() + border_halo * 2.0,
                    snap.old_screen.get_height() + border_halo * 2.0,
                );
                damage.add_rect(SceneTree::scale_logical_to_phys_rect(
                    expanded_old_screen,
                    safe_scale,
                ));
            }
            if new_bounds.get_width() > 0.0 && new_bounds.get_height() > 0.0 {
                match tree.node_conservative_logical_rect(snap.id) {
                    Some(new_screen) => {
                        let expanded_new_screen: Rect = Rect::new(
                            new_screen.get_x() - border_halo,
                            new_screen.get_y() - border_halo,
                            new_screen.get_width() + border_halo * 2.0,
                            new_screen.get_height() + border_halo * 2.0,
                        );
                        damage.add_rect(SceneTree::scale_logical_to_phys_rect(
                            expanded_new_screen,
                            safe_scale,
                        ));
                    }
                    None => {
                        final_fallback = LAYOUT_FALLBACK_UNSAFE;
                        break;
                    }
                }
            }
        }
        layout_snapshots.clear();
        if final_fallback != LAYOUT_FALLBACK_NONE {
            return (
                stats,
                LayoutDamageReport {
                    damage: DamageRegion::full(),
                    fallback_kind: final_fallback,
                },
            );
        }
        (
            stats,
            LayoutDamageReport {
                damage,
                fallback_kind: LAYOUT_FALLBACK_NONE,
            },
        )
    }

    /// Computes layout for the entire `tree` within `viewport` using serial `SplitLayoutCache` traversal exclusively.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree to lay out.
    /// - `Size` - Logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `LayoutStats`: Computed vs cached subtree counts.
    pub fn compute_serial(&mut self, tree: &mut SceneTree, viewport: Size) -> LayoutStats {
        let Self {
            track_damage,
            damage_fallback,
            layout_snapshots,
            ..
        } = self;
        *track_damage = false;
        *damage_fallback = LAYOUT_FALLBACK_NONE;
        layout_snapshots.clear();
        let root_id: NodeId = tree.get_root();
        let safe_viewport: Size = sanitize_layout_viewport(viewport);
        let space: AvailableSpace = AvailableSpace::root(safe_viewport);
        {
            let Self {
                split_cache,
                last_split_stats,
                ..
            } = self;
            split_cache.begin_pass();
            *last_split_stats = SplitCacheStats::default();
        }
        let stats: LayoutStats = self.compute_serial_body(tree, root_id, space);
        self.finish_layout_pass(tree, root_id, stats);
        stats
    }

    /// Computes layout for the entire `tree` within `viewport` using `ParallelLayoutSolver`, `SceneLayoutSoa`, and SIMD kernels.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree to lay out.
    /// - `Size` - Logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `LayoutStats`: Computed vs cached subtree counts.
    pub fn compute_parallel(&mut self, tree: &mut SceneTree, viewport: Size) -> LayoutStats {
        let Self {
            track_damage,
            damage_fallback,
            layout_snapshots,
            split_cache,
            last_split_stats,
            layout_soa,
            parallel_solver,
            ..
        } = self;
        *track_damage = false;
        *damage_fallback = LAYOUT_FALLBACK_NONE;
        layout_snapshots.clear();
        split_cache.begin_pass();
        *last_split_stats = SplitCacheStats::default();
        let root_id: NodeId = tree.get_root();
        let solver: &mut ParallelLayoutSolver =
            parallel_solver.get_or_insert_with(|| Box::new(ParallelLayoutSolver::default()));
        let safe_viewport: Size = sanitize_layout_viewport(viewport);
        let stats: LayoutStats =
            solver.compute_synced(tree, layout_soa.as_mut(), split_cache, safe_viewport);
        self.finish_layout_pass(tree, root_id, stats);
        self.layout_soa_mut()
            .set_synced_revision(tree.get_revision())
            .set_synced_topology_revision(tree.get_topology_revision())
            .set_synced_serial_epoch(tree.get_serial_layout_epoch())
            .set_synced_paint_only_revision(tree.get_paint_only_revision());
        stats
    }

    /// Enables or disables automatic parallel CPU layout dispatch inside `compute`.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to enable automatic parallel dispatch above tree thresholds, `false` to force serial traversal.
    pub fn set_parallel_enabled(&mut self, enabled: bool) {
        let Self {
            parallel_disabled, ..
        } = self;
        *parallel_disabled = !enabled;
    }

    /// Returns whether automatic parallel CPU layout dispatch is enabled inside `compute`.
    ///
    /// # Returns
    ///
    /// - `bool`: `true` when parallel CPU layout dispatch is enabled.
    #[must_use]
    pub fn is_parallel_enabled(&self) -> bool {
        let Self {
            parallel_disabled, ..
        } = self;
        !*parallel_disabled
    }

    /// Synchronizes and returns a shared reference to the engine's dense `Send + Sync` `SceneLayoutSoa`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree to mirror into SoA slabs and BFS topology.
    ///
    /// # Returns
    ///
    /// - `&SceneLayoutSoa`: Synchronized layout SoA mirror.
    pub fn sync_layout_soa(&mut self, tree: &SceneTree) -> &SceneLayoutSoa {
        let Self { layout_soa, .. } = self;
        let _: SoaSyncMode = layout_soa.sync_from_tree(tree);
        layout_soa
    }

    /// Returns a shared reference to the cached `SceneLayoutSoa` snapshot.
    ///
    /// # Returns
    ///
    /// - `&SceneLayoutSoa`: Cached dense layout SoA reference.
    #[must_use]
    pub fn layout_soa(&self) -> &SceneLayoutSoa {
        let Self { layout_soa, .. } = self;
        layout_soa
    }

    /// Returns a mutable reference to the cached `SceneLayoutSoa` snapshot.
    ///
    /// # Returns
    ///
    /// - `&mut SceneLayoutSoa`: Mutable cached dense layout SoA reference.
    pub fn layout_soa_mut(&mut self) -> &mut SceneLayoutSoa {
        let Self { layout_soa, .. } = self;
        layout_soa
    }

    /// Returns per-pass parallel dispatch and SIMD acceleration diagnostics from the most recent parallel layout pass.
    ///
    /// # Returns
    ///
    /// - `ParallelLayoutStats`: Last parallel layout pass diagnostics.
    #[must_use]
    pub fn last_parallel_stats(&self) -> ParallelLayoutStats {
        let Self {
            parallel_solver, ..
        } = self;
        parallel_solver.as_deref().map_or(
            ParallelLayoutStats::default(),
            ParallelLayoutSolver::last_stats,
        )
    }

    /// Executes the core layout traversal over `tree` using the current `track_damage` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine.
    /// - `&mut SceneTree` - Retained scene tree to lay out.
    /// - `Size` - Logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `LayoutStats` - Computed vs cached subtree counts.
    fn compute_inner(&mut self, tree: &mut SceneTree, viewport: Size) -> LayoutStats {
        let root_id: NodeId = tree.get_root();
        let safe_viewport: Size = sanitize_layout_viewport(viewport);
        let space: AvailableSpace = AvailableSpace::root(safe_viewport);
        {
            let Self {
                split_cache,
                last_split_stats,
                ..
            } = self;
            split_cache.begin_pass();
            *last_split_stats = SplitCacheStats::default();
        }
        let use_parallel: bool = self.should_use_parallel_pass(tree, root_id, space);
        let stats: LayoutStats = if use_parallel {
            let Self {
                layout_soa,
                parallel_solver,
                split_cache,
                ..
            } = self;
            let solver: &mut ParallelLayoutSolver =
                parallel_solver.get_or_insert_with(|| Box::new(ParallelLayoutSolver::default()));
            solver.compute_synced(tree, layout_soa.as_mut(), split_cache, viewport)
        } else {
            self.compute_serial_body(tree, root_id, space)
        };
        self.finish_layout_pass(tree, root_id, stats);
        stats
    }

    /// Returns `true` when bulk tree growth or a full-viewport root resize exceeds the parallel layout threshold so damage snapshotting can be bypassed in favor of multi-threaded parallel layout.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout engine reference.
    /// - `&SceneTree` - Retained scene tree about to be laid out.
    /// - `AvailableSpace` - Root viewport constraint space for this pass.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when parallel layout should handle a bulk growth or root resize frame directly.
    #[must_use]
    fn should_bypass_damage_for_parallel_pass(
        &self,
        tree: &SceneTree,
        space: AvailableSpace,
    ) -> bool {
        let Self {
            parallel_disabled,
            last_topology_revision,
            last_live_node_count,
            ..
        } = self;
        if *parallel_disabled {
            return false;
        }
        let live_nodes: usize = tree.live_node_count();
        if live_nodes < PARALLEL_LAYOUT_TREE_THRESHOLD {
            return false;
        }
        let root_id: NodeId = tree.get_root();
        let Some(root_node) = tree.get_node(root_id) else {
            return false;
        };
        let viewport_resized: bool = root_node
            .cached_constraint()
            .is_some_and(|prev_space: AvailableSpace| !prev_space.can_reuse(space));
        if viewport_resized {
            return true;
        }
        root_node.get_dirty().intersects(DIRTY_SUBTREE_LAYOUT)
            && tree.get_topology_revision() != *last_topology_revision
            && live_nodes >= last_live_node_count.saturating_add(PARALLEL_LAYOUT_TREE_THRESHOLD)
    }

    /// Evaluates whether the current pass should run via `ParallelLayoutSolver` or sparse serial `SplitLayoutCache`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout engine reference.
    /// - `&SceneTree` - Retained scene tree under layout.
    /// - `NodeId` - Active root node handle.
    /// - `AvailableSpace` - Root viewport constraint space.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when full/wide parallel dispatch wins over sparse serial caching.
    fn should_use_parallel_pass(
        &self,
        tree: &SceneTree,
        root_id: NodeId,
        space: AvailableSpace,
    ) -> bool {
        let Self {
            track_damage,
            parallel_disabled,
            last_topology_revision,
            last_live_node_count,
            ..
        } = self;
        if *track_damage || *parallel_disabled {
            return false;
        }
        let live_nodes: usize = tree.live_node_count();
        if live_nodes < PARALLEL_LAYOUT_TREE_THRESHOLD {
            return false;
        }
        let Some(root_node) = tree.get_node(root_id) else {
            return false;
        };
        let root_dirty: DirtyFlags = root_node.get_dirty();
        let bulk_growth: bool = root_dirty.intersects(DIRTY_SUBTREE_LAYOUT)
            && tree.get_topology_revision() != *last_topology_revision
            && live_nodes >= last_live_node_count.saturating_add(PARALLEL_LAYOUT_TREE_THRESHOLD);
        match root_node.cached_constraint() {
            None => true,
            Some(prev_space) => {
                !prev_space.can_reuse(space) || root_dirty.intersects(DIRTY_LAYOUT) || bulk_growth
            }
        }
    }

    /// Runs the serial `SplitLayoutCache` traversal body over `tree` starting at `root_id`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree to lay out.
    /// - `NodeId` - Active root node handle.
    /// - `AvailableSpace` - Root viewport constraint space.
    ///
    /// # Returns
    ///
    /// - `LayoutStats`: Computed vs cached subtree counts.
    fn compute_serial_body(
        &mut self,
        tree: &mut SceneTree,
        root_id: NodeId,
        space: AvailableSpace,
    ) -> LayoutStats {
        let mut stats: LayoutStats = LayoutStats::default();
        self.get_mut_children_scratch().clear();
        self.get_mut_flow_scratch().clear();
        self.get_mut_abs_scratch().clear();
        self.get_mut_flex_items_scratch().clear();
        self.get_mut_flex_lines_scratch().clear();
        self.get_mut_translate_scratch().clear();
        if !self.try_compute_dirty_boundaries(tree, root_id, space, &mut stats) {
            tree.set_has_stale_hidden_dirty(false);
            let _: (Size, u8, f32) = self.layout_node_mode(
                tree,
                root_id,
                space,
                LayoutRunMode::PerformLayout,
                &mut stats,
            );
        }
        debug_assert!(self.get_children_scratch().is_empty());
        debug_assert!(self.get_flow_scratch().is_empty());
        debug_assert!(self.get_abs_scratch().is_empty());
        debug_assert!(self.get_flex_items_scratch().is_empty());
        debug_assert!(self.get_flex_lines_scratch().is_empty());
        debug_assert!(self.get_mut_translate_scratch().is_empty());
        if stats.get_nodes_computed() > 0 {
            tree.bump_serial_layout_epoch();
        }
        stats
    }

    /// Attempts O(dirty + depth) bottom-up relayout-boundary solving for sparse dirty layout queues without walking clean sibling subtrees.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree to lay out.
    /// - `NodeId` - Active root node handle.
    /// - `AvailableSpace` - Root viewport constraint space.
    /// - `&mut LayoutStats` - Mutable pass telemetry counters.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all dirty layout nodes settled within invariant relayout boundaries and ancestor dirty masks were cleared.
    fn try_compute_dirty_boundaries(
        &mut self,
        tree: &mut SceneTree,
        root_id: NodeId,
        space: AvailableSpace,
        stats: &mut LayoutStats,
    ) -> bool {
        if tree.get_dirty_layout_overflow()
            || tree.get_dirty_layout_nodes().is_empty()
            || tree.get_has_stale_hidden_dirty()
        {
            return false;
        }
        {
            let Self { split_cache, .. } = self;
            if !split_cache.has_synced_root(root_id) {
                return false;
            }
            let Some(root_slot) = split_cache.lookup_previous_final(root_id) else {
                return false;
            };
            if root_slot.hidden
                || !root_slot.space.can_reuse(space)
                || !root_slot.space.same_origin(space)
            {
                return false;
            }
        }
        let Some(root_node) = tree.get_node(root_id) else {
            return false;
        };
        if (root_node.get_dirty().get_bits() & DIRTY_FULL_DAMAGE_MASK) != 0 {
            return false;
        }
        let dirty_len: usize = tree.get_dirty_layout_nodes().len();
        if dirty_len > DIRTY_LAYOUT_QUEUE_MAX {
            return false;
        }
        let mut dirty_buf: [NodeId; DIRTY_LAYOUT_QUEUE_MAX] =
            [NodeId::default(); DIRTY_LAYOUT_QUEUE_MAX];
        for (idx, &nid) in tree.get_dirty_layout_nodes().iter().enumerate() {
            dirty_buf[idx] = nid;
        }
        let mut boundary_buf: [NodeId; DIRTY_LAYOUT_QUEUE_MAX] =
            [NodeId::default(); DIRTY_LAYOUT_QUEUE_MAX];
        let mut boundary_len: usize = 0;
        for &dirty_id in dirty_buf.iter().take(dirty_len) {
            let mut walk_cur: Option<NodeId> = Some(dirty_id);
            let mut attached_to_root: bool = false;
            while let Some(nid) = walk_cur {
                let Some(node) = tree.get_node(nid) else {
                    return false;
                };
                if nid != dirty_id && node.style_ref().layout_ref().get_display() == Display::None {
                    return false;
                }
                if nid == root_id {
                    attached_to_root = true;
                    break;
                }
                walk_cur = node.parent_id();
            }
            if !attached_to_root {
                return false;
            }
            let still_dirty: bool = tree.get_node(dirty_id).is_some_and(|node: &SceneNode| {
                node.get_dirty().intersects(DIRTY_LAYOUT_PASS_MASK)
            });
            if !still_dirty {
                continue;
            }
            let mut candidate: NodeId = dirty_id;
            let settled_boundary: Option<NodeId>;
            loop {
                if candidate == root_id {
                    return false;
                }
                let Some((cand_dirty, cand_parent, cand_layout, cand_is_portal)) =
                    tree.get_node(candidate).map(|node: &SceneNode| {
                        let layout: LayoutStyle = *node.style_ref().layout_ref();
                        let is_portal: bool = matches!(node.get_kind(), NodeKind::Portal)
                            || layout.get_position() == Position::Fixed;
                        (
                            node.get_dirty().get_bits(),
                            node.parent_id(),
                            layout,
                            is_portal,
                        )
                    })
                else {
                    return false;
                };
                if cand_is_portal {
                    return false;
                }
                let Some(parent_id) = cand_parent else {
                    return false;
                };
                let parent_self_dirty: bool =
                    tree.get_node(parent_id).is_none_or(|pnode: &SceneNode| {
                        (pnode.get_dirty().get_bits() & DIRTY_FULL_DAMAGE_MASK) != 0
                    });
                let old_slot_opt: Option<FinalLayoutSlot> = {
                    let Self { split_cache, .. } = self;
                    split_cache.lookup_previous_final(candidate)
                };
                let definite_boundary: bool =
                    !matches!(cand_layout.get_width(), Length::Auto | Length::FitContent)
                        && !matches!(cand_layout.get_height(), Length::Auto | Length::FitContent);
                let can_try_here: bool = if parent_self_dirty
                    || cand_layout.get_display() == Display::None
                {
                    false
                } else if let Some(old_slot) = old_slot_opt {
                    if old_slot.hidden || old_slot.post_stretched {
                        false
                    } else if (cand_dirty & DIRTY_LAYOUT) != 0 {
                        (candidate == dirty_id || definite_boundary)
                            && parent_facing_layout_sig(&cand_layout) == old_slot.parent_facing_sig
                    } else {
                        definite_boundary
                    }
                } else {
                    false
                };
                if !can_try_here {
                    candidate = parent_id;
                    continue;
                }
                let Some(old_slot) = old_slot_opt else {
                    return false;
                };
                let old_sb: Option<Rect> = {
                    let Self { split_cache, .. } = self;
                    split_cache.subtree_bounds_for(candidate)
                };
                let (new_size, new_deps, new_min_aw): (Size, u8, f32) = self.layout_node_mode(
                    tree,
                    candidate,
                    old_slot.space,
                    LayoutRunMode::PerformLayout,
                    stats,
                );
                let new_sb: Option<Rect> = {
                    let Self { split_cache, .. } = self;
                    split_cache.subtree_bounds_for(candidate)
                };
                let size_same: bool = layout_size_approx_eq(new_size, old_slot.size);
                let deps_same: bool = (new_deps & !old_slot.dep_flags) == 0
                    && ((old_slot.dep_flags & LAYOUT_DEP_AVAIL_W) != 0
                        || new_min_aw <= old_slot.min_avail_w + 0.001);
                let sb_same: bool = match (old_sb, new_sb) {
                    (Some(prev_sb), Some(cur_sb)) => layout_rect_approx_eq(prev_sb, cur_sb),
                    _ => false,
                };
                if size_same && deps_same && sb_same {
                    settled_boundary = Some(candidate);
                    break;
                }
                candidate = parent_id;
            }
            if let Some(boundary_id) = settled_boundary
                && boundary_len < DIRTY_LAYOUT_QUEUE_MAX
            {
                boundary_buf[boundary_len] = boundary_id;
                boundary_len += 1;
            }
        }
        for &boundary_id in boundary_buf.iter().take(boundary_len) {
            let mut ancestor_opt: Option<NodeId> =
                tree.get_node(boundary_id).and_then(SceneNode::parent_id);
            while let Some(anc_id) = ancestor_opt {
                let anc_idx: usize = anc_id.as_usize();
                let next_parent: Option<NodeId> = match tree.get_node_mut(anc_id) {
                    Some(anc_node) => {
                        if !anc_node.get_dirty().intersects(DIRTY_SUBTREE_LAYOUT) {
                            break;
                        }
                        anc_node.get_mut_dirty().remove(DIRTY_SUBTREE_LAYOUT);
                        anc_node.parent_id()
                    }
                    None => break,
                };
                let skipped_siblings: usize = tree.child_count(anc_id).saturating_sub(1);
                if skipped_siblings > 0 {
                    stats.set_subtrees_skipped(
                        stats
                            .get_subtrees_skipped()
                            .saturating_add(skipped_siblings),
                    );
                }
                if let Some(meta) = tree.get_mut_meta().get_mut(anc_idx) {
                    let next_dirty: u16 = meta.get_dirty() & !DIRTY_SUBTREE_LAYOUT;
                    let _: &mut NodeMeta = meta.set_dirty(next_dirty);
                }
                ancestor_opt = next_parent;
            }
        }
        true
    }

    /// Commits post-pass sync metadata and cumulative `LayoutTelemetry` after either serial or parallel layout.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree whose layout just finished.
    /// - `NodeId` - Active root node handle.
    /// - `LayoutStats` - Completed pass statistics.
    fn finish_layout_pass(&mut self, tree: &mut SceneTree, root_id: NodeId, stats: LayoutStats) {
        tree.clear_dirty_layout_queue();
        {
            let Self {
                split_cache,
                last_topology_revision,
                last_live_node_count,
                ..
            } = self;
            split_cache.mark_synced(root_id, tree.get_revision());
            *last_topology_revision = tree.get_topology_revision();
            *last_live_node_count = tree.live_node_count();
        }
        self.set_last_stats(stats);
        let invalidations: u64 = tree.get_layout_invalidations();
        let changed_now: u64 = stats.get_nodes_changed() as u64;
        let telemetry: &mut LayoutTelemetry = self.get_mut_telemetry();
        telemetry.set_invalidations(invalidations);
        telemetry.set_passes(telemetry.get_passes().saturating_add(1));
        if changed_now > 0 {
            telemetry.set_changed_passes(telemetry.get_changed_passes().saturating_add(1));
            telemetry.set_changed_nodes_total(
                telemetry
                    .get_changed_nodes_total()
                    .saturating_add(changed_now),
            );
        }
    }

    /// Returns cumulative `LayoutTelemetry` counters (`invalidations`, `passes`, `changed_passes`, `changed_nodes_total`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout engine reference.
    ///
    /// # Returns
    ///
    /// - `LayoutTelemetry` - Cumulative layout telemetry snapshot.
    #[must_use]
    pub fn layout_telemetry(&self) -> LayoutTelemetry {
        self.get_telemetry()
    }

    /// Resets cumulative `LayoutTelemetry` counters to zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine.
    pub fn reset_telemetry(&mut self) {
        self.set_telemetry(LayoutTelemetry::default());
    }

    /// Returns per-pass split measure/final layout cache and interval text cache diagnostics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout engine reference.
    ///
    /// # Returns
    ///
    /// - `SplitCacheStats` - Split cache hit/miss diagnostics from the most recent layout pass.
    #[must_use]
    pub fn split_cache_stats(&self) -> SplitCacheStats {
        let Self {
            last_split_stats, ..
        } = self;
        *last_split_stats
    }

    /// Returns the cached spatial `subtree_bounds` computed for `node_id`, if valid.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout engine reference.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Cached subtree visual/interactive bounding box in root logical coordinates.
    #[must_use]
    pub fn subtree_bounds(&self, node_id: NodeId) -> Option<Rect> {
        let Self { split_cache, .. } = self;
        split_cache.subtree_bounds_for(node_id)
    }

    /// Performs zero-allocation spatial hit-testing accelerated by cached `subtree_bounds` and `has_nonzero_z_child`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout engine reference owning the spatial cache.
    /// - `&SceneTree` - Retained scene tree after layout.
    /// - `Point` - Logical pointer coordinates in root space.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Topmost matching node handle, if any.
    #[must_use]
    pub fn hit_test(&self, tree: &SceneTree, point: Point) -> Option<NodeId> {
        let mut visited: usize = 0;
        let Self { split_cache, .. } = self;
        hit_test_with_cache(tree, point, Some(split_cache), &mut visited)
    }

    /// Performs zero-allocation spatial hit-testing and also returns the number of inspected scene nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Layout engine reference owning the spatial cache.
    /// - `&SceneTree` - Retained scene tree after layout.
    /// - `Point` - Logical pointer coordinates in root space.
    ///
    /// # Returns
    ///
    /// - `(Option<NodeId>, usize)` - Pair of `(topmost_hit, nodes_visited)`.
    #[must_use]
    pub fn hit_test_with_visited(&self, tree: &SceneTree, point: Point) -> (Option<NodeId>, usize) {
        let mut visited: usize = 0;
        let Self { split_cache, .. } = self;
        let hit: Option<NodeId> = hit_test_with_cache(tree, point, Some(split_cache), &mut visited);
        (hit, visited)
    }

    /// Records the first pre-layout geometry snapshot of `node_id` in O(1) using generation-stamped deduplication.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine.
    /// - `&SceneTree` - Retained scene tree prior to writing `node_id`'s updated layout box.
    /// - `NodeId` - Target node handle about to be mutated.
    #[inline]
    fn record_layout_snapshot(&mut self, tree: &SceneTree, node_id: NodeId) {
        let Self {
            track_damage,
            damage_fallback,
            layout_snapshots,
            split_cache,
            ..
        } = self;
        if !*track_damage || *damage_fallback != LAYOUT_FALLBACK_NONE {
            return;
        }
        if split_cache.is_snapshot_seen(node_id) {
            return;
        }
        if layout_snapshots.len() >= DIRTY_PAINT_FULL_THRESHOLD {
            *damage_fallback = LAYOUT_FALLBACK_OVERFLOW;
            return;
        }
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let old_bounds: Rect = layout_box.get_bounds();
        let old_content_bounds: Rect = layout_box.get_content_bounds();
        let old_content_size: Size = layout_box.get_content_size();
        let (has_old_screen, old_screen): (bool, Rect) =
            if old_bounds.get_width() > 0.0 && old_bounds.get_height() > 0.0 {
                match tree.node_conservative_logical_rect(node_id) {
                    Some(rect) => (true, rect),
                    None => {
                        *damage_fallback = LAYOUT_FALLBACK_UNSAFE;
                        return;
                    }
                }
            } else {
                (false, Rect::default())
            };
        split_cache.mark_snapshot_seen(node_id);
        layout_snapshots.push(LayoutNodeSnapshot {
            id: node_id,
            old_bounds,
            old_content_bounds,
            old_content_size,
            has_old_screen,
            old_screen,
        });
    }

    /// Measures text bounding dimensions via per-node cached 128-bit hashes and the interval-aware `TextSizeCache`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine reference.
    /// - `NodeId` - Target text or input node handle.
    /// - `&str` - UTF-8 text content to measure.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum wrap width in logical pixels.
    /// - `bool` - Whether `DIRTY_TEXT` is set on the node.
    ///
    /// # Returns
    ///
    /// - `TextSizeMeasurement` - Exact measured bounding dimensions and wrap-interval metadata.
    fn measure_node_text_cached(
        &mut self,
        node_id: NodeId,
        text: &str,
        style: TextStyle,
        max_width: Option<f32>,
        dirty_text: bool,
    ) -> TextSizeMeasurement {
        let is_ascii: bool = text.is_ascii();
        let Self {
            text_size_cache,
            split_cache,
            last_split_stats,
            ..
        } = self;
        let Some((hash_a, hash_b, text_len, reused_hash)) =
            split_cache.text_hash_for_node(node_id, text, dirty_text)
        else {
            let (measured, _): (Size, bool) =
                measure_text_simd_or_fallback(text, is_ascii, style, max_width);
            return TextSizeMeasurement {
                size: measured,
                unwrapped: false,
                max_content_w: f32::INFINITY,
                cache_hit: false,
            };
        };
        if reused_hash {
            last_split_stats.text_hash_reuses = last_split_stats.text_hash_reuses.saturating_add(1);
        }
        let result: TextSizeMeasurement = text_size_cache.get_or_measure_hashed(
            text,
            (hash_a, hash_b, text_len),
            style,
            max_width,
            |raw: &str, text_style: TextStyle, limit: Option<f32>| {
                measure_text_simd_or_fallback(raw, is_ascii, text_style, limit).0
            },
        );
        if result.cache_hit {
            last_split_stats.text_interval_hits =
                last_split_stats.text_interval_hits.saturating_add(1);
        }
        result
    }

    /// Computes or retrieves cached layout for `node_id` in either `ComputeSize` (measure) or `PerformLayout` (final) mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `NodeId` - Node handle to measure or lay out.
    /// - `AvailableSpace` - Parent space constraint and origin.
    /// - `LayoutRunMode` - `ComputeSize` probe vs `PerformLayout` placement mode.
    /// - `&mut LayoutStats` - Mutable telemetry counters.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Computed border-box size, dependency mask (`LAYOUT_DEP_*`), and invariant `min_avail_w`.
    fn layout_node_mode(
        &mut self,
        tree: &mut SceneTree,
        node_id: NodeId,
        space: AvailableSpace,
        mode: LayoutRunMode,
        stats: &mut LayoutStats,
    ) -> (Size, u8, f32) {
        let is_dirty: bool = match tree.get_node(node_id) {
            Some(node) => node.get_dirty().intersects(DIRTY_LAYOUT_PASS_MASK),
            None => return (Size::default(), LAYOUT_DEP_NONE, 0.0),
        };
        let (slot_idx, content_gen): (usize, u32) = {
            let Self { split_cache, .. } = self;
            split_cache.prepare_node(node_id, is_dirty)
        };
        if mode == LayoutRunMode::ComputeSize {
            let measure_hit: Option<(Size, u8, f32)> = {
                let Self { split_cache, .. } = self;
                split_cache.lookup_measure(slot_idx, space, content_gen)
            };
            if let Some(hit) = measure_hit {
                let Self {
                    last_split_stats, ..
                } = self;
                last_split_stats.measure_hits = last_split_stats.measure_hits.saturating_add(1);
                stats.set_subtrees_skipped(stats.get_subtrees_skipped() + 1);
                return hit;
            }
            if !is_dirty {
                let final_hit: Option<FinalLayoutSlot> = {
                    let Self { split_cache, .. } = self;
                    split_cache.lookup_final(slot_idx, content_gen)
                };
                if let Some(fslot) = final_hit
                    && !fslot.hidden
                    && fslot.space.can_reuse(space)
                {
                    let Self {
                        last_split_stats, ..
                    } = self;
                    last_split_stats.measure_hits = last_split_stats.measure_hits.saturating_add(1);
                    stats.set_subtrees_skipped(stats.get_subtrees_skipped() + 1);
                    return (fslot.size, fslot.dep_flags, fslot.min_avail_w);
                }
            }
            {
                let Self {
                    last_split_stats, ..
                } = self;
                last_split_stats.measure_misses = last_split_stats.measure_misses.saturating_add(1);
            }
            stats.set_nodes_computed(stats.get_nodes_computed() + 1);
        } else {
            if !is_dirty {
                let final_hit: Option<FinalLayoutSlot> = {
                    let Self { split_cache, .. } = self;
                    split_cache.lookup_final(slot_idx, content_gen)
                };
                if let Some(fslot) = final_hit
                    && fslot.space.can_reuse(space)
                {
                    if fslot.hidden {
                        let Self {
                            last_split_stats, ..
                        } = self;
                        last_split_stats.final_hits = last_split_stats.final_hits.saturating_add(1);
                        stats.set_subtrees_skipped(stats.get_subtrees_skipped() + 1);
                        return (Size::default(), LAYOUT_DEP_NONE, 0.0);
                    }
                    if !fslot.space.same_origin(space) {
                        let dx: f32 = space.get_origin_x() - fslot.space.get_origin_x();
                        let dy: f32 = space.get_origin_y() - fslot.space.get_origin_y();
                        self.translate_subtree(tree, node_id, dx, dy);
                        if dx.abs() > 0.001 || dy.abs() > 0.001 {
                            stats.set_nodes_changed(stats.get_nodes_changed().saturating_add(1));
                        }
                    }
                    if fslot.post_stretched {
                        let restored_opt: Option<(Rect, Rect, Size)> = {
                            let Self { split_cache, .. } = self;
                            split_cache.lookup_final(slot_idx, content_gen).map(
                                |source_val: FinalLayoutSlot| {
                                    (
                                        source_val.bounds,
                                        source_val.content_bounds,
                                        source_val.content_size,
                                    )
                                },
                            )
                        };
                        if let Some((r_bounds, r_content, r_csize)) = restored_opt {
                            self.record_layout_snapshot(tree, node_id);
                            if let Some(node) = tree.get_node_mut(node_id) {
                                node.get_mut_layout_box().set_bounds(r_bounds);
                                node.get_mut_layout_box().set_content_bounds(r_content);
                                node.get_mut_layout_box().set_content_size(r_csize);
                            }
                            let Self { split_cache, .. } = self;
                            if let Some(slot_mut) = split_cache.final_slots[slot_idx].as_mut() {
                                slot_mut.post_stretched = false;
                            }
                        }
                    }
                    let Self {
                        last_split_stats, ..
                    } = self;
                    last_split_stats.final_hits = last_split_stats.final_hits.saturating_add(1);
                    stats.set_subtrees_skipped(stats.get_subtrees_skipped() + 1);
                    return (fslot.size, fslot.dep_flags, fslot.min_avail_w);
                }
            }
            {
                let Self {
                    last_split_stats, ..
                } = self;
                last_split_stats.final_misses = last_split_stats.final_misses.saturating_add(1);
            }
            stats.set_nodes_computed(stats.get_nodes_computed() + 1);
        }
        let Some(node) = tree.get_node(node_id) else {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        };
        let style_ref: &Style = node.style_ref();
        let Style {
            layout: layout_ref,
            paint: paint_ref,
            text: text_ref,
        } = style_ref;
        if layout_ref.get_display() == Display::None {
            let hidden_sig: u64 = parent_facing_layout_sig(layout_ref);
            {
                let Self {
                    last_split_stats, ..
                } = self;
                last_split_stats.display_none_skips =
                    last_split_stats.display_none_skips.saturating_add(1);
            }
            if mode == LayoutRunMode::ComputeSize {
                let Self { split_cache, .. } = self;
                split_cache.store_measure(
                    slot_idx,
                    space,
                    LayoutRunMode::ComputeSize,
                    content_gen,
                    (Size::default(), LAYOUT_DEP_NONE, 0.0),
                );
                return (Size::default(), LAYOUT_DEP_NONE, 0.0);
            }
            self.record_layout_snapshot(tree, node_id);
            let (prev_content_size, had_subtree_dirty): (Size, bool) =
                if let Some(hidden_node) = tree.get_node_mut(node_id) {
                    let old_b: Rect = hidden_node.get_layout_box().get_bounds();
                    let csize: Size = hidden_node.get_layout_box().get_content_size();
                    let sub_dirty: bool = hidden_node.get_dirty().intersects(DIRTY_SUBTREE_LAYOUT);
                    if !layout_rect_approx_eq(old_b, Rect::default()) {
                        stats.set_nodes_changed(stats.get_nodes_changed().saturating_add(1));
                    }
                    hidden_node.get_mut_layout_box().set_bounds(Rect::default());
                    hidden_node
                        .get_mut_layout_box()
                        .set_content_bounds(Rect::default());
                    hidden_node.set_last_constraint(Some(space));
                    hidden_node.get_mut_dirty().remove(DIRTY_LAYOUT_PASS_MASK);
                    (csize, sub_dirty)
                } else {
                    (Size::default(), false)
                };
            if let Some(meta) = tree.get_mut_meta().get_mut(node_id.as_usize()) {
                let next_dirty: u16 = meta.get_dirty() & !DIRTY_LAYOUT_PASS_MASK;
                let _: &mut NodeMeta = meta.set_dirty(next_dirty);
            }
            if had_subtree_dirty {
                tree.set_has_stale_hidden_dirty(true);
            }
            let Self { split_cache, .. } = self;
            split_cache.store_final(
                slot_idx,
                FinalLayoutSlot {
                    space,
                    subtree_gen: content_gen,
                    size: Size::default(),
                    bounds: Rect::default(),
                    content_bounds: Rect::default(),
                    content_size: prev_content_size,
                    dep_flags: LAYOUT_DEP_NONE,
                    min_avail_w: 0.0,
                    post_stretched: false,
                    hidden: true,
                    parent_facing_sig: hidden_sig,
                },
            );
            split_cache.store_subtree_meta(slot_idx, Rect::default(), false);
            tree.store_subtree_bounds(slot_idx, node_id.get_generation(), Rect::default());
            tree.remove_spatial_child_index(node_id);
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let h_len: Length = layout_ref.get_height();
        let border_w: f32 = paint_ref.get_border().get_width();
        let node_transform: Transform2D = paint_ref.get_transform();
        let node_scroll: Point = node.get_layout_box().get_scroll_offset();
        let self_is_portal: bool = matches!(node.get_kind(), NodeKind::Portal)
            || layout_ref.get_position() == Position::Fixed;
        let ResolvedNodeConstraints {
            own_deps,
            resolved_w,
            resolved_h,
            explicit_w,
            stretched_w,
            min_w,
            max_w,
            min_h,
            max_h,
            chrome_h,
            chrome_v,
            inner_avail_w,
            inner_avail_h,
            content_origin_x,
            content_origin_y,
        } = resolve_node_constraints(*layout_ref, border_w, space);
        let aspect_ratio: Option<f32> = layout_ref.aspect_ratio_value();
        let node_overflow: Overflow = layout_ref.get_overflow();
        let node_flex_grow: f32 = layout_ref.get_flex_grow();
        let width_independent: bool = explicit_w.is_some()
            || (stretched_w
                && resolved_w.is_some()
                && (node_overflow != Overflow::Visible || node_flex_grow > 0.0));
        let height_independent: bool = resolved_h.is_some() && h_len != Length::Auto;
        if mode == LayoutRunMode::ComputeSize && width_independent && resolved_h.is_some() {
            let final_w: f32 = resolved_w.unwrap_or(0.0).clamp(min_w, max_w).max(0.0);
            let final_h: f32 = resolved_h.unwrap_or(0.0).clamp(min_h, max_h).max(0.0);
            let final_size: Size = Size::new(final_w, final_h);
            let Self { split_cache, .. } = self;
            split_cache.store_measure(
                slot_idx,
                space,
                LayoutRunMode::ComputeSize,
                content_gen,
                (final_size, own_deps, 0.0),
            );
            return (final_size, own_deps, 0.0);
        }
        let origin_x: f32 = space.get_origin_x();
        let origin_y: f32 = space.get_origin_y();
        let shields_avail_w: bool = resolved_w.is_some() && (own_deps & LAYOUT_DEP_AVAIL_W) == 0;
        let shields_avail_h: bool = resolved_h.is_some() && (own_deps & LAYOUT_DEP_AVAIL_H) == 0;
        let skip_leaf_measure: bool =
            node_overflow != Overflow::Scroll && width_independent && height_independent;
        let dirty_text: bool = node.get_dirty().intersects(DIRTY_TEXT);
        let mut child_range: Option<(usize, usize)> = None;
        let mut child_deps: u8 = LAYOUT_DEP_NONE;
        let mut child_min_aw: f32 = 0.0;
        let leaf_content_size: Option<Size> = match node.get_kind() {
            NodeKind::Text(text) => {
                if skip_leaf_measure {
                    let single_line_h: f32 =
                        (text_ref.get_font_size() * text_ref.get_line_height()).max(1.0);
                    let single_line_fast: bool = text_ref.get_overflow() != TextOverflow::Wrap
                        && !text.as_bytes().contains(&b'\n');
                    let needs_wrap_h: bool = mode == LayoutRunMode::PerformLayout
                        && !single_line_fast
                        && inner_avail_h > single_line_h + 0.5;
                    if single_line_fast {
                        Some(Size::new(inner_avail_w, single_line_h.min(inner_avail_h)))
                    } else if !needs_wrap_h {
                        Some(Size::new(inner_avail_w, inner_avail_h))
                    } else {
                        let measured: TextSizeMeasurement = self.measure_node_text_cached(
                            node_id,
                            text.as_str(),
                            *text_ref,
                            Some(inner_avail_w.max(1.0)),
                            dirty_text,
                        );
                        Some(Size::new(
                            measured.size.get_width().min(inner_avail_w),
                            measured.size.get_height().min(inner_avail_h),
                        ))
                    }
                } else {
                    let measured: TextSizeMeasurement = self.measure_node_text_cached(
                        node_id,
                        text.as_str(),
                        *text_ref,
                        Some(inner_avail_w.max(1.0)),
                        dirty_text,
                    );
                    if text_ref.get_overflow() != TextOverflow::Clip {
                        if measured.unwrapped && measured.max_content_w.is_finite() {
                            child_min_aw = measured.max_content_w + 0.5;
                        } else {
                            child_deps |= LAYOUT_DEP_AVAIL_W;
                        }
                    }
                    let final_text_size: Size = if text_ref.get_overflow() == TextOverflow::Wrap
                        && !measured.unwrapped
                        && inner_avail_w > 0.0
                    {
                        Size::new(
                            measured.size.get_width().max(inner_avail_w),
                            measured.size.get_height(),
                        )
                    } else {
                        measured.size
                    };
                    Some(final_text_size)
                }
            }
            NodeKind::Image(img) => {
                Some(Size::new(img.get_width() as f32, img.get_height() as f32))
            }
            NodeKind::Input(input_state) => {
                let is_scroll_input: bool = layout_ref.get_overflow() == Overflow::Scroll;
                if skip_leaf_measure && !is_scroll_input {
                    Some(Size::new(inner_avail_w, inner_avail_h))
                } else {
                    let sample_cow: Cow<'_, str> = input_state.layout_sample();
                    let sample: &str = sample_cow.as_ref();
                    let mut measure_style: TextStyle = *text_ref;
                    let wrap_bound: Option<f32> = if input_state.get_multiline() {
                        Some(inner_avail_w.max(1.0))
                    } else if is_scroll_input {
                        measure_style.set_overflow(TextOverflow::Clip);
                        None
                    } else {
                        Some(inner_avail_w.max(1.0))
                    };
                    let measured: TextSizeMeasurement = self.measure_node_text_cached(
                        node_id,
                        sample,
                        measure_style,
                        wrap_bound,
                        dirty_text,
                    );
                    if measure_style.get_overflow() != TextOverflow::Clip {
                        if measured.unwrapped && measured.max_content_w.is_finite() {
                            child_min_aw = measured.max_content_w + 0.5;
                        } else {
                            child_deps |= LAYOUT_DEP_AVAIL_W;
                        }
                    }
                    let line_h: f32 =
                        (measure_style.get_font_size() * measure_style.get_line_height()).max(20.0);
                    let trailing_nl_pad: f32 =
                        if input_state.get_multiline() && sample.ends_with('\n') {
                            line_h
                        } else {
                            0.0
                        };
                    Some(Size::new(
                        measured.size.get_width().max(120.0),
                        (measured.size.get_height() + trailing_nl_pad).max(20.0),
                    ))
                }
            }
            NodeKind::View
            | NodeKind::ScrollView
            | NodeKind::Portal
            | NodeKind::Fragment
            | NodeKind::Canvas(_) => {
                if !tree.has_children(node_id) {
                    Some(Size::default())
                } else {
                    let start: usize = self.get_children_scratch().len();
                    self.get_mut_children_scratch()
                        .extend(tree.children_iter(node_id));
                    let end: usize = self.get_children_scratch().len();
                    child_range = Some((start, end));
                    None
                }
            }
        };
        let parent_layout_copy: LayoutStyle = *layout_ref;
        let content_size: Size = if let Some(size) = leaf_content_size {
            size
        } else if let Some((child_start, child_end)) = child_range {
            let min_inner_size: Size =
                Size::new((min_w - chrome_h).max(0.0), (min_h - chrome_v).max(0.0));
            let frame: ContainerFrame = ContainerFrame::new(
                parent_layout_copy,
                Size::new(inner_avail_w, inner_avail_h),
                space.get_viewport(),
                Point::new(content_origin_x, content_origin_y),
                resolved_w.is_some(),
                resolved_h.is_some(),
                min_inner_size,
            );
            let (size, c_deps, c_min_aw): (Size, u8, f32) =
                self.layout_children(tree, (child_start, child_end), frame, mode, stats);
            child_deps = c_deps;
            child_min_aw = c_min_aw;
            if mode == LayoutRunMode::ComputeSize {
                self.get_mut_children_scratch().truncate(child_start);
            }
            size
        } else {
            Size::default()
        };
        let content_outer_w: f32 = content_size.get_width() + chrome_h;
        let content_outer_h: f32 = content_size.get_height() + chrome_v;
        let mut final_w: f32 = match (explicit_w, stretched_w) {
            (Some(span_width), _) => span_width,
            (None, true) => {
                let base_w: f32 = resolved_w.unwrap_or(content_outer_w);
                if node_overflow == Overflow::Visible
                    && node_flex_grow <= 0.0
                    && content_outer_w > base_w + 0.5
                {
                    content_outer_w
                } else {
                    base_w
                }
            }
            (None, false) => resolved_w.unwrap_or(content_outer_w),
        };
        let mut final_h: f32 = resolved_h.unwrap_or(content_outer_h);
        final_w = final_w.clamp(min_w, max_w).max(0.0);
        final_h = final_h.clamp(min_h, max_h).max(0.0);
        if let Some(ratio) = aspect_ratio
            && ratio.is_finite()
            && ratio > 0.0
        {
            if resolved_w.is_some() && resolved_h.is_none() {
                final_h = (final_w / ratio).clamp(min_h, max_h).max(0.0);
                if max_h.is_finite() && final_h * ratio + 0.5 < final_w {
                    final_w = (final_h * ratio).clamp(min_w, max_w).max(0.0);
                }
            } else if resolved_h.is_some() && resolved_w.is_none() {
                final_w = (final_h * ratio).clamp(min_w, max_w).max(0.0);
                if max_w.is_finite() && final_w / ratio + 0.5 < final_h {
                    final_h = (final_w / ratio).clamp(min_h, max_h).max(0.0);
                }
            }
        }
        let final_size: Size = Size::new(final_w, final_h);
        let mut final_deps: u8 = own_deps | (child_deps & LAYOUT_DEP_VIEWPORT);
        let mut final_min_aw: f32 = 0.0;
        if !shields_avail_w {
            if (child_deps & LAYOUT_DEP_AVAIL_W) != 0 {
                final_deps |= LAYOUT_DEP_AVAIL_W;
            } else if child_min_aw > 0.0 {
                final_min_aw = child_min_aw + chrome_h;
            }
        }
        if !shields_avail_h {
            final_deps |= child_deps & LAYOUT_DEP_AVAIL_H;
        }
        if mode == LayoutRunMode::ComputeSize {
            let Self { split_cache, .. } = self;
            split_cache.store_measure(
                slot_idx,
                space,
                LayoutRunMode::ComputeSize,
                content_gen,
                (final_size, final_deps, final_min_aw),
            );
            return (final_size, final_deps, final_min_aw);
        }
        let bounds: Rect = Rect::new(origin_x, origin_y, final_w, final_h);
        let content_bounds: Rect = Rect::new(
            content_origin_x,
            content_origin_y,
            (final_w - chrome_h).max(0.0),
            (final_h - chrome_v).max(0.0),
        );
        self.record_layout_snapshot(tree, node_id);
        if let Some(node) = tree.get_node_mut(node_id) {
            let prev_box: LayoutBox = node.get_layout_box();
            let changed: bool = !layout_rect_approx_eq(prev_box.get_bounds(), bounds)
                || !layout_rect_approx_eq(prev_box.get_content_bounds(), content_bounds)
                || !layout_size_approx_eq(prev_box.get_content_size(), content_size);
            if changed {
                stats.set_nodes_changed(stats.get_nodes_changed().saturating_add(1));
            }
            node.get_mut_layout_box().set_bounds(bounds);
            node.get_mut_layout_box().set_content_bounds(content_bounds);
            node.get_mut_layout_box().set_content_size(content_size);
            node.set_last_constraint(Some(space));
            node.get_mut_dirty().remove(DIRTY_LAYOUT_PASS_MASK);
        }
        if let Some(meta) = tree.get_mut_meta().get_mut(node_id.as_usize()) {
            let next_dirty: u16 = meta.get_dirty() & !DIRTY_LAYOUT_PASS_MASK;
            let _: &mut NodeMeta = meta.set_dirty(next_dirty);
        }
        let own_vis: Rect = shifted_node_bounds(bounds, Point::default(), node_transform);
        let is_clipped: bool = matches!(node_overflow, Overflow::Hidden | Overflow::Scroll);
        let mut sub_bounds: Rect = own_vis;
        let mut has_nonzero_z: bool = false;
        if let Some((c_start, c_end)) = child_range {
            let tx: f32 = node_transform.get_translate_x() - node_scroll.get_x();
            let ty: f32 = node_transform.get_translate_y() - node_scroll.get_y();
            for idx in c_start..c_end {
                let cid: NodeId = self.get_children_scratch()[idx];
                if let Some(cnode) = tree.get_node(cid) {
                    let layout_style: &LayoutStyle = cnode.style_ref().layout_ref();
                    if layout_style.get_z_index() != 0 {
                        has_nonzero_z = true;
                    }
                    let c_is_portal: bool = matches!(cnode.get_kind(), NodeKind::Portal)
                        || layout_style.get_position() == Position::Fixed;
                    if !is_clipped
                        && layout_style.get_display() != Display::None
                        && (self_is_portal || !c_is_portal)
                    {
                        let child_sb: Rect = {
                            let Self { split_cache, .. } = self;
                            split_cache.subtree_bounds_for(cid)
                        }
                        .unwrap_or_else(|| {
                            shifted_node_bounds(
                                cnode.get_layout_box().get_bounds(),
                                Point::default(),
                                cnode.style_ref().paint_ref().get_transform(),
                            )
                        });
                        if child_sb.get_width() > 0.0 && child_sb.get_height() > 0.0 {
                            let shifted_child: Rect = Rect::new(
                                child_sb.get_x() + tx,
                                child_sb.get_y() + ty,
                                child_sb.get_width(),
                                child_sb.get_height(),
                            );
                            sub_bounds = sub_bounds.union(shifted_child);
                        }
                    }
                }
            }
            self.get_mut_children_scratch().truncate(c_start);
        }
        let child_len: usize = child_range.map_or(0, |(s, e): (usize, usize)| e.saturating_sub(s));
        let pf_sig: u64 = parent_facing_layout_sig(&parent_layout_copy);
        let Self { split_cache, .. } = self;
        split_cache.store_final(
            slot_idx,
            FinalLayoutSlot {
                space,
                subtree_gen: content_gen,
                size: final_size,
                bounds,
                content_bounds,
                content_size,
                dep_flags: final_deps,
                min_avail_w: final_min_aw,
                post_stretched: false,
                hidden: false,
                parent_facing_sig: pf_sig,
            },
        );
        if split_cache
            .lookup_measure(slot_idx, space, content_gen)
            .is_none()
        {
            split_cache.store_measure(
                slot_idx,
                space,
                LayoutRunMode::PerformLayout,
                content_gen,
                (final_size, final_deps, final_min_aw),
            );
        }
        split_cache.store_subtree_meta(slot_idx, sub_bounds, has_nonzero_z);
        tree.store_subtree_bounds(slot_idx, node_id.get_generation(), sub_bounds);
        if child_len >= SPATIAL_INDEX_MIN_CHILDREN || tree.spatial_child_index(node_id).is_some() {
            tree.rebuild_spatial_child_index(node_id, has_nonzero_z);
        }
        (final_size, final_deps, final_min_aw)
    }

    /// Lays out children according to Flex, Grid, or Block rules plus Absolute/Fixed overlays in `PerformLayout`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `(usize, usize)` - Inclusive start and exclusive end indices into `children_scratch`.
    /// - `ContainerFrame` - Parent layout constraints and origin.
    /// - `LayoutRunMode` - `ComputeSize` probe vs `PerformLayout` placement mode.
    /// - `&mut LayoutStats` - Mutable telemetry counters.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Aggregate flow content size, dependency mask, and invariant `min_avail_w`.
    fn layout_children(
        &mut self,
        tree: &mut SceneTree,
        child_range: (usize, usize),
        frame: ContainerFrame,
        mode: LayoutRunMode,
        stats: &mut LayoutStats,
    ) -> (Size, u8, f32) {
        let (child_start, child_end): (usize, usize) = child_range;
        let child_count: usize = child_end.saturating_sub(child_start);
        if child_count == 0 {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let flex_dir_opt: Option<FlexDirection> = match parent_layout.get_display() {
            Display::Grid => None,
            Display::Block => Some(FlexDirection::Column),
            Display::Flex | Display::None => Some(parent_layout.effective_flex_direction()),
        };
        let is_row_dir: bool = matches!(
            flex_dir_opt,
            Some(FlexDirection::Row | FlexDirection::RowReverse)
        );
        let is_reverse_dir: bool = matches!(
            flex_dir_opt,
            Some(FlexDirection::RowReverse | FlexDirection::ColumnReverse)
        );
        let parent_align: AlignItems = parent_layout.get_align_items();
        let parent_height_auto: bool = matches!(
            parent_layout.get_height(),
            Length::Auto | Length::FitContent
        );
        let parent_bounded_main: bool = if is_row_dir {
            frame.get_definite_width() || parent_layout.get_max_width() != Length::Auto
        } else {
            frame.get_definite_height() || parent_layout.get_max_height() != Length::Auto
        };
        let mut single_pass_ok: bool = flex_dir_opt.is_some()
            && parent_layout.get_flex_wrap() != FlexWrap::Wrap
            && !is_reverse_dir
            && parent_layout.get_justify_content() == JustifyContent::Start;
        let mut shrinkable_flow_children: usize = 0;
        let flow_start: usize = self.get_flow_scratch().len();
        let abs_start: usize = self.get_abs_scratch().len();
        for idx in child_start..child_end {
            let child_id: NodeId = self.get_children_scratch()[idx];
            if let Some(child_node) = tree.get_node(child_id) {
                let Style {
                    layout: child_layout,
                    ..
                } = child_node.style_ref();
                if child_layout.get_display() == Display::None {
                    if mode == LayoutRunMode::PerformLayout {
                        let _: (Size, u8, f32) = self.layout_node_mode(
                            tree,
                            child_id,
                            AvailableSpace::new(0.0, 0.0, viewport, 0.0, 0.0),
                            LayoutRunMode::PerformLayout,
                            stats,
                        );
                    }
                    continue;
                }
                match child_layout.get_position() {
                    Position::Relative | Position::Sticky => {
                        if single_pass_ok {
                            if parent_bounded_main && child_layout.get_flex_shrink() > 0.0 {
                                let can_shrink_child: bool = if is_row_dir {
                                    child_layout.get_min_width() != Length::Auto
                                        || child_layout.get_overflow() != Overflow::Visible
                                        || !matches!(child_node.get_kind(), NodeKind::Text(_))
                                        || child_node.style_ref().text_ref().get_overflow()
                                            != TextOverflow::Clip
                                } else {
                                    child_layout.get_min_height() != Length::Auto
                                        || child_layout.get_overflow() != Overflow::Visible
                                };
                                if can_shrink_child {
                                    shrinkable_flow_children += 1;
                                }
                            }
                            if child_layout.get_flex_grow() > 0.0
                                || child_layout.get_flex_basis() != Length::Auto
                            {
                                single_pass_ok = false;
                            } else {
                                let align: AlignItems =
                                    resolve_align_self(child_layout.get_align_self(), parent_align);
                                let non_start_align: bool = matches!(
                                    align,
                                    AlignItems::Center | AlignItems::End | AlignItems::Baseline
                                );
                                let auto_row_stretch: bool = align == AlignItems::Stretch
                                    && is_row_dir
                                    && child_layout.get_height() == Length::Auto
                                    && (parent_height_auto
                                        || frame.get_min_inner_size().get_height() > 0.0);
                                if non_start_align || auto_row_stretch {
                                    single_pass_ok = false;
                                }
                            }
                        }
                        self.get_mut_flow_scratch().push(child_id);
                    }
                    Position::Absolute | Position::Fixed => {
                        if mode == LayoutRunMode::PerformLayout {
                            self.get_mut_abs_scratch().push(child_id);
                        }
                    }
                }
            }
        }
        let flow_end: usize = self.get_flow_scratch().len();
        let flow_count: usize = flow_end.saturating_sub(flow_start);
        if single_pass_ok && shrinkable_flow_children > 0 && (!is_row_dir || flow_count >= 2) {
            single_pass_ok = false;
        }
        let abs_end: usize = self.get_abs_scratch().len();
        let flow_result: (Size, u8, f32) = if let Some(flex_dir) = flex_dir_opt {
            self.layout_flex(
                tree,
                (flow_start, flow_end),
                frame,
                flex_dir,
                (single_pass_ok, mode),
                stats,
            )
        } else {
            self.layout_grid(tree, (flow_start, flow_end), frame, mode, stats)
        };
        self.get_mut_flow_scratch().truncate(flow_start);
        if mode == LayoutRunMode::PerformLayout {
            for abs_idx in abs_start..abs_end {
                let abs_id: NodeId = self.get_abs_scratch()[abs_idx];
                let child_layout_opt: Option<LayoutStyle> = tree
                    .get_node(abs_id)
                    .map(|node: &SceneNode| node.style_ref().get_layout());
                let Some(child_layout) = child_layout_opt else {
                    continue;
                };
                let is_fixed: bool = child_layout.get_position() == Position::Fixed;
                let ref_origin: Point = if is_fixed {
                    Point::new(0.0, 0.0)
                } else {
                    content_origin
                };
                let ref_size: Size = if is_fixed { viewport } else { inner_avail };
                let resolved_w: Option<f32> = child_layout
                    .get_width()
                    .resolve(ref_size.get_width(), viewport);
                let resolved_h: Option<f32> = child_layout
                    .get_height()
                    .resolve(ref_size.get_height(), viewport);
                let needs_intrinsic: bool = (resolved_w.is_none()
                    && child_layout.left_offset().is_none()
                    && child_layout.right_offset().is_some())
                    || (resolved_h.is_none()
                        && child_layout.top_offset().is_none()
                        && child_layout.bottom_offset().is_some());
                let probed: Size = if needs_intrinsic {
                    let probe_space: AvailableSpace = AvailableSpace::new(
                        ref_size.get_width(),
                        ref_size.get_height(),
                        viewport,
                        ref_origin.get_x(),
                        ref_origin.get_y(),
                    );
                    self.layout_node_mode(
                        tree,
                        abs_id,
                        probe_space,
                        LayoutRunMode::ComputeSize,
                        stats,
                    )
                    .0
                } else {
                    Size::new(ref_size.get_width(), ref_size.get_height())
                };
                let child_w: f32 = resolved_w.unwrap_or(probed.get_width());
                let child_h: f32 = resolved_h.unwrap_or(probed.get_height());
                let pos_x: f32 = if let Some(left) = child_layout.left_offset() {
                    ref_origin.get_x() + left
                } else if let Some(right) = child_layout.right_offset() {
                    ref_origin.get_x() + (ref_size.get_width() - child_w - right)
                } else {
                    ref_origin.get_x()
                };
                let pos_y: f32 = if let Some(top) = child_layout.top_offset() {
                    ref_origin.get_y() + top
                } else if let Some(bottom) = child_layout.bottom_offset() {
                    ref_origin.get_y() + (ref_size.get_height() - child_h - bottom)
                } else {
                    ref_origin.get_y()
                };
                let abs_space: AvailableSpace = AvailableSpace::new(
                    ref_size.get_width(),
                    ref_size.get_height(),
                    viewport,
                    pos_x,
                    pos_y,
                );
                let _: (Size, u8, f32) = self.layout_node_mode(
                    tree,
                    abs_id,
                    abs_space,
                    LayoutRunMode::PerformLayout,
                    stats,
                );
            }
            self.get_mut_abs_scratch().truncate(abs_start);
        }
        flow_result
    }

    /// Executes single-line or multi-line Flexbox layout with split `ComputeSize` probing and `PerformLayout` placement.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `(usize, usize)` - Inclusive start and exclusive end indices into `flow_scratch`.
    /// - `ContainerFrame` - Container constraints and origin.
    /// - `FlexDirection` - Effective main-axis direction.
    /// - `(bool, LayoutRunMode)` - Pair of `(single_pass_ok, run_mode)`.
    /// - `&mut LayoutStats` - Mutable telemetry counters.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Aggregate content size, dependency mask, and invariant `min_avail_w`.
    fn layout_flex(
        &mut self,
        tree: &mut SceneTree,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        direction: FlexDirection,
        mode_flags: (bool, LayoutRunMode),
        stats: &mut LayoutStats,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        let (single_pass_ok, mode): (bool, LayoutRunMode) = mode_flags;
        let count_all: usize = flow_end.saturating_sub(flow_start);
        if count_all == 0 {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let is_row: bool = matches!(direction, FlexDirection::Row | FlexDirection::RowReverse);
        let is_reverse: bool = matches!(
            direction,
            FlexDirection::RowReverse | FlexDirection::ColumnReverse
        );
        let main_gap: f32 = if is_row {
            parent_layout.get_column_gap()
        } else {
            parent_layout.get_row_gap()
        };
        let cross_gap: f32 = if is_row {
            parent_layout.get_row_gap()
        } else {
            parent_layout.get_column_gap()
        };
        let main_avail: f32 = if is_row {
            inner_avail.get_width()
        } else {
            inner_avail.get_height()
        };
        let cross_avail: f32 = if is_row {
            inner_avail.get_height()
        } else {
            inner_avail.get_width()
        };
        if is_reverse {
            self.get_mut_flow_scratch()[flow_start..flow_end].reverse();
        }
        let wrap_enabled: bool = parent_layout.get_flex_wrap() == FlexWrap::Wrap;
        if single_pass_ok {
            let parent_align: AlignItems = parent_layout.get_align_items();
            let mut main_cursor: f32 = 0.0;
            let mut max_cross: f32 = 0.0;
            let mut agg_deps: u8 = LAYOUT_DEP_NONE;
            let mut agg_min_aw: f32 = 0.0;
            let records_start: usize = self.get_flex_items_scratch().len();
            for offset in 0..count_all {
                let child_id: NodeId = self.get_flow_scratch()[flow_start + offset];
                let (margin, align, width_auto, height_auto, c_overflow, c_transform): (
                    Edges,
                    AlignItems,
                    bool,
                    bool,
                    Overflow,
                    Transform2D,
                ) = if let Some(node) = tree.get_node(child_id) {
                    let Style {
                        layout: child_layout,
                        paint: child_paint,
                        ..
                    } = node.style_ref();
                    let alpha_val: AlignItems =
                        resolve_align_self(child_layout.get_align_self(), parent_align);
                    (
                        child_layout.get_margin(),
                        alpha_val,
                        child_layout.get_width() == Length::Auto,
                        child_layout.get_height() == Length::Auto,
                        child_layout.get_overflow(),
                        child_paint.get_transform(),
                    )
                } else {
                    (
                        Edges::default(),
                        parent_align,
                        true,
                        true,
                        Overflow::Visible,
                        Transform2D::default(),
                    )
                };
                let (pos_x, pos_y): (f32, f32) = if is_row {
                    (
                        content_origin.get_x() + main_cursor + margin.get_left(),
                        content_origin.get_y() + margin.get_top(),
                    )
                } else {
                    (
                        content_origin.get_x() + margin.get_left(),
                        content_origin.get_y() + main_cursor + margin.get_top(),
                    )
                };
                let stretch_w: bool = !is_row && align == AlignItems::Stretch && width_auto;
                let stretch_h: bool = is_row && align == AlignItems::Stretch && height_auto;
                if stretch_w {
                    agg_deps |= LAYOUT_DEP_AVAIL_W;
                }
                if stretch_h {
                    agg_deps |= LAYOUT_DEP_AVAIL_H;
                }
                let space_w: f32 = if stretch_w {
                    (inner_avail.get_width() - margin.horizontal()).max(0.0)
                } else {
                    inner_avail.get_width()
                };
                let space_h: f32 = if stretch_h {
                    (inner_avail.get_height() - margin.vertical()).max(0.0)
                } else {
                    inner_avail.get_height()
                };
                let final_space: AvailableSpace =
                    AvailableSpace::new(space_w, space_h, viewport, pos_x, pos_y)
                        .with_stretch(stretch_w, stretch_h);
                let (placed, c_deps, c_min_aw): (Size, u8, f32) =
                    self.layout_node_mode(tree, child_id, final_space, mode, stats);
                agg_deps |= c_deps;
                if c_min_aw > 0.0 {
                    agg_min_aw = agg_min_aw.max(c_min_aw + margin.horizontal());
                }
                let target_w: f32 = if stretch_w {
                    space_w.max(placed.get_width())
                } else {
                    placed.get_width()
                };
                let target_h: f32 = if stretch_h {
                    space_h.max(placed.get_height())
                } else {
                    placed.get_height()
                };
                if mode == LayoutRunMode::PerformLayout {
                    if (stretch_w && target_w > placed.get_width() + 0.01)
                        || (stretch_h && target_h > placed.get_height() + 0.01)
                    {
                        self.record_layout_snapshot(tree, child_id);
                        let updated_b: Option<Rect> = if let Some(node) =
                            tree.get_node_mut(child_id)
                        {
                            let padding_edges: Edges = node.style_ref().layout_ref().get_padding();
                            let border_width: f32 =
                                node.style_ref().paint_ref().get_border().get_width();
                            let mut bounds_rect: Rect = node.get_layout_box().get_bounds();
                            bounds_rect.set_width(target_w);
                            bounds_rect.set_height(target_h);
                            let mut content_rect: Rect = node.get_layout_box().get_content_bounds();
                            content_rect.set_width(
                                (target_w - padding_edges.horizontal() - border_width * 2.0)
                                    .max(0.0),
                            );
                            content_rect.set_height(
                                (target_h - padding_edges.vertical() - border_width * 2.0).max(0.0),
                            );
                            node.get_mut_layout_box().set_bounds(bounds_rect);
                            node.get_mut_layout_box().set_content_bounds(content_rect);
                            Some(bounds_rect)
                        } else {
                            None
                        };
                        if let Some(blue_val) = updated_b {
                            let is_clipped: bool =
                                matches!(c_overflow, Overflow::Hidden | Overflow::Scroll);
                            let Self { split_cache, .. } = self;
                            split_cache.mark_post_stretched(
                                child_id,
                                blue_val,
                                c_transform,
                                is_clipped,
                            );
                            if let Some(updated_sb) = split_cache.subtree_bounds_for(child_id) {
                                tree.store_subtree_bounds(
                                    child_id.as_usize(),
                                    child_id.get_generation(),
                                    updated_sb,
                                );
                            }
                        }
                    }
                    if stretch_w {
                        self.get_mut_flex_items_scratch().push(FlexItemRecord::new(
                            child_id,
                            Size::new(target_w, target_h),
                            margin,
                            AlignSelf::Stretch,
                            c_overflow,
                            0,
                        ));
                    }
                }
                if is_row {
                    main_cursor += target_w + margin.horizontal();
                    max_cross = max_cross.max(target_h + margin.vertical());
                } else {
                    main_cursor += target_h + margin.vertical();
                    max_cross = max_cross.max(target_w + margin.horizontal());
                }
                if offset + 1 < count_all {
                    main_cursor += main_gap;
                }
            }
            let records_end: usize = self.get_flex_items_scratch().len();
            if mode == LayoutRunMode::PerformLayout
                && records_end > records_start
                && max_cross > cross_avail + 0.5
            {
                for rec_idx in records_start..records_end {
                    let rec: FlexItemRecord = self.get_flex_items_scratch()[rec_idx];
                    let widened: f32 =
                        (max_cross - rec.get_margin().horizontal()).max(rec.get_size().get_width());
                    self.record_layout_snapshot(tree, rec.get_node_id());
                    let updated_opt: Option<(Rect, Transform2D)> = if let Some(node) =
                        tree.get_node_mut(rec.get_node_id())
                    {
                        let transform_value: Transform2D =
                            node.style_ref().paint_ref().get_transform();
                        let padding_edges: Edges = node.style_ref().layout_ref().get_padding();
                        let border_width: f32 =
                            node.style_ref().paint_ref().get_border().get_width();
                        let mut bounds_rect: Rect = node.get_layout_box().get_bounds();
                        bounds_rect.set_width(widened);
                        let mut content_rect: Rect = node.get_layout_box().get_content_bounds();
                        content_rect.set_width(
                            (widened - padding_edges.horizontal() - border_width * 2.0).max(0.0),
                        );
                        node.get_mut_layout_box().set_bounds(bounds_rect);
                        node.get_mut_layout_box().set_content_bounds(content_rect);
                        Some((bounds_rect, transform_value))
                    } else {
                        None
                    };
                    if let Some((byte_val, transform_val)) = updated_opt {
                        let is_clipped: bool =
                            matches!(rec.get_overflow(), Overflow::Hidden | Overflow::Scroll);
                        let Self { split_cache, .. } = self;
                        split_cache.mark_post_stretched(
                            rec.get_node_id(),
                            byte_val,
                            transform_val,
                            is_clipped,
                        );
                        if let Some(updated_sb) = split_cache.subtree_bounds_for(rec.get_node_id())
                        {
                            tree.store_subtree_bounds(
                                rec.get_node_id().as_usize(),
                                rec.get_node_id().get_generation(),
                                updated_sb,
                            );
                        }
                    }
                }
            }
            self.get_mut_flex_items_scratch().truncate(records_start);
            let out_size: Size = if is_row {
                Size::new(main_cursor, max_cross)
            } else {
                Size::new(max_cross, main_cursor)
            };
            return (out_size, agg_deps, agg_min_aw);
        }
        let items_start: usize = self.get_flex_items_scratch().len();
        let mut total_grow: f32 = 0.0;
        let mut single_line_main: f32 = 0.0;
        let mut single_line_cross: f32 = 0.0;
        let mut pass1_deps: u8 = LAYOUT_DEP_NONE;
        let mut pass1_min_aw: f32 = 0.0;
        let has_definite_main: bool = flex_container_has_definite_main(frame, is_row);
        for flow_idx in flow_start..flow_end {
            let child_id: NodeId = self.get_flow_scratch()[flow_idx];
            let mut rec: FlexItemRecord = FlexItemRecord::new(
                child_id,
                Size::default(),
                Edges::default(),
                AlignSelf::Auto,
                Overflow::Visible,
                FLEX_ITEM_DEFAULT_FLAGS,
            );
            let _: &mut FlexItemRecord = rec.set_flex_shrink(1.0);
            let mut meta: PreparedFlexItemMeta = PreparedFlexItemMeta::default();
            if let Some(node) = tree.get_node(child_id) {
                let child_style: &Style = node.style_ref();
                let child_layout: LayoutStyle = *child_style.layout_ref();
                let child_text: TextStyle = *child_style.text_ref();
                let is_text: bool = matches!(node.get_kind(), NodeKind::Text(_));
                let (flags, grow, shrink, prepared_meta, dep_bits): (
                    u16,
                    f32,
                    f32,
                    PreparedFlexItemMeta,
                    u8,
                ) = prepare_flex_item_meta(
                    child_layout,
                    is_text,
                    child_text,
                    (
                        is_row,
                        wrap_enabled,
                        has_definite_main,
                        main_avail,
                        cross_avail,
                        viewport,
                    ),
                );
                pass1_deps |= dep_bits;
                meta = prepared_meta;
                let _: &mut FlexItemRecord = rec.set_margin(child_layout.get_margin());
                let _: &mut FlexItemRecord = rec.set_flex_grow(grow);
                let _: &mut FlexItemRecord = rec.set_flex_shrink(shrink);
                let _: &mut FlexItemRecord = rec.set_align_self(child_layout.get_align_self());
                let _: &mut FlexItemRecord = rec.set_overflow(child_layout.get_overflow());
                let _: &mut FlexItemRecord = rec.set_flags(flags);
            }
            total_grow += rec.get_flex_grow();
            let mut child_size: Size = if let Some(zb) = meta.zero_basis_size {
                zb
            } else {
                let (probe_space, stretch_deps): (AvailableSpace, u8) =
                    build_flex_pass1_probe_space(
                        frame,
                        is_row,
                        wrap_enabled,
                        rec.get_align_self(),
                        rec.get_flags(),
                        rec.get_margin(),
                    );
                pass1_deps |= stretch_deps;
                let (measured, c_deps, c_min_aw): (Size, u8, f32) = self.layout_node_mode(
                    tree,
                    child_id,
                    probe_space,
                    LayoutRunMode::ComputeSize,
                    stats,
                );
                pass1_deps |= c_deps;
                if c_min_aw > 0.0 {
                    pass1_min_aw = pass1_min_aw.max(c_min_aw + rec.get_margin().horizontal());
                }
                measured
            };
            if let Some(basis_raw) = meta.explicit_basis_main
                && meta.zero_basis_size.is_none()
            {
                let mut clamped_basis: f32 = basis_raw.max(meta.explicit_min_main.unwrap_or(0.0));
                if let Some(max_bound) = meta.explicit_max_main {
                    clamped_basis = clamped_basis.min(max_bound);
                }
                if is_row {
                    child_size.set_width(clamped_basis);
                } else {
                    child_size.set_height(clamped_basis);
                }
            }
            let resolved_min_main: f32 =
                resolve_flex_item_min_main(meta, rec.get_overflow(), is_row, child_size);
            let _: &mut FlexItemRecord = rec.set_min_main(resolved_min_main);
            if !wrap_enabled {
                if is_row {
                    single_line_main += child_size.get_width() + rec.get_margin().horizontal();
                    single_line_cross = single_line_cross
                        .max(child_size.get_height() + rec.get_margin().vertical());
                } else {
                    single_line_main += child_size.get_height() + rec.get_margin().vertical();
                    single_line_cross = single_line_cross
                        .max(child_size.get_width() + rec.get_margin().horizontal());
                }
            }
            let _: &mut FlexItemRecord = rec.set_size(child_size);
            self.get_mut_flex_items_scratch().push(rec);
        }
        let items_end: usize = self.get_flex_items_scratch().len();
        if !wrap_enabled {
            let mut line_ctx: FlexLineContext = FlexLineContext::new(
                frame,
                is_row,
                main_gap,
                main_avail,
                cross_avail,
                total_grow,
                mode,
            );
            let _: &mut FlexLineContext = line_ctx.set_line_count(1);
            let (line_size, line_deps, line_min_aw): (Size, u8, f32) = self.layout_flex_line(
                tree,
                (items_start, items_end),
                0.0,
                Some((single_line_main, single_line_cross)),
                line_ctx,
                stats,
            );
            self.get_mut_flex_items_scratch().truncate(items_start);
            return (
                line_size,
                pass1_deps | line_deps,
                pass1_min_aw.max(line_min_aw),
            );
        }
        let lines_start: usize = self.get_flex_lines_scratch().len();
        let mut cur_line_start: usize = items_start;
        let mut line_main: f32 = 0.0;
        for item_idx in items_start..items_end {
            let item: FlexItemRecord = self.get_flex_items_scratch()[item_idx];
            let item_main: f32 = if is_row {
                item.get_size().get_width() + item.get_margin().horizontal()
            } else {
                item.get_size().get_height() + item.get_margin().vertical()
            };
            let line_empty: bool = item_idx == cur_line_start;
            let needed: f32 = if line_empty {
                item_main
            } else {
                line_main + main_gap + item_main
            };
            if !line_empty && needed > main_avail && main_avail > 0.0 {
                self.get_mut_flex_lines_scratch()
                    .push((cur_line_start, item_idx));
                cur_line_start = item_idx;
                line_main = item_main;
            } else {
                line_main = needed;
            }
        }
        if cur_line_start < items_end {
            self.get_mut_flex_lines_scratch()
                .push((cur_line_start, items_end));
        }
        let lines_end: usize = self.get_flex_lines_scratch().len();
        let mut cross_cursor: f32 = 0.0;
        let mut max_main_extent: f32 = 0.0;
        let line_count: usize = lines_end.saturating_sub(lines_start);
        let mut wrap_deps: u8 = pass1_deps;
        let mut wrap_min_aw: f32 = pass1_min_aw;
        if is_row {
            if line_count > 1 {
                wrap_deps |= LAYOUT_DEP_AVAIL_W;
            } else {
                wrap_min_aw = wrap_min_aw.max(line_main + 0.5);
            }
        } else {
            wrap_deps |= LAYOUT_DEP_AVAIL_H;
        }
        for line_offset in 0..line_count {
            let line_range: (usize, usize) =
                self.get_flex_lines_scratch()[lines_start + line_offset];
            let mut line_grow: f32 = 0.0;
            for item_idx in line_range.0..line_range.1 {
                line_grow += self.get_flex_items_scratch()[item_idx].get_flex_grow();
            }
            let mut line_ctx: FlexLineContext = FlexLineContext::new(
                frame,
                is_row,
                main_gap,
                main_avail,
                cross_avail,
                line_grow,
                mode,
            );
            let _: &mut FlexLineContext = line_ctx.set_wrap_enabled(true);
            let _: &mut FlexLineContext = line_ctx.set_line_count(line_count);
            let (line_size, l_deps, l_min_aw): (Size, u8, f32) =
                self.layout_flex_line(tree, line_range, cross_cursor, None, line_ctx, stats);
            wrap_deps |= l_deps;
            wrap_min_aw = wrap_min_aw.max(l_min_aw);
            if is_row {
                max_main_extent = max_main_extent.max(line_size.get_width());
                cross_cursor += line_size.get_height();
            } else {
                max_main_extent = max_main_extent.max(line_size.get_height());
                cross_cursor += line_size.get_width();
            }
            if line_offset + 1 < line_count {
                cross_cursor += cross_gap;
            }
        }
        self.get_mut_flex_lines_scratch().truncate(lines_start);
        self.get_mut_flex_items_scratch().truncate(items_start);
        let wrapped_main: f32 = if is_row && line_count > 1 {
            max_main_extent.max(main_avail)
        } else {
            max_main_extent
        };
        let out_size: Size = if is_row {
            Size::new(wrapped_main, cross_cursor)
        } else {
            Size::new(cross_cursor, max_main_extent)
        };
        (out_size, wrap_deps, wrap_min_aw)
    }

    /// Resolves flex-grow and places a single flex line slice `[line_start..line_end)`, skipping Pass 3 in `ComputeSize` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `(usize, usize)` - Inclusive start and exclusive end indices into `flex_items_scratch`.
    /// - `f32` - Cross-axis cursor offset where this line begins.
    /// - `Option<(f32, f32)>` - Optional pre-accumulated `(items_main_sum, line_cross)` for unwrapped single-line passes.
    /// - `FlexLineContext` - Enclosing container axis, gap, and execution mode parameters.
    /// - `&mut LayoutStats` - Mutable telemetry counters.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Occupied `(width, height)` extent, dependency mask, and invariant `min_avail_w`.
    #[inline(always)]
    fn layout_flex_line(
        &mut self,
        tree: &mut SceneTree,
        line_range: (usize, usize),
        cross_cursor: f32,
        precomputed: Option<(f32, f32)>,
        ctx: FlexLineContext,
        stats: &mut LayoutStats,
    ) -> (Size, u8, f32) {
        let (line_start, line_end): (usize, usize) = line_range;
        let frame: ContainerFrame = ctx.get_frame();
        let is_row: bool = ctx.get_is_row();
        let wrap_enabled: bool = ctx.get_wrap_enabled();
        let main_gap: f32 = ctx.get_main_gap();
        let main_avail: f32 = ctx.get_main_avail();
        let cross_avail: f32 = ctx.get_cross_avail();
        let total_grow: f32 = ctx.get_total_grow();
        let line_count: usize = ctx.get_line_count();
        let mode: LayoutRunMode = ctx.get_mode();
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let count: usize = line_end.saturating_sub(line_start);
        let gaps_total: f32 = if count > 1 {
            main_gap * ((count - 1) as f32)
        } else {
            0.0
        };
        let mut line_min_aw: f32 = 0.0;
        let (effective_main_avail, mut line_deps): (f32, u8) =
            resolve_flex_effective_main_avail(frame, is_row, wrap_enabled, total_grow, main_avail);
        let has_main_cap: bool = parent_layout.get_overflow() != Overflow::Scroll
            && if is_row {
                frame.get_definite_width() || parent_layout.get_max_width() != Length::Auto
            } else {
                frame.get_definite_height() || parent_layout.get_max_height() != Length::Auto
            };
        let pre_overflows: bool = !wrap_enabled
            && has_main_cap
            && precomputed
                .map(|(items_main, _): (f32, f32)| items_main + gaps_total > main_avail + 0.5)
                .unwrap_or(false);
        let mut line_shrunk: bool = false;
        let (final_used_main, line_cross): (f32, f32) = if let Some((items_main, pre_cross)) =
            precomputed
            && total_grow == 0.0
            && !pre_overflows
        {
            (items_main + gaps_total, pre_cross)
        } else {
            let used_main: f32 = if let Some((items_main, _)) = precomputed {
                items_main + gaps_total
            } else {
                let mut acc: f32 = gaps_total;
                for item_idx in line_start..line_end {
                    let item: FlexItemRecord = self.get_flex_items_scratch()[item_idx];
                    let sz: f32 = if is_row {
                        item.get_size().get_width() + item.get_margin().horizontal()
                    } else {
                        item.get_size().get_height() + item.get_margin().vertical()
                    };
                    acc += sz;
                }
                acc
            };
            let free_main: f32 = (effective_main_avail - used_main).max(0.0);
            let mut any_main_resized: bool = false;
            if total_grow > 0.0 && free_main > 0.0 {
                for item_idx in line_start..line_end {
                    let item: &mut FlexItemRecord =
                        &mut self.get_mut_flex_items_scratch()[item_idx];
                    let grow: f32 = item.get_flex_grow();
                    if grow > 0.0 {
                        let extra: f32 = free_main * (grow / total_grow);
                        if is_row {
                            let next_w: f32 = item.get_size().get_width() + extra;
                            item.get_mut_size().set_width(next_w);
                        } else {
                            let next_h: f32 = item.get_size().get_height() + extra;
                            item.get_mut_size().set_height(next_h);
                        }
                        any_main_resized = true;
                    }
                }
            } else if !wrap_enabled && has_main_cap && used_main > main_avail + 0.5 {
                line_deps |= if is_row {
                    LAYOUT_DEP_AVAIL_W
                } else {
                    LAYOUT_DEP_AVAIL_H
                };
                let mut rem_overflow: f32 = used_main - main_avail;
                for _ in 0..4usize {
                    if rem_overflow <= 0.05 {
                        break;
                    }
                    let mut weighted_sum: f32 = 0.0;
                    for item_idx in line_start..line_end {
                        let item: FlexItemRecord = self.get_flex_items_scratch()[item_idx];
                        let cur_main: f32 = if is_row {
                            item.get_size().get_width()
                        } else {
                            item.get_size().get_height()
                        };
                        if item.get_flex_shrink() > 0.0 && cur_main > item.get_min_main() + 0.05 {
                            weighted_sum += item.get_flex_shrink() * cur_main.max(1.0);
                        }
                    }
                    if weighted_sum <= 0.0 {
                        break;
                    }
                    let pass_overflow: f32 = rem_overflow;
                    let mut absorbed: f32 = 0.0;
                    for item_idx in line_start..line_end {
                        let item: &mut FlexItemRecord =
                            &mut self.get_mut_flex_items_scratch()[item_idx];
                        let cur_main: f32 = if is_row {
                            item.get_size().get_width()
                        } else {
                            item.get_size().get_height()
                        };
                        let min_m: f32 = item.get_min_main();
                        let shrink_f: f32 = item.get_flex_shrink();
                        if shrink_f > 0.0 && cur_main > min_m + 0.05 {
                            let width_val: f32 = shrink_f * cur_main.max(1.0);
                            let raw_cut: f32 = pass_overflow * (width_val / weighted_sum);
                            let next_main: f32 = (cur_main - raw_cut).max(min_m);
                            let cut: f32 = cur_main - next_main;
                            if cut > 0.01 {
                                if is_row {
                                    item.get_mut_size().set_width(next_main);
                                } else {
                                    item.get_mut_size().set_height(next_main);
                                }
                                let next_flags: u16 = item.get_flags() | FLEX_ITEM_MAIN_SHRUNK;
                                let _: &mut FlexItemRecord = item.set_flags(next_flags);
                                absorbed += cut;
                                any_main_resized = true;
                                line_shrunk = true;
                            }
                        }
                    }
                    if absorbed <= 0.01 {
                        break;
                    }
                    rem_overflow = (rem_overflow - absorbed).max(0.0);
                }
            }
            if any_main_resized {
                let grew_main: bool = total_grow > 0.0 && free_main > 0.0;
                for item_idx in line_start..line_end {
                    let item: FlexItemRecord = self.get_flex_items_scratch()[item_idx];
                    let resized_item: bool = (grew_main && item.get_flex_grow() > 0.0)
                        || (item.get_flags() & FLEX_ITEM_MAIN_SHRUNK) != 0;
                    let auto_cross: bool = resized_item
                        && if is_row {
                            (item.get_flags() & FLEX_ITEM_HEIGHT_AUTO) != 0
                        } else {
                            (item.get_flags() & FLEX_ITEM_WIDTH_AUTO) != 0
                        };
                    if auto_cross {
                        let (probe_sp, stretch_deps): (AvailableSpace, u8) =
                            build_flex_pass2_reprobe_space(
                                ctx,
                                item.get_size(),
                                item.get_align_self(),
                                item.get_flags(),
                                item.get_margin(),
                            );
                        line_deps |= stretch_deps;
                        let (measured, c_deps, c_min_aw): (Size, u8, f32) = self.layout_node_mode(
                            tree,
                            item.get_node_id(),
                            probe_sp,
                            LayoutRunMode::ComputeSize,
                            stats,
                        );
                        line_deps |= c_deps;
                        if c_min_aw > 0.0 {
                            line_min_aw =
                                line_min_aw.max(c_min_aw + item.get_margin().horizontal());
                        }
                        let slot: &mut FlexItemRecord =
                            &mut self.get_mut_flex_items_scratch()[item_idx];
                        if is_row {
                            slot.get_mut_size().set_height(measured.get_height());
                        } else {
                            slot.get_mut_size().set_width(measured.get_width());
                        }
                    }
                }
            }
            let mut sum_main: f32 = gaps_total;
            let mut max_cross: f32 = 0.0;
            for item_idx in line_start..line_end {
                let item: FlexItemRecord = self.get_flex_items_scratch()[item_idx];
                if is_row {
                    sum_main += item.get_size().get_width() + item.get_margin().horizontal();
                    max_cross =
                        max_cross.max(item.get_size().get_height() + item.get_margin().vertical());
                } else {
                    sum_main += item.get_size().get_height() + item.get_margin().vertical();
                    max_cross =
                        max_cross.max(item.get_size().get_width() + item.get_margin().horizontal());
                }
            }
            (sum_main, max_cross)
        };
        if mode == LayoutRunMode::ComputeSize {
            let sz: Size = if is_row {
                Size::new(final_used_main, line_cross)
            } else {
                Size::new(line_cross, final_used_main)
            };
            return (sz, line_deps, line_min_aw);
        }
        let rem: f32 = (effective_main_avail - final_used_main).max(0.0);
        let (mut main_cursor, extra_step): (f32, f32) = match parent_layout.get_justify_content() {
            JustifyContent::Start => (0.0, 0.0),
            JustifyContent::Center => (rem * 0.5, 0.0),
            JustifyContent::End => (rem, 0.0),
            JustifyContent::SpaceBetween => {
                if count > 1 {
                    (0.0, rem / ((count - 1) as f32))
                } else {
                    (0.0, 0.0)
                }
            }
            JustifyContent::SpaceAround => {
                let slot: f32 = rem / (count.max(1) as f32);
                (slot * 0.5, slot)
            }
            JustifyContent::SpaceEvenly => {
                let slot: f32 = rem / ((count + 1) as f32);
                (slot, slot)
            }
        };
        let min_cross: f32 = if is_row {
            frame.get_min_inner_size().get_height()
        } else {
            frame.get_min_inner_size().get_width()
        };
        let definite_cross: bool = !is_row || frame.get_definite_height();
        let effective_line_cross: f32 = if line_count == 1 {
            let floor_cross: f32 = if definite_cross && (!wrap_enabled || is_row) {
                cross_avail.max(min_cross)
            } else {
                min_cross
            };
            line_cross.max(floor_cross)
        } else {
            line_cross
        };
        let mut actual_line_cross: f32 = line_cross;
        let parent_align: AlignItems = parent_layout.get_align_items();
        let mut line_max_baseline: f32 = 0.0;
        if is_row {
            let mut has_baseline_item: bool = parent_align == AlignItems::Baseline;
            if !has_baseline_item {
                for idx in 0..count {
                    if self.get_flex_items_scratch()[line_start + idx].get_align_self()
                        == AlignSelf::Baseline
                    {
                        has_baseline_item = true;
                        break;
                    }
                }
            }
            if has_baseline_item {
                for idx in 0..count {
                    let rec: FlexItemRecord = self.get_flex_items_scratch()[line_start + idx];
                    if resolve_align_self(rec.get_align_self(), parent_align)
                        == AlignItems::Baseline
                    {
                        let item_h: f32 = rec.get_size().get_height();
                        let baseline: f32 =
                            tree.get_node(rec.get_node_id())
                                .map_or(item_h, |node: &SceneNode| {
                                    let is_text: bool = matches!(
                                        node.get_kind(),
                                        NodeKind::Text(_) | NodeKind::Input(_)
                                    );
                                    estimate_baseline_from_text_style(
                                        node.style_ref().text_ref(),
                                        node.style_ref().layout_ref().get_padding().get_top(),
                                        item_h,
                                        is_text,
                                    )
                                });
                        line_max_baseline =
                            line_max_baseline.max(baseline + rec.get_margin().get_top());
                    }
                }
            }
        }
        for idx in 0..count {
            let rec: FlexItemRecord = self.get_flex_items_scratch()[line_start + idx];
            let child_id: NodeId = rec.get_node_id();
            let child_size: Size = rec.get_size();
            let margin: Edges = rec.get_margin();
            let width_auto: bool = (rec.get_flags() & FLEX_ITEM_WIDTH_AUTO) != 0;
            let height_auto: bool = (rec.get_flags() & FLEX_ITEM_HEIGHT_AUTO) != 0;
            let width_fit_content: bool = (rec.get_flags() & FLEX_ITEM_WIDTH_FIT_CONTENT) != 0;
            let height_fit_content: bool = (rec.get_flags() & FLEX_ITEM_HEIGHT_FIT_CONTENT) != 0;
            let item_cross: f32 = if is_row {
                child_size.get_height()
            } else {
                child_size.get_width()
            };
            let align: AlignItems = resolve_align_self(rec.get_align_self(), parent_align);
            let avail_item_cross: f32 = (effective_line_cross
                - if is_row {
                    margin.vertical()
                } else {
                    margin.horizontal()
                })
            .max(0.0);
            let cross_offset: f32 = match align {
                AlignItems::Start | AlignItems::Stretch => 0.0,
                AlignItems::Center => ((avail_item_cross - item_cross) * 0.5).max(0.0),
                AlignItems::End => (avail_item_cross - item_cross).max(0.0),
                AlignItems::Baseline => {
                    if is_row {
                        let baseline: f32 =
                            tree.get_node(child_id)
                                .map_or(item_cross, |node: &SceneNode| {
                                    let is_text: bool = matches!(
                                        node.get_kind(),
                                        NodeKind::Text(_) | NodeKind::Input(_)
                                    );
                                    estimate_baseline_from_text_style(
                                        node.style_ref().text_ref(),
                                        node.style_ref().layout_ref().get_padding().get_top(),
                                        item_cross,
                                        is_text,
                                    )
                                });
                        let off: f32 = (line_max_baseline - (baseline + margin.get_top())).max(0.0);
                        actual_line_cross =
                            actual_line_cross.max(off + item_cross + margin.vertical());
                        off
                    } else {
                        0.0
                    }
                }
            };
            let main_resized_item: bool = rec.get_flex_grow() > 0.0 || line_shrunk;
            let auto_cross_grow: bool = main_resized_item
                && align != AlignItems::Stretch
                && if is_row { height_auto } else { width_auto };
            let target_w: f32 = if !is_row && align == AlignItems::Stretch && width_auto {
                avail_item_cross.max(child_size.get_width())
            } else {
                child_size.get_width()
            };
            let target_h: f32 = if is_row && align == AlignItems::Stretch && height_auto {
                avail_item_cross.max(child_size.get_height())
            } else {
                child_size.get_height()
            };
            let (pos_x, pos_y): (f32, f32) = if is_row {
                (
                    content_origin.get_x() + main_cursor + margin.get_left(),
                    content_origin.get_y() + cross_cursor + cross_offset + margin.get_top(),
                )
            } else {
                (
                    content_origin.get_x() + cross_cursor + cross_offset + margin.get_left(),
                    content_origin.get_y() + main_cursor + margin.get_top(),
                )
            };
            let item_resized_main: bool =
                rec.get_flex_grow() > 0.0 || (rec.get_flags() & FLEX_ITEM_MAIN_SHRUNK) != 0;
            let stretch_child_w: bool = !(auto_cross_grow && !is_row)
                && ((!is_row && align == AlignItems::Stretch && width_auto)
                    || (is_row && main_resized_item && width_auto)
                    || (is_row && item_resized_main && width_fit_content));
            let stretch_child_h: bool = !(auto_cross_grow && is_row)
                && ((is_row && align == AlignItems::Stretch && height_auto)
                    || (!is_row && main_resized_item && height_auto)
                    || (!is_row && item_resized_main && height_fit_content));
            let space_w: f32 =
                if !stretch_child_w && (rec.get_flags() & FLEX_ITEM_WIDTH_PERCENT) != 0 {
                    inner_avail.get_width()
                } else if auto_cross_grow && !is_row {
                    (cross_avail - margin.horizontal()).max(0.0)
                } else {
                    target_w
                };
            let space_h: f32 =
                if !stretch_child_h && (rec.get_flags() & FLEX_ITEM_HEIGHT_PERCENT) != 0 {
                    inner_avail.get_height()
                } else if auto_cross_grow && is_row {
                    cross_avail
                } else {
                    target_h
                };
            let final_space: AvailableSpace =
                AvailableSpace::new(space_w, space_h, viewport, pos_x, pos_y)
                    .with_stretch(stretch_child_w, stretch_child_h);
            let (placed, _, _): (Size, u8, f32) = self.layout_node_mode(
                tree,
                child_id,
                final_space,
                LayoutRunMode::PerformLayout,
                stats,
            );
            let is_clipped: bool =
                matches!(rec.get_overflow(), Overflow::Hidden | Overflow::Scroll);
            let mut placed_final: Size = placed;
            if auto_cross_grow && matches!(align, AlignItems::Center | AlignItems::End) {
                let actual_item_cross: f32 = if is_row {
                    placed_final.get_height()
                } else {
                    placed_final.get_width()
                };
                let refined_offset: f32 = match align {
                    AlignItems::Center => ((avail_item_cross - actual_item_cross) * 0.5).max(0.0),
                    AlignItems::End => (avail_item_cross - actual_item_cross).max(0.0),
                    AlignItems::Start | AlignItems::Stretch | AlignItems::Baseline => cross_offset,
                };
                let delta_cross: f32 = refined_offset - cross_offset;
                if delta_cross.abs() > 0.001 {
                    let (next_x, next_y): (f32, f32) = if is_row {
                        (pos_x, pos_y + delta_cross)
                    } else {
                        (pos_x + delta_cross, pos_y)
                    };
                    let shifted_space: AvailableSpace =
                        AvailableSpace::new(space_w, space_h, viewport, next_x, next_y)
                            .with_stretch(stretch_child_w, stretch_child_h);
                    let (re_placed, _, _): (Size, u8, f32) = self.layout_node_mode(
                        tree,
                        child_id,
                        shifted_space,
                        LayoutRunMode::PerformLayout,
                        stats,
                    );
                    placed_final = re_placed;
                }
            }
            let (desired_w, desired_h): (f32, f32) = if auto_cross_grow {
                if is_row {
                    actual_line_cross =
                        actual_line_cross.max(placed_final.get_height() + margin.vertical());
                    (target_w, placed_final.get_height())
                } else {
                    actual_line_cross =
                        actual_line_cross.max(placed_final.get_width() + margin.horizontal());
                    (placed_final.get_width(), target_h)
                }
            } else if is_clipped || main_resized_item {
                (target_w, target_h)
            } else {
                (
                    target_w.max(placed_final.get_width()),
                    target_h.max(placed_final.get_height()),
                )
            };
            let needs_box_adjust: bool =
                tree.get_node(child_id)
                    .is_some_and(|scene_node: &SceneNode| {
                        let rect_bounds: Rect = scene_node.get_layout_box().get_bounds();
                        (rect_bounds.get_width() - desired_w).abs() > 0.001
                            || (rect_bounds.get_height() - desired_h).abs() > 0.001
                    });
            if needs_box_adjust {
                self.record_layout_snapshot(tree, child_id);
                let adjusted_opt: Option<(Rect, Transform2D)> = if let Some(node) =
                    tree.get_node_mut(child_id)
                {
                    let pad: Edges = node.style_ref().layout_ref().get_padding();
                    let bloom_width: f32 = node.style_ref().paint_ref().get_border().get_width();
                    let transform_val: Transform2D = node.style_ref().paint_ref().get_transform();
                    let mut clip_bounds: Rect = node.get_layout_box().get_bounds();
                    clip_bounds.set_width(desired_w);
                    clip_bounds.set_height(desired_h);
                    let mut region_bounds: Rect = node.get_layout_box().get_content_bounds();
                    region_bounds
                        .set_width((desired_w - pad.horizontal() - bloom_width * 2.0).max(0.0));
                    region_bounds
                        .set_height((desired_h - pad.vertical() - bloom_width * 2.0).max(0.0));
                    node.get_mut_layout_box().set_bounds(clip_bounds);
                    node.get_mut_layout_box().set_content_bounds(region_bounds);
                    Some((clip_bounds, transform_val))
                } else {
                    None
                };
                if let Some((blue_val, object_transform)) = adjusted_opt {
                    let Self { split_cache, .. } = self;
                    split_cache.mark_post_stretched(
                        child_id,
                        blue_val,
                        object_transform,
                        is_clipped,
                    );
                    if let Some(updated_sb) = split_cache.subtree_bounds_for(child_id) {
                        tree.store_subtree_bounds(
                            child_id.as_usize(),
                            child_id.get_generation(),
                            updated_sb,
                        );
                    }
                }
            }
            let advance: f32 = if is_row {
                target_w + margin.horizontal()
            } else {
                target_h + margin.vertical()
            };
            main_cursor += advance;
            if idx + 1 < count {
                main_cursor += main_gap + extra_step;
            }
        }
        let sz: Size = if is_row {
            Size::new(final_used_main, actual_line_cross)
        } else {
            Size::new(actual_line_cross, final_used_main)
        };
        (sz, line_deps, line_min_aw)
    }

    /// Executes uniform-column CSS Grid layout with row and column gaps in `ComputeSize` or `PerformLayout` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine reference.
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `(usize, usize)` - Inclusive start and exclusive end indices into `flow_scratch`.
    /// - `ContainerFrame` - Grid container constraints and origin.
    /// - `LayoutRunMode` - `ComputeSize` probe vs `PerformLayout` placement mode.
    /// - `&mut LayoutStats` - Mutable telemetry counters.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Aggregate grid content dimensions, dependency mask, and invariant `min_avail_w`.
    fn layout_grid(
        &mut self,
        tree: &mut SceneTree,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        mode: LayoutRunMode,
        stats: &mut LayoutStats,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        if flow_start >= flow_end {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let metrics: GridTrackMetrics =
            GridTrackMetrics::from_layout(parent_layout, inner_avail.get_width());
        let cols: usize = metrics.col_count();
        let is_rtl_grid: bool = parent_layout.get_direction() == LayoutDirection::Rtl;
        let grid_total_w: f32 = inner_avail.get_width();
        let row_gap: f32 = parent_layout.get_row_gap();
        let origin_x: f32 = content_origin.get_x();
        let origin_y: f32 = content_origin.get_y();
        let inner_h: f32 = inner_avail.get_height();
        let mut y_cursor: f32 = 0.0;
        let mut idx: usize = flow_start;
        let mut grid_deps: u8 = LAYOUT_DEP_AVAIL_W;
        while idx < flow_end {
            let mut row_end: usize = idx;
            let mut col_cursor: usize = 0;
            let mut row_h: f32 = 0.0;
            let mut min_row_h: f32 = f32::INFINITY;
            let pos_y: f32 = origin_y + y_cursor;
            let mut any_w_mismatch: bool = false;
            let mut row_widths: [f32; MAX_GRID_TEMPLATE_TRACKS] = [0.0; MAX_GRID_TEMPLATE_TRACKS];
            while row_end < flow_end {
                let child_id: NodeId = self.get_flow_scratch()[row_end];
                let (auto_w, raw_span): (bool, u16) =
                    tree.get_node(child_id)
                        .map_or((true, 1), |scene_node: &SceneNode| {
                            let c_layout: &LayoutStyle = scene_node.style_ref().layout_ref();
                            (
                                c_layout.get_width() == Length::Auto,
                                c_layout.get_grid_col_span(),
                            )
                        });
                let span: usize = (raw_span as usize).clamp(1, cols);
                if col_cursor > 0 && col_cursor + span > cols {
                    break;
                }
                let cell_w: f32 = metrics.span_width(col_cursor, span);
                let col_off: f32 = metrics.col_offset(col_cursor);
                let pos_x: f32 = if is_rtl_grid {
                    origin_x + (grid_total_w - col_off - cell_w).max(0.0)
                } else {
                    origin_x + col_off
                };
                let row_slot: usize = row_end - idx;
                if row_slot < MAX_GRID_TEMPLATE_TRACKS {
                    row_widths[row_slot] = cell_w;
                }
                let cell_space: AvailableSpace =
                    AvailableSpace::new(cell_w, inner_h, viewport, pos_x, pos_y)
                        .with_stretch(auto_w, false);
                let (child_size, c_deps, _): (Size, u8, f32) =
                    self.layout_node_mode(tree, child_id, cell_space, mode, stats);
                grid_deps |= c_deps;
                if (child_size.get_width() - cell_w).abs() > 0.001 {
                    any_w_mismatch = true;
                }
                let ch: f32 = child_size.get_height();
                row_h = row_h.max(ch);
                min_row_h = min_row_h.min(ch);
                col_cursor += span;
                row_end += 1;
                if col_cursor >= cols {
                    break;
                }
            }
            let any_h_mismatch: bool = row_end - idx > 1 && min_row_h < row_h;
            if mode == LayoutRunMode::PerformLayout && (any_w_mismatch || any_h_mismatch) {
                for pos in idx..row_end {
                    let child_id: NodeId = self.get_flow_scratch()[pos];
                    let row_slot: usize = pos - idx;
                    let target_w: f32 = if row_slot < MAX_GRID_TEMPLATE_TRACKS {
                        row_widths[row_slot]
                    } else {
                        metrics.get_uniform_col_w()
                    };
                    let (needs_w, needs_h): (bool, bool) = tree.get_node(child_id).map_or(
                        (false, false),
                        |target_node: &SceneNode| {
                            let cur_bounds: Rect = target_node.get_layout_box().get_bounds();
                            (
                                (cur_bounds.get_width() - target_w).abs() > 0.001,
                                any_h_mismatch && cur_bounds.get_height() < row_h,
                            )
                        },
                    );
                    if needs_w || needs_h {
                        self.record_layout_snapshot(tree, child_id);
                        let adjusted_opt: Option<(Rect, Transform2D, bool)> = if let Some(node) =
                            tree.get_node_mut(child_id)
                        {
                            let transform_value: Transform2D =
                                node.style_ref().paint_ref().get_transform();
                            let padding_edges: Edges = node.style_ref().layout_ref().get_padding();
                            let border_width: f32 =
                                node.style_ref().paint_ref().get_border().get_width();
                            let clipped: bool = matches!(
                                node.style_ref().layout_ref().get_overflow(),
                                Overflow::Hidden | Overflow::Scroll
                            );
                            let mut bounds_rect: Rect = node.get_layout_box().get_bounds();
                            let mut content_rect: Rect = node.get_layout_box().get_content_bounds();
                            if needs_w {
                                bounds_rect.set_width(target_w);
                                content_rect.set_width(
                                    (target_w - padding_edges.horizontal() - border_width * 2.0)
                                        .max(0.0),
                                );
                            }
                            if needs_h {
                                bounds_rect.set_height(row_h);
                                content_rect.set_height(
                                    (row_h - padding_edges.vertical() - border_width * 2.0)
                                        .max(0.0),
                                );
                            }
                            node.get_mut_layout_box().set_bounds(bounds_rect);
                            node.get_mut_layout_box().set_content_bounds(content_rect);
                            Some((bounds_rect, transform_value, clipped))
                        } else {
                            None
                        };
                        if let Some((stretched_bounds, object_transform, clipped)) = adjusted_opt {
                            let Self { split_cache, .. } = self;
                            split_cache.mark_post_stretched(
                                child_id,
                                stretched_bounds,
                                object_transform,
                                clipped,
                            );
                            if let Some(updated_sb) = split_cache.subtree_bounds_for(child_id) {
                                tree.store_subtree_bounds(
                                    child_id.as_usize(),
                                    child_id.get_generation(),
                                    updated_sb,
                                );
                            }
                        }
                    }
                }
            }
            y_cursor += row_h;
            if row_end < flow_end {
                y_cursor += row_gap;
            }
            idx = row_end;
        }
        (Size::new(inner_avail.get_width(), y_cursor), grid_deps, 0.0)
    }

    /// Translates the cached layout geometry and SoA `SplitLayoutCache` bounds of `root_id` and non-fixed descendants by `(dx, dy)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable layout engine reference.
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Root node of the clean subtree being shifted.
    /// - `f32` - Horizontal translation delta in logical pixels.
    /// - `f32` - Vertical translation delta in logical pixels.
    fn translate_subtree(&mut self, tree: &mut SceneTree, root_id: NodeId, dx: f32, dy: f32) {
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        self.record_layout_snapshot(tree, root_id);
        let Some(root_node) = tree.get_node_mut(root_id) else {
            return;
        };
        let Style { layout, .. } = root_node.style_ref();
        let root_none_disp: bool = layout.get_display() == Display::None;
        if let Some(mut char_item) = root_node.cached_constraint() {
            char_item.set_origin_x(char_item.get_origin_x() + dx);
            char_item.set_origin_y(char_item.get_origin_y() + dy);
            root_node.set_last_constraint(Some(char_item));
        }
        if root_none_disp {
            let Self { split_cache, .. } = self;
            split_cache.translate_node_cache(root_id, dx, dy);
            return;
        }
        let mut root_bounds: Rect = root_node.get_layout_box().get_bounds();
        root_bounds.set_x(root_bounds.get_x() + dx);
        root_bounds.set_y(root_bounds.get_y() + dy);
        root_node.get_mut_layout_box().set_bounds(root_bounds);
        let mut root_content: Rect = root_node.get_layout_box().get_content_bounds();
        root_content.set_x(root_content.get_x() + dx);
        root_content.set_y(root_content.get_y() + dy);
        root_node
            .get_mut_layout_box()
            .set_content_bounds(root_content);
        let root_children_empty: bool = !tree.has_children(root_id);
        if !root_children_empty {
            self.get_mut_translate_scratch().clear();
            self.get_mut_translate_scratch()
                .extend(tree.children_iter(root_id));
        }
        {
            let Self { split_cache, .. } = self;
            split_cache.translate_node_cache(root_id, dx, dy);
        }
        tree.translate_subtree_bounds(root_id, dx, dy);
        if root_children_empty {
            return;
        }
        while let Some(nid) = self.get_mut_translate_scratch().pop() {
            let (is_fixed_pos, is_none_disp): (bool, bool) = match tree.get_node(nid) {
                Some(node) => {
                    let Style { layout, .. } = node.style_ref();
                    (
                        layout.get_position() == Position::Fixed,
                        layout.get_display() == Display::None,
                    )
                }
                None => continue,
            };
            if is_fixed_pos {
                continue;
            }
            if !is_none_disp {
                self.record_layout_snapshot(tree, nid);
            }
            let Some(node) = tree.get_node_mut(nid) else {
                continue;
            };
            if let Some(mut color_item) = node.cached_constraint() {
                color_item.set_origin_x(color_item.get_origin_x() + dx);
                color_item.set_origin_y(color_item.get_origin_y() + dy);
                node.set_last_constraint(Some(color_item));
            }
            if is_none_disp {
                let Self { split_cache, .. } = self;
                split_cache.translate_node_cache(nid, dx, dy);
                continue;
            }
            let mut bounds: Rect = node.get_layout_box().get_bounds();
            bounds.set_x(bounds.get_x() + dx);
            bounds.set_y(bounds.get_y() + dy);
            node.get_mut_layout_box().set_bounds(bounds);
            let mut content: Rect = node.get_layout_box().get_content_bounds();
            content.set_x(content.get_x() + dx);
            content.set_y(content.get_y() + dy);
            node.get_mut_layout_box().set_content_bounds(content);
            let has_children: bool = tree.has_children(nid);
            if has_children {
                self.get_mut_translate_scratch()
                    .extend(tree.children_iter(nid));
            }
            let Self { split_cache, .. } = self;
            split_cache.translate_node_cache(nid, dx, dy);
            tree.translate_subtree_bounds(nid, dx, dy);
        }
    }
}

/// Static associated API wrappers on `LayoutEngine`.
impl LayoutEngine {
    /// Finds the topmost interactive scene node containing `point`, respecting z-index and clipping with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree after layout.
    /// - `Point` - Logical pointer coordinates in root space.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Topmost matching node handle, if any.
    #[must_use]
    pub fn hit_test_tree(tree: &SceneTree, point: Point) -> Option<NodeId> {
        hit_test(tree, point)
    }

    /// Computes the logical `(dx, dy)` sticky scroll-clamping delta for a `Position::Sticky` node without triggering relayout.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree after layout.
    /// - `NodeId` - Sticky node handle.
    /// - `Rect` - Sticky node's natural layout bounds.
    /// - `&LayoutStyle` - Sticky node's layout style.
    ///
    /// # Returns
    ///
    /// - `Point` - Logical sticky translation delta `(dx, dy)`.
    #[must_use]
    pub fn compute_sticky_offset(
        tree: &SceneTree,
        node_id: NodeId,
        raw_bounds: Rect,
        layout: &LayoutStyle,
    ) -> Point {
        compute_sticky_offset(tree, node_id, raw_bounds, layout)
    }
}

/// Stack-only CSS Grid column width and span geometry helpers on `GridTrackMetrics`.
impl GridTrackMetrics {
    /// Resolves stack-resident grid column track widths and offsets from `parent_layout` and `inner_width`.
    ///
    /// # Arguments
    ///
    /// - `LayoutStyle` - Grid container layout style.
    /// - `f32` - Inner available width in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Resolved `GridTrackMetrics` with zero heap allocations.
    #[must_use]
    pub(crate) fn from_layout(parent_layout: LayoutStyle, inner_width: f32) -> Self {
        let col_gap: f32 = parent_layout.get_column_gap().max(0.0);
        if let Some(template) = parent_layout.grid_template() {
            let (track_widths, cols): ([f32; MAX_GRID_TEMPLATE_TRACKS], usize) =
                template.resolve_widths(inner_width, col_gap);
            let mut track_offsets: [f32; MAX_GRID_TEMPLATE_TRACKS] =
                [0.0; MAX_GRID_TEMPLATE_TRACKS];
            let mut cursor: f32 = 0.0;
            for idx in 0..cols {
                track_offsets[idx] = cursor;
                cursor += track_widths[idx] + col_gap;
            }
            return Self {
                cols,
                col_gap,
                uniform_col_w: track_widths[0],
                use_template: true,
                track_widths,
                track_offsets,
            };
        }
        let cols: usize = (parent_layout.get_grid_columns() as usize).max(1);
        let total_col_gaps: f32 = col_gap * (cols.saturating_sub(1) as f32);
        let uniform_col_w: f32 = ((inner_width - total_col_gaps) / (cols as f32)).max(0.0);
        Self {
            cols,
            col_gap,
            uniform_col_w,
            use_template: false,
            track_widths: [uniform_col_w; MAX_GRID_TEMPLATE_TRACKS],
            track_offsets: [0.0; MAX_GRID_TEMPLATE_TRACKS],
        }
    }

    /// Returns the active column count (`>= 1`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid track metrics.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of columns.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn col_count(&self) -> usize {
        self.get_cols()
    }

    /// Returns the horizontal offset of column `col` relative to the grid content origin.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid track metrics.
    /// - `usize` - Zero-based column index.
    ///
    /// # Returns
    ///
    /// - `f32` - Horizontal starting offset in logical pixels.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn col_offset(&self, col: usize) -> f32 {
        if self.get_use_template() {
            let clamped: usize = col.min(self.get_cols().saturating_sub(1));
            self.get_track_offsets()[clamped]
        } else {
            (col as f32) * (self.get_uniform_col_w() + self.get_col_gap())
        }
    }

    /// Returns the total width spanned by `span` adjacent columns starting at `col`, including internal column gaps.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Grid track metrics.
    /// - `usize` - Zero-based starting column index.
    /// - `usize` - Number of spanned columns (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `f32` - Combined spanned cell width in logical pixels.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn span_width(&self, col: usize, span: usize) -> f32 {
        let cols: usize = self.get_cols();
        let clamped_span: usize = span.clamp(1, cols.saturating_sub(col).max(1));
        if self.get_use_template() {
            let end_col: usize = (col + clamped_span).min(cols);
            let widths: [f32; MAX_GRID_TEMPLATE_TRACKS] = self.get_track_widths();
            let mut sum: f32 = 0.0;
            for &track_w in &widths[col..end_col] {
                sum += track_w;
            }
            sum + self.get_col_gap() * (clamped_span.saturating_sub(1) as f32)
        } else {
            self.get_uniform_col_w() * (clamped_span as f32)
                + self.get_col_gap() * (clamped_span.saturating_sub(1) as f32)
        }
    }
}
