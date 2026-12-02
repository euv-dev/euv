use super::*;

/// Declarative `#[component]` implementation for `EuvModal`.
#[component]
/// Inherent implementation of [`EuvModal`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let card_s: SurfaceColors = p.surface(SurfaceRole::Card);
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
        let backdrop: NodeId = view! {
            portal {
                style: {
                    position: Position::Fixed
                    inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    width: Length::Percent(100.0)
                    height: Length::Percent(100.0)
                    padding: init_safe_pad
                    justify: JustifyContent::Center
                    align: AlignItems::Center
                    background: p.get_overlay()
                    pointer_events: if init_open { PointerEvents::Auto } else { PointerEvents::None }
                    stop_scroll_propagation: true
                    z_index: Z_INDEX_MODAL
                    display: if init_open { Display::Flex } else { Display::None }
                }
                column {
                    node_ref: dialog
                    style: {
                        width: Length::Percent(92.0)
                        max_width: Length::Px(460.0)
                        max_height: Length::Percent(82.0)
                        padding: Edges::all(SPACE_XL)
                        gap: SPACE_MD
                        background: card_s.get_bg()
                        border: (g.get_border_width(), card_s.get_border())
                        radius: g.get_radius_xl()
                        overflow: Overflow::Hidden
                        shadow: g.get_shadow_lg()
                    }
                    role: A11yRole::Dialog
                    a11y_label: title_owned.clone()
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
        };
        ctx.on_click(backdrop, move |ev: &UiEvent| {
            if ev.get_target() == backdrop {
                let _: bool = open.set_if_changed(false);
            }
        });
        for key_target in [backdrop, dialog].into_iter() {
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
        let handle_theme: SceneHandle = handle.clone();
        let handle_safe: SceneHandle = handle.clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = active_theme_state().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(open, MODAL_OVERLAY_NAME, Z_INDEX_MODAL);
            let _: Effect = Effect::new(move || {
                let s: SafeAreaInsets = safe_sig.get();
                let next_pad: Edges = Edges::new(
                    s.get_top().max(0.0),
                    s.get_right().max(0.0),
                    s.get_bottom().max(0.0),
                    s.get_left().max(0.0),
                );
                handle_safe.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(backdrop) {
                            n.get_mut_style().get_mut_layout().set_padding(next_pad);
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
                        if let Some(n) = tree.get_node_mut(backdrop) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_overlay()));
                            tree.mark_dirty(backdrop, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(dialog) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_card.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_card.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_lg()));
                            tree.mark_dirty(dialog, DIRTY_PAINT);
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
                                tree.get_node(backdrop).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let start_bg_op: f32 = if was_visible {
                                tree.get_node(backdrop)
                                    .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let (dlg_op, dlg_tx, dlg_ty, dlg_sc): (f32, f32, f32, f32) =
                                if was_visible {
                                    tree.get_node(dialog)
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
                            tree.cancel_subtree_transitions(backdrop);
                            if let Some(n) = tree.get_node_mut(backdrop) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint()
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
                            let is_hidden: bool =
                                tree.get_node(backdrop).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                if let Some(n) = tree.get_node_mut(backdrop) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                return;
                            }
                            let cur_bg_op: f32 = tree
                                .get_node(backdrop)
                                .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                .unwrap_or(1.0);
                            let (dlg_op, dlg_tx, dlg_ty, dlg_sc): (f32, f32, f32, f32) = tree
                                .get_node(dialog)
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
                            tree.cancel_subtree_transitions(backdrop);
                            if let Some(n) = tree.get_node_mut(backdrop) {
                                n.get_mut_style()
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
        let role: SurfaceRole = match tone {
            EuvTone::Neutral => SurfaceRole::Secondary,
            EuvTone::Primary => SurfaceRole::Primary,
            EuvTone::Success => SurfaceRole::Success,
            EuvTone::Warning => SurfaceRole::Warning,
            EuvTone::Destructive => SurfaceRole::Destructive,
        };
        palette.surface(role)
    }
}

/// Declarative `#[component]` implementation for `EuvToast`.
#[component]
/// Inherent implementation of [`EuvToast`].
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
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let tone: EuvTone = self.get_tone();
        let init_surface: SurfaceColors = Self::surface_colors(p, tone);
        let visible: Signal<bool> = self.get_visible();
        let Self { message, .. } = self;
        let message_owned: String = message.clone();
        let init_vis: bool = visible.get_untracked();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let mut msg_node: NodeId = NodeId::default();
        let toast: NodeId = view! {
            portal {
                style: {
                    Style::default().row()
                    align: AlignItems::Center
                    display: if init_vis { Display::Flex } else { Display::None }
                    position: Position::Fixed
                    inset: (
                        None,
                        Some(SPACE_LG + init_safe.get_right()),
                        Some(SPACE_LG + init_safe.get_bottom()),
                        None
                    )
                    padding: Edges::symmetric(SPACE_SM, SPACE_LG)
                    background: init_surface.get_bg()
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                    shadow: g.get_shadow_md()
                    pointer_events: PointerEvents::None
                    z_index: Z_INDEX_TOAST
                }
                role: A11yRole::Alert
                a11y_label: message_owned.clone()
                text {
                    node_ref: msg_node
                    style: {
                        font_size: 13.0
                        font_weight: FontWeight::Medium
                        color: init_surface.get_fg()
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
                let live_surface: SurfaceColors = Self::surface_colors(tok.get_palette(), tone);
                let live_shadow: Shadow = tok.get_geometry().get_shadow_md();
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(toast) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_surface.get_bg()))
                                .set_shadow(Some(live_shadow));
                            tree.mark_dirty(toast, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(msg_node) {
                            n.get_mut_style()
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
                        if let Some(n) = tree.get_node_mut(toast) {
                            n.get_mut_style()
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
                                tree.get_node(toast).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = if was_shown {
                                tree.get_node(toast)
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
                                    .unwrap_or((0.0, 0.0, 22.0, 0.92))
                            } else {
                                (0.0, 0.0, 22.0, 0.92)
                            };
                            tree.cancel_subtree_transitions(toast);
                            if let Some(n) = tree.get_node_mut(toast) {
                                n.get_mut_style()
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
                                tree.get_node(toast).is_none_or(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() == Display::None
                                });
                            if is_hidden {
                                return;
                            }
                            let (op, tx, ty, sc): (f32, f32, f32, f32) = tree
                                .get_node(toast)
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
                                .with_scale(sc, 0.94)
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
