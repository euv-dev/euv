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
/// - `(f32, bool, bool)` - Initial vertical slide-in offset (`-6.0` below trigger, `6.0` flipped above), whether any layout geometry field changed, and whether width/height constraints changed.
#[must_use]
pub(crate) fn position_floating_portal(
    tree: &mut SceneTree,
    anchor: FloatingPortalAnchor,
    viewport: Size,
    safe: SafeAreaInsets,
) -> (f32, bool, bool) {
    let Some(trigger_rect) = tree.node_screen_bounds(anchor.get_trigger()) else {
        return (-6.0, false, false);
    };
    if trigger_rect.get_width() <= 4.0 || trigger_rect.get_height() <= 4.0 {
        return (-6.0, false, false);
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
    let mut geom_changed: bool = false;
    let mut size_changed: bool = false;
    if let Some(popup_node) = tree.get_node_mut(anchor.get_popup()) {
        let lay: &mut LayoutStyle = popup_node.get_mut_style().get_mut_layout();
        let prev_pos: Position = lay.get_position();
        let prev_left: Option<f32> = lay.left_offset();
        let prev_top: Option<f32> = lay.top_offset();
        let prev_right: Option<f32> = lay.right_offset();
        let prev_bottom: Option<f32> = lay.bottom_offset();
        let prev_w: Length = lay.get_width();
        let prev_min_w: Length = lay.get_min_width();
        let prev_max_w: Length = lay.get_max_width();
        let prev_max_h: Length = lay.get_max_height();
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
        size_changed = lay.get_width() != prev_w
            || lay.get_min_width() != prev_min_w
            || lay.get_max_width() != prev_max_w
            || lay.get_max_height() != prev_max_h;
        geom_changed = size_changed
            || lay.get_position() != prev_pos
            || lay.left_offset() != prev_left
            || lay.top_offset() != prev_top
            || lay.right_offset() != prev_right
            || lay.bottom_offset() != prev_bottom;
    }
    (slide_y, geom_changed, size_changed)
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
        let was_hidden: bool = is_node_hidden(tree, popup_id);
        let (cur_op, _, cur_ty, _): (f32, f32, f32, f32) =
            read_node_paint_state(tree, popup_id, (0.15, 0.0, -6.0, 1.0));
        tree.cancel_subtree_transitions(popup_id);
        let (slide_y, _, _): (f32, bool, bool) =
            position_floating_portal(tree, anchor, viewport, safe);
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
            *NodeTransition::slide_fade(
                popup_id,
                Point::new(0.0, start_ty),
                Point::new(0.0, 0.0),
                start_op,
                1.0,
                dur,
                false,
            )
            .set_easing(MOTION_EASE_ENTER),
        );
    } else {
        let (cur_op, _, cur_ty, _): (f32, f32, f32, f32) =
            read_node_paint_state(tree, popup_id, (1.0, 0.0, 0.0, 1.0));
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
            *NodeTransition::slide_fade(
                popup_id,
                Point::new(0.0, cur_ty),
                Point::new(0.0, -6.0),
                cur_op,
                0.0,
                motion_duration(MOTION_STANDARD_SECS),
                true,
            )
            .set_easing(MOTION_EASE_EXIT),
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
                let repos_write = move |tree: &mut SceneTree| -> bool {
                    let (_, geom_changed, size_changed): (f32, bool, bool) =
                        position_floating_portal(tree, anchor, vp, safe);
                    if geom_changed {
                        let dirty: u16 = if size_changed {
                            (DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT) | DIRTY_PAINT
                        } else {
                            DIRTY_LAYOUT | DIRTY_PAINT
                        };
                        tree.mark_dirty(anchor.get_popup(), dirty);
                    }
                    geom_changed
                };
                let _: bool = handle.with_write(repos_write, false);
                let retry_ctx: Context = ctx.clone();
                let retry_handle: SceneHandle = handle.clone();
                let retry_anchor: FloatingPortalAnchor = anchor;
                let retry_slot: Rc<Cell<u64>> = Rc::clone(&pending_retry);
                let retry_cb = move || {
                    retry_slot.set(0);
                    let inner_write = move |tree: &mut SceneTree| {
                        let (_, geom_changed, size_changed): (f32, bool, bool) =
                            position_floating_portal(tree, retry_anchor, vp, safe);
                        if geom_changed {
                            let dirty: u16 = if size_changed {
                                (DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT) | DIRTY_PAINT
                            } else {
                                DIRTY_LAYOUT | DIRTY_PAINT
                            };
                            tree.mark_dirty(retry_anchor.get_popup(), dirty);
                        }
                    };
                    retry_handle.with_write(inner_write, ());
                    let settle_ctx: Context = retry_ctx.clone();
                    let settle_handle: SceneHandle = retry_handle.clone();
                    let settle_slot: Rc<Cell<u64>> = Rc::clone(&retry_slot);
                    let settle_cb = move || {
                        settle_slot.set(0);
                        let settle_write = move |tree: &mut SceneTree| {
                            let (_, geom_changed, size_changed): (f32, bool, bool) =
                                position_floating_portal(tree, retry_anchor, vp, safe);
                            if geom_changed {
                                let dirty: u16 = if size_changed {
                                    (DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT) | DIRTY_PAINT
                                } else {
                                    DIRTY_LAYOUT | DIRTY_PAINT
                                };
                                tree.mark_dirty(retry_anchor.get_popup(), dirty);
                            }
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
        let open_write = move |tree: &mut SceneTree| -> bool {
            sync_floating_portal_open(tree, anchor, is_open, vp, safe);
            let trig_ready: bool = tree
                .get_node(anchor.get_trigger())
                .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_width() > 1.0)
                .unwrap_or(false);
            let pop_ready: bool = tree
                .get_node(anchor.get_popup())
                .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height() > 10.0)
                .unwrap_or(false);
            trig_ready && pop_ready
        };
        let bounds_ready: bool = handle.with_write(open_write, false);
        if is_open && !bounds_ready {
            let reclamp_handle: SceneHandle = handle.clone();
            let reclamp_anchor: FloatingPortalAnchor = anchor;
            let reclamp_slot: Rc<Cell<u64>> = Rc::clone(&pending_retry);
            let reclamp_cb = move || {
                reclamp_slot.set(0);
                let reclamp_write = move |tree: &mut SceneTree| {
                    let (_, geom_changed, size_changed): (f32, bool, bool) =
                        position_floating_portal(tree, reclamp_anchor, vp, safe);
                    if geom_changed {
                        let dirty: u16 = if size_changed {
                            (DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT) | DIRTY_PAINT
                        } else {
                            DIRTY_LAYOUT | DIRTY_PAINT
                        };
                        tree.mark_dirty(reclamp_anchor.get_popup(), dirty);
                    }
                };
                reclamp_handle.with_write(reclamp_write, ());
            };
            let reclamp_id: u64 = ctx.schedule_timeout(0, reclamp_cb);
            pending_retry.set(reclamp_id);
        }
    })
}

/// Converts logical safe-area insets into clamped non-negative `Edges` padding.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Active platform safe-area insets.
///
/// # Returns
///
/// - `Edges` - Clamped non-negative `(top, right, bottom, left)` padding edges.
#[must_use]
pub(crate) fn safe_area_edges(safe: SafeAreaInsets) -> Edges {
    Edges::new(
        safe.get_top().max(0.0),
        safe.get_right().max(0.0),
        safe.get_bottom().max(0.0),
        safe.get_left().max(0.0),
    )
}

/// Returns `true` when `node_id` is missing or currently laid out with `Display::None`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree to inspect.
/// - `NodeId` - Target scene node handle.
///
/// # Returns
///
/// - `bool` - `true` when the node is absent or hidden.
#[must_use]
pub(crate) fn is_node_hidden(tree: &SceneTree, node_id: NodeId) -> bool {
    tree.get_node(node_id)
        .is_none_or(|node: &SceneNode| node.style_ref().get_layout().get_display() == Display::None)
}

/// Reads `(opacity, translate_x, translate_y, scale_x)` from `node_id`, returning `fallback` when absent.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree to inspect.
/// - `NodeId` - Target scene node handle.
/// - `(f32, f32, f32, f32)` - Default `(opacity, translate_x, translate_y, scale_x)` when missing.
///
/// # Returns
///
/// - `(f32, f32, f32, f32)` - Current or fallback paint transform tuple.
#[must_use]
pub(crate) fn read_node_paint_state(
    tree: &SceneTree,
    node_id: NodeId,
    fallback: (f32, f32, f32, f32),
) -> (f32, f32, f32, f32) {
    tree.get_node(node_id)
        .map(|node: &SceneNode| {
            let paint: PaintStyle = node.style_ref().get_paint();
            let transform: Transform2D = paint.get_transform();
            (
                paint.get_opacity(),
                transform.get_translate_x(),
                transform.get_translate_y(),
                transform.get_scale_x(),
            )
        })
        .unwrap_or(fallback)
}

/// Reads the current paint opacity of `node_id`, returning `fallback` when absent.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree to inspect.
/// - `NodeId` - Target scene node handle.
/// - `f32` - Default opacity when missing.
///
/// # Returns
///
/// - `f32` - Current or fallback opacity.
#[must_use]
pub(crate) fn read_node_opacity(tree: &SceneTree, node_id: NodeId, fallback: f32) -> f32 {
    read_node_paint_state(tree, node_id, (fallback, 0.0, 0.0, 1.0)).0
}

/// Reads the current `(translate_x, translate_y)` offset of `node_id`, defaulting to `(0.0, 0.0)`.
///
/// # Arguments
///
/// - `&SceneTree` - Retained scene tree to inspect.
/// - `NodeId` - Target scene node handle.
///
/// # Returns
///
/// - `(f32, f32)` - Current 2D translation offset in logical pixels.
#[must_use]
pub(crate) fn read_node_translate(tree: &SceneTree, node_id: NodeId) -> (f32, f32) {
    let (_, tx, ty, _): (f32, f32, f32, f32) =
        read_node_paint_state(tree, node_id, (1.0, 0.0, 0.0, 1.0));
    (tx, ty)
}

/// Binds a reactive `Effect` invoking `apply` whenever the live theme key changes from `initial_key`.
///
/// # Arguments
///
/// - `ThemeTokens` - Fallback theme tokens used when no ambient theme provider is active.
/// - `ThemeKey` - Theme key already painted during initial mount.
/// - `SceneHandle` - Retained scene tree handle passed into `apply`.
/// - `ApplyFn` - Callback updating node styles inside a scene write transaction.
///
/// # Returns
///
/// - `Effect` - Active reactive effect handle owned by the caller's `Scope`.
#[must_use]
pub(crate) fn bind_live_theme_effect<ApplyFn>(
    base_tokens: ThemeTokens,
    initial_key: ThemeKey,
    handle: SceneHandle,
    apply: ApplyFn,
) -> Effect
where
    ApplyFn: Fn(&mut SceneTree, ThemeTokens) + 'static,
{
    let prev_theme: Cell<ThemeKey> = Cell::new(initial_key);
    Effect::new(move || {
        let tok: ThemeTokens = use_live_tokens(base_tokens);
        let key: ThemeKey = tok.key();
        if prev_theme.replace(key) == key {
            return;
        }
        handle.with_write(
            |tree: &mut SceneTree| {
                apply(tree, tok);
            },
            (),
        );
    })
}

/// Binds a live-theme `Effect` repainting an overlay's optional backdrop, card panel, optional title label, and optional grabber pill.
///
/// # Arguments
///
/// - `ThemeTokens` - Fallback theme tokens used when no ambient theme provider is active.
/// - `ThemeKey` - Theme key already painted during initial mount.
/// - `SceneHandle` - Retained scene tree handle.
/// - `(Option<NodeId>, NodeId, Option<NodeId>, Option<NodeId>)` - Tuple of `(scrim, card, title, grabber_pill)`.
/// - `(Option<Style>, Option<Style>, Option<Style>, Option<Style>)` - Tuple of optional style overrides for `(scrim, card, title, grabber_pill)`.
/// - `bool` - `true` to apply `shadow_lg`; `false` to apply `shadow_md`.
///
/// # Returns
///
/// - `Effect` - Active reactive effect handle owned by the caller's `Scope`.
#[must_use]
pub(crate) fn bind_overlay_card_theme_effect(
    base_tokens: ThemeTokens,
    initial_key: ThemeKey,
    handle: SceneHandle,
    nodes: (Option<NodeId>, NodeId, Option<NodeId>, Option<NodeId>),
    overrides: (Option<Style>, Option<Style>, Option<Style>, Option<Style>),
    large_shadow: bool,
) -> Effect {
    let (scrim_opt, card, title_opt, pill_opt): (
        Option<NodeId>,
        NodeId,
        Option<NodeId>,
        Option<NodeId>,
    ) = nodes;
    let (scrim_ov, card_ov, title_ov, pill_ov): (
        Option<Style>,
        Option<Style>,
        Option<Style>,
        Option<Style>,
    ) = overrides;
    bind_live_theme_effect(
        base_tokens,
        initial_key,
        handle,
        move |tree: &mut SceneTree, tok: ThemeTokens| {
            let live_p: ThemePalette = tok.get_palette();
            let live_g: ThemeGeometry = tok.get_geometry();
            let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
            let _: bool = large_shadow;
            if let Some(scrim_id) = scrim_opt
                && let Some(scrim_node) = tree.get_node_mut(scrim_id)
            {
                let paint: &mut PaintStyle = scrim_node.get_mut_style().get_mut_paint();
                let _: &mut PaintStyle = paint.set_background(Some(live_p.get_overlay()));
                EuvPartStyles::reapply_paint_overrides(paint, scrim_ov);
                tree.mark_dirty(scrim_id, DIRTY_PAINT);
            }
            if let Some(card_node) = tree.get_node_mut(card) {
                let paint: &mut PaintStyle = card_node.get_mut_style().get_mut_paint();
                let _: &mut PaintStyle =
                    paint
                        .set_background(Some(live_card.get_bg()))
                        .set_border(Border::new(
                            live_g.get_border_width(),
                            live_card.get_border(),
                        ));
                EuvPartStyles::reapply_paint_overrides(paint, card_ov);
                tree.mark_dirty(card, DIRTY_PAINT);
            }
            if let Some(pill_id) = pill_opt
                && let Some(pill_node) = tree.get_node_mut(pill_id)
            {
                let paint: &mut PaintStyle = pill_node.get_mut_style().get_mut_paint();
                let _: &mut PaintStyle =
                    paint.set_background(Some(live_p.get_muted_foreground().with_alpha(128)));
                EuvPartStyles::reapply_paint_overrides(paint, pill_ov);
                tree.mark_dirty(pill_id, DIRTY_PAINT);
            }
            if let Some(title_id) = title_opt
                && let Some(title_node) = tree.get_node_mut(title_id)
            {
                let text: &mut TextStyle = title_node.get_mut_style().get_mut_text();
                let _: &mut TextStyle = text.set_color(live_card.get_fg());
                EuvPartStyles::reapply_text_overrides(text, title_ov);
                tree.mark_dirty(title_id, DIRTY_PAINT);
            }
        },
    )
}

/// Binds a reactive `Effect` animating a centered modal backdrop and dialog card between open and closed states.
///
/// # Arguments
///
/// - `SceneHandle` - Retained scene tree handle.
/// - `Signal<bool>` - Reactive open state signal.
/// - `NodeId` - Full-viewport backdrop portal node handle.
/// - `NodeId` - Centered dialog card node handle.
/// - `bool` - Initial open state at mount time.
///
/// # Returns
///
/// - `Effect` - Active reactive effect handle owned by the caller's `Scope`.
#[must_use]
pub(crate) fn bind_modal_open_effect(
    handle: SceneHandle,
    open: Signal<bool>,
    backdrop: NodeId,
    card: NodeId,
    init_open: bool,
) -> Effect {
    let prev_open: Cell<bool> = Cell::new(init_open);
    Effect::new(move || {
        let is_open: bool = open.get();
        if prev_open.replace(is_open) == is_open {
            return;
        }
        handle.with_write(
            |tree: &mut SceneTree| {
                let dur: f32 = motion_duration(MOTION_STANDARD_SECS);
                if is_open {
                    let was_visible: bool = !is_node_hidden(tree, backdrop);
                    let start_bg_op: f32 = if was_visible {
                        read_node_opacity(tree, backdrop, 0.0)
                    } else {
                        0.0
                    };
                    let (op, tx, ty, sc): (f32, f32, f32, f32) = if was_visible {
                        read_node_paint_state(tree, card, (0.0, 0.0, 18.0, 0.93))
                    } else {
                        (0.0, 0.0, 18.0, 0.93)
                    };
                    let skip_bg_fade: bool = was_visible && (1.0 - start_bg_op).abs() < 0.01;
                    if skip_bg_fade {
                        tree.cancel_subtree_transitions(card);
                    } else {
                        tree.cancel_subtree_transitions(backdrop);
                    }
                    let mut backdrop_changed: bool = !skip_bg_fade;
                    if let Some(bd_node) = tree.get_node_mut(backdrop) {
                        let style: &mut Style = bd_node.get_mut_style();
                        if style.get_layout().get_display() != Display::Flex {
                            let _: &mut LayoutStyle =
                                style.get_mut_layout().set_display(Display::Flex);
                            backdrop_changed = true;
                        }
                        if style.get_paint().get_pointer_events() != PointerEvents::Auto {
                            let _: &mut PaintStyle = style
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::Auto);
                            backdrop_changed = true;
                        }
                        let _: &mut PaintStyle =
                            style.get_mut_paint().set_transform(Transform2D::default());
                    }
                    if backdrop_changed {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(backdrop, dirty_l | DIRTY_PAINT);
                    }
                    if !skip_bg_fade {
                        tree.start_transition(
                            *NodeTransition::fade(backdrop, start_bg_op, 1.0, dur, false)
                                .set_easing(MOTION_EASE_ENTER),
                        );
                    }
                    let mut enter_tr: NodeTransition = NodeTransition::modal_enter(card);
                    let _: &mut NodeTransition = enter_tr
                        .set_duration(dur.max(0.016))
                        .set_from_opacity(op.clamp(0.0, 1.0))
                        .set_to_opacity(1.0)
                        .set_from_tx(tx)
                        .set_from_ty(ty)
                        .set_to_tx(0.0)
                        .set_to_ty(0.0)
                        .set_from_scale(sc.clamp(0.05, 4.0))
                        .set_to_scale(1.0)
                        .set_easing(MOTION_EASE_ENTER);
                    tree.start_transition(enter_tr);
                } else {
                    if is_node_hidden(tree, backdrop) {
                        if let Some(bd_node) = tree.get_node_mut(backdrop) {
                            let _: &mut PaintStyle = bd_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::None);
                        }
                        tree.clear_subtree_hover(backdrop);
                        return;
                    }
                    let cur_bg_op: f32 = read_node_opacity(tree, backdrop, 1.0);
                    let (op, tx, ty, sc): (f32, f32, f32, f32) =
                        read_node_paint_state(tree, card, (1.0, 0.0, 0.0, 1.0));
                    tree.cancel_subtree_transitions(backdrop);
                    tree.clear_subtree_hover(backdrop);
                    if let Some(bd_node) = tree.get_node_mut(backdrop) {
                        let _: &mut PaintStyle = bd_node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_pointer_events(PointerEvents::None);
                        tree.mark_dirty(backdrop, DIRTY_PAINT);
                    }
                    tree.start_transition(
                        *NodeTransition::fade(backdrop, cur_bg_op, 0.0, dur, true)
                            .set_easing(MOTION_EASE_EXIT),
                    );
                    let mut exit_tr: NodeTransition = NodeTransition::modal_exit(card);
                    let _: &mut NodeTransition = exit_tr
                        .set_duration(dur.max(0.016))
                        .set_from_opacity(op.clamp(0.0, 1.0))
                        .set_to_opacity(0.0)
                        .set_from_tx(tx)
                        .set_from_ty(ty)
                        .set_to_tx(0.0)
                        .set_to_ty(10.0)
                        .set_from_scale(sc.clamp(0.05, 4.0))
                        .set_to_scale(0.96)
                        .set_easing(MOTION_EASE_EXIT);
                    tree.start_transition(exit_tr);
                }
            },
            (),
        );
    })
}

/// Computes `(default_extent, expanded_extent)` along the active axis for a sliding drawer or sheet.
///
/// # Arguments
///
/// - `Size` - Current logical viewport size.
/// - `SlidingOverlaySpec` - Drawer or sheet axis and sizing descriptor.
///
/// # Returns
///
/// - `(f32, f32)` - Resting and expanded panel extents in logical pixels.
#[must_use]
fn sliding_overlay_extents(viewport: Size, spec: SlidingOverlaySpec) -> (f32, f32) {
    let axis_len: f32 = if spec.is_horizontal {
        viewport.get_width()
    } else {
        viewport.get_height()
    }
    .max(320.0);
    let def_ext: f32 = (axis_len * spec.default_ratio).clamp(spec.default_min, spec.default_max);
    let max_ext: f32 = (axis_len * spec.expanded_ratio)
        .clamp(def_ext + spec.expanded_min_delta, spec.expanded_max);
    (def_ext, max_ext)
}

/// Builds safe-area-aware scroll content padding for a right-edge drawer or bottom sheet.
///
/// # Arguments
///
/// - `SafeAreaInsets` - Active platform safe-area insets.
/// - `bool` - `true` for a right-edge drawer; `false` for a bottom sheet.
///
/// # Returns
///
/// - `Edges` - Content scroll padding respecting outer safe-area insets.
#[must_use]
fn sliding_overlay_scroll_padding(safe: SafeAreaInsets, is_horizontal: bool) -> Edges {
    let pad: Edges = safe_area_edges(safe);
    if is_horizontal {
        Edges::new(
            SPACE_XL + pad.get_top(),
            SPACE_XL + pad.get_right(),
            SPACE_XL + pad.get_bottom(),
            SPACE_SM,
        )
    } else {
        Edges::new(
            SPACE_XS,
            SPACE_XL + pad.get_right(),
            SPACE_XL + pad.get_bottom(),
            SPACE_XL + pad.get_left(),
        )
    }
}

/// Sets the primary-axis layout dimension (`width` for drawer, `height` for sheet) on `layout`.
///
/// # Arguments
///
/// - `&mut LayoutStyle` - Target mutable panel layout style.
/// - `bool` - `true` to assign `width`; `false` to assign `height`.
/// - `Length` - Target primary-axis length value.
fn set_sliding_axis_length(layout: &mut LayoutStyle, is_horizontal: bool, value: Length) {
    let _: &mut LayoutStyle = if is_horizontal {
        layout.set_width(value)
    } else {
        layout.set_height(value)
    };
}

/// Snaps a dragged drawer or sheet panel back to its resting axis offset while preserving cross-axis translation.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Sliding panel node handle.
/// - `bool` - `true` for a horizontal drawer; `false` for a vertical sheet.
fn snap_back_sliding_panel(tree: &mut SceneTree, panel: NodeId, is_horizontal: bool) {
    let (cur_tx, cur_ty): (f32, f32) = read_node_translate(tree, panel);
    let cur_offset: f32 = if is_horizontal { cur_tx } else { cur_ty };
    let (rest_x, rest_y): (f32, f32) = if is_horizontal {
        (0.0, cur_ty)
    } else {
        (cur_tx, 0.0)
    };
    if cur_offset.abs() > 0.5 {
        tree.start_transition(
            *NodeTransition::slide_fade(
                panel,
                Point::new(cur_tx, cur_ty),
                Point::new(rest_x, rest_y),
                1.0,
                1.0,
                motion_duration(MOTION_EMPHASIZED_SECS),
                false,
            )
            .set_easing(MOTION_EASE_ENTER),
        );
    } else if let Some(node_entry) = tree.get_node_mut(panel) {
        let _: &mut PaintStyle = node_entry
            .get_mut_style()
            .get_mut_paint()
            .set_transform(Transform2D::new(rest_x, rest_y, 1.0, 1.0, 0.0));
        tree.mark_dirty(panel, DIRTY_PAINT);
    }
}

/// Attaches drag-to-resize, drag-to-dismiss, scrim click, and Escape/Back dismissal handlers for a sliding drawer or sheet.
///
/// # Arguments
///
/// - `&mut Context` - Active declarative mounting context.
/// - `(NodeId, NodeId, NodeId)` - Tuple of `(scrim, panel, grabber)` scene node handles.
/// - `(Signal<bool>, Signal<bool>, Signal<Size>)` - Tuple of `(open, expanded, viewport)` reactive signals.
/// - `(Rc<Cell<bool>>, Rc<Cell<bool>>)` - Shared `(drag_active, drag_moved)` gesture state flags.
/// - `f32` - Initial resting panel extent in logical pixels.
/// - `SlidingOverlaySpec` - Drawer or sheet axis and sizing descriptor.
fn attach_sliding_overlay_handlers(
    ctx: &mut Context,
    nodes: (NodeId, NodeId, NodeId),
    signals: (Signal<bool>, Signal<bool>, Signal<Size>),
    drag_flags: (Rc<Cell<bool>>, Rc<Cell<bool>>),
    init_def: f32,
    spec: SlidingOverlaySpec,
) {
    let (scrim, panel, grabber): (NodeId, NodeId, NodeId) = nodes;
    let (open, expanded, vp_sig): (Signal<bool>, Signal<bool>, Signal<Size>) = signals;
    let (drag_active, drag_moved): (Rc<Cell<bool>>, Rc<Cell<bool>>) = drag_flags;
    let drag_start: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
    let drag_base_ext: Rc<Cell<f32>> = Rc::new(Cell::new(init_def));
    let drag_down_active: Rc<Cell<bool>> = Rc::clone(&drag_active);
    let drag_down_start: Rc<Cell<f32>> = Rc::clone(&drag_start);
    let drag_down_base: Rc<Cell<f32>> = Rc::clone(&drag_base_ext);
    let drag_down_moved: Rc<Cell<bool>> = Rc::clone(&drag_moved);
    let handle_down: WeakSceneHandle = ctx.get_scene().downgrade();
    ctx.on_pointer_down(grabber, move |ui_event: &Event| {
        if let EventKind::PointerDown(sample_point) = ui_event.get_kind() {
            handle_down.with_write(
                |tree: &mut SceneTree| {
                    tree.cancel_subtree_transitions(panel);
                },
                (),
            );
            let (def_ext, _): (f32, f32) = sliding_overlay_extents(vp_sig.get_untracked(), spec);
            let cur_ext: f32 = handle_down
                .node_screen_bounds(panel)
                .map(|rect: Rect| {
                    if spec.is_horizontal {
                        rect.get_width()
                    } else {
                        rect.get_height()
                    }
                })
                .filter(|extent: &f32| *extent > 40.0)
                .unwrap_or(def_ext);
            let start_pos: f32 = if spec.is_horizontal {
                sample_point.get_x()
            } else {
                sample_point.get_y()
            };
            drag_down_active.set(true);
            drag_down_start.set(start_pos);
            drag_down_base.set(cur_ext);
            drag_down_moved.set(false);
        }
    });
    for target_node in [grabber, panel, scrim].into_iter() {
        let h_move: WeakSceneHandle = ctx.get_scene().downgrade();
        let da_move: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let st_move: Rc<Cell<f32>> = Rc::clone(&drag_start);
        let be_move: Rc<Cell<f32>> = Rc::clone(&drag_base_ext);
        let dm_move: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        ctx.on_pointer_move(target_node, move |interaction_event: &Event| {
            if !da_move.get() {
                return;
            }
            if let EventKind::PointerMove(target_point) = interaction_event.get_kind() {
                let cur_pos: f32 = if spec.is_horizontal {
                    target_point.get_x()
                } else {
                    target_point.get_y()
                };
                let delta: f32 = cur_pos - st_move.get();
                if delta.abs() > 4.0 {
                    dm_move.set(true);
                }
                let (def_ext, max_ext): (f32, f32) =
                    sliding_overlay_extents(vp_sig.get_untracked(), spec);
                let raw_ext: f32 = be_move.get() - delta;
                let (next_ext, offset): (f32, f32) = if raw_ext >= def_ext {
                    (raw_ext.min(max_ext), 0.0)
                } else {
                    (def_ext, (def_ext - raw_ext).max(0.0))
                };
                h_move.with_write(
                    |tree: &mut SceneTree| {
                        let (prev_tx, prev_ty): (f32, f32) = read_node_translate(tree, panel);
                        if let Some(panel_node) = tree.get_node_mut(panel) {
                            let computed_style: &mut Style = panel_node.get_mut_style();
                            set_sliding_axis_length(
                                computed_style.get_mut_layout(),
                                spec.is_horizontal,
                                Length::Number(next_ext),
                            );
                            let next_tr: Transform2D = if spec.is_horizontal {
                                Transform2D::new(offset, prev_ty, 1.0, 1.0, 0.0)
                            } else {
                                Transform2D::new(prev_tx, offset, 1.0, 1.0, 0.0)
                            };
                            let _: &mut PaintStyle =
                                computed_style.get_mut_paint().set_transform(next_tr);
                            let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(panel, layout_dirty | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            }
        });
        let h_cancel: WeakSceneHandle = ctx.get_scene().downgrade();
        let da_cancel: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_cancel: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        ctx.on_pointer_cancel(target_node, move |_: &Event| {
            if !da_cancel.replace(false) {
                return;
            }
            dm_cancel.set(false);
            h_cancel.with_write(
                |tree: &mut SceneTree| {
                    snap_back_sliding_panel(tree, panel, spec.is_horizontal);
                },
                (),
            );
        });
        let h_up: WeakSceneHandle = ctx.get_scene().downgrade();
        let da_up: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let st_up: Rc<Cell<f32>> = Rc::clone(&drag_start);
        ctx.on_pointer_up(target_node, move |event_payload: &Event| {
            if !da_up.replace(false) {
                return;
            }
            let delta: f32 = match event_payload.get_kind() {
                EventKind::PointerUp(vertex_point) => {
                    let end_pos: f32 = if spec.is_horizontal {
                        vertex_point.get_x()
                    } else {
                        vertex_point.get_y()
                    };
                    end_pos - st_up.get()
                }
                _ => 0.0,
            };
            let (def_ext, max_ext): (f32, f32) =
                sliding_overlay_extents(vp_sig.get_untracked(), spec);
            let is_exp: bool = expanded.get_untracked();
            if delta > 52.0 {
                if is_exp && delta < 150.0 {
                    let _: bool = expanded.set_if_changed(false);
                } else {
                    let _: bool = open.set_if_changed(false);
                    return;
                }
            } else if delta < -40.0 {
                let _: bool = expanded.set_if_changed(true);
            }
            let target_ext: f32 = if expanded.get_untracked() {
                max_ext
            } else {
                def_ext
            };
            h_up.with_write(
                |tree: &mut SceneTree| {
                    if let Some(panel_node) = tree.get_node_mut(panel) {
                        set_sliding_axis_length(
                            panel_node.get_mut_style().get_mut_layout(),
                            spec.is_horizontal,
                            Length::Number(target_ext),
                        );
                        let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(panel, layout_dirty | DIRTY_PAINT);
                    }
                    snap_back_sliding_panel(tree, panel, spec.is_horizontal);
                },
                (),
            );
        });
    }
    let scrim_down_moved: Rc<Cell<bool>> = Rc::clone(&drag_moved);
    ctx.on_pointer_down(scrim, move |dispatched_event: &Event| {
        if dispatched_event.get_target() == scrim {
            scrim_down_moved.set(false);
        }
    });
    ctx.on_click(scrim, move |event_item: &Event| {
        if drag_moved.replace(false) {
            return;
        }
        if event_item.get_target() == scrim {
            let _: bool = open.set_if_changed(false);
        }
    });
    attach_floating_portal_close_keys(ctx, open, &[scrim, panel]);
}

/// Mounts and binds a shared drag-to-dismiss sliding overlay portal used by `EuvDrawer` and `EuvSheet`.
///
/// # Arguments
///
/// - `Signal<bool>` - Reactive open state signal.
/// - `String` - Header title text.
/// - `NodeId` - Mounted body child node handle.
/// - `ThemeTokens` - Active base theme tokens.
/// - `SlidingOverlaySpec` - Drawer or sheet axis, stack name, and sizing descriptor.
/// - `Option<Style>` - Optional top-level root style override.
/// - `&EuvPartStyles` - Sub-part style overrides for backdrop, panel, handle, body, and title.
///
/// # Returns
///
/// - `NodeId` - Mounted root scrim `NodeKind::Portal` handle.
#[must_use]
pub(crate) fn render_sliding_overlay(
    open: Signal<bool>,
    title_owned: String,
    body: NodeId,
    base_tokens: ThemeTokens,
    spec: SlidingOverlaySpec,
    root_style: Option<Style>,
    parts: &EuvPartStyles,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
    let theme_palette: ThemePalette = init_tok.get_palette();
    let geometry: ThemeGeometry = init_tok.get_geometry();
    let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
    let scrim_ov: Option<Style> = EuvPartStyles::combine_optional(
        EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Overlay),
            parts.get(EuvUiPart::Backdrop),
        ),
        parts.root_override(root_style),
    );
    let panel_ov: Option<Style> =
        EuvPartStyles::combine_optional(parts.get(EuvUiPart::Panel), parts.get(EuvUiPart::Dialog));
    let handle_ov: Option<Style> = parts.get(EuvUiPart::Handle);
    let body_ov: Option<Style> =
        EuvPartStyles::combine_optional(parts.get(EuvUiPart::Body), parts.get(EuvUiPart::Content));
    let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let app_state_sig: Signal<AppState> = ctx.get_app_state();
    let init_safe: SafeAreaInsets = safe_sig.get_untracked();
    let (init_def, _): (f32, f32) = sliding_overlay_extents(vp_sig.get_untracked(), spec);
    let init_open: bool = open.get_untracked();
    let expanded: Signal<bool> = Signal::new(false);
    let drag_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let drag_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let mut panel: NodeId = NodeId::default();
    let mut grabber: NodeId = NodeId::default();
    let mut grabber_pill: NodeId = NodeId::default();
    let mut content_scroll: NodeId = NodeId::default();
    let mut title_node: NodeId = NodeId::default();
    let axis_dir: FlexDirection = if spec.is_horizontal {
        FlexDirection::Row
    } else {
        FlexDirection::Column
    };
    let portal_style: Style = style! {
        Flex::Direction(axis_dir)
        Layout::Display(if init_open { Display::Flex } else { Display::None })
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::JustifyContent(JustifyContent::End)
        Paint::Background(theme_palette.get_overlay())
        Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER))
    }
    .with_overrides(scrim_ov);
    let mut panel_style: Style = style! {
        Flex::Direction(axis_dir)
        Paint::Background(card_s.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
        Layout::Overflow(Overflow::Hidden)
        Interact::StopEvent(Toggle::On)
    };
    if spec.is_horizontal {
        let _: &mut LayoutStyle = panel_style
            .get_mut_layout()
            .set_width(Length::Number(init_def))
            .set_max_width(Length::Percent(94.0))
            .set_height(Length::Percent(100.0));
    } else {
        let sheet_r: f32 = geometry.get_radius_xl();
        let _: &mut LayoutStyle = panel_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(init_def))
            .set_max_height(Length::Percent(90.0));
        let _: &mut PaintStyle = panel_style
            .get_mut_paint()
            .set_radius(CornerRadius::new(sheet_r, sheet_r, 0.0, 0.0));
    }
    panel_style = panel_style.with_overrides(panel_ov);
    let grabber_style: Style = style! {
        Width::Size(if spec.is_horizontal { Length::Number(22.0) } else { Length::Percent(100.0) })
        Height::Size(if spec.is_horizontal { Length::Percent(100.0) } else { Length::Number(28.0) })
        Flex::Shrink(FlexFactor::None)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Interact::Cursor(if spec.is_horizontal { CursorIcon::EwResize } else { CursorIcon::NsResize })
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
    };
    let pill_style: Style = style! {
        Width::Size(Length::Number(if spec.is_horizontal { 4.0 } else { 46.0 }))
        Height::Size(Length::Number(if spec.is_horizontal { 46.0 } else { 5.0 }))
        Paint::Radius(Length::Number(RADIUS_PILL))
        Paint::Background(theme_palette.get_muted_foreground().with_alpha(128))
    }
    .with_overrides(handle_ov);
    let mut scroll_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Flex::Grow(FlexFactor::One)
        Flex::Shrink(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Space::Padding(sliding_overlay_scroll_padding(init_safe, spec.is_horizontal))
        Space::Gap(Length::Number(SPACE_MD))
        Interact::StopScroll(Toggle::On)
    };
    if spec.is_horizontal {
        let _: &mut LayoutStyle = scroll_style
            .get_mut_layout()
            .set_min_width(Length::Number(0.0))
            .set_height(Length::Percent(100.0));
    } else {
        let _: &mut LayoutStyle = scroll_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
    }
    scroll_style = scroll_style.with_overrides(body_ov);
    let title_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(geometry.get_font_heading()))
        Text::Weight(FontWeight::Bold)
        Text::Color(card_s.get_fg())
    }
    .with_overrides(title_ov);
    let scrim: NodeId = view! {
        portal {
            style: portal_style
            view {
                node_ref: panel
                style: panel_style
                role: A11yRole::Dialog
                a11y_label: title_owned.clone()
                a11y_modal: true
                row {
                    node_ref: grabber
                    style: grabber_style
                    a11y_hidden: true
                    view {
                        node_ref: grabber_pill
                        style: pill_style
                    }
                }
                scroll {
                    node_ref: content_scroll
                    style: scroll_style
                    a11y_label: title_owned.clone()
                    text {
                        node_ref: title_node
                        style: title_style
                        role: A11yRole::Heading
                        a11y_label: title_owned.clone()
                        a11y_heading_level: 2
                        { title_owned.clone() }
                    }
                    { body }
                }
            }
        }
    };
    attach_sliding_overlay_handlers(
        &mut ctx,
        (scrim, panel, grabber),
        (open, expanded, vp_sig),
        (Rc::clone(&drag_active), Rc::clone(&drag_moved)),
        init_def,
        spec,
    );
    let handle: SceneHandle = ctx.get_scene().clone();
    let handle_dim: SceneHandle = handle.clone();
    let handle_safe: SceneHandle = handle.clone();
    let handle_state: SceneHandle = handle.clone();
    let handle_theme: SceneHandle = handle.clone();
    let da_close: Rc<Cell<bool>> = Rc::clone(&drag_active);
    let dm_close: Rc<Cell<bool>> = Rc::clone(&drag_moved);
    let prev_open: Cell<bool> = Cell::new(init_open);
    let has_live_theme: bool = UiThemeState::active().is_some();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(open, spec.overlay_name, Z_INDEX_DRAWER);
        let _: Effect = bind_overlay_card_theme_effect(
            base_tokens,
            init_tok.key(),
            handle_theme,
            (Some(scrim), panel, Some(title_node), Some(grabber_pill)),
            (scrim_ov, panel_ov, title_ov, handle_ov),
            true,
        );
        let _: Effect = Effect::new(move || {
            let next_pad: Edges =
                sliding_overlay_scroll_padding(safe_sig.get(), spec.is_horizontal);
            handle_safe.with_write(
                |tree: &mut SceneTree| {
                    if let Some(scroll_node) = tree.get_node_mut(content_scroll)
                        && scroll_node.style_ref().get_layout().get_padding() != next_pad
                    {
                        let _: &mut LayoutStyle = scroll_node
                            .get_mut_style()
                            .get_mut_layout()
                            .set_padding(next_pad);
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(content_scroll, dirty_l | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        let _: Effect = Effect::new(move || {
            if app_state_sig.get() != AppState::Active && drag_active.replace(false) {
                drag_moved.set(false);
                handle_state.with_write(
                    |tree: &mut SceneTree| {
                        let (cur_tx, cur_ty): (f32, f32) = read_node_translate(tree, panel);
                        let next_tr: Transform2D = if spec.is_horizontal {
                            Transform2D::new(0.0, cur_ty, 1.0, 1.0, 0.0)
                        } else {
                            Transform2D::new(cur_tx, 0.0, 1.0, 1.0, 0.0)
                        };
                        if let Some(panel_node) = tree.get_node_mut(panel) {
                            let _: &mut PaintStyle = panel_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_transform(next_tr);
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            }
        });
        let _: Effect = Effect::new(move || {
            let (def_ext, max_ext): (f32, f32) = sliding_overlay_extents(vp_sig.get(), spec);
            let is_exp: bool = expanded.get();
            if !open.get_untracked() {
                return;
            }
            let target_ext: f32 = if is_exp { max_ext } else { def_ext };
            handle_dim.with_write(
                |tree: &mut SceneTree| {
                    let next_len: Length = Length::Number(target_ext);
                    let changed: bool = if let Some(panel_node) = tree.get_node_mut(panel) {
                        let cur_len: Length = if spec.is_horizontal {
                            panel_node.style_ref().get_layout().get_width()
                        } else {
                            panel_node.style_ref().get_layout().get_height()
                        };
                        if cur_len != next_len {
                            let style: &mut Style = panel_node.get_mut_style();
                            set_sliding_axis_length(
                                style.get_mut_layout(),
                                spec.is_horizontal,
                                next_len,
                            );
                            let _: &mut PaintStyle =
                                style.get_mut_paint().set_transform(Transform2D::default());
                            true
                        } else {
                            false
                        }
                    } else {
                        false
                    };
                    if changed {
                        tree.cancel_subtree_transitions(panel);
                        let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(panel, layout_dirty | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        Effect::new(move || {
            let is_open: bool = open.get();
            if prev_open.replace(is_open) == is_open {
                return;
            }
            let _: bool = expanded.set_if_changed(false);
            let (def_ext, _): (f32, f32) = sliding_overlay_extents(vp_sig.get_untracked(), spec);
            if !is_open {
                da_close.set(false);
                dm_close.set(false);
            }
            handle.with_write(
                |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    if is_open {
                        let was_visible: bool = !is_node_hidden(tree, scrim);
                        let start_scrim_op: f32 = if was_visible {
                            read_node_opacity(tree, scrim, 0.0)
                        } else {
                            0.0
                        };
                        let (cur_tx, cur_ty): (f32, f32) = read_node_translate(tree, panel);
                        let start_off: f32 = if was_visible {
                            if spec.is_horizontal { cur_tx } else { cur_ty }
                        } else {
                            def_ext
                        };
                        let start_pt: Point = if spec.is_horizontal {
                            Point::new(start_off, 0.0)
                        } else {
                            Point::new(0.0, start_off)
                        };
                        tree.cancel_subtree_transitions(scrim);
                        if let Some(scrim_node) = tree.get_node_mut(scrim) {
                            let style: &mut Style = scrim_node.get_mut_style();
                            let _: &mut LayoutStyle =
                                style.get_mut_layout().set_display(Display::Flex);
                            let _: &mut PaintStyle = style
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::Auto)
                                .set_transform(Transform2D::default());
                        }
                        if let Some(panel_node) = tree.get_node_mut(panel) {
                            let style: &mut Style = panel_node.get_mut_style();
                            set_sliding_axis_length(
                                style.get_mut_layout(),
                                spec.is_horizontal,
                                Length::Number(def_ext),
                            );
                            let _: &mut PaintStyle = style.get_mut_paint().set_opacity(1.0);
                        }
                        tree.mark_dirty(scrim, dirty_l | DIRTY_PAINT);
                        let enter_dur: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                        tree.start_transition(
                            *NodeTransition::fade(scrim, start_scrim_op, 1.0, enter_dur, false)
                                .set_easing(MOTION_EASE_ENTER),
                        );
                        tree.start_transition(
                            *NodeTransition::slide_fade(
                                panel,
                                start_pt,
                                Point::new(0.0, 0.0),
                                1.0,
                                1.0,
                                enter_dur,
                                false,
                            )
                            .set_easing(MOTION_EASE_ENTER),
                        );
                    } else {
                        if is_node_hidden(tree, scrim) {
                            if let Some(scrim_node) = tree.get_node_mut(scrim) {
                                let _: &mut PaintStyle = scrim_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            tree.clear_subtree_hover(scrim);
                            return;
                        }
                        let cur_scrim_op: f32 = read_node_opacity(tree, scrim, 1.0);
                        let (cur_tx, cur_ty): (f32, f32) = read_node_translate(tree, panel);
                        let cur_off: f32 = if spec.is_horizontal { cur_tx } else { cur_ty };
                        let panel_ext: f32 = tree
                            .get_node(panel)
                            .map(|node: &SceneNode| {
                                let bounds: Rect = node.get_layout_box().get_bounds();
                                let bounds_ext: f32 = if spec.is_horizontal {
                                    bounds.get_width()
                                } else {
                                    bounds.get_height()
                                };
                                let lay_len: Length = if spec.is_horizontal {
                                    node.style_ref().get_layout().get_width()
                                } else {
                                    node.style_ref().get_layout().get_height()
                                };
                                let lay_ext: f32 = match lay_len {
                                    Length::Number(px) if px > 40.0 => px,
                                    _ => def_ext,
                                };
                                if bounds_ext > 40.0 {
                                    bounds_ext
                                } else {
                                    lay_ext
                                }
                            })
                            .unwrap_or(def_ext);
                        tree.cancel_subtree_transitions(scrim);
                        tree.clear_subtree_hover(scrim);
                        if let Some(scrim_node) = tree.get_node_mut(scrim) {
                            let _: &mut PaintStyle = scrim_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::None);
                            tree.mark_dirty(scrim, DIRTY_PAINT);
                        }
                        let rem_frac: f32 =
                            ((panel_ext - cur_off).max(0.0) / panel_ext.max(1.0)).clamp(0.25, 1.0);
                        let exit_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                        let exit_dur: f32 =
                            (exit_base * rem_frac).clamp(exit_base.min(0.08), exit_base);
                        if exit_dur <= MOTION_REDUCED_SECS {
                            if let Some(scrim_node) = tree.get_node_mut(scrim) {
                                let style: &mut Style = scrim_node.get_mut_style();
                                let _: &mut LayoutStyle =
                                    style.get_mut_layout().set_display(Display::None);
                                let _: &mut PaintStyle = style
                                    .get_mut_paint()
                                    .set_opacity(0.0)
                                    .set_transform(Transform2D::default());
                            }
                            if let Some(panel_node) = tree.get_node_mut(panel) {
                                let _: &mut PaintStyle = panel_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
                            }
                            tree.mark_dirty(scrim, dirty_l | DIRTY_PAINT);
                            return;
                        }
                        let end_pt: Point = if spec.is_horizontal {
                            Point::new(panel_ext, cur_ty)
                        } else {
                            Point::new(cur_tx, panel_ext)
                        };
                        tree.start_transition(
                            *NodeTransition::fade(scrim, cur_scrim_op, 0.0, exit_dur, true)
                                .set_easing(MOTION_EASE_EXIT),
                        );
                        tree.start_transition(
                            *NodeTransition::slide_fade(
                                panel,
                                Point::new(cur_tx, cur_ty),
                                end_pt,
                                1.0,
                                1.0,
                                exit_dur,
                                false,
                            )
                            .set_easing(MOTION_EASE_EXIT),
                        );
                    }
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if has_live_theme {
                mark_theme_owned(tree, &[scrim, panel, grabber_pill, title_node]);
            }
            tree.attach_scope(scrim, scope);
        },
        (),
    );
    scrim
}
