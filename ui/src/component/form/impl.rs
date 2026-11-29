use super::*;

/// Fluent configuration builders for `EuvInput`.
impl EuvInput {
    /// Enables or disables password masking fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `bool` - Whether characters are masked.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn password(mut self, password: bool) -> Self {
        self.set_password(password);
        self
    }

    /// Enables or disables interaction fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `bool` - Whether editing is disabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    /// Removes outer chrome so the input embeds cleanly inside `EuvInputGroup`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `bool` - Whether borderless embedding is active.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn borderless(mut self, borderless: bool) -> Self {
        self.set_borderless(borderless);
        self
    }
}

/// Declarative `#[component]` implementation for `EuvInput`.
#[component]
/// Inherent implementation of [`EuvInput`].
impl EuvInput {
    /// Renders `EuvInput` into the ambient framework-managed `Context`.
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
        let sig: Signal<String> = self.get_value();
        let initial: String = sig.get_untracked();
        let caret: usize = initial.len();
        let password: bool = self.get_password();
        let disabled: bool = self.get_disabled();
        let borderless: bool = self.get_borderless();
        let Self { placeholder, .. } = self;
        let placeholder_owned: String = placeholder.clone();
        let a11y_label: String = placeholder_owned.clone();
        let card_surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let mut style: Style = Style::default();
        style
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_height(Length::Px(g.get_control_md()))
            .set_padding(Edges::symmetric(0.0, SPACE_MD))
            .set_overflow(Overflow::Hidden);
        style
            .get_mut_text()
            .set_color(card_surface.get_fg())
            .set_font_size(13.0);
        if borderless {
            style
                .get_mut_paint()
                .set_background(Some(COLOR_TRANSPARENT));
        } else {
            style
                .get_mut_paint()
                .set_background(Some(card_surface.get_bg()))
                .set_border(Border::new(g.get_border_width(), card_surface.get_border()))
                .set_radius(CornerRadius::all(g.get_radius_md().max(0.0)))
                .set_focus_ring(Some(Border::new(g.get_ring_width(), p.get_ring())));
        }
        let on_input_change = move |ev: &UiEvent| {
            if let UiEventKind::Change(val) = ev.get_kind() {
                let _: bool = sig.set_if_changed(val.clone());
            }
        };
        let node: NodeId = view! {
            input {
                style: style
                value: initial.clone()
                placeholder: placeholder_owned
                caret: caret
                password: password
                multiline: false
                disabled: disabled
                role: A11yRole::TextInput
                a11y_label: a11y_label.clone()
                a11y_value: initial
                a11y_disabled: disabled
                on_change: on_input_change
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: String = sig.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let theme_changed: bool = prev_key.replace(live_tok.key()) != live_tok.key();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let mut changed: bool = false;
                        if let Some(n) = tree.get_node_mut(node) {
                            if let NodeKind::Input(inp) = n.get_mut_kind()
                                && inp.get_value() != &next_val
                            {
                                let len: usize = next_val.len();
                                inp.set_value(next_val.clone());
                                inp.set_caret(len);
                                changed = true;
                            }
                            if theme_changed {
                                let live_p: ThemePalette = live_tok.get_palette();
                                let live_g: ThemeGeometry = live_tok.get_geometry();
                                let surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_text().set_color(surf.get_fg());
                                if !borderless {
                                    st.get_mut_paint()
                                        .set_background(Some(surf.get_bg()))
                                        .set_border(Border::new(
                                            live_g.get_border_width(),
                                            surf.get_border(),
                                        ))
                                        .set_focus_ring(Some(Border::new(
                                            live_g.get_ring_width(),
                                            live_p.get_ring(),
                                        )));
                                }
                                changed = true;
                            }
                            if let Some(a11y) = n.get_mut_a11y().as_mut() {
                                a11y.set_value(next_val);
                                a11y.set_disabled(disabled);
                            } else {
                                let mut next_a11y: A11yProps =
                                    A11yProps::new(A11yRole::TextInput, a11y_label.clone());
                                next_a11y.set_value(next_val);
                                next_a11y.set_disabled(disabled);
                                n.set_a11y(Some(next_a11y));
                            }
                        }
                        if changed {
                            tree.mark_dirty(node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[node]);
                tree.attach_scope(node, scope);
            },
            (),
        );
        node
    }
}

/// Fluent configuration builders for `EuvField`.
impl EuvField {
    /// Sets a validation error caption rendered beneath the field control.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source field.
    /// - `S` - Error message text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated field.
    #[must_use]
    pub fn error<S>(mut self, error: S) -> Self
    where
        S: Into<String>,
    {
        self.set_error(error.into());
        self
    }
}

/// Declarative `#[component]` implementation for `EuvField`.
#[component]
/// Inherent implementation of [`EuvField`].
impl EuvField {
    /// Renders `EuvField` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let p: ThemePalette = live_tokens_untracked(self.get_tokens()).get_palette();
        let control: NodeId = self.get_control();
        let Self { label, error, .. } = self;
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_XS
                }
                text {
                    style: {
                        font_size: 13.0
                        font_weight: FontWeight::Medium
                        color: p.get_foreground()
                    }
                    { label.clone() }
                }
                { control }
                if !error.is_empty() {
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_destructive()
                        }
                        { error.clone() }
                    }
                }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvSwitch`.
#[component]
/// Inherent implementation of [`EuvSwitch`].
impl EuvSwitch {
    /// Renders `EuvSwitch` into the ambient framework-managed `Context`.
    ///
    /// The pill track and circular thumb use `RADIUS_PILL` with a uniform `2px` inset on all four sides, and their
    /// state-dependent colors are owned by a reactive `Effect` tracking both `checked` and the live ambient theme, so
    /// toggling after a theme switch never reverts to stale colors.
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
        let checked: Signal<bool> = self.get_checked();
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let a11y_label: String = label_owned.clone();
        let init_on: bool = checked.get_untracked();
        let (init_track, init_thumb): (Color, Color) = Self::state_colors(p, init_on);
        let mut track: NodeId = NodeId::default();
        let mut thumb: NodeId = NodeId::default();
        let mut label_node: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = checked.update(|v: &mut bool| *v = !*v);
        };
        let row: NodeId = view! {
            row {
                style: {
                    align: AlignItems::Center
                    padding: Edges::symmetric(SPACE_XS, SPACE_SM)
                    radius: g.get_radius_sm()
                    gap: SPACE_SM
                    cursor: CursorIcon::Pointer
                }
                on_click: on_toggle
                row {
                    node_ref: track
                    style: {
                        width: Length::Px(SWITCH_TRACK_WIDTH)
                        height: Length::Px(SWITCH_TRACK_HEIGHT)
                        flex_shrink: 0.0
                        padding: Edges::all(SWITCH_TRACK_INSET)
                        align: AlignItems::Center
                        justify: if init_on { JustifyContent::End } else { JustifyContent::Start }
                        radius: RADIUS_PILL
                        background: init_track
                    }
                    view {
                        node_ref: thumb
                        style: {
                            width: Length::Px(SWITCH_THUMB_SIZE)
                            height: Length::Px(SWITCH_THUMB_SIZE)
                            radius: RADIUS_PILL
                            background: init_thumb
                            shadow: g.get_shadow_xs()
                        }
                    }
                }
                text {
                    node_ref: label_node
                    style: {
                        flex_grow: 1.0
                        font_size: 13.0
                        font_weight: FontWeight::Medium
                        color: p.get_foreground()
                    }
                    { label_owned }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(bool, ThemeKey)> = Cell::new((init_on, init_tok.key()));
        let a11y_fallback: String = a11y_label.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_on: bool = checked.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (prev_on, prev_key): (bool, ThemeKey) = prev_state.replace((is_on, tok.key()));
                if prev_on == is_on && prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let (track_bg, thumb_bg): (Color, Color) = Self::state_colors(live_p, is_on);
                let thumb_shadow: Shadow = tok.get_geometry().get_shadow_xs();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(track) {
                            let st: &mut Style = n.get_mut_style();
                            st.get_mut_layout().set_justify_content(if is_on {
                                JustifyContent::End
                            } else {
                                JustifyContent::Start
                            });
                            st.get_mut_paint().set_background(Some(track_bg));
                            let dirty: u16 = if prev_on == is_on {
                                DIRTY_PAINT
                            } else {
                                DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT | DIRTY_PAINT
                            };
                            tree.mark_dirty(track, dirty);
                        }
                        if let Some(n) = tree.get_node_mut(thumb) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(thumb_bg))
                                .set_shadow(Some(thumb_shadow));
                            tree.mark_dirty(thumb, DIRTY_PAINT);
                        }
                        if prev_key != tok.key()
                            && let Some(n) = tree.get_node_mut(label_node)
                        {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(live_p.get_foreground());
                            tree.mark_dirty(label_node, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(row) {
                            if let Some(a11y) = n.get_mut_a11y().as_mut() {
                                a11y.set_checked(Some(is_on));
                            } else {
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Switch, a11y_fallback.clone());
                                a11y.set_checked(Some(is_on));
                                n.set_a11y(Some(a11y));
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(n) = tree.get_node_mut(row) {
                    let mut a11y: A11yProps = A11yProps::new(A11yRole::Switch, a11y_label);
                    a11y.set_checked(Some(init_on));
                    n.set_a11y(Some(a11y));
                }
                mark_theme_owned(tree, &[track, thumb, label_node]);
                tree.attach_scope(track, scope);
            },
            (),
        );
        row
    }
}

/// State-dependent palette helpers for `EuvSwitch`.
impl EuvSwitch {
    /// Resolves `(track, thumb)` fill colors for the given checked state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the switch is on.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Track and thumb fill colors.
    #[must_use]
    pub fn state_colors(palette: ThemePalette, is_on: bool) -> (Color, Color) {
        if is_on {
            (palette.get_primary(), palette.get_primary_foreground())
        } else {
            (palette.get_switch_track_off(), palette.get_switch_thumb())
        }
    }
}

/// Declarative `#[component]` implementation for `EuvCheckbox`.
#[component]
/// Inherent implementation of [`EuvCheckbox`].
impl EuvCheckbox {
    /// Renders `EuvCheckbox` into the ambient framework-managed `Context`.
    ///
    /// The indicator box is a rounded square (`radius_sm`, never circular) whose fill, border, and check-mark colors
    /// are owned by a reactive `Effect` tracking both `checked` and the live ambient theme.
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
        let checked: Signal<bool> = self.get_checked();
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let a11y_label: String = label_owned.clone();
        let init_on: bool = checked.get_untracked();
        let init_bg: Color = Self::box_fill(p, init_on);
        let box_radius: f32 = Self::box_radius(g);
        let mut indicator: NodeId = NodeId::default();
        let mut mark: NodeId = NodeId::default();
        let mut label_node: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = checked.update(|v: &mut bool| *v = !*v);
        };
        let paint_check = move |bounds: Rect, dl: &mut DisplayList| {
            if checked.get_untracked() {
                let check_fg: Color = live_tokens_untracked(base_tokens)
                    .get_palette()
                    .surface(SurfaceRole::Primary)
                    .get_fg();
                let x0: f32 = bounds.get_x() + 1.5;
                let y0: f32 = bounds.get_y() + 6.0;
                let xm: f32 = bounds.get_x() + 4.8;
                let ym: f32 = bounds.get_y() + 9.5;
                let x1: f32 = bounds.get_x() + 10.5;
                let y1: f32 = bounds.get_y() + 2.5;
                dl.push(DrawCommand::Line {
                    from: Point::new(x0, y0),
                    to: Point::new(xm, ym),
                    color: check_fg,
                    width: 2.0,
                });
                dl.push(DrawCommand::Line {
                    from: Point::new(xm, ym),
                    to: Point::new(x1, y1),
                    color: check_fg,
                    width: 2.0,
                });
            }
        };
        let row: NodeId = view! {
            row {
                style: {
                    align: AlignItems::Center
                    padding: Edges::symmetric(SPACE_XS, SPACE_SM)
                    radius: g.get_radius_sm()
                    gap: SPACE_SM
                    cursor: CursorIcon::Pointer
                }
                on_click: on_toggle
                row {
                    node_ref: indicator
                    style: {
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        width: Length::Px(CHECKBOX_BOX_SIZE)
                        height: Length::Px(CHECKBOX_BOX_SIZE)
                        flex_shrink: 0.0
                        background: init_bg
                        border: (g.get_border_width(), p.get_primary())
                        radius: box_radius
                    }
                    canvas {
                        node_ref: mark
                        style: {
                            width: Length::Px(12.0)
                            height: Length::Px(12.0)
                        }
                        painter: paint_check
                    }
                }
                text {
                    node_ref: label_node
                    style: {
                        flex_grow: 1.0
                        font_size: 14.0
                        color: p.get_foreground()
                    }
                    { label_owned }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(bool, ThemeKey)> = Cell::new((init_on, init_tok.key()));
        let a11y_fallback: String = a11y_label.clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_on: bool = checked.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (prev_on, prev_key): (bool, ThemeKey) = prev_state.replace((is_on, tok.key()));
                if prev_on == is_on && prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let fill: Color = Self::box_fill(live_p, is_on);
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(indicator) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(fill))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_p.get_primary(),
                                ))
                                .set_radius(CornerRadius::all(Self::box_radius(live_g)));
                            tree.mark_dirty(indicator, DIRTY_PAINT);
                        }
                        tree.mark_dirty(mark, DIRTY_PAINT);
                        if prev_key != tok.key()
                            && let Some(n) = tree.get_node_mut(label_node)
                        {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(live_p.get_foreground());
                            tree.mark_dirty(label_node, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(row) {
                            if let Some(a11y) = n.get_mut_a11y().as_mut() {
                                a11y.set_checked(Some(is_on));
                            } else {
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Checkbox, a11y_fallback.clone());
                                a11y.set_checked(Some(is_on));
                                n.set_a11y(Some(a11y));
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(n) = tree.get_node_mut(row) {
                    let mut a11y: A11yProps = A11yProps::new(A11yRole::Checkbox, a11y_label);
                    a11y.set_checked(Some(init_on));
                    n.set_a11y(Some(a11y));
                }
                mark_theme_owned(tree, &[indicator, mark, label_node]);
                tree.attach_scope(indicator, scope);
            },
            (),
        );
        row
    }
}

/// State-dependent palette and geometry helpers for `EuvCheckbox`.
impl EuvCheckbox {
    /// Resolves the indicator box fill for the given checked state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the checkbox is checked.
    ///
    /// # Returns
    ///
    /// - `Color` - Indicator fill color.
    #[must_use]
    pub fn box_fill(palette: ThemePalette, is_on: bool) -> Color {
        if is_on {
            palette.get_primary()
        } else {
            palette.get_card()
        }
    }

    /// Resolves the rounded-square indicator radius, capped so the box can never read as a circular radio.
    ///
    /// # Arguments
    ///
    /// - `ThemeGeometry` - Live theme geometry.
    ///
    /// # Returns
    ///
    /// - `f32` - Corner radius in logical pixels.
    #[must_use]
    pub fn box_radius(geometry: ThemeGeometry) -> f32 {
        geometry.get_radius_sm().clamp(2.0, CHECKBOX_MAX_RADIUS)
    }
}

/// Declarative `#[component]` implementation for `EuvSegmented`.
#[component]
/// Inherent implementation of [`EuvSegmented`].
impl EuvSegmented {
    /// Renders `EuvSegmented` into the ambient framework-managed `Context`.
    ///
    /// The track uses a uniform `CONTROL_INSET` on all four sides equal to the inter-segment gap, and segment pills
    /// use the concentric radius `radius_lg - CONTROL_INSET`. Active segment paint is owned by a reactive `Effect`
    /// tracking both the selection and the live ambient theme.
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
        let segment_radius: f32 = concentric_radius(track_radius, CONTROL_INSET);
        let active_surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let inactive_surface: SurfaceColors = p.surface(SurfaceRole::Muted);
        let tab_pairs: Vec<(NodeId, NodeId)> = options
            .iter()
            .enumerate()
            .map(|(idx, opt): (usize, &String)| {
                let active: bool = init_sel == idx;
                let on_pick = move |_: &UiEvent| {
                    let _: bool = selected.set_if_changed(idx);
                };
                let mut tab_style: Style = Style::default();
                tab_style
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_height(Length::Px(g.get_control_sm()))
                    .set_justify_content(JustifyContent::Center)
                    .set_align_items(AlignItems::Center)
                    .set_padding(Edges::symmetric(0.0, SPACE_MD))
                    .set_overflow(Overflow::Hidden);
                tab_style
                    .get_mut_paint()
                    .set_radius(CornerRadius::all(segment_radius))
                    .set_cursor(CursorIcon::Pointer);
                Self::apply_segment_paint(tab_style.get_mut_paint(), init_tok, active);
                let init_fg: Color = if active {
                    active_surface.get_fg()
                } else {
                    inactive_surface.get_fg()
                };
                let mut label_id: NodeId = NodeId::default();
                let tab_id: NodeId = view! {
                    row {
                        style: tab_style
                        role: A11yRole::Tab
                        a11y_label: opt.clone()
                        on_click: on_pick
                        text {
                            node_ref: label_id
                            style: {
                                font_size: 13.0
                                font_weight: FontWeight::Medium
                                color: init_fg
                                text_align: TextAlign::Center
                                text_overflow: TextOverflow::Ellipsis
                            }
                            { opt.clone() }
                        }
                    }
                };
                (tab_id, label_id)
            })
            .collect();
        let tab_nodes: Vec<NodeId> = tab_pairs
            .iter()
            .map(|&(tab_id, _): &(NodeId, NodeId)| tab_id)
            .collect();
        let root: NodeId = view! {
            row {
                style: {
                    flex_wrap: FlexWrap::Wrap
                    width: Length::Percent(100.0)
                    padding: Edges::all(CONTROL_INSET)
                    gap: CONTROL_INSET
                    overflow: Overflow::Hidden
                    background: p.get_muted()
                    radius: track_radius
                }
                role: A11yRole::TabList
            }
        };
        if !tab_nodes.is_empty() {
            ctx.append_many(root, tab_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(1 + tab_pairs.len() * 2);
        owned_nodes.push(root);
        for &(tab_id, label_id) in tab_pairs.iter() {
            owned_nodes.push(tab_id);
            owned_nodes.push(label_id);
        }
        let init_pairs: Vec<(NodeId, NodeId)> = tab_pairs.clone();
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
                let live_p: ThemePalette = tok.get_palette();
                let live_active_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let live_inactive_surf: SurfaceColors = live_p.surface(SurfaceRole::Muted);
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if old_key != tok.key()
                            && let Some(n) = tree.get_node_mut(root)
                        {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_muted()));
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        for (idx, &(tab, label_id)) in tab_pairs.iter().enumerate() {
                            let is_active: bool = idx == next_sel;
                            if let Some(n) = tree.get_node_mut(tab) {
                                Self::apply_segment_paint(
                                    n.get_mut_style().get_mut_paint(),
                                    tok,
                                    is_active,
                                );
                                n.set_hover_style(Self::segment_hover_paint(tok, is_active));
                                tree.mark_dirty(tab, DIRTY_PAINT);
                            }
                            if let Some(ln) = tree.get_node_mut(label_id) {
                                let fg: Color = if is_active {
                                    live_active_surf.get_fg()
                                } else {
                                    live_inactive_surf.get_fg()
                                };
                                ln.get_mut_style().get_mut_text().set_color(fg);
                                tree.mark_dirty(label_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for (idx, &(tab, _)) in init_pairs.iter().enumerate() {
                    if let Some(n) = tree.get_node_mut(tab) {
                        n.set_hover_style(Self::segment_hover_paint(init_tok, idx == init_sel));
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

/// Theme-aware paint helpers for `EuvSegmented`.
impl EuvSegmented {
    /// Writes active / inactive segment fill, border, and elevation for `tokens` onto `paint`.
    ///
    /// # Arguments
    ///
    /// - `&mut PaintStyle` - Segment paint to update.
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the segment is selected.
    pub fn apply_segment_paint(paint: &mut PaintStyle, tokens: ThemeTokens, active: bool) {
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let surf: SurfaceColors = p.surface(SurfaceRole::Card);
        let _: &mut PaintStyle = paint
            .set_background(Some(if active {
                surf.get_bg()
            } else {
                COLOR_TRANSPARENT
            }))
            .set_border(Border::new(
                g.get_border_width(),
                if active {
                    surf.get_border()
                } else {
                    COLOR_TRANSPARENT
                },
            ))
            .set_shadow(if active {
                Some(g.get_shadow_xs())
            } else {
                None
            });
    }

    /// Returns the subtle hover paint applied to inactive segments (preserving the uniform `CONTROL_INSET` gap next to the active pill).
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the segment is currently active.
    ///
    /// # Returns
    ///
    /// - `Option<PaintStyle>` - Accent hover surface for inactive segments, `None` for the active segment.
    #[must_use]
    pub fn segment_hover_paint(tokens: ThemeTokens, active: bool) -> Option<PaintStyle> {
        if active {
            return None;
        }
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let segment_radius: f32 = concentric_radius(g.get_radius_lg(), CONTROL_INSET);
        let mut hover: PaintStyle = PaintStyle::default();
        hover
            .set_background(Some(p.surface(SurfaceRole::Accent).get_bg()))
            .set_radius(CornerRadius::all(segment_radius))
            .set_cursor(CursorIcon::Pointer);
        Some(hover)
    }
}
