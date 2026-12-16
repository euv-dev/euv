use super::*;

/// Mounts a transparent full-viewport click-outside dismissal portal positioned directly beneath a floating popup menu.
///
/// # Arguments
///
/// - `&mut Context` - Active declarative mounting context.
/// - `Signal<bool>` - Reactive open state signal cleared on outside click or Escape/Back key.
/// - `i32` - Z-index of the owning popup portal (`backdrop` mounts at `z_index - 1`).
/// - `bool` - Initial open state determining initial `Display` and `PointerEvents`.
///
/// # Returns
///
/// - `NodeId` - Mounted transparent backdrop `NodeKind::Portal` handle.
#[must_use]
pub(crate) fn mount_floating_portal_backdrop(
    ctx: &mut Context,
    open: Signal<bool>,
    z_index: i32,
    init_open: bool,
) -> NodeId {
    let backdrop_style: Style = style! {
        Layout::Display(if init_open { Display::Flex } else { Display::None })
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Paint::Background(COLOR_TRANSPARENT)
        Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(z_index.saturating_sub(1)))
    };
    let backdrop: NodeId = view! {
        portal {
            style: backdrop_style
        }
    };
    ctx.on_click(backdrop, move |ui_event: &Event| {
        if ui_event.get_target() == backdrop && open.get_untracked() {
            let _: bool = open.set_if_changed(false);
        }
    });
    ctx.on_key(backdrop, move |ui_event: &Event| {
        if matches!(
            ui_event.get_kind(),
            EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
        ) && open.get_untracked()
        {
            let _: bool = open.set_if_changed(false);
        }
    });
    backdrop
}

/// Attaches Escape and Back dismissal handlers to the specified trigger and floating popup nodes.
///
/// # Arguments
///
/// - `&mut Context` - Active declarative mounting context.
/// - `Signal<bool>` - Reactive open state signal cleared on Escape or Back.
/// - `&[NodeId]` - Target scene node handles receiving dismissal key handlers.
pub(crate) fn attach_floating_portal_close_keys(
    ctx: &mut Context,
    open: Signal<bool>,
    targets: &[NodeId],
) {
    for &target_id in targets.iter() {
        ctx.on_key(target_id, move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && open.get_untracked()
            {
                let _: bool = open.set_if_changed(false);
            }
        });
    }
}

/// Computes viewport-clamped screen coordinates for an anchored floating portal popup and writes its `Position::Fixed` layout offsets.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `FloatingPortalAnchor` - Anchor trigger, popup portal, width mode, and height cap descriptor.
/// - `Size` - Current logical viewport size signal value.
/// - `SafeAreaInsets` - Current logical safe-area insets.
///
/// # Returns
///
/// - `f32` - Initial vertical slide-in offset (`-6.0` when opening below the trigger, `6.0` when flipped above).
#[must_use]
pub(crate) fn position_floating_portal(
    tree: &mut SceneTree,
    anchor: FloatingPortalAnchor,
    viewport: Size,
    safe: SafeAreaInsets,
) -> f32 {
    let Some(trigger_rect) = tree.node_screen_bounds(anchor.get_trigger()) else {
        return -6.0;
    };
    if trigger_rect.get_width() <= 4.0 || trigger_rect.get_height() <= 4.0 {
        return -6.0;
    }
    let root_size: Size = tree
        .get_node(tree.get_root())
        .map(|node: &SceneNode| {
            let rect: Rect = node.get_layout_box().get_bounds();
            Size::new(rect.get_width(), rect.get_height())
        })
        .unwrap_or_default();
    let vp_w: f32 = if viewport.get_width() > 4.0 {
        viewport.get_width()
    } else {
        root_size.get_width()
    }
    .max(240.0);
    let vp_h: f32 = if viewport.get_height() > 4.0 {
        viewport.get_height()
    } else {
        root_size.get_height()
    }
    .max(240.0);
    let safe_l: f32 = safe.get_left().max(0.0);
    let safe_r: f32 = safe.get_right().max(0.0);
    let safe_t: f32 = safe.get_top().max(0.0);
    let safe_b: f32 = safe.get_bottom().max(0.0);
    let margin: f32 = FLOATING_PORTAL_EDGE_MARGIN;
    let max_allowed_w: f32 = (vp_w - safe_l - safe_r - margin * 2.0).max(120.0);
    let clamp_w: f32 = if anchor.get_match_trigger_width() {
        trigger_rect.get_width().min(max_allowed_w)
    } else {
        trigger_rect
            .get_width()
            .max(FLOATING_PORTAL_MIN_AUTO_WIDTH)
            .min(FLOATING_PORTAL_MAX_AUTO_WIDTH.min(max_allowed_w))
    };
    let min_left: f32 = safe_l + margin;
    let max_left: f32 = (vp_w - safe_r - clamp_w - margin).max(min_left);
    let left: f32 = trigger_rect.get_x().clamp(min_left, max_left);
    let min_top: f32 = safe_t + margin;
    let below_top: f32 = trigger_rect.bottom() + FLOATING_PORTAL_GAP;
    let avail_below: f32 = (vp_h - safe_b - below_top - margin).max(0.0);
    let avail_above: f32 = (trigger_rect.get_y() - FLOATING_PORTAL_GAP - min_top).max(0.0);
    let prev_h: f32 = tree
        .get_node(anchor.get_popup())
        .map(|node: &SceneNode| node.get_layout_box().get_bounds().get_height())
        .unwrap_or(0.0);
    let max_h_cap: f32 = anchor.get_max_height_cap();
    let desired_h: f32 = if prev_h > 10.0 {
        prev_h
    } else if max_h_cap > 0.0 {
        max_h_cap.min(260.0)
    } else {
        220.0
    };
    let open_below: bool = avail_below >= desired_h.min(180.0) || avail_below >= avail_above;
    let (top, avail_h, slide_y): (f32, f32, f32) = if open_below {
        let clamped_top: f32 =
            below_top.clamp(min_top, (vp_h - safe_b - margin - 48.0).max(min_top));
        (
            clamped_top,
            avail_below.max(FLOATING_PORTAL_MIN_HEIGHT),
            -6.0,
        )
    } else {
        let eff_h: f32 = desired_h.min(avail_above.max(FLOATING_PORTAL_MIN_HEIGHT));
        let above_top: f32 = (trigger_rect.get_y() - FLOATING_PORTAL_GAP - eff_h).max(min_top);
        (above_top, avail_above.max(FLOATING_PORTAL_MIN_HEIGHT), 6.0)
    };
    if let Some(popup_node) = tree.get_node_mut(anchor.get_popup()) {
        let lay: &mut LayoutStyle = popup_node.get_mut_style().get_mut_layout();
        let _: &mut LayoutStyle = lay
            .set_position(Position::Fixed)
            .set_left(Some(left))
            .set_top(Some(top))
            .set_right(None)
            .set_bottom(None);
        if anchor.get_match_trigger_width() {
            let _: &mut LayoutStyle = lay.set_width(Length::Number(clamp_w));
        } else {
            let _: &mut LayoutStyle = lay
                .set_width(Length::Auto)
                .set_min_width(Length::Number(trigger_rect.get_width().min(max_allowed_w)))
                .set_max_width(Length::Number(
                    FLOATING_PORTAL_MAX_AUTO_WIDTH.min(max_allowed_w),
                ));
        }
        if max_h_cap > 0.0 {
            let eff_max_h: f32 = max_h_cap.min(avail_h).max(FLOATING_PORTAL_MIN_HEIGHT);
            let _: &mut LayoutStyle = lay.set_max_height(Length::Number(eff_max_h));
        }
    }
    slide_y
}

/// Synchronizes a floating top-layer portal popup and its optional backdrop across open/close transitions with zero in-flow layout shift.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `FloatingPortalAnchor` - Anchor trigger, popup portal, optional backdrop, width mode, and height cap descriptor.
/// - `bool` - Target open state (`true` to anchor and animate in; `false` to disable events and animate out).
/// - `Size` - Current logical viewport size.
/// - `SafeAreaInsets` - Current logical safe-area insets.
pub(crate) fn sync_floating_portal_open(
    tree: &mut SceneTree,
    anchor: FloatingPortalAnchor,
    is_open: bool,
    viewport: Size,
    safe: SafeAreaInsets,
) {
    let popup_id: NodeId = anchor.get_popup();
    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
    let dirty_all: u16 = dirty_l | DIRTY_PAINT;
    if is_open {
        let (cur_op, cur_ty, was_hidden): (f32, f32, bool) = tree
            .get_node(popup_id)
            .map(|node: &SceneNode| {
                let hidden: bool = node.style_ref().get_layout().get_display() == Display::None;
                let paint: PaintStyle = node.style_ref().get_paint();
                (
                    paint.get_opacity(),
                    paint.get_transform().get_translate_y(),
                    hidden,
                )
            })
            .unwrap_or((0.15, -6.0, true));
        tree.cancel_subtree_transitions(popup_id);
        let slide_y: f32 = position_floating_portal(tree, anchor, viewport, safe);
        let dur: f32 = motion_duration(MOTION_STANDARD_SECS);
        let start_ty: f32 = if was_hidden { slide_y } else { cur_ty };
        let start_op: f32 = if was_hidden { 1.0 } else { cur_op.max(1.0) };
        if let Some(backdrop_id) = anchor.get_backdrop() {
            if let Some(bd_node) = tree.get_node_mut(backdrop_id) {
                let st: &mut Style = bd_node.get_mut_style();
                let _: &mut LayoutStyle = st.get_mut_layout().set_display(Display::Flex);
                let _: &mut PaintStyle = st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
            }
            tree.mark_dirty(backdrop_id, dirty_all);
        }
        if let Some(popup_node) = tree.get_node_mut(popup_id) {
            let st: &mut Style = popup_node.get_mut_style();
            let _: &mut LayoutStyle = st.get_mut_layout().set_display(Display::Flex);
            let _: &mut PaintStyle = st
                .get_mut_paint()
                .set_opacity(start_op)
                .set_pointer_events(PointerEvents::Auto);
        }
        tree.mark_dirty(popup_id, dirty_all);
        tree.start_transition(
            NodeTransition::slide_fade(
                popup_id,
                Point::new(0.0, start_ty),
                Point::new(0.0, 0.0),
                start_op,
                1.0,
                dur,
                false,
            )
            .with_easing(MOTION_EASE_ENTER),
        );
    } else {
        let (cur_op, cur_ty): (f32, f32) = tree
            .get_node(popup_id)
            .map(|node: &SceneNode| {
                let paint: PaintStyle = node.style_ref().get_paint();
                (paint.get_opacity(), paint.get_transform().get_translate_y())
            })
            .unwrap_or((1.0, 0.0));
        tree.cancel_subtree_transitions(popup_id);
        tree.clear_subtree_hover(popup_id);
        if let Some(backdrop_id) = anchor.get_backdrop() {
            tree.clear_subtree_hover(backdrop_id);
            if let Some(bd_node) = tree.get_node_mut(backdrop_id) {
                let st: &mut Style = bd_node.get_mut_style();
                let _: &mut LayoutStyle = st.get_mut_layout().set_display(Display::None);
                let _: &mut PaintStyle = st.get_mut_paint().set_pointer_events(PointerEvents::None);
            }
            tree.mark_dirty(backdrop_id, dirty_all);
        }
        if let Some(popup_node) = tree.get_node_mut(popup_id) {
            let _: &mut PaintStyle = popup_node
                .get_mut_style()
                .get_mut_paint()
                .set_pointer_events(PointerEvents::None);
        }
        tree.mark_dirty(popup_id, DIRTY_PAINT);
        tree.start_transition(
            NodeTransition::slide_fade(
                popup_id,
                Point::new(0.0, cur_ty),
                Point::new(0.0, -6.0),
                cur_op,
                0.0,
                motion_duration(MOTION_STANDARD_SECS),
                true,
            )
            .with_easing(MOTION_EASE_EXIT),
        );
    }
    if let Some(dirty_id) = anchor.get_extra_dirty() {
        tree.mark_dirty(dirty_id, DIRTY_PAINT);
    }
}

/// Binds a reactive `Effect` driving viewport-clamped open/close transitions and resize re-anchoring for a floating portal popup.
///
/// # Arguments
///
/// - `Context` - Active context used to schedule post-layout re-anchoring.
/// - `SceneHandle` - Retained scene tree handle.
/// - `Signal<bool>` - Reactive open state signal.
/// - `Signal<Size>` - Reactive logical viewport size signal.
/// - `Signal<SafeAreaInsets>` - Reactive logical safe-area insets signal.
/// - `FloatingPortalAnchor` - Anchor trigger, popup portal, optional backdrop, width mode, and height cap descriptor.
/// - `bool` - Initial open state at mount time.
///
/// # Returns
///
/// - `Effect` - Active reactive effect handle owned by the component's `Scope`.
#[must_use]
pub(crate) fn bind_floating_portal_effect(
    ctx: Context,
    handle: SceneHandle,
    open: Signal<bool>,
    vp_sig: Signal<Size>,
    safe_sig: Signal<SafeAreaInsets>,
    anchor: FloatingPortalAnchor,
    init_open: bool,
) -> Effect {
    let prev_open: Cell<bool> = Cell::new(init_open);
    let prev_viewport: Cell<Option<(Size, SafeAreaInsets)>> = Cell::new(None);
    let pending_retry: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let cleanup_ctx: Context = ctx.clone();
    let cleanup_retry: Rc<Cell<u64>> = Rc::clone(&pending_retry);
    let cleanup_fn = move || {
        let timer: u64 = cleanup_retry.replace(0);
        if timer != 0 {
            cleanup_ctx.cancel_timeout(timer);
        }
    };
    ReactiveRuntime::on_cleanup(cleanup_fn);
    Effect::new(move || {
        let is_open: bool = open.get();
        let vp: Size = vp_sig.get();
        let safe: SafeAreaInsets = safe_sig.get();
        let viewport_key: (Size, SafeAreaInsets) = (vp, safe);
        let viewport_changed: bool = prev_viewport
            .replace(Some(viewport_key))
            .is_some_and(|previous: (Size, SafeAreaInsets)| previous != viewport_key);
        let previous_timer: u64 = pending_retry.replace(0);
        if previous_timer != 0 {
            ctx.cancel_timeout(previous_timer);
        }
        if prev_open.replace(is_open) == is_open {
            if is_open && viewport_changed {
                let repos_write = move |tree: &mut SceneTree| {
                    let _: f32 = position_floating_portal(tree, anchor, vp, safe);
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    tree.mark_dirty(anchor.get_popup(), dirty_l | DIRTY_PAINT);
                };
                handle.with_write(repos_write, ());
                let retry_ctx: Context = ctx.clone();
                let retry_handle: SceneHandle = handle.clone();
                let retry_anchor: FloatingPortalAnchor = anchor;
                let retry_slot: Rc<Cell<u64>> = Rc::clone(&pending_retry);
                let retry_cb = move || {
                    retry_slot.set(0);
                    let inner_write = move |tree: &mut SceneTree| {
                        let _: f32 = position_floating_portal(tree, retry_anchor, vp, safe);
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(retry_anchor.get_popup(), dirty_l | DIRTY_PAINT);
                    };
                    retry_handle.with_write(inner_write, ());
                    let settle_ctx: Context = retry_ctx.clone();
                    let settle_handle: SceneHandle = retry_handle.clone();
                    let settle_slot: Rc<Cell<u64>> = Rc::clone(&retry_slot);
                    let settle_cb = move || {
                        settle_slot.set(0);
                        let settle_write = move |tree: &mut SceneTree| {
                            let _: f32 = position_floating_portal(tree, retry_anchor, vp, safe);
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(retry_anchor.get_popup(), dirty_l | DIRTY_PAINT);
                        };
                        settle_handle.with_write(settle_write, ());
                    };
                    let settle_id: u64 = settle_ctx.schedule_timeout(0, settle_cb);
                    retry_slot.set(settle_id);
                };
                let retry_id: u64 = ctx.schedule_timeout(0, retry_cb);
                pending_retry.set(retry_id);
            }
            return;
        }
        let open_write = move |tree: &mut SceneTree| {
            sync_floating_portal_open(tree, anchor, is_open, vp, safe);
        };
        handle.with_write(open_write, ());
        if is_open {
            let reclamp_handle: SceneHandle = handle.clone();
            let reclamp_anchor: FloatingPortalAnchor = anchor;
            let reclamp_slot: Rc<Cell<u64>> = Rc::clone(&pending_retry);
            let reclamp_cb = move || {
                reclamp_slot.set(0);
                let reclamp_write = move |tree: &mut SceneTree| {
                    let _: f32 = position_floating_portal(tree, reclamp_anchor, vp, safe);
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    tree.mark_dirty(reclamp_anchor.get_popup(), dirty_l | DIRTY_PAINT);
                };
                reclamp_handle.with_write(reclamp_write, ());
            };
            let reclamp_id: u64 = ctx.schedule_timeout(0, reclamp_cb);
            pending_retry.set(reclamp_id);
        }
    })
}
