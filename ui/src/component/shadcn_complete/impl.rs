use super::*;

/// Declarative `#[component]` implementation for `EuvChart`.
#[component]
/// Inherent implementation of [`EuvChart`].
impl EuvChart {
    /// Renders `EuvChart` into the ambient framework-managed `Context`.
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
        let kind: EuvChartKind = self.get_kind();
        let Self { title, data, .. } = self.clone();
        let plot_data: Vec<EuvChartPoint> = data;
        let paint_chart = move |bounds: Rect, dl: &mut DisplayList| {
            if plot_data.is_empty() {
                return;
            }
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let bar_color: Color = live_p.get_primary();
            let grid_color: Color = live_p.get_border();
            let label_color: Color = live_p.get_muted_foreground();
            let radius_sm: f32 = live_g.get_radius_sm();
            let max_val: f32 = plot_data
                .iter()
                .map(EuvChartPoint::get_value)
                .fold(1.0_f32, f32::max);
            let pad_x: f32 = 12.0;
            let pad_top: f32 = 10.0;
            let pad_bottom: f32 = 24.0;
            let plot_w: f32 = (bounds.get_width() - pad_x * 2.0).max(40.0);
            let plot_h: f32 = (bounds.get_height() - pad_top - pad_bottom).max(30.0);
            for step in 0..=3 {
                let gy: f32 = bounds.get_y() + pad_top + plot_h * (step as f32) / 3.0;
                dl.push(DrawCommand::Line {
                    from: Point::new(bounds.get_x() + pad_x, gy),
                    to: Point::new(bounds.get_x() + pad_x + plot_w, gy),
                    color: grid_color.multiply_alpha(0.6),
                    width: 1.0,
                });
            }
            let count: usize = plot_data.len();
            let slot_w: f32 = plot_w / (count as f32);
            let mut prev_pt: Option<Point> = None;
            for (i, pt) in plot_data.iter().enumerate() {
                let frac: f32 = (pt.get_value() / max_val).clamp(0.0, 1.0);
                let cx: f32 = bounds.get_x() + pad_x + slot_w * ((i as f32) + 0.5);
                let cy: f32 = bounds.get_y() + pad_top + plot_h * (1.0 - frac);
                let base_y: f32 = bounds.get_y() + pad_top + plot_h;
                match kind {
                    EuvChartKind::Bar => {
                        let bw: f32 = (slot_w * 0.56).clamp(6.0, 36.0);
                        let bh: f32 = (base_y - cy).max(3.0);
                        dl.push(DrawCommand::FillRoundedRect {
                            rect: Rect::new(cx - bw * 0.5, cy, bw, bh),
                            color: bar_color,
                            radius: CornerRadius::new(radius_sm, radius_sm, 0.0, 0.0),
                            border: Border::default(),
                        });
                    }
                    EuvChartKind::Line | EuvChartKind::Area => {
                        let cur: Point = Point::new(cx, cy);
                        if let Some(prev) = prev_pt {
                            if kind == EuvChartKind::Area {
                                let area_col: Color = bar_color.multiply_alpha(0.22);
                                dl.push(DrawCommand::Triangle {
                                    p0: prev,
                                    p1: cur,
                                    p2: Point::new(cur.get_x(), base_y),
                                    color: area_col,
                                });
                                dl.push(DrawCommand::Triangle {
                                    p0: prev,
                                    p1: Point::new(cur.get_x(), base_y),
                                    p2: Point::new(prev.get_x(), base_y),
                                    color: area_col,
                                });
                            }
                            dl.push(DrawCommand::Line {
                                from: prev,
                                to: cur,
                                color: bar_color,
                                width: 2.5,
                            });
                        }
                        dl.push(DrawCommand::Circle {
                            center: cur,
                            radius: 3.5,
                            color: bar_color,
                        });
                        prev_pt = Some(cur);
                    }
                }
                let mut lbl_st: TextStyle = TextStyle::default();
                lbl_st.set_font_size(10.0).set_color(label_color);
                dl.push(DrawCommand::TextRun {
                    rect: Rect::new(cx - slot_w * 0.45, base_y + 6.0, slot_w * 0.9, 14.0),
                    text: pt.get_label().clone(),
                    style: lbl_st,
                });
            }
        };
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::all(SPACE_LG)
                    gap: SPACE_SM
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_lg()
                    overflow: Overflow::Hidden
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 14.0
                        font_weight: FontWeight::SemiBold
                        color: p.get_card_foreground()
                    }
                    { title }
                }
                canvas {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(150.0)
                    }
                    painter: paint_chart
                }
            }
        }
    }
}

/// Fluent search query and placeholder builders for `EuvCombobox`.
impl EuvCombobox {
    /// Sets the search input placeholder text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source combobox.
    /// - `S` - Search input placeholder string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated combobox.
    #[must_use]
    pub fn placeholder<S>(mut self, placeholder: S) -> Self
    where
        S: Into<String>,
    {
        self.set_placeholder(placeholder.into());
        self
    }

    /// Binds an external reactive query signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source combobox.
    /// - `Signal<String>` - Controlled search query signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated combobox.
    #[must_use]
    pub fn query(mut self, query: Signal<String>) -> Self {
        self.set_query(Some(query));
        self
    }
}

/// Declarative `#[component]` implementation for `EuvCombobox`.
#[component]
/// Inherent implementation of [`EuvCombobox`].
impl EuvCombobox {
    /// Renders `EuvCombobox` into the ambient framework-managed `Context`.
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
        let Self {
            placeholder,
            options,
            query: query_opt,
            selected,
            open,
            tokens,
        } = self;
        let base_tokens: ThemeTokens = *tokens;
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<usize> = *selected;
        let open: Signal<bool> = *open;
        let query: Signal<String> = query_opt.unwrap_or_else(|| Signal::new(String::new()));
        let resolved_ph: String = if placeholder.is_empty() {
            COMBOBOX_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let opts_shared: Rc<[String]> = Rc::from(options.as_slice());
        let opts_trigger: Rc<[String]> = Rc::clone(&opts_shared);
        let opts_filter: Rc<[String]> = opts_shared;
        let init_open: bool = open.get_untracked();
        let mut panel: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = open.update(|v: &mut bool| *v = !*v);
        };
        let trigger_text = move || -> String {
            let idx: usize = selected.get();
            opts_trigger
                .get(idx)
                .cloned()
                .unwrap_or_else(|| COMBOBOX_EMPTY_SELECTION.to_string())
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
        let build_filtered = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let accent: SurfaceColors = live_p.surface(SurfaceRole::Accent);
            let card: SurfaceColors = live_p.surface(SurfaceRole::Card);
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
            let q: String = query.get();
            let q_ascii: bool = q.is_ascii();
            let needle_unicode: String = if q_ascii || q.is_empty() {
                String::new()
            } else {
                q.to_lowercase()
            };
            let cur_sel: usize = selected.get();
            let mut nodes: Vec<NodeId> = Vec::with_capacity(opts_filter.len());
            for (idx, opt) in opts_filter.iter().enumerate() {
                if !q.is_empty() {
                    let matched: bool = if q_ascii {
                        contains_ascii_ignore_case(opt.as_str(), q.as_str())
                    } else {
                        opt.to_lowercase().contains(&needle_unicode)
                    };
                    if !matched {
                        continue;
                    }
                }
                let is_sel: bool = idx == cur_sel;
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
                let row_label: String = if is_sel {
                    format!("* {opt}")
                } else {
                    opt.clone()
                };
                let on_pick = move |_: &UiEvent| {
                    let _: bool = selected.set_if_changed(idx);
                    let _: bool = open.set_if_changed(false);
                };
                nodes.push(view! {
                    row {
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(live_g.get_control_sm())
                            padding: Edges::symmetric(0.0, SPACE_SM)
                            align: AlignItems::Center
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
                            { row_label }
                        }
                    }
                });
            }
            nodes
        };
        let wrap: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                row {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(g.get_control_md())
                        padding: Edges::symmetric(0.0, SPACE_MD)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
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
                            color: p.get_foreground()
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { trigger_text }
                    }
                    canvas {
                        style: {
                            width: Length::Px(12.0)
                            height: Length::Px(12.0)
                            flex_shrink: 0.0
                        }
                        painter: paint_chevron
                    }
                }
                column {
                    node_ref: panel
                    style: {
                        display: if init_open { Display::Flex } else { Display::None }
                        width: Length::Percent(100.0)
                        padding: Edges::all(CONTROL_INSET)
                        gap: CONTROL_INSET
                        background: p.get_card()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_lg()
                        shadow: g.get_shadow_md()
                        overflow: Overflow::Hidden
                    }
                    EuvInput {
                        value: query
                        placeholder: resolved_ph
                        tokens: init_tok
                    }
                    column {
                        style: {
                            width: Length::Percent(100.0)
                            gap: CONTROL_INSET
                        }
                        bind_children: build_filtered
                    }
                }
            }
        };
        let handle_panel: SceneHandle = ctx.get_scene().clone();
        let prev_open: Cell<bool> = Cell::new(init_open);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, COMBOBOX_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
            Effect::new(move || {
                let is_open: bool = open.get();
                if prev_open.replace(is_open) == is_open {
                    return;
                }
                if is_open {
                    handle_panel.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty, was_hidden): (f32, f32, bool) = tree
                                .get_node(panel)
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
                                .unwrap_or((0.0, -6.0, true));
                            let start_op: f32 = if was_hidden { 0.0 } else { cur_op };
                            let start_ty: f32 = if was_hidden { -6.0 } else { cur_ty };
                            tree.cancel_subtree_transitions(panel);
                            if let Some(n) = tree.get_node_mut(panel) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(panel, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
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
                    handle_panel.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty): (f32, f32) = tree
                                .get_node(panel)
                                .map(|n: &SceneNode| {
                                    let paint: PaintStyle = n.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(panel);
                            if let Some(n) = tree.get_node_mut(panel) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            tree.mark_dirty(panel, DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    panel,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, -6.0),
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
                tree.attach_scope(panel, scope);
            },
            (),
        );
        wrap
    }
}

/// Fluent controlled-state builders for `EuvDataTable`.
impl EuvDataTable {
    /// Binds a controlled search filter signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data table.
    /// - `Signal<String>` - Controlled filter text signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data table.
    #[must_use]
    pub fn filter(mut self, filter: Signal<String>) -> Self {
        self.set_filter(Some(filter));
        self
    }

    /// Binds a controlled ascending/descending sort direction signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data table.
    /// - `Signal<bool>` - Controlled ascending sort flag signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data table.
    #[must_use]
    pub fn sort_ascending(mut self, sort_ascending: Signal<bool>) -> Self {
        self.set_sort_ascending(Some(sort_ascending));
        self
    }

    /// Binds a controlled selected row index signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source data table.
    /// - `Signal<Option<usize>>` - Controlled selected row signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated data table.
    #[must_use]
    pub fn selected_row(mut self, selected_row: Signal<Option<usize>>) -> Self {
        self.set_selected_row(Some(selected_row));
        self
    }
}

/// Declarative `#[component]` implementation for `EuvDataTable`.
#[component]
/// Inherent implementation of [`EuvDataTable`].
impl EuvDataTable {
    /// Renders `EuvDataTable` into the ambient framework-managed `Context`.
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
        let Self {
            headers,
            rows,
            filter: filter_opt,
            sort_ascending: sort_opt,
            selected_row: sel_opt,
            tokens,
        } = self;
        let base_tokens: ThemeTokens = *tokens;
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let filter: Signal<String> = filter_opt.unwrap_or_else(|| Signal::new(String::new()));
        let sort_asc: Signal<bool> = sort_opt.unwrap_or_else(|| Signal::new(true));
        let sort_col: Signal<usize> = Signal::new(0);
        let sel_row: Signal<Option<usize>> = sel_opt.unwrap_or_else(|| Signal::new(None));
        let init_sel: Option<usize> = sel_row.get_untracked();
        let row_count: usize = rows.len();
        let (col_widths, total_w): (Vec<f32>, f32) =
            compute_data_table_column_widths(headers, rows);
        let col_count: usize = col_widths.len();
        let safe_total_w: f32 = total_w.max(1.0);
        let mut sorted_asc_cols: Vec<Vec<usize>> = Vec::with_capacity(col_count.max(1));
        let mut sorted_desc_cols: Vec<Vec<usize>> = Vec::with_capacity(col_count.max(1));
        for ci in 0..col_count.max(1) {
            let mut asc_idx: Vec<usize> = (0..row_count).collect();
            asc_idx.sort_by(|a: &usize, b: &usize| {
                let ka: &str = rows[*a].get(ci).map(String::as_str).unwrap_or("");
                let kb: &str = rows[*b].get(ci).map(String::as_str).unwrap_or("");
                compare_data_table_cells(ka, kb).then_with(|| a.cmp(b))
            });
            let mut desc_idx: Vec<usize> = (0..row_count).collect();
            desc_idx.sort_by(|a: &usize, b: &usize| {
                let ka: &str = rows[*a].get(ci).map(String::as_str).unwrap_or("");
                let kb: &str = rows[*b].get(ci).map(String::as_str).unwrap_or("");
                compare_data_table_cells(kb, ka).then_with(|| a.cmp(b))
            });
            sorted_asc_cols.push(asc_idx);
            sorted_desc_cols.push(desc_idx);
        }
        let total_search_bytes: usize = rows
            .iter()
            .map(|r: &Vec<String>| {
                r.iter().map(String::len).sum::<usize>() + r.len().saturating_sub(1)
            })
            .sum();
        let mut search_arena: Vec<u8> = Vec::with_capacity(total_search_bytes);
        let mut row_offsets: Vec<usize> = Vec::with_capacity(row_count + 1);
        let mut row_unicode_search: Vec<String> = Vec::with_capacity(row_count);
        row_offsets.push(0);
        for row_cells in rows.iter() {
            let mut joined_lower: String = String::new();
            for (c_idx, cell) in row_cells.iter().enumerate() {
                if c_idx > 0 {
                    search_arena.push(0xFF);
                    joined_lower.push('\u{001F}');
                }
                for byte in cell.bytes() {
                    search_arena.push(byte.to_ascii_lowercase());
                }
                if cell.is_ascii() {
                    joined_lower.push_str(&cell.to_ascii_lowercase());
                } else {
                    joined_lower.push_str(&cell.to_lowercase());
                }
            }
            row_offsets.push(search_arena.len());
            row_unicode_search.push(joined_lower);
        }
        let mut table_box: NodeId = NodeId::default();
        let on_toggle_sort = move |_: &UiEvent| {
            let _: bool = sort_asc.update(|v: &mut bool| *v = !*v);
        };
        let wrap: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                row {
                    style: {
                        flex_wrap: FlexWrap::Wrap
                        width: Length::Percent(100.0)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                    }
                    column {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(160.0)
                        }
                        EuvInput {
                            value: filter
                            placeholder: DATATABLE_FILTER_PLACEHOLDER.to_string()
                            tokens: init_tok
                        }
                    }
                    EuvButton {
                        label: DATATABLE_SORT_LABEL.to_string()
                        tokens: init_tok
                        outline()
                        on_click: on_toggle_sort
                    }
                }
                scroll {
                    style: {
                        Style::default().column()
                        align: AlignItems::Start
                        width: Length::Percent(100.0)
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                    }
                    column {
                        node_ref: table_box
                        style: {
                            min_width: Length::Px(safe_total_w)
                            width: Length::Percent(100.0)
                            flex_shrink: 0.0
                            background: p.get_card()
                            overflow: Overflow::Hidden
                        }
                    }
                }
            }
        };
        let muted_surface: SurfaceColors = p.surface(SurfaceRole::Muted);
        let card_surface: SurfaceColors = p.surface(SurfaceRole::Card);
        let accent_surface: SurfaceColors = p.surface(SurfaceRole::Accent);
        let mut header_row_style: Style = Style::default();
        header_row_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_align_items(AlignItems::Stretch)
            .set_overflow(Overflow::Hidden);
        header_row_style
            .get_mut_paint()
            .set_background(Some(muted_surface.get_bg()));
        let mut cell_styles: Vec<Style> = Vec::with_capacity(col_count);
        for &cw in col_widths.iter() {
            let pct: f32 = (cw / safe_total_w) * 100.0;
            let mut st: Style = Style::default();
            st.get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_width(Length::Percent(pct))
                .set_min_width(Length::Px(cw))
                .set_flex_shrink(0.0)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            cell_styles.push(st);
        }
        let mut header_text_style: Style = Style::default();
        header_text_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        header_text_style
            .get_mut_text()
            .set_font_size(12.0)
            .set_weight(FontWeight::SemiBold)
            .set_color(muted_surface.get_fg())
            .set_overflow(TextOverflow::Wrap);
        let mut data_row_style: Style = Style::default();
        data_row_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_align_items(AlignItems::Stretch)
            .set_overflow(Overflow::Hidden);
        data_row_style
            .get_mut_paint()
            .set_background(Some(card_surface.get_bg()))
            .set_cursor(CursorIcon::Pointer);
        let mut data_text_style: Style = Style::default();
        data_text_style
            .get_mut_layout()
            .set_width(Length::Percent(100.0));
        data_text_style
            .get_mut_text()
            .set_font_size(13.0)
            .set_color(card_surface.get_fg())
            .set_overflow(TextOverflow::Wrap);
        let handle: SceneHandle = ctx.get_scene().clone();
        let (header_row, header_txts, row_nodes_vec, row_cell_txts_vec): (
            NodeId,
            Vec<NodeId>,
            Vec<NodeId>,
            Vec<Vec<NodeId>>,
        ) = handle.with_write(
            |tree: &mut SceneTree| {
                let header_id: NodeId = tree.create_view(header_row_style);
                let mut cell_buf: Vec<NodeId> = Vec::with_capacity(col_count);
                let mut hdr_txts: Vec<NodeId> = Vec::with_capacity(col_count);
                for (ci, &cell_style) in cell_styles.iter().enumerate() {
                    let h: &str = headers.get(ci).map(String::as_str).unwrap_or("");
                    let mut hdr_cell_st: Style = cell_style;
                    hdr_cell_st.get_mut_paint().set_cursor(CursorIcon::Pointer);
                    let cell_id: NodeId = tree.create_view(hdr_cell_st);
                    let click_hdr: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
                        let cur_col: usize = sort_col.get_untracked();
                        if cur_col == ci {
                            let _: bool = sort_asc.update(|v: &mut bool| *v = !*v);
                        } else {
                            let _: bool = sort_col.set_if_changed(ci);
                            let _: bool = sort_asc.set_if_changed(true);
                        }
                    }));
                    if let Some(cell_node) = tree.get_node_mut(cell_id) {
                        cell_node.get_mut_handlers().set_on_click(Some(click_hdr));
                        cell_node.get_mut_interaction().set_focusable(true);
                    }
                    let txt_id: NodeId = tree.create_text(h.to_string(), header_text_style);
                    tree.append_child(cell_id, txt_id);
                    hdr_txts.push(txt_id);
                    cell_buf.push(cell_id);
                }
                tree.append_children(header_id, &cell_buf);
                let mut built_rows: Vec<NodeId> = Vec::with_capacity(row_count);
                let mut built_row_txts: Vec<Vec<NodeId>> = Vec::with_capacity(row_count);
                for (orig_idx, r) in rows.iter().enumerate() {
                    let is_sel: bool = init_sel == Some(orig_idx);
                    let surf: SurfaceColors = if is_sel { accent_surface } else { card_surface };
                    let mut row_st: Style = data_row_style;
                    row_st.get_mut_paint().set_background(Some(surf.get_bg()));
                    let mut cell_txt_st: Style = data_text_style;
                    cell_txt_st.get_mut_text().set_color(surf.get_fg());
                    let row_id: NodeId = tree.create_view(row_st);
                    let click_cb: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
                        let _: bool = sel_row.set_if_changed(Some(orig_idx));
                    }));
                    if let Some(row_node) = tree.get_node_mut(row_id) {
                        row_node.get_mut_handlers().set_on_click(Some(click_cb));
                        row_node.get_mut_interaction().set_focusable(true);
                    }
                    cell_buf.clear();
                    let mut row_txts: Vec<NodeId> = Vec::with_capacity(col_count);
                    for (ci, &cell_style) in cell_styles.iter().enumerate() {
                        let cell_txt: &str = r.get(ci).map(String::as_str).unwrap_or("");
                        let cell_id: NodeId = tree.create_view(cell_style);
                        let txt_id: NodeId = tree.create_text(cell_txt.to_string(), cell_txt_st);
                        tree.append_child(cell_id, txt_id);
                        row_txts.push(txt_id);
                        cell_buf.push(cell_id);
                    }
                    tree.append_children(row_id, &cell_buf);
                    built_rows.push(row_id);
                    built_row_txts.push(row_txts);
                }
                let mut owned: Vec<NodeId> =
                    Vec::with_capacity(1 + hdr_txts.len() + row_count * (1 + col_count));
                owned.push(header_id);
                owned.extend(hdr_txts.iter().copied());
                for (row_id, txts) in built_rows.iter().copied().zip(built_row_txts.iter()) {
                    owned.push(row_id);
                    owned.extend(txts.iter().copied());
                }
                mark_theme_owned(tree, owned.as_slice());
                (header_id, hdr_txts, built_rows, built_row_txts)
            },
            (NodeId::default(), Vec::new(), Vec::new(), Vec::new()),
        );
        let row_nodes: Rc<Vec<NodeId>> = Rc::new(row_nodes_vec);
        let handle_rows: SceneHandle = handle.clone();
        let handle_sel: SceneHandle = handle.clone();
        let handle_cleanup: SceneHandle = handle.clone();
        let row_nodes_filter: Rc<Vec<NodeId>> = Rc::clone(&row_nodes);
        let row_nodes_sel: Rc<Vec<NodeId>> = Rc::clone(&row_nodes);
        let row_nodes_cleanup: Rc<Vec<NodeId>> = Rc::clone(&row_nodes);
        let prev_sel_theme: Cell<(Option<usize>, ThemeKey)> = Cell::new((init_sel, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            on_cleanup(move || {
                handle_cleanup.with_write(
                    |tree: &mut SceneTree| {
                        for row_id in row_nodes_cleanup.iter().copied() {
                            if tree.get_node(row_id).is_some() {
                                tree.dispose_subtree(row_id);
                            }
                        }
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let next_sel: Option<usize> = sel_row.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_key): (Option<usize>, ThemeKey) =
                    prev_sel_theme.replace((next_sel, tok.key()));
                if old_sel == next_sel && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_muted: SurfaceColors = live_p.surface(SurfaceRole::Muted);
                let live_card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let live_accent: SurfaceColors = live_p.surface(SurfaceRole::Accent);
                let theme_changed: bool = old_key != tok.key();
                handle_sel.with_write(
                    |tree: &mut SceneTree| {
                        if theme_changed {
                            if let Some(n) = tree.get_node_mut(header_row) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_muted.get_bg()));
                                tree.mark_dirty(header_row, DIRTY_PAINT);
                            }
                            for &htxt in header_txts.iter() {
                                if let Some(n) = tree.get_node_mut(htxt) {
                                    n.get_mut_style()
                                        .get_mut_text()
                                        .set_color(live_muted.get_fg());
                                    tree.mark_dirty(htxt, DIRTY_PAINT);
                                }
                            }
                            for (idx, &row_id) in row_nodes_sel.iter().enumerate() {
                                let surf: SurfaceColors = if next_sel == Some(idx) {
                                    live_accent
                                } else {
                                    live_card
                                };
                                if let Some(n) = tree.get_node_mut(row_id) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(surf.get_bg()));
                                    tree.mark_dirty(row_id, DIRTY_PAINT);
                                }
                                if let Some(txts) = row_cell_txts_vec.get(idx) {
                                    for &txt_id in txts.iter() {
                                        if let Some(n) = tree.get_node_mut(txt_id) {
                                            n.get_mut_style()
                                                .get_mut_text()
                                                .set_color(surf.get_fg());
                                            tree.mark_dirty(txt_id, DIRTY_PAINT);
                                        }
                                    }
                                }
                            }
                        } else {
                            if let Some(prev_idx) = old_sel
                                && let Some(&prev_node) = row_nodes_sel.get(prev_idx)
                            {
                                if let Some(n) = tree.get_node_mut(prev_node) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(live_card.get_bg()));
                                    tree.mark_dirty(prev_node, DIRTY_PAINT);
                                }
                                if let Some(txts) = row_cell_txts_vec.get(prev_idx) {
                                    for &txt_id in txts.iter() {
                                        if let Some(n) = tree.get_node_mut(txt_id) {
                                            n.get_mut_style()
                                                .get_mut_text()
                                                .set_color(live_card.get_fg());
                                            tree.mark_dirty(txt_id, DIRTY_PAINT);
                                        }
                                    }
                                }
                            }
                            if let Some(next_idx) = next_sel
                                && let Some(&next_node) = row_nodes_sel.get(next_idx)
                            {
                                if let Some(n) = tree.get_node_mut(next_node) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(live_accent.get_bg()));
                                    tree.mark_dirty(next_node, DIRTY_PAINT);
                                }
                                if let Some(txts) = row_cell_txts_vec.get(next_idx) {
                                    for &txt_id in txts.iter() {
                                        if let Some(n) = tree.get_node_mut(txt_id) {
                                            n.get_mut_style()
                                                .get_mut_text()
                                                .set_color(live_accent.get_fg());
                                            tree.mark_dirty(txt_id, DIRTY_PAINT);
                                        }
                                    }
                                }
                            }
                        }
                    },
                    (),
                );
            });
            let mut next_children: Vec<NodeId> = Vec::with_capacity(row_count + 1);
            let mut q_heap: Vec<u8> = Vec::new();
            Effect::new(move || {
                let asc: bool = sort_asc.get();
                let active_col: usize = sort_col.get().min(sorted_asc_cols.len().saturating_sub(1));
                let mut q_stack: [u8; 128] = [0u8; 128];
                let mut unicode_needle: Option<String> = None;
                let stack_len: Option<usize> = filter
                    .with(|q_raw: &String| -> Option<usize> {
                        if !q_raw.is_ascii() {
                            unicode_needle = Some(q_raw.to_lowercase());
                            return Some(0);
                        }
                        if q_raw.len() <= q_stack.len() {
                            for (slot, byte) in q_stack.iter_mut().zip(q_raw.bytes()) {
                                *slot = byte.to_ascii_lowercase();
                            }
                            Some(q_raw.len())
                        } else {
                            q_heap.clear();
                            q_heap.reserve(q_raw.len());
                            for byte in q_raw.bytes() {
                                q_heap.push(byte.to_ascii_lowercase());
                            }
                            None
                        }
                    })
                    .unwrap_or(Some(0));
                let order: &[usize] = if asc {
                    sorted_asc_cols[active_col].as_slice()
                } else {
                    sorted_desc_cols[active_col].as_slice()
                };
                next_children.clear();
                next_children.push(header_row);
                if let Some(uni_q) = unicode_needle.as_deref() {
                    for &orig_idx in order.iter() {
                        if row_unicode_search[orig_idx].contains(uni_q) {
                            next_children.push(row_nodes_filter[orig_idx]);
                        }
                    }
                } else {
                    let needle: &[u8] = match stack_len {
                        Some(n) => &q_stack[..n],
                        None => q_heap.as_slice(),
                    };
                    if needle.is_empty() {
                        for &orig_idx in order.iter() {
                            next_children.push(row_nodes_filter[orig_idx]);
                        }
                    } else {
                        for &orig_idx in order.iter() {
                            let start: usize = row_offsets[orig_idx];
                            let end: usize = row_offsets[orig_idx + 1];
                            if contains_ascii_lowered_needle(&search_arena[start..end], needle) {
                                next_children.push(row_nodes_filter[orig_idx]);
                            }
                        }
                    }
                }
                handle_rows.with_write(
                    |tree: &mut SceneTree| {
                        let _: bool =
                            tree.set_children_detached(table_box, next_children.as_slice());
                    },
                    (),
                );
            })
        });
        handle.with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(table_box, scope);
            },
            (),
        );
        wrap
    }
}

/// Declarative `#[component]` implementation for `EuvDatePicker`.
#[component]
/// Inherent implementation of [`EuvDatePicker`].
impl EuvDatePicker {
    /// Renders `EuvDatePicker` into the ambient framework-managed `Context`.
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
        let selected_day: Signal<u32> = self.get_selected_day();
        let open: Signal<bool> = self.get_open();
        let Self { month_label, .. } = self.clone();
        let lbl_clone: String = month_label.clone();
        let init_open: bool = open.get_untracked();
        let mut cal_wrap: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = open.update(|v: &mut bool| *v = !*v);
        };
        let trigger_text = move || -> String {
            format!(
                "{DATEPICKER_TRIGGER_LABEL} · {lbl_clone} {}",
                selected_day.get()
            )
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
        let wrap: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                row {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(g.get_control_md())
                        padding: Edges::symmetric(0.0, SPACE_MD)
                        justify: JustifyContent::SpaceBetween
                        align: AlignItems::Center
                        gap: SPACE_SM
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                        cursor: CursorIcon::Pointer
                    }
                    role: A11yRole::Button
                    a11y_label: DATEPICKER_TRIGGER_LABEL.to_string()
                    on_click: on_toggle
                    text {
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            font_size: 14.0
                            color: p.get_foreground()
                            text_overflow: TextOverflow::Ellipsis
                        }
                        { trigger_text }
                    }
                    canvas {
                        style: {
                            width: Length::Px(12.0)
                            height: Length::Px(12.0)
                            flex_shrink: 0.0
                        }
                        painter: paint_chevron
                    }
                }
                view {
                    node_ref: cal_wrap
                    style: {
                        display: if init_open { Display::Flex } else { Display::None }
                        width: Length::Percent(100.0)
                    }
                    EuvCalendar {
                        month_label: month_label
                        days_in_month: 30
                        selected_day: selected_day
                        tokens: init_tok
                    }
                }
            }
        };
        let handle_cal: SceneHandle = ctx.get_scene().clone();
        let prev_open: Cell<bool> = Cell::new(init_open);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, DATEPICKER_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
            Effect::new(move || {
                let is_open: bool = open.get();
                if prev_open.replace(is_open) == is_open {
                    return;
                }
                if is_open {
                    handle_cal.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty, was_hidden): (f32, f32, bool) = tree
                                .get_node(cal_wrap)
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
                                .unwrap_or((0.0, -6.0, true));
                            let start_op: f32 = if was_hidden { 0.0 } else { cur_op };
                            let start_ty: f32 = if was_hidden { -6.0 } else { cur_ty };
                            tree.cancel_subtree_transitions(cal_wrap);
                            if let Some(n) = tree.get_node_mut(cal_wrap) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::Flex);
                                st.get_mut_paint().set_pointer_events(PointerEvents::Auto);
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(cal_wrap, dirty_l | DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    cal_wrap,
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
                    handle_cal.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty): (f32, f32) = tree
                                .get_node(cal_wrap)
                                .map(|n: &SceneNode| {
                                    let paint: PaintStyle = n.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(cal_wrap);
                            if let Some(n) = tree.get_node_mut(cal_wrap) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            tree.mark_dirty(cal_wrap, DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    cal_wrap,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, -6.0),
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
                tree.attach_scope(cal_wrap, scope);
            },
            (),
        );
        wrap
    }
}

/// Fluent addon builders for `EuvInputGroup`.
impl EuvInputGroup {
    /// Sets the leading prefix addon text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input group.
    /// - `S` - Prefix text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn prefix<S>(mut self, prefix: S) -> Self
    where
        S: Into<String>,
    {
        self.set_prefix(prefix.into());
        self
    }

    /// Sets the inner input placeholder text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input group.
    /// - `S` - Placeholder text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn placeholder<S>(mut self, placeholder: S) -> Self
    where
        S: Into<String>,
    {
        self.set_placeholder(placeholder.into());
        self
    }

    /// Sets the trailing suffix addon text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input group.
    /// - `S` - Suffix text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn suffix<S>(mut self, suffix: S) -> Self
    where
        S: Into<String>,
    {
        self.set_suffix(suffix.into());
        self
    }
}

/// Declarative `#[component]` implementation for `EuvInputGroup`.
#[component]
/// Inherent implementation of [`EuvInputGroup`].
impl EuvInputGroup {
    /// Renders `EuvInputGroup` into the ambient framework-managed `Context`.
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
        let muted_surface: SurfaceColors = p.surface(SurfaceRole::Muted);
        let value: Signal<String> = self.get_value();
        let Self {
            prefix,
            placeholder,
            suffix,
            ..
        } = self.clone();
        view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    align: AlignItems::Center
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                }
                if !prefix.is_empty() {
                    row {
                        style: {
                            height: Length::Px(g.get_control_md())
                            flex_shrink: 0.0
                            padding: Edges::symmetric(0.0, SPACE_SM)
                            align: AlignItems::Center
                            background: muted_surface.get_bg()
                        }
                        text {
                            style: {
                                font_size: 12.0
                                color: muted_surface.get_fg()
                            }
                            { prefix }
                        }
                    }
                    view {
                        style: {
                            width: Length::Px(g.get_border_width().max(1.0))
                            height: Length::Px(g.get_control_md())
                            flex_shrink: 0.0
                            background: p.get_border()
                        }
                    }
                }
                column {
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(40.0)
                    }
                    EuvInput {
                        value: value
                        placeholder: placeholder
                        tokens: tokens
                        borderless: true
                    }
                }
                if !suffix.is_empty() {
                    view {
                        style: {
                            width: Length::Px(g.get_border_width().max(1.0))
                            height: Length::Px(g.get_control_md())
                            flex_shrink: 0.0
                            background: p.get_border()
                        }
                    }
                    row {
                        style: {
                            height: Length::Px(g.get_control_md())
                            flex_shrink: 0.0
                            padding: Edges::symmetric(0.0, SPACE_SM)
                            align: AlignItems::Center
                            background: muted_surface.get_bg()
                        }
                        text {
                            style: {
                                font_size: 12.0
                                color: muted_surface.get_fg()
                            }
                            { suffix }
                        }
                    }
                }
            }
        }
    }
}

/// Builder helpers for `EuvItem`.
impl EuvItem {
    /// Sets the leading monogram or short tag fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source item.
    /// - `S` - Leading text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated item.
    #[must_use]
    pub fn leading<S>(mut self, leading: S) -> Self
    where
        S: Into<String>,
    {
        self.set_leading(leading.into());
        self
    }

    /// Sets the secondary muted description line fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source item.
    /// - `S` - Description string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated item.
    #[must_use]
    pub fn description<S>(mut self, description: S) -> Self
    where
        S: Into<String>,
    {
        self.set_description(description.into());
        self
    }

    /// Sets the trailing metadata caption fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source item.
    /// - `S` - Trailing label string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated item.
    #[must_use]
    pub fn trailing<S>(mut self, trailing: S) -> Self
    where
        S: Into<String>,
    {
        self.set_trailing(trailing.into());
        self
    }

    /// Attaches an interactive click handler to this item row.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source item.
    /// - `F` - Click callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive item.
    #[must_use]
    pub fn on_click<F>(mut self, handler: F) -> Self
    where
        F: FnMut(&UiEvent) + 'static,
    {
        self.set_on_click(Some(Rc::new(RefCell::new(handler))));
        self
    }
}

/// Declarative `#[component]` implementation for `EuvItem`.
#[component]
/// Inherent implementation of [`EuvItem`].
impl EuvItem {
    /// Renders `EuvItem` into the ambient framework-managed `Context`.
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
        let sec: SurfaceColors = p.surface(SurfaceRole::Secondary);
        let Self {
            leading,
            title,
            description,
            trailing,
            on_click,
            ..
        } = self.clone();
        let row_cursor: CursorIcon = if on_click.is_some() {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        };
        let row: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::symmetric(SPACE_SM, SPACE_MD)
                    gap: SPACE_MD
                    align: AlignItems::Center
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                    cursor: row_cursor
                }
                if !leading.is_empty() {
                    row {
                        style: {
                            width: Length::Px(32.0)
                            height: Length::Px(32.0)
                            flex_shrink: 0.0
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            background: sec.get_bg()
                            radius: RADIUS_PILL
                            overflow: Overflow::Hidden
                        }
                        text {
                            style: {
                                font_size: 12.0
                                font_weight: FontWeight::Bold
                                color: sec.get_fg()
                            }
                            { leading }
                        }
                    }
                }
                column {
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        gap: SPACE_XS
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: p.get_card_foreground()
                        }
                        { title }
                    }
                    if !description.is_empty() {
                        text {
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 12.0
                                color: p.get_muted_foreground()
                            }
                            { description }
                        }
                    }
                }
                if !trailing.is_empty() {
                    text {
                        style: {
                            flex_shrink: 0.0
                            font_size: 12.0
                            font_weight: FontWeight::Medium
                            color: p.get_muted_foreground()
                        }
                        { trailing }
                    }
                }
            }
        };
        if let Some(cb) = on_click {
            ctx.on_click(row, move |ev: &UiEvent| {
                if let Ok(mut f) = cb.try_borrow_mut() {
                    f(ev);
                }
            });
        }
        row
    }
}

/// Declarative `#[component]` implementation for `EuvNativeSelect`.
#[component]
/// Inherent implementation of [`EuvNativeSelect`].
impl EuvNativeSelect {
    /// Renders `EuvNativeSelect` into the ambient framework-managed `Context`.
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
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self.clone();
        let total: usize = options.len().max(1);
        let on_cycle = move |_: &UiEvent| {
            let _: bool = selected.update(|v: &mut usize| *v = (*v + 1) % total);
        };
        let label_text = move || -> String {
            let idx: usize = selected.get() % total;
            options
                .get(idx)
                .cloned()
                .unwrap_or_else(|| NATIVE_SELECT_DEFAULT_LABEL.to_string())
        };
        let paint_chevrons = move |bounds: Rect, dl: &mut DisplayList| {
            let chevron_color: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            dl.push(DrawCommand::Line {
                from: Point::new(cx - 3.5, cy - 2.0),
                to: Point::new(cx, cy - 5.0),
                color: chevron_color,
                width: 1.5,
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx, cy - 5.0),
                to: Point::new(cx + 3.5, cy - 2.0),
                color: chevron_color,
                width: 1.5,
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx - 3.5, cy + 2.0),
                to: Point::new(cx, cy + 5.0),
                color: chevron_color,
                width: 1.5,
            });
            dl.push(DrawCommand::Line {
                from: Point::new(cx, cy + 5.0),
                to: Point::new(cx + 3.5, cy + 2.0),
                color: chevron_color,
                width: 1.5,
            });
        };
        view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(g.get_control_md())
                    padding: Edges::symmetric(0.0, SPACE_MD)
                    justify: JustifyContent::SpaceBetween
                    align: AlignItems::Center
                    gap: SPACE_SM
                    background: p.get_background()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                    cursor: CursorIcon::Pointer
                }
                role: A11yRole::Button
                a11y_label: NATIVE_SELECT_A11Y_LABEL.to_string()
                on_click: on_cycle
                text {
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        font_size: 14.0
                        color: p.get_foreground()
                        text_overflow: TextOverflow::Ellipsis
                    }
                    { label_text }
                }
                canvas {
                    style: {
                        width: Length::Px(12.0)
                        height: Length::Px(14.0)
                        flex_shrink: 0.0
                    }
                    painter: paint_chevrons
                }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvNavigationMenu`.
#[component]
/// Inherent implementation of [`EuvNavigationMenu`].
impl EuvNavigationMenu {
    /// Renders `EuvNavigationMenu` into the ambient framework-managed `Context` with persistent active tab highlighting, live theme reactivity, and uniform Design Token spacing.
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
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let active: Signal<Option<usize>> = self.get_active();
        let init_active: Option<usize> = active.get_untracked();
        let Self { items, .. } = self.clone();
        let summaries: Rc<[String]> = Rc::from(
            items
                .iter()
                .map(|(_, s): &(String, String)| s.clone())
                .collect::<Vec<String>>()
                .as_slice(),
        );
        let init_bw: f32 = init_g.get_border_width().max(1.0);
        let init_bar_rad: CornerRadius = CornerRadius::all(init_g.get_radius_lg());
        let init_tab_rad: CornerRadius =
            CornerRadius::all(concentric_radius(init_g.get_radius_lg(), CONTROL_INSET));
        let init_rad_md: CornerRadius = CornerRadius::all(init_g.get_radius_md());
        let init_ctrl_h: f32 = init_g.get_control_sm();
        let init_shadow_xs: Shadow = init_g.get_shadow_xs();
        let init_primary: SurfaceColors = init_p.surface(SurfaceRole::Primary);
        let init_muted: SurfaceColors = init_p.surface(SurfaceRole::Muted);
        let init_summary: String = init_active
            .and_then(|i: usize| summaries.get(i).cloned())
            .unwrap_or_default();
        let scene: SceneHandle = ctx.get_scene().clone();
        let ([root_id, trigger_row_id, panel_id, panel_txt_id], bound_tabs): (
            [NodeId; 4],
            Vec<(NodeId, NodeId, String)>,
        ) = scene.with_write(
            |tree: &mut SceneTree| {
                let mut root_st: Style = Style::default();
                root_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Column)
                    .set_width(Length::Percent(100.0))
                    .set_row_gap(SPACE_MD)
                    .set_column_gap(SPACE_MD);
                let root: NodeId = tree.create_view(root_st);
                let mut row_st: Style = Style::default();
                row_st
                    .get_mut_layout()
                    .set_flex_direction(FlexDirection::Row)
                    .set_flex_wrap(FlexWrap::Wrap)
                    .set_width(Length::Percent(100.0))
                    .set_align_items(AlignItems::Center)
                    .set_padding(Edges::all(CONTROL_INSET))
                    .set_row_gap(CONTROL_INSET)
                    .set_column_gap(CONTROL_INSET)
                    .set_overflow(Overflow::Hidden);
                row_st
                    .get_mut_paint()
                    .set_background(Some(init_p.get_card()))
                    .set_border(Border::new(init_bw, init_p.get_border()))
                    .set_radius(init_bar_rad);
                let trigger_row: NodeId = tree.create_view(row_st);
                let mut tab_nodes: Vec<NodeId> = Vec::with_capacity(items.len());
                let mut bound: Vec<(NodeId, NodeId, String)> = Vec::with_capacity(items.len());
                for (idx, (label, _)) in items.into_iter().enumerate() {
                    let is_active: bool = init_active == Some(idx);
                    let tab_surf: SurfaceColors = if is_active { init_primary } else { init_muted };
                    let mut tab_st: Style = Style::default();
                    tab_st
                        .get_mut_layout()
                        .set_flex_direction(FlexDirection::Row)
                        .set_height(Length::Px(init_ctrl_h))
                        .set_justify_content(JustifyContent::Center)
                        .set_align_items(AlignItems::Center)
                        .set_padding(Edges::symmetric(0.0, SPACE_MD))
                        .set_overflow(Overflow::Hidden);
                    tab_st
                        .get_mut_paint()
                        .set_background(Some(tab_surf.get_bg()))
                        .set_border(Border::new(init_bw, tab_surf.get_border()))
                        .set_radius(init_tab_rad)
                        .set_shadow(if is_active {
                            Some(init_shadow_xs)
                        } else {
                            None
                        })
                        .set_cursor(CursorIcon::Pointer);
                    let tab_id: NodeId = tree.create_view(tab_st);
                    let click_cb: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
                        let cur: Option<usize> = active.get_untracked();
                        let next: Option<usize> = if cur == Some(idx) { None } else { Some(idx) };
                        let _: bool = active.set_if_changed(next);
                    }));
                    let mut tab_a11y: A11yProps = A11yProps::new(A11yRole::Tab, label.clone());
                    tab_a11y.set_checked(Some(is_active));
                    if let Some(node) = tree.get_node_mut(tab_id) {
                        node.get_mut_handlers().set_on_click(Some(click_cb));
                        node.get_mut_interaction().set_focusable(true);
                        node.set_a11y(Some(tab_a11y));
                    }
                    let mut lbl_st: Style = Style::default();
                    lbl_st
                        .get_mut_text()
                        .set_font_size(13.0)
                        .set_weight(if is_active {
                            FontWeight::SemiBold
                        } else {
                            FontWeight::Medium
                        })
                        .set_color(tab_surf.get_fg())
                        .set_align(TextAlign::Center)
                        .set_overflow(TextOverflow::Clip);
                    let lbl_id: NodeId = tree.create_text(label.clone(), lbl_st);
                    tree.append_child(tab_id, lbl_id);
                    tab_nodes.push(tab_id);
                    bound.push((tab_id, lbl_id, label));
                }
                if !tab_nodes.is_empty() {
                    tree.append_children(trigger_row, &tab_nodes);
                }
                let mut panel_st: Style = Style::default();
                panel_st
                    .get_mut_layout()
                    .set_display(if init_active.is_some() {
                        Display::Flex
                    } else {
                        Display::None
                    })
                    .set_flex_direction(FlexDirection::Column)
                    .set_width(Length::Percent(100.0))
                    .set_padding(Edges::all(SPACE_MD))
                    .set_overflow(Overflow::Hidden);
                panel_st
                    .get_mut_paint()
                    .set_background(Some(init_muted.get_bg()))
                    .set_border(Border::new(init_bw, init_muted.get_border()))
                    .set_radius(init_rad_md);
                let panel: NodeId = tree.create_view(panel_st);
                let mut panel_txt_st: Style = Style::default();
                panel_txt_st
                    .get_mut_layout()
                    .set_width(Length::Percent(100.0));
                panel_txt_st
                    .get_mut_text()
                    .set_font_size(13.0)
                    .set_color(init_muted.get_fg())
                    .set_overflow(TextOverflow::Wrap);
                let panel_txt: NodeId = tree.create_text(init_summary, panel_txt_st);
                tree.append_child(panel, panel_txt);
                tree.append_children(root, &[trigger_row, panel]);
                let mut owned: Vec<NodeId> = Vec::with_capacity(3 + bound.len() * 2);
                owned.push(trigger_row);
                owned.push(panel);
                owned.push(panel_txt);
                for (tab_id, lbl_id, _) in bound.iter() {
                    owned.push(*tab_id);
                    owned.push(*lbl_id);
                }
                mark_theme_owned(tree, owned.as_slice());
                ([root, trigger_row, panel, panel_txt], bound)
            },
            ([NodeId::default(); 4], Vec::new()),
        );
        let scene_eff: SceneHandle = scene.clone();
        let (nav_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let prev_state: Cell<(Option<usize>, ThemeKey)> =
                Cell::new((init_active, init_tok.key()));
            Effect::new(move || {
                let next_active: Option<usize> = active.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_active, old_key): (Option<usize>, ThemeKey) =
                    prev_state.replace((next_active, live_tok.key()));
                if old_active == next_active && old_key == live_tok.key() {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let live_primary: SurfaceColors = live_p.surface(SurfaceRole::Primary);
                let live_muted: SurfaceColors = live_p.surface(SurfaceRole::Muted);
                let bw: f32 = live_g.get_border_width().max(1.0);
                let bar_rad: CornerRadius = CornerRadius::all(live_g.get_radius_lg());
                let tab_rad: CornerRadius =
                    CornerRadius::all(concentric_radius(live_g.get_radius_lg(), CONTROL_INSET));
                let rad_md: CornerRadius = CornerRadius::all(live_g.get_radius_md());
                let ctrl_h: Length = Length::Px(live_g.get_control_sm());
                let shadow_xs: Shadow = live_g.get_shadow_xs();
                let summary_str: String = next_active
                    .and_then(|i: usize| summaries.get(i).cloned())
                    .unwrap_or_default();
                let panel_disp: Display = if next_active.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
                scene_eff.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                        if let Some(node) = tree.get_node_mut(trigger_row_id) {
                            node.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(live_p.get_card()))
                                .set_border(Border::new(bw, live_p.get_border()))
                                .set_radius(bar_rad);
                            tree.mark_dirty(trigger_row_id, DIRTY_PAINT);
                        }
                        for (idx, (tab_id, lbl_id, label)) in bound_tabs.iter().enumerate() {
                            let is_active: bool = next_active == Some(idx);
                            let tab_surf: SurfaceColors =
                                if is_active { live_primary } else { live_muted };
                            if let Some(node) = tree.get_node_mut(*tab_id) {
                                let st: &mut Style = node.get_mut_style();
                                st.get_mut_layout().set_height(ctrl_h);
                                st.get_mut_paint()
                                    .set_background(Some(tab_surf.get_bg()))
                                    .set_border(Border::new(bw, tab_surf.get_border()))
                                    .set_radius(tab_rad)
                                    .set_shadow(if is_active { Some(shadow_xs) } else { None });
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Tab, label.clone());
                                a11y.set_checked(Some(is_active));
                                node.set_a11y(Some(a11y));
                                tree.mark_dirty(*tab_id, dirty_all);
                            }
                            if let Some(node) = tree.get_node_mut(*lbl_id) {
                                node.get_mut_style()
                                    .get_mut_text()
                                    .set_weight(if is_active {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Medium
                                    })
                                    .set_color(tab_surf.get_fg());
                                tree.mark_dirty(*lbl_id, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        }
                        if let Some(node) = tree.get_node_mut(panel_id) {
                            let st: &mut Style = node.get_mut_style();
                            st.get_mut_layout().set_display(panel_disp);
                            st.get_mut_paint()
                                .set_background(Some(live_muted.get_bg()))
                                .set_border(Border::new(bw, live_muted.get_border()))
                                .set_radius(rad_md);
                            tree.mark_dirty(panel_id, dirty_all);
                        }
                        if let Some(node) = tree.get_node_mut(panel_txt_id) {
                            node.get_mut_style()
                                .get_mut_text()
                                .set_color(live_muted.get_fg());
                            tree.mark_dirty(panel_txt_id, DIRTY_PAINT);
                        }
                        tree.set_text(panel_txt_id, summary_str);
                        tree.mark_dirty(root_id, dirty_all);
                    },
                    (),
                );
            })
        });
        scene.with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root_id, nav_scope);
            },
            (),
        );
        root_id
    }
}

/// Declarative `#[component]` implementation for `EuvResizable`.
#[component]
/// Inherent implementation of [`EuvResizable`].
impl EuvResizable {
    /// Renders `EuvResizable` into the ambient framework-managed `Context`.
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
        let ratio: Signal<f32> = self.get_split_ratio();
        let left: NodeId = self.get_left();
        let right: NodeId = self.get_right();
        let init_pct: f32 = ratio.get_untracked().clamp(0.25, 0.75) * 100.0;
        let mut left_pane: NodeId = NodeId::default();
        let mut grip: NodeId = NodeId::default();
        let mut right_pane: NodeId = NodeId::default();
        let container: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Px(132.0)
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                }
                column {
                    node_ref: left_pane
                    style: {
                        width: Length::Percent(init_pct)
                        min_width: Length::Px(0.0)
                        height: Length::Percent(100.0)
                        padding: Edges::all(SPACE_MD)
                        overflow: Overflow::Hidden
                    }
                    { left }
                }
                row {
                    node_ref: grip
                    style: {
                        width: Length::Px(10.0)
                        height: Length::Percent(100.0)
                        flex_shrink: 0.0
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        background: p.get_muted()
                        cursor: CursorIcon::EwResize
                        stop_scroll_propagation: true
                        stop_event_propagation: true
                    }
                    view {
                        style: {
                            width: Length::Px(3.0)
                            height: Length::Px(28.0)
                            radius: RADIUS_PILL
                            background: p.get_border()
                        }
                    }
                }
                column {
                    node_ref: right_pane
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        height: Length::Percent(100.0)
                        padding: Edges::all(SPACE_MD)
                        overflow: Overflow::Hidden
                    }
                    { right }
                }
            }
        };
        let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_down: Rc<Cell<bool>> = Rc::clone(&dragging);
        ctx.on_pointer_down(grip, move |_: &UiEvent| {
            drag_down.set(true);
        });
        for target_node in [grip, left_pane, right_pane, container].into_iter() {
            let drag_move: Rc<Cell<bool>> = Rc::clone(&dragging);
            let scene_move: SceneHandle = ctx.get_scene().clone();
            ctx.on_pointer_move(target_node, move |ev: &UiEvent| {
                if !drag_move.get() {
                    return;
                }
                if let UiEventKind::PointerMove(pt) = ev.get_kind() {
                    let bounds: Rect = scene_move.with_read(
                        |tree: &SceneTree| {
                            tree.node_screen_bounds(container).unwrap_or_else(|| {
                                tree.get_node(container)
                                    .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                                    .unwrap_or_default()
                            })
                        },
                        Rect::default(),
                    );
                    if bounds.get_width() > 40.0 {
                        let next: f32 =
                            ((pt.get_x() - bounds.get_x()) / bounds.get_width()).clamp(0.25, 0.75);
                        let _: bool = ratio.set_if_changed(next);
                    }
                }
            });
            let drag_up: Rc<Cell<bool>> = Rc::clone(&dragging);
            ctx.on_pointer_up(target_node, move |_: &UiEvent| {
                drag_up.set(false);
            });
            let drag_cancel: Rc<Cell<bool>> = Rc::clone(&dragging);
            ctx.on_pointer_cancel(target_node, move |_: &UiEvent| {
                drag_cancel.set(false);
            });
        }
        let handle_ratio: SceneHandle = ctx.get_scene().clone();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let drag_state: Rc<Cell<bool>> = dragging;
        let prev_pct: Cell<f32> = Cell::new(init_pct);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    drag_state.set(false);
                }
            });
            Effect::new(move || {
                let next_pct: f32 = ratio.get().clamp(0.25, 0.75) * 100.0;
                if (prev_pct.replace(next_pct) - next_pct).abs() <= f32::EPSILON {
                    return;
                }
                handle_ratio.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(left_pane) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Percent(next_pct));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(left_pane, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(container, scope);
            },
            (),
        );
        container
    }
}

/// Declarative `#[component]` implementation for `EuvSeparator`.
#[component]
/// Inherent implementation of [`EuvSeparator`].
impl EuvSeparator {
    /// Renders `EuvSeparator` into the ambient framework-managed `Context`.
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
        let Self { label, .. } = self.clone();
        if label.is_empty() {
            return view! {
                view {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Px(1.0)
                        background: p.get_border()
                    }
                }
            };
        }
        view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    align: AlignItems::Center
                    gap: SPACE_SM
                }
                view {
                    style: {
                        flex_grow: 1.0
                        height: Length::Px(1.0)
                        background: p.get_border()
                    }
                }
                text {
                    style: {
                        font_size: 11.0
                        color: p.get_muted_foreground()
                    }
                    { label }
                }
                view {
                    style: {
                        flex_grow: 1.0
                        height: Length::Px(1.0)
                        background: p.get_border()
                    }
                }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvSonner`.
#[component]
/// Inherent implementation of [`EuvSonner`].
impl EuvSonner {
    /// Renders `EuvSonner` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let tokens: ThemeTokens = self.get_tokens();
        let messages: Signal<Vec<(String, String)>> = self.get_messages();
        let sonner_style = move || -> Style {
            let has_items: bool = messages
                .with(|items: &Vec<(String, String)>| !items.is_empty())
                .unwrap_or(false);
            Style::default()
                .column()
                .display(if has_items {
                    Display::Flex
                } else {
                    Display::None
                })
                .width(Length::Percent(100.0))
                .gap(SPACE_SM)
        };
        let build_sonner_items = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            messages
                .get()
                .into_iter()
                .enumerate()
                .map(|(idx, (title, desc)): (usize, (String, String))| {
                    let on_dismiss = move |_: &UiEvent| {
                        let _: bool = messages.update(|v: &mut Vec<(String, String)>| {
                            if idx < v.len() {
                                let _: (String, String) = v.remove(idx);
                            }
                        });
                    };
                    view! {
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                padding: Edges::symmetric(SPACE_SM, SPACE_MD)
                                justify: JustifyContent::SpaceBetween
                                align: AlignItems::Center
                                gap: SPACE_SM
                                background: live_p.get_card()
                                border: (live_g.get_border_width(), live_p.get_border())
                                radius: live_g.get_radius_md()
                                shadow: live_g.get_shadow_md()
                                overflow: Overflow::Hidden
                            }
                            column {
                                style: {
                                    flex_grow: 1.0
                                    flex_shrink: 1.0
                                    min_width: Length::Px(0.0)
                                    gap: SPACE_XS
                                    overflow: Overflow::Hidden
                                }
                                text {
                                    style: {
                                        width: Length::Percent(100.0)
                                        font_size: 13.0
                                        font_weight: FontWeight::SemiBold
                                        color: live_p.get_card_foreground()
                                    }
                                    { title }
                                }
                                text {
                                    style: {
                                        width: Length::Percent(100.0)
                                        font_size: 12.0
                                        color: live_p.get_muted_foreground()
                                    }
                                    { desc }
                                }
                            }
                            EuvButton {
                                label: SONNER_DISMISS_LABEL.to_string()
                                tokens: live_tok
                                ghost()
                                sm()
                                on_click: on_dismiss
                            }
                        }
                    }
                })
                .collect()
        };
        view! {
            column {
                bind_style: sonner_style
                bind_children: build_sonner_items
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvDirection`.
#[component]
/// Inherent implementation of [`EuvDirection`].
impl EuvDirection {
    /// Renders `EuvDirection` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let align: AlignItems = match self.get_direction() {
            EuvTextDirection::Ltr => AlignItems::Start,
            EuvTextDirection::Rtl => AlignItems::End,
        };
        let child: NodeId = self.get_child();
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    align: align
                }
                { child }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvTrace`.
#[component]
/// Inherent implementation of [`EuvTrace`].
impl EuvTrace {
    /// Renders `EuvTrace` into the ambient framework-managed `Context`.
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
        let Self { title, spans, .. } = self.clone();
        let rows_data: Vec<(String, f32, Color, f32, f32)> = spans
            .into_iter()
            .map(|span: EuvTraceSpan| {
                let bar_bg: Color = p.surface(tone_to_surface_role(span.get_tone())).get_bg();
                let offset_clamped: f32 = span.get_offset_frac().clamp(0.0, 0.9);
                let max_w: f32 = (1.0 - offset_clamped).max(0.05);
                let left_pct: f32 = offset_clamped * 100.0;
                let bar_pct: f32 = span.get_width_frac().clamp(0.05, max_w) * 100.0;
                (
                    span.get_name().clone(),
                    span.get_duration_ms(),
                    bar_bg,
                    left_pct,
                    bar_pct,
                )
            })
            .collect();
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::all(SPACE_MD)
                    gap: SPACE_SM
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_card_foreground()
                    }
                    { title }
                }
                for (name, dur_ms, bar_bg, left_pct, bar_pct) in rows_data.into_iter() {
                    column {
                        style: {
                            width: Length::Percent(100.0)
                            gap: SPACE_XS
                        }
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                justify: JustifyContent::SpaceBetween
                                align: AlignItems::Center
                                gap: SPACE_SM
                            }
                            text {
                                style: {
                                    flex_grow: 1.0
                                    flex_shrink: 1.0
                                    min_width: Length::Px(0.0)
                                    font_size: 12.0
                                    font_weight: FontWeight::Medium
                                    color: p.get_card_foreground()
                                }
                                { name }
                            }
                            text {
                                style: {
                                    flex_shrink: 0.0
                                    font_size: 11.5
                                    color: p.get_muted_foreground()
                                }
                                { format!("{dur_ms:.2}ms") }
                            }
                        }
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                height: Length::Px(8.0)
                                background: p.get_muted()
                                radius: RADIUS_PILL
                                overflow: Overflow::Hidden
                            }
                            if left_pct > 0.5 {
                                view {
                                    style: {
                                        width: Length::Percent(left_pct)
                                        height: Length::Percent(100.0)
                                    }
                                }
                            }
                            view {
                                style: {
                                    width: Length::Percent(bar_pct)
                                    height: Length::Percent(100.0)
                                    background: bar_bg
                                    radius: RADIUS_PILL
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvAttachment`.
#[component]
/// Inherent implementation of [`EuvAttachment`].
impl EuvAttachment {
    /// Renders `EuvAttachment` into the ambient framework-managed `Context`.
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
        let muted: SurfaceColors = p.surface(SurfaceRole::Muted);
        let visible: Signal<bool> = self.get_visible();
        let Self { filename, meta, .. } = self.clone();
        let attach_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let live_muted: SurfaceColors = live_p.surface(SurfaceRole::Muted);
            Style::default()
                .row()
                .display(if visible.get() {
                    Display::Flex
                } else {
                    Display::None
                })
                .width(Length::Percent(100.0))
                .justify(JustifyContent::SpaceBetween)
                .align(AlignItems::Center)
                .padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                .gap(SPACE_SM)
                .background(live_muted.get_bg())
                .border(live_g.get_border_width(), live_muted.get_border())
                .radius(live_g.get_radius_md())
                .overflow(Overflow::Hidden)
        };
        let on_remove_attach = move |_: &UiEvent| {
            let _: bool = visible.set_if_changed(false);
        };
        let root: NodeId = view! {
            row {
                bind_style: attach_style
                column {
                    style: {
                        flex_grow: 1.0
                        flex_shrink: 1.0
                        min_width: Length::Px(0.0)
                        gap: SPACE_XS
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::Medium
                            color: muted.get_fg()
                        }
                        { filename }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                        }
                        { meta }
                    }
                }
                EuvButton {
                    label: ATTACHMENT_REMOVE_LABEL.to_string()
                    tokens: init_tok
                    outline()
                    sm()
                    on_click: on_remove_attach
                }
            }
        };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root]);
            },
            (),
        );
        root
    }
}

/// Fluent metadata and alignment builders for `EuvBubble`.
impl EuvBubble {
    /// Sets the message timestamp caption fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source bubble.
    /// - `S` - Timestamp caption string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated bubble.
    #[must_use]
    pub fn timestamp<S>(mut self, timestamp: S) -> Self
    where
        S: Into<String>,
    {
        self.set_timestamp(timestamp.into());
        self
    }

    /// Marks the bubble as outgoing (right-aligned primary surface) or incoming fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source bubble.
    /// - `bool` - Whether this bubble represents an outgoing message.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated bubble.
    #[must_use]
    pub fn outgoing(mut self, outgoing: bool) -> Self {
        self.set_outgoing(outgoing);
        self
    }
}

/// Declarative `#[component]` implementation for `EuvBubble`.
#[component]
/// Inherent implementation of [`EuvBubble`].
impl EuvBubble {
    /// Renders `EuvBubble` into the ambient framework-managed `Context`.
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
        let outgoing: bool = self.get_outgoing();
        let Self {
            author,
            content,
            timestamp,
            ..
        } = self.clone();
        let surf: SurfaceColors = if outgoing {
            p.surface(SurfaceRole::Primary)
        } else {
            p.surface(SurfaceRole::Muted)
        };
        let fg: Color = surf.get_fg();
        let meta_fg: Color = if outgoing {
            let soft: Color = fg.multiply_alpha(0.85);
            let opaque_bg: Color = blend_over(surf.get_bg(), p.get_background());
            let blended: Color = blend_over(soft, opaque_bg);
            if contrast_ratio(blended, opaque_bg) >= CONTRAST_MIN_TEXT {
                soft
            } else {
                fg
            }
        } else {
            p.get_muted_foreground()
        };
        let header_line: String = if timestamp.is_empty() {
            author
        } else {
            format!("{author} · {timestamp}")
        };
        view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    justify: if outgoing { JustifyContent::End } else { JustifyContent::Start }
                    overflow: Overflow::Hidden
                }
                column {
                    style: {
                        width: Length::Percent(86.0)
                        min_width: Length::Px(0.0)
                        flex_shrink: 1.0
                        padding: Edges::symmetric(SPACE_SM, SPACE_MD)
                        gap: SPACE_XS
                        background: surf.get_bg()
                        border: (
                            if outgoing { 0.0 } else { g.get_border_width() },
                            surf.get_border(),
                        )
                        radius: g.get_radius_lg()
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.0
                            font_weight: FontWeight::SemiBold
                            color: meta_fg
                        }
                        { header_line }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            color: fg
                        }
                        { content }
                    }
                }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvMarker`.
#[component]
/// Inherent implementation of [`EuvMarker`].
impl EuvMarker {
    /// Renders `EuvMarker` into the ambient framework-managed `Context`.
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
        let dot_surf: SurfaceColors = p.surface(tone_to_surface_role(self.get_tone()));
        let Self { code, label, .. } = self.clone();
        view! {
            row {
                style: {
                    align: AlignItems::Center
                    padding: Edges::symmetric(SPACE_XS, SPACE_SM)
                    gap: SPACE_XS
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_md()
                    overflow: Overflow::Hidden
                }
                row {
                    style: {
                        width: Length::Px(20.0)
                        height: Length::Px(20.0)
                        flex_shrink: 0.0
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        background: dot_surf.get_bg()
                        radius: RADIUS_PILL
                        overflow: Overflow::Hidden
                    }
                    text {
                        style: {
                            font_size: 10.5
                            font_weight: FontWeight::Bold
                            color: dot_surf.get_fg()
                            text_align: TextAlign::Center
                        }
                        { code }
                    }
                }
                text {
                    style: {
                        font_size: 12.0
                        font_weight: FontWeight::Medium
                        color: p.get_card_foreground()
                    }
                    { label }
                }
            }
        }
    }
}

/// Declarative `#[component]` implementation for `EuvQuestionnaire`.
#[component]
/// Inherent implementation of [`EuvQuestionnaire`].
impl EuvQuestionnaire {
    /// Renders `EuvQuestionnaire` into the ambient framework-managed `Context`.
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
        let selected: Signal<Option<usize>> = self.get_selected();
        let init_sel: Option<usize> = selected.get_untracked();
        let Self {
            prompt, options, ..
        } = self.clone();
        let mut opt_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut bound_opts: Vec<(NodeId, NodeId)> = Vec::with_capacity(options.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(options.len() * 2);
        for (idx, opt) in options.into_iter().enumerate() {
            let is_sel: bool = init_sel == Some(idx);
            let (bg, fg, border): (Color, Color, Border) = Self::option_visuals(init_tok, is_sel);
            let on_pick = move |_: &UiEvent| {
                let _: bool = selected.set_if_changed(Some(idx));
            };
            let mut lbl_id: NodeId = NodeId::default();
            let opt_id: NodeId = view! {
                row {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::symmetric(SPACE_SM, SPACE_MD)
                        align: AlignItems::Center
                        overflow: Overflow::Hidden
                        background: bg
                        border: (border.get_width(), border.get_color())
                        radius: g.get_radius_sm()
                        cursor: CursorIcon::Pointer
                    }
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: if is_sel {
                                FontWeight::SemiBold
                            } else {
                                FontWeight::Medium
                            }
                            color: fg
                        }
                        { opt }
                    }
                }
            };
            opt_nodes.push(opt_id);
            owned_nodes.push(opt_id);
            owned_nodes.push(lbl_id);
            bound_opts.push((opt_id, lbl_id));
        }
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    padding: Edges::all(SPACE_MD)
                    gap: SPACE_SM
                    background: p.get_card()
                    border: (g.get_border_width(), p.get_border())
                    radius: g.get_radius_lg()
                    overflow: Overflow::Hidden
                }
                text {
                    style: {
                        width: Length::Percent(100.0)
                        font_size: 13.5
                        font_weight: FontWeight::SemiBold
                        color: p.get_card_foreground()
                    }
                    { prompt }
                }
            }
        };
        if !opt_nodes.is_empty() {
            ctx.append_many(root, opt_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(Option<usize>, ThemeKey)> = Cell::new((init_sel, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_sel: Option<usize> = selected.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_key): (Option<usize>, ThemeKey) =
                    prev_state.replace((next_sel, tok.key()));
                if old_sel == next_sel && old_key == tok.key() {
                    return;
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (opt_id, lbl_id)) in bound_opts.iter().enumerate() {
                            let is_sel: bool = next_sel == Some(idx);
                            let (bg, fg, border): (Color, Color, Border) =
                                Self::option_visuals(tok, is_sel);
                            if let Some(n) = tree.get_node_mut(*opt_id) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border);
                                tree.mark_dirty(*opt_id, DIRTY_PAINT);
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

/// Theme-aware option helpers for `EuvQuestionnaire`.
impl EuvQuestionnaire {
    /// Resolves `(background, foreground, border)` for one questionnaire option row.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the option is selected.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Border)` - Paired fill, readable label ink, and border.
    #[must_use]
    pub fn option_visuals(tokens: ThemeTokens, selected: bool) -> (Color, Color, Border) {
        let p: ThemePalette = tokens.get_palette();
        let bw: f32 = tokens.get_geometry().get_border_width();
        if selected {
            let accent: SurfaceColors = p.surface(SurfaceRole::Accent);
            (
                accent.get_bg(),
                accent.get_fg(),
                Border::new(bw, p.get_primary()),
            )
        } else {
            let base: SurfaceColors = p.surface(SurfaceRole::Background);
            (
                base.get_bg(),
                base.get_fg(),
                Border::new(bw, base.get_border()),
            )
        }
    }
}

/// Fluent controlled-state builders for `EuvContextMenu`.
impl EuvContextMenu {
    /// Binds a controlled menu open state signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source context menu.
    /// - `Signal<bool>` - Controlled open flag signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated context menu.
    #[must_use]
    pub fn open(mut self, open: Signal<bool>) -> Self {
        self.set_open(Some(open));
        self
    }

    /// Binds a controlled selected action index signal fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source context menu.
    /// - `Signal<Option<usize>>` - Controlled selected item index signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated context menu.
    #[must_use]
    pub fn selected(mut self, selected: Signal<Option<usize>>) -> Self {
        self.set_selected(Some(selected));
        self
    }
}

/// Declarative `#[component]` implementation for `EuvContextMenu`.
#[component]
/// Inherent implementation of [`EuvContextMenu`].
impl EuvContextMenu {
    /// Renders `EuvContextMenu` into the ambient framework-managed `Context`.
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
        let muted_surface: SurfaceColors = p.surface(SurfaceRole::Muted);
        let gesture_sig: Signal<Option<GestureEvent>> = ctx.get_gesture();
        let Self {
            trigger_label,
            items,
            open: open_opt,
            selected: sel_opt,
            ..
        } = self.clone();
        let open: Signal<bool> = open_opt.unwrap_or_else(|| Signal::new(false));
        let selected: Signal<Option<usize>> = sel_opt.unwrap_or_else(|| Signal::new(None));
        let init_open: bool = open.get_untracked();
        let menu_radius: f32 = g.get_radius_lg();
        let item_radius: f32 = concentric_radius(menu_radius, CONTROL_INSET);
        let mut trigger: NodeId = NodeId::default();
        let mut menu: NodeId = NodeId::default();
        let on_toggle_trigger = move |_: &UiEvent| {
            let _: bool = open.update(|v: &mut bool| *v = !*v);
        };
        let item_nodes: Vec<NodeId> = items
            .into_iter()
            .enumerate()
            .map(|(idx, item_label): (usize, String)| {
                let on_pick_item = move |_: &UiEvent| {
                    let _: bool = selected.set_if_changed(Some(idx));
                    let _: bool = open.set_if_changed(false);
                };
                view! {
                    row {
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(g.get_control_sm())
                            align: AlignItems::Center
                            padding: Edges::symmetric(0.0, SPACE_MD)
                            radius: item_radius
                            overflow: Overflow::Hidden
                            cursor: CursorIcon::Pointer
                        }
                        role: A11yRole::MenuItem
                        a11y_label: item_label.clone()
                        on_click: on_pick_item
                        text {
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 13.0
                                color: p.get_card_foreground()
                                text_overflow: TextOverflow::Ellipsis
                            }
                            { item_label }
                        }
                    }
                }
            })
            .collect();
        let wrap: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: SPACE_SM
                }
                column {
                    node_ref: trigger
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::symmetric(SPACE_MD, SPACE_LG)
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        gap: SPACE_XS
                        background: muted_surface.get_bg()
                        border: (g.get_border_width(), muted_surface.get_border())
                        radius: g.get_radius_md()
                        overflow: Overflow::Hidden
                        cursor: CursorIcon::Pointer
                    }
                    role: A11yRole::Button
                    a11y_label: trigger_label.clone()
                    on_click: on_toggle_trigger
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 13.0
                            font_weight: FontWeight::SemiBold
                            color: muted_surface.get_fg()
                            text_align: TextAlign::Center
                        }
                        { trigger_label }
                    }
                    text {
                        style: {
                            width: Length::Percent(100.0)
                            font_size: 11.5
                            color: p.get_muted_foreground()
                            text_align: TextAlign::Center
                        }
                        { CONTEXT_MENU_HINT_LABEL }
                    }
                }
                column {
                    node_ref: menu
                    style: {
                        display: if init_open { Display::Flex } else { Display::None }
                        width: Length::Percent(100.0)
                        padding: Edges::all(CONTROL_INSET)
                        gap: CONTROL_INSET
                        background: p.get_card()
                        border: (g.get_border_width(), p.get_border())
                        radius: menu_radius
                        overflow: Overflow::Hidden
                        shadow: g.get_shadow_md()
                        z_index: Z_INDEX_FLOATING
                    }
                    role: A11yRole::Menu
                }
            }
        };
        if !item_nodes.is_empty() {
            ctx.append_many(menu, item_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(init_open));
        let last_seq: Rc<Cell<u64>> = Rc::new(Cell::new(
            gesture_sig
                .get_untracked()
                .map(|ev: GestureEvent| ev.get_sequence())
                .unwrap_or(0),
        ));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, CONTEXT_MENU_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
            let _: Effect = Effect::new(move || {
                if let Some(ev) = gesture_sig.get()
                    && ev.get_sequence() != last_seq.replace(ev.get_sequence())
                    && ev.get_kind() == GestureEventKind::LongPress
                    && let Some(bounds) = handle.node_screen_bounds(trigger)
                {
                    let pos: Point = ev.get_position();
                    if pos.get_x() >= bounds.get_x()
                        && pos.get_x() <= bounds.right()
                        && pos.get_y() >= bounds.get_y()
                        && pos.get_y() <= bounds.bottom()
                    {
                        let _: bool = open.set_if_changed(true);
                    }
                }
            });
            let handle_anim: SceneHandle = ctx.get_scene().clone();
            Effect::new(move || {
                let is_open: bool = open.get();
                let was_open: bool = prev_open.replace(is_open);
                if is_open == was_open {
                    return;
                }
                if is_open {
                    handle_anim.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty, was_hidden): (f32, f32, bool) = tree
                                .get_node(menu)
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
                                .unwrap_or((0.0, -6.0, true));
                            let start_op: f32 = if was_hidden { 0.0 } else { cur_op };
                            let start_ty: f32 = if was_hidden { -6.0 } else { cur_ty };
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
                    handle_anim.with_write(
                        |tree: &mut SceneTree| {
                            let (cur_op, cur_ty): (f32, f32) = tree
                                .get_node(menu)
                                .map(|n: &SceneNode| {
                                    let paint: PaintStyle = n.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(menu);
                            if let Some(n) = tree.get_node_mut(menu) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            tree.mark_dirty(menu, DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    menu,
                                    Point::new(0.0, cur_ty),
                                    Point::new(0.0, -6.0),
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
                tree.attach_scope(menu, scope);
            },
            (),
        );
        wrap
    }
}
