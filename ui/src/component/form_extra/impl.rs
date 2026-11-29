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
        let p: ThemePalette = tok.get_palette();
        let bg_surface: SurfaceColors = p.surface(SurfaceRole::Background);
        let required: bool = self.get_required();
        let Self { text, .. } = self;
        view! {
            row {
                style: {
                    align: AlignItems::Center
                    gap: SPACE_XS
                }
                text {
                    style: {
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        font_size: 13.0
                        font_weight: FontWeight::Medium
                        color: bg_surface.get_fg()
                    }
                    { text.clone() }
                }
                if required {
                    text {
                        style: {
                            flex_shrink: 0.0
                            font_size: 13.0
                            font_weight: FontWeight::Bold
                            color: p.get_destructive()
                        }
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
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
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
        let tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let p: ThemePalette = tok.get_palette();
        let g: ThemeGeometry = tok.get_geometry();
        let card_surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let sig: Signal<String> = self.get_value();
        let h: f32 = self.get_height();
        let initial: String = sig.get_untracked();
        let caret: usize = initial.len();
        let Self { placeholder, .. } = self;
        let placeholder_owned: String = placeholder.clone();
        let a11y_label: String = placeholder_owned.clone();
        let on_change_cb = move |ev: &UiEvent| {
            if let UiEventKind::Change(val) = ev.get_kind() {
                let _: bool = sig.set_if_changed(val.clone());
            }
        };
        let node: NodeId = view! {
            input {
                value: initial.clone()
                placeholder: placeholder_owned
                caret: caret
                multiline: true
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(h)
                    padding: Edges::all(SPACE_SM)
                    background: card_surface.get_bg()
                    border: (g.get_border_width(), card_surface.get_border())
                    radius: g.get_radius_md()
                    focus_ring: Border::new(g.get_ring_width(), p.get_ring())
                    overflow: Overflow::Hidden
                    color: card_surface.get_fg()
                    font_size: g.get_font_body()
                }
                role: A11yRole::TextInput
                a11y_label: a11y_label.clone()
                a11y_value: initial
                on_change: on_change_cb
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: String = sig.get();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let mut changed: bool = false;
                        if let Some(n) = tree.get_node_mut(node) {
                            if let NodeKind::Input(inp) = n.get_mut_kind()
                                && inp.get_value() != &next_val
                            {
                                let len: usize = next_val.len();
                                let _: &mut InputNodeState = inp.set_value(next_val.clone());
                                let _: &mut InputNodeState = inp.set_caret(len);
                                changed = true;
                            }
                            if let Some(a11y) = n.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val);
                            } else {
                                let mut next_a11y: A11yProps =
                                    A11yProps::new(A11yRole::TextInput, a11y_label.clone());
                                let _: &mut A11yProps = next_a11y.set_value(next_val);
                                let _: &mut SceneNode = n.set_a11y(Some(next_a11y));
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
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = p.surface(SurfaceRole::Card);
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
            let _: bool =
                sig.update(|v: &mut i64| *v = v.saturating_sub(step_v).clamp(min_v, max_v));
        };
        let on_inc = move |_: &UiEvent| {
            let _: bool =
                sig.update(|v: &mut i64| *v = v.saturating_add(step_v).clamp(min_v, max_v));
        };
        let value_text = move || -> String { sig.get().to_string() };
        view! {
            row {
                style: {
                    align: AlignItems::Center
                    gap: SPACE_SM
                }
                EuvButton {
                    label: STEP_MINUS.to_string()
                    tokens: tokens
                    outline()
                    sm()
                    on_click: on_dec
                }
                row {
                    style: {
                        width: Length::Px(72.0)
                        height: Length::Px(g.get_control_sm())
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        background: card_surface.get_bg()
                        border: (g.get_border_width(), card_surface.get_border())
                        radius: g.get_radius_sm()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            font_size: 14.0
                            font_weight: FontWeight::Medium
                            color: card_surface.get_fg()
                            text_align: TextAlign::Center
                        }
                        { value_text }
                    }
                }
                EuvButton {
                    label: STEP_PLUS.to_string()
                    tokens: tokens
                    outline()
                    sm()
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
            let s: SurfaceColors = palette.surface(SurfaceRole::Primary);
            (s.get_bg(), s.get_border(), s.get_fg())
        } else {
            let s: SurfaceColors = palette.surface(SurfaceRole::Card);
            (s.get_bg(), palette.get_border(), COLOR_TRANSPARENT)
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let bg_surface: SurfaceColors = p.surface(SurfaceRole::Background);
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
                Self::state_colors(p, active);
            let mut ring: NodeId = NodeId::default();
            let mut dot: NodeId = NodeId::default();
            let on_pick = move |_: &UiEvent| {
                let _: bool = selected.set_if_changed(idx);
            };
            let item: NodeId = view! {
                row {
                    style: {
                        align: AlignItems::Center
                        padding: Edges::symmetric(SPACE_XS, SPACE_SM)
                        radius: g.get_radius_sm()
                        gap: SPACE_SM
                        cursor: CursorIcon::Pointer
                    }
                    on_click: on_pick
                    row {
                        node_ref: ring
                        style: {
                            width: Length::Px(RADIO_RING_SIZE)
                            height: Length::Px(RADIO_RING_SIZE)
                            flex_shrink: 0.0
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            radius: RADIUS_PILL
                            overflow: Overflow::Hidden
                            border: (RADIO_RING_BORDER_WIDTH, ring_border)
                            background: ring_bg
                        }
                        view {
                            node_ref: dot
                            style: {
                                width: Length::Px(RADIO_DOT_SIZE)
                                height: Length::Px(RADIO_DOT_SIZE)
                                radius: RADIUS_PILL
                                background: dot_bg
                            }
                        }
                    }
                    text {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 14.0
                            color: bg_surface.get_fg()
                        }
                        { opt.clone() }
                    }
                }
            };
            ring_nodes.push(ring);
            dot_nodes.push(dot);
            row_nodes.push(item);
        }
        let root: NodeId = view! {
            column {
                style: {
                    gap: SPACE_SM
                }
            }
        };
        if !row_nodes.is_empty() {
            ctx.append_many(root, row_nodes.as_slice());
        }
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(ring_nodes.len() + dot_nodes.len());
        owned_nodes.extend(ring_nodes.iter().copied());
        owned_nodes.extend(dot_nodes.iter().copied());
        let init_rows: Vec<NodeId> = row_nodes.clone();
        let init_labels: Vec<String> = option_labels.clone();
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
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (&ring_id, &dot_id)) in
                            ring_nodes.iter().zip(dot_nodes.iter()).enumerate()
                        {
                            let is_active: bool = idx == next_sel;
                            let (ring_bg, ring_border, dot_bg): (Color, Color, Color) =
                                Self::state_colors(live_p, is_active);
                            if let Some(n) = tree.get_node_mut(ring_id) {
                                let _: &mut PaintStyle = n
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(ring_bg))
                                    .set_border(Border::new(RADIO_RING_BORDER_WIDTH, ring_border));
                                tree.mark_dirty(ring_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(dot_id) {
                                let _: &mut PaintStyle = n
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_bg));
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                            if let Some(&row_id) = row_nodes.get(idx)
                                && let Some(n) = tree.get_node_mut(row_id)
                            {
                                if let Some(a11y) = n.get_mut_a11y().as_mut() {
                                    let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                                } else if let Some(lbl) = option_labels.get(idx) {
                                    let mut a11y: A11yProps =
                                        A11yProps::new(A11yRole::Checkbox, lbl.clone());
                                    let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                                    let _: &mut SceneNode = n.set_a11y(Some(a11y));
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
                    if let Some(n) = tree.get_node_mut(row_id)
                        && let Some(lbl) = init_labels.get(idx)
                    {
                        let mut a11y: A11yProps = A11yProps::new(A11yRole::Checkbox, lbl.clone());
                        let _: &mut A11yProps = a11y.set_checked(Some(idx == init_sel));
                        let _: &mut SceneNode = n.set_a11y(Some(a11y));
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
        let p: ThemePalette = init_tok.get_palette();
        let value: Signal<f32> = self.get_value();
        let min_v: f32 = self.get_min();
        let max_v: f32 = self.get_max();
        let span: f32 = (max_v - min_v).max(0.001);
        let init_val: f32 = value.get_untracked();
        let mut track: NodeId = NodeId::default();
        let paint_slider = move |bounds: Rect, dl: &mut DisplayList| {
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
                dl.push(DrawCommand::FillRoundedRect {
                    rect: track_rect,
                    color: track_color,
                    radius: pill_radius,
                    border: Border::default(),
                });
            } else if pct >= 1.0 - SLIDER_PCT_EPS {
                dl.push(DrawCommand::FillRoundedRect {
                    rect: track_rect,
                    color: fill_color,
                    radius: pill_radius,
                    border: Border::default(),
                });
            } else {
                let split_x: f32 = thumb_cx.clamp(track_x, track_rect.right());
                let left_w: f32 = (split_x - track_x).max(0.0);
                let right_w: f32 = (track_rect.right() - split_x).max(0.0);
                dl.push(DrawCommand::PushRoundedClip {
                    rect: track_rect,
                    radius: pill_radius,
                });
                if left_w > 0.0 {
                    dl.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(track_x, track_y, left_w, track_h),
                        color: fill_color,
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
                if right_w > 0.0 {
                    dl.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(split_x, track_y, right_w, track_h),
                        color: track_color,
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
                dl.push(DrawCommand::PopClip);
            }
            let thumb_d: f32 = SLIDER_THUMB_RADIUS * 2.0;
            dl.push(DrawCommand::FillRoundedRect {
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
        let row: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(42.0)
                    align: AlignItems::Center
                    gap: SPACE_SM
                    stop_event_propagation: true
                }
                canvas {
                    node_ref: track
                    style: {
                        flex_grow: 1.0
                        height: Length::Px(42.0)
                        stop_event_propagation: true
                        cursor: CursorIcon::Pointer
                    }
                    painter: paint_slider
                }
                row {
                    style: {
                        width: Length::Px(40.0)
                        justify: JustifyContent::End
                        align: AlignItems::Center
                    }
                    text {
                        style: {
                            font_size: 12.0
                            font_weight: FontWeight::Medium
                            color: p.get_muted_foreground()
                        }
                        { value_text }
                    }
                }
            }
        };
        let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let scene_down: SceneHandle = ctx.get_scene().clone();
        let drag_down: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_down(track, move |ev: &UiEvent| {
            drag_down.set(true);
            if let UiEventKind::PointerDown(pos) = ev.get_kind()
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
        ctx.on_pointer_move(track, move |ev: &UiEvent| {
            if !drag_move.get() {
                return;
            }
            if let UiEventKind::PointerMove(pos) = ev.get_kind()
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
                        if let Some(n) = tree.get_node_mut(track)
                            && let Some(a11y) = n.get_mut_a11y().as_mut()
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
                if let Some(n) = tree.get_node_mut(track) {
                    let mut a11y: A11yProps =
                        A11yProps::new(A11yRole::Slider, SLIDER_A11Y_LABEL.to_string());
                    let _: &mut A11yProps = a11y.set_value(format!("{init_val:.1}"));
                    let _: &mut SceneNode = n.set_a11y(Some(a11y));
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
        if selected {
            let s: SurfaceColors = palette.surface(SurfaceRole::Primary);
            if hovered {
                let bg: Color = blend_over(s.get_fg().with_alpha(24), s.get_bg());
                let fg: Color = palette.readable_foreground_with(s.get_fg(), bg);
                (bg, fg)
            } else {
                (s.get_bg(), s.get_fg())
            }
        } else if hovered {
            let s: SurfaceColors = palette.surface(SurfaceRole::Accent);
            (s.get_bg(), s.get_fg())
        } else {
            let s: SurfaceColors = palette.surface(SurfaceRole::Card);
            (COLOR_TRANSPARENT, s.get_fg())
        }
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let bg_surface: SurfaceColors = p.surface(SurfaceRole::Background);
        let card_surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let selected: Signal<usize> = self.get_selected();
        let open: Signal<bool> = self.get_open();
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let Self { options, .. } = self;
        let opts_for_label: Rc<[String]> = Rc::from(options.as_slice());
        let init_sel: usize = selected.get_untracked();
        let init_open: bool = open.get_untracked();
        let menu_radius: f32 = g.get_radius_lg();
        let item_radius: f32 = concentric_radius(menu_radius, CONTROL_INSET);
        let mut menu: NodeId = NodeId::default();
        let mut chevron: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = open.update(|v: &mut bool| *v = !*v);
        };
        let selected_text = move || -> String {
            let idx: usize = selected.get();
            opts_for_label.get(idx).cloned().unwrap_or_default()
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
        let mut option_rows: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut option_texts: Vec<NodeId> = Vec::with_capacity(options.len());
        for (idx, opt) in options.iter().enumerate() {
            let is_sel: bool = init_sel == idx;
            let (row_bg, txt_fg): (Color, Color) = Self::option_colors(p, is_sel, false);
            let mut txt_id: NodeId = NodeId::default();
            let on_pick = move |_: &UiEvent| {
                let _: bool = selected.set_if_changed(idx);
                let _: bool = open.set_if_changed(false);
            };
            let opt_row: NodeId = view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(g.get_control_sm())
                        padding: Edges::symmetric(0.0, SPACE_MD)
                        align: AlignItems::Center
                        background: row_bg
                        radius: item_radius
                        overflow: Overflow::Hidden
                        cursor: CursorIcon::Pointer
                    }
                    role: A11yRole::ListItem
                    a11y_label: opt.clone()
                    on_click: on_pick
                    text {
                        node_ref: txt_id
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: if is_sel { FontWeight::Medium } else { FontWeight::Normal }
                            color: txt_fg
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { opt.clone() }
                    }
                }
            };
            ctx.on_hover(opt_row, move |ev: &UiEvent| match ev.get_kind() {
                UiEventKind::PointerEnter => {
                    let _: bool = hovered_idx.set_if_changed(Some(idx));
                }
                UiEventKind::PointerLeave => {
                    let _: bool = hovered_idx.update(|cur: &mut Option<usize>| {
                        if *cur == Some(idx) {
                            *cur = None;
                        }
                    });
                }
                _ => {}
            });
            option_rows.push(opt_row);
            option_texts.push(txt_id);
        }
        let option_rows_for_menu: Vec<NodeId> = option_rows.clone();
        let wrapper: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_XS
                }
                row {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(g.get_control_md())
                        padding: Edges::symmetric(0.0, SPACE_MD)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                        background: bg_surface.get_bg()
                        border: (g.get_border_width(), bg_surface.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                        cursor: CursorIcon::Pointer
                    }
                    on_click: on_toggle
                    text {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 14.0
                            color: bg_surface.get_fg()
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { selected_text }
                    }
                    canvas {
                        node_ref: chevron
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
                        pointer_events: if init_open { PointerEvents::Auto } else { PointerEvents::None }
                        width: Length::Percent(100.0)
                        padding: Edges::all(CONTROL_INSET)
                        gap: CONTROL_INSET
                        background: card_surface.get_bg()
                        border: (g.get_border_width(), card_surface.get_border())
                        radius: menu_radius
                        shadow: g.get_shadow_md()
                        overflow: Overflow::Hidden
                        z_index: Z_INDEX_FLOATING
                    }
                    ..option_rows_for_menu
                }
            }
        };
        let mut owned_nodes: Vec<NodeId> =
            Vec::with_capacity(option_rows.len() + option_texts.len() + 1);
        owned_nodes.push(chevron);
        owned_nodes.extend(option_rows.iter().copied());
        owned_nodes.extend(option_texts.iter().copied());
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_paint: SceneHandle = ctx.get_scene().clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let prev_paint: Cell<(usize, Option<usize>, ThemeKey)> =
            Cell::new((init_sel, None, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, SELECT_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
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
                            if let Some(n) = tree.get_node_mut(row_id) {
                                let paint: &mut PaintStyle = n.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(row_bg));
                                let mut hover_p: PaintStyle = *paint;
                                let _: &mut PaintStyle = hover_p.set_background(Some(hov_bg));
                                let _: &mut SceneNode = n.set_hover_style(Some(hover_p));
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(txt_id) {
                                let _: &mut TextStyle = n
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(txt_fg)
                                    .set_weight(if is_sel {
                                        FontWeight::Medium
                                    } else {
                                        FontWeight::Normal
                                    });
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                        if old_key != tok.key() {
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
                            let (from_opacity, from_tx, from_ty, from_scale): (f32, f32, f32, f32) =
                                tree.get_node(menu)
                                    .map(|n: &SceneNode| {
                                        let st: &Style = n.style_ref();
                                        if st.get_layout().get_display() == Display::Flex {
                                            let tr: Transform2D = st.get_paint().get_transform();
                                            (
                                                st.get_paint().get_opacity().clamp(0.0, 1.0),
                                                tr.get_translate_x(),
                                                tr.get_translate_y(),
                                                tr.get_scale_x().clamp(0.5, 1.0),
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
                            if let Some(n) = tree.get_node_mut(menu) {
                                let st: &mut Style = n.get_mut_style();
                                let _: &mut LayoutStyle =
                                    st.get_mut_layout().set_display(Display::Flex);
                                let _: &mut PaintStyle =
                                    st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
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
                            let (cur_opacity, cur_tx, cur_ty, cur_scale): (f32, f32, f32, f32) =
                                tree.get_node(menu)
                                    .map(|n: &SceneNode| {
                                        let paint: PaintStyle = n.style_ref().get_paint();
                                        let tr: Transform2D = paint.get_transform();
                                        (
                                            paint.get_opacity().clamp(0.0, 1.0),
                                            tr.get_translate_x(),
                                            tr.get_translate_y(),
                                            tr.get_scale_x().clamp(0.5, 1.0),
                                        )
                                    })
                                    .unwrap_or((1.0, 0.0, 0.0, 1.0));
                            if let Some(n) = tree.get_node_mut(menu) {
                                let _: &mut PaintStyle = n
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
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for (idx, &row_id) in owned_nodes.iter().skip(1).take(options.len()).enumerate() {
                    let (hov_bg, _): (Color, Color) = Self::option_colors(p, idx == init_sel, true);
                    if let Some(n) = tree.get_node_mut(row_id) {
                        let mut hover_p: PaintStyle = n.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_p.set_background(Some(hov_bg));
                        let _: &mut SceneNode = n.set_hover_style(Some(hover_p));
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
        let g: ThemeGeometry = init_tok.get_geometry();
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
            let paint_star = move |bounds: Rect, dl: &mut DisplayList| {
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
                for i in 0..10 {
                    let a0: f32 = (i as f32) * (TAU / 10.0) - FRAC_PI_2;
                    let a1: f32 = ((i + 1) as f32) * (TAU / 10.0) - FRAC_PI_2;
                    let r0: f32 = if i % 2 == 0 { outer_r } else { inner_r };
                    let r1: f32 = if i % 2 == 0 { inner_r } else { outer_r };
                    let (s0, c0): (f32, f32) = a0.sin_cos();
                    let (s1, c1): (f32, f32) = a1.sin_cos();
                    dl.push(DrawCommand::Triangle {
                        p0: center,
                        p1: Point::new(cx + c0 * r0, cy + s0 * r0),
                        p2: Point::new(cx + c1 * r1, cy + s1 * r1),
                        color: col,
                    });
                }
            };
            let cell: NodeId = view! {
                row {
                    style: {
                        padding: Edges::all(2.0)
                        radius: g.get_radius_sm()
                        cursor: CursorIcon::Pointer
                    }
                    role: A11yRole::Button
                    a11y_label: format!("Rate {star_idx} of {max_s}")
                    on_click: on_rate
                    canvas {
                        node_ref: star_canvas
                        style: {
                            width: Length::Px(20.0)
                            height: Length::Px(20.0)
                        }
                        painter: paint_star
                    }
                }
            };
            star_cells.push(cell);
            badges.push(star_canvas);
        }
        let row: NodeId = view! {
            row {
                style: {
                    align: AlignItems::Center
                    gap: SPACE_XS
                }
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
                        for b in badges.iter().copied() {
                            tree.mark_dirty(b, DIRTY_PAINT);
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
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let bg_surface: SurfaceColors = p.surface(SurfaceRole::Background);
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
        let border_w: f32 = g.get_border_width();
        let mut preview: NodeId = NodeId::default();
        let mut swatch_row: NodeId = NodeId::default();
        let swatch_nodes: Vec<NodeId> = swatches
            .iter()
            .copied()
            .map(|swatch_color: Color| {
                let active: bool = init_color == swatch_color;
                let swatch_label: String = format!(
                    "#{:02X}{:02X}{:02X}",
                    swatch_color.get_r(),
                    swatch_color.get_g(),
                    swatch_color.get_b()
                );
                let on_pick = move |_: &UiEvent| {
                    let _: bool = sig.set_if_changed(swatch_color);
                };
                view! {
                    view {
                        style: {
                            width: Length::Px(26.0)
                            height: Length::Px(26.0)
                            radius: g.get_radius_sm()
                            overflow: Overflow::Hidden
                            background: swatch_color
                            border: (if active { 2.0 } else { border_w }, if active { p.get_foreground() } else { p.get_border() })
                            cursor: CursorIcon::Pointer
                        }
                        role: A11yRole::Button
                        a11y_label: swatch_label
                        on_click: on_pick
                    }
                }
            })
            .collect();
        let hex_text = move || -> String {
            let c: Color = sig.get();
            format!("#{:02X}{:02X}{:02X}", c.get_r(), c.get_g(), c.get_b())
        };
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                row {
                    style: {
                        align: AlignItems::Center
                        gap: SPACE_SM
                    }
                    view {
                        node_ref: preview
                        style: {
                            width: Length::Px(24.0)
                            height: Length::Px(24.0)
                            radius: g.get_radius_sm()
                            overflow: Overflow::Hidden
                            background: init_color
                            border: (border_w, p.get_border())
                        }
                    }
                    text {
                        style: {
                            font_family: FontFamily::Monospace
                            font_size: 13.0
                            font_weight: FontWeight::Medium
                            color: bg_surface.get_fg()
                        }
                        { hex_text }
                    }
                }
                row {
                    node_ref: swatch_row
                    style: {
                        flex_wrap: FlexWrap::Wrap
                        width: Length::Percent(100.0)
                        gap: SPACE_XS
                    }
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
        let swatch_dirty: u16 = if (border_w - 2.0).abs() > f32::EPSILON {
            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            dirty_l | DIRTY_PAINT
        } else {
            DIRTY_PAINT
        };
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
                let active_border: Border = Border::new(2.0, live_p.get_foreground());
                let idle_border: Border = Border::new(live_bw, live_p.get_border());
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(preview) {
                            let _: &mut PaintStyle = n
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_color))
                                .set_border(idle_border);
                            tree.mark_dirty(preview, DIRTY_PAINT);
                        }
                        for (idx, col) in swatches.iter().copied().enumerate() {
                            if let Some(&sid) = swatch_nodes.get(idx)
                                && let Some(n) = tree.get_node_mut(sid)
                            {
                                let next_border: Border = if col == next_color {
                                    active_border
                                } else {
                                    idle_border
                                };
                                let _: &mut PaintStyle = n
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
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let sig: Signal<(u8, u8)> = self.get_value();
        let time_readout_text = move || -> String {
            let (hh, mm): (u8, u8) = sig.get();
            format!("{:02}:{:02}", hh % 24, mm % 60)
        };
        let on_hour_dec = move |_: &UiEvent| {
            let _: bool = sig.update(|v: &mut (u8, u8)| {
                let h: u8 = v.0 % 24;
                v.0 = if h == 0 { 23 } else { h - 1 };
            });
        };
        let on_hour_inc = move |_: &UiEvent| {
            let _: bool = sig.update(|v: &mut (u8, u8)| {
                v.0 = ((v.0 % 24) + 1) % 24;
            });
        };
        let on_min_dec = move |_: &UiEvent| {
            let _: bool = sig.update(|v: &mut (u8, u8)| {
                v.1 = ((v.1 % 60) + 55) % 60;
            });
        };
        let on_min_inc = move |_: &UiEvent| {
            let _: bool = sig.update(|v: &mut (u8, u8)| {
                v.1 = ((v.1 % 60) + 5) % 60;
            });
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
                    .sm()
                    .on_click(on_preset)
                    .mount()
            })
            .collect();
        let mut preset_row: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                row {
                    style: {
                        flex_wrap: FlexWrap::Wrap
                        align: AlignItems::Center
                        gap: SPACE_XS
                    }
                    text {
                        style: {
                            font_size: 11.0
                            color: p.get_muted_foreground()
                        }
                        { TIME_HOUR_LABEL }
                    }
                    EuvButton {
                        label: STEP_MINUS.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_hour_dec
                    }
                    EuvButton {
                        label: STEP_PLUS.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_hour_inc
                    }
                    row {
                        style: {
                            height: Length::Px(g.get_control_sm())
                            min_width: Length::Px(76.0)
                            flex_shrink: 0.0
                            padding: Edges::symmetric(0.0, SPACE_MD)
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            background: card_surface.get_bg()
                            border: (g.get_border_width(), card_surface.get_border())
                            radius: g.get_radius_sm()
                            overflow: Overflow::Hidden
                        }
                        text {
                            style: {
                                font_family: FontFamily::Monospace
                                font_size: 14.0
                                font_weight: FontWeight::SemiBold
                                color: card_surface.get_fg()
                                text_align: TextAlign::Center
                                text_overflow: TextOverflow::Clip
                            }
                            { time_readout_text }
                        }
                    }
                    EuvButton {
                        label: STEP_MINUS.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_min_dec
                    }
                    EuvButton {
                        label: STEP_PLUS.to_string()
                        tokens: tokens
                        outline()
                        sm()
                        on_click: on_min_inc
                    }
                    text {
                        style: {
                            font_size: 11.0
                            color: p.get_muted_foreground()
                        }
                        { TIME_MIN_LABEL }
                    }
                }
                row {
                    node_ref: preset_row
                    style: {
                        flex_wrap: FlexWrap::Wrap
                        width: Length::Percent(100.0)
                        gap: SPACE_XS
                    }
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
    /// - `S` - Placeholder string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated tag input.
    #[must_use]
    pub fn placeholder<S>(mut self, placeholder: S) -> Self
    where
        S: Into<String>,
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
                        let _: bool = tags_sig.update(|list: &mut Vec<String>| {
                            if idx < list.len() {
                                let _: String = list.remove(idx);
                            }
                        });
                    };
                    view! {
                        row {
                            style: {
                                justify: JustifyContent::Center
                                align: AlignItems::Center
                                padding: Edges::symmetric(SPACE_XS, SPACE_SM)
                                gap: 6.0
                                background: chip_surface.get_bg()
                                border: (live_g.get_border_width(), chip_surface.get_border())
                                radius: RADIUS_PILL
                                overflow: Overflow::Hidden
                                cursor: CursorIcon::Pointer
                            }
                            on_click: on_remove
                            text {
                                style: {
                                    font_size: 12.0
                                    font_weight: FontWeight::Medium
                                    color: chip_surface.get_fg()
                                    text_align: TextAlign::Center
                                }
                                { format!("{tag}  x") }
                            }
                        }
                    }
                })
                .collect()
        };
        let on_add_tag = move |_: &UiEvent| {
            let raw: String = draft.get_untracked().trim().to_string();
            if !raw.is_empty() {
                let _: bool = tags_sig.update(|list: &mut Vec<String>| {
                    if !list.iter().any(|existing: &String| existing == &raw) {
                        list.push(raw.clone());
                    }
                });
                let _: bool = draft.set_if_changed(String::new());
            }
        };
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                row {
                    style: {
                        flex_wrap: FlexWrap::Wrap
                        width: Length::Percent(100.0)
                        gap: SPACE_XS
                    }
                    bind_children: build_chips
                }
                row {
                    style: {
                        width: Length::Percent(100.0)
                        align: AlignItems::Center
                        gap: SPACE_XS
                    }
                    column {
                        style: {
                            flex_grow: 1.0
                            min_width: Length::Px(80.0)
                        }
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
