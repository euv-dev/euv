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
pub(crate) fn render_echart_to_display_list(
    option: &EuvChartOption,
    state: &EuvChartState,
    bounds: Rect,
    tokens: ThemeTokens,
    display_list: &mut DisplayList,
) -> EuvChartRenderResult {
    render_echart_in_viewport(option, state, bounds, bounds, tokens, display_list)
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
pub(crate) fn render_echart_in_viewport(
    option: &EuvChartOption,
    state: &EuvChartState,
    bounds: Rect,
    visible_viewport: Rect,
    tokens: ThemeTokens,
    display_list: &mut DisplayList,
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
    display_list.push(DrawCommand::PushClip(vis));
    let theme_palette: ThemePalette = tokens.get_palette();
    let bg: Color = option
        .background_opt()
        .unwrap_or_else(|| theme_palette.get_card());
    if let Some(explicit_background) = option.background_opt() {
        let bottom_radius: f32 = tokens.get_geometry().get_radius_lg();
        let chart_corner_radius: CornerRadius =
            CornerRadius::new(0.0, 0.0, bottom_radius, bottom_radius);
        display_list.push(DrawCommand::FillRoundedRect {
            rect: bounds,
            color: explicit_background,
            radius: chart_corner_radius,
            border: Border::default(),
        });
    }
    let palette: Vec<Color> = option.resolved_palette(tokens);
    let effective_series: Vec<EuvChartSeries> =
        EuvChartState::apply_magic_type(option.get_series(), state.get_magic_type());
    let visible: Vec<bool> = effective_series
        .iter()
        .map(|source_val: &EuvChartSeries| state.is_series_visible(source_val.get_name().as_str()))
        .collect();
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
    let mut occupied_init: OccupiedLabels = OccupiedLabels::default();
    let region: ChartRegionLayout = ChartRegionSolver::solve(
        option,
        bounds,
        vis,
        (&effective_series, &visible),
        &palette,
        visual_eval.as_ref(),
        &mut occupied_init,
    );
    let occupied_cell: RefCell<OccupiedLabels> = RefCell::new(occupied_init);
    let content: Rect = region.get_content_rect();
    if let Some(vm_layout) = region.visual_map_ref()
        && let Some(eval) = visual_eval.as_ref()
    {
        paint_visual_map_layout(display_list, vm_layout, eval, tokens);
    }
    let frame: ChartDrawFrame<'_> = ChartDrawFrame::new(
        tokens,
        palette.as_slice(),
        visual_eval.as_ref(),
        option.dataset_opt(),
        state.hover_pos_opt(),
        state.selected_pie_slice_opt(),
        &occupied_cell,
    );
    let mut plot_rect: Rect = content;
    let mut cartesian_rendered: bool = false;
    if let Some(geo) = option.geo_opt() {
        render_geo_system(
            display_list,
            plot_rect,
            geo,
            &effective_series,
            &visible,
            &frame,
            result.get_mut_hits(),
        );
    } else if effective_series.iter().any(|scale_val: &EuvChartSeries| {
        matches!(scale_val.get_data(), EuvChartSeriesData::GeoMap(_))
    }) {
        let default_geo: EuvChartGeo = EuvChartGeo::default();
        render_geo_system(
            display_list,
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
            display_list,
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
            display_list,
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
            display_list,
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
        for (s_i, series_item) in effective_series.iter().enumerate() {
            if !visible[s_i] {
                continue;
            }
            if let EuvChartSeriesData::Heatmap(hm) = series_item.get_data()
                && hm.get_coordinate_system() == EuvChartCoordinateSystem::Calendar
            {
                let meta: SeriesMeta<'_> = SeriesMeta::new(
                    s_i,
                    series_item.get_name().as_str(),
                    series_item
                        .color_opt()
                        .unwrap_or(palette[s_i % palette.len().max(1)]),
                );
                render_calendar_heatmap(
                    display_list,
                    plot_rect,
                    cal,
                    meta,
                    hm,
                    (&eval_fallback, &frame),
                    result.get_mut_hits(),
                );
            }
        }
    }
    for (s_i, text_slice) in effective_series.iter().enumerate() {
        if !visible[s_i] {
            continue;
        }
        let meta: SeriesMeta<'_> = SeriesMeta::new(
            s_i,
            text_slice.get_name().as_str(),
            text_slice
                .color_opt()
                .unwrap_or(palette[s_i % palette.len().max(1)]),
        );
        match text_slice.get_data() {
            EuvChartSeriesData::Pie(pie) => {
                render_pie_series(
                    display_list,
                    plot_rect,
                    meta,
                    pie,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Gauge(green_val) => {
                render_gauge_series(
                    display_list,
                    plot_rect,
                    meta,
                    green_val,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Sunburst(sun) => {
                render_sunburst_series(
                    display_list,
                    plot_rect,
                    meta,
                    sun,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Funnel(fun) => {
                render_funnel_series(
                    display_list,
                    plot_rect,
                    meta,
                    fun,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Treemap(tm) => {
                render_treemap_series(
                    display_list,
                    plot_rect,
                    meta,
                    tm,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Sankey(sk) => {
                render_sankey_series(
                    display_list,
                    plot_rect,
                    meta,
                    sk,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Graph(gr) => {
                render_graph_series(
                    display_list,
                    plot_rect,
                    meta,
                    gr,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Tree(transform_val) => {
                render_tree_series(
                    display_list,
                    plot_rect,
                    meta,
                    transform_val,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Parallel(pr) => {
                render_parallel_series(
                    display_list,
                    plot_rect,
                    meta,
                    pr,
                    &frame,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::ThemeRiver(object_transform) => {
                render_themeriver_series(
                    display_list,
                    plot_rect,
                    meta,
                    object_transform,
                    &frame,
                    result.get_mut_hits(),
                );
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
        plot_rect = render_cartesian_subplots(display_list, content, sub_in, &frame, &mut result);
    }
    result.set_plot_rect(plot_rect);
    if let Some(title_block) = region.title_ref() {
        paint_title_block(display_list, title_block, tokens);
    }
    if let Some(leg_layout) = region.legend_ref() {
        paint_legend_layout(
            display_list,
            leg_layout,
            tokens,
            result.get_mut_legend_hits(),
        );
    }
    if let Some(s_rect) = region.slider_rect_opt() {
        let preview_vals: Vec<f32> =
            extract_primary_preview_values(&effective_series, &visible, option.dataset_opt());
        let slider_geom: EuvChartSliderRects =
            render_data_zoom_slider(display_list, s_rect, state, &preview_vals, tokens);
        result.set_slider_rects(Some(slider_geom));
    }
    result.set_cartesian_rendered(cartesian_rendered);
    let matched: Vec<EuvChartDatumHit> =
        render_echart_hover_overlay(option, state, &result, vis, tokens, display_list);
    if !matched.is_empty() {
        result.set_active_tooltip_hits(matched);
    }
    display_list.push(DrawCommand::PopClip);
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
    display_list: &mut DisplayList,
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
        display_list.push(DrawCommand::PushClip(vis));
        if cartesian_rendered {
            let ptr_clip: Rect = base_res.get_plot_rect().intersect(vis).unwrap_or(vis);
            if ptr_clip.get_width() > 0.5 && ptr_clip.get_height() > 0.5 {
                render_axis_pointer(
                    display_list,
                    ptr_clip,
                    hover,
                    &matched,
                    tip.get_axis_pointer(),
                    tokens,
                );
            }
        }
        render_tooltip_card(display_list, vis, hover, &matched, tokens);
        display_list.push(DrawCommand::PopClip);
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
pub(crate) fn apply_magic_type(
    series: &[EuvChartSeries],
    magic: EuvChartMagicType,
) -> Vec<EuvChartSeries> {
    if magic == EuvChartMagicType::Default {
        return series.to_vec();
    }
    let mut out: Vec<EuvChartSeries> = Vec::with_capacity(series.len());
    for source_val in series.iter() {
        let mut next: EuvChartSeries = source_val.clone();
        match (magic, source_val.get_data()) {
            (EuvChartMagicType::Line, EuvChartSeriesData::Bar(blue_val))
                if blue_val.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let mut line: EuvChartLineSeries =
                    EuvChartLineSeries::from_nullable(blue_val.get_values().clone())
                        .axes(blue_val.get_x_axis_index(), blue_val.get_y_axis_index());
                if let Some(enc) = blue_val.encode_opt() {
                    line = line.encode(enc.clone());
                }
                next.set_data(EuvChartSeriesData::Line(line));
            }
            (EuvChartMagicType::Bar, EuvChartSeriesData::Line(line_item))
                if line_item.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
                    && line_item.get_xy_points().is_empty() =>
            {
                let mut bar: EuvChartBarSeries = EuvChartBarSeries::default();
                bar.set_values(line_item.get_values().clone());
                bar.set_x_axis_index(line_item.get_x_axis_index());
                bar.set_y_axis_index(line_item.get_y_axis_index());
                if let Some(enc) = line_item.encode_opt() {
                    bar = bar.encode(enc.clone());
                }
                next.set_data(EuvChartSeriesData::Bar(bar));
            }
            (EuvChartMagicType::Stack, EuvChartSeriesData::Line(left_val))
                if left_val.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let mut stacked: EuvChartLineSeries = left_val.clone();
                if stacked.stack_opt().is_none() {
                    stacked.set_stack(Some(ENGINE_MAGIC_STACK_KEY.to_string()));
                }
                if stacked.get_area_opacity() < 0.05 {
                    stacked.set_area_opacity(0.24);
                }
                next.set_data(EuvChartSeriesData::Line(stacked));
            }
            (EuvChartMagicType::Stack, EuvChartSeriesData::Bar(byte_val))
                if byte_val.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let mut stacked: EuvChartBarSeries = byte_val.clone();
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
pub(crate) fn hit_test_chart(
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
            best.map(|(_, height_val): (f32, &EuvChartDatumHit)| vec![height_val.clone()])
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
pub(crate) fn extract_data_view_table(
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
                .map(|char_item: &EuvChartCell| match char_item {
                    EuvChartCell::Text(source_val) => source_val.clone(),
                    EuvChartCell::Number(item_val) => format_chart_number(*item_val, ""),
                    EuvChartCell::Null => "-".to_string(),
                })
                .collect();
            rows.push(cells);
        }
        return EuvChartDataViewTable { headers, rows };
    }
    let series: Vec<EuvChartSeries> =
        EuvChartState::apply_magic_type(option.get_series(), state.get_magic_type());
    let mut headers: Vec<String> = vec![ENGINE_COL_CATEGORY.to_string()];
    let mut rows: Vec<Vec<String>> = Vec::new();
    let x_cats: Vec<String> = option
        .get_x_axes()
        .first()
        .map(|ax: &EuvChartAxis| ax.get_categories().clone())
        .unwrap_or_default();
    let mut cat_series_indices: Vec<usize> = Vec::new();
    for (item_index, scale_val) in series.iter().enumerate() {
        if !state.is_series_visible(scale_val.get_name().as_str()) {
            continue;
        }
        if matches!(
            scale_val.get_data(),
            EuvChartSeriesData::Line(_)
                | EuvChartSeriesData::Bar(_)
                | EuvChartSeriesData::PictorialBar(_)
        ) {
            headers.push(scale_val.get_name().clone());
            cat_series_indices.push(item_index);
        }
    }
    if !cat_series_indices.is_empty() {
        let mut max_len: usize = x_cats.len();
        for &si in cat_series_indices.iter() {
            let len: usize = match series[si].get_data() {
                EuvChartSeriesData::Line(line_item) => line_item
                    .get_values()
                    .len()
                    .max(line_item.get_xy_points().len()),
                EuvChartSeriesData::Bar(blue_val) => blue_val.get_values().len(),
                EuvChartSeriesData::PictorialBar(point_val) => point_val.get_values().len(),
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
                    EuvChartSeriesData::Line(left_val) => left_val
                        .get_values()
                        .get(r_i)
                        .and_then(|tex_v: &Option<f32>| *tex_v)
                        .or_else(|| {
                            left_val
                                .get_xy_points()
                                .get(r_i)
                                .map(|palette_val: &(f32, f32)| palette_val.1)
                        })
                        .map(|bary_v: f32| format_chart_number(bary_v, ""))
                        .unwrap_or_else(|| "-".to_string()),
                    EuvChartSeriesData::Bar(byte_val) => byte_val
                        .get_values()
                        .get(r_i)
                        .and_then(|sample_val: &Option<f32>| *sample_val)
                        .map(|item_val_primary: f32| format_chart_number(item_val_primary, ""))
                        .unwrap_or_else(|| "-".to_string()),
                    EuvChartSeriesData::PictorialBar(pixel_slice) => pixel_slice
                        .get_values()
                        .get(r_i)
                        .map(|item_val_secondary: &f32| {
                            format_chart_number(*item_val_secondary, "")
                        })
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
    for series_item in series.iter() {
        if !state.is_series_visible(series_item.get_name().as_str()) {
            continue;
        }
        match series_item.get_data() {
            EuvChartSeriesData::Pie(pie) => {
                for sl in pie.get_slices().iter() {
                    rows.push(vec![
                        series_item.get_name().clone(),
                        sl.get_name().clone(),
                        format_chart_number(sl.get_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Funnel(fun) => {
                for node_style in fun.get_stages().iter() {
                    rows.push(vec![
                        series_item.get_name().clone(),
                        node_style.get_name().clone(),
                        format_chart_number(node_style.get_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Gauge(green_val) => {
                rows.push(vec![
                    series_item.get_name().clone(),
                    green_val.get_title().clone(),
                    format!(
                        "{}{}",
                        format_chart_number(green_val.get_value(), ""),
                        green_val.get_unit()
                    ),
                ]);
            }
            EuvChartSeriesData::GeoMap(gm) => {
                for delta_val in gm.get_data().iter() {
                    rows.push(vec![
                        series_item.get_name().clone(),
                        delta_val.get_region_name().clone(),
                        format_chart_number(delta_val.get_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Candlestick(cs) => {
                for (outer_index, color_item) in cs.get_candles().iter().enumerate() {
                    let text_value: String = x_cats
                        .get(outer_index)
                        .cloned()
                        .unwrap_or_else(|| format!("{}", outer_index + 1));
                    rows.push(vec![
                        series_item.get_name().clone(),
                        text_value,
                        format!(
                            "O:{} C:{} L:{} H:{}",
                            format_chart_number(color_item.get_open(), ""),
                            format_chart_number(color_item.get_close(), ""),
                            format_chart_number(color_item.get_low(), ""),
                            format_chart_number(color_item.get_high(), ""),
                        ),
                    ]);
                }
            }
            EuvChartSeriesData::Scatter(scale_factor)
            | EuvChartSeriesData::EffectScatter(scale_factor) => {
                for (step_index, sample_point) in scale_factor.get_points().iter().enumerate() {
                    let label_str: String = if sample_point.get_label().is_empty() {
                        format!("#{}", step_index + 1)
                    } else {
                        sample_point.get_label().clone()
                    };
                    rows.push(vec![
                        series_item.get_name().clone(),
                        label_str,
                        format!(
                            "({}, {})",
                            format_chart_number(sample_point.get_x(), ""),
                            format_chart_number(sample_point.get_y(), "")
                        ),
                    ]);
                }
            }
            EuvChartSeriesData::Radar(rs) => {
                for item in rs.get_items().iter() {
                    let sum: f32 = item.get_values().iter().copied().sum();
                    rows.push(vec![
                        series_item.get_name().clone(),
                        item.get_name().clone(),
                        format_chart_number(sum, ""),
                    ]);
                }
            }
            EuvChartSeriesData::Treemap(tm) => {
                for node in tm.get_nodes().iter() {
                    rows.push(vec![
                        series_item.get_name().clone(),
                        node.get_name().clone(),
                        format_chart_number(node.total_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Sunburst(sb) => {
                for node in sb.get_nodes().iter() {
                    rows.push(vec![
                        series_item.get_name().clone(),
                        node.get_name().clone(),
                        format_chart_number(node.total_value(), ""),
                    ]);
                }
            }
            EuvChartSeriesData::Sankey(sk) => {
                for lk in sk.get_links().iter() {
                    rows.push(vec![
                        series_item.get_name().clone(),
                        format!("{} -> {}", lk.get_source(), lk.get_target()),
                        format_chart_number(lk.get_value(), ""),
                    ]);
                }
            }
            _ => {
                rows.push(vec![
                    series_item.get_name().clone(),
                    "-".to_string(),
                    "-".to_string(),
                ]);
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
    for source_val in series.iter() {
        let is_cart: bool = match source_val.get_data() {
            EuvChartSeriesData::Line(line_item) => {
                line_item.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
            }
            EuvChartSeriesData::Bar(blue_val) => {
                blue_val.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
            }
            EuvChartSeriesData::Scatter(scale_factor)
            | EuvChartSeriesData::EffectScatter(scale_factor) => {
                scale_factor.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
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
    series.iter().any(|source_val: &EuvChartSeries| {
        matches!(
            source_val.get_data(),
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
    for (item_index, source_val) in series.iter().enumerate() {
        if !visible.get(item_index).copied().unwrap_or(true) {
            continue;
        }
        match source_val.get_data() {
            EuvChartSeriesData::Heatmap(hm) => {
                for char_item in hm.get_cells().iter() {
                    lo = lo.min(char_item.get_value());
                    hi = hi.max(char_item.get_value());
                }
            }
            EuvChartSeriesData::GeoMap(gm) => {
                for delta_val in gm.get_data().iter() {
                    lo = lo.min(delta_val.get_value());
                    hi = hi.max(delta_val.get_value());
                }
            }
            EuvChartSeriesData::Scatter(scale_factor)
            | EuvChartSeriesData::EffectScatter(scale_factor) => {
                for sample_point in scale_factor.get_points().iter() {
                    let item_val: f32 = sample_point.value_opt().unwrap_or(sample_point.get_y());
                    lo = lo.min(item_val);
                    hi = hi.max(item_val);
                }
            }
            EuvChartSeriesData::Parallel(pr) => {
                for red_val in pr.get_rows().iter() {
                    if let Some(&tex_v) = red_val.get_values().last() {
                        lo = lo.min(tex_v);
                        hi = hi.max(tex_v);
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

/// Resolves the top-right toolbox reservation rectangle when a visible toolbox shares the top header band with a title.
///
/// # Arguments
///
/// - `Option<&EuvChartToolbox>` - Optional toolbox configuration.
/// - `f32` - Left chrome origin X in logical pixels.
/// - `f32` - Available chrome width in logical pixels.
/// - `f32` - Top chrome origin Y in logical pixels.
///
/// # Returns
///
/// - `Option<Rect>` - Reserved toolbox bounds on the top-right, or `None` when hidden.
#[must_use]
pub(crate) fn resolve_toolbox_reservation(
    toolbox_opt: Option<&EuvChartToolbox>,
    chrome_x: f32,
    chrome_w: f32,
    top_y: f32,
) -> Option<Rect> {
    let tb: &EuvChartToolbox = toolbox_opt?;
    if !tb.get_show() {
        return None;
    }
    let btn_count: usize = usize::from(tb.get_restore())
        + usize::from(tb.get_magic_type())
        + usize::from(tb.get_data_view())
        + usize::from(tb.get_fullscreen());
    if btn_count == 0 {
        return None;
    }
    let raw_w: f32 = (btn_count as f32) * ENGINE_TOOLBOX_BUTTON_PITCH + 4.0;
    let tb_w: f32 = raw_w.min((chrome_w * 0.44).max(36.0));
    Some(Rect::new(
        chrome_x + chrome_w - tb_w,
        top_y,
        tb_w,
        ENGINE_TOOLBOX_HEIGHT,
    ))
}

/// Resolves exact measured, truncation-safe bounding rectangles for chart Title and Subtitle strictly clear of Toolbox.
///
/// # Arguments
///
/// - `&EuvChartTitle` - Title configuration.
/// - `f32` - Left chrome origin X in logical pixels.
/// - `f32` - Full available chrome width in logical pixels.
/// - `f32` - Top Y origin in logical pixels.
/// - `f32` - Right-side width reserved for a co-located Toolbox (`0.0` when absent).
///
/// # Returns
///
/// - `ResolvedTitleBlock` - Measured non-overlapping title and subtitle geometry.
#[must_use]
pub(crate) fn resolve_title_block(
    title: &EuvChartTitle,
    chrome_x: f32,
    chrome_w: f32,
    top_y: f32,
    toolbox_reserve_w: f32,
) -> ResolvedTitleBlock {
    let align: TextAlign = match title.get_align() {
        EuvChartAlign::Left => TextAlign::Left,
        EuvChartAlign::Center => TextAlign::Center,
        EuvChartAlign::Right => TextAlign::Right,
    };
    let avail_w: f32 = (chrome_w - toolbox_reserve_w).max(48.0);
    let max_right: f32 = chrome_x + avail_w;
    let title_h: f32 = measure_chart_text_height(13.5);
    let sub_h: f32 = measure_chart_text_height(10.5);
    let mut cur_y: f32 = top_y;
    let (title_text, title_rect): (String, Rect) = if !title.get_text().is_empty() {
        let fitted: String = fit_chart_text_to_width(
            title.get_text().as_str(),
            avail_w,
            13.5,
            FontWeight::SemiBold,
        )
        .unwrap_or_default();
        if fitted.is_empty() {
            (String::new(), Rect::default())
        } else {
            let box_w: f32 = measure_chart_text_size(fitted.as_str(), 13.5, FontWeight::SemiBold)
                .get_width()
                .min(avail_w);
            let tx: f32 = match align {
                TextAlign::Left => chrome_x,
                TextAlign::Right => (max_right - box_w).max(chrome_x),
                TextAlign::Center => {
                    let centered: f32 = chrome_x + (chrome_w - box_w) * 0.5;
                    centered.clamp(chrome_x, (max_right - box_w).max(chrome_x))
                }
            };
            let rect: Rect = Rect::new(tx, cur_y, box_w, title_h);
            cur_y = rect.bottom() + 3.0;
            (fitted, rect)
        }
    } else {
        (String::new(), Rect::default())
    };
    let (subtext, subtext_rect): (String, Rect) = if !title.get_subtext().is_empty() {
        let fitted: String = fit_chart_text_to_width(
            title.get_subtext().as_str(),
            avail_w,
            10.5,
            FontWeight::Normal,
        )
        .unwrap_or_default();
        if fitted.is_empty() {
            (String::new(), Rect::default())
        } else {
            let box_w: f32 = measure_chart_text_size(fitted.as_str(), 10.5, FontWeight::Normal)
                .get_width()
                .min(avail_w);
            let sx: f32 = match align {
                TextAlign::Left => chrome_x,
                TextAlign::Right => (max_right - box_w).max(chrome_x),
                TextAlign::Center => {
                    let centered: f32 = chrome_x + (chrome_w - box_w) * 0.5;
                    centered.clamp(chrome_x, (max_right - box_w).max(chrome_x))
                }
            };
            let rect: Rect = Rect::new(sx, cur_y, box_w, sub_h);
            cur_y = rect.bottom();
            (fitted, rect)
        }
    } else {
        (String::new(), Rect::default())
    };
    let total_h: f32 = (cur_y - top_y).max(title_h);
    ResolvedTitleBlock {
        title_text,
        title_rect,
        subtext,
        subtext_rect,
        align,
        block_rect: Rect::new(chrome_x, top_y, avail_w, total_h),
    }
}

/// Measures and lays out multi-row or vertical-column legend chips strictly outside `remaining`.
///
/// # Arguments
///
/// - `Rect` - Current remaining inner rectangle.
/// - `(f32, f32)` - Tuple `(vis_chrome_x, vis_chrome_w)` inside the visible scroll viewport.
/// - `&EuvChartLegend` - Legend configuration.
/// - `(&[EuvChartSeries], &[bool])` - Effective chart series and visibility flags.
/// - `&[Color]` - Resolved categorical color palette.
///
/// # Returns
///
/// - `(Option<ResolvedLegendLayout>, Rect)` - Tuple `(optional_legend_layout, updated_remaining)`.
#[must_use]
pub(crate) fn resolve_legend_layout(
    remaining: Rect,
    vis_chrome: (f32, f32),
    legend: &EuvChartLegend,
    series_vis: (&[EuvChartSeries], &[bool]),
    palette: &[Color],
) -> (Option<ResolvedLegendLayout>, Rect) {
    let (series, visible): (&[EuvChartSeries], &[bool]) = series_vis;
    let entries: Vec<(usize, String, Color, bool)> =
        build_legend_entries(legend, series, visible, palette);
    if entries.is_empty() {
        return (None, remaining);
    }
    let (vis_x, vis_w): (f32, f32) = vis_chrome;
    let dock_x: f32 = vis_x.max(remaining.get_x());
    let dock_right: f32 = (vis_x + vis_w).min(remaining.right());
    let dock_w: f32 = (dock_right - dock_x).max(24.0);
    let text_h: f32 = measure_chart_text_height(10.0);
    let pos: EuvChartPosition = legend.get_position();
    match pos {
        EuvChartPosition::Top | EuvChartPosition::Bottom => {
            let max_rows: usize =
                (((remaining.get_height() * 0.36) / ENGINE_LEGEND_ROW_H).floor() as usize).max(1);
            let mut row_x: f32 = dock_x;
            let mut row_idx: usize = 0;
            let mut staged: Vec<LegendChipDraft> = Vec::with_capacity(entries.len());
            for (s_idx, name, col, is_vis) in entries.into_iter() {
                let max_text_w: f32 = (dock_w - 20.0).max(16.0);
                let Some(disp) =
                    fit_chart_text_to_width(name.as_str(), max_text_w, 10.0, FontWeight::Medium)
                else {
                    continue;
                };
                let text_w: f32 = measure_chart_text_size(disp.as_str(), 10.0, FontWeight::Medium)
                    .get_width()
                    .min(max_text_w);
                let chip_w: f32 = (16.0 + text_w + 4.0).min(dock_w);
                if row_x + chip_w > dock_right + 0.1 && row_x > dock_x {
                    row_idx += 1;
                    if row_idx >= max_rows {
                        break;
                    }
                    row_x = dock_x;
                }
                staged.push(LegendChipDraft {
                    series_index: s_idx,
                    name,
                    display_text: disp,
                    color: col,
                    visible: is_vis,
                    row_x,
                    row_idx,
                    chip_w,
                });
                row_x += chip_w + 8.0;
            }
            if staged.is_empty() {
                return (None, remaining);
            }
            let used_rows: usize = staged
                .iter()
                .map(|item: &LegendChipDraft| item.get_row_idx() + 1)
                .max()
                .unwrap_or(1);
            let total_h: f32 = (used_rows as f32) * ENGINE_LEGEND_ROW_H + 2.0;
            let start_y: f32 = if pos == EuvChartPosition::Top {
                remaining.get_y()
            } else {
                (remaining.bottom() - total_h).max(remaining.get_y())
            };
            let mut chips: Vec<ResolvedLegendChip> = Vec::with_capacity(staged.len());
            for item in staged.into_iter() {
                let cx: f32 = item.get_row_x();
                let r_i: usize = item.get_row_idx();
                let cw: f32 = item.get_chip_w();
                let series_index: usize = item.get_series_index();
                let color: Color = item.get_color();
                let visible: bool = item.get_visible();
                let cy: f32 = start_y + (r_i as f32) * ENGINE_LEGEND_ROW_H;
                let chip_rect: Rect = Rect::new(cx, cy, cw, 18.0);
                let swatch_rect: Rect = Rect::new(cx + 2.0, cy + 5.0, 10.0, 8.0);
                let text_rect: Rect = Rect::new(
                    cx + 16.0,
                    cy + ((18.0 - text_h) * 0.5).max(1.0),
                    (cw - 18.0).max(4.0),
                    text_h,
                );
                chips.push(ResolvedLegendChip {
                    series_index,
                    name: item.name,
                    display_text: item.display_text,
                    color,
                    visible,
                    chip_rect,
                    swatch_rect,
                    text_rect,
                });
            }
            let next_rem: Rect = if pos == EuvChartPosition::Top {
                let next_y: f32 =
                    (start_y + total_h + ENGINE_REGION_GAP).min(remaining.bottom() - 20.0);
                Rect::new(
                    remaining.get_x(),
                    next_y,
                    remaining.get_width(),
                    (remaining.bottom() - next_y).max(20.0),
                )
            } else {
                let next_h: f32 = (start_y - ENGINE_REGION_GAP - remaining.get_y()).max(20.0);
                Rect::new(
                    remaining.get_x(),
                    remaining.get_y(),
                    remaining.get_width(),
                    next_h,
                )
            };
            (Some(ResolvedLegendLayout { chips }), next_rem)
        }
        EuvChartPosition::Left | EuvChartPosition::Right => {
            let max_side_w: f32 = ENGINE_LEGEND_SIDE_W.min((dock_w * 0.32).max(52.0));
            let mut max_needed_w: f32 = 52.0;
            for (_, name, _, _) in entries.iter() {
                let w: f32 = measure_chart_text_size(name.as_str(), 10.0, FontWeight::Medium)
                    .get_width()
                    + 20.0;
                max_needed_w = max_needed_w.max(w);
            }
            let side_w: f32 = max_needed_w.min(max_side_w).max(48.0);
            let start_x: f32 = if pos == EuvChartPosition::Left {
                dock_x
            } else {
                (dock_right - side_w).max(dock_x)
            };
            let mut chips: Vec<ResolvedLegendChip> = Vec::with_capacity(entries.len());
            for (idx, (s_idx, name, col, is_vis)) in entries.into_iter().enumerate() {
                let cy: f32 = remaining.get_y() + (idx as f32) * ENGINE_LEGEND_ROW_H;
                if cy + 18.0 > remaining.bottom() {
                    break;
                }
                let avail_txt_w: f32 = (side_w - 18.0).max(16.0);
                let Some(disp) =
                    fit_chart_text_to_width(name.as_str(), avail_txt_w, 10.0, FontWeight::Medium)
                else {
                    continue;
                };
                let text_w: f32 = measure_chart_text_size(disp.as_str(), 10.0, FontWeight::Medium)
                    .get_width()
                    .min(avail_txt_w);
                let chip_rect: Rect = Rect::new(start_x, cy, side_w, 18.0);
                let swatch_rect: Rect = Rect::new(start_x + 2.0, cy + 5.0, 10.0, 8.0);
                let text_rect: Rect = Rect::new(
                    start_x + 16.0,
                    cy + ((18.0 - text_h) * 0.5).max(1.0),
                    text_w.max(4.0),
                    text_h,
                );
                chips.push(ResolvedLegendChip {
                    series_index: s_idx,
                    name,
                    display_text: disp,
                    color: col,
                    visible: is_vis,
                    chip_rect,
                    swatch_rect,
                    text_rect,
                });
            }
            if chips.is_empty() {
                return (None, remaining);
            }
            let next_rem: Rect = if pos == EuvChartPosition::Left {
                let next_x: f32 =
                    (start_x + side_w + ENGINE_REGION_GAP + 2.0).min(remaining.right() - 20.0);
                Rect::new(
                    next_x,
                    remaining.get_y(),
                    (remaining.right() - next_x).max(20.0),
                    remaining.get_height(),
                )
            } else {
                let next_w: f32 = (start_x - ENGINE_REGION_GAP - 2.0 - remaining.get_x()).max(20.0);
                Rect::new(
                    remaining.get_x(),
                    remaining.get_y(),
                    next_w,
                    remaining.get_height(),
                )
            };
            (Some(ResolvedLegendLayout { chips }), next_rem)
        }
    }
}

/// Measures and lays out continuous or piecewise `EuvChartVisualMap` chrome along any edge (`Top`, `Bottom`, `Left`, `Right`).
///
/// # Arguments
///
/// - `Rect` - Current remaining inner rectangle.
/// - `(f32, f32)` - Tuple `(vis_chrome_x, vis_chrome_w)` inside the visible scroll viewport.
/// - `&EuvChartVisualMap` - Visual-map configuration.
/// - `&EuvChartVisualEvaluator` - Resolved visual-map color evaluator.
///
/// # Returns
///
/// - `(ResolvedVisualMapLayout, Rect)` - Tuple `(resolved_visual_map_layout, updated_remaining)`.
#[must_use]
pub(crate) fn resolve_visual_map_layout(
    remaining: Rect,
    vis_chrome: (f32, f32),
    vm: &EuvChartVisualMap,
    eval: &EuvChartVisualEvaluator,
) -> (ResolvedVisualMapLayout, Rect) {
    let (vis_x, vis_w): (f32, f32) = vis_chrome;
    let dock_x: f32 = vis_x.max(remaining.get_x());
    let dock_right: f32 = (vis_x + vis_w).min(remaining.right());
    let dock_w: f32 = (dock_right - dock_x).max(24.0);
    let pos: EuvChartPosition = vm.get_position();
    let kind: EuvChartVisualMapKind = vm.get_kind();
    let lbl_h: f32 = measure_chart_text_height(9.0);
    match (kind, pos) {
        (EuvChartVisualMapKind::Continuous, EuvChartPosition::Top | EuvChartPosition::Bottom) => {
            let min_text: String = format_chart_number(eval.get_min(), "");
            let max_text: String = format_chart_number(eval.get_max(), "");
            let min_w: f32 =
                measure_chart_text_size(min_text.as_str(), 9.0, FontWeight::Medium).get_width();
            let max_w: f32 =
                measure_chart_text_size(max_text.as_str(), 9.0, FontWeight::Medium).get_width();
            let gap: f32 = 6.0;
            let bar_w: f32 = (dock_w - min_w - max_w - gap * 2.0)
                .clamp(48.0, 180.0)
                .min((dock_w - min_w - max_w - gap * 2.0).max(24.0));
            let total_w: f32 = (min_w + gap + bar_w + gap + max_w).min(dock_w);
            let start_x: f32 = dock_x + ((dock_w - total_w) * 0.5).max(0.0);
            let bar_h: f32 = ENGINE_VISUAL_BAR_HEIGHT.max(lbl_h + 4.0);
            let strip_y: f32 = if pos == EuvChartPosition::Top {
                remaining.get_y()
            } else {
                (remaining.bottom() - bar_h).max(remaining.get_y())
            };
            let text_y: f32 = strip_y + ((bar_h - lbl_h) * 0.5).max(1.0);
            let grad_x: f32 = start_x + min_w + gap;
            let grad_y: f32 = strip_y + ((bar_h - 10.0) * 0.5).max(2.0);
            let min_rect: Rect = Rect::new(start_x, text_y, min_w, lbl_h);
            let bar_rect: Rect = Rect::new(grad_x, grad_y, bar_w, 10.0);
            let max_x: f32 = grad_x + bar_w + gap;
            let max_rect: Rect = Rect::new(
                max_x,
                text_y,
                max_w.min((dock_right - max_x).max(8.0)),
                lbl_h,
            );
            let next_rem: Rect = if pos == EuvChartPosition::Top {
                let next_y: f32 =
                    (strip_y + bar_h + ENGINE_REGION_GAP).min(remaining.bottom() - 20.0);
                Rect::new(
                    remaining.get_x(),
                    next_y,
                    remaining.get_width(),
                    (remaining.bottom() - next_y).max(20.0),
                )
            } else {
                let next_h: f32 = (strip_y - ENGINE_REGION_GAP - remaining.get_y()).max(20.0);
                Rect::new(
                    remaining.get_x(),
                    remaining.get_y(),
                    remaining.get_width(),
                    next_h,
                )
            };
            (
                ResolvedVisualMapLayout {
                    kind,
                    vertical: false,
                    bar_rect,
                    min_text,
                    min_rect,
                    max_text,
                    max_rect,
                    pieces: Vec::new(),
                },
                next_rem,
            )
        }
        (EuvChartVisualMapKind::Continuous, EuvChartPosition::Left | EuvChartPosition::Right) => {
            let min_text: String = format_chart_number(eval.get_min(), "");
            let max_text: String = format_chart_number(eval.get_max(), "");
            let min_w: f32 =
                measure_chart_text_size(min_text.as_str(), 9.0, FontWeight::Medium).get_width();
            let max_w: f32 =
                measure_chart_text_size(max_text.as_str(), 9.0, FontWeight::Medium).get_width();
            let col_w: f32 = min_w.max(max_w).max(28.0).min((dock_w * 0.24).max(28.0));
            let col_x: f32 = if pos == EuvChartPosition::Left {
                dock_x
            } else {
                (dock_right - col_w).max(dock_x)
            };
            let grad_h: f32 = (remaining.get_height() - lbl_h * 2.0 - 16.0).clamp(32.0, 120.0);
            let total_h: f32 = lbl_h + 4.0 + grad_h + 4.0 + lbl_h;
            let start_y: f32 =
                remaining.get_y() + ((remaining.get_height() - total_h) * 0.5).max(0.0);
            let max_rect: Rect = Rect::new(col_x, start_y, col_w, lbl_h);
            let bar_rect: Rect = Rect::new(
                col_x + (col_w - 10.0) * 0.5,
                max_rect.bottom() + 4.0,
                10.0,
                grad_h,
            );
            let min_rect: Rect = Rect::new(col_x, bar_rect.bottom() + 4.0, col_w, lbl_h);
            let next_rem: Rect = if pos == EuvChartPosition::Left {
                let next_x: f32 =
                    (col_x + col_w + ENGINE_REGION_GAP + 2.0).min(remaining.right() - 20.0);
                Rect::new(
                    next_x,
                    remaining.get_y(),
                    (remaining.right() - next_x).max(20.0),
                    remaining.get_height(),
                )
            } else {
                let next_w: f32 = (col_x - ENGINE_REGION_GAP - 2.0 - remaining.get_x()).max(20.0);
                Rect::new(
                    remaining.get_x(),
                    remaining.get_y(),
                    next_w,
                    remaining.get_height(),
                )
            };
            (
                ResolvedVisualMapLayout {
                    kind,
                    vertical: true,
                    bar_rect,
                    min_text,
                    min_rect,
                    max_text,
                    max_rect,
                    pieces: Vec::new(),
                },
                next_rem,
            )
        }
        (EuvChartVisualMapKind::Piecewise, EuvChartPosition::Top | EuvChartPosition::Bottom) => {
            let row_h: f32 = (lbl_h + 4.0).max(18.0);
            let max_rows: usize =
                (((remaining.get_height() * 0.30) / row_h).floor() as usize).max(1);
            let mut row_x: f32 = dock_x;
            let mut row_idx: usize = 0;
            let mut staged: Vec<(String, Color, f32, usize, f32)> = Vec::new();
            for piece in eval.get_pieces().iter() {
                let raw: String = format_visual_piece_label(piece);
                let max_txt_w: f32 = (dock_w - 18.0).max(16.0);
                let Some(disp) =
                    fit_chart_text_to_width(raw.as_str(), max_txt_w, 9.0, FontWeight::Medium)
                else {
                    continue;
                };
                let txt_w: f32 = measure_chart_text_size(disp.as_str(), 9.0, FontWeight::Medium)
                    .get_width()
                    .min(max_txt_w);
                let chip_w: f32 = (14.0 + txt_w + 4.0).min(dock_w);
                if row_x + chip_w > dock_right + 0.1 && row_x > dock_x {
                    row_idx += 1;
                    if row_idx >= max_rows {
                        break;
                    }
                    row_x = dock_x;
                }
                staged.push((disp, piece.get_color(), row_x, row_idx, txt_w));
                row_x += chip_w + 8.0;
            }
            let used_rows: usize = staged
                .iter()
                .map(|item: &(String, Color, f32, usize, f32)| item.3 + 1)
                .max()
                .unwrap_or(1);
            let total_h: f32 = (used_rows as f32) * row_h + 2.0;
            let start_y: f32 = if pos == EuvChartPosition::Top {
                remaining.get_y()
            } else {
                (remaining.bottom() - total_h).max(remaining.get_y())
            };
            let mut pieces: Vec<ResolvedVisualPieceChip> = Vec::with_capacity(staged.len());
            for (disp, col, cx, r_i, txt_w) in staged.into_iter() {
                let cy: f32 = start_y + (r_i as f32) * row_h;
                pieces.push(ResolvedVisualPieceChip {
                    text: disp,
                    color: col,
                    swatch_rect: Rect::new(cx, cy + ((row_h - 10.0) * 0.5).max(1.0), 10.0, 10.0),
                    text_rect: Rect::new(
                        cx + 14.0,
                        cy + ((row_h - lbl_h) * 0.5).max(1.0),
                        txt_w.max(4.0),
                        lbl_h,
                    ),
                });
            }
            let next_rem: Rect = if pos == EuvChartPosition::Top {
                let next_y: f32 =
                    (start_y + total_h + ENGINE_REGION_GAP).min(remaining.bottom() - 20.0);
                Rect::new(
                    remaining.get_x(),
                    next_y,
                    remaining.get_width(),
                    (remaining.bottom() - next_y).max(20.0),
                )
            } else {
                let next_h: f32 = (start_y - ENGINE_REGION_GAP - remaining.get_y()).max(20.0);
                Rect::new(
                    remaining.get_x(),
                    remaining.get_y(),
                    remaining.get_width(),
                    next_h,
                )
            };
            (
                ResolvedVisualMapLayout {
                    kind,
                    vertical: false,
                    bar_rect: Rect::default(),
                    min_text: String::new(),
                    min_rect: Rect::default(),
                    max_text: String::new(),
                    max_rect: Rect::default(),
                    pieces,
                },
                next_rem,
            )
        }
        (EuvChartVisualMapKind::Piecewise, EuvChartPosition::Left | EuvChartPosition::Right) => {
            let row_h: f32 = (lbl_h + 4.0).max(18.0);
            let max_col_w: f32 = (dock_w * 0.28).clamp(48.0, 124.0);
            let mut needed_w: f32 = 48.0;
            for piece in eval.get_pieces().iter() {
                let raw: String = format_visual_piece_label(piece);
                let w: f32 = measure_chart_text_size(raw.as_str(), 9.0, FontWeight::Medium)
                    .get_width()
                    + 18.0;
                needed_w = needed_w.max(w);
            }
            let col_w: f32 = needed_w.min(max_col_w);
            let col_x: f32 = if pos == EuvChartPosition::Left {
                dock_x
            } else {
                (dock_right - col_w).max(dock_x)
            };
            let mut pieces: Vec<ResolvedVisualPieceChip> = Vec::new();
            for (idx, piece) in eval.get_pieces().iter().enumerate() {
                let cy: f32 = remaining.get_y() + (idx as f32) * row_h;
                if cy + row_h > remaining.bottom() {
                    break;
                }
                let raw: String = format_visual_piece_label(piece);
                let avail_w: f32 = (col_w - 16.0).max(12.0);
                let Some(disp) =
                    fit_chart_text_to_width(raw.as_str(), avail_w, 9.0, FontWeight::Medium)
                else {
                    continue;
                };
                let txt_w: f32 = measure_chart_text_size(disp.as_str(), 9.0, FontWeight::Medium)
                    .get_width()
                    .min(avail_w);
                pieces.push(ResolvedVisualPieceChip {
                    text: disp,
                    color: piece.get_color(),
                    swatch_rect: Rect::new(col_x, cy + ((row_h - 10.0) * 0.5).max(1.0), 10.0, 10.0),
                    text_rect: Rect::new(
                        col_x + 14.0,
                        cy + ((row_h - lbl_h) * 0.5).max(1.0),
                        txt_w.max(4.0),
                        lbl_h,
                    ),
                });
            }
            let next_rem: Rect = if pos == EuvChartPosition::Left {
                let next_x: f32 =
                    (col_x + col_w + ENGINE_REGION_GAP + 2.0).min(remaining.right() - 20.0);
                Rect::new(
                    next_x,
                    remaining.get_y(),
                    (remaining.right() - next_x).max(20.0),
                    remaining.get_height(),
                )
            } else {
                let next_w: f32 = (col_x - ENGINE_REGION_GAP - 2.0 - remaining.get_x()).max(20.0);
                Rect::new(
                    remaining.get_x(),
                    remaining.get_y(),
                    next_w,
                    remaining.get_height(),
                )
            };
            (
                ResolvedVisualMapLayout {
                    kind,
                    vertical: true,
                    bar_rect: Rect::default(),
                    min_text: String::new(),
                    min_rect: Rect::default(),
                    max_text: String::new(),
                    max_rect: Rect::default(),
                    pieces,
                },
                next_rem,
            )
        }
    }
}

/// Formats one piecewise visual-map bucket caption.
///
/// # Arguments
///
/// - `&EuvChartVisualPiece` - Piecewise bucket descriptor.
///
/// # Returns
///
/// - `String` - Human-readable bucket label.
#[must_use]
fn format_visual_piece_label(piece: &EuvChartVisualPiece) -> String {
    if piece.get_label().is_empty() {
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
    }
}

/// Paints a pre-resolved non-overlapping title and subtitle block onto `display_list`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&ResolvedTitleBlock` - Pre-resolved title geometry.
/// - `ThemeTokens` - Active UI theme tokens.
fn paint_title_block(
    display_list: &mut DisplayList,
    title_block: &ResolvedTitleBlock,
    tokens: ThemeTokens,
) {
    let theme_palette: ThemePalette = tokens.get_palette();
    if !title_block.get_title_text().is_empty() {
        draw_label(
            display_list,
            title_block.get_title_rect(),
            title_block.get_title_text().clone(),
            13.5,
            FontWeight::SemiBold,
            title_block.get_align(),
            theme_palette.get_foreground(),
        );
    }
    if !title_block.get_subtext().is_empty() {
        draw_label(
            display_list,
            title_block.get_subtext_rect(),
            title_block.get_subtext().clone(),
            10.5,
            FontWeight::Normal,
            title_block.get_align(),
            theme_palette.get_muted_foreground(),
        );
    }
}

/// Paints a pre-resolved multi-row or vertical-column legend and records clickable legend hits.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&ResolvedLegendLayout` - Pre-resolved legend geometry.
/// - `ThemeTokens` - Active UI theme tokens.
/// - `&mut Vec<EuvChartLegendHit>` - Output interactive legend hit boxes.
fn paint_legend_layout(
    display_list: &mut DisplayList,
    legend_layout: &ResolvedLegendLayout,
    tokens: ThemeTokens,
    out_hits: &mut Vec<EuvChartLegendHit>,
) {
    let theme_palette: ThemePalette = tokens.get_palette();
    let fg: Color = theme_palette.get_foreground();
    let muted: Color = theme_palette.get_muted_foreground();
    for chip in legend_layout.get_chips().iter() {
        let is_vis: bool = chip.get_visible();
        let sw_col: Color = if is_vis {
            chip.get_color()
        } else {
            muted.multiply_alpha(0.35)
        };
        let txt_col: Color = if is_vis {
            fg
        } else {
            muted.multiply_alpha(0.55)
        };
        display_list.push(DrawCommand::FillRoundedRect {
            rect: chip.get_swatch_rect(),
            color: sw_col,
            radius: CornerRadius::all(2.5),
            border: Border::default(),
        });
        draw_label(
            display_list,
            chip.get_text_rect(),
            chip.get_display_text().clone(),
            10.0,
            FontWeight::Medium,
            TextAlign::Left,
            txt_col,
        );
        if !is_vis {
            let mid_y: f32 = chip.get_text_rect().get_y() + chip.get_text_rect().get_height() * 0.5;
            display_list.push(DrawCommand::Line {
                from: Point::new(chip.get_text_rect().get_x(), mid_y),
                to: Point::new(chip.get_text_rect().right(), mid_y),
                color: muted.multiply_alpha(0.6),
                width: 1.0,
            });
        }
        out_hits.push(EuvChartLegendHit {
            series_index: chip.get_series_index(),
            name: chip.get_name().clone(),
            color: chip.get_color(),
            visible: is_vis,
            rect: chip.get_chip_rect(),
        });
    }
}

/// Paints a pre-resolved continuous or piecewise visual-map chrome region onto `display_list`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&ResolvedVisualMapLayout` - Pre-resolved visual-map layout.
/// - `&EuvChartVisualEvaluator` - Color scale evaluator.
/// - `ThemeTokens` - Active UI theme tokens.
fn paint_visual_map_layout(
    display_list: &mut DisplayList,
    vm: &ResolvedVisualMapLayout,
    eval: &EuvChartVisualEvaluator,
    tokens: ThemeTokens,
) {
    let theme_palette: ThemePalette = tokens.get_palette();
    match vm.get_kind() {
        EuvChartVisualMapKind::Continuous => {
            let bar: Rect = vm.get_bar_rect();
            let steps: usize = 24;
            display_list.push(DrawCommand::PushRoundedClip {
                rect: bar,
                radius: CornerRadius::all(3.0),
            });
            if vm.get_vertical() {
                let seg_h: f32 = bar.get_height() / (steps as f32);
                for item_index in 0..steps {
                    let frac: f32 = 1.0 - (item_index as f32) / ((steps - 1) as f32);
                    let item_val: f32 = eval.get_min() + (eval.get_max() - eval.get_min()) * frac;
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(
                            bar.get_x(),
                            bar.get_y() + (item_index as f32) * seg_h,
                            bar.get_width(),
                            seg_h + 0.6,
                        ),
                        color: eval.map_color(item_val),
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
            } else {
                let seg_w: f32 = bar.get_width() / (steps as f32);
                for item_index in 0..steps {
                    let frac: f32 = (item_index as f32) / ((steps - 1) as f32);
                    let item_val: f32 = eval.get_min() + (eval.get_max() - eval.get_min()) * frac;
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(
                            bar.get_x() + (item_index as f32) * seg_w,
                            bar.get_y(),
                            seg_w + 0.6,
                            bar.get_height(),
                        ),
                        color: eval.map_color(item_val),
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
            }
            display_list.push(DrawCommand::PopClip);
            display_list.push(DrawCommand::FillRoundedRect {
                rect: bar,
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(3.0),
                border: Border::new(1.0, theme_palette.get_border()),
            });
            let min_align: TextAlign = if vm.get_vertical() {
                TextAlign::Center
            } else {
                TextAlign::Right
            };
            let max_align: TextAlign = if vm.get_vertical() {
                TextAlign::Center
            } else {
                TextAlign::Left
            };
            draw_label(
                display_list,
                vm.get_min_rect(),
                vm.get_min_text().clone(),
                9.0,
                FontWeight::Medium,
                min_align,
                theme_palette.get_muted_foreground(),
            );
            draw_label(
                display_list,
                vm.get_max_rect(),
                vm.get_max_text().clone(),
                9.0,
                FontWeight::Medium,
                max_align,
                theme_palette.get_muted_foreground(),
            );
        }
        EuvChartVisualMapKind::Piecewise => {
            for piece in vm.get_pieces().iter() {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: piece.get_swatch_rect(),
                    color: piece.get_color(),
                    radius: CornerRadius::all(2.0),
                    border: Border::default(),
                });
                draw_label(
                    display_list,
                    piece.get_text_rect(),
                    piece.get_text().clone(),
                    9.0,
                    FontWeight::Medium,
                    TextAlign::Left,
                    theme_palette.get_muted_foreground(),
                );
            }
        }
    }
}

/// Computes the leaf count and maximum depth of a single hierarchical chart node subtree.
///
/// # Arguments
///
/// - `&EuvChartHierarchyNode` - Root hierarchy node reference.
///
/// # Returns
///
/// - `(usize, usize)` - Tuple `(leaf_count, max_depth)` for the subtree rooted at `root`.
#[must_use]
fn count_hierarchy_node_metrics(root: &EuvChartHierarchyNode) -> (usize, usize) {
    let mut leaves: usize = 0;
    let mut max_depth: usize = 0;
    let mut stack: Vec<(&EuvChartHierarchyNode, usize)> = vec![(root, 1)];
    while let Some((cur, depth)) = stack.pop() {
        max_depth = max_depth.max(depth);
        if cur.get_children().is_empty() {
            leaves += 1;
        } else {
            for child in cur.get_children().iter() {
                stack.push((child, depth + 1));
            }
        }
    }
    (leaves, max_depth)
}

/// Computes the leaf count and maximum depth of a hierarchical chart tree.
///
/// # Arguments
///
/// - `&[EuvChartHierarchyNode]` - Slice of root or child hierarchy nodes.
///
/// # Returns
///
/// - `(usize, usize)` - Tuple `(leaf_count, max_depth)` with at least `(0, 0)` for empty input.
#[must_use]
fn count_hierarchy_metrics(nodes: &[EuvChartHierarchyNode]) -> (usize, usize) {
    let mut leaves: usize = 0;
    let mut max_depth: usize = 0;
    for node in nodes.iter() {
        let (sub_leaves, sub_depth): (usize, usize) = count_hierarchy_node_metrics(node);
        leaves += sub_leaves;
        max_depth = max_depth.max(sub_depth);
    }
    (leaves, max_depth)
}

/// Estimates the maximum number of Sankey nodes stacked in a single topological column.
///
/// # Arguments
///
/// - `&EuvChartSankeySeries` - Sankey series specification.
///
/// # Returns
///
/// - `usize` - Estimated peak vertical node count in one column.
#[must_use]
fn estimate_sankey_max_column_nodes(sankey: &EuvChartSankeySeries) -> usize {
    let node_count: usize = sankey.get_nodes().len();
    if node_count == 0 {
        return 0;
    }
    let mut depth_counts: Vec<usize> = Vec::new();
    let mut has_explicit_depth: bool = false;
    for node in sankey.get_nodes().iter() {
        if let Some(depth) = node.depth_opt() {
            has_explicit_depth = true;
            if depth >= depth_counts.len() {
                depth_counts.resize(depth + 1, 0);
            }
            depth_counts[depth] += 1;
        }
    }
    if has_explicit_depth {
        depth_counts.into_iter().max().unwrap_or(1).max(1)
    } else {
        node_count.div_ceil(3).max(2)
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
pub(crate) fn compute_chart_min_content_size(option: &EuvChartOption) -> Size {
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
        let mut cartesian_series_count: usize = 0;
        let mut heatmap_cols: usize = 0;
        let mut heatmap_rows: usize = 0;
        let mut scatter_pts: usize = 0;
        let mut candlestick_cnt: usize = 0;
        let mut boxplot_cnt: usize = 0;
        let mut pictorial_cnt: usize = 0;
        for source_val in series.iter() {
            match source_val.get_data() {
                EuvChartSeriesData::Line(ln)
                    if ln.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
                {
                    cartesian_series_count += 1;
                }
                EuvChartSeriesData::Bar(blue_val)
                    if blue_val.get_coordinate_system()
                        == EuvChartCoordinateSystem::Cartesian2d =>
                {
                    bar_groups += 1;
                    cartesian_series_count += 1;
                }
                EuvChartSeriesData::Scatter(sc) | EuvChartSeriesData::EffectScatter(sc)
                    if sc.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
                {
                    scatter_pts += sc.get_points().len();
                    cartesian_series_count += 1;
                }
                EuvChartSeriesData::Candlestick(cs) => {
                    candlestick_cnt = candlestick_cnt.max(cs.get_candles().len());
                    cartesian_series_count += 1;
                }
                EuvChartSeriesData::Boxplot(bp) => {
                    boxplot_cnt = boxplot_cnt.max(bp.get_items().len());
                    cartesian_series_count += 1;
                }
                EuvChartSeriesData::PictorialBar(pb) => {
                    pictorial_cnt = pictorial_cnt.max(pb.get_values().len());
                    cartesian_series_count += 1;
                }
                EuvChartSeriesData::Custom(cs) => {
                    pictorial_cnt = pictorial_cnt.max(cs.get_values().len());
                    cartesian_series_count += 1;
                }
                EuvChartSeriesData::Heatmap(hm)
                    if hm.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
                {
                    for cell in hm.get_cells().iter() {
                        heatmap_cols = heatmap_cols.max(cell.get_x_index() + 1);
                        heatmap_rows = heatmap_rows.max(cell.get_y_index() + 1);
                    }
                    cartesian_series_count += 1;
                }
                _ => {}
            }
        }
        let col_count: usize = x_cats
            .max(heatmap_cols)
            .max(candlestick_cnt)
            .max(boxplot_cnt)
            .max(pictorial_cnt);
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
            } else if bar_groups >= 3 {
                48.0 + (bar_groups.min(5) as f32) * 10.0
            } else if bar_groups >= 2 {
                54.0
            } else if has_zoom && init_zoom_frac < 0.999 {
                24.0
            } else if boxplot_cnt > 0 {
                52.0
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
        if scatter_pts >= 24 {
            let spread: f32 = (scatter_pts as f32).sqrt();
            min_w = min_w.max(360.0 + spread * 28.0);
            min_h = min_h.max(240.0 + spread * 18.0);
        }
        if y_cats > 0 || heatmap_rows > 0 {
            let rows: usize = y_cats.max(heatmap_rows);
            let row_h: f32 = (rows as f32) * 32.0 + 96.0;
            min_h = min_h.max(row_h);
        }
        if cartesian_series_count >= 4 {
            min_h = min_h.max(220.0 + ((cartesian_series_count - 2) as f32) * 36.0);
        }
        if boxplot_cnt >= 6 || candlestick_cnt >= 24 || bar_groups >= 4 {
            min_h = min_h.max(340.0);
        }
        let grid_cnt: usize = option.get_grid().len().max(1);
        if grid_cnt > 1 {
            min_h = min_h.max((grid_cnt as f32) * 160.0 + 48.0);
        }
    }
    if let Some(cal) = option.calendar_opt() {
        let weeks: usize = cal.get_weeks().max(4);
        match cal.get_orient() {
            EuvChartOrient::Horizontal => {
                min_w = min_w.max((weeks as f32) * 18.0 + 60.0);
                min_h = min_h.max(if weeks > 26 { 240.0 } else { 220.0 });
            }
            EuvChartOrient::Vertical => {
                min_w = min_w.max(7.0 * 24.0 + 84.0);
                min_h = min_h.max((weeks as f32) * 18.0 + 84.0);
            }
        }
    }
    if let Some(polar) = option.polar_opt() {
        let angle_cnt: usize = polar.get_angle_axis().get_categories().len();
        let polar_d: f32 = 240.0 + (angle_cnt.saturating_sub(8) as f32) * 16.0;
        min_w = min_w.max(polar_d + 80.0);
        min_h = min_h.max(polar_d);
    }
    let mut extra_legend_items: usize = 0;
    for scale_val in series.iter() {
        match scale_val.get_data() {
            EuvChartSeriesData::Sankey(sk) => {
                let n_cnt: usize = sk.get_nodes().len();
                let max_col: usize = estimate_sankey_max_column_nodes(sk);
                min_w = min_w.max(((n_cnt as f32) * 68.0).clamp(380.0, 960.0));
                min_h = min_h.max((max_col as f32) * (36.0 + sk.get_node_gap().max(8.0)) + 72.0);
            }
            EuvChartSeriesData::Graph(gr) => {
                let n_cnt: usize = gr.get_nodes().len();
                min_w = min_w.max(((n_cnt as f32) * 52.0).clamp(340.0, 920.0));
                min_h = min_h.max((240.0 + (n_cnt as f32).sqrt() * 72.0).clamp(260.0, 760.0));
            }
            EuvChartSeriesData::Tree(tr) => {
                let (leaves, depth): (usize, usize) = count_hierarchy_node_metrics(tr.get_root());
                match tr.get_layout() {
                    EuvChartTreeLayout::OrthogonalLeftRight => {
                        min_w = min_w.max((depth.max(2) as f32) * 140.0 + 120.0);
                        min_h = min_h.max((leaves.max(3) as f32) * 34.0 + 72.0);
                    }
                    EuvChartTreeLayout::OrthogonalTopBottom => {
                        min_w = min_w.max((leaves.max(3) as f32) * 110.0 + 96.0);
                        min_h = min_h.max((depth.max(2) as f32) * 96.0 + 84.0);
                    }
                    EuvChartTreeLayout::Radial => {
                        let rad_d: f32 = 280.0
                            + (depth.saturating_sub(2) as f32) * 70.0
                            + (leaves.saturating_sub(6) as f32) * 14.0;
                        min_w = min_w.max(rad_d + 60.0);
                        min_h = min_h.max(rad_d);
                    }
                }
            }
            EuvChartSeriesData::Treemap(tm) => {
                let (leaves, depth): (usize, usize) =
                    count_hierarchy_metrics(tm.get_nodes().as_slice());
                let spread: f32 = (leaves.max(1) as f32).sqrt();
                min_w = min_w.max(340.0 + spread * 56.0);
                min_h = min_h.max(240.0 + spread * 44.0 + (depth.saturating_sub(2) as f32) * 28.0);
            }
            EuvChartSeriesData::Sunburst(sb) => {
                let (leaves, depth): (usize, usize) =
                    count_hierarchy_metrics(sb.get_nodes().as_slice());
                let ring_d: f32 = 260.0
                    + (depth.saturating_sub(2) as f32) * 56.0
                    + (leaves.saturating_sub(6) as f32) * 12.0;
                min_w = min_w.max(ring_d + 60.0);
                min_h = min_h.max(ring_d);
            }
            EuvChartSeriesData::Funnel(fnl) => {
                let stages: usize = fnl.get_stages().len();
                extra_legend_items = extra_legend_items.max(stages);
                let label_extra: f32 = if fnl.get_show_labels() { 80.0 } else { 0.0 };
                min_w = min_w.max(320.0 + label_extra);
                min_h = min_h.max((stages as f32) * 38.0 + 72.0);
            }
            EuvChartSeriesData::Radar(radar_series) => {
                let ind_cnt: usize = option
                    .radar_opt()
                    .map(|radar_cfg: &EuvChartRadar| radar_cfg.get_indicators().len())
                    .unwrap_or(5);
                let item_cnt: usize = radar_series.get_items().len();
                extra_legend_items = extra_legend_items.max(item_cnt);
                let radar_dim: f32 = 240.0
                    + (ind_cnt.saturating_sub(5) as f32) * 26.0
                    + (item_cnt.saturating_sub(2) as f32) * 16.0;
                min_w = min_w.max(radar_dim + 80.0);
                min_h = min_h.max(radar_dim);
            }
            EuvChartSeriesData::Pie(pie) => {
                let slice_cnt: usize = pie.get_slices().len();
                extra_legend_items = extra_legend_items.max(slice_cnt);
                let base_d: f32 = if pie.get_show_labels() && slice_cnt >= 6 {
                    280.0 + ((slice_cnt - 5) as f32) * 18.0
                } else {
                    220.0
                };
                min_w = min_w.max(base_d + 100.0);
                min_h = min_h.max(base_d);
            }
            EuvChartSeriesData::Gauge(g) => {
                let ticks: usize = g.get_split_number().max(5);
                let gauge_dim: f32 = 220.0 + (ticks.saturating_sub(8) as f32) * 14.0;
                min_w = min_w.max(gauge_dim + 60.0);
                min_h = min_h.max(gauge_dim);
            }
            EuvChartSeriesData::Parallel(pr) => {
                let ax_cnt: usize = pr.get_axes().len().max(2);
                let row_cnt: usize = pr.get_rows().len();
                min_w = min_w.max((ax_cnt as f32) * 96.0 + 64.0);
                min_h = min_h.max(240.0 + (row_cnt.saturating_sub(8) as f32) * 8.0);
            }
            EuvChartSeriesData::ThemeRiver(rv) => {
                let mut times: Vec<u32> = Vec::new();
                let mut themes: Vec<&str> = Vec::new();
                for pt in rv.get_points().iter() {
                    let tb: u32 = pt.get_time().to_bits();
                    if !times.contains(&tb) {
                        times.push(tb);
                    }
                    let th: &str = pt.get_theme().as_str();
                    if !themes.contains(&th) {
                        themes.push(th);
                    }
                }
                min_w = min_w.max((times.len().max(4) as f32) * 44.0 + 100.0);
                min_h = min_h.max((themes.len().max(3) as f32) * 44.0 + 96.0);
            }
            EuvChartSeriesData::Lines(ln) => {
                let arc_cnt: usize = ln.get_arcs().len();
                if ln.get_coordinate_system() == EuvChartCoordinateSystem::Geo {
                    min_w = min_w.max(460.0);
                    min_h = min_h.max(280.0);
                } else if arc_cnt > 8 {
                    min_w = min_w.max(420.0);
                    min_h = min_h.max(260.0 + ((arc_cnt - 8) as f32) * 6.0);
                }
            }
            EuvChartSeriesData::GeoMap(gm) => {
                let region_cnt: usize = gm.get_data().len();
                min_w = min_w.max(460.0 + (region_cnt.saturating_sub(6) as f32) * 12.0);
                min_h = min_h.max(280.0 + (region_cnt.saturating_sub(6) as f32) * 8.0);
            }
            _ => {}
        }
    }
    if let Some(leg) = option.legend_opt()
        && leg.get_show()
    {
        let leg_items: usize = if !leg.get_items().is_empty() {
            leg.get_items().len()
        } else {
            series.len().max(extra_legend_items)
        };
        match leg.get_position() {
            EuvChartPosition::Left | EuvChartPosition::Right => {
                min_w += 96.0;
                min_h = min_h.max((leg_items as f32) * ENGINE_LEGEND_ROW_H + 56.0);
            }
            EuvChartPosition::Top | EuvChartPosition::Bottom => {
                if leg_items > 4 {
                    let rows: usize = leg_items.div_ceil(4);
                    min_h += (rows.saturating_sub(1) as f32) * ENGINE_LEGEND_ROW_H;
                }
            }
        }
    }
    if let Some(vm) = option.visual_map_opt()
        && vm.get_show()
    {
        match vm.get_orient() {
            EuvChartOrient::Vertical => {
                min_w += 56.0;
                if vm.get_kind() == EuvChartVisualMapKind::Piecewise {
                    min_h = min_h.max((vm.get_pieces().len() as f32) * 22.0 + 56.0);
                }
            }
            EuvChartOrient::Horizontal => {
                if min_h > 220.0 {
                    min_h += ENGINE_VISUAL_BAR_HEIGHT;
                }
            }
        }
    }
    if has_slider {
        min_h = min_h.max(260.0);
    }
    Size::new(min_w.clamp(260.0, 1800.0), min_h.clamp(220.0, 1200.0))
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
            .map(|(item_index, label): (usize, &String)| {
                let vis: bool = series
                    .iter()
                    .enumerate()
                    .find(|(_, source_val): &(usize, &EuvChartSeries)| {
                        source_val.get_name() == label
                    })
                    .map(|(si, _): (usize, &EuvChartSeries)| {
                        visible.get(si).copied().unwrap_or(true)
                    })
                    .unwrap_or(true);
                (
                    item_index,
                    label.clone(),
                    palette[item_index % pal_len],
                    vis,
                )
            })
            .collect();
    }
    let mut out: Vec<(usize, String, Color, bool)> = Vec::new();
    for (outer_index, scale_val) in series.iter().enumerate() {
        if !scale_val.get_name().is_empty() {
            let col: Color = scale_val
                .color_opt()
                .unwrap_or(palette[outer_index % pal_len]);
            out.push((
                outer_index,
                scale_val.get_name().clone(),
                col,
                visible.get(outer_index).copied().unwrap_or(true),
            ));
        }
    }
    out
}

/// Computes the minimum top margin above a Cartesian plot rectangle so top axis names, top X-axis ticks, data labels, symbols, ripple rings, and `MarkPoint`/`MarkLine` badges never clip.
///
/// # Arguments
///
/// - `usize` - Target subplot grid index.
/// - `&[EuvChartAxis]` - All effective X axes.
/// - `&[EuvChartAxis]` - All effective Y axes.
/// - `&[EuvChartSeries]` - All effective chart series.
/// - `&[bool]` - Visibility flags aligned with `series`.
///
/// # Returns
///
/// - `f32` - Required top headroom in logical pixels above `plot_rect.y`.
#[must_use]
fn compute_subplot_top_headroom(
    grid_index: usize,
    x_axes: &[EuvChartAxis],
    y_axes: &[EuvChartAxis],
    series: &[EuvChartSeries],
    visible: &[bool],
) -> f32 {
    let mut headroom: f32 = 18.0;
    for (idx, ax) in x_axes.iter().enumerate() {
        if ax.get_grid_index() != grid_index {
            continue;
        }
        let side: EuvChartPosition = ax.position_opt().unwrap_or(if idx == 0 {
            EuvChartPosition::Bottom
        } else {
            EuvChartPosition::Top
        });
        if side == EuvChartPosition::Top {
            headroom = headroom.max(if ax.get_name().is_empty() { 24.0 } else { 38.0 });
        }
    }
    for ax in y_axes.iter() {
        if ax.get_grid_index() == grid_index && !ax.get_name().is_empty() {
            headroom = headroom.max(28.0);
        }
    }
    for (s_i, ser) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let (xi, _): (usize, usize) = series_axis_indices(ser.get_data());
        let g_idx: usize = x_axes
            .get(xi.min(x_axes.len().saturating_sub(1)))
            .map(EuvChartAxis::get_grid_index)
            .unwrap_or(0);
        if g_idx != grid_index {
            continue;
        }
        match ser.get_data() {
            EuvChartSeriesData::Line(line) => {
                if !line.get_annotations().get_mark_points().is_empty() {
                    let mp_headroom: f32 = if line.get_show_labels() { 52.0 } else { 38.0 };
                    headroom = headroom.max(mp_headroom);
                } else if !line.get_annotations().get_mark_lines().is_empty()
                    || line.get_show_labels()
                {
                    headroom = headroom.max(26.0);
                }
            }
            EuvChartSeriesData::Bar(bar) => {
                if !bar.get_annotations().get_mark_points().is_empty() {
                    headroom = headroom.max(36.0);
                } else if !bar.get_annotations().get_mark_lines().is_empty()
                    || bar.get_show_labels()
                {
                    headroom = headroom.max(26.0);
                }
            }
            EuvChartSeriesData::EffectScatter(sc) => {
                headroom = headroom.max(if sc.get_show_labels() { 34.0 } else { 28.0 });
            }
            EuvChartSeriesData::Scatter(sc) => {
                if !sc.get_annotations().get_mark_points().is_empty() {
                    headroom = headroom.max(36.0);
                } else if sc.get_show_labels() || !sc.get_annotations().get_mark_lines().is_empty()
                {
                    headroom = headroom.max(28.0);
                }
            }
            EuvChartSeriesData::PictorialBar(_) | EuvChartSeriesData::Custom(_) => {
                headroom = headroom.max(24.0);
            }
            _ => {}
        }
    }
    headroom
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
    display_list: &mut DisplayList,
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
    for (g_i, green_val) in grids.iter().enumerate() {
        let sub_y: f32 = area.get_y() + (g_i as f32) * band_h;
        let sub_bounds: Rect = Rect::new(area.get_x(), sub_y, area.get_width(), band_h);
        let g_x_axes: Vec<EuvChartAxis> = x_axes
            .iter()
            .filter(|first_val: &&EuvChartAxis| first_val.get_grid_index() == g_i)
            .cloned()
            .collect();
        let g_x_scales: Vec<EuvChartAxisScale> = x_axes
            .iter()
            .enumerate()
            .filter(|(_, area_val): &(usize, &EuvChartAxis)| area_val.get_grid_index() == g_i)
            .map(|(item_index, _): (usize, &EuvChartAxis)| x_scales[item_index].clone())
            .collect();
        let g_y_axes: Vec<EuvChartAxis> = y_axes
            .iter()
            .filter(|alpha_val_primary: &&EuvChartAxis| alpha_val_primary.get_grid_index() == g_i)
            .cloned()
            .collect();
        let g_y_scales: Vec<EuvChartAxisScale> = y_axes
            .iter()
            .enumerate()
            .filter(|(_, alpha_val_secondary): &(usize, &EuvChartAxis)| {
                alpha_val_secondary.get_grid_index() == g_i
            })
            .map(|(outer_index, _): (usize, &EuvChartAxis)| y_scales[outer_index].clone())
            .collect();
        let required_top: f32 =
            compute_subplot_top_headroom(g_i, &x_axes, &y_axes, series, visible);
        let bundle: CartesianAxesBundle<'_> = CartesianAxesBundle {
            x_axes: &g_x_axes,
            x_scales: &g_x_scales,
            y_axes: &g_y_axes,
            y_scales: &g_y_scales,
            show_border: green_val.get_show_border(),
        };
        let (left_m, right_m, top_m, bot_m): (f32, f32, f32, f32) =
            measure_cartesian_subplot_margins(green_val, sub_bounds, required_top, &bundle);
        let pr: Rect = Rect::new(
            area.get_x() + left_m,
            sub_y + top_m,
            (area.get_width() - left_m - right_m).max(32.0),
            (band_h - top_m - bot_m).max(32.0),
        );
        plot_rects.push(pr);
        let planned_labels: Vec<PlannedAxisLabel> = plan_cartesian_axes_labels(
            pr,
            sub_bounds,
            input.visible_viewport,
            (left_m, right_m),
            &bundle,
            frame,
        );
        let grid_clip: Rect = compute_visible_plot_clip(
            pr,
            input.visible_viewport,
            &g_y_axes,
            pr.get_y(),
            (left_m, right_m),
        );
        let vis_clip: Rect = compute_visible_plot_clip(
            pr,
            input.visible_viewport,
            &g_y_axes,
            sub_y + 2.0,
            (left_m, right_m),
        );
        visible_plot_clips.push(vis_clip);
        display_list.push(DrawCommand::PushClip(grid_clip));
        render_cartesian_grid_backdrop(display_list, pr, &bundle, frame.get_tokens());
        display_list.push(DrawCommand::PopClip);
        subplot_bundles.push(DeferredSubplotAxes {
            plot_rect: pr,
            subplot_top: sub_y,
            subplot_bottom: sub_bounds.bottom(),
            left_axis_w: left_m,
            right_axis_w: right_m,
            planned_labels,
            x_axes: g_x_axes,
            x_scales: g_x_scales,
            y_axes: g_y_axes,
            y_scales: g_y_scales,
            show_border: green_val.get_show_border(),
        });
    }
    let mut bar_slots: BarSlotLayout = BarSlotLayout::default();
    for (s_i, source_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        if let EuvChartSeriesData::Bar(blue_val) = source_val.get_data()
            && blue_val.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d
        {
            let key: String = blue_val
                .stack_opt()
                .map(str::to_string)
                .unwrap_or_else(|| format!("s_{}", s_i));
            if !bar_slots.get_slot_keys().contains(&key) {
                bar_slots.get_mut_slot_keys().push(key.clone());
            }
            if blue_val.stack_opt().is_some() {
                let vals: Vec<Option<f32>> = resolve_bar_values(blue_val, *frame.try_get_dataset());
                for (cat_i, v_opt) in vals.into_iter().enumerate() {
                    if let Some(item_val) = v_opt
                        && item_val.is_finite()
                    {
                        if item_val > 0.0 {
                            let _: Option<usize> = bar_slots
                                .get_mut_last_pos_series()
                                .insert((key.clone(), cat_i), s_i);
                        } else if item_val < 0.0 {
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
    let mut initial_symbol_overlay: DisplayList = DisplayList::default();
    initial_symbol_overlay.reset(display_list.get_viewport(), display_list.get_scale_factor());
    let mut initial_overlay: DisplayList = DisplayList::default();
    initial_overlay.reset(display_list.get_viewport(), display_list.get_scale_factor());
    let overlays: CartesianOverlayBuffers = CartesianOverlayBuffers {
        symbol_overlay: RefCell::new(initial_symbol_overlay),
        annotation_overlay: RefCell::new(initial_overlay),
        series_polylines: RefCell::new(Vec::new()),
        series_symbol_rects: RefCell::new(Vec::new()),
        mark_area_rects: RefCell::new(Vec::new()),
        deferred_annotations: RefCell::new(Vec::new()),
    };
    for (s_i, scale_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let meta: SeriesMeta<'_> = SeriesMeta::new(
            s_i,
            scale_val.get_name().as_str(),
            scale_val
                .color_opt()
                .unwrap_or(frame.get_palette()[s_i % pal_len]),
        );
        let (xi, yi): (usize, usize) = series_axis_indices(scale_val.get_data());
        let x_idx: usize = xi.min(x_scales.len().saturating_sub(1));
        let y_idx: usize = yi.min(y_scales.len().saturating_sub(1));
        let g_idx: usize = x_axes
            .get(x_idx)
            .map(EuvChartAxis::get_grid_index)
            .unwrap_or(0)
            .min(plot_rects.len().saturating_sub(1));
        let vis_clip: Rect = visible_plot_clips[g_idx];
        let sub_clip_rect: Rect = subplot_bundles
            .get(g_idx)
            .map(|sub: &DeferredSubplotAxes| {
                let sub_full: Rect = Rect::new(
                    area.get_x(),
                    sub.subplot_top,
                    area.get_width(),
                    (sub.subplot_bottom - sub.subplot_top).max(1.0),
                );
                sub_full
                    .intersect(input.visible_viewport)
                    .unwrap_or(vis_clip)
            })
            .unwrap_or(vis_clip);
        let ctx: CartesianRenderContext<'_> = CartesianRenderContext {
            plot_rect: plot_rects[g_idx],
            visible_clip: vis_clip,
            symbol_clip: sub_clip_rect,
            x_scale: &x_scales[x_idx],
            y_scale: &y_scales[y_idx],
            zoom,
            frame,
            overlays: &overlays,
        };
        display_list.push(DrawCommand::PushClip(vis_clip));
        match scale_val.get_data() {
            EuvChartSeriesData::Bar(byte_val)
                if byte_val.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_bar_series(
                    display_list,
                    meta,
                    byte_val,
                    &ctx,
                    &mut bar_slots,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Candlestick(cs) => {
                render_candlestick_series(display_list, meta, cs, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Boxplot(bx) => {
                render_boxplot_series(display_list, meta, bx, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Heatmap(hm)
                if hm.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let fallback: EuvChartVisualEvaluator =
                    (*frame.try_get_visual_eval()).cloned().unwrap_or_else(|| {
                        build_visual_evaluator(None, 0.0, 100.0, frame.get_tokens())
                    });
                render_cartesian_heatmap(
                    display_list,
                    meta,
                    hm,
                    &ctx,
                    &fallback,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::PictorialBar(pb) => {
                render_pictorial_bar_series(display_list, meta, pb, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Line(line_item)
                if line_item.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_line_series(
                    display_list,
                    meta,
                    line_item,
                    &ctx,
                    &mut line_stacks,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Scatter(scale_factor)
                if scale_factor.get_coordinate_system()
                    == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_scatter_series(
                    display_list,
                    meta,
                    scale_factor,
                    false,
                    &ctx,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::EffectScatter(dpi_scale)
                if dpi_scale.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_scatter_series(
                    display_list,
                    meta,
                    dpi_scale,
                    true,
                    &ctx,
                    result.get_mut_hits(),
                );
            }
            EuvChartSeriesData::Lines(ln)
                if ln.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                render_cartesian_lines_series(display_list, meta, ln, &ctx, result.get_mut_hits());
            }
            EuvChartSeriesData::Custom(cs) => {
                render_custom_series(display_list, cs, &ctx);
            }
            _ => {}
        }
        display_list.push(DrawCommand::PopClip);
    }
    flush_deferred_cartesian_annotations(&overlays, frame);
    for sub in subplot_bundles.iter() {
        let bundle: CartesianAxesBundle<'_> = CartesianAxesBundle {
            x_axes: sub.x_axes.as_slice(),
            x_scales: sub.x_scales.as_slice(),
            y_axes: sub.y_axes.as_slice(),
            y_scales: sub.y_scales.as_slice(),
            show_border: sub.show_border,
        };
        render_cartesian_axes_lines_and_ticks(
            display_list,
            sub.plot_rect,
            (sub.left_axis_w, sub.right_axis_w),
            input.visible_viewport,
            &bundle,
            frame.get_tokens(),
        );
    }
    let CartesianOverlayBuffers {
        symbol_overlay,
        annotation_overlay,
        ..
    } = overlays;
    let symbol_display_list: DisplayList = symbol_overlay.into_inner();
    display_list.extend_commands(symbol_display_list.get_commands().as_slice());
    let overlay_display_list: DisplayList = annotation_overlay.into_inner();
    display_list.extend_commands(overlay_display_list.get_commands().as_slice());
    for sub in subplot_bundles.iter() {
        let bundle: CartesianAxesBundle<'_> = CartesianAxesBundle {
            x_axes: sub.x_axes.as_slice(),
            x_scales: sub.x_scales.as_slice(),
            y_axes: sub.y_axes.as_slice(),
            y_scales: sub.y_scales.as_slice(),
            show_border: sub.show_border,
        };
        render_cartesian_axes_labels_foreground(
            display_list,
            sub.plot_rect,
            (
                (sub.subplot_top, sub.subplot_bottom),
                (sub.left_axis_w, sub.right_axis_w),
            ),
            input.visible_viewport,
            &bundle,
            sub.planned_labels.as_slice(),
            (frame.get_tokens(), input.backing_bg),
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
        EuvChartSeriesData::Line(line_item) => {
            (line_item.get_x_axis_index(), line_item.get_y_axis_index())
        }
        EuvChartSeriesData::Bar(blue_val) => {
            (blue_val.get_x_axis_index(), blue_val.get_y_axis_index())
        }
        EuvChartSeriesData::Scatter(scale_factor)
        | EuvChartSeriesData::EffectScatter(scale_factor) => (
            scale_factor.get_x_axis_index(),
            scale_factor.get_y_axis_index(),
        ),
        EuvChartSeriesData::Candlestick(char_item) => {
            (char_item.get_x_axis_index(), char_item.get_y_axis_index())
        }
        EuvChartSeriesData::Boxplot(byte_val) => {
            (byte_val.get_x_axis_index(), byte_val.get_y_axis_index())
        }
        EuvChartSeriesData::Heatmap(height_val) => {
            (height_val.get_x_axis_index(), height_val.get_y_axis_index())
        }
        EuvChartSeriesData::Lines(left_val) => {
            (left_val.get_x_axis_index(), left_val.get_y_axis_index())
        }
        EuvChartSeriesData::PictorialBar(point_val) => {
            (point_val.get_x_axis_index(), point_val.get_y_axis_index())
        }
        EuvChartSeriesData::Custom(color_item) => {
            (color_item.get_x_axis_index(), color_item.get_y_axis_index())
        }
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
    let has_only_xy: bool =
        series
            .iter()
            .all(|source_val: &EuvChartSeries| match source_val.get_data() {
                EuvChartSeriesData::Scatter(_)
                | EuvChartSeriesData::EffectScatter(_)
                | EuvChartSeriesData::Lines(_) => true,
                EuvChartSeriesData::Line(line_item) => {
                    !line_item.get_xy_points().is_empty() && line_item.get_values().is_empty()
                }
                _ => false,
            });
    if has_only_xy {
        return vec![EuvChartAxis::default()];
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
    let cats: Vec<String> = (1..=len)
        .map(|item_index: usize| format!("{}", item_index))
        .collect();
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
    vec![EuvChartAxis::default()]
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
    for source_val in series.iter() {
        let len: usize = match source_val.get_data() {
            EuvChartSeriesData::Line(line_item) => resolve_line_values(line_item, dataset).len(),
            EuvChartSeriesData::Bar(blue_val) => resolve_bar_values(blue_val, dataset).len(),
            EuvChartSeriesData::Candlestick(char_item) => char_item.get_candles().len(),
            EuvChartSeriesData::Boxplot(byte_val) => byte_val.get_items().len(),
            EuvChartSeriesData::PictorialBar(point_val) => point_val.get_values().len(),
            EuvChartSeriesData::Custom(color_item) => color_item.get_values().len(),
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
    for &(s_lo, s_hi, width_val) in samples.iter() {
        if width_val > best_w {
            best_w = width_val;
            best_pair = (s_lo, s_hi);
        }
        if width_val >= 0.999 {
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
    for &(s_lo, s_hi, span_width) in samples.iter() {
        if span_width > 0.0 && span_width < 0.999 {
            eff_lo = eff_lo.min(core_lo + (s_lo - core_lo) * span_width);
            eff_hi = eff_hi.max(core_hi + (s_hi - core_hi) * span_width);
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
    for (s_i, source_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let (xi, yi): (usize, usize) = series_axis_indices(source_val.get_data());
        let bound_idx: usize = if is_x { xi } else { yi };
        if bound_idx != axis_idx {
            continue;
        }
        match source_val.get_data() {
            EuvChartSeriesData::Line(line_item)
                if line_item.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                if !line_item.get_xy_points().is_empty() {
                    for &(xv, yv) in line_item.get_xy_points().iter() {
                        let item_val: f32 = if is_x { xv } else { yv };
                        if item_val.is_finite() {
                            lo = lo.min(item_val);
                            hi = hi.max(item_val);
                        }
                    }
                } else if !is_x {
                    if line_item.get_area_opacity() > 0.01 {
                        anchor_zero = true;
                    }
                    let vals: Vec<Option<f32>> = resolve_line_values(line_item, dataset);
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
                        if let Some(tex_v) = *opt_v
                            && tex_v.is_finite()
                        {
                            let width_val: f32 = if zoom.is_zoomed() {
                                zoom.sample_visibility_weight(global_i)
                            } else {
                                1.0
                            };
                            if width_val <= 0.0 {
                                continue;
                            }
                            let eff_v: f32 = if let Some(node_style) = line_item.stack_opt() {
                                let acc: &mut f32 = stack_pos
                                    .entry((node_style.to_string(), global_i))
                                    .or_insert(0.0);
                                *acc += tex_v;
                                *acc
                            } else {
                                tex_v
                            };
                            weighted_samples.push((eff_v, eff_v, width_val));
                        }
                    }
                }
            }
            EuvChartSeriesData::Bar(blue_val)
                if blue_val.get_coordinate_system() == EuvChartCoordinateSystem::Cartesian2d =>
            {
                anchor_zero = true;
                let vals: Vec<Option<f32>> = resolve_bar_values(blue_val, dataset);
                let s_i0: usize = zoom.get_start_index().min(vals.len());
                let e_i0: usize = zoom.get_end_index().clamp(s_i0, vals.len());
                let use_range: (usize, usize) = if s_i0 < e_i0 {
                    (s_i0, e_i0)
                } else {
                    (0, vals.len())
                };
                for (global_i, opt_v) in vals.iter().enumerate().take(use_range.1).skip(use_range.0)
                {
                    if let Some(bary_v) = *opt_v
                        && bary_v.is_finite()
                    {
                        let span_width: f32 = if zoom.is_zoomed() && !is_x {
                            zoom.sample_visibility_weight(global_i)
                        } else {
                            1.0
                        };
                        if span_width <= 0.0 {
                            continue;
                        }
                        if let Some(active_style) = blue_val.stack_opt() {
                            if bary_v >= 0.0 {
                                let acc: &mut f32 = stack_pos
                                    .entry((active_style.to_string(), global_i))
                                    .or_insert(0.0);
                                *acc += bary_v;
                                weighted_samples.push((0.0, *acc, span_width));
                            } else {
                                let acc: &mut f32 = stack_neg
                                    .entry((active_style.to_string(), global_i))
                                    .or_insert(0.0);
                                *acc += bary_v;
                                weighted_samples.push((*acc, 0.0, span_width));
                            }
                        } else {
                            weighted_samples.push((bary_v, bary_v, span_width));
                        }
                    }
                }
            }
            EuvChartSeriesData::Scatter(scale_factor)
            | EuvChartSeriesData::EffectScatter(scale_factor)
                if scale_factor.get_coordinate_system()
                    == EuvChartCoordinateSystem::Cartesian2d =>
            {
                let pts: Vec<EuvChartScatterPoint> = resolve_scatter_points(scale_factor, dataset);
                for sample_point in pts.iter() {
                    let sample_val: f32 = if is_x {
                        sample_point.get_x()
                    } else {
                        sample_point.get_y()
                    };
                    if sample_val.is_finite() {
                        lo = lo.min(sample_val);
                        hi = hi.max(sample_val);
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
                for (global_i, char_item) in
                    all.iter().enumerate().take(use_range.1).skip(use_range.0)
                {
                    let weight_val: f32 = if zoom.is_zoomed() {
                        zoom.sample_visibility_weight(global_i)
                    } else {
                        1.0
                    };
                    if weight_val > 0.0 {
                        weighted_samples.push((
                            char_item.get_low(),
                            char_item.get_high(),
                            weight_val,
                        ));
                    }
                }
            }
            EuvChartSeriesData::Boxplot(bx) if !is_x => {
                for item in bx.get_items().iter() {
                    lo = lo.min(item.get_min());
                    hi = hi.max(item.get_max());
                    for &overflow_mode in item.get_outliers().iter() {
                        lo = lo.min(overflow_mode);
                        hi = hi.max(overflow_mode);
                    }
                }
            }
            EuvChartSeriesData::PictorialBar(pb) if !is_x => {
                anchor_zero = true;
                for &item_val_primary in pb.get_values().iter() {
                    lo = lo.min(item_val_primary);
                    hi = hi.max(item_val_primary);
                }
            }
            EuvChartSeriesData::Custom(cs) if !is_x => {
                for &item_val_secondary in cs.get_values().iter() {
                    lo = lo.min(item_val_secondary);
                    hi = hi.max(item_val_secondary);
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
    for (item_index, source_val) in series.iter().enumerate() {
        if !visible.get(item_index).copied().unwrap_or(true) {
            continue;
        }
        match source_val.get_data() {
            EuvChartSeriesData::Line(line_item) => {
                let vals: Vec<f32> = resolve_line_values(line_item, dataset)
                    .into_iter()
                    .flatten()
                    .collect();
                if !vals.is_empty() {
                    return vals;
                }
            }
            EuvChartSeriesData::Bar(blue_val) => {
                let vals: Vec<f32> = resolve_bar_values(blue_val, dataset)
                    .into_iter()
                    .flatten()
                    .collect();
                if !vals.is_empty() {
                    return vals;
                }
            }
            EuvChartSeriesData::Candlestick(char_item) => {
                let vals: Vec<f32> = char_item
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
    display_list: &mut DisplayList,
    area: Rect,
    state: &EuvChartState,
    preview: &[f32],
    tokens: ThemeTokens,
) -> EuvChartSliderRects {
    let theme_palette: ThemePalette = tokens.get_palette();
    let track: Rect = Rect::new(
        area.get_x(),
        area.get_y() + 4.0,
        area.get_width(),
        area.get_height() - 8.0,
    );
    display_list.push(DrawCommand::FillRoundedRect {
        rect: track,
        color: theme_palette.get_muted(),
        radius: CornerRadius::all(4.0),
        border: Border::new(1.0, theme_palette.get_border()),
    });
    if preview.len() >= 2 {
        let min_v: f32 = preview.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v: f32 = preview.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let span: f32 = (max_v - min_v).max(1e-5);
        let mut pts: Vec<Point> = Vec::with_capacity(preview.len());
        for (item_index, &item_val) in preview.iter().enumerate() {
            let px: f32 = track.get_x()
                + track.get_width() * ((item_index as f32) / ((preview.len() - 1) as f32));
            let frac: f32 = ((item_val - min_v) / span).clamp(0.0, 1.0);
            let py: f32 =
                track.get_y() + track.get_height() - 2.0 - frac * (track.get_height() - 4.0);
            pts.push(Point::new(px, py));
        }
        draw_polyline(
            display_list,
            &pts,
            theme_palette.get_muted_foreground().multiply_alpha(0.5),
            1.2,
            false,
        );
    }
    let sx: f32 = track.get_x() + track.get_width() * (state.get_zoom_start_pct() * 0.01);
    let ex: f32 = track.get_x() + track.get_width() * (state.get_zoom_end_pct() * 0.01);
    let win_rect: Rect = Rect::new(sx, track.get_y(), (ex - sx).max(8.0), track.get_height());
    display_list.push(DrawCommand::FillRoundedRect {
        rect: win_rect,
        color: theme_palette.get_primary().multiply_alpha(0.24),
        radius: CornerRadius::all(4.0),
        border: Border::new(1.5, theme_palette.get_primary()),
    });
    let hw: f32 = ENGINE_SLIDER_HANDLE_W;
    let max_hx: f32 = (track.right() - hw).max(track.get_x());
    let left_vis_x: f32 = (sx - hw * 0.5).clamp(track.get_x(), max_hx);
    let right_vis_x: f32 = (ex - hw * 0.5).clamp(track.get_x(), max_hx);
    let left_vis: Rect = Rect::new(left_vis_x, area.get_y() + 1.0, hw, area.get_height() - 2.0);
    let right_vis: Rect = Rect::new(right_vis_x, area.get_y() + 1.0, hw, area.get_height() - 2.0);
    for h_rect in [left_vis, right_vis].into_iter() {
        display_list.push(DrawCommand::FillRoundedRect {
            rect: h_rect,
            color: theme_palette.get_primary(),
            radius: CornerRadius::all(hw * 0.5),
            border: Border::new(1.5, theme_palette.get_card()),
        });
        let gx: f32 = h_rect.get_x() + h_rect.get_width() * 0.5;
        let grip_col: Color = theme_palette.get_primary_foreground();
        for dx in [-1.8_f32, 1.8_f32].into_iter() {
            display_list.push(DrawCommand::Line {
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
    display_list: &mut DisplayList,
    plot: Rect,
    hover: Point,
    matched: &[EuvChartDatumHit],
    pointer_type: EuvChartAxisPointerType,
    tokens: ThemeTokens,
) {
    let Some(first) = matched.first() else {
        return;
    };
    let theme_palette: ThemePalette = tokens.get_palette();
    let guide_col: Color = theme_palette.get_muted_foreground().multiply_alpha(0.65);
    let snap_x: f32 = first
        .get_anchor()
        .get_x()
        .clamp(plot.get_x(), plot.get_x() + plot.get_width());
    match pointer_type {
        EuvChartAxisPointerType::None => {}
        EuvChartAxisPointerType::Line => {
            draw_dashed_line(
                display_list,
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
                .map(|rect_bounds: Rect| (rect_bounds.get_width() * 1.45).clamp(16.0, 64.0))
                .unwrap_or(28.0);
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    (snap_x - band_w * 0.5).max(plot.get_x()),
                    plot.get_y(),
                    band_w.min(plot.get_width()),
                    plot.get_height(),
                ),
                color: theme_palette.get_primary().multiply_alpha(0.10),
                radius: CornerRadius::all(2.0),
                border: Border::default(),
            });
        }
        EuvChartAxisPointerType::Cross => {
            let snap_y: f32 = hover
                .get_y()
                .clamp(plot.get_y(), plot.get_y() + plot.get_height());
            draw_dashed_line(
                display_list,
                Point::new(snap_x, plot.get_y()),
                Point::new(snap_x, plot.get_y() + plot.get_height()),
                guide_col,
                1.0,
                4.0,
                3.0,
            );
            draw_dashed_line(
                display_list,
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
    display_list: &mut DisplayList,
    bounds: Rect,
    hover: Point,
    matched: &[EuvChartDatumHit],
    tokens: ThemeTokens,
) {
    if matched.is_empty() {
        return;
    }
    let theme_palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let header: &str = matched[0].get_category_label().as_str();
    let pad_x: f32 = SPACE_MD;
    let pad_y: f32 = SPACE_SM;
    let margin: f32 = ENGINE_CANVAS_MIN_PAD;
    let max_card_h: f32 = (bounds.get_height() - margin * 2.0).max(36.0);
    let header_h: f32 = if header.is_empty() { 0.0 } else { 18.0 };
    let row_pitch: f32 = 16.0;
    let fit_rows: usize =
        (((max_card_h - header_h - pad_y * 2.0) / row_pitch).floor() as usize).clamp(1, 6);
    let max_rows: usize = matched.len().min(fit_rows);
    let header_w: f32 = measure_chart_text_width(header, 10.5, FontWeight::SemiBold);
    let mut max_name_w: f32 = 0.0;
    let mut max_val_w: f32 = 0.0;
    for hit in matched[..max_rows].iter() {
        max_name_w = max_name_w.max(measure_chart_text_width(
            hit.get_series_name().as_str(),
            10.0,
            FontWeight::Normal,
        ));
        max_val_w = max_val_w.max(measure_chart_text_width(
            hit.get_detail().as_str(),
            10.0,
            FontWeight::SemiBold,
        ));
    }
    let dot_offset: f32 = 12.0;
    let col_gap: f32 = 10.0;
    let natural_inner_w: f32 = header_w.max(dot_offset + max_name_w + col_gap + max_val_w + 4.0);
    let max_avail_w: f32 = (bounds.get_width() - margin * 2.0).max(88.0);
    let card_w: f32 = (natural_inner_w + pad_x * 2.0)
        .clamp(112.0, ENGINE_TOOLTIP_MAX_W)
        .min(max_avail_w);
    let card_h: f32 = (header_h + (max_rows as f32) * row_pitch + pad_y * 2.0).min(max_card_h);
    let right_x: f32 = hover.get_x() + 14.0;
    let left_x: f32 = hover.get_x() - card_w - 14.0;
    let raw_x: f32 = if right_x + card_w <= bounds.right() - margin {
        right_x
    } else if left_x >= bounds.get_x() + margin {
        left_x
    } else {
        right_x
    };
    let card_x: f32 = raw_x.clamp(
        bounds.get_x() + margin,
        (bounds.right() - card_w - margin).max(bounds.get_x() + margin),
    );
    let card_y: f32 = (hover.get_y() - card_h * 0.5).clamp(
        bounds.get_y() + margin,
        (bounds.bottom() - card_h - margin).max(bounds.get_y() + margin),
    );
    let card_rect: Rect = Rect::new(card_x, card_y, card_w, card_h);
    let rad: CornerRadius = CornerRadius::all(geometry.get_radius_md());
    display_list.push(DrawCommand::FillRoundedRect {
        rect: card_rect,
        color: theme_palette.get_card().multiply_alpha(0.96),
        radius: rad,
        border: Border::new(geometry.get_border_width(), theme_palette.get_border()),
    });
    let inner_w: f32 = (card_w - pad_x * 2.0).max(48.0);
    let mut cy: f32 = card_y + pad_y;
    if !header.is_empty()
        && let Some(fitted_header) =
            fit_chart_text_to_width(header, inner_w, 10.5, FontWeight::SemiBold)
    {
        let h_h: f32 = measure_chart_text_height(10.5);
        draw_label(
            display_list,
            Rect::new(card_x + pad_x, cy, inner_w, h_h),
            fitted_header,
            10.5,
            FontWeight::SemiBold,
            TextAlign::Left,
            theme_palette.get_foreground(),
        );
        cy += header_h;
    }
    let row_text_w: f32 = (inner_w - dot_offset).max(36.0);
    let val_share: f32 = (max_val_w + 4.0)
        .min((row_text_w - col_gap) * 0.62)
        .max((row_text_w - col_gap) * 0.32);
    let val_w: f32 = val_share.max(16.0);
    let name_w: f32 = (row_text_w - val_w - col_gap).max(16.0);
    let row_h: f32 = measure_chart_text_height(10.0);
    for hit in matched[..max_rows].iter() {
        display_list.push(DrawCommand::Circle {
            center: Point::new(card_x + pad_x + 3.5, cy + row_h * 0.5),
            radius: 3.5,
            color: hit.get_color(),
        });
        if let Some(fitted_name) = fit_chart_text_to_width(
            hit.get_series_name().as_str(),
            name_w,
            10.0,
            FontWeight::Normal,
        ) {
            draw_label(
                display_list,
                Rect::new(card_x + pad_x + dot_offset, cy, name_w, row_h),
                fitted_name,
                10.0,
                FontWeight::Normal,
                TextAlign::Left,
                theme_palette.get_muted_foreground(),
            );
        }
        if let Some(fitted_val) =
            fit_chart_text_to_width(hit.get_detail().as_str(), val_w, 10.0, FontWeight::SemiBold)
        {
            draw_label(
                display_list,
                Rect::new(
                    card_x + pad_x + dot_offset + name_w + col_gap,
                    cy,
                    val_w,
                    row_h,
                ),
                fitted_val,
                10.0,
                FontWeight::SemiBold,
                TextAlign::Right,
                theme_palette.get_foreground(),
            );
        }
        cy += row_pitch;
    }
}
