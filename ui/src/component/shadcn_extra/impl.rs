use super::*;

/// Fluent configuration builders for `EuvAlertDialog`.
impl EuvAlertDialog {
    /// Sets the explanatory body description fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source alert dialog.
    /// - `S` - Body description string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated alert dialog.
    #[must_use]
    pub fn description<S>(mut self, description: S) -> Self
    where
        S: Into<String>,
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
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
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
        let scrim: NodeId = view! {
            portal {
                style: {
                    display: if init_open { Display::Flex } else { Display::None }
                    position: Position::Fixed
                    inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    width: Length::Percent(100.0)
                    height: Length::Percent(100.0)
                    justify: JustifyContent::Center
                    align: AlignItems::Center
                    background: p.get_overlay()
                    stop_scroll_propagation: true
                    z_index: Z_INDEX_MODAL
                }
                column {
                    node_ref: card
                    style: {
                        width: Length::Percent(92.0)
                        max_width: Length::Px(440.0)
                        padding: Edges::all(SPACE_XL)
                        gap: SPACE_MD
                        background: p.get_card()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_lg()
                        overflow: Overflow::Hidden
                        shadow: g.get_shadow_lg()
                    }
                    role: A11yRole::Dialog
                    a11y_label: title_owned.clone()
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: g.get_font_heading()
                            font_weight: FontWeight::SemiBold
                            color: p.get_card_foreground()
                        }
                        { title_owned }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            color: p.get_muted_foreground()
                        }
                        { description.as_str() }
                    }
                    row {
                        style: {
                            flex_wrap: FlexWrap::Wrap
                            width: Length::Percent(100.0)
                            justify: JustifyContent::End
                            gap: SPACE_SM
                        }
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
        ctx.on_click(scrim, move |ev: &UiEvent| {
            if ev.get_target() == scrim {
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
                                .map(|n: &SceneNode| {
                                    let hidden: bool =
                                        n.style_ref().get_layout().get_display() == Display::None;
                                    (n.style_ref().get_paint().get_opacity(), hidden)
                                })
                                .unwrap_or((0.0, true));
                            let start_scrim_op: f32 = if was_hidden { 0.0 } else { cur_scrim_op };
                            tree.cancel_subtree_transitions(scrim);
                            tree.cancel_subtree_transitions(card);
                            if let Some(n) = tree.get_node_mut(scrim) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint()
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
                                .map(|n: &SceneNode| n.style_ref().get_paint().get_opacity())
                                .unwrap_or(1.0);
                            let (cur_card_op, cur_card_ty, cur_card_scale): (f32, f32, f32) = tree
                                .get_node(card)
                                .map(|n: &SceneNode| {
                                    let paint: PaintStyle = n.style_ref().get_paint();
                                    let tr: Transform2D = paint.get_transform();
                                    (
                                        paint.get_opacity(),
                                        tr.get_translate_y(),
                                        tr.get_scale_x().max(0.05),
                                    )
                                })
                                .unwrap_or((1.0, 0.0, 1.0));
                            tree.cancel_subtree_transitions(scrim);
                            tree.cancel_subtree_transitions(card);
                            if let Some(n) = tree.get_node_mut(scrim) {
                                n.get_mut_style()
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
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
            let _: bool = open.update(|v: &mut bool| *v = !*v);
        };
        let toggle_label = move || -> String {
            if open.get() {
                COLLAPSIBLE_HIDE_LABEL.to_string()
            } else {
                COLLAPSIBLE_SHOW_LABEL.to_string()
            }
        };
        let div_h: f32 = g.get_border_width().max(1.0);
        let mut divider: NodeId = NodeId::default();
        let mut body: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                }
                row {
                    style: {
                        width: Length::Percent(100.0)
                        min_height: Length::Px(g.get_control_md())
                        padding: Edges::symmetric(SPACE_SM, SPACE_MD)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                        cursor: CursorIcon::Pointer
                    }
                    on_click: toggle_click
                    text {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_card_foreground()
                        }
                        { title.as_str() }
                    }
                    text {
                        style: {
                            flex_shrink: 0.0
                            font_size: 12.0
                            font_weight: FontWeight::Medium
                            color: p.get_muted_foreground()
                        }
                        { toggle_label }
                    }
                }
                view {
                    node_ref: divider
                    style: {
                        display: init_disp
                        width: Length::Percent(100.0)
                        height: Length::Px(div_h)
                        background: p.get_border()
                    }
                }
                column {
                    node_ref: body
                    style: {
                        display: init_disp
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_MD)
                        overflow: Overflow::Hidden
                    }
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
                        if let Some(n) = tree.get_node_mut(divider) {
                            n.get_mut_style().get_mut_layout().set_display(next_disp);
                            tree.mark_dirty(divider, dirty_l | DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(body) {
                            n.get_mut_style().get_mut_layout().set_display(next_disp);
                            tree.mark_dirty(body, dirty_l | DIRTY_PAINT);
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self;
        let init_sel: usize = selected.get_untracked();
        let track_radius: f32 = g.get_radius_lg();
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
                .set_height(Length::Px(g.get_control_sm()))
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
            let item_id: NodeId = view! {
                row {
                    style: item_style
                    role: A11yRole::Button
                    a11y_label: opt.clone()
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: {
                            font_size: 13.0
                            font_weight: if on {
                                FontWeight::SemiBold
                            } else {
                                FontWeight::Medium
                            }
                            color: fg
                            text_align: TextAlign::Center
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { opt.as_str() }
                    }
                }
            };
            item_nodes.push(item_id);
            owned_nodes.push(item_id);
            owned_nodes.push(lbl_id);
            bound_items.push((item_id, lbl_id, opt.clone()));
        }
        let root: NodeId = view! {
            row {
                style: {
                    flex_wrap: FlexWrap::Wrap
                    width: Length::Percent(100.0)
                    padding: Edges::all(CONTROL_INSET)
                    gap: CONTROL_INSET
                    background: p.get_muted()
                    border: (g.get_border_width(), p.get_border())
                    radius: track_radius
                    overflow: Overflow::Hidden
                }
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
                            if let Some(n) = tree.get_node_mut(*item_id) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border)
                                    .set_shadow(shadow);
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Button, label.clone());
                                a11y.set_checked(Some(is_on));
                                n.set_a11y(Some(a11y));
                                tree.mark_dirty(*item_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(*lbl_id) {
                                n.get_mut_style()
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
                    .map(|(i, (id, lbl)): (usize, (NodeId, &String))| (i, (id, (), lbl)))
                {
                    if let Some(n) = tree.get_node_mut(item_id) {
                        let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, label.clone());
                        a11y.set_checked(Some(idx == init_sel));
                        n.set_a11y(Some(a11y));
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
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let bw: f32 = g.get_border_width();
        if pressed {
            let surf: SurfaceColors = p.surface(SurfaceRole::Primary);
            (
                surf.get_bg(),
                surf.get_fg(),
                Border::new(bw, surf.get_border()),
                Some(g.get_shadow_xs()),
            )
        } else {
            let muted: SurfaceColors = p.surface(SurfaceRole::Muted);
            (
                COLOR_TRANSPARENT,
                muted.get_fg(),
                Border::new(bw, COLOR_TRANSPARENT),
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let value: Signal<String> = self.get_value();
        let slots: usize = self.get_length().clamp(4, 8);
        let slot_size: f32 = g.get_control_md();
        let slot_nodes: Vec<NodeId> = (0..slots)
            .map(|slot_idx: usize| {
                let on_slot_click = move |_: &UiEvent| {
                    let _: bool = value.update(|s: &mut String| {
                        let mut chars: Vec<char> = s.chars().collect();
                        while chars.len() <= slot_idx {
                            chars.push('0');
                        }
                        let next_digit: u32 = chars[slot_idx]
                            .to_digit(10)
                            .map(|d: u32| (d + 1) % 10)
                            .unwrap_or(1);
                        chars[slot_idx] = char::from_digit(next_digit, 10).unwrap_or('0');
                        chars.truncate(slots);
                        *s = chars.into_iter().collect();
                    });
                };
                let slot_text = move || -> String {
                    let cur: String = value.get();
                    cur.chars()
                        .nth(slot_idx)
                        .map(|c: char| c.to_string())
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
                    .set_background(Some(p.get_card()))
                    .set_border(Border::new(g.get_border_width(), p.get_border()))
                    .set_radius(CornerRadius::all(g.get_radius_md()))
                    .set_cursor(CursorIcon::Pointer);
                view! {
                    row {
                        style: slot_style
                        on_click: on_slot_click
                        text {
                            style: {
                                font_family: FontFamily::Monospace
                                font_size: 15.0
                                font_weight: FontWeight::SemiBold
                                color: p.get_card_foreground()
                                text_align: TextAlign::Center
                            }
                            { slot_text }
                        }
                    }
                }
            })
            .collect();
        let root: NodeId = view! {
            row {
                style: {
                    flex_wrap: FlexWrap::Wrap
                    align: AlignItems::Center
                    gap: SPACE_XS
                }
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
    /// - `S` - Placeholder prompt string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated command palette.
    #[must_use]
    pub fn placeholder<S>(mut self, placeholder: S) -> Self
    where
        S: Into<String>,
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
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
                let row: NodeId = view! {
                    row {
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(live_g.get_control_sm())
                            flex_shrink: 0.0
                            align: AlignItems::Center
                            padding: Edges::symmetric(0.0, SPACE_MD)
                            radius: item_radius
                            overflow: Overflow::Hidden
                            background: row_bg
                            cursor: CursorIcon::Pointer
                        }
                        on_click: on_pick
                        text {
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 13.0
                                font_weight: if is_sel {
                                    FontWeight::SemiBold
                                } else {
                                    FontWeight::Normal
                                }
                                color: row_fg
                                text_overflow: TextOverflow::Ellipsis
                            }
                            { item.as_str() }
                        }
                    }
                };
                nodes.push(row);
            }
            if nodes.is_empty() {
                nodes.push(view! {
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            padding: Edges::all(SPACE_SM)
                            font_size: 12.0
                            color: live_p.get_muted_foreground()
                        }
                        { COMMAND_EMPTY_LABEL }
                    }
                });
            }
            nodes
        };
        let mut cmd_root_style: Style = Style::default().column();
        cmd_root_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(1.0)
            .set_min_height(Length::Px(0.0))
            .set_overflow(Overflow::Hidden);
        if is_frameless {
            cmd_root_style
                .get_mut_layout()
                .set_padding(Edges::all(0.0))
                .set_row_gap(SPACE_SM)
                .set_column_gap(SPACE_SM);
            cmd_root_style
                .get_mut_paint()
                .set_background(None)
                .set_border(Border::new(0.0, COLOR_TRANSPARENT))
                .set_radius(CornerRadius::all(0.0))
                .set_shadow(None);
        } else {
            cmd_root_style
                .get_mut_layout()
                .set_padding(Edges::all(CONTROL_INSET))
                .set_row_gap(CONTROL_INSET)
                .set_column_gap(CONTROL_INSET);
            cmd_root_style
                .get_mut_paint()
                .set_background(Some(p.get_card()))
                .set_border(Border::new(g.get_border_width(), p.get_border()))
                .set_radius(CornerRadius::all(g.get_radius_lg()))
                .set_shadow(Some(g.get_shadow_md()));
        }
        view! {
            column {
                style: cmd_root_style
                EuvInput {
                    value: query
                    placeholder: resolved_ph
                    tokens: init_tok
                }
                scroll {
                    style: {
                        width: Length::Percent(100.0)
                        flex_shrink: 1.0
                        min_height: Length::Px(0.0)
                        max_height: Length::Px(COMMAND_LIST_MAX_HEIGHT)
                        gap: CONTROL_INSET
                        stop_scroll_propagation: true
                    }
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
    /// - `S` - Preview description string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hover card.
    #[must_use]
    pub fn description<S>(mut self, description: S) -> Self
    where
        S: Into<String>,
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
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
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
                let _: bool = open.update(|v: &mut bool| *v = !*v);
            }
        };
        let mut popup: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: {
                    align: AlignItems::Start
                    gap: SPACE_XS
                }
                on_pointer_enter: on_enter
                on_pointer_leave: on_leave
                EuvButton {
                    label: trigger_label.clone()
                    tokens: tokens
                    link()
                    sm()
                    on_click: on_btn_click
                }
                column {
                    node_ref: popup
                    style: {
                        display: if init_open { Display::Flex } else { Display::None }
                        width: Length::Percent(100.0)
                        max_width: Length::Px(320.0)
                        padding: Edges::all(SPACE_MD)
                        gap: SPACE_XS
                        background: p.get_card()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_lg()
                        overflow: Overflow::Hidden
                        shadow: g.get_shadow_lg()
                        z_index: Z_INDEX_FLOATING
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_card_foreground()
                        }
                        { title.as_str() }
                    }
                    if !description.is_empty() {
                        text {
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 12.0
                                color: p.get_muted_foreground()
                            }
                            { description.as_str() }
                        }
                    }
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
                if is_open {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty, was_hidden): (f32, f32, bool) = tree
                                .get_node(popup)
                                .map(|n: &SceneNode| {
                                    let hidden: bool =
                                        n.style_ref().get_layout().get_display() == Display::None;
                                    let paint: PaintStyle = n.style_ref().get_paint();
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
                            if let Some(n) = tree.get_node_mut(popup) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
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
                                .map(|n: &SceneNode| {
                                    let paint: PaintStyle = n.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(popup);
                            if let Some(n) = tree.get_node_mut(popup) {
                                n.get_mut_style()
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let selected_day: Signal<u32> = self.get_selected_day();
        let total_days: u32 = self.get_days_in_month().clamp(28, 31);
        let Self { month_label, .. } = self;
        let init_day: u32 = selected_day.get_untracked();
        let border_w: f32 = g.get_border_width();
        let cell_h: f32 = g.get_control_sm();
        let cell_radius: f32 = g.get_radius_md();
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
            let cell_id: NodeId = view! {
                row {
                    style: cell_style
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 12.0
                            font_weight: if is_sel {
                                FontWeight::SemiBold
                            } else {
                                FontWeight::Medium
                            }
                            color: fg
                            text_align: TextAlign::Center
                            text_overflow: TextOverflow::Clip
                        }
                        { day.to_string() }
                    }
                }
            };
            day_nodes.push(cell_id);
            owned_nodes.push(cell_id);
            owned_nodes.push(lbl_id);
            bound_days.push((cell_id, lbl_id));
        }
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::all(SPACE_MD)
                    gap: SPACE_SM
                    background: p.get_card()
                    border: (border_w, p.get_border())
                    radius: g.get_radius_lg()
                    overflow: Overflow::Hidden
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 14.0
                        font_weight: FontWeight::SemiBold
                        color: p.get_card_foreground()
                        text_align: TextAlign::Center
                    }
                    { month_label.as_str() }
                }
                grid {
                    style: {
                        columns: 7
                        width: Length::Percent(100.0)
                        gap: 2.0
                    }
                    for wd in CALENDAR_WEEKDAYS.iter().copied() {
                        row {
                            style: {
                                justify: JustifyContent::Center
                                align: AlignItems::Center
                                padding: Edges::symmetric(2.0, 0.0)
                            }
                            text {
                                style: {
                                    font_size: 11.0
                                    font_weight: FontWeight::Medium
                                    color: p.get_muted_foreground()
                                    text_align: TextAlign::Center
                                }
                                { wd }
                            }
                        }
                    }
                }
                grid {
                    node_ref: days_grid
                    style: {
                        columns: 7
                        width: Length::Percent(100.0)
                        gap: 2.0
                    }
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
                            if let Some(n) = tree.get_node_mut(*cell_id) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border);
                                tree.mark_dirty(*cell_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(*lbl_id) {
                                n.get_mut_style()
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
        let p: ThemePalette = tokens.get_palette();
        let bw: f32 = tokens.get_geometry().get_border_width();
        if selected {
            let surf: SurfaceColors = p.surface(SurfaceRole::Primary);
            (
                surf.get_bg(),
                surf.get_fg(),
                Border::new(bw, surf.get_border()),
            )
        } else {
            let card: SurfaceColors = p.surface(SurfaceRole::Card);
            (
                COLOR_TRANSPARENT,
                card.get_fg(),
                Border::new(bw, COLOR_TRANSPARENT),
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let ratio: f32 = if self.get_ratio() > 0.0 && self.get_ratio().is_finite() {
            self.get_ratio()
        } else {
            16.0 / 9.0
        };
        let child: NodeId = self.get_child();
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    aspect_ratio: ratio
                    justify: JustifyContent::Center
                    align: AlignItems::Center
                    background: p.get_muted()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                }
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let active_menu: Signal<Option<usize>> = self.get_active_menu();
        let Self { menus, .. } = self;
        let init_active: Option<usize> = active_menu.get_untracked();
        let bar_radius: f32 = g.get_radius_lg();
        let item_radius: f32 = concentric_radius(bar_radius, CONTROL_INSET);
        let mut menu_nodes: Vec<NodeId> = Vec::with_capacity(menus.len());
        let mut bound_menus: Vec<(NodeId, NodeId)> = Vec::with_capacity(menus.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(menus.len() * 2);
        for (idx, label) in menus.iter().enumerate() {
            let is_open: bool = init_active == Some(idx);
            let (bg, fg): (Color, Color) = Self::item_colors(init_tok, is_open);
            let on_pick = move |_: &UiEvent| {
                let _: bool = active_menu.update(|cur: &mut Option<usize>| {
                    *cur = if *cur == Some(idx) { None } else { Some(idx) };
                });
            };
            let mut lbl_id: NodeId = NodeId::default();
            let item_id: NodeId = view! {
                row {
                    style: {
                        height: Length::Px(g.get_control_sm())
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        padding: Edges::symmetric(0.0, SPACE_MD)
                        overflow: Overflow::Hidden
                        radius: item_radius
                        background: bg
                        cursor: CursorIcon::Pointer
                    }
                    role: A11yRole::MenuItem
                    a11y_label: label.clone()
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: {
                            font_size: 13.0
                            font_weight: FontWeight::Medium
                            color: fg
                            text_align: TextAlign::Center
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { label.as_str() }
                    }
                }
            };
            menu_nodes.push(item_id);
            owned_nodes.push(item_id);
            owned_nodes.push(lbl_id);
            bound_menus.push((item_id, lbl_id));
        }
        let root: NodeId = view! {
            row {
                style: {
                    flex_wrap: FlexWrap::Wrap
                    width: Length::Percent(100.0)
                    padding: Edges::all(CONTROL_INSET)
                    gap: CONTROL_INSET
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: bar_radius
                    overflow: Overflow::Hidden
                }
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
                            if let Some(n) = tree.get_node_mut(*item_id) {
                                n.get_mut_style().get_mut_paint().set_background(Some(bg));
                                tree.mark_dirty(*item_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(*lbl_id) {
                                n.get_mut_style().get_mut_text().set_color(fg);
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
        let p: ThemePalette = tokens.get_palette();
        if active {
            let accent: SurfaceColors = p.surface(SurfaceRole::Accent);
            (accent.get_bg(), accent.get_fg())
        } else {
            let card: SurfaceColors = p.surface(SurfaceRole::Card);
            (COLOR_TRANSPARENT, card.get_fg())
        }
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let muted_surface: SurfaceColors = p.surface(SurfaceRole::Muted);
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
                let _: bool = active.update(|v: &mut usize| {
                    *v = if *v == 0 { total - 1 } else { *v - 1 };
                });
            }
        };
        let on_next = move |_: &UiEvent| {
            if total > 0 {
                let _: bool = active.update(|v: &mut usize| *v = (*v + 1) % total);
            }
        };
        let dot_nodes: Vec<NodeId> = (0..total)
            .map(|idx: usize| {
                let is_cur: bool = idx == init_active;
                let dot_bg: Color = Self::dot_color(p, is_cur);
                let on_pick_dot = move |_: &UiEvent| {
                    let _: bool = active.set_if_changed(idx);
                };
                view! {
                    view {
                        style: {
                            width: Length::Px(CAROUSEL_DOT_SIZE)
                            height: Length::Px(CAROUSEL_DOT_SIZE)
                            radius: RADIUS_PILL
                            background: dot_bg
                            cursor: CursorIcon::Pointer
                        }
                        on_click: on_pick_dot
                    }
                }
            })
            .collect();
        let mut dots_row: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(SPACE_XL)
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        background: muted_surface.get_bg()
                        border: (g.get_border_width(), muted_surface.get_border())
                        radius: g.get_radius_lg()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 14.0
                            font_weight: FontWeight::SemiBold
                            color: muted_surface.get_fg()
                            text_align: TextAlign::Center
                        }
                        { slide_label }
                    }
                }
                row {
                    style: {
                        flex_wrap: FlexWrap::Wrap
                        width: Length::Percent(100.0)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                    }
                    EuvButton {
                        label: PAGE_PREV_LABEL.to_string()
                        tokens: init_tok
                        outline()
                        sm()
                        on_click: on_prev
                    }
                    row {
                        style: {
                            align: AlignItems::Center
                            gap: SPACE_SM
                        }
                        row {
                            node_ref: dots_row
                            style: {
                                align: AlignItems::Center
                                gap: SPACE_XS
                            }
                        }
                        text {
                            style: {
                                font_size: 12.0
                                color: p.get_muted_foreground()
                            }
                            { slide_counter }
                        }
                    }
                    EuvButton {
                        label: PAGE_NEXT_LABEL.to_string()
                        tokens: init_tok
                        outline()
                        sm()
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
                                if let Some(n) = tree.get_node_mut(dot_id) {
                                    n.get_mut_style().get_mut_paint().set_background(Some(
                                        Self::dot_color(live_p, idx == next_idx),
                                    ));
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
