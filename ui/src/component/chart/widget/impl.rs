use super::*;

/// Lazy option materialization helpers for `LazyChartOption`.
impl LazyChartOption {
    /// Creates a lazy option holder wrapping `fallback` and an optional deferred `loader`.
    ///
    /// # Arguments
    ///
    /// - `EuvChartOption` - Static fallback or lightweight metadata shell option.
    /// - `Option<EuvChartOptionLoader>` - Optional deferred full option factory.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed lazy chart option holder.
    #[must_use]
    pub(crate) fn new(fallback: EuvChartOption, loader: Option<EuvChartOptionLoader>) -> Self {
        Self {
            fallback,
            loader,
            materialized: Rc::new(RefCell::new(None)),
        }
    }

    /// Ensures the deferred option has been materialized if a `loader` is configured.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lazy option holder reference.
    fn ensure_materialized(&self) {
        let Self {
            loader,
            materialized,
            ..
        } = self;
        let Some(factory) = loader.as_ref() else {
            return;
        };
        let already_loaded: bool = materialized
            .try_borrow()
            .is_ok_and(|slot: Ref<'_, Option<EuvChartOption>>| slot.is_some());
        if already_loaded {
            return;
        }
        let built: EuvChartOption = factory();
        record_chart_lazy_materialize();
        if let Ok(mut slot) = materialized.try_borrow_mut() {
            *slot = Some(built);
        }
    }

    /// Invokes `consumer` with a borrowed reference to the resolved chart option without cloning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lazy option holder reference.
    /// - `ConsumerFn` - Consumer receiving the resolved option reference.
    ///
    /// # Returns
    ///
    /// - `ReturnType` - Value returned by `consumer`.
    pub(crate) fn with_resolved<ConsumerFn, ReturnType>(&self, consumer: ConsumerFn) -> ReturnType
    where
        ConsumerFn: FnOnce(&EuvChartOption) -> ReturnType,
    {
        self.ensure_materialized();
        let Self {
            fallback,
            materialized,
            ..
        } = self;
        if let Ok(slot) = materialized.try_borrow()
            && let Some(loaded) = slot.as_ref()
        {
            return consumer(loaded);
        }
        consumer(fallback)
    }

    /// Returns a cloned copy of the resolved chart option, materializing the deferred factory on first demand.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Lazy option holder reference.
    ///
    /// # Returns
    ///
    /// - `EuvChartOption` - Cloned resolved chart option.
    #[must_use]
    pub(crate) fn resolve_clone(&self) -> EuvChartOption {
        self.with_resolved(EuvChartOption::clone)
    }
}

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
            option_loader: None,
            tokens: ThemeTokens::default(),
            style: None,
            interactive: true,
            on_point_click: None,
            on_legend_change: None,
            on_zoom_change: None,
            parts: EuvPartStyles::default(),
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

    /// Registers a deferred chart option factory evaluated lazily on first visible paint or interactive inspection.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source chart component.
    /// - `EuvChartOptionLoader` - Deferred full chart option builder.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated chart component.
    #[must_use]
    pub fn option_loader(mut self, loader: EuvChartOptionLoader) -> Self {
        self.set_option_loader(Some(loader));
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

/// Component rendering implementation for [`EuvEChart`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        bind_fullscreen_context(&ctx);
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let parts: &EuvPartStyles = self.get_parts();
        let user_style: Option<Style> = parts.root_override(self.get_style());
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let subtitle_ov: Option<Style> = parts.get(EuvUiPart::Subtitle);
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let content_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Body),
            parts.get(EuvUiPart::Content),
        );
        let overlay_ov: Option<Style> = parts.get(EuvUiPart::Overlay);
        let width: Length = user_style
            .map(|computed_style: Style| computed_style.get_layout().get_width())
            .filter(|width_val: &Length| *width_val != Length::Auto)
            .unwrap_or(Length::Percent(100.0));
        let height: Length = user_style
            .map(|element_style: Style| element_style.get_layout().get_height())
            .filter(|height_val: &Length| *height_val != Length::Auto)
            .unwrap_or(Length::Number(ECHART_DEFAULT_HEIGHT));
        let outer_overrides: Option<Style> = user_style.map(|mut resolved_style: Style| {
            let _: &mut LayoutStyle = resolved_style.get_mut_layout().set_height(Length::Auto);
            resolved_style
        });
        let interactive: bool = self.get_interactive();
        let Self {
            option: static_opt,
            option_signal,
            option_loader,
            on_point_click,
            on_legend_change,
            on_zoom_change,
            ..
        } = self;
        let opt_sig_opt: Option<Signal<EuvChartOption>> = *option_signal;
        let static_opt_rc: Rc<LazyChartOption> = Rc::new(LazyChartOption::new(
            static_opt.clone(),
            option_loader.clone(),
        ));
        let initial_opt: EuvChartOption = self.current_option_untracked();
        let state_sig: Signal<EuvChartState> =
            Signal::new(EuvChartState::from_option(&initial_opt));
        let hover_pos_sig: Signal<Option<Point>> = Signal::new(None);
        let data_view_open_memo: Memo<bool> =
            Memo::new(move || state_sig.get().get_data_view_open());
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
        let inline_canvas_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let inline_canvas_paint: Rc<Cell<NodeId>> = Rc::clone(&inline_canvas_cell);
        let inline_base_min: Rc<Cell<Size>> = Rc::new(Cell::new(min_content_sz));
        let inline_base_min_paint: Rc<Cell<Size>> = Rc::clone(&inline_base_min);
        let inline_zoom_sig: Signal<f32> = Signal::new(1.0);
        let lazy_sized_cell: Rc<Cell<bool>> = Rc::new(Cell::new(option_loader.is_none()));
        let lazy_sized_paint: Rc<Cell<bool>> = Rc::clone(&lazy_sized_cell);
        let scene_inline_paint: SceneHandle = ctx.get_scene().clone();
        let paint_opt_rc: Rc<LazyChartOption> = Rc::clone(&static_opt_rc);
        let paint_res: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&last_render);
        let paint_bounds: Rc<RefCell<Rect>> = Rc::clone(&last_bounds);
        let paint_opt_rev: Rc<Cell<u64>> = Rc::clone(&opt_rev);
        let inline_cache: RefCell<Option<ChartPaintCache>> = RefCell::new(None);
        let paint_inline = move |bounds: Rect, display_list: &mut DisplayList| {
            if !is_chart_rect_in_viewport(bounds, display_list.get_viewport()) {
                return;
            }
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_state: EuvChartState = state_sig.get_untracked();
            let hover_pos: Option<Point> = hover_pos_sig.get_untracked();
            let cur_rev: u64 = paint_opt_rev.get();
            let sc_node: NodeId = inline_scroll_paint.get();
            let scroll_info: Option<(Point, Size)> = if sc_node == NodeId::default() {
                None
            } else {
                scene_inline_paint.with_read(
                    |tree: &SceneTree| {
                        tree.get_node(sc_node).map(|scene_node: &SceneNode| {
                            let lb: LayoutBox = scene_node.get_layout_box();
                            let rect_bounds: Rect = lb.get_content_bounds();
                            (
                                lb.get_scroll_offset(),
                                Size::new(rect_bounds.get_width(), rect_bounds.get_height()),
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
            let scale_factor: f32 = display_list.get_scale_factor().max(0.5);
            let scale_bits: u32 = scale_factor.to_bits();
            let base_state: EuvChartState = if cur_state.hover_pos_opt().is_some() {
                cur_state.without_hover()
            } else {
                cur_state
            };
            if let Ok(guard) = inline_cache.try_borrow()
                && let Some(cached) = guard.as_ref()
                && cached.get_bounds() == bounds
                && cached.get_visible_viewport() == vis_vp
                && cached.get_tokens() == live_tok
                && cached.get_base_state() == &base_state
                && cached.get_rev() == cur_rev
                && cached.get_scale_bits() == scale_bits
            {
                display_list.extend_commands(cached.get_base_commands().as_slice());
                let matched: Vec<EuvChartDatumHit> = if hover_pos.is_some() {
                    let mut hover_state: EuvChartState = base_state;
                    hover_state.set_hover_pos(hover_pos);
                    match opt_sig_opt {
                        Some(sig) => {
                            let live_opt: EuvChartOption = sig.get_untracked();
                            render_echart_hover_overlay(
                                &live_opt,
                                &hover_state,
                                cached.get_base_result(),
                                vis_vp,
                                live_tok,
                                display_list,
                            )
                        }
                        None => paint_opt_rc.with_resolved(|live_opt: &EuvChartOption| {
                            render_echart_hover_overlay(
                                live_opt,
                                &hover_state,
                                cached.get_base_result(),
                                vis_vp,
                                live_tok,
                                display_list,
                            )
                        }),
                    }
                } else {
                    Vec::new()
                };
                if let Ok(mut r_guard) = paint_res.try_borrow_mut() {
                    r_guard.set_active_tooltip_hits(matched);
                }
                return;
            }
            record_chart_paint_build();
            let opt_snapshot: EuvChartOption = match opt_sig_opt {
                Some(sig) => sig.get_untracked(),
                None => paint_opt_rc.resolve_clone(),
            };
            if !lazy_sized_paint.replace(true) {
                let resolved_min: Size = compute_chart_min_content_size(&opt_snapshot);
                inline_base_min_paint.set(resolved_min);
                let cv_id: NodeId = inline_canvas_paint.get();
                let sc_id: NodeId = inline_scroll_paint.get();
                if cv_id != NodeId::default() {
                    let cur_zoom: f32 = inline_zoom_sig.get_untracked();
                    scene_inline_paint.mutate(move |tree: &mut SceneTree| {
                        apply_inline_chart_canvas_size_in_tree(
                            tree,
                            cv_id,
                            sc_id,
                            resolved_min,
                            height,
                            cur_zoom,
                        );
                    });
                }
            }
            let canvas_opt: EuvChartOption = opt_snapshot.without_title();
            let mut scratch: DisplayList = DisplayList::default();
            scratch.reset(display_list.get_viewport(), scale_factor);
            let base_res: EuvChartRenderResult = render_echart_in_viewport(
                &canvas_opt,
                &base_state,
                bounds,
                vis_vp,
                live_tok,
                &mut scratch,
            );
            let base_cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
            display_list.extend_commands(base_cmds.as_slice());
            let matched: Vec<EuvChartDatumHit> = if hover_pos.is_some() {
                let mut hover_state: EuvChartState = base_state.clone();
                hover_state.set_hover_pos(hover_pos);
                render_echart_hover_overlay(
                    &canvas_opt,
                    &hover_state,
                    &base_res,
                    vis_vp,
                    live_tok,
                    display_list,
                )
            } else {
                Vec::new()
            };
            let mut full_res: EuvChartRenderResult = base_res.clone();
            if !matched.is_empty() {
                full_res.set_active_tooltip_hits(matched);
            }
            if let Ok(mut r_guard) = paint_res.try_borrow_mut() {
                *r_guard = full_res;
            }
            if let Ok(mut guard) = inline_cache.try_borrow_mut() {
                *guard = Some(ChartPaintCache {
                    bounds,
                    visible_viewport: vis_vp,
                    tokens: live_tok,
                    base_state,
                    rev: cur_rev,
                    scale_bits,
                    base_commands: base_cmds,
                    base_result: base_res,
                });
            }
        };
        let dv_opt_rc: Rc<LazyChartOption> = Rc::clone(&static_opt_rc);
        let dv_ctx: Context = ctx.clone();
        let build_data_view = move || -> Vec<NodeId> {
            record_chart_data_view_build();
            let mut local_ctx: Context = dv_ctx.clone();
            if !data_view_open_memo.get() {
                return Vec::new();
            }
            let node_style: EuvChartState = state_sig.get();
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let opt_snapshot: EuvChartOption = match opt_sig_opt {
                Some(sig) => sig.get(),
                None => dv_opt_rc.resolve_clone(),
            };
            let table: EuvChartDataViewTable = extract_data_view_table(&opt_snapshot, &node_style);
            let (col_widths, total_w): (Vec<f32>, f32) = compute_data_view_col_widths(&table);
            let mut dv_scroll_st: Style = Style::default();
            dv_scroll_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column)
                .set_align_items(AlignItems::Start);
            let mut header_row: NodeId = NodeId::default();
            let mut body_col: NodeId = NodeId::default();
            let column_quaternary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::new(SPACE_SM, SPACE_MD, SPACE_MD, SPACE_MD))
            };
            let column_fifth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Paint::Background(live_p.get_muted().multiply_alpha(0.32))
                Paint::Border(Border::new(1.0, live_p.get_border()))
                Paint::Radius(Length::Number(live_g.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            };
            let row_eleventh_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(SPACE_XS + 2.0, SPACE_MD))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(live_p.get_card())
            };
            let text_eighth_style: Style = style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(11.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live_p.get_foreground())
            };
            let view_tertiary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Paint::Background(live_p.get_border())
            };
            let scroll_tertiary_style: Style = style! {
                dv_scroll_st
                Width::Size(Length::Percent(100.0))
                Height::Max(Length::Number(ECHART_DATA_VIEW_MAX_HEIGHT))
            };
            let column_sixth_style: Style = style! {
                Width::Min(Length::Number(total_w))
                Width::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
            };
            let row_twelfth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Paint::Background(live_p.get_muted().multiply_alpha(0.55))
                Flex::AlignItems(AlignItems::Stretch)
            };
            let column_seventh_style: Style = style! {
                Width::Size(Length::Percent(100.0))
            };
            let wrapper: NodeId = view! {
                column {
                    style: column_quaternary_style
                    column {
                        style: column_fifth_style
                        row {
                            style: row_eleventh_style
                            text {
                                style: text_eighth_style
                                { ECHART_DATA_VIEW_TITLE }
                            }
                        }
                        view {
                            style: view_tertiary_style
                        }
                        scroll {
                            style: scroll_tertiary_style
                            column {
                                style: column_sixth_style
                                row {
                                    node_ref: header_row
                                    style: row_twelfth_style
                                }
                                column {
                                    node_ref: body_col
                                    style: column_seventh_style
                                }
                            }
                        }
                    }
                }
            };
            let safe_total_w: f32 = total_w.max(1.0);
            for (ci, span_height) in table.get_headers().iter().enumerate() {
                let cw: f32 = col_widths
                    .get(ci)
                    .copied()
                    .unwrap_or(ECHART_DATA_VIEW_MIN_COL_W);
                let pct: f32 = (cw / safe_total_w) * 100.0;
                let h_txt: String = span_height.clone();
                let row_tenth_style: Style = style! {
                    Width::Size(Length::Percent(pct))
                    Width::Min(Length::Number(cw))
                    Flex::Shrink(FlexFactor::None)
                    Space::Padding(Edges::symmetric(6.0, SPACE_SM))
                    Flex::AlignItems(AlignItems::Center)
                    Layout::Overflow(Overflow::Hidden)
                };
                let text_seventh_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(live_p.get_foreground())
                    Text::Overflow(TextOverflow::Wrap)
                };
                let cell: NodeId = view! {
                    row {
                        style: row_tenth_style
                        text {
                            style: text_seventh_style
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
                let view_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(1.0))
                    Paint::Background(live_p.get_border().multiply_alpha(0.5))
                };
                let div_node: NodeId = view! {
                    view {
                        style: view_secondary_style
                    }
                };
                local_ctx.append(body_col, div_node);
                let row_ninth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Paint::Background(row_bg)
                    Flex::AlignItems(AlignItems::Stretch)
                };
                let row_node: NodeId = view! {
                    row {
                        style: row_ninth_style
                    }
                };
                for (ci, char_item) in row.iter().enumerate() {
                    let cw: f32 = col_widths
                        .get(ci)
                        .copied()
                        .unwrap_or(ECHART_DATA_VIEW_MIN_COL_W);
                    let pct: f32 = (cw / safe_total_w) * 100.0;
                    let c_txt: String = char_item.clone();
                    let row_eighth_style: Style = style! {
                        Width::Size(Length::Percent(pct))
                        Width::Min(Length::Number(cw))
                        Flex::Shrink(FlexFactor::None)
                        Space::Padding(Edges::symmetric(6.0, SPACE_SM))
                        Flex::AlignItems(AlignItems::Center)
                        Layout::Overflow(Overflow::Hidden)
                    };
                    let text_sixth_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Size(Length::Number(11.0))
                        Text::Color(live_p.get_muted_foreground())
                        Text::Overflow(TextOverflow::Wrap)
                    };
                    let cell: NodeId = view! {
                        row {
                            style: row_eighth_style
                            text {
                                style: text_sixth_style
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
        let mut inline_zoom_group_opt: Option<NodeId> = None;
        let mut inline_zoom_reset_txt_opt: Option<NodeId> = None;
        if show_toolbox && let Some(tb) = toolbox_cfg.as_ref() {
            let on_inline_zoom_out = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = inline_zoom_sig.try_get_untracked() {
                        updated_value = (updated_value - ECHART_ZOOM_STEP)
                            .clamp(ECHART_ZOOM_MIN, ECHART_ZOOM_MAX);
                        inline_zoom_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let on_inline_zoom_in = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = inline_zoom_sig.try_get_untracked() {
                        updated_value = (updated_value + ECHART_ZOOM_STEP)
                            .clamp(ECHART_ZOOM_MIN, ECHART_ZOOM_MAX);
                        inline_zoom_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let inline_scroll_reset: Rc<Cell<NodeId>> = Rc::clone(&inline_scroll_cell);
            let scene_inline_reset: WeakSceneHandle = ctx.get_scene().downgrade();
            let on_inline_zoom_reset = move |_: &Event| {
                let _: bool = inline_zoom_sig.set_if_changed(1.0);
                let sc_id: NodeId = inline_scroll_reset.get();
                scene_inline_reset.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(sc_id, Point::default());
                    },
                    (),
                );
            };
            let (in_zoom_out, _): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    ECHART_ZOOM_MINUS,
                    ECHART_BUTTON_ZOOM_OUT,
                    (false, true),
                    on_inline_zoom_out,
                );
            let (in_zoom_reset, in_zoom_reset_txt): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    ECHART_ZOOM_INIT_LABEL,
                    ECHART_BUTTON_ZOOM_RESET,
                    (true, false),
                    on_inline_zoom_reset,
                );
            let (in_zoom_in, _): (NodeId, NodeId) = EuvFullscreenButton::mount_toolbar_label_button(
                base_tokens,
                ECHART_ZOOM_PLUS,
                ECHART_BUTTON_ZOOM_IN,
                (false, true),
                on_inline_zoom_in,
            );
            let zoom_group_st: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            };
            let zoom_group: NodeId = view! {
                row {
                    style: zoom_group_st
                    { in_zoom_out }
                    { in_zoom_reset }
                    { in_zoom_in }
                }
            };
            inline_zoom_group_opt = Some(zoom_group);
            inline_zoom_reset_txt_opt = Some(in_zoom_reset_txt);
            toolbox_nodes.push(zoom_group);
            if tb.get_restore() {
                let r_opt: Rc<LazyChartOption> = Rc::clone(&static_opt_rc);
                let z_cb: Option<Rc<dyn Fn(f32, f32)>> = on_zoom_change.clone();
                let restore_scroll_cell: Rc<Cell<NodeId>> = Rc::clone(&inline_scroll_cell);
                let restore_scene: WeakSceneHandle = ctx.get_scene().downgrade();
                let on_restore = move |_: &Event| {
                    let cur_opt: EuvChartOption = match opt_sig_opt {
                        Some(sig) => sig.get_untracked(),
                        None => r_opt.resolve_clone(),
                    };
                    let restored: EuvChartState = EuvChartState::from_option(&cur_opt);
                    let s_pct: f32 = restored.get_zoom_start_pct();
                    let e_pct: f32 = restored.get_zoom_end_pct();
                    let _: bool = inline_zoom_sig.set_if_changed(1.0);
                    let sc_id: NodeId = restore_scroll_cell.get();
                    restore_scene.with_write(
                        |tree: &mut SceneTree| {
                            tree.set_scroll_offset(sc_id, Point::default());
                        },
                        (),
                    );
                    let _: bool = hover_pos_sig.set_if_changed(None);
                    let _: bool = state_sig.set(restored);
                    if let Some(callback_fn) = z_cb.as_ref() {
                        callback_fn(s_pct, e_pct);
                    }
                };
                toolbox_nodes.push(build_toolbox_icon_button(
                    base_tokens,
                    ChartToolboxIcon::Restore,
                    ECHART_BUTTON_RESTORE,
                    on_restore,
                ));
            }
            if tb.get_magic_type() {
                let on_magic = move |_: &Event| {
                    let _: bool = {
                        if let Some(mut updated_value) = state_sig.try_get_untracked() {
                            {
                                let active_style: &mut EuvChartState = &mut updated_value;
                                let _: EuvChartMagicType = active_style.cycle_magic_type();
                            }
                            state_sig.set(updated_value)
                        } else {
                            false
                        }
                    };
                };
                toolbox_nodes.push(build_toolbox_icon_button(
                    base_tokens,
                    ChartToolboxIcon::MagicType,
                    ECHART_BUTTON_MAGIC_TYPE,
                    on_magic,
                ));
            }
            if tb.get_data_view() {
                let on_dv = move |_: &Event| {
                    let _: bool = {
                        if let Some(mut updated_value) = state_sig.try_get_untracked() {
                            {
                                let state_val: &mut EuvChartState = &mut updated_value;
                                let _: bool = state_val.toggle_data_view();
                            }
                            state_sig.set(updated_value)
                        } else {
                            false
                        }
                    };
                };
                toolbox_nodes.push(build_toolbox_icon_button(
                    base_tokens,
                    ChartToolboxIcon::DataView,
                    ECHART_BUTTON_DATA_VIEW,
                    on_dv,
                ));
            }
            if tb.get_fullscreen() {
                let on_fs = move |_: &Event| {
                    let _: bool = fs_open.set_if_changed(true);
                };
                toolbox_nodes.push(
                    EuvFullscreenButton::enter(base_tokens)
                        .a11y_label(ECHART_BUTTON_FULLSCREEN)
                        .on_click(on_fs)
                        .mount(),
                );
            }
        }
        let fs_opt_rc: Rc<LazyChartOption> = Rc::clone(&static_opt_rc);
        let ctx_fs: Context = ctx.clone();
        let fs_opt_rev: Rc<Cell<u64>> = Rc::clone(&opt_rev);
        let fs_click_cb: Option<EuvChartHitCallback> = on_point_click.clone();
        let fs_legend_cb: Option<EuvChartLegendCallback> = on_legend_change.clone();
        let fs_zoom_cb: Option<Rc<dyn Fn(f32, f32)>> = on_zoom_change.clone();
        let build_fs_panel = move || -> NodeId {
            let mut local_fs_ctx: Context = ctx_fs.clone();
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let modal_header_surface: SurfaceColors = resolve_toolbar_header_surface(live_p);
            let cur_opt: EuvChartOption = match opt_sig_opt {
                Some(sig) => sig.get_untracked(),
                None => fs_opt_rc.resolve_clone(),
            };
            let modal_title: String = cur_opt
                .title_opt()
                .map(|blend_factor: &EuvChartTitle| blend_factor.get_text().clone())
                .filter(|text_value: &String| !text_value.is_empty())
                .unwrap_or_else(|| ECHART_DEFAULT_MODAL_TITLE.to_string());
            let modal_opt_rc: Rc<EuvChartOption> = Rc::new(cur_opt);
            let modal_opt_wire: Rc<LazyChartOption> = Rc::clone(&fs_opt_rc);
            let modal_min_sz: Size = compute_chart_min_content_size(&modal_opt_rc);
            let modal_render: Rc<RefCell<EuvChartRenderResult>> =
                Rc::new(RefCell::new(EuvChartRenderResult::default()));
            let modal_bounds: Rc<RefCell<Rect>> = Rc::new(RefCell::new(Rect::default()));
            let modal_drag: Rc<Cell<(ChartDragTarget, f32, f32, f32)>> =
                Rc::new(Cell::new((ChartDragTarget::None, 0.0, 0.0, 100.0)));
            let modal_hover_pos_sig: Signal<Option<Point>> = Signal::new(None);
            let modal_render_paint: Rc<RefCell<EuvChartRenderResult>> = Rc::clone(&modal_render);
            let modal_bounds_paint: Rc<RefCell<Rect>> = Rc::clone(&modal_bounds);
            let modal_rev_paint: Rc<Cell<u64>> = Rc::clone(&fs_opt_rev);
            let body_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let body_scroll_paint: Rc<Cell<NodeId>> = Rc::clone(&body_scroll_cell);
            let scene_modal_paint: SceneHandle = local_fs_ctx.get_scene().clone();
            let modal_cache: RefCell<Option<ChartPaintCache>> = RefCell::new(None);
            let paint_modal = move |bounds: Rect, draw_commands: &mut DisplayList| {
                let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                let cur_st: EuvChartState = state_sig.get_untracked();
                let hover_pos: Option<Point> = modal_hover_pos_sig.get_untracked();
                let cur_rev: u64 = modal_rev_paint.get();
                let sc_node: NodeId = body_scroll_paint.get();
                let scroll_info: Option<(Point, Size)> = if sc_node == NodeId::default() {
                    None
                } else {
                    scene_modal_paint.with_read(
                        |tree: &SceneTree| {
                            tree.get_node(sc_node).map(|target_node: &SceneNode| {
                                let lb: LayoutBox = target_node.get_layout_box();
                                let clip_bounds: Rect = lb.get_content_bounds();
                                (
                                    lb.get_scroll_offset(),
                                    Size::new(clip_bounds.get_width(), clip_bounds.get_height()),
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
                let scale_factor: f32 = draw_commands.get_scale_factor().max(0.5);
                let scale_bits: u32 = scale_factor.to_bits();
                let base_state: EuvChartState = if cur_st.hover_pos_opt().is_some() {
                    cur_st.without_hover()
                } else {
                    cur_st
                };
                if let Ok(guard) = modal_cache.try_borrow()
                    && let Some(cached) = guard.as_ref()
                    && cached.get_bounds() == bounds
                    && cached.get_visible_viewport() == vis_vp
                    && cached.get_tokens() == cur_tok
                    && cached.get_base_state() == &base_state
                    && cached.get_rev() == cur_rev
                    && cached.get_scale_bits() == scale_bits
                {
                    draw_commands.extend_commands(cached.get_base_commands().as_slice());
                    let matched: Vec<EuvChartDatumHit> = if hover_pos.is_some() {
                        let mut hover_state: EuvChartState = base_state;
                        hover_state.set_hover_pos(hover_pos);
                        match opt_sig_opt {
                            Some(sig) => {
                                let live_opt: EuvChartOption = sig.get_untracked();
                                render_echart_hover_overlay(
                                    &live_opt,
                                    &hover_state,
                                    cached.get_base_result(),
                                    vis_vp,
                                    cur_tok,
                                    draw_commands,
                                )
                            }
                            None => render_echart_hover_overlay(
                                modal_opt_rc.as_ref(),
                                &hover_state,
                                cached.get_base_result(),
                                vis_vp,
                                cur_tok,
                                draw_commands,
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
                scratch.reset(draw_commands.get_viewport(), scale_factor);
                let base_res: EuvChartRenderResult = render_echart_in_viewport(
                    &modal_canvas_opt,
                    &base_state,
                    bounds,
                    vis_vp,
                    cur_tok,
                    &mut scratch,
                );
                let base_cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
                draw_commands.extend_commands(base_cmds.as_slice());
                let matched: Vec<EuvChartDatumHit> = if hover_pos.is_some() {
                    let mut hover_state: EuvChartState = base_state.clone();
                    hover_state.set_hover_pos(hover_pos);
                    render_echart_hover_overlay(
                        &modal_canvas_opt,
                        &hover_state,
                        &base_res,
                        vis_vp,
                        cur_tok,
                        draw_commands,
                    )
                } else {
                    Vec::new()
                };
                let mut full_res: EuvChartRenderResult = base_res.clone();
                if !matched.is_empty() {
                    full_res.set_active_tooltip_hits(matched);
                }
                if let Ok(mut r_guard) = modal_render_paint.try_borrow_mut() {
                    *r_guard = full_res;
                }
                if let Ok(mut guard) = modal_cache.try_borrow_mut() {
                    *guard = Some(ChartPaintCache {
                        bounds,
                        visible_viewport: vis_vp,
                        tokens: cur_tok,
                        base_state,
                        rev: cur_rev,
                        scale_bits,
                        base_commands: base_cmds,
                        base_result: base_res,
                    });
                }
            };
            let on_close_fs = move |_: &Event| {
                let _: bool = fs_open.set_if_changed(false);
            };
            let close_fs_btn: NodeId = EuvFullscreenButton::exit(base_tokens)
                .a11y_label(ECHART_BUTTON_CLOSE)
                .on_click(on_close_fs)
                .mount();
            let zoom_sig: Signal<f32> = Signal::new(1.0);
            let on_zoom_out = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = zoom_sig.try_get_untracked() {
                        {
                            let pos_z: &mut f32 = &mut updated_value;
                            *pos_z =
                                (*pos_z - ECHART_ZOOM_STEP).clamp(ECHART_ZOOM_MIN, ECHART_ZOOM_MAX);
                        }
                        zoom_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let on_zoom_in = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = zoom_sig.try_get_untracked() {
                        {
                            let coord_z: &mut f32 = &mut updated_value;
                            *coord_z = (*coord_z + ECHART_ZOOM_STEP)
                                .clamp(ECHART_ZOOM_MIN, ECHART_ZOOM_MAX);
                        }
                        zoom_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let body_scroll_reset: Rc<Cell<NodeId>> = Rc::clone(&body_scroll_cell);
            let scene_reset: WeakSceneHandle = local_fs_ctx.get_scene().downgrade();
            let on_zoom_reset = move |_: &Event| {
                let _: bool = zoom_sig.set_if_changed(1.0);
                let node_id: NodeId = body_scroll_reset.get();
                scene_reset.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(node_id, Point::default());
                    },
                    (),
                );
            };
            let safe_sig: Signal<SafeAreaInsets> = local_fs_ctx.get_safe_area();
            let vp_sig: Signal<Size> = local_fs_ctx.get_viewport_size();
            let init_safe: SafeAreaInsets = safe_sig.get_untracked();
            let init_vp: Size = vp_sig.get_untracked();
            let init_fs: FullscreenSafeLayout = resolve_fullscreen_safe_layout(init_vp, init_safe);
            let init_body: Edges = init_fs.get_body_padding();
            let init_head: Edges = init_fs.get_header_padding();
            let modal_base_min_w: f32 = ECHART_MODAL_MIN_WIDTH.max(modal_min_sz.get_width());
            let modal_base_min_h: f32 = ECHART_MODAL_MIN_HEIGHT.max(modal_min_sz.get_height());
            let aspect_ratio: f32 = if modal_base_min_w > 1.0 && modal_base_min_h > 1.0 {
                (modal_base_min_h / modal_base_min_w).clamp(0.5625, 0.85)
            } else {
                0.5625
            };
            let init_avail_w: f32 =
                (init_vp.get_width() - init_body.get_left() - init_body.get_right())
                    .max(modal_base_min_w);
            let init_canvas_w: f32 = init_avail_w;
            let init_canvas_h: f32 = (init_canvas_w * aspect_ratio).max(modal_base_min_h);
            let mut modal_scroll_st: Style = Style::default();
            modal_scroll_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column)
                .set_align_items(AlignItems::Start);
            let (zoom_out_btn, _): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    ECHART_ZOOM_MINUS,
                    ECHART_BUTTON_ZOOM_OUT,
                    (false, true),
                    on_zoom_out,
                );
            let (zoom_reset_btn, zoom_reset_txt): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    ECHART_ZOOM_INIT_LABEL,
                    ECHART_BUTTON_ZOOM_RESET,
                    (true, false),
                    on_zoom_reset,
                );
            let (zoom_in_btn, _): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    ECHART_ZOOM_PLUS,
                    ECHART_BUTTON_ZOOM_IN,
                    (false, true),
                    on_zoom_in,
                );
            let mut top_bar_node: NodeId = NodeId::default();
            let mut body_host_node: NodeId = NodeId::default();
            let mut modal_canvas: NodeId = NodeId::default();
            let column_tertiary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Space::Padding(Edges::all(0.0))
                Space::Margin(Edges::all(0.0))
                Paint::Background(live_p.get_card())
                Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
                Paint::Radius(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Interact::StopEvent(Toggle::On)
            };
            let row_tertiary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
                Space::Padding(init_head)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(modal_header_surface.get_bg())
            };
            let text_tertiary_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::Size(Length::Number(13.5))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(modal_header_surface.get_fg())
            };
            let row_quaternary_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let view_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Paint::Background(live_p.get_border())
            };
            let scroll_secondary_style: Style = style! {
                modal_scroll_st
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Height::Min(Length::Number(0.0))
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::new(
                    SPACE_XS,
                    init_body.get_right(),
                    init_body.get_bottom(),
                    init_body.get_left()
                ))
                Interact::StopScroll(Toggle::On)
            };
            let canvas_tertiary_style: Style = style! {
                Width::Size(Length::Number(init_canvas_w))
                Height::Size(Length::Number(init_canvas_h))
                Flex::Shrink(FlexFactor::None)
                Interact::Cursor(if has_data_zoom { CursorIcon::Pointer } else { CursorIcon::Grab })
            };
            let panel: NodeId = view! {
                column {
                    style: column_tertiary_style
                    row {
                        node_ref: top_bar_node
                        style: row_tertiary_style
                        text {
                            style: text_tertiary_style
                            { modal_title }
                        }
                        row {
                            style: row_quaternary_style
                            { zoom_out_btn }
                            { zoom_reset_btn }
                            { zoom_in_btn }
                            { close_fs_btn }
                        }
                    }
                    view {
                        style: view_style
                    }
                    scroll {
                        node_ref: body_host_node
                        style: scroll_secondary_style
                        canvas {
                            node_ref: modal_canvas
                            caching: CanvasCaching::RetainedStatic
                            style: canvas_tertiary_style
                            painter: paint_modal
                        }
                    }
                }
            };
            body_scroll_cell.set(body_host_node);
            let scene_modal_scroll: WeakSceneHandle = local_fs_ctx.get_scene().downgrade();
            local_fs_ctx.on_scroll(body_host_node, move |_: &Event| {
                scene_modal_scroll.mark_dirty(modal_canvas, DIRTY_PAINT);
            });
            if interactive {
                let mut modal_wiring: ChartPointerWiring = ChartPointerWiring::new(
                    modal_canvas,
                    state_sig,
                    modal_hover_pos_sig,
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
            let handle_modal_theme: SceneHandle = handle_safe.clone();
            let app_state_fs: Signal<AppState> = local_fs_ctx.get_app_state();
            let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    if app_state_fs.get() != AppState::Active {
                        modal_drag.set((ChartDragTarget::None, 0.0, 0.0, 100.0));
                    }
                });
                let mounted_modal_st: Cell<bool> = Cell::new(false);
                let _: Effect = Effect::new(move || {
                    let _: EuvChartState = state_sig.get();
                    if !mounted_modal_st.replace(true) {
                        return;
                    }
                    handle_modal_st.mark_dirty(modal_canvas, DIRTY_PAINT);
                });
                let prev_modal_theme: Cell<ThemeKey> = Cell::new(live_tok.key());
                let _: Effect = Effect::new(move || {
                    let next_theme_key: ThemeKey = use_live_tokens(base_tokens).key();
                    if prev_modal_theme.replace(next_theme_key) == next_theme_key {
                        return;
                    }
                    handle_modal_theme.mark_dirty(modal_canvas, DIRTY_PAINT);
                });
                if let Some(sig) = opt_sig_opt {
                    let handle_modal_opt: SceneHandle = handle_safe.clone();
                    let mounted_modal_opt: Cell<bool> = Cell::new(false);
                    let _: Effect = Effect::new(move || {
                        let _: EuvChartOption = sig.get();
                        if !mounted_modal_opt.replace(true) {
                            return;
                        }
                        handle_modal_opt.mark_dirty(modal_canvas, DIRTY_PAINT);
                    });
                }
                Effect::new(move || {
                    let safe: SafeAreaInsets = safe_sig.get();
                    let box_size: Size = vp_sig.get();
                    let depth_z: f32 = zoom_sig.get();
                    if !fs_open.get_untracked() {
                        return;
                    }
                    let fs_lay: FullscreenSafeLayout =
                        resolve_fullscreen_safe_layout(box_size, safe);
                    let fs_head: Edges = fs_lay.get_header_padding();
                    let fs_body: Edges = fs_lay.get_body_padding();
                    let avail_w: f32 =
                        (box_size.get_width() - fs_body.get_left() - fs_body.get_right())
                            .max(modal_base_min_w);
                    let base_h: f32 = (avail_w * aspect_ratio).max(modal_base_min_h);
                    let next_w: f32 = avail_w * depth_z;
                    let next_h: f32 = base_h * depth_z;
                    let pct_label: String = format!("{}%", (depth_z * 100.0).round() as u32);
                    handle_safe.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            if let Some(item_count) = tree.get_node_mut(top_bar_node) {
                                item_count
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_padding(fs_head);
                                tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(body_host_node) {
                                node_entry.get_mut_style().get_mut_layout().set_padding(
                                    Edges::new(
                                        SPACE_XS,
                                        fs_body.get_right(),
                                        fs_body.get_bottom(),
                                        fs_body.get_left(),
                                    ),
                                );
                                tree.mark_dirty(body_host_node, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(normal_vec) = tree.get_node_mut(modal_canvas) {
                                let lay: &mut LayoutStyle =
                                    normal_vec.get_mut_style().get_mut_layout();
                                lay.set_width(Length::Number(next_w))
                                    .set_height(Length::Number(next_h));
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
            Width::Size(width)
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::One)
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(outer_overrides);
        let inline_header_surface: SurfaceColors = resolve_toolbar_header_surface(palette);
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Display(if has_header { Display::Flex } else { Display::None })
            Flex::JustifyContent(init_header_justify)
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(Edges::new(SPACE_SM + 2.0, SPACE_MD, SPACE_XS + 2.0, SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(inline_header_surface.get_bg())
            Layout::Overflow(Overflow::Hidden)
        }
        .with_overrides(header_ov);
        let column_style: Style = style! {
            Layout::Display(if init_has_title { Display::Flex } else { Display::None })
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Padding(Edges::symmetric(1.0, 0.0))
            Flex::JustifyContent(JustifyContent::Center)
            Space::Gap(Length::Number(2.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let text_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Layout::Display(init_title_vis)
            Text::Size(Length::Number(13.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(palette.get_foreground())
            Text::Align(init_title_align)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(title_ov);
        let text_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Layout::Display(init_subtext_vis)
            Text::Size(Length::Number(11.0))
            Text::Color(palette.get_muted_foreground())
            Text::Align(init_title_align)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(subtitle_ov);
        let row_secondary_style: Style = style! {
            Layout::Display(if show_toolbox { Display::Flex } else { Display::None })
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(toolbar_ov);
        let scroll_style: Style = style! {
            inline_scroll_st
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Height::Size(height)
            Layout::Overflow(Overflow::Scroll)
        }
        .with_overrides(content_ov);
        let effective_canvas_min_h: f32 = match height {
            Length::Number(explicit_h) if min_content_sz.get_height() <= 240.0 => {
                min_content_sz.get_height().min(explicit_h.max(120.0))
            }
            _ => min_content_sz.get_height(),
        };
        let canvas_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(min_content_sz.get_width()))
            Height::Size(height)
            Height::Min(Length::Number(effective_canvas_min_h))
            Flex::Shrink(FlexFactor::None)
            Interact::Cursor(if interactive { CursorIcon::Pointer } else { CursorIcon::Default })
        };
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(Display::None)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(0.0))
            Space::Margin(Edges::all(0.0))
            Flex::JustifyContent(JustifyContent::Start)
            Flex::AlignItems(AlignItems::Stretch)
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
            Paint::Radius(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
        }
        .with_overrides(overlay_ov);
        let root: NodeId = view! {
            column {
                style: outer_style
                row {
                    node_ref: header_row
                    style: row_style
                    column {
                        node_ref: title_col
                        style: column_style
                        text {
                            node_ref: title_txt_node
                            style: text_style
                            { init_title_text }
                        }
                        text {
                            node_ref: subtext_txt_node
                            style: text_secondary_style
                            { init_subtext }
                        }
                    }
                    row {
                        node_ref: toolbox_row
                        style: row_secondary_style
                    }
                }
                scroll {
                    node_ref: chart_scroll
                    style: scroll_style
                    canvas {
                        node_ref: chart_canvas
                        caching: CanvasCaching::RetainedStatic
                        style: canvas_style
                        painter: paint_inline
                    }
                }
                column {
                    style: column_secondary_style
                    bind_children: build_data_view
                }
                portal {
                    node_ref: fs_portal
                    style: portal_style
                }
            }
        };
        inline_scroll_cell.set(chart_scroll);
        inline_canvas_cell.set(chart_canvas);
        let scene_inline_scroll: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_scroll(chart_scroll, move |_: &Event| {
            scene_inline_scroll.mark_dirty(chart_canvas, DIRTY_PAINT);
        });
        if has_data_zoom {
            let portal_zoom_cb: Option<Rc<dyn Fn(f32, f32)>> = on_zoom_change.clone();
            let portal_scene: WeakSceneHandle = ctx.get_scene().downgrade();
            ctx.on_scroll(fs_portal, move |ui_event: &Event| {
                if !fs_open.get_untracked() {
                    return;
                }
                let EventKind::Scroll(delta) = ui_event.get_kind() else {
                    return;
                };
                if delta.get_x().abs() <= delta.get_y().abs() || delta.get_x().abs() < 1e-4 {
                    return;
                }
                let vp_w: f32 = portal_scene.with_read(
                    |tree: &SceneTree| {
                        tree.node_screen_bounds(fs_portal)
                            .map(|region_bounds: Rect| region_bounds.get_width())
                            .filter(|span_width: &f32| *span_width > 32.0)
                            .unwrap_or(480.0)
                    },
                    480.0,
                );
                let mut out_range: Option<(f32, f32)> = None;
                let _: bool = {
                    if let Some(mut updated_value) = state_sig.try_get_untracked() {
                        {
                            let node_style_primary: &mut EuvChartState = &mut updated_value;
                            let span: f32 = node_style_primary.get_zoom_end_pct()
                                - node_style_primary.get_zoom_start_pct();
                            if span < 99.9 {
                                let delta_pct: f32 = (delta.get_x() / vp_w) * span;
                                if node_style_primary.pan_by_pct(delta_pct) {
                                    out_range = Some((
                                        node_style_primary.get_zoom_start_pct(),
                                        node_style_primary.get_zoom_end_pct(),
                                    ));
                                }
                            }
                        }
                        state_sig.set(updated_value)
                    } else {
                        false
                    }
                };
                if let Some((lo, hi)) = out_range
                    && let Some(handler_cb) = portal_zoom_cb.as_ref()
                {
                    handler_cb(lo, hi);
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
                hover_pos_sig,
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
            ReactiveRuntime::on_cleanup(move || {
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
            let mounted_st_effect: Cell<bool> = Cell::new(false);
            let _: Effect = Effect::new(move || {
                let st_now: EuvChartState = state_sig.get();
                let dv_open: bool = st_now.get_data_view_open();
                if !mounted_st_effect.replace(true) {
                    prev_dv_open.set(dv_open);
                    return;
                }
                if prev_dv_open.replace(dv_open) != dv_open {
                    let next_disp: Display = if dv_open {
                        Display::None
                    } else {
                        Display::Flex
                    };
                    scene_st.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(total_len) = tree.get_node_mut(chart_scroll) {
                                total_len
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(next_disp);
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
                let next_header_surface: SurfaceColors = resolve_toolbar_header_surface(live_p);
                scene_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(header_node) = tree.get_node_mut(header_row) {
                            let _: &mut PaintStyle = header_node
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_header_surface.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(
                                header_node.get_mut_style().get_mut_paint(),
                                header_ov,
                            );
                            tree.mark_dirty(header_row, DIRTY_PAINT);
                        }
                        if let Some(item_count_primary) = tree.get_node_mut(title_txt_node) {
                            item_count_primary
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_header_surface.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                item_count_primary.get_mut_style().get_mut_text(),
                                title_ov,
                            );
                            tree.mark_dirty(title_txt_node, DIRTY_PAINT);
                        }
                        if let Some(item_count_secondary) = tree.get_node_mut(subtext_txt_node) {
                            item_count_secondary
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(live_p.get_muted_foreground());
                            EuvPartStyles::reapply_text_overrides(
                                item_count_secondary.get_mut_style().get_mut_text(),
                                subtitle_ov,
                            );
                            tree.mark_dirty(subtext_txt_node, DIRTY_PAINT);
                        }
                        tree.mark_dirty(chart_canvas, DIRTY_PAINT);
                    },
                    (),
                );
            });
            let scene_inline_zoom: SceneHandle = scene_dirty.clone();
            let base_min_zoom: Rc<Cell<Size>> = Rc::clone(&inline_base_min);
            let mounted_inline_zoom: Cell<bool> = Cell::new(false);
            let _: Effect = Effect::new(move || {
                let cur_z: f32 = inline_zoom_sig.get();
                if !mounted_inline_zoom.replace(true) {
                    return;
                }
                let pct_label: String = format!("{}%", (cur_z * 100.0).round() as u32);
                let cur_min: Size = base_min_zoom.get();
                scene_inline_zoom.with_write(
                    |tree: &mut SceneTree| {
                        apply_inline_chart_canvas_size_in_tree(
                            tree,
                            chart_canvas,
                            chart_scroll,
                            cur_min,
                            height,
                            cur_z,
                        );
                        if let Some(txt_id) = inline_zoom_reset_txt_opt {
                            tree.set_text(txt_id, pct_label);
                        }
                    },
                    (),
                );
            });
            if let Some(sig) = opt_sig_opt {
                let scene_opt: SceneHandle = scene_dirty.clone();
                let base_min_opt: Rc<Cell<Size>> = Rc::clone(&inline_base_min);
                let mounted_opt_effect: Cell<bool> = Cell::new(false);
                let _: Effect = Effect::new(move || {
                    let cur_opt: EuvChartOption = sig.get();
                    if !mounted_opt_effect.replace(true) {
                        return;
                    }
                    let next_min: Size = compute_chart_min_content_size(&cur_opt);
                    base_min_opt.set(next_min);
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
                            if let Some(item_count_next) = tree.get_node_mut(header_row) {
                                let lay: &mut LayoutStyle =
                                    item_count_next.get_mut_style().get_mut_layout();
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
                            if let Some(item_count_alt) = tree.get_node_mut(title_col) {
                                item_count_alt.get_mut_style().get_mut_layout().set_display(
                                    if next_has_title {
                                        Display::Flex
                                    } else {
                                        Display::None
                                    },
                                );
                                tree.mark_dirty(title_col, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(item_count_inner) = tree.get_node_mut(title_txt_node) {
                                let computed_style_primary: &mut Style =
                                    item_count_inner.get_mut_style();
                                computed_style_primary.get_mut_layout().set_display(
                                    if next_title.is_empty() {
                                        Display::None
                                    } else {
                                        Display::Flex
                                    },
                                );
                                computed_style_primary.get_mut_text().set_align(next_align);
                            }
                            tree.set_text(title_txt_node, next_title);
                            if let Some(item_count_local) = tree.get_node_mut(subtext_txt_node) {
                                let computed_style_secondary: &mut Style =
                                    item_count_local.get_mut_style();
                                computed_style_secondary.get_mut_layout().set_display(
                                    if next_sub.is_empty() {
                                        Display::None
                                    } else {
                                        Display::Flex
                                    },
                                );
                                computed_style_secondary
                                    .get_mut_text()
                                    .set_align(next_align);
                            }
                            tree.set_text(subtext_txt_node, next_sub);
                            apply_inline_chart_canvas_size_in_tree(
                                tree,
                                chart_canvas,
                                chart_scroll,
                                next_min,
                                height,
                                inline_zoom_sig.get_untracked(),
                            );
                        },
                        (),
                    );
                });
            }
            let vp_sig: Signal<Size> = ctx_build.get_viewport_size();
            let scene_vp: SceneHandle = scene_fs.clone();
            let _: Effect = Effect::new(move || {
                let viewport_size: Size = vp_sig.get();
                if !fs_open.get() {
                    return;
                }
                let vw: f32 = viewport_size.get_width().max(1.0);
                let vh: f32 = viewport_size.get_height().max(1.0);
                scene_vp.with_write(
                    |scene_tree: &mut SceneTree| {
                        if let Some(item_count_slot) = scene_tree.get_node_mut(fs_portal) {
                            item_count_slot
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(vw))
                                .set_height(Length::Number(vh));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            scene_tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                            Context::notify_frame_needed();
                        }
                    },
                    (),
                );
            });
            let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let global_fs_sig: Signal<bool> = EuvFullscreenContext::use_active();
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
                    if let Some(zoom_grp) = inline_zoom_group_opt {
                        scene_fs.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(gn) = tree.get_node_mut(zoom_grp) {
                                    let _: &mut LayoutStyle = gn
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_display(Display::None);
                                    tree.mark_dirty(zoom_grp, DIRTY_LAYOUT | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                    in_enter_guard.set(true);
                    saw_global_reset.set(false);
                    saw_ctx_reset.set(false);
                    let live_bg: Color =
                        live_tokens_untracked(base_tokens).get_palette().get_card();
                    let vp_now: Size = vp_sig.get_untracked();
                    let vw: f32 = vp_now.get_width().max(1.0);
                    let vh: f32 = vp_now.get_height().max(1.0);
                    let panel: NodeId = Context::with(ctx_build.clone(), &build_fs_panel);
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
                                if let Some(item_count_2) = tree.get_node_mut(fs_portal) {
                                    let computed_style_next: &mut Style =
                                        item_count_2.get_mut_style();
                                    computed_style_next
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Number(vw))
                                        .set_height(Length::Number(vh));
                                    computed_style_next
                                        .get_mut_paint()
                                        .set_background(Some(live_bg))
                                        .set_pointer_events(PointerEvents::Auto);
                                    EuvPartStyles::reapply_paint_overrides(
                                        computed_style_next.get_mut_paint(),
                                        overlay_ov,
                                    );
                                }
                                animate_fullscreen_portal_enter(tree, fs_portal);
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                Context::notify_frame_needed();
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
                    Context::notify_frame_needed();
                } else {
                    if let Some(zoom_grp) = inline_zoom_group_opt {
                        scene_fs.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(gn) = tree.get_node_mut(zoom_grp) {
                                    let _: &mut LayoutStyle = gn
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_display(Display::Flex);
                                    tree.mark_dirty(zoom_grp, DIRTY_LAYOUT | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                    in_enter_guard.set(false);
                    if fs_acquired.replace(false) {
                        exit_fullscreen();
                    }
                    animate_fullscreen_portal_exit(&ctx_build, fs_portal, true);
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

/// Static associated API wrappers on `EuvEChart`.
impl EuvEChart {
    /// Renders a crisp, optically centered 24x24 normalized vector icon for `EuvEChart` toolbox buttons with safe `[3.5..20.5]` inset margins.
    ///
    /// # Arguments
    ///
    /// - `ChartToolboxIcon` - Semantic toolbox icon variant.
    /// - `Rect` - Target logical canvas bounding box.
    /// - `&mut DisplayList` - Destination draw command list.
    /// - `Color` - Foreground stroke and bar fill color.
    pub fn draw_toolbox_icon(
        icon: ChartToolboxIcon,
        bounds: Rect,
        display_list: &mut DisplayList,
        color: Color,
    ) {
        draw_chart_toolbox_icon(icon, bounds, display_list, color)
    }

    /// Returns the cumulative number of `EuvEChart` DataView subtree builds on the current thread.
    ///
    /// # Returns
    ///
    /// - `u64` - Total DataView build count observed since thread start.
    #[must_use]
    pub fn data_view_build_count() -> u64 {
        euv_chart_data_view_build_count()
    }

    /// Returns the cumulative number of lazy `EuvEChart` `option_loader` materializations on the current thread.
    ///
    /// # Returns
    ///
    /// - `u64` - Total lazy option materializations observed since thread start.
    #[must_use]
    pub fn lazy_materialize_count() -> u64 {
        euv_chart_lazy_materialize_count()
    }

    /// Returns the cumulative number of `EuvEChart` base paint-cache tessellations on the current thread.
    ///
    /// # Returns
    ///
    /// - `u64` - Total chart base paint builds observed since thread start.
    #[must_use]
    pub fn paint_build_count() -> u64 {
        euv_chart_paint_build_count()
    }
}
