use super::*;

/// Declarative `#[component]` implementation for `EuvLabel`.
#[component]
/// Inherent implementation of [`EuvLabel`].
impl EuvLabel {
    /// Renders `EuvLabel` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tok.get_palette();
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let required: bool = self.get_required();
        let Self { text, .. } = self;
        let row_nineteenth_style: Style = style! {
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let text_tenth_style: Style = style! {
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FontSize(13.0)
            FontWeight::Medium
            TextColor(bg_surface.get_fg())
        };
        let text_eleventh_style: Style = style! {
            FlexShrink(0.0)
            FontSize(13.0)
            FontWeight::Bold
            TextColor(theme_palette.get_destructive())
        };
        view! {
            row {
                style: row_nineteenth_style
                text {
                    style: text_tenth_style
                    { text.clone() }
                }
                if required {
                    text {
                        style: text_eleventh_style
                        { STAR_FILLED }
                    }
                }
            }
        }
    }
}

/// Builder methods for `EuvForm`.
impl EuvForm {
    /// Appends a mounted field node to the form.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source form.
    /// - `NodeId` - Field node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated form.
    #[must_use]
    pub fn field(mut self, node: NodeId) -> Self {
        self.get_mut_fields().push(node);
        self
    }
}

/// Declarative `#[component]` implementation for `EuvForm`.
#[component]
/// Inherent implementation of [`EuvForm`].
impl EuvForm {
    /// Renders `EuvForm` into the ambient framework-managed `Context`.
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
        let Self { fields, .. } = self;
        let column_eighth_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_MD)
        };
        let root: NodeId = view! {
            column {
                style: column_eighth_style
            }
        };
        if !fields.is_empty() {
            ctx.append_many(root, fields.as_slice());
        }
        root
    }
}

/// Declarative `#[component]` implementation for `EuvTextarea`.
#[component]
/// Inherent implementation of [`EuvTextarea`].
impl EuvTextarea {
    /// Renders `EuvTextarea` into the ambient framework-managed `Context`.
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
        let tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = tok.get_palette();
        let geometry: ThemeGeometry = tok.get_geometry();
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let sig: Signal<String> = self.get_value();
        let initial: String = sig.get_untracked();
        let caret: usize = initial.len();
        let Self { placeholder, .. } = self;
        let placeholder_owned: String = placeholder.clone();
        let a11y_label: String = placeholder_owned.clone();
        let on_change_cb = move |ui_event: &UiEvent| {
            if let UiEventKind::Change(val) = ui_event.get_kind() {
                let _: bool = sig.set_if_changed(val.clone());
            }
        };
        let input_st: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(96.0))
            Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Background(card_surface.get_bg())
            Border::new(geometry.get_border_width(), card_surface.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
            TextColor(card_surface.get_fg())
            FontSize(geometry.get_font_body())
            LineHeight(1.45)
        }
        .with_overrides(self.get_style());
        let node: NodeId = view! {
            input {
                value: initial.clone()
                placeholder: placeholder_owned
                caret: caret
                multiline: true
                style: input_st
                role: A11yRole::TextInput
                a11y_label: a11y_label.clone()
                a11y_value: initial
                on_change: on_change_cb
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_key: Cell<ThemeKey> = Cell::new(tok.key());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: String = sig.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let theme_changed: bool = prev_key.replace(live_tok.key()) != live_tok.key();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let mut changed: bool = false;
                        if let Some(item_count) = tree.get_node_mut(node) {
                            if let NodeKind::Input(input_state) = item_count.get_mut_kind()
                                && input_state.get_value() != &next_val
                            {
                                let len: usize = next_val.len();
                                let _: &mut InputNodeState =
                                    input_state.set_value(next_val.clone());
                                let _: &mut InputNodeState = input_state.set_caret(len);
                                changed = true;
                            }
                            if theme_changed {
                                let live_palette: ThemePalette = live_tok.get_palette();
                                let live_geo: ThemeGeometry = live_tok.get_geometry();
                                let surf: SurfaceColors = live_palette.surface(SurfaceRole::Card);
                                let computed_style: &mut Style = item_count.get_mut_style();
                                let _: &mut TextStyle =
                                    computed_style.get_mut_text().set_color(surf.get_fg());
                                let _: &mut PaintStyle = computed_style
                                    .get_mut_paint()
                                    .set_background(Some(surf.get_bg()))
                                    .set_border(Border::new(
                                        live_geo.get_border_width(),
                                        surf.get_border(),
                                    ));
                                changed = true;
                            }
                            if let Some(a11y) = item_count.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val);
                            } else {
                                let mut next_a11y: A11yProps =
                                    A11yProps::new(A11yRole::TextInput, a11y_label.clone());
                                let _: &mut A11yProps = next_a11y.set_value(next_val);
                                let _: &mut SceneNode = item_count.set_a11y(Some(next_a11y));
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

/// Fluent range and step builders for `EuvNumberInput`.
impl EuvNumberInput {
    /// Configures inclusive `[min, max]` clamp bounds fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source number input.
    /// - `i64` - Inclusive minimum value.
    /// - `i64` - Inclusive maximum value.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated number input.
    #[must_use]
    pub fn range(mut self, min: i64, max: i64) -> Self {
        self.set_min(Some(min));
        self.set_max(Some(max));
        self
    }

    /// Configures the increment/decrement step size fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source number input.
    /// - `i64` - Positive step delta.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated number input.
    #[must_use]
    pub fn step(mut self, step: i64) -> Self {
        self.set_step(step.max(1));
        self
    }
}

/// Declarative `#[component]` implementation for `EuvNumberInput`.
#[component]
/// Inherent implementation of [`EuvNumberInput`].
impl EuvNumberInput {
    /// Renders `EuvNumberInput` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let sig: Signal<i64> = self.get_value();
        let step_v: i64 = if self.get_step() > 0 {
            self.get_step()
        } else {
            1
        };
        let Self { min, max, .. } = self;
        let raw_min: i64 = min.unwrap_or(i64::MIN / 2);
        let raw_max: i64 = max.unwrap_or(i64::MAX / 2);
        let (min_v, max_v): (i64, i64) = if raw_min <= raw_max {
            (raw_min, raw_max)
        } else {
            (raw_max, raw_min)
        };
        let on_dec = move |_: &UiEvent| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let item_val: &mut i64 = &mut updated_value;
                        *item_val = item_val.saturating_sub(step_v).clamp(min_v, max_v)
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_inc = move |_: &UiEvent| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let tex_v: &mut i64 = &mut updated_value;
                        *tex_v = tex_v.saturating_add(step_v).clamp(min_v, max_v);
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let value_text = move || -> String { sig.get().to_string() };
        let row_seventeenth_style: Style = style! {
            AlignItems::Center
            Gap(SPACE_SM)
        };
        let row_eighteenth_style: Style = style! {
            Width(Length::Px(72.0))
            Height(Length::Px(geometry.get_control_sm()))
            JustifyContent::Center
            AlignItems::Center
            Background(card_surface.get_bg())
            Border::new(geometry.get_border_width(), card_surface.get_border())
            Radius(geometry.get_radius_sm())
            Overflow::Hidden
        };
        let text_ninth_style: Style = style! {
            FontSize(14.0)
            FontWeight::Medium
            TextColor(card_surface.get_fg())
            TextAlign::Center
        };
        view! {
            row {
                style: row_seventeenth_style
                EuvButton {
                    label: STEP_MINUS.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_dec
                }
                row {
                    style: row_eighteenth_style
                    text {
                        style: text_ninth_style
                        { value_text }
                    }
                }
                EuvButton {
                    label: STEP_PLUS.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_inc
                }
            }
        }
    }
}

/// State-dependent palette helpers for `EuvRadioGroup`.
impl EuvRadioGroup {
    /// Resolves `(ring_bg, ring_border, dot_bg)` colors for the given active radio state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this radio option is selected.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color)` - Ring background, ring border, and center dot fill colors.
    #[must_use]
    pub fn state_colors(palette: ThemePalette, active: bool) -> (Color, Color, Color) {
        if active {
            let color_value: SurfaceColors = palette.surface(SurfaceRole::Primary);
            (
                color_value.get_bg(),
                color_value.get_border(),
                color_value.get_fg(),
            )
        } else {
            let tint_color: SurfaceColors = palette.surface(SurfaceRole::Card);
            (tint_color.get_bg(), palette.get_border(), COLOR_TRANSPARENT)
        }
    }
}

/// Declarative `#[component]` implementation for `EuvRadioGroup`.
#[component]
/// Inherent implementation of [`EuvRadioGroup`].
impl EuvRadioGroup {
    /// Renders `EuvRadioGroup` into the ambient framework-managed `Context`.
    ///
    /// Both the outer radio ring and inner selection dot use `RADIUS_PILL`, and their state-dependent colors are
    /// owned by a reactive `Effect` tracking both `selected` and the live ambient theme.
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
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self;
        let init_sel: usize = selected.get_untracked();
        let mut ring_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut dot_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let option_labels: Vec<String> = options.clone();
        for (idx, opt) in options.iter().enumerate() {
            let active: bool = init_sel == idx;
            let (ring_bg, ring_border, dot_bg): (Color, Color, Color) =
                Self::state_colors(theme_palette, active);
            let mut ring: NodeId = NodeId::default();
            let mut dot: NodeId = NodeId::default();
            let on_pick = move |_: &UiEvent| {
                let _: bool = selected.set_if_changed(idx);
            };
            let row_fifteenth_style: Style = style! {
                AlignItems::Center
                Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Radius(geometry.get_radius_sm())
                Gap(SPACE_SM)
                CursorIcon::Pointer
            };
            let row_sixteenth_style: Style = style! {
                Width(Length::Px(RADIO_RING_SIZE))
                Height(Length::Px(RADIO_RING_SIZE))
                FlexShrink(0.0)
                JustifyContent::Center
                AlignItems::Center
                Radius(RADIUS_PILL)
                Overflow::Hidden
                Border::new(RADIO_RING_BORDER_WIDTH, ring_border)
                Background(ring_bg)
            };
            let view_tertiary_style: Style = style! {
                Width(Length::Px(RADIO_DOT_SIZE))
                Height(Length::Px(RADIO_DOT_SIZE))
                Radius(RADIUS_PILL)
                Background(dot_bg)
            };
            let text_eighth_style: Style = style! {
                FlexGrow(1.0)
                FlexShrink(1.0)
                MinWidth(Length::Px(0.0))
                FontSize(14.0)
                TextColor(bg_surface.get_fg())
            };
            let item: NodeId = view! {
                row {
                    style: row_fifteenth_style
                    on_click: on_pick
                    row {
                        node_ref: ring
                        style: row_sixteenth_style
                        view {
                            node_ref: dot
                            style: view_tertiary_style
                        }
                    }
                    text {
                        style: text_eighth_style
                        { opt.clone() }
                    }
                }
            };
            ring_nodes.push(ring);
            dot_nodes.push(dot);
            row_nodes.push(item);
        }
        let column_seventh_style: Style = style! {
            Gap(SPACE_SM)
        };
        let root: NodeId = view! {
            column {
                style: column_seventh_style
            }
        };
        if !row_nodes.is_empty() {
            ctx.append_many(root, row_nodes.as_slice());
        }
        let mut owned_nodes: Vec<NodeId> =
            Vec::with_capacity(row_nodes.len() + ring_nodes.len() + dot_nodes.len());
        owned_nodes.extend(row_nodes.iter().copied());
        owned_nodes.extend(ring_nodes.iter().copied());
        owned_nodes.extend(dot_nodes.iter().copied());
        let init_rows: Vec<NodeId> = row_nodes.clone();
        let init_labels: Vec<String> = option_labels.clone();
        let init_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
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
                let live_p: ThemePalette = tok.get_palette();
                let theme_changed: bool = old_key != tok.key();
                let live_hover_bg: Color = live_p
                    .interaction_colors(InteractionRole::GhostSurface, false, true, false)
                    .get_bg();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (&ring_id, &dot_id)) in
                            ring_nodes.iter().zip(dot_nodes.iter()).enumerate()
                        {
                            let is_active: bool = idx == next_sel;
                            let (ring_bg, ring_border, dot_bg): (Color, Color, Color) =
                                Self::state_colors(live_p, is_active);
                            if let Some(item_count) = tree.get_node_mut(ring_id) {
                                let _: &mut PaintStyle = item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(ring_bg))
                                    .set_border(Border::new(RADIO_RING_BORDER_WIDTH, ring_border));
                                tree.mark_dirty(ring_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(dot_id) {
                                let _: &mut PaintStyle = node_entry
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_bg));
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                            if let Some(&row_id) = row_nodes.get(idx)
                                && let Some(normal_vec) = tree.get_node_mut(row_id)
                            {
                                if theme_changed {
                                    let mut hover_paint: PaintStyle =
                                        normal_vec.style_ref().get_paint();
                                    let _: &mut PaintStyle =
                                        hover_paint.set_background(Some(live_hover_bg));
                                    let _: &mut SceneNode =
                                        normal_vec.set_hover_style(Some(hover_paint));
                                }
                                if let Some(a11y) = normal_vec.get_mut_a11y().as_mut() {
                                    let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                                } else if let Some(label_text) = option_labels.get(idx) {
                                    let mut a11y: A11yProps =
                                        A11yProps::new(A11yRole::Checkbox, label_text.clone());
                                    let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                                    let _: &mut SceneNode = normal_vec.set_a11y(Some(a11y));
                                }
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for (idx, &row_id) in init_rows.iter().enumerate() {
                    if let Some(total_len) = tree.get_node_mut(row_id) {
                        let mut hover_paint: PaintStyle = total_len.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_paint.set_background(Some(init_hover_bg));
                        let _: &mut SceneNode = total_len.set_hover_style(Some(hover_paint));
                        if let Some(caption_label) = init_labels.get(idx) {
                            let mut a11y: A11yProps =
                                A11yProps::new(A11yRole::Checkbox, caption_label.clone());
                            let _: &mut A11yProps = a11y.set_checked(Some(idx == init_sel));
                            let _: &mut SceneNode = total_len.set_a11y(Some(a11y));
                        }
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

/// Palette helpers for `EuvSlider`.
impl EuvSlider {
    /// Resolves `(track_color, fill_color, thumb_fill, thumb_ring)` colors from `palette` with guaranteed thumb
    /// ring-to-center contrast across all 34 themes (including Monochrome).
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color, Color)` - Track, fill, thumb center fill, and thumb ring colors.
    #[must_use]
    pub fn palette_colors(palette: ThemePalette) -> (Color, Color, Color, Color) {
        let track_color: Color = palette.get_switch_track_off();
        let primary_surface: SurfaceColors = palette.surface(SurfaceRole::Primary);
        let fill_color: Color = primary_surface.get_bg();
        let thumb_ring: Color = primary_surface.get_bg();
        let thumb_fill: Color = primary_surface.get_fg();
        (track_color, fill_color, thumb_fill, thumb_ring)
    }
}

/// Declarative `#[component]` implementation for `EuvSlider`.
#[component]
/// Inherent implementation of [`EuvSlider`].
impl EuvSlider {
    /// Renders `EuvSlider` into the ambient framework-managed `Context`.
    ///
    /// Reads live theme tokens inside the canvas painter, draws crisp pill end caps with zero track-under-fill
    /// overlap or AA fringe (including 1-2% fill), and renders a circular `RADIUS_PILL` thumb with a contrast-safe
    /// ring across all 34 themes.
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
        let value: Signal<f32> = self.get_value();
        let min_v: f32 = self.get_min();
        let max_v: f32 = self.get_max();
        let span: f32 = (max_v - min_v).max(0.001);
        let init_val: f32 = value.get_untracked();
        let mut track: NodeId = NodeId::default();
        let paint_slider = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            let (track_color, fill_color, thumb_fill, thumb_ring): (Color, Color, Color, Color) =
                Self::palette_colors(live_p);
            let pct: f32 = ((value.get_untracked() - min_v) / span).clamp(0.0, 1.0);
            let track_h: f32 = SLIDER_TRACK_HEIGHT;
            let track_y: f32 = bounds.get_y() + (bounds.get_height() - track_h) * 0.5;
            let pad_x: f32 = SLIDER_THUMB_RADIUS;
            let track_w: f32 = (bounds.get_width() - pad_x * 2.0).max(8.0);
            let track_x: f32 = bounds.get_x() + pad_x;
            let track_rect: Rect = Rect::new(track_x, track_y, track_w, track_h);
            let pill_radius: CornerRadius = CornerRadius::all(RADIUS_PILL);
            let fill_w: f32 = (track_w * pct).clamp(0.0, track_w);
            let thumb_cx: f32 = track_x + fill_w;
            let thumb_cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            if pct <= SLIDER_PCT_EPS {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: track_rect,
                    color: track_color,
                    radius: pill_radius,
                    border: Border::default(),
                });
            } else if pct >= 1.0 - SLIDER_PCT_EPS {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: track_rect,
                    color: fill_color,
                    radius: pill_radius,
                    border: Border::default(),
                });
            } else {
                let split_x: f32 = thumb_cx.clamp(track_x, track_rect.right());
                let left_w: f32 = (split_x - track_x).max(0.0);
                let right_w: f32 = (track_rect.right() - split_x).max(0.0);
                display_list.push(DrawCommand::PushRoundedClip {
                    rect: track_rect,
                    radius: pill_radius,
                });
                if left_w > 0.0 {
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(track_x, track_y, left_w, track_h),
                        color: fill_color,
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
                if right_w > 0.0 {
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(split_x, track_y, right_w, track_h),
                        color: track_color,
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
                display_list.push(DrawCommand::PopClip);
            }
            let thumb_d: f32 = SLIDER_THUMB_RADIUS * 2.0;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    thumb_cx - SLIDER_THUMB_RADIUS,
                    thumb_cy - SLIDER_THUMB_RADIUS,
                    thumb_d,
                    thumb_d,
                ),
                color: thumb_fill,
                radius: pill_radius,
                border: Border::new(SLIDER_THUMB_RING_WIDTH, thumb_ring),
            });
        };
        let value_text = move || -> String { format!("{:.1}", value.get()) };
        let row_thirteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(40.0))
            AlignItems::Center
            Gap(SPACE_SM)
            StopEventPropagation(true)
        };
        let canvas_tertiary_style: Style = style! {
            FlexGrow(1.0)
            Height(Length::Px(40.0))
            StopEventPropagation(true)
            CursorIcon::Pointer
        };
        let row_fourteenth_style: Style = style! {
            Width(Length::Px(40.0))
            JustifyContent::End
            AlignItems::Center
        };
        let text_seventh_style: Style = style! {
            FontSize(12.0)
            FontWeight::Medium
            TextColor(theme_palette.get_muted_foreground())
        };
        let row: NodeId = view! {
            row {
                style: row_thirteenth_style
                canvas {
                    node_ref: track
                    style: canvas_tertiary_style
                    painter: paint_slider
                }
                row {
                    style: row_fourteenth_style
                    text {
                        style: text_seventh_style
                        { value_text }
                    }
                }
            }
        };
        let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let scene_down: SceneHandle = ctx.get_scene().clone();
        let drag_down: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_down(track, move |ui_event: &UiEvent| {
            drag_down.set(true);
            if let UiEventKind::PointerDown(pos) = ui_event.get_kind()
                && let Some(bounds) = scene_down.node_screen_bounds(track)
            {
                let pad_x: f32 = SLIDER_THUMB_RADIUS;
                let track_w: f32 = (bounds.get_width() - pad_x * 2.0).max(1.0);
                let frac: f32 =
                    ((pos.get_x() - (bounds.get_x() + pad_x)) / track_w).clamp(0.0, 1.0);
                let next: f32 = (min_v + frac * span).clamp(min_v, max_v);
                let _: bool = value.set_if_changed(next);
            }
        });
        let scene_move: SceneHandle = ctx.get_scene().clone();
        let drag_move: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_move(track, move |interaction_event: &UiEvent| {
            if !drag_move.get() {
                return;
            }
            if let UiEventKind::PointerMove(pos) = interaction_event.get_kind()
                && let Some(bounds) = scene_move.node_screen_bounds(track)
            {
                let pad_x: f32 = SLIDER_THUMB_RADIUS;
                let track_w: f32 = (bounds.get_width() - pad_x * 2.0).max(1.0);
                let frac: f32 =
                    ((pos.get_x() - (bounds.get_x() + pad_x)) / track_w).clamp(0.0, 1.0);
                let next: f32 = (min_v + frac * span).clamp(min_v, max_v);
                let _: bool = value.set_if_changed(next);
            }
        });
        let drag_up: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_up(track, move |_: &UiEvent| {
            drag_up.set(false);
        });
        let drag_cancel: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_cancel(track, move |_: &UiEvent| {
            drag_cancel.set(false);
        });
        let drag_state: Rc<Cell<bool>> = dragging.clone();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let scene_watch: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(f32, ThemeKey)> = Cell::new((init_val, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    drag_state.set(false);
                }
            });
            Effect::new(move || {
                let next_val: f32 = value.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_val, old_key): (f32, ThemeKey) = prev_state.replace((next_val, tok.key()));
                if old_val.to_bits() == next_val.to_bits() && old_key == tok.key() {
                    return;
                }
                scene_watch.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(track)
                            && let Some(a11y) = item_count.get_mut_a11y().as_mut()
                        {
                            let _: &mut A11yProps = a11y.set_value(format!("{next_val:.1}"));
                        }
                        tree.mark_dirty(track, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node_entry) = tree.get_node_mut(track) {
                    let mut a11y: A11yProps =
                        A11yProps::new(A11yRole::Slider, SLIDER_A11Y_LABEL.to_string());
                    let _: &mut A11yProps = a11y.set_value(format!("{init_val:.1}"));
                    let _: &mut SceneNode = node_entry.set_a11y(Some(a11y));
                }
                mark_theme_owned(tree, &[track]);
                tree.attach_scope(track, scope);
            },
            (),
        );
        row
    }
}

/// State-dependent palette helpers for `EuvSelect`.
impl EuvSelect {
    /// Resolves contrast-safe `(row_bg, text_fg)` colors for a dropdown option row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the option is currently selected.
    /// - `bool` - Whether the pointer hovers this option.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Option row background and paired foreground text color.
    #[must_use]
    pub fn option_colors(palette: ThemePalette, selected: bool, hovered: bool) -> (Color, Color) {
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::OptionItem, selected, hovered, false);
        (surface.get_bg(), surface.get_fg())
    }
}

/// Declarative `#[component]` implementation for `EuvSelect`.
#[component]
/// Inherent implementation of [`EuvSelect`].
impl EuvSelect {
    /// Renders `EuvSelect` into the ambient framework-managed `Context`.
    ///
    /// Trigger and popup menu align 1:1 in width; the menu obeys Equal-Inset + Equal-Gap (`CONTROL_INSET`) with
    /// concentric item radii, live-token chevron painting, owned selected/hovered option surfaces, and symmetric
    /// animated open/close transitions.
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
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let selected: Signal<usize> = self.get_selected();
        let open: Signal<bool> = self.get_open();
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let Self { options, .. } = self;
        let opts_for_label: Rc<[String]> = Rc::from(options.as_slice());
        let init_sel: usize = selected.get_untracked();
        let init_open: bool = open.get_untracked();
        let menu_radius: f32 = geometry.get_radius_lg();
        let item_radius: f32 = concentric_radius(menu_radius, CONTROL_INSET);
        let mut menu: NodeId = NodeId::default();
        let mut chevron: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = open.set(!open.get_untracked());
        };
        let selected_text = move || -> String {
            let idx: usize = selected.get();
            opts_for_label.get(idx).cloned().unwrap_or_default()
        };
        let paint_chevron = move |bounds: Rect, display_list: &mut DisplayList| {
            let chevron_color: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - 4.0, cy - 2.0),
                to: Point::new(cx, cy + 2.5),
                color: chevron_color,
                width: 1.6,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, cy + 2.5),
                to: Point::new(cx + 4.0, cy - 2.0),
                color: chevron_color,
                width: 1.6,
            });
        };
        let mut option_rows: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut option_texts: Vec<NodeId> = Vec::with_capacity(options.len());
        for (idx, opt) in options.iter().enumerate() {
            let is_sel: bool = init_sel == idx;
            let (row_bg, txt_fg): (Color, Color) =
                Self::option_colors(theme_palette, is_sel, false);
            let mut txt_id: NodeId = NodeId::default();
            let on_pick = move |_: &UiEvent| {
                let _: bool = selected.set_if_changed(idx);
                let _: bool = open.set_if_changed(false);
            };
            let row_twelfth_style: Style = style! {
                Width(Length::Percent(100.0))
                Height(Length::Px(geometry.get_control_sm()))
                Padding(Edges::symmetric(0.0, SPACE_MD))
                AlignItems::Center
                Background(row_bg)
                Radius(item_radius)
                Overflow::Hidden
                CursorIcon::Pointer
            };
            let text_sixth_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(13.0)
                if is_sel { FontWeight::Medium } else { FontWeight::Normal }
                TextColor(txt_fg)
                TextOverflow::Ellipsis
            };
            let opt_row: NodeId = view! {
                row {
                    style: row_twelfth_style
                    role: A11yRole::ListItem
                    a11y_label: opt.clone()
                    on_click: on_pick
                    text {
                        node_ref: txt_id
                        style: text_sixth_style
                        { opt.clone() }
                    }
                }
            };
            ctx.on_hover(opt_row, move |ui_event: &UiEvent| {
                match ui_event.get_kind() {
                    UiEventKind::PointerEnter => {
                        let _: bool = hovered_idx.set_if_changed(Some(idx));
                    }
                    UiEventKind::PointerLeave => {
                        let _: bool = {
                            if let Some(mut updated_value) = hovered_idx.try_get_untracked() {
                                {
                                    let cur: &mut Option<usize> = &mut updated_value;
                                    if *cur == Some(idx) {
                                        *cur = None;
                                    }
                                }
                                hovered_idx.set(updated_value)
                            } else {
                                false
                            }
                        };
                    }
                    _ => {}
                }
            });
            option_rows.push(opt_row);
            option_texts.push(txt_id);
        }
        let option_rows_for_menu: Vec<NodeId> = option_rows.clone();
        let column_fifth_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_XS)
        };
        let row_eleventh_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(geometry.get_control_md()))
            Padding(Edges::symmetric(0.0, SPACE_MD))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
            Background(bg_surface.get_bg())
            Border::new(geometry.get_border_width(), bg_surface.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
            CursorIcon::Pointer
        };
        let text_fifth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FontSize(14.0)
            TextColor(bg_surface.get_fg())
            TextOverflow::Ellipsis
        };
        let canvas_secondary_style: Style = style! {
            Width(Length::Px(12.0))
            Height(Length::Px(12.0))
            FlexShrink(0.0)
        };
        let column_sixth_style: Style = style! {
            if init_open { Display::Flex } else { Display::None }
            if init_open { PointerEvents::Auto } else { PointerEvents::None }
            Width(Length::Percent(100.0))
            Padding(Edges::all(CONTROL_INSET))
            Gap(CONTROL_INSET)
            Background(card_surface.get_bg())
            Border::new(geometry.get_border_width(), card_surface.get_border())
            Radius(menu_radius)
            geometry.get_shadow_md()
            Overflow::Hidden
            ZIndex(Z_INDEX_FLOATING)
        };
        let mut trigger_row: NodeId = NodeId::default();
        let wrapper: NodeId = view! {
            column {
                style: column_fifth_style
                row {
                    node_ref: trigger_row
                    style: row_eleventh_style
                    on_click: on_toggle
                    text {
                        style: text_fifth_style
                        { selected_text }
                    }
                    canvas {
                        node_ref: chevron
                        style: canvas_secondary_style
                        painter: paint_chevron
                    }
                }
                column {
                    node_ref: menu
                    style: column_sixth_style
                    ..option_rows_for_menu
                }
            }
        };
        let mut owned_nodes: Vec<NodeId> =
            Vec::with_capacity(option_rows.len() + option_texts.len() + 2);
        owned_nodes.push(chevron);
        owned_nodes.extend(option_rows.iter().copied());
        owned_nodes.extend(option_texts.iter().copied());
        owned_nodes.push(trigger_row);
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_paint: SceneHandle = ctx.get_scene().clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_paint: Cell<(usize, Option<usize>, ThemeKey)> =
            Cell::new((init_sel, None, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, SELECT_OVERLAY_NAME, Z_INDEX_FLOATING);
            let _: Effect = Effect::new(move || {
                let cur_sel: usize = selected.get();
                let cur_hov: Option<usize> = hovered_idx.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_hov, old_key): (usize, Option<usize>, ThemeKey) =
                    prev_paint.replace((cur_sel, cur_hov, tok.key()));
                if old_sel == cur_sel && old_hov == cur_hov && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                handle_paint.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (&row_id, &txt_id)) in
                            option_rows.iter().zip(option_texts.iter()).enumerate()
                        {
                            let is_sel: bool = idx == cur_sel;
                            let is_hov: bool = cur_hov == Some(idx);
                            let (row_bg, txt_fg): (Color, Color) =
                                Self::option_colors(live_p, is_sel, is_hov);
                            let (hov_bg, _): (Color, Color) =
                                Self::option_colors(live_p, is_sel, true);
                            if let Some(item_count) = tree.get_node_mut(row_id) {
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(row_bg));
                                let mut hover_p: PaintStyle = *paint;
                                let _: &mut PaintStyle = hover_p.set_background(Some(hov_bg));
                                let _: &mut SceneNode = item_count.set_hover_style(Some(hover_p));
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(txt_id) {
                                let _: &mut TextStyle = node_entry
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(txt_fg)
                                    .set_weight(if is_sel {
                                        FontWeight::Medium
                                    } else {
                                        FontWeight::Normal
                                    });
                                let mut dirty_txt: u16 = DIRTY_LAYOUT | DIRTY_TEXT;
                                dirty_txt |= DIRTY_PAINT;
                                tree.mark_dirty(txt_id, dirty_txt);
                            }
                        }
                        if old_key != tok.key() {
                            if let Some(trig_node) = tree.get_node_mut(trigger_row) {
                                let live_bg: SurfaceColors =
                                    live_p.surface(SurfaceRole::Background);
                                let trig_hover: SurfaceColors = live_p.interaction_colors(
                                    InteractionRole::OutlineSurface,
                                    false,
                                    true,
                                    false,
                                );
                                let paint: &mut PaintStyle =
                                    trig_node.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint
                                    .set_background(Some(live_bg.get_bg()))
                                    .set_border(Border::new(
                                        tok.get_geometry().get_border_width(),
                                        live_bg.get_border(),
                                    ));
                                let mut hover_paint: PaintStyle = *paint;
                                let _: &mut PaintStyle =
                                    hover_paint.set_background(Some(trig_hover.get_bg()));
                                let _: &mut SceneNode =
                                    trig_node.set_hover_style(Some(hover_paint));
                                tree.mark_dirty(trigger_row, DIRTY_PAINT);
                            }
                            tree.mark_dirty(chevron, DIRTY_PAINT);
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
                    handle_open.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(menu);
                            tree.clear_subtree_hover(menu);
                            let (from_opacity, from_tx, from_ty, from_scale): (f32, f32, f32, f32) =
                                tree.get_node(menu)
                                    .map(|scene_node: &SceneNode| {
                                        let computed_style: &Style = scene_node.style_ref();
                                        if computed_style.get_layout().get_display()
                                            == Display::Flex
                                        {
                                            let transform_val: Transform2D =
                                                computed_style.get_paint().get_transform();
                                            (
                                                computed_style
                                                    .get_paint()
                                                    .get_opacity()
                                                    .clamp(0.0, 1.0),
                                                transform_val.get_translate_x(),
                                                transform_val.get_translate_y(),
                                                transform_val.get_scale_x().clamp(0.5, 1.0),
                                            )
                                        } else {
                                            (0.0, 0.0, -SELECT_SLIDE_OFFSET_Y, SELECT_CLOSED_SCALE)
                                        }
                                    })
                                    .unwrap_or((
                                        0.0,
                                        0.0,
                                        -SELECT_SLIDE_OFFSET_Y,
                                        SELECT_CLOSED_SCALE,
                                    ));
                            if let Some(normal_vec) = tree.get_node_mut(menu) {
                                let element_style: &mut Style = normal_vec.get_mut_style();
                                let _: &mut LayoutStyle =
                                    element_style.get_mut_layout().set_display(Display::Flex);
                                let _: &mut PaintStyle = element_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(menu, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    menu,
                                    Point::new(from_tx, from_ty),
                                    Point::new(0.0, 0.0),
                                    from_opacity,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .with_scale(from_scale, 1.0)
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    let _: bool = hovered_idx.set_if_changed(None);
                    handle_open.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(menu);
                            tree.clear_subtree_hover(menu);
                            let (cur_opacity, cur_tx, cur_ty, cur_scale): (f32, f32, f32, f32) =
                                tree.get_node(menu)
                                    .map(|target_node: &SceneNode| {
                                        let paint: PaintStyle = target_node.style_ref().get_paint();
                                        let object_transform: Transform2D = paint.get_transform();
                                        (
                                            paint.get_opacity().clamp(0.0, 1.0),
                                            object_transform.get_translate_x(),
                                            object_transform.get_translate_y(),
                                            object_transform.get_scale_x().clamp(0.5, 1.0),
                                        )
                                    })
                                    .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            if let Some(total_len) = tree.get_node_mut(menu) {
                                let _: &mut PaintStyle = total_len
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            tree.mark_dirty(menu, DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    menu,
                                    Point::new(cur_tx, cur_ty),
                                    Point::new(0.0, -SELECT_SLIDE_OFFSET_Y),
                                    cur_opacity,
                                    0.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    true,
                                )
                                .with_scale(cur_scale, SELECT_CLOSED_SCALE)
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
            })
        });
        let init_trig_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
            .get_bg();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(trig_node) = tree.get_node_mut(trigger_row) {
                    let mut hover_paint: PaintStyle = trig_node.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(init_trig_hover_bg));
                    let _: &mut SceneNode = trig_node.set_hover_style(Some(hover_paint));
                }
                for (idx, &row_id) in owned_nodes.iter().skip(1).take(options.len()).enumerate() {
                    let (hov_bg, _): (Color, Color) =
                        Self::option_colors(theme_palette, idx == init_sel, true);
                    if let Some(item_count_primary) = tree.get_node_mut(row_id) {
                        let mut hover_p: PaintStyle = item_count_primary.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_p.set_background(Some(hov_bg));
                        let _: &mut SceneNode = item_count_primary.set_hover_style(Some(hover_p));
                    }
                }
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(menu, scope);
            },
            (),
        );
        wrapper
    }
}

/// Declarative `#[component]` implementation for `EuvRating`.
#[component]
/// Inherent implementation of [`EuvRating`].
impl EuvRating {
    /// Renders `EuvRating` into the ambient framework-managed `Context`.
    ///
    /// Star canvases read live theme tokens inside their painter and track both `value` and the ambient theme so
    /// switching themes repaints stars without stale colors.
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
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let value: Signal<usize> = self.get_value();
        let init_val: usize = value.get_untracked();
        let max_s: usize = self.get_max_stars().max(1);
        let mut star_cells: Vec<NodeId> = Vec::with_capacity(max_s);
        let mut badges: Vec<NodeId> = Vec::with_capacity(max_s);
        for star_idx in 1..=max_s {
            let mut star_canvas: NodeId = NodeId::default();
            let on_rate = move |_: &UiEvent| {
                let _: bool = value.set_if_changed(star_idx);
            };
            let paint_star = move |bounds: Rect, display_list: &mut DisplayList| {
                let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let active: bool = value.get_untracked() >= star_idx;
                let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
                let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
                let outer_r: f32 = (bounds.get_width().min(bounds.get_height()) * 0.44).max(4.0);
                let inner_r: f32 = outer_r * 0.44;
                let col: Color = if active {
                    live_p.get_warning()
                } else {
                    live_p.get_switch_track_off()
                };
                let center: Point = Point::new(cx, cy);
                for item_index in 0..10 {
                    let a0: f32 = (item_index as f32) * (TAU / 10.0) - FRAC_PI_2;
                    let a1: f32 = ((item_index + 1) as f32) * (TAU / 10.0) - FRAC_PI_2;
                    let r0: f32 = if item_index % 2 == 0 {
                        outer_r
                    } else {
                        inner_r
                    };
                    let r1: f32 = if item_index % 2 == 0 {
                        inner_r
                    } else {
                        outer_r
                    };
                    let (s0, c0): (f32, f32) = a0.sin_cos();
                    let (s1, c1): (f32, f32) = a1.sin_cos();
                    display_list.push(DrawCommand::Triangle {
                        p0: center,
                        p1: Point::new(cx + c0 * r0, cy + s0 * r0),
                        p2: Point::new(cx + c1 * r1, cy + s1 * r1),
                        color: col,
                    });
                }
            };
            let row_tenth_style: Style = style! {
                Padding(Edges::all(SPACE_XS))
                Radius(geometry.get_radius_sm())
                CursorIcon::Pointer
            };
            let canvas_style: Style = style! {
                Width(Length::Px(20.0))
                Height(Length::Px(20.0))
            };
            let cell: NodeId = view! {
                row {
                    style: row_tenth_style
                    role: A11yRole::Button
                    a11y_label: format!("Rate {star_idx} of {max_s}")
                    on_click: on_rate
                    canvas {
                        node_ref: star_canvas
                        style: canvas_style
                        painter: paint_star
                    }
                }
            };
            star_cells.push(cell);
            badges.push(star_canvas);
        }
        let row_ninth_style: Style = style! {
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let row: NodeId = view! {
            row {
                style: row_ninth_style
            }
        };
        if !star_cells.is_empty() {
            ctx.append_many(row, star_cells.as_slice());
        }
        let owned_badges: Vec<NodeId> = badges.clone();
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(usize, ThemeKey)> = Cell::new((init_val, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: usize = value.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_val, old_key): (usize, ThemeKey) =
                    prev_state.replace((next_val, tok.key()));
                if old_val == next_val && old_key == tok.key() {
                    return;
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for blue_val in badges.iter().copied() {
                            tree.mark_dirty(blue_val, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, owned_badges.as_slice());
                tree.attach_scope(row, scope);
            },
            (),
        );
        row
    }
}

/// Fluent swatch preset builder for `EuvColorPicker`.
impl EuvColorPicker {
    /// Overrides the clickable color swatch presets fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source color picker.
    /// - `Vec<Color>` - Custom swatch palette colors.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated color picker.
    #[must_use]
    pub fn presets(mut self, presets: Vec<Color>) -> Self {
        self.set_presets(presets);
        self
    }
}

/// Declarative `#[component]` implementation for `EuvColorPicker`.
#[component]
/// Inherent implementation of [`EuvColorPicker`].
impl EuvColorPicker {
    /// Renders `EuvColorPicker` into the ambient framework-managed `Context`.
    ///
    /// Both the preview tile and preset swatches are marked theme-owned so their exact literal colors are never
    /// rewritten by generic palette remapping, while their active/idle borders update reactively from live tokens.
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
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let sig: Signal<Color> = self.get_value();
        let Self { presets, .. } = self;
        let swatches: Vec<Color> = if presets.is_empty() {
            COLOR_PICKER_DEFAULTS
                .iter()
                .copied()
                .map(Color::hex)
                .collect()
        } else {
            presets.clone()
        };
        let init_color: Color = sig.get_untracked();
        let border_w: f32 = geometry.get_border_width();
        let mut preview: NodeId = NodeId::default();
        let mut swatch_row: NodeId = NodeId::default();
        let swatch_nodes: Vec<NodeId> = swatches
            .iter()
            .copied()
            .map(|swatch_color: Color| {
                let active: bool = init_color == swatch_color;
                let swatch_label: String = format!(
                    "#{:02X}{:02X}{:02X}",
                    swatch_color.get_red(),
                    swatch_color.get_green(),
                    swatch_color.get_blue()
                );
                let on_pick = move |_: &UiEvent| {
                    let _: bool = sig.set_if_changed(swatch_color);
                };
                let view_secondary_style: Style = style! {
                    Width(Length::Px(28.0))
                    Height(Length::Px(28.0))
                    Radius(geometry.get_radius_sm())
                    Overflow::Hidden
                    Background(swatch_color)
                    Border::new(border_w, if active { theme_palette.get_foreground() } else { theme_palette.get_border() })
                    CursorIcon::Pointer
                };
                view! {
                    view {
                        style: view_secondary_style
                        role: A11yRole::Button
                        a11y_label: swatch_label
                        on_click: on_pick
                    }
                }
            })
            .collect();
        let hex_text = move || -> String {
            let color_value: Color = sig.get();
            format!(
                "#{:02X}{:02X}{:02X}",
                color_value.get_red(),
                color_value.get_green(),
                color_value.get_blue()
            )
        };
        let column_quaternary_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let row_seventh_style: Style = style! {
            AlignItems::Center
            Gap(SPACE_SM)
        };
        let view_style: Style = style! {
            Width(Length::Px(24.0))
            Height(Length::Px(24.0))
            Radius(geometry.get_radius_sm())
            Overflow::Hidden
            Background(init_color)
            Border::new(border_w, theme_palette.get_border())
        };
        let text_quaternary_style: Style = style! {
            FontFamily::Monospace
            FontSize(13.0)
            FontWeight::Medium
            TextColor(bg_surface.get_fg())
        };
        let row_eighth_style: Style = style! {
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            Gap(SPACE_XS)
        };
        let root: NodeId = view! {
            column {
                style: column_quaternary_style
                row {
                    style: row_seventh_style
                    view {
                        node_ref: preview
                        style: view_style
                    }
                    text {
                        style: text_quaternary_style
                        { hex_text }
                    }
                }
                row {
                    node_ref: swatch_row
                    style: row_eighth_style
                }
            }
        };
        if !swatch_nodes.is_empty() {
            ctx.append_many(swatch_row, swatch_nodes.as_slice());
        }
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(swatch_nodes.len() + 1);
        owned_nodes.push(preview);
        owned_nodes.extend(swatch_nodes.iter().copied());
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(Color, ThemeKey)> = Cell::new((init_color, init_tok.key()));
        let swatch_dirty: u16 = DIRTY_PAINT;
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_color: Color = sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_color, old_key): (Color, ThemeKey) =
                    prev_state.replace((next_color, tok.key()));
                if old_color == next_color && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_bw: f32 = tok.get_geometry().get_border_width();
                let active_border: Border = Border::new(live_bw, live_p.get_foreground());
                let idle_border: Border = Border::new(live_bw, live_p.get_border());
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(preview) {
                            let _: &mut PaintStyle = item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_color))
                                .set_border(idle_border);
                            tree.mark_dirty(preview, DIRTY_PAINT);
                        }
                        for (idx, col) in swatches.iter().copied().enumerate() {
                            if let Some(&sid) = swatch_nodes.get(idx)
                                && let Some(node_entry) = tree.get_node_mut(sid)
                            {
                                let next_border: Border = if col == next_color {
                                    active_border
                                } else {
                                    idle_border
                                };
                                let _: &mut PaintStyle = node_entry
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(col))
                                    .set_border(next_border);
                                tree.mark_dirty(sid, swatch_dirty);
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

/// Declarative `#[component]` implementation for `EuvTimePicker`.
#[component]
/// Inherent implementation of [`EuvTimePicker`].
impl EuvTimePicker {
    /// Renders `EuvTimePicker` into the ambient framework-managed `Context`.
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
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let sig: Signal<(u8, u8)> = self.get_value();
        let time_readout_text = move || -> String {
            let (hh, mm): (u8, u8) = sig.get();
            format!("{:02}:{:02}", hh % 24, mm % 60)
        };
        let on_hour_dec = move |_: &UiEvent| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let item_val: &mut (u8, u8) = &mut updated_value;
                        let height_val: u8 = item_val.0 % 24;
                        item_val.0 = if height_val == 0 { 23 } else { height_val - 1 };
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_hour_inc = move |_: &UiEvent| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let tex_v: &mut (u8, u8) = &mut updated_value;
                        tex_v.0 = ((tex_v.0 % 24) + 1) % 24;
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_min_dec = move |_: &UiEvent| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let bary_v: &mut (u8, u8) = &mut updated_value;
                        bary_v.1 = ((bary_v.1 % 60) + 55) % 60;
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_min_inc = move |_: &UiEvent| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let sample_val: &mut (u8, u8) = &mut updated_value;
                        sample_val.1 = ((sample_val.1 % 60) + 5) % 60;
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let preset_nodes: Vec<NodeId> = TIME_PRESETS
            .iter()
            .copied()
            .map(|(ph, pm): (u8, u8)| {
                let on_preset = move |_: &UiEvent| {
                    let _: bool = sig.set_if_changed((ph, pm));
                };
                EuvButton::new(format!("{ph:02}:{pm:02}"), tokens)
                    .secondary()
                    .small()
                    .on_click(on_preset)
                    .mount()
            })
            .collect();
        let mut preset_row: NodeId = NodeId::default();
        let column_tertiary_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let row_quaternary_style: Style = style! {
            FlexWrap::Wrap
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let text_secondary_style: Style = style! {
            FontSize(11.0)
            TextColor(theme_palette.get_muted_foreground())
        };
        let row_fifth_style: Style = style! {
            Height(Length::Px(geometry.get_control_sm()))
            MinWidth(Length::Px(76.0))
            FlexShrink(0.0)
            Padding(Edges::symmetric(0.0, SPACE_MD))
            JustifyContent::Center
            AlignItems::Center
            Background(card_surface.get_bg())
            Border::new(geometry.get_border_width(), card_surface.get_border())
            Radius(geometry.get_radius_sm())
            Overflow::Hidden
        };
        let text_tertiary_style: Style = style! {
            FontFamily::Monospace
            FontSize(14.0)
            FontWeight::SemiBold
            TextColor(card_surface.get_fg())
            TextAlign::Center
            TextOverflow::Clip
        };
        let row_sixth_style: Style = style! {
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            Gap(SPACE_XS)
        };
        let root: NodeId = view! {
            column {
                style: column_tertiary_style
                row {
                    style: row_quaternary_style
                    text {
                        style: text_secondary_style
                        { TIME_HOUR_LABEL }
                    }
                    EuvButton {
                        label: STEP_MINUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_hour_dec
                    }
                    EuvButton {
                        label: STEP_PLUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_hour_inc
                    }
                    row {
                        style: row_fifth_style
                        text {
                            style: text_tertiary_style
                            { time_readout_text }
                        }
                    }
                    EuvButton {
                        label: STEP_MINUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_min_dec
                    }
                    EuvButton {
                        label: STEP_PLUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_min_inc
                    }
                    text {
                        style: text_secondary_style
                        { TIME_MIN_LABEL }
                    }
                }
                row {
                    node_ref: preset_row
                    style: row_sixth_style
                }
            }
        };
        if !preset_nodes.is_empty() {
            ctx.append_many(preset_row, preset_nodes.as_slice());
        }
        root
    }
}

/// Fluent placeholder builder for `EuvTagInput`.
impl EuvTagInput {
    /// Sets the tag input field placeholder text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source tag input.
    /// - `TextValue` - Placeholder string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated tag input.
    #[must_use]
    pub fn placeholder<TextValue>(mut self, placeholder: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_placeholder(placeholder.into());
        self
    }
}

/// Declarative `#[component]` implementation for `EuvTagInput`.
#[component]
/// Inherent implementation of [`EuvTagInput`].
impl EuvTagInput {
    /// Renders `EuvTagInput` into the ambient framework-managed `Context`.
    ///
    /// Tag chips render as full pills (`RADIUS_PILL`) with contrast-safe `SurfaceRole::Secondary` colors driven
    /// reactively by live ambient theme tokens so adding or removing tags after a theme switch never emits stale
    /// colors.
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
        let tags_sig: Signal<Vec<String>> = self.get_tags();
        let Self { placeholder, .. } = self;
        let resolved_ph: String = if placeholder.is_empty() {
            TAG_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let draft: Signal<String> = Signal::new(String::new());
        let build_chips = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let chip_surface: SurfaceColors = live_p.surface(SurfaceRole::Secondary);
            tags_sig
                .get()
                .into_iter()
                .enumerate()
                .map(|(idx, tag): (usize, String)| {
                    let on_remove = move |_: &UiEvent| {
                        let _: bool = {
                            if let Some(mut updated_value) = tags_sig.try_get_untracked() {
                                {
                                    let list: &mut Vec<String> = &mut updated_value;
                                    if idx < list.len() {
                                        let _: String = list.remove(idx);
                                    }
                                }
                                tags_sig.set(updated_value)
                            } else {
                                false
                            }
                        };
                    };
                    let row_tertiary_style: Style = style! {
                        JustifyContent::Center
                        AlignItems::Center
                        Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                        Gap(SPACE_XS)
                        Background(chip_surface.get_bg())
                        Border::new(live_g.get_border_width(), chip_surface.get_border())
                        Radius(RADIUS_PILL)
                        Overflow::Hidden
                        CursorIcon::Pointer
                    };
                    let text_style: Style = style! {
                        FontSize(12.0)
                        FontWeight::Medium
                        TextColor(chip_surface.get_fg())
                        TextAlign::Center
                    };
                    let chip_hover_bg: Color = live_p
                        .interaction_colors(InteractionRole::SecondarySurface, false, true, false)
                        .get_bg();
                    let chip_node: NodeId = view! {
                        row {
                            style: row_tertiary_style
                            role: A11yRole::Button
                            a11y_label: format!("Remove {tag}")
                            on_click: on_remove
                            text {
                                style: text_style
                                { format!("{tag}  x") }
                            }
                        }
                    };
                    current_context().get_scene().with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node_mut) = tree.get_node_mut(chip_node) {
                                let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                                let _: &mut PaintStyle =
                                    hover_paint.set_background(Some(chip_hover_bg));
                                let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                            }
                        },
                        (),
                    );
                    chip_node
                })
                .collect()
        };
        let on_add_tag = move |_: &UiEvent| {
            let raw: String = draft.get_untracked().trim().to_string();
            if !raw.is_empty() {
                let _: bool = {
                    if let Some(mut updated_value) = tags_sig.try_get_untracked() {
                        {
                            let list: &mut Vec<String> = &mut updated_value;
                            if !list.iter().any(|existing: &String| existing == &raw) {
                                list.push(raw.clone());
                            }
                        }
                        tags_sig.set(updated_value)
                    } else {
                        false
                    }
                };
                let _: bool = draft.set_if_changed(String::new());
            }
        };
        let column_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let row_style: Style = style! {
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            Gap(SPACE_XS)
        };
        let row_secondary_style: Style = style! {
            Width(Length::Percent(100.0))
            AlignItems::Center
            Gap(SPACE_XS)
        };
        let column_secondary_style: Style = style! {
            FlexGrow(1.0)
            MinWidth(Length::Px(80.0))
        };
        view! {
            column {
                style: column_style
                row {
                    style: row_style
                    bind_children: build_chips
                }
                row {
                    style: row_secondary_style
                    column {
                        style: column_secondary_style
                        EuvInput {
                            value: draft
                            placeholder: resolved_ph
                            tokens: init_tok
                        }
                    }
                    EuvButton {
                        label: TAG_ADD_LABEL.to_string()
                        tokens: init_tok
                        outline()
                        on_click: on_add_tag
                    }
                }
            }
        }
    }
}
