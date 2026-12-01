use super::*;

/// Default props for `EuvEChart` (100% width, 320px height, interactive enabled).
impl Default for EuvEChart {
    /// Creates an empty interactive `EuvEChart` ready for `view!` named-prop setters.
    ///
    /// # Returns
    ///
    /// - `Self` - Default chart component.
    fn default() -> Self {
        Self {
            option: EuvChartOption::default(),
            option_signal: None,
            tokens: ThemeTokens::default(),
            style: None,
            interactive: true,
            on_point_click: None,
            on_legend_change: None,
            on_zoom_change: None,
        }
    }
}

/// Constructors and fluent prop builders for `EuvEChart`.
impl EuvEChart {
    /// Constructs an interactive `EuvEChart` from a static `EuvChartOption` and `ThemeTokens`.
    ///
    /// # Arguments
    ///
    /// - `EuvChartOption` - Declarative chart option document.
    /// - `ThemeTokens` - Active UI theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed chart component.
    #[must_use]
    pub fn new(option: EuvChartOption, tokens: ThemeTokens) -> Self {
        let mut chart: Self = Self::default();
        chart.set_option(option);
        chart.set_tokens(tokens);
        chart
    }

    /// Constructs a reactive `EuvEChart` driven by a live `Signal<EuvChartOption>`.
    ///
    /// # Arguments
    ///
    /// - `Signal<EuvChartOption>` - Reactive chart option signal.
    /// - `ThemeTokens` - Active UI theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed reactive chart component.
    #[must_use]
    pub fn from_signal(option_signal: Signal<EuvChartOption>, tokens: ThemeTokens) -> Self {
        let mut chart: Self = Self::default();
        chart.set_option_signal(Some(option_signal));
        chart.set_tokens(tokens);
        chart
    }

    /// Sets the declarative chart option fluently (used by `view! { EuvEChart { option: ... } }`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `EuvChartOption` - Declarative chart option.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn option(mut self, option: EuvChartOption) -> Self {
        self.set_option(option);
        self
    }

    /// Binds a reactive `Signal<EuvChartOption>` fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `Signal<EuvChartOption>` - Reactive option signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn option_signal(mut self, option_signal: Signal<EuvChartOption>) -> Self {
        self.set_option_signal(Some(option_signal));
        self
    }

    /// Sets the active UI theme tokens fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `ThemeTokens` - Theme token bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn tokens(mut self, tokens: ThemeTokens) -> Self {
        self.set_tokens(tokens);
        self
    }

    /// Enables or disables pointer interaction fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `bool` - Interaction enabled flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.set_interactive(interactive);
        self
    }

    /// Registers a datum click callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `EuvChartHitCallback` - Click callback invoked with clicked datum hit.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn on_point_click(mut self, handler: EuvChartHitCallback) -> Self {
        self.set_on_point_click(Some(handler));
        self
    }

    /// Registers a legend toggle callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `EuvChartLegendCallback` - Legend toggle callback `(series_name, visible)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn on_legend_change(mut self, handler: EuvChartLegendCallback) -> Self {
        self.set_on_legend_change(Some(handler));
        self
    }

    /// Registers a data-zoom change callback fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `Rc<dyn Fn(f32, f32)>` - Zoom callback `(start_pct, end_pct)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn on_zoom_change(mut self, handler: Rc<dyn Fn(f32, f32)>) -> Self {
        self.set_on_zoom_change(Some(handler));
        self
    }

    /// Resolves the initial `EuvChartOption` snapshot from `option_signal` or static `option`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor.
    ///
    /// # Returns
    ///
    /// - `EuvChartOption` - Snapshot option.
    #[must_use]
    fn current_option_untracked(&self) -> EuvChartOption {
        let Self {
            option,
            option_signal,
            ..
        } = self;
        match option_signal {
            Some(sig) => sig.get_untracked(),
            None => option.clone(),
        }
    }
}

/// Declarative `#[component]` implementation for `EuvEChart`.
#[component]
/// Inherent implementation of [`EuvEChart`].
impl EuvEChart {
    /// Mounts `EuvEChart` with cached vector canvas rendering, pointer tooltip/legend/DataZoom handling, compact icon-only Toolbox, DataView table, and Fullscreen portal modal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Chart component descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        bind_fullscreen_context(&ctx);
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let user_style: Option<Style> = self.get_style();
        let width: Length = user_style
            .map(|s: Style| s.get_layout().get_width())
            .filter(|w: &Length| *w != Length::Auto)
            .unwrap_or(Length::Percent(100.0));
        let height: Length = user_style
            .map(|s: Style| s.get_layout().get_height())
            .filter(|h: &Length| *h != Length::Auto)
            .unwrap_or(Length::Px(ECHART_DEFAULT_HEIGHT));
        let outer_overrides: Option<Style> = user_style.map(|mut s: Style| {
            let _: &mut LayoutStyle = s.get_mut_layout().set_height(Length::Auto);
            s
        });
        let interactive: bool = self.get_interactive();
        let Self {
            option: static_opt,
            option_signal,
            on_point_click,
            on_legend_change,
            on_zoom_change,
            ..
        } = self;
        let opt_sig_opt: Option<Signal<EuvChartOption>> = *option_signal;
        let static_opt_rc: Rc<EuvChartOption> = Rc::new(static_opt.clone());
        let initial_opt: EuvChartOption = self.current_option_untracked();
        let state_sig: Signal<EuvChartState> =
            Signal::new(EuvChartState::from_option(&initial_opt));
        let fs_open: Signal<bool> = Signal::new(false);
        let opt_rev: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let last_render: Rc<RefCell<EuvChartRenderResult>> =
            Rc::new(RefCell::new(EuvChartRenderResult::default()));
        let last_bounds: Rc<RefCell<Rect>> = Rc::new(RefCell::new(Rect::default()));
        let drag_state: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> =
            Rc::new(Cell::new((ChartDragTarget::None, 0.0, 0.0, 100.0)));
        let has_data_zoom: bool = !initial_opt.get_data_zoom().is_empty();
        let min_content_sz: Size = compute_chart_min_content_size(&initial_opt);
        let toolbox_cfg: Option<EuvChartToolbox> = initial_opt.toolbox_opt().cloned();
        let show_toolbox: bool = toolbox_cfg.as_ref().is_some_and(EuvChartToolbox::get_show);
        let (init_title_text, init_subtext, init_title_align, init_has_title): (
            String,
            String,
            TextAlign,
            bool,
        ) = resolve_chart_header_meta(&initial_opt);
        let has_header: bool = init_has_title || show_toolbox;
        let inline_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let inline_scroll_paint: Rc<Cell<NodeId>> = Rc::clone(&inline_scroll_cell);
        let scene_inline_paint: SceneHandle = ctx.get_scene().clone();
        let paint_opt_rc: Rc<EuvChartOption> = Rc::clone(&static_opt_rc);
        let paint_res: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&last_render);
        let paint_bounds: Rc<RefCell<Rect>> = Rc::clone(&last_bounds);
        let paint_opt_rev: Rc<Cell<u64>> = Rc::clone(&opt_rev);
        let inline_cache: RefCell<Option<ChartPaintCache>> = RefCell::new(None);
        let paint_inline = move |bounds: Rect, dl: &mut DisplayList| {
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_state: EuvChartState = state_sig.get_untracked();
            let cur_rev: u64 = paint_opt_rev.get();
            let sc_node: NodeId = inline_scroll_paint.get();
            let scroll_info: Option<(Point, Size)> = if sc_node == NodeId::default() {
                None
            } else {
                scene_inline_paint.with_read(
                    |tree: &SceneTree| {
                        tree.get_node(sc_node).map(|n: &SceneNode| {
                            let lb: LayoutBox = n.get_layout_box();
                            let cb: Rect = lb.get_content_bounds();
                            (
                                lb.get_scroll_offset(),
                                Size::new(cb.get_width(), cb.get_height()),
                            )
                        })
                    },
                    None,
                )
            };
            let vis_vp: Rect = compute_visible_chart_viewport(bounds, scroll_info);
            if let Ok(mut b_guard) = paint_bounds.try_borrow_mut() {
                *b_guard = bounds;
            }
            let base_state: EuvChartState = cur_state.without_hover();
            if let Ok(guard) = inline_cache.try_borrow()
                && let Some(cached) = guard.as_ref()
                && cached.get_bounds() == bounds
                && cached.get_visible_viewport() == vis_vp
                && cached.get_tokens() == live_tok
                && cached.get_base_state() == &base_state
                && cached.get_rev() == cur_rev
            {
                dl.get_mut_commands()
                    .extend_from_slice(cached.get_base_commands().as_slice());
                let matched: Vec<EuvChartDatumHit> = if cur_state.hover_pos_opt().is_some() {
                    match opt_sig_opt {
                        Some(sig) => {
                            let live_opt: EuvChartOption = sig.get_untracked();
                            render_echart_hover_overlay(
                                &live_opt,
                                &cur_state,
                                cached.get_base_result(),
                                vis_vp,
                                live_tok,
                                dl,
                            )
                        }
                        None => render_echart_hover_overlay(
                            paint_opt_rc.as_ref(),
                            &cur_state,
                            cached.get_base_result(),
                            vis_vp,
                            live_tok,
                            dl,
                        ),
                    }
                } else {
                    Vec::new()
                };
                if let Ok(mut r_guard) = paint_res.try_borrow_mut() {
                    r_guard.set_active_tooltip_hits(matched);
                }
                return;
            }
            let opt_snapshot: EuvChartOption = match opt_sig_opt {
                Some(sig) => sig.get_untracked(),
                None => (*paint_opt_rc).clone(),
            };
            let canvas_opt: EuvChartOption = opt_snapshot.without_title();
            let mut scratch: DisplayList = DisplayList::default();
            let base_res: EuvChartRenderResult = render_echart_in_viewport(
                &canvas_opt,
                &base_state,
                bounds,
                vis_vp,
                live_tok,
                &mut scratch,
            );
            let base_cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
            dl.get_mut_commands()
                .extend_from_slice(base_cmds.as_slice());
            let matched: Vec<EuvChartDatumHit> = render_echart_hover_overlay(
                &canvas_opt,
                &cur_state,
                &base_res,
                vis_vp,
                live_tok,
                dl,
            );
            let mut full_res: EuvChartRenderResult = base_res.clone();
            if !matched.is_empty() {
                full_res.set_active_tooltip_hits(matched);
            }
            if let Ok(mut r_guard) = paint_res.try_borrow_mut() {
                *r_guard = full_res;
            }
            if let Ok(mut guard) = inline_cache.try_borrow_mut() {
                *guard = Some(ChartPaintCache::new(
                    bounds, vis_vp, live_tok, base_state, cur_rev, base_cmds, base_res,
                ));
            }
        };
        let dv_opt_rc: Rc<EuvChartOption> = Rc::clone(&static_opt_rc);
        let dv_ctx: Context = ctx.clone();
        let build_data_view = move || -> Vec<NodeId> {
            let mut local_ctx: Context = dv_ctx.clone();
            let st: EuvChartState = state_sig.get();
            if !st.get_data_view_open() {
                return Vec::new();
            }
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let opt_snapshot: EuvChartOption = match opt_sig_opt {
                Some(sig) => sig.get(),
                None => (*dv_opt_rc).clone(),
            };
            let table: EuvChartDataViewTable = extract_data_view_table(&opt_snapshot, &st);
            let (col_widths, total_w): (Vec<f32>, f32) = compute_data_view_col_widths(&table);
            let mut dv_scroll_st: Style = Style::default();
            dv_scroll_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column)
                .set_align_items(AlignItems::Start);
            let mut header_row: NodeId = NodeId::default();
            let mut body_col: NodeId = NodeId::default();
            let wrapper: NodeId = view! {
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::new(SPACE_SM, SPACE_MD, SPACE_MD, SPACE_MD)
                    }
                    column {
                        style: {
                            width: Length::Percent(100.0)
                            background: live_p.get_muted().multiply_alpha(0.32)
                            border: (1.0, live_p.get_border())
                            radius: live_g.get_radius_md()
                            overflow: Overflow::Hidden
                        }
                        row {
                            style: {
                                width: Length::Percent(100.0)
                                padding: Edges::symmetric(SPACE_XS + 2.0, SPACE_MD)
                                justify: JustifyContent::SpaceBetween
                                align: AlignItems::Center
                                background: live_p.get_card()
                            }
                            text {
                                style: {
                                    flex_shrink: 1.0
                                    min_width: Length::Px(0.0)
                                    font_size: 11.5
                                    font_weight: FontWeight::SemiBold
                                    color: live_p.get_foreground()
                                }
                                { ECHART_DATA_VIEW_TITLE }
                            }
                        }
                        view {
                            style: {
                                width: Length::Percent(100.0)
                                height: Length::Px(1.0)
                                background: live_p.get_border()
                            }
                        }
                        scroll {
                            style: {
                                dv_scroll_st
                                width: Length::Percent(100.0)
                                max_height: Length::Px(ECHART_DATA_VIEW_MAX_HEIGHT)
                            }
                            column {
                                style: {
                                    min_width: Length::Px(total_w)
                                    width: Length::Percent(100.0)
                                    flex_shrink: 0.0
                                }
                                row {
                                    node_ref: header_row
                                    style: {
                                        width: Length::Percent(100.0)
                                        background: live_p.get_muted().multiply_alpha(0.55)
                                        align: AlignItems::Stretch
                                    }
                                }
                                column {
                                    node_ref: body_col
                                    style: {
                                        width: Length::Percent(100.0)
                                    }
                                }
                            }
                        }
                    }
                }
            };
            let safe_total_w: f32 = total_w.max(1.0);
            for (ci, h) in table.get_headers().iter().enumerate() {
                let cw: f32 = col_widths
                    .get(ci)
                    .copied()
                    .unwrap_or(ECHART_DATA_VIEW_MIN_COL_W);
                let pct: f32 = (cw / safe_total_w) * 100.0;
                let h_txt: String = h.clone();
                let cell: NodeId = view! {
                    row {
                        style: {
                            width: Length::Percent(pct)
                            min_width: Length::Px(cw)
                            flex_shrink: 0.0
                            padding: Edges::symmetric(6.0, SPACE_SM)
                            align: AlignItems::Center
                            overflow: Overflow::Hidden
                        }
                        text {
                            style: {
                                width: Length::Percent(100.0)
                                font_size: 11.0
                                font_weight: FontWeight::SemiBold
                                color: live_p.get_foreground()
                                text_overflow: TextOverflow::Wrap
                            }
                            { h_txt }
                        }
                    }
                };
                local_ctx.append(header_row, cell);
            }
            for (ri, row) in table.get_rows().iter().take(40).enumerate() {
                let row_bg: Color = if ri % 2 == 1 {
                    live_p.get_muted().multiply_alpha(0.30)
                } else {
                    live_p.get_card()
                };
                let div_node: NodeId = view! {
                    view {
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(1.0)
                            background: live_p.get_border().multiply_alpha(0.5)
                        }
                    }
                };
                local_ctx.append(body_col, div_node);
                let row_node: NodeId = view! {
                    row {
                        style: {
                            width: Length::Percent(100.0)
                            background: row_bg
                            align: AlignItems::Stretch
                        }
                    }
                };
                for (ci, c) in row.iter().enumerate() {
                    let cw: f32 = col_widths
                        .get(ci)
                        .copied()
                        .unwrap_or(ECHART_DATA_VIEW_MIN_COL_W);
                    let pct: f32 = (cw / safe_total_w) * 100.0;
                    let c_txt: String = c.clone();
                    let cell: NodeId = view! {
                        row {
                            style: {
                                width: Length::Percent(pct)
                                min_width: Length::Px(cw)
                                flex_shrink: 0.0
                                padding: Edges::symmetric(6.0, SPACE_SM)
                                align: AlignItems::Center
                                overflow: Overflow::Hidden
                            }
                            text {
                                style: {
                                    width: Length::Percent(100.0)
                                    font_size: 11.0
                                    color: live_p.get_muted_foreground()
                                    text_overflow: TextOverflow::Wrap
                                }
                                { c_txt }
                            }
                        }
                    };
                    local_ctx.append(row_node, cell);
                }
                local_ctx.append(body_col, row_node);
            }
            vec![wrapper]
        };
        let mut toolbox_nodes: Vec<NodeId> = Vec::new();
        if show_toolbox && let Some(tb) = toolbox_cfg.as_ref() {
            if tb.get_restore() {
                let r_opt: Rc<EuvChartOption> = Rc::clone(&static_opt_rc);
                let z_cb: Option<Rc<dyn Fn(f32, f32)>> = on_zoom_change.clone();
                let on_restore = move |_: &UiEvent| {
                    let cur_opt: EuvChartOption = match opt_sig_opt {
                        Some(sig) => sig.get_untracked(),
                        None => (*r_opt).clone(),
                    };
                    let restored: EuvChartState = EuvChartState::from_option(&cur_opt);
                    let s_pct: f32 = restored.get_zoom_start_pct();
                    let e_pct: f32 = restored.get_zoom_end_pct();
                    let _: bool = state_sig.set(restored);
                    if let Some(cb) = z_cb.as_ref() {
                        cb(s_pct, e_pct);
                    }
                };
                toolbox_nodes.push(build_toolbox_icon_btn(
                    base_tokens,
                    ChartToolboxIcon::Restore,
                    ECHART_BTN_RESTORE,
                    on_restore,
                ));
            }
            if tb.get_magic_type() {
                let on_magic = move |_: &UiEvent| {
                    let _: bool = state_sig.update(|st: &mut EuvChartState| {
                        let _: EuvChartMagicType = st.cycle_magic_type();
                    });
                };
                toolbox_nodes.push(build_toolbox_icon_btn(
                    base_tokens,
                    ChartToolboxIcon::MagicType,
                    ECHART_BTN_MAGIC_TYPE,
                    on_magic,
                ));
            }
            if tb.get_data_view() {
                let on_dv = move |_: &UiEvent| {
                    let _: bool = state_sig.update(|st: &mut EuvChartState| {
                        let _: bool = st.toggle_data_view();
                    });
                };
                toolbox_nodes.push(build_toolbox_icon_btn(
                    base_tokens,
                    ChartToolboxIcon::DataView,
                    ECHART_BTN_DATA_VIEW,
                    on_dv,
                ));
            }
            if tb.get_fullscreen() {
                let on_fs = move |_: &UiEvent| {
                    let _: bool = fs_open.set_if_changed(true);
                };
                toolbox_nodes.push(build_toolbox_icon_btn(
                    base_tokens,
                    ChartToolboxIcon::Fullscreen,
                    ECHART_BTN_FULLSCREEN,
                    on_fs,
                ));
            }
        }
        let fs_opt_rc: Rc<EuvChartOption> = Rc::clone(&static_opt_rc);
        let ctx_fs: Context = ctx.clone();
        let fs_opt_rev: Rc<Cell<u64>> = Rc::clone(&opt_rev);
        let fs_click_cb: Option<EuvChartHitCallback> = on_point_click.clone();
        let fs_legend_cb: Option<EuvChartLegendCallback> = on_legend_change.clone();
        let fs_zoom_cb: Option<Rc<dyn Fn(f32, f32)>> = on_zoom_change.clone();
        let build_fs_panel = move || -> NodeId {
            let mut local_fs_ctx: Context = ctx_fs.clone();
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let modal_ctrl_h: f32 = live_g.get_control_sm();
            let close_surface: SurfaceColors = live_p.surface(SurfaceRole::Primary);
            let cur_opt: EuvChartOption = match opt_sig_opt {
                Some(sig) => sig.get_untracked(),
                None => (*fs_opt_rc).clone(),
            };
            let modal_title: String = cur_opt
                .title_opt()
                .map(|t: &EuvChartTitle| t.get_text().clone())
                .filter(|t: &String| !t.is_empty())
                .unwrap_or_else(|| ECHART_DEFAULT_MODAL_TITLE.to_string());
            let modal_opt_rc: Rc<EuvChartOption> = Rc::new(cur_opt);
            let modal_opt_wire: Rc<EuvChartOption> = Rc::clone(&modal_opt_rc);
            let modal_min_sz: Size = compute_chart_min_content_size(&modal_opt_rc);
            let modal_render: Rc<RefCell<EuvChartRenderResult>> =
                Rc::new(RefCell::new(EuvChartRenderResult::default()));
            let modal_bounds: Rc<RefCell<Rect>> = Rc::new(RefCell::new(Rect::default()));
            let modal_drag: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> =
                Rc::new(Cell::new((ChartDragTarget::None, 0.0, 0.0, 100.0)));
            let modal_render_paint: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&modal_render);
            let modal_bounds_paint: Rc<RefCell<Rect>> = Rc::clone(&modal_bounds);
            let modal_rev_paint: Rc<Cell<u64>> = Rc::clone(&fs_opt_rev);
            let body_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let body_scroll_paint: Rc<Cell<NodeId>> = Rc::clone(&body_scroll_cell);
            let scene_modal_paint: SceneHandle = local_fs_ctx.get_scene().clone();
            let modal_cache: RefCell<Option<ChartPaintCache>> = RefCell::new(None);
            let paint_modal = move |bounds: Rect, dl: &mut DisplayList| {
                let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                let cur_st: EuvChartState = state_sig.get_untracked();
                let cur_rev: u64 = modal_rev_paint.get();
                let sc_node: NodeId = body_scroll_paint.get();
                let scroll_info: Option<(Point, Size)> = if sc_node == NodeId::default() {
                    None
                } else {
                    scene_modal_paint.with_read(
                        |tree: &SceneTree| {
                            tree.get_node(sc_node).map(|n: &SceneNode| {
                                let lb: LayoutBox = n.get_layout_box();
                                let cb: Rect = lb.get_content_bounds();
                                (
                                    lb.get_scroll_offset(),
                                    Size::new(cb.get_width(), cb.get_height()),
                                )
                            })
                        },
                        None,
                    )
                };
                let vis_vp: Rect = compute_visible_chart_viewport(bounds, scroll_info);
                if let Ok(mut b_guard) = modal_bounds_paint.try_borrow_mut() {
                    *b_guard = bounds;
                }
                let base_state: EuvChartState = cur_st.without_hover();
                if let Ok(guard) = modal_cache.try_borrow()
                    && let Some(cached) = guard.as_ref()
                    && cached.get_bounds() == bounds
                    && cached.get_visible_viewport() == vis_vp
                    && cached.get_tokens() == cur_tok
                    && cached.get_base_state() == &base_state
                    && cached.get_rev() == cur_rev
                {
                    dl.get_mut_commands()
                        .extend_from_slice(cached.get_base_commands().as_slice());
                    let matched: Vec<EuvChartDatumHit> = if cur_st.hover_pos_opt().is_some() {
                        match opt_sig_opt {
                            Some(sig) => {
                                let live_opt: EuvChartOption = sig.get_untracked();
                                render_echart_hover_overlay(
                                    &live_opt,
                                    &cur_st,
                                    cached.get_base_result(),
                                    vis_vp,
                                    cur_tok,
                                    dl,
                                )
                            }
                            None => render_echart_hover_overlay(
                                modal_opt_rc.as_ref(),
                                &cur_st,
                                cached.get_base_result(),
                                vis_vp,
                                cur_tok,
                                dl,
                            ),
                        }
                    } else {
                        Vec::new()
                    };
                    if let Ok(mut r_guard) = modal_render_paint.try_borrow_mut() {
                        r_guard.set_active_tooltip_hits(matched);
                    }
                    return;
                }
                let live_opt: EuvChartOption = match opt_sig_opt {
                    Some(sig) => sig.get_untracked(),
                    None => (*modal_opt_rc).clone(),
                };
                let modal_canvas_opt: EuvChartOption = live_opt.without_title();
                let mut scratch: DisplayList = DisplayList::default();
                let base_res: EuvChartRenderResult = render_echart_in_viewport(
                    &modal_canvas_opt,
                    &base_state,
                    bounds,
                    vis_vp,
                    cur_tok,
                    &mut scratch,
                );
                let base_cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
                dl.get_mut_commands()
                    .extend_from_slice(base_cmds.as_slice());
                let matched: Vec<EuvChartDatumHit> = render_echart_hover_overlay(
                    &modal_canvas_opt,
                    &cur_st,
                    &base_res,
                    vis_vp,
                    cur_tok,
                    dl,
                );
                let mut full_res: EuvChartRenderResult = base_res.clone();
                if !matched.is_empty() {
                    full_res.set_active_tooltip_hits(matched);
                }
                if let Ok(mut r_guard) = modal_render_paint.try_borrow_mut() {
                    *r_guard = full_res;
                }
                if let Ok(mut guard) = modal_cache.try_borrow_mut() {
                    *guard = Some(ChartPaintCache::new(
                        bounds, vis_vp, cur_tok, base_state, cur_rev, base_cmds, base_res,
                    ));
                }
            };
            let paint_close_icon = move |bounds: Rect, dl: &mut DisplayList| {
                let cur_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let close_fg: Color = cur_p.surface(SurfaceRole::Primary).get_fg();
                draw_chart_toolbox_icon(ChartToolboxIcon::ExitFullscreen, bounds, dl, close_fg);
            };
            let on_close_fs = move |_: &UiEvent| {
                let _: bool = fs_open.set_if_changed(false);
            };
            let zoom_sig: Signal<f32> = Signal::new(1.0);
            let on_zoom_out = move |_: &UiEvent| {
                let _: bool = zoom_sig.update(|z: &mut f32| {
                    *z = (*z - ECHART_ZOOM_STEP).clamp(ECHART_ZOOM_MIN, ECHART_ZOOM_MAX);
                });
            };
            let on_zoom_in = move |_: &UiEvent| {
                let _: bool = zoom_sig.update(|z: &mut f32| {
                    *z = (*z + ECHART_ZOOM_STEP).clamp(ECHART_ZOOM_MIN, ECHART_ZOOM_MAX);
                });
            };
            let body_scroll_reset: Rc<Cell<NodeId>> = Rc::clone(&body_scroll_cell);
            let scene_reset: SceneHandle = local_fs_ctx.get_scene().clone();
            let on_zoom_reset = move |_: &UiEvent| {
                let _: bool = zoom_sig.set_if_changed(1.0);
                let sc: NodeId = body_scroll_reset.get();
                scene_reset.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(sc, Point::default());
                    },
                    (),
                );
            };
            let safe_sig: Signal<SafeAreaInsets> = local_fs_ctx.get_safe_area();
            let vp_sig: Signal<Size> = local_fs_ctx.get_viewport_size();
            let init_safe: SafeAreaInsets = safe_sig.get_untracked();
            let init_vp: Size = vp_sig.get_untracked();
            let modal_base_min_w: f32 = ECHART_MODAL_MIN_WIDTH.max(modal_min_sz.get_width());
            let modal_base_min_h: f32 = ECHART_MODAL_MIN_HEIGHT.max(modal_min_sz.get_height());
            let init_canvas_w: f32 =
                (init_vp.get_width() - init_safe.get_left() - init_safe.get_right())
                    .max(modal_base_min_w);
            let init_canvas_h: f32 =
                (init_vp.get_height() - 64.0 - init_safe.get_top() - init_safe.get_bottom())
                    .max(modal_base_min_h);
            let mut modal_scroll_st: Style = Style::default();
            modal_scroll_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column)
                .set_align_items(AlignItems::Start);
            let mut top_bar_node: NodeId = NodeId::default();
            let mut body_host_node: NodeId = NodeId::default();
            let mut modal_canvas: NodeId = NodeId::default();
            let mut zoom_reset_txt: NodeId = NodeId::default();
            let panel: NodeId = view! {
                column {
                    style: {
                        width: Length::Percent(100.0)
                        height: Length::Percent(100.0)
                        flex_grow: 1.0
                        padding: Edges::all(0.0)
                        margin: Edges::all(0.0)
                        background: live_p.get_card()
                        border: (0.0, COLOR_TRANSPARENT)
                        radius: 0.0
                        overflow: Overflow::Hidden
                        stop_event_propagation: true
                    }
                    row {
                        node_ref: top_bar_node
                        style: {
                            width: Length::Percent(100.0)
                            flex_shrink: 0.0
                            padding: Edges::new(
                                SPACE_SM + init_safe.get_top(),
                                SPACE_MD + init_safe.get_right(),
                                SPACE_SM,
                                SPACE_MD + init_safe.get_left()
                            )
                            justify: JustifyContent::SpaceBetween
                            align: AlignItems::Center
                            gap: SPACE_SM
                            overflow: Overflow::Hidden
                            background: live_p.get_muted().multiply_alpha(0.4)
                        }
                        text {
                            style: {
                                flex_shrink: 1.0
                                min_width: Length::Px(0.0)
                                overflow: Overflow::Hidden
                                text_overflow: TextOverflow::Ellipsis
                                font_size: 13.5
                                font_weight: FontWeight::SemiBold
                                color: live_p.get_foreground()
                            }
                            { modal_title }
                        }
                        row {
                            style: {
                                flex_shrink: 0.0
                                align: AlignItems::Center
                                gap: SPACE_XS
                            }
                            row {
                                style: {
                                    width: Length::Px(modal_ctrl_h)
                                    height: Length::Px(modal_ctrl_h)
                                    justify: JustifyContent::Center
                                    align: AlignItems::Center
                                    radius: live_g.get_radius_sm()
                                    overflow: Overflow::Hidden
                                    cursor: CursorIcon::Pointer
                                    background: live_p.get_card()
                                    border: (1.0, live_p.get_border())
                                }
                                role: A11yRole::Button
                                a11y_label: ECHART_BTN_ZOOM_OUT.to_string()
                                on_click: on_zoom_out
                                text {
                                    style: {
                                        font_size: 14.0
                                        font_weight: FontWeight::Bold
                                        color: live_p.get_foreground()
                                        text_overflow: TextOverflow::Clip
                                    }
                                    { ECHART_ZOOM_MINUS }
                                }
                            }
                            row {
                                style: {
                                    height: Length::Px(modal_ctrl_h)
                                    padding: Edges::symmetric(0.0, SPACE_SM)
                                    justify: JustifyContent::Center
                                    align: AlignItems::Center
                                    radius: live_g.get_radius_sm()
                                    overflow: Overflow::Hidden
                                    cursor: CursorIcon::Pointer
                                    background: live_p.get_card()
                                    border: (1.0, live_p.get_border())
                                }
                                role: A11yRole::Button
                                a11y_label: ECHART_BTN_ZOOM_RESET.to_string()
                                on_click: on_zoom_reset
                                text {
                                    node_ref: zoom_reset_txt
                                    style: {
                                        font_size: 11.0
                                        font_family: FontFamily::Monospace
                                        font_weight: FontWeight::SemiBold
                                        color: live_p.get_foreground()
                                        text_overflow: TextOverflow::Clip
                                    }
                                    { ECHART_ZOOM_INIT_LABEL }
                                }
                            }
                            row {
                                style: {
                                    width: Length::Px(modal_ctrl_h)
                                    height: Length::Px(modal_ctrl_h)
                                    justify: JustifyContent::Center
                                    align: AlignItems::Center
                                    radius: live_g.get_radius_sm()
                                    overflow: Overflow::Hidden
                                    cursor: CursorIcon::Pointer
                                    background: live_p.get_card()
                                    border: (1.0, live_p.get_border())
                                }
                                role: A11yRole::Button
                                a11y_label: ECHART_BTN_ZOOM_IN.to_string()
                                on_click: on_zoom_in
                                text {
                                    style: {
                                        font_size: 14.0
                                        font_weight: FontWeight::Bold
                                        color: live_p.get_foreground()
                                        text_overflow: TextOverflow::Clip
                                    }
                                    { ECHART_ZOOM_PLUS }
                                }
                            }
                            row {
                                style: {
                                    width: Length::Px(modal_ctrl_h)
                                    height: Length::Px(modal_ctrl_h)
                                    justify: JustifyContent::Center
                                    align: AlignItems::Center
                                    radius: live_g.get_radius_sm()
                                    overflow: Overflow::Hidden
                                    cursor: CursorIcon::Pointer
                                    background: close_surface.get_bg()
                                }
                                role: A11yRole::Button
                                a11y_label: ECHART_BTN_CLOSE.to_string()
                                on_click: on_close_fs
                                canvas {
                                    caching: CanvasCaching::RetainedStatic
                                    style: {
                                        width: Length::Px(16.0)
                                        height: Length::Px(16.0)
                                        flex_shrink: 0.0
                                    }
                                    painter: paint_close_icon
                                }
                            }
                        }
                    }
                    view {
                        style: {
                            width: Length::Percent(100.0)
                            height: Length::Px(1.0)
                            background: live_p.get_border()
                        }
                    }
                    scroll {
                        node_ref: body_host_node
                        style: {
                            modal_scroll_st
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_height: Length::Px(0.0)
                            width: Length::Percent(100.0)
                            padding: Edges::new(
                                0.0,
                                init_safe.get_right(),
                                init_safe.get_bottom(),
                                init_safe.get_left()
                            )
                            stop_scroll_propagation: true
                        }
                        canvas {
                            node_ref: modal_canvas
                            style: {
                                width: Length::Px(init_canvas_w)
                                height: Length::Px(init_canvas_h)
                                flex_shrink: 0.0
                                cursor: if has_data_zoom { CursorIcon::Pointer } else { CursorIcon::Grab }
                            }
                            painter: paint_modal
                        }
                    }
                }
            };
            body_scroll_cell.set(body_host_node);
            let scene_modal_scroll: SceneHandle = local_fs_ctx.get_scene().clone();
            local_fs_ctx.on_scroll(body_host_node, move |_: &UiEvent| {
                scene_modal_scroll.mark_dirty(modal_canvas, DIRTY_PAINT);
            });
            if interactive {
                let mut modal_wiring: ChartPointerWiring = ChartPointerWiring::new(
                    modal_canvas,
                    state_sig,
                    modal_render,
                    modal_bounds,
                    Rc::clone(&modal_drag),
                    modal_opt_wire,
                );
                let _: &mut ChartPointerWiring = modal_wiring
                    .set_opt_sig(opt_sig_opt)
                    .set_on_point_click(fs_click_cb.clone())
                    .set_on_legend_change(fs_legend_cb.clone())
                    .set_on_zoom_change(fs_zoom_cb.clone())
                    .set_enable_drag(has_data_zoom);
                wire_chart_pointer_events(&mut local_fs_ctx, modal_wiring);
            }
            let handle_safe: SceneHandle = local_fs_ctx.get_scene().clone();
            let handle_modal_st: SceneHandle = handle_safe.clone();
            let app_state_fs: Signal<AppState> = local_fs_ctx.get_app_state();
            let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    if app_state_fs.get() != AppState::Active {
                        modal_drag.set((ChartDragTarget::None, 0.0, 0.0, 100.0));
                    }
                });
                let _: Effect = Effect::new(move || {
                    let _: EuvChartState = state_sig.get();
                    handle_modal_st.mark_dirty(modal_canvas, DIRTY_PAINT);
                });
                if let Some(sig) = opt_sig_opt {
                    let handle_modal_opt: SceneHandle = handle_safe.clone();
                    let _: Effect = Effect::new(move || {
                        let _: EuvChartOption = sig.get();
                        handle_modal_opt.mark_dirty(modal_canvas, DIRTY_PAINT);
                    });
                }
                Effect::new(move || {
                    let safe: SafeAreaInsets = safe_sig.get();
                    let vp: Size = vp_sig.get();
                    let z: f32 = zoom_sig.get();
                    if !fs_open.get_untracked() {
                        return;
                    }
                    let next_w: f32 = (vp.get_width() - safe.get_left() - safe.get_right())
                        .max(modal_base_min_w)
                        * z;
                    let next_h: f32 = (vp.get_height() - 56.0 - safe.get_top() - safe.get_bottom())
                        .max(modal_base_min_h)
                        * z;
                    let pct_label: String = format!("{}%", (z * 100.0).round() as u32);
                    handle_safe.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            if let Some(n) = tree.get_node_mut(top_bar_node) {
                                n.get_mut_style().get_mut_layout().set_padding(Edges::new(
                                    SPACE_SM + safe.get_top(),
                                    SPACE_MD + safe.get_right(),
                                    SPACE_SM,
                                    SPACE_MD + safe.get_left(),
                                ));
                                tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(body_host_node) {
                                n.get_mut_style().get_mut_layout().set_padding(Edges::new(
                                    SPACE_XS,
                                    safe.get_right(),
                                    safe.get_bottom(),
                                    safe.get_left(),
                                ));
                                tree.mark_dirty(body_host_node, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(modal_canvas) {
                                let lay: &mut LayoutStyle = n.get_mut_style().get_mut_layout();
                                lay.set_width(Length::Px(next_w))
                                    .set_height(Length::Px(next_h));
                                tree.mark_dirty(modal_canvas, dirty_l | DIRTY_PAINT);
                            }
                            tree.set_text(zoom_reset_txt, pct_label);
                        },
                        (),
                    );
                })
            });
            local_fs_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(panel, safe_scope);
                },
                (),
            );
            panel
        };
        let mut inline_scroll_st: Style = Style::default();
        inline_scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_align_items(AlignItems::Start);
        let mut header_row: NodeId = NodeId::default();
        let mut title_col: NodeId = NodeId::default();
        let mut title_txt_node: NodeId = NodeId::default();
        let mut subtext_txt_node: NodeId = NodeId::default();
        let mut toolbox_row: NodeId = NodeId::default();
        let mut chart_scroll: NodeId = NodeId::default();
        let mut chart_canvas: NodeId = NodeId::default();
        let mut fs_portal: NodeId = NodeId::default();
        let init_title_vis: Display = if init_title_text.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        let init_subtext_vis: Display = if init_subtext.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        let init_header_justify: JustifyContent = if init_has_title {
            JustifyContent::SpaceBetween
        } else {
            JustifyContent::End
        };
        let outer_style: Style = style! {
            width: width
            background: p.get_card()
            border: (g.get_border_width(), p.get_border())
            radius: g.get_radius_lg()
            overflow: Overflow::Hidden
        }
        .with_overrides(outer_overrides);
        let root: NodeId = view! {
            column {
                style: outer_style
                row {
                    node_ref: header_row
                    style: {
                        width: Length::Percent(100.0)
                        display: if has_header { Display::Flex } else { Display::None }
                        justify: init_header_justify
                        align: AlignItems::Center
                        padding: Edges::new(SPACE_SM, SPACE_MD, SPACE_XS, SPACE_MD)
                        gap: SPACE_SM
                        overflow: Overflow::Hidden
                    }
                    column {
                        node_ref: title_col
                        style: {
                            display: if init_has_title { Display::Flex } else { Display::None }
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            justify: JustifyContent::Center
                            gap: 2.0
                            overflow: Overflow::Hidden
                        }
                        text {
                            node_ref: title_txt_node
                            style: {
                                width: Length::Percent(100.0)
                                display: init_title_vis
                                font_size: 13.5
                                font_weight: FontWeight::SemiBold
                                color: p.get_foreground()
                                text_align: init_title_align
                                overflow: Overflow::Hidden
                                text_overflow: TextOverflow::Ellipsis
                            }
                            { init_title_text }
                        }
                        text {
                            node_ref: subtext_txt_node
                            style: {
                                width: Length::Percent(100.0)
                                display: init_subtext_vis
                                font_size: 11.0
                                color: p.get_muted_foreground()
                                text_align: init_title_align
                                overflow: Overflow::Hidden
                                text_overflow: TextOverflow::Ellipsis
                            }
                            { init_subtext }
                        }
                    }
                    row {
                        node_ref: toolbox_row
                        style: {
                            display: if show_toolbox { Display::Flex } else { Display::None }
                            flex_shrink: 0.0
                            align: AlignItems::Center
                            gap: SPACE_XS
                        }
                    }
                }
                scroll {
                    node_ref: chart_scroll
                    style: {
                        inline_scroll_st
                        width: Length::Percent(100.0)
                    }
                    canvas {
                        node_ref: chart_canvas
                        style: {
                            width: Length::Percent(100.0)
                            min_width: Length::Px(min_content_sz.get_width())
                            height: height
                            min_height: Length::Px(min_content_sz.get_height())
                            flex_shrink: 0.0
                            cursor: if interactive { CursorIcon::Pointer } else { CursorIcon::Default }
                        }
                        painter: paint_inline
                    }
                }
                column {
                    style: {
                        width: Length::Percent(100.0)
                    }
                    bind_children: build_data_view
                }
                portal {
                    node_ref: fs_portal
                    style: {
                        Style::default().column()
                        display: Display::None
                        position: Position::Fixed
                        inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        width: Length::Percent(100.0)
                        height: Length::Percent(100.0)
                        padding: Edges::all(0.0)
                        margin: Edges::all(0.0)
                        justify: JustifyContent::Start
                        align: AlignItems::Stretch
                        background: p.get_card()
                        border: (0.0, COLOR_TRANSPARENT)
                        radius: 0.0
                        overflow: Overflow::Hidden
                        pointer_events: PointerEvents::None
                        stop_scroll_propagation: true
                        stop_event_propagation: true
                        z_index: Z_INDEX_FULLSCREEN
                    }
                }
            }
        };
        inline_scroll_cell.set(chart_scroll);
        let scene_inline_scroll: SceneHandle = ctx.get_scene().clone();
        ctx.on_scroll(chart_scroll, move |_: &UiEvent| {
            scene_inline_scroll.mark_dirty(chart_canvas, DIRTY_PAINT);
        });
        if has_data_zoom {
            let portal_zoom_cb: Option<Rc<dyn Fn(f32, f32)>> = on_zoom_change.clone();
            let portal_scene: SceneHandle = ctx.get_scene().clone();
            ctx.on_scroll(fs_portal, move |ev: &UiEvent| {
                if !fs_open.get_untracked() {
                    return;
                }
                let UiEventKind::Scroll(delta) = ev.get_kind() else {
                    return;
                };
                if delta.get_x().abs() <= delta.get_y().abs() || delta.get_x().abs() < 1e-4 {
                    return;
                }
                let vp_w: f32 = portal_scene.with_read(
                    |tree: &SceneTree| {
                        tree.node_screen_bounds(fs_portal)
                            .map(|r: Rect| r.get_width())
                            .filter(|w: &f32| *w > 32.0)
                            .unwrap_or(480.0)
                    },
                    480.0,
                );
                let mut out_range: Option<(f32, f32)> = None;
                let _: bool = state_sig.update(|st: &mut EuvChartState| {
                    let span: f32 = st.get_zoom_end_pct() - st.get_zoom_start_pct();
                    if span < 99.9 {
                        let delta_pct: f32 = (delta.get_x() / vp_w) * span;
                        if st.pan_by_pct(delta_pct) {
                            out_range = Some((st.get_zoom_start_pct(), st.get_zoom_end_pct()));
                        }
                    }
                });
                if let Some((lo, hi)) = out_range
                    && let Some(cb) = portal_zoom_cb.as_ref()
                {
                    cb(lo, hi);
                }
            });
        }
        for tb_node in toolbox_nodes.into_iter() {
            ctx.append(toolbox_row, tb_node);
        }
        let drag_bg_reset: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> = Rc::clone(&drag_state);
        if interactive {
            let mut inline_wiring: ChartPointerWiring = ChartPointerWiring::new(
                chart_canvas,
                state_sig,
                last_render,
                last_bounds,
                drag_state,
                static_opt_rc,
            );
            let _: &mut ChartPointerWiring = inline_wiring
                .set_opt_sig(opt_sig_opt)
                .set_on_point_click(on_point_click.clone())
                .set_on_legend_change(on_legend_change.clone())
                .set_on_zoom_change(on_zoom_change.clone())
                .set_enable_drag(has_data_zoom);
            wire_chart_pointer_events(&mut ctx, inline_wiring);
        }
        let scene_dirty: SceneHandle = ctx.get_scene().clone();
        let scene_fs: SceneHandle = ctx.get_scene().clone();
        let ctx_build: Context = ctx.clone();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
        let rev_watch: Rc<Cell<u64>> = Rc::clone(&opt_rev);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            on_cleanup(move || {
                if fs_cleanup.replace(false) {
                    exit_fullscreen();
                }
            });
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    drag_bg_reset.set((ChartDragTarget::None, 0.0, 0.0, 100.0));
                }
            });
            let _: Effect = EuvOverlayStack::bind_signal(
                fs_open,
                ECHART_FULLSCREEN_OVERLAY_NAME,
                Z_INDEX_FULLSCREEN,
            );
            let scene_st: SceneHandle = scene_dirty.clone();
            let prev_dv_open: Cell<bool> = Cell::new(false);
            let _: Effect = Effect::new(move || {
                let st_now: EuvChartState = state_sig.get();
                let dv_open: bool = st_now.get_data_view_open();
                if prev_dv_open.replace(dv_open) != dv_open {
                    let next_disp: Display = if dv_open {
                        Display::None
                    } else {
                        Display::Flex
                    };
                    scene_st.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(chart_scroll) {
                                n.get_mut_style().get_mut_layout().set_display(next_disp);
                            }
                            let mut dirty_root: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            dirty_root |= DIRTY_PAINT;
                            tree.mark_dirty(root, dirty_root);
                        },
                        (),
                    );
                }
                scene_st.mark_dirty(chart_canvas, DIRTY_PAINT);
            });
            let scene_theme: SceneHandle = scene_dirty.clone();
            let prev_theme_key: Cell<ThemeKey> = Cell::new(tokens.key());
            let _: Effect = Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let next_key: ThemeKey = live_tok.key();
                if prev_theme_key.replace(next_key) == next_key {
                    return;
                }
                let live_p: ThemePalette = live_tok.get_palette();
                scene_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(title_txt_node) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(live_p.get_foreground());
                            tree.mark_dirty(title_txt_node, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(subtext_txt_node) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(live_p.get_muted_foreground());
                            tree.mark_dirty(subtext_txt_node, DIRTY_PAINT);
                        }
                        tree.mark_dirty(chart_canvas, DIRTY_PAINT);
                    },
                    (),
                );
            });
            if let Some(sig) = opt_sig_opt {
                let scene_opt: SceneHandle = scene_dirty.clone();
                let _: Effect = Effect::new(move || {
                    let cur_opt: EuvChartOption = sig.get();
                    let next_min: Size = compute_chart_min_content_size(&cur_opt);
                    let next_show_tb: bool =
                        cur_opt.toolbox_opt().is_some_and(EuvChartToolbox::get_show);
                    let (next_title, next_sub, next_align, next_has_title): (
                        String,
                        String,
                        TextAlign,
                        bool,
                    ) = resolve_chart_header_meta(&cur_opt);
                    let next_has_header: bool = next_has_title || next_show_tb;
                    rev_watch.set(rev_watch.get().wrapping_add(1));
                    scene_opt.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            if let Some(n) = tree.get_node_mut(header_row) {
                                let lay: &mut LayoutStyle = n.get_mut_style().get_mut_layout();
                                lay.set_display(if next_has_header {
                                    Display::Flex
                                } else {
                                    Display::None
                                })
                                .set_justify_content(
                                    if next_has_title {
                                        JustifyContent::SpaceBetween
                                    } else {
                                        JustifyContent::End
                                    },
                                );
                                tree.mark_dirty(header_row, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(title_col) {
                                n.get_mut_style()
                                    .get_mut_layout()
                                    .set_display(if next_has_title {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    });
                                tree.mark_dirty(title_col, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(title_txt_node) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(if next_title.is_empty() {
                                    Display::None
                                } else {
                                    Display::Flex
                                });
                                st.get_mut_text().set_align(next_align);
                            }
                            tree.set_text(title_txt_node, next_title);
                            if let Some(n) = tree.get_node_mut(subtext_txt_node) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(if next_sub.is_empty() {
                                    Display::None
                                } else {
                                    Display::Flex
                                });
                                st.get_mut_text().set_align(next_align);
                            }
                            tree.set_text(subtext_txt_node, next_sub);
                            if let Some(n) = tree.get_node_mut(chart_canvas) {
                                n.get_mut_style()
                                    .get_mut_layout()
                                    .set_min_width(Length::Px(next_min.get_width()))
                                    .set_min_height(Length::Px(next_min.get_height()));
                            }
                            tree.mark_dirty(chart_canvas, dirty_l | DIRTY_PAINT);
                        },
                        (),
                    );
                });
            }
            let vp_sig: Signal<Size> = ctx_build.get_viewport_size();
            let scene_vp: SceneHandle = scene_fs.clone();
            let _: Effect = Effect::new(move || {
                let vp: Size = vp_sig.get();
                if !fs_open.get() {
                    return;
                }
                let vw: f32 = vp.get_width().max(1.0);
                let vh: f32 = vp.get_height().max(1.0);
                scene_vp.with_write(
                    |t: &mut SceneTree| {
                        if let Some(n) = t.get_node_mut(fs_portal) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Px(vw))
                                .set_height(Length::Px(vh));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            t.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                            notify_frame_needed();
                        }
                    },
                    (),
                );
            });
            let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let global_fs_sig: Signal<bool> = use_fullscreen_active();
            let ctx_fs_sig: Signal<bool> = ctx_build.immersive_fullscreen_signal();
            let saw_global_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_ctx_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_global_reset: Rc<Cell<bool>> = Rc::clone(&saw_global_fs);
            let saw_ctx_reset: Rc<Cell<bool>> = Rc::clone(&saw_ctx_fs);
            let fs_acquired_sync: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
            let enter_guard_sync: Rc<Cell<bool>> = Rc::clone(&in_enter_guard);
            let _: Effect = Effect::new(move || {
                let g_active: bool = global_fs_sig.get();
                let c_active: bool = ctx_fs_sig.get();
                if enter_guard_sync.get() {
                    if g_active {
                        saw_global_fs.set(true);
                    }
                    if c_active {
                        saw_ctx_fs.set(true);
                    }
                    return;
                }
                if !fs_acquired_sync.get() {
                    saw_global_fs.set(false);
                    saw_ctx_fs.set(false);
                    return;
                }
                if g_active {
                    saw_global_fs.set(true);
                }
                if c_active {
                    saw_ctx_fs.set(true);
                }
                let external_exit: bool =
                    (saw_global_fs.get() && !g_active) || (saw_ctx_fs.get() && !c_active);
                if external_exit {
                    let _: bool = fs_open.set_if_changed(false);
                }
            });
            Effect::new(move || {
                let is_open: bool = fs_open.get();
                if is_open == prev_open.replace(is_open) {
                    return;
                }
                if is_open {
                    in_enter_guard.set(true);
                    saw_global_reset.set(false);
                    saw_ctx_reset.set(false);
                    let live_bg: Color =
                        live_tokens_untracked(base_tokens).get_palette().get_card();
                    let vp_now: Size = vp_sig.get_untracked();
                    let vw: f32 = vp_now.get_width().max(1.0);
                    let vh: f32 = vp_now.get_height().max(1.0);
                    let panel: NodeId = with_context(ctx_build.clone(), &build_fs_panel);
                    let portal_shown: bool = panel != NodeId::default()
                        && scene_fs.with_write(
                            |tree: &mut SceneTree| {
                                if tree.get_node(fs_portal).is_none()
                                    || tree.get_node(panel).is_none()
                                {
                                    return false;
                                }
                                tree.cancel_subtree_transitions(fs_portal);
                                tree.replace_children(fs_portal, vec![panel]);
                                if let Some(n) = tree.get_node_mut(fs_portal) {
                                    let st: &mut Style = n.get_mut_style();
                                    st.get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Px(vw))
                                        .set_height(Length::Px(vh));
                                    st.get_mut_paint()
                                        .set_background(Some(live_bg))
                                        .set_pointer_events(PointerEvents::Auto)
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                }
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                notify_frame_needed();
                                true
                            },
                            false,
                        );
                    let entered: bool = portal_shown
                        && (fs_acquired.get()
                            || enter_fullscreen_for_portal(&ctx_build, fs_portal));
                    if entered {
                        fs_acquired.set(true);
                    } else {
                        scene_fs.dismiss_portal_immediate(fs_portal);
                        if fs_acquired.replace(false) {
                            exit_fullscreen();
                        }
                        prev_open.set(false);
                        let _: bool = fs_open.set_if_changed(false);
                    }
                    in_enter_guard.set(false);
                    notify_frame_needed();
                } else {
                    in_enter_guard.set(false);
                    if fs_acquired.replace(false) {
                        exit_fullscreen();
                    }
                    scene_fs.dismiss_portal_immediate(fs_portal);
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
