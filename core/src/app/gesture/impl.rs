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
            pointer_idle_secs: HashMap::new(),
            pending_focus_active: false,
            pending_focus_target: None,
            pending_focus_pos: Point::default(),
            pending_focus_is_input: false,
        }
    }
}

/// Core arbitration, priority-tier barrier resolution, and stale-contact hygiene for `GestureArena`.
impl GestureArena {
    /// Creates a fresh idle `GestureArena`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized gesture arena.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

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

    /// Returns `true` while a wheel or trackpad scroll burst is suppressing spurious hover transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Gesture arena reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` during active wheel scroll isolation.
    #[allow(dead_code)]
    #[must_use]
    pub(crate) fn is_wheel_isolated(&self) -> bool {
        self.get_wheel_isolation_secs() > 0.0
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

    /// Finds the innermost vertically scrollable ancestor with remaining travel in the drag direction up to any Tier 0 overlay or scroll-lock barrier.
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
        let scroll_dy: f32 = -finger_dy;
        let mut first_scroll_box: Option<NodeId> = None;
        let mut first_overflowing_box: Option<NodeId> = None;
        let mut cursor: Option<NodeId> = start;
        while let Some(aid) = cursor {
            let Some(node) = tree.get_node(aid) else {
                break;
            };
            let metrics: ScrollAxisMetrics = node_scroll_metrics(node);
            if metrics.get_is_scroll_box() {
                if metrics.get_max_y() > SCROLL_OVERFLOW_EPS && first_overflowing_box.is_none() {
                    first_overflowing_box = Some(aid);
                }
                if axis_can_scroll(metrics.get_cur_y(), metrics.get_max_y(), scroll_dy) {
                    return Some(aid);
                }
                if first_scroll_box.is_none() {
                    first_scroll_box = Some(aid);
                }
            }
            if is_overlay_scroll_barrier(node)
                || (node.style_ref().paint_ref().get_stop_scroll_propagation()
                    && (!metrics.get_is_scroll_box() || metrics.get_max_y() > SCROLL_OVERFLOW_EPS))
            {
                break;
            }
            cursor = node.parent_id();
        }
        let mut descendant_overflowing_box: Option<NodeId> = None;
        if let Some(container_id) = first_scroll_box.or(start)
            && tree.get_node(container_id).is_some()
        {
            let active_child_count: usize = tree
                .children_iter(container_id)
                .filter(|&cid: &NodeId| {
                    tree.is_node_visible(cid)
                        && tree.get_node(cid).is_some_and(|cn: &SceneNode| {
                            cn.style_ref().paint_ref().get_pointer_events() != PointerEvents::None
                        })
                })
                .count();
            let allow_descendant_fallback: bool = active_child_count <= 1
                || tree
                    .get_node(container_id)
                    .is_some_and(|scene_node: &SceneNode| {
                        matches!(
                            scene_node.style_ref().get_layout().get_flex_direction(),
                            FlexDirection::Row | FlexDirection::RowReverse
                        )
                    });
            let allow_child_y: bool = match first_scroll_box
                .and_then(|id: NodeId| tree.get_node(id))
                .map(node_scroll_metrics)
            {
                Some(matrix_elems) => matrix_elems.get_max_y() <= SCROLL_OVERFLOW_EPS,
                None => true,
            };
            if allow_descendant_fallback && allow_child_y {
                for child_id in tree.children_iter(container_id).rev() {
                    if !tree.is_node_visible(child_id) {
                        continue;
                    }
                    if let Some(child) = tree.get_node(child_id) {
                        let computed_style: &Style = child.style_ref();
                        let blocked: bool = computed_style.paint_ref().get_pointer_events()
                            == PointerEvents::None
                            || is_overlay_scroll_barrier(child);
                        if blocked {
                            continue;
                        }
                        let cmetrics: ScrollAxisMetrics = node_scroll_metrics(child);
                        if cmetrics.get_is_scroll_box() {
                            if cmetrics.get_max_y() > SCROLL_OVERFLOW_EPS
                                && descendant_overflowing_box.is_none()
                            {
                                descendant_overflowing_box = Some(child_id);
                            }
                            if axis_can_scroll(
                                cmetrics.get_cur_y(),
                                cmetrics.get_max_y(),
                                scroll_dy,
                            ) {
                                return Some(child_id);
                            }
                        }
                        for grand_id in tree.children_iter(child_id).rev() {
                            if !tree.is_node_visible(grand_id) {
                                continue;
                            }
                            if let Some(grand) = tree.get_node(grand_id) {
                                let gstyle: &Style = grand.style_ref();
                                let gblocked: bool = gstyle.paint_ref().get_pointer_events()
                                    == PointerEvents::None
                                    || is_overlay_scroll_barrier(grand);
                                if !gblocked {
                                    let gmetrics: ScrollAxisMetrics = node_scroll_metrics(grand);
                                    if gmetrics.get_is_scroll_box() {
                                        if gmetrics.get_max_y() > SCROLL_OVERFLOW_EPS
                                            && descendant_overflowing_box.is_none()
                                        {
                                            descendant_overflowing_box = Some(grand_id);
                                        }
                                        if axis_can_scroll(
                                            gmetrics.get_cur_y(),
                                            gmetrics.get_max_y(),
                                            scroll_dy,
                                        ) {
                                            return Some(grand_id);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        first_overflowing_box.or(descendant_overflowing_box)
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
        let scroll_dx: f32 = -finger_dx;
        let mut cursor: Option<NodeId> = start;
        let mut fallback_container: Option<NodeId> = None;
        let mut first_overflowing_box: Option<NodeId> = None;
        while let Some(aid) = cursor {
            let Some(node) = tree.get_node(aid) else {
                break;
            };
            let metrics: ScrollAxisMetrics = node_scroll_metrics(node);
            if metrics.get_is_scroll_box() {
                if metrics.get_max_x() > SCROLL_OVERFLOW_EPS && first_overflowing_box.is_none() {
                    first_overflowing_box = Some(aid);
                }
                if axis_can_scroll(metrics.get_cur_x(), metrics.get_max_x(), scroll_dx) {
                    return Some(aid);
                }
                if fallback_container.is_none() {
                    fallback_container = Some(aid);
                }
            }
            if is_overlay_scroll_barrier(node)
                || (node.style_ref().paint_ref().get_stop_scroll_propagation()
                    && (!metrics.get_is_scroll_box() || metrics.get_max_x() > SCROLL_OVERFLOW_EPS))
            {
                break;
            }
            cursor = node.parent_id();
        }
        let mut descendant_overflowing_box: Option<NodeId> = None;
        if let Some(container_id) = fallback_container.or(start) {
            let active_child_count: usize = tree
                .children_iter(container_id)
                .filter(|&cid: &NodeId| {
                    tree.is_node_visible(cid)
                        && tree.get_node(cid).is_some_and(|cn: &SceneNode| {
                            cn.style_ref().paint_ref().get_pointer_events() != PointerEvents::None
                        })
                })
                .count();
            let allow_descendant_fallback: bool = active_child_count <= 1
                || tree
                    .get_node(container_id)
                    .is_some_and(|scene_node: &SceneNode| {
                        matches!(
                            scene_node.style_ref().get_layout().get_flex_direction(),
                            FlexDirection::Row | FlexDirection::RowReverse
                        )
                    });
            let allow_child_x: bool = match fallback_container
                .and_then(|id: NodeId| tree.get_node(id))
                .map(node_scroll_metrics)
            {
                Some(matrix_elems) => matrix_elems.get_max_x() <= SCROLL_OVERFLOW_EPS,
                None => true,
            };
            if allow_descendant_fallback && allow_child_x {
                for child_id in tree.children_iter(container_id) {
                    if !tree.is_node_visible(child_id) {
                        continue;
                    }
                    if let Some(child) = tree.get_node(child_id) {
                        if child.style_ref().paint_ref().get_pointer_events() == PointerEvents::None
                            || is_overlay_scroll_barrier(child)
                        {
                            continue;
                        }
                        let cmetrics: ScrollAxisMetrics = node_scroll_metrics(child);
                        if cmetrics.get_is_scroll_box() {
                            if cmetrics.get_max_x() > SCROLL_OVERFLOW_EPS
                                && descendant_overflowing_box.is_none()
                            {
                                descendant_overflowing_box = Some(child_id);
                            }
                            if axis_can_scroll(
                                cmetrics.get_cur_x(),
                                cmetrics.get_max_x(),
                                scroll_dx,
                            ) {
                                return Some(child_id);
                            }
                        }
                        for grand_id in tree.children_iter(child_id) {
                            if !tree.is_node_visible(grand_id) {
                                continue;
                            }
                            if let Some(grand) = tree.get_node(grand_id) {
                                if grand.style_ref().paint_ref().get_pointer_events()
                                    == PointerEvents::None
                                    || is_overlay_scroll_barrier(grand)
                                {
                                    continue;
                                }
                                let gmetrics: ScrollAxisMetrics = node_scroll_metrics(grand);
                                if gmetrics.get_is_scroll_box() {
                                    if gmetrics.get_max_x() > SCROLL_OVERFLOW_EPS
                                        && descendant_overflowing_box.is_none()
                                    {
                                        descendant_overflowing_box = Some(grand_id);
                                    }
                                    if axis_can_scroll(
                                        gmetrics.get_cur_x(),
                                        gmetrics.get_max_x(),
                                        scroll_dx,
                                    ) {
                                        return Some(grand_id);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        first_overflowing_box.or(descendant_overflowing_box)
    }
}
