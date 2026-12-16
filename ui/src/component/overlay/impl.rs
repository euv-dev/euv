use super::*;

/// Component rendering implementation for [`EuvModal`].
impl EuvModal {
    /// Renders `EuvModal` into the ambient framework-managed `Context`.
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
        let body: NodeId = self.get_body();
        let Self { title, .. } = self;
        let title_owned: String = title.clone();
        let init_open: bool = open.get_untracked();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let init_safe_pad: Edges = Edges::new(
            init_safe.get_top().max(0.0),
            init_safe.get_right().max(0.0),
            init_safe.get_bottom().max(0.0),
            init_safe.get_left().max(0.0),
        );
        let mut dialog: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let portal_secondary_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(init_safe_pad)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(theme_palette.get_overlay())
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL))
            Layout::Display(if init_open { Display::Flex } else { Display::None })
        };
        let column_style: Style = style! {
            Width::Size(Length::Percent(92.0))
            Width::Max(Length::Number(460.0))
            Height::Max(Length::Percent(82.0))
            Space::Padding(Edges::all(SPACE_XL))
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(card_s.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_xl()))
            Layout::Overflow(Overflow::Hidden)
            Paint::Shadow(geometry.get_shadow_lg())
        };
        let text_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(geometry.get_font_heading()))
            Text::Weight(FontWeight::Bold)
            Text::Color(card_s.get_fg())
        };
        let backdrop: NodeId = view! {
            portal {
                style: portal_secondary_style
                column {
                    node_ref: dialog
                    style: column_style
                    role: A11yRole::Dialog
                    a11y_label: title_owned.clone()
                    text {
                        node_ref: title_node
                        style: text_secondary_style
                        { title_owned }
                    }
                    { body }
                }
            }
        };
        ctx.on_click(backdrop, move |ui_event: &Event| {
            if ui_event.get_target() == backdrop {
                let _: bool = open.set_if_changed(false);
            }
        });
        for key_target in [backdrop, dialog].into_iter() {
            ctx.on_key(key_target, move |interaction_event: &Event| {
                if matches!(
                    interaction_event.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && open.get_untracked()
                {
                    let _: bool = open.set_if_changed(false);
                }
            });
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle.clone();
        let handle_safe: SceneHandle = handle.clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(open, MODAL_OVERLAY_NAME, Z_INDEX_MODAL);
            let _: Effect = Effect::new(move || {
                let safe_area: SafeAreaInsets = safe_sig.get();
                let next_pad: Edges = Edges::new(
                    safe_area.get_top().max(0.0),
                    safe_area.get_right().max(0.0),
                    safe_area.get_bottom().max(0.0),
                    safe_area.get_left().max(0.0),
                );
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node) = tree.get_node_mut(backdrop) {
                            node.get_mut_style().get_mut_layout().set_padding(next_pad);
                            tree.mark_dirty(backdrop, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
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
                        if let Some(item_count) = tree.get_node_mut(backdrop) {
                            item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(backdrop, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(dialog) {
                            node_entry
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(dialog, DIRTY_PAINT);
                        }
                        if let Some(normal_vec) = tree.get_node_mut(title_node) {
                            normal_vec
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(live_card.get_fg());
                            tree.mark_dirty(title_node, DIRTY_PAINT);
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
                                tree.get_node(backdrop)
                                    .is_some_and(|scene_node: &SceneNode| {
                                        scene_node.style_ref().get_layout().get_display()
                                            != Display::None
                                    });
                            let start_bg_op: f32 = if was_visible {
                                tree.get_node(backdrop)
                                    .map(|target_node: &SceneNode| {
                                        target_node.style_ref().get_paint().get_opacity()
                                    })
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let (dlg_op, dlg_tx, dlg_ty, dlg_sc): (f32, f32, f32, f32) =
                                if was_visible {
                                    tree.get_node(dialog)
                                        .map(|total_len: &SceneNode| {
                                            let paint_style: PaintStyle =
                                                total_len.style_ref().get_paint();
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
                            tree.cancel_subtree_transitions(backdrop);
                            if let Some(item_count_primary) = tree.get_node_mut(backdrop) {
                                let computed_style: &mut Style = item_count_primary.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_transform(Transform2D::default());
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(backdrop, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::fade(
                                    backdrop,
                                    start_bg_op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                            tree.start_transition(
                                NodeTransition::modal_enter(dialog)
                                    .with_duration(motion_duration(MOTION_STANDARD_SECS))
                                    .with_easing(MOTION_EASE_ENTER)
                                    .with_opacity(dlg_op, 1.0)
                                    .with_offset(Point::new(dlg_tx, dlg_ty), Point::new(0.0, 0.0))
                                    .with_scale(dlg_sc, 1.0),
                            );
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool = tree.get_node(backdrop).is_none_or(
                                |scene_node_primary: &SceneNode| {
                                    scene_node_primary.style_ref().get_layout().get_display()
                                        == Display::None
                                },
                            );
                            if is_hidden {
                                if let Some(item_count_secondary) = tree.get_node_mut(backdrop) {
                                    item_count_secondary
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_bg_op: f32 = tree
                                .get_node(backdrop)
                                .map(|scene_node_secondary: &SceneNode| {
                                    scene_node_secondary.style_ref().get_paint().get_opacity()
                                })
                                .unwrap_or(1.0);
                            let (dlg_op, dlg_tx, dlg_ty, dlg_sc): (f32, f32, f32, f32) = tree
                                .get_node(dialog)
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
                            tree.cancel_subtree_transitions(backdrop);
                            if let Some(item_count_next) = tree.get_node_mut(backdrop) {
                                item_count_next
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                                tree.mark_dirty(backdrop, DIRTY_PAINT);
                            }
                            tree.start_transition(
                                NodeTransition::fade(
                                    backdrop,
                                    cur_bg_op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                            tree.start_transition(
                                NodeTransition::modal_exit(dialog)
                                    .with_duration(motion_duration(MOTION_STANDARD_SECS))
                                    .with_easing(MOTION_EASE_EXIT)
                                    .with_opacity(dlg_op, 0.0)
                                    .with_offset(Point::new(dlg_tx, dlg_ty), Point::new(0.0, 10.0))
                                    .with_scale(dlg_sc, 0.96),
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
                    mark_theme_owned(tree, &[backdrop, dialog, title_node]);
                }
                tree.attach_scope(backdrop, scope);
            },
            (),
        );
        backdrop
    }
}

/// Contrast-safe tone surface helpers for `EuvToast`.
impl EuvToast {
    /// Resolves paired `(bg, fg, border)` colors for `tone` with guaranteed readable foreground contrast.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `EuvTone` - Semantic notification tone.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Contrast-safe surface color triple.
    #[must_use]
    pub fn surface_colors(palette: ThemePalette, tone: EuvTone) -> SurfaceColors {
        palette.surface(tone_to_surface_role(tone))
    }
}

/// Component rendering implementation for [`EuvToast`].
impl EuvToast {
    /// Renders `EuvToast` into the ambient framework-managed `Context`.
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
        let init_surface: SurfaceColors = Self::surface_colors(theme_palette, tone);
        let visible: Signal<bool> = self.get_visible();
        let Self { message, .. } = self;
        let message_owned: String = message.clone();
        let init_vis: bool = visible.get_untracked();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let mut msg_node: NodeId = NodeId::default();
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Layout::Display(if init_vis { Display::Flex } else { Display::None })
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(None, Some(SPACE_LG + init_safe.get_right()), Some(SPACE_LG + init_safe.get_bottom()), None))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_LG))
            Paint::Background(init_surface.get_bg())
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Paint::Shadow(geometry.get_shadow_md())
            Interact::PointerEvents(PointerEvents::None)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_TOAST))
        };
        let text_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(init_surface.get_fg())
        };
        let toast: NodeId = view! {
            portal {
                style: portal_style
                role: A11yRole::Alert
                a11y_label: message_owned.clone()
                text {
                    node_ref: msg_node
                    style: text_style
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
                let live_surface: SurfaceColors = Self::surface_colors(tok.get_palette(), tone);
                let live_shadow: Shadow = tok.get_geometry().get_shadow_md();
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(toast) {
                            item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_surface.get_bg()))
                                .set_shadow(Some(live_shadow));
                            tree.mark_dirty(toast, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(msg_node) {
                            node_entry
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(live_surface.get_fg());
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
                        if let Some(normal_vec) = tree.get_node_mut(toast) {
                            normal_vec
                                .get_mut_style()
                                .get_mut_layout()
                                .set_right(Some(SPACE_LG + safe.get_right()))
                                .set_bottom(Some(SPACE_LG + safe.get_bottom()));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(toast, dirty_l | DIRTY_PAINT);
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
                                tree.get_node(toast).is_some_and(|scene_node: &SceneNode| {
                                    scene_node.style_ref().get_layout().get_display()
                                        != Display::None
                                });
                            let (op, tx, ty, scale_factor): (f32, f32, f32, f32) = if was_shown {
                                tree.get_node(toast)
                                    .map(|target_node: &SceneNode| {
                                        let paint_style: PaintStyle =
                                            target_node.style_ref().get_paint();
                                        let transform_val: Transform2D =
                                            paint_style.get_transform();
                                        (
                                            paint_style.get_opacity(),
                                            transform_val.get_translate_x(),
                                            transform_val.get_translate_y(),
                                            transform_val.get_scale_x(),
                                        )
                                    })
                                    .unwrap_or((0.0, 0.0, 22.0, 0.92))
                            } else {
                                (0.0, 0.0, 22.0, 0.92)
                            };
                            tree.cancel_subtree_transitions(toast);
                            if let Some(total_len) = tree.get_node_mut(toast) {
                                total_len
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::Flex);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(toast, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    toast,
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
                            let is_hidden: bool = tree.get_node(toast).is_none_or(
                                |scene_node_primary: &SceneNode| {
                                    scene_node_primary.style_ref().get_layout().get_display()
                                        == Display::None
                                },
                            );
                            if is_hidden {
                                return;
                            }
                            let (op, tx, ty, dpi_scale): (f32, f32, f32, f32) = tree
                                .get_node(toast)
                                .map(|scene_node_secondary: &SceneNode| {
                                    let node_paint_style: PaintStyle =
                                        scene_node_secondary.style_ref().get_paint();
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
                            tree.cancel_subtree_transitions(toast);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    toast,
                                    Point::new(tx, ty),
                                    Point::new(0.0, 18.0),
                                    op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_scale(dpi_scale, 0.94)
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
                    mark_theme_owned(tree, &[toast, msg_node]);
                }
                tree.attach_scope(toast, scope);
            },
            (),
        );
        toast
    }
}
