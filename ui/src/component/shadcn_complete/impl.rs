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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let kind: EuvChartKind = self.get_kind();
        let Self { title, data, .. } = self.clone();
        let plot_data: Vec<EuvChartPoint> = data;
        let paint_chart = move |bounds: Rect, display_list: &mut DisplayList| {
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
                display_list.push(DrawCommand::Line {
                    from: Point::new(bounds.get_x() + pad_x, gy),
                    to: Point::new(bounds.get_x() + pad_x + plot_w, gy),
                    color: grid_color.multiply_alpha(0.6),
                    width: 1.0,
                });
            }
            let count: usize = plot_data.len();
            let slot_w: f32 = plot_w / (count as f32);
            let mut prev_pt: Option<Point> = None;
            for (item_index, sample_point) in plot_data.iter().enumerate() {
                let frac: f32 = (sample_point.get_value() / max_val).clamp(0.0, 1.0);
                let cx: f32 = bounds.get_x() + pad_x + slot_w * ((item_index as f32) + 0.5);
                let cy: f32 = bounds.get_y() + pad_top + plot_h * (1.0 - frac);
                let base_y: f32 = bounds.get_y() + pad_top + plot_h;
                match kind {
                    EuvChartKind::Bar => {
                        let border_width: f32 = (slot_w * 0.56).clamp(6.0, 36.0);
                        let bh: f32 = (base_y - cy).max(3.0);
                        display_list.push(DrawCommand::FillRoundedRect {
                            rect: Rect::new(cx - border_width * 0.5, cy, border_width, bh),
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
                                display_list.push(DrawCommand::Triangle {
                                    p0: prev,
                                    p1: cur,
                                    p2: Point::new(cur.get_x(), base_y),
                                    color: area_col,
                                });
                                display_list.push(DrawCommand::Triangle {
                                    p0: prev,
                                    p1: Point::new(cur.get_x(), base_y),
                                    p2: Point::new(prev.get_x(), base_y),
                                    color: area_col,
                                });
                            }
                            display_list.push(DrawCommand::Line {
                                from: prev,
                                to: cur,
                                color: bar_color,
                                width: 2.5,
                            });
                        }
                        display_list.push(DrawCommand::Circle {
                            center: cur,
                            radius: 3.5,
                            color: bar_color,
                        });
                        prev_pt = Some(cur);
                    }
                }
                let mut lbl_st: TextStyle = TextStyle::default();
                lbl_st.set_font_size(10.0).set_color(label_color);
                display_list.push(DrawCommand::TextRun {
                    rect: Rect::new(cx - slot_w * 0.45, base_y + 6.0, slot_w * 0.9, 14.0),
                    text: sample_point.get_label().clone(),
                    style: lbl_st,
                });
            }
        };
        let column_group_beta_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::all(SPACE_LG))
            Gap(SPACE_SM)
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_lg())
            Overflow::Hidden
        };
        let text_group_eta_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(14.0)
            FontWeight::SemiBold
            TextColor(palette.get_card_foreground())
        };
        let canvas_quaternary_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(150.0))
        };
        view! {
            column {
                style: column_group_beta_style
                text {
                    style: text_group_eta_style
                    { title }
                }
                canvas {
                    style: canvas_quaternary_style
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
    /// - `TextValue` - Search input placeholder string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated combobox.
    #[must_use]
    pub fn placeholder<TextValue>(mut self, placeholder: TextValue) -> Self
    where
        TextValue: Into<String>,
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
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
            let _: bool = open.set(!open.get_untracked());
        };
        let trigger_text = move || -> String {
            let idx: usize = selected.get();
            opts_trigger
                .get(idx)
                .cloned()
                .unwrap_or_else(|| COMBOBOX_EMPTY_SELECTION.to_string())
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
        let build_filtered = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let accent: SurfaceColors = live_p.surface(SurfaceRole::Accent);
            let card: SurfaceColors = live_p.surface(SurfaceRole::Card);
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
            let text_value: String = query.get();
            let q_ascii: bool = text_value.is_ascii();
            let needle_unicode: String = if q_ascii || text_value.is_empty() {
                String::new()
            } else {
                text_value.to_lowercase()
            };
            let cur_sel: usize = selected.get();
            let mut nodes: Vec<NodeId> = Vec::with_capacity(opts_filter.len());
            for (idx, opt) in opts_filter.iter().enumerate() {
                if !text_value.is_empty() {
                    let matched: bool = if q_ascii {
                        contains_ascii_ignore_case(opt.as_str(), text_value.as_str())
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
                nodes.push({
                    let row_twentieth_style: Style = style! {
                        Width(Length::Percent(100.0))
                        Height(Length::Px(live_g.get_control_sm()))
                        Padding(Edges::symmetric(0.0, SPACE_SM))
                        AlignItems::Center
                        Radius(item_radius)
                        Overflow::Hidden
                        Background(row_bg)
                        CursorIcon::Pointer
                    };
                    let text_group_zeta_style: Style = style! {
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
                    let item_hover_bg: Color = live_p
                        .interaction_colors(InteractionRole::OptionItem, is_sel, true, false)
                        .get_bg();
                    let row_id: NodeId = view! {
                        row {
                            style: row_twentieth_style
                            on_click: on_pick
                            text {
                                style: text_group_zeta_style
                                { row_label }
                            }
                        }
                    };
                    current_context().get_scene().with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node_mut) = tree.get_node_mut(row_id) {
                                let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                                let _: &mut PaintStyle =
                                    hover_paint.set_background(Some(item_hover_bg));
                                let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                            }
                        },
                        (),
                    );
                    row_id
                });
            }
            nodes
        };
        let column_nineteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let row_nineteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(geometry.get_control_md()))
            Padding(Edges::symmetric(0.0, SPACE_MD))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
            Background(palette.get_background())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
            CursorIcon::Pointer
        };
        let text_group_epsilon_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FontSize(14.0)
            TextColor(palette.get_foreground())
            TextOverflow::Ellipsis
        };
        let canvas_tertiary_style: Style = style! {
            Width(Length::Px(12.0))
            Height(Length::Px(12.0))
            FlexShrink(0.0)
        };
        let column_twentieth_style: Style = style! {
            if init_open { Display::Flex } else { Display::None }
            Width(Length::Percent(100.0))
            Padding(Edges::all(CONTROL_INSET))
            Gap(CONTROL_INSET)
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_lg())
            geometry.get_shadow_md()
            Overflow::Hidden
        };
        let column_group_alpha_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(CONTROL_INSET)
        };
        let mut combo_trigger: NodeId = NodeId::default();
        let wrap: NodeId = view! {
            column {
                style: column_nineteenth_style
                row {
                    node_ref: combo_trigger
                    style: row_nineteenth_style
                    on_click: on_toggle
                    text {
                        style: text_group_epsilon_style
                        { trigger_text }
                    }
                    canvas {
                        style: canvas_tertiary_style
                        painter: paint_chevron
                    }
                }
                column {
                    node_ref: panel
                    style: column_twentieth_style
                    EuvInput {
                        value: query
                        placeholder: resolved_ph
                        tokens: init_tok
                    }
                    column {
                        style: column_group_alpha_style
                        bind_children: build_filtered
                    }
                }
            }
        };
        let combo_hover_bg: Color = palette
            .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
            .get_bg();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node_mut) = tree.get_node_mut(combo_trigger) {
                    let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(combo_hover_bg));
                    let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                }
            },
            (),
        );
        let handle_panel: SceneHandle = ctx.get_scene().clone();
        let prev_open: Cell<bool> = Cell::new(init_open);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, COMBOBOX_OVERLAY_NAME, Z_INDEX_FLOATING);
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
                                .unwrap_or((0.0, -6.0, true));
                            let start_op: f32 = if was_hidden { 0.0 } else { cur_op };
                            let start_ty: f32 = if was_hidden { -6.0 } else { cur_ty };
                            tree.cancel_subtree_transitions(panel);
                            if let Some(item_count) = tree.get_node_mut(panel) {
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto);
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
                                .map(|node_entry: &SceneNode| {
                                    let paint: PaintStyle = node_entry.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(panel);
                            if let Some(normal_vec) = tree.get_node_mut(panel) {
                                normal_vec
                                    .get_mut_style()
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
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
            asc_idx.sort_by(|alpha_val: &usize, blue_val: &usize| {
                let ka: &str = rows[*alpha_val].get(ci).map(String::as_str).unwrap_or("");
                let kb: &str = rows[*blue_val].get(ci).map(String::as_str).unwrap_or("");
                compare_data_table_cells(ka, kb).then_with(|| alpha_val.cmp(blue_val))
            });
            let mut desc_idx: Vec<usize> = (0..row_count).collect();
            desc_idx.sort_by(|first_val: &usize, byte_val: &usize| {
                let ka: &str = rows[*first_val].get(ci).map(String::as_str).unwrap_or("");
                let kb: &str = rows[*byte_val].get(ci).map(String::as_str).unwrap_or("");
                compare_data_table_cells(kb, ka).then_with(|| first_val.cmp(byte_val))
            });
            sorted_asc_cols.push(asc_idx);
            sorted_desc_cols.push(desc_idx);
        }
        let total_search_bytes: usize = rows
            .iter()
            .map(|text_value: &Vec<String>| {
                text_value.iter().map(String::len).sum::<usize>()
                    + text_value.len().saturating_sub(1)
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
            let _: bool = sort_asc.set(!sort_asc.get_untracked());
        };
        let column_sixteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let row_eighteenth_style: Style = style! {
            FlexWrap::Wrap
            Width(Length::Percent(100.0))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
        };
        let column_seventeenth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(160.0))
        };
        let scroll_style: Style = style! {
            FlexDirection::Column
            AlignItems::Start
            Width(Length::Percent(100.0))
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
        };
        let column_eighteenth_style: Style = style! {
            MinWidth(Length::Px(safe_total_w))
            Width(Length::Percent(100.0))
            FlexShrink(0.0)
            Background(palette.get_card())
            Overflow::Hidden
        };
        let wrap: NodeId = view! {
            column {
                style: column_sixteenth_style
                row {
                    style: row_eighteenth_style
                    column {
                        style: column_seventeenth_style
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
                    style: scroll_style
                    column {
                        node_ref: table_box
                        style: column_eighteenth_style
                    }
                }
            }
        };
        let muted_surface: SurfaceColors = palette.surface(SurfaceRole::Muted);
        let card_surface: SurfaceColors = palette.surface(SurfaceRole::Card);
        let accent_surface: SurfaceColors = palette.surface(SurfaceRole::Accent);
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
            let mut computed_style: Style = Style::default();
            computed_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_width(Length::Percent(pct))
                .set_min_width(Length::Px(cw))
                .set_flex_shrink(0.0)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            cell_styles.push(computed_style);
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
                    let height_val: &str = headers.get(ci).map(String::as_str).unwrap_or("");
                    let mut hdr_cell_st: Style = cell_style;
                    hdr_cell_st.get_mut_paint().set_cursor(CursorIcon::Pointer);
                    let cell_id: NodeId = tree.create_view(hdr_cell_st);
                    let click_hdr: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
                        let cur_col: usize = sort_col.get_untracked();
                        if cur_col == ci {
                            let _: bool = sort_asc.set(!sort_asc.get_untracked());
                        } else {
                            let _: bool = sort_col.set_if_changed(ci);
                            let _: bool = sort_asc.set_if_changed(true);
                        }
                    }));
                    if let Some(cell_node) = tree.get_node_mut(cell_id) {
                        cell_node.get_mut_handlers().set_on_click(Some(click_hdr));
                        cell_node.get_mut_interaction().set_focusable(true);
                    }
                    let txt_id: NodeId =
                        tree.create_text(height_val.to_string(), header_text_style);
                    tree.append_child(cell_id, txt_id);
                    hdr_txts.push(txt_id);
                    cell_buf.push(cell_id);
                }
                tree.append_children(header_id, &cell_buf);
                let mut built_rows: Vec<NodeId> = Vec::with_capacity(row_count);
                let mut built_row_txts: Vec<Vec<NodeId>> = Vec::with_capacity(row_count);
                for (orig_idx, red_val) in rows.iter().enumerate() {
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
                        let cell_txt: &str = red_val.get(ci).map(String::as_str).unwrap_or("");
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
                            if let Some(item_count) = tree.get_node_mut(header_row) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(live_muted.get_bg()));
                                tree.mark_dirty(header_row, DIRTY_PAINT);
                            }
                            for &htxt in header_txts.iter() {
                                if let Some(node_entry) = tree.get_node_mut(htxt) {
                                    node_entry
                                        .get_mut_style()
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
                                if let Some(normal_vec) = tree.get_node_mut(row_id) {
                                    normal_vec
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(surf.get_bg()));
                                    tree.mark_dirty(row_id, DIRTY_PAINT);
                                }
                                if let Some(txts) = row_cell_txts_vec.get(idx) {
                                    for &txt_id in txts.iter() {
                                        if let Some(total_len) = tree.get_node_mut(txt_id) {
                                            total_len
                                                .get_mut_style()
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
                                if let Some(item_count_primary) = tree.get_node_mut(prev_node) {
                                    item_count_primary
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(live_card.get_bg()));
                                    tree.mark_dirty(prev_node, DIRTY_PAINT);
                                }
                                if let Some(txts) = row_cell_txts_vec.get(prev_idx) {
                                    for &txt_id in txts.iter() {
                                        if let Some(item_count_secondary) =
                                            tree.get_node_mut(txt_id)
                                        {
                                            item_count_secondary
                                                .get_mut_style()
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
                                if let Some(item_count_next) = tree.get_node_mut(next_node) {
                                    item_count_next
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_background(Some(live_accent.get_bg()));
                                    tree.mark_dirty(next_node, DIRTY_PAINT);
                                }
                                if let Some(txts) = row_cell_txts_vec.get(next_idx) {
                                    for &txt_id in txts.iter() {
                                        if let Some(item_count_alt) = tree.get_node_mut(txt_id) {
                                            item_count_alt
                                                .get_mut_style()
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
                        Some(item_count_inner) => &q_stack[..item_count_inner],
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected_day: Signal<u32> = self.get_selected_day();
        let open: Signal<bool> = self.get_open();
        let Self { month_label, .. } = self.clone();
        let lbl_clone: String = month_label.clone();
        let init_open: bool = open.get_untracked();
        let mut cal_wrap: NodeId = NodeId::default();
        let on_toggle = move |_: &UiEvent| {
            let _: bool = open.set(!open.get_untracked());
        };
        let trigger_text = move || -> String {
            format!(
                "{DATEPICKER_TRIGGER_LABEL} · {lbl_clone} {}",
                selected_day.get()
            )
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
        let column_fifteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let row_seventeenth_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(geometry.get_control_md()))
            Padding(Edges::symmetric(0.0, SPACE_MD))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
            Background(palette.get_background())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
            CursorIcon::Pointer
        };
        let text_group_delta_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FontSize(14.0)
            TextColor(palette.get_foreground())
            TextOverflow::Ellipsis
        };
        let canvas_secondary_style: Style = style! {
            Width(Length::Px(12.0))
            Height(Length::Px(12.0))
            FlexShrink(0.0)
        };
        let view_fifth_style: Style = style! {
            if init_open { Display::Flex } else { Display::None }
            Width(Length::Percent(100.0))
        };
        let mut date_trigger: NodeId = NodeId::default();
        let wrap: NodeId = view! {
            column {
                style: column_fifteenth_style
                row {
                    node_ref: date_trigger
                    style: row_seventeenth_style
                    role: A11yRole::Button
                    a11y_label: DATEPICKER_TRIGGER_LABEL.to_string()
                    on_click: on_toggle
                    text {
                        style: text_group_delta_style
                        { trigger_text }
                    }
                    canvas {
                        style: canvas_secondary_style
                        painter: paint_chevron
                    }
                }
                view {
                    node_ref: cal_wrap
                    style: view_fifth_style
                    EuvCalendar {
                        month_label: month_label
                        days_in_month: 30
                        selected_day: selected_day
                        tokens: init_tok
                    }
                }
            }
        };
        let date_hover_bg: Color = palette
            .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
            .get_bg();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node_mut) = tree.get_node_mut(date_trigger) {
                    let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(date_hover_bg));
                    let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                }
            },
            (),
        );
        let handle_cal: SceneHandle = ctx.get_scene().clone();
        let prev_open: Cell<bool> = Cell::new(init_open);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, DATEPICKER_OVERLAY_NAME, Z_INDEX_FLOATING);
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
                                .unwrap_or((0.0, -6.0, true));
                            let start_op: f32 = if was_hidden { 0.0 } else { cur_op };
                            let start_ty: f32 = if was_hidden { -6.0 } else { cur_ty };
                            tree.cancel_subtree_transitions(cal_wrap);
                            if let Some(item_count) = tree.get_node_mut(cal_wrap) {
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto);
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
                                .map(|node_entry: &SceneNode| {
                                    let paint: PaintStyle = node_entry.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(cal_wrap);
                            if let Some(normal_vec) = tree.get_node_mut(cal_wrap) {
                                normal_vec
                                    .get_mut_style()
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
    /// - `TextValue` - Prefix text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn prefix<TextValue>(mut self, prefix: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_prefix(prefix.into());
        self
    }

    /// Sets the inner input placeholder text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input group.
    /// - `TextValue` - Placeholder text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn placeholder<TextValue>(mut self, placeholder: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_placeholder(placeholder.into());
        self
    }

    /// Sets the trailing suffix addon text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input group.
    /// - `TextValue` - Suffix text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn suffix<TextValue>(mut self, suffix: TextValue) -> Self
    where
        TextValue: Into<String>,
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
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let muted_surface: SurfaceColors = palette.surface(SurfaceRole::Muted);
        let value: Signal<String> = self.get_value();
        let Self {
            prefix,
            placeholder,
            suffix,
            ..
        } = self.clone();
        let row_fifteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            AlignItems::Center
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
        };
        let row_sixteenth_style: Style = style! {
            Height(Length::Px(geometry.get_control_md()))
            FlexShrink(0.0)
            Padding(Edges::symmetric(0.0, SPACE_SM))
            AlignItems::Center
            Background(muted_surface.get_bg())
        };
        let text_group_gamma_style: Style = style! {
            FontSize(12.0)
            TextColor(muted_surface.get_fg())
        };
        let view_quaternary_style: Style = style! {
            Width(Length::Px(geometry.get_border_width().max(1.0)))
            Height(Length::Px(geometry.get_control_md()))
            FlexShrink(0.0)
            Background(palette.get_border())
        };
        let column_fourteenth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(40.0))
        };
        view! {
            row {
                style: row_fifteenth_style
                if !prefix.is_empty() {
                    row {
                        style: row_sixteenth_style
                        text {
                            style: text_group_gamma_style
                            { prefix }
                        }
                    }
                    view {
                        style: view_quaternary_style
                    }
                }
                column {
                    style: column_fourteenth_style
                    EuvInput {
                        value: value
                        placeholder: placeholder
                        tokens: tokens
                        borderless: true
                    }
                }
                if !suffix.is_empty() {
                    view {
                        style: view_quaternary_style
                    }
                    row {
                        style: row_sixteenth_style
                        text {
                            style: text_group_gamma_style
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
    /// - `TextValue` - Leading text string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated item.
    #[must_use]
    pub fn leading<TextValue>(mut self, leading: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_leading(leading.into());
        self
    }

    /// Sets the secondary muted description line fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source item.
    /// - `TextValue` - Description string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated item.
    #[must_use]
    pub fn description<TextValue>(mut self, description: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_description(description.into());
        self
    }

    /// Sets the trailing metadata caption fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source item.
    /// - `TextValue` - Trailing label string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated item.
    #[must_use]
    pub fn trailing<TextValue>(mut self, trailing: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_trailing(trailing.into());
        self
    }

    /// Attaches an interactive click handler to this item row.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source item.
    /// - `CallbackFn` - Click callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive item.
    #[must_use]
    pub fn on_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&UiEvent) + 'static,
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let sec: SurfaceColors = palette.surface(SurfaceRole::Secondary);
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
        let row_thirteenth_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Gap(SPACE_MD)
            AlignItems::Center
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
            row_cursor
        };
        let row_fourteenth_style: Style = style! {
            Width(Length::Px(32.0))
            Height(Length::Px(32.0))
            FlexShrink(0.0)
            JustifyContent::Center
            AlignItems::Center
            Background(sec.get_bg())
            Radius(RADIUS_PILL)
            Overflow::Hidden
        };
        let text_nineteenth_style: Style = style! {
            FontSize(12.0)
            FontWeight::Bold
            TextColor(sec.get_fg())
        };
        let column_thirteenth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            Gap(SPACE_XS)
            Overflow::Hidden
        };
        let text_twentieth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            FontWeight::SemiBold
            TextColor(palette.get_card_foreground())
        };
        let text_group_alpha_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            TextColor(palette.get_muted_foreground())
        };
        let text_group_beta_style: Style = style! {
            FlexShrink(0.0)
            FontSize(12.0)
            FontWeight::Medium
            TextColor(palette.get_muted_foreground())
        };
        let row: NodeId = view! {
            row {
                style: row_thirteenth_style
                if !leading.is_empty() {
                    row {
                        style: row_fourteenth_style
                        text {
                            style: text_nineteenth_style
                            { leading }
                        }
                    }
                }
                column {
                    style: column_thirteenth_style
                    text {
                        style: text_twentieth_style
                        { title }
                    }
                    if !description.is_empty() {
                        text {
                            style: text_group_alpha_style
                            { description }
                        }
                    }
                }
                if !trailing.is_empty() {
                    text {
                        style: text_group_beta_style
                        { trailing }
                    }
                }
            }
        };
        if let Some(callback_fn) = on_click {
            let item_hover_bg: Color = palette
                .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
                .get_bg();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node_mut) = tree.get_node_mut(row) {
                        let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_paint.set_background(Some(item_hover_bg));
                        let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                    }
                },
                (),
            );
            ctx.on_click(row, move |ui_event: &UiEvent| {
                if let Ok(mut factor_val) = callback_fn.try_borrow_mut() {
                    factor_val(ui_event);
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self.clone();
        let total: usize = options.len().max(1);
        let on_cycle = move |_: &UiEvent| {
            let _: bool = {
                if let Some(mut updated_value) = selected.try_get_untracked() {
                    {
                        let item_val: &mut usize = &mut updated_value;
                        *item_val = (*item_val + 1) % total;
                    }
                    selected.set(updated_value)
                } else {
                    false
                }
            };
        };
        let label_text = move || -> String {
            let idx: usize = selected.get() % total;
            options
                .get(idx)
                .cloned()
                .unwrap_or_else(|| NATIVE_SELECT_DEFAULT_LABEL.to_string())
        };
        let paint_chevrons = move |bounds: Rect, display_list: &mut DisplayList| {
            let chevron_color: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - 3.5, cy - 2.0),
                to: Point::new(cx, cy - 5.0),
                color: chevron_color,
                width: 1.5,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, cy - 5.0),
                to: Point::new(cx + 3.5, cy - 2.0),
                color: chevron_color,
                width: 1.5,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - 3.5, cy + 2.0),
                to: Point::new(cx, cy + 5.0),
                color: chevron_color,
                width: 1.5,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, cy + 5.0),
                to: Point::new(cx + 3.5, cy + 2.0),
                color: chevron_color,
                width: 1.5,
            });
        };
        let row_twelfth_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(geometry.get_control_md()))
            Padding(Edges::symmetric(0.0, SPACE_MD))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
            Background(palette.get_background())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
            CursorIcon::Pointer
        };
        let text_eighteenth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FontSize(14.0)
            TextColor(palette.get_foreground())
            TextOverflow::Ellipsis
        };
        let canvas_style: Style = style! {
            Width(Length::Px(12.0))
            Height(Length::Px(14.0))
            FlexShrink(0.0)
        };
        let native_row: NodeId = view! {
            row {
                style: row_twelfth_style
                role: A11yRole::Button
                a11y_label: NATIVE_SELECT_A11Y_LABEL.to_string()
                on_click: on_cycle
                text {
                    style: text_eighteenth_style
                    { label_text }
                }
                canvas {
                    style: canvas_style
                    painter: paint_chevrons
                }
            }
        };
        let native_hover_bg: Color = palette
            .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
            .get_bg();
        current_context().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node_mut) = tree.get_node_mut(native_row) {
                    let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(native_hover_bg));
                    let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                }
            },
            (),
        );
        native_row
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
                .map(|(_, source_val): &(String, String)| source_val.clone())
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
            .and_then(|item_index: usize| summaries.get(item_index).cloned())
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
                let border_width: f32 = live_g.get_border_width().max(1.0);
                let bar_rad: CornerRadius = CornerRadius::all(live_g.get_radius_lg());
                let tab_rad: CornerRadius =
                    CornerRadius::all(concentric_radius(live_g.get_radius_lg(), CONTROL_INSET));
                let rad_md: CornerRadius = CornerRadius::all(live_g.get_radius_md());
                let ctrl_h: Length = Length::Px(live_g.get_control_sm());
                let shadow_xs: Shadow = live_g.get_shadow_xs();
                let summary_str: String = next_active
                    .and_then(|outer_index: usize| summaries.get(outer_index).cloned())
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
                                .set_border(Border::new(border_width, live_p.get_border()))
                                .set_radius(bar_rad);
                            tree.mark_dirty(trigger_row_id, DIRTY_PAINT);
                        }
                        for (idx, (tab_id, lbl_id, label)) in bound_tabs.iter().enumerate() {
                            let is_active: bool = next_active == Some(idx);
                            let tab_surf: SurfaceColors =
                                if is_active { live_primary } else { live_muted };
                            if let Some(node) = tree.get_node_mut(*tab_id) {
                                let computed_style: &mut Style = node.get_mut_style();
                                computed_style.get_mut_layout().set_height(ctrl_h);
                                computed_style
                                    .get_mut_paint()
                                    .set_background(Some(tab_surf.get_bg()))
                                    .set_border(Border::new(border_width, tab_surf.get_border()))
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
                            let element_style: &mut Style = node.get_mut_style();
                            element_style.get_mut_layout().set_display(panel_disp);
                            element_style
                                .get_mut_paint()
                                .set_background(Some(live_muted.get_bg()))
                                .set_border(Border::new(border_width, live_muted.get_border()))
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let ratio: Signal<f32> = self.get_split_ratio();
        let left: NodeId = self.get_left();
        let right: NodeId = self.get_right();
        let init_pct: f32 = ratio.get_untracked().clamp(0.25, 0.75) * 100.0;
        let mut left_pane: NodeId = NodeId::default();
        let mut grip: NodeId = NodeId::default();
        let mut right_pane: NodeId = NodeId::default();
        let row_tenth_style: Style = style! {
            Width(Length::Percent(100.0))
            MinHeight(Length::Px(132.0))
            AlignItems::Stretch
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
        };
        let column_eleventh_style: Style = style! {
            Width(Length::Percent(init_pct))
            MinWidth(Length::Px(0.0))
            Padding(Edges::all(SPACE_MD))
            Overflow::Hidden
        };
        let row_eleventh_style: Style = style! {
            Width(Length::Px(10.0))
            FlexShrink(0.0)
            JustifyContent::Center
            AlignItems::Center
            Background(palette.get_muted())
            CursorIcon::EwResize
            StopScrollPropagation(true)
            StopEventPropagation(true)
        };
        let view_tertiary_style: Style = style! {
            Width(Length::Px(3.0))
            Height(Length::Px(28.0))
            Radius(RADIUS_PILL)
            Background(palette.get_border())
        };
        let column_twelfth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            Padding(Edges::all(SPACE_MD))
            Overflow::Hidden
        };
        let container: NodeId = view! {
            row {
                style: row_tenth_style
                column {
                    node_ref: left_pane
                    style: column_eleventh_style
                    { left }
                }
                row {
                    node_ref: grip
                    style: row_eleventh_style
                    view {
                        style: view_tertiary_style
                    }
                }
                column {
                    node_ref: right_pane
                    style: column_twelfth_style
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
            ctx.on_pointer_move(target_node, move |ui_event: &UiEvent| {
                if !drag_move.get() {
                    return;
                }
                if let UiEventKind::PointerMove(sample_point) = ui_event.get_kind() {
                    let bounds: Rect = scene_move.with_read(
                        |tree: &SceneTree| {
                            tree.node_screen_bounds(container).unwrap_or_else(|| {
                                tree.get_node(container)
                                    .map(|scene_node: &SceneNode| {
                                        scene_node.get_layout_box().get_bounds()
                                    })
                                    .unwrap_or_default()
                            })
                        },
                        Rect::default(),
                    );
                    if bounds.get_width() > 40.0 {
                        let next: f32 = ((sample_point.get_x() - bounds.get_x())
                            / bounds.get_width())
                        .clamp(0.25, 0.75);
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
                        if let Some(item_count) = tree.get_node_mut(left_pane) {
                            item_count
                                .get_mut_style()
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
        let palette: ThemePalette = live_tokens_untracked(self.get_tokens()).get_palette();
        let Self { label, .. } = self.clone();
        if label.is_empty() {
            let view_secondary_style: Style = style! {
                Width(Length::Percent(100.0))
                Height(Length::Px(1.0))
                Background(palette.get_border())
            };
            return view! {
                view {
                    style: view_secondary_style
                }
            };
        }
        let row_ninth_style: Style = style! {
            Width(Length::Percent(100.0))
            AlignItems::Center
            Gap(SPACE_SM)
        };
        let view_style: Style = style! {
            FlexGrow(1.0)
            Height(Length::Px(1.0))
            Background(palette.get_border())
        };
        let text_seventeenth_style: Style = style! {
            FontSize(11.0)
            TextColor(palette.get_muted_foreground())
        };
        view! {
            row {
                style: row_ninth_style
                view {
                    style: view_style
                }
                text {
                    style: text_seventeenth_style
                    { label }
                }
                view {
                    style: view_style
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
            style! {
                FlexDirection::Column
                if has_items {
                    Display::Flex
                } else {
                    Display::None
                }
                Width(Length::Percent(100.0))
                Gap(SPACE_SM)
            }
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
                        let _: bool = {
                            if let Some(mut updated_value) = messages.try_get_untracked() {
                                {
                                    let text_value: &mut Vec<(String, String)> = &mut updated_value;
                                    if idx < text_value.len() {
                                        let _: (String, String) = text_value.remove(idx);
                                    }
                                }
                                messages.set(updated_value)
                            } else {
                                false
                            }
                        };
                    };
                    let row_eighth_style: Style = style! {
                        Width(Length::Percent(100.0))
                        Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                        JustifyContent::SpaceBetween
                        AlignItems::Center
                        Gap(SPACE_SM)
                        Background(live_p.get_card())
                        Border::new(live_g.get_border_width(), live_p.get_border())
                        Radius(live_g.get_radius_md())
                        live_g.get_shadow_md()
                        Overflow::Hidden
                    };
                    let column_tenth_style: Style = style! {
                        FlexGrow(1.0)
                        FlexShrink(1.0)
                        MinWidth(Length::Px(0.0))
                        Gap(SPACE_XS)
                        Overflow::Hidden
                    };
                    let text_fifteenth_style: Style = style! {
                        Width(Length::Percent(100.0))
                        FontSize(13.0)
                        FontWeight::SemiBold
                        TextColor(live_p.get_card_foreground())
                    };
                    let text_sixteenth_style: Style = style! {
                        Width(Length::Percent(100.0))
                        FontSize(12.0)
                        TextColor(live_p.get_muted_foreground())
                    };
                    view! {
                        row {
                            style: row_eighth_style
                            column {
                                style: column_tenth_style
                                text {
                                    style: text_fifteenth_style
                                    { title }
                                }
                                text {
                                    style: text_sixteenth_style
                                    { desc }
                                }
                            }
                            EuvButton {
                                label: SONNER_DISMISS_LABEL.to_string()
                                tokens: live_tok
                                ghost()
                                small()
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
        let column_ninth_style: Style = style! {
            Width(Length::Percent(100.0))
            align
        };
        view! {
            column {
                style: column_ninth_style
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let Self { title, spans, .. } = self.clone();
        let rows_data: Vec<(String, f32, Color, f32, f32)> = spans
            .into_iter()
            .map(|span: EuvTraceSpan| {
                let bar_bg: Color = palette
                    .surface(tone_to_surface_role(span.get_tone()))
                    .get_bg();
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
        let make_offset_style: fn(f32) -> Style = |offset_percent: f32| -> Style {
            style! {
                Width(Length::Percent(offset_percent))
                Height(Length::Percent(100.0))
            }
        };
        let make_bar_style: fn(f32, Color) -> Style =
            |width_percent: f32, fill_color: Color| -> Style {
                style! {
                    Width(Length::Percent(width_percent))
                    Height(Length::Percent(100.0))
                    Background(fill_color)
                    Radius(RADIUS_PILL)
                }
            };
        let column_seventh_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::all(SPACE_MD))
            Gap(SPACE_SM)
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
        };
        let text_twelfth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.5)
            FontWeight::SemiBold
            TextColor(palette.get_card_foreground())
        };
        let column_eighth_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_XS)
        };
        let row_sixth_style: Style = style! {
            Width(Length::Percent(100.0))
            JustifyContent::SpaceBetween
            AlignItems::Center
            Gap(SPACE_SM)
        };
        let text_thirteenth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            FontSize(12.0)
            FontWeight::Medium
            TextColor(palette.get_card_foreground())
        };
        let text_fourteenth_style: Style = style! {
            FlexShrink(0.0)
            FontSize(11.5)
            TextColor(palette.get_muted_foreground())
        };
        let row_seventh_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(8.0))
            Background(palette.get_muted())
            Radius(RADIUS_PILL)
            Overflow::Hidden
        };
        view! {
            column {
                style: column_seventh_style
                text {
                    style: text_twelfth_style
                    { title }
                }
                for (name, dur_ms, bar_bg, left_pct, bar_pct) in rows_data.into_iter() {
                    column {
                        style: column_eighth_style
                        row {
                            style: row_sixth_style
                            text {
                                style: text_thirteenth_style
                                { name }
                            }
                            text {
                                style: text_fourteenth_style
                                { format!("{dur_ms:.2}ms") }
                            }
                        }
                        row {
                            style: row_seventh_style
                            if left_pct > 0.5 {
                                view {
                                    style: make_offset_style(left_pct)
                                }
                            }
                            view {
                                style: make_bar_style(bar_pct, bar_bg)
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
        let palette: ThemePalette = init_tok.get_palette();
        let muted: SurfaceColors = palette.surface(SurfaceRole::Muted);
        let visible: Signal<bool> = self.get_visible();
        let Self { filename, meta, .. } = self.clone();
        let attach_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let live_muted: SurfaceColors = live_p.surface(SurfaceRole::Muted);
            style! {
                FlexDirection::Row
                if visible.get() {
                    Display::Flex
                } else {
                    Display::None
                }
                Width(Length::Percent(100.0))
                JustifyContent::SpaceBetween
                AlignItems::Center
                Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Gap(SPACE_SM)
                Background(live_muted.get_bg())
                Border::new(live_g.get_border_width(), live_muted.get_border())
                Radius(live_g.get_radius_md())
                Overflow::Hidden
            }
        };
        let on_remove_attach = move |_: &UiEvent| {
            let _: bool = visible.set_if_changed(false);
        };
        let column_sixth_style: Style = style! {
            FlexGrow(1.0)
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            Gap(SPACE_XS)
            Overflow::Hidden
        };
        let text_tenth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            FontWeight::Medium
            TextColor(muted.get_fg())
        };
        let text_eleventh_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(11.5)
            TextColor(palette.get_muted_foreground())
        };
        let root: NodeId = view! {
            row {
                bind_style: attach_style
                column {
                    style: column_sixth_style
                    text {
                        style: text_tenth_style
                        { filename }
                    }
                    text {
                        style: text_eleventh_style
                        { meta }
                    }
                }
                EuvButton {
                    label: ATTACHMENT_REMOVE_LABEL.to_string()
                    tokens: init_tok
                    outline()
                    small()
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
    /// - `TextValue` - Timestamp caption string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated bubble.
    #[must_use]
    pub fn timestamp<TextValue>(mut self, timestamp: TextValue) -> Self
    where
        TextValue: Into<String>,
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let outgoing: bool = self.get_outgoing();
        let Self {
            author,
            content,
            timestamp,
            ..
        } = self.clone();
        let surf: SurfaceColors = if outgoing {
            palette.surface(SurfaceRole::Primary)
        } else {
            palette.surface(SurfaceRole::Muted)
        };
        let fg: Color = surf.get_fg();
        let meta_fg: Color = if outgoing {
            let soft: Color = fg.multiply_alpha(0.85);
            let opaque_bg: Color = blend_over(surf.get_bg(), palette.get_background());
            let blended: Color = blend_over(soft, opaque_bg);
            if contrast_ratio(blended, opaque_bg) >= CONTRAST_MIN_TEXT {
                soft
            } else {
                fg
            }
        } else {
            palette.get_muted_foreground()
        };
        let header_line: String = if timestamp.is_empty() {
            author
        } else {
            format!("{author} · {timestamp}")
        };
        let row_fifth_style: Style = style! {
            Width(Length::Percent(100.0))
            if outgoing { JustifyContent::End } else { JustifyContent::Start }
            Overflow::Hidden
        };
        let column_fifth_style: Style = style! {
            Width(Length::Percent(86.0))
            MinWidth(Length::Px(0.0))
            FlexShrink(1.0)
            Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Gap(SPACE_XS)
            Background(surf.get_bg())
            Border::new(if outgoing { 0.0 } else { geometry.get_border_width() }, surf.get_border())
            Radius(geometry.get_radius_lg())
            Overflow::Hidden
        };
        let text_eighth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(11.0)
            FontWeight::SemiBold
            TextColor(meta_fg)
        };
        let text_ninth_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            TextColor(fg)
        };
        view! {
            row {
                style: row_fifth_style
                column {
                    style: column_fifth_style
                    text {
                        style: text_eighth_style
                        { header_line }
                    }
                    text {
                        style: text_ninth_style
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let dot_surf: SurfaceColors = palette.surface(tone_to_surface_role(self.get_tone()));
        let Self { code, label, .. } = self.clone();
        let row_tertiary_style: Style = style! {
            Width(Length::FitContent)
            AlignItems::Center
            Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Gap(SPACE_XS)
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
        };
        let row_quaternary_style: Style = style! {
            Width(Length::Px(20.0))
            Height(Length::Px(20.0))
            FlexShrink(0.0)
            JustifyContent::Center
            AlignItems::Center
            Background(dot_surf.get_bg())
            Radius(RADIUS_PILL)
            Overflow::Hidden
        };
        let text_sixth_style: Style = style! {
            FontSize(10.5)
            FontWeight::Bold
            TextColor(dot_surf.get_fg())
            TextAlign::Center
        };
        let text_seventh_style: Style = style! {
            FontSize(12.0)
            FontWeight::Medium
            TextColor(palette.get_card_foreground())
        };
        view! {
            row {
                style: row_tertiary_style
                row {
                    style: row_quaternary_style
                    text {
                        style: text_sixth_style
                        { code }
                    }
                }
                text {
                    style: text_seventh_style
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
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
            let row_secondary_style: Style = style! {
                Width(Length::Percent(100.0))
                Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                AlignItems::Center
                Overflow::Hidden
                Background(bg)
                Border::new(border.get_width(), border.get_color())
                Radius(geometry.get_radius_sm())
                CursorIcon::Pointer
            };
            let text_fifth_style: Style = style! {
                Width(Length::Percent(100.0))
                FontSize(13.0)
                if is_sel {
                    FontWeight::SemiBold
                } else {
                    FontWeight::Medium
                }
                TextColor(fg)
            };
            let opt_id: NodeId = view! {
                row {
                    style: row_secondary_style
                    on_click: on_pick
                    text {
                        node_ref: lbl_id
                        style: text_fifth_style
                        { opt }
                    }
                }
            };
            opt_nodes.push(opt_id);
            owned_nodes.push(opt_id);
            owned_nodes.push(lbl_id);
            bound_opts.push((opt_id, lbl_id));
        }
        let column_quaternary_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::all(SPACE_MD))
            Gap(SPACE_SM)
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(geometry.get_radius_lg())
            Overflow::Hidden
        };
        let text_quaternary_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.5)
            FontWeight::SemiBold
            TextColor(palette.get_card_foreground())
        };
        let root: NodeId = view! {
            column {
                style: column_quaternary_style
                text {
                    style: text_quaternary_style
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
                            if let Some(item_count) = tree.get_node_mut(*opt_id) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(bg))
                                    .set_border(border);
                                tree.mark_dirty(*opt_id, DIRTY_PAINT);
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
        let palette: ThemePalette = tokens.get_palette();
        let border_width: f32 = tokens.get_geometry().get_border_width();
        if selected {
            let accent: SurfaceColors = palette.surface(SurfaceRole::Accent);
            (
                accent.get_bg(),
                accent.get_fg(),
                Border::new(border_width, palette.get_primary()),
            )
        } else {
            let base: SurfaceColors = palette.surface(SurfaceRole::Background);
            (
                base.get_bg(),
                base.get_fg(),
                Border::new(border_width, base.get_border()),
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let muted_surface: SurfaceColors = palette.surface(SurfaceRole::Muted);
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
        let menu_radius: f32 = geometry.get_radius_lg();
        let item_radius: f32 = concentric_radius(menu_radius, CONTROL_INSET);
        let mut trigger: NodeId = NodeId::default();
        let mut menu: NodeId = NodeId::default();
        let on_toggle_trigger = move |_: &UiEvent| {
            let _: bool = open.set(!open.get_untracked());
        };
        let item_nodes: Vec<NodeId> = items
            .into_iter()
            .enumerate()
            .map(|(idx, item_label): (usize, String)| {
                let on_pick_item = move |_: &UiEvent| {
                    let _: bool = selected.set_if_changed(Some(idx));
                    let _: bool = open.set_if_changed(false);
                };
                let row_style: Style = style! {
                    Width(Length::Percent(100.0))
                    Height(Length::Px(geometry.get_control_sm()))
                    AlignItems::Center
                    Padding(Edges::symmetric(0.0, SPACE_MD))
                    Radius(item_radius)
                    Overflow::Hidden
                    CursorIcon::Pointer
                };
                let text_tertiary_style: Style = style! {
                    Width(Length::Percent(100.0))
                    FontSize(13.0)
                    TextColor(palette.get_card_foreground())
                    TextOverflow::Ellipsis
                };
                view! {
                    row {
                        style: row_style
                        role: A11yRole::MenuItem
                        a11y_label: item_label.clone()
                        on_click: on_pick_item
                        text {
                            style: text_tertiary_style
                            { item_label }
                        }
                    }
                }
            })
            .collect();
        let column_style: Style = style! {
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        };
        let column_secondary_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::symmetric(SPACE_MD, SPACE_LG))
            JustifyContent::Center
            AlignItems::Center
            Gap(SPACE_XS)
            Background(muted_surface.get_bg())
            Border::new(geometry.get_border_width(), muted_surface.get_border())
            Radius(geometry.get_radius_md())
            Overflow::Hidden
            CursorIcon::Pointer
        };
        let text_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(13.0)
            FontWeight::SemiBold
            TextColor(muted_surface.get_fg())
            TextAlign::Center
        };
        let text_secondary_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(11.5)
            TextColor(palette.get_muted_foreground())
            TextAlign::Center
        };
        let column_tertiary_style: Style = style! {
            if init_open { Display::Flex } else { Display::None }
            Width(Length::Percent(100.0))
            Padding(Edges::all(CONTROL_INSET))
            Gap(CONTROL_INSET)
            Background(palette.get_card())
            Border::new(geometry.get_border_width(), palette.get_border())
            Radius(menu_radius)
            Overflow::Hidden
            geometry.get_shadow_md()
            ZIndex(Z_INDEX_FLOATING)
        };
        let wrap: NodeId = view! {
            column {
                style: column_style
                column {
                    node_ref: trigger
                    style: column_secondary_style
                    role: A11yRole::Button
                    a11y_label: trigger_label.clone()
                    on_click: on_toggle_trigger
                    text {
                        style: text_style
                        { trigger_label }
                    }
                    text {
                        style: text_secondary_style
                        { CONTEXT_MENU_HINT_LABEL }
                    }
                }
                column {
                    node_ref: menu
                    style: column_tertiary_style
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
                .map(|ui_event: GestureEvent| ui_event.get_sequence())
                .unwrap_or(0),
        ));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, CONTEXT_MENU_OVERLAY_NAME, Z_INDEX_DRAWER - 10);
            let _: Effect = Effect::new(move || {
                if let Some(dispatched_event) = gesture_sig.get()
                    && dispatched_event.get_sequence()
                        != last_seq.replace(dispatched_event.get_sequence())
                    && dispatched_event.get_kind() == GestureEventKind::LongPress
                    && let Some(bounds) = handle.node_screen_bounds(trigger)
                {
                    let pos: Point = dispatched_event.get_position();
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
                                .unwrap_or((0.0, -6.0, true));
                            let start_op: f32 = if was_hidden { 0.0 } else { cur_op };
                            let start_ty: f32 = if was_hidden { -6.0 } else { cur_ty };
                            tree.cancel_subtree_transitions(menu);
                            if let Some(item_count) = tree.get_node_mut(menu) {
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style.get_mut_layout().set_display(Display::Flex);
                                computed_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto);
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
                                .map(|node_entry: &SceneNode| {
                                    let paint: PaintStyle = node_entry.style_ref().get_paint();
                                    (paint.get_opacity(), paint.get_transform().get_translate_y())
                                })
                                .unwrap_or((1.0, 0.0));
                            tree.cancel_subtree_transitions(menu);
                            if let Some(normal_vec) = tree.get_node_mut(menu) {
                                normal_vec
                                    .get_mut_style()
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
