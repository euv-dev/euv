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

/// Declarative `#[component]` implementation for `EuvAlertDialog`.
#[component]
/// Inherent implementation of [`EuvAlertDialog`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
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
            ..
        } = self;
        let title_owned: String = title.clone();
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
        let on_cancel = move |_: &UiEvent| {
            let _: bool = confirmed.set_if_changed(false);
            let _: bool = open.set_if_changed(false);
        };
        let on_confirm = move |_: &UiEvent| {
            let _: bool = confirmed.set_if_changed(true);
            let _: bool = open.set_if_changed(false);
        };
        let portal_style: Style = style! {
            if init_open { Display::Flex } else { Display::None }
            Position::Fixed
            Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            Width(Length::Percent(100.0))
            Height(Length::Percent(100.0))
            JustifyContent::Center
            AlignItems::Center
            Background(theme_palette.get_overlay())
            StopScrollPropagation(true)
            ZIndex(Z_INDEX_MODAL)
        };
        let column_tenth_style: Style = style! {
            Width(Length::Percent(92.0))
            MaxWidth(Length::Px(440.0))
            Padding(Edges::all(SPACE_XL))
            Gap(SPACE_MD)
            Background(theme_palette.get_card())
            Border::new(geometry.get_border_width(), theme_palette.get_border())
            Radius(geometry.get_radius_lg())
            Overflow::Hidden
            geometry.get_shadow_lg()
        };
        let text_fifteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(geometry.get_font_heading())
            FontWeight::SemiBold
            TextColor(theme_palette.get_card_foreground())
        };
        let text_sixteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            TextColor(theme_palette.get_muted_foreground())
        };
        let row_eleventh_style: Style = style! {
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            JustifyContent::End
            Gap(SPACE_SM)
        };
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
        ctx.on_click(scrim, move |ui_event: &UiEvent| {
            if ui_event.get_target() == scrim {
                let _: bool = confirmed.set_if_changed(false);
                let _: bool = open.set_if_changed(false);
            }
        });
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
                                NodeTransition::fade(
                                    scrim,
                                    start_scrim_op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                            tree.start_transition(
                                NodeTransition::modal_enter(card)
                                    .with_duration(motion_duration(MOTION_STANDARD_SECS))
                                    .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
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
                                NodeTransition::fade(
                                    scrim,
                                    cur_scrim_op,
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
                                    .with_opacity(cur_card_op, 0.0)
                                    .with_offset(
                                        Point::new(0.0, cur_card_ty),
                                        Point::new(0.0, 10.0),
                                    )
                                    .with_scale(cur_card_scale, 0.96),
                            );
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

/// Declarative `#[component]` implementation for `EuvCollapsible`.
#[component]
/// Inherent implementation of [`EuvCollapsible`].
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
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let init_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let open: Signal<bool> = self.get_open();
        let content: NodeId = self.get_content();
        let Self { title, .. } = self;
        let init_open: bool = open.get_untracked();
        let init_disp: Display = if init_open {
            Display::Flex
        } else {
            Display::None
        };
        let toggle_click = move |_: &UiEvent| {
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
        let column_eighth_style: Style = style! {
            Width(Length::Percent(100.0))
            Background(theme_palette.get_card())
            Border::new(geometry.get_border_width(), theme_palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
        };
        let row_tenth_style: Style = style! {
            Width(Length::Percent(100.0))
            MinHeight(Length::Px(geometry.get_control_md()))
            Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Radius(concentric_radius(
                geometry.get_radius_md(),
                geometry.get_border_width(),
            ))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
            CursorIcon::Pointer
        };
        let text_thirteenth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FontSize(13.0)
            FontWeight::SemiBold
            TextColor(theme_palette.get_card_foreground())
        };
        let text_fourteenth_style: Style = style! {
            FlexShrink(0.0)
            FontSize(12.0)
            FontWeight::Medium
            TextColor(theme_palette.get_muted_foreground())
        };
        let view_secondary_style: Style = style! {
            init_disp
            Width(Length::Percent(100.0))
            Height(Length::Px(div_h))
            Background(theme_palette.get_border())
        };
        let column_ninth_style: Style = style! {
            init_disp
            Width(Length::Percent(100.0))
            Padding(Edges::all(SPACE_MD))
            Overflow::Hidden
        };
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
        let prev_open: Cell<bool> = Cell::new(init_open);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_open: bool = open.get();
                if prev_open.replace(is_open) == is_open {
                    return;
                }
                let next_disp: Display = if is_open {
                    Display::Flex
                } else {
                    Display::None
                };
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(item_count) = tree.get_node_mut(divider) {
                            item_count
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(next_disp);
                            tree.mark_dirty(divider, dirty_l | DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(body) {
                            node_entry
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(next_disp);
                            tree.mark_dirty(body, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        let init_hdr_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(hdr_node) = tree.get_node_mut(header_row) {
                    let mut hover_paint: PaintStyle = hdr_node.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(init_hdr_hover_bg));
                    let _: &mut SceneNode = hdr_node.set_hover_style(Some(hover_paint));
                }
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Declarative `#[component]` implementation for `EuvToggleGroup`.
#[component]
/// Inherent implementation of [`EuvToggleGroup`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self;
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
            let on_pick = move |_: &UiEvent| {
                let _: bool = selected.set_if_changed(idx);
            };
            let mut lbl_id: NodeId = NodeId::default();
            let mut item_style: Style = Style::default();
            item_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_height(Length::Px(geometry.get_control_sm()))
                .set_justify_content(JustifyContent::Center)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(0.0, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            item_style
                .get_mut_paint()
                .set_radius(CornerRadius::all(item_radius))
                .set_border(border)
                .set_background(Some(bg))
                .set_shadow(shadow)
                .set_cursor(CursorIcon::Pointer);
            let text_twelfth_style: Style = style! {
                FontSize(13.0)
                if on {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Medium
                }
                TextColor(fg)
                TextAlign::Center
                TextOverflow::Ellipsis
            };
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
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            Padding(Edges::all(CONTROL_INSET))
            Gap(CONTROL_INSET)
            Background(theme_palette.get_muted())
            Border::new(geometry.get_border_width(), theme_palette.get_border())
            Radius(track_radius)
            Overflow::Hidden
        };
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
                            if let Some(item_count) = tree.get_node_mut(*item_id) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border)
                                    .set_shadow(shadow);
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
                Some(geometry.get_shadow_xs()),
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

/// Declarative `#[component]` implementation for `EuvInputOtp`.
#[component]
/// Inherent implementation of [`EuvInputOtp`].
impl EuvInputOtp {
    /// Renders `EuvInputOtp` into the ambient framework-managed `Context`.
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
        let init_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let value: Signal<String> = self.get_value();
        let slots: usize = self.get_length().clamp(4, 8);
        let slot_size: f32 = geometry.get_control_md();
        let slot_nodes: Vec<NodeId> = (0..slots)
            .map(|slot_idx: usize| {
                let on_slot_click = move |_: &UiEvent| {
                    let _: bool = {
                        if let Some(mut updated_value) = value.try_get_untracked() {
                            {
                                let text_value: &mut String = &mut updated_value;
                                let mut chars: Vec<char> = text_value.chars().collect();
                                while chars.len() <= slot_idx {
                                    chars.push('0');
                                }
                                let next_digit: u32 = chars[slot_idx]
                                    .to_digit(10)
                                    .map(|delta_val: u32| (delta_val + 1) % 10)
                                    .unwrap_or(1);
                                chars[slot_idx] = char::from_digit(next_digit, 10).unwrap_or('0');
                                chars.truncate(slots);
                                *text_value = chars.into_iter().collect();
                            }
                            value.set(updated_value)
                        } else {
                            false
                        }
                    };
                };
                let slot_text = move || -> String {
                    let cur: String = value.get();
                    cur.chars()
                        .nth(slot_idx)
                        .map(|char_value: char| char_value.to_string())
                        .unwrap_or_else(|| OTP_EMPTY_SLOT.to_string())
                };
                let mut slot_style: Style = Style::default();
                slot_style
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_width(Length::Px(slot_size))
                    .set_height(Length::Px(slot_size))
                    .set_justify_content(JustifyContent::Center)
                    .set_align_items(AlignItems::Center)
                    .set_overflow(Overflow::Hidden);
                slot_style
                    .get_mut_paint()
                    .set_background(Some(theme_palette.get_card()))
                    .set_border(Border::new(
                        geometry.get_border_width(),
                        theme_palette.get_border(),
                    ))
                    .set_radius(CornerRadius::all(geometry.get_radius_md()))
                    .set_cursor(CursorIcon::Pointer);
                let text_eleventh_style: Style = style! {
                    FontFamily::Monospace
                    FontSize(15.0)
                    FontWeight::SemiBold
                    TextColor(theme_palette.get_card_foreground())
                    TextAlign::Center
                };
                view! {
                    row {
                        style: slot_style
                        on_click: on_slot_click
                        text {
                            style: text_eleventh_style
                            { slot_text }
                        }
                    }
                }
            })
            .collect();
        let row_eighth_style: Style = style! {
            FlexWrap::Wrap
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let root: NodeId = view! {
            row {
                style: row_eighth_style
            }
        };
        if !slot_nodes.is_empty() {
            ctx.append_many(root, slot_nodes.as_slice());
        }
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

/// Declarative `#[component]` implementation for `EuvCommand`.
#[component]
/// Inherent implementation of [`EuvCommand`].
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
    fn render(&self) -> NodeId {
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
            ..
        } = self;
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
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let accent: SurfaceColors = live_p.surface(SurfaceRole::Accent);
            let card: SurfaceColors = live_p.surface(SurfaceRole::Card);
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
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
                let row_bg: Color = if is_sel {
                    accent.get_bg()
                } else {
                    COLOR_TRANSPARENT
                };
                let row_fg: Color = if is_sel {
                    accent.get_fg()
                } else {
                    card.get_fg()
                };
                let on_pick = move |_: &UiEvent| {
                    let _: bool = selected.set_if_changed(Some(idx));
                };
                let row_seventh_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Height(Length::Px(live_g.get_control_sm()))
                    FlexShrink(0.0)
                    AlignItems::Center
                    Padding(Edges::symmetric(0.0, SPACE_MD))
                    Radius(item_radius)
                    Overflow::Hidden
                    Background(row_bg)
                    CursorIcon::Pointer
                };
                let text_tenth_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(13.0)
                    if is_sel {
                        FontWeight::SemiBold
                    } else {
                        FontWeight::Normal
                    }
                    TextColor(row_fg)
                    TextOverflow::Ellipsis
                };
                let row_hover_bg: Color = live_p
                    .interaction_colors(InteractionRole::OptionItem, is_sel, true, false)
                    .get_bg();
                let row: NodeId = view! {
                    row {
                        style: row_seventh_style
                        on_click: on_pick
                        text {
                            style: text_tenth_style
                            { item.as_str() }
                        }
                    }
                };
                current_context().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node_mut) = tree.get_node_mut(row) {
                            let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                            let _: &mut PaintStyle = hover_paint.set_background(Some(row_hover_bg));
                            let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                        }
                    },
                    (),
                );
                nodes.push(row);
            }
            if nodes.is_empty() {
                nodes.push({
                    let text_ninth_style: Style = style! {
                        Width(Length::Percent(100.0))
                        Padding(Edges::all(SPACE_SM))
                        FontSize(12.0)
                        TextColor(live_p.get_muted_foreground())
                    };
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
                FlexDirection::Column
                Width(Length::Percent(100.0))
                FlexShrink(1.0)
                MinHeight(Length::Px(0.0))
                Overflow::Hidden
                Padding(Edges::all(0.0))
                Gap(SPACE_SM)
                Border::new(0.0, COLOR_TRANSPARENT)
                Radius(0.0)
            }
        } else {
            style! {
                FlexDirection::Column
                Width(Length::Percent(100.0))
                FlexShrink(1.0)
                MinHeight(Length::Px(0.0))
                Overflow::Hidden
                Padding(Edges::all(CONTROL_INSET))
                Gap(CONTROL_INSET)
                Background(theme_palette.get_card())
                Border::new(geometry.get_border_width(), theme_palette.get_border())
                Radius(geometry.get_radius_lg())
                geometry.get_shadow_md()
            }
        };
        let scroll_style: Style = style! {
            FlexDirection::Column
            Width(Length::Percent(100.0))
            FlexShrink(1.0)
            MinHeight(Length::Px(0.0))
            MaxHeight(Length::Px(COMMAND_LIST_MAX_HEIGHT))
            Gap(CONTROL_INSET)
        };
        view! {
            column {
                style: cmd_root_style
                EuvInput {
                    value: query
                    placeholder: resolved_ph
                    tokens: init_tok
                }
                scroll {
                    style: scroll_style
                    bind_children: build_cmd_items
                }
            }
        }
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

/// Declarative `#[component]` implementation for `EuvHoverCard`.
#[component]
/// Inherent implementation of [`EuvHoverCard`].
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
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let Self {
            open: open_opt,
            trigger_label,
            title,
            description,
            ..
        } = self;
        let open: Signal<bool> = open_opt.unwrap_or_else(|| Signal::new(false));
        let init_open: bool = open.get_untracked();
        let opened_by_hover: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let hover_click: Rc<Cell<bool>> = opened_by_hover.clone();
        let hover_enter: Rc<Cell<bool>> = opened_by_hover.clone();
        let hover_leave: Rc<Cell<bool>> = opened_by_hover;
        let on_enter = move |_: &UiEvent| {
            if !open.get_untracked() {
                hover_enter.set(true);
            }
            let _: bool = open.set_if_changed(true);
        };
        let on_leave = move |_: &UiEvent| {
            hover_leave.set(false);
            let _: bool = open.set_if_changed(false);
        };
        let on_btn_click = move |_: &UiEvent| {
            if hover_click.replace(false) {
                let _: bool = open.set_if_changed(true);
            } else {
                let _: bool = open.set(!open.get_untracked());
            }
        };
        let mut popup: NodeId = NodeId::default();
        let column_fifth_style: Style = style! {
            AlignItems::Start
            Gap(SPACE_XS)
        };
        let column_sixth_style: Style = style! {
            if init_open { Display::Flex } else { Display::None }
            Width(Length::Percent(100.0))
            MaxWidth(Length::Px(320.0))
            Padding(Edges::all(SPACE_MD))
            Gap(SPACE_XS)
            Background(theme_palette.get_card())
            Border::new(geometry.get_border_width(), theme_palette.get_border())
            Radius(geometry.get_radius_lg())
            Overflow::Hidden
            geometry.get_shadow_lg()
            ZIndex(Z_INDEX_FLOATING)
        };
        let text_seventh_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            FontWeight::SemiBold
            TextColor(theme_palette.get_card_foreground())
        };
        let text_eighth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            TextColor(theme_palette.get_muted_foreground())
        };
        let root: NodeId = view! {
            column {
                style: column_fifth_style
                on_pointer_enter: on_enter
                on_pointer_leave: on_leave
                EuvButton {
                    label: trigger_label.clone()
                    tokens: tokens
                    link()
                    small()
                    on_click: on_btn_click
                }
                column {
                    node_ref: popup
                    style: column_sixth_style
                    text {
                        style: text_seventh_style
                        { title.as_str() }
                    }
                    if !description.is_empty() {
                        text {
                            style: text_eighth_style
                            { description.as_str() }
                        }
                    }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_open: Cell<bool> = Cell::new(init_open);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(open, "EuvHoverCard", Z_INDEX_FLOATING);
            Effect::new(move || {
                let is_open: bool = open.get();
                if prev_open.replace(is_open) == is_open {
                    return;
                }
                if is_open {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty, was_hidden): (f32, f32, bool) = tree
                                .get_node(popup)
                                .map(|scene_node: &SceneNode| {
                                    let hidden: bool =
                                        scene_node.style_ref().get_layout().get_display()
                                            == Display::None;
                                    let paint: PaintStyle = scene_node.style_ref().get_paint();
                                    (
                                        paint.get_opacity(),
                                        paint.get_transform().get_translate_y(),
                                        hidden,
                                    )
                                })
                                .unwrap_or((0.0, -4.0, true));
                            let start_op: f32 = if was_hidden { 0.0 } else { cur_op };
                            let start_ty: f32 = if was_hidden { -4.0 } else { cur_ty };
                            tree.cancel_subtree_transitions(popup);
                            if let Some(item_count) = tree.get_node_mut(popup) {
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(popup, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    popup,
                                    Point::new(0.0, start_ty),
                                    Point::new(0.0, 0.0),
                                    start_op,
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
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty): (f32, f32) = tree
                                .get_node(popup)
                                .map(|target_node: &SceneNode| {
                                    let paint: PaintStyle = target_node.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(popup);
                            tree.clear_subtree_hover(popup);
                            if let Some(node_entry) = tree.get_node_mut(popup) {
                                node_entry
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            tree.mark_dirty(popup, DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    popup,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, -4.0),
                                    cur_op,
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
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Declarative `#[component]` implementation for `EuvCalendar`.
#[component]
/// Inherent implementation of [`EuvCalendar`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected_day: Signal<u32> = self.get_selected_day();
        let total_days: u32 = self.get_days_in_month().clamp(28, 31);
        let Self { month_label, .. } = self;
        let init_day: u32 = selected_day.get_untracked();
        let border_w: f32 = geometry.get_border_width();
        let cell_h: f32 = geometry.get_control_sm();
        let cell_radius: f32 = geometry.get_radius_md();
        let mut days_grid: NodeId = NodeId::default();
        let mut day_nodes: Vec<NodeId> = Vec::with_capacity(total_days as usize);
        let mut bound_days: Vec<(NodeId, NodeId)> = Vec::with_capacity(total_days as usize);
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity((total_days as usize) * 2);
        for day in 1..=total_days {
            let is_sel: bool = init_day == day;
            let (bg, fg, border): (Color, Color, Border) = Self::day_visuals(init_tok, is_sel);
            let on_pick = move |_: &UiEvent| {
                let _: bool = selected_day.set_if_changed(day);
            };
            let mut lbl_id: NodeId = NodeId::default();
            let mut cell_style: Style = Style::default();
            cell_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_height(Length::Px(cell_h))
                .set_justify_content(JustifyContent::Center)
                .set_align_items(AlignItems::Center)
                .set_overflow(Overflow::Hidden);
            cell_style
                .get_mut_paint()
                .set_radius(CornerRadius::all(cell_radius))
                .set_background(Some(bg))
                .set_border(border)
                .set_cursor(CursorIcon::Pointer);
            let text_sixth_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(12.0)
                if is_sel {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Medium
                }
                TextColor(fg)
                TextAlign::Center
                TextOverflow::Clip
            };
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
        let column_quaternary_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::all(SPACE_MD))
            Gap(SPACE_SM)
            Background(theme_palette.get_card())
            Border::new(border_w, theme_palette.get_border())
            Radius(geometry.get_radius_lg())
            Overflow::Hidden
        };
        let text_quaternary_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(14.0)
            FontWeight::SemiBold
            TextColor(theme_palette.get_card_foreground())
            TextAlign::Center
        };
        let grid_style: Style = style! {
            GridColumns(7)
            Width(Length::Percent(100.0))
            Gap(2.0)
        };
        let row_sixth_style: Style = style! {
            JustifyContent::Center
            AlignItems::Center
            Padding(Edges::symmetric(2.0, 0.0))
        };
        let text_fifth_style: Style = style! {
            FontSize(11.0)
            FontWeight::Medium
            TextColor(theme_palette.get_muted_foreground())
            TextAlign::Center
        };
        let root: NodeId = view! {
            column {
                style: column_quaternary_style
                text {
                    style: text_quaternary_style
                    { month_label.as_str() }
                }
                grid {
                    style: grid_style
                    for wd in CALENDAR_WEEKDAYS.iter().copied() {
                        row {
                            style: row_sixth_style
                            text {
                                style: text_fifth_style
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
                            if let Some(item_count) = tree.get_node_mut(*cell_id) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border);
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

/// Declarative `#[component]` implementation for `EuvAspectRatio`.
#[component]
/// Inherent implementation of [`EuvAspectRatio`].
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
    fn render(&self) -> NodeId {
        let init_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let ratio: f32 = if self.get_ratio() > 0.0 && self.get_ratio().is_finite() {
            self.get_ratio()
        } else {
            16.0 / 9.0
        };
        let child: NodeId = self.get_child();
        let column_tertiary_style: Style = style! {
            Width(Length::Percent(100.0))
            AspectRatio(ratio)
            JustifyContent::Center
            AlignItems::Center
            Background(theme_palette.get_muted())
            Border::new(geometry.get_border_width(), theme_palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
        };
        view! {
            column {
                style: column_tertiary_style
                { child }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvMenubar`.
#[component]
/// Inherent implementation of [`EuvMenubar`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let active_menu: Signal<Option<usize>> = self.get_active_menu();
        let Self { menus, .. } = self;
        let init_active: Option<usize> = active_menu.get_untracked();
        let bar_radius: f32 = geometry.get_radius_lg();
        let item_radius: f32 = concentric_radius(bar_radius, CONTROL_INSET);
        let mut menu_nodes: Vec<NodeId> = Vec::with_capacity(menus.len());
        let mut bound_menus: Vec<(NodeId, NodeId)> = Vec::with_capacity(menus.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(menus.len() * 2);
        for (idx, label) in menus.iter().enumerate() {
            let is_open: bool = init_active == Some(idx);
            let (bg, fg): (Color, Color) = Self::item_colors(init_tok, is_open);
            let on_pick = move |_: &UiEvent| {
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
                Height(Length::Px(geometry.get_control_sm()))
                JustifyContent::Center
                AlignItems::Center
                Padding(Edges::symmetric(0.0, SPACE_MD))
                Overflow::Hidden
                Radius(item_radius)
                Background(bg)
                CursorIcon::Pointer
            };
            let text_tertiary_style: Style = style! {
                FontSize(13.0)
                FontWeight::Medium
                TextColor(fg)
                TextAlign::Center
                TextOverflow::Ellipsis
            };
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
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            Padding(Edges::all(CONTROL_INSET))
            Gap(CONTROL_INSET)
            Background(theme_palette.get_card())
            Border::new(geometry.get_border_width(), theme_palette.get_border())
            Radius(bar_radius)
            Overflow::Hidden
        };
        let root: NodeId = view! {
            row {
                style: row_quaternary_style
                role: A11yRole::Menu
            }
        };
        if !menu_nodes.is_empty() {
            ctx.append_many(root, menu_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(Option<usize>, ThemeKey)> = Cell::new((init_active, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_active: Option<usize> = active_menu.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_active, old_key): (Option<usize>, ThemeKey) =
                    prev_state.replace((next_active, tok.key()));
                if old_active == next_active && old_key == tok.key() {
                    return;
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (item_id, lbl_id)) in bound_menus.iter().enumerate() {
                            let is_open: bool = next_active == Some(idx);
                            let (bg, fg): (Color, Color) = Self::item_colors(tok, is_open);
                            if let Some(item_count) = tree.get_node_mut(*item_id) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg));
                                tree.mark_dirty(*item_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(*lbl_id) {
                                node_entry.get_mut_style().get_mut_text().set_color(fg);
                                tree.mark_dirty(*lbl_id, DIRTY_PAINT);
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

/// Declarative `#[component]` implementation for `EuvCarousel`.
#[component]
/// Inherent implementation of [`EuvCarousel`].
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
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let muted_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Muted);
        let active: Signal<usize> = self.get_active_slide();
        let Self { slides, .. } = self;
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
        let on_prev = move |_: &UiEvent| {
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
        let on_next = move |_: &UiEvent| {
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
                let on_pick_dot = move |_: &UiEvent| {
                    let _: bool = active.set_if_changed(idx);
                };
                let view_style: Style = style! {
                    Width(Length::Px(CAROUSEL_DOT_SIZE))
                    Height(Length::Px(CAROUSEL_DOT_SIZE))
                    Radius(RADIUS_PILL)
                    Background(dot_bg)
                    CursorIcon::Pointer
                };
                view! {
                    view {
                        style: view_style
                        on_click: on_pick_dot
                    }
                }
            })
            .collect();
        let mut dots_row: NodeId = NodeId::default();
        let column_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let column_secondary_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::all(SPACE_XL))
            JustifyContent::Center
            AlignItems::Center
            Background(muted_surface.get_bg())
            Border::new(geometry.get_border_width(), muted_surface.get_border())
            Radius(geometry.get_radius_lg())
            Overflow::Hidden
        };
        let text_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(14.0)
            FontWeight::SemiBold
            TextColor(muted_surface.get_fg())
            TextAlign::Center
        };
        let row_style: Style = style! {
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
        };
        let row_secondary_style: Style = style! {
            AlignItems::Center
            Gap(SPACE_SM)
        };
        let row_tertiary_style: Style = style! {
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let text_secondary_style: Style = style! {
            FontSize(12.0)
            TextColor(theme_palette.get_muted_foreground())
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
                                if let Some(item_count) = tree.get_node_mut(dot_id) {
                                    item_count.get_mut_style().get_mut_paint().set_background(
                                        Some(Self::dot_color(live_p, idx == next_idx)),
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
