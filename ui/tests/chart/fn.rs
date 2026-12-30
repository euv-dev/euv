use super::*;

fn assert_all_commands_finite(display_list: &DisplayList) {
    assert!(!display_list.get_commands().is_empty());
    for cmd in display_list.get_commands().iter() {
        match cmd {
            DrawCommand::FillRoundedRect { rect, .. } => {
                assert!(rect.get_x().is_finite());
                assert!(rect.get_y().is_finite());
                assert!(rect.get_width().is_finite());
                assert!(rect.get_height().is_finite());
                assert!(rect.get_width() >= 0.0);
                assert!(rect.get_height() >= 0.0);
            }
            DrawCommand::Line {
                from, to, width, ..
            } => {
                assert!(from.get_x().is_finite());
                assert!(from.get_y().is_finite());
                assert!(to.get_x().is_finite());
                assert!(to.get_y().is_finite());
                assert!(width.is_finite() && *width >= 0.0);
            }
            DrawCommand::Circle { center, radius, .. } => {
                assert!(center.get_x().is_finite());
                assert!(center.get_y().is_finite());
                assert!(radius.is_finite() && *radius >= 0.0);
            }
            DrawCommand::Triangle { p0, p1, p2, .. } => {
                assert!(p0.get_x().is_finite() && p0.get_y().is_finite());
                assert!(p1.get_x().is_finite() && p1.get_y().is_finite());
                assert!(p2.get_x().is_finite() && p2.get_y().is_finite());
            }
            DrawCommand::TextRun { rect, .. } => {
                assert!(rect.get_x().is_finite() && rect.get_y().is_finite());
                assert!(rect.get_width().is_finite() && rect.get_height().is_finite());
            }
            DrawCommand::PushClip(rect) => {
                assert!(rect.get_x().is_finite() && rect.get_y().is_finite());
                assert!(rect.get_width().is_finite() && rect.get_height().is_finite());
            }
            _ => {}
        }
    }
}

fn verify_option_across_viewports_and_themes(option: &EuvChartOption, min_commands: usize) {
    let viewports: [Rect; 2] = [
        Rect::new(0.0, 0.0, 360.0, 240.0),
        Rect::new(0.0, 0.0, 800.0, 480.0),
    ];
    let themes: [ThemeTokens; 2] = [
        ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light),
        ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark),
    ];
    let state: EuvChartState = EuvChartState::from_option(option);
    for bounds in viewports.into_iter() {
        for tokens in themes.into_iter() {
            let mut display_list: DisplayList = DisplayList::default();
            let res: EuvChartRenderResult = EuvChartState::render_to_display_list(
                option,
                &state,
                bounds,
                tokens,
                &mut display_list,
            );
            assert!(display_list.get_commands().len() >= min_commands);
            assert_all_commands_finite(&display_list);
            assert!(res.get_plot_rect().get_width() > 0.0);
            assert!(res.get_plot_rect().get_height() > 0.0);
        }
    }
}

#[test]
fn all_twenty_echarts_series_types_render_valid_finite_vector_commands() {
    let cats: Vec<String> = vec![
        "Mon".to_string(),
        "Tue".to_string(),
        "Wed".to_string(),
        "Thu".to_string(),
        "Fri".to_string(),
        "Sat".to_string(),
    ];
    let line_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Smooth Stacked Area Line").subtext("Weekly traffic"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(cats.clone()))
        .y_axis(EuvChartAxis::default().unit_suffix("k"))
        .add_series(EuvChartSeries::new(
            "Direct",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_nullable(vec![
                    Some(120.0),
                    Some(180.0),
                    None,
                    Some(210.0),
                    Some(260.0),
                    Some(290.0),
                ])
                .smooth(true)
                .area(0.28)
                .connect_nulls(true)
                .stack("total"),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Step Search",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![60.0, 90.0, 110.0, 95.0, 130.0, 150.0])
                    .step(EuvChartStepMode::Middle)
                    .dashed(true)
                    .symbol(EuvChartSymbol::Diamond, 4.0),
            ),
        ));
    verify_option_across_viewports_and_themes(&line_opt, 24);
    let bar_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Grouped & Stacked Bars"))
        .x_axis(EuvChartAxis::category(cats.clone()))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Q1",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![45.0, 62.0, 58.0, 74.0, 90.0, 82.0])
                    .stack("s1")
                    .show_background(true)
                    .show_labels(true),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Q2",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![20.0, 28.0, 31.0, 26.0, 35.0, 40.0])
                    .stack("s1"),
            ),
        ));
    verify_option_across_viewports_and_themes(&bar_opt, 20);
    let hbar_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::default())
        .y_axis(EuvChartAxis::category(vec![
            "Web".to_string(),
            "iOS".to_string(),
            "Android".to_string(),
        ]))
        .add_series(EuvChartSeries::new(
            "Share",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![88.0, 72.0, 94.0])),
        ));
    verify_option_across_viewports_and_themes(&hbar_opt, 12);
    let pie_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Nightingale Rose Donut"))
        .add_series(EuvChartSeries::new(
            "Traffic",
            EuvChartSeriesData::Pie(
                EuvChartPieSeries::new(vec![
                    EuvChartPieSlice::new("Search", 420.0).selected(true),
                    EuvChartPieSlice::new("Direct", 280.0),
                    EuvChartPieSlice::new("Referral", 190.0),
                    EuvChartPieSlice::new("Social", 140.0),
                ])
                .donut(0.35)
                .rose(EuvChartRoseType::Radius)
                .pad_angle(2.0),
            ),
        ));
    verify_option_across_viewports_and_themes(&pie_opt, 24);
    let scatter_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::default())
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Clusters",
            EuvChartSeriesData::Scatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(12.0, 32.0).size(7.0).label("A"),
                    EuvChartScatterPoint::new(28.0, 54.0).size(11.0).label("B"),
                    EuvChartScatterPoint::new(45.0, 41.0).size(9.0).label("C"),
                ])
                .symbol(EuvChartSymbol::Triangle, 6.0)
                .show_labels(true),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Hotspots",
            EuvChartSeriesData::EffectScatter(EuvChartScatterSeries::new(vec![
                EuvChartScatterPoint::new(62.0, 78.0).size(8.0),
                EuvChartScatterPoint::new(84.0, 66.0).size(10.0),
            ])),
        ));
    verify_option_across_viewports_and_themes(&scatter_opt, 24);
    let radar_opt: EuvChartOption = EuvChartOption::default()
        .radar(
            EuvChartRadar::new(vec![
                EuvChartRadarIndicator::new("FPS".to_string(), 0.0, 120.0),
                EuvChartRadarIndicator::new("Memory".to_string(), 0.0, 100.0),
                EuvChartRadarIndicator::new("Startup".to_string(), 0.0, 100.0),
                EuvChartRadarIndicator::new("Binary".to_string(), 0.0, 100.0),
                EuvChartRadarIndicator::new("Battery".to_string(), 0.0, 100.0),
            ])
            .shape(EuvChartRadarShape::Polygon),
        )
        .add_series(EuvChartSeries::new(
            "Engine",
            EuvChartSeriesData::Radar(EuvChartRadarSeries::new(vec![
                EuvChartRadarItem::new("euv", vec![120.0, 92.0, 96.0, 94.0, 90.0]),
                EuvChartRadarItem::new("Legacy", vec![60.0, 52.0, 48.0, 40.0, 55.0]),
            ])),
        ));
    verify_option_across_viewports_and_themes(&radar_opt, 24);
    let candle_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(cats.clone()))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "KLine",
            EuvChartSeriesData::Candlestick(EuvChartCandlestickSeries::new(vec![
                EuvChartOhlcPoint::new(100.0, 112.0, 96.0, 118.0),
                EuvChartOhlcPoint::new(112.0, 105.0, 101.0, 116.0),
                EuvChartOhlcPoint::new(105.0, 124.0, 103.0, 128.0),
                EuvChartOhlcPoint::new(124.0, 120.0, 117.0, 130.0),
                EuvChartOhlcPoint::new(120.0, 136.0, 118.0, 141.0),
                EuvChartOhlcPoint::new(136.0, 132.0, 129.0, 140.0),
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "MA5",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![106.0, 109.0, 114.0, 118.0, 124.0, 129.0])
                    .smooth(true),
            ),
        ));
    verify_option_across_viewports_and_themes(&candle_opt, 24);
    let box_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(vec![
            "CPU".to_string(),
            "GPU".to_string(),
            "Hybrid".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Frame Latency",
            EuvChartSeriesData::Boxplot(EuvChartBoxplotSeries::new(vec![
                EuvChartBoxplotItem::new(4.0, 6.0, 8.0, 10.5, 13.0).outliers(vec![16.2]),
                EuvChartBoxplotItem::new(1.5, 2.2, 3.0, 4.1, 5.4),
                EuvChartBoxplotItem::new(2.0, 3.1, 4.0, 5.2, 6.8).outliers(vec![9.5]),
            ])),
        ));
    verify_option_across_viewports_and_themes(&box_opt, 20);
    let heat_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(vec![
            "00h".to_string(),
            "06h".to_string(),
            "12h".to_string(),
            "18h".to_string(),
        ]))
        .y_axis(EuvChartAxis::category(vec![
            "Mon".to_string(),
            "Tue".to_string(),
            "Wed".to_string(),
        ]))
        .visual_map(EuvChartVisualMap::continuous(0.0, 100.0))
        .add_series(EuvChartSeries::new(
            "Load",
            EuvChartSeriesData::Heatmap(EuvChartHeatmapSeries::new(vec![
                EuvChartHeatmapCell::new(0, 0, 12.0),
                EuvChartHeatmapCell::new(1, 0, 48.0),
                EuvChartHeatmapCell::new(2, 1, 86.0),
                EuvChartHeatmapCell::new(3, 2, 95.0),
            ])),
        ));
    verify_option_across_viewports_and_themes(&heat_opt, 20);
    let cal_opt: EuvChartOption = EuvChartOption::default()
        .calendar(EuvChartCalendar::new(2026, 16))
        .visual_map(EuvChartVisualMap::continuous(0.0, 20.0))
        .add_series(EuvChartSeries::new(
            "Commits",
            EuvChartSeriesData::Heatmap(
                EuvChartHeatmapSeries::new(vec![
                    EuvChartHeatmapCell::new(0, 1, 4.0),
                    EuvChartHeatmapCell::new(3, 2, 12.0),
                    EuvChartHeatmapCell::new(8, 4, 19.0),
                    EuvChartHeatmapCell::new(12, 0, 9.0),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Calendar),
            ),
        ));
    verify_option_across_viewports_and_themes(&cal_opt, 40);
    let treemap_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Bundle Size",
        EuvChartSeriesData::Treemap(EuvChartTreemapSeries::new(vec![
            EuvChartHierarchyNode::branch(
                "Core",
                vec![
                    EuvChartHierarchyNode::leaf("Layout", 140.0),
                    EuvChartHierarchyNode::leaf("Render", 220.0),
                ],
            ),
            EuvChartHierarchyNode::branch(
                "UI",
                vec![
                    EuvChartHierarchyNode::leaf("Charts", 160.0),
                    EuvChartHierarchyNode::leaf("Markdown", 95.0),
                ],
            ),
        ])),
    ));
    verify_option_across_viewports_and_themes(&treemap_opt, 10);
    let sunburst_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Taxonomy",
        EuvChartSeriesData::Sunburst(EuvChartSunburstSeries::new(vec![
            EuvChartHierarchyNode::branch(
                "Native",
                vec![
                    EuvChartHierarchyNode::leaf("Metal", 45.0),
                    EuvChartHierarchyNode::leaf("Vulkan", 35.0),
                ],
            ),
            EuvChartHierarchyNode::branch(
                "Web",
                vec![
                    EuvChartHierarchyNode::leaf("WebGPU", 30.0),
                    EuvChartHierarchyNode::leaf("Canvas2D", 20.0),
                ],
            ),
        ])),
    ));
    verify_option_across_viewports_and_themes(&sunburst_opt, 24);
    let sankey_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Traffic Flow",
        EuvChartSeriesData::Sankey(EuvChartSankeySeries::new(
            vec![
                EuvChartSankeyNode::new("Organic"),
                EuvChartSankeyNode::new("Ads"),
                EuvChartSankeyNode::new("Landing"),
                EuvChartSankeyNode::new("Signup"),
                EuvChartSankeyNode::new("Paid"),
            ],
            vec![
                EuvChartSankeyLink::new("Organic".to_string(), "Landing".to_string(), 60.0),
                EuvChartSankeyLink::new("Ads".to_string(), "Landing".to_string(), 40.0),
                EuvChartSankeyLink::new("Landing".to_string(), "Signup".to_string(), 55.0),
                EuvChartSankeyLink::new("Signup".to_string(), "Paid".to_string(), 28.0),
            ],
        )),
    ));
    verify_option_across_viewports_and_themes(&sankey_opt, 20);
    let funnel_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Conversion",
        EuvChartSeriesData::Funnel(
            EuvChartFunnelSeries::new(vec![
                EuvChartFunnelStage::new("Visit", 100.0),
                EuvChartFunnelStage::new("Explore", 72.0),
                EuvChartFunnelStage::new("Cart", 46.0),
                EuvChartFunnelStage::new("Order", 24.0),
            ])
            .sort(EuvChartFunnelSort::Descending),
        ),
    ));
    verify_option_across_viewports_and_themes(&funnel_opt, 12);
    let gauge_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Frame Budget",
        EuvChartSeriesData::Gauge(
            EuvChartGaugeSeries::new(78.5, 0.0, 100.0)
                .unit("%")
                .title("GPU Efficiency"),
        ),
    ));
    verify_option_across_viewports_and_themes(&gauge_opt, 30);
    let graph_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Cluster",
        EuvChartSeriesData::Graph(
            EuvChartGraphSeries::new(
                vec![
                    EuvChartGraphNode::new("a", "API", 10.0, 0),
                    EuvChartGraphNode::new("b", "Auth", 8.0, 1),
                    EuvChartGraphNode::new("c", "Cache", 9.0, 1),
                    EuvChartGraphNode::new("d", "DB", 12.0, 2),
                ],
                vec![
                    EuvChartGraphEdge::new("a", "b"),
                    EuvChartGraphEdge::new("a", "c"),
                    EuvChartGraphEdge::new("b", "d"),
                    EuvChartGraphEdge::new("c", "d").curveness(0.0),
                ],
            )
            .layout(EuvChartGraphLayout::Force),
        ),
    ));
    verify_option_across_viewports_and_themes(&graph_opt, 20);
    let tree_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Scene Tree",
        EuvChartSeriesData::Tree(
            EuvChartTreeSeries::new(EuvChartHierarchyNode::branch(
                "Root",
                vec![
                    EuvChartHierarchyNode::branch(
                        "Shell",
                        vec![
                            EuvChartHierarchyNode::leaf("Nav", 1.0),
                            EuvChartHierarchyNode::leaf("Outlet", 1.0),
                        ],
                    ),
                    EuvChartHierarchyNode::leaf("Portal", 1.0),
                ],
            ))
            .layout(EuvChartTreeLayout::Radial),
        ),
    ));
    verify_option_across_viewports_and_themes(&tree_opt, 12);
    let parallel_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Benchmarks",
        EuvChartSeriesData::Parallel(EuvChartParallelSeries::new(
            vec![
                EuvChartParallelAxis::new("TTFF").range(0.0, 100.0),
                EuvChartParallelAxis::new("FPS").range(0.0, 120.0),
                EuvChartParallelAxis::new("RAM").range(0.0, 256.0),
                EuvChartParallelAxis::new("Score").range(0.0, 100.0),
            ],
            vec![
                EuvChartParallelRow::new("euv", vec![12.0, 120.0, 24.0, 96.0], 0),
                EuvChartParallelRow::new("WebView", vec![85.0, 60.0, 190.0, 54.0], 1),
            ],
        )),
    ));
    verify_option_across_viewports_and_themes(&parallel_opt, 16);
    let lines_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .y_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .add_series(EuvChartSeries::new(
            "Routes",
            EuvChartSeriesData::Lines(EuvChartLinesSeries::new(vec![
                EuvChartFlowArc::new("Node A", "Node B", (15.0, 20.0), (85.0, 75.0), 42.0),
                EuvChartFlowArc::new("Node B", "Node C", (85.0, 75.0), (40.0, 88.0), 19.0),
            ])),
        ));
    verify_option_across_viewports_and_themes(&lines_opt, 20);
    let river_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Streams",
        EuvChartSeriesData::ThemeRiver(EuvChartThemeRiverSeries::new(vec![
            EuvChartThemeRiverPoint::new(1.0, 10.0, "Rust".to_string()),
            EuvChartThemeRiverPoint::new(2.0, 18.0, "Rust".to_string()),
            EuvChartThemeRiverPoint::new(3.0, 26.0, "Rust".to_string()),
            EuvChartThemeRiverPoint::new(1.0, 15.0, "WASM".to_string()),
            EuvChartThemeRiverPoint::new(2.0, 14.0, "WASM".to_string()),
            EuvChartThemeRiverPoint::new(3.0, 22.0, "WASM".to_string()),
        ])),
    ));
    verify_option_across_viewports_and_themes(&river_opt, 18);
    let custom_invoked: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let custom_flag: Rc<Cell<bool>> = Rc::clone(&custom_invoked);
    let pic_custom_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(vec![
            "Alpha".to_string(),
            "Beta".to_string(),
            "Gamma".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Capsules",
            EuvChartSeriesData::PictorialBar(EuvChartPictorialBarSeries::new(
                vec![40.0, 75.0, 58.0],
                EuvChartSymbol::RoundRect,
            )),
        ))
        .add_series(EuvChartSeries::new(
            "CustomOverlay",
            EuvChartSeriesData::Custom(EuvChartCustomSeries::new(
                vec![20.0, 50.0, 90.0],
                move |rect: Rect,
                      _ctx: &EuvChartCustomDrawContext,
                      display_list: &mut DisplayList| {
                    custom_flag.set(true);
                    display_list.push(DrawCommand::Circle {
                        center: Point::new(
                            rect.get_x() + rect.get_width() * 0.5,
                            rect.get_y() + rect.get_height() * 0.5,
                        ),
                        radius: 6.0,
                        color: Color::hex(0x2563EB),
                    });
                },
            )),
        ));
    verify_option_across_viewports_and_themes(&pic_custom_opt, 18);
    assert!(custom_invoked.get());
    let geo_opt: EuvChartOption = EuvChartOption::default()
        .geo(EuvChartGeo::default())
        .visual_map(EuvChartVisualMap::continuous(0.0, 100.0))
        .add_series(EuvChartSeries::new(
            "Users",
            EuvChartSeriesData::GeoMap(EuvChartGeoMapSeries::new(vec![
                EuvChartGeoDatum::new("China", 94.0),
                EuvChartGeoDatum::new("United States", 88.0),
                EuvChartGeoDatum::new("Europe", 76.0),
                EuvChartGeoDatum::new("Brazil", 52.0),
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Edges",
            EuvChartSeriesData::Lines(
                EuvChartLinesSeries::new(vec![EuvChartFlowArc::new(
                    "SFO",
                    "SHA",
                    (-122.4, 37.7),
                    (121.4, 31.2),
                    80.0,
                )])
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
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo)
                .show_labels(true),
            ),
        ));
    verify_option_across_viewports_and_themes(&geo_opt, 40);
}

#[test]
fn polar_and_single_axis_coordinate_systems_render_cleanly() {
    let polar_opt: EuvChartOption = EuvChartOption::default()
        .polar(EuvChartPolar::new(
            EuvChartAxis::category(vec![
                "N".to_string(),
                "E".to_string(),
                "S".to_string(),
                "W".to_string(),
            ]),
            EuvChartAxis::default(),
        ))
        .add_series(EuvChartSeries::new(
            "Wind",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![32.0, 58.0, 44.0, 70.0])
                    .coordinate_system(EuvChartCoordinateSystem::Polar),
            ),
        ));
    verify_option_across_viewports_and_themes(&polar_opt, 20);
    let single_opt: EuvChartOption = EuvChartOption::default()
        .single_axis(EuvChartSingleAxis::new(
            EuvChartAxis::default().min(0.0).max(24.0),
        ))
        .add_series(EuvChartSeries::new(
            "Events",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(4.0, 10.0)
                        .size(7.0)
                        .label("04:00"),
                    EuvChartScatterPoint::new(12.0, 22.0)
                        .size(11.0)
                        .label("12:00"),
                    EuvChartScatterPoint::new(20.0, 15.0)
                        .size(9.0)
                        .label("20:00"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::SingleAxis),
            ),
        ));
    verify_option_across_viewports_and_themes(&single_opt, 16);
}

#[test]
fn all_four_axis_types_dual_axis_and_nice_ticks_behave_deterministically() {
    assert!((compute_nice_step(93.0, 5) - 20.0).abs() < 1e-4);
    assert!((compute_nice_step(4.7, 5) - 1.0).abs() < 1e-4);
    let cat_scale: EuvChartAxisScale = build_axis_scale(
        &EuvChartAxis::category(vec!["A".to_string(), "B".to_string(), "C".to_string()]),
        0.0,
        2.0,
        false,
        None,
    );
    assert_eq!(cat_scale.get_categories().len(), 3);
    assert_eq!(cat_scale.get_ticks().len(), 3);
    let val_scale: EuvChartAxisScale = build_axis_scale(
        &EuvChartAxis::default().unit_suffix("%"),
        12.0,
        87.0,
        true,
        None,
    );
    assert!(val_scale.get_min() <= 0.0);
    assert!(val_scale.get_max() >= 87.0);
    assert!(
        val_scale
            .get_labels()
            .iter()
            .all(|text_value: &String| text_value.ends_with('%'))
    );
    let time_scale: EuvChartAxisScale =
        build_axis_scale(&EuvChartAxis::time(), 0.0, 24.0, false, None);
    assert!(
        time_scale
            .get_labels()
            .iter()
            .any(|label_str: &String| label_str.contains(':'))
    );
    let log_scale: EuvChartAxisScale =
        build_axis_scale(&EuvChartAxis::log(), 1.0, 10_000.0, false, None);
    assert!(log_scale.get_ticks().len() >= 5);
    assert!((log_scale.normalize(100.0) - 0.5).abs() < 0.05);
    let dual_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(vec![
            "Jan".to_string(),
            "Feb".to_string(),
            "Mar".to_string(),
        ]))
        .y_axis(EuvChartAxis::default().name("Revenue").unit_suffix("k"))
        .y_axis(
            EuvChartAxis::default()
                .name("Margin")
                .unit_suffix("%")
                .position(EuvChartPosition::Right),
        )
        .add_series(EuvChartSeries::new(
            "Revenue",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![120.0, 155.0, 190.0]).axes(0, 0),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Margin",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![18.0, 22.0, 27.0]).axes(0, 1),
            ),
        ));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut display_list: DisplayList = DisplayList::default();
    let res: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &dual_opt,
        &EuvChartState::from_option(&dual_opt),
        Rect::new(0.0, 0.0, 720.0, 380.0),
        tokens,
        &mut display_list,
    );
    assert_eq!(res.get_y_scales().len(), 2);
    assert!(res.get_y_scales()[0].get_max() >= 190.0);
    assert!(res.get_y_scales()[1].get_max() <= 40.0);
}

#[test]
fn interactive_legend_toggle_removes_series_and_rescales_y_axis() {
    let opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(vec![
            "Q1".to_string(),
            "Q2".to_string(),
            "Q3".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Small",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![10.0, 20.0, 30.0])),
        ))
        .add_series(EuvChartSeries::new(
            "Huge",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![500.0, 800.0, 1000.0])),
        ));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let bounds: Rect = Rect::new(0.0, 0.0, 640.0, 340.0);
    let mut state: EuvChartState = EuvChartState::from_option(&opt);
    let mut dl_before: DisplayList = DisplayList::default();
    let res_before: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&opt, &state, bounds, tokens, &mut dl_before);
    assert_eq!(res_before.get_legend_hits().len(), 2);
    assert_eq!(res_before.get_hits().len(), 6);
    let y_max_before: f32 = res_before.get_y_scales()[0].get_max();
    assert!(y_max_before >= 1000.0);
    let now_vis: bool = state.toggle_series("Huge");
    assert!(!now_vis);
    let mut dl_after: DisplayList = DisplayList::default();
    let res_after: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&opt, &state, bounds, tokens, &mut dl_after);
    assert_eq!(res_after.get_hits().len(), 3);
    assert!(
        res_after
            .get_hits()
            .iter()
            .all(|half_extent: &EuvChartDatumHit| half_extent.get_series_name() == "Small")
    );
    let y_max_after: f32 = res_after.get_y_scales()[0].get_max();
    assert!(y_max_after < 100.0);
    assert!(dl_after.get_commands().len() < dl_before.get_commands().len());
}

#[test]
fn data_zoom_slicing_visual_map_tooltip_annotations_dataset_and_toolbox_work() {
    let ds: EuvChartDataset = EuvChartDataset::new(
        vec![
            "Month".to_string(),
            "Sales".to_string(),
            "Profit".to_string(),
        ],
        vec![
            vec![
                EuvChartCell::Text("Jan".to_string()),
                EuvChartCell::Number(100.0),
                EuvChartCell::Number(24.0),
            ],
            vec![
                EuvChartCell::Text("Feb".to_string()),
                EuvChartCell::Number(140.0),
                EuvChartCell::Number(36.0),
            ],
            vec![
                EuvChartCell::Text("Mar".to_string()),
                EuvChartCell::Number(210.0),
                EuvChartCell::Number(58.0),
            ],
            vec![
                EuvChartCell::Text("Apr".to_string()),
                EuvChartCell::Number(180.0),
                EuvChartCell::Number(45.0),
            ],
            vec![
                EuvChartCell::Text("May".to_string()),
                EuvChartCell::Number(260.0),
                EuvChartCell::Number(72.0),
            ],
            vec![
                EuvChartCell::Text("Jun".to_string()),
                EuvChartCell::Number(310.0),
                EuvChartCell::Number(88.0),
            ],
        ],
    );
    let opt: EuvChartOption = EuvChartOption::default()
        .dataset(ds)
        .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Cross))
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::inside())
        .data_zoom(EuvChartDataZoom::default().range(0.0, 100.0))
        .add_series(EuvChartSeries::new(
            "Sales",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::default()
                    .encode(
                        EuvChartEncode::default()
                            .x_dimension("Month")
                            .y_dimension("Sales"),
                    )
                    .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
                    .mark_line(EuvChartMarkLine::new(EuvChartMarkLineKind::Average, "Avg"))
                    .mark_area(EuvChartMarkArea::x_range(1.0, 3.0, "Promo")),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Profit",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::default().encode(
                    EuvChartEncode::default()
                        .x_dimension("Month")
                        .y_dimension("Profit"),
                ),
            ),
        ));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let bounds: Rect = Rect::new(0.0, 0.0, 760.0, 420.0);
    let mut state: EuvChartState = EuvChartState::from_option(&opt);
    let mut dl_full: DisplayList = DisplayList::default();
    let res_full: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&opt, &state, bounds, tokens, &mut dl_full);
    assert!(res_full.slider_rects_opt().is_some());
    assert_eq!(res_full.get_x_scales()[0].get_categories().len(), 6);
    assert!(
        dl_full
            .get_commands()
            .iter()
            .any(|char_item: &DrawCommand| matches!(
                char_item,
                DrawCommand::TextRun { text, .. } if text.contains("Peak") || text.contains("Promo")
            ))
    );
    let sample_anchor: Point = res_full.get_hits()[2].get_anchor();
    let item_hits: Vec<EuvChartDatumHit> = EuvChartState::hit_test(
        res_full.get_hits(),
        sample_anchor,
        EuvChartTooltipTrigger::Item,
    );
    assert_eq!(item_hits.len(), 1);
    let axis_hits: Vec<EuvChartDatumHit> = EuvChartState::hit_test(
        res_full.get_hits(),
        sample_anchor,
        EuvChartTooltipTrigger::Axis,
    );
    assert_eq!(axis_hits.len(), 2);
    state.set_hover_pos(Some(sample_anchor));
    let mut dl_tip: DisplayList = DisplayList::default();
    let res_tip: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&opt, &state, bounds, tokens, &mut dl_tip);
    assert_eq!(res_tip.get_active_tooltip_hits().len(), 2);
    assert!(dl_tip.get_commands().len() > dl_full.get_commands().len());
    assert!(state.zoom_by_wheel(-1.0, 0.5, 10.0));
    state.set_zoom(25.0, 75.0, 10.0);
    let mut dl_zoom: DisplayList = DisplayList::default();
    let res_zoom: EuvChartRenderResult =
        EuvChartState::render_to_display_list(&opt, &state, bounds, tokens, &mut dl_zoom);
    assert!(res_zoom.get_x_scales()[0].get_categories().len() < 6);
    assert!(state.pan_by_pct(15.0));
    assert_eq!(state.cycle_magic_type(), EuvChartMagicType::Line);
    assert_eq!(state.cycle_magic_type(), EuvChartMagicType::Bar);
    assert_eq!(state.cycle_magic_type(), EuvChartMagicType::Stack);
    assert!(state.toggle_data_view());
    let dv: EuvChartDataViewTable = EuvChartState::extract_data_view_table(&opt, &state);
    assert_eq!(dv.get_headers().len(), 3);
    assert_eq!(dv.get_rows().len(), 6);
    state.restore(&opt);
    assert_eq!(state.get_magic_type(), EuvChartMagicType::Default);
    assert!(!state.get_data_view_open());
    assert!((state.get_zoom_start_pct() - 0.0).abs() < 1e-3);
    assert!((state.get_zoom_end_pct() - 100.0).abs() < 1e-3);
    let cont_vm: EuvChartVisualMap = EuvChartVisualMap::continuous(0.0, 100.0)
        .colors(vec![Color::hex(0x0000FF), Color::hex(0xFF0000)]);
    let cont_eval: EuvChartVisualEvaluator =
        build_visual_evaluator(Some(&cont_vm), 0.0, 100.0, tokens);
    let c_lo: Color = cont_eval.map_color(0.0);
    let c_mid: Color = cont_eval.map_color(50.0);
    let c_hi: Color = cont_eval.map_color(100.0);
    assert_eq!(c_lo, Color::hex(0x0000FF));
    assert_eq!(c_hi, Color::hex(0xFF0000));
    assert!(c_mid.get_red() > 100 && c_mid.get_blue() > 100);
    let piece_vm: EuvChartVisualMap = EuvChartVisualMap::piecewise(vec![
        EuvChartVisualPiece::new(None, Some(30.0), "Low", Color::hex(0x22C55E)),
        EuvChartVisualPiece::new(Some(30.0), Some(70.0), "Mid", Color::hex(0xF59E0B)),
        EuvChartVisualPiece::new(Some(70.0), None, "High", Color::hex(0xEF4444)),
    ]);
    let piece_eval: EuvChartVisualEvaluator =
        build_visual_evaluator(Some(&piece_vm), 0.0, 100.0, tokens);
    assert_eq!(piece_eval.map_color(12.0), Color::hex(0x22C55E));
    assert_eq!(piece_eval.map_color(50.0), Color::hex(0xF59E0B));
    assert_eq!(piece_eval.map_color(95.0), Color::hex(0xEF4444));
}

#[test]
fn euv_echart_widget_mounts_reactively_in_headless_app() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let initial_option: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Live Telemetry"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default())
        .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Line))
        .data_zoom(EuvChartDataZoom::default())
        .x_axis(EuvChartAxis::category(vec![
            "T1".to_string(),
            "T2".to_string(),
            "T3".to_string(),
            "T4".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "FPS",
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                60.0, 90.0, 118.0, 120.0,
            ])),
        ));
    let opt_sig: Signal<EuvChartOption> = Signal::new(initial_option.clone());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 520).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let column_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let euv_e_chart_fifth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(320.0))
        };
        view! {
            column {
                style: column_sixth_style
                EuvEChart {
                    option_signal: opt_sig
                    tokens: tokens
                    style: euv_e_chart_fifth_style
                }
            }
        }
    });
    let frame1: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame1.get_frame_hash(), 0);
    assert!(frame1.get_draw_commands() >= 20);
    let init_props: EuvEChart = <EuvEChart as ComponentProps>::init_props();
    assert!(init_props.get_style().is_none());
    assert!(init_props.get_interactive());
    let updated_option: EuvChartOption = initial_option.add_series(EuvChartSeries::new(
        "Target",
        EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
            120.0, 120.0, 120.0, 120.0,
        ])),
    ));
    let _: bool = opt_sig.set(updated_option);
    let frame2: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame2.get_frame_hash(), frame1.get_frame_hash());
}

fn find_chart_a11y_center(app: &App, label: &str) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive()
                    || item_count.style_ref().get_layout().get_display() == Display::None
                {
                    continue;
                }
                if item_count
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == label)
                {
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if let Some(blue_val) = tree.node_screen_bounds(nid)
                        && blue_val.get_width() > 0.0
                        && blue_val.get_height() > 0.0
                    {
                        return Some(Point::new(
                            blue_val.get_x() + blue_val.get_width() * 0.5,
                            blue_val.get_y() + blue_val.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    )
}

fn click_chart_point(app: &mut App, point_coords: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    let cursor_point: PointerEvent =
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, cursor_point));
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn euv_echart_fullscreen_edge_to_edge_hides_app_shell_chrome_and_restores_on_exit_and_dispose() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let clicks: Signal<u32> = Signal::new(0);
    let show_chart: Signal<bool> = Signal::new(true);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let clicks_cb: Signal<u32> = clicks;
    let _: NodeId = app.mount(move || {
        let on_ping = move |_: &Event| {
            let _: bool = clicks_cb.set(clicks_cb.get_untracked() + 1);
        };
        let sidebar: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Home".to_string())]
                active_route: route_sig
                tokens: tokens
            }
        };
        let bottom_nav: NodeId = view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()).section("H"),
                    EuvNavItem::new("/charts".to_string(), "Charts".to_string()).section("C"),
                ]
                active_route: route_sig
                tokens: tokens
            }
        };
        let build_chart_slot = move || -> Vec<NodeId> {
            if !show_chart.get() {
                return Vec::new();
            }
            let opt: EuvChartOption = EuvChartOption::default()
                .title(EuvChartTitle::new("Immersive Line"))
                .legend(EuvChartLegend::at(EuvChartPosition::Top))
                .toolbox(EuvChartToolbox::default())
                .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Cross))
                .data_zoom(EuvChartDataZoom::inside())
                .data_zoom(EuvChartDataZoom::default())
                .x_axis(EuvChartAxis::category(vec![
                    "Mon".to_string(),
                    "Tue".to_string(),
                    "Wed".to_string(),
                    "Thu".to_string(),
                ]))
                .y_axis(EuvChartAxis::default())
                .add_series(EuvChartSeries::new(
                    "Throughput",
                    EuvChartSeriesData::Line(
                        EuvChartLineSeries::from_values(vec![42.0, 68.0, 54.0, 92.0]).smooth(true),
                    ),
                ));
            let euv_e_chart_quaternary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(260.0))
            };
            let node: NodeId = view! {
                EuvEChart {
                    option: opt
                    tokens: tokens
                    style: euv_e_chart_quaternary_style
                }
            };
            vec![node]
        };
        let column_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let column_fifth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let main_col: NodeId = view! {
            column {
                style: column_quaternary_style
                EuvButton {
                    label: "ChartUnderlyingPing".to_string()
                    tokens: tokens
                    on_click: on_ping
                }
                column {
                    style: column_fifth_style
                    bind_children: build_chart_slot
                }
            }
        };
        view! {
            EuvAppShell {
                brand: "Euv Studio".to_string()
                sidebar: sidebar
                main_content: main_col
                tokens: tokens
                bottom_nav: bottom_nav
                show_fps: true
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(find_chart_a11y_center(&app, "Restore").is_some());
    assert!(find_chart_a11y_center(&app, "Magic Type").is_some());
    assert!(find_chart_a11y_center(&app, "Data View").is_some());
    let fs_btn: Point =
        find_chart_a11y_center(&app, "Fullscreen").expect("chart fullscreen toolbox icon");
    click_chart_point(&mut app, fs_btn);
    assert!(is_fullscreen_active());
    assert!(app.is_immersive_fullscreen());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    for _ in 0..16_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (portal_bounds, chrome_hidden): (Option<Rect>, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut fs_rect: Option<Rect> = None;
            let mut any_visible_chrome: bool = false;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let lay: LayoutStyle = item_count.style_ref().get_layout();
                let paint: PaintStyle = item_count.style_ref().get_paint();
                if lay.get_z_index() == Z_INDEX_CHROME && lay.get_display() != Display::None {
                    any_visible_chrome = true;
                }
                if matches!(item_count.get_kind(), NodeKind::Portal)
                    && lay.get_z_index() == Z_INDEX_FULLSCREEN
                    && lay.get_display() == Display::Flex
                {
                    assert_eq!(lay.get_position(), Position::Fixed);
                    assert_eq!(lay.get_padding(), Edges::all(0.0));
                    assert_eq!(lay.get_margin(), Edges::all(0.0));
                    assert_eq!(paint.get_radius(), CornerRadius::all(0.0));
                    assert_eq!(paint.get_border().get_width(), 0.0);
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    fs_rect = tree.node_screen_bounds(nid);
                }
            }
            (fs_rect, !any_visible_chrome)
        },
        (None, false),
    );
    let fs_rect: Rect = portal_bounds.expect("edge-to-edge chart fullscreen portal");
    assert!((fs_rect.get_x() - 0.0).abs() < 0.5);
    assert!((fs_rect.get_y() - 0.0).abs() < 0.5);
    assert!((fs_rect.get_width() - 390.0).abs() < 0.5);
    assert!((fs_rect.get_height() - 844.0).abs() < 0.5);
    assert!(chrome_hidden);
    let close_btn: Point =
        find_chart_a11y_center(&app, "Close").expect("chart fullscreen close icon");
    click_chart_point(&mut app, close_btn);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!is_fullscreen_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let (chrome_restored, any_open_fs_portal): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut visible_chrome: usize = 0;
            let mut open_fs: bool = false;
            for node_entry in tree.get_nodes().iter() {
                if !node_entry.get_alive() {
                    continue;
                }
                let lay: LayoutStyle = node_entry.style_ref().get_layout();
                if lay.get_z_index() == Z_INDEX_CHROME && lay.get_display() == Display::Flex {
                    visible_chrome += 1;
                }
                if matches!(node_entry.get_kind(), NodeKind::Portal)
                    && lay.get_z_index() == Z_INDEX_FULLSCREEN
                    && lay.get_display() != Display::None
                {
                    open_fs = true;
                }
            }
            (visible_chrome >= 2, open_fs)
        },
        (false, true),
    );
    assert!(chrome_restored);
    assert!(!any_open_fs_portal);
    let ping_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, normal_vec) in tree.get_nodes().iter().enumerate() {
                    if normal_vec.get_alive()
                        && matches!(normal_vec.get_kind(), NodeKind::Text(blend_factor) if blend_factor == "ChartUnderlyingPing")
                    {
                        let nid: NodeId = NodeId::new(idx as u32, normal_vec.get_generation());
                        if let Some(blue_val) = tree.node_screen_bounds(nid) {
                            return Some(Point::new(
                                blue_val.get_x() + blue_val.get_width() * 0.5,
                                blue_val.get_y() + blue_val.get_height() * 0.5,
                            ));
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("underlying button must remain clickable after fullscreen exit");
    click_chart_point(&mut app, ping_pt);
    assert_eq!(clicks.get_untracked(), 1);
    let fs_btn_again: Point =
        find_chart_a11y_center(&app, "Fullscreen").expect("chart fullscreen icon on reopen");
    click_chart_point(&mut app, fs_btn_again);
    assert!(is_fullscreen_active());
    assert!(app.is_immersive_fullscreen());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let _: bool = show_chart.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!is_fullscreen_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(EuvOverlayStack::active_count(), 0);
}

#[test]
fn echart_inline_chains_and_fullscreen_scrolls_over_canvas_center_with_zoom() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Throughput Telemetry"))
        .x_axis(EuvChartAxis::category(vec![
            "Mon".to_string(),
            "Tue".to_string(),
            "Wed".to_string(),
            "Thu".to_string(),
            "Fri".to_string(),
            "Sat".to_string(),
            "Sun".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .toolbox(EuvChartToolbox::default())
        .add_series(EuvChartSeries::new(
            "Requests",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                120.0, 185.0, 160.0, 240.0, 290.0, 210.0, 265.0,
            ])),
        ));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let page_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_c: Rc<Cell<NodeId>> = Rc::clone(&page_slot);
    let _: NodeId = app.mount(move || {
        let chart_node: NodeId = EuvEChart::new(opt, tokens)
            .style(style! {
                Width::Size(Length::Number(366.0))
                Height::Size(Length::Number(260.0))
            })
            .mount();
        let mut page_id: NodeId = NodeId::default();
        let scroll_tertiary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(390.0))
            Height::Size(Length::Number(640.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(12.0))
        };
        let view_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1200.0))
            Flex::Shrink(FlexFactor::None)
        };
        let root: NodeId = view! {
            scroll {
                node_ref: page_id
                style: scroll_tertiary_style
                { chart_node }
                view {
                    style: view_tertiary_style
                }
            }
        };
        page_c.set(page_id);
        root
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_slot.get();
    let (inline_canvas_id, inline_center): (NodeId, Point) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found: Option<(NodeId, Point)> = None;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() || !matches!(item_count.get_kind(), NodeKind::Canvas(_))
                {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(blue_val) = tree.node_screen_bounds(nid)
                    && blue_val.get_width() >= 200.0
                    && blue_val.get_height() >= 150.0
                {
                    let point_coords: Point = Point::new(
                        blue_val.get_x() + blue_val.get_width() * 0.5,
                        blue_val.get_y() + blue_val.get_height() * 0.5,
                    );
                    assert!(blue_val.contains(point_coords));
                    assert_eq!(LayoutEngine::hit_test_tree(tree, point_coords), Some(nid));
                    found = Some((nid, point_coords));
                    break;
                }
            }
            found.expect("inline echart canvas")
        },
        (NodeId::default(), Point::default()),
    );
    assert!(inline_canvas_id != NodeId::default());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inline_center.get_x(), inline_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 65.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_wheel: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(page_y_wheel >= 55.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(10, inline_center.get_x(), inline_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(10, inline_center.get_x(), inline_center.get_y() - 95.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(10, inline_center.get_x(), inline_center.get_y() - 95.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_touch: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(page_y_touch >= 40.0);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 1.0)));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let fs_btn: Point = find_chart_a11y_center(&app, "Fullscreen").expect("fullscreen btn");
    click_chart_point(&mut app, fs_btn);
    assert!(is_fullscreen_active());
    fn find_fs_scroll_and_canvas(alpha_val: &App) -> (NodeId, NodeId, Point) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let mut portal_id: Option<NodeId> = None;
                for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                    if !node_entry.get_alive() {
                        continue;
                    }
                    let lay: LayoutStyle = node_entry.style_ref().get_layout();
                    if matches!(node_entry.get_kind(), NodeKind::Portal)
                        && lay.get_z_index() == Z_INDEX_FULLSCREEN
                        && lay.get_display() == Display::Flex
                    {
                        portal_id = Some(NodeId::new(idx as u32, node_entry.get_generation()));
                        break;
                    }
                }
                let pid: NodeId = portal_id.expect("open fullscreen portal");
                let mut stack: Vec<NodeId> = vec![pid];
                let mut sc_opt: Option<NodeId> = None;
                let mut cv_opt: Option<NodeId> = None;
                while let Some(cur) = stack.pop() {
                    if let Some(node) = tree.get_node(cur) {
                        if matches!(node.get_kind(), NodeKind::ScrollView) && sc_opt.is_none() {
                            sc_opt = Some(cur);
                        }
                        if matches!(node.get_kind(), NodeKind::Canvas(_))
                            && let Some(byte_val) = tree.node_screen_bounds(cur)
                            && byte_val.get_width() >= 200.0
                            && byte_val.get_height() >= 200.0
                        {
                            cv_opt = Some(cur);
                        }
                        for ch in tree.children_iter(cur) {
                            stack.push(ch);
                        }
                    }
                }
                let node_id: NodeId = sc_opt.expect("fullscreen chart scroll");
                let cv: NodeId = cv_opt.expect("fullscreen chart canvas");
                let sc_b: Rect = tree.node_screen_bounds(node_id).expect("scroll bounds");
                let cv_b: Rect = tree.node_screen_bounds(cv).expect("canvas bounds");
                let vis_l: f32 = sc_b.get_x().max(cv_b.get_x());
                let vis_t: f32 = sc_b.get_y().max(cv_b.get_y());
                let vis_r: f32 = sc_b.right().min(cv_b.right());
                let vis_b: f32 = sc_b.bottom().min(cv_b.bottom());
                let cursor_point: Point = Point::new((vis_l + vis_r) * 0.5, (vis_t + vis_b) * 0.5);
                assert!(cv_b.contains(cursor_point));
                assert_eq!(LayoutEngine::hit_test_tree(tree, cursor_point), Some(cv));
                (node_id, cv, cursor_point)
            },
            (NodeId::default(), NodeId::default(), Point::default()),
        )
    }
    let (fs_scroll, _, fs_center_100): (NodeId, NodeId, Point) = find_fs_scroll_and_canvas(&app);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(fs_center_100.get_x(), fs_center_100.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(65.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let off_100_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(off_100_x > 30.0);
    let zoom_in_btn: Point = find_chart_a11y_center(&app, "Zoom In").expect("zoom in btn");
    click_chart_point(&mut app, zoom_in_btn);
    click_chart_point(&mut app, zoom_in_btn);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(fs_scroll, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (_, _, fs_center_150): (NodeId, NodeId, Point) = find_fs_scroll_and_canvas(&app);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(fs_center_150.get_x(), fs_center_150.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(56.0, 60.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let off_wheel_2d: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(off_wheel_2d.get_x() > 30.0);
    assert!(off_wheel_2d.get_y() > 30.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(fs_scroll, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(11, fs_center_150.get_x(), fs_center_150.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(
            11,
            fs_center_150.get_x() - 85.0,
            fs_center_150.get_y() - 80.0,
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(
            11,
            fs_center_150.get_x() - 85.0,
            fs_center_150.get_y() - 80.0,
        ),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let off_touch_2d: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(off_touch_2d.get_x() > 30.0);
    assert!(off_touch_2d.get_y() > 30.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(fs_scroll, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(fs_center_150.get_x(), fs_center_150.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(fs_center_150.get_x() - 70.0, fs_center_150.get_y() - 65.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(fs_center_150.get_x() - 70.0, fs_center_150.get_y() - 65.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let off_mouse_2d: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(off_mouse_2d.get_x() > 30.0);
    assert!(off_mouse_2d.get_y() > 30.0);
    let reset_btn: Point = find_chart_a11y_center(&app, "Reset Zoom").expect("reset zoom btn");
    click_chart_point(&mut app, reset_btn);
    let off_after_reset: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::new(99.0, 99.0),
    );
    assert!(off_after_reset.get_x().abs() <= 0.5);
    assert!(off_after_reset.get_y().abs() <= 0.5);
    let close_btn: Point = find_chart_a11y_center(&app, "Close").expect("close btn");
    click_chart_point(&mut app, close_btn);
    assert!(!is_fullscreen_active());
}

fn drag_chart_mouse(app: &mut App, from: Point, to: Point) -> FrameStats {
    let wid: WindowId = app.get_window_state().get_id();
    let mid: Point = Point::new(
        (from.get_x() + to.get_x()) * 0.5,
        (from.get_y() + to.get_y()) * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(from.get_x(), from.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(from.get_x(), from.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(mid.get_x(), mid.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(to.get_x(), to.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(to.get_x(), to.get_y()),
    ));
    app.step_frame().unwrap()
}

fn find_inline_chart_canvas_bounds(app: &App) -> (NodeId, Rect) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() || !matches!(item_count.get_kind(), NodeKind::Canvas(_))
                {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(blue_val) = tree.node_screen_bounds(nid)
                    && blue_val.get_width() >= 200.0
                    && blue_val.get_height() >= 150.0
                {
                    return (nid, blue_val);
                }
            }
            panic!("inline chart canvas not found");
        },
        (NodeId::default(), Rect::default()),
    )
}

#[test]
fn data_zoom_slider_handles_window_brush_track_click_and_pixel_repaint_work() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("DataZoom Interactive"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .toolbox(EuvChartToolbox::default())
        .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Cross))
        .data_zoom(EuvChartDataZoom::inside())
        .data_zoom(EuvChartDataZoom::default().range(20.0, 80.0))
        .x_axis(EuvChartAxis::category(
            (1..=10usize)
                .map(|item_index: usize| format!("D{item_index}"))
                .collect(),
        ))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Orders",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    12.0, 48.0, 22.0, 86.0, 64.0, 95.0, 30.0, 74.0, 52.0, 99.0,
                ])
                .smooth(true),
            ),
        ));
    let zoom_log: Rc<RefCell<Vec<(f32, f32)>>> = Rc::new(RefCell::new(Vec::new()));
    let zoom_log_cb: Rc<RefCell<Vec<(f32, f32)>>> = Rc::clone(&zoom_log);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(720, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let on_zoom: Rc<dyn Fn(f32, f32)> = Rc::new(move |lo: f32, hi: f32| {
            zoom_log_cb.borrow_mut().push((lo, hi));
        });
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
        };
        let euv_e_chart_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(320.0))
        };
        view! {
            column {
                style: column_tertiary_style
                EuvEChart {
                    option: opt
                    tokens: tokens
                    style: euv_e_chart_tertiary_style
                    on_zoom_change: on_zoom
                }
            }
        }
    });
    let f0: FrameStats = app.step_frame().unwrap();
    let (_, rect_bounds): (NodeId, Rect) = find_inline_chart_canvas_bounds(&app);
    let track_x: f32 = rect_bounds.get_x() + 20.0;
    let track_w: f32 = rect_bounds.get_width() - 40.0;
    let slider_y: f32 = rect_bounds.bottom() - 27.0;
    let left_x: f32 = track_x + track_w * 0.20;
    let f1: FrameStats = drag_chart_mouse(
        &mut app,
        Point::new(left_x, slider_y),
        Point::new(track_x + track_w * 0.35, slider_y),
    );
    let (lo1, hi1): (f32, f32) = *zoom_log.borrow().last().expect("left handle drag");
    assert!(lo1 > 28.0 && lo1 < 42.0);
    assert!((hi1 - 80.0).abs() < 1.5);
    assert_ne!(f1.get_frame_hash(), f0.get_frame_hash());
    let right_x: f32 = track_x + track_w * 0.80;
    let f2: FrameStats = drag_chart_mouse(
        &mut app,
        Point::new(right_x, slider_y),
        Point::new(track_x + track_w * 0.65, slider_y),
    );
    let (lo2, hi2): (f32, f32) = *zoom_log.borrow().last().expect("right handle drag");
    assert!(hi2 > 58.0 && hi2 < 72.0);
    assert!((lo2 - lo1).abs() < 1.5);
    assert_ne!(f2.get_frame_hash(), f1.get_frame_hash());
    let mid_x: f32 = track_x + track_w * ((lo2 + hi2) * 0.005);
    let f3: FrameStats = drag_chart_mouse(
        &mut app,
        Point::new(mid_x, slider_y),
        Point::new(mid_x + track_w * 0.15, slider_y),
    );
    let (lo3, hi3): (f32, f32) = *zoom_log.borrow().last().expect("window pan drag");
    assert!(lo3 > lo2 + 8.0);
    assert!(hi3 > hi2 + 8.0);
    assert_ne!(f3.get_frame_hash(), f2.get_frame_hash());
    let before_track_clicks: usize = zoom_log.borrow().len();
    click_chart_point(&mut app, Point::new(track_x + track_w * 0.10, slider_y));
    assert!(zoom_log.borrow().len() > before_track_clicks);
    let (lo4, _hi4): (f32, f32) = *zoom_log.borrow().last().expect("track click jump");
    assert!(lo4 < lo3 - 5.0);
}

#[test]
fn data_zoom_full_span_brush_drag_and_out_of_bounds_continuation_after_page_scroll() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Full Span Brush"))
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::inside())
        .data_zoom(EuvChartDataZoom::default().range(0.0, 100.0))
        .x_axis(EuvChartAxis::category(
            (1..=12usize)
                .map(|item_index: usize| format!("M{item_index}"))
                .collect(),
        ))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Sales",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                40.0, 55.0, 72.0, 61.0, 88.0, 94.0, 70.0, 83.0, 91.0, 65.0, 77.0, 98.0,
            ])),
        ));
    let zoom_log: Rc<RefCell<Vec<(f32, f32)>>> = Rc::new(RefCell::new(Vec::new()));
    let zoom_log_cb: Rc<RefCell<Vec<(f32, f32)>>> = Rc::clone(&zoom_log);
    let page_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_c: Rc<Cell<NodeId>> = Rc::clone(&page_slot);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(720, 520).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let on_zoom: Rc<dyn Fn(f32, f32)> = Rc::new(move |lo: f32, hi: f32| {
            zoom_log_cb.borrow_mut().push((lo, hi));
        });
        let mut page_id: NodeId = NodeId::default();
        let scroll_secondary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(720.0))
            Height::Size(Length::Number(520.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(12.0))
        };
        let view_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(240.0))
            Flex::Shrink(FlexFactor::None)
        };
        let euv_e_chart_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(320.0))
        };
        let view_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(600.0))
            Flex::Shrink(FlexFactor::None)
        };
        let root: NodeId = view! {
            scroll {
                node_ref: page_id
                style: scroll_secondary_style
                view {
                    style: view_style
                }
                EuvEChart {
                    option: opt
                    tokens: tokens
                    style: euv_e_chart_secondary_style
                    on_zoom_change: on_zoom
                }
                view {
                    style: view_secondary_style
                }
            }
        };
        page_c.set(page_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_slot.get();
    let wid: WindowId = app.get_window_state().get_id();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_id, Point::new(0.0, 180.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (_, rect_bounds): (NodeId, Rect) = find_inline_chart_canvas_bounds(&app);
    let track_x: f32 = rect_bounds.get_x() + 20.0;
    let track_w: f32 = rect_bounds.get_width() - 40.0;
    let slider_y: f32 = rect_bounds.bottom() - 27.0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(track_x + track_w * 0.25, slider_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(track_x + track_w * 0.25, slider_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(track_x + track_w * 0.65, rect_bounds.bottom() + 24.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(track_x + track_w * 0.65, rect_bounds.bottom() + 24.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (lo, hi): (f32, f32) = *zoom_log.borrow().last().expect("full-span brush zoom");
    assert!((18.0..=32.0).contains(&lo));
    assert!((58.0..=72.0).contains(&hi));
    let center_pt: Point = Point::new(
        rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
        rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(center_pt.get_x(), center_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 90.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(page_y_after >= 240.0);
}

#[test]
fn dense_chart_overflows_inner_scroll_dataview_is_inset_and_fullscreen_scrolls_with_data_zoom() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cats: Vec<String> = (1..=18usize)
        .map(|item_index: usize| format!("Cat{item_index}"))
        .collect();
    let vals: Vec<f32> = (1..=18usize)
        .map(|outer_index: usize| (outer_index as f32) * 14.0)
        .collect();
    let slider_probe_opt: EuvChartOption = EuvChartOption::default()
        .data_zoom(EuvChartDataZoom::default().range(10.0, 80.0))
        .x_axis(EuvChartAxis::category(cats.clone()))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "SeriesAlpha",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vals.clone())),
        ));
    let slider_probe_w: f32 =
        EuvChartState::compute_min_content_size(&slider_probe_opt).get_width();
    assert!(slider_probe_w > 260.0 && slider_probe_w < 500.0);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Dense Categories"))
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::inside())
        .x_axis(EuvChartAxis::category(cats))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "SeriesAlpha",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vals.clone())),
        ))
        .add_series(EuvChartSeries::new(
            "SeriesBeta",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vals)),
        ));
    let chart_root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chart_root_c: Rc<Cell<NodeId>> = Rc::clone(&chart_root_slot);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 700).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let chart_node: NodeId = EuvEChart::new(opt, tokens)
            .style(style! {
                Width::Size(Length::Number(366.0))
                Height::Size(Length::Number(280.0))
            })
            .mount();
        chart_root_c.set(chart_node);
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(390.0))
            Height::Size(Length::Number(700.0))
            Space::Padding(Edges::all(12.0))
        };
        view! {
            scroll {
                style: scroll_style
                { chart_node }
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let chart_root: NodeId = chart_root_slot.get();
    let (inner_scroll, canvas_w, scroll_w): (NodeId, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut node_id: Option<NodeId> = None;
            let mut cv_w: f32 = 0.0;
            let mut sc_w: f32 = 0.0;
            let mut stack: Vec<NodeId> = vec![chart_root];
            while let Some(id) = stack.pop() {
                if let Some(item_count) = tree.get_node(id) {
                    if matches!(item_count.get_kind(), NodeKind::ScrollView) && node_id.is_none() {
                        node_id = Some(id);
                        sc_w = item_count.get_layout_box().get_content_bounds().get_width();
                    }
                    if matches!(item_count.get_kind(), NodeKind::Canvas(_))
                        && let Some(blue_val) = tree.node_screen_bounds(id)
                        && blue_val.get_height() >= 150.0
                    {
                        cv_w = blue_val.get_width();
                    }
                    for ch in tree.children_iter(id) {
                        stack.push(ch);
                    }
                }
            }
            (node_id.expect("inner chart scroll"), cv_w, sc_w)
        },
        (NodeId::default(), 0.0, 0.0),
    );
    assert!(canvas_w > scroll_w + 100.0);
    let scroll_bounds: Rect = app.get_scene().node_screen_bounds(inner_scroll).unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            scroll_bounds.get_x() + scroll_bounds.get_width() * 0.5,
            scroll_bounds.get_y() + scroll_bounds.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(80.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let scrolled_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_scroll)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(scrolled_x > 30.0);
    let dv_btn: Point = find_chart_a11y_center(&app, "Data View").expect("data view btn");
    click_chart_point(&mut app, dv_btn);
    let (outer_b, dv_panel_b): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ob: Rect = tree.node_screen_bounds(chart_root).expect("chart root");
            let mut found_panel: Option<Rect> = None;
            let mut stack: Vec<NodeId> = vec![chart_root];
            while let Some(id) = stack.pop() {
                if let Some(node_entry) = tree.get_node(id) {
                    if matches!(node_entry.get_kind(), NodeKind::Text(blend_factor) if blend_factor == "Data View") {
                        let mut cur: Option<NodeId> = node_entry.parent_id();
                        while let Some(pid) = cur {
                            if let Some(pn) = tree.get_node(pid) {
                                if pn.style_ref().get_paint().get_border().get_width() > 0.0
                                    && pid != chart_root
                                {
                                    found_panel = tree.node_screen_bounds(pid);
                                    break;
                                }
                                cur = pn.parent_id();
                            } else {
                                break;
                            }
                        }
                    }
                    for ch in tree.children_iter(id) {
                        stack.push(ch);
                    }
                }
            }
            (ob, found_panel.expect("bordered dataview panel"))
        },
        (Rect::default(), Rect::default()),
    );
    assert!(dv_panel_b.get_x() - outer_b.get_x() >= SPACE_SM);
    assert!(outer_b.right() - dv_panel_b.right() >= SPACE_SM);
    assert!(outer_b.bottom() - dv_panel_b.bottom() >= SPACE_SM);
    let fs_btn: Point = find_chart_a11y_center(&app, "Fullscreen").expect("fullscreen btn");
    click_chart_point(&mut app, fs_btn);
    assert!(is_fullscreen_active());
    let zoom_in_btn: Point = find_chart_a11y_center(&app, "Zoom In").expect("zoom in btn");
    click_chart_point(&mut app, zoom_in_btn);
    let (fs_scroll, fs_pt): (NodeId, Point) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut sc_opt: Option<NodeId> = None;
            for (idx, normal_vec) in tree.get_nodes().iter().enumerate() {
                if !normal_vec.get_alive() {
                    continue;
                }
                if matches!(normal_vec.get_kind(), NodeKind::Portal)
                    && normal_vec.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                    && normal_vec.style_ref().get_layout().get_display() == Display::Flex
                {
                    let mut stack: Vec<NodeId> =
                        vec![NodeId::new(idx as u32, normal_vec.get_generation())];
                    while let Some(cur) = stack.pop() {
                        if let Some(cn) = tree.get_node(cur) {
                            if matches!(cn.get_kind(), NodeKind::ScrollView) {
                                sc_opt = Some(cur);
                                break;
                            }
                            for ch in tree.children_iter(cur) {
                                stack.push(ch);
                            }
                        }
                    }
                }
            }
            let target_node_id: NodeId = sc_opt.expect("fullscreen scroll");
            let rect_bounds: Rect = tree
                .node_screen_bounds(target_node_id)
                .expect("fullscreen scroll bounds");
            (
                target_node_id,
                Point::new(
                    rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                    rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                ),
            )
        },
        (NodeId::default(), Point::default()),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(fs_pt.get_x(), fs_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 60.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let fs_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(fs_off.get_x() > 20.0);
    assert!(fs_off.get_y() > 20.0);
}

#[test]
fn axis_labels_highest_z_order_pinned_on_scroll_x_and_exact_radial_circles() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Pinned Axes"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Line))
        .data_zoom(EuvChartDataZoom::default().range(0.0, 100.0))
        .x_axis(EuvChartAxis::category(vec![
            "Jan".to_string(),
            "Feb".to_string(),
            "Mar".to_string(),
            "Apr".to_string(),
            "May".to_string(),
            "Jun".to_string(),
            "Jul".to_string(),
            "Aug".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Revenue",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                100.0, 140.0, 180.0, 120.0, 210.0, 190.0, 240.0, 260.0,
            ])),
        ));
    let mut state: EuvChartState = EuvChartState::from_option(&opt);
    let full_bounds: Rect = Rect::new(0.0, 0.0, 760.0, 320.0);
    let scrolled_vp: Rect = Rect::new(160.0, 0.0, 360.0, 320.0);
    state.set_hover_pos(Some(Point::new(340.0, 140.0)));
    let mut display_list: DisplayList = DisplayList::default();
    let res: EuvChartRenderResult = render_echart_in_viewport(
        &opt,
        &state,
        full_bounds,
        scrolled_vp,
        tokens,
        &mut display_list,
    );
    let sl: EuvChartSliderRects = res.slider_rects_opt().expect("slider rects");
    assert!(sl.get_track_rect().get_x() >= scrolled_vp.get_x());
    assert!(sl.get_track_rect().right() <= scrolled_vp.right());
    let mut last_series_clip_end: usize = 0;
    let mut clip_depth: usize = 0;
    let mut first_axis_text_idx: Option<usize> = None;
    let mut pinned_y_label_found: bool = false;
    let mut x_label_in_band_found: bool = false;
    let mut tooltip_in_vp_found: bool = false;
    for (idx, cmd) in display_list.get_commands().iter().enumerate() {
        if matches!(cmd, DrawCommand::PushClip(_)) {
            clip_depth = clip_depth.saturating_add(1);
        } else if matches!(cmd, DrawCommand::PopClip) {
            if clip_depth >= 2 && first_axis_text_idx.is_none() {
                last_series_clip_end = idx;
            }
            clip_depth = clip_depth.saturating_sub(1);
        }
        if let DrawCommand::TextRun { rect, text, style } = cmd {
            if matches!(
                text.as_str(),
                "Jan" | "Feb" | "Mar" | "Apr" | "May" | "Jun" | "Jul" | "Aug"
            ) {
                if style.get_weight() == FontWeight::SemiBold {
                    assert!(rect.get_x() >= scrolled_vp.get_x());
                    assert!(rect.right() <= scrolled_vp.right());
                    tooltip_in_vp_found = true;
                } else {
                    if first_axis_text_idx.is_none() {
                        first_axis_text_idx = Some(idx);
                    }
                    assert!(rect.get_y() >= res.get_plot_rect().bottom());
                    assert!(rect.bottom() <= sl.get_track_rect().get_y() + 8.0);
                    x_label_in_band_found = true;
                }
            }
            if text == "0" || text == "100" || text == "200" || text == "300" {
                if first_axis_text_idx.is_none() {
                    first_axis_text_idx = Some(idx);
                }
                if rect.get_x() >= scrolled_vp.get_x() && rect.right() <= scrolled_vp.get_x() + 64.0
                {
                    pinned_y_label_found = true;
                }
            }
        }
    }
    assert!(x_label_in_band_found);
    assert!(pinned_y_label_found);
    assert!(tooltip_in_vp_found);
    assert!(first_axis_text_idx.expect("axis text") > last_series_clip_end);
    assert!(!res.get_active_tooltip_hits().is_empty());
    let donut_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Share",
        EuvChartSeriesData::Pie(
            EuvChartPieSeries::new(vec![
                EuvChartPieSlice::new("A", 60.0),
                EuvChartPieSlice::new("B", 40.0),
            ])
            .donut(0.42),
        ),
    ));
    let mut dl_donut: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &donut_opt,
        &EuvChartState::default(),
        Rect::new(0.0, 0.0, 480.0, 260.0),
        tokens,
        &mut dl_donut,
    );
    let donut_has_circle: bool = dl_donut.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(
            cmd,
            DrawCommand::FillRoundedRect { rect, radius, .. }
                if rect.get_width() >= 20.0
                    && (rect.get_width() - rect.get_height()).abs() < 0.05
                    && (radius.get_top_left() - rect.get_width() * 0.5).abs() < 0.1
        )
    });
    assert!(donut_has_circle);
    let sun_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Tax",
        EuvChartSeriesData::Sunburst(EuvChartSunburstSeries::new(vec![
            EuvChartHierarchyNode::branch("Root", vec![EuvChartHierarchyNode::leaf("Leaf", 10.0)]),
        ])),
    ));
    let mut dl_sun: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &sun_opt,
        &EuvChartState::default(),
        Rect::new(0.0, 0.0, 480.0, 260.0),
        tokens,
        &mut dl_sun,
    );
    let sun_has_circle: bool = dl_sun.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(
            cmd,
            DrawCommand::FillRoundedRect { rect, radius, .. }
                if rect.get_width() >= 10.0
                    && (rect.get_width() - rect.get_height()).abs() < 0.05
                    && (radius.get_top_left() - rect.get_width() * 0.5).abs() < 0.1
        )
    });
    assert!(sun_has_circle);
    let gauge_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Dial",
        EuvChartSeriesData::Gauge(EuvChartGaugeSeries::new(72.0, 0.0, 100.0)),
    ));
    let mut dl_gauge: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &gauge_opt,
        &EuvChartState::default(),
        Rect::new(0.0, 0.0, 480.0, 260.0),
        tokens,
        &mut dl_gauge,
    );
    let gauge_has_hub: bool = dl_gauge.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(
            cmd,
            DrawCommand::FillRoundedRect { rect, radius, .. }
                if (rect.get_width() - 12.0).abs() < 0.1
                    && (rect.get_height() - 12.0).abs() < 0.1
                    && (radius.get_top_left() - 6.0).abs() < 0.1
        )
    });
    assert!(gauge_has_hub);
}

#[test]
fn cartesian_mark_point_and_mark_line_pills_stay_within_narrow_mobile_bounds() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let line: EuvChartLineSeries =
        EuvChartLineSeries::from_values(vec![120.0, 165.0, 148.0, 224.0, 288.0, 260.0, 318.0])
            .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
            .mark_line(EuvChartMarkLine::new(
                EuvChartMarkLineKind::Average,
                "Average",
            ));
    let series: EuvChartSeries = EuvChartSeries::new("Direct", EuvChartSeriesData::Line(line));
    let cats: Vec<String> = vec![
        "Mon".to_string(),
        "Tue".to_string(),
        "Wed".to_string(),
        "Thu".to_string(),
        "Fri".to_string(),
        "Sat".to_string(),
        "Sun".to_string(),
    ];
    let opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(cats))
        .y_axis(EuvChartAxis::default().name("Revenue"))
        .add_series(series);
    let bounds: Rect = Rect::new(0.0, 0.0, 326.0, 260.0);
    let mut display_list: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &opt,
        &EuvChartState::default(),
        bounds,
        tokens,
        &mut display_list,
    );
    let mut found_peak: bool = false;
    let mut found_avg: bool = false;
    for cmd in display_list.get_commands().iter() {
        if let DrawCommand::TextRun {
            text,
            rect: t_bounds,
            ..
        } = cmd
        {
            if text.starts_with("Peak") {
                found_peak = true;
                assert!(t_bounds.get_x() >= bounds.get_x());
                assert!(
                    t_bounds.get_x() + t_bounds.get_width() <= bounds.get_x() + bounds.get_width()
                );
            }
            if text.starts_with("Average:") {
                found_avg = true;
                assert!(t_bounds.get_x() >= bounds.get_x());
                assert!(
                    t_bounds.get_x() + t_bounds.get_width() <= bounds.get_x() + bounds.get_width()
                );
            }
        }
    }
    assert!(found_peak);
    assert!(found_avg);
}

#[test]
fn echart_candlestick_and_line_pan_continuously_with_smooth_y_bounds_and_zero_jumps() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cats: Vec<String> = (1..=20)
        .map(|item_index: usize| format!("D{item_index:02}"))
        .collect();
    let candles: Vec<EuvChartOhlcPoint> = vec![
        EuvChartOhlcPoint::new(100.0, 108.0, 96.0, 112.0),
        EuvChartOhlcPoint::new(108.0, 115.0, 104.0, 120.0),
        EuvChartOhlcPoint::new(115.0, 168.0, 112.0, 185.0),
        EuvChartOhlcPoint::new(160.0, 142.0, 136.0, 165.0),
        EuvChartOhlcPoint::new(142.0, 128.0, 122.0, 146.0),
        EuvChartOhlcPoint::new(128.0, 118.0, 114.0, 132.0),
        EuvChartOhlcPoint::new(118.0, 121.0, 115.0, 126.0),
        EuvChartOhlcPoint::new(121.0, 119.0, 113.0, 125.0),
        EuvChartOhlcPoint::new(119.0, 124.0, 116.0, 128.0),
        EuvChartOhlcPoint::new(124.0, 120.0, 114.0, 127.0),
        EuvChartOhlcPoint::new(120.0, 117.0, 112.0, 124.0),
        EuvChartOhlcPoint::new(117.0, 122.0, 114.0, 126.0),
        EuvChartOhlcPoint::new(122.0, 119.0, 115.0, 125.0),
        EuvChartOhlcPoint::new(119.0, 114.0, 110.0, 122.0),
        EuvChartOhlcPoint::new(114.0, 72.0, 62.0, 116.0),
        EuvChartOhlcPoint::new(72.0, 88.0, 70.0, 94.0),
        EuvChartOhlcPoint::new(88.0, 96.0, 84.0, 102.0),
        EuvChartOhlcPoint::new(96.0, 105.0, 92.0, 110.0),
        EuvChartOhlcPoint::new(105.0, 112.0, 101.0, 116.0),
        EuvChartOhlcPoint::new(112.0, 118.0, 108.0, 122.0),
    ];
    let ma5: Vec<f32> = candles.iter().map(EuvChartOhlcPoint::get_close).collect();
    let opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(cats))
        .y_axis(EuvChartAxis::default())
        .data_zoom(EuvChartDataZoom::inside().range(10.0, 60.0))
        .data_zoom(EuvChartDataZoom::default().range(10.0, 60.0))
        .add_series(EuvChartSeries::new(
            "KLine",
            EuvChartSeriesData::Candlestick(EuvChartCandlestickSeries::new(candles)),
        ))
        .add_series(EuvChartSeries::new(
            "MA5",
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(ma5)),
        ));
    let min_sz: Size = EuvChartState::compute_min_content_size(&opt);
    assert!(
        min_sz.get_width() <= 340.0,
        "DataZoom candlestick must not force wide conflicting horizontal ScrollView, got {}",
        min_sz.get_width()
    );
    let bounds: Rect = Rect::new(0.0, 0.0, 560.0, 300.0);
    let mut prev_c6_x: Option<f32> = None;
    let mut prev_y_bounds: Option<(f32, f32)> = None;
    let mut expected_step: Option<f32> = None;
    for step_i in 0..=20 {
        let start_pct: f32 = step_i as f32;
        let end_pct: f32 = start_pct + 50.0;
        let mut node_style: EuvChartState = EuvChartState::from_option(&opt);
        node_style.set_zoom(start_pct, end_pct, 10.0);
        let mut display_list: DisplayList = DisplayList::default();
        let res: EuvChartRenderResult = EuvChartState::render_to_display_list(
            &opt,
            &node_style,
            bounds,
            tokens,
            &mut display_list,
        );
        let c6_x: f32 = res
            .get_hits()
            .iter()
            .find(|height_val: &&EuvChartDatumHit| {
                height_val.get_series_index() == 0 && height_val.get_data_index() == 6
            })
            .map(|span_height: &EuvChartDatumHit| span_height.get_anchor().get_x())
            .expect("candle #6 must be present throughout 0%..20% pan");
        let y_sc: &EuvChartAxisScale = &res.get_y_scales()[0];
        let cur_y: (f32, f32) = (y_sc.get_min(), y_sc.get_max());
        if let Some(px) = prev_c6_x {
            let dx: f32 = px - c6_x;
            assert!(
                dx > 1.0,
                "candle #6 must shift continuously left on +1% pan (step {step_i}: dx={dx})"
            );
            if let Some(exp) = expected_step {
                assert!(
                    (dx - exp).abs() < 0.3,
                    "candle pan step must stay uniform with zero snapping (step {step_i}: dx={dx} vs {exp})"
                );
            } else {
                expected_step = Some(dx);
            }
        }
        if let Some((py_lo, py_hi)) = prev_y_bounds {
            let d_lo: f32 = (cur_y.0 - py_lo).abs();
            let d_hi: f32 = (cur_y.1 - py_hi).abs();
            assert!(
                d_lo < 22.0 && d_hi < 22.0,
                "Y bounds must transition smoothly without abrupt jump at step {step_i}: ({py_lo},{py_hi}) -> ({},{})",
                cur_y.0,
                cur_y.1
            );
        }
        prev_c6_x = Some(c6_x);
        prev_y_bounds = Some(cur_y);
    }
}

#[test]
fn echart_toolbox_icons_draw_complete_in_bounds_24x24_vector_geometry() {
    let bounds: Rect = Rect::new(10.0, 10.0, 16.0, 16.0);
    let fg: Color = Color::hex(0x27272A);
    let icons: [ChartToolboxIcon; 5] = [
        ChartToolboxIcon::Restore,
        ChartToolboxIcon::MagicType,
        ChartToolboxIcon::DataView,
        ChartToolboxIcon::Fullscreen,
        ChartToolboxIcon::ExitFullscreen,
    ];
    let mut signatures: Vec<usize> = Vec::new();
    for icon in icons {
        let mut display_list: DisplayList = DisplayList::default();
        EuvEChart::draw_toolbox_icon(icon, bounds, &mut display_list, fg);
        let cmds: &[DrawCommand] = display_list.get_commands();
        assert!(
            cmds.len() >= 4,
            "icon {icon:?} must emit complete vector geometry, got {}",
            cmds.len()
        );
        for cmd in cmds.iter() {
            match cmd {
                DrawCommand::Line { from, to, .. } => {
                    for sample_point in [*from, *to] {
                        assert!(
                            sample_point.get_x() >= bounds.get_x() + 1.5
                                && sample_point.get_x() <= bounds.right() - 1.5
                                && sample_point.get_y() >= bounds.get_y() + 1.5
                                && sample_point.get_y() <= bounds.bottom() - 1.5,
                            "icon {icon:?} line endpoint {sample_point:?} clipped near bounds {bounds:?}"
                        );
                    }
                }
                DrawCommand::FillRoundedRect { rect, .. } => {
                    assert!(
                        rect.get_x() >= bounds.get_x() + 1.5
                            && rect.right() <= bounds.right() - 1.5
                            && rect.get_y() >= bounds.get_y() + 1.5
                            && rect.bottom() <= bounds.bottom() - 1.5,
                        "icon {icon:?} rect {rect:?} clipped near bounds {bounds:?}"
                    );
                }
                _ => {}
            }
        }
        signatures.push(cmds.len());
    }
    assert_eq!(signatures.len(), 5);
}

#[test]
fn echart_horizontal_scroll_and_inside_pan_follow_canonical_non_inverted_direction() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cats: Vec<String> = (1..=16)
        .map(|item_index: usize| format!("T{item_index:02}"))
        .collect();
    let vals: Vec<f32> = (1..=16)
        .map(|outer_index: usize| 80.0 + (outer_index as f32) * 10.0)
        .collect();
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Canonical Scroll"))
        .x_axis(EuvChartAxis::category(cats))
        .y_axis(EuvChartAxis::default())
        .toolbox(EuvChartToolbox::default())
        .data_zoom(EuvChartDataZoom::inside())
        .data_zoom(EuvChartDataZoom::default().range(25.0, 75.0))
        .add_series(EuvChartSeries::new(
            "Series",
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vals)),
        ));
    let zoom_log: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new((25.0, 75.0)));
    let zoom_cb_ref: Rc<Cell<(f32, f32)>> = Rc::clone(&zoom_log);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 420).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let on_zoom = move |lo: f32, hi: f32| {
            zoom_cb_ref.set((lo, hi));
        };
        EuvEChart::new(opt, tokens)
            .style(style! {
                Width::Size(Length::Number(600.0))
                Height::Size(Length::Number(320.0))
            })
            .on_zoom_change(Rc::new(on_zoom))
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let fs_btn: Point = find_chart_a11y_center(&app, "Fullscreen").expect("fullscreen button");
    click_chart_point(&mut app, fs_btn);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let center: Point = Point::new(320.0, 210.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (lo_right, hi_right): (f32, f32) = zoom_log.get();
    assert!(
        lo_right > 25.0 && ((hi_right - lo_right) - 50.0).abs() < 0.2,
        "positive dx scroll must pan right preserving 50% span, got ({lo_right}, {hi_right})"
    );
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(-120.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (lo_left, hi_left): (f32, f32) = zoom_log.get();
    assert!(
        lo_left < lo_right && ((hi_left - lo_left) - 50.0).abs() < 0.2,
        "negative dx scroll must pan left preserving 50% span, got ({lo_left}, {hi_left})"
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(320.0, 210.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(260.0, 210.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(260.0, 210.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (lo_drag, hi_drag): (f32, f32) = zoom_log.get();
    assert!(
        lo_drag > lo_left && ((hi_drag - lo_drag) - 50.0).abs() < 0.2,
        "InsidePan dragging pointer left must advance window right, got ({lo_drag}, {hi_drag})"
    );
}

#[test]
fn scrollable_components_virtual_list_scroll_area_mermaid_and_dataview_follow_canonical_direction()
{
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let vlist_sig: Signal<f32> = Signal::new(0.0);
    let vlist_probe: EuvVirtualList =
        EuvVirtualList::new(100, 32.0, vlist_sig, tokens).viewport_height(160.0);
    vlist_probe.scroll_by(96.0);
    assert!((vlist_sig.get_untracked() - 96.0).abs() < 0.1);
    vlist_probe.scroll_by(-32.0);
    assert!((vlist_sig.get_untracked() - 64.0).abs() < 0.1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(420, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let scroll_area_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sa_ref: Rc<Cell<NodeId>> = Rc::clone(&scroll_area_slot);
    let vlist_mounted_sig: Signal<f32> = Signal::new(0.0);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let area: NodeId = EuvScrollArea::new(tokens)
            .style(style! {
                Width::Size(Length::Number(380.0))
                Height::Size(Length::Number(140.0))
            })
            .mount();
        sa_ref.set(area);
        for item_index in 0..20_u32 {
            let row: NodeId = ctx.text(
                format!("Area Row {item_index}"),
                style! {
                    Height::Size(Length::Number(28.0))
                },
            );
            ctx.append(area, row);
        }
        let vlist: NodeId = EuvVirtualList::new(80, 30.0, vlist_mounted_sig, tokens)
            .viewport_height(150.0)
            .mount_with(move |idx: usize| -> NodeId {
                let mut rctx: Context = Context::current();
                rctx.text(
                    format!("VList Row {idx}"),
                    style! {
                        Height::Size(Length::Number(30.0))
                    },
                )
            });
        let mermaid: NodeId = EuvMermaid::new(
            "flowchart LR\nA[Start] --> B[Stage 1] --> C[Stage 2] --> D[Stage 3] --> E[Stage 4] --> F[Finish]"
                .to_string(),
            tokens,
        )
        .style(style! {
            Height::Max(Length::Number(140.0))
        })
        .mount();
        let column_secondary_style: Style = style! {
            Width::Size(Length::Number(400.0))
            Height::Size(Length::Number(600.0))
            Space::Gap(Length::Number(8.0))
        };
        view! {
            column {
                style: column_secondary_style
                { area }
                { vlist }
                { mermaid }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 60.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 72.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let area_y_down: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_area_slot.get())
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        area_y_down >= 70.0,
        "positive dy must increase EuvScrollArea scroll_y, got {area_y_down}"
    );
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -30.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let area_y_up: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_area_slot.get())
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        area_y_up < area_y_down,
        "negative dy must decrease EuvScrollArea scroll_y"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 210.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 90.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let vl_down: f32 = vlist_mounted_sig.get_untracked();
    assert!(
        vl_down >= 88.0,
        "positive dy must increase EuvVirtualList scroll_y, got {vl_down}"
    );
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -40.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        vlist_mounted_sig.get_untracked() < vl_down,
        "negative dy must decrease EuvVirtualList scroll_y"
    );
}

#[test]
fn euv_echart_header_aligns_title_with_toolbox_on_single_row_and_exits_fullscreen_in_one_frame() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(720, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new("Quarterly Revenue").subtext("USD Millions"))
            .toolbox(EuvChartToolbox::default())
            .legend(EuvChartLegend::at(EuvChartPosition::Top))
            .x_axis(EuvChartAxis::category(vec![
                "Q1".to_string(),
                "Q2".to_string(),
                "Q3".to_string(),
                "Q4".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "Revenue",
                EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                    120.0, 165.0, 148.0, 210.0,
                ])),
            ));
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        let euv_e_chart_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(280.0))
        };
        view! {
            column {
                style: column_style
                EuvEChart {
                    option: opt
                    tokens: tokens
                    style: euv_e_chart_style
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let restore_pt: Point = find_chart_a11y_center(&app, "Restore").expect("Restore btn");
    let fs_pt: Point = find_chart_a11y_center(&app, "Fullscreen").expect("Fullscreen btn");
    assert!(
        (restore_pt.get_y() - fs_pt.get_y()).abs() < 0.5,
        "all toolbox buttons must align horizontally on one row"
    );
    let (title_bounds, sub_bounds, canvas_bounds): (Option<Rect>, Option<Rect>, Option<Rect>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut t_rect: Option<Rect> = None;
                let mut s_rect: Option<Rect> = None;
                let mut c_rect: Option<Rect> = None;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive()
                        || item_count.style_ref().get_layout().get_display() == Display::None
                    {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    match item_count.get_kind() {
                        NodeKind::Text(txt) if txt == "Quarterly Revenue" => {
                            t_rect = tree.node_screen_bounds(nid);
                        }
                        NodeKind::Text(txt) if txt == "USD Millions" => {
                            s_rect = tree.node_screen_bounds(nid);
                        }
                        NodeKind::Canvas(CanvasCaching::RetainedStatic)
                            if item_count.get_layout_box().get_bounds().get_height() >= 100.0 =>
                        {
                            c_rect = tree.node_screen_bounds(nid);
                        }
                        _ => {}
                    }
                }
                (t_rect, s_rect, c_rect)
            },
            (None, None, None),
        );
    let t_b: Rect = title_bounds.expect("header title text node");
    let s_b: Rect = sub_bounds.expect("header subtext text node");
    let c_b: Rect = canvas_bounds.expect("inline chart canvas");
    let header_mid_y: f32 = (t_b.get_y() + s_b.bottom()) * 0.5;
    assert!(
        (header_mid_y - fs_pt.get_y()).abs() <= 4.0,
        "title block center ({header_mid_y}) and toolbox row center ({}) must share the same header line",
        fs_pt.get_y()
    );
    assert!(
        t_b.right() <= restore_pt.get_x() - 14.0,
        "left title block must not collide horizontally with right toolbox buttons"
    );
    assert!(
        s_b.bottom() <= c_b.get_y() + 0.5,
        "header row must sit cleanly above chart canvas without vertical overlap"
    );

    click_chart_point(&mut app, fs_pt);
    assert!(is_fullscreen_active());
    let close_pt: Point = find_chart_a11y_center(&app, "Close").expect("fullscreen Close btn");
    let wid: WindowId = app.get_window_state().get_id();
    let point_coords: PointerEvent = PointerEvent::mouse(close_pt.get_x(), close_pt.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, point_coords));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
    let _: FrameStats = app.step_frame().unwrap();
    let any_pointer_blocking_fs_after_one_frame: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(scene_node.get_kind(), NodeKind::Portal)
                    && scene_node.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                    && scene_node.style_ref().get_layout().get_display() != Display::None
                    && scene_node.style_ref().get_paint().get_pointer_events()
                        != PointerEvents::None
            })
        },
        true,
    );
    assert!(
        !any_pointer_blocking_fs_after_one_frame,
        "fullscreen portal must release pointer hit-testing immediately on exit"
    );
    for _ in 0..16 {
        let _: FrameStats = app.step_frame().unwrap();
    }
    let any_open_fs_after_transition: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(scene_node.get_kind(), NodeKind::Portal)
                    && scene_node.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                    && scene_node.style_ref().get_layout().get_display() != Display::None
            })
        },
        true,
    );
    assert!(
        !any_open_fs_after_transition,
        "fullscreen portal must finish smooth exit transition to Display::None"
    );
    reset_fullscreen_state();
}

#[test]
fn stacked_bar_seams_background_radius_single_scroll_and_hover_split_cache() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cats: Vec<String> = vec!["Jan".to_string(), "Feb".to_string(), "Mar".to_string()];
    let c_rev: Color = Color::hex(0x2563EB);
    let c_prof: Color = Color::hex(0x16A34A);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Stacked Seam Check"))
        .toolbox(EuvChartToolbox::default())
        .x_axis(EuvChartAxis::category(cats))
        .y_axis(EuvChartAxis::default())
        .add_series(
            EuvChartSeries::new(
                "Revenue",
                EuvChartSeriesData::Bar(
                    EuvChartBarSeries::from_values(vec![120.0, 150.0, 180.0])
                        .stack("total")
                        .show_background(true)
                        .bar_radius(6.0),
                ),
            )
            .color(c_rev),
        )
        .add_series(
            EuvChartSeries::new(
                "Profit",
                EuvChartSeriesData::Bar(
                    EuvChartBarSeries::from_values(vec![40.0, 55.0, 70.0])
                        .stack("total")
                        .show_background(true)
                        .bar_radius(6.0),
                ),
            )
            .color(c_prof),
        );
    let mut display_list: DisplayList = DisplayList::default();
    let node_style: EuvChartState = EuvChartState::from_option(&opt);
    let res: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &opt,
        &node_style,
        Rect::new(0.0, 0.0, 480.0, 300.0),
        tokens,
        &mut display_list,
    );
    let mut rev_rects: Vec<(Rect, CornerRadius)> = Vec::new();
    let mut prof_rects: Vec<(Rect, CornerRadius)> = Vec::new();
    let mut bg_rects: Vec<(Rect, CornerRadius)> = Vec::new();
    let plot: Rect = res.get_plot_rect();
    for cmd in display_list.get_commands().iter() {
        if let DrawCommand::FillRoundedRect {
            rect,
            color,
            radius,
            ..
        } = cmd
            && rect.get_height() > 14.0
            && rect.get_width() > 6.0
            && rect.get_width() < plot.get_width() * 0.5
        {
            if *color == c_rev {
                rev_rects.push((*rect, *radius));
            } else if *color == c_prof {
                prof_rects.push((*rect, *radius));
            } else if (rect.get_height() - plot.get_height().round()).abs() <= 2.0 {
                bg_rects.push((*rect, *radius));
            }
        }
    }
    assert_eq!(rev_rects.len(), 3);
    assert_eq!(prof_rects.len(), 3);
    assert_eq!(bg_rects.len(), 3);
    for idx in 0..3usize {
        let (r_box, r_rad): (Rect, CornerRadius) = rev_rects[idx];
        let (p_box, p_rad): (Rect, CornerRadius) = prof_rects[idx];
        let (_, bg_rad): (Rect, CornerRadius) = bg_rects[idx];
        assert_eq!(r_rad.max_radius(), 0.0);
        assert!(p_rad.get_top_left() > 0.5 && p_rad.get_top_right() > 0.5);
        assert_eq!(p_rad.get_bottom_left(), 0.0);
        assert_eq!(p_rad.get_bottom_right(), 0.0);
        assert!((r_box.get_y() - p_box.bottom()).abs() < 0.01);
        assert!(bg_rad.get_top_left() > 0.5 && bg_rad.get_top_right() > 0.5);
        assert_eq!(bg_rad.get_bottom_left(), 0.0);
        assert_eq!(bg_rad.get_bottom_right(), 0.0);
    }
    let chart_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chart_slot_c: Rc<Cell<NodeId>> = Rc::clone(&chart_slot);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 360).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let ch: NodeId = EuvEChart::new(opt, tokens)
            .style(style! {
                Width::Size(Length::Number(440.0))
                Height::Size(Length::Number(280.0))
            })
            .mount();
        chart_slot_c.set(ch);
        ch
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let first_anchor: Point = res.get_hits()[0].get_anchor();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(first_anchor.get_x(), first_anchor.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let dv_pt: Point = find_chart_a11y_center(&app, "Data View").expect("Data View button");
    click_chart_point(&mut app, dv_pt);
    let visible_scrolls: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut cnt: usize = 0;
            let mut stack: Vec<NodeId> = vec![chart_slot.get()];
            while let Some(id) = stack.pop() {
                if let Some(item_count) = tree.get_node(id) {
                    if item_count.style_ref().get_layout().get_display() == Display::None {
                        continue;
                    }
                    if matches!(item_count.get_kind(), NodeKind::ScrollView) {
                        cnt += 1;
                    }
                    for ch in tree.children_iter(id) {
                        stack.push(ch);
                    }
                }
            }
            cnt
        },
        0,
    );
    assert_eq!(visible_scrolls, 1);
}

#[test]
fn echart_hidpi_hover_updates_display_list_digest_and_preserves_rounded_card_corners() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let option_sig: Signal<EuvChartOption> = Signal::new(
        EuvChartOption::default()
            .title(EuvChartTitle::new("HiDPI Latency").subtext("Retina Tooltip"))
            .x_axis(EuvChartAxis::category(vec![
                "P50".to_string(),
                "P90".to_string(),
                "P99".to_string(),
                "Max".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "Read",
                EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                    12.0, 24.0, 48.0, 76.0,
                ])),
            ))
            .add_series(EuvChartSeries::new(
                "Write",
                EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                    18.0, 32.0, 56.0, 88.0,
                ])),
            )),
    );
    let chart_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let slot_writer: Rc<Cell<NodeId>> = Rc::clone(&chart_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 420).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    app.set_exact_physical_viewport(1280, 840, 2.0);
    let _: NodeId = app.mount(move || {
        let chart_node: NodeId = EuvEChart::from_signal(option_sig, tokens)
            .style(style! {
                Width::Size(Length::Number(560.0))
                Height::Size(Length::Number(300.0))
            })
            .mount();
        slot_writer.set(chart_node);
        chart_node
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let idle_digest: u64 = app.get_renderer().get_display_list().fast_digest();
    let card_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(chart_slot.get())
                .map(|node_ref: &SceneNode| node_ref.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    assert!(card_bounds.get_width() > 200.0 && card_bounds.get_height() > 200.0);
    let hover_pt: Point = Point::new(
        card_bounds.get_x() + card_bounds.get_width() * 0.35,
        card_bounds.get_y() + card_bounds.get_height() * 0.55,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(hover_pt.get_x(), hover_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let hover_digest: u64 = app.get_renderer().get_display_list().fast_digest();
    assert_ne!(
        idle_digest, hover_digest,
        "cached base-layer replay plus hover tooltip must update streaming DisplayList digest"
    );
    assert!((app.get_renderer().get_display_list().get_scale_factor() - 2.0).abs() < 0.01);
    let _: bool = option_sig.set(
        EuvChartOption::default()
            .title(EuvChartTitle::new("HiDPI Throughput").subtext("Switched Series"))
            .x_axis(EuvChartAxis::category(vec![
                "Q1".to_string(),
                "Q2".to_string(),
                "Q3".to_string(),
                "Q4".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "RPS",
                EuvChartSeriesData::Line(EuvChartLineSeries::from_values(vec![
                    120.0, 180.0, 260.0, 340.0,
                ])),
            )),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let trailing_border_strokes: usize = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .filter(|command_ref: &&DrawCommand| {
            matches!(
                command_ref,
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    border,
                } if (rect.get_width() - card_bounds.get_width()).abs() < 1.0
                    && color.get_alpha() == 0
                    && radius.max_radius() >= tokens.get_geometry().get_radius_lg() - 0.5
                    && border.get_width() >= 1.0
            )
        })
        .count();
    assert!(
        trailing_border_strokes >= 1,
        "clipped rounded ECharts card must re-stroke outer rounded border above child clips"
    );
}

#[test]
fn all_echarts_families_have_zero_top_text_or_icon_clipping_on_mobile_and_desktop() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut polar_cfg: EuvChartPolar = EuvChartPolar::default();
    let _: &mut EuvChartPolar = polar_cfg.set_radius_ratio(0.84);
    let pie_popped: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Pie Rose"))
        .legend(EuvChartLegend::at(EuvChartPosition::Bottom))
        .add_series(EuvChartSeries::new(
            "Traffic",
            EuvChartSeriesData::Pie(
                EuvChartPieSeries::new(vec![
                    EuvChartPieSlice::new("Search", 33.0).selected(true),
                    EuvChartPieSlice::new("Direct", 25.0),
                    EuvChartPieSlice::new("Referral", 18.0),
                    EuvChartPieSlice::new("Social", 14.0),
                    EuvChartPieSlice::new("Email", 10.0),
                ])
                .donut(0.32)
                .rose(EuvChartRoseType::Radius),
            ),
        ));
    let mut line_series_marked: EuvChartLineSeries =
        EuvChartLineSeries::from_values(vec![120.0, 165.0, 148.0, 224.0, 286.0, 260.0, 342.0])
            .smooth(true)
            .area(0.25)
            .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
            .mark_line(EuvChartMarkLine::new(EuvChartMarkLineKind::Max, "Ceiling"))
            .mark_area(EuvChartMarkArea::x_range(3.0, 5.0, "Launch"));
    let _: &mut EuvChartLineSeries = line_series_marked.set_show_labels(true);
    let line_marks: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Weekly Traffic").subtext("Marks + DataZoom"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .data_zoom(EuvChartDataZoom::default().range(10.0, 85.0))
        .x_axis(EuvChartAxis::category(vec![
            "Mon".to_string(),
            "Tue".to_string(),
            "Wed".to_string(),
            "Thu".to_string(),
            "Fri".to_string(),
            "Sat".to_string(),
            "Sun".to_string(),
        ]))
        .y_axis(EuvChartAxis::default().name("Req/s").unit_suffix("k"))
        .add_series(EuvChartSeries::new(
            "Direct",
            EuvChartSeriesData::Line(line_series_marked),
        ));
    let dual_bar_line: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Dual Bar"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(vec![
            "Jan".to_string(),
            "Feb".to_string(),
            "Mar".to_string(),
            "Apr".to_string(),
        ]))
        .y_axis(EuvChartAxis::default().name("Revenue").unit_suffix("k"))
        .y_axis(
            EuvChartAxis::default()
                .name("Margin")
                .unit_suffix("%")
                .position(EuvChartPosition::Right),
        )
        .add_series(EuvChartSeries::new(
            "Revenue",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![120.0, 188.0, 232.0, 276.0]).show_labels(true),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Margin",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![28.0, 31.0, 33.0, 34.0])
                    .axes(0, 1)
                    .smooth(true),
            ),
        ));
    let effect_scatter: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("EffectScatter"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .visual_map(EuvChartVisualMap::continuous(10.0, 100.0))
        .x_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .y_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .add_series(EuvChartSeries::new(
            "Hotspots",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(20.0, 30.0)
                        .size(8.0)
                        .label("Edge-A"),
                    EuvChartScatterPoint::new(82.0, 96.0)
                        .size(10.0)
                        .label("Burst"),
                ])
                .show_labels(true),
            ),
        ));
    let top_horizontal_axis_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Top X Axis"))
        .x_axis(
            EuvChartAxis::category(vec!["Q1".to_string(), "Q2".to_string(), "Q3".to_string()])
                .position(EuvChartPosition::Top)
                .name("Quarter"),
        )
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Series",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![45.0, 80.0, 95.0])),
        ));
    let radar_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Radar"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .radar(EuvChartRadar::new(vec![
            EuvChartRadarIndicator::new("Frame FPS".to_string(), 0.0, 100.0),
            EuvChartRadarIndicator::new("Memory".to_string(), 0.0, 100.0),
            EuvChartRadarIndicator::new("Startup".to_string(), 0.0, 100.0),
            EuvChartRadarIndicator::new("Binary".to_string(), 0.0, 100.0),
            EuvChartRadarIndicator::new("Battery".to_string(), 0.0, 100.0),
        ]))
        .add_series(EuvChartSeries::new(
            "Profile",
            EuvChartSeriesData::Radar(EuvChartRadarSeries::new(vec![EuvChartRadarItem::new(
                "Euv",
                vec![98.0, 92.0, 95.0, 90.0, 94.0],
            )])),
        ));
    let polar_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Polar"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .polar(polar_cfg)
        .add_series(EuvChartSeries::new(
            "Polar",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![80.0, 95.0, 70.0, 60.0, 88.0, 92.0])
                    .coordinate_system(EuvChartCoordinateSystem::Polar),
            ),
        ));
    let gauge_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Gauge"))
        .add_series(EuvChartSeries::new(
            "Efficiency",
            EuvChartSeriesData::Gauge(
                EuvChartGaugeSeries::new(84.5, 0.0, 100.0)
                    .unit("%")
                    .title("GPU"),
            ),
        ));
    let parallel_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Parallel"))
        .add_series(EuvChartSeries::new(
            "Bench",
            EuvChartSeriesData::Parallel(EuvChartParallelSeries::new(
                vec![
                    EuvChartParallelAxis::new("TTFF ms").range(0.0, 120.0),
                    EuvChartParallelAxis::new("Frame FPS").range(0.0, 120.0),
                    EuvChartParallelAxis::new("RAM MB").range(0.0, 256.0),
                    EuvChartParallelAxis::new("Score").range(0.0, 100.0),
                ],
                vec![
                    EuvChartParallelRow::new("Native", vec![18.0, 120.0, 42.0, 98.0], 0),
                    EuvChartParallelRow::new("Legacy", vec![115.0, 58.0, 240.0, 62.0], 1),
                ],
            )),
        ));
    let calendar_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Calendar"))
        .calendar(EuvChartCalendar::new(2026, 16))
        .add_series(EuvChartSeries::new(
            "Commits",
            EuvChartSeriesData::Heatmap(
                EuvChartHeatmapSeries::new(vec![
                    EuvChartHeatmapCell::new(0, 0, 12.0),
                    EuvChartHeatmapCell::new(4, 3, 28.0),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Calendar),
            ),
        ));
    let graph_circ: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Graph Circular"))
        .add_series(EuvChartSeries::new(
            "Topology",
            EuvChartSeriesData::Graph(
                EuvChartGraphSeries::new(
                    vec![
                        EuvChartGraphNode::new("gw", "Gateway", 16.0, 0),
                        EuvChartGraphNode::new("auth", "Auth", 14.0, 1),
                        EuvChartGraphNode::new("cache", "Cache", 14.0, 1),
                        EuvChartGraphNode::new("worker", "Worker", 14.0, 2),
                    ],
                    vec![EuvChartGraphEdge::new("gw", "auth")],
                )
                .layout(EuvChartGraphLayout::Circular),
            ),
        ));
    let tree_radial: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Tree Radial"))
        .add_series(EuvChartSeries::new(
            "Scene",
            EuvChartSeriesData::Tree(
                EuvChartTreeSeries::new(EuvChartHierarchyNode::branch(
                    "Root",
                    vec![
                        EuvChartHierarchyNode::leaf("Top", 10.0),
                        EuvChartHierarchyNode::leaf("Right", 10.0),
                        EuvChartHierarchyNode::leaf("Bottom", 10.0),
                        EuvChartHierarchyNode::leaf("Left", 10.0),
                    ],
                ))
                .layout(EuvChartTreeLayout::Radial),
            ),
        ));
    let geo_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("GeoMap"))
        .geo(EuvChartGeo::default())
        .add_series(EuvChartSeries::new(
            "Hubs",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(8.68, 50.11)
                        .size(8.0)
                        .label("FRA"),
                    EuvChartScatterPoint::new(-122.42, 37.77)
                        .size(8.0)
                        .label("SFO"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo)
                .show_labels(true),
            ),
        ));
    let treemap_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Treemap"))
        .add_series(EuvChartSeries::new(
            "Footprint",
            EuvChartSeriesData::Treemap(EuvChartTreemapSeries::new(vec![
                EuvChartHierarchyNode::branch(
                    "Core",
                    vec![
                        EuvChartHierarchyNode::leaf("Render", 240.0),
                        EuvChartHierarchyNode::leaf("Layout", 145.0),
                    ],
                ),
            ])),
        ));
    let sunburst_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Sunburst"))
        .add_series(EuvChartSeries::new(
            "Taxonomy",
            EuvChartSeriesData::Sunburst(EuvChartSunburstSeries::new(vec![
                EuvChartHierarchyNode::branch(
                    "Native",
                    vec![
                        EuvChartHierarchyNode::leaf("Metal", 60.0),
                        EuvChartHierarchyNode::leaf("Vulkan", 40.0),
                    ],
                ),
            ])),
        ));
    let funnel_chart: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Funnel"))
        .add_series(EuvChartSeries::new(
            "Onboarding",
            EuvChartSeriesData::Funnel(EuvChartFunnelSeries::new(vec![
                EuvChartFunnelStage::new("Visit", 100.0),
                EuvChartFunnelStage::new("Adopt", 26.0),
            ])),
        ));
    let families: [(&str, EuvChartOption); 16] = [
        ("line_marks", line_marks),
        ("dual_bar_line", dual_bar_line),
        ("effect_scatter", effect_scatter),
        ("top_x_axis", top_horizontal_axis_chart),
        ("pie_popped", pie_popped),
        ("radar", radar_chart),
        ("polar", polar_chart),
        ("gauge", gauge_chart),
        ("parallel", parallel_chart),
        ("calendar", calendar_chart),
        ("graph_circ", graph_circ),
        ("tree_radial", tree_radial),
        ("geo_hubs", geo_chart),
        ("treemap", treemap_chart),
        ("sunburst", sunburst_chart),
        ("funnel", funnel_chart),
    ];
    for (name, opt) in families.iter() {
        for (mode_lbl, include_title) in [("inline", false), ("titled", true)] {
            for (sz_lbl, w, h) in [
                ("mob326x240", 326.0_f32, 240.0_f32),
                ("desk560x290", 560.0_f32, 290.0_f32),
            ] {
                let test_opt: EuvChartOption = if include_title {
                    opt.clone()
                } else {
                    opt.without_title()
                };
                let st: EuvChartState = EuvChartState::from_option(&test_opt);
                let bounds: Rect = Rect::new(0.0, 0.0, w, h);
                let mut dl: DisplayList = DisplayList::default();
                dl.reset(Size::new(w, h), 2.0);
                let _: EuvChartRenderResult =
                    EuvChartState::render_to_display_list(&test_opt, &st, bounds, tokens, &mut dl);
                let mut clips: Vec<Rect> = vec![bounds];
                for cmd in dl.get_commands().iter() {
                    match cmd {
                        DrawCommand::PushClip(r) => {
                            let cur: Rect = clips.last().copied().unwrap_or(bounds);
                            clips.push(cur.intersect(*r).unwrap_or_default());
                        }
                        DrawCommand::PopClip => {
                            if clips.len() > 1 {
                                let _: Option<Rect> = clips.pop();
                            }
                        }
                        DrawCommand::TextRun {
                            rect, text, style, ..
                        } => {
                            let clip: Rect = clips.last().copied().unwrap_or(bounds);
                            assert!(
                                rect.get_y() >= clip.get_y() + 0.5
                                    && rect.get_y() >= bounds.get_y() + 1.0,
                                "{name}/{mode_lbl}/{sz_lbl}: TextRun {text:?} clipped at top: rect={rect:?} clip={clip:?}"
                            );
                            assert!(
                                rect.get_height() + 0.5 >= style.get_font_size() * 1.15,
                                "{name}/{mode_lbl}/{sz_lbl}: TextRun {text:?} rect height too tight for font {}: rect={rect:?}",
                                style.get_font_size()
                            );
                        }
                        DrawCommand::Circle { center, radius, .. } => {
                            let clip: Rect = clips.last().copied().unwrap_or(bounds);
                            assert!(
                                center.get_y() - radius >= clip.get_y() - 0.25
                                    && center.get_y() - radius >= bounds.get_y() + 0.5,
                                "{name}/{mode_lbl}/{sz_lbl}: Circle top {:.1} clipped above clip_y {:.1}",
                                center.get_y() - radius,
                                clip.get_y()
                            );
                        }
                        DrawCommand::FillRoundedRect { rect, .. } => {
                            let clip: Rect = clips.last().copied().unwrap_or(bounds);
                            if rect.get_height() < h * 0.8 {
                                assert!(
                                    rect.get_y() >= clip.get_y() - 0.25
                                        && rect.get_y() >= bounds.get_y() + 0.5,
                                    "{name}/{mode_lbl}/{sz_lbl}: FillRoundedRect top {:.1} clipped above clip_y {:.1}",
                                    rect.get_y(),
                                    clip.get_y()
                                );
                            }
                        }
                        DrawCommand::Triangle { p0, p1, p2, .. } => {
                            let clip: Rect = clips.last().copied().unwrap_or(bounds);
                            let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y());
                            assert!(
                                min_y >= clip.get_y() - 0.25 && min_y >= bounds.get_y() + 0.5,
                                "{name}/{mode_lbl}/{sz_lbl}: Triangle min_y {min_y:.1} clipped above clip_y {:.1}",
                                clip.get_y()
                            );
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    for (vw, vh) in [(390u32, 844u32), (1440u32, 900u32)] {
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(vw, vh).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let opt_clone: EuvChartOption = families[0].1.clone().toolbox(EuvChartToolbox::default());
        let _: NodeId = app.mount(move || {
            let chart_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(280.0))
            };
            EuvEChart::new(opt_clone, tokens).style(chart_st).mount()
        });
        let _: FrameStats = app.step_frame().unwrap();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut tb_count: usize = 0;
                for (idx, n) in tree.get_nodes().iter().enumerate() {
                    if !n.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let Some(a11y) = n.a11y_props_ref()
                        && matches!(
                            a11y.get_label().as_str(),
                            "Restore" | "Magic Type" | "Data View" | "Fullscreen"
                        )
                    {
                        let b: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                        assert!(
                            b.get_y() >= SPACE_SM
                                && b.get_width() >= 28.0
                                && b.get_height() >= 28.0
                                && b.right() <= (vw as f32) - SPACE_SM,
                            "toolbox button {} clipped at {vw}x{vh}: {b:?}",
                            a11y.get_label()
                        );
                        tb_count += 1;
                    }
                }
                assert_eq!(
                    tb_count, 4,
                    "all 4 toolbox buttons must render unclipped at {vw}x{vh}"
                );
            },
            (),
        );
    }
}

fn assert_display_list_unclipped(display_list: &DisplayList, bounds: Rect, min_content_y: f32) {
    let mut clip_stack: Vec<Rect> = Vec::new();
    for cmd in display_list.get_commands().iter() {
        match cmd {
            DrawCommand::PushClip(rect) => {
                let effective: Rect = if let Some(prev) = clip_stack.last().copied() {
                    prev.intersect(*rect).unwrap_or_default()
                } else {
                    *rect
                };
                clip_stack.push(effective);
            }
            DrawCommand::PopClip => {
                let _: Option<Rect> = clip_stack.pop();
            }
            DrawCommand::Circle { center, radius, .. } => {
                assert!(
                    center.get_x() - *radius >= bounds.get_x() - 0.2
                        && center.get_x() + *radius <= bounds.right() + 0.2
                        && center.get_y() - *radius >= min_content_y - 0.2
                        && center.get_y() + *radius <= bounds.bottom() + 0.2,
                    "circle {center:?} r={radius} overflowed bounds {bounds:?} (min_y={min_content_y})"
                );
                if let Some(clip) = clip_stack.last().copied() {
                    assert!(
                        center.get_x() - *radius >= clip.get_x() - 0.2
                            && center.get_x() + *radius <= clip.right() + 0.2
                            && center.get_y() - *radius >= clip.get_y() - 0.2
                            && center.get_y() + *radius <= clip.bottom() + 0.2,
                        "circle {center:?} r={radius} truncated by active clip {clip:?}"
                    );
                }
            }
            DrawCommand::FillRoundedRect {
                rect,
                radius,
                border,
                ..
            } if (rect.get_width() - rect.get_height()).abs() < 0.1
                && radius.get_top_left() >= rect.get_width() * 0.45 =>
            {
                let pad: f32 = border.get_width() * 0.5;
                assert!(
                    rect.get_x() - pad >= bounds.get_x() - 0.5
                        && rect.right() + pad <= bounds.right() + 0.5
                        && rect.get_y() - pad >= min_content_y - 0.5
                        && rect.bottom() + pad <= bounds.bottom() + 0.5,
                    "exact circle rect {rect:?} overflowed bounds {bounds:?} (min_y={min_content_y})"
                );
                if let Some(clip) = clip_stack.last().copied() {
                    assert!(
                        rect.get_x() - pad >= clip.get_x() - 0.5
                            && rect.right() + pad <= clip.right() + 0.5
                            && rect.get_y() - pad >= clip.get_y() - 0.5
                            && rect.bottom() + pad <= clip.bottom() + 0.5,
                        "exact circle rect {rect:?} truncated by active clip {clip:?}"
                    );
                }
            }
            DrawCommand::TextRun { rect, text, .. } => {
                assert!(
                    rect.get_x() >= bounds.get_x() - 0.2
                        && rect.right() <= bounds.right() + 0.2
                        && rect.get_y() >= bounds.get_y() - 0.2
                        && rect.bottom() <= bounds.bottom() + 0.2,
                    "text '{text}' {rect:?} overflowed bounds {bounds:?}"
                );
                if let Some(clip) = clip_stack.last().copied() {
                    assert!(
                        rect.get_x() >= clip.get_x() - 0.2
                            && rect.right() <= clip.right() + 0.2
                            && rect.get_y() >= clip.get_y() - 0.2
                            && rect.bottom() <= clip.bottom() + 0.2,
                        "text '{text}' {rect:?} truncated by active clip {clip:?}"
                    );
                }
            }
            DrawCommand::Line { from, to, .. } => {
                if let Some(clip) = clip_stack.last().copied() {
                    assert!(
                        from.get_y() >= clip.get_y() - 0.5
                            && to.get_y() >= clip.get_y() - 0.5
                            && from.get_y() <= clip.bottom() + 0.5
                            && to.get_y() <= clip.bottom() + 0.5,
                        "line ({from:?} -> {to:?}) vertically truncated by clip {clip:?}"
                    );
                }
            }
            _ => {}
        }
    }
    assert!(clip_stack.is_empty());
}

#[test]
fn top_peak_cartesian_nodes_circles_ripples_labels_and_mark_badges_never_clip() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let viewports: [Rect; 2] = [
        Rect::new(0.0, 0.0, 360.0, 250.0),
        Rect::new(0.0, 0.0, 720.0, 360.0),
    ];
    let cats: Vec<String> = vec![
        "Mon".to_string(),
        "Tue".to_string(),
        "Wed".to_string(),
        "Thu".to_string(),
    ];
    let line_peak_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(cats.clone()))
        .y_axis(EuvChartAxis::default().min(0.0).max(300.0))
        .add_series(EuvChartSeries::new(
            "Traffic",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![120.0, 300.0, 210.0, 300.0])
                    .smooth(true)
                    .symbol(EuvChartSymbol::Circle, 7.0)
                    .show_labels(true)
                    .mark_point(EuvChartMarkPoint::new(EuvChartMarkPointKind::Max, "Peak"))
                    .mark_line(EuvChartMarkLine::new(EuvChartMarkLineKind::Max, "Cap")),
            ),
        ));
    for bounds in viewports.into_iter() {
        let state: EuvChartState = EuvChartState::from_option(&line_peak_opt);
        let mut dl: DisplayList = DisplayList::default();
        let res: EuvChartRenderResult =
            EuvChartState::render_to_display_list(&line_peak_opt, &state, bounds, tokens, &mut dl);
        let legend_bot: f32 = res
            .get_legend_hits()
            .iter()
            .map(|lh: &EuvChartLegendHit| lh.get_rect().bottom())
            .fold(bounds.get_y(), f32::max);
        assert_display_list_unclipped(&dl, bounds, legend_bot);
        let mut peak_lbl_rect: Option<Rect> = None;
        let mut peak_pill_rect: Option<Rect> = None;
        let mut pin_head_top: Option<f32> = None;
        for cmd in dl.get_commands().iter() {
            match cmd {
                DrawCommand::TextRun { rect, text, .. } => {
                    if text == "300" && rect.get_x() >= res.get_plot_rect().get_x() - 1.0 {
                        peak_lbl_rect = Some(*rect);
                    }
                    if text == "Peak 300" {
                        peak_pill_rect = Some(*rect);
                    }
                }
                DrawCommand::Circle { center, radius, .. }
                    if (*radius - 6.5).abs() < 0.2
                        && center.get_y() < res.get_plot_rect().get_y() - 4.0 =>
                {
                    pin_head_top = Some(center.get_y() - *radius);
                }
                _ => {}
            }
        }
        let lbl_r: Rect = peak_lbl_rect.expect("peak line node label above plot top");
        assert!(lbl_r.bottom() <= res.get_plot_rect().get_y() - 7.5);
        let pill_r: Rect = peak_pill_rect.expect("peak mark point pill");
        let pin_top: f32 = pin_head_top.expect("peak mark point circular pin head");
        assert!(pill_r.bottom() <= pin_top + 2.5);
    }
    let vbar_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(cats.clone()))
        .y_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .add_series(EuvChartSeries::new(
            "Load",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![64.0, 100.0, 82.0, 95.0]).show_labels(true),
            ),
        ));
    let hbar_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .y_axis(EuvChartAxis::category(vec![
            "Metal".to_string(),
            "Vulkan".to_string(),
            "DX12".to_string(),
        ]))
        .add_series(EuvChartSeries::new(
            "Score",
            EuvChartSeriesData::Bar(
                EuvChartBarSeries::from_values(vec![94.0, 88.0, 100.0]).show_labels(true),
            ),
        ));
    let scatter_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .y_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .add_series(EuvChartSeries::new(
            "Bursts",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(15.0, 94.0)
                        .size(10.0)
                        .label("Burst A"),
                    EuvChartScatterPoint::new(82.0, 88.0)
                        .size(10.0)
                        .label("Burst D"),
                    EuvChartScatterPoint::new(52.0, 100.0)
                        .size(9.0)
                        .label("Apex"),
                ])
                .show_labels(true),
            ),
        ));
    let box_pic_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(vec![
            "C1".to_string(),
            "C2".to_string(),
            "C3".to_string(),
        ]))
        .y_axis(EuvChartAxis::default().min(0.0).max(100.0))
        .add_series(EuvChartSeries::new(
            "Latency",
            EuvChartSeriesData::Boxplot(EuvChartBoxplotSeries::new(vec![
                EuvChartBoxplotItem::new(15.0, 30.0, 48.0, 72.0, 88.0).outliers(vec![100.0, 0.0]),
                EuvChartBoxplotItem::new(20.0, 36.0, 52.0, 78.0, 100.0),
                EuvChartBoxplotItem::new(10.0, 25.0, 40.0, 65.0, 82.0),
            ])),
        ))
        .add_series(EuvChartSeries::new(
            "Repeat",
            EuvChartSeriesData::PictorialBar(EuvChartPictorialBarSeries::new(
                vec![68.0, 100.0, 92.0],
                EuvChartSymbol::Circle,
            )),
        ));
    for opt in [&vbar_opt, &hbar_opt, &scatter_opt, &box_pic_opt] {
        for bounds in viewports.into_iter() {
            let state: EuvChartState = EuvChartState::from_option(opt);
            let mut dl: DisplayList = DisplayList::default();
            let res: EuvChartRenderResult =
                EuvChartState::render_to_display_list(opt, &state, bounds, tokens, &mut dl);
            let legend_bot: f32 = res
                .get_legend_hits()
                .iter()
                .map(|lh: &EuvChartLegendHit| lh.get_rect().bottom())
                .fold(bounds.get_y(), f32::max);
            assert_display_list_unclipped(&dl, bounds, legend_bot);
        }
    }
    let mut dl_vbar: DisplayList = DisplayList::default();
    let res_vbar: EuvChartRenderResult = EuvChartState::render_to_display_list(
        &vbar_opt,
        &EuvChartState::from_option(&vbar_opt),
        viewports[0],
        tokens,
        &mut dl_vbar,
    );
    let top_bar_label_above_plot: bool = dl_vbar.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(
            cmd,
            DrawCommand::TextRun { rect, text, .. }
                if text == "100" && rect.get_y() < res_vbar.get_plot_rect().get_y() - 4.0
        )
    });
    assert!(top_bar_label_above_plot);
    let scroll_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(
            (1..=10usize).map(|idx: usize| format!("N{idx}")).collect(),
        ))
        .y_axis(EuvChartAxis::default().min(0.0).max(200.0))
        .add_series(EuvChartSeries::new(
            "PeakScroll",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![
                    120.0, 200.0, 180.0, 200.0, 160.0, 200.0, 190.0, 200.0, 175.0, 200.0,
                ])
                .symbol(EuvChartSymbol::Circle, 7.0)
                .show_labels(true),
            ),
        ));
    let full_b: Rect = Rect::new(0.0, 0.0, 820.0, 280.0);
    let vis_vp: Rect = Rect::new(180.0, 0.0, 360.0, 280.0);
    let mut dl_scroll: DisplayList = DisplayList::default();
    let res_scroll: EuvChartRenderResult = render_echart_in_viewport(
        &scroll_opt,
        &EuvChartState::from_option(&scroll_opt),
        full_b,
        vis_vp,
        tokens,
        &mut dl_scroll,
    );
    let mut active_clips: Vec<Rect> = Vec::new();
    let mut vis_peak_circles: usize = 0;
    for cmd in dl_scroll.get_commands().iter() {
        match cmd {
            DrawCommand::PushClip(r) => active_clips.push(*r),
            DrawCommand::PopClip => {
                let _: Option<Rect> = active_clips.pop();
            }
            DrawCommand::Circle { center, radius, .. } => {
                if let Some(clip) = active_clips.last().copied()
                    && center.get_x() >= clip.get_x() + *radius
                    && center.get_x() <= clip.right() - *radius
                {
                    assert!(center.get_y() - *radius >= clip.get_y() - 0.2);
                    if (center.get_y() - res_scroll.get_plot_rect().get_y()).abs() < 1.0 {
                        vis_peak_circles += 1;
                    }
                }
            }
            _ => {}
        }
    }
    assert!(vis_peak_circles >= 1);
}

#[test]
fn radial_and_topology_top_nodes_circles_and_labels_stay_in_bounds() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let viewports: [Rect; 2] = [
        Rect::new(0.0, 0.0, 360.0, 240.0),
        Rect::new(0.0, 0.0, 680.0, 360.0),
    ];
    let pie_top_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .add_series(EuvChartSeries::new(
            "Slices",
            EuvChartSeriesData::Pie(
                EuvChartPieSeries::new(vec![
                    EuvChartPieSlice::new("TopNorth", 10.0).selected(true),
                    EuvChartPieSlice::new("East", 35.0),
                    EuvChartPieSlice::new("South", 25.0),
                    EuvChartPieSlice::new("West", 30.0),
                ])
                .donut(0.38),
            ),
        ));
    let mut radar_cfg: EuvChartRadar = EuvChartRadar::new(vec![
        EuvChartRadarIndicator::new("FPS".to_string(), 0.0, 120.0),
        EuvChartRadarIndicator::new("RAM".to_string(), 0.0, 100.0),
        EuvChartRadarIndicator::new("Boot".to_string(), 0.0, 100.0),
        EuvChartRadarIndicator::new("Size".to_string(), 0.0, 100.0),
        EuvChartRadarIndicator::new("Power".to_string(), 0.0, 100.0),
    ]);
    radar_cfg.set_radius_ratio(0.85);
    let radar_top_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .radar(radar_cfg)
        .add_series(EuvChartSeries::new(
            "Bench",
            EuvChartSeriesData::Radar(EuvChartRadarSeries::new(vec![EuvChartRadarItem::new(
                "Maxed",
                vec![120.0, 100.0, 100.0, 100.0, 100.0],
            )])),
        ));
    let polar_top_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .polar(EuvChartPolar::new(
            EuvChartAxis::category(vec![
                "North".to_string(),
                "East".to_string(),
                "South".to_string(),
                "West".to_string(),
            ]),
            EuvChartAxis::default().min(0.0).max(100.0),
        ))
        .add_series(EuvChartSeries::new(
            "Pulse",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(0.0, 100.0).size(9.0),
                    EuvChartScatterPoint::new(90.0, 85.0).size(7.0),
                    EuvChartScatterPoint::new(180.0, 100.0).size(8.0),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Polar),
            ),
        ));
    let graph_circ_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .add_series(EuvChartSeries::new(
            "Ring",
            EuvChartSeriesData::Graph(
                EuvChartGraphSeries::new(
                    vec![
                        EuvChartGraphNode::new("n0", "Gateway", 20.0, 0),
                        EuvChartGraphNode::new("n1", "Auth", 16.0, 1),
                        EuvChartGraphNode::new("n2", "Store", 18.0, 2),
                        EuvChartGraphNode::new("n3", "Worker", 16.0, 1),
                    ],
                    vec![
                        EuvChartGraphEdge::new("n0", "n1"),
                        EuvChartGraphEdge::new("n1", "n2"),
                        EuvChartGraphEdge::new("n2", "n3"),
                    ],
                )
                .layout(EuvChartGraphLayout::Circular),
            ),
        ));
    let mut tb_tree: EuvChartTreeSeries = EuvChartTreeSeries::new(EuvChartHierarchyNode::branch(
        "RootCore",
        vec![
            EuvChartHierarchyNode::leaf("LeftLeaf", 1.0),
            EuvChartHierarchyNode::leaf("RightLeaf", 1.0),
        ],
    ))
    .layout(EuvChartTreeLayout::OrthogonalTopBottom);
    tb_tree.set_symbol_size(10.0);
    let tree_tb_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .add_series(EuvChartSeries::new(
            "TopBottomTree",
            EuvChartSeriesData::Tree(tb_tree),
        ));
    let mut rad_tree: EuvChartTreeSeries = EuvChartTreeSeries::new(EuvChartHierarchyNode::branch(
        "Center",
        vec![
            EuvChartHierarchyNode::leaf("N1", 1.0),
            EuvChartHierarchyNode::leaf("N2", 1.0),
            EuvChartHierarchyNode::leaf("N3", 1.0),
            EuvChartHierarchyNode::leaf("N4", 1.0),
        ],
    ))
    .layout(EuvChartTreeLayout::Radial);
    rad_tree.set_symbol_size(9.0);
    let tree_rad_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .add_series(EuvChartSeries::new(
            "RadialTree",
            EuvChartSeriesData::Tree(rad_tree),
        ));
    let mut top_single: EuvChartSingleAxis =
        EuvChartSingleAxis::new(EuvChartAxis::default().min(0.0).max(24.0));
    top_single.set_center_y_ratio(0.2);
    let single_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .single_axis(top_single)
        .add_series(EuvChartSeries::new(
            "Timeline",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(0.0, 10.0)
                        .size(12.0)
                        .label("Start"),
                    EuvChartScatterPoint::new(12.0, 20.0)
                        .size(14.0)
                        .label("Noon"),
                    EuvChartScatterPoint::new(24.0, 15.0)
                        .size(12.0)
                        .label("End"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::SingleAxis)
                .show_labels(true),
            ),
        ));
    let geo_top_opt: EuvChartOption = EuvChartOption::default()
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .geo(EuvChartGeo::default())
        .add_series(EuvChartSeries::new(
            "ArcticHub",
            EuvChartSeriesData::EffectScatter(
                EuvChartScatterSeries::new(vec![
                    EuvChartScatterPoint::new(18.0, 69.5)
                        .size(9.0)
                        .label("Tromso"),
                    EuvChartScatterPoint::new(-148.0, 68.0)
                        .size(8.0)
                        .label("NorthSlope"),
                ])
                .coordinate_system(EuvChartCoordinateSystem::Geo)
                .show_labels(true),
            ),
        ));
    for opt in [
        &pie_top_opt,
        &radar_top_opt,
        &polar_top_opt,
        &graph_circ_opt,
        &tree_tb_opt,
        &tree_rad_opt,
        &single_opt,
        &geo_top_opt,
    ] {
        for bounds in viewports.into_iter() {
            let state: EuvChartState = EuvChartState::from_option(opt);
            let mut dl: DisplayList = DisplayList::default();
            let res: EuvChartRenderResult =
                EuvChartState::render_to_display_list(opt, &state, bounds, tokens, &mut dl);
            let legend_bot: f32 = res
                .get_legend_hits()
                .iter()
                .map(|lh: &EuvChartLegendHit| lh.get_rect().bottom())
                .fold(bounds.get_y(), f32::max);
            assert_display_list_unclipped(&dl, bounds, legend_bot);
        }
    }
}

#[test]
fn echart_viewport_clip_and_narrow_card_containment_never_overflow() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Compact Card Metric"))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(vec![
            "M1".to_string(),
            "M2".to_string(),
            "M3".to_string(),
            "M4".to_string(),
            "M5".to_string(),
            "M6".to_string(),
            "M7".to_string(),
            "M8".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Tokens",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                12.0, 24.0, 18.0, 32.0, 41.0, 29.0, 38.0, 45.0,
            ])),
        ));
    let state: EuvChartState = EuvChartState::from_option(&opt);
    let bounds: Rect = Rect::new(0.0, 0.0, 480.0, 192.0);
    let visible: Rect = Rect::new(0.0, 0.0, 240.0, 192.0);
    let mut dl: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult =
        render_echart_in_viewport(&opt, &state, bounds, visible, tokens, &mut dl);
    let cmds: &[DrawCommand] = dl.get_commands().as_slice();
    assert!(matches!(cmds.first(), Some(DrawCommand::PushClip(r)) if *r == visible));
    assert!(matches!(cmds.last(), Some(DrawCommand::PopClip)));
    let push_cnt: usize = cmds
        .iter()
        .filter(|c: &&DrawCommand| matches!(c, DrawCommand::PushClip(_)))
        .count();
    let pop_cnt: usize = cmds
        .iter()
        .filter(|c: &&DrawCommand| matches!(c, DrawCommand::PopClip))
        .count();
    assert_eq!(push_cnt, pop_cnt);
    let card_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chart_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let card_capture: Rc<Cell<NodeId>> = Rc::clone(&card_ref);
    let chart_capture: Rc<Cell<NodeId>> = Rc::clone(&chart_ref);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(360, 480).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).unwrap();
    let _: NodeId = app.mount(move || {
        let chart_node: NodeId = EuvEChart::new(opt, tokens)
            .style(style! { Height::Size(Length::Number(192.0)) })
            .mount();
        chart_capture.set(chart_node);
        let card_style: Style = style! {
            Width::Size(Length::Number(240.0))
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Hidden)
        };
        let card_node: NodeId = view! {
            column {
                style: card_style
                { chart_node }
            }
        };
        card_capture.set(card_node);
        card_node
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (card_b, chart_b): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let cb: Rect = tree
                .get_node(card_ref.get())
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let chb: Rect = tree
                .get_node(chart_ref.get())
                .unwrap()
                .get_layout_box()
                .get_bounds();
            (cb, chb)
        },
        (Rect::default(), Rect::default()),
    );
    assert!(chart_b.get_width() <= card_b.get_width() + 0.5);
    assert!(chart_b.right() <= card_b.right() + 0.5);
    assert!(chart_b.get_height() <= 245.0);
}

#[test]
fn echart_non_fullscreen_2d_scroll_lazy_slider_all_series_and_inline_zoom() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let dense_cats: Vec<String> = (1..=24_usize)
        .map(|idx: usize| format!("Month_{idx:02}"))
        .collect();
    let dense_vals: Vec<f32> = (1..=24_usize)
        .map(|idx: usize| (idx as f32) * 15.0)
        .collect();
    let slider_dense_opt: EuvChartOption = EuvChartOption::default()
        .data_zoom(EuvChartDataZoom::default().range(0.0, 100.0))
        .x_axis(EuvChartAxis::category(dense_cats.clone()))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Revenue",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(dense_vals.clone())),
        ));
    let slider_min_sz: Size = EuvChartState::compute_min_content_size(&slider_dense_opt);
    assert!(
        slider_min_sz.get_width() > 600.0,
        "DataZoomKind::Slider must not blindly collapse dense chart min_w to 260.0, got {}",
        slider_min_sz.get_width()
    );
    let deep_tree: EuvChartHierarchyNode = EuvChartHierarchyNode::branch(
        "Root",
        (0..4_usize)
            .map(|b: usize| {
                EuvChartHierarchyNode::branch(
                    format!("Branch_{b}"),
                    (0..4_usize)
                        .map(|leaf: usize| {
                            EuvChartHierarchyNode::leaf(format!("Leaf_{b}_{leaf}"), 10.0)
                        })
                        .collect(),
                )
            })
            .collect(),
    );
    let tree_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "OrgTree",
        EuvChartSeriesData::Tree(EuvChartTreeSeries::new(deep_tree)),
    ));
    let tree_min_sz: Size = EuvChartState::compute_min_content_size(&tree_opt);
    assert!(
        tree_min_sz.get_width() > 450.0 && tree_min_sz.get_height() > 420.0,
        "dense Tree min_content_size must reflect depth and leaf count: {tree_min_sz:?}"
    );
    let funnel_opt: EuvChartOption = EuvChartOption::default().add_series(EuvChartSeries::new(
        "Conversion",
        EuvChartSeriesData::Funnel(EuvChartFunnelSeries::new(
            (0..12_usize)
                .map(|s: usize| EuvChartFunnelStage::new(format!("Stage_{s}"), 100.0 - s as f32))
                .collect(),
        )),
    ));
    let funnel_min_sz: Size = EuvChartState::compute_min_content_size(&funnel_opt);
    assert!(
        funnel_min_sz.get_height() > 400.0,
        "dense Funnel min_content_size must scale with stage count: {funnel_min_sz:?}"
    );
    let radar_opt: EuvChartOption = EuvChartOption::default()
        .radar(EuvChartRadar::new(
            (0..10_usize)
                .map(|i: usize| EuvChartRadarIndicator::new(format!("Metric_{i}"), 0.0, 100.0))
                .collect(),
        ))
        .add_series(EuvChartSeries::new(
            "Scores",
            EuvChartSeriesData::Radar(EuvChartRadarSeries::new(vec![EuvChartRadarItem::new(
                "System A",
                vec![80.0; 10],
            )])),
        ));
    let radar_min_sz: Size = EuvChartState::compute_min_content_size(&radar_opt);
    assert!(
        radar_min_sz.get_width() > 400.0 && radar_min_sz.get_height() > 340.0,
        "dense Radar min_content_size must scale with indicator count: {radar_min_sz:?}"
    );
    let mut heat_cells: Vec<EuvChartHeatmapCell> = Vec::new();
    for x in 0..14_usize {
        for y in 0..12_usize {
            heat_cells.push(EuvChartHeatmapCell::new(x, y, ((x + y) * 7) as f32));
        }
    }
    let lazy_shell: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Lazy Heatmap"))
        .toolbox(EuvChartToolbox::default());
    let lazy_loader: EuvChartOptionLoader = Rc::new(move || {
        EuvChartOption::default()
            .title(EuvChartTitle::new("Lazy Heatmap"))
            .toolbox(EuvChartToolbox::default())
            .x_axis(EuvChartAxis::category(
                (0..14_usize).map(|x: usize| format!("X{x}")).collect(),
            ))
            .y_axis(EuvChartAxis::category(
                (0..12_usize).map(|y: usize| format!("Y{y}")).collect(),
            ))
            .visual_map(EuvChartVisualMap::continuous(0.0, 180.0))
            .add_series(EuvChartSeries::new(
                "Density",
                EuvChartSeriesData::Heatmap(EuvChartHeatmapSeries::new(heat_cells.clone())),
            ))
    });
    let compact_pie_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Zoomable Pie"))
        .toolbox(EuvChartToolbox::default())
        .add_series(EuvChartSeries::new(
            "Share",
            EuvChartSeriesData::Pie(EuvChartPieSeries::new(vec![
                EuvChartPieSlice::new("Alpha", 40.0),
                EuvChartPieSlice::new("Beta", 35.0),
                EuvChartPieSlice::new("Gamma", 25.0),
            ])),
        ));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 760).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let lazy_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pie_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let lazy_c: Rc<Cell<NodeId>> = Rc::clone(&lazy_slot);
    let pie_c: Rc<Cell<NodeId>> = Rc::clone(&pie_slot);
    let _: NodeId = app.mount(move || {
        let lazy_node: NodeId = EuvEChart::new(lazy_shell, tokens)
            .option_loader(lazy_loader)
            .style(style! {
                Width::Size(Length::Number(360.0))
                Height::Size(Length::Number(240.0))
            })
            .mount();
        let pie_node: NodeId = EuvEChart::new(compact_pie_opt, tokens)
            .style(style! {
                Width::Size(Length::Number(360.0))
                Height::Size(Length::Number(240.0))
            })
            .mount();
        lazy_c.set(lazy_node);
        pie_c.set(pie_node);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(380.0))
            Height::Size(Length::Number(740.0))
            Space::Gap(Length::Number(12.0))
            Space::Padding(Edges::all(8.0))
        };
        view! {
            scroll {
                style: root_st
                { lazy_node }
                { pie_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame 1");
    let _: FrameStats = app.step_frame().expect("frame 2 after lazy resize");
    let find_first_scroll: fn(&App, NodeId) -> (NodeId, f32, f32, Point) =
        |host: &App, root_id: NodeId| -> (NodeId, f32, f32, Point) {
            host.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut stack: Vec<NodeId> = vec![root_id];
                    while let Some(nid) = stack.pop() {
                        if let Some(node) = tree.get_node(nid) {
                            if !node.get_alive() || matches!(node.get_kind(), NodeKind::Portal) {
                                continue;
                            }
                            if matches!(node.get_kind(), NodeKind::ScrollView) {
                                let lb: LayoutBox = node.get_layout_box();
                                let mx: f32 = (lb.get_content_size().get_width()
                                    - lb.get_content_bounds().get_width())
                                .max(0.0);
                                let my: f32 = (lb.get_content_size().get_height()
                                    - lb.get_content_bounds().get_height())
                                .max(0.0);
                                let sb: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                                return (
                                    nid,
                                    mx,
                                    my,
                                    Point::new(
                                        sb.get_x() + sb.get_width() * 0.5,
                                        sb.get_y() + sb.get_height() * 0.5,
                                    ),
                                );
                            }
                            for ch in tree.children_iter(nid).rev() {
                                stack.push(ch);
                            }
                        }
                    }
                    (NodeId::default(), 0.0, 0.0, Point::default())
                },
                (NodeId::default(), 0.0, 0.0, Point::default()),
            )
        };
    let (lazy_sv, lazy_mx, lazy_my, lazy_pt): (NodeId, f32, f32, Point) =
        find_first_scroll(&app, lazy_slot.get());
    assert!(
        lazy_mx > 100.0 && lazy_my > 100.0,
        "lazy option_loader must update chart_canvas min_width/min_height for 2D scroll: mx={lazy_mx}, my={lazy_my}"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(lazy_pt.get_x(), lazy_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(70.0, 70.0)));
    let _: FrameStats = app.step_frame().expect("lazy scroll");
    let lazy_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(lazy_sv)
                .expect("sv")
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(
        lazy_off.get_x() > 25.0 && lazy_off.get_y() > 25.0,
        "lazy EuvEChart wheel scroll must move both X and Y: {lazy_off:?}"
    );
    let pie_zoom_in: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![pie_slot.get()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive() || matches!(node.get_kind(), NodeKind::Portal) {
                            continue;
                        }
                        if node
                            .a11y_props_ref()
                            .is_some_and(|p: &A11yProps| p.get_label() == "Zoom In")
                            && let Some(b) = tree.node_screen_bounds(nid)
                        {
                            return Some(Point::new(
                                b.get_x() + b.get_width() * 0.5,
                                b.get_y() + b.get_height() * 0.5,
                            ));
                        }
                        for ch in tree.children_iter(nid) {
                            stack.push(ch);
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("inline EuvEChart must expose Zoom In button");
    click_chart_point(&mut app, pie_zoom_in);
    click_chart_point(&mut app, pie_zoom_in);
    let (pie_sv, pie_mx, pie_my, pie_pt): (NodeId, f32, f32, Point) =
        find_first_scroll(&app, pie_slot.get());
    assert!(
        pie_mx > 80.0 && pie_my > 60.0,
        "inline zoomed EuvEChart must scroll in 2D: mx={pie_mx}, my={pie_my}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(pie_pt.get_x(), pie_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(50.0, 50.0)));
    let _: FrameStats = app.step_frame().expect("pie zoomed scroll");
    let pie_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pie_sv)
                .expect("sv")
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(
        pie_off.get_x() > 20.0 && pie_off.get_y() > 20.0,
        "inline zoomed EuvEChart must move both X and Y on wheel scroll: {pie_off:?}"
    );
    ReactiveRuntime::reset();
}

#[test]
fn shadcn_chart_and_data_table_non_fullscreen_2d_scroll() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let points: Vec<EuvChartPoint> = (1..=24_usize)
        .map(|idx: usize| EuvChartPoint::new(format!("Item_{idx:02}"), (idx as f32) * 12.0))
        .collect();
    let dt_headers: Vec<String> = (1..=8_usize)
        .map(|col: usize| format!("Column_{col:02}"))
        .collect();
    let dt_rows: Vec<Vec<String>> = (1..=24_usize)
        .map(|row: usize| {
            (1..=8_usize)
                .map(|col: usize| format!("DataRow_{row:02}_Col_{col:02}"))
                .collect()
        })
        .collect();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let chart_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dt_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chart_c: Rc<Cell<NodeId>> = Rc::clone(&chart_slot);
    let dt_c: Rc<Cell<NodeId>> = Rc::clone(&dt_slot);
    let _: NodeId = app.mount(move || {
        let ch: NodeId = EuvChart::new(
            "Dense Bar Metrics".to_string(),
            EuvChartKind::Bar,
            points,
            tokens,
        )
        .mount();
        let dt: NodeId = EuvDataTable::new(dt_headers, dt_rows, tokens).mount();
        chart_c.set(ch);
        dt_c.set(dt);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(380.0))
            Height::Size(Length::Number(800.0))
            Space::Gap(Length::Number(12.0))
            Space::Padding(Edges::all(8.0))
        };
        view! {
            scroll {
                style: root_st
                { ch }
                { dt }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame");
    let wid: WindowId = app.get_window_state().get_id();
    for (name, root_id) in [
        ("EuvChart", chart_slot.get()),
        ("EuvDataTable", dt_slot.get()),
    ] {
        let (sv_id, max_x, max_y, hit_pt): (NodeId, f32, f32, Point) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive() {
                            continue;
                        }
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            let lb: LayoutBox = node.get_layout_box();
                            let mx: f32 = (lb.get_content_size().get_width()
                                - lb.get_content_bounds().get_width())
                            .max(0.0);
                            let my: f32 = (lb.get_content_size().get_height()
                                - lb.get_content_bounds().get_height())
                            .max(0.0);
                            let sb: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                            return (
                                nid,
                                mx,
                                my,
                                Point::new(
                                    sb.get_x() + sb.get_width() * 0.5,
                                    sb.get_y() + sb.get_height() * 0.5,
                                ),
                            );
                        }
                        for ch in tree.children_iter(nid).rev() {
                            stack.push(ch);
                        }
                    }
                }
                (NodeId::default(), 0.0, 0.0, Point::default())
            },
            (NodeId::default(), 0.0, 0.0, Point::default()),
        );
        assert_ne!(sv_id, NodeId::default(), "{name} must mount a ScrollView");
        assert!(
            max_x > 40.0 && max_y > 30.0,
            "{name} must support non-fullscreen 2D scroll: mx={max_x}, my={max_y}"
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(hit_pt.get_x(), hit_pt.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(50.0, 50.0)));
        let _: FrameStats = app.step_frame().expect("scroll");
        let off: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(sv_id)
                    .expect("sv")
                    .get_layout_box()
                    .get_scroll_offset()
            },
            Point::default(),
        );
        assert!(
            off.get_x() > 15.0 && off.get_y() > 15.0,
            "{name} wheel scroll must move both X and Y: {off:?}"
        );
    }
    ReactiveRuntime::reset();
}

#[test]
fn compute_chart_min_content_size_covers_all_series_layouts_and_overlays() {
    let empty_sankey_opt: EuvChartOption =
        EuvChartOption::default().add_series(EuvChartSeries::new(
            "EmptySankey",
            EuvChartSeriesData::Sankey(EuvChartSankeySeries::new(Vec::new(), Vec::new())),
        ));
    let empty_sankey_sz: Size = EuvChartState::compute_min_content_size(&empty_sankey_opt);
    assert!(empty_sankey_sz.get_width() >= 380.0);
    let mut sk_n0: EuvChartSankeyNode = EuvChartSankeyNode::new("SrcA");
    sk_n0.set_depth(Some(0));
    let mut sk_n1: EuvChartSankeyNode = EuvChartSankeyNode::new("MidA");
    sk_n1.set_depth(Some(2));
    let mut sk_n2: EuvChartSankeyNode = EuvChartSankeyNode::new("MidB");
    sk_n2.set_depth(Some(2));
    let mut sk_n3: EuvChartSankeyNode = EuvChartSankeyNode::new("MidC");
    sk_n3.set_depth(Some(2));
    let depth_sankey_opt: EuvChartOption =
        EuvChartOption::default().add_series(EuvChartSeries::new(
            "DepthSankey",
            EuvChartSeriesData::Sankey(EuvChartSankeySeries::new(
                vec![sk_n0, sk_n1, sk_n2, sk_n3],
                Vec::new(),
            )),
        ));
    let depth_sankey_sz: Size = EuvChartState::compute_min_content_size(&depth_sankey_opt);
    assert!(depth_sankey_sz.get_height() >= 220.0);
    let scatter_pts: Vec<EuvChartScatterPoint> = (0..30_usize)
        .map(|i: usize| EuvChartScatterPoint::new(i as f32, (i * 2) as f32))
        .collect();
    let multi_cartesian_opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(
            (0..10_usize).map(|i: usize| format!("C{i}")).collect(),
        ))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "B1",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![1.0; 10])),
        ))
        .add_series(EuvChartSeries::new(
            "B2",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![2.0; 10])),
        ))
        .add_series(EuvChartSeries::new(
            "B3",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![3.0; 10])),
        ))
        .add_series(EuvChartSeries::new(
            "B4",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![4.0; 10])),
        ))
        .add_series(EuvChartSeries::new(
            "Pic",
            EuvChartSeriesData::PictorialBar(EuvChartPictorialBarSeries::new(
                vec![5.0; 12],
                EuvChartSymbol::Diamond,
            )),
        ))
        .add_series(EuvChartSeries::new(
            "Cust",
            EuvChartSeriesData::Custom(EuvChartCustomSeries::new(
                vec![6.0; 14],
                |_: Rect, _: &EuvChartCustomDrawContext, _: &mut DisplayList| {},
            )),
        ))
        .add_series(EuvChartSeries::new(
            "Sc",
            EuvChartSeriesData::Scatter(EuvChartScatterSeries::new(scatter_pts)),
        ));
    let multi_cart_sz: Size = EuvChartState::compute_min_content_size(&multi_cartesian_opt);
    assert!(multi_cart_sz.get_width() > 900.0);
    assert!(multi_cart_sz.get_height() >= 340.0);
    let mut vert_cal: EuvChartCalendar = EuvChartCalendar::new(2026, 30);
    vert_cal.set_orient(EuvChartOrient::Vertical);
    let polar_cfg: EuvChartPolar = EuvChartPolar::new(
        EuvChartAxis::category((0..12_usize).map(|i: usize| format!("A{i}")).collect()),
        EuvChartAxis::default(),
    );
    let tree_root: EuvChartHierarchyNode = EuvChartHierarchyNode::branch(
        "Root",
        vec![
            EuvChartHierarchyNode::leaf("L1", 10.0),
            EuvChartHierarchyNode::leaf("L2", 20.0),
            EuvChartHierarchyNode::leaf("L3", 30.0),
            EuvChartHierarchyNode::leaf("L4", 40.0),
        ],
    );
    let mut pie_series: EuvChartPieSeries = EuvChartPieSeries::new(
        (0..7_usize)
            .map(|i: usize| EuvChartPieSlice::new(format!("P{i}"), (i + 1) as f32))
            .collect(),
    );
    pie_series.set_show_labels(true);
    let mut gauge_series: EuvChartGaugeSeries = EuvChartGaugeSeries::new(72.0, 0.0, 100.0);
    gauge_series.set_split_number(12);
    let river_pts: Vec<EuvChartThemeRiverPoint> = vec![
        EuvChartThemeRiverPoint::new(1.0, 10.0, "Alpha".to_string()),
        EuvChartThemeRiverPoint::new(1.0, 12.0, "Beta".to_string()),
        EuvChartThemeRiverPoint::new(2.0, 15.0, "Alpha".to_string()),
        EuvChartThemeRiverPoint::new(3.0, 18.0, "Gamma".to_string()),
        EuvChartThemeRiverPoint::new(4.0, 20.0, "Delta".to_string()),
        EuvChartThemeRiverPoint::new(5.0, 22.0, "Alpha".to_string()),
    ];
    let arcs: Vec<EuvChartFlowArc> = (0..10_usize)
        .map(|i: usize| {
            EuvChartFlowArc::new(
                format!("F{i}"),
                format!("T{i}"),
                (i as f32, 0.0),
                ((i + 1) as f32, 10.0),
                5.0,
            )
        })
        .collect();
    let mut vm_vert: EuvChartVisualMap = EuvChartVisualMap::piecewise(vec![
        EuvChartVisualPiece::new(Some(0.0), Some(50.0), "Low", Color::hex(0x22C55E)),
        EuvChartVisualPiece::new(Some(50.0), Some(100.0), "High", Color::hex(0xEF4444)),
    ]);
    vm_vert.set_orient(EuvChartOrient::Vertical);
    let rich_opt: EuvChartOption = EuvChartOption::default()
        .calendar(vert_cal)
        .polar(polar_cfg)
        .legend(EuvChartLegend::at(EuvChartPosition::Right).items(vec![
            "One".to_string(),
            "Two".to_string(),
            "Three".to_string(),
        ]))
        .visual_map(vm_vert)
        .add_series(EuvChartSeries::new(
            "TreeTB",
            EuvChartSeriesData::Tree(
                EuvChartTreeSeries::new(tree_root).layout(EuvChartTreeLayout::OrthogonalTopBottom),
            ),
        ))
        .add_series(EuvChartSeries::new(
            "Pie",
            EuvChartSeriesData::Pie(pie_series),
        ))
        .add_series(EuvChartSeries::new(
            "Gauge",
            EuvChartSeriesData::Gauge(gauge_series),
        ))
        .add_series(EuvChartSeries::new(
            "River",
            EuvChartSeriesData::ThemeRiver(EuvChartThemeRiverSeries::new(river_pts)),
        ))
        .add_series(EuvChartSeries::new(
            "Arcs",
            EuvChartSeriesData::Lines(
                EuvChartLinesSeries::new(arcs)
                    .coordinate_system(EuvChartCoordinateSystem::Cartesian2d),
            ),
        ));
    let rich_sz: Size = EuvChartState::compute_min_content_size(&rich_opt);
    assert!(rich_sz.get_width() > 500.0);
    assert!(rich_sz.get_height() > 500.0);
}
