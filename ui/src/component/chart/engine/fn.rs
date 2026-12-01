use super::*;

/// Renders a complete declarative `EuvChartOption` and interactive `EuvChartState` into `dl` inside `bounds`.
///
/// # Arguments
///
/// - `&EuvChartOption` - Declarative Apache ECharts option document.
/// - `&EuvChartState` - Active interactive runtime state.
/// - `Rect` - Target logical canvas bounds.
/// - `ThemeTokens` - Active UI theme tokens.
/// - `&mut DisplayList` - Destination vector draw command buffer.
///
/// # Returns
///
/// - `EuvChartRenderResult` - Resolved plot geometry, axis scales, datum hits, legend boxes, and slider hit rects.
#[must_use]
pub fn render_echart_to_display_list(
    option: &EuvChartOption,
    state: &EuvChartState,
    bounds: Rect,
    tokens: ThemeTokens,
    dl: &mut DisplayList,
) -> EuvChartRenderResult {
    render_echart_in_viewport(option, state, bounds, bounds, tokens, dl)
}

/// Renders a complete declarative `EuvChartOption` inside `bounds` while pinning chrome (title, legend, Y-axis strips, DataZoom slider, and floating tooltip) to `visible_viewport`.
///
/// # Arguments
///
/// - `&EuvChartOption` - Declarative Apache ECharts option document.
/// - `&EuvChartState` - Active interactive runtime state.
/// - `Rect` - Full logical canvas bounds (may exceed `visible_viewport` when scrolled).
/// - `Rect` - Currently visible scroll viewport in canvas coordinates.
/// - `ThemeTokens` - Active UI theme tokens.
/// - `&mut DisplayList` - Destination vector draw command buffer.
///
/// # Returns
///
/// - `EuvChartRenderResult` - Resolved plot geometry, axis scales, datum hits, legend boxes, and slider hit rects.
#[must_use]
pub fn render_echart_in_viewport(
    option: &EuvChartOption,
    state: &EuvChartState,
    bounds: Rect,
    visible_viewport: Rect,
    tokens: ThemeTokens,
    dl: &mut DisplayList,
) -> EuvChartRenderResult {
    let mut result: EuvChartRenderResult = EuvChartRenderResult::default();
    if bounds.get_width() < 16.0 || bounds.get_height() < 16.0 {
        return result;
    }
    let vis_x: f32 = visible_viewport
        .get_x()
        .clamp(bounds.get_x(), bounds.right());
    let vis_y: f32 = visible_viewport
        .get_y()
        .clamp(bounds.get_y(), bounds.bottom());
    let vis_w: f32 = visible_viewport
        .get_width()
        .min(bounds.right() - vis_x)
        .max(16.0)
        .min(bounds.get_width());
    let vis_h: f32 = visible_viewport
        .get_height()
        .min(bounds.bottom() - vis_y)
        .max(16.0)
        .min(bounds.get_height());
    let vis: Rect = Rect::new(vis_x, vis_y, vis_w, vis_h);
    let p: ThemePalette = tokens.get_palette();
    let bg: Color = option.background_opt().unwrap_or_else(|| p.get_card());
    dl.push(DrawCommand::FillRoundedRect {
        rect: bounds,
        color: bg,
        radius: CornerRadius::all(0.0),
        border: Border::default(),
    });
    let palette: Vec<Color> = option.resolved_palette(tokens);
    let effective_series: Vec<EuvChartSeries> =
        apply_magic_type(option.get_series(), state.get_magic_type());
    let visible: Vec<bool> = effective_series
        .iter()
        .map(|s: &EuvChartSeries| state.is_series_visible(s.get_name().as_str()))
        .collect();
    let mut content: Rect = Rect::new(
        bounds.get_x() + ENGINE_CANVAS_PAD,
        bounds.get_y() + ENGINE_CANVAS_PAD,
        (bounds.get_width() - ENGINE_CANVAS_PAD * 2.0).max(20.0),
        (bounds.get_height() - ENGINE_CANVAS_PAD * 2.0).max(20.0),
    );
    let chrome_x: f32 = vis.get_x() + ENGINE_CANVAS_PAD;
    let chrome_w: f32 = (vis.get_width() - ENGINE_CANVAS_PAD * 2.0).max(20.0);
    let mut title_draw_rect: Option<(Rect, f32, bool)> = None;
    if let Some(title) = option.title_opt()
        && (!title.get_text().is_empty() || !title.get_subtext().is_empty())
    {
        let title_w: f32 = if option.toolbox_opt().is_some_and(EuvChartToolbox::get_show)
            && title.get_align() != EuvChartAlign::Right
        {
            (chrome_w - 96.0).max(80.0)
        } else {
            chrome_w
        };
        let has_sub: bool = !title.get_subtext().is_empty();
        let used_h: f32 = if has_sub { 33.0 } else { 19.0 };
        title_draw_rect = Some((
            Rect::new(chrome_x, content.get_y(), title_w, used_h),
            used_h,
            has_sub,
        ));
        content = Rect::new(
            content.get_x(),
            content.get_y() + used_h,
            content.get_width(),
            (content.get_height() - used_h).max(20.0),
        );
    }
    let mut deferred_legend: Option<(Rect, &EuvChartLegend)> = None;
    if let Some(legend) = option.legend_opt()
        && legend.get_show()
    {
        let leg_probe: Rect = Rect::new(chrome_x, content.get_y(), chrome_w, content.get_height());
        let (reserved_rect, next_content): (Rect, Rect) = reserve_legend_rect(
            content,
            leg_probe,
            legend,
            (&effective_series, &visible),
            &palette,
        );
        deferred_legend = Some((reserved_rect, legend));
        content = next_content;
    }
    let has_slider: bool = option
        .get_data_zoom()
        .iter()
        .any(|dz: &EuvChartDataZoom| dz.get_kind() == EuvChartDataZoomKind::Slider);
    let slider_area: Option<Rect> = if has_slider && content.get_height() > 96.0 {
        let sh: f32 = ENGINE_SLIDER_HEIGHT;
        let slider_x: f32 = (vis.get_x() + ENGINE_CANVAS_PAD + 8.0).clamp(
            content.get_x(),
            (content.right() - 40.0).max(content.get_x()),
        );
        let slider_w: f32 = (vis.get_width() - (ENGINE_CANVAS_PAD + 8.0) * 2.0)
            .min(content.right() - slider_x)
            .max(40.0);
        let area: Rect = Rect::new(
            slider_x,
            content.get_y() + content.get_height() - sh,
            slider_w,
            sh,
        );
        content = Rect::new(
            content.get_x(),
            content.get_y(),
            content.get_width(),
            (content.get_height() - sh - ENGINE_SLIDER_TOP_GAP).max(20.0),
        );
        Some(area)
    } else {
        None
    };
    let (vm_min, vm_max): (f32, f32) = compute_visual_data_range(&effective_series, &visible);
    let visual_eval: Option<EuvChartVisualEvaluator> =
        if option.visual_map_opt().is_some() || needs_implicit_visual_map(&effective_series) {
            Some(build_visual_evaluator(
                option.visual_map_opt(),
                vm_min,
                vm_max,
                tokens,
            ))
        } else {
            None
        };
    if let Some(vm) = option.visual_map_opt()
        && vm.get_show()
        && let Some(eval) = visual_eval.as_ref()
    {
        let vm_area: Rect = Rect::new(chrome_x, content.get_y(), chrome_w, content.get_height());
        let next_vm: Rect = render_visual_map_chrome(dl, vm_area, vm, eval, tokens);
        content = Rect::new(
            content.get_x(),
            next_vm.get_y(),
            content.get_width(),
            next_vm.get_height(),
        );
    }
    let frame: ChartDrawFrame<'_> = ChartDrawFrame::new(
        tokens,
        palette.as_slice(),
        visual_eval.as_ref(),
        option.dataset_opt(),
        state.hover_pos_opt(),
        state.selected_pie_slice_opt(),
    );
    let mut plot_rect: Rect = content;
    let mut cartesian_rendered: bool = false;
    if let Some(geo) = option.geo_opt() {
        render_geo_system(
            dl,
            plot_rect,
            geo,
            &effective_series,
            &visible,
            &frame,
            result.get_mut_hits(),
        );
    } else if effective_series
        .iter()
        .any(|s: &EuvChartSeries| matches!(s.get_data(), EuvChartSeriesData::GeoMap(_)))
    {
        let default_geo: EuvChartGeo = EuvChartGeo::world();
        render_geo_system(
            dl,
            plot_rect,
            &default_geo,
            &effective_series,
            &visible,
            &frame,
            result.get_mut_hits(),
        );
    }
    if let Some(radar) = option.radar_opt() {
        render_radar_system(
            dl,
            plot_rect,
            radar,
            &effective_series,
            &visible,
            &frame,
            result.get_mut_hits(),
        );
    }
    if let Some(polar) = option.polar_opt() {
        render_polar_system(
            dl,
            plot_rect,
            polar,
            &effective_series,
            &visible,
            &frame,
            result.get_mut_hits(),
        );
    }
    if let Some(single) = option.single_axis_opt() {
        render_single_axis_system(
            dl,
            plot_rect,
            single,
            &effective_series,
            &visible,
            &frame,
            result.get_mut_hits(),
        );
    }
    if let Some(cal) = option.calendar_opt() {
        let eval_fallback: EuvChartVisualEvaluator = visual_eval
            .clone()
            .unwrap_or_else(|| build_visual_evaluator(None, vm_min, vm_max, tokens));
        for (s_i, s) in effective_series.iter().enumerate() {
            if !visible[s_i] {
                continue;
            }
            if let EuvChartSeriesData::Heatmap(hm) = s.get_data()
                && hm.get_coordinate_system() == EuvChartCoordinateSystem::Calendar
            {
                let meta: SeriesMeta<'_> = SeriesMeta::new(
                    s_i,
                    s.get_name().as_str(),
                    s.color_opt().unwrap_or(palette[s_i % palette.len().max(1)]),
                );
                render_calendar_heatmap(
                    dl,
                    plot_rect,
                    cal,
                    meta,
                    hm,
                    &eval_fallback,
                    result.get_mut_hits(),
                );
            }
        }
    }
    for (s_i, s) in effective_series.iter().enumerate() {
        if !visible[s_i] {
            continue;
        }
        let meta: SeriesMeta<'_> = SeriesMeta::new(
            s_i,
            s.get_name().as_str(),
            s.color_opt().unwrap_or(palette[s_i % palette.len().max(1)]),
        );
        match s.get_data() {
            EuvChartSeriesData::Pie(pie) => {
                render_pie_series(dl, plot_rect, meta, pie, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Gauge(g) => {
                render_gauge_series(dl, plot_rect, meta, g, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Sunburst(sun) => {
                render_sunburst_series(dl, plot_rect, meta, sun, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Funnel(fun) => {
                render_funnel_series(dl, plot_rect, meta, fun, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Treemap(tm) => {
                render_treemap_series(dl, plot_rect, meta, tm, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Sankey(sk) => {
                render_sankey_series(dl, plot_rect, meta, sk, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Graph(gr) => {
                render_graph_series(dl, plot_rect, meta, gr, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Tree(tr) => {
                render_tree_series(dl, plot_rect, meta, tr, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::Parallel(pr) => {
                render_parallel_series(dl, plot_rect, meta, pr, &frame, result.get_mut_hits());
            }
            EuvChartSeriesData::ThemeRiver(tr) => {
                render_themeriver_series(dl, plot_rect, meta, tr, &frame, result.get_mut_hits());
            }
            _ => {}
        }
    }
    if has_cartesian_series(&effective_series) {
        cartesian_rendered = true;
        let sub_in: SubplotRenderInput<'_> = SubplotRenderInput {
            option,
            state,
            series: &effective_series,
            visible: &visible,
            visible_viewport: vis,
            backing_bg: bg,
        };
        plot_rect = render_cartesian_subplots(dl, content, sub_in, &frame, &mut result);
    }
    result.set_plot_rect(plot_rect);
    if let Some((t_rect, _used_h, has_sub)) = title_draw_rect
        && let Some(title) = option.title_opt()
    {
        let align: TextAlign = match title.get_align() {
            EuvChartAlign::Left => TextAlign::Left,
            EuvChartAlign::Center => TextAlign::Center,
            EuvChartAlign::Right => TextAlign::Right,
        };
        draw_label(
            dl,
            Rect::new(t_rect.get_x(), t_rect.get_y(), t_rect.get_width(), 16.0),
            title.get_text().clone(),
            13.5,
            FontWeight::SemiBold,
            align,
            p.get_foreground(),
        );
        if has_sub {
            draw_label(
                dl,
                Rect::new(
                    t_rect.get_x(),
                    t_rect.get_y() + 17.0,
                    t_rect.get_width(),
                    13.0,
                ),
                title.get_subtext().clone(),
                10.5,
                FontWeight::Normal,
                align,
                p.get_muted_foreground(),
            );
        }
    }
    if let Some((leg_rect, legend)) = deferred_legend {
        let _: Rect = render_legend_chrome(
            dl,
            leg_rect,
            legend,
            (&effective_series, &visible),
            (&palette, tokens),
            result.get_mut_legend_hits(),
        );
    }
    if let Some(s_rect) = slider_area {
        let preview_vals: Vec<f32> =
            extract_primary_preview_values(&effective_series, &visible, option.dataset_opt());
        let slider_geom: EuvChartSliderRects =
            render_data_zoom_slider(dl, s_rect, state, &preview_vals, tokens);
        result.set_slider_rects(Some(slider_geom));
    }
    result.set_cartesian_rendered(cartesian_rendered);
    let matched: Vec<EuvChartDatumHit> =
        render_echart_hover_overlay(option, state, &result, vis, tokens, dl);
    if !matched.is_empty() {
        result.set_active_tooltip_hits(matched);
    }
    result
}

/// Appends only the lightweight interactive crosshair/axis-pointer and tooltip card onto `dl` above a cached base chart.
///
/// # Arguments
///
/// - `&EuvChartOption` - Declarative chart option.
/// - `&EuvChartState` - Active chart interaction state containing `hover_pos`.
/// - `&EuvChartRenderResult` - Cached base-layer render result with datum hit targets.
/// - `Rect` - Visible viewport rectangle in logical canvas coordinates.
/// - `ThemeTokens` - Active resolved UI theme tokens.
/// - `&mut DisplayList` - Target display list receiving the hover overlay commands.
///
/// # Returns
///
/// - `Vec<EuvChartDatumHit>` - Matched active tooltip datum hits (empty when no hover is active).
pub(crate) fn render_echart_hover_overlay(
    option: &EuvChartOption,
    state: &EuvChartState,
    base_res: &EuvChartRenderResult,
    vis: Rect,
    tokens: ThemeTokens,
    dl: &mut DisplayList,
) -> Vec<EuvChartDatumHit> {
    let Some(hover) = state.hover_pos_opt() else {
        return Vec::new();
    };
    let cartesian_rendered: bool = base_res.get_cartesian_rendered();
    let effective_tip: Option<EuvChartTooltip> = match option.tooltip_opt() {
        Some(tip) => {
            if tip.get_show() && tip.get_trigger() != EuvChartTooltipTrigger::None {
                Some(tip.clone())
            } else {
                None
            }
        }
        None => Some(if cartesian_rendered {
            EuvChartTooltip::axis(EuvChartAxisPointerType::Line)
        } else {
            EuvChartTooltip::item()
        }),
    };
    let Some(tip) = effective_tip.as_ref() else {
        return Vec::new();
    };
    let matched: Vec<EuvChartDatumHit> =
        hit_test_chart(base_res.get_hits(), hover, tip.get_trigger());
    if !matched.is_empty() {
        if cartesian_rendered {
            let ptr_clip: Rect = base_res.get_plot_rect().intersect(vis).unwrap_or(vis);
            if ptr_clip.get_width() > 0.5 && ptr_clip.get_height() > 0.5 {
                render_axis_pointer(
                    dl,
                    ptr_clip,
                    hover,
                    &matched,
                    tip.get_axis_pointer(),
                    tokens,
                );
            }
        }
        render_tooltip_card(dl, vis, hover, &matched, tokens);
    }
    matched
}

/// Applies the active toolbox `MagicType` transformation (`Line`, `Bar`, `Stack`) onto Cartesian line/bar series.
///
/// # Arguments
///
/// - `&[EuvChartSeries]` - Original authored series list.
/// - `EuvChartMagicType` - Active MagicType override.
///
/// # Returns
///
/// - `Vec<EuvChartSeries>` - Transformed series list ready for rendering.
#[must_use]
pub fn apply_magic_type(
    series: &[EuvChartSeries],
    magic: EuvChartMagicType,
) -> Vec<EuvChartSeries> {
    if magic == EuvChartMagicType::Default {
        return series.to_vec();
    }
    let mut out: Vec<EuvChartSeries> = Vec::with_capacity(series.len());
    for s in series.iter() {
        let mut next: EuvChartSeries = s.clone();
        match (magic, s.get_data()) {
            (EuvChartMagicType::Line, EuvChartSeriesData::Bar(b))
                if b.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let mut line: EuvChartLineSeries =
                    EuvChartLineSeries::from_nullable(b.get_values().clone())
                        .axes(b.get_x_axis_index(), b.get_y_axis_index());
                if let Some(enc) = b.encode_opt() {
                    line = line.encode(enc.clone());
                }
                next.set_data(EuvChartSeriesData::Line(line));
            }
            (EuvChartMagicType::Bar, EuvChartSeriesData::Line(l))
                if l.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
                    && l.get_xy_points().is_empty() =>
            {
                let mut bar: EuvChartBarSeries = EuvChartBarSeries::default();
                bar.set_values(l.get_values().clone());
                bar.set_x_axis_index(l.get_x_axis_index());
                bar.set_y_axis_index(l.get_y_axis_index());
                if let Some(enc) = l.encode_opt() {
                    bar = bar.encode(enc.clone());
                }
                next.set_data(EuvChartSeriesData::Bar(bar));
            }
            (EuvChartMagicType::Stack, EuvChartSeriesData::Line(l))
                if l.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let mut stacked: EuvChartLineSeries = l.clone();
                if stacked.stack_opt().is_none() {
                    stacked.set_stack(Some(ENGINE_MAGIC_STACK_KEY.to_string()));
                }
                if stacked.get_area_opacity() < 0.05 {
                    stacked.set_area_opacity(0.24);
                }
                next.set_data(EuvChartSeriesData::Line(stacked));
            }
            (EuvChartMagicType::Stack, EuvChartSeriesData::Bar(b))
                if b.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let mut stacked: EuvChartBarSeries = b.clone();
                if stacked.stack_opt().is_none() {
                    stacked.set_stack(Some(ENGINE_MAGIC_STACK_KEY.to_string()));
                }
                next.set_data(EuvChartSeriesData::Bar(stacked));
            }
            _ => {}
        }
        out.push(next);
    }
    out
}

/// Runs deterministic tooltip/click hit-testing against emitted `hits` under `Item` or `Axis` trigger semantics.
///
/// # Arguments
///
/// - `&[EuvChartDatumHit]` - Emitted chart datum hits.
/// - `Point` - Probe pointer coordinate in logical canvas space.
/// - `EuvChartTooltipTrigger` - Active trigger snapping mode.
///
/// # Returns
///
/// - `Vec<EuvChartDatumHit>` - Matched datum hits (single best for `Item`, full category column for `Axis`).
#[must_use]
pub fn hit_test_chart(
    hits: &[EuvChartDatumHit],
    pos: Point,
    trigger: EuvChartTooltipTrigger,
) -> Vec<EuvChartDatumHit> {
    if hits.is_empty() || trigger == EuvChartTooltipTrigger::None {
        return Vec::new();
    }
    match trigger {
        EuvChartTooltipTrigger::None => Vec::new(),
        EuvChartTooltipTrigger::Item => {
            let mut best: Option<(f32, &EuvChartDatumHit)> = None;
            for hit in hits.iter() {
                let inside: bool = hit.contains(pos);
                let dx: f32 = pos.get_x() - hit.get_anchor().get_x();
                let dy: f32 = pos.get_y() - hit.get_anchor().get_y();
                let dist_sq: f32 = dx * dx + dy * dy;
                let max_d: f32 = (hit.get_hit_radius() * 1.45).max(18.0);
                if inside || dist_sq <= max_d * max_d {
                    let score: f32 = if inside { dist_sq * 0.1 } else { dist_sq };
                    if best.is_none_or(|(b_score, _): (f32, &EuvChartDatumHit)| score < b_score) {
                        best = Some((score, hit));
                    }
                }
            }
            best.map(|(_, h): (f32, &EuvChartDatumHit)| vec![h.clone()])
                .unwrap_or_default()
        }
        EuvChartTooltipTrigger::Axis => {
            let mut best_dx: f32 = f32::INFINITY;
            let mut target_cat: Option<&str> = None;
            let mut target_idx: usize = 0;
            for hit in hits.iter() {
                let dx: f32 = (pos.get_x() - hit.get_anchor().get_x()).abs();
                if dx < best_dx {
                    best_dx = dx;
                    target_cat = Some(hit.get_category_label().as_str());
                    target_idx = hit.get_data_index();
                }
            }
            if best_dx > 64.0 {
                return Vec::new();
            }
            let Some(cat) = target_cat else {
                return Vec::new();
            };
            let mut column: Vec<EuvChartDatumHit> = Vec::new();
            for hit in hits.iter() {
                if hit.get_category_label().as_str() == cat
                    || (cat.is_empty() && hit.get_data_index() == target_idx)
                {
                    column.push(hit.clone());
                }
            }
            column
        }
    }
}

/// Extracts a human-readable tabular `EuvChartDataViewTable` for the toolbox `DataView` mode across all series types.
///
/// # Arguments
///
/// - `&EuvChartOption` - Declarative chart option.
/// - `&EuvChartState` - Active interactive state (honors series visibility and MagicType).
///
/// # Returns
///
/// - `EuvChartDataViewTable` - Structured headers and rows.
#[must_use]
pub fn extract_data_view_table(
    option: &EuvChartOption,
    state: &EuvChartState,
) -> EuvChartDataViewTable {
    if let Some(ds) = option.dataset_opt()
        && !ds.get_rows().is_empty()
    {
        let headers: Vec<String> = ds.get_dimensions().clone();
        let mut rows: Vec<Vec<String>> = Vec::with_capacity(ds.get_rows().len());
        for row in ds.get_rows().iter() {
            let cells: Vec<String> = row
                .iter()
                .map(|c: &EuvChartCell| match c {
                    EuvChartCell::Text(s) => s.clone(),
                    EuvChartCell::Number(v) => format_chart_number(*v, ""),
                    EuvChartCell::Null => "-".to_string(),
                })
                .collect();
            rows.push(cells);
        }
        return EuvChartDataViewTable { headers, rows };
    }
    let series: Vec<EuvChartSeries> = apply_magic_type(option.get_series(), state.get_magic_type());
    let mut headers: Vec<String> = vec![ENGINE_COL_CATEGORY.to_string()];
    let mut rows: Vec<Vec<String>> = Vec::new();
    let x_cats: Vec<String> = option
        .get_x_axes()
        .first()
        .map(|ax: &EuvChartAxis| ax.get_categories().clone())
        .unwrap_or_default();
    let mut cat_series_indices: Vec<usize> = Vec::new();
    for (i, s) in series.iter().enumerate() {
        if !state.is_series_visible(s.get_name().as_str()) {
            continue;
        }
        if matches!(
            s.get_data(),
            EuvChartSeriesData::Line(_)
                | EuvChartSeriesData::Bar(_)
                | EuvChartSeriesData::PictorialBar(_)
        ) {
            headers.push(s.get_name().clone());
            cat_series_indices.push(i);
        }
    }
    if !cat_series_indices.is_empty() {
        let mut max_len: usize = x_cats.len();
        for &si in cat_series_indices.iter() {
            let len: usize = match series[si].get_data() {
                EuvChartSeriesData::Line(l) => l.get_values().len().max(l.get_xy_points().len()),
                EuvChartSeriesData::Bar(b) => b.get_values().len(),
                EuvChartSeriesData::PictorialBar(p) => p.get_values().len(),
                _ => 0,
            };
            max_len = max_len.max(len);
        }
        for r_i in 0..max_len {
            let mut row: Vec<String> = Vec::with_capacity(headers.len());
            row.push(
                x_cats
                    .get(r_i)
                    .cloned()
                    .unwrap_or_else(|| format!("{}", r_i + 1)),
            );
            for &si in cat_series_indices.iter() {
                let cell: String = match series[si].get_data() {
                    EuvChartSeriesData::Line(l) => l
                        .get_values()
                        .get(r_i)
                        .and_then(|v: &Option<f32>| *v)
                        .or_else(|| l.get_xy_points().get(r_i).map(|p: &(f32, f32)| p.1))
                        .map(|v: f32| format_chart_number(v, ""))
                        .unwrap_or_else(|| "-".to_string()),
                    EuvChartSeriesData::Bar(b) => b
                        .get_values()
                        .get(r_i)
                        .and_then(|v: &Option<f32>| *v)
                        .map(|v: f32| format_chart_number(v, ""))
                        .unwrap_or_else(|| "-".to_string()),
                    EuvChartSeriesData::PictorialBar(p) => p
                        .get_values()
                        .get(r_i)
                        .map(|v: &f32| format_chart_number(*v, ""))
                        .unwrap_or_else(|| "-".to_string()),
                    _ => "-".to_string(),
                };
                row.push(cell);
            }
            rows.push(row);
        }
        return EuvChartDataViewTable { headers, rows };
    }
    headers = vec![
        ENGINE_COL_SERIES.to_string(),
        ENGINE_COL_CATEGORY.to_string(),
        ENGINE_COL_VALUE.to_string(),
    ];
    for s in series.iter() {
        if !state.is_series_visible(s.get_name().as_str()) {
            continue;
        }
        match s.get_data() {
            EuvChartSeriesData::Pie(pie) => {
                for sl in pie.get_slices().iter() {
                    rows.push(vec![
                        s.get_name().clone(),
                        sl.get_name().clone(),
                        format_chart_number(sl.get_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Funnel(fun) => {
                for st in fun.get_stages().iter() {
                    rows.push(vec![
                        s.get_name().clone(),
                        st.get_name().clone(),
                        format_chart_number(st.get_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Gauge(g) => {
                rows.push(vec![
                    s.get_name().clone(),
                    g.get_title().clone(),
                    format!("{}{}", format_chart_number(g.get_value(), ""), g.get_unit()),
                ]);
            }
            EuvChartSeriesData::GeoMap(gm) => {
                for d in gm.get_data().iter() {
                    rows.push(vec![
                        s.get_name().clone(),
                        d.get_region_name().clone(),
                        format_chart_number(d.get_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Candlestick(cs) => {
                for (i, c) in cs.get_candles().iter().enumerate() {
                    let lbl: String = x_cats
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| format!("{}", i + 1));
                    rows.push(vec![
                        s.get_name().clone(),
                        lbl,
                        format!(
                            "O:{} C:{} L:{} H:{}",
                            format_chart_number(c.get_open(), ""),
                            format_chart_number(c.get_close(), ""),
                            format_chart_number(c.get_low(), ""),
                            format_chart_number(c.get_high(), ""),
                        ),
                    ]);
                }
            }
            EuvChartSeriesData::Scatter(sc) | EuvChartSeriesData::EffectScatter(sc) => {
                for (i, pt) in sc.get_points().iter().enumerate() {
                    let lbl: String = if pt.get_label().is_empty() {
                        format!("#{}", i + 1)
                    } else {
                        pt.get_label().clone()
                    };
                    rows.push(vec![
                        s.get_name().clone(),
                        lbl,
                        format!(
                            "({}, {})",
                            format_chart_number(pt.get_x(), ""),
                            format_chart_number(pt.get_y(), "")
                        ),
                    ]);
                }
            }
            EuvChartSeriesData::Radar(rs) => {
                for item in rs.get_items().iter() {
                    let sum: f32 = item.get_values().iter().copied().sum();
                    rows.push(vec![
                        s.get_name().clone(),
                        item.get_name().clone(),
                        format_chart_number(sum, ""),
                    ]);
                }
            }
            EuvChartSeriesData::Treemap(tm) => {
                for node in tm.get_nodes().iter() {
                    rows.push(vec![
                        s.get_name().clone(),
                        node.get_name().clone(),
                        format_chart_number(node.total_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Sunburst(sb) => {
                for node in sb.get_nodes().iter() {
                    rows.push(vec![
                        s.get_name().clone(),
                        node.get_name().clone(),
                        format_chart_number(node.total_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Sankey(sk) => {
                for lk in sk.get_links().iter() {
                    rows.push(vec![
                        s.get_name().clone(),
                        format!("{} -> {}", lk.get_source(), lk.get_target()),
                        format_chart_number(lk.get_value(), ""),
                    ]);
                }
            }
            _ => {
                rows.push(vec![s.get_name().clone(), "-".to_string(), "-".to_string()]);
            }
        }
    }
    EuvChartDataViewTable { headers, rows }
}

/// Checks whether any series in `series` targets a 2D Cartesian subplot grid.
///
/// # Arguments
///
/// - `&[EuvChartSeries]` - Effective chart series slice.
///
/// # Returns
///
/// - `bool` - True when Cartesian axes should be computed and rendered.
#[must_use]
fn has_cartesian_series(series: &[EuvChartSeries]) -> bool {
    for s in series.iter() {
        let is_cart: bool = match s.get_data() {
            EuvChartSeriesData::Line(l) => {
                l.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
            }
            EuvChartSeriesData::Bar(b) => {
                b.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
            }
            EuvChartSeriesData::Scatter(sc) | EuvChartSeriesData::EffectScatter(sc) => {
                sc.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
            }
            EuvChartSeriesData::Heatmap(hm) => {
                hm.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
            }
            EuvChartSeriesData::Lines(ln) => {
                ln.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
            }
            EuvChartSeriesData::Candlestick(_)
            | EuvChartSeriesData::Boxplot(_)
            | EuvChartSeriesData::PictorialBar(_)
            | EuvChartSeriesData::Custom(_) => true,
            _ => false,
        };
        if is_cart {
            return true;
        }
    }
    false
}

/// Returns whether any series inherently relies on a `VisualMap` gradient when none is explicitly set.
///
/// # Arguments
///
/// - `&[EuvChartSeries]` - Effective chart series slice.
///
/// # Returns
///
/// - `bool` - True when an implicit default visual-map ramp should be built.
#[must_use]
fn needs_implicit_visual_map(series: &[EuvChartSeries]) -> bool {
    series.iter().any(|s: &EuvChartSeries| {
        matches!(
            s.get_data(),
            EuvChartSeriesData::Heatmap(_) | EuvChartSeriesData::GeoMap(_)
        )
    })
}

/// Scans visible series to derive fallback `(min, max)` bounds for visual-map color ramps.
///
/// # Arguments
///
/// - `&[EuvChartSeries]` - Effective chart series.
/// - `&[bool]` - Visibility flags.
///
/// # Returns
///
/// - `(f32, f32)` - Observed `(min, max)` scalar domain.
#[must_use]
fn compute_visual_data_range(series: &[EuvChartSeries], visible: &[bool]) -> (f32, f32) {
    let mut lo: f32 = f32::INFINITY;
    let mut hi: f32 = f32::NEG_INFINITY;
    for (i, s) in series.iter().enumerate() {
        if !visible.get(i).copied().unwrap_or(true) {
            continue;
        }
        match s.get_data() {
            EuvChartSeriesData::Heatmap(hm) => {
                for c in hm.get_cells().iter() {
                    lo = lo.min(c.get_value());
                    hi = hi.max(c.get_value());
                }
            }
            EuvChartSeriesData::GeoMap(gm) => {
                for d in gm.get_data().iter() {
                    lo = lo.min(d.get_value());
                    hi = hi.max(d.get_value());
                }
            }
            EuvChartSeriesData::Scatter(sc) | EuvChartSeriesData::EffectScatter(sc) => {
                for pt in sc.get_points().iter() {
                    let v: f32 = pt.value_opt().unwrap_or(pt.get_y());
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            EuvChartSeriesData::Parallel(pr) => {
                for r in pr.get_rows().iter() {
                    if let Some(&v) = r.get_values().last() {
                        lo = lo.min(v);
                        hi = hi.max(v);
                    }
                }
            }
            _ => {}
        }
    }
    if !lo.is_finite() {
        (0.0, 100.0)
    } else if (hi - lo).abs() < 1e-5 {
        (lo, lo + 1.0)
    } else {
        (lo, hi)
    }
}

/// Reserves layout space for legend chrome without emitting draw commands yet so legends can paint at the top Z-layer.
///
/// # Arguments
///
/// - `Rect` - Full content area whose height or width will be reduced.
/// - `Rect` - Pinned horizontal chrome probe rectangle inside the visible viewport.
/// - `&EuvChartLegend` - Legend configuration.
/// - `(&[EuvChartSeries], &[bool])` - Effective chart series and visibility flags.
/// - `&[Color]` - Resolved categorical color palette.
///
/// # Returns
///
/// - `(Rect, Rect)` - Tuple `(legend_draw_rect, remaining_content_rect)`.
#[must_use]
fn reserve_legend_rect(
    content: Rect,
    chrome_probe: Rect,
    legend: &EuvChartLegend,
    series_vis: (&[EuvChartSeries], &[bool]),
    palette: &[Color],
) -> (Rect, Rect) {
    let (series, visible): (&[EuvChartSeries], &[bool]) = series_vis;
    let entries: Vec<(usize, String, Color, bool)> =
        build_legend_entries(legend, series, visible, palette);
    if entries.is_empty() {
        return (Rect::default(), content);
    }
    let pos: EuvChartPosition = legend.get_position();
    match pos {
        EuvChartPosition::Top | EuvChartPosition::Bottom => {
            let mut row_x: f32 = chrome_probe.get_x();
            let mut rows: usize = 1;
            for (_, name, _, _) in entries.iter() {
                let chip_w: f32 = ((name.chars().count() as f32) * 6.5 + 24.0).clamp(44.0, 156.0);
                if row_x + chip_w > chrome_probe.right() && row_x > chrome_probe.get_x() {
                    row_x = chrome_probe.get_x();
                    rows += 1;
                }
                row_x += chip_w + 8.0;
            }
            let total_h: f32 = (rows as f32) * ENGINE_LEGEND_ROW_H + 4.0;
            if pos == EuvChartPosition::Top {
                let leg_rect: Rect = Rect::new(
                    chrome_probe.get_x(),
                    content.get_y(),
                    chrome_probe.get_width(),
                    total_h,
                );
                let rem: Rect = Rect::new(
                    content.get_x(),
                    content.get_y() + total_h,
                    content.get_width(),
                    (content.get_height() - total_h).max(20.0),
                );
                (leg_rect, rem)
            } else {
                let leg_rect: Rect = Rect::new(
                    chrome_probe.get_x(),
                    content.get_y() + content.get_height() - total_h,
                    chrome_probe.get_width(),
                    total_h,
                );
                let rem: Rect = Rect::new(
                    content.get_x(),
                    content.get_y(),
                    content.get_width(),
                    (content.get_height() - total_h).max(20.0),
                );
                (leg_rect, rem)
            }
        }
        EuvChartPosition::Left | EuvChartPosition::Right => {
            let side_w: f32 = ENGINE_LEGEND_SIDE_W.min(chrome_probe.get_width() * 0.34);
            if pos == EuvChartPosition::Left {
                let leg_rect: Rect = Rect::new(
                    chrome_probe.get_x(),
                    content.get_y(),
                    side_w,
                    content.get_height(),
                );
                let rem: Rect = Rect::new(
                    content.get_x() + side_w + 6.0,
                    content.get_y(),
                    (content.get_width() - side_w - 6.0).max(20.0),
                    content.get_height(),
                );
                (leg_rect, rem)
            } else {
                let leg_rect: Rect = Rect::new(
                    chrome_probe.right() - side_w,
                    content.get_y(),
                    side_w,
                    content.get_height(),
                );
                let rem: Rect = Rect::new(
                    content.get_x(),
                    content.get_y(),
                    (content.get_width() - side_w - 6.0).max(20.0),
                    content.get_height(),
                );
                (leg_rect, rem)
            }
        }
    }
}

/// Computes the intrinsic minimum logical content `(width, height)` required to display `option` cleanly without crushing labels, bars, or dense layouts.
///
/// # Arguments
///
/// - `&EuvChartOption` - Declarative chart option document.
///
/// # Returns
///
/// - `Size` - Intrinsic minimum content dimensions `(min_width, min_height)` in logical pixels.
#[must_use]
pub fn compute_chart_min_content_size(option: &EuvChartOption) -> Size {
    let series: &[EuvChartSeries] = option.get_series().as_slice();
    let has_zoom: bool = !option.get_data_zoom().is_empty();
    let has_slider: bool = option
        .get_data_zoom()
        .iter()
        .any(|dz: &EuvChartDataZoom| dz.get_kind() == EuvChartDataZoomKind::Slider);
    let mut min_w: f32 = 300.0;
    let mut min_h: f32 = 220.0;
    let x_cats: usize = option
        .get_x_axes()
        .first()
        .map(|ax: &EuvChartAxis| ax.get_categories().len())
        .unwrap_or(0)
        .max(max_series_category_len(series, option.dataset_opt()));
    let y_cats: usize = option
        .get_y_axes()
        .first()
        .map(|ax: &EuvChartAxis| ax.get_categories().len())
        .unwrap_or(0);
    if has_cartesian_series(series) {
        let mut bar_groups: usize = 0;
        let mut heatmap_cols: usize = 0;
        let mut heatmap_rows: usize = 0;
        for s in series.iter() {
            match s.get_data() {
                EuvChartSeriesData::Bar(b)
                    if b.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
                {
                    bar_groups += 1;
                }
                EuvChartSeriesData::Heatmap(hm)
                    if hm.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
                {
                    for cell in hm.get_cells().iter() {
                        heatmap_cols = heatmap_cols.max(cell.get_x_index() + 1);
                        heatmap_rows = heatmap_rows.max(cell.get_y_index() + 1);
                    }
                }
                _ => {}
            }
        }
        let col_count: usize = x_cats.max(heatmap_cols);
        if col_count > 0 {
            let init_zoom_frac: f32 = if has_zoom && heatmap_cols == 0 {
                option
                    .get_data_zoom()
                    .iter()
                    .find(|dz: &&EuvChartDataZoom| dz.get_kind() == EuvChartDataZoomKind::Slider)
                    .or_else(|| option.get_data_zoom().first())
                    .map(|dz: &EuvChartDataZoom| {
                        ((dz.get_end_pct() - dz.get_start_pct()) * 0.01).clamp(0.1, 1.0)
                    })
                    .unwrap_or(1.0)
            } else {
                1.0
            };
            let eff_cols: f32 = if init_zoom_frac < 0.999 {
                ((col_count as f32) * init_zoom_frac).max(1.0)
            } else {
                col_count as f32
            };
            let per_col: f32 = if heatmap_cols > 0 {
                44.0
            } else if bar_groups >= 2 {
                54.0
            } else if has_zoom && init_zoom_frac < 0.999 {
                24.0
            } else if has_zoom && col_count <= 12 {
                38.0
            } else {
                46.0
            };
            let right_extra: f32 = if option.get_y_axes().len() > 1 {
                54.0
            } else {
                26.0
            };
            let cat_w: f32 = eff_cols * per_col + 68.0 + right_extra;
            min_w = min_w.max(cat_w);
        }
        if y_cats > 0 || heatmap_rows > 0 {
            let rows: usize = y_cats.max(heatmap_rows);
            let row_h: f32 = (rows as f32) * 32.0 + 96.0;
            min_h = min_h.max(row_h);
        }
        let grid_cnt: usize = option.get_grid().len().max(1);
        if grid_cnt > 1 {
            min_h = min_h.max((grid_cnt as f32) * 160.0 + 48.0);
        }
    }
    if let Some(cal) = option.calendar_opt() {
        let cal_w: f32 = (cal.get_weeks().max(4) as f32) * 18.0 + 60.0;
        min_w = min_w.max(cal_w);
    }
    for s in series.iter() {
        match s.get_data() {
            EuvChartSeriesData::Sankey(sk) => {
                min_w = min_w.max(((sk.get_nodes().len() as f32) * 68.0).clamp(380.0, 760.0));
            }
            EuvChartSeriesData::Graph(gr) => {
                min_w = min_w.max(((gr.get_nodes().len() as f32) * 52.0).clamp(340.0, 680.0));
            }
            EuvChartSeriesData::Tree(_) => {
                min_w = min_w.max(400.0);
            }
            EuvChartSeriesData::Parallel(pr) => {
                let ax_cnt: usize = pr.get_axes().len().max(2);
                min_w = min_w.max((ax_cnt as f32) * 96.0 + 64.0);
            }
            EuvChartSeriesData::GeoMap(_) => {
                min_w = min_w.max(420.0);
            }
            EuvChartSeriesData::Sunburst(_) | EuvChartSeriesData::Pie(_) => {
                min_w = min_w.max(320.0);
            }
            _ => {}
        }
    }
    if has_slider {
        min_h = min_h.max(260.0);
        return Size::new(260.0, min_h.clamp(220.0, 680.0));
    }
    Size::new(min_w.clamp(260.0, 1440.0), min_h.clamp(220.0, 680.0))
}

/// Renders interactive legend chips along the requested dock edge and returns the remaining inner rect.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Available content rectangle.
/// - `&EuvChartLegend` - Legend configuration.
/// - `(&[EuvChartSeries], &[bool])` - Effective chart series and visibility flags.
/// - `(&[Color], ThemeTokens)` - Resolved categorical palette and UI theme tokens.
/// - `&mut Vec<EuvChartLegendHit>` - Output clickable legend chip boxes.
///
/// # Returns
///
/// - `Rect` - Remaining content area after reserving legend chrome.
#[must_use]
fn render_legend_chrome(
    dl: &mut DisplayList,
    area: Rect,
    legend: &EuvChartLegend,
    series_vis: (&[EuvChartSeries], &[bool]),
    style: (&[Color], ThemeTokens),
    out_hits: &mut Vec<EuvChartLegendHit>,
) -> Rect {
    let (series, visible): (&[EuvChartSeries], &[bool]) = series_vis;
    let (palette, tokens): (&[Color], ThemeTokens) = style;
    let entries: Vec<(usize, String, Color, bool)> =
        build_legend_entries(legend, series, visible, palette);
    if entries.is_empty() {
        return area;
    }
    let p: ThemePalette = tokens.get_palette();
    let fg: Color = p.get_foreground();
    let muted: Color = p.get_muted_foreground();
    let pos: EuvChartPosition = legend.get_position();
    match pos {
        EuvChartPosition::Top | EuvChartPosition::Bottom => {
            let mut row_x: f32 = area.get_x();
            let mut rows: usize = 1;
            let mut layout: Vec<(f32, usize, f32)> = Vec::with_capacity(entries.len());
            for (_, name, _, _) in entries.iter() {
                let chip_w: f32 = ((name.chars().count() as f32) * 6.5 + 24.0).clamp(44.0, 156.0);
                if row_x + chip_w > area.get_x() + area.get_width() && row_x > area.get_x() {
                    row_x = area.get_x();
                    rows += 1;
                }
                layout.push((row_x, rows - 1, chip_w));
                row_x += chip_w + 8.0;
            }
            let total_h: f32 = (rows as f32) * ENGINE_LEGEND_ROW_H + 4.0;
            let start_y: f32 = if pos == EuvChartPosition::Top {
                area.get_y()
            } else {
                area.get_y() + area.get_height() - total_h + 2.0
            };
            for (idx, &(s_idx, ref name, col, is_vis)) in entries.iter().enumerate() {
                let (cx, row_i, cw): (f32, usize, f32) = layout[idx];
                let cy: f32 = start_y + (row_i as f32) * ENGINE_LEGEND_ROW_H;
                let chip_rect: Rect = Rect::new(cx, cy, cw, 18.0);
                let sw_col: Color = if is_vis {
                    col
                } else {
                    muted.multiply_alpha(0.35)
                };
                let txt_col: Color = if is_vis {
                    fg
                } else {
                    muted.multiply_alpha(0.55)
                };
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(cx + 2.0, cy + 5.0, 10.0, 8.0),
                    color: sw_col,
                    radius: CornerRadius::all(2.5),
                    border: Border::default(),
                });
                draw_label(
                    dl,
                    Rect::new(cx + 16.0, cy + 3.0, cw - 18.0, 13.0),
                    name.clone(),
                    10.0,
                    FontWeight::Medium,
                    TextAlign::Left,
                    txt_col,
                );
                if !is_vis {
                    dl.push(DrawCommand::Line {
                        from: Point::new(cx + 16.0, cy + 9.0),
                        to: Point::new(cx + cw - 4.0, cy + 9.0),
                        color: muted.multiply_alpha(0.6),
                        width: 1.0,
                    });
                }
                out_hits.push(EuvChartLegendHit {
                    series_index: s_idx,
                    name: name.clone(),
                    color: col,
                    visible: is_vis,
                    rect: chip_rect,
                });
            }
            if pos == EuvChartPosition::Top {
                Rect::new(
                    area.get_x(),
                    area.get_y() + total_h,
                    area.get_width(),
                    (area.get_height() - total_h).max(20.0),
                )
            } else {
                Rect::new(
                    area.get_x(),
                    area.get_y(),
                    area.get_width(),
                    (area.get_height() - total_h).max(20.0),
                )
            }
        }
        EuvChartPosition::Left | EuvChartPosition::Right => {
            let side_w: f32 = ENGINE_LEGEND_SIDE_W.min(area.get_width() * 0.34);
            let start_x: f32 = if pos == EuvChartPosition::Left {
                area.get_x()
            } else {
                area.get_x() + area.get_width() - side_w
            };
            for (idx, &(s_idx, ref name, col, is_vis)) in entries.iter().enumerate() {
                let cy: f32 = area.get_y() + (idx as f32) * ENGINE_LEGEND_ROW_H;
                if cy + 16.0 > area.get_y() + area.get_height() {
                    break;
                }
                let chip_rect: Rect = Rect::new(start_x, cy, side_w, 18.0);
                let sw_col: Color = if is_vis {
                    col
                } else {
                    muted.multiply_alpha(0.35)
                };
                let txt_col: Color = if is_vis {
                    fg
                } else {
                    muted.multiply_alpha(0.55)
                };
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(start_x + 2.0, cy + 5.0, 10.0, 8.0),
                    color: sw_col,
                    radius: CornerRadius::all(2.5),
                    border: Border::default(),
                });
                draw_label(
                    dl,
                    Rect::new(start_x + 16.0, cy + 3.0, (side_w - 18.0).max(20.0), 13.0),
                    name.clone(),
                    10.0,
                    FontWeight::Medium,
                    TextAlign::Left,
                    txt_col,
                );
                out_hits.push(EuvChartLegendHit {
                    series_index: s_idx,
                    name: name.clone(),
                    color: col,
                    visible: is_vis,
                    rect: chip_rect,
                });
            }
            if pos == EuvChartPosition::Left {
                Rect::new(
                    area.get_x() + side_w + 6.0,
                    area.get_y(),
                    (area.get_width() - side_w - 6.0).max(20.0),
                    area.get_height(),
                )
            } else {
                Rect::new(
                    area.get_x(),
                    area.get_y(),
                    (area.get_width() - side_w - 6.0).max(20.0),
                    area.get_height(),
                )
            }
        }
    }
}

/// Builds ordered legend entries `(series_idx, name, color, visible)` from `legend` and `series`.
///
/// # Arguments
///
/// - `&EuvChartLegend` - Legend configuration.
/// - `&[EuvChartSeries]` - Effective chart series.
/// - `&[bool]` - Visibility flags.
/// - `&[Color]` - Resolved categorical palette.
///
/// # Returns
///
/// - `Vec<(usize, String, Color, bool)>` - Legend display descriptors.
#[must_use]
fn build_legend_entries(
    legend: &EuvChartLegend,
    series: &[EuvChartSeries],
    visible: &[bool],
    palette: &[Color],
) -> Vec<(usize, String, Color, bool)> {
    let pal_len: usize = palette.len().max(1);
    if !legend.get_items().is_empty() {
        return legend
            .get_items()
            .iter()
            .enumerate()
            .map(|(i, label): (usize, &String)| {
                let vis: bool = series
                    .iter()
                    .enumerate()
                    .find(|(_, s): &(usize, &EuvChartSeries)| s.get_name() == label)
                    .map(|(si, _): (usize, &EuvChartSeries)| {
                        visible.get(si).copied().unwrap_or(true)
                    })
                    .unwrap_or(true);
                (i, label.clone(), palette[i % pal_len], vis)
            })
            .collect();
    }
    let mut out: Vec<(usize, String, Color, bool)> = Vec::new();
    for (i, s) in series.iter().enumerate() {
        if !s.get_name().is_empty() {
            let col: Color = s.color_opt().unwrap_or(palette[i % pal_len]);
            out.push((
                i,
                s.get_name().clone(),
                col,
                visible.get(i).copied().unwrap_or(true),
            ));
        }
    }
    out
}

/// Renders a continuous gradient bar or piecewise range legend for `EuvChartVisualMap`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Available content area.
/// - `&EuvChartVisualMap` - Visual-map configuration.
/// - `&EuvChartVisualEvaluator` - Resolved color stops and pieces.
/// - `ThemeTokens` - Active UI theme tokens.
///
/// # Returns
///
/// - `Rect` - Remaining content area after reserving visual-map chrome.
#[must_use]
fn render_visual_map_chrome(
    dl: &mut DisplayList,
    area: Rect,
    vm: &EuvChartVisualMap,
    eval: &EuvChartVisualEvaluator,
    tokens: ThemeTokens,
) -> Rect {
    let p: ThemePalette = tokens.get_palette();
    let bar_h: f32 = ENGINE_VISUAL_BAR_HEIGHT;
    let strip_y: f32 = if vm.get_position() == EuvChartPosition::Top {
        area.get_y()
    } else {
        area.get_y() + area.get_height() - bar_h
    };
    match vm.get_kind() {
        EuvChartVisualMapKind::Continuous => {
            let grad_w: f32 = (area.get_width() * 0.42).clamp(90.0, 200.0);
            let grad_x: f32 = area.get_x() + (area.get_width() - grad_w) * 0.5;
            let grad_y: f32 = strip_y + 6.0;
            let steps: usize = 24;
            let seg_w: f32 = grad_w / (steps as f32);
            for i in 0..steps {
                let t: f32 = (i as f32) / ((steps - 1) as f32);
                let v: f32 = eval.get_min() + (eval.get_max() - eval.get_min()) * t;
                let col: Color = eval.map_color(v);
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(grad_x + (i as f32) * seg_w, grad_y, seg_w + 0.6, 10.0),
                    color: col,
                    radius: CornerRadius::all(0.0),
                    border: Border::default(),
                });
            }
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(grad_x, grad_y, grad_w, 10.0),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(3.0),
                border: Border::new(1.0, p.get_border()),
            });
            draw_label(
                dl,
                Rect::new((grad_x - 42.0).max(area.get_x()), grad_y - 1.0, 38.0, 12.0),
                format_chart_number(eval.get_min(), ""),
                9.0,
                FontWeight::Medium,
                TextAlign::Right,
                p.get_muted_foreground(),
            );
            draw_label(
                dl,
                Rect::new(grad_x + grad_w + 4.0, grad_y - 1.0, 42.0, 12.0),
                format_chart_number(eval.get_max(), ""),
                9.0,
                FontWeight::Medium,
                TextAlign::Left,
                p.get_muted_foreground(),
            );
        }
        EuvChartVisualMapKind::Piecewise => {
            let mut cx: f32 = area.get_x() + 4.0;
            let cy: f32 = strip_y + 4.0;
            for piece in eval.get_pieces().iter() {
                let lbl: String = if piece.get_label().is_empty() {
                    format!(
                        "{}..{}",
                        piece
                            .min_opt()
                            .map(|v: f32| format_chart_number(v, ""))
                            .unwrap_or_default(),
                        piece
                            .max_opt()
                            .map(|v: f32| format_chart_number(v, ""))
                            .unwrap_or_default()
                    )
                } else {
                    piece.get_label().clone()
                };
                let chip_w: f32 = ((lbl.chars().count() as f32) * 6.0 + 20.0).clamp(40.0, 120.0);
                if cx + chip_w > area.get_x() + area.get_width() {
                    break;
                }
                dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(cx, cy + 3.0, 10.0, 10.0),
                    color: piece.get_color(),
                    radius: CornerRadius::all(2.0),
                    border: Border::default(),
                });
                draw_label(
                    dl,
                    Rect::new(cx + 14.0, cy + 2.0, chip_w - 14.0, 12.0),
                    lbl,
                    9.0,
                    FontWeight::Medium,
                    TextAlign::Left,
                    p.get_muted_foreground(),
                );
                cx += chip_w + 8.0;
            }
        }
    }
    if vm.get_position() == EuvChartPosition::Top {
        Rect::new(
            area.get_x(),
            area.get_y() + bar_h + 2.0,
            area.get_width(),
            (area.get_height() - bar_h - 2.0).max(20.0),
        )
    } else {
        Rect::new(
            area.get_x(),
            area.get_y(),
            area.get_width(),
            (area.get_height() - bar_h - 2.0).max(20.0),
        )
    }
}

/// Renders one or more Cartesian subplot grids, computes dual/multi-axis scales, and dispatches all Cartesian series.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Available content area.
/// - `SubplotRenderInput<'_>` - Declarative option, interactive state, series, and visibility flags.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut EuvChartRenderResult` - Output render result collector.
///
/// # Returns
///
/// - `Rect` - Primary plot area rectangle.
#[must_use]
fn render_cartesian_subplots(
    dl: &mut DisplayList,
    area: Rect,
    input: SubplotRenderInput<'_>,
    frame: &ChartDrawFrame<'_>,
    result: &mut EuvChartRenderResult,
) -> Rect {
    let option: &EuvChartOption = input.option;
    let state: &EuvChartState = input.state;
    let series: &[EuvChartSeries] = input.series;
    let visible: &[bool] = input.visible;
    let grids: Vec<EuvChartGrid> = if option.get_grid().is_empty() {
        vec![EuvChartGrid::default()]
    } else {
        option.get_grid().clone()
    };
    let grid_count: usize = grids.len();
    let x_axes: Vec<EuvChartAxis> = build_effective_x_axes(option, series);
    let y_axes: Vec<EuvChartAxis> = build_effective_y_axes(option);
    let total_cats: usize = x_axes
        .first()
        .map(|ax: &EuvChartAxis| ax.get_categories().len())
        .unwrap_or(0)
        .max(max_series_category_len(series, option.dataset_opt()));
    let zoom: EuvChartZoomSlice = compute_zoom_slice(
        total_cats,
        state.get_zoom_start_pct(),
        state.get_zoom_end_pct(),
    );
    let mut x_scales: Vec<EuvChartAxisScale> = Vec::with_capacity(x_axes.len());
    for (ax_i, ax) in x_axes.iter().enumerate() {
        let (d_min, d_max, anchor_zero): (f32, f32, bool) =
            compute_axis_domain(ax_i, true, ax, series, visible, option.dataset_opt(), zoom);
        let z_opt: Option<EuvChartZoomSlice> = if ax.get_axis_type() == EuvChartAxisType::Category
            || !option.get_data_zoom().is_empty()
        {
            Some(zoom)
        } else {
            None
        };
        x_scales.push(build_axis_scale(ax, d_min, d_max, anchor_zero, z_opt));
    }
    let smooth_y: bool = zoom.is_zoomed() && !option.get_data_zoom().is_empty();
    let mut y_scales: Vec<EuvChartAxisScale> = Vec::with_capacity(y_axes.len());
    for (ax_i, ax) in y_axes.iter().enumerate() {
        let (d_min, d_max, anchor_zero): (f32, f32, bool) =
            compute_axis_domain(ax_i, false, ax, series, visible, option.dataset_opt(), zoom);
        let scale: EuvChartAxisScale = if smooth_y && ax.get_axis_type() == EuvChartAxisType::Value
        {
            build_smooth_value_axis_scale(ax, d_min, d_max, anchor_zero)
        } else {
            build_axis_scale(ax, d_min, d_max, anchor_zero, None)
        };
        y_scales.push(scale);
    }
    let mut plot_rects: Vec<Rect> = Vec::with_capacity(grid_count);
    let mut visible_plot_clips: Vec<Rect> = Vec::with_capacity(grid_count);
    let mut subplot_bundles: Vec<DeferredSubplotAxes> = Vec::with_capacity(grid_count);
    let band_h: f32 = area.get_height() / (grid_count as f32);
    let has_right_y: bool = y_axes.len() > 1
        || y_axes
            .iter()
            .any(|a: &EuvChartAxis| a.position_opt() == Some(EuvChartPosition::Right));
    for (g_i, g) in grids.iter().enumerate() {
        let sub_y: f32 = area.get_y() + (g_i as f32) * band_h;
        let left_m: f32 = if g.get_contain_label() {
            g.get_left().max(48.0)
        } else {
            g.get_left()
        }
        .min(area.get_width() * 0.28);
        let right_m: f32 = if has_right_y {
            g.get_right().max(46.0)
        } else {
            g.get_right()
        }
        .min(area.get_width() * 0.25);
        let top_m: f32 = g.get_top().min(band_h * 0.28);
        let bot_m: f32 = g.get_bottom().max(26.0).min(band_h * 0.34);
        let pr: Rect = Rect::new(
            area.get_x() + left_m,
            sub_y + top_m,
            (area.get_width() - left_m - right_m).max(32.0),
            (band_h - top_m - bot_m).max(32.0),
        );
        plot_rects.push(pr);
        let g_x_axes: Vec<EuvChartAxis> = x_axes
            .iter()
            .filter(|a: &&EuvChartAxis| a.get_grid_index() == g_i)
            .cloned()
            .collect();
        let g_x_scales: Vec<EuvChartAxisScale> = x_axes
            .iter()
            .enumerate()
            .filter(|(_, a): &(usize, &EuvChartAxis)| a.get_grid_index() == g_i)
            .map(|(i, _): (usize, &EuvChartAxis)| x_scales[i].clone())
            .collect();
        let g_y_axes: Vec<EuvChartAxis> = y_axes
            .iter()
            .filter(|a: &&EuvChartAxis| a.get_grid_index() == g_i)
            .cloned()
            .collect();
        let g_y_scales: Vec<EuvChartAxisScale> = y_axes
            .iter()
            .enumerate()
            .filter(|(_, a): &(usize, &EuvChartAxis)| a.get_grid_index() == g_i)
            .map(|(i, _): (usize, &EuvChartAxis)| y_scales[i].clone())
            .collect();
        let vis_clip: Rect = compute_visible_plot_clip(pr, input.visible_viewport, &g_y_axes);
        visible_plot_clips.push(vis_clip);
        let bundle: CartesianAxesBundle<'_> = CartesianAxesBundle {
            x_axes: &g_x_axes,
            x_scales: &g_x_scales,
            y_axes: &g_y_axes,
            y_scales: &g_y_scales,
            show_border: g.get_show_border(),
        };
        dl.push(DrawCommand::PushClip(vis_clip));
        render_cartesian_grid_backdrop(dl, pr, &bundle, frame.get_tokens());
        dl.push(DrawCommand::PopClip);
        subplot_bundles.push(DeferredSubplotAxes {
            plot_rect: pr,
            x_axes: g_x_axes,
            x_scales: g_x_scales,
            y_axes: g_y_axes,
            y_scales: g_y_scales,
            show_border: g.get_show_border(),
        });
    }
    let mut bar_slots: BarSlotLayout = BarSlotLayout::default();
    for (s_i, s) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        if let EuvChartSeriesData::Bar(b) = s.get_data()
            && b.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
        {
            let key: String = b
                .stack_opt()
                .map(str::to_string)
                .unwrap_or_else(|| format!("s_{}", s_i));
            if !bar_slots.get_slot_keys().contains(&key) {
                bar_slots.get_mut_slot_keys().push(key.clone());
            }
            if b.stack_opt().is_some() {
                let vals: Vec<Option<f32>> = resolve_bar_values(b, *frame.try_get_dataset());
                for (cat_i, v_opt) in vals.into_iter().enumerate() {
                    if let Some(v) = v_opt
                        && v.is_finite()
                    {
                        if v > 0.0 {
                            let _: Option<usize> = bar_slots
                                .get_mut_last_pos_series()
                                .insert((key.clone(), cat_i), s_i);
                        } else if v < 0.0 {
                            let _: Option<usize> = bar_slots
                                .get_mut_last_neg_series()
                                .insert((key.clone(), cat_i), s_i);
                        } else {
                            let _: &mut usize = bar_slots
                                .get_mut_last_pos_series()
                                .entry((key.clone(), cat_i))
                                .or_insert(s_i);
                        }
                    }
                }
            }
        }
    }
    let mut line_stacks: HashMap<(String, usize), f32> = HashMap::new();
    let pal_len: usize = frame.get_palette().len().max(1);
    let annotation_overlay: RefCell<DisplayList> = RefCell::new(DisplayList::default());
    for (s_i, s) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let meta: SeriesMeta<'_> = SeriesMeta::new(
            s_i,
            s.get_name().as_str(),
            s.color_opt().unwrap_or(frame.get_palette()[s_i % pal_len]),
        );
        let (xi, yi): (usize, usize) = series_axis_indices(s.get_data());
        let x_idx: usize = xi.min(x_scales.len().saturating_sub(1));
        let y_idx: usize = yi.min(y_scales.len().saturating_sub(1));
        let g_idx: usize = x_axes
            .get(x_idx)
            .map(EuvChartAxis::get_grid_index)
            .unwrap_or(0)
            .min(plot_rects.len().saturating_sub(1));
        let vis_clip: Rect = visible_plot_clips[g_idx];
        let ctx: CartesianRenderCtx<'_> = CartesianRenderCtx::new(
            plot_rects[g_idx],
            vis_clip,
            &x_scales[x_idx],
            &y_scales[y_idx],
            zoom,
            frame,
            &annotation_overlay,
        );
        dl.push(DrawCommand::PushClip(vis_clip));
        match s.get_data() {
            EuvChartSeriesData::Bar(b)
                if b.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_bar_series(dl, meta, b, &ctx, &mut bar_slots, result.get_mut_hits());
            }
            EuvChartSeriesData::Candlestick(cs) => {
                render_candlestick_series(dl, meta, cs, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Boxplot(bx) => {
                render_boxplot_series(dl, meta, bx, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Heatmap(hm)
                if hm.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let fallback: EuvChartVisualEvaluator =
                    (*frame.try_get_visual_eval()).cloned().unwrap_or_else(|| {
                        build_visual_evaluator(None, 0.0, 100.0, frame.get_tokens())
                    });
                render_cartesian_heatmap(dl, meta, hm, &ctx, &fallback, result.get_mut_hits());
            }
            EuvChartSeriesData::PictorialBar(pb) => {
                render_pictorial_bar_series(dl, meta, pb, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Line(l)
                if l.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_line_series(dl, meta, l, &ctx, &mut line_stacks, result.get_mut_hits());
            }
            EuvChartSeriesData::Scatter(sc)
                if sc.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_scatter_series(dl, meta, sc, false, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::EffectScatter(sc)
                if sc.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_scatter_series(dl, meta, sc, true, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Lines(ln)
                if ln.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_cartesian_lines_series(dl, meta, ln, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Custom(cs) => {
                render_custom_series(dl, cs, &ctx);
            }
            _ => {}
        }
        dl.push(DrawCommand::PopClip);
    }
    let mut overlay_dl: DisplayList = annotation_overlay.into_inner();
    dl.get_mut_commands().append(overlay_dl.get_mut_commands());
    for sub in subplot_bundles.iter() {
        let bundle: CartesianAxesBundle<'_> = CartesianAxesBundle {
            x_axes: sub.x_axes.as_slice(),
            x_scales: sub.x_scales.as_slice(),
            y_axes: sub.y_axes.as_slice(),
            y_scales: sub.y_scales.as_slice(),
            show_border: sub.show_border,
        };
        render_cartesian_axes_foreground(
            dl,
            sub.plot_rect,
            input.visible_viewport,
            &bundle,
            frame.get_tokens(),
            input.backing_bg,
        );
    }
    result.set_x_scales(x_scales);
    result.set_y_scales(y_scales);
    plot_rects.first().copied().unwrap_or(area)
}

/// Returns `(x_axis_index, y_axis_index)` for a Cartesian series variant.
///
/// # Arguments
///
/// - `&EuvChartSeriesData` - Series payload.
///
/// # Returns
///
/// - `(usize, usize)` - Bound `(x_axis_index, y_axis_index)`.
#[must_use]
fn series_axis_indices(data: &EuvChartSeriesData) -> (usize, usize) {
    match data {
        EuvChartSeriesData::Line(l) => (l.get_x_axis_index(), l.get_y_axis_index()),
        EuvChartSeriesData::Bar(b) => (b.get_x_axis_index(), b.get_y_axis_index()),
        EuvChartSeriesData::Scatter(sc) | EuvChartSeriesData::EffectScatter(sc) => {
            (sc.get_x_axis_index(), sc.get_y_axis_index())
        }
        EuvChartSeriesData::Candlestick(c) => (c.get_x_axis_index(), c.get_y_axis_index()),
        EuvChartSeriesData::Boxplot(b) => (b.get_x_axis_index(), b.get_y_axis_index()),
        EuvChartSeriesData::Heatmap(h) => (h.get_x_axis_index(), h.get_y_axis_index()),
        EuvChartSeriesData::Lines(l) => (l.get_x_axis_index(), l.get_y_axis_index()),
        EuvChartSeriesData::PictorialBar(p) => (p.get_x_axis_index(), p.get_y_axis_index()),
        EuvChartSeriesData::Custom(c) => (c.get_x_axis_index(), c.get_y_axis_index()),
        _ => (0, 0),
    }
}

/// Builds effective X axes, inferring default categories from `Dataset` or series lengths when omitted.
///
/// # Arguments
///
/// - `&EuvChartOption` - Declarative chart option.
/// - `&[EuvChartSeries]` - Effective chart series.
///
/// # Returns
///
/// - `Vec<EuvChartAxis>` - Non-empty X axis list.
#[must_use]
fn build_effective_x_axes(option: &EuvChartOption, series: &[EuvChartSeries]) -> Vec<EuvChartAxis> {
    if !option.get_x_axes().is_empty() {
        let mut axes: Vec<EuvChartAxis> = option.get_x_axes().clone();
        if let Some(first) = axes.first_mut()
            && first.get_axis_type() == EuvChartAxisType::Category
            && first.get_categories().is_empty()
            && let Some(ds) = option.dataset_opt()
            && let Some(dim0) = ds.get_dimensions().first()
        {
            first.set_categories(dataset_extract_labels(ds, dim0.as_str()));
        }
        return axes;
    }
    let has_only_xy: bool = series.iter().all(|s: &EuvChartSeries| match s.get_data() {
        EuvChartSeriesData::Scatter(_)
        | EuvChartSeriesData::EffectScatter(_)
        | EuvChartSeriesData::Lines(_) => true,
        EuvChartSeriesData::Line(l) => !l.get_xy_points().is_empty() && l.get_values().is_empty(),
        _ => false,
    });
    if has_only_xy {
        return vec![EuvChartAxis::value()];
    }
    if let Some(ds) = option.dataset_opt()
        && let Some(dim0) = ds.get_dimensions().first()
    {
        return vec![EuvChartAxis::category(dataset_extract_labels(
            ds,
            dim0.as_str(),
        ))];
    }
    let len: usize = max_series_category_len(series, option.dataset_opt()).max(1);
    let cats: Vec<String> = (1..=len).map(|i: usize| format!("{}", i)).collect();
    vec![EuvChartAxis::category(cats)]
}

/// Builds effective Y axes (defaulting to a single continuous `Value` axis when omitted).
///
/// # Arguments
///
/// - `&EuvChartOption` - Declarative chart option.
///
/// # Returns
///
/// - `Vec<EuvChartAxis>` - Non-empty Y axis list.
#[must_use]
fn build_effective_y_axes(option: &EuvChartOption) -> Vec<EuvChartAxis> {
    if !option.get_y_axes().is_empty() {
        return option.get_y_axes().clone();
    }
    vec![EuvChartAxis::value()]
}

/// Returns the maximum category sample count across Cartesian series.
///
/// # Arguments
///
/// - `&[EuvChartSeries]` - Effective chart series.
/// - `Option<&EuvChartDataset>` - Optional shared dataset.
///
/// # Returns
///
/// - `usize` - Maximum category length.
#[must_use]
fn max_series_category_len(series: &[EuvChartSeries], dataset: Option<&EuvChartDataset>) -> usize {
    let mut max_len: usize = 0;
    for s in series.iter() {
        let len: usize = match s.get_data() {
            EuvChartSeriesData::Line(l) => resolve_line_values(l, dataset).len(),
            EuvChartSeriesData::Bar(b) => resolve_bar_values(b, dataset).len(),
            EuvChartSeriesData::Candlestick(c) => c.get_candles().len(),
            EuvChartSeriesData::Boxplot(b) => b.get_items().len(),
            EuvChartSeriesData::PictorialBar(p) => p.get_values().len(),
            EuvChartSeriesData::Custom(c) => c.get_values().len(),
            _ => 0,
        };
        max_len = max_len.max(len);
    }
    max_len
}

/// Blends partially-visible boundary samples smoothly into `(lo, hi)` using their fractional visibility weights so panning never causes sudden Y-axis snaps.
///
/// # Arguments
///
/// - `&[(f32, f32, f32)]` - Triples `(sample_lo, sample_hi, weight)` for samples overlapping `[start_f, end_f]`.
/// - `&mut f32` - Running axis minimum accumulator.
/// - `&mut f32` - Running axis maximum accumulator.
fn blend_weighted_y_samples(samples: &[(f32, f32, f32)], lo: &mut f32, hi: &mut f32) {
    if samples.is_empty() {
        return;
    }
    let mut core_lo: f32 = f32::INFINITY;
    let mut core_hi: f32 = f32::NEG_INFINITY;
    let mut best_w: f32 = -1.0;
    let mut best_pair: (f32, f32) = (0.0, 0.0);
    for &(s_lo, s_hi, w) in samples.iter() {
        if w > best_w {
            best_w = w;
            best_pair = (s_lo, s_hi);
        }
        if w >= 0.999 {
            core_lo = core_lo.min(s_lo);
            core_hi = core_hi.max(s_hi);
        }
    }
    if !core_lo.is_finite() || !core_hi.is_finite() {
        core_lo = best_pair.0;
        core_hi = best_pair.1;
    }
    let mut eff_lo: f32 = core_lo;
    let mut eff_hi: f32 = core_hi;
    for &(s_lo, s_hi, w) in samples.iter() {
        if w > 0.0 && w < 0.999 {
            eff_lo = eff_lo.min(core_lo + (s_lo - core_lo) * w);
            eff_hi = eff_hi.max(core_hi + (s_hi - core_hi) * w);
        }
    }
    *lo = (*lo).min(eff_lo);
    *hi = (*hi).max(eff_hi);
}

/// Computes `(data_min, data_max, anchor_zero)` for one X or Y axis across all visible bound series (accounting for stacks and zoom!).
///
/// # Arguments
///
/// - `usize` - Axis index.
/// - `bool` - True for X axis, false for Y axis.
/// - `&EuvChartAxis` - Axis descriptor.
/// - `&[EuvChartSeries]` - Effective series slice.
/// - `&[bool]` - Visibility flags.
/// - `Option<&EuvChartDataset>` - Optional shared dataset.
/// - `EuvChartZoomSlice` - Active data-zoom slice.
///
/// # Returns
///
/// - `(f32, f32, bool)` - `(observed_min, observed_max, anchor_zero)`.
#[must_use]
fn compute_axis_domain(
    axis_idx: usize,
    is_x: bool,
    axis: &EuvChartAxis,
    series: &[EuvChartSeries],
    visible: &[bool],
    dataset: Option<&EuvChartDataset>,
    zoom: EuvChartZoomSlice,
) -> (f32, f32, bool) {
    if axis.get_axis_type() == EuvChartAxisType::Category {
        return (
            0.0,
            axis.get_categories().len().saturating_sub(1) as f32,
            false,
        );
    }
    let mut lo: f32 = f32::INFINITY;
    let mut hi: f32 = f32::NEG_INFINITY;
    let mut anchor_zero: bool = false;
    let mut stack_pos: HashMap<(String, usize), f32> = HashMap::new();
    let mut stack_neg: HashMap<(String, usize), f32> = HashMap::new();
    let mut weighted_samples: Vec<(f32, f32, f32)> = Vec::new();
    for (s_i, s) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let (xi, yi): (usize, usize) = series_axis_indices(s.get_data());
        let bound_idx: usize = if is_x { xi } else { yi };
        if bound_idx != axis_idx {
            continue;
        }
        match s.get_data() {
            EuvChartSeriesData::Line(l)
                if l.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                if !l.get_xy_points().is_empty() {
                    for &(xv, yv) in l.get_xy_points().iter() {
                        let v: f32 = if is_x { xv } else { yv };
                        if v.is_finite() {
                            lo = lo.min(v);
                            hi = hi.max(v);
                        }
                    }
                } else if !is_x {
                    if l.get_area_opacity() > 0.01 {
                        anchor_zero = true;
                    }
                    let vals: Vec<Option<f32>> = resolve_line_values(l, dataset);
                    let s_i0: usize = zoom.get_start_index().min(vals.len());
                    let e_i0: usize = zoom.get_end_index().clamp(s_i0, vals.len());
                    let use_range: (usize, usize) = if s_i0 < e_i0 {
                        (s_i0, e_i0)
                    } else {
                        (0, vals.len())
                    };
                    for (global_i, opt_v) in
                        vals.iter().enumerate().take(use_range.1).skip(use_range.0)
                    {
                        if let Some(v) = *opt_v
                            && v.is_finite()
                        {
                            let w: f32 = if zoom.is_zoomed() {
                                zoom.sample_visibility_weight(global_i)
                            } else {
                                1.0
                            };
                            if w <= 0.0 {
                                continue;
                            }
                            let eff_v: f32 = if let Some(st) = l.stack_opt() {
                                let acc: &mut f32 =
                                    stack_pos.entry((st.to_string(), global_i)).or_insert(0.0);
                                *acc += v;
                                *acc
                            } else {
                                v
                            };
                            weighted_samples.push((eff_v, eff_v, w));
                        }
                    }
                }
            }
            EuvChartSeriesData::Bar(b)
                if b.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                anchor_zero = true;
                let vals: Vec<Option<f32>> = resolve_bar_values(b, dataset);
                let s_i0: usize = zoom.get_start_index().min(vals.len());
                let e_i0: usize = zoom.get_end_index().clamp(s_i0, vals.len());
                let use_range: (usize, usize) = if s_i0 < e_i0 {
                    (s_i0, e_i0)
                } else {
                    (0, vals.len())
                };
                for (global_i, opt_v) in vals.iter().enumerate().take(use_range.1).skip(use_range.0)
                {
                    if let Some(v) = *opt_v
                        && v.is_finite()
                    {
                        let w: f32 = if zoom.is_zoomed() && !is_x {
                            zoom.sample_visibility_weight(global_i)
                        } else {
                            1.0
                        };
                        if w <= 0.0 {
                            continue;
                        }
                        if let Some(st) = b.stack_opt() {
                            if v >= 0.0 {
                                let acc: &mut f32 =
                                    stack_pos.entry((st.to_string(), global_i)).or_insert(0.0);
                                *acc += v;
                                weighted_samples.push((0.0, *acc, w));
                            } else {
                                let acc: &mut f32 =
                                    stack_neg.entry((st.to_string(), global_i)).or_insert(0.0);
                                *acc += v;
                                weighted_samples.push((*acc, 0.0, w));
                            }
                        } else {
                            weighted_samples.push((v, v, w));
                        }
                    }
                }
            }
            EuvChartSeriesData::Scatter(sc) | EuvChartSeriesData::EffectScatter(sc)
                if sc.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let pts: Vec<EuvChartScatterPoint> = resolve_scatter_points(sc, dataset);
                for pt in pts.iter() {
                    let v: f32 = if is_x { pt.get_x() } else { pt.get_y() };
                    if v.is_finite() {
                        lo = lo.min(v);
                        hi = hi.max(v);
                    }
                }
            }
            EuvChartSeriesData::Candlestick(cs) if !is_x => {
                let all: &[EuvChartOhlcPoint] = cs.get_candles().as_slice();
                let s_i0: usize = zoom.get_start_index().min(all.len());
                let e_i0: usize = zoom.get_end_index().clamp(s_i0, all.len());
                let use_range: (usize, usize) = if s_i0 < e_i0 {
                    (s_i0, e_i0)
                } else {
                    (0, all.len())
                };
                for (global_i, c) in all.iter().enumerate().take(use_range.1).skip(use_range.0) {
                    let w: f32 = if zoom.is_zoomed() {
                        zoom.sample_visibility_weight(global_i)
                    } else {
                        1.0
                    };
                    if w > 0.0 {
                        weighted_samples.push((c.get_low(), c.get_high(), w));
                    }
                }
            }
            EuvChartSeriesData::Boxplot(bx) if !is_x => {
                for item in bx.get_items().iter() {
                    lo = lo.min(item.get_min());
                    hi = hi.max(item.get_max());
                    for &ov in item.get_outliers().iter() {
                        lo = lo.min(ov);
                        hi = hi.max(ov);
                    }
                }
            }
            EuvChartSeriesData::PictorialBar(pb) if !is_x => {
                anchor_zero = true;
                for &v in pb.get_values().iter() {
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            EuvChartSeriesData::Custom(cs) if !is_x => {
                for &v in cs.get_values().iter() {
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
            EuvChartSeriesData::Lines(ln)
                if ln.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                for arc in ln.get_arcs().iter() {
                    if is_x {
                        lo = lo.min(arc.get_from_x()).min(arc.get_to_x());
                        hi = hi.max(arc.get_from_x()).max(arc.get_to_x());
                    } else {
                        lo = lo.min(arc.get_from_y()).min(arc.get_to_y());
                        hi = hi.max(arc.get_from_y()).max(arc.get_to_y());
                    }
                }
            }
            _ => {}
        }
    }
    blend_weighted_y_samples(weighted_samples.as_slice(), &mut lo, &mut hi);
    if !lo.is_finite() || !hi.is_finite() {
        (0.0, 100.0, anchor_zero)
    } else {
        (lo, hi, anchor_zero)
    }
}

/// Extracts scalar preview values from the first visible Cartesian series for the `DataZoom::Slider` sparkline.
///
/// # Arguments
///
/// - `&[EuvChartSeries]` - Effective chart series.
/// - `&[bool]` - Visibility flags.
/// - `Option<&EuvChartDataset>` - Optional shared dataset.
///
/// # Returns
///
/// - `Vec<f32>` - Ordered preview values.
#[must_use]
fn extract_primary_preview_values(
    series: &[EuvChartSeries],
    visible: &[bool],
    dataset: Option<&EuvChartDataset>,
) -> Vec<f32> {
    for (i, s) in series.iter().enumerate() {
        if !visible.get(i).copied().unwrap_or(true) {
            continue;
        }
        match s.get_data() {
            EuvChartSeriesData::Line(l) => {
                let vals: Vec<f32> = resolve_line_values(l, dataset)
                    .into_iter()
                    .flatten()
                    .collect();
                if !vals.is_empty() {
                    return vals;
                }
            }
            EuvChartSeriesData::Bar(b) => {
                let vals: Vec<f32> = resolve_bar_values(b, dataset)
                    .into_iter()
                    .flatten()
                    .collect();
                if !vals.is_empty() {
                    return vals;
                }
            }
            EuvChartSeriesData::Candlestick(c) => {
                let vals: Vec<f32> = c
                    .get_candles()
                    .iter()
                    .map(EuvChartOhlcPoint::get_close)
                    .collect();
                if !vals.is_empty() {
                    return vals;
                }
            }
            _ => {}
        }
    }
    Vec::new()
}

/// Renders the bottom interactive `DataZoom::Slider` track, sparkline preview, active selection range, and handles.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Scrubber bounding area.
/// - `&EuvChartState` - Active zoom percentages.
/// - `&[f32]` - Mini sparkline preview values.
/// - `ThemeTokens` - Active UI theme tokens.
///
/// # Returns
///
/// - `EuvChartSliderRects` - Interactive hit rects for left handle, right handle, and window drag.
#[must_use]
fn render_data_zoom_slider(
    dl: &mut DisplayList,
    area: Rect,
    state: &EuvChartState,
    preview: &[f32],
    tokens: ThemeTokens,
) -> EuvChartSliderRects {
    let p: ThemePalette = tokens.get_palette();
    let track: Rect = Rect::new(
        area.get_x(),
        area.get_y() + 4.0,
        area.get_width(),
        area.get_height() - 8.0,
    );
    dl.push(DrawCommand::FillRoundedRect {
        rect: track,
        color: p.get_muted(),
        radius: CornerRadius::all(4.0),
        border: Border::new(1.0, p.get_border()),
    });
    if preview.len() >= 2 {
        let min_v: f32 = preview.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v: f32 = preview.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let span: f32 = (max_v - min_v).max(1e-5);
        let mut pts: Vec<Point> = Vec::with_capacity(preview.len());
        for (i, &v) in preview.iter().enumerate() {
            let px: f32 =
                track.get_x() + track.get_width() * ((i as f32) / ((preview.len() - 1) as f32));
            let frac: f32 = ((v - min_v) / span).clamp(0.0, 1.0);
            let py: f32 =
                track.get_y() + track.get_height() - 2.0 - frac * (track.get_height() - 4.0);
            pts.push(Point::new(px, py));
        }
        draw_polyline(
            dl,
            &pts,
            p.get_muted_foreground().multiply_alpha(0.5),
            1.2,
            false,
        );
    }
    let sx: f32 = track.get_x() + track.get_width() * (state.get_zoom_start_pct() * 0.01);
    let ex: f32 = track.get_x() + track.get_width() * (state.get_zoom_end_pct() * 0.01);
    let win_rect: Rect = Rect::new(sx, track.get_y(), (ex - sx).max(8.0), track.get_height());
    dl.push(DrawCommand::FillRoundedRect {
        rect: win_rect,
        color: p.get_primary().multiply_alpha(0.24),
        radius: CornerRadius::all(4.0),
        border: Border::new(1.5, p.get_primary()),
    });
    let hw: f32 = ENGINE_SLIDER_HANDLE_W;
    let max_hx: f32 = (track.right() - hw).max(track.get_x());
    let left_vis_x: f32 = (sx - hw * 0.5).clamp(track.get_x(), max_hx);
    let right_vis_x: f32 = (ex - hw * 0.5).clamp(track.get_x(), max_hx);
    let left_vis: Rect = Rect::new(left_vis_x, area.get_y() + 1.0, hw, area.get_height() - 2.0);
    let right_vis: Rect = Rect::new(right_vis_x, area.get_y() + 1.0, hw, area.get_height() - 2.0);
    for h_rect in [left_vis, right_vis].into_iter() {
        dl.push(DrawCommand::FillRoundedRect {
            rect: h_rect,
            color: p.get_primary(),
            radius: CornerRadius::all(hw * 0.5),
            border: Border::new(1.5, p.get_card()),
        });
        let gx: f32 = h_rect.get_x() + h_rect.get_width() * 0.5;
        let grip_col: Color = p.get_primary_foreground();
        for dx in [-1.8_f32, 1.8_f32].into_iter() {
            dl.push(DrawCommand::Line {
                from: Point::new(gx + dx, h_rect.get_y() + 7.0),
                to: Point::new(gx + dx, h_rect.get_y() + h_rect.get_height() - 7.0),
                color: grip_col,
                width: 1.2,
            });
        }
    }
    let hit_w: f32 = ENGINE_SLIDER_HIT_W;
    let hit_y: f32 = area.get_y() - ENGINE_SLIDER_HIT_PAD_Y;
    let hit_h: f32 = area.get_height() + ENGINE_SLIDER_HIT_PAD_Y * 2.0;
    let left_center: f32 = left_vis.get_x() + left_vis.get_width() * 0.5;
    let right_center: f32 = right_vis.get_x() + right_vis.get_width() * 0.5;
    let gap_mid: f32 = (left_center + right_center) * 0.5;
    let left_hit_r: f32 = (left_center + hit_w * 0.5).min(gap_mid);
    let left_hit_l: f32 = (left_center - hit_w * 0.5).min(left_hit_r - 12.0);
    let right_hit_l: f32 = (right_center - hit_w * 0.5).max(gap_mid);
    let right_hit_r: f32 = (right_center + hit_w * 0.5).max(right_hit_l + 12.0);
    let left_h: Rect = Rect::new(
        left_hit_l,
        hit_y,
        (left_hit_r - left_hit_l).max(hit_w * 0.5),
        hit_h,
    );
    let right_h: Rect = Rect::new(
        right_hit_l,
        hit_y,
        (right_hit_r - right_hit_l).max(hit_w * 0.5),
        hit_h,
    );
    let hit_win: Rect = Rect::new(win_rect.get_x(), hit_y, win_rect.get_width(), hit_h);
    let hit_track: Rect = Rect::new(track.get_x(), hit_y, track.get_width(), hit_h);
    EuvChartSliderRects {
        track_rect: hit_track,
        window_rect: hit_win,
        left_handle: left_h,
        right_handle: right_h,
    }
}

/// Renders the hover `AxisPointer` (`Line`, `Shadow`, or `Cross`) across the Cartesian plot area.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `Point` - Hover pointer coordinates.
/// - `&[EuvChartDatumHit]` - Snapped datum hits.
/// - `EuvChartAxisPointerType` - Crosshair guide style.
/// - `ThemeTokens` - Active UI theme tokens.
fn render_axis_pointer(
    dl: &mut DisplayList,
    plot: Rect,
    hover: Point,
    matched: &[EuvChartDatumHit],
    pointer_type: EuvChartAxisPointerType,
    tokens: ThemeTokens,
) {
    let Some(first) = matched.first() else {
        return;
    };
    let p: ThemePalette = tokens.get_palette();
    let guide_col: Color = p.get_muted_foreground().multiply_alpha(0.65);
    let snap_x: f32 = first
        .get_anchor()
        .get_x()
        .clamp(plot.get_x(), plot.get_x() + plot.get_width());
    match pointer_type {
        EuvChartAxisPointerType::None => {}
        EuvChartAxisPointerType::Line => {
            draw_dashed_line(
                dl,
                Point::new(snap_x, plot.get_y()),
                Point::new(snap_x, plot.get_y() + plot.get_height()),
                guide_col,
                1.0,
                4.0,
                3.0,
            );
        }
        EuvChartAxisPointerType::Shadow => {
            let band_w: f32 = first
                .hit_rect_opt()
                .map(|r: Rect| (r.get_width() * 1.45).clamp(16.0, 64.0))
                .unwrap_or(28.0);
            dl.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    (snap_x - band_w * 0.5).max(plot.get_x()),
                    plot.get_y(),
                    band_w.min(plot.get_width()),
                    plot.get_height(),
                ),
                color: p.get_primary().multiply_alpha(0.10),
                radius: CornerRadius::all(2.0),
                border: Border::default(),
            });
        }
        EuvChartAxisPointerType::Cross => {
            let snap_y: f32 = hover
                .get_y()
                .clamp(plot.get_y(), plot.get_y() + plot.get_height());
            draw_dashed_line(
                dl,
                Point::new(snap_x, plot.get_y()),
                Point::new(snap_x, plot.get_y() + plot.get_height()),
                guide_col,
                1.0,
                4.0,
                3.0,
            );
            draw_dashed_line(
                dl,
                Point::new(plot.get_x(), snap_y),
                Point::new(plot.get_x() + plot.get_width(), snap_y),
                guide_col,
                1.0,
                4.0,
                3.0,
            );
        }
    }
}

/// Renders an auto-clamped floating multi-series hover tooltip card inside `bounds`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Outer chart canvas bounds for clamping.
/// - `Point` - Active hover coordinate.
/// - `&[EuvChartDatumHit]` - Matched series datums.
/// - `ThemeTokens` - Active UI theme tokens.
fn render_tooltip_card(
    dl: &mut DisplayList,
    bounds: Rect,
    hover: Point,
    matched: &[EuvChartDatumHit],
    tokens: ThemeTokens,
) {
    if matched.is_empty() {
        return;
    }
    let p: ThemePalette = tokens.get_palette();
    let g: ThemeGeometry = tokens.get_geometry();
    let header: &str = matched[0].get_category_label().as_str();
    let max_rows: usize = matched.len().min(6);
    let mut est_chars: usize = header.chars().count();
    for hit in matched[..max_rows].iter() {
        let len: usize =
            hit.get_series_name().chars().count() + hit.get_detail().chars().count() + 4;
        est_chars = est_chars.max(len);
    }
    let card_w: f32 = ((est_chars as f32) * 6.4 + 28.0)
        .clamp(112.0, ENGINE_TOOLTIP_MAX_W)
        .min((bounds.get_width() - 12.0).max(80.0));
    let header_h: f32 = if header.is_empty() { 0.0 } else { 17.0 };
    let card_h: f32 = header_h + (max_rows as f32) * 16.0 + 14.0;
    let raw_x: f32 = if hover.get_x() + 14.0 + card_w <= bounds.get_x() + bounds.get_width() - 6.0 {
        hover.get_x() + 14.0
    } else {
        hover.get_x() - card_w - 14.0
    };
    let card_x: f32 = raw_x.clamp(
        bounds.get_x() + 6.0,
        (bounds.get_x() + bounds.get_width() - card_w - 6.0).max(bounds.get_x() + 6.0),
    );
    let card_y: f32 = (hover.get_y() - card_h * 0.5).clamp(
        bounds.get_y() + 6.0,
        (bounds.get_y() + bounds.get_height() - card_h - 6.0).max(bounds.get_y() + 6.0),
    );
    let card_rect: Rect = Rect::new(card_x, card_y, card_w, card_h);
    let rad: CornerRadius = CornerRadius::all(g.get_radius_md());
    dl.push(DrawCommand::BoxShadow {
        rect: card_rect,
        radius: rad,
        shadow: g.get_shadow_md(),
    });
    dl.push(DrawCommand::FillRoundedRect {
        rect: card_rect,
        color: p.get_card().multiply_alpha(0.96),
        radius: rad,
        border: Border::new(1.0, p.get_border()),
    });
    let mut cy: f32 = card_y + 7.0;
    if !header.is_empty() {
        draw_label(
            dl,
            Rect::new(card_x + 9.0, cy, card_w - 18.0, 14.0),
            header.to_string(),
            10.5,
            FontWeight::SemiBold,
            TextAlign::Left,
            p.get_foreground(),
        );
        cy += header_h;
    }
    for hit in matched[..max_rows].iter() {
        dl.push(DrawCommand::Circle {
            center: Point::new(card_x + 13.0, cy + 6.5),
            radius: 3.5,
            color: hit.get_color(),
        });
        let name_w: f32 = ((card_w - 26.0) * 0.56).max(32.0);
        let val_w: f32 = (card_w - 26.0 - name_w).max(28.0);
        draw_label(
            dl,
            Rect::new(card_x + 21.0, cy, name_w, 14.0),
            hit.get_series_name().clone(),
            10.0,
            FontWeight::Normal,
            TextAlign::Left,
            p.get_muted_foreground(),
        );
        draw_label(
            dl,
            Rect::new(card_x + 21.0 + name_w, cy, val_w, 14.0),
            hit.get_detail().clone(),
            10.0,
            FontWeight::SemiBold,
            TextAlign::Right,
            p.get_foreground(),
        );
        cy += 16.0;
    }
}
