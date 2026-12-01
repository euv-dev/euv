use super::*;

/// Declarative `#[component]` implementation for `EuvDrawer`.
#[component]
/// Inherent implementation of [`EuvDrawer`].
impl EuvDrawer {
    /// Renders `EuvDrawer` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let init_vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
        let init_def_w: f32 = (init_vp_w * 0.80).clamp(240.0, 340.0);
        let open: Signal<bool> = self.get_open();
        let body: NodeId = self.get_body();
        let Self { title, .. } = self;
        let title_owned: String = title.clone();
        let init_open: bool = open.get_untracked();
        let expanded: Signal<bool> = Signal::new(false);
        let drag_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_start_x: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
        let drag_base_w: Rc<Cell<f32>> = Rc::new(Cell::new(init_def_w));
        let drag_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let mut panel: NodeId = NodeId::default();
        let mut grabber: NodeId = NodeId::default();
        let mut grabber_pill: NodeId = NodeId::default();
        let mut drawer_scroll: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let scrim: NodeId = view! {
            portal {
                style: {
                    Style::default().row()
                    display: if init_open { Display::Flex } else { Display::None }
                    position: Position::Fixed
                    inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    width: Length::Percent(100.0)
                    height: Length::Percent(100.0)
                    justify: JustifyContent::End
                    background: p.get_overlay()
                    pointer_events: if init_open { PointerEvents::Auto } else { PointerEvents::None }
                    stop_scroll_propagation: true
                    z_index: Z_INDEX_DRAWER
                }
                row {
                    node_ref: panel
                    style: {
                        width: Length::Px(init_def_w)
                        max_width: Length::Percent(94.0)
                        height: Length::Percent(100.0)
                        background: card_s.get_bg()
                        border: (g.get_border_width(), card_s.get_border())
                        shadow: g.get_shadow_lg()
                        overflow: Overflow::Hidden
                    }
                    row {
                        node_ref: grabber
                        style: {
                            width: Length::Px(22.0)
                            height: Length::Percent(100.0)
                            flex_shrink: 0.0
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            cursor: CursorIcon::EwResize
                            stop_scroll_propagation: true
                            stop_event_propagation: true
                        }
                        view {
                            node_ref: grabber_pill
                            style: {
                                width: Length::Px(4.0)
                                height: Length::Px(46.0)
                                radius: RADIUS_PILL
                                background: p.get_muted_foreground().with_alpha(128)
                            }
                        }
                    }
                    scroll {
                        node_ref: drawer_scroll
                        style: {
                            Style::default().column()
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            min_height: Length::Px(0.0)
                            height: Length::Percent(100.0)
                            padding: Edges::new(
                                SPACE_XL + init_safe.get_top(),
                                SPACE_XL + init_safe.get_right(),
                                SPACE_XL + init_safe.get_bottom(),
                                SPACE_SM
                            )
                            gap: SPACE_MD
                            stop_scroll_propagation: true
                        }
                        text {
                            node_ref: title_node
                            style: {
                                width: Length::Percent(100.0)
                                font_size: g.get_font_heading()
                                font_weight: FontWeight::Bold
                                color: card_s.get_fg()
                            }
                            { title_owned }
                        }
                        { body }
                    }
                }
            }
        };
        let drag_down_active: Rc<Cell<bool>> = drag_active.clone();
        let drag_down_x: Rc<Cell<f32>> = drag_start_x.clone();
        let drag_down_w: Rc<Cell<f32>> = drag_base_w.clone();
        let drag_down_moved: Rc<Cell<bool>> = drag_moved.clone();
        let handle_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(grabber, move |ev: &UiEvent| {
            if let UiEventKind::PointerDown(pt) = ev.get_kind() {
                handle_down.with_write(
                    |tree: &mut SceneTree| {
                        tree.cancel_subtree_transitions(panel);
                    },
                    (),
                );
                let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                let def_w: f32 = (vp_w * 0.80).clamp(240.0, 340.0);
                let cur_w: f32 = handle_down
                    .node_screen_bounds(panel)
                    .map(|r: Rect| r.get_width())
                    .filter(|w: &f32| *w > 40.0)
                    .unwrap_or(def_w);
                drag_down_active.set(true);
                drag_down_x.set(pt.get_x());
                drag_down_w.set(cur_w);
                drag_down_moved.set(false);
            }
        });
        for target_node in [grabber, panel, scrim].into_iter() {
            let h_move: SceneHandle = ctx.get_scene().clone();
            let da_move: Rc<Cell<bool>> = drag_active.clone();
            let sx_move: Rc<Cell<f32>> = drag_start_x.clone();
            let bw_move: Rc<Cell<f32>> = drag_base_w.clone();
            let dm_move: Rc<Cell<bool>> = drag_moved.clone();
            ctx.on_pointer_move(target_node, move |ev: &UiEvent| {
                if !da_move.get() {
                    return;
                }
                if let UiEventKind::PointerMove(pt) = ev.get_kind() {
                    let dx: f32 = pt.get_x() - sx_move.get();
                    if dx.abs() > 4.0 {
                        dm_move.set(true);
                    }
                    let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                    let def_w: f32 = (vp_w * 0.80).clamp(240.0, 340.0);
                    let max_w: f32 = (vp_w * 0.92).clamp(def_w + 40.0, 560.0);
                    let raw_w: f32 = bw_move.get() - dx;
                    let (next_w, tx): (f32, f32) = if raw_w >= def_w {
                        (raw_w.min(max_w), 0.0)
                    } else {
                        (def_w, (def_w - raw_w).max(0.0))
                    };
                    h_move.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(panel) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_width(Length::Px(next_w));
                                st.get_mut_paint()
                                    .set_transform(Transform2D::new(tx, 0.0, 1.0, 1.0, 0.0));
                                let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(panel, layout_dirty | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let h_cancel: SceneHandle = ctx.get_scene().clone();
            let da_cancel: Rc<Cell<bool>> = drag_active.clone();
            let dm_cancel: Rc<Cell<bool>> = drag_moved.clone();
            ctx.on_pointer_cancel(target_node, move |_: &UiEvent| {
                if !da_cancel.replace(false) {
                    return;
                }
                dm_cancel.set(false);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        let cur_tx: f32 = tree
                            .get_node(panel)
                            .map(|n: &SceneNode| {
                                n.style_ref().get_paint().get_transform().get_translate_x()
                            })
                            .unwrap_or(0.0);
                        if cur_tx.abs() > 0.5 {
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(cur_tx, 0.0),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        } else if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let h_up: SceneHandle = ctx.get_scene().clone();
            let da_up: Rc<Cell<bool>> = drag_active.clone();
            let sx_up: Rc<Cell<f32>> = drag_start_x.clone();
            ctx.on_pointer_up(target_node, move |ev: &UiEvent| {
                if !da_up.replace(false) {
                    return;
                }
                let dx: f32 = match ev.get_kind() {
                    UiEventKind::PointerUp(pt) => pt.get_x() - sx_up.get(),
                    _ => 0.0,
                };
                let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                let def_w: f32 = (vp_w * 0.80).clamp(240.0, 340.0);
                let max_w: f32 = (vp_w * 0.92).clamp(def_w + 40.0, 560.0);
                let is_exp: bool = expanded.get_untracked();
                if dx > 52.0 {
                    if is_exp && dx < 150.0 {
                        let _: bool = expanded.set_if_changed(false);
                    } else {
                        let _: bool = open.set_if_changed(false);
                        return;
                    }
                } else if dx < -40.0 {
                    let _: bool = expanded.set_if_changed(true);
                }
                let target_w: f32 = if expanded.get_untracked() {
                    max_w
                } else {
                    def_w
                };
                h_up.with_write(
                    |tree: &mut SceneTree| {
                        let cur_tx: f32 = tree
                            .get_node(panel)
                            .map(|n: &SceneNode| {
                                n.style_ref().get_paint().get_transform().get_translate_x()
                            })
                            .unwrap_or(0.0);
                        if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Px(target_w));
                            let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(panel, layout_dirty | DIRTY_PAINT);
                        }
                        if cur_tx.abs() > 0.5 {
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(cur_tx, 0.0),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        } else if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
        }
        let scrim_down_moved: Rc<Cell<bool>> = drag_moved.clone();
        ctx.on_pointer_down(scrim, move |ev: &UiEvent| {
            if ev.get_target() == scrim {
                scrim_down_moved.set(false);
            }
        });
        let click_moved: Rc<Cell<bool>> = drag_moved.clone();
        ctx.on_click(scrim, move |ev: &UiEvent| {
            if click_moved.replace(false) {
                return;
            }
            if ev.get_target() == scrim {
                let _: bool = open.set_if_changed(false);
            }
        });
        for key_target in [scrim, panel].into_iter() {
            ctx.on_key(key_target, move |ev: &UiEvent| {
                if matches!(
                    ev.get_kind(),
                    UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && open.get_untracked()
                {
                    let _: bool = open.set_if_changed(false);
                }
            });
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_dim: SceneHandle = handle.clone();
        let handle_safe: SceneHandle = handle.clone();
        let handle_state: SceneHandle = handle.clone();
        let handle_theme: SceneHandle = handle.clone();
        let da_close: Rc<Cell<bool>> = drag_active.clone();
        let dm_close: Rc<Cell<bool>> = drag_moved.clone();
        let da_state: Rc<Cell<bool>> = drag_active;
        let dm_state: Rc<Cell<bool>> = drag_moved;
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(open, DRAWER_OVERLAY_NAME, Z_INDEX_DRAWER);
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(tok.key());
                if prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(scrim) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(scrim, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(grabber_pill) {
                            n.get_mut_style().get_mut_paint().set_background(Some(
                                live_p.get_muted_foreground().with_alpha(128),
                            ));
                            tree.mark_dirty(grabber_pill, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(title_node) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(live_card.get_fg());
                            tree.mark_dirty(title_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let safe: SafeAreaInsets = safe_sig.get();
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(drawer_scroll) {
                            n.get_mut_style().get_mut_layout().set_padding(Edges::new(
                                SPACE_XL + safe.get_top(),
                                SPACE_XL + safe.get_right(),
                                SPACE_XL + safe.get_bottom(),
                                SPACE_SM,
                            ));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(drawer_scroll, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active && da_state.replace(false) {
                    dm_state.set(false);
                    handle_state.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(panel) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
                                tree.mark_dirty(panel, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let _: Effect = Effect::new(move || {
                let vp_w: f32 = vp_sig.get().get_width().max(320.0);
                let is_exp: bool = expanded.get();
                if !open.get_untracked() {
                    return;
                }
                let def_w: f32 = (vp_w * 0.80).clamp(240.0, 340.0);
                let max_w: f32 = (vp_w * 0.92).clamp(def_w + 40.0, 560.0);
                let target_w: f32 = if is_exp { max_w } else { def_w };
                handle_dim.with_write(
                    |tree: &mut SceneTree| {
                        let next_len: Length = Length::Px(target_w);
                        let changed: bool = if let Some(n) = tree.get_node_mut(panel) {
                            if n.style_ref().get_layout().get_width() != next_len {
                                n.get_mut_style().get_mut_layout().set_width(next_len);
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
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
                let was_open: bool = prev_open.replace(is_open);
                if is_open == was_open {
                    return;
                }
                if is_open {
                    let _: bool = expanded.set_if_changed(false);
                    let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                    let def_w: f32 = (vp_w * 0.80).clamp(240.0, 340.0);
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_visible: bool =
                                tree.get_node(scrim).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let start_scrim_op: f32 = if was_visible {
                                tree.get_node(scrim)
                                    .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let start_tx: f32 = if was_visible {
                                tree.get_node(panel)
                                    .map(|n: &SceneNode| {
                                        n.style_ref().get_paint().get_transform().get_translate_x()
                                    })
                                    .unwrap_or(def_w)
                            } else {
                                def_w
                            };
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(n) = tree.get_node_mut(scrim) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_transform(Transform2D::default());
                            }
                            if let Some(n) = tree.get_node_mut(panel) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_width(Length::Px(def_w));
                                st.get_mut_paint().set_opacity(1.0);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(scrim, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::fade(
                                    scrim,
                                    start_scrim_op,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(start_tx, 0.0),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    da_close.set(false);
                    dm_close.set(false);
                    let _: bool = expanded.set_if_changed(false);
                    let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                    let def_w: f32 = (vp_w * 0.80).clamp(240.0, 340.0);
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool =
                                tree.get_node(scrim).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                if let Some(n) = tree.get_node_mut(scrim) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_scrim_op: f32 = tree
                                .get_node(scrim)
                                .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                .unwrap_or(1.0);
                            let (cur_tx, panel_w): (f32, f32) = tree
                                .get_node(panel)
                                .map(|n: &SceneNode| {
                                    let tx: f32 =
                                        n.style_ref().get_paint().get_transform().get_translate_x();
                                    let bounds_w: f32 = n.get_layout_box().get_bounds().get_width();
                                    let lay_w: f32 = match n.style_ref().get_layout().get_width() {
                                        Length::Px(px) if px > 40.0 => px,
                                        _ => def_w,
                                    };
                                    let w: f32 = if bounds_w > 40.0 { bounds_w } else { lay_w };
                                    (tx, w)
                                })
                                .unwrap_or((0.0, def_w));
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(n) = tree.get_node_mut(scrim) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(scrim, DIRTY_PAINT);
                            }
                            let rem_frac: f32 =
                                ((panel_w - cur_tx).max(0.0) / panel_w.max(1.0)).clamp(0.25, 1.0);
                            let exit_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                            let exit_dur: f32 =
                                (exit_base * rem_frac).clamp(exit_base.min(0.08), exit_base);
                            tree.start_transition(
                                NodeTransition::fade(scrim, cur_scrim_op, 0.0, exit_dur, true)
                                    .with_easing(MOTION_EASE_EXIT),
                            );
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(cur_tx, 0.0),
                                    Point::new(panel_w, 0.0),
                                    1.0,
                                    1.0,
                                    exit_dur,
                                    false,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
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
}

/// Declarative `#[component]` implementation for `EuvSheet`.
#[component]
/// Inherent implementation of [`EuvSheet`].
impl EuvSheet {
    /// Renders `EuvSheet` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let init_vp_h: f32 = vp_sig.get_untracked().get_height().max(320.0);
        let init_def_h: f32 = (init_vp_h * 0.44).clamp(240.0, 360.0);
        let open: Signal<bool> = self.get_open();
        let body: NodeId = self.get_body();
        let Self { title, .. } = self;
        let title_owned: String = title.clone();
        let init_open: bool = open.get_untracked();
        let expanded: Signal<bool> = Signal::new(false);
        let drag_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_start_y: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
        let drag_base_h: Rc<Cell<f32>> = Rc::new(Cell::new(init_def_h));
        let drag_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let mut panel: NodeId = NodeId::default();
        let mut grabber: NodeId = NodeId::default();
        let mut grabber_pill: NodeId = NodeId::default();
        let mut sheet_scroll: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let sheet_r: f32 = g.get_radius_xl();
        let mut sheet_panel_base: Style = Style::default().column();
        sheet_panel_base
            .get_mut_paint()
            .set_radius(CornerRadius::new(sheet_r, sheet_r, 0.0, 0.0));
        let scrim: NodeId = view! {
            portal {
                style: {
                    Style::default().column()
                    display: if init_open { Display::Flex } else { Display::None }
                    position: Position::Fixed
                    inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    width: Length::Percent(100.0)
                    height: Length::Percent(100.0)
                    justify: JustifyContent::End
                    background: p.get_overlay()
                    pointer_events: if init_open { PointerEvents::Auto } else { PointerEvents::None }
                    stop_scroll_propagation: true
                    z_index: Z_INDEX_DRAWER
                }
                column {
                    node_ref: panel
                    style: {
                        sheet_panel_base
                        width: Length::Percent(100.0)
                        height: Length::Px(init_def_h)
                        max_height: Length::Percent(90.0)
                        background: card_s.get_bg()
                        border: (g.get_border_width(), card_s.get_border())
                        shadow: g.get_shadow_lg()
                        overflow: Overflow::Hidden
                    }
                    row {
                        node_ref: grabber
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(28.0)
                            flex_shrink: 0.0
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            cursor: CursorIcon::NsResize
                            stop_scroll_propagation: true
                            stop_event_propagation: true
                        }
                        view {
                            node_ref: grabber_pill
                            style: {
                                width: Length::Px(46.0)
                                height: Length::Px(5.0)
                                radius: RADIUS_PILL
                                background: p.get_muted_foreground().with_alpha(128)
                            }
                        }
                    }
                    scroll {
                        node_ref: sheet_scroll
                        style: {
                            Style::default().column()
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_height: Length::Px(0.0)
                            width: Length::Percent(100.0)
                            padding: Edges::new(
                                SPACE_SM,
                                SPACE_XL + init_safe.get_right(),
                                SPACE_XL + init_safe.get_bottom(),
                                SPACE_XL + init_safe.get_left()
                            )
                            gap: SPACE_MD
                            stop_scroll_propagation: true
                        }
                        text {
                            node_ref: title_node
                            style: {
                                width: Length::Percent(100.0)
                                font_size: g.get_font_heading()
                                font_weight: FontWeight::Bold
                                color: card_s.get_fg()
                            }
                            { title_owned }
                        }
                        { body }
                    }
                }
            }
        };
        let drag_down_active: Rc<Cell<bool>> = drag_active.clone();
        let drag_down_y: Rc<Cell<f32>> = drag_start_y.clone();
        let drag_down_h: Rc<Cell<f32>> = drag_base_h.clone();
        let drag_down_moved: Rc<Cell<bool>> = drag_moved.clone();
        let handle_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(grabber, move |ev: &UiEvent| {
            if let UiEventKind::PointerDown(pt) = ev.get_kind() {
                handle_down.with_write(
                    |tree: &mut SceneTree| {
                        tree.cancel_subtree_transitions(panel);
                    },
                    (),
                );
                let vp_h: f32 = vp_sig.get_untracked().get_height().max(320.0);
                let def_h: f32 = (vp_h * 0.44).clamp(240.0, 360.0);
                let cur_h: f32 = handle_down
                    .node_screen_bounds(panel)
                    .map(|r: Rect| r.get_height())
                    .filter(|h: &f32| *h > 40.0)
                    .unwrap_or(def_h);
                drag_down_active.set(true);
                drag_down_y.set(pt.get_y());
                drag_down_h.set(cur_h);
                drag_down_moved.set(false);
            }
        });
        for target_node in [grabber, panel, scrim].into_iter() {
            let h_move: SceneHandle = ctx.get_scene().clone();
            let da_move: Rc<Cell<bool>> = drag_active.clone();
            let sy_move: Rc<Cell<f32>> = drag_start_y.clone();
            let bh_move: Rc<Cell<f32>> = drag_base_h.clone();
            let dm_move: Rc<Cell<bool>> = drag_moved.clone();
            ctx.on_pointer_move(target_node, move |ev: &UiEvent| {
                if !da_move.get() {
                    return;
                }
                if let UiEventKind::PointerMove(pt) = ev.get_kind() {
                    let dy: f32 = pt.get_y() - sy_move.get();
                    if dy.abs() > 4.0 {
                        dm_move.set(true);
                    }
                    let vp_h: f32 = vp_sig.get_untracked().get_height().max(320.0);
                    let def_h: f32 = (vp_h * 0.44).clamp(240.0, 360.0);
                    let max_h: f32 = (vp_h * 0.86).clamp(def_h + 60.0, 760.0);
                    let raw_h: f32 = bh_move.get() - dy;
                    let (next_h, ty): (f32, f32) = if raw_h >= def_h {
                        (raw_h.min(max_h), 0.0)
                    } else {
                        (def_h, (def_h - raw_h).max(0.0))
                    };
                    h_move.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(panel) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_height(Length::Px(next_h));
                                st.get_mut_paint()
                                    .set_transform(Transform2D::new(0.0, ty, 1.0, 1.0, 0.0));
                                let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(panel, layout_dirty | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let h_cancel: SceneHandle = ctx.get_scene().clone();
            let da_cancel: Rc<Cell<bool>> = drag_active.clone();
            let dm_cancel: Rc<Cell<bool>> = drag_moved.clone();
            ctx.on_pointer_cancel(target_node, move |_: &UiEvent| {
                if !da_cancel.replace(false) {
                    return;
                }
                dm_cancel.set(false);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        let cur_ty: f32 = tree
                            .get_node(panel)
                            .map(|n: &SceneNode| {
                                n.style_ref().get_paint().get_transform().get_translate_y()
                            })
                            .unwrap_or(0.0);
                        if cur_ty.abs() > 0.5 {
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        } else if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let h_up: SceneHandle = ctx.get_scene().clone();
            let da_up: Rc<Cell<bool>> = drag_active.clone();
            let sy_up: Rc<Cell<f32>> = drag_start_y.clone();
            ctx.on_pointer_up(target_node, move |ev: &UiEvent| {
                if !da_up.replace(false) {
                    return;
                }
                let dy: f32 = match ev.get_kind() {
                    UiEventKind::PointerUp(pt) => pt.get_y() - sy_up.get(),
                    _ => 0.0,
                };
                let vp_h: f32 = vp_sig.get_untracked().get_height().max(320.0);
                let def_h: f32 = (vp_h * 0.44).clamp(240.0, 360.0);
                let max_h: f32 = (vp_h * 0.86).clamp(def_h + 60.0, 760.0);
                let is_exp: bool = expanded.get_untracked();
                if dy > 52.0 {
                    if is_exp && dy < 150.0 {
                        let _: bool = expanded.set_if_changed(false);
                    } else {
                        let _: bool = open.set_if_changed(false);
                        return;
                    }
                } else if dy < -40.0 {
                    let _: bool = expanded.set_if_changed(true);
                }
                let target_h: f32 = if expanded.get_untracked() {
                    max_h
                } else {
                    def_h
                };
                h_up.with_write(
                    |tree: &mut SceneTree| {
                        let cur_ty: f32 = tree
                            .get_node(panel)
                            .map(|n: &SceneNode| {
                                n.style_ref().get_paint().get_transform().get_translate_y()
                            })
                            .unwrap_or(0.0);
                        if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_height(Length::Px(target_h));
                            let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(panel, layout_dirty | DIRTY_PAINT);
                        }
                        if cur_ty.abs() > 0.5 {
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        } else if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
        }
        let scrim_down_moved: Rc<Cell<bool>> = drag_moved.clone();
        ctx.on_pointer_down(scrim, move |ev: &UiEvent| {
            if ev.get_target() == scrim {
                scrim_down_moved.set(false);
            }
        });
        let click_moved: Rc<Cell<bool>> = drag_moved.clone();
        ctx.on_click(scrim, move |ev: &UiEvent| {
            if click_moved.replace(false) {
                return;
            }
            if ev.get_target() == scrim {
                let _: bool = open.set_if_changed(false);
            }
        });
        for key_target in [scrim, panel].into_iter() {
            ctx.on_key(key_target, move |ev: &UiEvent| {
                if matches!(
                    ev.get_kind(),
                    UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && open.get_untracked()
                {
                    let _: bool = open.set_if_changed(false);
                }
            });
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_dim: SceneHandle = handle.clone();
        let handle_safe: SceneHandle = handle.clone();
        let handle_state: SceneHandle = handle.clone();
        let handle_theme: SceneHandle = handle.clone();
        let da_close: Rc<Cell<bool>> = drag_active.clone();
        let dm_close: Rc<Cell<bool>> = drag_moved.clone();
        let da_state: Rc<Cell<bool>> = drag_active;
        let dm_state: Rc<Cell<bool>> = drag_moved;
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(open, SHEET_OVERLAY_NAME, Z_INDEX_DRAWER);
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(tok.key());
                if prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(scrim) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(scrim, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(grabber_pill) {
                            n.get_mut_style().get_mut_paint().set_background(Some(
                                live_p.get_muted_foreground().with_alpha(128),
                            ));
                            tree.mark_dirty(grabber_pill, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(title_node) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(live_card.get_fg());
                            tree.mark_dirty(title_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let safe: SafeAreaInsets = safe_sig.get();
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(sheet_scroll) {
                            n.get_mut_style().get_mut_layout().set_padding(Edges::new(
                                SPACE_XS,
                                SPACE_XL + safe.get_right(),
                                SPACE_XL + safe.get_bottom(),
                                SPACE_XL + safe.get_left(),
                            ));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(sheet_scroll, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active && da_state.replace(false) {
                    dm_state.set(false);
                    handle_state.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(panel) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
                                tree.mark_dirty(panel, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let _: Effect = Effect::new(move || {
                let vp_h: f32 = vp_sig.get().get_height().max(320.0);
                let is_exp: bool = expanded.get();
                if !open.get_untracked() {
                    return;
                }
                let def_h: f32 = (vp_h * 0.44).clamp(240.0, 360.0);
                let max_h: f32 = (vp_h * 0.86).clamp(def_h + 60.0, 760.0);
                let target_h: f32 = if is_exp { max_h } else { def_h };
                handle_dim.with_write(
                    |tree: &mut SceneTree| {
                        let next_len: Length = Length::Px(target_h);
                        let changed: bool = if let Some(n) = tree.get_node_mut(panel) {
                            if n.style_ref().get_layout().get_height() != next_len {
                                n.get_mut_style().get_mut_layout().set_height(next_len);
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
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
                let was_open: bool = prev_open.replace(is_open);
                if is_open == was_open {
                    return;
                }
                if is_open {
                    let _: bool = expanded.set_if_changed(false);
                    let vp_h: f32 = vp_sig.get_untracked().get_height().max(320.0);
                    let def_h: f32 = (vp_h * 0.44).clamp(240.0, 360.0);
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_visible: bool =
                                tree.get_node(scrim).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let start_scrim_op: f32 = if was_visible {
                                tree.get_node(scrim)
                                    .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let start_ty: f32 = if was_visible {
                                tree.get_node(panel)
                                    .map(|n: &SceneNode| {
                                        n.style_ref().get_paint().get_transform().get_translate_y()
                                    })
                                    .unwrap_or(def_h)
                            } else {
                                def_h
                            };
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(n) = tree.get_node_mut(scrim) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_transform(Transform2D::default());
                            }
                            if let Some(n) = tree.get_node_mut(panel) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_height(Length::Px(def_h));
                                st.get_mut_paint().set_opacity(1.0);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(scrim, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::fade(
                                    scrim,
                                    start_scrim_op,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(0.0, start_ty),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    da_close.set(false);
                    dm_close.set(false);
                    let _: bool = expanded.set_if_changed(false);
                    let vp_h: f32 = vp_sig.get_untracked().get_height().max(320.0);
                    let def_h: f32 = (vp_h * 0.44).clamp(240.0, 360.0);
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool =
                                tree.get_node(scrim).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                if let Some(n) = tree.get_node_mut(scrim) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_scrim_op: f32 = tree
                                .get_node(scrim)
                                .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                .unwrap_or(1.0);
                            let (cur_ty, panel_h): (f32, f32) = tree
                                .get_node(panel)
                                .map(|n: &SceneNode| {
                                    let ty: f32 =
                                        n.style_ref().get_paint().get_transform().get_translate_y();
                                    let bounds_h: f32 =
                                        n.get_layout_box().get_bounds().get_height();
                                    let lay_h: f32 = match n.style_ref().get_layout().get_height() {
                                        Length::Px(px) if px > 40.0 => px,
                                        _ => def_h,
                                    };
                                    let h: f32 = if bounds_h > 40.0 { bounds_h } else { lay_h };
                                    (ty, h)
                                })
                                .unwrap_or((0.0, def_h));
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(n) = tree.get_node_mut(scrim) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(scrim, DIRTY_PAINT);
                            }
                            let rem_frac: f32 =
                                ((panel_h - cur_ty).max(0.0) / panel_h.max(1.0)).clamp(0.25, 1.0);
                            let exit_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                            let exit_dur: f32 =
                                (exit_base * rem_frac).clamp(exit_base.min(0.08), exit_base);
                            tree.start_transition(
                                NodeTransition::fade(scrim, cur_scrim_op, 0.0, exit_dur, true)
                                    .with_easing(MOTION_EASE_EXIT),
                            );
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, panel_h),
                                    1.0,
                                    1.0,
                                    exit_dur,
                                    false,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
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
}

/// Declarative `#[component]` implementation for `EuvPopover`.
#[component]
/// Inherent implementation of [`EuvPopover`].
impl EuvPopover {
    /// Renders `EuvPopover` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
        let open: Signal<bool> = self.get_open();
        let trigger: NodeId = self.get_trigger();
        let content: NodeId = self.get_content();
        let init_open: bool = open.get_untracked();
        let mut card: NodeId = NodeId::default();
        let wrap: NodeId = view! {
            column {
                style: {
                    align: AlignItems::Start
                    gap: SPACE_XS
                }
                { trigger }
                column {
                    node_ref: card
                    style: {
                        display: if init_open { Display::Flex } else { Display::None }
                        padding: Edges::all(SPACE_MD)
                        gap: SPACE_SM
                        background: card_s.get_bg()
                        border: (g.get_border_width(), card_s.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                        shadow: g.get_shadow_md()
                        pointer_events: if init_open { PointerEvents::Auto } else { PointerEvents::None }
                        z_index: Z_INDEX_FLOATING
                    }
                    { content }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, POPOVER_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(tok.key());
                if prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(card) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_md()));
                            tree.mark_dirty(card, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let is_open: bool = open.get();
                let was_open: bool = prev_open.replace(is_open);
                if is_open == was_open {
                    return;
                }
                if is_open {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_visible: bool =
                                tree.get_node(card).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = if was_visible {
                                tree.get_node(card)
                                    .map(|n: &SceneNode| {
                                        let pt: PaintStyle = n.style_ref().get_paint();
                                        let tr: Transform2D = pt.get_transform();
                                        (
                                            pt.get_opacity(),
                                            tr.get_translate_x(),
                                            tr.get_translate_y(),
                                            tr.get_scale_x(),
                                        )
                                    })
                                    .unwrap_or((0.0, 0.0, -8.0, 0.95))
                            } else {
                                (0.0, 0.0, -8.0, 0.95)
                            };
                            tree.cancel_subtree_transitions(card);
                            if let Some(n) = tree.get_node_mut(card) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(card, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    card,
                                    Point::new(tx, ty),
                                    Point::new(0.0, 0.0),
                                    op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_scale(sc, 1.0)
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool =
                                tree.get_node(card).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                if let Some(n) = tree.get_node_mut(card) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = tree
                                .get_node(card)
                                .map(|n: &SceneNode| {
                                    let pt: PaintStyle = n.style_ref().get_paint();
                                    let tr: Transform2D = pt.get_transform();
                                    (
                                        pt.get_opacity(),
                                        tr.get_translate_x(),
                                        tr.get_translate_y(),
                                        tr.get_scale_x(),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(card);
                            if let Some(n) = tree.get_node_mut(card) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(card, DIRTY_PAINT);
                            }
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    card,
                                    Point::new(tx, ty),
                                    Point::new(0.0, -6.0),
                                    op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_scale(sc, 0.96)
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[card]);
                }
                tree.attach_scope(card, scope);
            },
            (),
        );
        ctx.on_click(trigger, move |_: &UiEvent| {
            let _: bool = open.update(|v: &mut bool| *v = !*v);
        });
        for key_target in [trigger, card].into_iter() {
            ctx.on_key(key_target, move |ev: &UiEvent| {
                if matches!(
                    ev.get_kind(),
                    UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && open.get_untracked()
                {
                    let _: bool = open.set_if_changed(false);
                }
            });
        }
        wrap
    }
}

/// Fluent configuration builders and contrast helpers for `EuvTooltip`.
impl EuvTooltip {
    /// Controls whether the tooltip stays permanently visible or toggles reactively on pointer hover.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source tooltip.
    /// - `bool` - When `true`, renders permanently visible.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated tooltip.
    #[must_use]
    pub fn always_visible(mut self, always_visible: bool) -> Self {
        self.set_always_visible(always_visible);
        self
    }

    /// Resolves contrast-safe `(background, foreground)` colors for the tooltip bubble under `palette`.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Tooltip bubble background and readable label foreground colors.
    #[must_use]
    pub fn tip_colors(palette: ThemePalette) -> (Color, Color) {
        let bg: Color = palette.get_foreground();
        let opaque_bg: Color = blend_over(bg, palette.get_background());
        let fg: Color = palette.readable_foreground_with(palette.get_background(), opaque_bg);
        (bg, fg)
    }
}

/// Declarative `#[component]` implementation for `EuvTooltip`.
#[component]
/// Inherent implementation of [`EuvTooltip`].
impl EuvTooltip {
    /// Renders `EuvTooltip` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let (tip_bg, tip_fg): (Color, Color) = Self::tip_colors(p);
        let trigger: NodeId = self.get_trigger();
        let pinned: bool = self.get_always_visible();
        let Self { text, .. } = self;
        let text_owned: String = text.clone();
        let hovered: Signal<bool> = Signal::new(pinned);
        let mut tip: NodeId = NodeId::default();
        let mut tip_text: NodeId = NodeId::default();
        let wrap: NodeId = view! {
            column {
                style: {
                    align: AlignItems::Start
                    gap: SPACE_XS
                }
                { trigger }
                row {
                    node_ref: tip
                    style: {
                        display: if pinned { Display::Flex } else { Display::None }
                        align: AlignItems::Center
                        padding: Edges::symmetric(SPACE_XS, SPACE_SM)
                        background: tip_bg
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                        shadow: g.get_shadow_md()
                        pointer_events: PointerEvents::None
                        z_index: Z_INDEX_TOOLTIP
                    }
                    text {
                        node_ref: tip_text
                        style: {
                            font_size: 11.0
                            color: tip_fg
                        }
                        { text_owned }
                    }
                }
            }
        };
        if !pinned {
            ctx.on_pointer_enter(wrap, move |_: &UiEvent| {
                let _: bool = hovered.set_if_changed(true);
            });
            ctx.on_pointer_leave(wrap, move |_: &UiEvent| {
                let _: bool = hovered.set_if_changed(false);
            });
        }
        let handle_tip: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle_tip.clone();
        let prev_vis: Cell<bool> = Cell::new(pinned);
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(tok.key());
                if prev_key == tok.key() {
                    return;
                }
                let (next_bg, next_fg): (Color, Color) = Self::tip_colors(tok.get_palette());
                let next_shadow: Shadow = tok.get_geometry().get_shadow_md();
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(tip) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_bg))
                                .set_shadow(Some(next_shadow));
                            tree.mark_dirty(tip, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(tip_text) {
                            n.get_mut_style().get_mut_text().set_color(next_fg);
                            tree.mark_dirty(tip_text, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                if pinned {
                    return;
                }
                let is_vis: bool = hovered.get();
                let was_vis: bool = prev_vis.replace(is_vis);
                if is_vis == was_vis {
                    return;
                }
                if is_vis {
                    handle_tip.with_write(
                        |tree: &mut SceneTree| {
                            let was_shown: bool =
                                tree.get_node(tip).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let (op, tx, ty): (f32, f32, f32) = if was_shown {
                                tree.get_node(tip)
                                    .map(|n: &SceneNode| {
                                        let pt: PaintStyle = n.style_ref().get_paint();
                                        let tr: Transform2D = pt.get_transform();
                                        (
                                            pt.get_opacity(),
                                            tr.get_translate_x(),
                                            tr.get_translate_y(),
                                        )
                                    })
                                    .unwrap_or((0.0, 0.0, -4.0))
                            } else {
                                (0.0, 0.0, -4.0)
                            };
                            tree.cancel_subtree_transitions(tip);
                            if let Some(n) = tree.get_node_mut(tip) {
                                n.get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::Flex);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(tip, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    tip,
                                    Point::new(tx, ty),
                                    Point::new(0.0, 0.0),
                                    op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    handle_tip.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool = tree.get_node(tip).is_none_or(|n: &SceneNode| {
                                n.style_ref().get_layout().get_display() == Display::None
                            });
                            if is_hidden {
                                return;
                            }
                            let (op, tx, ty): (f32, f32, f32) = tree
                                .get_node(tip)
                                .map(|n: &SceneNode| {
                                    let pt: PaintStyle = n.style_ref().get_paint();
                                    let tr: Transform2D = pt.get_transform();
                                    (pt.get_opacity(), tr.get_translate_x(), tr.get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0, 0.0));
                            tree.cancel_subtree_transitions(tip);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    tip,
                                    Point::new(tx, ty),
                                    Point::new(0.0, -4.0),
                                    op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[tip, tip_text]);
                }
                tree.attach_scope(tip, scope);
            },
            (),
        );
        wrap
    }
}

/// Fluent controlled-state builders and item-color helpers for `EuvDropdown`.
impl EuvDropdown {
    /// Binds a controlled reactive open flag signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source dropdown.
    /// - `Signal<bool>` - Controlled open state signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated dropdown.
    #[must_use]
    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.set_open(Some(open));
        self
    }

    /// Binds a reactive signal capturing the index of the most recently clicked menu item.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source dropdown.
    /// - `Signal<Option<usize>>` - Controlled selected item index signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated dropdown.
    #[must_use]
    pub fn selected(mut self, last_selected: Signal<Option<usize>>) -> Self {
        self.set_last_selected(Some(last_selected));
        self
    }

    /// Resolves paired `(background, foreground)` colors for a dropdown menu item state under `palette`.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this item is the active selected item.
    /// - `bool` - Whether this item is currently hovered.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Paired item row fill and guaranteed-readable text color.
    #[must_use]
    pub fn item_colors(
        palette: ThemePalette,
        is_selected: bool,
        is_hovered: bool,
    ) -> (Color, Color) {
        if is_selected {
            let s: SurfaceColors = palette.surface(SurfaceRole::Primary);
            (s.get_bg(), s.get_fg())
        } else if is_hovered {
            let s: SurfaceColors = palette.surface(SurfaceRole::Accent);
            (s.get_bg(), s.get_fg())
        } else {
            let s: SurfaceColors = palette.surface(SurfaceRole::Card);
            (COLOR_TRANSPARENT, s.get_fg())
        }
    }
}

/// Declarative `#[component]` implementation for `EuvDropdown`.
#[component]
/// Inherent implementation of [`EuvDropdown`].
impl EuvDropdown {
    /// Renders `EuvDropdown` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let bg_s: SurfaceColors = p.surface(SurfaceRole::Background);
        let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
        let Self {
            label,
            items,
            open: open_opt,
            last_selected: sel_opt,
            ..
        } = self;
        let open: Signal<bool> = open_opt.unwrap_or_else(|| Signal::new(false));
        let last_selected: Signal<Option<usize>> = sel_opt.unwrap_or_else(|| Signal::new(None));
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let label_owned: String = label.clone();
        let init_open: bool = open.get_untracked();
        let init_sel: Option<usize> = last_selected.get_untracked();
        let menu_r: f32 = g.get_radius_md();
        let item_r: f32 = concentric_radius(menu_r, CONTROL_INSET);
        let mut trigger_node: NodeId = NodeId::default();
        let mut trigger_label: NodeId = NodeId::default();
        let mut chevron_node: NodeId = NodeId::default();
        let mut menu: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = open.update(|v: &mut bool| *v = !*v);
        };
        let on_escape = move |ev: &UiEvent| {
            if matches!(
                ev.get_kind(),
                UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && open.get_untracked()
            {
                let _: bool = open.set_if_changed(false);
            }
        };
        let paint_chevron = move |bounds: Rect, dl: &mut DisplayList| {
            let chevron_color: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            dl.push(DrawCommand::Line {
                from: Point::new(cx - 4.0, cy - 2.0),
                to: Point::new(cx, cy + 2.5),
                color: chevron_color,
                width: 1.6,
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx, cy + 2.5),
                to: Point::new(cx + 4.0, cy - 2.0),
                color: chevron_color,
                width: 1.6,
            });
        };
        let mut item_pairs: Vec<(NodeId, NodeId)> = Vec::with_capacity(items.len());
        let mut menu_items: Vec<NodeId> = Vec::with_capacity(items.len());
        for (idx, item_label) in items.iter().enumerate() {
            let is_sel: bool = init_sel == Some(idx);
            let (init_item_bg, init_item_fg): (Color, Color) = Self::item_colors(p, is_sel, false);
            let on_pick = move |_: &UiEvent| {
                let _: bool = last_selected.set_if_changed(Some(idx));
                let _: bool = hovered_idx.set_if_changed(None);
                let _: bool = open.set_if_changed(false);
            };
            let mut item_txt: NodeId = NodeId::default();
            let item_row: NodeId = view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(g.get_control_sm())
                        padding: Edges::symmetric(0.0, SPACE_MD)
                        align: AlignItems::Center
                        background: init_item_bg
                        radius: item_r
                        overflow: Overflow::Hidden
                        cursor: CursorIcon::Pointer
                    }
                    role: A11yRole::MenuItem
                    a11y_label: item_label.clone()
                    on_click: on_pick
                    text {
                        node_ref: item_txt
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            color: init_item_fg
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { item_label.clone() }
                    }
                }
            };
            ctx.on_pointer_enter(item_row, move |_: &UiEvent| {
                let _: bool = hovered_idx.set_if_changed(Some(idx));
            });
            ctx.on_pointer_leave(item_row, move |_: &UiEvent| {
                if hovered_idx.get_untracked() == Some(idx) {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            });
            ctx.on_key(item_row, on_escape);
            item_pairs.push((item_row, item_txt));
            menu_items.push(item_row);
        }
        let wrap: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_XS
                }
                row {
                    node_ref: trigger_node
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(g.get_control_md())
                        padding: Edges::symmetric(0.0, SPACE_MD)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                        background: bg_s.get_bg()
                        border: (g.get_border_width(), bg_s.get_border())
                        radius: menu_r
                        overflow: Overflow::Hidden
                        cursor: CursorIcon::Pointer
                    }
                    role: A11yRole::Button
                    a11y_label: label_owned.clone()
                    on_click: on_toggle
                    text {
                        node_ref: trigger_label
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 14.0
                            font_weight: FontWeight::Medium
                            color: bg_s.get_fg()
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { label_owned }
                    }
                    canvas {
                        node_ref: chevron_node
                        style: {
                            width: Length::Px(12.0)
                            height: Length::Px(12.0)
                            flex_shrink: 0.0
                        }
                        painter: paint_chevron
                    }
                }
                column {
                    node_ref: menu
                    style: {
                        display: if init_open { Display::Flex } else { Display::None }
                        width: Length::Percent(100.0)
                        padding: Edges::all(CONTROL_INSET)
                        gap: CONTROL_INSET
                        background: card_s.get_bg()
                        border: (g.get_border_width(), card_s.get_border())
                        radius: menu_r
                        shadow: g.get_shadow_md()
                        overflow: Overflow::Hidden
                        pointer_events: if init_open { PointerEvents::Auto } else { PointerEvents::None }
                        z_index: Z_INDEX_FLOATING
                    }
                    role: A11yRole::Menu
                    ..menu_items
                }
            }
        };
        ctx.on_key(trigger_node, on_escape);
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_items: SceneHandle = handle.clone();
        let owned_item_nodes: Vec<NodeId> = item_pairs
            .iter()
            .flat_map(|&(row_id, txt_id): &(NodeId, NodeId)| [row_id, txt_id])
            .collect();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_item_state: Cell<(Option<usize>, Option<usize>, ThemeKey)> =
            Cell::new((init_sel, None, init_tok.key()));
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, DROPDOWN_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
            let _: Effect = Effect::new(move || {
                let sel: Option<usize> = last_selected.get();
                let hov: Option<usize> = hovered_idx.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_hov, old_key): (Option<usize>, Option<usize>, ThemeKey) =
                    prev_item_state.replace((sel, hov, tok.key()));
                if old_sel == sel && old_hov == hov && old_key == tok.key() {
                    return;
                }
                let theme_changed: bool = old_key != tok.key();
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let live_bg: SurfaceColors = live_p.surface(SurfaceRole::Background);
                let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_items.with_write(
                    |tree: &mut SceneTree| {
                        if theme_changed {
                            if let Some(n) = tree.get_node_mut(trigger_node) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_bg.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        live_bg.get_border(),
                                    ));
                                tree.mark_dirty(trigger_node, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(trigger_label) {
                                n.get_mut_style().get_mut_text().set_color(live_bg.get_fg());
                                tree.mark_dirty(trigger_label, DIRTY_PAINT);
                            }
                            tree.mark_dirty(chevron_node, DIRTY_PAINT);
                            if let Some(n) = tree.get_node_mut(menu) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_card.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        live_card.get_border(),
                                    ))
                                    .set_shadow(Some(live_g.get_shadow_md()));
                                tree.mark_dirty(menu, DIRTY_PAINT);
                            }
                        }
                        for (idx, &(row_id, txt_id)) in item_pairs.iter().enumerate() {
                            let (bg, fg): (Color, Color) =
                                Self::item_colors(live_p, sel == Some(idx), hov == Some(idx));
                            if let Some(n) = tree.get_node_mut(row_id) {
                                n.get_mut_style().get_mut_paint().set_background(Some(bg));
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(txt_id) {
                                n.get_mut_style().get_mut_text().set_color(fg);
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let is_open: bool = open.get();
                let was_open: bool = prev_open.replace(is_open);
                if is_open == was_open {
                    return;
                }
                if is_open {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_visible: bool =
                                tree.get_node(menu).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = if was_visible {
                                tree.get_node(menu)
                                    .map(|n: &SceneNode| {
                                        let pt: PaintStyle = n.style_ref().get_paint();
                                        let tr: Transform2D = pt.get_transform();
                                        (
                                            pt.get_opacity(),
                                            tr.get_translate_x(),
                                            tr.get_translate_y(),
                                            tr.get_scale_x(),
                                        )
                                    })
                                    .unwrap_or((0.0, 0.0, -8.0, 0.95))
                            } else {
                                (0.0, 0.0, -8.0, 0.95)
                            };
                            tree.cancel_subtree_transitions(menu);
                            if let Some(n) = tree.get_node_mut(menu) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(menu, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    menu,
                                    Point::new(tx, ty),
                                    Point::new(0.0, 0.0),
                                    op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_scale(sc, 1.0)
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    let _: bool = hovered_idx.set_if_changed(None);
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool =
                                tree.get_node(menu).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                if let Some(n) = tree.get_node_mut(menu) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = tree
                                .get_node(menu)
                                .map(|n: &SceneNode| {
                                    let pt: PaintStyle = n.style_ref().get_paint();
                                    let tr: Transform2D = pt.get_transform();
                                    (
                                        pt.get_opacity(),
                                        tr.get_translate_x(),
                                        tr.get_translate_y(),
                                        tr.get_scale_x(),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(menu);
                            if let Some(n) = tree.get_node_mut(menu) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(menu, DIRTY_PAINT);
                            }
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    menu,
                                    Point::new(tx, ty),
                                    Point::new(0.0, -6.0),
                                    op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_scale(sc, 0.96)
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, owned_item_nodes.as_slice());
                if has_live_theme {
                    mark_theme_owned(tree, &[trigger_node, trigger_label, menu]);
                }
                tree.attach_scope(menu, scope);
            },
            (),
        );
        wrap
    }
}

/// Fluent tone builder and contrast helpers for `EuvNotification`.
impl EuvNotification {
    /// Sets the semantic tone accent border fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source notification.
    /// - `EuvTone` - Target semantic tone.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated notification.
    #[must_use]
    pub fn tone(mut self, tone: EuvTone) -> Self {
        self.set_tone(tone);
        self
    }

    /// Resolves the accent border color for `tone` under `palette`.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `EuvTone` - Semantic notification tone.
    ///
    /// # Returns
    ///
    /// - `Color` - Accent border stroke color.
    #[must_use]
    pub fn tone_border(palette: ThemePalette, tone: EuvTone) -> Color {
        match tone {
            EuvTone::Neutral => palette.get_border(),
            EuvTone::Primary => palette.surface(SurfaceRole::Primary).get_border(),
            EuvTone::Success => palette.surface(SurfaceRole::Success).get_border(),
            EuvTone::Warning => palette.surface(SurfaceRole::Warning).get_border(),
            EuvTone::Destructive => palette.surface(SurfaceRole::Destructive).get_border(),
        }
    }

    /// Resolves contrast-safe `(title_fg, message_fg)` colors on the notification card surface.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Readable title and message foreground colors.
    #[must_use]
    pub fn text_colors(palette: ThemePalette) -> (Color, Color) {
        let card_s: SurfaceColors = palette.surface(SurfaceRole::Card);
        let opaque_bg: Color = blend_over(card_s.get_bg(), palette.get_background());
        let msg_fg: Color =
            palette.readable_foreground_with(palette.get_muted_foreground(), opaque_bg);
        (card_s.get_fg(), msg_fg)
    }
}

/// Declarative `#[component]` implementation for `EuvNotification`.
#[component]
/// Inherent implementation of [`EuvNotification`].
impl EuvNotification {
    /// Renders `EuvNotification` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let tone: EuvTone = self.get_tone();
        let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
        let accent: Color = Self::tone_border(p, tone);
        let (title_fg, msg_fg): (Color, Color) = Self::text_colors(p);
        let visible: Signal<bool> = self.get_visible();
        let Self { title, message, .. } = self;
        let title_owned: String = title.clone();
        let message_owned: String = message.clone();
        let init_vis: bool = visible.get_untracked();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let mut title_node: NodeId = NodeId::default();
        let mut msg_node: NodeId = NodeId::default();
        let card: NodeId = view! {
            portal {
                style: {
                    Style::default().column()
                    display: if init_vis { Display::Flex } else { Display::None }
                    position: Position::Fixed
                    inset: (
                        Some(SPACE_LG + init_safe.get_top()),
                        Some(SPACE_LG + init_safe.get_right()),
                        None,
                        None
                    )
                    width: Length::Percent(90.0)
                    max_width: Length::Px(340.0)
                    padding: Edges::all(SPACE_MD)
                    gap: SPACE_XS
                    background: card_s.get_bg()
                    border: (g.get_border_width(), accent)
                    radius: g.get_radius_lg()
                    shadow: g.get_shadow_lg()
                    overflow: Overflow::Hidden
                    pointer_events: if init_vis { PointerEvents::Auto } else { PointerEvents::None }
                    z_index: Z_INDEX_TOAST
                }
                role: A11yRole::Alert
                a11y_label: title_owned.clone()
                text {
                    node_ref: title_node
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 14.0
                        font_weight: FontWeight::Bold
                        color: title_fg
                    }
                    { title_owned }
                }
                text {
                    node_ref: msg_node
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 12.0
                        color: msg_fg
                    }
                    { message_owned }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_safe: SceneHandle = handle.clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_vis: Rc<Cell<bool>> = Rc::new(Cell::new(init_vis));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(tok.key());
                if prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let live_accent: Color = Self::tone_border(live_p, tone);
                let (next_title_fg, next_msg_fg): (Color, Color) = Self::text_colors(live_p);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(card) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(live_g.get_border_width(), live_accent))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(card, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(title_node) {
                            n.get_mut_style().get_mut_text().set_color(next_title_fg);
                            tree.mark_dirty(title_node, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(msg_node) {
                            n.get_mut_style().get_mut_text().set_color(next_msg_fg);
                            tree.mark_dirty(msg_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let safe: SafeAreaInsets = safe_sig.get();
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(card) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_top(Some(SPACE_LG + safe.get_top()))
                                .set_right(Some(SPACE_LG + safe.get_right()));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(card, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let is_vis: bool = visible.get();
                let was_vis: bool = prev_vis.replace(is_vis);
                if is_vis == was_vis {
                    return;
                }
                if is_vis {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_shown: bool =
                                tree.get_node(card).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = if was_shown {
                                tree.get_node(card)
                                    .map(|n: &SceneNode| {
                                        let pt: PaintStyle = n.style_ref().get_paint();
                                        let tr: Transform2D = pt.get_transform();
                                        (
                                            pt.get_opacity(),
                                            tr.get_translate_x(),
                                            tr.get_translate_y(),
                                            tr.get_scale_x(),
                                        )
                                    })
                                    .unwrap_or((0.0, 36.0, 0.0, 0.95))
                            } else {
                                (0.0, 36.0, 0.0, 0.95)
                            };
                            tree.cancel_subtree_transitions(card);
                            if let Some(n) = tree.get_node_mut(card) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(card, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    card,
                                    Point::new(tx, ty),
                                    Point::new(0.0, 0.0),
                                    op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_scale(sc, 1.0)
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool =
                                tree.get_node(card).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                if let Some(n) = tree.get_node_mut(card) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = tree
                                .get_node(card)
                                .map(|n: &SceneNode| {
                                    let pt: PaintStyle = n.style_ref().get_paint();
                                    let tr: Transform2D = pt.get_transform();
                                    (
                                        pt.get_opacity(),
                                        tr.get_translate_x(),
                                        tr.get_translate_y(),
                                        tr.get_scale_x(),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(card);
                            if let Some(n) = tree.get_node_mut(card) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(card, DIRTY_PAINT);
                            }
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    card,
                                    Point::new(tx, ty),
                                    Point::new(36.0, 0.0),
                                    op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_scale(sc, 0.96)
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[card, title_node, msg_node]);
                }
                tree.attach_scope(card, scope);
            },
            (),
        );
        card
    }
}

/// Declarative `#[component]` implementation for `EuvLoading`.
#[component]
/// Inherent implementation of [`EuvLoading`].
impl EuvLoading {
    /// Renders `EuvLoading` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
        let active: Signal<bool> = self.get_active();
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let init_active: bool = active.get_untracked();
        let mut card: NodeId = NodeId::default();
        let mut label_node: NodeId = NodeId::default();
        let portal: NodeId = view! {
            portal {
                style: {
                    Style::default().column()
                    display: if init_active { Display::Flex } else { Display::None }
                    position: Position::Fixed
                    inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    width: Length::Percent(100.0)
                    height: Length::Percent(100.0)
                    justify: JustifyContent::Center
                    align: AlignItems::Center
                    background: p.get_overlay()
                    pointer_events: if init_active { PointerEvents::Auto } else { PointerEvents::None }
                    stop_scroll_propagation: true
                    z_index: Z_INDEX_MODAL
                }
                column {
                    node_ref: card
                    style: {
                        padding: Edges::symmetric(SPACE_LG, SPACE_XL)
                        gap: SPACE_MD
                        align: AlignItems::Center
                        background: card_s.get_bg()
                        border: (g.get_border_width(), card_s.get_border())
                        radius: g.get_radius_lg()
                        overflow: Overflow::Hidden
                        shadow: g.get_shadow_lg()
                    }
                    EuvSpinner {
                        size: 32.0
                        tokens: init_tok
                    }
                    text {
                        node_ref: label_node
                        style: {
                            font_size: 14.0
                            font_weight: FontWeight::Medium
                            color: card_s.get_fg()
                        }
                        { label_owned }
                    }
                }
            }
        };
        ctx.on_click(portal, move |ev: &UiEvent| {
            if ev.get_target() == portal {
                let _: bool = active.set_if_changed(false);
            }
        });
        for key_target in [portal, card].into_iter() {
            ctx.on_key(key_target, move |ev: &UiEvent| {
                if matches!(
                    ev.get_kind(),
                    UiEventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && active.get_untracked()
                {
                    let _: bool = active.set_if_changed(false);
                }
            });
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_active: Rc<Cell<bool>> = Rc::new(Cell::new(init_active));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(active, LOADING_OVERLAY_NAME, Z_INDEX_MODAL);
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(tok.key());
                if prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(portal) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(portal, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(card) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(card, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(label_node) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(live_card.get_fg());
                            tree.mark_dirty(label_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let is_on: bool = active.get();
                let was_on: bool = prev_active.replace(is_on);
                if is_on == was_on {
                    return;
                }
                if is_on {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_visible: bool =
                                tree.get_node(portal).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let start_bg_op: f32 = if was_visible {
                                tree.get_node(portal)
                                    .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let (c_op, c_tx, c_ty, c_sc): (f32, f32, f32, f32) = if was_visible {
                                tree.get_node(card)
                                    .map(|n: &SceneNode| {
                                        let pt: PaintStyle = n.style_ref().get_paint();
                                        let tr: Transform2D = pt.get_transform();
                                        (
                                            pt.get_opacity(),
                                            tr.get_translate_x(),
                                            tr.get_translate_y(),
                                            tr.get_scale_x(),
                                        )
                                    })
                                    .unwrap_or((0.0, 0.0, 18.0, 0.93))
                            } else {
                                (0.0, 0.0, 18.0, 0.93)
                            };
                            tree.cancel_subtree_transitions(portal);
                            if let Some(n) = tree.get_node_mut(portal) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_transform(Transform2D::default());
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(portal, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::fade(
                                    portal,
                                    start_bg_op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                            tree.start_transition(
                                NodeTransition::modal_enter(card)
                                    .with_duration(motion_duration(MOTION_STANDARD_SECS))
                                    .with_easing(MOTION_EASE_ENTER)
                                    .with_opacity(c_op, 1.0)
                                    .with_offset(Point::new(c_tx, c_ty), Point::new(0.0, 0.0))
                                    .with_scale(c_sc, 1.0),
                            );
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool =
                                tree.get_node(portal).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                if let Some(n) = tree.get_node_mut(portal) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_bg_op: f32 = tree
                                .get_node(portal)
                                .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                .unwrap_or(1.0);
                            let (c_op, c_tx, c_ty, c_sc): (f32, f32, f32, f32) = tree
                                .get_node(card)
                                .map(|n: &SceneNode| {
                                    let pt: PaintStyle = n.style_ref().get_paint();
                                    let tr: Transform2D = pt.get_transform();
                                    (
                                        pt.get_opacity(),
                                        tr.get_translate_x(),
                                        tr.get_translate_y(),
                                        tr.get_scale_x(),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(portal);
                            if let Some(n) = tree.get_node_mut(portal) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(portal, DIRTY_PAINT);
                            }
                            tree.start_transition(
                                NodeTransition::fade(
                                    portal,
                                    cur_bg_op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                            tree.start_transition(
                                NodeTransition::modal_exit(card)
                                    .with_duration(motion_duration(MOTION_STANDARD_SECS))
                                    .with_easing(MOTION_EASE_EXIT)
                                    .with_opacity(c_op, 0.0)
                                    .with_offset(Point::new(c_tx, c_ty), Point::new(0.0, 10.0))
                                    .with_scale(c_sc, 0.96),
                            );
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[portal, card, label_node]);
                }
                tree.attach_scope(portal, scope);
            },
            (),
        );
        portal
    }
}
