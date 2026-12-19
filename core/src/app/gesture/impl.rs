use super::*;

/// Default idle state for `GestureArena`.
impl Default for GestureArena {
    /// Constructs an idle `GestureArena` with empty pointer tracking tables.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle gesture arbitration state machine.
    fn default() -> Self {
        Self {
            active: ActiveGesture::Idle,
            primary_pointer_id: None,
            primary_device: PointerDevice::Mouse,
            origin: Point::default(),
            last_pos: Point::default(),
            origin_hit: None,
            origin_scroll_anchor: None,
            pressed_target: None,
            direct_drag_target: None,
            overlay_barrier: None,
            suppress_click: false,
            arrested_fling: false,
            route_swipe_allowed: false,
            started_ms: 0,
            wheel_isolation_secs: 0.0,
            pointer_idle_secs: SmallPointerMap::new(),
            pending_focus_active: false,
            pending_focus_target: None,
            pending_focus_pos: Point::default(),
            pending_focus_is_input: false,
        }
    }
}

/// Core arbitration, priority-tier barrier resolution, and stale-contact hygiene for `GestureArena`.
impl GestureArena {
    /// Returns the primary pointer identifier currently arbitrated, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Active primary pointer identifier.
    #[must_use]
    pub(crate) fn primary_pointer(&self) -> Option<u64> {
        let Self {
            primary_pointer_id, ..
        } = self;
        *primary_pointer_id
    }

    /// Returns the initial leaf hit node captured at `PointerDown`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Origin hit target node.
    #[must_use]
    pub(crate) fn origin_hit_node(&self) -> Option<NodeId> {
        let Self { origin_hit, .. } = self;
        *origin_hit
    }

    /// Returns the stable ancestor scroll container or isolation barrier captured at `PointerDown`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Enclosing scroll container or barrier handle.
    #[must_use]
    pub(crate) fn origin_scroll_anchor_node(&self) -> Option<NodeId> {
        let Self {
            origin_scroll_anchor,
            ..
        } = self;
        *origin_scroll_anchor
    }

    /// Returns the eligible direct-drag target captured at `PointerDown`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Direct drag target node handle.
    #[must_use]
    pub(crate) fn direct_drag_node(&self) -> Option<NodeId> {
        let Self {
            direct_drag_target, ..
        } = self;
        *direct_drag_target
    }

    /// Returns the interactive node marked pressed at `PointerDown`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Pressed interactive node handle.
    #[must_use]
    pub(crate) fn pressed_node(&self) -> Option<NodeId> {
        let Self { pressed_target, .. } = self;
        *pressed_target
    }

    /// Returns the Tier 0 `Portal` or `Position::Fixed` barrier enclosing `origin_hit`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Enclosing overlay barrier node handle.
    #[must_use]
    pub(crate) fn overlay_barrier_node(&self) -> Option<NodeId> {
        let Self {
            overlay_barrier, ..
        } = self;
        *overlay_barrier
    }

    /// Returns the scene node currently owning the active gesture when applicable.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Owning scene node handle for node-bound gestures.
    #[must_use]
    pub(crate) fn active_owner_node(&self) -> Option<NodeId> {
        match self.get_active() {
            ActiveGesture::VerticalScroll(id)
            | ActiveGesture::HorizontalScroll(id)
            | ActiveGesture::DirectDrag(id)
            | ActiveGesture::ScrollbarDrag(id)
            | ActiveGesture::TextSelection(id) => Some(id),
            ActiveGesture::Idle
            | ActiveGesture::Pending
            | ActiveGesture::RouteSwipe
            | ActiveGesture::Pinch => None,
        }
    }

    /// Resets the current gesture sequence back to `ActiveGesture::Idle` while preserving wheel cooldown state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    pub(crate) fn reset_sequence(&mut self) {
        self.set_active(ActiveGesture::Idle);
        self.set_primary_pointer_id(None);
        self.set_primary_device(PointerDevice::Mouse);
        self.set_origin(Point::default());
        self.set_last_pos(Point::default());
        self.set_origin_hit(None);
        self.set_origin_scroll_anchor(None);
        self.set_pressed_target(None);
        self.set_direct_drag_target(None);
        self.set_overlay_barrier(None);
        self.set_suppress_click(false);
        self.set_arrested_fling(false);
        self.set_route_swipe_allowed(false);
        self.set_started_ms(0);
        self.cancel_pending_focus();
    }

    /// Resets all gesture sequence state, pointer idle timers, and wheel isolation cooldowns.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    pub(crate) fn reset_all(&mut self) {
        self.reset_sequence();
        self.set_wheel_isolation_secs(0.0);
        self.get_mut_pointer_idle_secs().clear();
    }

    /// Enters `ActiveGesture::Pending` for a new primary contact at `pos`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    /// - `u64` - Primary pointer identifier.
    /// - `PointerDevice` - Input device class.
    /// - `Point` - Starting logical coordinates.
    /// - `u64` - Monotonic runtime timestamp in milliseconds.
    /// - `bool` - Whether this contact arrested an active inertial fling.
    pub(crate) fn begin_primary(
        &mut self,
        pointer_id: u64,
        device: PointerDevice,
        pos: Point,
        started_ms: u64,
        arrested_fling: bool,
    ) {
        self.set_active(ActiveGesture::Pending);
        self.set_primary_pointer_id(Some(pointer_id));
        self.set_primary_device(device);
        self.set_origin(pos);
        self.set_last_pos(pos);
        self.set_origin_hit(None);
        self.set_origin_scroll_anchor(None);
        self.set_pressed_target(None);
        self.set_direct_drag_target(None);
        self.set_overlay_barrier(None);
        self.set_suppress_click(arrested_fling);
        self.set_arrested_fling(arrested_fling);
        self.set_route_swipe_allowed(false);
        self.set_started_ms(started_ms);
        self.set_wheel_isolation_secs(0.0);
        self.cancel_pending_focus();
        let _: Option<f32> = self.get_mut_pointer_idle_secs().insert(pointer_id, 0.0);
    }

    /// Attaches scene-resolved targets discovered during `PointerDown` hit testing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    /// - `Option<NodeId>` - Leaf hit node under the pointer.
    /// - `Option<NodeId>` - Nearest enclosing scroll container or scroll-isolation barrier anchor.
    /// - `Option<NodeId>` - Pressed interactive target node.
    /// - `Option<NodeId>` - Eligible direct-drag control node.
    /// - `Option<NodeId>` - Tier 0 enclosing `Portal` or `Position::Fixed` barrier.
    /// - `bool` - Whether route swipe is allowed if no horizontal scroll ancestor claims the drag.
    pub(crate) fn bind_targets(
        &mut self,
        origin_hit: Option<NodeId>,
        origin_scroll_anchor: Option<NodeId>,
        pressed_target: Option<NodeId>,
        direct_drag_target: Option<NodeId>,
        overlay_barrier: Option<NodeId>,
        route_swipe_allowed: bool,
    ) {
        self.set_origin_hit(origin_hit);
        self.set_origin_scroll_anchor(origin_scroll_anchor);
        self.set_pressed_target(pressed_target);
        self.set_direct_drag_target(direct_drag_target);
        self.set_overlay_barrier(overlay_barrier);
        self.set_route_swipe_allowed(route_swipe_allowed);
    }

    /// Assigns exclusive gesture ownership to `winner`, optionally locking out click emission.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    /// - `ActiveGesture` - Winning exclusive gesture state.
    /// - `bool` - When `true`, forces `suppress_click` to remain raised for the rest of the sequence.
    pub(crate) fn claim(&mut self, winner: ActiveGesture, suppress_click: bool) {
        self.set_active(winner);
        if suppress_click {
            self.set_suppress_click(true);
            self.cancel_pending_focus();
        }
    }

    /// Queues a Tier 3 deferred focus transition awaiting clean tap release without stealing focus during scroll.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    /// - `Option<NodeId>` - Target focusable node (`None` blurs on clean tap).
    /// - `Point` - Logical press coordinates.
    /// - `bool` - Whether `target` is an enabled editable `NodeKind::Input`.
    pub(crate) fn set_pending_focus(&mut self, target: Option<NodeId>, pos: Point, is_input: bool) {
        self.set_pending_focus_active(true);
        self.set_pending_focus_target(target);
        self.set_pending_focus_pos(pos);
        self.set_pending_focus_is_input(is_input);
    }

    /// Cancels any queued Tier 3 deferred focus transition when a higher-priority scroll, swipe, pinch, or cancel wins.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    pub(crate) fn cancel_pending_focus(&mut self) {
        self.set_pending_focus_active(false);
        self.set_pending_focus_target(None);
        self.set_pending_focus_pos(Point::default());
        self.set_pending_focus_is_input(false);
    }

    /// Consumes and returns the queued Tier 3 deferred focus transition `(target, down_pos, is_input)`, if still active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    ///
    /// # Returns
    ///
    /// - `Option<(Option<NodeId>, Point, bool)>` - Queued deferred focus payload if not cancelled by a higher-priority gesture.
    #[must_use]
    pub(crate) fn take_pending_focus(&mut self) -> Option<(Option<NodeId>, Point, bool)> {
        if !self.get_pending_focus_active() {
            return None;
        }
        let target: Option<NodeId> = {
            let Self {
                pending_focus_target,
                ..
            } = self;
            *pending_focus_target
        };
        let pos: Point = self.get_pending_focus_pos();
        let is_input: bool = self.get_pending_focus_is_input();
        self.cancel_pending_focus();
        Some((target, pos, is_input))
    }

    /// Marks `pointer_id` as freshly active to prevent stale-contact pruning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    /// - `u64` - Active pointer identifier.
    pub(crate) fn record_pointer_activity(&mut self, pointer_id: u64) {
        let _: Option<f32> = self.get_mut_pointer_idle_secs().insert(pointer_id, 0.0);
    }

    /// Removes `pointer_id` from per-pointer idle tracking on release or cancel.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    /// - `u64` - Released or cancelled pointer identifier.
    pub(crate) fn remove_pointer(&mut self, pointer_id: u64) {
        let _: Option<f32> = self.get_mut_pointer_idle_secs().remove(&pointer_id);
    }

    /// Advances wheel isolation decay and per-pointer idle timers by `dt_secs`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    /// - `f32` - Elapsed frame timestep in seconds.
    pub(crate) fn tick_timers(&mut self, dt_secs: f32) {
        let step: f32 = dt_secs.max(0.0);
        let cur_wheel: f32 = self.get_wheel_isolation_secs();
        if cur_wheel > 0.0 {
            self.set_wheel_isolation_secs((cur_wheel - step).max(0.0));
        }
        for idle in self.get_mut_pointer_idle_secs().values_mut() {
            *idle = (*idle + step).min(60.0);
        }
    }

    /// Returns `true` when `pointer_id` has exceeded the stale-contact inactivity threshold.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    /// - `u64` - Pointer identifier to check.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the pointer has been inactive past `GESTURE_STALE_POINTER_TIMEOUT_SECS`.
    #[must_use]
    pub(crate) fn is_pointer_stale(&self, pointer_id: u64) -> bool {
        self.get_pointer_idle_secs()
            .get(&pointer_id)
            .copied()
            .unwrap_or(0.0)
            >= GESTURE_STALE_POINTER_TIMEOUT_SECS
    }

    /// Activates the brief wheel/trackpad scroll-burst hover isolation cooldown.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable gesture arena.
    pub(crate) fn mark_wheel_scroll_burst(&mut self) {
        self.set_wheel_isolation_secs(GESTURE_WHEEL_ISOLATION_SECS);
        self.cancel_pending_focus();
    }

    /// Finds the nearest Tier 0 `Portal` or `Position::Fixed` barrier enclosing `start`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Option<NodeId>` - Leaf node handle.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Enclosing overlay barrier node, if any.
    #[must_use]
    pub(crate) fn find_overlay_barrier(tree: &SceneTree, start: Option<NodeId>) -> Option<NodeId> {
        let mut cursor: Option<NodeId> = start;
        while let Some(aid) = cursor {
            let Some(node) = tree.get_node(aid) else {
                break;
            };
            let is_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                || node.style_ref().layout_ref().get_position() == Position::Fixed;
            if is_barrier {
                return Some(aid);
            }
            cursor = node.parent_id();
        }
        None
    }

    /// Finds the nearest enclosing scroll container or scroll-isolation barrier starting at `start`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Option<NodeId>` - Leaf node handle captured at `PointerDown`.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Stable scroll container or barrier anchor handle, if any.
    #[must_use]
    pub(crate) fn find_scroll_anchor(tree: &SceneTree, start: Option<NodeId>) -> Option<NodeId> {
        let mut cursor: Option<NodeId> = start;
        while let Some(aid) = cursor {
            let Some(node) = tree.get_node(aid) else {
                break;
            };
            if node.style_ref().layout_ref().get_overflow() == Overflow::Scroll
                || is_overlay_scroll_barrier(node)
                || node.style_ref().paint_ref().get_stop_scroll_propagation()
            {
                return Some(aid);
            }
            cursor = node.parent_id();
        }
        None
    }

    /// Returns `true` when `node` equals `barrier` or descends from `barrier`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate node handle.
    /// - `NodeId` - Active Tier 0 overlay barrier handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `node` stays inside `barrier`.
    #[must_use]
    fn node_within_barrier(tree: &SceneTree, node: NodeId, barrier: NodeId) -> bool {
        let mut cursor: Option<NodeId> = Some(node);
        while let Some(aid) = cursor {
            if aid == barrier {
                return true;
            }
            cursor = tree.get_node(aid).and_then(SceneNode::parent_id);
        }
        false
    }

    /// Returns `true` when `cand` is visible and stays inside any live Tier 0 overlay barrier.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Live retained scene tree.
    /// - `NodeId` - Candidate starting node for scroll resolution.
    /// - `Option<NodeId>` - Active live overlay barrier node, if any.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `cand` can validly seed scroll lookup.
    #[must_use]
    fn is_valid_scroll_start(tree: &SceneTree, cand: NodeId, live_barrier: Option<NodeId>) -> bool {
        tree.is_node_visible(cand)
            && live_barrier
                .is_none_or(|barrier: NodeId| Self::node_within_barrier(tree, cand, barrier))
    }

    /// Resolves a live, visible starting node for scroll-winner lookup even when the original leaf `origin_hit` was replaced mid-gesture.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    /// - `&SceneTree` - Live retained scene tree.
    /// - `Point` - Current logical pointer coordinates.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Live starting node within any active Tier 0 overlay barrier, if available.
    #[must_use]
    pub(crate) fn resolve_live_scroll_start(
        &self,
        tree: &SceneTree,
        current_pos: Point,
    ) -> Option<NodeId> {
        let live_barrier: Option<NodeId> = self
            .overlay_barrier_node()
            .filter(|id: &NodeId| tree.is_node_visible(*id));
        if let Some(hit_id) = self.origin_hit_node()
            && Self::is_valid_scroll_start(tree, hit_id, live_barrier)
        {
            return Some(hit_id);
        }
        if let Some(anchor_id) = self.origin_scroll_anchor_node()
            && Self::is_valid_scroll_start(tree, anchor_id, live_barrier)
        {
            return Some(anchor_id);
        }
        match self.get_active() {
            ActiveGesture::VerticalScroll(scroll_id)
            | ActiveGesture::HorizontalScroll(scroll_id)
                if Self::is_valid_scroll_start(tree, scroll_id, live_barrier) =>
            {
                return Some(scroll_id);
            }
            _ => {}
        }
        if let Some(origin_probe) = hit_test(tree, self.get_origin())
            && Self::is_valid_scroll_start(tree, origin_probe, live_barrier)
        {
            return Some(origin_probe);
        }
        if let Some(current_probe) = hit_test(tree, current_pos)
            && Self::is_valid_scroll_start(tree, current_probe, live_barrier)
        {
            return Some(current_probe);
        }
        live_barrier
    }

    /// Evaluates touch motion from `origin` to `pos` using axis-locked slop and hysteresis to determine the exclusive gesture winner.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    /// - `&SceneTree` - Live retained scene tree.
    /// - `Point` - Current logical touch coordinates.
    ///
    /// # Returns
    ///
    /// - `GestureResolution` - Whether the contact stays `Pending`, yields an exclusive winner, or cancels tap/click.
    #[must_use]
    pub(crate) fn resolve_touch_move(&self, tree: &SceneTree, pos: Point) -> GestureResolution {
        if self.get_active() != ActiveGesture::Pending {
            return GestureResolution::StillPending;
        }
        let origin: Point = self.get_origin();
        let total_dx: f32 = pos.get_x() - origin.get_x();
        let total_dy: f32 = pos.get_y() - origin.get_y();
        let total_dist: f32 = total_dx.hypot(total_dy);
        if total_dist <= GESTURE_TOUCH_SLOP_DP {
            return GestureResolution::StillPending;
        }
        let abs_x: f32 = total_dx.abs();
        let abs_y: f32 = total_dy.abs();
        let vertical_dom: bool = abs_y >= abs_x * GESTURE_AXIS_HYSTERESIS_RATIO;
        let horizontal_dom: bool = abs_x >= abs_y * GESTURE_AXIS_HYSTERESIS_RATIO;
        if !vertical_dom && !horizontal_dom && total_dist < GESTURE_DIAGONAL_RESOLVE_DP {
            return GestureResolution::StillPending;
        }
        let scroll_start: Option<NodeId> = self.resolve_live_scroll_start(tree, pos);
        let is_vertical: bool = vertical_dom || (!horizontal_dom && abs_y >= abs_x);
        if is_vertical {
            match Self::find_vertical_scroll_winner(tree, scroll_start, total_dy) {
                Some(scroll_id) => GestureResolution::Won(ActiveGesture::VerticalScroll(scroll_id)),
                None => GestureResolution::CancelPending,
            }
        } else {
            match Self::find_horizontal_scroll_winner(tree, scroll_start, total_dx) {
                Some(scroll_id) => {
                    GestureResolution::Won(ActiveGesture::HorizontalScroll(scroll_id))
                }
                None if self.get_route_swipe_allowed() => {
                    GestureResolution::Won(ActiveGesture::RouteSwipe)
                }
                None => GestureResolution::CancelPending,
            }
        }
    }

    /// Evaluates one candidate descendant node along the requested scroll axis without heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Live retained scene tree.
    /// - `NodeId` - Candidate descendant node handle.
    /// - `f32` - Normalized scroll delta along the target axis.
    /// - `bool` - `true` for vertical (`Y`) axis, `false` for horizontal (`X`) axis.
    /// - `&mut Option<NodeId>` - Running fallback record of the first overflowing scroll box.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - `None` when invisible or blocked (skip subtree), `Some(true)` on immediate scroll win, or `Some(false)` to inspect children.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn probe_axis_scroll_descendant(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_delta: f32,
        vertical: bool,
        descendant_overflowing_box: &mut Option<NodeId>,
    ) -> Option<bool> {
        if !tree.is_node_visible(node_id) {
            return None;
        }
        let node: &SceneNode = tree.get_node(node_id)?;
        if node.style_ref().paint_ref().get_pointer_events() == PointerEvents::None
            || is_overlay_scroll_barrier(node)
        {
            return None;
        }
        let metrics: ScrollAxisMetrics = node_scroll_metrics(node);
        if metrics.get_is_scroll_box() {
            let (cur_val, max_val): (f32, f32) = if vertical {
                (metrics.get_cur_y(), metrics.get_max_y())
            } else {
                (metrics.get_cur_x(), metrics.get_max_x())
            };
            if max_val > SCROLL_OVERFLOW_EPS && descendant_overflowing_box.is_none() {
                *descendant_overflowing_box = Some(node_id);
            }
            if axis_can_scroll(cur_val, max_val, scroll_delta) {
                return Some(true);
            }
        }
        Some(false)
    }

    /// Shared axis-parameterized scroll-winner resolver unifying vertical and horizontal ancestor/descendant search.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Live retained scene tree.
    /// - `Option<NodeId>` - Starting hit node handle.
    /// - `f32` - Finger displacement along the target axis.
    /// - `bool` - `true` for vertical (`Y`) axis, `false` for horizontal (`X`) axis.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Winning scroll container handle along the requested axis.
    #[must_use]
    fn find_axis_scroll_winner(
        tree: &SceneTree,
        start: Option<NodeId>,
        finger_delta: f32,
        vertical: bool,
    ) -> Option<NodeId> {
        let scroll_delta: f32 = -finger_delta;
        let mut first_scroll_box: Option<NodeId> = None;
        let mut first_overflowing_box: Option<NodeId> = None;
        let mut cursor: Option<NodeId> = start;
        while let Some(aid) = cursor {
            let Some(node) = tree.get_node(aid) else {
                break;
            };
            let metrics: ScrollAxisMetrics = node_scroll_metrics(node);
            let (cur_val, max_val): (f32, f32) = if vertical {
                (metrics.get_cur_y(), metrics.get_max_y())
            } else {
                (metrics.get_cur_x(), metrics.get_max_x())
            };
            if metrics.get_is_scroll_box() {
                if max_val > SCROLL_OVERFLOW_EPS && first_overflowing_box.is_none() {
                    first_overflowing_box = Some(aid);
                }
                if axis_can_scroll(cur_val, max_val, scroll_delta) {
                    return Some(aid);
                }
                if first_scroll_box.is_none() {
                    first_scroll_box = Some(aid);
                }
            }
            if is_overlay_scroll_barrier(node)
                || (node.style_ref().paint_ref().get_stop_scroll_propagation()
                    && (!metrics.get_is_scroll_box() || max_val > SCROLL_OVERFLOW_EPS))
            {
                break;
            }
            cursor = node.parent_id();
        }
        let mut descendant_overflowing_box: Option<NodeId> = None;
        if let Some(container_id) = first_scroll_box.or(start)
            && tree.get_node(container_id).is_some()
        {
            let allow_child_axis: bool = match first_scroll_box
                .and_then(|id: NodeId| tree.get_node(id))
                .map(node_scroll_metrics)
            {
                Some(m) => {
                    let max_m: f32 = if vertical {
                        m.get_max_y()
                    } else {
                        m.get_max_x()
                    };
                    max_m <= SCROLL_OVERFLOW_EPS
                }
                None => true,
            };
            let allow_descendant_fallback: bool = if allow_child_axis {
                let is_row_container: bool =
                    tree.get_node(container_id)
                        .is_some_and(|scene_node: &SceneNode| {
                            matches!(
                                scene_node.style_ref().get_layout().get_flex_direction(),
                                FlexDirection::Row | FlexDirection::RowReverse
                            )
                        });
                is_row_container
                    || tree
                        .children_iter(container_id)
                        .filter(|&cid: &NodeId| {
                            tree.is_node_visible(cid)
                                && tree.get_node(cid).is_some_and(|cn: &SceneNode| {
                                    cn.style_ref().paint_ref().get_pointer_events()
                                        != PointerEvents::None
                                })
                        })
                        .take(2)
                        .count()
                        <= 1
            } else {
                false
            };
            if allow_descendant_fallback && allow_child_axis {
                if vertical {
                    for child_id in tree.children_iter(container_id).rev() {
                        match Self::probe_axis_scroll_descendant(
                            tree,
                            child_id,
                            scroll_delta,
                            true,
                            &mut descendant_overflowing_box,
                        ) {
                            None => continue,
                            Some(true) => return Some(child_id),
                            Some(false) => {}
                        }
                        for grand_id in tree.children_iter(child_id).rev() {
                            if Self::probe_axis_scroll_descendant(
                                tree,
                                grand_id,
                                scroll_delta,
                                true,
                                &mut descendant_overflowing_box,
                            ) == Some(true)
                            {
                                return Some(grand_id);
                            }
                        }
                    }
                } else {
                    for child_id in tree.children_iter(container_id) {
                        match Self::probe_axis_scroll_descendant(
                            tree,
                            child_id,
                            scroll_delta,
                            false,
                            &mut descendant_overflowing_box,
                        ) {
                            None => continue,
                            Some(true) => return Some(child_id),
                            Some(false) => {}
                        }
                        for grand_id in tree.children_iter(child_id) {
                            if Self::probe_axis_scroll_descendant(
                                tree,
                                grand_id,
                                scroll_delta,
                                false,
                                &mut descendant_overflowing_box,
                            ) == Some(true)
                            {
                                return Some(grand_id);
                            }
                        }
                    }
                }
            }
        }
        first_overflowing_box.or(descendant_overflowing_box)
    }

    /// Finds the innermost vertically scrollable ancestor with remaining extent in the drag direction.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Live retained scene tree.
    /// - `Option<NodeId>` - Starting hit node handle.
    /// - `f32` - Vertical finger displacement (`pos.y - origin.y`; negative drags content down).
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Winning vertical scroll container handle, if any.
    #[must_use]
    pub(crate) fn find_vertical_scroll_winner(
        tree: &SceneTree,
        start: Option<NodeId>,
        finger_dy: f32,
    ) -> Option<NodeId> {
        Self::find_axis_scroll_winner(tree, start, finger_dy, true)
    }

    /// Finds the innermost horizontally scrollable ancestor with remaining extent in the drag direction.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Live retained scene tree.
    /// - `Option<NodeId>` - Starting hit node handle.
    /// - `f32` - Horizontal finger displacement (`pos.x - origin.x`; negative drags content right).
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Winning horizontal scroll container handle, if any.
    #[must_use]
    pub(crate) fn find_horizontal_scroll_winner(
        tree: &SceneTree,
        start: Option<NodeId>,
        finger_dx: f32,
    ) -> Option<NodeId> {
        Self::find_axis_scroll_winner(tree, start, finger_dx, false)
    }
}

/// Default empty state for `SmallPointerMap`.
impl<T> Default for SmallPointerMap<T>
where
    T: Copy,
{
    /// Constructs an empty inline-first pointer map with zero heap allocations.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty pointer map.
    fn default() -> Self {
        Self::new()
    }
}

/// Inline-first zero-SipHash small pointer map operations.
impl<T> SmallPointerMap<T>
where
    T: Copy,
{
    /// Constructs an empty inline-first pointer map with zero heap allocations.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty pointer map.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            inline: [None; SMALL_POINTER_MAP_INLINE_CAP],
            inline_len: 0,
            overflow: Vec::new(),
        }
    }

    /// Returns `true` when no active pointer entries are stored.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the map contains zero entries.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn is_empty(&self) -> bool {
        let Self {
            inline_len,
            overflow,
            ..
        } = self;
        *inline_len == 0 && overflow.is_empty()
    }

    /// Returns the total number of stored pointer entries across inline and overflow storage.
    ///
    /// # Returns
    ///
    /// - `usize` - Total stored entry count.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) fn len(&self) -> usize {
        let Self {
            inline_len,
            overflow,
            ..
        } = self;
        *inline_len + overflow.len()
    }

    /// Removes all stored entries while preserving any cold overflow buffer capacity.
    pub(crate) fn clear(&mut self) {
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        for slot in inline[..*inline_len].iter_mut() {
            *slot = None;
        }
        *inline_len = 0;
        overflow.clear();
    }

    /// Looks up the value associated with `key`, returning a shared reference when present.
    ///
    /// # Arguments
    ///
    /// - `&u64` - Pointer identifier to query.
    ///
    /// # Returns
    ///
    /// - `Option<&T>` - Reference to the stored value if present.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn get(&self, key: &u64) -> Option<&T> {
        let target: u64 = *key;
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        for slot in inline[..*inline_len].iter() {
            if let Some((entry_key, entry_val)) = slot.as_ref()
                && *entry_key == target
            {
                return Some(entry_val);
            }
        }
        for (entry_key, entry_val) in overflow.iter() {
            if *entry_key == target {
                return Some(entry_val);
            }
        }
        None
    }

    /// Returns `true` when `key` is currently stored in the map.
    ///
    /// # Arguments
    ///
    /// - `&u64` - Pointer identifier to check.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether an entry for `key` exists.
    #[must_use]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn contains_key(&self, key: &u64) -> bool {
        self.get(key).is_some()
    }

    /// Inserts or updates `(key, value)` and returns the previous value when `key` already existed.
    ///
    /// # Arguments
    ///
    /// - `u64` - Pointer identifier.
    /// - `T` - Value to associate with `key`.
    ///
    /// # Returns
    ///
    /// - `Option<T>` - Previously stored value if `key` was overwritten.
    pub(crate) fn insert(&mut self, key: u64, value: T) -> Option<T> {
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        for slot in inline[..*inline_len].iter_mut() {
            if let Some((entry_key, entry_val)) = slot.as_mut()
                && *entry_key == key
            {
                let prev: T = *entry_val;
                *entry_val = value;
                return Some(prev);
            }
        }
        for (entry_key, entry_val) in overflow.iter_mut() {
            if *entry_key == key {
                let prev: T = *entry_val;
                *entry_val = value;
                return Some(prev);
            }
        }
        if *inline_len < SMALL_POINTER_MAP_INLINE_CAP {
            inline[*inline_len] = Some((key, value));
            *inline_len += 1;
        } else {
            overflow.push((key, value));
        }
        None
    }

    /// Removes `key` from the map, backfilling inline storage from overflow when applicable.
    ///
    /// # Arguments
    ///
    /// - `&u64` - Pointer identifier to remove.
    ///
    /// # Returns
    ///
    /// - `Option<T>` - Removed value when `key` was present.
    pub(crate) fn remove(&mut self, key: &u64) -> Option<T> {
        let target: u64 = *key;
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        if let Some(idx) = inline[..*inline_len]
            .iter()
            .position(|slot: &Option<(u64, T)>| {
                slot.as_ref()
                    .is_some_and(|(entry_key, _): &(u64, T)| *entry_key == target)
            })
        {
            let removed: Option<T> = inline[idx].take().map(|(_, val): (u64, T)| val);
            let last_idx: usize = *inline_len - 1;
            if idx != last_idx {
                inline[idx] = inline[last_idx].take();
            }
            *inline_len = last_idx;
            if let Some(promoted) = overflow.pop() {
                inline[*inline_len] = Some(promoted);
                *inline_len += 1;
            }
            return removed;
        }
        if let Some(pos) = overflow
            .iter()
            .position(|(entry_key, _): &(u64, T)| *entry_key == target)
        {
            let (_, val): (u64, T) = overflow.swap_remove(pos);
            return Some(val);
        }
        None
    }

    /// Iterates over all stored `(&u64, &T)` entries across inline and overflow storage.
    ///
    /// # Returns
    ///
    /// - `impl Iterator<Item = (&u64, &T)>` - Shared key-value pair iterator.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&u64, &T)> {
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        inline[..*inline_len]
            .iter()
            .filter_map(|slot: &Option<(u64, T)>| {
                slot.as_ref().map(|(key, val): &(u64, T)| (key, val))
            })
            .chain(overflow.iter().map(|(key, val): &(u64, T)| (key, val)))
    }

    /// Iterates over all stored pointer identifier keys.
    ///
    /// # Returns
    ///
    /// - `impl Iterator<Item = &u64>` - Shared key iterator.
    pub(crate) fn keys(&self) -> impl Iterator<Item = &u64> {
        self.iter().map(|(key, _): (&u64, &T)| key)
    }

    /// Iterates over all stored values by shared reference.
    ///
    /// # Returns
    ///
    /// - `impl Iterator<Item = &T>` - Shared value iterator.
    pub(crate) fn values(&self) -> impl Iterator<Item = &T> {
        self.iter().map(|(_, val): (&u64, &T)| val)
    }

    /// Iterates over all stored values by mutable reference.
    ///
    /// # Returns
    ///
    /// - `impl Iterator<Item = &mut T>` - Mutable value iterator.
    pub(crate) fn values_mut(&mut self) -> impl Iterator<Item = &mut T> {
        let Self {
            inline,
            inline_len,
            overflow,
        } = self;
        inline[..*inline_len]
            .iter_mut()
            .filter_map(|slot: &mut Option<(u64, T)>| {
                slot.as_mut().map(|(_, val): &mut (u64, T)| val)
            })
            .chain(overflow.iter_mut().map(|(_, val): &mut (u64, T)| val))
    }
}
