use super::*;

/// Fluent configuration builders for `EuvAlertDialog`.
impl EuvAlertDialog {
    /// Sets the explanatory body description fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source alert dialog.
    /// - `TextValue` - Body description string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated alert dialog.
    #[must_use]
    pub fn description<TextValue>(mut self, description: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_description(description.into());
        self
    }

    /// Sets custom cancel and confirm button labels fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source alert dialog.
    /// - `S1` - Cancel action label.
    /// - `S2` - Confirm action label.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated alert dialog.
    #[must_use]
    pub fn labels<S1, S2>(mut self, cancel_label: S1, confirm_label: S2) -> Self
    where
        S1: Into<String>,
        S2: Into<String>,
    {
        self.set_cancel_label(cancel_label.into());
        self.set_confirm_label(confirm_label.into());
        self
    }
}

/// Component rendering implementation for [`EuvAlertDialog`].
impl EuvAlertDialog {
    /// Renders `EuvAlertDialog` into the ambient framework-managed `Context`.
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
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let open: Signal<bool> = self.get_open();
        let confirmed: Signal<bool> = self.get_confirmed();
        let Self {
            title,
            description,
            cancel_label,
            confirm_label,
            style,
            parts,
            ..
        } = self;
        let title_owned: String = title.clone();
        let root_ov: Option<Style> = EuvPartStyles::combine_optional(
            EuvPartStyles::combine_optional(
                parts.get(EuvUiPart::Backdrop),
                parts.get(EuvUiPart::Overlay),
            ),
            parts.root_override(*style),
        );
        let dialog_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Panel),
            parts.get(EuvUiPart::Dialog),
        );
        let resolved_cancel: String = if cancel_label.is_empty() {
            ALERT_DEFAULT_CANCEL_LABEL.to_string()
        } else {
            cancel_label.clone()
        };
        let resolved_confirm: String = if confirm_label.is_empty() {
            ALERT_DEFAULT_CONFIRM_LABEL.to_string()
        } else {
            confirm_label.clone()
        };
        let init_open: bool = open.get_untracked();
        let mut card: NodeId = NodeId::default();
        let on_cancel = move |_: &Event| {
            let _: bool = confirmed.set_if_changed(false);
            let _: bool = open.set_if_changed(false);
        };
        let on_confirm = move |_: &Event| {
            let _: bool = confirmed.set_if_changed(true);
            let _: bool = open.set_if_changed(false);
        };
        let portal_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(theme_palette.get_overlay())
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_MODAL))
        }
        .with_overrides(root_ov);
        let column_tenth_style: Style = style! {
            Width::Size(Length::Percent(92.0))
            Width::Max(Length::Number(440.0))
            Space::Padding(Edges::all(SPACE_XL))
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(theme_palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
            Interact::StopEvent(Toggle::On)
        }
        .with_overrides(dialog_ov);
        let text_fifteenth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(geometry.get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(theme_palette.get_card_foreground())
            },
        );
        let text_sixteenth_style: Style = parts.apply(
            EuvUiPart::Description,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(theme_palette.get_muted_foreground())
            },
        );
        let row_eleventh_style: Style = parts.apply(
            EuvUiPart::Actions,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::End)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let scrim: NodeId = view! {
            portal {
                style: portal_style
                column {
                    node_ref: card
                    style: column_tenth_style
                    role: A11yRole::Dialog
                    a11y_label: title_owned.clone()
                    text {
                        style: text_fifteenth_style
                        { title_owned }
                    }
                    text {
                        style: text_sixteenth_style
                        { description.as_str() }
                    }
                    row {
                        style: row_eleventh_style
                        EuvButton {
                            label: resolved_cancel
                            tokens: tokens
                            outline()
                            on_click: on_cancel
                        }
                        EuvButton {
                            label: resolved_confirm
                            tokens: tokens
                            destructive()
                            on_click: on_confirm
                        }
                    }
                }
            }
        };
        ctx.on_click(scrim, move |ui_event: &Event| {
            if ui_event.get_target() == scrim {
                let _: bool = confirmed.set_if_changed(false);
                let _: bool = open.set_if_changed(false);
            }
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(card_node) = tree.get_node_mut(card) {
                    let _: &mut InteractionState =
                        card_node.get_mut_interaction().set_focusable(true);
                }
            },
            (),
        );
        for &close_target in [scrim, card].iter() {
            ctx.on_key(close_target, move |ui_event: &Event| {
                if matches!(
                    ui_event.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && open.get_untracked()
                {
                    let _: bool = confirmed.set_if_changed(false);
                    let _: bool = open.set_if_changed(false);
                }
            });
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, ALERT_DIALOG_OVERLAY_NAME, Z_INDEX_MODAL);
            Effect::new(move || {
                let is_open: bool = open.get();
                let was_open: bool = prev_open.replace(is_open);
                if is_open == was_open {
                    return;
                }
                if is_open {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_scrim_op, was_hidden): (f32, bool) = tree
                                .get_node(scrim)
                                .map(|scene_node: &SceneNode| {
                                    let hidden: bool =
                                        scene_node.style_ref().get_layout().get_display()
                                            == Display::None;
                                    (scene_node.style_ref().get_paint().get_opacity(), hidden)
                                })
                                .unwrap_or((0.0, true));
                            let start_scrim_op: f32 = if was_hidden { 0.0 } else { cur_scrim_op };
                            tree.cancel_subtree_transitions(scrim);
                            tree.cancel_subtree_transitions(card);
                            if let Some(item_count) = tree.get_node_mut(scrim) {
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_transform(Transform2D::default());
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(scrim, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                *NodeTransition::fade(
                                    scrim,
                                    start_scrim_op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .set_easing(MOTION_EASE_ENTER),
                            );
                            let mut modal_in: NodeTransition = NodeTransition::modal_enter(card);
                            let _: &mut NodeTransition = modal_in
                                .set_duration(motion_duration(MOTION_STANDARD_SECS).max(0.016))
                                .set_easing(MOTION_EASE_ENTER);
                            tree.start_transition(modal_in);
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_hidden: bool =
                                tree.get_node(scrim).is_none_or(|scene_node: &SceneNode| {
                                    scene_node.style_ref().get_layout().get_display()
                                        == Display::None
                                });
                            if is_hidden {
                                if let Some(scrim_node) = tree.get_node_mut(scrim) {
                                    let _: &mut PaintStyle = scrim_node
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                }
                                tree.clear_subtree_hover(scrim);
                                return;
                            }
                            let cur_scrim_op: f32 = tree
                                .get_node(scrim)
                                .map(|target_node: &SceneNode| {
                                    target_node.style_ref().get_paint().get_opacity()
                                })
                                .unwrap_or(1.0);
                            let (cur_card_op, cur_card_ty, cur_card_scale): (f32, f32, f32) = tree
                                .get_node(card)
                                .map(|node_entry: &SceneNode| {
                                    let paint: PaintStyle = node_entry.style_ref().get_paint();
                                    let transform_val: Transform2D = paint.get_transform();
                                    (
                                        paint.get_opacity(),
                                        transform_val.get_translate_y(),
                                        transform_val.get_scale_x().max(0.05),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(scrim);
                            tree.cancel_subtree_transitions(card);
                            if let Some(normal_vec) = tree.get_node_mut(scrim) {
                                normal_vec
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            tree.mark_dirty(scrim, DIRTY_PAINT);
                            tree.start_transition(
                                *NodeTransition::fade(
                                    scrim,
                                    cur_scrim_op,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .set_easing(MOTION_EASE_EXIT),
                            );
                            let mut modal_out: NodeTransition = NodeTransition::modal_exit(card);
                            let _: &mut NodeTransition = modal_out
                                .set_duration(motion_duration(MOTION_STANDARD_SECS).max(0.016))
                                .set_from_opacity(cur_card_op.clamp(0.0, 1.0))
                                .set_to_opacity(0.0)
                                .set_from_tx(0.0)
                                .set_from_ty(cur_card_ty)
                                .set_to_tx(0.0)
                                .set_to_ty(10.0)
                                .set_from_scale(cur_card_scale.clamp(0.05, 4.0))
                                .set_to_scale(0.96)
                                .set_easing(MOTION_EASE_EXIT);
                            tree.start_transition(modal_out);
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(scrim, scope);
            },
            (),
        );
        scrim
    }
}

/// Component rendering implementation for [`EuvCollapsible`].
impl EuvCollapsible {
    /// Renders `EuvCollapsible` into the ambient framework-managed `Context`.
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
        let open: Signal<bool> = self.get_open();
        let content: NodeId = self.get_content();
        let Self {
            title,
            style,
            parts,
            ..
        } = self;
        let header_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Header),
            parts.get(EuvUiPart::Trigger),
        );
        let header_hover_ov: Option<Style> =
            EuvPartStyles::combine_optional(header_ov, parts.get(EuvUiPart::ItemHover));
        let body_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let init_open: bool = open.get_untracked();
        let init_disp: Display = if init_open {
            Display::Flex
        } else {
            Display::None
        };
        let toggle_click = move |_: &Event| {
            let _: bool = open.set(!open.get_untracked());
        };
        let toggle_label = move || -> String {
            if open.get() {
                COLLAPSIBLE_HIDE_LABEL.to_string()
            } else {
                COLLAPSIBLE_SHOW_LABEL.to_string()
            }
        };
        let div_h: f32 = geometry.get_border_width().max(1.0);
        let mut header_row: NodeId = NodeId::default();
        let mut divider: NodeId = NodeId::default();
        let mut body: NodeId = NodeId::default();
        let column_eighth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Paint::Background(theme_palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            },
            *style,
        );
        let row_tenth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(geometry.get_control_md()))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Radius(Length::Number(concentric_radius(
                geometry.get_radius_md(),
                geometry.get_border_width(),
            )))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(header_ov);
        let text_thirteenth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(theme_palette.get_card_foreground())
            },
        );
        let text_fourteenth_style: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Flex::Shrink(FlexFactor::None)
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(theme_palette.get_muted_foreground())
            },
        );
        let view_secondary_style: Style = parts.apply(
            EuvUiPart::Divider,
            style! {
                Layout::Display(init_disp)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(div_h))
                Paint::Background(theme_palette.get_border())
            },
        );
        let column_ninth_style: Style = style! {
            Layout::Display(init_disp)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(body_ov);
        let root: NodeId = view! {
            column {
                style: column_eighth_style
                row {
                    node_ref: header_row
                    style: row_tenth_style
                    on_click: toggle_click
                    text {
                        style: text_thirteenth_style
                        { title.as_str() }
                    }
                    text {
                        style: text_fourteenth_style
                        { toggle_label }
                    }
                }
                view {
                    node_ref: divider
                    style: view_secondary_style
                }
                column {
                    node_ref: body
                    style: column_ninth_style
                    { content }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_open: Cell<bool> = Cell::new(init_open);
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let run_coll_scope = move |_: Scope| -> Effect {
            let theme_eff = move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(live_tok.key());
                if prev_key == live_tok.key() {
                    return;
                }
                let next_hover_bg: Color = live_tok
                    .get_palette()
                    .interaction_colors(InteractionRole::GhostSurface, false, true, false)
                    .get_bg();
                let write_hover = move |tree: &mut SceneTree| {
                    if let Some(hdr_node) = tree.get_node_mut(header_row) {
                        let mut hover_paint: PaintStyle = hdr_node.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_paint.set_background(Some(next_hover_bg));
                        EuvPartStyles::reapply_paint_overrides(&mut hover_paint, header_hover_ov);
                        let _: &mut SceneNode = hdr_node.set_hover_style(Some(hover_paint));
                        tree.mark_dirty(header_row, DIRTY_PAINT);
                    }
                };
                handle_theme.with_write(write_hover, ());
            };
            let _: Effect = Effect::new(theme_eff);
            let open_eff = move || {
                let is_open: bool = open.get();
                if prev_open.replace(is_open) == is_open {
                    return;
                }
                let next_disp: Display = if is_open {
                    Display::Flex
                } else {
                    Display::None
                };
                let write_open = move |tree: &mut SceneTree| {
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    if let Some(item_count) = tree.get_node_mut(divider) {
                        let _: &mut LayoutStyle = item_count
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(next_disp);
                        tree.mark_dirty(divider, dirty_l | DIRTY_PAINT);
                    }
                    tree.cancel_subtree_transitions(body);
                    if let Some(node_entry) = tree.get_node_mut(body) {
                        let st: &mut Style = node_entry.get_mut_style();
                        let _: &mut LayoutStyle = st.get_mut_layout().set_display(next_disp);
                        let _: &mut PaintStyle =
                            st.get_mut_paint()
                                .set_opacity(if is_open { 0.0 } else { 1.0 });
                        tree.mark_dirty(body, dirty_l | DIRTY_PAINT);
                    }
                    if is_open {
                        tree.start_transition(
                            *NodeTransition::fade(
                                body,
                                0.0,
                                1.0,
                                motion_duration(MOTION_MICRO_SECS),
                                false,
                            )
                            .set_easing(MOTION_EASE_ENTER),
                        );
                    }
                };
                handle.with_write(write_open, ());
            };
            Effect::new(open_eff)
        };
        let (scope, _): (Scope, Effect) = Scope::run(run_coll_scope);
        let init_hdr_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(hdr_node) = tree.get_node_mut(header_row) {
                    let mut hover_paint: PaintStyle = hdr_node.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(init_hdr_hover_bg));
                    EuvPartStyles::reapply_paint_overrides(&mut hover_paint, header_hover_ov);
                    let _: &mut SceneNode = hdr_node.set_hover_style(Some(hover_paint));
                }
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Component rendering implementation for [`EuvToggleGroup`].
impl EuvToggleGroup {
    /// Renders `EuvToggleGroup` into the ambient framework-managed `Context`.
    ///
    /// Uses Equal-Inset (`CONTROL_INSET`) padding and inter-item gap inside a `radius_lg` muted track with
    /// concentric item pills, paired surface contrast, and theme-owned pressed state.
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
        let selected: Signal<usize> = self.get_selected();
        let Self {
            options,
            style,
            parts,
            ..
        } = self;
        let track_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Track),
            parts.root_override(*style),
        );
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let init_sel: usize = selected.get_untracked();
        let track_radius: f32 = geometry.get_radius_lg();
        let item_radius: f32 = concentric_radius(track_radius, CONTROL_INSET);
        let mut item_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut bound_items: Vec<(NodeId, NodeId, String)> = Vec::with_capacity(options.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(options.len() * 2);
        for (idx, opt) in options.iter().enumerate() {
            let on: bool = init_sel == idx;
            let (bg, fg, border, shadow): (Color, Color, Border, Option<Shadow>) =
                Self::item_visuals(init_tok, on);
            let on_pick = move |_: &Event| {
                let _: bool = selected.set_if_changed(idx);
            };
            let mut lbl_id: NodeId = NodeId::default();
            let cur_item_ov: Option<Style> = if on {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let mut item_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Height::Size(Length::Number(geometry.get_control_sm()))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                Layout::Overflow(Overflow::Hidden)
                Paint::Radius(Length::Number(item_radius))
                Paint::Border(border)
                Paint::Background(bg)
                Interact::Cursor(CursorIcon::Pointer)
            };
            let _: &mut PaintStyle = item_style.get_mut_paint().set_shadow(shadow);
            item_style = item_style.with_overrides(cur_item_ov);
            let text_twelfth_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(if on {
                    FontWeight::SemiBold
                    } else {
                        FontWeight::Medium
                })
                Text::Color(fg)
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Ellipsis)
            }
            .with_overrides(label_ov);
            let item_id: NodeId = view! {
                row {
                    style: item_style
                    role: A11yRole::Button
                    a11y_label: opt.clone()
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: text_twelfth_style
                        { opt.as_str() }
                    }
                }
            };
            item_nodes.push(item_id);
            owned_nodes.push(item_id);
            owned_nodes.push(lbl_id);
            bound_items.push((item_id, lbl_id, opt.clone()));
        }
        let row_ninth_style: Style = style! {
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(theme_palette.get_muted())
            Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
            Paint::Radius(Length::Number(track_radius))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(track_ov);
        let root: NodeId = view! {
            row {
                style: row_ninth_style
                role: A11yRole::Group
            }
        };
        if !item_nodes.is_empty() {
            ctx.append_many(root, item_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(usize, ThemeKey)> = Cell::new((init_sel, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_sel: usize = selected.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_key): (usize, ThemeKey) =
                    prev_state.replace((next_sel, tok.key()));
                if old_sel == next_sel && old_key == tok.key() {
                    return;
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (item_id, lbl_id, label)) in bound_items.iter().enumerate() {
                            let is_on: bool = idx == next_sel;
                            let (bg, fg, border, shadow): (Color, Color, Border, Option<Shadow>) =
                                Self::item_visuals(tok, is_on);
                            let cur_item_ov: Option<Style> = if is_on {
                                EuvPartStyles::combine_optional(item_ov, active_item_ov)
                            } else {
                                item_ov
                            };
                            if let Some(item_count) = tree.get_node_mut(*item_id) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border)
                                    .set_shadow(shadow);
                                EuvPartStyles::reapply_paint_overrides(
                                    item_count.get_mut_style().get_mut_paint(),
                                    cur_item_ov,
                                );
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Button, label.clone());
                                a11y.set_checked(Some(is_on));
                                item_count.set_a11y(Some(a11y));
                                tree.mark_dirty(*item_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(*lbl_id) {
                                node_entry
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_weight(if is_on {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Medium
                                    })
                                    .set_color(fg);
                                EuvPartStyles::reapply_text_overrides(
                                    node_entry.get_mut_style().get_mut_text(),
                                    label_ov,
                                );
                                let mut dirty_lbl: u16 = DIRTY_LAYOUT | DIRTY_TEXT;
                                dirty_lbl |= DIRTY_PAINT;
                                tree.mark_dirty(*lbl_id, dirty_lbl);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for (idx, (item_id, _, label)) in item_nodes
                    .iter()
                    .copied()
                    .zip(options.iter())
                    .enumerate()
                    .map(
                        |(item_index, (id, text_value)): (usize, (NodeId, &String))| {
                            (item_index, (id, (), text_value))
                        },
                    )
                {
                    if let Some(normal_vec) = tree.get_node_mut(item_id) {
                        let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, label.clone());
                        a11y.set_checked(Some(idx == init_sel));
                        normal_vec.set_a11y(Some(a11y));
                    }
                }
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Theme-aware visual helpers for `EuvToggleGroup`.
impl EuvToggleGroup {
    /// Resolves `(background, foreground, border, shadow)` for one toggle item under `tokens`.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the toggle item is currently pressed.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Border, Option<Shadow>)` - Paired fill, readable label ink, border, and elevation.
    #[must_use]
    pub fn item_visuals(
        tokens: ThemeTokens,
        pressed: bool,
    ) -> (Color, Color, Border, Option<Shadow>) {
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let border_width: f32 = geometry.get_border_width();
        if pressed {
            let surf: SurfaceColors = theme_palette.surface(SurfaceRole::Primary);
            (
                surf.get_bg(),
                surf.get_fg(),
                Border::new(border_width, surf.get_border()),
                None,
            )
        } else {
            let muted: SurfaceColors = theme_palette.surface(SurfaceRole::Muted);
            (
                COLOR_TRANSPARENT,
                muted.get_fg(),
                Border::new(border_width, COLOR_TRANSPARENT),
                None,
            )
        }
    }
}

/// Component rendering implementation for [`EuvInputOtp`].
impl EuvInputOtp {
    /// Extracts up to `max_len` ASCII digits from `raw` in order.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw input or pasted passcode string.
    /// - `usize` - Maximum number of OTP digit slots.
    ///
    /// # Returns
    ///
    /// - `String` - Sanitized digit-only passcode truncated to `max_len`.
    #[must_use]
    fn sanitize_digits(raw: &str, max_len: usize) -> String {
        raw.chars()
            .filter(|ch: &char| ch.is_ascii_digit())
            .take(max_len)
            .collect()
    }

    /// Moves `input_node`'s caret to the end of its value and clears any selection.
    ///
    /// # Arguments
    ///
    /// - `&WeakSceneHandle` - Weak handle to the owning scene tree.
    /// - `NodeId` - Backing `NodeKind::Input` scene node handle.
    fn move_caret_to_end(handle: &WeakSceneHandle, input_node: NodeId) {
        handle.with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(input_node)
                    && let NodeKind::Input(inp) = node.get_mut_kind()
                {
                    let end_len: usize = inp.get_value().len();
                    let _: bool = inp.clear_selection();
                    let _: &mut InputNodeState = inp.set_caret(end_len);
                }
            },
            (),
        );
    }

    /// Writes `text` into `input_node`'s `InputNodeState` and accessibility value when it differs.
    ///
    /// # Arguments
    ///
    /// - `&WeakSceneHandle` - Weak handle to the owning scene tree.
    /// - `NodeId` - Backing `NodeKind::Input` scene node handle.
    /// - `String` - Sanitized passcode value to synchronize.
    fn sync_input_value(handle: &WeakSceneHandle, input_node: NodeId, text: String) {
        handle.with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(input_node) {
                    let mut changed: bool = false;
                    if let NodeKind::Input(inp) = node.get_mut_kind()
                        && inp.get_value() != &text
                    {
                        let _: &mut InputNodeState = inp.set_value(text.clone());
                        changed = true;
                    }
                    if let Some(a11y) = node.get_mut_a11y().as_mut() {
                        let _: &mut A11yProps = a11y.set_value(text);
                    }
                    if changed {
                        let dirty_mask: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
                        tree.mark_dirty(input_node, dirty_mask | DIRTY_TEXT);
                    }
                }
            },
            (),
        );
    }

    /// Renders `EuvInputOtp` into the ambient framework-managed `Context`.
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
        let value: Signal<String> = self.get_value();
        let parts: &EuvPartStyles = self.get_parts();
        let root_style_prop: Option<Style> = self.get_style();
        let slot_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Item),
            parts.get(EuvUiPart::Input),
        );
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let slots: usize = self.get_length().clamp(4, 8);
        let slot_size: f32 = geometry.get_control_md();
        let initial_clean: String = Self::sanitize_digits(value.get_untracked().as_str(), slots);
        let init_chars: Vec<char> = initial_clean.chars().collect();
        let mut slot_nodes: Vec<NodeId> = Vec::with_capacity(slots);
        let mut slot_text_nodes: Vec<NodeId> = Vec::with_capacity(slots);
        for slot_idx in 0..slots {
            let init_ch: String = init_chars
                .get(slot_idx)
                .map(|ch: &char| ch.to_string())
                .unwrap_or_else(|| OTP_EMPTY_SLOT.to_string());
            let slot_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(slot_size))
                Height::Size(Length::Number(slot_size))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(theme_palette.get_card())
                Paint::Border(Border::new(
                    geometry.get_border_width(),
                    theme_palette.get_border(),
                ))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Interact::PointerEvents(PointerEvents::None)
            }
            .with_overrides(slot_ov);
            let text_eleventh_style: Style = style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(15.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(theme_palette.get_card_foreground())
                Text::Align(TextAlign::Center)
                Interact::PointerEvents(PointerEvents::None)
            }
            .with_overrides(text_ov);
            let mut txt_id: NodeId = NodeId::default();
            let slot_id: NodeId = view! {
                row {
                    style: slot_style
                    text {
                        node_ref: txt_id
                        style: text_eleventh_style
                        { init_ch }
                    }
                }
            };
            slot_nodes.push(slot_id);
            slot_text_nodes.push(txt_id);
        }
        let total_w: f32 = (slots as f32) * slot_size + ((slots - 1) as f32) * SPACE_XS;
        let input_style: Style = style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(0.0), None, None, Some(0.0)))
            Width::Size(Length::Number(total_w))
            Width::Max(Length::Percent(100.0))
            Height::Size(Length::Number(slot_size))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(COLOR_TRANSPARENT)
            Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
            Paint::Opacity(Opacity::Number(OTP_INPUT_OPACITY))
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(15.0))
            Text::Color(COLOR_TRANSPARENT)
            Interact::Cursor(CursorIcon::Text)
        };
        let input_node: NodeId = view! {
            input {
                style: input_style
                value: initial_clean.clone()
                placeholder: String::new()
                caret: initial_clean.len()
                password: false
                multiline: false
                disabled: false
                focusable: true
                role: A11yRole::TextInput
                a11y_label: OTP_A11Y_LABEL.to_string()
                a11y_value: initial_clean
            }
        };
        attach_input_context_menu(input_node, base_tokens);
        let focused_sig: Signal<bool> = Signal::new(false);
        let handle_change: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_change(input_node, move |ui_event: &Event| {
            if let EventKind::Change(next_text) = ui_event.get_kind() {
                let clean: String = Self::sanitize_digits(next_text.as_str(), slots);
                let _: bool = value.set_if_changed(clean.clone());
                if clean != *next_text {
                    Self::sync_input_value(&handle_change, input_node, clean);
                }
            }
        });
        let handle_focus: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_focus(input_node, move |_: &Event| {
            let _: bool = focused_sig.set_if_changed(true);
            Self::move_caret_to_end(&handle_focus, input_node);
        });
        let handle_down: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_pointer_down(input_node, move |_: &Event| {
            Self::move_caret_to_end(&handle_down, input_node);
        });
        let handle_click: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_click(input_node, move |_: &Event| {
            Self::move_caret_to_end(&handle_click, input_node);
        });
        ctx.on_blur(input_node, move |_: &Event| {
            let _: bool = focused_sig.set_if_changed(false);
        });
        let row_eighth_style: Style = parts.apply_root(
            style! {
                Layout::Position(Position::Relative)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            },
            root_style_prop,
        );
        let root: NodeId = view! {
            row {
                style: row_eighth_style
            }
        };
        ctx.append_many(root, slot_nodes.as_slice());
        ctx.append(root, input_node);
        let handle_fx: WeakSceneHandle = ctx.get_scene().downgrade();
        let slot_nodes_fx: Rc<Vec<NodeId>> = Rc::new(slot_nodes);
        let slot_texts_fx: Rc<Vec<NodeId>> = Rc::new(slot_text_nodes);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let raw: String = value.get();
                let is_focused: bool = focused_sig.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let clean: String = Self::sanitize_digits(raw.as_str(), slots);
                let chars: Vec<char> = clean.chars().collect();
                let active_idx: usize = chars.len().min(slots - 1);
                Self::sync_input_value(&handle_fx, input_node, clean);
                let live_p: ThemePalette = live_tok.get_palette();
                let border_w: f32 = live_tok.get_geometry().get_border_width();
                handle_fx.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (&slot_id, &txt_id)) in
                            slot_nodes_fx.iter().zip(slot_texts_fx.iter()).enumerate()
                        {
                            let ch_str: String = chars
                                .get(idx)
                                .map(|ch: &char| ch.to_string())
                                .unwrap_or_else(|| OTP_EMPTY_SLOT.to_string());
                            tree.set_text(txt_id, ch_str);
                            let border_col: Color = if is_focused && idx == active_idx {
                                live_p.get_ring()
                            } else {
                                live_p.get_border()
                            };
                            if let Some(slot_node) = tree.get_node_mut(slot_id) {
                                let _: &mut PaintStyle = slot_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_border(Border::new(border_w, border_col));
                                EuvPartStyles::reapply_paint_overrides(
                                    slot_node.get_mut_style().get_mut_paint(),
                                    slot_ov,
                                );
                                tree.mark_dirty(slot_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent search query and placeholder builders for `EuvCommand`.
impl EuvCommand {
    /// Binds an external reactive query signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source command palette.
    /// - `Signal<String>` - Controlled query signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated command palette.
    #[must_use]
    pub fn query(mut self, query: Signal<String>) -> Self {
        self.set_query(Some(query));
        self
    }

    /// Sets the search input placeholder text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source command palette.
    /// - `TextValue` - Placeholder prompt string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated command palette.
    #[must_use]
    pub fn placeholder<TextValue>(mut self, placeholder: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_placeholder(placeholder.into());
        self
    }

    /// Configures whether the command palette omits its outer card border, shadow, background, and inset padding when already hosted inside a modal or popover container.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source command palette.
    /// - `bool` - `true` to render frameless inside a parent surface; `false` for standalone card framing.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated command palette.
    #[must_use]
    pub fn frameless(mut self, frameless: bool) -> Self {
        self.set_frameless(frameless);
        self
    }
}

/// Component rendering implementation for [`EuvCommand`].
impl EuvCommand {
    /// Renders `EuvCommand` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<Option<usize>> = self.get_selected();
        let is_frameless: bool = self.get_frameless();
        let Self {
            query: query_opt,
            placeholder,
            items,
            style,
            parts,
            ..
        } = self;
        let root_ov: Option<Style> = parts.root_override(*style);
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let list_ov: Option<Style> = parts.get(EuvUiPart::List);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let item_hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let text_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let query: Signal<String> = query_opt.unwrap_or_else(|| Signal::new(String::new()));
        let resolved_ph: String = if placeholder.is_empty() {
            COMMAND_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let items_shared: Rc<[String]> = Rc::from(items.as_slice());
        let build_cmd_items = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let raw_q: String = query.get();
            let q_ascii: bool = raw_q.is_ascii();
            let needle_unicode: String = if q_ascii || raw_q.is_empty() {
                String::new()
            } else {
                raw_q.to_lowercase()
            };
            let cur_sel: Option<usize> = selected.get();
            let mut nodes: Vec<NodeId> = Vec::with_capacity(items_shared.len().max(1));
            for (idx, item) in items_shared.iter().enumerate() {
                if !raw_q.is_empty() {
                    let matched: bool = if q_ascii {
                        contains_ascii_ignore_case(item.as_str(), raw_q.as_str())
                    } else {
                        item.to_lowercase().contains(&needle_unicode)
                    };
                    if !matched {
                        continue;
                    }
                }
                let is_sel: bool = cur_sel == Some(idx);
                let hovered: Signal<bool> = Signal::new(false);
                let pressed: Signal<bool> = Signal::new(false);
                let on_pick = move |_: &Event| {
                    let _: bool = selected.set_if_changed(Some(idx));
                };
                let on_enter = move |_: &Event| {
                    let _: bool = hovered.set_if_changed(true);
                };
                let on_leave = move |_: &Event| {
                    let _: bool = hovered.set_if_changed(false);
                    let _: bool = pressed.set_if_changed(false);
                };
                let on_down = move |_: &Event| {
                    let _: bool = pressed.set_if_changed(true);
                };
                let on_up = move |_: &Event| {
                    let _: bool = pressed.set_if_changed(false);
                };
                let row_style = move || -> Style {
                    let cur_tok: ThemeTokens = use_live_tokens(base_tokens);
                    let cur_p: ThemePalette = cur_tok.get_palette();
                    let cur_g: ThemeGeometry = cur_tok.get_geometry();
                    let cur_item_radius: f32 =
                        concentric_radius(cur_g.get_radius_lg(), CONTROL_INSET);
                    let is_hov: bool = hovered.get();
                    let is_press: bool = pressed.get();
                    let state_colors: SurfaceColors = cur_p.interaction_colors(
                        InteractionRole::OptionItem,
                        is_sel,
                        is_hov,
                        is_press,
                    );
                    let is_lit: bool = is_sel || is_hov;
                    let bg: Color = if is_lit || is_press {
                        state_colors.get_bg()
                    } else {
                        COLOR_TRANSPARENT
                    };
                    let cur_item_ov: Option<Style> = {
                        let base_sel_ov: Option<Style> = if is_sel {
                            EuvPartStyles::combine_optional(item_ov, active_item_ov)
                        } else {
                            item_ov
                        };
                        if is_hov {
                            EuvPartStyles::combine_optional(base_sel_ov, item_hover_ov)
                        } else {
                            base_sel_ov
                        }
                    };
                    style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(cur_g.get_control_sm()))
                        Flex::Shrink(FlexFactor::None)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                        Paint::Radius(Length::Number(cur_item_radius))
                        Layout::Overflow(Overflow::Hidden)
                        Paint::Background(bg)
                        Interact::Cursor(CursorIcon::Pointer)
                    }
                    .with_overrides(cur_item_ov)
                };
                let text_style = move || -> Style {
                    let cur_tok: ThemeTokens = use_live_tokens(base_tokens);
                    let cur_p: ThemePalette = cur_tok.get_palette();
                    let cur_card: SurfaceColors = cur_p.surface(SurfaceRole::Card);
                    let is_hov: bool = hovered.get();
                    let is_press: bool = pressed.get();
                    let is_lit: bool = is_sel || is_hov;
                    let fg: Color = if is_lit || is_press {
                        cur_p
                            .interaction_colors(
                                InteractionRole::OptionItem,
                                is_sel,
                                is_hov,
                                is_press,
                            )
                            .get_fg()
                    } else {
                        cur_card.get_fg()
                    };
                    style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Size(Length::Number(13.0))
                        Text::Weight(if is_sel {
                            FontWeight::SemiBold
                            } else {
                                FontWeight::Normal
                        })
                        Text::Color(fg)
                        Text::Overflow(TextOverflow::Ellipsis)
                    }
                    .with_overrides(text_ov)
                };
                let row: NodeId = view! {
                    row {
                        bind_style: row_style
                        on_click: on_pick
                        on_pointer_enter: on_enter
                        on_pointer_leave: on_leave
                        on_pointer_down: on_down
                        on_pointer_up: on_up
                        text {
                            bind_style: text_style
                            { item.as_str() }
                        }
                    }
                };
                nodes.push(row);
            }
            if nodes.is_empty() {
                nodes.push({
                    let text_ninth_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Space::Padding(Edges::all(SPACE_SM))
                        Text::Size(Length::Number(12.0))
                        Text::Color(live_p.get_muted_foreground())
                    }
                    .with_overrides(empty_ov);
                    view! {
                        text {
                            style: text_ninth_style
                            { COMMAND_EMPTY_LABEL }
                        }
                    }
                });
            }
            nodes
        };
        let cmd_root_style: Style = if is_frameless {
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::One)
                Height::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Visible)
                Space::Padding(Edges::all(0.0))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
                Paint::Radius(Length::Number(0.0))
            }
            .with_overrides(root_ov)
        } else {
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::One)
                Height::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Space::Padding(Edges::all(CONTROL_INSET))
                Space::Gap(Length::Number(CONTROL_INSET))
                Paint::Background(theme_palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_lg()))
            }
            .with_overrides(root_ov)
        };
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::One)
            Height::Min(Length::Number(0.0))
            Height::Max(Length::Number(COMMAND_LIST_MAX_HEIGHT))
            Space::Gap(Length::Number(CONTROL_INSET))
        }
        .with_overrides(list_ov);
        let mut cmd_input_desc: EuvInput = EuvInput::new(query, resolved_ph, init_tok);
        let _: &mut EuvInput = cmd_input_desc.set_style(input_ov);
        let cmd_input_node: NodeId = cmd_input_desc.mount();
        let root: NodeId = view! {
            column {
                style: cmd_root_style
                { cmd_input_node }
                scroll {
                    style: scroll_style
                    bind_children: build_cmd_items
                }
            }
        };
        if !is_frameless {
            let ctx: Context = Context::current();
            let handle: SceneHandle = ctx.get_scene().clone();
            let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                    let old_key: ThemeKey = prev_key.replace(live_tok.key());
                    if old_key == live_tok.key() {
                        return;
                    }
                    let live_p: ThemePalette = live_tok.get_palette();
                    let live_g: ThemeGeometry = live_tok.get_geometry();
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node_mut) = tree.get_node_mut(root) {
                                let _: &mut PaintStyle = node_mut
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_p.get_card()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        live_p.get_border(),
                                    ))
                                    .set_radius(CornerRadius::all(live_g.get_radius_lg()));
                                EuvPartStyles::reapply_paint_overrides(
                                    node_mut.get_mut_style().get_mut_paint(),
                                    root_ov,
                                );
                                tree.mark_dirty(root, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(root, scope);
                },
                (),
            );
        }
        root
    }
}

/// Fluent controlled-state and body builders for `EuvHoverCard`.
impl EuvHoverCard {
    /// Binds a controlled reactive open visibility signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hover card.
    /// - `Signal<bool>` - Controlled open flag signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hover card.
    #[must_use]
    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.set_open(Some(open));
        self
    }

    /// Sets the preview card description text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hover card.
    /// - `TextValue` - Preview description string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hover card.
    #[must_use]
    pub fn description<TextValue>(mut self, description: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_description(description.into());
        self
    }
}

/// Component rendering implementation for [`EuvHoverCard`].
impl EuvHoverCard {
    /// Renders `EuvHoverCard` into the ambient framework-managed `Context`.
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
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let Self {
            open: open_opt,
            trigger_label,
            title,
            description,
            style,
            parts,
            ..
        } = self;
        let popup_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Panel),
            parts.get(EuvUiPart::Popover),
        );
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let open: Signal<bool> = open_opt.unwrap_or_else(|| Signal::new(false));
        let init_open: bool = open.get_untracked();
        let opened_by_hover: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let hover_click: Rc<Cell<bool>> = opened_by_hover.clone();
        let hover_enter: Rc<Cell<bool>> = opened_by_hover.clone();
        let hover_leave: Rc<Cell<bool>> = opened_by_hover;
        let on_enter = move |_: &Event| {
            if !open.get_untracked() {
                hover_enter.set(true);
            }
            let _: bool = open.set_if_changed(true);
        };
        let on_leave = move |_: &Event| {
            hover_leave.set(false);
            let _: bool = open.set_if_changed(false);
        };
        let on_btn_click = move |_: &Event| {
            if hover_click.replace(false) {
                let _: bool = open.set_if_changed(true);
            } else {
                let _: bool = open.set(!open.get_untracked());
            }
        };
        let mut popup: NodeId = NodeId::default();
        let mut title_node: NodeId = NodeId::default();
        let mut desc_node: NodeId = NodeId::default();
        let has_desc: bool = !description.is_empty();
        let column_fifth_style: Style = parts.apply_root(
            style! {
                Flex::AlignItems(AlignItems::Start)
                Space::Gap(Length::Number(SPACE_XS))
            },
            *style,
        );
        let column_sixth_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(geometry.get_control_sm() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Width::Max(Length::Number(320.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(theme_palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popup_ov);
        let text_seventh_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(theme_palette.get_card_foreground())
        }
        .with_overrides(title_ov);
        let text_eighth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(theme_palette.get_muted_foreground())
        }
        .with_overrides(desc_ov);
        let mut trigger_btn_desc: EuvButton = EuvButton::new(trigger_label.clone(), tokens)
            .link()
            .small()
            .on_click(on_btn_click);
        let _: &mut EuvButton = trigger_btn_desc.set_style(trigger_ov);
        let trigger_btn: NodeId = trigger_btn_desc.mount();
        let root: NodeId = view! {
            column {
                style: column_fifth_style
                on_pointer_enter: on_enter
                on_pointer_leave: on_leave
                { trigger_btn }
                portal {
                    node_ref: popup
                    style: column_sixth_style
                    text {
                        node_ref: title_node
                        style: text_seventh_style
                        { title.as_str() }
                    }
                    if has_desc {
                        text {
                            node_ref: desc_node
                            style: text_eighth_style
                            { description.as_str() }
                        }
                    }
                }
            }
        };
        attach_floating_portal_close_keys(&mut ctx, open, &[root, trigger_btn, popup]);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = handle.clone();
        let prev_theme: Cell<ThemeKey> = Cell::new(tokens.key());
        let has_live_theme: bool = UiThemeState::active().is_some();
        let hc_ctx: Context = ctx.clone();
        let run_hc_scope = move |_: Scope| -> Effect {
            let _: Effect = EuvOverlayStack::bind_signal(open, "EuvHoverCard", Z_INDEX_FLOATING);
            let theme_eff = move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(live_tok.key());
                if prev_key == live_tok.key() {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let write_hc_theme = move |tree: &mut SceneTree| {
                    if let Some(p_node) = tree.get_node_mut(popup) {
                        let _: &mut PaintStyle = p_node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(live_p.get_card()))
                            .set_border(Border::new(
                                live_g.get_border_width(),
                                live_p.get_border(),
                            ));
                        EuvPartStyles::reapply_paint_overrides(
                            p_node.get_mut_style().get_mut_paint(),
                            popup_ov,
                        );
                        tree.mark_dirty(popup, DIRTY_PAINT);
                    }
                    if let Some(t_node) = tree.get_node_mut(title_node) {
                        let _: &mut TextStyle = t_node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(live_p.get_card_foreground());
                        EuvPartStyles::reapply_text_overrides(
                            t_node.get_mut_style().get_mut_text(),
                            title_ov,
                        );
                        tree.mark_dirty(title_node, DIRTY_PAINT);
                    }
                    if has_desc && let Some(d_node) = tree.get_node_mut(desc_node) {
                        let _: &mut TextStyle = d_node
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(live_p.get_muted_foreground());
                        EuvPartStyles::reapply_text_overrides(
                            d_node.get_mut_style().get_mut_text(),
                            desc_ov,
                        );
                        tree.mark_dirty(desc_node, DIRTY_PAINT);
                    }
                };
                handle_theme.with_write(write_hc_theme, ());
            };
            let _: Effect = Effect::new(theme_eff);
            bind_floating_portal_effect(
                hc_ctx,
                handle,
                open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_btn,
                    popup,
                    backdrop: None,
                    match_trigger_width: false,
                    max_height_cap: 0.0,
                    extra_dirty: None,
                },
                init_open,
            )
        };
        let (scope, _): (Scope, Effect) = Scope::run(run_hc_scope);
        let attach_hc = move |tree: &mut SceneTree| {
            if has_live_theme {
                if has_desc {
                    mark_theme_owned(tree, &[popup, title_node, desc_node]);
                } else {
                    mark_theme_owned(tree, &[popup, title_node]);
                }
            }
            tree.attach_scope(root, scope);
        };
        ctx.get_scene().with_write(attach_hc, ());
        root
    }
}

/// Component rendering implementation for [`EuvCalendar`].
impl EuvCalendar {
    /// Renders `EuvCalendar` into the ambient framework-managed `Context`.
    ///
    /// Day cells use consistent `radius_md` geometry, paired surface contrast (`SurfaceRole::Primary` when
    /// selected), and theme-owned reactive paint so switching themes never leaves stale selection colors.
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
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected_day: Signal<u32> = self.get_selected_day();
        let total_days: u32 = self.get_days_in_month().clamp(28, 31);
        let Self {
            month_label,
            style,
            parts,
            ..
        } = self;
        let root_ov: Option<Style> = parts.root_override(*style);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let init_day: u32 = selected_day.get_untracked();
        let cell_h: f32 = geometry.get_control_sm();
        let cell_radius: f32 = geometry.get_radius_md();
        let mut days_grid: NodeId = NodeId::default();
        let mut day_nodes: Vec<NodeId> = Vec::with_capacity(total_days as usize);
        let mut bound_days: Vec<(NodeId, NodeId)> = Vec::with_capacity(total_days as usize);
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity((total_days as usize) * 2);
        for day in 1..=total_days {
            let is_sel: bool = init_day == day;
            let (bg, fg, border): (Color, Color, Border) = Self::day_visuals(init_tok, is_sel);
            let cur_item_ov: Option<Style> = if is_sel {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let on_pick = move |_: &Event| {
                let _: bool = selected_day.set_if_changed(day);
            };
            let mut lbl_id: NodeId = NodeId::default();
            let cell_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Height::Size(Length::Number(cell_h))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Layout::Overflow(Overflow::Hidden)
                Paint::Radius(Length::Number(cell_radius))
                Paint::Background(bg)
                Paint::Border(border)
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(cur_item_ov);
            let text_sixth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Weight(if is_sel {
                    FontWeight::SemiBold
                    } else {
                        FontWeight::Medium
                })
                Text::Color(fg)
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Clip)
            }
            .with_overrides(label_ov);
            let cell_id: NodeId = view! {
                row {
                    style: cell_style
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: text_sixth_style
                        { day.to_string() }
                    }
                }
            };
            day_nodes.push(cell_id);
            owned_nodes.push(cell_id);
            owned_nodes.push(lbl_id);
            bound_days.push((cell_id, lbl_id));
        }
        let calendar_style = move || -> Style {
            let live_tokens: ThemeTokens = use_live_tokens(base_tokens);
            let live_palette: ThemePalette = live_tokens.get_palette();
            let live_geometry: ThemeGeometry = live_tokens.get_geometry();
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(live_palette.get_card())
                Paint::Border(Border::new(live_geometry.get_border_width(), live_palette.get_border()))
                Paint::Radius(Length::Number(live_geometry.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(root_ov)
        };
        let month_style = move || -> Style {
            let live_palette: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live_palette.get_card_foreground())
                Text::Align(TextAlign::Center)
            }
            .with_overrides(title_ov)
        };
        let grid_style: Style = style! {
            Layout::GridColumns(GridTracks::Count(7))
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(2.0))
        };
        let row_sixth_style: Style = style! {
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::symmetric(2.0, 0.0))
        };
        let weekday_style = move || -> Style {
            let live_palette: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(live_palette.get_muted_foreground())
                Text::Align(TextAlign::Center)
            }
        };
        let root: NodeId = view! {
            column {
                bind_style: calendar_style
                text {
                    bind_style: month_style
                    { month_label.as_str() }
                }
                grid {
                    style: grid_style
                    for wd in CALENDAR_WEEKDAYS.iter().copied() {
                        row {
                            style: row_sixth_style
                            text {
                                bind_style: weekday_style
                                { wd }
                            }
                        }
                    }
                }
                grid {
                    node_ref: days_grid
                    style: grid_style
                }
            }
        };
        if !day_nodes.is_empty() {
            ctx.append_many(days_grid, day_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(u32, ThemeKey)> = Cell::new((init_day, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_day: u32 = selected_day.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_day, old_key): (u32, ThemeKey) = prev_state.replace((next_day, tok.key()));
                if old_day == next_day && old_key == tok.key() {
                    return;
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (cell_id, lbl_id)) in bound_days.iter().enumerate() {
                            let is_sel: bool = (idx as u32) + 1 == next_day;
                            let (bg, fg, border): (Color, Color, Border) =
                                Self::day_visuals(tok, is_sel);
                            let cur_item_ov: Option<Style> = if is_sel {
                                EuvPartStyles::combine_optional(item_ov, active_item_ov)
                            } else {
                                item_ov
                            };
                            if let Some(item_count) = tree.get_node_mut(*cell_id) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border);
                                EuvPartStyles::reapply_paint_overrides(
                                    item_count.get_mut_style().get_mut_paint(),
                                    cur_item_ov,
                                );
                                tree.mark_dirty(*cell_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(*lbl_id) {
                                node_entry
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_weight(if is_sel {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Medium
                                    })
                                    .set_color(fg);
                                EuvPartStyles::reapply_text_overrides(
                                    node_entry.get_mut_style().get_mut_text(),
                                    label_ov,
                                );
                                let mut dirty_lbl: u16 = DIRTY_LAYOUT | DIRTY_TEXT;
                                dirty_lbl |= DIRTY_PAINT;
                                tree.mark_dirty(*lbl_id, dirty_lbl);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Theme-aware day cell helpers for `EuvCalendar`.
impl EuvCalendar {
    /// Resolves `(background, foreground, border)` for one calendar day cell under `tokens`.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the day cell is selected.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Border)` - Paired fill, readable label ink, and border.
    #[must_use]
    pub fn day_visuals(tokens: ThemeTokens, selected: bool) -> (Color, Color, Border) {
        let theme_palette: ThemePalette = tokens.get_palette();
        let border_width: f32 = tokens.get_geometry().get_border_width();
        if selected {
            let surf: SurfaceColors = theme_palette.surface(SurfaceRole::Primary);
            (
                surf.get_bg(),
                surf.get_fg(),
                Border::new(border_width, surf.get_border()),
            )
        } else {
            let card: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
            (
                COLOR_TRANSPARENT,
                card.get_fg(),
                Border::new(border_width, COLOR_TRANSPARENT),
            )
        }
    }
}

/// Component rendering implementation for [`EuvAspectRatio`].
impl EuvAspectRatio {
    /// Renders `EuvAspectRatio` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let init_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let ratio: f32 = if self.get_ratio() > 0.0 && self.get_ratio().is_finite() {
            self.get_ratio()
        } else {
            16.0 / 9.0
        };
        let child: NodeId = self.get_child();
        let column_tertiary_style: Style = self.get_parts().apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Aspect::Ratio(Ratio::Number(ratio))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(theme_palette.get_muted())
                Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        view! {
            column {
                style: column_tertiary_style
                { child }
            }
        }
    }
}

/// Component rendering implementation for [`EuvMenubar`].
impl EuvMenubar {
    /// Renders `EuvMenubar` into the ambient framework-managed `Context`.
    ///
    /// Uses Equal-Inset (`CONTROL_INSET`) padding and inter-item gap inside a `radius_lg` bar with concentric
    /// item radius, paired surface contrast, and theme-owned active item state.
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
        let active_menu: Signal<Option<usize>> = self.get_active_menu();
        let Self {
            menus,
            style,
            parts,
            ..
        } = self;
        let bar_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Toolbar),
            parts.root_override(*style),
        );
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let init_active: Option<usize> = active_menu.get_untracked();
        let bar_radius: f32 = geometry.get_radius_lg();
        let item_radius: f32 = concentric_radius(bar_radius, CONTROL_INSET);
        let mut menu_nodes: Vec<NodeId> = Vec::with_capacity(menus.len());
        let mut bound_menus: Vec<(NodeId, NodeId)> = Vec::with_capacity(menus.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(menus.len() * 2);
        for (idx, label) in menus.iter().enumerate() {
            let is_open: bool = init_active == Some(idx);
            let (bg, fg): (Color, Color) = Self::item_colors(init_tok, is_open);
            let cur_item_ov: Option<Style> = if is_open {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let on_pick = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = active_menu.try_get_untracked() {
                        {
                            let cur: &mut Option<usize> = &mut updated_value;
                            *cur = if *cur == Some(idx) { None } else { Some(idx) };
                        }
                        active_menu.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let mut lbl_id: NodeId = NodeId::default();
            let row_fifth_style: Style = style! {
                Height::Size(Length::Number(geometry.get_control_sm()))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                Layout::Overflow(Overflow::Hidden)
                Paint::Radius(Length::Number(item_radius))
                Paint::Background(bg)
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(cur_item_ov);
            let text_tertiary_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(fg)
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Ellipsis)
            }
            .with_overrides(label_ov);
            let item_id: NodeId = view! {
                row {
                    style: row_fifth_style
                    role: A11yRole::MenuItem
                    a11y_label: label.clone()
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: text_tertiary_style
                        { label.as_str() }
                    }
                }
            };
            menu_nodes.push(item_id);
            owned_nodes.push(item_id);
            owned_nodes.push(lbl_id);
            bound_menus.push((item_id, lbl_id));
        }
        let row_quaternary_style: Style = style! {
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(theme_palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), theme_palette.get_border()))
            Paint::Radius(Length::Number(bar_radius))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(bar_ov);
        let root: NodeId = view! {
            row {
                style: row_quaternary_style
                role: A11yRole::Menu
            }
        };
        if !menu_nodes.is_empty() {
            ctx.append_many(root, menu_nodes.as_slice());
        }
        ctx.on_key(root, move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && active_menu.get_untracked().is_some()
            {
                let _: bool = active_menu.set_if_changed(None);
            }
        });
        for &(item_id, _) in bound_menus.iter() {
            ctx.on_key(item_id, move |ui_event: &Event| {
                if matches!(
                    ui_event.get_kind(),
                    EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
                ) && active_menu.get_untracked().is_some()
                {
                    let _: bool = active_menu.set_if_changed(None);
                }
            });
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let bound_init: Vec<(NodeId, NodeId)> = bound_menus.clone();
        let init_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        let prev_state: Cell<(Option<usize>, ThemeKey)> = Cell::new((init_active, init_tok.key()));
        let run_mb_scope = move |_: Scope| -> Effect {
            let mb_eff = move || {
                let next_active: Option<usize> = active_menu.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_active, old_key): (Option<usize>, ThemeKey) =
                    prev_state.replace((next_active, tok.key()));
                if old_active == next_active && old_key == tok.key() {
                    return;
                }
                let hover_bg: Color = tok
                    .get_palette()
                    .interaction_colors(InteractionRole::GhostSurface, false, true, false)
                    .get_bg();
                let bound_slice: &[(NodeId, NodeId)] = bound_menus.as_slice();
                let write_mb = move |tree: &mut SceneTree| {
                    for (idx, (item_id, lbl_id)) in bound_slice.iter().enumerate() {
                        let is_open: bool = next_active == Some(idx);
                        let (bg, fg): (Color, Color) = Self::item_colors(tok, is_open);
                        let cur_item_ov: Option<Style> = if is_open {
                            EuvPartStyles::combine_optional(item_ov, active_item_ov)
                        } else {
                            item_ov
                        };
                        let cur_hover_ov: Option<Style> =
                            EuvPartStyles::combine_optional(cur_item_ov, hover_ov);
                        if let Some(item_count) = tree.get_node_mut(*item_id) {
                            item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(bg));
                            EuvPartStyles::reapply_paint_overrides(
                                item_count.get_mut_style().get_mut_paint(),
                                cur_item_ov,
                            );
                            let mut hover_paint: PaintStyle = item_count.style_ref().get_paint();
                            let _: &mut PaintStyle = hover_paint.set_background(Some(if is_open {
                                bg
                            } else {
                                hover_bg
                            }));
                            EuvPartStyles::reapply_paint_overrides(&mut hover_paint, cur_hover_ov);
                            let _: &mut SceneNode = item_count.set_hover_style(Some(hover_paint));
                            tree.mark_dirty(*item_id, DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(*lbl_id) {
                            node_entry.get_mut_style().get_mut_text().set_color(fg);
                            EuvPartStyles::reapply_text_overrides(
                                node_entry.get_mut_style().get_mut_text(),
                                label_ov,
                            );
                            tree.mark_dirty(*lbl_id, DIRTY_PAINT);
                        }
                    }
                };
                handle.with_write(write_mb, ());
            };
            Effect::new(mb_eff)
        };
        let (scope, _): (Scope, Effect) = Scope::run(run_mb_scope);
        let init_mb_write = move |tree: &mut SceneTree| {
            for (idx, (item_id, _)) in bound_init.iter().enumerate() {
                let is_open: bool = init_active == Some(idx);
                let cur_item_ov: Option<Style> = if is_open {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let cur_hover_ov: Option<Style> =
                    EuvPartStyles::combine_optional(cur_item_ov, hover_ov);
                if let Some(item_node) = tree.get_node_mut(*item_id) {
                    let _: &mut InteractionState =
                        item_node.get_mut_interaction().set_focusable(true);
                    let mut hover_paint: PaintStyle = item_node.style_ref().get_paint();
                    if !is_open {
                        let _: &mut PaintStyle = hover_paint.set_background(Some(init_hover_bg));
                    }
                    EuvPartStyles::reapply_paint_overrides(&mut hover_paint, cur_hover_ov);
                    let _: &mut SceneNode = item_node.set_hover_style(Some(hover_paint));
                }
            }
            mark_theme_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(root, scope);
        };
        ctx.get_scene().with_write(init_mb_write, ());
        root
    }
}

/// Theme-aware item color helpers for `EuvMenubar`.
impl EuvMenubar {
    /// Resolves `(background, foreground)` for one menubar item under `tokens`.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the menu item is active.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Paired fill and readable foreground ink.
    #[must_use]
    pub fn item_colors(tokens: ThemeTokens, active: bool) -> (Color, Color) {
        let palette: ThemePalette = tokens.get_palette();
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::OptionItem, false, active, false);
        (surface.get_bg(), surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvCarousel`].
impl EuvCarousel {
    /// Renders `EuvCarousel` into the ambient framework-managed `Context`.
    ///
    /// Pagination indicator dots use `RADIUS_PILL` and theme-owned active fill synced with the live ambient theme.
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
        let muted_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Muted);
        let active: Signal<usize> = self.get_active_slide();
        let Self {
            slides,
            style,
            parts,
            ..
        } = self;
        let indicator_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let active_dot_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let content_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let total: usize = slides.len();
        let init_active: usize = if total == 0 {
            0
        } else {
            active.get_untracked() % total
        };
        let slides_for_text: Rc<[String]> = Rc::from(slides.as_slice());
        let slide_label = move || -> String {
            if total == 0 {
                CAROUSEL_EMPTY_LABEL.to_string()
            } else {
                let idx: usize = active.get() % total;
                slides_for_text[idx].clone()
            }
        };
        let slide_counter = move || -> String {
            if total == 0 {
                CAROUSEL_ZERO_COUNTER.to_string()
            } else {
                format!("{} / {total}", (active.get() % total) + 1)
            }
        };
        let on_prev = move |_: &Event| {
            if total > 0 {
                let _: bool = {
                    if let Some(mut updated_value) = active.try_get_untracked() {
                        {
                            let item_val: &mut usize = &mut updated_value;
                            *item_val = if *item_val == 0 {
                                total - 1
                            } else {
                                *item_val - 1
                            };
                        }
                        active.set(updated_value)
                    } else {
                        false
                    }
                };
            }
        };
        let on_next = move |_: &Event| {
            if total > 0 {
                let _: bool = {
                    if let Some(mut updated_value) = active.try_get_untracked() {
                        {
                            let tex_v: &mut usize = &mut updated_value;
                            *tex_v = (*tex_v + 1) % total;
                        }
                        active.set(updated_value)
                    } else {
                        false
                    }
                };
            }
        };
        let dot_nodes: Vec<NodeId> = (0..total)
            .map(|idx: usize| {
                let is_cur: bool = idx == init_active;
                let dot_bg: Color = Self::dot_color(theme_palette, is_cur);
                let on_pick_dot = move |_: &Event| {
                    let _: bool = active.set_if_changed(idx);
                };
                let cur_dot_ov: Option<Style> = if is_cur {
                    EuvPartStyles::combine_optional(indicator_ov, active_dot_ov)
                } else {
                    indicator_ov
                };
                let view_style: Style = style! {
                    Width::Size(Length::Number(CAROUSEL_DOT_SIZE))
                    Height::Size(Length::Number(CAROUSEL_DOT_SIZE))
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Paint::Background(dot_bg)
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(cur_dot_ov);
                view! {
                    view {
                        style: view_style
                        on_click: on_pick_dot
                    }
                }
            })
            .collect();
        let mut dots_row: NodeId = NodeId::default();
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            *style,
        );
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_XL))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(muted_surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), muted_surface.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(content_ov);
        let text_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(muted_surface.get_fg())
            Text::Align(TextAlign::Center)
        }
        .with_overrides(text_ov);
        let row_style: Style = style! {
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        }
        .with_overrides(actions_ov);
        let row_secondary_style: Style = style! {
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let row_tertiary_style: Style = style! {
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let text_secondary_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Color(theme_palette.get_muted_foreground())
        };
        let root: NodeId = view! {
            column {
                style: column_style
                column {
                    style: column_secondary_style
                    text {
                        style: text_style
                        { slide_label }
                    }
                }
                row {
                    style: row_style
                    EuvButton {
                        label: PAGE_PREV_LABEL.to_string()
                        tokens: init_tok
                        outline()
                        small()
                        on_click: on_prev
                    }
                    row {
                        style: row_secondary_style
                        row {
                            node_ref: dots_row
                            style: row_tertiary_style
                        }
                        text {
                            style: text_secondary_style
                            { slide_counter }
                        }
                    }
                    EuvButton {
                        label: PAGE_NEXT_LABEL.to_string()
                        tokens: init_tok
                        outline()
                        small()
                        on_click: on_next
                    }
                }
            }
        };
        if !dot_nodes.is_empty() {
            ctx.append_many(dots_row, dot_nodes.as_slice());
            let handle: SceneHandle = ctx.get_scene().clone();
            let owned_dots: Vec<NodeId> = dot_nodes.clone();
            let prev_state: Cell<(usize, ThemeKey)> = Cell::new((init_active, init_tok.key()));
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let next_idx: usize = active.get() % total;
                    let tok: ThemeTokens = use_live_tokens(base_tokens);
                    let (old_idx, old_key): (usize, ThemeKey) =
                        prev_state.replace((next_idx, tok.key()));
                    if old_idx == next_idx && old_key == tok.key() {
                        return;
                    }
                    let live_p: ThemePalette = tok.get_palette();
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            for (idx, &dot_id) in dot_nodes.iter().enumerate() {
                                let is_cur: bool = idx == next_idx;
                                let cur_dot_ov: Option<Style> = if is_cur {
                                    EuvPartStyles::combine_optional(indicator_ov, active_dot_ov)
                                } else {
                                    indicator_ov
                                };
                                if let Some(item_count) = tree.get_node_mut(dot_id) {
                                    item_count
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(Self::dot_color(live_p, is_cur)));
                                    EuvPartStyles::reapply_paint_overrides(
                                        item_count.get_mut_style().get_mut_paint(),
                                        cur_dot_ov,
                                    );
                                    tree.mark_dirty(dot_id, DIRTY_PAINT);
                                }
                            }
                        },
                        (),
                    );
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    mark_theme_owned(tree, owned_dots.as_slice());
                    tree.attach_scope(root, scope);
                },
                (),
            );
        }
        root
    }
}

/// Theme-aware indicator dot helpers for `EuvCarousel`.
impl EuvCarousel {
    /// Resolves the fill color for one carousel indicator dot.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the dot corresponds to the active slide.
    ///
    /// # Returns
    ///
    /// - `Color` - Indicator dot fill color.
    #[must_use]
    pub fn dot_color(palette: ThemePalette, active: bool) -> Color {
        if active {
            palette.get_primary()
        } else {
            palette.get_border()
        }
    }
}
