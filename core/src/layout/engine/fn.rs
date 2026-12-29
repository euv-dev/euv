use super::*;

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
pub(crate) fn hit_test(tree: &SceneTree, point: Point) -> Option<NodeId> {
    let mut visited: usize = 0;
    hit_test_with_cache(tree, point, None, &mut visited)
}

/// Finds the topmost interactive scene node containing `point` using optional spatial `subtree_bounds` pruning.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree after layout.
/// - `Point` - Logical pointer coordinates in root space.
/// - `Option<&SplitLayoutCache>` - Optional synced layout cache providing `subtree_bounds` and `has_nonzero_z_child`.
/// - `&mut usize` - Output counter incremented once per inspected scene node.
///
/// # Returns
///
/// - `Option<NodeId>` - Topmost matching node handle, if any.
#[must_use]
pub(crate) fn hit_test_with_cache(
    tree: &SceneTree,
    point: Point,
    cache: Option<&SplitLayoutCache>,
    visited: &mut usize,
) -> Option<NodeId> {
    let active_cache: Option<&SplitLayoutCache> =
        cache.filter(|char_item: &&SplitLayoutCache| char_item.is_synced_with(tree));
    let registered: &[NodeId] = tree.portal_nodes();
    if !registered.is_empty() {
        let root: NodeId = tree.get_root();
        let portal_query: HitTestQuery<'_> = HitTestQuery {
            tree,
            point,
            in_portal_pass: true,
            active_cache,
        };
        let mut stack_portals: [PortalZItem; HIT_TEST_STACK_PORTAL_CAP] =
            [PortalZItem::default(); HIT_TEST_STACK_PORTAL_CAP];
        let mut stack_len: usize = 0;
        let mut overflowed: bool = false;
        for portal_id in registered.iter().copied() {
            if is_active_top_layer_portal(tree, root, portal_id)
                && let Some(node) = tree.get_node(portal_id)
            {
                let item: PortalZItem = PortalZItem {
                    z_index: node.style_ref().get_layout().get_z_index(),
                    node_id: portal_id,
                };
                if stack_len < HIT_TEST_STACK_PORTAL_CAP {
                    stack_portals[stack_len] = item;
                    stack_len += 1;
                } else {
                    overflowed = true;
                    break;
                }
            }
        }
        if overflowed {
            if let Some(hit) = hit_test_overflow_portals(portal_query, root, registered, visited) {
                return Some(hit);
            }
        } else if stack_len == 1 {
            if let Some(hit) = hit_test_subtree(
                portal_query,
                stack_portals[0].node_id,
                Point::new(0.0, 0.0),
                None,
                visited,
            ) {
                return Some(hit);
            }
        } else if stack_len == 2 {
            let need_swap: bool = if stack_portals[1].z_index > stack_portals[0].z_index {
                true
            } else if stack_portals[1].z_index < stack_portals[0].z_index {
                false
            } else {
                let (rb, ra): (usize, usize) =
                    tree_order_pair(tree, stack_portals[1].node_id, stack_portals[0].node_id);
                rb > ra
            };
            if need_swap {
                stack_portals.swap(0, 1);
            }
            for item in stack_portals[..2].iter().copied() {
                if let Some(hit) = hit_test_subtree(
                    portal_query,
                    item.node_id,
                    Point::new(0.0, 0.0),
                    None,
                    visited,
                ) {
                    return Some(hit);
                }
            }
        } else if stack_len > 2 {
            let strictly_desc: bool = stack_portals[..stack_len]
                .windows(2)
                .all(|pair: &[PortalZItem]| pair[0].z_index > pair[1].z_index);
            if !strictly_desc {
                stack_portals[..stack_len].sort_unstable_by(
                    |alpha_val: &PortalZItem, blue_val: &PortalZItem| {
                        blue_val.z_index.cmp(&alpha_val.z_index).then_with(|| {
                            let (rb, ra): (usize, usize) =
                                tree_order_pair(tree, blue_val.node_id, alpha_val.node_id);
                            rb.cmp(&ra)
                        })
                    },
                );
            }
            for item in stack_portals[..stack_len].iter().copied() {
                if let Some(hit) = hit_test_subtree(
                    portal_query,
                    item.node_id,
                    Point::new(0.0, 0.0),
                    None,
                    visited,
                ) {
                    return Some(hit);
                }
            }
        }
    }
    let root_query: HitTestQuery<'_> = HitTestQuery {
        tree,
        point,
        in_portal_pass: false,
        active_cache,
    };
    hit_test_subtree(
        root_query,
        tree.get_root(),
        Point::new(0.0, 0.0),
        None,
        visited,
    )
}

/// Fallback top-layer portal pass using thread-local reusable scratch storage when active portals exceed `HIT_TEST_STACK_PORTAL_CAP`.
///
/// # Arguments
///
/// - `HitTestQuery<'_>` - Immutable top-layer hit-test query context.
/// - `NodeId` - Scene root node handle.
/// - `&[NodeId]` - Registered portal and fixed node handles.
/// - `&mut usize` - Visited node counter.
///
/// # Returns
///
/// - `Option<NodeId>` - Topmost matching portal descendant, if any.
fn hit_test_overflow_portals(
    query: HitTestQuery<'_>,
    root: NodeId,
    registered: &[NodeId],
    visited: &mut usize,
) -> Option<NodeId> {
    let range_opt: Option<(usize, usize)> = HIT_TEST_SCRATCH
        .try_with(|cell: &RefCell<HitTestScratch>| {
            let Ok(mut scratch) = cell.try_borrow_mut() else {
                return None;
            };
            let base: usize = scratch.portals.len();
            for portal_id in registered.iter().copied() {
                if is_active_top_layer_portal(query.tree, root, portal_id)
                    && let Some(node) = query.tree.get_node(portal_id)
                {
                    scratch.portals.push(PortalZItem {
                        z_index: node.style_ref().get_layout().get_z_index(),
                        node_id: portal_id,
                    });
                }
            }
            let end: usize = scratch.portals.len();
            scratch.portals[base..end].sort_unstable_by(
                |alpha_val: &PortalZItem, blue_val: &PortalZItem| {
                    blue_val.z_index.cmp(&alpha_val.z_index).then_with(|| {
                        let (rb, ra): (usize, usize) = tree_order_pair_stack_only(
                            query.tree,
                            blue_val.node_id,
                            alpha_val.node_id,
                        );
                        rb.cmp(&ra)
                    })
                },
            );
            Some((base, end))
        })
        .ok()
        .flatten();
    let (base, end): (usize, usize) = range_opt?;
    let mut found: Option<NodeId> = None;
    for idx in base..end {
        let portal_id_opt: Option<NodeId> = HIT_TEST_SCRATCH
            .try_with(|cell: &RefCell<HitTestScratch>| {
                cell.try_borrow()
                    .ok()
                    .and_then(|source_val: Ref<'_, HitTestScratch>| {
                        source_val
                            .portals
                            .get(idx)
                            .map(|point_val: &PortalZItem| point_val.node_id)
                    })
            })
            .ok()
            .flatten();
        if let Some(portal_id) = portal_id_opt
            && let Some(hit) =
                hit_test_subtree(query, portal_id, Point::new(0.0, 0.0), None, visited)
        {
            found = Some(hit);
            break;
        }
    }
    let _truncated: bool = HIT_TEST_SCRATCH
        .try_with(|cell: &RefCell<HitTestScratch>| {
            if let Ok(mut scratch) = cell.try_borrow_mut() {
                scratch.portals.truncate(base);
            }
        })
        .is_ok();
    found
}

/// Checks in O(depth) whether `portal_id` is a visible, root-attached top-layer portal not nested inside another portal.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree.
/// - `NodeId` - Root scene node handle.
/// - `NodeId` - Candidate portal or `Position::Fixed` node handle.
///
/// # Returns
///
/// - `bool` - `true` when `portal_id` participates in the top-layer hit-test pass.
fn is_active_top_layer_portal(tree: &SceneTree, root: NodeId, portal_id: NodeId) -> bool {
    let Some(node) = tree.get_node(portal_id) else {
        return false;
    };
    let Style { layout, paint, .. } = node.style_ref();
    if layout.get_display() == Display::None
        || paint.get_pointer_events() == PointerEvents::None
        || paint.get_opacity() <= 0.001
    {
        return false;
    }
    let is_portal: bool =
        matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
    if !is_portal {
        return false;
    }
    if portal_id == root {
        return true;
    }
    let mut cursor: Option<NodeId> = node.parent_id();
    while let Some(pid) = cursor {
        let Some(pnode) = tree.get_node(pid) else {
            return false;
        };
        let Style {
            layout: playout,
            paint: ppaint,
            ..
        } = pnode.style_ref();
        if playout.get_display() == Display::None
            || ppaint.get_pointer_events() == PointerEvents::None
            || ppaint.get_opacity() <= 0.001
        {
            return false;
        }
        let parent_is_portal: bool = matches!(pnode.get_kind(), NodeKind::Portal)
            || playout.get_position() == Position::Fixed;
        if parent_is_portal {
            return false;
        }
        if pid == root {
            return true;
        }
        cursor = pnode.parent_id();
    }
    false
}

/// Computes an order-preserving `(rank_a, rank_b)` pair comparing tree preorder of `a` and `b` in O(depth) with zero heap allocation up to `HIT_TEST_STACK_PATH_CAP`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree.
/// - `NodeId` - First root-attached node handle.
/// - `NodeId` - Second root-attached node handle.
///
/// # Returns
///
/// - `(usize, usize)` - Comparable rank pair where `rank_a < rank_b` iff `a` precedes `b` in preorder.
fn tree_order_pair(tree: &SceneTree, target_node_id: NodeId, element_id: NodeId) -> (usize, usize) {
    if target_node_id == element_id {
        return (0, 0);
    }
    let mut path_a: [NodeId; HIT_TEST_STACK_PATH_CAP] =
        [NodeId::default(); HIT_TEST_STACK_PATH_CAP];
    let mut len_a: usize = 0;
    let mut cur_a: Option<NodeId> = Some(target_node_id);
    let mut overflow_a: bool = false;
    while let Some(id) = cur_a {
        if len_a < HIT_TEST_STACK_PATH_CAP {
            path_a[len_a] = id;
            len_a += 1;
        } else {
            overflow_a = true;
            break;
        }
        cur_a = tree.get_node(id).and_then(SceneNode::parent_id);
    }
    let mut path_b: [NodeId; HIT_TEST_STACK_PATH_CAP] =
        [NodeId::default(); HIT_TEST_STACK_PATH_CAP];
    let mut len_b: usize = 0;
    let mut cur_b: Option<NodeId> = Some(element_id);
    let mut overflow_b: bool = false;
    while let Some(id) = cur_b {
        if len_b < HIT_TEST_STACK_PATH_CAP {
            path_b[len_b] = id;
            len_b += 1;
        } else {
            overflow_b = true;
            break;
        }
        cur_b = tree.get_node(id).and_then(SceneNode::parent_id);
    }
    if !overflow_a && !overflow_b {
        path_a[..len_a].reverse();
        path_b[..len_b].reverse();
        return compare_root_paths(
            tree,
            &path_a[..len_a],
            &path_b[..len_b],
            target_node_id,
            element_id,
        );
    }
    HIT_TEST_SCRATCH
        .try_with(|cell: &RefCell<HitTestScratch>| {
            let Ok(mut scratch) = cell.try_borrow_mut() else {
                return (target_node_id.as_usize(), element_id.as_usize());
            };
            scratch.path_a.clear();
            let mut ca: Option<NodeId> = Some(target_node_id);
            while let Some(id) = ca {
                scratch.path_a.push(id);
                ca = tree.get_node(id).and_then(SceneNode::parent_id);
            }
            scratch.path_a.reverse();
            scratch.path_b.clear();
            let mut callback_fn: Option<NodeId> = Some(element_id);
            while let Some(id) = callback_fn {
                scratch.path_b.push(id);
                callback_fn = tree.get_node(id).and_then(SceneNode::parent_id);
            }
            scratch.path_b.reverse();
            let res: (usize, usize) = compare_root_paths(
                tree,
                &scratch.path_a,
                &scratch.path_b,
                target_node_id,
                element_id,
            );
            scratch.path_a.clear();
            scratch.path_b.clear();
            res
        })
        .unwrap_or((target_node_id.as_usize(), element_id.as_usize()))
}

/// Stack-only preorder comparison safe to invoke while `HIT_TEST_SCRATCH` is already mutably borrowed.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree.
/// - `NodeId` - First node handle.
/// - `NodeId` - Second node handle.
///
/// # Returns
///
/// - `(usize, usize)` - Comparable preorder rank pair.
fn tree_order_pair_stack_only(
    tree: &SceneTree,
    target_node_id: NodeId,
    element_id: NodeId,
) -> (usize, usize) {
    if target_node_id == element_id {
        return (0, 0);
    }
    let mut path_a: [NodeId; HIT_TEST_STACK_PATH_CAP] =
        [NodeId::default(); HIT_TEST_STACK_PATH_CAP];
    let mut len_a: usize = 0;
    let mut cur_a: Option<NodeId> = Some(target_node_id);
    while let Some(id) = cur_a {
        if len_a == HIT_TEST_STACK_PATH_CAP {
            return (target_node_id.as_usize(), element_id.as_usize());
        }
        path_a[len_a] = id;
        len_a += 1;
        cur_a = tree.get_node(id).and_then(SceneNode::parent_id);
    }
    let mut path_b: [NodeId; HIT_TEST_STACK_PATH_CAP] =
        [NodeId::default(); HIT_TEST_STACK_PATH_CAP];
    let mut len_b: usize = 0;
    let mut cur_b: Option<NodeId> = Some(element_id);
    while let Some(id) = cur_b {
        if len_b == HIT_TEST_STACK_PATH_CAP {
            return (target_node_id.as_usize(), element_id.as_usize());
        }
        path_b[len_b] = id;
        len_b += 1;
        cur_b = tree.get_node(id).and_then(SceneNode::parent_id);
    }
    path_a[..len_a].reverse();
    path_b[..len_b].reverse();
    compare_root_paths(
        tree,
        &path_a[..len_a],
        &path_b[..len_b],
        target_node_id,
        element_id,
    )
}

/// Compares two root-to-node ancestor slices at their lowest common ancestor to determine tree preorder.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree.
/// - `&[NodeId]` - Root-to-`a` ancestor path.
/// - `&[NodeId]` - Root-to-`b` ancestor path.
/// - `NodeId` - First node handle fallback.
/// - `NodeId` - Second node handle fallback.
///
/// # Returns
///
/// - `(usize, usize)` - Comparable rank pair where `rank_a < rank_b` iff `a` precedes `b`.
fn compare_root_paths(
    tree: &SceneTree,
    path_a: &[NodeId],
    path_b: &[NodeId],
    target_node_id: NodeId,
    element_id: NodeId,
) -> (usize, usize) {
    let min_len: usize = path_a.len().min(path_b.len());
    let mut diff_idx: usize = 0;
    while diff_idx < min_len && path_a[diff_idx] == path_b[diff_idx] {
        diff_idx += 1;
    }
    if diff_idx == min_len {
        return (path_a.len(), path_b.len());
    }
    if diff_idx == 0 {
        return (target_node_id.as_usize(), element_id.as_usize());
    }
    let lca: NodeId = path_a[diff_idx - 1];
    let branch_a: NodeId = path_a[diff_idx];
    let branch_b: NodeId = path_b[diff_idx];
    if tree.get_node(lca).is_some() {
        for child_id in tree.children_iter(lca) {
            if child_id == branch_a {
                return (0, 1);
            }
            if child_id == branch_b {
                return (1, 0);
            }
        }
    }
    (target_node_id.as_usize(), element_id.as_usize())
}

/// Computes screen-space node bounds after applying accumulated scroll offset and `Transform2D`.
///
/// # Arguments
///
/// - `Rect` - Node layout border-box bounds.
/// - `Point` - Accumulated ancestor scroll offset.
/// - `Transform2D` - Node paint transform.
///
/// # Returns
///
/// - `Rect` - Transformed and scroll-shifted bounds in root logical coordinates.
#[inline(always)]
pub(crate) fn shifted_node_bounds(
    raw_bounds: Rect,
    scroll_offset: Point,
    transform: Transform2D,
) -> Rect {
    let tx: f32 = transform.get_translate_x();
    let ty: f32 = transform.get_translate_y();
    let sx: f32 = transform.get_scale_x();
    let sy: f32 = transform.get_scale_y();
    if sx == 1.0 && sy == 1.0 {
        Rect::new(
            raw_bounds.get_x() - scroll_offset.get_x() + tx,
            raw_bounds.get_y() - scroll_offset.get_y() + ty,
            raw_bounds.get_width(),
            raw_bounds.get_height(),
        )
    } else {
        let scaled_w: f32 = raw_bounds.get_width() * sx;
        let scaled_h: f32 = raw_bounds.get_height() * sy;
        let scale_dx: f32 = (raw_bounds.get_width() - scaled_w) * 0.5;
        let scale_dy: f32 = (raw_bounds.get_height() - scaled_h) * 0.5;
        Rect::new(
            raw_bounds.get_x() - scroll_offset.get_x() + tx + scale_dx,
            raw_bounds.get_y() - scroll_offset.get_y() + ty + scale_dy,
            scaled_w,
            scaled_h,
        )
    }
}

/// Recursively hit-tests `node_id` in reverse paint order (topmost z-index first).
///
/// # Arguments
///
/// - `HitTestQuery<'_>` - Immutable hit-test query context.
/// - `NodeId` - Subtree root handle.
/// - `Point` - Accumulated scroll offset from ancestor scroll views.
/// - `Option<Rect>` - Active ancestor clip rectangle.
/// - `&mut usize` - Visited node counter.
///
/// # Returns
///
/// - `Option<NodeId>` - Deepest topmost hit node handle.
fn hit_test_subtree(
    query: HitTestQuery<'_>,
    node_id: NodeId,
    scroll_offset: Point,
    clip_rect: Option<Rect>,
    visited: &mut usize,
) -> Option<NodeId> {
    let node: &SceneNode = query.tree.get_node(node_id)?;
    hit_test_resolved(query, node_id, node, scroll_offset, clip_rect, visited)
}

/// Hit-tests an already-fetched `SceneNode` with inline leaf, spatial `subtree_bounds`, clipped-bounds, and single-child fast paths.
///
/// # Arguments
///
/// - `HitTestQuery<'_>` - Immutable hit-test query context.
/// - `NodeId` - Handle corresponding to `node`.
/// - `&SceneNode` - Live scene node reference.
/// - `Point` - Accumulated ancestor scroll offset.
/// - `Option<Rect>` - Active ancestor clip rectangle already verified to contain `point`.
/// - `&mut usize` - Visited node counter.
///
/// # Returns
///
/// - `Option<NodeId>` - Deepest topmost hit node handle.
#[inline(always)]
fn hit_test_resolved(
    query: HitTestQuery<'_>,
    node_id: NodeId,
    node: &SceneNode,
    scroll_offset: Point,
    clip_rect: Option<Rect>,
    visited: &mut usize,
) -> Option<NodeId> {
    *visited = visited.saturating_add(1);
    let Style { layout, paint, .. } = node.style_ref();
    if layout.get_display() == Display::None
        || paint.get_pointer_events() == PointerEvents::None
        || paint.get_opacity() <= 0.001
    {
        return None;
    }
    let is_portal: bool =
        matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
    if !query.in_portal_pass && is_portal {
        return None;
    }
    let transform: Transform2D = paint.get_transform();
    let raw_bounds: Rect = node.get_layout_box().get_bounds();
    let sticky_delta: Point = if layout.get_position() == Position::Sticky {
        compute_sticky_offset(query.tree, node_id, raw_bounds, layout)
    } else {
        Point::new(0.0, 0.0)
    };
    let effective_scroll: Point = Point::new(
        scroll_offset.get_x() - sticky_delta.get_x(),
        scroll_offset.get_y() - sticky_delta.get_y(),
    );
    let shifted_bounds: Rect = shifted_node_bounds(raw_bounds, effective_scroll, transform);
    let is_clipped: bool = matches!(layout.get_overflow(), Overflow::Hidden | Overflow::Scroll);
    let child_count: usize = query.tree.child_count(node_id);
    if child_count == 0 {
        return if shifted_bounds.contains(query.point) {
            Some(node_id)
        } else {
            None
        };
    }
    if is_clipped && !shifted_bounds.contains(query.point) {
        return None;
    }
    if !is_clipped && let Some(sb) = query.tree.subtree_bounds_for(node_id) {
        let shifted_sb: Rect = Rect::new(
            sb.get_x() - scroll_offset.get_x(),
            sb.get_y() - scroll_offset.get_y(),
            sb.get_width(),
            sb.get_height(),
        );
        if !shifted_sb.contains(query.point) {
            return None;
        }
    }
    let effective_clip: Option<Rect> = if is_clipped {
        match clip_rect {
            Some(parent_clip) => parent_clip.intersect(shifted_bounds),
            None => Some(shifted_bounds),
        }
    } else {
        clip_rect
    };
    if let Some(clip) = effective_clip
        && !clip.contains(query.point)
    {
        return None;
    }
    let node_scroll: Point = node.get_layout_box().get_scroll_offset();
    let child_scroll: Point = Point::new(
        effective_scroll.get_x() + node_scroll.get_x() - transform.get_translate_x(),
        effective_scroll.get_y() + node_scroll.get_y() - transform.get_translate_y(),
    );
    if child_count == 1 {
        if let Some(single_id) = query.tree.first_child(node_id)
            && let Some(single_node) = query.tree.get_node(single_id)
        {
            if !query.tree.has_children(single_id) {
                *visited = visited.saturating_add(1);
                let Style {
                    layout: c_layout,
                    paint: c_paint,
                    ..
                } = single_node.style_ref();
                let c_hidden: bool = c_layout.get_display() == Display::None
                    || c_paint.get_pointer_events() == PointerEvents::None
                    || c_paint.get_opacity() <= 0.001;
                let c_portal: bool = matches!(single_node.get_kind(), NodeKind::Portal)
                    || c_layout.get_position() == Position::Fixed;
                if !c_hidden && (query.in_portal_pass || !c_portal) {
                    let c_bounds: Rect = shifted_node_bounds(
                        single_node.get_layout_box().get_bounds(),
                        child_scroll,
                        c_paint.get_transform(),
                    );
                    if c_bounds.contains(query.point) {
                        return Some(single_id);
                    }
                }
            } else if let Some(hit) = hit_test_resolved(
                query,
                single_id,
                single_node,
                child_scroll,
                effective_clip,
                visited,
            ) {
                return Some(hit);
            }
        }
        return if shifted_bounds.contains(query.point) {
            Some(node_id)
        } else {
            None
        };
    }
    hit_test_multi_children(
        query,
        node_id,
        child_count,
        (raw_bounds, shifted_bounds, transform),
        child_scroll,
        effective_clip,
        visited,
    )
}

/// Hit-tests a container with two or more children using O(log N) `SpatialChildIndex` binary search, O(1) `HAS_NONZERO_Z_CHILD` reverse fast paths, and stack/scratch z-sorting.
///
/// # Arguments
///
/// - `HitTestQuery<'_>` - Immutable hit-test query context.
/// - `NodeId` - Parent container handle.
/// - `usize` - Number of direct children under `node_id`.
/// - `(Rect, Rect, Transform2D)` - Parent `(raw_bounds, shifted_bounds, transform)` tuple.
/// - `Point` - Accumulated child scroll offset.
/// - `Option<Rect>` - Effective clip rectangle already containing `point`.
/// - `&mut usize` - Visited node counter.
///
/// # Returns
///
/// - `Option<NodeId>` - Deepest topmost hit node handle.
fn hit_test_multi_children(
    query: HitTestQuery<'_>,
    node_id: NodeId,
    child_count: usize,
    parent_geom: (Rect, Rect, Transform2D),
    child_scroll: Point,
    effective_clip: Option<Rect>,
    visited: &mut usize,
) -> Option<NodeId> {
    let (raw_bounds, shifted_bounds, transform): (Rect, Rect, Transform2D) = parent_geom;
    let all_zero_z: bool = !query.tree.has_nonzero_z_child(node_id)
        || query
            .active_cache
            .and_then(|char_item: &SplitLayoutCache| char_item.has_nonzero_z_child(node_id))
            == Some(false);
    if all_zero_z {
        if transform.get_scale_x() == 1.0
            && transform.get_scale_y() == 1.0
            && let Some(spatial) = query.tree.spatial_child_index(node_id)
        {
            let local_q: f32 = if spatial.axis == SPATIAL_AXIS_Y {
                query.point.get_y() + child_scroll.get_y() - raw_bounds.get_y()
            } else {
                query.point.get_x() + child_scroll.get_x() - raw_bounds.get_x()
            };
            let upper: usize = spatial
                .starts
                .partition_point(|&start_coord: &f32| start_coord <= local_q);
            let mut idx: usize = upper;
            while idx > 0 {
                idx -= 1;
                if spatial.prefix_max_ends[idx] < local_q {
                    break;
                }
                let child_id: NodeId = spatial.child_ids[idx];
                if let Some(child_node) = query.tree.get_node(child_id)
                    && let Some(hit) = hit_test_resolved(
                        query,
                        child_id,
                        child_node,
                        child_scroll,
                        effective_clip,
                        visited,
                    )
                {
                    return Some(hit);
                }
            }
            return if shifted_bounds.contains(query.point) {
                Some(node_id)
            } else {
                None
            };
        }
        for child_id in query.tree.children_iter(node_id).rev() {
            if let Some(child_node) = query.tree.get_node(child_id)
                && let Some(hit) = hit_test_resolved(
                    query,
                    child_id,
                    child_node,
                    child_scroll,
                    effective_clip,
                    visited,
                )
            {
                return Some(hit);
            }
        }
        return if shifted_bounds.contains(query.point) {
            Some(node_id)
        } else {
            None
        };
    }
    if let Some(hit) = hit_test_z_sorted_children(
        query,
        node_id,
        child_count,
        child_scroll,
        effective_clip,
        visited,
    ) {
        return Some(hit);
    }
    if shifted_bounds.contains(query.point) {
        Some(node_id)
    } else {
        None
    }
}

/// Sorts all children by descending `(z_index, order)` using stack storage up to `HIT_TEST_STACK_Z_CAP` and reusable scratch beyond.
///
/// # Arguments
///
/// - `HitTestQuery<'_>` - Immutable hit-test query context.
/// - `NodeId` - Parent container handle.
/// - `usize` - Number of direct children under `node_id`.
/// - `Point` - Accumulated child scroll offset.
/// - `Option<Rect>` - Effective clip rectangle.
/// - `&mut usize` - Visited node counter.
///
/// # Returns
///
/// - `Option<NodeId>` - Topmost child hit, if any.
fn hit_test_z_sorted_children(
    query: HitTestQuery<'_>,
    node_id: NodeId,
    child_count: usize,
    child_scroll: Point,
    effective_clip: Option<Rect>,
    visited: &mut usize,
) -> Option<NodeId> {
    if child_count <= HIT_TEST_STACK_Z_CAP {
        let mut stack_items: [ZItem; HIT_TEST_STACK_Z_CAP] =
            [ZItem::default(); HIT_TEST_STACK_Z_CAP];
        let mut stack_len: usize = 0;
        let mut non_decreasing_z: bool = true;
        let mut prev_z: i32 = i32::MIN;
        for (order, cid) in query.tree.children_iter(node_id).enumerate() {
            if let Some(child_node) = query.tree.get_node(cid) {
                let z_idx: i32 = child_node.style_ref().layout_ref().effective_z_index();
                if z_idx < prev_z {
                    non_decreasing_z = false;
                }
                prev_z = z_idx;
                stack_items[stack_len] = ZItem {
                    z_index: z_idx,
                    order,
                    node_id: cid,
                };
                stack_len += 1;
            }
        }
        if non_decreasing_z {
            for item in stack_items[..stack_len].iter().rev().copied() {
                if let Some(hit) =
                    hit_test_subtree(query, item.node_id, child_scroll, effective_clip, visited)
                {
                    return Some(hit);
                }
            }
            return None;
        }
        stack_items[..stack_len].sort_unstable_by(|alpha_val: &ZItem, blue_val: &ZItem| {
            blue_val
                .z_index
                .cmp(&alpha_val.z_index)
                .then_with(|| blue_val.order.cmp(&alpha_val.order))
        });
        for item in stack_items[..stack_len].iter().copied() {
            if let Some(hit) =
                hit_test_subtree(query, item.node_id, child_scroll, effective_clip, visited)
            {
                return Some(hit);
            }
        }
        return None;
    }
    hit_test_z_sorted_scratch(query, node_id, child_scroll, effective_clip, visited)
}

/// Recursion-safe overflow z-sorting via the thread-local reusable flat stack `HIT_TEST_SCRATCH::z_items`.
///
/// # Arguments
///
/// - `HitTestQuery<'_>` - Immutable hit-test query context.
/// - `NodeId` - Parent container handle whose children will be sorted.
/// - `Point` - Accumulated child scroll offset.
/// - `Option<Rect>` - Effective clip rectangle.
/// - `&mut usize` - Visited node counter.
///
/// # Returns
///
/// - `Option<NodeId>` - Topmost child hit, if any.
fn hit_test_z_sorted_scratch(
    query: HitTestQuery<'_>,
    node_id: NodeId,
    child_scroll: Point,
    effective_clip: Option<Rect>,
    visited: &mut usize,
) -> Option<NodeId> {
    let range_opt: Option<(usize, usize)> = HIT_TEST_SCRATCH
        .try_with(|cell: &RefCell<HitTestScratch>| {
            let Ok(mut scratch) = cell.try_borrow_mut() else {
                return None;
            };
            let base: usize = scratch.z_items.len();
            let mut non_decreasing_z: bool = true;
            let mut prev_z: i32 = i32::MIN;
            for (order, cid) in query.tree.children_iter(node_id).enumerate() {
                if let Some(child_node) = query.tree.get_node(cid) {
                    let pos_z: i32 = child_node.style_ref().layout_ref().effective_z_index();
                    if pos_z < prev_z {
                        non_decreasing_z = false;
                    }
                    prev_z = pos_z;
                    scratch.z_items.push(ZItem {
                        z_index: pos_z,
                        order,
                        node_id: cid,
                    });
                }
            }
            let end: usize = scratch.z_items.len();
            if non_decreasing_z {
                scratch.z_items[base..end].reverse();
            } else {
                scratch.z_items[base..end].sort_unstable_by(
                    |alpha_val: &ZItem, blue_val: &ZItem| {
                        blue_val
                            .z_index
                            .cmp(&alpha_val.z_index)
                            .then_with(|| blue_val.order.cmp(&alpha_val.order))
                    },
                );
            }
            Some((base, end))
        })
        .ok()
        .flatten();
    let (base, end): (usize, usize) = range_opt?;
    let mut found: Option<NodeId> = None;
    for idx in base..end {
        let child_id_opt: Option<NodeId> = HIT_TEST_SCRATCH
            .try_with(|cell: &RefCell<HitTestScratch>| {
                cell.try_borrow()
                    .ok()
                    .and_then(|source_val: Ref<'_, HitTestScratch>| {
                        source_val
                            .z_items
                            .get(idx)
                            .map(|coord_z: &ZItem| coord_z.node_id)
                    })
            })
            .ok()
            .flatten();
        if let Some(child_id) = child_id_opt
            && let Some(hit) =
                hit_test_subtree(query, child_id, child_scroll, effective_clip, visited)
        {
            found = Some(hit);
            break;
        }
    }
    let _truncated: bool = HIT_TEST_SCRATCH
        .try_with(|cell: &RefCell<HitTestScratch>| {
            if let Ok(mut scratch) = cell.try_borrow_mut() {
                scratch.z_items.truncate(base);
            }
        })
        .is_ok();
    found
}

/// Returns `true` when two layout rectangles match within subpixel tolerance (`0.001` logical pixels).
///
/// # Arguments
///
/// - `Rect` - First rectangle.
/// - `Rect` - Second rectangle.
///
/// # Returns
///
/// - `bool` - Whether position and dimensions match within `0.001` logical pixels.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn layout_rect_approx_eq(first: Rect, second: Rect) -> bool {
    (first.get_x() - second.get_x()).abs() <= 0.001
        && (first.get_y() - second.get_y()).abs() <= 0.001
        && (first.get_width() - second.get_width()).abs() <= 0.001
        && (first.get_height() - second.get_height()).abs() <= 0.001
}

/// Returns `true` when two layout sizes match within subpixel tolerance (`0.001` logical pixels).
///
/// # Arguments
///
/// - `Size` - First size.
/// - `Size` - Second size.
///
/// # Returns
///
/// - `bool` - Whether width and height match within `0.001` logical pixels.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn layout_size_approx_eq(first: Size, second: Size) -> bool {
    (first.get_width() - second.get_width()).abs() <= 0.001
        && (first.get_height() - second.get_height()).abs() <= 0.001
}

/// Returns `true` when `length` depends on the root viewport dimensions (`vw` or `vh`).
///
/// # Arguments
///
/// - `Length` - Length value to classify.
///
/// # Returns
///
/// - `bool` - `true` when `length` is `Length::ViewportWidth` or `Length::ViewportHeight`.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn layout_is_viewport_length(length: Length) -> bool {
    matches!(length, Length::ViewportWidth(_) | Length::ViewportHeight(_))
}

/// Sanitizes an arbitrary finite or non-finite layout scalar into a non-negative finite value bounded by `LAYOUT_MAX_DIMENSION`.
///
/// # Arguments
///
/// - `f32` - Candidate scalar value.
/// - `f32` - Fallback value when `value` is `NaN` or infinite.
///
/// # Returns
///
/// - `f32` - Finite non-negative value within `[0.0, LAYOUT_MAX_DIMENSION]`.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn sanitize_non_negative_finite(value: f32, fallback: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, LAYOUT_MAX_DIMENSION)
    } else {
        fallback
    }
}

/// Sanitizes an incoming logical viewport size so `NaN`, `Inf`, and negative dimensions never poison layout passes.
///
/// # Arguments
///
/// - `Size` - Incoming logical viewport size from host or caller.
///
/// # Returns
///
/// - `Size` - Finite non-negative logical viewport bounded by `LAYOUT_MAX_DIMENSION`.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn sanitize_layout_viewport(viewport: Size) -> Size {
    Size::new(
        sanitize_non_negative_finite(viewport.get_width(), 0.0),
        sanitize_non_negative_finite(viewport.get_height(), 0.0),
    )
}

/// Sanitizes an incoming display scale factor into a safe positive finite multiplier.
///
/// # Arguments
///
/// - `f32` - Incoming display scale factor.
///
/// # Returns
///
/// - `f32` - Finite display scale factor clamped to `[LAYOUT_MIN_SCALE, LAYOUT_MAX_SCALE]`, or `1.0` when invalid.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn sanitize_layout_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale.clamp(LAYOUT_MIN_SCALE, LAYOUT_MAX_SCALE)
    } else {
        1.0
    }
}

/// Resolves outer sizing, min/max clamping, aspect ratio, chrome insets, and inner available space for one node.
///
/// # Arguments
///
/// - `LayoutStyle` - Node layout style.
/// - `f32` - Border width in logical pixels.
/// - `AvailableSpace` - Incoming parent available space and origin.
///
/// # Returns
///
/// - `ResolvedNodeConstraints` - Unified resolved constraints shared by serial and parallel solvers.
#[must_use]
pub(crate) fn resolve_node_constraints(
    layout_style: LayoutStyle,
    border_w: f32,
    space: AvailableSpace,
) -> ResolvedNodeConstraints {
    let w_len: Length = layout_style.get_width();
    let h_len: Length = layout_style.get_height();
    let min_w_len: Length = layout_style.get_min_width();
    let max_w_len: Length = layout_style.get_max_width();
    let min_h_len: Length = layout_style.get_min_height();
    let max_h_len: Length = layout_style.get_max_height();
    let mut own_deps: u8 = LAYOUT_DEP_NONE;
    if matches!(w_len, Length::Percent(_))
        || matches!(min_w_len, Length::Percent(_))
        || matches!(max_w_len, Length::Percent(_))
    {
        own_deps |= LAYOUT_DEP_AVAIL_W;
    }
    if matches!(h_len, Length::Percent(_))
        || matches!(min_h_len, Length::Percent(_))
        || matches!(max_h_len, Length::Percent(_))
    {
        own_deps |= LAYOUT_DEP_AVAIL_H;
    }
    if layout_is_viewport_length(w_len)
        || layout_is_viewport_length(h_len)
        || layout_is_viewport_length(min_w_len)
        || layout_is_viewport_length(max_w_len)
        || layout_is_viewport_length(min_h_len)
        || layout_is_viewport_length(max_h_len)
    {
        own_deps |= LAYOUT_DEP_VIEWPORT;
    }
    let safe_border_w: f32 = sanitize_non_negative_finite(border_w, 0.0);
    let padding: Edges = layout_style.get_padding();
    let pad_left: f32 = sanitize_non_negative_finite(padding.get_left(), 0.0);
    let pad_right: f32 = sanitize_non_negative_finite(padding.get_right(), 0.0);
    let pad_top: f32 = sanitize_non_negative_finite(padding.get_top(), 0.0);
    let pad_bottom: f32 = sanitize_non_negative_finite(padding.get_bottom(), 0.0);
    let chrome_h: f32 = (pad_left + pad_right + safe_border_w * 2.0).min(LAYOUT_MAX_DIMENSION);
    let chrome_v: f32 = (pad_top + pad_bottom + safe_border_w * 2.0).min(LAYOUT_MAX_DIMENSION);
    let safe_space_w: f32 = sanitize_non_negative_finite(space.get_width(), 0.0);
    let safe_space_h: f32 = sanitize_non_negative_finite(space.get_height(), 0.0);
    let safe_viewport: Size = sanitize_layout_viewport(space.get_viewport());
    let explicit_w: Option<f32> = w_len
        .resolve(safe_space_w, safe_viewport)
        .filter(|val: &f32| val.is_finite())
        .map(|val: f32| val.clamp(0.0, LAYOUT_MAX_DIMENSION));
    let explicit_h: Option<f32> = h_len
        .resolve(safe_space_h, safe_viewport)
        .filter(|val: &f32| val.is_finite())
        .map(|val: f32| val.clamp(0.0, LAYOUT_MAX_DIMENSION));
    let mut resolved_w: Option<f32> = explicit_w;
    let mut resolved_h: Option<f32> = explicit_h;
    let stretched_w: bool = resolved_w.is_none() && space.get_stretch_width();
    let stretched_h: bool = resolved_h.is_none() && space.get_stretch_height();
    if stretched_w {
        resolved_w = Some(safe_space_w);
        own_deps |= LAYOUT_DEP_AVAIL_W;
    }
    if stretched_h {
        resolved_h = Some(safe_space_h);
        own_deps |= LAYOUT_DEP_AVAIL_H;
    }
    let min_w: f32 = min_w_len
        .resolve(safe_space_w, safe_viewport)
        .map_or(0.0, |val: f32| sanitize_non_negative_finite(val, 0.0));
    let min_h: f32 = min_h_len
        .resolve(safe_space_h, safe_viewport)
        .map_or(0.0, |val: f32| sanitize_non_negative_finite(val, 0.0));
    let max_w: f32 = max_w_len
        .resolve(safe_space_w, safe_viewport)
        .filter(|val: &f32| val.is_finite())
        .map_or(f32::INFINITY, |val: f32| {
            val.clamp(0.0, LAYOUT_MAX_DIMENSION)
        })
        .max(min_w);
    let max_h: f32 = max_h_len
        .resolve(safe_space_h, safe_viewport)
        .filter(|val: &f32| val.is_finite())
        .map_or(f32::INFINITY, |val: f32| {
            val.clamp(0.0, LAYOUT_MAX_DIMENSION)
        })
        .max(min_h);
    if let Some(ratio) = layout_style.aspect_ratio_value()
        && ratio.is_finite()
        && ratio > 0.0
    {
        if let Some(width_val) = resolved_w
            && resolved_h.is_none()
        {
            let derived_h: f32 = width_val.clamp(min_w, max_w) / ratio;
            if derived_h.is_finite() {
                resolved_h = Some(derived_h.clamp(0.0, LAYOUT_MAX_DIMENSION));
            }
        } else if let Some(height_val) = resolved_h
            && resolved_w.is_none()
        {
            let derived_w: f32 = height_val.clamp(min_h, max_h) * ratio;
            if derived_w.is_finite() {
                resolved_w = Some(derived_w.clamp(0.0, LAYOUT_MAX_DIMENSION));
            }
        }
    }
    let avail_w_outer: f32 = resolved_w.unwrap_or(safe_space_w).clamp(min_w, max_w);
    let avail_h_outer: f32 = resolved_h.unwrap_or(safe_space_h).clamp(min_h, max_h);
    let inner_avail_w: f32 = (avail_w_outer - chrome_h).max(0.0);
    let inner_avail_h: f32 = (avail_h_outer - chrome_v).max(0.0);
    let safe_origin_x: f32 = if space.get_origin_x().is_finite() {
        space.get_origin_x()
    } else {
        0.0
    };
    let safe_origin_y: f32 = if space.get_origin_y().is_finite() {
        space.get_origin_y()
    } else {
        0.0
    };
    let content_origin_x: f32 = safe_origin_x + pad_left + safe_border_w;
    let content_origin_y: f32 = safe_origin_y + pad_top + safe_border_w;
    ResolvedNodeConstraints {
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
    }
}

/// Computes whether a flex container has a definite main-axis extent for `zero_basis` fast-path eligibility.
///
/// # Arguments
///
/// - `ContainerFrame` - Enclosing flex container frame.
/// - `bool` - `true` for horizontal (`Row`/`RowReverse`) containers.
///
/// # Returns
///
/// - `bool` - `true` when the container's main axis is definite enough to skip probing zero-basis grow items.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn flex_container_has_definite_main(frame: ContainerFrame, is_row: bool) -> bool {
    if is_row {
        frame.get_definite_width() || frame.get_parent_layout().get_flex_grow() > 0.0
    } else {
        frame.get_definite_height()
    }
}

/// Precomputes Pass-1 flex item flags, grow/shrink factors, zero-basis shortcut, and dependency bits shared by serial and parallel solvers.
///
/// # Arguments
///
/// - `LayoutStyle` - Child layout style.
/// - `bool` - `true` when the child is a `NodeKind::Text` node.
/// - `TextStyle` - Child typography style.
/// - `(bool, bool, bool, f32, f32, Size)` - Axis bundle `(is_row, wrap_enabled, has_definite_main, main_avail, cross_avail, viewport)`.
///
/// # Returns
///
/// - `(u16, f32, f32, PreparedFlexItemMeta, u8)` - Tuple `(flags, flex_grow, flex_shrink, meta, pass1_deps)`.
#[must_use]
pub(crate) fn prepare_flex_item_meta(
    child_layout: LayoutStyle,
    is_text_node: bool,
    child_text: TextStyle,
    axis_ctx: (bool, bool, bool, f32, f32, Size),
) -> (u16, f32, f32, PreparedFlexItemMeta, u8) {
    let (is_row, wrap_enabled, has_definite_main, main_avail, cross_avail, viewport): (
        bool,
        bool,
        bool,
        f32,
        f32,
        Size,
    ) = axis_ctx;
    let width_len: Length = child_layout.get_width();
    let height_len: Length = child_layout.get_height();
    let basis_len: Length = child_layout.get_flex_basis();
    let has_px_main: bool = matches!(
        if is_row { width_len } else { height_len },
        Length::Number(_)
    );
    let min_main_len: Length = if is_row {
        child_layout.get_min_width()
    } else {
        child_layout.get_min_height()
    };
    let max_main_len: Length = if is_row {
        child_layout.get_max_width()
    } else {
        child_layout.get_max_height()
    };
    let mut deps: u8 = LAYOUT_DEP_NONE;
    if matches!(min_main_len, Length::Percent(_))
        || matches!(max_main_len, Length::Percent(_))
        || matches!(basis_len, Length::Percent(_))
    {
        deps |= if is_row {
            LAYOUT_DEP_AVAIL_W
        } else {
            LAYOUT_DEP_AVAIL_H
        };
    }
    if layout_is_viewport_length(min_main_len)
        || layout_is_viewport_length(max_main_len)
        || layout_is_viewport_length(basis_len)
    {
        deps |= LAYOUT_DEP_VIEWPORT;
    }
    let explicit_min_main: Option<f32> = min_main_len.resolve(main_avail, viewport);
    let explicit_max_main: Option<f32> = max_main_len.resolve(main_avail, viewport);
    let ignore_pct_basis: bool =
        !is_row && !has_definite_main && matches!(basis_len, Length::Percent(_));
    let explicit_basis_main: Option<f32> = if ignore_pct_basis {
        None
    } else {
        basis_len.resolve(main_avail, viewport)
    };
    let is_unwrapped_clip_text: bool =
        is_text_node && child_text.get_overflow() == TextOverflow::Clip;
    let grow: f32 = child_layout.get_flex_grow();
    let shrink: f32 = child_layout.get_flex_shrink().max(0.0);
    let width_auto: bool = width_len == Length::Auto;
    let height_auto: bool = height_len == Length::Auto;
    let mut flags: u16 = 0;
    if width_auto {
        flags |= FLEX_ITEM_WIDTH_AUTO;
    }
    if height_auto {
        flags |= FLEX_ITEM_HEIGHT_AUTO;
    }
    if width_len == Length::FitContent {
        flags |= FLEX_ITEM_WIDTH_FIT_CONTENT;
    }
    if height_len == Length::FitContent {
        flags |= FLEX_ITEM_HEIGHT_FIT_CONTENT;
    }
    if matches!(width_len, Length::Percent(_))
        || matches!(child_layout.get_min_width(), Length::Percent(_))
        || matches!(child_layout.get_max_width(), Length::Percent(_))
    {
        flags |= FLEX_ITEM_WIDTH_PERCENT;
    }
    if matches!(height_len, Length::Percent(_))
        || matches!(child_layout.get_min_height(), Length::Percent(_))
        || matches!(child_layout.get_max_height(), Length::Percent(_))
    {
        flags |= FLEX_ITEM_HEIGHT_PERCENT;
    }
    let mut zero_basis_size: Option<Size> = None;
    if let Some(basis_raw) = explicit_basis_main {
        let mut clamped_basis: f32 = basis_raw.max(explicit_min_main.unwrap_or(0.0));
        if let Some(max_bound) = explicit_max_main {
            clamped_basis = clamped_basis.min(max_bound);
        }
        if is_row {
            if matches!(height_len, Length::Percent(_)) {
                deps |= LAYOUT_DEP_AVAIL_H;
            }
            if layout_is_viewport_length(height_len) {
                deps |= LAYOUT_DEP_VIEWPORT;
            }
            if let Some(resolved_h) = height_len.resolve(cross_avail, viewport) {
                let min_h: f32 = child_layout
                    .get_min_height()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(0.0);
                let max_h: f32 = child_layout
                    .get_max_height()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(f32::INFINITY)
                    .max(min_h);
                zero_basis_size = Some(Size::new(clamped_basis, resolved_h.clamp(min_h, max_h)));
            } else if grow > 0.0 && has_definite_main {
                zero_basis_size = Some(Size::new(clamped_basis, 0.0));
            }
        } else {
            if matches!(width_len, Length::Percent(_)) {
                deps |= LAYOUT_DEP_AVAIL_W;
            }
            if layout_is_viewport_length(width_len) {
                deps |= LAYOUT_DEP_VIEWPORT;
            }
            if let Some(resolved_w) = width_len.resolve(cross_avail, viewport) {
                let min_w: f32 = child_layout
                    .get_min_width()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(0.0);
                let max_w: f32 = child_layout
                    .get_max_width()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(f32::INFINITY)
                    .max(min_w);
                zero_basis_size = Some(Size::new(resolved_w.clamp(min_w, max_w), clamped_basis));
            } else if grow > 0.0 && has_definite_main {
                zero_basis_size = Some(Size::new(0.0, clamped_basis));
            }
        }
    } else {
        let zero_basis: bool = !wrap_enabled
            && has_definite_main
            && grow > 0.0
            && if is_row { width_auto } else { height_auto };
        if zero_basis {
            if is_row {
                if matches!(height_len, Length::Percent(_)) {
                    deps |= LAYOUT_DEP_AVAIL_H;
                }
                if layout_is_viewport_length(height_len) {
                    deps |= LAYOUT_DEP_VIEWPORT;
                }
                let min_h: f32 = child_layout
                    .get_min_height()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(0.0);
                let max_h: f32 = child_layout
                    .get_max_height()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(f32::INFINITY)
                    .max(min_h);
                let height_val: f32 = height_len
                    .resolve(cross_avail, viewport)
                    .map(|val: f32| val.clamp(min_h, max_h))
                    .unwrap_or(0.0);
                zero_basis_size = Some(Size::new(0.0, height_val));
            } else {
                if matches!(width_len, Length::Percent(_)) {
                    deps |= LAYOUT_DEP_AVAIL_W;
                }
                if layout_is_viewport_length(width_len) {
                    deps |= LAYOUT_DEP_VIEWPORT;
                }
                let min_w: f32 = child_layout
                    .get_min_width()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(0.0);
                let max_w: f32 = child_layout
                    .get_max_width()
                    .resolve(cross_avail, viewport)
                    .unwrap_or(f32::INFINITY)
                    .max(min_w);
                let width_val: f32 = width_len
                    .resolve(cross_avail, viewport)
                    .map(|val: f32| val.clamp(min_w, max_w))
                    .unwrap_or(0.0);
                zero_basis_size = Some(Size::new(width_val, 0.0));
            }
        }
    }
    (
        flags,
        grow,
        shrink,
        PreparedFlexItemMeta {
            zero_basis_size,
            explicit_basis_main,
            explicit_min_main,
            explicit_max_main,
            is_unwrapped_clip_text,
            has_px_main,
        },
        deps,
    )
}

/// Computes the CSS §4.5/§9.7 minimum main-axis clamp floor for one flex item.
///
/// # Arguments
///
/// - `PreparedFlexItemMeta` - Precomputed item sizing metadata.
/// - `Overflow` - Child overflow clipping behavior.
/// - `bool` - `true` for horizontal flex lines.
/// - `Size` - Measured item size after basis overrides.
///
/// # Returns
///
/// - `f32` - Resolved main-axis minimum size floor in logical pixels.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn resolve_flex_item_min_main(
    meta: PreparedFlexItemMeta,
    overflow: Overflow,
    is_row: bool,
    child_size: Size,
) -> f32 {
    if let Some(explicit_min) = meta.explicit_min_main {
        explicit_min.max(0.0)
    } else if overflow == Overflow::Scroll || (overflow == Overflow::Hidden && !meta.has_px_main) {
        0.0
    } else if is_row {
        if meta.is_unwrapped_clip_text {
            child_size.get_width()
        } else {
            0.0
        }
    } else {
        child_size.get_height()
    }
}

/// Computes the effective main-axis available extent and dependency bits for one flex line, matching both serial and parallel solvers.
///
/// # Arguments
///
/// - `ContainerFrame` - Enclosing flex container constraints.
/// - `bool` - `true` for horizontal flex lines.
/// - `bool` - `true` when flex wrapping is enabled.
/// - `f32` - Aggregate `flex_grow` sum on the container.
/// - `f32` - Inner available main-axis extent.
///
/// # Returns
///
/// - `(f32, u8)` - Tuple `(effective_main_avail, line_dep_bits)`.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn resolve_flex_effective_main_avail(
    frame: ContainerFrame,
    is_row: bool,
    wrap_enabled: bool,
    total_grow: f32,
    main_avail: f32,
) -> (f32, u8) {
    let parent_layout: LayoutStyle = frame.get_parent_layout();
    let mut line_deps: u8 = LAYOUT_DEP_NONE;
    let has_definite_or_grow: bool =
        frame.get_definite_width() || (total_grow > 0.0 && parent_layout.get_flex_grow() > 0.0);
    let effective_main_avail: f32 = if is_row {
        if has_definite_or_grow || wrap_enabled {
            if total_grow > 0.0 {
                line_deps |= LAYOUT_DEP_AVAIL_W;
            }
            main_avail
        } else {
            let min_w_len: Length = parent_layout.get_min_width();
            if matches!(min_w_len, Length::Percent(_)) || layout_is_viewport_length(min_w_len) {
                line_deps |= LAYOUT_DEP_VIEWPORT;
            }
            frame.get_min_inner_size().get_width()
        }
    } else if frame.get_definite_height() {
        if total_grow > 0.0 {
            line_deps |= LAYOUT_DEP_AVAIL_H;
        }
        main_avail
    } else {
        let min_h_len: Length = parent_layout.get_min_height();
        if matches!(min_h_len, Length::Percent(_)) || layout_is_viewport_length(min_h_len) {
            line_deps |= LAYOUT_DEP_VIEWPORT;
        }
        frame.get_min_inner_size().get_height()
    };
    (effective_main_avail, line_deps)
}

/// Mixes a 64-bit word into an FNV-1a layout fingerprint state.
///
/// # Arguments
///
/// - `u64` - Current FNV-1a hash state.
/// - `u64` - Next 64-bit word to mix.
///
/// # Returns
///
/// - `u64` - Updated FNV-1a hash state.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
fn mix_layout_sig_word(state: u64, word: u64) -> u64 {
    (state ^ word).wrapping_mul(0x0100_0000_01b3)
}

/// Encodes a `Length` value into a deterministic 64-bit fingerprint word.
///
/// # Arguments
///
/// - `Length` - CSS length dimension to encode.
///
/// # Returns
///
/// - `u64` - Deterministic discriminant + IEEE-754 bit encoding.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
fn encode_layout_length_sig(len: Length) -> u64 {
    match len {
        Length::Auto => 1,
        Length::FitContent => 2,
        Length::Number(val) => (3u64 << 32) | (val.to_bits() as u64),
        Length::Percent(val) => (4u64 << 32) | (val.to_bits() as u64),
        Length::ViewportWidth(val) => (5u64 << 32) | (val.to_bits() as u64),
        Length::ViewportHeight(val) => (6u64 << 32) | (val.to_bits() as u64),
        Length::Fraction(val) => (7u64 << 32) | (val.to_bits() as u64),
    }
}

/// Encodes an `Option<f32>` offset into a deterministic 64-bit fingerprint word.
///
/// # Arguments
///
/// - `Option<f32>` - Optional offset coordinate.
///
/// # Returns
///
/// - `u64` - Deterministic presence bit + IEEE-754 bit encoding.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
fn encode_opt_f32_sig(opt: Option<f32>) -> u64 {
    match opt {
        Some(val) => (1u64 << 32) | (val.to_bits() as u64),
        None => 0,
    }
}

/// Computes a fast deterministic 64-bit fingerprint of a node's parent-facing `LayoutStyle` properties for O(dirty + depth) boundary validation.
///
/// # Arguments
///
/// - `&LayoutStyle` - Node layout style.
///
/// # Returns
///
/// - `u64` - 64-bit fingerprint covering display, position, flex props, margins, dimensions, min/max, overflow, and z-index.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline)]
pub(crate) fn parent_facing_layout_sig(layout: &LayoutStyle) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let disp_tag: u64 = match layout.get_display() {
        Display::Flex => 1,
        Display::Grid => 2,
        Display::Block => 3,
        Display::None => 4,
    };
    let pos_tag: u64 = match layout.get_position() {
        Position::Relative => 1,
        Position::Absolute => 2,
        Position::Fixed => 3,
        Position::Sticky => 4,
    };
    let ov_tag: u64 = match layout.get_overflow() {
        Overflow::Visible => 1,
        Overflow::Hidden => 2,
        Overflow::Scroll => 3,
    };
    let align_tag: u64 = match layout.get_align_self() {
        AlignSelf::Auto => 1,
        AlignSelf::Stretch => 2,
        AlignSelf::Start => 3,
        AlignSelf::Center => 4,
        AlignSelf::End => 5,
        AlignSelf::Baseline => 6,
    };
    h = mix_layout_sig_word(
        h,
        (disp_tag << 24) | (pos_tag << 16) | (ov_tag << 8) | align_tag,
    );
    h = mix_layout_sig_word(
        h,
        ((layout.get_grid_col_span() as u64) << 16) | (layout.get_grid_template_id() as u64),
    );
    h = mix_layout_sig_word(h, layout.get_z_index() as u32 as u64);
    h = mix_layout_sig_word(
        h,
        ((layout.get_flex_grow().to_bits() as u64) << 32)
            | (layout.get_flex_shrink().to_bits() as u64),
    );
    h = mix_layout_sig_word(h, encode_layout_length_sig(layout.get_flex_basis()));
    h = mix_layout_sig_word(h, encode_layout_length_sig(layout.get_width()));
    h = mix_layout_sig_word(h, encode_layout_length_sig(layout.get_height()));
    h = mix_layout_sig_word(h, encode_layout_length_sig(layout.get_min_width()));
    h = mix_layout_sig_word(h, encode_layout_length_sig(layout.get_max_width()));
    h = mix_layout_sig_word(h, encode_layout_length_sig(layout.get_min_height()));
    h = mix_layout_sig_word(h, encode_layout_length_sig(layout.get_max_height()));
    let margin: Edges = layout.get_margin();
    h = mix_layout_sig_word(
        h,
        ((margin.get_top().to_bits() as u64) << 32) | (margin.get_right().to_bits() as u64),
    );
    h = mix_layout_sig_word(
        h,
        ((margin.get_bottom().to_bits() as u64) << 32) | (margin.get_left().to_bits() as u64),
    );
    h = mix_layout_sig_word(h, encode_opt_f32_sig(layout.top_offset()));
    h = mix_layout_sig_word(h, encode_opt_f32_sig(layout.right_offset()));
    h = mix_layout_sig_word(h, encode_opt_f32_sig(layout.bottom_offset()));
    mix_layout_sig_word(h, encode_opt_f32_sig(layout.left_offset()))
}

/// Builds the Pass-1 `ComputeSize` probe `AvailableSpace` for a flex item, applying definite cross-axis stretch on single-line containers so nested flex trees stay O(depth).
///
/// # Arguments
///
/// - `ContainerFrame` - Enclosing flex container constraints and origin.
/// - `bool` - `true` for horizontal (`Row`/`RowReverse`) flex lines.
/// - `bool` - `true` when `FlexWrap::Wrap` is enabled.
/// - `AlignSelf` - Child `align-self` setting.
/// - `u16` - Packed `FLEX_ITEM_*` constraint flags.
/// - `Edges` - Child outer margin insets.
///
/// # Returns
///
/// - `(AvailableSpace, u8)` - Probe constraint space and any cross-axis dependency bits introduced by definite stretch.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn build_flex_pass1_probe_space(
    frame: ContainerFrame,
    is_row: bool,
    wrap_enabled: bool,
    align_self: AlignSelf,
    flags: u16,
    margin: Edges,
) -> (AvailableSpace, u8) {
    let parent_align: AlignItems = frame.get_parent_layout().get_align_items();
    let align: AlignItems = resolve_align_self(align_self, parent_align);
    let inner_avail: Size = frame.get_inner_avail();
    let content_origin: Point = frame.get_content_origin();
    let stretch_w: bool = !wrap_enabled
        && !is_row
        && frame.get_definite_width()
        && align == AlignItems::Stretch
        && (flags & FLEX_ITEM_WIDTH_AUTO) != 0;
    let stretch_h: bool = !wrap_enabled
        && is_row
        && frame.get_definite_height()
        && align == AlignItems::Stretch
        && (flags & FLEX_ITEM_HEIGHT_AUTO) != 0;
    let subtract_margin_w: bool =
        stretch_w || (flags & (FLEX_ITEM_WIDTH_AUTO | FLEX_ITEM_WIDTH_FIT_CONTENT)) != 0;
    let probe_w: f32 = if subtract_margin_w {
        (inner_avail.get_width() - margin.horizontal()).max(0.0)
    } else {
        inner_avail.get_width()
    };
    let probe_h: f32 = if stretch_h {
        (inner_avail.get_height() - margin.vertical()).max(0.0)
    } else {
        inner_avail.get_height()
    };
    let mut deps: u8 = LAYOUT_DEP_NONE;
    if stretch_w {
        deps |= LAYOUT_DEP_AVAIL_W;
    }
    if stretch_h {
        deps |= LAYOUT_DEP_AVAIL_H;
    }
    let space: AvailableSpace = AvailableSpace::new(
        probe_w,
        probe_h,
        frame.get_viewport(),
        content_origin.get_x(),
        content_origin.get_y(),
    )
    .with_stretch(stretch_w, stretch_h);
    (space, deps)
}

/// Builds the Pass-2 cross-axis re-probe `AvailableSpace` after main-axis grow/shrink, preserving single-line definite cross-axis stretch.
///
/// # Arguments
///
/// - `FlexLineContext` - Shared flex line context.
/// - `Size` - Current post-grow/shrink item dimensions.
/// - `AlignSelf` - Child `align-self` setting.
/// - `u16` - Packed `FLEX_ITEM_*` constraint flags.
/// - `Edges` - Child outer margin insets.
///
/// # Returns
///
/// - `(AvailableSpace, u8)` - Re-probe constraint space and any cross-axis dependency bits introduced by definite stretch.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn build_flex_pass2_reprobe_space(
    ctx: FlexLineContext,
    item_size: Size,
    align_self: AlignSelf,
    flags: u16,
    margin: Edges,
) -> (AvailableSpace, u8) {
    let frame: ContainerFrame = ctx.get_frame();
    let is_row: bool = ctx.get_is_row();
    let wrap_enabled: bool = ctx.get_wrap_enabled();
    let line_count: usize = ctx.get_line_count();
    let cross_avail: f32 = ctx.get_cross_avail();
    let content_origin: Point = frame.get_content_origin();
    let parent_align: AlignItems = frame.get_parent_layout().get_align_items();
    let align: AlignItems = resolve_align_self(align_self, parent_align);
    let stretched_definite_cross: bool = !wrap_enabled
        && line_count == 1
        && align == AlignItems::Stretch
        && if is_row {
            frame.get_definite_height()
        } else {
            frame.get_definite_width()
        };
    let stretch_pw: bool = (is_row
        && (flags & (FLEX_ITEM_WIDTH_AUTO | FLEX_ITEM_WIDTH_FIT_CONTENT)) != 0)
        || (!is_row && stretched_definite_cross);
    let stretch_ph: bool = (!is_row
        && (flags & (FLEX_ITEM_HEIGHT_AUTO | FLEX_ITEM_HEIGHT_FIT_CONTENT)) != 0)
        || (is_row && stretched_definite_cross);
    let probe_w: f32 = if !stretch_pw && (flags & FLEX_ITEM_WIDTH_PERCENT) != 0 {
        frame.get_inner_avail().get_width()
    } else if is_row {
        item_size.get_width()
    } else {
        (cross_avail - margin.horizontal()).max(0.0)
    };
    let probe_h: f32 = if !stretch_ph && (flags & FLEX_ITEM_HEIGHT_PERCENT) != 0 {
        frame.get_inner_avail().get_height()
    } else if is_row {
        if stretched_definite_cross {
            (cross_avail - margin.vertical()).max(0.0)
        } else {
            cross_avail
        }
    } else {
        item_size.get_height()
    };
    let mut deps: u8 = LAYOUT_DEP_NONE;
    if !is_row && stretched_definite_cross {
        deps |= LAYOUT_DEP_AVAIL_W;
    }
    if is_row && stretched_definite_cross {
        deps |= LAYOUT_DEP_AVAIL_H;
    }
    let space: AvailableSpace = AvailableSpace::new(
        probe_w,
        probe_h,
        frame.get_viewport(),
        content_origin.get_x(),
        content_origin.get_y(),
    )
    .with_stretch(stretch_pw, stretch_ph);
    (space, deps)
}

/// Resolves an item's effective `AlignItems` from its `AlignSelf` override and parent container `AlignItems`.
///
/// # Arguments
///
/// - `AlignSelf` - Per-item self-alignment override.
/// - `AlignItems` - Parent container default cross-axis alignment.
///
/// # Returns
///
/// - `AlignItems` - Effective cross-axis alignment for the item.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn resolve_align_self(align_self: AlignSelf, parent_align: AlignItems) -> AlignItems {
    match align_self {
        AlignSelf::Auto => parent_align,
        AlignSelf::Stretch => AlignItems::Stretch,
        AlignSelf::Start => AlignItems::Start,
        AlignSelf::Center => AlignItems::Center,
        AlignSelf::End => AlignItems::End,
        AlignSelf::Baseline => AlignItems::Baseline,
    }
}

/// Estimates a node's first typographic baseline distance from its top border edge in logical pixels.
///
/// # Arguments
///
/// - `&TextStyle` - Node text style providing font size and line-height multiplier.
/// - `f32` - Top inner padding in logical pixels.
/// - `f32` - Border-box height of the item in logical pixels.
/// - `bool` - `true` for text-bearing leaf nodes (`Text` or `Input`).
///
/// # Returns
///
/// - `f32` - Distance from the top edge of the item to its first text baseline.
#[must_use]
#[cfg_attr(not(target_arch = "wasm32"), inline(always))]
pub(crate) fn estimate_baseline_from_text_style(
    text_style: &TextStyle,
    padding_top: f32,
    item_height: f32,
    is_text_like: bool,
) -> f32 {
    if !is_text_like {
        return item_height.max(0.0);
    }
    let font_size: f32 = text_style.get_font_size().max(1.0);
    let line_height: f32 = (font_size * text_style.get_line_height()).max(font_size);
    let half_leading: f32 = (line_height - font_size) * 0.5;
    (padding_top.max(0.0) + half_leading + font_size * 0.80).clamp(0.0, item_height.max(0.0))
}

/// Computes the zero-relayout logical `(dx, dy)` offset pinning a `Position::Sticky` node against its nearest scroll ancestor within its containing block.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree holding layout boxes and scroll offsets.
/// - `NodeId` - Sticky node handle.
/// - `Rect` - Sticky node's natural layout bounds in layout coordinates.
/// - `&LayoutStyle` - Sticky node's layout style containing optional `top`/`bottom`/`left`/`right` thresholds.
///
/// # Returns
///
/// - `Point` - Logical sticky translation delta `(dx, dy)` applied at paint and hit-test time.
#[must_use]
pub(crate) fn compute_sticky_offset(
    tree: &SceneTree,
    node_id: NodeId,
    raw_bounds: Rect,
    layout: &LayoutStyle,
) -> Point {
    let topology: &[NodeTopology] = tree.get_topology().as_slice();
    let meta: &[NodeMeta] = tree.get_meta().as_slice();
    let cur_idx: usize = node_id.as_usize();
    let Some(cur_topo) = topology.get(cur_idx) else {
        return Point::new(0.0, 0.0);
    };
    let parent_raw: u32 = cur_topo.get_parent();
    if parent_raw == NODE_INDEX_NONE {
        return Point::new(0.0, 0.0);
    }
    let Some(parent_meta) = meta.get(parent_raw as usize) else {
        return Point::new(0.0, 0.0);
    };
    let parent_id: NodeId = NodeId::new(parent_raw, parent_meta.get_generation());
    let Some(parent_node) = tree.get_node(parent_id) else {
        return Point::new(0.0, 0.0);
    };
    let container_bounds: Rect = parent_node.get_layout_box().get_content_bounds();
    let mut scroll_anc_idx: u32 = parent_raw;
    let mut scroll_rect_opt: Option<(Rect, Point)> = None;
    let mut hop_count: usize = 0;
    while scroll_anc_idx != NODE_INDEX_NONE {
        hop_count += 1;
        if hop_count > 64 {
            break;
        }
        let Some(anc_meta) = meta.get(scroll_anc_idx as usize) else {
            break;
        };
        let anc_id: NodeId = NodeId::new(scroll_anc_idx, anc_meta.get_generation());
        let Some(anc_node) = tree.get_node(anc_id) else {
            break;
        };
        let anc_scroll: Point = anc_node.get_layout_box().get_scroll_offset();
        let is_scroller: bool = anc_node.style_ref().layout_ref().get_overflow()
            == Overflow::Scroll
            || matches!(anc_node.get_kind(), NodeKind::ScrollView)
            || anc_scroll.get_x().abs() > 0.001
            || anc_scroll.get_y().abs() > 0.001;
        if is_scroller {
            scroll_rect_opt = Some((anc_node.get_layout_box().get_content_bounds(), anc_scroll));
            break;
        }
        scroll_anc_idx = topology
            .get(scroll_anc_idx as usize)
            .map_or(NODE_INDEX_NONE, NodeTopology::get_parent);
    }
    let Some((scroll_view, scroll_offset)) = scroll_rect_opt else {
        return Point::new(0.0, 0.0);
    };
    let mut dx: f32 = 0.0;
    let mut dy: f32 = 0.0;
    if let Some(top_inset) = layout.top_offset() {
        let min_y: f32 = raw_bounds.get_y();
        let max_y: f32 = (container_bounds.bottom() - raw_bounds.get_height()).max(min_y);
        let desired_y: f32 =
            (scroll_view.get_y() + scroll_offset.get_y() + top_inset).clamp(min_y, max_y);
        dy = (desired_y - min_y).max(0.0);
    } else if let Some(bottom_inset) = layout.bottom_offset() {
        let max_y: f32 = raw_bounds.get_y();
        let min_y: f32 = container_bounds.get_y().min(max_y);
        let desired_y: f32 =
            (scroll_view.bottom() + scroll_offset.get_y() - bottom_inset - raw_bounds.get_height())
                .clamp(min_y, max_y);
        dy = (desired_y - max_y).min(0.0);
    }
    if let Some(left_inset) = layout.left_offset() {
        let min_x: f32 = raw_bounds.get_x();
        let max_x: f32 = (container_bounds.right() - raw_bounds.get_width()).max(min_x);
        let desired_x: f32 =
            (scroll_view.get_x() + scroll_offset.get_x() + left_inset).clamp(min_x, max_x);
        dx = (desired_x - min_x).max(0.0);
    } else if let Some(right_inset) = layout.right_offset() {
        let max_x: f32 = raw_bounds.get_x();
        let min_x: f32 = container_bounds.get_x().min(max_x);
        let desired_x: f32 =
            (scroll_view.right() + scroll_offset.get_x() - right_inset - raw_bounds.get_width())
                .clamp(min_x, max_x);
        dx = (desired_x - max_x).min(0.0);
    }
    Point::new(dx, dy)
}
