use super::*;

fn standard_viewports() -> [(&'static str, Rect); 3] {
    [
        ("desktop_900x420", Rect::new(0.0, 0.0, 900.0, 420.0)),
        ("tablet_540x360", Rect::new(0.0, 0.0, 540.0, 360.0)),
        ("mobile_320x300", Rect::new(0.0, 0.0, 320.0, 300.0)),
    ]
}

fn standard_themes() -> [(&'static str, ThemeTokens); 2] {
    [
        (
            "light",
            ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light),
        ),
        (
            "dark",
            ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark),
        ),
    ]
}

fn rects_strictly_intersect(first: Rect, second: Rect, tolerance: f32) -> bool {
    first.get_x() < second.right() - tolerance
        && first.right() > second.get_x() + tolerance
        && first.get_y() < second.bottom() - tolerance
        && first.bottom() > second.get_y() + tolerance
}

fn sat_triangles_overlap(tri_a: [Point; 3], tri_b: [Point; 3], tolerance: f32) -> bool {
    let tris: [[Point; 3]; 2] = [tri_a, tri_b];
    for tri in tris.iter() {
        for edge_i in 0..3 {
            let p0: Point = tri[edge_i];
            let p1: Point = tri[(edge_i + 1) % 3];
            let ex: f32 = p1.get_x() - p0.get_x();
            let ey: f32 = p1.get_y() - p0.get_y();
            let len: f32 = (ex * ex + ey * ey).sqrt();
            if len < 1e-4 {
                continue;
            }
            let nx: f32 = -ey / len;
            let ny: f32 = ex / len;
            let mut min_a: f32 = f32::INFINITY;
            let mut max_a: f32 = f32::NEG_INFINITY;
            for pt in tri_a.iter() {
                let proj: f32 = pt.get_x() * nx + pt.get_y() * ny;
                min_a = min_a.min(proj);
                max_a = max_a.max(proj);
            }
            let mut min_b: f32 = f32::INFINITY;
            let mut max_b: f32 = f32::NEG_INFINITY;
            for pt in tri_b.iter() {
                let proj: f32 = pt.get_x() * nx + pt.get_y() * ny;
                min_b = min_b.min(proj);
                max_b = max_b.max(proj);
            }
            if max_a - tolerance <= min_b || max_b - tolerance <= min_a {
                return false;
            }
        }
    }
    true
}

fn point_to_segment_distance(point: Point, seg_a: Point, seg_b: Point) -> f32 {
    let dx: f32 = seg_b.get_x() - seg_a.get_x();
    let dy: f32 = seg_b.get_y() - seg_a.get_y();
    let len_sq: f32 = dx * dx + dy * dy;
    let t_val: f32 = if len_sq <= 1e-5 {
        0.0
    } else {
        (((point.get_x() - seg_a.get_x()) * dx + (point.get_y() - seg_a.get_y()) * dy) / len_sq)
            .clamp(0.0, 1.0)
    };
    let cx: f32 = seg_a.get_x() + dx * t_val;
    let cy: f32 = seg_a.get_y() + dy * t_val;
    ((point.get_x() - cx).powi(2) + (point.get_y() - cy).powi(2)).sqrt()
}

fn point_inside_triangle(point: Point, tri: [Point; 3]) -> bool {
    let c0: f32 = (tri[1].get_x() - tri[0].get_x()) * (point.get_y() - tri[0].get_y())
        - (tri[1].get_y() - tri[0].get_y()) * (point.get_x() - tri[0].get_x());
    let c1: f32 = (tri[2].get_x() - tri[1].get_x()) * (point.get_y() - tri[1].get_y())
        - (tri[2].get_y() - tri[1].get_y()) * (point.get_x() - tri[1].get_x());
    let c2: f32 = (tri[0].get_x() - tri[2].get_x()) * (point.get_y() - tri[2].get_y())
        - (tri[0].get_y() - tri[2].get_y()) * (point.get_x() - tri[2].get_x());
    let has_neg: bool = c0.min(c1).min(c2) < 0.0;
    let has_pos: bool = c0.max(c1).max(c2) > 0.0;
    !(has_neg && has_pos)
}

fn assert_display_list_layout_invariants(
    label: &str,
    option: &EuvChartOption,
    bounds: Rect,
    display_list: &DisplayList,
    render_result: &EuvChartRenderResult,
) {
    let mut clips: Vec<Rect> = vec![bounds];
    let mut text_runs: Vec<(Rect, String, f32)> = Vec::new();
    for cmd in display_list.get_commands().iter() {
        match cmd {
            DrawCommand::PushClip(clip_rect) => {
                let current_clip: Rect = clips.last().copied().unwrap_or(bounds);
                clips.push(current_clip.intersect(*clip_rect).unwrap_or_default());
            }
            DrawCommand::PopClip => {
                if clips.len() > 1 {
                    let _: Option<Rect> = clips.pop();
                }
            }
            DrawCommand::TextRun { rect, text, style } => {
                if text.is_empty() {
                    continue;
                }
                let active_clip: Rect = clips.last().copied().unwrap_or(bounds);
                assert!(
                    rect.get_x().is_finite()
                        && rect.get_y().is_finite()
                        && rect.get_width().is_finite()
                        && rect.get_height().is_finite(),
                    "{label}: non-finite TextRun {text:?} rect={rect:?}"
                );
                assert!(
                    rect.get_height() + 0.5 >= style.get_font_size() * 1.15,
                    "{label}: TextRun {text:?} height too small for font {}: rect={rect:?}",
                    style.get_font_size()
                );
                assert!(
                    rect.get_x() >= bounds.get_x() + 0.5
                        && rect.right() <= bounds.right() - 0.5
                        && rect.get_y() >= bounds.get_y() + 0.5
                        && rect.bottom() <= bounds.bottom() - 0.5,
                    "{label}: TextRun {text:?} out of canvas bounds: rect={rect:?} bounds={bounds:?}"
                );
                assert!(
                    rect.get_x() >= active_clip.get_x() - 0.35
                        && rect.right() <= active_clip.right() + 0.35
                        && rect.get_y() >= active_clip.get_y() + 0.25
                        && rect.bottom() <= active_clip.bottom() + 0.35,
                    "{label}: TextRun {text:?} clipped by active clip: rect={rect:?} clip={active_clip:?}"
                );
                text_runs.push((*rect, text.clone(), style.get_font_size()));
            }
            DrawCommand::Circle { center, radius, .. } => {
                if clips.len() == 1 {
                    assert!(
                        center.get_x() - *radius >= bounds.get_x() - 0.5
                            && center.get_x() + *radius <= bounds.right() + 0.5
                            && center.get_y() - *radius >= bounds.get_y() - 0.5
                            && center.get_y() + *radius <= bounds.bottom() + 0.5,
                        "{label}: unclipped Circle out of bounds: center={center:?} r={radius} bounds={bounds:?}"
                    );
                }
            }
            DrawCommand::Triangle { p0, p1, p2, .. } if clips.len() == 1 => {
                for pt in [*p0, *p1, *p2].into_iter() {
                    assert!(
                        pt.get_x() >= bounds.get_x() - 0.5
                            && pt.get_x() <= bounds.right() + 0.5
                            && pt.get_y() >= bounds.get_y() - 0.5
                            && pt.get_y() <= bounds.bottom() + 0.5,
                        "{label}: unclipped Triangle vertex out of bounds: pt={pt:?} bounds={bounds:?}"
                    );
                }
            }
            _ => {}
        }
    }
    for first_idx in 0..text_runs.len() {
        for second_idx in (first_idx + 1)..text_runs.len() {
            let (first_rect, ref first_text, _): (Rect, String, f32) = text_runs[first_idx];
            let (second_rect, ref second_text, _): (Rect, String, f32) = text_runs[second_idx];
            assert!(
                !rects_strictly_intersect(first_rect, second_rect, 0.25),
                "{label}: Text-vs-Text overlap between {first_text:?} ({first_rect:?}) and {second_text:?} ({second_rect:?})"
            );
        }
    }
    let plot_rect: Rect = render_result.get_plot_rect();
    assert!(
        plot_rect.get_width() > 0.0 && plot_rect.get_height() > 0.0,
        "{label}: degenerate plot_rect={plot_rect:?}"
    );
    let legend_hits: &[EuvChartLegendHit] = render_result.get_legend_hits().as_slice();
    for (idx_a, hit_a) in legend_hits.iter().enumerate() {
        let chip_a: Rect = hit_a.get_rect();
        assert!(
            chip_a.get_x() >= bounds.get_x() + 0.5
                && chip_a.right() <= bounds.right() - 0.5
                && chip_a.get_y() >= bounds.get_y() + 0.5
                && chip_a.bottom() <= bounds.bottom() - 0.5,
            "{label}: Legend chip {:?} out of bounds: rect={chip_a:?} bounds={bounds:?}",
            hit_a.get_name()
        );
        assert!(
            !rects_strictly_intersect(chip_a, plot_rect, 0.25),
            "{label}: Legend chip {:?} ({chip_a:?}) overlaps plot_rect ({plot_rect:?})",
            hit_a.get_name()
        );
        for hit_b in legend_hits.iter().skip(idx_a + 1) {
            assert!(
                !rects_strictly_intersect(chip_a, hit_b.get_rect(), 0.25),
                "{label}: Legend chips {:?} ({chip_a:?}) and {:?} ({:?}) overlap",
                hit_a.get_name(),
                hit_b.get_name(),
                hit_b.get_rect()
            );
        }
    }
    if let Some(slider_rects) = render_result.slider_rects_opt() {
        let slider_rect: Rect = slider_rects.get_track_rect();
        assert!(
            slider_rect.get_x() >= bounds.get_x() + 0.5
                && slider_rect.right() <= bounds.right() - 0.5
                && slider_rect.get_y() >= bounds.get_y() + 0.5
                && slider_rect.bottom() <= bounds.bottom() - 0.5,
            "{label}: DataZoom slider out of bounds: rect={slider_rect:?} bounds={bounds:?}"
        );
        assert!(
            slider_rect.get_y() >= plot_rect.bottom() - 0.25,
            "{label}: DataZoom slider ({slider_rect:?}) overlaps plot_rect ({plot_rect:?})"
        );
        for (txt_rect, txt, _) in text_runs.iter() {
            assert!(
                !rects_strictly_intersect(*txt_rect, slider_rect, 0.25),
                "{label}: TextRun {txt:?} ({txt_rect:?}) collides with DataZoom slider ({slider_rect:?})"
            );
        }
    }
    if let Some(title_cfg) = option.title_opt()
        && !title_cfg.get_text().is_empty()
    {
        let title_prefix: String = title_cfg.get_text().chars().take(3).collect();
        let matched_title: Option<&(Rect, String, f32)> =
            text_runs
                .iter()
                .find(|(_, txt, fs): &&(Rect, String, f32)| {
                    *fs >= 13.0 && txt.starts_with(title_prefix.as_str())
                });
        assert!(
            matched_title.is_some(),
            "{label}: expected chart title starting with {title_prefix:?} to render"
        );
        if let Some((title_rect, title_drawn, _)) = matched_title {
            assert!(
                !rects_strictly_intersect(*title_rect, plot_rect, 0.25),
                "{label}: Title {title_drawn:?} ({title_rect:?}) collides with plot_rect ({plot_rect:?})"
            );
            if let Some(tb) = option.toolbox_opt()
                && tb.get_show()
            {
                let btn_count: usize = usize::from(tb.get_restore())
                    + usize::from(tb.get_magic_type())
                    + usize::from(tb.get_data_view())
                    + usize::from(tb.get_fullscreen());
                if btn_count > 0 {
                    let tb_w: f32 = (btn_count as f32) * 32.0;
                    let tb_left: f32 = bounds.right() - 8.0 - tb_w;
                    assert!(
                        title_rect.right() <= tb_left + 1.0,
                        "{label}: Title {title_drawn:?} ({title_rect:?}) collides with Toolbox right zone starting at {tb_left:.1}"
                    );
                }
            }
        }
    }
}

fn verify_chart_layout_matrix(name: &str, option: &EuvChartOption) {
    let viewports: [(&str, Rect); 3] = standard_viewports();
    let themes: [(&str, ThemeTokens); 2] = standard_themes();
    let state: EuvChartState = EuvChartState::from_option(option);
    for (vp_name, bounds) in viewports.into_iter() {
        for (theme_name, tokens) in themes.into_iter() {
            let mut display_list: DisplayList = DisplayList::default();
            display_list.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
            let render_result: EuvChartRenderResult = EuvChartState::render_to_display_list(
                option,
                &state,
                bounds,
                tokens,
                &mut display_list,
            );
            let tag: String = format!("{name}/{vp_name}/{theme_name}");
            assert_display_list_layout_invariants(
                tag.as_str(),
                option,
                bounds,
                &display_list,
                &render_result,
            );
        }
    }
}

fn assert_graph_arrow_and_node_geometry(
    label: &str,
    bounds: Rect,
    display_list: &DisplayList,
    expected_nodes: usize,
) {
    let cmds: &[DrawCommand] = display_list.get_commands().as_slice();
    let mut nodes: Vec<(Point, f32)> = Vec::new();
    let mut arrows: Vec<[Point; 3]> = Vec::new();
    let mut labels: Vec<(Rect, String)> = Vec::new();
    let mut idx: usize = 0;
    while idx < cmds.len() {
        match &cmds[idx] {
            DrawCommand::Circle {
                center: halo_c,
                radius: halo_r,
                ..
            } => {
                if let Some(DrawCommand::Circle {
                    center: fill_c,
                    radius: fill_r,
                    ..
                }) = cmds.get(idx + 1)
                    && (halo_c.get_x() - fill_c.get_x()).abs() < 0.01
                    && (halo_c.get_y() - fill_c.get_y()).abs() < 0.01
                    && *halo_r > *fill_r
                {
                    nodes.push((*fill_c, *fill_r));
                    idx += 2;
                    continue;
                }
            }
            DrawCommand::Triangle { p0, p1, p2, .. } => {
                arrows.push([*p0, *p1, *p2]);
            }
            DrawCommand::TextRun { rect, text, .. } if !text.is_empty() => {
                labels.push((*rect, text.clone()));
            }
            _ => {}
        }
        idx += 1;
    }
    assert_eq!(
        nodes.len(),
        expected_nodes,
        "{label}: expected {expected_nodes} graph nodes, found {}",
        nodes.len()
    );
    assert!(
        !arrows.is_empty(),
        "{label}: directed graph emitted zero arrowheads"
    );
    for (node_a, &(center_a, rad_a)) in nodes.iter().enumerate() {
        assert!(
            center_a.get_x() - rad_a >= bounds.get_x() + 0.5
                && center_a.get_x() + rad_a <= bounds.right() - 0.5
                && center_a.get_y() - rad_a >= bounds.get_y() + 0.5
                && center_a.get_y() + rad_a <= bounds.bottom() - 0.5,
            "{label}: Graph node {node_a} out of bounds: center={center_a:?} r={rad_a} bounds={bounds:?}"
        );
        for (node_b, &(center_b, rad_b)) in nodes.iter().enumerate().skip(node_a + 1) {
            let dx: f32 = center_a.get_x() - center_b.get_x();
            let dy: f32 = center_a.get_y() - center_b.get_y();
            let dist: f32 = (dx * dx + dy * dy).sqrt();
            assert!(
                dist >= rad_a + rad_b - 0.1,
                "{label}: Graph nodes {node_a} and {node_b} overlap: dist={dist:.2} < r_a+r_b={:.2}",
                rad_a + rad_b
            );
        }
    }
    for (arr_i, &tri) in arrows.iter().enumerate() {
        for pt in tri.iter() {
            assert!(
                pt.get_x() >= bounds.get_x() + 0.5
                    && pt.get_x() <= bounds.right() - 0.5
                    && pt.get_y() >= bounds.get_y() + 0.5
                    && pt.get_y() <= bounds.bottom() - 0.5,
                "{label}: Arrowhead {arr_i} vertex {pt:?} outside bounds {bounds:?}"
            );
        }
        for (node_i, &(center, rad)) in nodes.iter().enumerate() {
            assert!(
                !point_inside_triangle(center, tri),
                "{label}: Arrowhead {arr_i} encloses node {node_i} center {center:?}"
            );
            let d0: f32 = point_to_segment_distance(center, tri[0], tri[1]);
            let d1: f32 = point_to_segment_distance(center, tri[1], tri[2]);
            let d2: f32 = point_to_segment_distance(center, tri[2], tri[0]);
            let min_d: f32 = d0.min(d1).min(d2);
            assert!(
                min_d >= rad - 0.05,
                "{label}: Arrowhead {arr_i} enters node {node_i} interior: dist={min_d:.2} < rad={rad:.2}"
            );
        }
        for (arr_j, &tri_b) in arrows.iter().enumerate().skip(arr_i + 1) {
            assert!(
                !sat_triangles_overlap(tri, tri_b, 0.1),
                "{label}: Arrowheads {arr_i} ({tri:?}) and {arr_j} ({tri_b:?}) overlap"
            );
        }
    }
    for (lbl_rect, lbl_text) in labels.iter() {
        for (node_i, &(center, rad)) in nodes.iter().enumerate() {
            let node_box: Rect = Rect::new(
                center.get_x() - rad,
                center.get_y() - rad,
                rad * 2.0,
                rad * 2.0,
            );
            assert!(
                !rects_strictly_intersect(*lbl_rect, node_box, 0.25),
                "{label}: Label {lbl_text:?} ({lbl_rect:?}) overlaps graph node {node_i} ({node_box:?})"
            );
        }
    }
}

#[test]
fn cartesian_line_bar_scatter_candlestick_boxplot_heatmap_zero_overlap_and_clipping() {
    let dense_cats: Vec<String> = (1..=14)
        .map(|day_idx: usize| format!("2026-03-{day_idx:02}"))
        .collect();
    let mut direct_line: EuvChartLineSeries = EuvChartLineSeries::from_values(vec![
        120.0, 145.0, 162.0, 198.0, 224.0, 260.0, 240.0, 290.0, 315.0, 342.0, 310.0, 355.0, 378.0,
        412.0,
    ])
    .smooth(true)
    .area(0.26)
    .stack("total")
    .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
    .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Min, "Low"))
    .mark_line(EuvChartMarkLine::new(EuvChartMarkLineKind::Average, "Avg"))
    .mark_area(EuvChartMarkArea::x_range(4.0, 7.0, "Promo Window"));
    let _: &mut EuvChartLineSeries = direct_line.set_show_labels(true);
    let line_opt: EuvChartOption = EuvChartOption::default()
        .title(
            EuvChartTitle::new("Global Production Telemetry Throughput & Latency Trends")
                .subtext("Stacked smooth area + step series + MarkPoint / MarkLine / MarkArea"),
        )
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::default().range(0.0, 100.0))
        .x_axis(EuvChartAxis::category(dense_cats).name("Date"))
        .y_axis(EuvChartAxis::default().name("Requests").unit_suffix("k"))
        .add_series(EuvChartSeries::new(
            "Direct Traffic",
            EuvChartSeriesData::Line(direct_line),
        ))
        .add_series(EuvChartSeries::new(
            "Organic Search",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    60.0, 72.0, 80.0, 96.0, 108.0, 116.0, 112.0, 126.0, 134.0, 148.0, 140.0, 155.0,
                    162.0, 178.0,
                ])
                .smooth(true)
                .area(0.20)
                .stack("total"),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Referral Partner",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    42.0, 48.0, 56.0, 64.0, 70.0, 82.0, 76.0, 90.0, 96.0, 102.0, 98.0, 110.0,
                    118.0, 124.0,
                ])
                .step(EuvChartStepMode::Middle)
                .dashed(true),
            ),
        ));
    verify_chart_layout_matrix("cartesian_line_marks_full", &line_opt);
    let quarters: Vec<String> = vec![
        "Q1 2025".to_string(),
        "Q2 2025".to_string(),
        "Q3 2025".to_string(),
        "Q4 2025".to_string(),
        "Q1 2026".to_string(),
        "Q2 2026".to_string(),
    ];
    let mut margin_line: EuvChartLineSeries =
        EuvChartLineSeries::from_values(vec![28.0, 31.0, 34.0, 33.0, 37.0, 41.0])
            .axes(0, 1)
            .smooth(true);
    let _: &mut EuvChartLineSeries = margin_line.set_show_labels(true);
    let grouped_bar_opt: EuvChartOption = EuvChartOption::default()
        .title(
            EuvChartTitle::new("Quarterly Revenue vs Net Profit & Margin")
                .subtext("Dual Y-axis grouped and stacked bars with data labels"),
        )
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default())
        .x_axis(EuvChartAxis::category(quarters).name("Fiscal Quarter"))
        .y_axis(EuvChartAxis::default().name("Amount").unit_suffix("M"))
        .y_axis(
            EuvChartAxis::default()
                .name("Margin")
                .unit_suffix("%")
                .position(EuvChartPosition::Right),
        )
        .add_series(EuvChartSeries::new(
            "Cloud Revenue",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![120.0, 152.0, 188.0, 174.0, 232.0, 276.0])
                    .axes(0, 0)
                    .stack("rev")
                    .show_background(true)
                    .show_labels(true),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Edge Revenue",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![44.0, 58.0, 62.0, 74.0, 88.0, 96.0])
                    .axes(0, 0)
                    .stack("rev")
                    .show_labels(true),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Gross Margin",
            EuvChartSeriesData::Line(margin_line),
        ));
    verify_chart_layout_matrix("cartesian_grouped_stacked_bar_dual_y", &grouped_bar_opt);
    let hbar_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Cross-Platform Render Share"))
        .legend(EuvChartLegend::at(EuvChartPosition::Bottom))
        .x_axis(EuvChartAxis::default().max(100.0).unit_suffix("%"))
        .y_axis(EuvChartAxis::category(vec![
            "macOS Metal".to_string(),
            "WebGPU / WebGL2".to_string(),
            "Android Vulkan".to_string(),
            "Windows DirectX".to_string(),
            "Linux Vulkan".to_string(),
            "HarmonyOS Ark".to_string(),
        ]))
        .add_series(EuvChartSeries::new(
            "Native Share",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![98.0, 94.0, 91.0, 88.0, 84.0, 79.0])
                    .show_background(true)
                    .show_labels(true),
            ),
        ));
    verify_chart_layout_matrix("cartesian_horizontal_bar", &hbar_opt);
    let scatter_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Cluster Latency vs Throughput"))
        .legend(EuvChartLegend::at(EuvChartPosition::Right))
        .visual_map(EuvChartVisualMap::continuous(10.0, 100.0).position(EuvChartPosition::Left))
        .x_axis(EuvChartAxis::default().min(0.0).max(100.0).name("CPU %"))
        .y_axis(EuvChartAxis::default().min(0.0).max(100.0).name("FPS"))
        .add_series(EuvChartSeries::new(
            "Benchmarks",
            EuvChartSeriesData::Scatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(8.0, 95.0)
                        .size(8.0)
                        .label("M4 Max"),
                    EuvChartScatterPoint::new(14.0, 92.0)
                        .size(7.0)
                        .label("M3 Pro"),
                    EuvChartScatterPoint::new(22.0, 84.0)
                        .size(9.0)
                        .label("RTX 4090"),
                    EuvChartScatterPoint::new(45.0, 72.0)
                        .size(8.0)
                        .label("Snapdragon"),
                    EuvChartScatterPoint::new(78.0, 48.0)
                        .size(10.0)
                        .label("WebGL2"),
                    EuvChartScatterPoint::new(92.0, 26.0)
                        .size(9.0)
                        .label("Legacy DOM"),
                ])
                .show_labels(true),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Hotspots",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(5.0, 98.0).size(7.0).label("Peak"),
                    EuvChartScatterPoint::new(96.0, 8.0).size(7.0).label("Tail"),
                ])
                .show_labels(true),
            ),
        ));
    verify_chart_layout_matrix("cartesian_scatter_visual_map", &scatter_opt);
    let kline_cats: Vec<String> = (1..=16)
        .map(|day_idx: usize| format!("D{day_idx:02}"))
        .collect();
    let kline_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("OHLC Candlestick + MA5"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .data_zoom(EuvChartDataZoom::default().range(10.0, 90.0))
        .x_axis(EuvChartAxis::category(kline_cats))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "OHLC",
            EuvChartSeriesData::Candlestick(EuvChartCandlestickSeries::new(vec![
                EuvChartOhlcPoint::new(100.0, 112.0, 96.0, 118.0),
                EuvChartOhlcPoint::new(112.0, 105.0, 101.0, 116.0),
                EuvChartOhlcPoint::new(105.0, 124.0, 103.0, 128.0),
                EuvChartOhlcPoint::new(124.0, 120.0, 117.0, 130.0),
                EuvChartOhlcPoint::new(120.0, 136.0, 118.0, 141.0),
                EuvChartOhlcPoint::new(136.0, 132.0, 129.0, 140.0),
                EuvChartOhlcPoint::new(132.0, 144.0, 130.0, 149.0),
                EuvChartOhlcPoint::new(144.0, 139.0, 135.0, 148.0),
                EuvChartOhlcPoint::new(139.0, 151.0, 137.0, 155.0),
                EuvChartOhlcPoint::new(151.0, 146.0, 141.0, 156.0),
                EuvChartOhlcPoint::new(146.0, 158.0, 144.0, 162.0),
                EuvChartOhlcPoint::new(158.0, 153.0, 149.0, 161.0),
                EuvChartOhlcPoint::new(153.0, 166.0, 150.0, 170.0),
                EuvChartOhlcPoint::new(166.0, 160.0, 157.0, 169.0),
                EuvChartOhlcPoint::new(160.0, 172.0, 158.0, 176.0),
                EuvChartOhlcPoint::new(172.0, 168.0, 164.0, 178.0),
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "MA5",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    106.0, 108.0, 112.0, 116.0, 121.0, 127.0, 134.0, 138.0, 142.0, 146.0, 150.0,
                    153.0, 157.0, 161.0, 165.0, 169.0,
                ])
                .smooth(true),
            ),
        ));
    verify_chart_layout_matrix("cartesian_candlestick_datazoom", &kline_opt);
    let boxplot_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Frame P99 Distribution"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(vec![
            "CPU Layout".to_string(),
            "GPU Compute".to_string(),
            "Hybrid Auto".to_string(),
            "Software Fallback".to_string(),
        ]))
        .y_axis(EuvChartAxis::default().unit_suffix("ms"))
        .add_series(EuvChartSeries::new(
            "Latency",
            EuvChartSeriesData::Boxplot(EuvChartBoxplotSeries::new(vec![
                EuvChartBoxplotItem::new(3.2, 4.8, 6.1, 7.9, 9.8).outliers(vec![12.4]),
                EuvChartBoxplotItem::new(0.9, 1.4, 2.0, 2.8, 3.6),
                EuvChartBoxplotItem::new(1.1, 1.6, 2.3, 3.1, 4.0).outliers(vec![6.2]),
                EuvChartBoxplotItem::new(5.5, 7.4, 9.2, 11.8, 14.2).outliers(vec![17.9]),
            ])),
        ));
    verify_chart_layout_matrix("cartesian_boxplot", &boxplot_opt);
    let mut heat_cells: Vec<EuvChartHeatmapCell> = Vec::new();
    for x_i in 0..6usize {
        for y_i in 0..5usize {
            let val: f32 = ((x_i * 15 + y_i * 17 + 12) % 98) as f32;
            heat_cells.push(EuvChartHeatmapCell::new(x_i, y_i, val));
        }
    }
    let heatmap_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Cluster Load Matrix"))
        .visual_map(
            EuvChartVisualMap::piecewise(vec![
                EuvChartVisualPiece::new(Some(0.0), Some(30.0), "Low", Color::hex(0x22C55E)),
                EuvChartVisualPiece::new(Some(30.0), Some(65.0), "Medium", Color::hex(0xF59E0B)),
                EuvChartVisualPiece::new(Some(65.0), Some(100.0), "High", Color::hex(0xEF4444)),
            ])
            .position(EuvChartPosition::Bottom),
        )
        .x_axis(EuvChartAxis::category(vec![
            "00:00".to_string(),
            "04:00".to_string(),
            "08:00".to_string(),
            "12:00".to_string(),
            "16:00".to_string(),
            "20:00".to_string(),
        ]))
        .y_axis(EuvChartAxis::category(vec![
            "Mon".to_string(),
            "Tue".to_string(),
            "Wed".to_string(),
            "Thu".to_string(),
            "Fri".to_string(),
        ]))
        .add_series(EuvChartSeries::new(
            "Load",
            EuvChartSeriesData::Heatmap(EuvChartHeatmapSeries::new(heat_cells).show_labels(true)),
        ));
    verify_chart_layout_matrix("cartesian_heatmap_piecewise", &heatmap_opt);
    let cartesian_lines_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Cartesian Bidirectional Flow Arcs"))
        .x_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .y_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .add_series(EuvChartSeries::new(
            "Flows",
            EuvChartSeriesData::Lines(EuvChartLinesSeries::new(vec![
                EuvChartFlowArc::new("Node A", "Node B", (15.0, 20.0), (85.0, 75.0), 42.0),
                EuvChartFlowArc::new("Node B", "Node A", (85.0, 75.0), (15.0, 20.0), 36.0),
                EuvChartFlowArc::new("Node B", "Node C", (85.0, 75.0), (35.0, 88.0), 19.0),
            ])),
        ));
    verify_chart_layout_matrix("cartesian_lines_arcs", &cartesian_lines_opt);
    let pictorial_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Pictorial Bar Capacity Tiers"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(vec![
            "Starter".to_string(),
            "Growth".to_string(),
            "Scale".to_string(),
            "Enterprise".to_string(),
        ]))
        .y_axis(EuvChartAxis::default().max(100.0))
        .add_series(EuvChartSeries::new(
            "Utilization",
            EuvChartSeriesData::PictorialBar(EuvChartPictorialBarSeries::new(
                vec![46.0, 78.0, 64.0, 92.0],
                EuvChartSymbol::RoundRect,
            )),
        ));
    verify_chart_layout_matrix("cartesian_pictorial_bar", &pictorial_opt);
}

#[test]
fn radial_pie_donut_rose_radar_gauge_polar_zero_overlap_and_clipping() {
    let many_slices: Vec<EuvChartPieSlice> = vec![
        EuvChartPieSlice::new("Search Engine", 380.0).selected(true),
        EuvChartPieSlice::new("Direct Access", 260.0),
        EuvChartPieSlice::new("Social Referral", 185.0),
        EuvChartPieSlice::new("邮件营销", 142.0),
        EuvChartPieSlice::new("Partner API", 118.0),
        EuvChartPieSlice::new("Video Ads", 92.0),
        EuvChartPieSlice::new("Organic Blog", 68.0),
        EuvChartPieSlice::new("Docs Portal", 44.0),
        EuvChartPieSlice::new("Newsletter", 26.0),
        EuvChartPieSlice::new("Other Sources", 18.0),
    ];
    let pie_opt: EuvChartOption = EuvChartOption::default()
        .title(
            EuvChartTitle::new("Acquisition Channel Breakdown")
                .subtext("Ten slices including CJK and narrow wedges"),
        )
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default().magic_type(false))
        .add_series(EuvChartSeries::new(
            "Channels",
            EuvChartSeriesData::Pie(
                EuvChartPieSeries::new(many_slices.clone())
                    .donut(0.42)
                    .pad_angle(1.5),
            ),
        ));
    verify_chart_layout_matrix("radial_donut_ten_slices", &pie_opt);
    let rose_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Nightingale Rose Distribution"))
        .legend(EuvChartLegend::at(EuvChartPosition::Bottom))
        .add_series(EuvChartSeries::new(
            "Rose",
            EuvChartSeriesData::Pie(
                EuvChartPieSeries::new(many_slices)
                    .donut(0.24)
                    .rose(EuvChartRoseType::Radius),
            ),
        ));
    verify_chart_layout_matrix("radial_rose_ten_slices", &rose_opt);
    let radar_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Cross-Platform Architecture Benchmark"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .radar(
            EuvChartRadar::new(vec![
                EuvChartRadarIndicator::new("Frame Throughput (FPS)".to_string(), 0.0, 120.0),
                EuvChartRadarIndicator::new("内存占用峰值".to_string(), 0.0, 100.0),
                EuvChartRadarIndicator::new("Cold Startup Latency".to_string(), 0.0, 100.0),
                EuvChartRadarIndicator::new("Binary Footprint".to_string(), 0.0, 100.0),
                EuvChartRadarIndicator::new("Thermal Headroom".to_string(), 0.0, 100.0),
                EuvChartRadarIndicator::new("渲染稳定性".to_string(), 0.0, 100.0),
            ])
            .shape(EuvChartRadarShape::Polygon),
        )
        .add_series(EuvChartSeries::new(
            "Profile",
            EuvChartSeriesData::Radar(EuvChartRadarSeries::new(vec![
                EuvChartRadarItem::new("euv Native", vec![120.0, 94.0, 97.0, 93.0, 92.0, 96.0]),
                EuvChartRadarItem::new("WebView Stack", vec![60.0, 48.0, 44.0, 38.0, 52.0, 58.0]),
            ])),
        ));
    verify_chart_layout_matrix("radial_radar_long_cjk_labels", &radar_opt);
    let gauge_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("GPU Frame Budget Utilization"))
        .add_series(EuvChartSeries::new(
            "Efficiency",
            EuvChartSeriesData::Gauge(
                EuvChartGaugeSeries::new(84.5, 0.0, 100.0)
                    .unit("%")
                    .title("GPU Efficiency Budget"),
            ),
        ));
    verify_chart_layout_matrix("radial_gauge_budget", &gauge_opt);
    let polar_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Directional Wind Profile"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .polar(EuvChartPolar::new(
            EuvChartAxis::category(vec![
                "North".to_string(),
                "NorthEast".to_string(),
                "East".to_string(),
                "SouthEast".to_string(),
                "South".to_string(),
                "SouthWest".to_string(),
                "West".to_string(),
                "NorthWest".to_string(),
            ]),
            EuvChartAxis::default(),
        ))
        .add_series(EuvChartSeries::new(
            "Gust Speed",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![
                    42.0, 58.0, 66.0, 48.0, 34.0, 52.0, 74.0, 61.0,
                ])
                .coordinate_system(EuvChartCoordinateSystem::Polar),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Sustained",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    28.0, 40.0, 46.0, 32.0, 22.0, 36.0, 54.0, 42.0,
                ])
                .coordinate_system(EuvChartCoordinateSystem::Polar),
            ),
        ));
    verify_chart_layout_matrix("radial_polar_eight_spokes", &polar_opt);
}

#[test]
fn layout_viz_funnel_treemap_sunburst_sankey_tree_parallel_calendar_geo_zero_overlap() {
    let funnel_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new(
            "Conversion Funnel with Narrow Bottom Stages",
        ))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .add_series(EuvChartSeries::new(
            "Funnel",
            EuvChartSeriesData::Funnel(
                EuvChartFunnelSeries::new(vec![
                    EuvChartFunnelStage::new("Impressions", 100.0),
                    EuvChartFunnelStage::new("Landing Page", 72.0),
                    EuvChartFunnelStage::new("Interactive Demo", 48.0),
                    EuvChartFunnelStage::new("Free Trial", 24.0),
                    EuvChartFunnelStage::new("Team Upgrade", 9.0),
                    EuvChartFunnelStage::new("Enterprise Deal", 3.0),
                ])
                .sort(EuvChartFunnelSort::Descending),
            ),
        ));
    verify_chart_layout_matrix("layout_funnel_six_stages", &funnel_opt);
    let treemap_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Workspace Binary Footprint Breakdown"))
        .add_series(EuvChartSeries::new(
            "Footprint",
            EuvChartSeriesData::Treemap(EuvChartTreemapSeries::new(vec![
                EuvChartHierarchyNode::branch(
                    "Core Runtime Engine",
                    vec![
                        EuvChartHierarchyNode::leaf("Layout Solver", 145.0),
                        EuvChartHierarchyNode::leaf("GPU RenderGraph", 240.0),
                        EuvChartHierarchyNode::leaf("Reactive Signals", 88.0),
                        EuvChartHierarchyNode::leaf("Font Shaper", 24.0),
                        EuvChartHierarchyNode::leaf("Clipboard FFI", 11.0),
                    ],
                ),
                EuvChartHierarchyNode::branch(
                    "UI Component Library",
                    vec![
                        EuvChartHierarchyNode::leaf("ECharts Engine", 175.0),
                        EuvChartHierarchyNode::leaf("GFM Markdown", 110.0),
                        EuvChartHierarchyNode::leaf("Page Router", 52.0),
                        EuvChartHierarchyNode::leaf("Icons", 14.0),
                    ],
                ),
            ])),
        ));
    verify_chart_layout_matrix("layout_treemap_nested", &treemap_opt);
    let sunburst_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Rendering Backend Taxonomy"))
        .add_series(EuvChartSeries::new(
            "Taxonomy",
            EuvChartSeriesData::Sunburst(EuvChartSunburstSeries::new(vec![
                EuvChartHierarchyNode::branch(
                    "Native GPU",
                    vec![
                        EuvChartHierarchyNode::leaf("Metal", 48.0),
                        EuvChartHierarchyNode::leaf("Vulkan", 42.0),
                        EuvChartHierarchyNode::leaf("DX12", 26.0),
                    ],
                ),
                EuvChartHierarchyNode::branch(
                    "Browser",
                    vec![
                        EuvChartHierarchyNode::leaf("WebGPU", 34.0),
                        EuvChartHierarchyNode::leaf("WebGL2", 22.0),
                        EuvChartHierarchyNode::leaf("Canvas2D", 14.0),
                    ],
                ),
                EuvChartHierarchyNode::branch(
                    "Terminal",
                    vec![
                        EuvChartHierarchyNode::leaf("TUI ANSI", 16.0),
                        EuvChartHierarchyNode::leaf("Pipe CLI", 10.0),
                    ],
                ),
            ])),
        ));
    verify_chart_layout_matrix("layout_sunburst_three_branches", &sunburst_opt);
    let sankey_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Multi-Stage Conversion Energy Flow"))
        .add_series(EuvChartSeries::new(
            "Flow",
            EuvChartSeriesData::Sankey(EuvChartSankeySeries::new(
                vec![
                    EuvChartSankeyNode::new("Organic Search"),
                    EuvChartSankeyNode::new("Paid Campaigns"),
                    EuvChartSankeyNode::new("GitHub Referral"),
                    EuvChartSankeyNode::new("Docs Landing"),
                    EuvChartSankeyNode::new("Playground"),
                    EuvChartSankeyNode::new("CLI Install"),
                    EuvChartSankeyNode::new("Trial Signup"),
                    EuvChartSankeyNode::new("Pro License"),
                    EuvChartSankeyNode::new("Enterprise"),
                ],
                vec![
                    EuvChartSankeyLink::new(
                        "Organic Search".to_string(),
                        "Docs Landing".to_string(),
                        54.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Organic Search".to_string(),
                        "Playground".to_string(),
                        22.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Paid Campaigns".to_string(),
                        "Docs Landing".to_string(),
                        30.0,
                    ),
                    EuvChartSankeyLink::new(
                        "GitHub Referral".to_string(),
                        "Playground".to_string(),
                        28.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Docs Landing".to_string(),
                        "CLI Install".to_string(),
                        48.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Docs Landing".to_string(),
                        "Trial Signup".to_string(),
                        36.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Playground".to_string(),
                        "CLI Install".to_string(),
                        26.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Playground".to_string(),
                        "Trial Signup".to_string(),
                        24.0,
                    ),
                    EuvChartSankeyLink::new(
                        "CLI Install".to_string(),
                        "Pro License".to_string(),
                        40.0,
                    ),
                    EuvChartSankeyLink::new(
                        "CLI Install".to_string(),
                        "Enterprise".to_string(),
                        18.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Trial Signup".to_string(),
                        "Pro License".to_string(),
                        32.0,
                    ),
                    EuvChartSankeyLink::new(
                        "Trial Signup".to_string(),
                        "Enterprise".to_string(),
                        20.0,
                    ),
                ],
            )),
        ));
    verify_chart_layout_matrix("layout_sankey_dense", &sankey_opt);
    let tree_root: EuvChartHierarchyNode = EuvChartHierarchyNode::branch(
        "EuvAppShell",
        vec![
            EuvChartHierarchyNode::branch(
                "NavigationChrome",
                vec![
                    EuvChartHierarchyNode::leaf("DesktopSidebar", 1.0),
                    EuvChartHierarchyNode::leaf("BottomDock", 1.0),
                    EuvChartHierarchyNode::leaf("TopSafeHeader", 1.0),
                ],
            ),
            EuvChartHierarchyNode::branch(
                "RenderPipeline",
                vec![
                    EuvChartHierarchyNode::leaf("LayoutSolver", 1.0),
                    EuvChartHierarchyNode::leaf("DisplayList", 1.0),
                ],
            ),
            EuvChartHierarchyNode::branch(
                "OverlayPortal",
                vec![
                    EuvChartHierarchyNode::leaf("WebViewSheet", 1.0),
                    EuvChartHierarchyNode::leaf("TooltipCard", 1.0),
                ],
            ),
        ],
    );
    for (layout_name, layout_mode) in [
        ("tree_lr", EuvChartTreeLayout::OrthogonalLeftRight),
        ("tree_tb", EuvChartTreeLayout::OrthogonalTopBottom),
        ("tree_radial", EuvChartTreeLayout::Radial),
    ]
    .into_iter()
    {
        let tree_opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new("Scene Hierarchy Tree"))
            .add_series(EuvChartSeries::new(
                "Scene",
                EuvChartSeriesData::Tree(
                    EuvChartTreeSeries::new(tree_root.clone()).layout(layout_mode),
                ),
            ));
        verify_chart_layout_matrix(layout_name, &tree_opt);
    }
    let parallel_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Engine Comparison Matrix"))
        .visual_map(EuvChartVisualMap::continuous(0.0, 100.0).position(EuvChartPosition::Right))
        .add_series(EuvChartSeries::new(
            "Benchmarks",
            EuvChartSeriesData::Parallel(EuvChartParallelSeries::new(
                vec![
                    EuvChartParallelAxis::new("Cold TTFF (ms)").range(0.0, 120.0),
                    EuvChartParallelAxis::new("Sustained FPS").range(0.0, 120.0),
                    EuvChartParallelAxis::new("Memory (MB)").range(0.0, 256.0),
                    EuvChartParallelAxis::new("Binary Size").range(0.0, 64.0),
                    EuvChartParallelAxis::new("Overall Score").range(0.0, 100.0),
                ],
                vec![
                    EuvChartParallelRow::new("euv Native", vec![12.0, 120.0, 24.0, 4.2, 97.0], 0),
                    EuvChartParallelRow::new("Flutter", vec![38.0, 90.0, 92.0, 22.0, 78.0], 1),
                    EuvChartParallelRow::new("Electron", vec![94.0, 58.0, 210.0, 58.0, 48.0], 2),
                ],
            )),
        ));
    verify_chart_layout_matrix("layout_parallel_five_axes", &parallel_opt);
    let calendar_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("2026 Engineering Commit Velocity"))
        .calendar(EuvChartCalendar::new(2026, 20))
        .visual_map(EuvChartVisualMap::continuous(0.0, 24.0).position(EuvChartPosition::Top))
        .add_series(EuvChartSeries::new(
            "Commits",
            EuvChartSeriesData::Heatmap(
                EuvChartHeatmapSeries::new(vec![
                    EuvChartHeatmapCell::new(0, 1, 5.0),
                    EuvChartHeatmapCell::new(2, 3, 14.0),
                    EuvChartHeatmapCell::new(6, 2, 22.0),
                    EuvChartHeatmapCell::new(11, 4, 18.0),
                    EuvChartHeatmapCell::new(17, 0, 9.0),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Calendar)
                .show_labels(true),
            ),
        ));
    verify_chart_layout_matrix("layout_calendar_twenty_weeks", &calendar_opt);
    let river_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Runtime Ecosystem Momentum"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .add_series(EuvChartSeries::new(
            "Streams",
            EuvChartSeriesData::ThemeRiver(EuvChartThemeRiverSeries::new(vec![
                EuvChartThemeRiverPoint::new(1.0, 14.0, "Rust Native".to_string()),
                EuvChartThemeRiverPoint::new(2.0, 22.0, "Rust Native".to_string()),
                EuvChartThemeRiverPoint::new(3.0, 32.0, "Rust Native".to_string()),
                EuvChartThemeRiverPoint::new(4.0, 44.0, "Rust Native".to_string()),
                EuvChartThemeRiverPoint::new(5.0, 52.0, "Rust Native".to_string()),
                EuvChartThemeRiverPoint::new(1.0, 18.0, "WebAssembly".to_string()),
                EuvChartThemeRiverPoint::new(2.0, 24.0, "WebAssembly".to_string()),
                EuvChartThemeRiverPoint::new(3.0, 26.0, "WebAssembly".to_string()),
                EuvChartThemeRiverPoint::new(4.0, 30.0, "WebAssembly".to_string()),
                EuvChartThemeRiverPoint::new(5.0, 34.0, "WebAssembly".to_string()),
                EuvChartThemeRiverPoint::new(1.0, 12.0, "Mobile GPU".to_string()),
                EuvChartThemeRiverPoint::new(2.0, 19.0, "Mobile GPU".to_string()),
                EuvChartThemeRiverPoint::new(3.0, 29.0, "Mobile GPU".to_string()),
                EuvChartThemeRiverPoint::new(4.0, 36.0, "Mobile GPU".to_string()),
                EuvChartThemeRiverPoint::new(5.0, 41.0, "Mobile GPU".to_string()),
            ])),
        ));
    verify_chart_layout_matrix("layout_themeriver", &river_opt);
    let single_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Single-Axis Release Milestones"))
        .single_axis(EuvChartSingleAxis::new(EuvChartAxis::category(vec![
            "v0.50".to_string(),
            "v0.51".to_string(),
            "v0.52".to_string(),
            "v0.53".to_string(),
            "v0.54".to_string(),
            "v0.55".to_string(),
        ])))
        .add_series(EuvChartSeries::new(
            "Releases",
            EuvChartSeriesData::Scatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(0.0, 18.0).size(7.0).label("Core"),
                    EuvChartScatterPoint::new(1.0, 32.0)
                        .size(9.0)
                        .label("Metal"),
                    EuvChartScatterPoint::new(2.0, 46.0)
                        .size(10.0)
                        .label("Charts"),
                    EuvChartScatterPoint::new(3.0, 62.0)
                        .size(12.0)
                        .label("3D PBR"),
                    EuvChartScatterPoint::new(4.0, 78.0)
                        .size(11.0)
                        .label("Fluid"),
                    EuvChartScatterPoint::new(5.0, 96.0)
                        .size(13.0)
                        .label("ZeroOverlap"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::SingleAxis)
                .show_labels(true),
            ),
        ));
    verify_chart_layout_matrix("layout_single_axis", &single_opt);
    let geo_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Global Edge Mesh Traffic"))
        .geo(EuvChartGeo::default())
        .visual_map(EuvChartVisualMap::continuous(0.0, 100.0).position(EuvChartPosition::Right))
        .add_series(EuvChartSeries::new(
            "Regions",
            EuvChartSeriesData::GeoMap(EuvChartGeoMapSeries::new(vec![
                EuvChartGeoDatum::new("China", 96.0),
                EuvChartGeoDatum::new("United States", 90.0),
                EuvChartGeoDatum::new("Europe", 82.0),
                EuvChartGeoDatum::new("Brazil", 58.0),
                EuvChartGeoDatum::new("Oceania", 64.0),
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Routes",
            EuvChartSeriesData::Lines(
                EuvChartLinesSeries::new(vec![
                    EuvChartFlowArc::new("SFO", "SHA", (-122.4, 37.7), (121.4, 31.2), 92.0),
                    EuvChartFlowArc::new("SHA", "SFO", (121.4, 31.2), (-122.4, 37.7), 86.0),
                    EuvChartFlowArc::new("FRA", "SHA", (8.6, 50.1), (121.4, 31.2), 78.0),
                    EuvChartFlowArc::new("SHA", "SYD", (121.4, 31.2), (151.2, -33.8), 64.0),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Hubs",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(121.4, 31.2)
                        .size(6.0)
                        .label("SHA"),
                    EuvChartScatterPoint::new(-122.4, 37.7)
                        .size(6.0)
                        .label("SFO"),
                    EuvChartScatterPoint::new(8.6, 50.1).size(5.5).label("FRA"),
                    EuvChartScatterPoint::new(151.2, -33.8)
                        .size(5.5)
                        .label("SYD"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo)
                .show_labels(true),
            ),
        ));
    verify_chart_layout_matrix("layout_geo_bidirectional_flights", &geo_opt);
}

#[test]
fn graph_directed_bidirectional_parallel_edges_have_zero_arrow_node_or_label_collisions() {
    let mut e_gw_au: EuvChartGraphEdge = EuvChartGraphEdge::new("gw", "au");
    let _: &mut EuvChartGraphEdge = e_gw_au.set_label("RPC".to_string());
    let mut e_au_gw: EuvChartGraphEdge = EuvChartGraphEdge::new("au", "gw");
    let _: &mut EuvChartGraphEdge = e_au_gw.set_label("ACK".to_string());
    let mut e_wk_db: EuvChartGraphEdge = EuvChartGraphEdge::new("wk", "db");
    let _: &mut EuvChartGraphEdge = e_wk_db.set_label("SQL".to_string());
    let mut e_db_wk: EuvChartGraphEdge = EuvChartGraphEdge::new("db", "wk");
    let _: &mut EuvChartGraphEdge = e_db_wk.set_label("ROWS".to_string());
    let mut e_gw_wk_a: EuvChartGraphEdge = EuvChartGraphEdge::new("gw", "wk");
    let _: &mut EuvChartGraphEdge = e_gw_wk_a.set_label("JOB".to_string());
    let e_gw_wk_b: EuvChartGraphEdge = EuvChartGraphEdge::new("gw", "wk");
    let nodes: Vec<EuvChartGraphNode> = vec![
        EuvChartGraphNode::new("gw", "Gateway", 14.0, 0),
        EuvChartGraphNode::new("au", "AuthService", 11.0, 1),
        EuvChartGraphNode::new("ca", "EdgeCache", 10.0, 1),
        EuvChartGraphNode::new("wk", "WorkerPool", 12.0, 2),
        EuvChartGraphNode::new("db", "PrimaryDB", 13.0, 2),
        EuvChartGraphNode::new("mt", "Telemetry", 9.0, 3),
        EuvChartGraphNode::new("qu", "EventBus", 10.0, 3),
    ];
    let edges: Vec<EuvChartGraphEdge> = vec![
        e_gw_au,
        e_au_gw,
        e_wk_db,
        e_db_wk,
        e_gw_wk_a,
        e_gw_wk_b,
        EuvChartGraphEdge::new("gw", "ca"),
        EuvChartGraphEdge::new("ca", "db"),
        EuvChartGraphEdge::new("wk", "mt"),
        EuvChartGraphEdge::new("wk", "qu"),
        EuvChartGraphEdge::new("qu", "mt"),
    ];
    let viewports: [(&str, Rect); 3] = standard_viewports();
    let themes: [(&str, ThemeTokens); 2] = standard_themes();
    for (layout_name, layout_mode) in [
        ("graph_force", EuvChartGraphLayout::Force),
        ("graph_circular", EuvChartGraphLayout::Circular),
        ("graph_none", EuvChartGraphLayout::None),
    ]
    .into_iter()
    {
        let mut graph_series: EuvChartGraphSeries =
            EuvChartGraphSeries::new(nodes.clone(), edges.clone()).layout(layout_mode);
        let _: &mut EuvChartGraphSeries = graph_series.set_directed(true).set_show_labels(true);
        let opt: EuvChartOption = EuvChartOption::default()
            .title(
                EuvChartTitle::new("Service Topology Directed Graph")
                    .subtext("Bidirectional & parallel arcs with collision-free arrowheads"),
            )
            .toolbox(EuvChartToolbox::default().magic_type(false))
            .add_series(EuvChartSeries::new(
                "Topology",
                EuvChartSeriesData::Graph(graph_series),
            ));
        let state: EuvChartState = EuvChartState::from_option(&opt);
        for (vp_name, bounds) in viewports.into_iter() {
            for (theme_name, tokens) in themes.into_iter() {
                let mut dl: DisplayList = DisplayList::default();
                dl.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
                let res: EuvChartRenderResult =
                    EuvChartState::render_to_display_list(&opt, &state, bounds, tokens, &mut dl);
                let tag: String = format!("{layout_name}/{vp_name}/{theme_name}");
                assert_display_list_layout_invariants(tag.as_str(), &opt, bounds, &dl, &res);
                assert_graph_arrow_and_node_geometry(tag.as_str(), bounds, &dl, nodes.len());
            }
        }
    }
}

#[test]
fn hover_tooltips_strictly_clamp_within_canvas_bounds_at_all_corners_and_datums() {
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Tooltip Boundary Containment Test"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Cross))
        .x_axis(EuvChartAxis::category(vec![
            "Mon".to_string(),
            "Tue".to_string(),
            "Wed".to_string(),
            "Thu".to_string(),
            "Fri".to_string(),
            "Sat".to_string(),
        ]))
        .y_axis(EuvChartAxis::default().unit_suffix("k"))
        .add_series(EuvChartSeries::new(
            "Primary Service Throughput",
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                120.0, 240.0, 180.0, 310.0, 285.0, 410.0,
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Secondary Edge Traffic",
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                64.0, 92.0, 118.0, 146.0, 162.0, 204.0,
            ])),
        ));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    for (vp_name, bounds) in standard_viewports().into_iter() {
        let base_state: EuvChartState = EuvChartState::from_option(&opt);
        let mut base_dl: DisplayList = DisplayList::default();
        base_dl.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
        let base_res: EuvChartRenderResult =
            EuvChartState::render_to_display_list(&opt, &base_state, bounds, tokens, &mut base_dl);
        let base_cmd_count: usize = base_dl.get_commands().len();
        let mut probes: Vec<Point> = vec![
            Point::new(bounds.get_x() + 10.0, bounds.get_y() + 10.0),
            Point::new(bounds.right() - 10.0, bounds.get_y() + 10.0),
            Point::new(bounds.get_x() + 10.0, bounds.bottom() - 10.0),
            Point::new(bounds.right() - 10.0, bounds.bottom() - 10.0),
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            ),
        ];
        if let Some(first_hit) = base_res.get_hits().first() {
            probes.push(first_hit.get_anchor());
        }
        if let Some(last_hit) = base_res.get_hits().last() {
            probes.push(last_hit.get_anchor());
        }
        for (probe_i, probe_pt) in probes.into_iter().enumerate() {
            let mut hover_state: EuvChartState = base_state.clone();
            let _: &mut EuvChartState = hover_state.set_hover_pos(Some(probe_pt));
            let mut hover_dl: DisplayList = DisplayList::default();
            hover_dl.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
            let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
                &opt,
                &hover_state,
                bounds,
                tokens,
                &mut hover_dl,
            );
            let overlay_cmds: &[DrawCommand] =
                hover_dl.get_commands().get(base_cmd_count..).unwrap_or(&[]);
            let mut tip_texts: Vec<(Rect, String)> = Vec::new();
            for cmd in overlay_cmds.iter() {
                match cmd {
                    DrawCommand::FillRoundedRect { rect, .. } => {
                        assert!(
                            rect.get_x() >= bounds.get_x() + 3.5
                                && rect.right() <= bounds.right() - 3.5
                                && rect.get_y() >= bounds.get_y() + 3.5
                                && rect.bottom() <= bounds.bottom() - 3.5,
                            "tooltip/{vp_name}/probe_{probe_i}: card out of bounds: rect={rect:?} bounds={bounds:?}"
                        );
                    }
                    DrawCommand::TextRun { rect, text, .. } if !text.is_empty() => {
                        assert!(
                            rect.get_x() >= bounds.get_x() + 3.5
                                && rect.right() <= bounds.right() - 3.5
                                && rect.get_y() >= bounds.get_y() + 3.5
                                && rect.bottom() <= bounds.bottom() - 3.5,
                            "tooltip/{vp_name}/probe_{probe_i}: tooltip text {text:?} out of bounds: rect={rect:?} bounds={bounds:?}"
                        );
                        tip_texts.push((*rect, text.clone()));
                    }
                    _ => {}
                }
            }
            for idx_a in 0..tip_texts.len() {
                for idx_b in (idx_a + 1)..tip_texts.len() {
                    assert!(
                        !rects_strictly_intersect(tip_texts[idx_a].0, tip_texts[idx_b].0, 0.25),
                        "tooltip/{vp_name}/probe_{probe_i}: tooltip texts {:?} ({:?}) and {:?} ({:?}) overlap",
                        tip_texts[idx_a].1,
                        tip_texts[idx_a].0,
                        tip_texts[idx_b].1,
                        tip_texts[idx_b].0
                    );
                }
            }
        }
    }
}

#[test]
fn chrome_title_toolbox_legend_visualmap_all_edges_and_alignments_zero_overlap() {
    let cats: Vec<String> = vec![
        "Jan".to_string(),
        "Feb".to_string(),
        "Mar".to_string(),
        "Apr".to_string(),
        "May".to_string(),
        "Jun".to_string(),
    ];
    for (align_name, align) in [
        ("align_left", EuvChartAlign::Left),
        ("align_center", EuvChartAlign::Center),
        ("align_right", EuvChartAlign::Right),
    ]
    .into_iter()
    {
        let mut title: EuvChartTitle =
            EuvChartTitle::new("Very Long Enterprise Chart Header With Toolbox Collision Stress")
                .subtext("Secondary caption verifying right-edge toolbox reservation");
        let _: &mut EuvChartTitle = title.set_align(align);
        let opt: EuvChartOption = EuvChartOption::default()
            .title(title)
            .toolbox(EuvChartToolbox::default())
            .legend(EuvChartLegend::at(EuvChartPosition::Top))
            .data_zoom(EuvChartDataZoom::default().range(0.0, 100.0))
            .x_axis(EuvChartAxis::category(cats.clone()))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "Series Alpha",
                EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                    12.0, 24.0, 18.0, 36.0, 42.0, 50.0,
                ])),
            ));
        verify_chart_layout_matrix(align_name, &opt);
    }
    let dock_positions: [(&str, EuvChartPosition); 4] = [
        ("top", EuvChartPosition::Top),
        ("bottom", EuvChartPosition::Bottom),
        ("left", EuvChartPosition::Left),
        ("right", EuvChartPosition::Right),
    ];
    for (leg_name, leg_pos) in dock_positions.into_iter() {
        let vm_pos: EuvChartPosition = match leg_pos {
            EuvChartPosition::Top => EuvChartPosition::Right,
            EuvChartPosition::Bottom => EuvChartPosition::Top,
            EuvChartPosition::Left => EuvChartPosition::Bottom,
            EuvChartPosition::Right => EuvChartPosition::Left,
        };
        let mut opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new(
                "Multi-Row Wrapped Legend & VisualMap Dock",
            ))
            .legend(EuvChartLegend::at(leg_pos))
            .visual_map(EuvChartVisualMap::continuous(0.0, 100.0).position(vm_pos))
            .data_zoom(EuvChartDataZoom::default().range(0.0, 100.0))
            .x_axis(EuvChartAxis::category(cats.clone()))
            .y_axis(EuvChartAxis::default());
        let series_names: [&str; 8] = [
            "North America",
            "Western Europe",
            "Asia Pacific",
            "Latin America",
            "核心集群",
            "Edge CDN",
            "Mobile SDK",
            "Desktop Native",
        ];
        for (s_idx, s_name) in series_names.into_iter().enumerate() {
            let base: f32 = ((s_idx + 1) as f32) * 10.0;
            opt = opt.add_series(EuvChartSeries::new(
                s_name,
                EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                    base,
                    base + 8.0,
                    base + 4.0,
                    base + 14.0,
                    base + 18.0,
                    base + 22.0,
                ])),
            ));
        }
        let case_name: String = format!("chrome_legend_{leg_name}");
        verify_chart_layout_matrix(case_name.as_str(), &opt);
    }
}

fn test_segment_hits_rect(seg_a: Point, seg_b: Point, rect: Rect, pad: f32) -> bool {
    let min_x: f32 = rect.get_x() - pad;
    let max_x: f32 = rect.right() + pad;
    let min_y: f32 = rect.get_y() - pad;
    let max_y: f32 = rect.bottom() + pad;
    let seg_dx: f32 = seg_b.get_x() - seg_a.get_x();
    let seg_dy: f32 = seg_b.get_y() - seg_a.get_y();
    let mut t_enter: f32 = 0.0;
    let mut t_exit: f32 = 1.0;
    let planes: [(f32, f32); 4] = [
        (-seg_dx, seg_a.get_x() - min_x),
        (seg_dx, max_x - seg_a.get_x()),
        (-seg_dy, seg_a.get_y() - min_y),
        (seg_dy, max_y - seg_a.get_y()),
    ];
    for &(proj_p, proj_q) in planes.iter() {
        if proj_p.abs() <= 1.0e-6 {
            if proj_q < 0.0 {
                return false;
            }
        } else {
            let ratio: f32 = proj_q / proj_p;
            if proj_p < 0.0 {
                if ratio > t_exit {
                    return false;
                }
                if ratio > t_enter {
                    t_enter = ratio;
                }
            } else {
                if ratio < t_enter {
                    return false;
                }
                if ratio < t_exit {
                    t_exit = ratio;
                }
            }
        }
    }
    t_enter <= t_exit
}

#[test]
fn rc2_four_echarts_visual_polish_fixes_zero_overlap_and_unclipped_axis_marker() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let bounds: Rect = Rect::new(0.0, 0.0, 560.0, 360.0);
    let force_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Cluster Topology"))
        .tooltip(EuvChartTooltip::item())
        .toolbox(EuvChartToolbox::default().magic_type(false))
        .add_series(EuvChartSeries::new(
            "Cluster",
            EuvChartSeriesData::Graph(
                EuvChartGraphSeries::new(
                    vec![
                        EuvChartGraphNode::new("gw", "Gateway", 13.0, 0),
                        EuvChartGraphNode::new("au", "Auth", 10.0, 1),
                        EuvChartGraphNode::new("ca", "Cache", 10.0, 1),
                        EuvChartGraphNode::new("wk", "Worker", 11.0, 2),
                        EuvChartGraphNode::new("db", "Storage", 12.0, 2),
                        EuvChartGraphNode::new("mt", "Metrics", 9.0, 3),
                    ],
                    vec![
                        EuvChartGraphEdge::new("gw", "au"),
                        EuvChartGraphEdge::new("gw", "ca"),
                        EuvChartGraphEdge::new("gw", "wk"),
                        EuvChartGraphEdge::new("au", "db"),
                        EuvChartGraphEdge::new("wk", "db"),
                        EuvChartGraphEdge::new("wk", "mt").curveness(0.15),
                        EuvChartGraphEdge::new("ca", "mt").curveness(0.0),
                    ],
                )
                .layout(EuvChartGraphLayout::Force),
            ),
        ));
    verify_chart_layout_matrix("rc2_force_graph", &force_opt);
    let force_state: EuvChartState = EuvChartState::from_option(&force_opt);
    let mut force_dl: DisplayList = DisplayList::default();
    force_dl.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
    let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &force_opt,
        &force_state,
        bounds,
        tokens,
        &mut force_dl,
    );
    let mut force_edges: Vec<(Point, Point)> = Vec::new();
    let mut force_labels: Vec<(Rect, String)> = Vec::new();
    for cmd in force_dl.get_commands().iter() {
        match cmd {
            DrawCommand::Line { from, to, .. } => force_edges.push((*from, *to)),
            DrawCommand::TextRun { rect, text, .. }
                if matches!(
                    text.as_str(),
                    "Gateway" | "Auth" | "Cache" | "Worker" | "Storage" | "Metrics"
                ) =>
            {
                force_labels.push((*rect, text.clone()));
            }
            _ => {}
        }
    }
    assert_eq!(force_labels.len(), 6);
    for (lbl_rect, lbl_text) in force_labels.iter() {
        let hit_edges: usize = force_edges
            .iter()
            .filter(|&&(seg_a, seg_b): &&(Point, Point)| {
                test_segment_hits_rect(seg_a, seg_b, *lbl_rect, 0.5)
            })
            .count();
        assert_eq!(
            hit_edges, 0,
            "Force Graph label {lbl_text:?} ({lbl_rect:?}) overlapped {hit_edges} edge segments"
        );
    }
    let days: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun", "Next"]
        .iter()
        .map(|item: &&str| (*item).to_string())
        .collect();
    let line_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Traffic Overview").subtext("Direct + Organic + Search"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::default().range(10.0, 85.0))
        .x_axis(EuvChartAxis::category(days))
        .y_axis(EuvChartAxis::default().unit_suffix("k"))
        .add_series(EuvChartSeries::new(
            "Direct",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    120.0, 165.0, 148.0, 224.0, 286.0, 260.0, 318.0, 342.0,
                ])
                .smooth(true)
                .area(0.28)
                .stack("traffic")
                .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
                .mark_line(EuvChartMarkLine::new(
                    EuvChartMarkLineKind::Average,
                    "Average",
                ))
                .mark_area(EuvChartMarkArea::x_range(3.0, 5.0, "Promo Window")),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Organic",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    64.0, 82.0, 96.0, 112.0, 128.0, 118.0, 146.0, 160.0,
                ])
                .smooth(true)
                .area(0.22)
                .stack("traffic"),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Search",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    90.0, 110.0, 104.0, 152.0, 178.0, 162.0, 205.0, 226.0,
                ])
                .step(EuvChartStepMode::Middle)
                .dashed(true)
                .symbol(EuvChartSymbol::Diamond, 4.0),
            ),
        ));
    verify_chart_layout_matrix("rc2_line_marks", &line_opt);
    let line_state: EuvChartState = EuvChartState::from_option(&line_opt);
    let mut line_dl: DisplayList = DisplayList::default();
    line_dl.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
    let _: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&line_opt, &line_state, bounds, tokens, &mut line_dl);
    let mut mark_pills: Vec<(Rect, String)> = Vec::new();
    let mut series_segs: Vec<(Point, Point)> = Vec::new();
    for cmd in line_dl.get_commands().iter() {
        match cmd {
            DrawCommand::Line {
                from, to, width, ..
            } if *width >= 1.8 => {
                series_segs.push((*from, *to));
            }
            DrawCommand::TextRun { rect, text, .. }
                if text.starts_with("Peak") || text.starts_with("Average") =>
            {
                mark_pills.push((*rect, text.clone()));
            }
            _ => {}
        }
    }
    assert_eq!(mark_pills.len(), 2);
    for (pill_rect, pill_text) in mark_pills.iter() {
        let curve_hits: usize = series_segs
            .iter()
            .filter(|&&(seg_a, seg_b): &&(Point, Point)| {
                test_segment_hits_rect(seg_a, seg_b, *pill_rect, 0.25)
            })
            .count();
        assert_eq!(
            curve_hits, 0,
            "Chart 1 mark pill {pill_text:?} ({pill_rect:?}) intersected {curve_hits} plotted curve segments"
        );
    }
    let months: Vec<String> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]
        .iter()
        .map(|item: &&str| (*item).to_string())
        .collect();
    let combo_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Revenue vs Margin"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(months))
        .y_axis(EuvChartAxis::default().name("Revenue").unit_suffix("k"))
        .y_axis(
            EuvChartAxis::default()
                .name("Margin")
                .unit_suffix("%")
                .position(EuvChartPosition::Right)
                .min(28.0)
                .max(36.0),
        )
        .add_series(EuvChartSeries::new(
            "Revenue",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                120.0, 152.0, 188.0, 174.0, 232.0, 276.0,
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Margin",
            EuvChartSeriesData::Line({
                let mut margin_line: EuvChartLineSeries =
                    EuvChartLineSeries::from_values(vec![28.0, 29.0, 31.0, 30.0, 33.0, 34.0])
                        .symbol(EuvChartSymbol::Circle, 4.0);
                margin_line.set_y_axis_index(1);
                margin_line
            }),
        ));
    verify_chart_layout_matrix("rc2_bar_line_bottom_dot", &combo_opt);
    let combo_state: EuvChartState = EuvChartState::from_option(&combo_opt);
    let mut combo_dl: DisplayList = DisplayList::default();
    combo_dl.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
    let combo_res: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &combo_opt,
        &combo_state,
        bounds,
        tokens,
        &mut combo_dl,
    );
    let combo_plot: Rect = combo_res.get_plot_rect();
    let mut active_clips: Vec<Rect> = vec![bounds];
    let mut saw_unclipped_bottom_dot: bool = false;
    for cmd in combo_dl.get_commands().iter() {
        match cmd {
            DrawCommand::PushClip(clip_rect) => {
                let top_clip: Rect = active_clips.last().copied().unwrap_or(bounds);
                active_clips.push(top_clip.intersect(*clip_rect).unwrap_or_default());
            }
            DrawCommand::PopClip => {
                if active_clips.len() > 1 {
                    let _: Option<Rect> = active_clips.pop();
                }
            }
            DrawCommand::Circle { center, radius, .. }
                if (center.get_y() - combo_plot.bottom()).abs() <= 1.5 && *radius >= 3.5 =>
            {
                let cur_clip: Rect = active_clips.last().copied().unwrap_or(bounds);
                assert!(
                    center.get_y() + *radius <= cur_clip.bottom() + 0.1,
                    "Chart 2 bottom-axis 28% marker (y={:.1}, r={:.1}) clipped by active clip bottom {:.1}",
                    center.get_y(),
                    *radius,
                    cur_clip.bottom()
                );
                saw_unclipped_bottom_dot = true;
            }
            _ => {}
        }
    }
    assert!(
        saw_unclipped_bottom_dot,
        "Chart 2 must draw the Jan 28% symbol centered on the bottom axis completely unclipped"
    );
    let geo_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Global Edge Traffic"))
        .tooltip(EuvChartTooltip::item())
        .toolbox(EuvChartToolbox::default().magic_type(false))
        .geo(EuvChartGeo::default())
        .visual_map(EuvChartVisualMap::continuous(0.0, 100.0))
        .add_series(EuvChartSeries::new(
            "Users",
            EuvChartSeriesData::GeoMap(EuvChartGeoMapSeries::new(vec![
                EuvChartGeoDatum::new("China", 96.0),
                EuvChartGeoDatum::new("United States", 90.0),
                EuvChartGeoDatum::new("Europe", 82.0),
                EuvChartGeoDatum::new("India", 74.0),
                EuvChartGeoDatum::new("Brazil", 58.0),
                EuvChartGeoDatum::new("Australia", 64.0),
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Edge Routes",
            EuvChartSeriesData::Lines(
                EuvChartLinesSeries::new(vec![
                    EuvChartFlowArc::new("SFO", "SHA", (-122.4, 37.7), (121.4, 31.2), 92.0),
                    EuvChartFlowArc::new("FRA", "SHA", (8.6, 50.1), (121.4, 31.2), 78.0),
                    EuvChartFlowArc::new("SFO", "FRA", (-122.4, 37.7), (8.6, 50.1), 84.0),
                    EuvChartFlowArc::new("SHA", "SYD", (121.4, 31.2), (151.2, -33.8), 64.0),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Edge Hubs",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(121.4, 31.2)
                        .size(6.0)
                        .label("SHA"),
                    EuvChartScatterPoint::new(-122.4, 37.7)
                        .size(6.0)
                        .label("SFO"),
                    EuvChartScatterPoint::new(8.6, 50.1).size(5.5).label("FRA"),
                    EuvChartScatterPoint::new(151.2, -33.8)
                        .size(5.5)
                        .label("SYD"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo)
                .show_labels(true),
            ),
        ));
    verify_chart_layout_matrix("rc2_geomap_flight_arcs", &geo_opt);
    let geo_state: EuvChartState = EuvChartState::from_option(&geo_opt);
    let mut geo_dl: DisplayList = DisplayList::default();
    geo_dl.reset(Size::new(bounds.get_width(), bounds.get_height()), 2.0);
    let _: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&geo_opt, &geo_state, bounds, tokens, &mut geo_dl);
    let mut arc_segs: Vec<(Point, Point)> = Vec::new();
    let mut region_code_labels: Vec<(Rect, String)> = Vec::new();
    for cmd in geo_dl.get_commands().iter() {
        match cmd {
            DrawCommand::Line {
                from, to, width, ..
            } if *width >= 1.3 => {
                arc_segs.push((*from, *to));
            }
            DrawCommand::TextRun { rect, text, .. }
                if matches!(text.as_str(), "AF" | "OC" | "NA" | "SA" | "EU" | "AS") =>
            {
                region_code_labels.push((*rect, text.clone()));
            }
            _ => {}
        }
    }
    assert!(
        region_code_labels
            .iter()
            .any(|(_, code): &(Rect, String)| code == "AF")
    );
    assert!(
        region_code_labels
            .iter()
            .any(|(_, code): &(Rect, String)| code == "OC")
    );
    for (lbl_rect, code) in region_code_labels.iter() {
        let arc_hits: usize = arc_segs
            .iter()
            .filter(|&&(seg_a, seg_b): &&(Point, Point)| {
                test_segment_hits_rect(seg_a, seg_b, *lbl_rect, 0.5)
            })
            .count();
        assert_eq!(
            arc_hits, 0,
            "GeoMap region label {code:?} ({lbl_rect:?}) overlapped {arc_hits} flight arc segments"
        );
    }
}

fn test_point_in_triangle(sample: Point, p0: Point, p1: Point, p2: Point) -> bool {
    let cross_a: f32 = (sample.get_x() - p1.get_x()) * (p0.get_y() - p1.get_y())
        - (p0.get_x() - p1.get_x()) * (sample.get_y() - p1.get_y());
    let cross_b: f32 = (sample.get_x() - p2.get_x()) * (p1.get_y() - p2.get_y())
        - (p1.get_x() - p2.get_x()) * (sample.get_y() - p2.get_y());
    let cross_c: f32 = (sample.get_x() - p0.get_x()) * (p2.get_y() - p0.get_y())
        - (p2.get_x() - p0.get_x()) * (sample.get_y() - p0.get_y());
    let min_cross: f32 = cross_a.min(cross_b).min(cross_c);
    let max_cross: f32 = cross_a.max(cross_b).max(cross_c);
    !(min_cross < 0.0 && max_cross > 0.0)
}

fn test_sample_dl_bg_before(
    commands: &[DrawCommand],
    limit_idx: usize,
    sample: Point,
    card_bg: Color,
) -> Color {
    let mut color: Color = card_bg.with_alpha(255);
    for cmd in commands.iter().take(limit_idx) {
        match cmd {
            DrawCommand::FillRoundedRect {
                rect,
                color: fill_col,
                ..
            } if fill_col.get_alpha() > 0
                && sample.get_x() >= rect.get_x()
                && sample.get_x() <= rect.right()
                && sample.get_y() >= rect.get_y()
                && sample.get_y() <= rect.bottom() =>
            {
                color = blend_over(*fill_col, color);
            }
            DrawCommand::Triangle {
                p0,
                p1,
                p2,
                color: tri_col,
            } if tri_col.get_alpha() > 0 && test_point_in_triangle(sample, *p0, *p1, *p2) => {
                color = blend_over(*tri_col, color);
            }
            _ => {}
        }
    }
    color
}

#[test]
fn rc3_echarts_marks_axis_headroom_and_geomap_wcag_contrast_across_viewports() {
    let light_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let dark_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Dark);
    let days: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun", "Next"]
        .iter()
        .map(|item: &&str| (*item).to_string())
        .collect();
    let line_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Traffic Overview").subtext("Direct + Organic + Search"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::default().range(10.0, 85.0))
        .x_axis(EuvChartAxis::category(days))
        .y_axis(EuvChartAxis::default().unit_suffix("k"))
        .add_series(EuvChartSeries::new(
            "Direct",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    120.0, 165.0, 148.0, 224.0, 286.0, 260.0, 318.0, 342.0,
                ])
                .smooth(true)
                .area(0.28)
                .stack("traffic")
                .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
                .mark_line(EuvChartMarkLine::new(
                    EuvChartMarkLineKind::Average,
                    "Average",
                ))
                .mark_area(EuvChartMarkArea::x_range(3.0, 5.0, "Promo Window")),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Organic",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    64.0, 82.0, 96.0, 112.0, 128.0, 118.0, 146.0, 160.0,
                ])
                .smooth(true)
                .area(0.22)
                .stack("traffic"),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Search",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    90.0, 110.0, 104.0, 152.0, 178.0, 162.0, 205.0, 226.0,
                ])
                .step(EuvChartStepMode::Middle)
                .dashed(true)
                .symbol(EuvChartSymbol::Diamond, 4.0),
            ),
        ));
    let viewports: [(f32, f32); 5] = [
        (620.0, 360.0),
        (560.0, 360.0),
        (480.0, 340.0),
        (360.0, 320.0),
        (340.0, 320.0),
    ];
    for &(vp_w, vp_h) in viewports.iter() {
        let bounds: Rect = Rect::new(0.0, 0.0, vp_w, vp_h);
        let line_state: EuvChartState = EuvChartState::from_option(&line_opt);
        let mut line_dl: DisplayList = DisplayList::default();
        line_dl.reset(Size::new(vp_w, vp_h), 2.0);
        let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
            &line_opt,
            &line_state,
            bounds,
            light_tokens,
            &mut line_dl,
        );
        let cmds: &[DrawCommand] = line_dl.get_commands().as_slice();
        let mut curve_and_mark_segs: Vec<(Point, Point)> = Vec::new();
        let mut mark_pills: Vec<(Rect, String)> = Vec::new();
        for (cmd_idx, cmd) in cmds.iter().enumerate() {
            match cmd {
                DrawCommand::Line {
                    from, to, width, ..
                } if *width >= 1.3 => {
                    curve_and_mark_segs.push((*from, *to));
                }
                DrawCommand::TextRun { rect, text, .. }
                    if text.starts_with("Peak") || text.starts_with("Average") =>
                {
                    let pill_rect: Rect = cmd_idx
                        .checked_sub(1)
                        .and_then(|prev_idx: usize| match cmds.get(prev_idx) {
                            Some(DrawCommand::FillRoundedRect { rect: bg_rect, .. }) => {
                                Some(*bg_rect)
                            }
                            _ => None,
                        })
                        .unwrap_or(*rect);
                    mark_pills.push((pill_rect, text.clone()));
                }
                _ => {}
            }
        }
        assert_eq!(
            mark_pills.len(),
            2,
            "Chart 1 must place both Peak and Average pills at {vp_w}x{vp_h}"
        );
        for (pill_rect, pill_text) in mark_pills.iter() {
            let hits: usize = curve_and_mark_segs
                .iter()
                .filter(|seg: &&(Point, Point)| {
                    test_segment_hits_rect(seg.0, seg.1, *pill_rect, 4.0)
                })
                .count();
            assert_eq!(
                hits, 0,
                "Chart 1 pill {pill_text:?} ({pill_rect:?}) violated >=4px clearance against {hits} curve/MarkLine segments at {vp_w}x{vp_h}"
            );
        }
    }
    let months: Vec<String> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]
        .iter()
        .map(|item: &&str| (*item).to_string())
        .collect();
    let auto_combo_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Revenue & Margin (Dataset)"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(months.clone()))
        .y_axis(EuvChartAxis::default().name("Revenue").unit_suffix("k"))
        .y_axis(
            EuvChartAxis::default()
                .name("Margin")
                .unit_suffix("%")
                .position(EuvChartPosition::Right),
        )
        .add_series(EuvChartSeries::new(
            "Revenue",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                120.0, 152.0, 188.0, 174.0, 232.0, 276.0,
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Margin",
            EuvChartSeriesData::Line({
                let mut margin_line: EuvChartLineSeries =
                    EuvChartLineSeries::from_values(vec![28.0, 29.0, 31.0, 30.0, 33.0, 34.0])
                        .symbol(EuvChartSymbol::Circle, 4.0);
                margin_line.set_y_axis_index(1);
                margin_line
            }),
        ));
    let pinned_combo_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Revenue & Margin (Pinned)"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(months))
        .y_axis(EuvChartAxis::default().name("Revenue").unit_suffix("k"))
        .y_axis(
            EuvChartAxis::default()
                .name("Margin")
                .unit_suffix("%")
                .position(EuvChartPosition::Right)
                .min(28.0)
                .max(36.0),
        )
        .add_series(EuvChartSeries::new(
            "Revenue",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                120.0, 152.0, 188.0, 174.0, 232.0, 276.0,
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Margin",
            EuvChartSeriesData::Line({
                let mut margin_line: EuvChartLineSeries =
                    EuvChartLineSeries::from_values(vec![28.0, 29.0, 31.0, 30.0, 33.0, 34.0])
                        .symbol(EuvChartSymbol::Circle, 4.0);
                margin_line.set_y_axis_index(1);
                margin_line
            }),
        ));
    for &(vp_w, vp_h) in &[(560.0_f32, 360.0_f32), (340.0_f32, 320.0_f32)] {
        let bounds: Rect = Rect::new(0.0, 0.0, vp_w, vp_h);
        let auto_state: EuvChartState = EuvChartState::from_option(&auto_combo_opt);
        let mut auto_dl: DisplayList = DisplayList::default();
        auto_dl.reset(Size::new(vp_w, vp_h), 2.0);
        let auto_res: EuvChartRenderResult = EuvChartState::render_to_display_list(
            &auto_combo_opt,
            &auto_state,
            bounds,
            light_tokens,
            &mut auto_dl,
        );
        let auto_plot: Rect = auto_res.get_plot_rect();
        let mut x_axis_cmd_idx: Option<usize> = None;
        let mut lowest_dot_y: f32 = 0.0;
        let mut first_dot_cmd_idx: Option<usize> = None;
        for (cmd_idx, cmd) in auto_dl.get_commands().iter().enumerate() {
            match cmd {
                DrawCommand::Line {
                    from, to, width, ..
                } if (*width - 1.0).abs() < 0.1
                    && (from.get_y() - auto_plot.bottom()).abs() < 1.0
                    && (to.get_y() - auto_plot.bottom()).abs() < 1.0
                    && (to.get_x() - from.get_x()).abs() > auto_plot.get_width() * 0.5 =>
                {
                    x_axis_cmd_idx = Some(cmd_idx);
                }
                DrawCommand::Circle { center, radius, .. }
                    if *radius >= 3.5
                        && center.get_x() >= auto_plot.get_x() - 1.0
                        && center.get_x() <= auto_plot.right() + 1.0
                        && center.get_y() >= auto_plot.get_y() - 1.0
                        && center.get_y() <= auto_plot.bottom() + 2.0 =>
                {
                    lowest_dot_y = lowest_dot_y.max(center.get_y() + *radius);
                    if first_dot_cmd_idx.is_none() {
                        first_dot_cmd_idx = Some(cmd_idx);
                    }
                }
                _ => {}
            }
        }
        assert!(
            lowest_dot_y > 0.0 && lowest_dot_y < auto_plot.bottom() - 4.0,
            "Auto-scaled Chart 2 Jan 28% dot bottom ({lowest_dot_y:.1}) must sit cleanly above plot bottom ({:.1}) at {vp_w}x{vp_h}",
            auto_plot.bottom()
        );
        assert!(
            x_axis_cmd_idx.is_some()
                && first_dot_cmd_idx.is_some()
                && x_axis_cmd_idx.unwrap() < first_dot_cmd_idx.unwrap(),
            "Chart 2 X-axis line must be painted before series symbols at {vp_w}x{vp_h}"
        );
        let pin_state: EuvChartState = EuvChartState::from_option(&pinned_combo_opt);
        let mut pin_dl: DisplayList = DisplayList::default();
        pin_dl.reset(Size::new(vp_w, vp_h), 2.0);
        let pin_res: EuvChartRenderResult = EuvChartState::render_to_display_list(
            &pinned_combo_opt,
            &pin_state,
            bounds,
            light_tokens,
            &mut pin_dl,
        );
        let pin_plot: Rect = pin_res.get_plot_rect();
        let mut pin_axis_idx: Option<usize> = None;
        let mut pin_dot_idx: Option<usize> = None;
        for (cmd_idx, cmd) in pin_dl.get_commands().iter().enumerate() {
            match cmd {
                DrawCommand::Line {
                    from, to, width, ..
                } if (*width - 1.0).abs() < 0.1
                    && (from.get_y() - pin_plot.bottom()).abs() < 1.0
                    && (to.get_y() - pin_plot.bottom()).abs() < 1.0
                    && (to.get_x() - from.get_x()).abs() > pin_plot.get_width() * 0.5 =>
                {
                    pin_axis_idx = Some(cmd_idx);
                }
                DrawCommand::Circle { center, radius, .. }
                    if (center.get_y() - pin_plot.bottom()).abs() <= 1.5 && *radius >= 3.5 =>
                {
                    pin_dot_idx = Some(cmd_idx);
                }
                _ => {}
            }
        }
        assert!(
            pin_axis_idx.is_some()
                && pin_dot_idx.is_some()
                && pin_axis_idx.unwrap() < pin_dot_idx.unwrap(),
            "Pinned Chart 2 bottom-axis dot must paint AFTER X-axis line so axis never slices marker at {vp_w}x{vp_h}"
        );
    }
    let geo_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Global Edge Traffic"))
        .tooltip(EuvChartTooltip::item())
        .toolbox(EuvChartToolbox::default().magic_type(false))
        .geo(EuvChartGeo::default())
        .visual_map(EuvChartVisualMap::continuous(0.0, 100.0))
        .add_series(EuvChartSeries::new(
            "Users",
            EuvChartSeriesData::GeoMap(EuvChartGeoMapSeries::new(vec![
                EuvChartGeoDatum::new("China", 96.0),
                EuvChartGeoDatum::new("United States", 90.0),
                EuvChartGeoDatum::new("Europe", 82.0),
                EuvChartGeoDatum::new("India", 74.0),
                EuvChartGeoDatum::new("Brazil", 58.0),
                EuvChartGeoDatum::new("Australia", 64.0),
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Edge Routes",
            EuvChartSeriesData::Lines(
                EuvChartLinesSeries::new(vec![
                    EuvChartFlowArc::new("SFO", "SHA", (-122.4, 37.7), (121.4, 31.2), 92.0),
                    EuvChartFlowArc::new("FRA", "SHA", (8.6, 50.1), (121.4, 31.2), 78.0),
                    EuvChartFlowArc::new("SFO", "FRA", (-122.4, 37.7), (8.6, 50.1), 84.0),
                    EuvChartFlowArc::new("SHA", "SYD", (121.4, 31.2), (151.2, -33.8), 64.0),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Edge Hubs",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(121.4, 31.2)
                        .size(6.0)
                        .label("SHA"),
                    EuvChartScatterPoint::new(-122.4, 37.7)
                        .size(6.0)
                        .label("SFO"),
                    EuvChartScatterPoint::new(8.6, 50.1).size(5.5).label("FRA"),
                    EuvChartScatterPoint::new(151.2, -33.8)
                        .size(5.5)
                        .label("SYD"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo)
                .show_labels(true),
            ),
        ));
    for (mode_name, theme_tok) in [("Light", light_tokens), ("Dark", dark_tokens)] {
        let card_bg: Color = theme_tok.get_palette().get_card();
        for &(vp_w, vp_h) in &[
            (620.0_f32, 360.0_f32),
            (560.0_f32, 360.0_f32),
            (360.0_f32, 320.0_f32),
            (340.0_f32, 320.0_f32),
        ] {
            let bounds: Rect = Rect::new(0.0, 0.0, vp_w, vp_h);
            let geo_state: EuvChartState = EuvChartState::from_option(&geo_opt);
            let mut geo_dl: DisplayList = DisplayList::default();
            geo_dl.reset(Size::new(vp_w, vp_h), 2.0);
            let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
                &geo_opt,
                &geo_state,
                bounds,
                theme_tok,
                &mut geo_dl,
            );
            let cmds: &[DrawCommand] = geo_dl.get_commands().as_slice();
            let mut arc_segs: Vec<(Point, Point)> = Vec::new();
            let mut checked_codes: Vec<String> = Vec::new();
            for cmd in cmds.iter() {
                if let DrawCommand::Line {
                    from, to, width, ..
                } = cmd
                    && *width >= 1.3
                {
                    arc_segs.push((*from, *to));
                }
            }
            for (cmd_idx, cmd) in cmds.iter().enumerate() {
                if let DrawCommand::TextRun {
                    rect, text, style, ..
                } = cmd
                    && matches!(
                        text.as_str(),
                        "US" | "EU" | "CN" | "AF" | "OC" | "NA" | "SA" | "AS" | "BR"
                    )
                {
                    let text_color: Color = style.get_color();
                    checked_codes.push(text.clone());
                    let arc_hits: usize = arc_segs
                        .iter()
                        .filter(|seg: &&(Point, Point)| {
                            test_segment_hits_rect(seg.0, seg.1, *rect, 0.5)
                        })
                        .count();
                    assert_eq!(
                        arc_hits, 0,
                        "GeoMap {mode_name} {vp_w}x{vp_h} code {text:?} overlapped {arc_hits} flight arcs"
                    );
                    let inset_x: f32 = 1.0_f32.min(rect.get_width() * 0.25);
                    let inset_y: f32 = 1.0_f32.min(rect.get_height() * 0.25);
                    let samples: [Point; 5] = [
                        Point::new(
                            rect.get_x() + rect.get_width() * 0.5,
                            rect.get_y() + rect.get_height() * 0.5,
                        ),
                        Point::new(rect.get_x() + inset_x, rect.get_y() + inset_y),
                        Point::new(rect.right() - inset_x, rect.get_y() + inset_y),
                        Point::new(rect.get_x() + inset_x, rect.bottom() - inset_y),
                        Point::new(rect.right() - inset_x, rect.bottom() - inset_y),
                    ];
                    for (sample_idx, &sample_pt) in samples.iter().enumerate() {
                        let actual_bg: Color =
                            test_sample_dl_bg_before(cmds, cmd_idx, sample_pt, card_bg);
                        let ratio: f32 = contrast_ratio(text_color, actual_bg);
                        assert!(
                            ratio >= 4.5,
                            "GeoMap {mode_name} {vp_w}x{vp_h} code {text:?} sample #{sample_idx} at ({:.1},{:.1}) had WCAG contrast {ratio:.2} < 4.5 (fg={text_color:?}, bg={actual_bg:?})",
                            sample_pt.get_x(),
                            sample_pt.get_y()
                        );
                    }
                }
            }
            for required_code in ["US", "EU", "CN", "AF", "OC"] {
                assert!(
                    checked_codes
                        .iter()
                        .any(|code: &String| code == required_code),
                    "GeoMap {mode_name} {vp_w}x{vp_h} missing expected region code {required_code:?} (saw {checked_codes:?})"
                );
            }
            let mut has_rounded_clip: bool = false;
            for (cmd_idx, cmd) in cmds.iter().enumerate() {
                if matches!(cmd, DrawCommand::PushRoundedClip { .. }) {
                    has_rounded_clip = true;
                }
                if let DrawCommand::TextRun {
                    rect, text, style, ..
                } = cmd
                    && matches!(text.as_str(), "FRA" | "SHA" | "SFO" | "SYD")
                {
                    let text_color: Color = style.get_color();
                    let inset_x: f32 = 1.0_f32.min(rect.get_width() * 0.25);
                    let inset_y: f32 = 1.0_f32.min(rect.get_height() * 0.25);
                    let samples: [Point; 5] = [
                        Point::new(
                            rect.get_x() + rect.get_width() * 0.5,
                            rect.get_y() + rect.get_height() * 0.5,
                        ),
                        Point::new(rect.get_x() + inset_x, rect.get_y() + inset_y),
                        Point::new(rect.right() - inset_x, rect.get_y() + inset_y),
                        Point::new(rect.get_x() + inset_x, rect.bottom() - inset_y),
                        Point::new(rect.right() - inset_x, rect.bottom() - inset_y),
                    ];
                    for (sample_idx, &sample_pt) in samples.iter().enumerate() {
                        let actual_bg: Color =
                            test_sample_dl_bg_before(cmds, cmd_idx, sample_pt, card_bg);
                        let ratio: f32 = contrast_ratio(text_color, actual_bg);
                        assert!(
                            ratio >= 4.5,
                            "GeoMap {mode_name} {vp_w}x{vp_h} hub {text:?} sample #{sample_idx} had WCAG contrast {ratio:.2} < 4.5 (fg={text_color:?}, bg={actual_bg:?})"
                        );
                    }
                }
            }
            assert!(
                has_rounded_clip,
                "GeoMap {mode_name} {vp_w}x{vp_h} continuous VisualMap must wrap gradient strip in PushRoundedClip"
            );
        }
    }
}

#[test]
fn chart_one_peak_avoids_mark_area_and_launch_avoids_curves() {
    let light_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let days: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun", "Next"]
        .iter()
        .map(|item: &&str| (*item).to_string())
        .collect();
    let line_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Traffic Overview").subtext("Direct + Organic + Search"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::default().range(10.0, 85.0))
        .x_axis(EuvChartAxis::category(days))
        .y_axis(EuvChartAxis::default().unit_suffix("k"))
        .add_series(EuvChartSeries::new(
            "Direct",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    120.0, 165.0, 148.0, 224.0, 286.0, 260.0, 318.0, 342.0,
                ])
                .smooth(true)
                .area(0.28)
                .stack("traffic")
                .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
                .mark_line(EuvChartMarkLine::new(
                    EuvChartMarkLineKind::Average,
                    "Average",
                ))
                .mark_area(EuvChartMarkArea::x_range(3.0, 5.0, "Launch")),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Organic",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    64.0, 82.0, 96.0, 112.0, 128.0, 118.0, 146.0, 160.0,
                ])
                .smooth(true)
                .area(0.22)
                .stack("traffic"),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Search",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    90.0, 110.0, 104.0, 152.0, 178.0, 162.0, 205.0, 226.0,
                ])
                .step(EuvChartStepMode::Middle)
                .dashed(true)
                .symbol(EuvChartSymbol::Diamond, 4.0),
            ),
        ));
    let viewports: [(f32, f32); 3] = [(620.0, 360.0), (480.0, 340.0), (340.0, 320.0)];
    for &(vp_w, vp_h) in viewports.iter() {
        let bounds: Rect = Rect::new(0.0, 0.0, vp_w, vp_h);
        let state: EuvChartState = EuvChartState::from_option(&line_opt);
        let mut dl: DisplayList = DisplayList::default();
        dl.reset(Size::new(vp_w, vp_h), 2.0);
        let _: EuvChartRenderResult =
            EuvChartState::render_to_display_list(&line_opt, &state, bounds, light_tokens, &mut dl);
        let cmds: &[DrawCommand] = dl.get_commands().as_slice();
        let mut mark_area_rect: Option<Rect> = None;
        let mut peak_pill: Option<Rect> = None;
        let mut launch_rect: Option<Rect> = None;
        let mut curve_segs: Vec<(Point, Point)> = Vec::new();
        for (idx, cmd) in cmds.iter().enumerate() {
            match cmd {
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    ..
                } if color.get_alpha() > 20
                    && color.get_alpha() < 60
                    && (radius.get_top_left() - 2.0).abs() < 0.1
                    && rect.get_height() > 80.0 =>
                {
                    mark_area_rect = Some(*rect);
                }
                DrawCommand::Line {
                    from, to, width, ..
                } if *width >= 1.3 => {
                    curve_segs.push((*from, *to));
                }
                DrawCommand::TextRun { rect, text, .. } if text.starts_with("Peak") => {
                    let pill: Rect = idx
                        .checked_sub(1)
                        .and_then(|prev_idx: usize| match cmds.get(prev_idx) {
                            Some(DrawCommand::FillRoundedRect { rect: bg_rect, .. }) => {
                                Some(*bg_rect)
                            }
                            _ => None,
                        })
                        .unwrap_or(*rect);
                    peak_pill = Some(pill);
                }
                DrawCommand::TextRun { rect, text, .. } if text == "Launch" => {
                    launch_rect = Some(*rect);
                }
                _ => {}
            }
        }
        let area_r: Rect = mark_area_rect.expect("Launch MarkArea box must exist");
        let peak_r: Rect = peak_pill.expect("Peak 342 pill must exist");
        let launch_r: Rect = launch_rect.expect("Launch label must exist");
        let dx: f32 = (peak_r.get_x() - area_r.right())
            .max(area_r.get_x() - peak_r.right())
            .max(0.0);
        let dy: f32 = (peak_r.get_y() - area_r.bottom())
            .max(area_r.get_y() - peak_r.bottom())
            .max(0.0);
        let clearance: f32 = dx.hypot(dy);
        assert!(
            clearance >= 4.0,
            "Peak 342 pill ({peak_r:?}) touched Launch MarkArea ({area_r:?}) with clearance {clearance:.2}px < 4px at {vp_w}x{vp_h}"
        );
        let launch_curve_hits: usize = curve_segs
            .iter()
            .filter(|seg: &&(Point, Point)| test_segment_hits_rect(seg.0, seg.1, launch_r, 3.0))
            .count();
        assert_eq!(
            launch_curve_hits, 0,
            "Launch label ({launch_r:?}) intersected {launch_curve_hits} curve segments at {vp_w}x{vp_h}"
        );
    }
}
