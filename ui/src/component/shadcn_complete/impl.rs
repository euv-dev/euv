use super::*;

/// Component rendering implementation for [`EuvChart`].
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
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let kind: EuvChartKind = self.get_kind();
        let Self { title, data, .. } = self.clone();
        let max_val: f32 = data
            .iter()
            .map(EuvChartPoint::get_value)
            .fold(1.0_f32, f32::max);
        let precomputed_pts: Vec<(f32, String)> = data
            .into_iter()
            .map(|pt: EuvChartPoint| {
                let frac: f32 = (pt.get_value() / max_val).clamp(0.0, 1.0);
                (frac, pt.get_label().clone())
            })
            .collect();
        let cache_key: Cell<(Rect, [Color; 3], u32)> =
            Cell::new((Rect::default(), [COLOR_TRANSPARENT; 3], 0));
        let cache_cmds: RefCell<Vec<DrawCommand>> = RefCell::new(Vec::new());
        let paint_chart = move |bounds: Rect, display_list: &mut DisplayList| {
            if precomputed_pts.is_empty() || bounds.get_width().min(bounds.get_height()) < 4.0 {
                return;
            }
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let bar_color: Color = live_p.get_primary();
            let grid_color: Color = live_p.get_border();
            let label_color: Color = live_p.get_muted_foreground();
            let radius_sm: f32 = live_g.get_radius_sm();
            let radius_bits: u32 = radius_sm.to_bits();
            let cur_key: (Rect, [Color; 3], u32) =
                (bounds, [bar_color, grid_color, label_color], radius_bits);
            if let Ok(guard) = cache_cmds.try_borrow()
                && !guard.is_empty()
                && cache_key.get() == cur_key
            {
                display_list.extend_commands(guard.as_slice());
                return;
            }
            let mut cmds: Vec<DrawCommand> = Vec::with_capacity(precomputed_pts.len() * 3 + 8);
            cmds.push(DrawCommand::PushClip(bounds));
            let pad_x: f32 = 12.0_f32.min(bounds.get_width() * 0.15);
            let pad_top: f32 = 10.0;
            let pad_bottom: f32 = 24.0;
            let plot_w: f32 = (bounds.get_width() - pad_x * 2.0).max(1.0);
            let plot_h: f32 = (bounds.get_height() - pad_top - pad_bottom).max(1.0);
            let grid_stroke: Color = grid_color.multiply_alpha(0.6);
            for step in 0..=3 {
                let gy: f32 = bounds.get_y() + pad_top + plot_h * (step as f32) / 3.0;
                cmds.push(DrawCommand::Line {
                    from: Point::new(bounds.get_x() + pad_x, gy),
                    to: Point::new(bounds.get_x() + pad_x + plot_w, gy),
                    color: grid_stroke,
                    width: 1.0,
                });
            }
            let count: usize = precomputed_pts.len();
            let slot_w: f32 = plot_w / (count as f32);
            let label_stride: usize = ((36.0 / slot_w.max(1.0)).ceil() as usize).max(1);
            let base_y: f32 = bounds.get_y() + pad_top + plot_h;
            let area_col: Color = bar_color.multiply_alpha(0.22);
            let bar_radius: CornerRadius = CornerRadius::new(radius_sm, radius_sm, 0.0, 0.0);
            let mut lbl_st: TextStyle = TextStyle::default();
            lbl_st.set_font_size(10.0).set_color(label_color);
            let mut prev_pt: Option<Point> = None;
            for (item_index, (frac, label_str)) in precomputed_pts.iter().enumerate() {
                let cx: f32 = bounds.get_x() + pad_x + slot_w * ((item_index as f32) + 0.5);
                let cy: f32 = bounds.get_y() + pad_top + plot_h * (1.0 - *frac);
                match kind {
                    EuvChartKind::Bar => {
                        let bar_w: f32 = (slot_w * 0.56).clamp(2.0, 36.0).min(slot_w.max(2.0));
                        let bh: f32 = (base_y - cy).max(3.0);
                        cmds.push(DrawCommand::FillRoundedRect {
                            rect: Rect::new(cx - bar_w * 0.5, cy, bar_w, bh),
                            color: bar_color,
                            radius: bar_radius,
                            border: Border::default(),
                        });
                    }
                    EuvChartKind::Line | EuvChartKind::Area => {
                        let cur: Point = Point::new(cx, cy);
                        if let Some(prev) = prev_pt {
                            if kind == EuvChartKind::Area {
                                cmds.push(DrawCommand::Triangle {
                                    p0: prev,
                                    p1: cur,
                                    p2: Point::new(cur.get_x(), base_y),
                                    color: area_col,
                                });
                                cmds.push(DrawCommand::Triangle {
                                    p0: prev,
                                    p1: Point::new(cur.get_x(), base_y),
                                    p2: Point::new(prev.get_x(), base_y),
                                    color: area_col,
                                });
                            }
                            cmds.push(DrawCommand::Line {
                                from: prev,
                                to: cur,
                                color: bar_color,
                                width: 2.5,
                            });
                        }
                        cmds.push(DrawCommand::Circle {
                            center: cur,
                            radius: 3.5,
                            color: bar_color,
                        });
                        prev_pt = Some(cur);
                    }
                    EuvChartKind::Custom(accent) => {
                        let bar_w: f32 = (slot_w * 0.48).clamp(2.0, 32.0).min(slot_w.max(2.0));
                        let bh: f32 = (base_y - cy).max(3.0);
                        cmds.push(DrawCommand::FillRoundedRect {
                            rect: Rect::new(cx - bar_w * 0.5, cy, bar_w, bh),
                            color: accent.multiply_alpha(0.32),
                            radius: bar_radius,
                            border: Border::default(),
                        });
                        let cur: Point = Point::new(cx, cy);
                        if let Some(prev) = prev_pt {
                            cmds.push(DrawCommand::Line {
                                from: prev,
                                to: cur,
                                color: accent,
                                width: 2.5,
                            });
                        }
                        cmds.push(DrawCommand::Circle {
                            center: cur,
                            radius: 3.5,
                            color: accent,
                        });
                        prev_pt = Some(cur);
                    }
                }
                if item_index % label_stride == 0 {
                    let lbl_w: f32 = (slot_w * (label_stride as f32) * 0.92).clamp(16.0, plot_w);
                    let lbl_x: f32 = (cx - lbl_w * 0.5)
                        .max(bounds.get_x())
                        .min((bounds.right() - lbl_w).max(bounds.get_x()));
                    cmds.push(DrawCommand::TextRun {
                        rect: Rect::new(lbl_x, base_y + 6.0, lbl_w, 14.0),
                        text: label_str.clone(),
                        style: lbl_st,
                    });
                }
            }
            cmds.push(DrawCommand::PopClip);
            display_list.extend_commands(cmds.as_slice());
            if let Ok(mut guard) = cache_cmds.try_borrow_mut() {
                cache_key.set(cur_key);
                *guard = cmds;
            }
        };
        let parts: &EuvPartStyles = self.get_parts();
        let column_group_beta_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::One)
                Space::Padding(Edges::all(SPACE_LG))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let text_group_eta_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_card_foreground())
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
            },
        );
        let canvas_quaternary_style: Style = parts.apply(
            EuvUiPart::Content,
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Height::Size(Length::Number(150.0))
                Layout::Overflow(Overflow::Hidden)
            },
        );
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

/// Component rendering implementation for [`EuvCombobox`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let Self {
            placeholder,
            options,
            query: query_opt,
            selected,
            open,
            tokens,
            ..
        } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let panel_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Popover),
            parts.get(EuvUiPart::Panel),
        );
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let item_text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let base_tokens: ThemeTokens = *tokens;
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<usize> = *selected;
        let open: Signal<bool> = *open;
        let query: Signal<String> = query_opt.unwrap_or_else(|| Signal::new(String::new()));
        let active_idx: Signal<usize> = Signal::new(selected.get_untracked());
        let combo_trigger_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let combo_panel_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let resolved_ph: String = if placeholder.is_empty() {
            COMBOBOX_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let opts_shared: Rc<[String]> = Rc::from(options.as_slice());
        let opts_trigger: Rc<[String]> = Rc::clone(&opts_shared);
        let opts_filter: Rc<[String]> = opts_shared;
        let opts_key: Rc<[String]> = Rc::clone(&opts_filter);
        let init_open: bool = open.get_untracked();
        let mut panel: NodeId = NodeId::default();
        let on_toggle = move |_: &Event| {
            if !open.get_untracked() {
                let _: bool = active_idx.set_if_changed(selected.get_untracked());
            }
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
        let blur_trigger: Rc<Cell<NodeId>> = Rc::clone(&combo_trigger_ref);
        let blur_panel: Rc<Cell<NodeId>> = Rc::clone(&combo_panel_ref);
        let blur_scene: SceneHandle = ctx.get_scene().clone();
        let close_on_focus_exit: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let trigger: NodeId = blur_trigger.get();
            let panel: NodeId = blur_panel.get();
            let should_close: bool = blur_scene.with_read(
                |tree: &SceneTree| match tree.get_focus().focused_node() {
                    Some(focused) => {
                        !tree.is_in_subtree(focused, trigger) && !tree.is_in_subtree(focused, panel)
                    }
                    None => true,
                },
                true,
            );
            if should_close {
                let _: bool = open.set_if_changed(false);
            }
        }));
        let blur_build: EventHandler = Rc::clone(&close_on_focus_exit);
        let init_active: usize = active_idx.get_untracked();
        let init_accent: SurfaceColors = palette.surface(SurfaceRole::Accent);
        let init_card: SurfaceColors = palette.surface(SurfaceRole::Card);
        let init_item_radius: f32 = concentric_radius(geometry.get_radius_lg(), CONTROL_INSET);
        let init_hover_sel: Color = palette
            .interaction_colors(InteractionRole::OptionItem, true, true, false)
            .get_bg();
        let init_hover_unsel: Color = palette
            .interaction_colors(InteractionRole::OptionItem, false, true, false)
            .get_bg();
        let row_base_unsel: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(geometry.get_control_sm()))
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Flex::AlignItems(AlignItems::Center)
            Paint::Radius(Length::Number(init_item_radius))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(COLOR_TRANSPARENT)
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(item_ov);
        let row_base_sel: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(geometry.get_control_sm()))
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Flex::AlignItems(AlignItems::Center)
            Paint::Radius(Length::Number(init_item_radius))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(init_accent.get_bg())
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(EuvPartStyles::combine_optional(item_ov, active_item_ov));
        let text_base_unsel: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Normal)
            Text::Color(init_card.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(item_text_ov);
        let text_base_sel: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(init_accent.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(item_text_ov);
        let mut hover_paint_unsel: PaintStyle = row_base_unsel.get_paint();
        let _: &mut PaintStyle = hover_paint_unsel.set_background(Some(init_hover_unsel));
        let mut hover_paint_sel: PaintStyle = row_base_sel.get_paint();
        let _: &mut PaintStyle = hover_paint_sel.set_background(Some(init_hover_sel));
        let batch_scene: SceneHandle = ctx.get_scene().clone();
        let pre_mounted_rows: Vec<(NodeId, NodeId)> = batch_scene.with_mount_batch(|| {
            let mut pairs: Vec<(NodeId, NodeId)> = Vec::with_capacity(opts_filter.len());
            for (idx, opt) in opts_filter.iter().enumerate() {
                let is_sel: bool = idx == init_active;
                let row_label: String = if is_sel {
                    format!("* {opt}")
                } else {
                    opt.clone()
                };
                let on_pick = move |_: &Event| {
                    let _: bool = selected.set_if_changed(idx);
                    let _: bool = active_idx.set_if_changed(idx);
                    let _: bool = open.set_if_changed(false);
                };
                let mut text_id: NodeId = NodeId::default();
                let row_style: Style = if is_sel { row_base_sel } else { row_base_unsel };
                let txt_style: Style = if is_sel {
                    text_base_sel
                } else {
                    text_base_unsel
                };
                let row_id: NodeId = view! {
                    row {
                        style: row_style
                        on_click: on_pick
                        text {
                            node_ref: text_id
                            style: txt_style
                            { row_label }
                        }
                    }
                };
                let row_blur: EventHandler = Rc::clone(&blur_build);
                ctx.on_blur(row_id, move |event: &Event| {
                    if let Ok(mut handler) = row_blur.try_borrow_mut() {
                        handler(event);
                    }
                });
                attach_floating_portal_close_keys(&mut ctx, open, &[row_id]);
                pairs.push((row_id, text_id));
            }
            pairs
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for (idx, &(row_id, _)) in pre_mounted_rows.iter().enumerate() {
                    if let Some(node_mut) = tree.get_node_mut(row_id) {
                        let hp: PaintStyle = if idx == init_active {
                            hover_paint_sel
                        } else {
                            hover_paint_unsel
                        };
                        let _: &mut SceneNode = node_mut.set_hover_style(Some(hp));
                    }
                }
            },
            (),
        );
        let option_rows_rc: Rc<[(NodeId, NodeId)]> = Rc::from(pre_mounted_rows);
        let column_nineteenth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let row_nineteenth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_background())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(trigger_ov);
        let text_group_epsilon_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(14.0))
            Text::Color(palette.get_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov);
        let canvas_tertiary_style: Style = parts.apply(
            EuvUiPart::Icon,
            style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(12.0))
                Flex::Shrink(FlexFactor::None)
            },
        );
        let column_twentieth_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(panel_ov);
        let column_group_alpha_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::One)
            Space::Gap(Length::Number(CONTROL_INSET))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopScroll(Toggle::On)
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open, Z_INDEX_FLOATING, init_open);
        let mut combo_trigger: NodeId = NodeId::default();
        let mut combo_trigger_text: NodeId = NodeId::default();
        let mut combo_chevron: NodeId = NodeId::default();
        let mut combo_input: NodeId = NodeId::default();
        let mut combo_list_col: NodeId = NodeId::default();
        let wrap: NodeId = view! {
            column {
                style: column_nineteenth_style
                row {
                    node_ref: combo_trigger
                    style: row_nineteenth_style
                    role: A11yRole::Button
                    a11y_label: COMBOBOX_TRIGGER_A11Y.to_string()
                    on_click: on_toggle
                    text {
                        node_ref: combo_trigger_text
                        style: text_group_epsilon_style
                        { trigger_text }
                    }
                    canvas {
                        node_ref: combo_chevron
                        style: canvas_tertiary_style
                        painter: paint_chevron
                    }
                }
                portal {
                    node_ref: panel
                    style: column_twentieth_style
                    EuvInput {
                        node_ref: combo_input
                        value: query
                        placeholder: resolved_ph
                        tokens: init_tok
                    }
                    column {
                        node_ref: combo_list_col
                        style: column_group_alpha_style
                    }
                }
                { backdrop }
            }
        };
        combo_trigger_ref.set(combo_trigger);
        combo_panel_ref.set(panel);
        let on_input_key = move |ui_event: &Event| {
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            let text_value: String = query.get_untracked();
            let q_ascii: bool = text_value.is_ascii();
            let needle_unicode: String = if q_ascii || text_value.is_empty() {
                String::new()
            } else {
                text_value.to_lowercase()
            };
            let matches: Vec<usize> = opts_key
                .iter()
                .enumerate()
                .filter_map(|(idx, opt): (usize, &String)| {
                    let matched: bool = if text_value.is_empty() {
                        true
                    } else if q_ascii {
                        contains_ascii_ignore_case(opt.as_str(), text_value.as_str())
                    } else {
                        opt.to_lowercase().contains(&needle_unicode)
                    };
                    matched.then_some(idx)
                })
                .collect();
            match code {
                KeyCode::ArrowDown | KeyCode::ArrowUp if !matches.is_empty() => {
                    let current: usize = active_idx.get_untracked();
                    let next: usize =
                        if let Some(pos) = matches.iter().position(|idx: &usize| *idx == current) {
                            if *code == KeyCode::ArrowDown {
                                matches[(pos + 1) % matches.len()]
                            } else {
                                matches[(pos + matches.len() - 1) % matches.len()]
                            }
                        } else {
                            matches[0]
                        };
                    let _: bool = open.set_if_changed(true);
                    let _: bool = active_idx.set_if_changed(next);
                }
                KeyCode::Enter if open.get_untracked() && !matches.is_empty() => {
                    let current: usize = active_idx.get_untracked();
                    let chosen: usize = if matches.contains(&current) {
                        current
                    } else {
                        matches[0]
                    };
                    let _: bool = selected.set_if_changed(chosen);
                    let _: bool = active_idx.set_if_changed(chosen);
                    let _: bool = open.set_if_changed(false);
                }
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = open.set_if_changed(false);
                }
                _ => {}
            }
        };
        ctx.on_key(combo_input, on_input_key);
        let trigger_blur: EventHandler = Rc::clone(&close_on_focus_exit);
        ctx.on_blur(combo_trigger, move |event: &Event| {
            if let Ok(mut handler) = trigger_blur.try_borrow_mut() {
                handler(event);
            }
        });
        let input_blur: EventHandler = Rc::clone(&close_on_focus_exit);
        ctx.on_blur(combo_input, move |event: &Event| {
            if let Ok(mut handler) = input_blur.try_borrow_mut() {
                handler(event);
            }
        });
        attach_floating_portal_close_keys(&mut ctx, open, &[combo_trigger, panel]);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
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
        let handle_theme: SceneHandle = handle_panel.clone();
        let handle_list: SceneHandle = handle_panel.clone();
        let handle_cleanup: SceneHandle = handle_panel.clone();
        let rows_cleanup: Rc<[(NodeId, NodeId)]> = Rc::clone(&option_rows_rc);
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = UiThemeState::active().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                handle_cleanup.with_write(
                    |tree: &mut SceneTree| {
                        for &(row_id, _) in rows_cleanup.iter() {
                            if tree
                                .get_node(row_id)
                                .is_some_and(|node: &SceneNode| node.parent_id().is_none())
                            {
                                tree.dispose_subtree(row_id);
                            }
                        }
                    },
                    (),
                );
            });
            let prev_list_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
            let prev_list_active: Cell<usize> = Cell::new(init_active);
            let list_initialized: Cell<bool> = Cell::new(false);
            let visible_scratch: RefCell<Vec<NodeId>> =
                RefCell::new(Vec::with_capacity(opts_filter.len()));
            let _: Effect = Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_key: ThemeKey = live_tok.key();
                let theme_changed: bool = prev_list_theme.replace(live_key) != live_key;
                let cur_active: usize = active_idx.get();
                let old_active: usize = prev_list_active.replace(cur_active);
                let first_run: bool = !list_initialized.replace(true);
                let mut vis_buf: RefMut<'_, Vec<NodeId>> = visible_scratch.borrow_mut();
                vis_buf.clear();
                query.with_ref(|text_value: &String| {
                    let q_empty: bool = text_value.is_empty();
                    let q_ascii: bool = text_value.is_ascii();
                    let needle_unicode: String = if q_ascii || q_empty {
                        String::new()
                    } else {
                        text_value.to_lowercase()
                    };
                    for (idx, opt) in opts_filter.iter().enumerate() {
                        if !q_empty {
                            let matched: bool = if q_ascii {
                                contains_ascii_ignore_case(opt.as_str(), text_value.as_str())
                            } else {
                                opt.to_lowercase().contains(&needle_unicode)
                            };
                            if !matched {
                                continue;
                            }
                        }
                        vis_buf.push(option_rows_rc[idx].0);
                    }
                });
                let active_changed: bool = old_active != cur_active;
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let accent: SurfaceColors = live_p.surface(SurfaceRole::Accent);
                let card: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
                let hover_sel_bg: Color = live_p
                    .interaction_colors(InteractionRole::OptionItem, true, true, false)
                    .get_bg();
                let hover_unsel_bg: Color = live_p
                    .interaction_colors(InteractionRole::OptionItem, false, true, false)
                    .get_bg();
                let active_ov_combined: Option<Style> =
                    EuvPartStyles::combine_optional(item_ov, active_item_ov);
                handle_list.with_write(
                    |tree: &mut SceneTree| {
                        if theme_changed || active_changed {
                            for idx in 0..option_rows_rc.len() {
                                if !theme_changed && idx != old_active && idx != cur_active {
                                    continue;
                                }
                                let is_sel: bool = idx == cur_active;
                                let (row_id, text_id): (NodeId, NodeId) = option_rows_rc[idx];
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
                                let eff_ov: Option<Style> =
                                    if is_sel { active_ov_combined } else { item_ov };
                                let hover_bg: Color =
                                    if is_sel { hover_sel_bg } else { hover_unsel_bg };
                                if let Some(row_node) = tree.get_node_mut(row_id) {
                                    let _: &mut LayoutStyle = row_node
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_height(Length::Number(live_g.get_control_sm()));
                                    let paint: &mut PaintStyle =
                                        row_node.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle = paint
                                        .set_background(Some(row_bg))
                                        .set_radius(CornerRadius::all(item_radius));
                                    EuvPartStyles::reapply_paint_overrides(paint, eff_ov);
                                    let mut hp: PaintStyle = *paint;
                                    let _: &mut PaintStyle = hp.set_background(Some(hover_bg));
                                    let _: &mut SceneNode = row_node.set_hover_style(Some(hp));
                                    tree.mark_dirty(row_id, DIRTY_PAINT);
                                }
                                if let Some(txt_node) = tree.get_node_mut(text_id) {
                                    let ts: &mut TextStyle =
                                        txt_node.get_mut_style().get_mut_text();
                                    let _: &mut TextStyle = ts
                                        .set_weight(if is_sel {
                                            FontWeight::SemiBold
                                        } else {
                                            FontWeight::Normal
                                        })
                                        .set_color(row_fg);
                                    EuvPartStyles::reapply_text_overrides(ts, item_text_ov);
                                    if let NodeKind::Text(ref mut s) = *txt_node.get_mut_kind() {
                                        s.clear();
                                        if is_sel {
                                            s.push_str("* ");
                                        }
                                        s.push_str(opts_filter[idx].as_str());
                                    }
                                    tree.mark_dirty(text_id, DIRTY_TEXT | DIRTY_PAINT);
                                }
                            }
                        }
                        if first_run
                            || tree
                                .children_iter(combo_list_col)
                                .ne(vis_buf.iter().copied())
                        {
                            let _: bool =
                                tree.set_children_detached(combo_list_col, vis_buf.as_slice());
                        }
                    },
                    (),
                );
            });
            let _: Effect =
                EuvOverlayStack::bind_signal(open, COMBOBOX_OVERLAY_NAME, Z_INDEX_FLOATING);
            let prev_selected: Cell<usize> = Cell::new(selected.get_untracked());
            let _: Effect = Effect::new(move || {
                let next_selected: usize = selected.get();
                if prev_selected.replace(next_selected) != next_selected {
                    let _: bool = active_idx.set_if_changed(next_selected);
                }
            });
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let previous: ThemeKey = prev_theme.replace(tok.key());
                if previous == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let hover: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::OutlineSurface, false, true, false);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(trigger) = tree.get_node_mut(combo_trigger) {
                            let paint: &mut PaintStyle = trigger.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(live_p.get_background()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_p.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(paint, trigger_ov);
                            let mut hover_paint: PaintStyle = *paint;
                            let _: &mut PaintStyle =
                                hover_paint.set_background(Some(hover.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut hover_paint, trigger_ov);
                            let _: &mut SceneNode = trigger.set_hover_style(Some(hover_paint));
                            tree.mark_dirty(combo_trigger, DIRTY_PAINT);
                        }
                        if let Some(text) = tree.get_node_mut(combo_trigger_text) {
                            let ts: &mut TextStyle = text.get_mut_style().get_mut_text();
                            let _: &mut TextStyle = ts.set_color(live_p.get_foreground());
                            EuvPartStyles::reapply_text_overrides(ts, label_ov);
                            tree.mark_dirty(combo_trigger_text, DIRTY_PAINT);
                        }
                        if let Some(panel_node) = tree.get_node_mut(panel) {
                            let paint: &mut PaintStyle = panel_node.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(live_p.get_card()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_p.get_border(),
                                ))
                                .set_radius(CornerRadius::all(live_g.get_radius_lg()));
                            EuvPartStyles::reapply_paint_overrides(paint, panel_ov);
                            tree.mark_dirty(panel, DIRTY_PAINT);
                        }
                        tree.mark_dirty(combo_chevron, DIRTY_PAINT);
                    },
                    (),
                );
            });
            bind_floating_portal_effect(
                ctx.clone(),
                handle_panel,
                open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: combo_trigger,
                    popup: panel,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: None,
                },
                init_open,
            )
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(
                        tree,
                        &[combo_trigger, combo_trigger_text, combo_chevron, panel],
                    );
                }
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

/// Component rendering implementation for [`EuvDataTable`].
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
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let Self {
            headers,
            rows,
            filter: filter_opt,
            sort_ascending: sort_opt,
            selected_row: sel_opt,
            tokens,
            ..
        } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let row_ov: Option<Style> = parts.get(EuvUiPart::Row);
        let active_row_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let cell_ov: Option<Style> = parts.get(EuvUiPart::Cell);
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
        let sort_col_slots: usize = col_count.max(1);
        let mut init_sorted_cols: Vec<Option<DataTableColSortOrders>> = vec![None; sort_col_slots];
        init_sorted_cols[0] = Some(compute_data_table_col_orders(rows, 0));
        let sorted_cols_cache: DataTableSortCache = Rc::new(RefCell::new(init_sorted_cols));
        let total_search_bytes: usize = rows
            .iter()
            .map(|text_value: &Vec<String>| {
                text_value.iter().map(String::len).sum::<usize>()
                    + text_value.len().saturating_sub(1)
            })
            .sum();
        let mut raw_cell_arena: String = if sort_col_slots > 1 {
            String::with_capacity(total_search_bytes)
        } else {
            String::new()
        };
        let mut cell_offsets: Vec<usize> = if sort_col_slots > 1 {
            let mut offs: Vec<usize> = Vec::with_capacity(row_count * col_count + 1);
            offs.push(0);
            offs
        } else {
            Vec::new()
        };
        let mut search_arena: String = String::with_capacity(total_search_bytes);
        let mut row_offsets: Vec<usize> = Vec::with_capacity(row_count + 1);
        row_offsets.push(0);
        for row_cells in rows.iter() {
            for (c_idx, cell) in row_cells.iter().enumerate() {
                if c_idx > 0 {
                    search_arena.push('\u{001F}');
                }
                if cell.is_ascii() {
                    for byte in cell.bytes() {
                        search_arena.push(byte.to_ascii_lowercase() as char);
                    }
                } else {
                    for ch in cell.chars() {
                        for low_ch in ch.to_lowercase() {
                            search_arena.push(low_ch);
                        }
                    }
                }
            }
            if sort_col_slots > 1 {
                for ci in 0..col_count {
                    if let Some(cell) = row_cells.get(ci) {
                        raw_cell_arena.push_str(cell.as_str());
                    }
                    cell_offsets.push(raw_cell_arena.len());
                }
            }
            row_offsets.push(search_arena.len());
        }
        let mut table_box: NodeId = NodeId::default();
        let on_toggle_sort = move |_: &Event| {
            let _: bool = sort_asc.set(!sort_asc.get_untracked());
        };
        let column_sixteenth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let sort_btn: NodeId = EuvButton::new(DATATABLE_SORT_LABEL.to_string(), init_tok)
            .secondary()
            .small()
            .on_click(on_toggle_sort)
            .mount();
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(AlignItems::Start)
            Width::Size(Length::Percent(100.0))
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        };
        let column_eighteenth_style: Style = style! {
            Width::Min(Length::Number(safe_total_w))
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(palette.get_card())
            Layout::Overflow(Overflow::Hidden)
        };
        let wrap: NodeId = view! {
            column {
                style: column_sixteenth_style
                EuvInput {
                    value: filter
                    placeholder: DATATABLE_FILTER_PLACEHOLDER.to_string()
                    trailing: sort_btn
                    tokens: init_tok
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
        header_row_style = header_row_style.with_overrides(header_ov);
        let mut cell_styles: Vec<Style> = Vec::with_capacity(col_count);
        for &cw in col_widths.iter() {
            let pct: f32 = (cw / safe_total_w) * 100.0;
            let mut computed_style: Style = Style::default();
            computed_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_width(Length::Percent(pct))
                .set_min_width(Length::Number(cw))
                .set_flex_shrink(0.0)
                .set_align_items(AlignItems::Center)
                .set_padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                .set_overflow(Overflow::Hidden);
            cell_styles.push(computed_style.with_overrides(cell_ov));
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
                    let click_hdr: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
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
                    row_st = row_st.with_overrides(if is_sel {
                        EuvPartStyles::combine_optional(row_ov, active_row_ov)
                    } else {
                        row_ov
                    });
                    let mut cell_txt_st: Style = data_text_style;
                    cell_txt_st.get_mut_text().set_color(surf.get_fg());
                    let row_id: NodeId = tree.create_view(row_st);
                    let click_cb: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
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
        let handle_cleanup: WeakSceneHandle = handle.downgrade();
        let row_nodes_filter: Rc<Vec<NodeId>> = Rc::clone(&row_nodes);
        let row_nodes_sel: Rc<Vec<NodeId>> = Rc::clone(&row_nodes);
        let row_nodes_cleanup: Rc<Vec<NodeId>> = Rc::clone(&row_nodes);
        let prev_sel_theme: Cell<(Option<usize>, ThemeKey)> = Cell::new((init_sel, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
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
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle =
                                    paint.set_background(Some(live_muted.get_bg()));
                                EuvPartStyles::reapply_paint_overrides(paint, header_ov);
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
                                let is_cur_row: bool = next_sel == Some(idx);
                                let surf: SurfaceColors =
                                    if is_cur_row { live_accent } else { live_card };
                                let state_row_ov: Option<Style> = if is_cur_row {
                                    EuvPartStyles::combine_optional(row_ov, active_row_ov)
                                } else {
                                    row_ov
                                };
                                if let Some(normal_vec) = tree.get_node_mut(row_id) {
                                    let paint: &mut PaintStyle =
                                        normal_vec.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle =
                                        paint.set_background(Some(surf.get_bg()));
                                    EuvPartStyles::reapply_paint_overrides(paint, state_row_ov);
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
                                    let paint: &mut PaintStyle =
                                        item_count_primary.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle =
                                        paint.set_background(Some(live_card.get_bg()));
                                    EuvPartStyles::reapply_paint_overrides(paint, row_ov);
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
                                    let paint: &mut PaintStyle =
                                        item_count_next.get_mut_style().get_mut_paint();
                                    let _: &mut PaintStyle =
                                        paint.set_background(Some(live_accent.get_bg()));
                                    EuvPartStyles::reapply_paint_overrides(
                                        paint,
                                        EuvPartStyles::combine_optional(row_ov, active_row_ov),
                                    );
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
                let active_col: usize = sort_col.get().min(sort_col_slots.saturating_sub(1));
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
                if let Ok(mut cache_guard) = sorted_cols_cache.try_borrow_mut()
                    && cache_guard[active_col].is_none()
                {
                    cache_guard[active_col] = Some(compute_data_table_col_orders_from_arena(
                        raw_cell_arena.as_str(),
                        cell_offsets.as_slice(),
                        row_count,
                        col_count,
                        active_col,
                    ));
                }
                next_children.clear();
                next_children.push(header_row);
                if let Ok(cache_guard) = sorted_cols_cache.try_borrow()
                    && let Some((asc_vec, desc_vec)) = cache_guard[active_col].as_ref()
                {
                    let order: &[usize] = if asc {
                        asc_vec.as_slice()
                    } else {
                        desc_vec.as_slice()
                    };
                    if let Some(uni_q) = unicode_needle.as_deref() {
                        for &orig_idx in order.iter() {
                            let start: usize = row_offsets[orig_idx];
                            let end: usize = row_offsets[orig_idx + 1];
                            if search_arena[start..end].contains(uni_q) {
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
                            let arena_bytes: &[u8] = search_arena.as_bytes();
                            for &orig_idx in order.iter() {
                                let start: usize = row_offsets[orig_idx];
                                let end: usize = row_offsets[orig_idx + 1];
                                if contains_ascii_lowered_needle(&arena_bytes[start..end], needle) {
                                    next_children.push(row_nodes_filter[orig_idx]);
                                }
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

/// Component rendering implementation for [`EuvDatePicker`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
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
        let on_toggle = move |_: &Event| {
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
        let parts: &EuvPartStyles = self.get_parts();
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let popover_ov: Option<Style> = parts.get(EuvUiPart::Popover);
        let column_fifteenth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let row_seventeenth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_background())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(trigger_ov);
        let text_group_delta_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(14.0))
            Text::Color(palette.get_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov);
        let canvas_secondary_style: Style = parts.apply(
            EuvUiPart::Icon,
            style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(12.0))
                Flex::Shrink(FlexFactor::None)
            },
        );
        let view_fifth_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popover_ov);
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open, Z_INDEX_FLOATING, init_open);
        let mut date_trigger: NodeId = NodeId::default();
        let mut date_trigger_text: NodeId = NodeId::default();
        let mut date_chevron: NodeId = NodeId::default();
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
                        node_ref: date_trigger_text
                        style: text_group_delta_style
                        { trigger_text }
                    }
                    canvas {
                        node_ref: date_chevron
                        style: canvas_secondary_style
                        painter: paint_chevron
                    }
                }
                portal {
                    node_ref: cal_wrap
                    style: view_fifth_style
                    EuvCalendar {
                        month_label: month_label
                        days_in_month: 30
                        selected_day: selected_day
                        tokens: init_tok
                    }
                }
                { backdrop }
            }
        };
        attach_floating_portal_close_keys(&mut ctx, open, &[date_trigger, cal_wrap]);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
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
        let handle_theme: SceneHandle = handle_cal.clone();
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = UiThemeState::active().is_some();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, DATEPICKER_OVERLAY_NAME, Z_INDEX_FLOATING);
            let _: Effect = Effect::new(move || {
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let previous: ThemeKey = prev_theme.replace(tok.key());
                if previous == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let hover: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::OutlineSurface, false, true, false);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(trigger) = tree.get_node_mut(date_trigger) {
                            let paint: &mut PaintStyle = trigger.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(live_p.get_background()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    live_p.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(paint, trigger_ov);
                            let mut hover_paint: PaintStyle = *paint;
                            let _: &mut PaintStyle =
                                hover_paint.set_background(Some(hover.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut hover_paint, trigger_ov);
                            let _: &mut SceneNode = trigger.set_hover_style(Some(hover_paint));
                            tree.mark_dirty(date_trigger, DIRTY_PAINT);
                        }
                        if let Some(text) = tree.get_node_mut(date_trigger_text) {
                            let ts: &mut TextStyle = text.get_mut_style().get_mut_text();
                            let _: &mut TextStyle = ts.set_color(live_p.get_foreground());
                            EuvPartStyles::reapply_text_overrides(ts, label_ov);
                            tree.mark_dirty(date_trigger_text, DIRTY_PAINT);
                        }
                        tree.mark_dirty(date_chevron, DIRTY_PAINT);
                    },
                    (),
                );
            });
            bind_floating_portal_effect(
                ctx.clone(),
                handle_cal,
                open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: date_trigger,
                    popup: cal_wrap,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: 0.0,
                    extra_dirty: None,
                },
                init_open,
            )
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if has_live_theme {
                    mark_theme_owned(tree, &[date_trigger, date_trigger_text, date_chevron]);
                }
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

    /// Attaches an inline trailing action node forwarded into the embedded `EuvInput`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed inside the input row.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        let _: &mut Self = self.set_trailing(Some(node));
        self
    }

    /// Appends one inline trailing action node forwarded into the embedded `EuvInput`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed inside the input row.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn trailing_action(mut self, node: NodeId) -> Self {
        self.get_mut_trailing_actions().push(node);
        self
    }

    /// Replaces the inline trailing action nodes forwarded into the embedded `EuvInput`.
    ///
    /// # Arguments
    ///
    /// - `Vec<NodeId>` - Ordered trailing action nodes placed inside the input row.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input group.
    #[must_use]
    pub fn trailing_actions(mut self, nodes: Vec<NodeId>) -> Self {
        let _: &mut Self = self.set_trailing_actions(nodes);
        self
    }
}

/// Component rendering implementation for [`EuvInputGroup`].
impl EuvInputGroup {
    /// Renders `EuvInputGroup` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let value: Signal<String> = self.get_value();
        let Self {
            prefix,
            placeholder,
            suffix,
            trailing,
            trailing_actions,
            ..
        } = self.clone();
        let merged_trailing: Vec<NodeId> =
            collect_trailing_action_nodes(trailing, trailing_actions.as_slice());
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(self.get_style());
        let prefix_ov: Option<Style> = parts.get(EuvUiPart::Prefix);
        let suffix_ov: Option<Style> = parts.get(EuvUiPart::Suffix);
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let root_style = move || -> Style {
            let live_tokens: ThemeTokens = use_live_tokens(base_tokens);
            let live_palette: ThemePalette = live_tokens.get_palette();
            let live_geometry: ThemeGeometry = live_tokens.get_geometry();
            style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::NoWrap)
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(live_palette.get_card())
                Paint::Border(Border::new(live_geometry.get_border_width(), live_palette.get_border()))
                Paint::Radius(Length::Number(live_geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(root_ov)
        };
        let prefix_row_style = move || -> Style {
            let live_tokens: ThemeTokens = use_live_tokens(base_tokens);
            let live_palette: ThemePalette = live_tokens.get_palette();
            let live_geometry: ThemeGeometry = live_tokens.get_geometry();
            let muted_surface: SurfaceColors = live_palette.surface(SurfaceRole::Muted);
            style! {
                Height::Size(Length::Number(live_geometry.get_control_md()))
                Flex::Shrink(FlexFactor::None)
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(muted_surface.get_bg())
            }
            .with_overrides(prefix_ov)
        };
        let suffix_row_style = move || -> Style {
            let live_tokens: ThemeTokens = use_live_tokens(base_tokens);
            let live_palette: ThemePalette = live_tokens.get_palette();
            let live_geometry: ThemeGeometry = live_tokens.get_geometry();
            let muted_surface: SurfaceColors = live_palette.surface(SurfaceRole::Muted);
            style! {
                Height::Size(Length::Number(live_geometry.get_control_md()))
                Flex::Shrink(FlexFactor::None)
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(muted_surface.get_bg())
            }
            .with_overrides(suffix_ov)
        };
        let addon_text_style = move || -> Style {
            let live_palette: ThemePalette = use_live_tokens(base_tokens).get_palette();
            let muted_surface: SurfaceColors = live_palette.surface(SurfaceRole::Muted);
            style! {
                Text::Size(Length::Number(12.0))
                Text::Color(muted_surface.get_fg())
            }
        };
        let divider_style = move || -> Style {
            let live_tokens: ThemeTokens = use_live_tokens(base_tokens);
            let live_palette: ThemePalette = live_tokens.get_palette();
            let live_geometry: ThemeGeometry = live_tokens.get_geometry();
            style! {
                Width::Size(Length::Number(live_geometry.get_border_width().max(1.0)))
                Height::Size(Length::Number(live_geometry.get_control_md()))
                Flex::Shrink(FlexFactor::None)
                Paint::Background(live_palette.get_border())
            }
        };
        let column_fourteenth_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
        };
        let mut input_desc: EuvInput = EuvInput::new(value, placeholder, base_tokens)
            .borderless(true)
            .trailing_actions(merged_trailing);
        let _: &mut EuvInput = input_desc.set_style(input_ov);
        let inner_input: NodeId = input_desc.mount();
        view! {
            row {
                bind_style: root_style
                if !prefix.is_empty() {
                    row {
                        bind_style: prefix_row_style
                        text {
                            bind_style: addon_text_style
                            { prefix }
                        }
                    }
                    view {
                        bind_style: divider_style
                    }
                }
                column {
                    style: column_fourteenth_style
                    { inner_input }
                }
                if !suffix.is_empty() {
                    view {
                        bind_style: divider_style
                    }
                    row {
                        bind_style: suffix_row_style
                        text {
                            bind_style: addon_text_style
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
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.set_on_click(Some(Rc::new(RefCell::new(handler))));
        self
    }
}

/// Component rendering implementation for [`EuvItem`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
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
        let parts: &EuvPartStyles = self.get_parts();
        let row_thirteenth_style: Style = parts.apply_root(
            parts.apply(
                EuvUiPart::Item,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                    Space::Gap(Length::Number(SPACE_MD))
                    Flex::AlignItems(AlignItems::Center)
                    Paint::Background(palette.get_card())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_md()))
                    Layout::Overflow(Overflow::Hidden)
                    Interact::Cursor(row_cursor)
                },
            ),
            self.get_style(),
        );
        let row_fourteenth_style: Style = parts.apply(
            EuvUiPart::Leading,
            style! {
                Width::Size(Length::Number(32.0))
                Height::Size(Length::Number(32.0))
                Flex::Shrink(FlexFactor::None)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(sec.get_bg())
                Paint::Radius(Length::Number(RADIUS_PILL))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let text_nineteenth_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(sec.get_fg())
        };
        let column_thirteenth_style: Style = parts.apply(
            EuvUiPart::Body,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_XS))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let text_twentieth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_card_foreground())
            },
        );
        let text_group_alpha_style: Style = parts.apply(
            EuvUiPart::Description,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(palette.get_muted_foreground())
            },
        );
        let text_group_beta_style: Style = parts.apply(
            EuvUiPart::Trailing,
            style! {
                Flex::Shrink(FlexFactor::None)
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(palette.get_muted_foreground())
            },
        );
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
            ctx.on_click(row, move |ui_event: &Event| {
                if let Ok(mut factor_val) = callback_fn.try_borrow_mut() {
                    factor_val(ui_event);
                }
            });
        }
        row
    }
}

/// Component rendering implementation for [`EuvNativeSelect`].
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
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self.clone();
        let total: usize = options.len().max(1);
        let on_cycle = move |_: &Event| {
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
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Trigger),
            parts.root_override(self.get_style()),
        );
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let row_twelfth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_background())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        }
        .with_overrides(root_ov);
        let text_eighteenth_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(14.0))
            Text::Color(palette.get_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov);
        let canvas_style: Style = parts.apply(
            EuvUiPart::Icon,
            style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(14.0))
                Flex::Shrink(FlexFactor::None)
            },
        );
        let mut label_node: NodeId = NodeId::default();
        let mut chevron_node: NodeId = NodeId::default();
        let native_row: NodeId = view! {
            row {
                style: row_twelfth_style
                role: A11yRole::Button
                a11y_label: NATIVE_SELECT_A11Y_LABEL.to_string()
                on_click: on_cycle
                text {
                    node_ref: label_node
                    style: text_eighteenth_style
                    { label_text }
                }
                canvas {
                    node_ref: chevron_node
                    style: canvas_style
                    painter: paint_chevrons
                }
            }
        };
        let native_hover_bg: Color = palette
            .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
            .get_bg();
        let ctx: Context = Context::current();
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let prev_theme: Cell<ThemeKey> = Cell::new(init_tok.key());
        let has_live_theme: bool = UiThemeState::active().is_some();
        let run_ns_scope = move |_: Scope| -> Effect {
            let theme_eff = move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let prev_key: ThemeKey = prev_theme.replace(live_tok.key());
                if prev_key == live_tok.key() {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let next_hover_bg: Color = live_p
                    .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
                    .get_bg();
                let write_ns = move |tree: &mut SceneTree| {
                    if let Some(node_mut) = tree.get_node_mut(native_row) {
                        let paint: &mut PaintStyle = node_mut.get_mut_style().get_mut_paint();
                        let _: &mut PaintStyle = paint
                            .set_background(Some(live_p.get_background()))
                            .set_border(Border::new(
                                live_g.get_border_width(),
                                live_p.get_border(),
                            ));
                        EuvPartStyles::reapply_paint_overrides(paint, root_ov);
                        let mut hover_paint: PaintStyle = *paint;
                        let _: &mut PaintStyle = hover_paint.set_background(Some(next_hover_bg));
                        EuvPartStyles::reapply_paint_overrides(&mut hover_paint, root_ov);
                        let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                        tree.mark_dirty(native_row, DIRTY_PAINT);
                    }
                    if let Some(lbl_mut) = tree.get_node_mut(label_node) {
                        let text: &mut TextStyle = lbl_mut.get_mut_style().get_mut_text();
                        let _: &mut TextStyle = text.set_color(live_p.get_foreground());
                        EuvPartStyles::reapply_text_overrides(text, label_ov);
                        tree.mark_dirty(label_node, DIRTY_PAINT);
                    }
                    tree.mark_dirty(chevron_node, DIRTY_PAINT);
                };
                handle_theme.with_write(write_ns, ());
            };
            Effect::new(theme_eff)
        };
        let (scope, _): (Scope, Effect) = Scope::run(run_ns_scope);
        let init_ns_write = move |tree: &mut SceneTree| {
            if let Some(node_mut) = tree.get_node_mut(native_row) {
                let mut hover_paint: PaintStyle = node_mut.style_ref().get_paint();
                let _: &mut PaintStyle = hover_paint.set_background(Some(native_hover_bg));
                let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
            }
            if has_live_theme {
                mark_theme_owned(tree, &[native_row, label_node, chevron_node]);
            }
            tree.attach_scope(native_row, scope);
        };
        ctx.get_scene().with_write(init_ns_write, ());
        native_row
    }
}

/// Component rendering implementation for [`EuvNavigationMenu`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_p: ThemePalette = init_tok.get_palette();
        let init_g: ThemeGeometry = init_tok.get_geometry();
        let active: Signal<Option<usize>> = self.get_active();
        let init_active: Option<usize> = active.get_untracked();
        let init_open: bool = init_active.is_some();
        let panel_open: Signal<bool> = Signal::new(init_open);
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
        let init_primary: SurfaceColors = init_p.surface(SurfaceRole::Primary);
        let init_muted: SurfaceColors = init_p.surface(SurfaceRole::Muted);
        let init_summary: String = init_active
            .and_then(|item_index: usize| summaries.get(item_index).cloned())
            .unwrap_or_default();
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(self.get_style());
        let bar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let panel_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Popover),
            parts.get(EuvUiPart::Panel),
        );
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
                let root: NodeId = tree.create_view(root_st.with_overrides(root_ov));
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
                let trigger_row: NodeId = tree.create_view(row_st.with_overrides(bar_ov));
                let mut tab_nodes: Vec<NodeId> = Vec::with_capacity(items.len());
                let mut bound: Vec<(NodeId, NodeId, String)> = Vec::with_capacity(items.len());
                for (idx, (label, _)) in items.into_iter().enumerate() {
                    let is_active: bool = init_active == Some(idx);
                    let tab_surf: SurfaceColors = if is_active { init_primary } else { init_muted };
                    let mut tab_st: Style = Style::default();
                    tab_st
                        .get_mut_layout()
                        .set_flex_direction(FlexDirection::Row)
                        .set_height(Length::Number(init_ctrl_h))
                        .set_justify_content(JustifyContent::Center)
                        .set_align_items(AlignItems::Center)
                        .set_padding(Edges::symmetric(0.0, SPACE_MD))
                        .set_overflow(Overflow::Hidden);
                    tab_st
                        .get_mut_paint()
                        .set_background(Some(tab_surf.get_bg()))
                        .set_border(Border::new(init_bw, tab_surf.get_border()))
                        .set_radius(init_tab_rad)
                        .set_cursor(CursorIcon::Pointer);
                    let init_tab_ov: Option<Style> = if is_active {
                        EuvPartStyles::combine_optional(item_ov, active_item_ov)
                    } else {
                        item_ov
                    };
                    let tab_id: NodeId = tree.create_view(tab_st.with_overrides(init_tab_ov));
                    let click_cb: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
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
                    let lbl_id: NodeId =
                        tree.create_text(label.clone(), lbl_st.with_overrides(label_ov));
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
                    .set_display(if init_open {
                        Display::Flex
                    } else {
                        Display::None
                    })
                    .set_position(Position::Fixed)
                    .set_flex_direction(FlexDirection::Column)
                    .set_width(Length::Percent(100.0))
                    .set_padding(Edges::all(SPACE_MD))
                    .set_overflow(Overflow::Scroll)
                    .set_z_index(Z_INDEX_FLOATING);
                panel_st
                    .get_mut_paint()
                    .set_background(Some(init_muted.get_bg()))
                    .set_border(Border::new(init_bw, init_muted.get_border()))
                    .set_radius(init_rad_md)
                    .set_pointer_events(if init_open {
                        PointerEvents::Auto
                    } else {
                        PointerEvents::None
                    })
                    .set_stop_event_propagation(true)
                    .set_stop_scroll_propagation(true);
                let panel: NodeId = tree.create_portal(panel_st.with_overrides(panel_ov));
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
        let mut close_targets: Vec<NodeId> = Vec::with_capacity(bound_tabs.len() + 2);
        close_targets.push(trigger_row_id);
        close_targets.push(panel_id);
        for (tab_id, _, _) in bound_tabs.iter() {
            close_targets.push(*tab_id);
        }
        attach_floating_portal_close_keys(&mut ctx, panel_open, close_targets.as_slice());
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let scene_eff: SceneHandle = scene.clone();
        let scene_portal: SceneHandle = scene.clone();
        let (nav_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if !panel_open.get() && active.get_untracked().is_some() {
                    let _: bool = active.set_if_changed(None);
                }
            });
            let _: Effect = bind_floating_portal_effect(
                ctx.clone(),
                scene_portal,
                panel_open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_row_id,
                    popup: panel_id,
                    backdrop: None,
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: None,
                },
                init_open,
            );
            let prev_state: Cell<(Option<usize>, ThemeKey)> =
                Cell::new((init_active, init_tok.key()));
            Effect::new(move || {
                let next_active: Option<usize> = active.get();
                let _: bool = panel_open.set_if_changed(next_active.is_some());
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
                let ctrl_h: Length = Length::Number(live_g.get_control_sm());
                let summary_str: String = next_active
                    .and_then(|outer_index: usize| summaries.get(outer_index).cloned())
                    .unwrap_or_default();
                scene_eff.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                        if let Some(node) = tree.get_node_mut(trigger_row_id) {
                            let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(live_p.get_card()))
                                .set_border(Border::new(border_width, live_p.get_border()))
                                .set_radius(bar_rad);
                            EuvPartStyles::reapply_paint_overrides(paint, bar_ov);
                            tree.mark_dirty(trigger_row_id, DIRTY_PAINT);
                        }
                        for (idx, (tab_id, lbl_id, label)) in bound_tabs.iter().enumerate() {
                            let is_active: bool = next_active == Some(idx);
                            let tab_surf: SurfaceColors =
                                if is_active { live_primary } else { live_muted };
                            let state_tab_ov: Option<Style> = if is_active {
                                EuvPartStyles::combine_optional(item_ov, active_item_ov)
                            } else {
                                item_ov
                            };
                            if let Some(node) = tree.get_node_mut(*tab_id) {
                                let computed_style: &mut Style = node.get_mut_style();
                                computed_style.get_mut_layout().set_height(ctrl_h);
                                let paint: &mut PaintStyle = computed_style.get_mut_paint();
                                let _: &mut PaintStyle = paint
                                    .set_background(Some(tab_surf.get_bg()))
                                    .set_border(Border::new(border_width, tab_surf.get_border()))
                                    .set_radius(tab_rad)
                                    .set_shadow(None);
                                EuvPartStyles::reapply_paint_overrides(paint, state_tab_ov);
                                let mut a11y: A11yProps =
                                    A11yProps::new(A11yRole::Tab, label.clone());
                                a11y.set_checked(Some(is_active));
                                node.set_a11y(Some(a11y));
                                tree.mark_dirty(*tab_id, dirty_all);
                            }
                            if let Some(node) = tree.get_node_mut(*lbl_id) {
                                let text: &mut TextStyle = node.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text
                                    .set_weight(if is_active {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Medium
                                    })
                                    .set_color(tab_surf.get_fg());
                                EuvPartStyles::reapply_text_overrides(text, label_ov);
                                tree.mark_dirty(*lbl_id, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        }
                        if let Some(node) = tree.get_node_mut(panel_id) {
                            let paint: &mut PaintStyle = node.get_mut_style().get_mut_paint();
                            let _: &mut PaintStyle = paint
                                .set_background(Some(live_muted.get_bg()))
                                .set_border(Border::new(border_width, live_muted.get_border()))
                                .set_radius(rad_md);
                            EuvPartStyles::reapply_paint_overrides(paint, panel_ov);
                            tree.mark_dirty(panel_id, DIRTY_PAINT);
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

/// Component rendering implementation for [`EuvResizable`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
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
        let parts: &EuvPartStyles = self.get_parts();
        let row_tenth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Min(Length::Number(132.0))
                Flex::AlignItems(AlignItems::Stretch)
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let column_eleventh_style: Style = parts.apply(
            EuvUiPart::Leading,
            style! {
                Width::Size(Length::Percent(init_pct))
                Width::Min(Length::Number(0.0))
                Space::Padding(Edges::all(SPACE_MD))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let row_eleventh_style: Style = parts.apply(
            EuvUiPart::Handle,
            style! {
                Width::Size(Length::Number(10.0))
                Flex::Shrink(FlexFactor::None)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(palette.get_muted())
                Interact::Cursor(CursorIcon::EwResize)
                Interact::StopScroll(Toggle::On)
                Interact::StopEvent(Toggle::On)
            },
        );
        let view_tertiary_style: Style = style! {
            Width::Size(Length::Number(3.0))
            Height::Size(Length::Number(28.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(palette.get_border())
        };
        let column_twelfth_style: Style = parts.apply(
            EuvUiPart::Trailing,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Padding(Edges::all(SPACE_MD))
                Layout::Overflow(Overflow::Hidden)
            },
        );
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
        ctx.on_pointer_down(grip, move |_: &Event| {
            drag_down.set(true);
        });
        for target_node in [grip, left_pane, right_pane, container].into_iter() {
            let drag_move: Rc<Cell<bool>> = Rc::clone(&dragging);
            let scene_move: WeakSceneHandle = ctx.get_scene().downgrade();
            ctx.on_pointer_move(target_node, move |ui_event: &Event| {
                if !drag_move.get() {
                    return;
                }
                if let EventKind::PointerMove(sample_point) = ui_event.get_kind() {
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
            ctx.on_pointer_up(target_node, move |_: &Event| {
                drag_up.set(false);
            });
            let drag_cancel: Rc<Cell<bool>> = Rc::clone(&dragging);
            ctx.on_pointer_cancel(target_node, move |_: &Event| {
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

/// Component rendering implementation for [`EuvSeparator`].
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
    pub fn render(&self) -> NodeId {
        let palette: ThemePalette = live_tokens_untracked(self.get_tokens()).get_palette();
        let Self { label, .. } = self.clone();
        let parts: &EuvPartStyles = self.get_parts();
        if label.is_empty() {
            let view_secondary_style: Style = parts.apply_root(
                parts.apply(
                    EuvUiPart::Separator,
                    parts.apply(
                        EuvUiPart::Divider,
                        style! {
                            Width::Size(Length::Percent(100.0))
                            Height::Size(Length::Number(1.0))
                            Paint::Background(palette.get_border())
                        },
                    ),
                ),
                self.get_style(),
            );
            return view! {
                view {
                    style: view_secondary_style
                }
            };
        }
        let row_ninth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let view_style: Style = parts.apply(
            EuvUiPart::Separator,
            parts.apply(
                EuvUiPart::Divider,
                style! {
                    Flex::Grow(FlexFactor::One)
                    Height::Size(Length::Number(1.0))
                    Paint::Background(palette.get_border())
                },
            ),
        );
        let text_seventeenth_style: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Text::Size(Length::Number(11.0))
                Text::Color(palette.get_muted_foreground())
            },
        );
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

/// Component rendering and builder implementation for [`EuvSonner`].
impl EuvSonner {
    /// Registers a callback invoked when the user clicks a Sonner toast entry body.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Sonner deck.
    /// - `CallbackFn` - Callback receiving `(index, title, description)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive Sonner deck.
    #[must_use]
    pub fn on_select<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: Fn(usize, &str, &str) + 'static,
    {
        self.set_on_select(Some(Rc::new(callback)));
        self
    }

    /// Renders `EuvSonner` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let tokens: ThemeTokens = self.get_tokens();
        let messages: Signal<Vec<(String, String)>> = self.get_messages();
        let Self { on_select, .. } = self;
        let on_select_cb: Option<EuvSonnerSelectCallback> = on_select.clone();
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(self.get_style());
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let sonner_style = move || -> Style {
            let has_items: bool = messages
                .with(|items: &Vec<(String, String)>| !items.is_empty())
                .unwrap_or(false);
            style! {
                Flex::Direction(FlexDirection::Column)
                Layout::Display(if has_items {
                    Display::Flex
                    } else {
                        Display::None
                })
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            }
            .with_overrides(root_ov)
        };
        let build_sonner_items = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let mut ctx_item: Context = Context::current();
            let item_cursor: CursorIcon = if on_select_cb.is_some() {
                CursorIcon::Pointer
            } else {
                CursorIcon::Default
            };
            messages
                .get()
                .into_iter()
                .enumerate()
                .map(|(idx, (title, desc)): (usize, (String, String))| {
                    let on_dismiss = move |_: &Event| {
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
                        Width::Size(Length::Percent(100.0))
                        Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                        Flex::JustifyContent(JustifyContent::SpaceBetween)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(SPACE_SM))
                        Paint::Background(live_p.get_card())
                        Paint::Border(Border::new(live_g.get_border_width(), live_p.get_border()))
                        Paint::Radius(Length::Number(live_g.get_radius_md()))
                        Layout::Overflow(Overflow::Hidden)
                    }
                    .with_overrides(item_ov);
                    let column_tenth_style: Style = style! {
                        Flex::Grow(FlexFactor::One)
                        Flex::Shrink(FlexFactor::One)
                        Width::Min(Length::Number(0.0))
                        Space::Gap(Length::Number(SPACE_XS))
                        Layout::Overflow(Overflow::Hidden)
                        Interact::Cursor(item_cursor)
                    };
                    let text_fifteenth_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Size(Length::Number(13.0))
                        Text::Weight(FontWeight::SemiBold)
                        Text::Color(live_p.get_card_foreground())
                    }
                    .with_overrides(title_ov);
                    let text_sixteenth_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Size(Length::Number(12.0))
                        Text::Color(live_p.get_muted_foreground())
                    }
                    .with_overrides(desc_ov);
                    let title_cb: String = title.clone();
                    let desc_cb: String = desc.clone();
                    let mut body_node: NodeId = NodeId::default();
                    let row_node: NodeId = view! {
                        row {
                            style: row_eighth_style
                            column {
                                node_ref: body_node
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
                    };
                    if let Some(sel_cb) = on_select_cb.clone() {
                        ctx_item.on_click(body_node, move |_: &Event| {
                            sel_cb(idx, &title_cb, &desc_cb);
                        });
                    }
                    row_node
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

/// Component rendering implementation for [`EuvDirection`].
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
    pub fn render(&self) -> NodeId {
        let align: AlignItems = match self.get_direction() {
            EuvTextDirection::Ltr => AlignItems::Start,
            EuvTextDirection::Rtl => AlignItems::End,
        };
        let child: NodeId = self.get_child();
        let column_ninth_style: Style = self.get_parts().apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(align)
            },
            self.get_style(),
        );
        view! {
            column {
                style: column_ninth_style
                { child }
            }
        }
    }
}

/// Component rendering implementation for [`EuvTrace`].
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
    pub fn render(&self) -> NodeId {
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
                let raw_offset: f32 = span.get_offset_frac();
                let offset_clamped: f32 = if raw_offset.is_nan() {
                    0.0
                } else {
                    raw_offset.clamp(0.0, 0.9)
                };
                let max_w: f32 = (1.0 - offset_clamped).max(0.05);
                let left_pct: f32 = offset_clamped * 100.0;
                let raw_width: f32 = span.get_width_frac();
                let bar_pct: f32 = if raw_width.is_nan() {
                    0.05
                } else {
                    raw_width.clamp(0.05, max_w)
                } * 100.0;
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
                Width::Size(Length::Percent(offset_percent))
                Height::Size(Length::Percent(100.0))
            }
        };
        let make_bar_style: fn(f32, Color) -> Style =
            |width_percent: f32, fill_color: Color| -> Style {
                style! {
                    Width::Size(Length::Percent(width_percent))
                    Height::Size(Length::Percent(100.0))
                    Paint::Background(fill_color)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                }
            };
        let parts: &EuvPartStyles = self.get_parts();
        let column_seventh_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let text_twelfth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_card_foreground())
            },
        );
        let column_eighth_style: Style = parts.apply(
            EuvUiPart::Item,
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            },
        );
        let row_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let text_thirteenth_style: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(palette.get_card_foreground())
            },
        );
        let text_fourteenth_style: Style = parts.apply(
            EuvUiPart::Subtitle,
            style! {
                Flex::Shrink(FlexFactor::None)
                Text::Size(Length::Number(11.5))
                Text::Color(palette.get_muted_foreground())
            },
        );
        let row_seventh_style: Style = parts.apply(
            EuvUiPart::Track,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(8.0))
                Paint::Background(palette.get_muted())
                Paint::Radius(Length::Number(RADIUS_PILL))
                Layout::Overflow(Overflow::Hidden)
            },
        );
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

/// Component rendering implementation for [`EuvAttachment`].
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
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = init_tok.get_palette();
        let muted: SurfaceColors = palette.surface(SurfaceRole::Muted);
        let visible: Signal<bool> = self.get_visible();
        let Self { filename, meta, .. } = self.clone();
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(self.get_style());
        let attach_style = move || -> Style {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let live_muted: SurfaceColors = live_p.surface(SurfaceRole::Muted);
            style! {
                Flex::Direction(FlexDirection::Row)
                Layout::Display(if visible.get() {
                    Display::Flex
                    } else {
                        Display::None
                })
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(live_muted.get_bg())
                Paint::Border(Border::new(live_g.get_border_width(), live_muted.get_border()))
                Paint::Radius(Length::Number(live_g.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            }
            .with_overrides(root_ov)
        };
        let on_remove_attach = move |_: &Event| {
            let _: bool = visible.set_if_changed(false);
        };
        let column_sixth_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
        };
        let text_tenth_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(muted.get_fg())
            },
        );
        let text_eleventh_style: Style = parts.apply(
            EuvUiPart::Subtitle,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Color(palette.get_muted_foreground())
            },
        );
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

/// Component rendering implementation for [`EuvBubble`].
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
    pub fn render(&self) -> NodeId {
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
        let parts: &EuvPartStyles = self.get_parts();
        let row_fifth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(if outgoing { JustifyContent::End } else { JustifyContent::Start })
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let column_fifth_style: Style = parts.apply(
            EuvUiPart::Body,
            parts.apply(
                EuvUiPart::Content,
                style! {
                    Width::Size(Length::Percent(86.0))
                    Width::Min(Length::Number(0.0))
                    Flex::Shrink(FlexFactor::One)
                    Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                    Space::Gap(Length::Number(SPACE_XS))
                    Paint::Background(surf.get_bg())
                    Paint::Border(Border::new(if outgoing { 0.0 } else { geometry.get_border_width() }, surf.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_lg()))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
        );
        let text_eighth_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(meta_fg)
            },
        );
        let text_ninth_style: Style = parts.apply(
            EuvUiPart::Text,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(fg)
            },
        );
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

/// Component rendering implementation for [`EuvMarker`].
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
    pub fn render(&self) -> NodeId {
        let init_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let dot_surf: SurfaceColors = palette.surface(tone_to_surface_role(self.get_tone()));
        let Self { code, label, .. } = self.clone();
        let parts: &EuvPartStyles = self.get_parts();
        let row_tertiary_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::FitContent)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let row_quaternary_style: Style = parts.apply(
            EuvUiPart::Badge,
            parts.apply(
                EuvUiPart::Indicator,
                style! {
                    Width::Size(Length::Number(20.0))
                    Height::Size(Length::Number(20.0))
                    Flex::Shrink(FlexFactor::None)
                    Flex::JustifyContent(JustifyContent::Center)
                    Flex::AlignItems(AlignItems::Center)
                    Paint::Background(dot_surf.get_bg())
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Layout::Overflow(Overflow::Hidden)
                },
            ),
        );
        let text_sixth_style: Style = style! {
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(dot_surf.get_fg())
            Text::Align(TextAlign::Center)
        };
        let text_seventh_style: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(palette.get_card_foreground())
            },
        );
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

/// Component rendering implementation for [`EuvQuestionnaire`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<Option<usize>> = self.get_selected();
        let init_sel: Option<usize> = selected.get_untracked();
        let Self {
            prompt, options, ..
        } = self.clone();
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let mut opt_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut bound_opts: Vec<(NodeId, NodeId)> = Vec::with_capacity(options.len());
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(options.len() * 2);
        for (idx, opt) in options.into_iter().enumerate() {
            let is_sel: bool = init_sel == Some(idx);
            let (bg, fg, border): (Color, Color, Border) = Self::option_visuals(init_tok, is_sel);
            let on_pick = move |_: &Event| {
                let _: bool = selected.set_if_changed(Some(idx));
            };
            let mut lbl_id: NodeId = NodeId::default();
            let init_item_ov: Option<Style> = if is_sel {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let row_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Flex::AlignItems(AlignItems::Center)
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(bg)
                Paint::Border(Border::new(border.get_width(), border.get_color()))
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(init_item_ov);
            let text_fifth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(if is_sel {
                    FontWeight::SemiBold
                    } else {
                        FontWeight::Medium
                })
                Text::Color(fg)
            }
            .with_overrides(label_ov);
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
        let column_quaternary_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            self.get_style(),
        );
        let text_quaternary_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(palette.get_card_foreground())
            },
        );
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
                            let state_item_ov: Option<Style> = if is_sel {
                                EuvPartStyles::combine_optional(item_ov, active_item_ov)
                            } else {
                                item_ov
                            };
                            if let Some(item_count) = tree.get_node_mut(*opt_id) {
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle =
                                    paint.set_background(Some(bg)).set_border(border);
                                EuvPartStyles::reapply_paint_overrides(paint, state_item_ov);
                                tree.mark_dirty(*opt_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(*lbl_id) {
                                let text: &mut TextStyle =
                                    node_entry.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text
                                    .set_weight(if is_sel {
                                        FontWeight::SemiBold
                                    } else {
                                        FontWeight::Medium
                                    })
                                    .set_color(fg);
                                EuvPartStyles::reapply_text_overrides(text, label_ov);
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

/// Component rendering implementation for [`EuvContextMenu`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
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
        let on_toggle_trigger = move |_: &Event| {
            let _: bool = open.set(!open.get_untracked());
        };
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let item_text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let item_nodes: Vec<NodeId> = items
            .into_iter()
            .enumerate()
            .map(|(idx, item_label): (usize, String)| {
                let on_pick_item = move |_: &Event| {
                    let _: bool = selected.set_if_changed(Some(idx));
                    let _: bool = open.set_if_changed(false);
                };
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(geometry.get_control_sm()))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                    Paint::Radius(Length::Number(item_radius))
                    Layout::Overflow(Overflow::Hidden)
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(item_ov);
                let text_tertiary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_card_foreground())
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(item_text_ov);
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
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let column_secondary_style: Style = parts.apply(
            EuvUiPart::Trigger,
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(SPACE_MD, SPACE_LG))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(muted_surface.get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), muted_surface.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
            },
        );
        let text_style: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(muted_surface.get_fg())
                Text::Align(TextAlign::Center)
            },
        );
        let text_secondary_style: Style = parts.apply(
            EuvUiPart::Helper,
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Color(palette.get_muted_foreground())
                Text::Align(TextAlign::Center)
            },
        );
        let column_tertiary_style: Style = parts.apply(
            EuvUiPart::Menu,
            parts.apply(
                EuvUiPart::Popover,
                style! {
                    Layout::Display(if init_open { Display::Flex } else { Display::None })
                    Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
                    Flex::Direction(FlexDirection::Column)
                    Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
                    Space::Inset(Inset::new(Some(geometry.get_control_lg() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(CONTROL_INSET))
                    Space::Gap(Length::Number(CONTROL_INSET))
                    Paint::Background(palette.get_card())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(menu_radius))
                    Layout::Overflow(Overflow::Scroll)
                    Interact::StopEvent(Toggle::On)
                    Interact::StopScroll(Toggle::On)
                    Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER - 10))
                },
            ),
        );
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open, Z_INDEX_DRAWER - 10, init_open);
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
                portal {
                    node_ref: menu
                    style: column_tertiary_style
                    role: A11yRole::Menu
                }
                { backdrop }
            }
        };
        if !item_nodes.is_empty() {
            ctx.append_many(menu, item_nodes.as_slice());
        }
        attach_floating_portal_close_keys(&mut ctx, open, &[trigger, menu]);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle: SceneHandle = ctx.get_scene().clone();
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
            bind_floating_portal_effect(
                ctx.clone(),
                handle_anim,
                open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger,
                    popup: menu,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: None,
                },
                init_open,
            )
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
