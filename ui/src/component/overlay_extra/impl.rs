use super::*;

/// Component rendering implementation for [`EuvDrawer`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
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
        let portal_quaternary_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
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
        };
        let row_fifth_style: Style = style! {
            Width::Size(Length::Number(init_def_w))
            Width::Max(Length::Percent(94.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
            Paint::Shadow(geometry.get_shadow_lg())
            Layout::Overflow(Overflow::Hidden)
        };
        let row_sixth_style: Style = style! {
            Width::Size(Length::Number(22.0))
            Height::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Interact::Cursor(CursorIcon::EwResize)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        };
        let view_secondary_style: Style = style! {
            Width::Size(Length::Number(4.0))
            Height::Size(Length::Number(46.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(theme_palette.get_muted_foreground().with_alpha(128))
        };
        let scroll_secondary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(
                SPACE_XL + init_safe.get_top(),
                SPACE_XL + init_safe.get_right(),
                SPACE_XL + init_safe.get_bottom(),
                SPACE_SM
            ))
            Space::Gap(Length::Number(SPACE_MD))
            Interact::StopScroll(Toggle::On)
        };
        let text_eighth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(geometry.get_font_heading()))
            Text::Weight(FontWeight::Bold)
            Text::Color(card_s.get_fg())
        };
        let scrim: NodeId = view! {
            portal {
                style: portal_quaternary_style
                row {
                    node_ref: panel
                    style: row_fifth_style
                    row {
                        node_ref: grabber
                        style: row_sixth_style
                        view {
                            node_ref: grabber_pill
                            style: view_secondary_style
                        }
                    }
                    scroll {
                        node_ref: drawer_scroll
                        style: scroll_secondary_style
                        text {
                            node_ref: title_node
                            style: text_eighth_style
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
        ctx.on_pointer_down(grabber, move |ui_event: &Event| {
            if let EventKind::PointerDown(sample_point) = ui_event.get_kind() {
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
                    .map(|rect_bounds: Rect| rect_bounds.get_width())
                    .filter(|width_val: &f32| *width_val > 40.0)
                    .unwrap_or(def_w);
                drag_down_active.set(true);
                drag_down_x.set(sample_point.get_x());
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
            ctx.on_pointer_move(target_node, move |interaction_event: &Event| {
                if !da_move.get() {
                    return;
                }
                if let EventKind::PointerMove(target_point) = interaction_event.get_kind() {
                    let dx: f32 = target_point.get_x() - sx_move.get();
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
                            if let Some(item_count) = tree.get_node_mut(panel) {
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style
                                    .get_mut_layout()
                                    .set_width(Length::Number(next_w));
                                computed_style
                                    .get_mut_paint()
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
            ctx.on_pointer_cancel(target_node, move |_: &Event| {
                if !da_cancel.replace(false) {
                    return;
                }
                dm_cancel.set(false);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        let cur_tx: f32 = tree
                            .get_node(panel)
                            .map(|scene_node: &SceneNode| {
                                scene_node
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_x()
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
                        } else if let Some(node_entry) = tree.get_node_mut(panel) {
                            node_entry
                                .get_mut_style()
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
            ctx.on_pointer_up(target_node, move |event_payload: &Event| {
                if !da_up.replace(false) {
                    return;
                }
                let dx: f32 = match event_payload.get_kind() {
                    EventKind::PointerUp(vertex_point) => vertex_point.get_x() - sx_up.get(),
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
                            .map(|normal_vec: &SceneNode| {
                                normal_vec
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_x()
                            })
                            .unwrap_or(0.0);
                        if let Some(total_len) = tree.get_node_mut(panel) {
                            total_len
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(target_w));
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
                        } else if let Some(item_count_primary) = tree.get_node_mut(panel) {
                            item_count_primary
                                .get_mut_style()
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
        ctx.on_pointer_down(scrim, move |dispatched_event: &Event| {
            if dispatched_event.get_target() == scrim {
                scrim_down_moved.set(false);
            }
        });
        let click_moved: Rc<Cell<bool>> = drag_moved.clone();
        ctx.on_click(scrim, move |event_item: &Event| {
            if click_moved.replace(false) {
                return;
            }
            if event_item.get_target() == scrim {
                let _: bool = open.set_if_changed(false);
            }
        });
        for key_target in [scrim, panel].into_iter() {
            ctx.on_key(key_target, move |ui_event_primary: &Event| {
                if matches!(
                    ui_event_primary.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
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
        let has_live_theme: bool = UiThemeState::active().is_some();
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
                        if let Some(item_count_secondary) = tree.get_node_mut(scrim) {
                            item_count_secondary
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(scrim, DIRTY_PAINT);
                        }
                        if let Some(item_count_next) = tree.get_node_mut(panel) {
                            item_count_next
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                        if let Some(item_count_alt) = tree.get_node_mut(grabber_pill) {
                            item_count_alt
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(
                                    live_p.get_muted_foreground().with_alpha(128),
                                ));
                            tree.mark_dirty(grabber_pill, DIRTY_PAINT);
                        }
                        if let Some(item_count_inner) = tree.get_node_mut(title_node) {
                            item_count_inner
                                .get_mut_style()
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
                        if let Some(item_count_local) = tree.get_node_mut(drawer_scroll) {
                            item_count_local
                                .get_mut_style()
                                .get_mut_layout()
                                .set_padding(Edges::new(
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
                            if let Some(item_count_cur) = tree.get_node_mut(panel) {
                                item_count_cur
                                    .get_mut_style()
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
                        let next_len: Length = Length::Number(target_w);
                        let changed: bool = if let Some(item_count_slot) = tree.get_node_mut(panel)
                        {
                            if item_count_slot.style_ref().get_layout().get_width() != next_len {
                                item_count_slot
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_width(next_len);
                                item_count_slot
                                    .get_mut_style()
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
                            let was_visible: bool = tree.get_node(scrim).is_some_and(
                                |scene_node_primary: &SceneNode| {
                                    scene_node_primary.style_ref().get_layout().get_display()
                                        != Display::None
                                },
                            );
                            let start_scrim_op: f32 = if was_visible {
                                tree.get_node(scrim)
                                    .map(|scene_node_secondary: &SceneNode| {
                                        scene_node_secondary.style_ref().get_paint().get_opacity()
                                    })
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let start_tx: f32 = if was_visible {
                                tree.get_node(panel)
                                    .map(|scene_node_next: &SceneNode| {
                                        scene_node_next
                                            .style_ref()
                                            .get_paint()
                                            .get_transform()
                                            .get_translate_x()
                                    })
                                    .unwrap_or(def_w)
                            } else {
                                def_w
                            };
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(item_count_2) = tree.get_node_mut(scrim) {
                                let element_style: &mut Style = item_count_2.get_mut_style();
                                element_style.get_mut_layout().set_display(Display::Flex);
                                element_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_transform(Transform2D::default());
                            }
                            if let Some(item_count_3) = tree.get_node_mut(panel) {
                                let resolved_style: &mut Style = item_count_3.get_mut_style();
                                resolved_style
                                    .get_mut_layout()
                                    .set_width(Length::Number(def_w));
                                resolved_style.get_mut_paint().set_opacity(1.0);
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
                                tree.get_node(scrim)
                                    .is_none_or(|scene_node_alt: &SceneNode| {
                                        scene_node_alt.style_ref().get_layout().get_display()
                                            == Display::None
                                    });
                            if is_hidden {
                                if let Some(item_count_4) = tree.get_node_mut(scrim) {
                                    item_count_4
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_scrim_op: f32 = tree
                                .get_node(scrim)
                                .map(|scene_node_inner: &SceneNode| {
                                    scene_node_inner.style_ref().get_paint().get_opacity()
                                })
                                .unwrap_or(1.0);
                            let (cur_tx, panel_w): (f32, f32) = tree
                                .get_node(panel)
                                .map(|scene_node_local: &SceneNode| {
                                    let tx: f32 = scene_node_local
                                        .style_ref()
                                        .get_paint()
                                        .get_transform()
                                        .get_translate_x();
                                    let bounds_w: f32 =
                                        scene_node_local.get_layout_box().get_bounds().get_width();
                                    let lay_w: f32 =
                                        match scene_node_local.style_ref().get_layout().get_width()
                                        {
                                            Length::Number(px) if px > 40.0 => px,
                                            _ => def_w,
                                        };
                                    let span_width: f32 =
                                        if bounds_w > 40.0 { bounds_w } else { lay_w };
                                    (tx, span_width)
                                })
                                .unwrap_or((0.0, def_w));
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(item_count_5) = tree.get_node_mut(scrim) {
                                item_count_5
                                    .get_mut_style()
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

/// Component rendering implementation for [`EuvSheet`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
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
        let sheet_r: f32 = geometry.get_radius_xl();
        let mut sheet_panel_base: Style = style! {
            Flex::Direction(FlexDirection::Column)
        };
        sheet_panel_base
            .get_mut_paint()
            .set_radius(CornerRadius::new(sheet_r, sheet_r, 0.0, 0.0));
        let portal_tertiary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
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
        };
        let column_seventh_style: Style = style! {
            sheet_panel_base
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(init_def_h))
            Height::Max(Length::Percent(90.0))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
            Paint::Shadow(geometry.get_shadow_lg())
            Layout::Overflow(Overflow::Hidden)
        };
        let row_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(28.0))
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Interact::Cursor(CursorIcon::NsResize)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        };
        let view_style: Style = style! {
            Width::Size(Length::Number(46.0))
            Height::Size(Length::Number(5.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(theme_palette.get_muted_foreground().with_alpha(128))
        };
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(
                SPACE_SM,
                SPACE_XL + init_safe.get_right(),
                SPACE_XL + init_safe.get_bottom(),
                SPACE_XL + init_safe.get_left()
            ))
            Space::Gap(Length::Number(SPACE_MD))
            Interact::StopScroll(Toggle::On)
        };
        let text_seventh_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(geometry.get_font_heading()))
            Text::Weight(FontWeight::Bold)
            Text::Color(card_s.get_fg())
        };
        let scrim: NodeId = view! {
            portal {
                style: portal_tertiary_style
                column {
                    node_ref: panel
                    style: column_seventh_style
                    row {
                        node_ref: grabber
                        style: row_quaternary_style
                        view {
                            node_ref: grabber_pill
                            style: view_style
                        }
                    }
                    scroll {
                        node_ref: sheet_scroll
                        style: scroll_style
                        text {
                            node_ref: title_node
                            style: text_seventh_style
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
        ctx.on_pointer_down(grabber, move |ui_event: &Event| {
            if let EventKind::PointerDown(sample_point) = ui_event.get_kind() {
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
                    .map(|rect_bounds: Rect| rect_bounds.get_height())
                    .filter(|span_height: &f32| *span_height > 40.0)
                    .unwrap_or(def_h);
                drag_down_active.set(true);
                drag_down_y.set(sample_point.get_y());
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
            ctx.on_pointer_move(target_node, move |interaction_event: &Event| {
                if !da_move.get() {
                    return;
                }
                if let EventKind::PointerMove(target_point) = interaction_event.get_kind() {
                    let dy: f32 = target_point.get_y() - sy_move.get();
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
                            if let Some(item_count) = tree.get_node_mut(panel) {
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style
                                    .get_mut_layout()
                                    .set_height(Length::Number(next_h));
                                computed_style
                                    .get_mut_paint()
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
            ctx.on_pointer_cancel(target_node, move |_: &Event| {
                if !da_cancel.replace(false) {
                    return;
                }
                dm_cancel.set(false);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        let cur_ty: f32 = tree
                            .get_node(panel)
                            .map(|scene_node: &SceneNode| {
                                scene_node
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_y()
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
                        } else if let Some(node_entry) = tree.get_node_mut(panel) {
                            node_entry
                                .get_mut_style()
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
            ctx.on_pointer_up(target_node, move |event_payload: &Event| {
                if !da_up.replace(false) {
                    return;
                }
                let dy: f32 = match event_payload.get_kind() {
                    EventKind::PointerUp(vertex_point) => vertex_point.get_y() - sy_up.get(),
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
                            .map(|normal_vec: &SceneNode| {
                                normal_vec
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_y()
                            })
                            .unwrap_or(0.0);
                        if let Some(total_len) = tree.get_node_mut(panel) {
                            total_len
                                .get_mut_style()
                                .get_mut_layout()
                                .set_height(Length::Number(target_h));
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
                        } else if let Some(item_count_primary) = tree.get_node_mut(panel) {
                            item_count_primary
                                .get_mut_style()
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
        ctx.on_pointer_down(scrim, move |dispatched_event: &Event| {
            if dispatched_event.get_target() == scrim {
                scrim_down_moved.set(false);
            }
        });
        let click_moved: Rc<Cell<bool>> = drag_moved.clone();
        ctx.on_click(scrim, move |event_item: &Event| {
            if click_moved.replace(false) {
                return;
            }
            if event_item.get_target() == scrim {
                let _: bool = open.set_if_changed(false);
            }
        });
        for key_target in [scrim, panel].into_iter() {
            ctx.on_key(key_target, move |ui_event_primary: &Event| {
                if matches!(
                    ui_event_primary.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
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
        let has_live_theme: bool = UiThemeState::active().is_some();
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
                        if let Some(item_count_secondary) = tree.get_node_mut(scrim) {
                            item_count_secondary
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(scrim, DIRTY_PAINT);
                        }
                        if let Some(item_count_next) = tree.get_node_mut(panel) {
                            item_count_next
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                        if let Some(item_count_alt) = tree.get_node_mut(grabber_pill) {
                            item_count_alt
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(
                                    live_p.get_muted_foreground().with_alpha(128),
                                ));
                            tree.mark_dirty(grabber_pill, DIRTY_PAINT);
                        }
                        if let Some(item_count_inner) = tree.get_node_mut(title_node) {
                            item_count_inner
                                .get_mut_style()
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
                        if let Some(item_count_local) = tree.get_node_mut(sheet_scroll) {
                            item_count_local
                                .get_mut_style()
                                .get_mut_layout()
                                .set_padding(Edges::new(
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
                            if let Some(item_count_cur) = tree.get_node_mut(panel) {
                                item_count_cur
                                    .get_mut_style()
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
                        let next_len: Length = Length::Number(target_h);
                        let changed: bool = if let Some(item_count_slot) = tree.get_node_mut(panel)
                        {
                            if item_count_slot.style_ref().get_layout().get_height() != next_len {
                                item_count_slot
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_height(next_len);
                                item_count_slot
                                    .get_mut_style()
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
                            let was_visible: bool = tree.get_node(scrim).is_some_and(
                                |scene_node_primary: &SceneNode| {
                                    scene_node_primary.style_ref().get_layout().get_display()
                                        != Display::None
                                },
                            );
                            let start_scrim_op: f32 = if was_visible {
                                tree.get_node(scrim)
                                    .map(|scene_node_secondary: &SceneNode| {
                                        scene_node_secondary.style_ref().get_paint().get_opacity()
                                    })
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let start_ty: f32 = if was_visible {
                                tree.get_node(panel)
                                    .map(|scene_node_next: &SceneNode| {
                                        scene_node_next
                                            .style_ref()
                                            .get_paint()
                                            .get_transform()
                                            .get_translate_y()
                                    })
                                    .unwrap_or(def_h)
                            } else {
                                def_h
                            };
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(item_count_2) = tree.get_node_mut(scrim) {
                                let element_style: &mut Style = item_count_2.get_mut_style();
                                element_style.get_mut_layout().set_display(Display::Flex);
                                element_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_transform(Transform2D::default());
                            }
                            if let Some(item_count_3) = tree.get_node_mut(panel) {
                                let resolved_style: &mut Style = item_count_3.get_mut_style();
                                resolved_style
                                    .get_mut_layout()
                                    .set_height(Length::Number(def_h));
                                resolved_style.get_mut_paint().set_opacity(1.0);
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
                                tree.get_node(scrim)
                                    .is_none_or(|scene_node_alt: &SceneNode| {
                                        scene_node_alt.style_ref().get_layout().get_display()
                                            == Display::None
                                    });
                            if is_hidden {
                                if let Some(item_count_4) = tree.get_node_mut(scrim) {
                                    item_count_4
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_scrim_op: f32 = tree
                                .get_node(scrim)
                                .map(|scene_node_inner: &SceneNode| {
                                    scene_node_inner.style_ref().get_paint().get_opacity()
                                })
                                .unwrap_or(1.0);
                            let (cur_ty, panel_h): (f32, f32) = tree
                                .get_node(panel)
                                .map(|scene_node_local: &SceneNode| {
                                    let ty: f32 = scene_node_local
                                        .style_ref()
                                        .get_paint()
                                        .get_transform()
                                        .get_translate_y();
                                    let bounds_h: f32 =
                                        scene_node_local.get_layout_box().get_bounds().get_height();
                                    let lay_h: f32 = match scene_node_local
                                        .style_ref()
                                        .get_layout()
                                        .get_height()
                                    {
                                        Length::Number(px) if px > 40.0 => px,
                                        _ => def_h,
                                    };
                                    let half_extent: f32 =
                                        if bounds_h > 40.0 { bounds_h } else { lay_h };
                                    (ty, half_extent)
                                })
                                .unwrap_or((0.0, def_h));
                            tree.cancel_subtree_transitions(scrim);
                            if let Some(item_count_5) = tree.get_node_mut(scrim) {
                                item_count_5
                                    .get_mut_style()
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

/// Component rendering implementation for [`EuvPopover`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let open: Signal<bool> = self.get_open();
        let trigger: NodeId = self.get_trigger();
        let content: NodeId = self.get_content();
        let init_open: bool = open.get_untracked();
        let mut card: NodeId = NodeId::default();
        let column_fifth_style: Style = style! {
            Flex::AlignItems(AlignItems::Start)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let column_sixth_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Paint::Shadow(geometry.get_shadow_md())
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER - 10))
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open, Z_INDEX_DRAWER - 10, init_open);
        let wrap: NodeId = view! {
            column {
                style: column_fifth_style
                { trigger }
                portal {
                    node_ref: card
                    style: column_sixth_style
                    { content }
                }
                { backdrop }
            }
        };
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = UiThemeState::active().is_some();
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
                        if let Some(item_count) = tree.get_node_mut(card) {
                            item_count
                                .get_mut_style()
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
            bind_floating_portal_effect(
                ctx.clone(),
                handle,
                open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger,
                    popup: card,
                    backdrop: Some(backdrop),
                    match_trigger_width: false,
                    max_height_cap: 0.0,
                    extra_dirty: None,
                },
                init_open,
            )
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
        ctx.on_click(trigger, move |_: &Event| {
            let _: bool = open.set(!open.get_untracked());
        });
        attach_floating_portal_close_keys(&mut ctx, open, &[trigger, card]);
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

/// Component rendering implementation for [`EuvTooltip`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let (tip_bg, tip_fg): (Color, Color) = Self::tip_colors(theme_palette);
        let trigger: NodeId = self.get_trigger();
        let pinned: bool = self.get_always_visible();
        let Self { text, .. } = self;
        let text_owned: String = text.clone();
        let hovered: Signal<bool> = Signal::new(pinned);
        let cursor_pos: Signal<Option<Point>> = Signal::new(None);
        let mut tip: NodeId = NodeId::default();
        let mut tip_text: NodeId = NodeId::default();
        let column_quaternary_style: Style = style! {
            Flex::AlignItems(AlignItems::Start)
        };
        let row_tertiary_style: Style = style! {
            Layout::Display(if pinned { Display::Flex } else { Display::None })
            Layout::Position(if pinned { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(geometry.get_control_sm() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Paint::Background(tip_bg)
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
            Paint::Shadow(geometry.get_shadow_md())
            Interact::PointerEvents(PointerEvents::None)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_TOOLTIP))
        };
        let text_sixth_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Color(tip_fg)
        };
        let wrap: NodeId = view! {
            column {
                style: column_quaternary_style
                { trigger }
                portal {
                    node_ref: tip
                    style: row_tertiary_style
                    text {
                        node_ref: tip_text
                        style: text_sixth_style
                        { text_owned }
                    }
                }
            }
        };
        if !pinned {
            let on_tip_enter = move |_: &Event| {
                let _: bool = hovered.set_if_changed(true);
            };
            let on_tip_move = move |ev: &Event| {
                if let EventKind::PointerMove(pt) = ev.get_kind() {
                    let _: bool = cursor_pos.set_if_changed(Some(*pt));
                    let _: bool = hovered.set_if_changed(true);
                }
            };
            let on_tip_leave = move |_: &Event| {
                let _: bool = hovered.set_if_changed(false);
                let _: bool = cursor_pos.set_if_changed(None);
            };
            ctx.on_pointer_enter(wrap, on_tip_enter);
            ctx.on_pointer_move(wrap, on_tip_move);
            ctx.on_pointer_leave(wrap, on_tip_leave);
        }
        let handle_tip: SceneHandle = ctx.get_scene().clone();
        let handle_cursor: SceneHandle = handle_tip.clone();
        let handle_theme: SceneHandle = handle_tip.clone();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = UiThemeState::active().is_some();
        let tip_ctx: Context = ctx.clone();
        let run_tip_scope = move |_: Scope| -> Effect {
            let theme_eff_fn = move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(tok.key());
                if prev_key == tok.key() {
                    return;
                }
                let (next_bg, next_fg): (Color, Color) = Self::tip_colors(tok.get_palette());
                let next_shadow: Shadow = tok.get_geometry().get_shadow_md();
                let write_theme = move |tree: &mut SceneTree| {
                    if let Some(item_count) = tree.get_node_mut(tip) {
                        item_count
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_bg))
                            .set_shadow(Some(next_shadow));
                        tree.mark_dirty(tip, DIRTY_PAINT);
                    }
                    if let Some(node_entry) = tree.get_node_mut(tip_text) {
                        node_entry.get_mut_style().get_mut_text().set_color(next_fg);
                        tree.mark_dirty(tip_text, DIRTY_PAINT);
                    }
                };
                handle_theme.with_write(write_theme, ());
            };
            let _: Effect = Effect::new(theme_eff_fn);
            let cursor_eff_fn = move || {
                let is_open: bool = hovered.get();
                let pos_opt: Option<Point> = cursor_pos.get();
                let vp: Size = vp_sig.get();
                let safe: SafeAreaInsets = safe_sig.get();
                let anchor: FloatingPortalAnchor = FloatingPortalAnchor {
                    trigger,
                    popup: tip,
                    backdrop: None,
                    match_trigger_width: false,
                    max_height_cap: 0.0,
                    extra_dirty: None,
                };
                if !is_open {
                    handle_cursor.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node) = tree.get_node_mut(tip) {
                                node.get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::None);
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(tip, dirty_l | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                    return;
                }
                let Some(pt) =
                    pos_opt.filter(|p: &Point| p.get_x().is_finite() && p.get_y().is_finite())
                else {
                    handle_cursor.with_write(
                        |tree: &mut SceneTree| {
                            sync_floating_portal_open(tree, anchor, true, vp, safe);
                        },
                        (),
                    );
                    return;
                };
                let min_x: f32 = safe.get_left().max(0.0) + SPACE_XS;
                let min_y: f32 = safe.get_top().max(0.0) + SPACE_XS;
                let max_right: f32 =
                    (vp.get_width() - safe.get_right().max(0.0) - SPACE_XS).max(min_x + 40.0);
                let max_bottom: f32 =
                    (vp.get_height() - safe.get_bottom().max(0.0) - SPACE_XS).max(min_y + 24.0);
                handle_cursor.with_write(
                    |tree: &mut SceneTree| {
                        let (tip_w, tip_h): (f32, f32) = tree
                            .get_node(tip)
                            .map(|n: &SceneNode| {
                                let b: Rect = n.get_layout_box().get_bounds();
                                (
                                    if b.get_width() > 4.0 && b.get_width() < vp.get_width() * 0.6 {
                                        b.get_width()
                                    } else {
                                        140.0
                                    },
                                    if b.get_height() > 4.0 {
                                        b.get_height()
                                    } else {
                                        26.0
                                    },
                                )
                            })
                            .unwrap_or((140.0, 26.0));
                        let mut left_x: f32 = pt.get_x() + 12.0;
                        if left_x + tip_w > max_right {
                            left_x = (pt.get_x() - tip_w - 10.0).max(min_x);
                        }
                        left_x = left_x.clamp(min_x, (max_right - tip_w).max(min_x));
                        let mut top_y: f32 = pt.get_y() + 16.0;
                        if top_y + tip_h > max_bottom {
                            top_y = (pt.get_y() - tip_h - 10.0).max(min_y);
                        }
                        top_y = top_y.clamp(min_y, (max_bottom - tip_h).max(min_y));
                        if let Some(node) = tree.get_node_mut(tip) {
                            let lay: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
                            lay.set_display(Display::Flex)
                                .set_position(Position::Fixed)
                                .set_left(Some(left_x))
                                .set_top(Some(top_y))
                                .set_right(None)
                                .set_bottom(None);
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(tip, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            };
            if pinned {
                bind_floating_portal_effect(
                    tip_ctx,
                    handle_tip,
                    hovered,
                    vp_sig,
                    safe_sig,
                    FloatingPortalAnchor {
                        trigger,
                        popup: tip,
                        backdrop: None,
                        match_trigger_width: false,
                        max_height_cap: 0.0,
                        extra_dirty: None,
                    },
                    pinned,
                )
            } else {
                Effect::new(cursor_eff_fn)
            }
        };
        let (scope, _): (Scope, Effect) = Scope::run(run_tip_scope);
        let attach_tip_scope = move |tree: &mut SceneTree| {
            if has_live_theme {
                mark_theme_owned(tree, &[tip, tip_text]);
            }
            tree.attach_scope(wrap, scope);
        };
        ctx.get_scene().with_write(attach_tip_scope, ());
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
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::OptionItem, is_selected, is_hovered, false);
        (surface.get_bg(), surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvDropdown`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let bg_s: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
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
        let menu_r: f32 = geometry.get_radius_md();
        let item_r: f32 = concentric_radius(menu_r, CONTROL_INSET);
        let mut trigger_node: NodeId = NodeId::default();
        let mut trigger_label: NodeId = NodeId::default();
        let mut chevron_node: NodeId = NodeId::default();
        let mut menu: NodeId = NodeId::default();
        let suppress_trigger_click: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let suppress_toggle_click: Rc<Cell<bool>> = Rc::clone(&suppress_trigger_click);
        let on_toggle = move |_: &Event| {
            if suppress_toggle_click.replace(false) {
                return;
            }
            if !open.get_untracked() {
                let _: bool =
                    hovered_idx.set_if_changed(Some(last_selected.get_untracked().unwrap_or(0)));
            }
            let _: bool = open.set(!open.get_untracked());
        };
        let option_count: usize = items.len();
        let suppress_key_click: Rc<Cell<bool>> = Rc::clone(&suppress_trigger_click);
        let on_trigger_key = move |ui_event: &Event| {
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            match code {
                KeyCode::ArrowDown | KeyCode::ArrowUp if option_count > 0 => {
                    let current: usize = hovered_idx
                        .get_untracked()
                        .or(last_selected.get_untracked())
                        .unwrap_or(0);
                    let next: usize = if *code == KeyCode::ArrowDown {
                        (current + 1) % option_count
                    } else {
                        (current + option_count - 1) % option_count
                    };
                    let _: bool = open.set_if_changed(true);
                    let _: bool = hovered_idx.set_if_changed(Some(next));
                }
                KeyCode::Enter | KeyCode::Space if open.get_untracked() => {
                    if let Some(idx) = hovered_idx.get_untracked() {
                        let _: bool = last_selected.set_if_changed(Some(idx));
                        let _: bool = hovered_idx.set_if_changed(None);
                        let _: bool = open.set_if_changed(false);
                        suppress_key_click.set(true);
                    }
                }
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = open.set_if_changed(false);
                }
                _ => {}
            }
        };
        let on_escape = move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && open.get_untracked()
            {
                let _: bool = open.set_if_changed(false);
            }
        };
        let paint_chevron = move |bounds: Rect, draw_commands: &mut DisplayList| {
            let chevron_color: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            draw_commands.push(DrawCommand::Line {
                from: Point::new(cx - 4.0, cy - 2.0),
                to: Point::new(cx, cy + 2.5),
                color: chevron_color,
                width: 1.6,
            });
            draw_commands.push(DrawCommand::Line {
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
            let (init_item_bg, init_item_fg): (Color, Color) =
                Self::item_colors(theme_palette, is_sel, false);
            let on_pick = move |_: &Event| {
                let _: bool = last_selected.set_if_changed(Some(idx));
                let _: bool = hovered_idx.set_if_changed(None);
                let _: bool = open.set_if_changed(false);
            };
            let mut item_txt: NodeId = NodeId::default();
            let row_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(geometry.get_control_sm()))
                Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(init_item_bg)
                Paint::Radius(Length::Number(item_r))
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let text_fifth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(init_item_fg)
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let item_row: NodeId = view! {
                row {
                    style: row_secondary_style
                    role: A11yRole::MenuItem
                    a11y_label: item_label.clone()
                    on_click: on_pick
                    text {
                        node_ref: item_txt
                        style: text_fifth_style
                        { item_label.clone() }
                    }
                }
            };
            ctx.on_pointer_enter(item_row, move |_: &Event| {
                let _: bool = hovered_idx.set_if_changed(Some(idx));
            });
            ctx.on_pointer_leave(item_row, move |_: &Event| {
                if hovered_idx.get_untracked() == Some(idx) {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            });
            ctx.on_key(item_row, on_escape);
            item_pairs.push((item_row, item_txt));
            menu_items.push(item_row);
        }
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
        };
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(bg_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), bg_s.get_border()))
            Paint::Radius(Length::Number(menu_r))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Interact::StopScroll(Toggle::On)
        };
        let text_quaternary_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(bg_s.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let canvas_style: Style = style! {
            Width::Size(Length::Number(12.0))
            Height::Size(Length::Number(12.0))
            Flex::Shrink(FlexFactor::None)
        };
        let column_tertiary_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
            Paint::Radius(Length::Number(menu_r))
            Paint::Shadow(geometry.get_shadow_md())
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER - 10))
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open, Z_INDEX_DRAWER - 10, init_open);
        let wrap: NodeId = view! {
            column {
                style: column_secondary_style
                row {
                    node_ref: trigger_node
                    style: row_style
                    role: A11yRole::Button
                    a11y_label: label_owned.clone()
                    on_click: on_toggle
                    text {
                        node_ref: trigger_label
                        style: text_quaternary_style
                        { label_owned }
                    }
                    canvas {
                        node_ref: chevron_node
                        style: canvas_style
                        painter: paint_chevron
                    }
                }
                portal {
                    node_ref: menu
                    style: column_tertiary_style
                    role: A11yRole::Menu
                    ..menu_items
                }
                { backdrop }
            }
        };
        ctx.on_key(trigger_node, on_trigger_key);
        ctx.on_key(menu, on_escape);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_items: SceneHandle = handle.clone();
        let owned_item_nodes: Vec<NodeId> = item_pairs
            .iter()
            .flat_map(|&(row_id, txt_id): &(NodeId, NodeId)| [row_id, txt_id])
            .collect();
        let prev_item_state: Cell<(Option<usize>, Option<usize>, ThemeKey)> =
            Cell::new((init_sel, None, init_tok.key()));
        let has_live_theme: bool = UiThemeState::active().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, DROPDOWN_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
            let _: Effect = Effect::new(move || {
                if !open.get() {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            });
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
                            if let Some(item_count) = tree.get_node_mut(trigger_node) {
                                let trig_hover_bg: Color = live_p
                                    .interaction_colors(
                                        InteractionRole::OutlineSurface,
                                        false,
                                        true,
                                        false,
                                    )
                                    .get_bg();
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint
                                    .set_background(Some(live_bg.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        live_bg.get_border(),
                                    ));
                                let mut hover_paint: PaintStyle = *paint;
                                let _: &mut PaintStyle =
                                    hover_paint.set_background(Some(trig_hover_bg));
                                let _: &mut SceneNode =
                                    item_count.set_hover_style(Some(hover_paint));
                                tree.mark_dirty(trigger_node, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(trigger_label) {
                                node_entry
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(live_bg.get_fg());
                                tree.mark_dirty(trigger_label, DIRTY_PAINT);
                            }
                            tree.mark_dirty(chevron_node, DIRTY_PAINT);
                            if let Some(normal_vec) = tree.get_node_mut(menu) {
                                normal_vec
                                    .get_mut_style()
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
                            if let Some(total_len) = tree.get_node_mut(row_id) {
                                total_len
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg));
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                            if let Some(item_count_primary) = tree.get_node_mut(txt_id) {
                                item_count_primary
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(fg);
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            });
            bind_floating_portal_effect(
                ctx.clone(),
                handle,
                open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_node,
                    popup: menu,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: Some(chevron_node),
                },
                init_open,
            )
        });
        let init_trig_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
            .get_bg();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(trig_node) = tree.get_node_mut(trigger_node) {
                    let mut hover_paint: PaintStyle = trig_node.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(init_trig_hover_bg));
                    let _: &mut SceneNode = trig_node.set_hover_style(Some(hover_paint));
                }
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

/// Component rendering implementation for [`EuvNotification`].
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
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let tone: EuvTone = self.get_tone();
        let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let accent: Color = Self::tone_border(theme_palette, tone);
        let (title_fg, msg_fg): (Color, Color) = Self::text_colors(theme_palette);
        let visible: Signal<bool> = self.get_visible();
        let Self { title, message, .. } = self;
        let title_owned: String = title.clone();
        let message_owned: String = message.clone();
        let init_vis: bool = visible.get_untracked();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let mut title_node: NodeId = NodeId::default();
        let mut msg_node: NodeId = NodeId::default();
        let portal_secondary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(if init_vis { Display::Flex } else { Display::None })
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(SPACE_LG + init_safe.get_top()), Some(SPACE_LG + init_safe.get_right()), None, None))
            Width::Size(Length::Percent(90.0))
            Width::Max(Length::Number(340.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), accent))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Paint::Shadow(geometry.get_shadow_lg())
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(if init_vis { PointerEvents::Auto } else { PointerEvents::None })
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_TOAST))
        };
        let text_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(title_fg)
        };
        let text_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(msg_fg)
        };
        let card: NodeId = view! {
            portal {
                style: portal_secondary_style
                role: A11yRole::Alert
                a11y_label: title_owned.clone()
                text {
                    node_ref: title_node
                    style: text_secondary_style
                    { title_owned }
                }
                text {
                    node_ref: msg_node
                    style: text_tertiary_style
                    { message_owned }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_safe: SceneHandle = handle.clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_vis: Rc<Cell<bool>> = Rc::new(Cell::new(init_vis));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = UiThemeState::active().is_some();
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
                        if let Some(item_count) = tree.get_node_mut(card) {
                            item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(live_g.get_border_width(), live_accent))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(card, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(title_node) {
                            node_entry
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_title_fg);
                            tree.mark_dirty(title_node, DIRTY_PAINT);
                        }
                        if let Some(normal_vec) = tree.get_node_mut(msg_node) {
                            normal_vec
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_msg_fg);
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
                        if let Some(total_len) = tree.get_node_mut(card) {
                            total_len
                                .get_mut_style()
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
                                tree.get_node(card).is_some_and(|scene_node: &SceneNode| {
                                    scene_node.style_ref().get_layout().get_display()
                                        != Display::None
                                });
                            let (op, tx, ty, scale_factor): (f32, f32, f32, f32) = if was_shown {
                                tree.get_node(card)
                                    .map(|scene_node_primary: &SceneNode| {
                                        let paint_style: PaintStyle =
                                            scene_node_primary.style_ref().get_paint();
                                        let transform_val: Transform2D =
                                            paint_style.get_transform();
                                        (
                                            paint_style.get_opacity(),
                                            transform_val.get_translate_x(),
                                            transform_val.get_translate_y(),
                                            transform_val.get_scale_x(),
                                        )
                                    })
                                    .unwrap_or((0.0, 36.0, 0.0, 0.95))
                            } else {
                                (0.0, 36.0, 0.0, 0.95)
                            };
                            tree.cancel_subtree_transitions(card);
                            if let Some(item_count_primary) = tree.get_node_mut(card) {
                                let computed_style: &mut Style = item_count_primary.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto);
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
                                .with_scale(scale_factor, 1.0)
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool = tree.get_node(card).is_none_or(
                                |scene_node_secondary: &SceneNode| {
                                    scene_node_secondary.style_ref().get_layout().get_display()
                                        == Display::None
                                },
                            );
                            if is_hidden {
                                if let Some(item_count_secondary) = tree.get_node_mut(card) {
                                    item_count_secondary
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let (op, tx, ty, dpi_scale): (f32, f32, f32, f32) = tree
                                .get_node(card)
                                .map(|scene_node_next: &SceneNode| {
                                    let node_paint_style: PaintStyle =
                                        scene_node_next.style_ref().get_paint();
                                    let object_transform: Transform2D =
                                        node_paint_style.get_transform();
                                    (
                                        node_paint_style.get_opacity(),
                                        object_transform.get_translate_x(),
                                        object_transform.get_translate_y(),
                                        object_transform.get_scale_x(),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(card);
                            if let Some(item_count_next) = tree.get_node_mut(card) {
                                item_count_next
                                    .get_mut_style()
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
                                .with_scale(dpi_scale, 0.96)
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

/// Component rendering implementation for [`EuvLoading`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let active: Signal<bool> = self.get_active();
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let init_active: bool = active.get_untracked();
        let mut card: NodeId = NodeId::default();
        let mut label_node: NodeId = NodeId::default();
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(if init_active { Display::Flex } else { Display::None })
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(theme_palette.get_overlay())
            Interact::PointerEvents(if init_active { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL))
        };
        let column_style: Style = style! {
            Space::Padding(Edges::symmetric(SPACE_LG, SPACE_XL))
            Space::Gap(Length::Number(SPACE_MD))
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
            Paint::Shadow(geometry.get_shadow_lg())
        };
        let text_style: Style = style! {
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(card_s.get_fg())
        };
        let portal: NodeId = view! {
            portal {
                style: portal_style
                column {
                    node_ref: card
                    style: column_style
                    EuvSpinner {
                        size: 32.0
                        tokens: init_tok
                    }
                    text {
                        node_ref: label_node
                        style: text_style
                        { label_owned }
                    }
                }
            }
        };
        ctx.on_click(portal, move |ui_event: &Event| {
            if ui_event.get_target() == portal {
                let _: bool = active.set_if_changed(false);
            }
        });
        for key_target in [portal, card].into_iter() {
            ctx.on_key(key_target, move |interaction_event: &Event| {
                if matches!(
                    interaction_event.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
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
        let has_live_theme: bool = UiThemeState::active().is_some();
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
                        if let Some(item_count) = tree.get_node_mut(portal) {
                            item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(portal, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(card) {
                            node_entry
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(card, DIRTY_PAINT);
                        }
                        if let Some(normal_vec) = tree.get_node_mut(label_node) {
                            normal_vec
                                .get_mut_style()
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
                                tree.get_node(portal).is_some_and(|scene_node: &SceneNode| {
                                    scene_node.style_ref().get_layout().get_display()
                                        != Display::None
                                });
                            let start_bg_op: f32 = if was_visible {
                                tree.get_node(portal)
                                    .map(|total_len: &SceneNode| {
                                        total_len.style_ref().get_paint().get_opacity()
                                    })
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let (c_op, c_tx, c_ty, c_sc): (f32, f32, f32, f32) = if was_visible {
                                tree.get_node(card)
                                    .map(|scene_node_primary: &SceneNode| {
                                        let paint_style: PaintStyle =
                                            scene_node_primary.style_ref().get_paint();
                                        let transform_val: Transform2D =
                                            paint_style.get_transform();
                                        (
                                            paint_style.get_opacity(),
                                            transform_val.get_translate_x(),
                                            transform_val.get_translate_y(),
                                            transform_val.get_scale_x(),
                                        )
                                    })
                                    .unwrap_or((0.0, 0.0, 18.0, 0.93))
                            } else {
                                (0.0, 0.0, 18.0, 0.93)
                            };
                            tree.cancel_subtree_transitions(portal);
                            if let Some(item_count_primary) = tree.get_node_mut(portal) {
                                let computed_style: &mut Style = item_count_primary.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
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
                            let is_hidden: bool = tree.get_node(portal).is_none_or(
                                |scene_node_secondary: &SceneNode| {
                                    scene_node_secondary.style_ref().get_layout().get_display()
                                        == Display::None
                                },
                            );
                            if is_hidden {
                                if let Some(item_count_secondary) = tree.get_node_mut(portal) {
                                    item_count_secondary
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_bg_op: f32 = tree
                                .get_node(portal)
                                .map(|scene_node_next: &SceneNode| {
                                    scene_node_next.style_ref().get_paint().get_opacity()
                                })
                                .unwrap_or(1.0);
                            let (c_op, c_tx, c_ty, c_sc): (f32, f32, f32, f32) = tree
                                .get_node(card)
                                .map(|scene_node_alt: &SceneNode| {
                                    let node_paint_style: PaintStyle =
                                        scene_node_alt.style_ref().get_paint();
                                    let object_transform: Transform2D =
                                        node_paint_style.get_transform();
                                    (
                                        node_paint_style.get_opacity(),
                                        object_transform.get_translate_x(),
                                        object_transform.get_translate_y(),
                                        object_transform.get_scale_x(),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(portal);
                            if let Some(item_count_next) = tree.get_node_mut(portal) {
                                item_count_next
                                    .get_mut_style()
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

/// URL parsing helpers for `EuvWebViewSheet`.
impl EuvWebViewSheet {
    /// Extracts `(badge, host, path)` display segments from a raw URL string.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw target URL string.
    ///
    /// # Returns
    ///
    /// - `(&'static str, String, String)` - `(scheme_badge, host_authority, path_summary)`.
    #[must_use]
    pub fn summarize_url(raw_url: &str) -> (&'static str, String, String) {
        let trimmed: &str = raw_url.trim();
        if trimmed.is_empty() {
            return (
                WEBVIEW_HTTP_BADGE,
                WEBVIEW_EMPTY_URL_TEXT.to_string(),
                "/".to_string(),
            );
        }
        let (badge, rest): (&'static str, &str) =
            if let Some(after_https) = trimmed.strip_prefix(WEBVIEW_HTTPS_PREFIX) {
                (WEBVIEW_HTTPS_BADGE, after_https)
            } else if let Some(after_http) = trimmed.strip_prefix(WEBVIEW_HTTP_PREFIX) {
                (WEBVIEW_HTTP_BADGE, after_http)
            } else {
                (WEBVIEW_HTTP_BADGE, trimmed)
            };
        let (host_part, path_part): (&str, &str) = match rest.find('/') {
            Some(slash_idx) => (&rest[..slash_idx], &rest[slash_idx..]),
            None => (rest, "/"),
        };
        let host_label: String = if host_part.is_empty() {
            WEBVIEW_EMPTY_URL_TEXT.to_string()
        } else {
            host_part.to_string()
        };
        (badge, host_label, path_part.to_string())
    }
}

/// Component rendering implementation for [`EuvWebViewSheet`].
impl EuvWebViewSheet {
    /// Renders `EuvWebViewSheet` as a bottom half-sheet drawer synchronized with the native WebView bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted portal root node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tokens.get_palette();
        let init_geometry: ThemeGeometry = init_tokens.get_geometry();
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let viewport_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_area_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let init_safe: SafeAreaInsets = safe_area_sig.get_untracked();
        let init_viewport_height: f32 = viewport_sig.get_untracked().get_height().max(320.0);
        let init_default_height: f32 = (init_viewport_height * 0.56).clamp(300.0, 480.0);
        let open_sig: Signal<bool> = self.get_open();
        let url_sig: Signal<String> = self.get_url();
        let title_owned: String = self.get_title().clone();
        let title_for_bridge: String = title_owned.clone();
        let expanded_sig: Signal<bool> = Signal::new(false);
        let reload_count_sig: Signal<u32> = Signal::new(1);
        let drag_active_cell: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_start_y_cell: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
        let drag_base_height_cell: Rc<Cell<f32>> = Rc::new(Cell::new(init_default_height));
        let drag_moved_cell: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let mut sheet_panel_node: NodeId = NodeId::default();
        let mut grabber_row_node: NodeId = NodeId::default();
        let mut grabber_pill_node: NodeId = NodeId::default();
        let mut header_bar_node: NodeId = NodeId::default();
        let mut body_scroll_node: NodeId = NodeId::default();
        let sheet_corner_radius: f32 = init_geometry.get_radius_xl();
        let mut panel_base_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
        };
        let _: &mut PaintStyle = panel_base_style
            .get_mut_paint()
            .set_radius(CornerRadius::new(
                sheet_corner_radius,
                sheet_corner_radius,
                0.0,
                0.0,
            ));
        let scrim_portal_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(Display::None)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::End)
            Paint::Background(init_palette.get_overlay())
            Paint::Opacity(Opacity::Transparent)
            Interact::PointerEvents(PointerEvents::None)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER))
        };
        let panel_column_style: Style = style! {
            panel_base_style
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(init_default_height))
            Height::Max(Length::Percent(92.0))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Shadow(init_geometry.get_shadow_lg())
            Layout::Overflow(Overflow::Hidden)
        };
        let grabber_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(24.0))
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Interact::Cursor(CursorIcon::NsResize)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        };
        let grabber_pill_style: Style = style! {
            Width::Size(Length::Number(44.0))
            Height::Size(Length::Number(5.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_palette.get_muted_foreground().with_alpha(128))
        };
        let header_row_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(
                0.0,
                SPACE_MD + init_safe.get_right(),
                SPACE_SM,
                SPACE_MD + init_safe.get_left()
            ))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Flex::Shrink(FlexFactor::None)
        };
        let address_pill_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let live_geo: ThemeGeometry = live_tok.get_geometry();
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Height::Size(Length::Number(live_geo.get_control_sm()))
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(live_pal.get_muted())
                Paint::Border(Border::new(live_geo.get_border_width(), live_pal.get_border()))
                Paint::Radius(Length::Number(live_geo.get_radius_sm()))
                Layout::Overflow(Overflow::Hidden)
            }
        };
        let address_text_style = move || -> Style {
            let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(12.0))
                Text::Family(FontFamily::Monospace)
                Text::Color(live_pal.get_muted_foreground())
                Text::Overflow(TextOverflow::Ellipsis)
            }
        };
        let address_url_text = move || -> String {
            let current_url: String = url_sig.get();
            if current_url.trim().is_empty() {
                WEBVIEW_EMPTY_URL_TEXT.to_string()
            } else {
                current_url
            }
        };
        let controls_row_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let icon_button_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let live_geo: ThemeGeometry = live_tok.get_geometry();
            let ctrl_size: f32 = live_geo.get_control_sm();
            let surface_cols: SurfaceColors =
                live_pal.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(ctrl_size))
                Height::Size(Length::Number(ctrl_size))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(surface_cols.get_bg())
                Paint::Border(Border::new(live_geo.get_border_width(), surface_cols.get_border()))
                Paint::Radius(Length::Number(live_geo.get_radius_sm()))
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
        };
        let icon_canvas_style: Style = style! {
            Width::Size(Length::Number(14.0))
            Height::Size(Length::Number(14.0))
        };
        let paint_reload_icon = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_pal: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            draw_euv_icon(
                EuvIconName::Refresh,
                bounds,
                display_list,
                live_pal.get_foreground(),
            );
        };
        let paint_external_icon = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_pal: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            draw_euv_icon(
                EuvIconName::Maximize,
                bounds,
                display_list,
                live_pal.get_primary(),
            );
        };
        let paint_close_icon = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_pal: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            draw_euv_icon(
                EuvIconName::Close,
                bounds,
                display_list,
                live_pal.get_foreground(),
            );
        };
        let title_reload: String = title_owned.clone();
        let on_reload_click = move |_: &Event| {
            let next_count: u32 = reload_count_sig.get_untracked().saturating_add(1);
            let _: bool = reload_count_sig.set(next_count);
            if !SystemCapabilities::reload_webview_sheet_bridge() {
                let current_url: String = url_sig.get_untracked();
                if !current_url.trim().is_empty() {
                    let _: bool =
                        SystemCapabilities::open_webview_sheet_bridge(&current_url, &title_reload);
                }
            }
        };
        let on_open_browser_click = move |_: &Event| {
            let current_url: String = url_sig.get_untracked();
            let _: bool = SystemCapabilities::open_external_url(&current_url);
        };
        let on_close_click = move |_: &Event| {
            let _: bool = open_sig.set_if_changed(false);
        };
        let divider_style = move || -> Style {
            let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Paint::Background(live_pal.get_border())
            }
        };
        let scroll_viewport_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(
                SPACE_MD,
                SPACE_MD + init_safe.get_right(),
                SPACE_LG + init_safe.get_bottom(),
                SPACE_MD + init_safe.get_left()
            ))
            Space::Gap(Length::Number(SPACE_MD))
            Interact::StopScroll(Toggle::On)
        };
        let preview_card_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let live_geo: ThemeGeometry = live_tok.get_geometry();
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Min(Length::Number(180.0))
                Space::Padding(Edges::all(SPACE_LG))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(live_pal.get_background())
                Paint::Border(Border::new(live_geo.get_border_width(), live_pal.get_border()))
                Paint::Radius(Length::Number(live_geo.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            }
        };
        let host_heading_style = move || -> Style {
            let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(16.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(live_pal.get_foreground())
            }
        };
        let path_summary_style = move || -> Style {
            let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
            let readable_accent: Color =
                live_pal.readable_foreground_with(live_pal.get_primary(), live_pal.get_card());
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Family(FontFamily::Monospace)
                Text::Color(readable_accent)
            }
        };
        let caption_text_style = move || -> Style {
            let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Color(live_pal.get_muted_foreground())
            }
        };
        let host_heading_text = move || -> String {
            let current_url: String = url_sig.get();
            let (_, host_str, _): (&str, String, String) = Self::summarize_url(&current_url);
            host_str
        };
        let path_summary_text = move || -> String {
            let current_url: String = url_sig.get();
            let loads: u32 = reload_count_sig.get();
            let (badge_str, _, path_str): (&str, String, String) =
                Self::summarize_url(&current_url);
            format!("{badge_str} · Path {path_str} · Load #{loads}")
        };
        let scrim_node: NodeId = view! {
            portal {
                style: scrim_portal_style
                column {
                    node_ref: sheet_panel_node
                    style: panel_column_style
                    role: A11yRole::Dialog
                    a11y_label: title_owned.clone()
                    row {
                        node_ref: grabber_row_node
                        style: grabber_row_style
                        view {
                            node_ref: grabber_pill_node
                            style: grabber_pill_style
                        }
                    }
                    row {
                        node_ref: header_bar_node
                        style: header_row_style
                        row {
                            bind_style: address_pill_style
                            text {
                                bind_style: address_text_style
                                { address_url_text }
                            }
                        }
                        row {
                            style: controls_row_style
                            row {
                                bind_style: icon_button_style
                                role: A11yRole::Button
                                a11y_label: WEBVIEW_BUTTON_RELOAD_A11Y.to_string()
                                on_click: on_reload_click
                                canvas {
                                    style: icon_canvas_style
                                    painter: paint_reload_icon
                                }
                            }
                            row {
                                bind_style: icon_button_style
                                role: A11yRole::Button
                                a11y_label: WEBVIEW_BUTTON_BROWSER_A11Y.to_string()
                                on_click: on_open_browser_click
                                canvas {
                                    style: icon_canvas_style
                                    painter: paint_external_icon
                                }
                            }
                            row {
                                bind_style: icon_button_style
                                role: A11yRole::Button
                                a11y_label: WEBVIEW_BUTTON_CLOSE_A11Y.to_string()
                                on_click: on_close_click
                                canvas {
                                    style: icon_canvas_style
                                    painter: paint_close_icon
                                }
                            }
                        }
                    }
                    view {
                        bind_style: divider_style
                    }
                    scroll {
                        node_ref: body_scroll_node
                        style: scroll_viewport_style
                        column {
                            bind_style: preview_card_style
                            role: A11yRole::Region
                            a11y_label: WEBVIEW_CONTENT_REGION_A11Y.to_string()
                            text {
                                bind_style: host_heading_style
                                { host_heading_text }
                            }
                            text {
                                bind_style: path_summary_style
                                { path_summary_text }
                            }
                            text {
                                bind_style: caption_text_style
                                { WEBVIEW_CONTAINER_CAPTION }
                            }
                        }
                    }
                }
            }
        };
        let drag_down_active: Rc<Cell<bool>> = Rc::clone(&drag_active_cell);
        let drag_down_y: Rc<Cell<f32>> = Rc::clone(&drag_start_y_cell);
        let drag_down_h: Rc<Cell<f32>> = Rc::clone(&drag_base_height_cell);
        let drag_down_moved: Rc<Cell<bool>> = Rc::clone(&drag_moved_cell);
        let handle_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(grabber_row_node, move |event_ref: &Event| {
            if let EventKind::PointerDown(pointer_pos) = event_ref.get_kind() {
                handle_down.with_write(
                    |tree: &mut SceneTree| {
                        tree.cancel_subtree_transitions(sheet_panel_node);
                    },
                    (),
                );
                let vp_height: f32 = viewport_sig.get_untracked().get_height().max(320.0);
                let default_height: f32 = (vp_height * 0.56).clamp(300.0, 480.0);
                let current_height: f32 = handle_down
                    .node_screen_bounds(sheet_panel_node)
                    .map(|rect: Rect| rect.get_height())
                    .filter(|height_val: &f32| *height_val > 40.0)
                    .unwrap_or(default_height);
                drag_down_active.set(true);
                drag_down_y.set(pointer_pos.get_y());
                drag_down_h.set(current_height);
                drag_down_moved.set(false);
            }
        });
        for target_node in [grabber_row_node, sheet_panel_node, scrim_node].into_iter() {
            let handle_move: SceneHandle = ctx.get_scene().clone();
            let active_move: Rc<Cell<bool>> = Rc::clone(&drag_active_cell);
            let start_y_move: Rc<Cell<f32>> = Rc::clone(&drag_start_y_cell);
            let base_h_move: Rc<Cell<f32>> = Rc::clone(&drag_base_height_cell);
            let moved_flag: Rc<Cell<bool>> = Rc::clone(&drag_moved_cell);
            ctx.on_pointer_move(target_node, move |event_ref: &Event| {
                if !active_move.get() {
                    return;
                }
                if let EventKind::PointerMove(pointer_pos) = event_ref.get_kind() {
                    let delta_y: f32 = pointer_pos.get_y() - start_y_move.get();
                    if delta_y.abs() > 4.0 {
                        moved_flag.set(true);
                    }
                    let vp_height: f32 = viewport_sig.get_untracked().get_height().max(320.0);
                    let default_height: f32 = (vp_height * 0.56).clamp(300.0, 480.0);
                    let max_height: f32 = (vp_height * 0.88).clamp(default_height + 60.0, 780.0);
                    let raw_height: f32 = base_h_move.get() - delta_y;
                    let (next_height, translate_y): (f32, f32) = if raw_height >= default_height {
                        (raw_height.min(max_height), 0.0)
                    } else {
                        (default_height, (default_height - raw_height).max(0.0))
                    };
                    handle_move.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                                let panel_style: &mut Style = panel_mut.get_mut_style();
                                let _: &mut LayoutStyle = panel_style
                                    .get_mut_layout()
                                    .set_height(Length::Number(next_height));
                                let _: &mut PaintStyle = panel_style.get_mut_paint().set_transform(
                                    Transform2D::new(0.0, translate_y, 1.0, 1.0, 0.0),
                                );
                                let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(sheet_panel_node, dirty_layout | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let handle_cancel: SceneHandle = ctx.get_scene().clone();
            let active_cancel: Rc<Cell<bool>> = Rc::clone(&drag_active_cell);
            let moved_cancel: Rc<Cell<bool>> = Rc::clone(&drag_moved_cell);
            ctx.on_pointer_cancel(target_node, move |_: &Event| {
                if !active_cancel.replace(false) {
                    return;
                }
                moved_cancel.set(false);
                handle_cancel.with_write(
                    |tree: &mut SceneTree| {
                        let cur_ty: f32 = tree
                            .get_node(sheet_panel_node)
                            .map(|panel_node: &SceneNode| {
                                panel_node
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_y()
                            })
                            .unwrap_or(0.0);
                        if cur_ty.abs() > 0.5 {
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    sheet_panel_node,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        } else if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                            let _: &mut PaintStyle = panel_mut
                                .get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            tree.mark_dirty(sheet_panel_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let handle_up: SceneHandle = ctx.get_scene().clone();
            let active_up: Rc<Cell<bool>> = Rc::clone(&drag_active_cell);
            let start_y_up: Rc<Cell<f32>> = Rc::clone(&drag_start_y_cell);
            ctx.on_pointer_up(target_node, move |event_ref: &Event| {
                if !active_up.replace(false) {
                    return;
                }
                let delta_y: f32 = match event_ref.get_kind() {
                    EventKind::PointerUp(pointer_pos) => pointer_pos.get_y() - start_y_up.get(),
                    _ => 0.0,
                };
                let vp_height: f32 = viewport_sig.get_untracked().get_height().max(320.0);
                let default_height: f32 = (vp_height * 0.56).clamp(300.0, 480.0);
                let max_height: f32 = (vp_height * 0.88).clamp(default_height + 60.0, 780.0);
                let was_expanded: bool = expanded_sig.get_untracked();
                if delta_y > 52.0 {
                    if was_expanded && delta_y < 150.0 {
                        let _: bool = expanded_sig.set_if_changed(false);
                    } else {
                        let _: bool = open_sig.set_if_changed(false);
                        return;
                    }
                } else if delta_y < -40.0 {
                    let _: bool = expanded_sig.set_if_changed(true);
                }
                let target_height: f32 = if expanded_sig.get_untracked() {
                    max_height
                } else {
                    default_height
                };
                handle_up.with_write(
                    |tree: &mut SceneTree| {
                        let cur_ty: f32 = tree
                            .get_node(sheet_panel_node)
                            .map(|panel_node: &SceneNode| {
                                panel_node
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_y()
                            })
                            .unwrap_or(0.0);
                        if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                            let panel_style: &mut Style = panel_mut.get_mut_style();
                            let _: &mut LayoutStyle = panel_style
                                .get_mut_layout()
                                .set_height(Length::Number(target_height));
                            let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(sheet_panel_node, dirty_layout | DIRTY_PAINT);
                        }
                        if cur_ty.abs() > 0.5 {
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    sheet_panel_node,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        } else if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                            let _: &mut PaintStyle = panel_mut
                                .get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            tree.mark_dirty(sheet_panel_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
        }
        let scrim_down_moved: Rc<Cell<bool>> = Rc::clone(&drag_moved_cell);
        ctx.on_pointer_down(scrim_node, move |event_ref: &Event| {
            if event_ref.get_target() == scrim_node {
                scrim_down_moved.set(false);
            }
        });
        let click_moved_flag: Rc<Cell<bool>> = Rc::clone(&drag_moved_cell);
        ctx.on_click(scrim_node, move |event_ref: &Event| {
            if click_moved_flag.replace(false) {
                return;
            }
            if event_ref.get_target() == scrim_node {
                let _: bool = open_sig.set_if_changed(false);
            }
        });
        for key_target in [scrim_node, sheet_panel_node].into_iter() {
            ctx.on_key(key_target, move |event_ref: &Event| {
                if matches!(
                    event_ref.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && open_sig.get_untracked()
                {
                    let _: bool = open_sig.set_if_changed(false);
                }
            });
        }
        let scene_handle: SceneHandle = ctx.get_scene().clone();
        let scene_dim: SceneHandle = scene_handle.clone();
        let scene_safe: SceneHandle = scene_handle.clone();
        let scene_theme: SceneHandle = scene_handle.clone();
        let scene_state: SceneHandle = scene_handle.clone();
        let prev_open_cell: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let prev_url_cell: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let prev_theme_cell: Cell<ThemeKey> = Cell::new(init_tokens.key());
        let drag_dim_active: Rc<Cell<bool>> = Rc::clone(&drag_active_cell);
        let drag_close_active: Rc<Cell<bool>> = Rc::clone(&drag_active_cell);
        let drag_close_moved: Rc<Cell<bool>> = Rc::clone(&drag_moved_cell);
        let active_state_cell: Rc<Cell<bool>> = drag_active_cell;
        let moved_state_cell: Rc<Cell<bool>> = drag_moved_cell;
        let has_live_theme: bool = UiThemeState::active().is_some();
        let (sheet_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open_sig, WEBVIEW_SHEET_OVERLAY_NAME, Z_INDEX_DRAWER);
            let _: Effect = Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let old_key: ThemeKey = prev_theme_cell.replace(live_tok.key());
                if old_key == live_tok.key() {
                    return;
                }
                let live_pal: ThemePalette = live_tok.get_palette();
                let live_geo: ThemeGeometry = live_tok.get_geometry();
                let live_card: SurfaceColors = live_pal.surface(SurfaceRole::Card);
                scene_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(scrim_mut) = tree.get_node_mut(scrim_node) {
                            let _: &mut PaintStyle = scrim_mut
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_pal.get_overlay()));
                            tree.mark_dirty(scrim_node, DIRTY_PAINT);
                        }
                        if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                            let _: &mut PaintStyle = panel_mut
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_geo.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_geo.get_shadow_lg()));
                            tree.mark_dirty(sheet_panel_node, DIRTY_PAINT);
                        }
                        if let Some(pill_mut) = tree.get_node_mut(grabber_pill_node) {
                            let _: &mut PaintStyle = pill_mut
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(
                                    live_pal.get_muted_foreground().with_alpha(128),
                                ));
                            tree.mark_dirty(grabber_pill_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let safe_insets: SafeAreaInsets = safe_area_sig.get();
                scene_safe.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(header_mut) = tree.get_node_mut(header_bar_node) {
                            let _: &mut LayoutStyle = header_mut
                                .get_mut_style()
                                .get_mut_layout()
                                .set_padding(Edges::new(
                                    0.0,
                                    SPACE_MD + safe_insets.get_right(),
                                    SPACE_SM,
                                    SPACE_MD + safe_insets.get_left(),
                                ));
                            tree.mark_dirty(header_bar_node, dirty_layout | DIRTY_PAINT);
                        }
                        if let Some(scroll_mut) = tree.get_node_mut(body_scroll_node) {
                            let _: &mut LayoutStyle = scroll_mut
                                .get_mut_style()
                                .get_mut_layout()
                                .set_padding(Edges::new(
                                    SPACE_MD,
                                    SPACE_MD + safe_insets.get_right(),
                                    SPACE_LG + safe_insets.get_bottom(),
                                    SPACE_MD + safe_insets.get_left(),
                                ));
                            tree.mark_dirty(body_scroll_node, dirty_layout | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active && active_state_cell.replace(false) {
                    moved_state_cell.set(false);
                    scene_state.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                                let _: &mut PaintStyle = panel_mut
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
                                tree.mark_dirty(sheet_panel_node, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let _: Effect = Effect::new(move || {
                let vp_height: f32 = viewport_sig.get().get_height().max(320.0);
                let is_expanded: bool = expanded_sig.get();
                if !open_sig.get_untracked() || drag_dim_active.get() {
                    return;
                }
                let default_height: f32 = (vp_height * 0.56).clamp(300.0, 480.0);
                let max_height: f32 = (vp_height * 0.88).clamp(default_height + 60.0, 780.0);
                let target_height: f32 = if is_expanded {
                    max_height
                } else {
                    default_height
                };
                scene_dim.with_write(
                    |tree: &mut SceneTree| {
                        let next_len: Length = Length::Number(target_height);
                        let has_active_anim: bool = tree.has_active_transitions();
                        let changed: bool =
                            if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                                if panel_mut.style_ref().get_layout().get_height() != next_len {
                                    let _: &mut LayoutStyle = panel_mut
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_height(next_len);
                                    if !has_active_anim {
                                        let _: &mut PaintStyle = panel_mut
                                            .get_mut_style()
                                            .get_mut_paint()
                                            .set_transform(Transform2D::default());
                                    }
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                        if changed {
                            let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(sheet_panel_node, dirty_layout | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let is_open: bool = open_sig.get();
                let current_url: String = url_sig.get();
                let was_open: bool = prev_open_cell.replace(is_open);
                let vp_height: f32 = viewport_sig.get_untracked().get_height().max(320.0);
                let default_height: f32 = (vp_height * 0.56).clamp(300.0, 480.0);
                if is_open {
                    let needs_mount: bool = !was_open
                        || scene_handle.with_read(
                            |tree: &SceneTree| -> bool {
                                let is_hidden: bool = tree.get_node(scrim_node).is_none_or(
                                    |scrim_ref: &SceneNode| {
                                        scrim_ref.style_ref().get_layout().get_display()
                                            == Display::None
                                    },
                                );
                                is_hidden || tree.active_webview_node() != Some(body_scroll_node)
                            },
                            true,
                        );
                    if needs_mount {
                        let _: bool = expanded_sig.set_if_changed(false);
                        scene_handle.with_write(
                            |tree: &mut SceneTree| {
                                let was_visible: bool = tree.get_node(scrim_node).is_some_and(
                                    |scrim_ref: &SceneNode| {
                                        scrim_ref.style_ref().get_layout().get_display()
                                            != Display::None
                                    },
                                );
                                let start_scrim_op: f32 = if was_visible {
                                    tree.get_node(scrim_node)
                                        .map(|scrim_ref: &SceneNode| {
                                            scrim_ref.style_ref().get_paint().get_opacity()
                                        })
                                        .unwrap_or(0.0)
                                } else {
                                    0.0
                                }
                                .max(0.02);
                                let start_ty: f32 = if was_visible {
                                    tree.get_node(sheet_panel_node)
                                        .map(|panel_ref: &SceneNode| {
                                            panel_ref
                                                .style_ref()
                                                .get_paint()
                                                .get_transform()
                                                .get_translate_y()
                                        })
                                        .unwrap_or(default_height)
                                } else {
                                    default_height
                                };
                                tree.cancel_subtree_transitions(scrim_node);
                                if let Some(scrim_mut) = tree.get_node_mut(scrim_node) {
                                    let scrim_style: &mut Style = scrim_mut.get_mut_style();
                                    let _: &mut LayoutStyle =
                                        scrim_style.get_mut_layout().set_display(Display::Flex);
                                    let _: &mut PaintStyle = scrim_style
                                        .get_mut_paint()
                                        .set_opacity(start_scrim_op)
                                        .set_pointer_events(PointerEvents::Auto)
                                        .set_transform(Transform2D::default());
                                }
                                if let Some(panel_mut) = tree.get_node_mut(sheet_panel_node) {
                                    let panel_style: &mut Style = panel_mut.get_mut_style();
                                    let _: &mut LayoutStyle = panel_style
                                        .get_mut_layout()
                                        .set_height(Length::Number(default_height));
                                    let _: &mut PaintStyle =
                                        panel_style.get_mut_paint().set_opacity(1.0).set_transform(
                                            Transform2D::new(0.0, start_ty, 1.0, 1.0, 0.0),
                                        );
                                }
                                tree.set_active_webview_node(Some(body_scroll_node));
                                let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(scrim_node, dirty_layout | DIRTY_PAINT);
                                let enter_dur: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                                tree.start_transition(
                                    NodeTransition::fade(
                                        scrim_node,
                                        start_scrim_op,
                                        1.0,
                                        enter_dur,
                                        false,
                                    )
                                    .with_easing(MOTION_EASE_ENTER),
                                );
                                tree.start_transition(
                                    NodeTransition::slide_fade(
                                        sheet_panel_node,
                                        Point::new(0.0, start_ty),
                                        Point::new(0.0, 0.0),
                                        1.0,
                                        1.0,
                                        enter_dur,
                                        false,
                                    )
                                    .with_easing(MOTION_EASE_ENTER),
                                );
                            },
                            (),
                        );
                    }
                    let url_changed: bool =
                        if let Ok(mut prev_guard) = prev_url_cell.try_borrow_mut() {
                            if *prev_guard != current_url {
                                *prev_guard = current_url.clone();
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                    if (needs_mount || url_changed) && !current_url.trim().is_empty() {
                        if !needs_mount && SystemCapabilities::is_webview_sheet_native_attached() {
                            let _: bool = SystemCapabilities::open_webview_sheet_bridge(
                                &current_url,
                                &title_for_bridge,
                            );
                        } else {
                            let _: bool = SystemCapabilities::open_webview_sheet_bridge_deferred(
                                &current_url,
                                &title_for_bridge,
                            );
                        }
                    }
                } else if was_open {
                    SystemCapabilities::cancel_pending_webview_sheet_open();
                    if let Ok(mut prev_guard) = prev_url_cell.try_borrow_mut() {
                        prev_guard.clear();
                    }
                    drag_close_active.set(false);
                    drag_close_moved.set(false);
                    let _: bool = expanded_sig.set_if_changed(false);
                    let close_now: bool = scene_handle.with_write(
                        |tree: &mut SceneTree| -> bool {
                            let is_hidden: bool =
                                tree.get_node(scrim_node)
                                    .is_none_or(|scrim_ref: &SceneNode| {
                                        scrim_ref.style_ref().get_layout().get_display()
                                            == Display::None
                                    });
                            if is_hidden {
                                if let Some(scrim_mut) = tree.get_node_mut(scrim_node) {
                                    let _: &mut PaintStyle = scrim_mut
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                tree.clear_subtree_hover(scrim_node);
                                tree.set_active_webview_node(None);
                                return true;
                            }
                            let cur_scrim_op: f32 = tree
                                .get_node(scrim_node)
                                .map(|scrim_ref: &SceneNode| {
                                    scrim_ref.style_ref().get_paint().get_opacity()
                                })
                                .unwrap_or(1.0);
                            let (cur_ty, panel_h): (f32, f32) = tree
                                .get_node(sheet_panel_node)
                                .map(|panel_ref: &SceneNode| {
                                    let live_ty: f32 = panel_ref
                                        .style_ref()
                                        .get_paint()
                                        .get_transform()
                                        .get_translate_y();
                                    let bounds_h: f32 =
                                        panel_ref.get_layout_box().get_bounds().get_height();
                                    let layout_h: f32 =
                                        match panel_ref.style_ref().get_layout().get_height() {
                                            Length::Number(px_val) if px_val > 40.0 => px_val,
                                            _ => default_height,
                                        };
                                    let resolved_h: f32 =
                                        if bounds_h > 40.0 { bounds_h } else { layout_h };
                                    (live_ty, resolved_h)
                                })
                                .unwrap_or((0.0, default_height));
                            tree.cancel_subtree_transitions(scrim_node);
                            if let Some(scrim_mut) = tree.get_node_mut(scrim_node) {
                                let _: &mut PaintStyle = scrim_mut
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(scrim_node, DIRTY_PAINT);
                            }
                            let rem_frac: f32 =
                                ((panel_h - cur_ty).max(0.0) / panel_h.max(1.0)).clamp(0.25, 1.0);
                            let exit_base: f32 = motion_duration(MOTION_EMPHASIZED_SECS);
                            let exit_dur: f32 =
                                (exit_base * rem_frac).clamp(exit_base.min(0.08), exit_base);
                            if exit_dur <= 0.001 {
                                if let Some(scrim_mut) = tree.get_node_mut(scrim_node) {
                                    let scrim_style: &mut Style = scrim_mut.get_mut_style();
                                    let _: &mut LayoutStyle =
                                        scrim_style.get_mut_layout().set_display(Display::None);
                                    let _: &mut PaintStyle = scrim_style
                                        .get_mut_paint()
                                        .set_opacity(0.0)
                                        .set_transform(Transform2D::default());
                                }
                                tree.clear_subtree_hover(scrim_node);
                                tree.set_active_webview_node(None);
                                let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(scrim_node, dirty_layout | DIRTY_PAINT);
                                return true;
                            }
                            tree.start_transition(
                                NodeTransition::fade(scrim_node, cur_scrim_op, 0.0, exit_dur, true)
                                    .with_easing(MOTION_EASE_EXIT),
                            );
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    sheet_panel_node,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, panel_h),
                                    1.0,
                                    1.0,
                                    exit_dur,
                                    false,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                            false
                        },
                        true,
                    );
                    if close_now {
                        let _: bool = SystemCapabilities::close_webview_sheet_bridge();
                    }
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[scrim_node, sheet_panel_node, grabber_pill_node]);
                }
                tree.attach_scope(scrim_node, sheet_scope);
            },
            (),
        );
        scrim_node
    }
}

/// Fluent callback builder for `EuvExternalLink`.
impl EuvExternalLink {
    /// Registers an optional callback invoked with `(url, launched_ok)` when the external link is clicked.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source external link component.
    /// - `CallbackFn` - Callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated external link component.
    #[must_use]
    pub fn on_open<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str, bool) + 'static,
    {
        self.set_on_open(Some(Rc::new(callback)));
        self
    }
}

/// Component rendering implementation for [`EuvExternalLink`].
impl EuvExternalLink {
    /// Renders `EuvExternalLink` as a contrast-paired external browser launch control.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted external link node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let label_owned: String = self.get_label().clone();
        let url_owned: String = self.get_url().clone();
        let Self { on_open, .. } = self;
        let on_open_opt: Option<EuvExternalOpenCallback> = on_open.clone();
        let hovered_sig: Signal<bool> = Signal::new(false);
        let pressed_sig: Signal<bool> = Signal::new(false);
        let container_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let live_geo: ThemeGeometry = live_tok.get_geometry();
            let is_hovered: bool = hovered_sig.get();
            let is_pressed: bool = pressed_sig.get();
            let surface_cols: SurfaceColors = live_pal.interaction_colors(
                InteractionRole::OutlineSurface,
                false,
                is_hovered,
                is_pressed,
            );
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::FitContent)
                Height::Size(Length::Number(live_geo.get_control_sm()))
                Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(surface_cols.get_bg())
                Paint::Border(Border::new(live_geo.get_border_width(), surface_cols.get_border()))
                Paint::Radius(Length::Number(live_geo.get_radius_md()))
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
        };
        let label_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_pal: ThemePalette = live_tok.get_palette();
            let is_hovered: bool = hovered_sig.get();
            let is_pressed: bool = pressed_sig.get();
            let surface_cols: SurfaceColors = live_pal.interaction_colors(
                InteractionRole::OutlineSurface,
                false,
                is_hovered,
                is_pressed,
            );
            style! {
                Width::Max(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Weight(FontWeight::Medium)
                Text::Color(surface_cols.get_fg())
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Ellipsis)
            }
        };
        let icon_style: Style = style! {
            Width::Size(Length::Number(13.0))
            Height::Size(Length::Number(13.0))
            Flex::Shrink(FlexFactor::None)
        };
        let paint_arrow_icon = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_pal: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            draw_euv_icon(
                EuvIconName::Maximize,
                bounds,
                display_list,
                live_pal.get_primary(),
            );
        };
        let click_url: String = url_owned;
        let on_link_click = move |_: &Event| {
            let launched_ok: bool = SystemCapabilities::open_external_url(&click_url);
            if let Some(callback_ref) = on_open_opt.as_ref() {
                callback_ref(&click_url, launched_ok);
            }
        };
        let link_root: NodeId = view! {
            row {
                bind_style: container_style
                role: A11yRole::Link
                a11y_label: label_owned.clone()
                on_click: on_link_click
                text {
                    bind_style: label_style
                    { label_owned }
                }
                canvas {
                    style: icon_style
                    painter: paint_arrow_icon
                }
            }
        };
        ctx.on_hover(link_root, move |event_ref: &Event| {
            match event_ref.get_kind() {
                EventKind::PointerEnter => {
                    let _: bool = hovered_sig.set_if_changed(true);
                }
                EventKind::PointerLeave => {
                    let _: bool = hovered_sig.set_if_changed(false);
                    let _: bool = pressed_sig.set_if_changed(false);
                }
                _ => {}
            }
        });
        ctx.on_pointer_down(link_root, move |_: &Event| {
            let _: bool = pressed_sig.set_if_changed(true);
        });
        ctx.on_pointer_up(link_root, move |_: &Event| {
            let _: bool = pressed_sig.set_if_changed(false);
        });
        ctx.on_pointer_cancel(link_root, move |_: &Event| {
            let _: bool = hovered_sig.set_if_changed(false);
            let _: bool = pressed_sig.set_if_changed(false);
        });
        link_root
    }
}
