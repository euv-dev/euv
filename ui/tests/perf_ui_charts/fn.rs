use super::*;

fn build_sample_hover_line_option() -> EuvChartOption {
    EuvChartOption::default()
        .title(EuvChartTitle::new("Throughput Telemetry"))
        .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Cross))
        .toolbox(EuvChartToolbox::default())
        .x_axis(EuvChartAxis::category(vec![
            "Mon".to_string(),
            "Tue".to_string(),
            "Wed".to_string(),
            "Thu".to_string(),
            "Fri".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "Frames",
            EuvChartSeriesData::Line(
                EuvChartLineSeries::from_values(vec![120.0, 180.0, 240.0, 210.0, 260.0])
                    .smooth(true),
            ),
        ))
}

fn new_headless_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).unwrap()
}

#[test]
fn echart_hover_skips_data_view_and_layout_while_updating_tooltip_and_retained_static() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = new_headless_app(800, 600);
    let wid: WindowId = app.get_window_state().get_id();
    let option: EuvChartOption = build_sample_hover_line_option();
    let _: NodeId = app.mount(move || {
        let chart_style: Style = style! {
            Width::Size(Length::Number(720.0))
            Height::Size(Length::Number(360.0))
        };
        view! {
            EuvEChart {
                option: option.clone()
                tokens: tokens
                style: chart_style
            }
        }
    });
    let initial_stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(initial_stats.get_frame_hash(), 0);
    let (canvas_id, canvas_rect, is_retained_static): (NodeId, Rect, bool) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive()
                        && let NodeKind::Canvas(caching) = node.get_kind()
                        && node.get_layout_box().get_bounds().get_height() >= 240.0
                    {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        let bounds: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                        return (nid, bounds, *caching == CanvasCaching::RetainedStatic);
                    }
                }
                (NodeId::default(), Rect::default(), false)
            },
            (NodeId::default(), Rect::default(), false),
        );
    assert_ne!(canvas_id, NodeId::default());
    assert!(is_retained_static);
    assert!(canvas_rect.get_width() >= 300.0);
    assert!(canvas_rect.get_height() >= 240.0);
    let mut cache: PaintFragmentCache = PaintFragmentCache::default();
    let mut dl: DisplayList = DisplayList::default();
    let white: Color = Color::rgb(255, 255, 255);
    let (hits_first, hits_second): (u64, u64) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let vp: Size = Size::new(800.0, 600.0);
            PaintPass::build_retained(tree, vp, 1.0, white, false, &mut dl, &mut cache);
            let h1: u64 = cache.stats().0;
            PaintPass::build_retained(tree, vp, 1.0, white, false, &mut dl, &mut cache);
            let h2: u64 = cache.stats().0;
            (h1, h2)
        },
        (0, 0),
    );
    assert!(hits_second > hits_first);
    let base_hash: u64 = initial_stats.get_frame_hash();
    let dv_builds_before: u64 = EuvEChart::data_view_build_count();
    let paint_builds_before: u64 = EuvEChart::paint_build_count();
    let mut saw_hover_visual_change: bool = false;
    let mut saw_tooltip_text: bool = false;
    let sample_fracs: [f32; 6] = [0.22, 0.35, 0.50, 0.65, 0.78, 0.42];
    for frac in sample_fracs.into_iter() {
        let px: f32 = canvas_rect.get_x() + canvas_rect.get_width() * frac;
        let py: f32 = canvas_rect.get_y() + canvas_rect.get_height() * 0.45;
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(px, py)));
        let hover_stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(EuvEChart::data_view_build_count(), dv_builds_before);
        assert_eq!(hover_stats.get_layout_nodes(), 0);
        assert_eq!(EuvEChart::paint_build_count(), paint_builds_before);
        if hover_stats.get_frame_hash() != base_hash {
            saw_hover_visual_change = true;
        }
        let has_tooltip: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut probe_dl: DisplayList = DisplayList::default();
                PaintPass::build(tree, Size::new(800.0, 600.0), 1.0, white, &mut probe_dl);
                probe_dl.get_commands().iter().any(|cmd: &DrawCommand| {
                    matches!(cmd, DrawCommand::TextRun { text, .. } if text.contains("Frames"))
                })
            },
            false,
        );
        if has_tooltip {
            saw_tooltip_text = true;
        }
    }
    assert!(saw_hover_visual_change);
    assert!(saw_tooltip_text);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(795.0, 595.0),
    ));
    let leave_stats: FrameStats = app.step_frame().unwrap();
    assert_eq!(EuvEChart::data_view_build_count(), dv_builds_before);
    assert_eq!(leave_stats.get_layout_nodes(), 0);
    assert_eq!(EuvEChart::paint_build_count(), paint_builds_before);
}

#[test]
fn echart_lazy_option_loader_defers_offscreen_cards_until_visible() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = new_headless_app(800, 420);
    let loaded_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let scroll_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let loaded_mount: Rc<Cell<usize>> = Rc::clone(&loaded_count);
    let scroll_mount: Rc<Cell<NodeId>> = Rc::clone(&scroll_node_cell);
    let _: NodeId = app.mount(move || {
        let mut scroll_id: NodeId = NodeId::default();
        let scroll_style: Style = style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(420.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
            Layout::Overflow(Overflow::Scroll)
        };
        let root: NodeId = view! {
            scroll {
                node_ref: scroll_id
                style: scroll_style
            }
        };
        scroll_mount.set(scroll_id);
        let mut ctx: Context = Context::current();
        for card_idx in 0..6usize {
            let counter: Rc<Cell<usize>> = Rc::clone(&loaded_mount);
            let shell: EuvChartOption = EuvChartOption::default()
                .title(EuvChartTitle::new(format!("Lazy Card {card_idx}")))
                .toolbox(EuvChartToolbox::default().magic_type(false));
            let loader: Rc<dyn Fn() -> EuvChartOption> = Rc::new(move || {
                counter.set(counter.get().saturating_add(1));
                build_sample_hover_line_option()
            });
            let chart_style: Style = style! {
                Width::Size(Length::Number(760.0))
                Height::Size(Length::Number(340.0))
                Flex::Shrink(FlexFactor::None)
            };
            let card_node: NodeId = view! {
                EuvEChart {
                    option: shell
                    option_loader: loader
                    tokens: tokens
                    style: chart_style
                }
            };
            ctx.append(root, card_node);
        }
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let initial_loaded: usize = loaded_count.get();
    assert!(initial_loaded >= 1);
    assert!(initial_loaded < 6);
    let scroll_id: NodeId = scroll_node_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 1400.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert!(loaded_count.get() > initial_loaded);
}

fn read_desktop_fps_text(app_ref: &App) -> String {
    app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive()
                    && node
                        .a11y_props_ref()
                        .is_some_and(|a11y: &A11yProps| a11y.get_label() == "Live FPS")
                {
                    let pill_id: NodeId = NodeId::new(idx as u32, node.get_generation());
                    for child_id in tree.children_iter(pill_id) {
                        if let Some(child_node) = tree.get_node(child_id)
                            && let NodeKind::Text(label) = child_node.get_kind()
                            && label.contains("Hz")
                        {
                            return label.clone();
                        }
                    }
                }
            }
            String::new()
        },
        String::new(),
    )
}

#[test]
fn app_shell_fps_hud_skips_sub_integer_deltas_and_idle_updates_and_hides_closed_portals() {
    assert_eq!(resolve_shell_fps_bucket(60, 59.5, false), 60);
    assert_eq!(resolve_shell_fps_bucket(60, 60.4, false), 60);
    assert_eq!(resolve_shell_fps_bucket(60, 59.0, false), 59);
    assert_eq!(resolve_shell_fps_bucket(60, 61.0, false), 61);
    assert_eq!(resolve_shell_fps_bucket(60, 120.0, true), 0);
    assert_eq!(resolve_shell_fps_bucket(0, 59.8, true), 0);
    assert_eq!(resolve_shell_hz_bucket(60, 59.6), 60);
    assert_eq!(resolve_shell_hz_bucket(60, 60.4), 60);
    assert_eq!(resolve_shell_hz_bucket(60, 120.0), 120);

    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = new_headless_app(1280, 800);
    let _: NodeId = app.mount(move || {
        let sidebar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let sidebar: NodeId = view! {
            column {
                style: sidebar_style
                text { "Nav" }
            }
        };
        let content_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let content: NodeId = view! {
            column {
                style: content_style
                text { "Body" }
            }
        };
        EuvAppShell::new("BenchApp".to_string(), sidebar, content, tokens)
            .show_fps(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let ctx: Context = app.get_context().clone();
    let _: bool = ctx.get_is_idle().set_if_changed(false);
    let _: bool = ctx.get_display_refresh_rate().set_if_changed(60.0);
    let _: bool = ctx.get_live_fps().set_if_changed(60.0);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(read_desktop_fps_text(&app), "60 · 60Hz");
    let rev_active: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
    for jitter_fps in [59.5f32, 60.4, 59.2, 60.8, 59.9] {
        let _: bool = ctx.get_live_fps().set(jitter_fps);
    }
    for jitter_hz in [59.6f32, 60.4, 59.8] {
        let _: bool = ctx.get_display_refresh_rate().set(jitter_hz);
    }
    assert_eq!(
        app.get_scene().with_read(SceneTree::get_revision, 0),
        rev_active
    );
    assert_eq!(read_desktop_fps_text(&app), "60 · 60Hz");
    let _: bool = ctx.get_live_fps().set(58.0);
    assert!(app.get_scene().with_read(SceneTree::get_revision, 0) > rev_active);
    assert_eq!(read_desktop_fps_text(&app), "58 · 60Hz");
    let _: bool = ctx.get_is_idle().set(true);
    assert_eq!(read_desktop_fps_text(&app), "Idle · 60Hz");
    let rev_idle: u64 = app.get_scene().with_read(SceneTree::get_revision, 0);
    for idle_fps in [0.0f32, 59.9, 60.0, 60.1, 120.0, 0.0] {
        let _: bool = ctx.get_live_fps().set(idle_fps);
    }
    for idle_hz in [59.8f32, 60.2, 120.0, 60.0] {
        let _: bool = ctx.get_display_refresh_rate().set(idle_hz);
    }
    assert_eq!(
        app.get_scene().with_read(SceneTree::get_revision, 0),
        rev_idle
    );
    assert_eq!(read_desktop_fps_text(&app), "Idle · 60Hz");
    let (portal_count, all_hidden_portals_inert): (usize, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut total: usize = 0;
            let mut all_inert: bool = true;
            for node in tree.get_nodes().iter() {
                if node.get_alive() && matches!(node.get_kind(), NodeKind::Portal) {
                    total += 1;
                    let lay: LayoutStyle = node.style_ref().get_layout();
                    let paint: PaintStyle = node.style_ref().get_paint();
                    if lay.get_display() != Display::None
                        || paint.get_pointer_events() != PointerEvents::None
                    {
                        all_inert = false;
                    }
                }
            }
            (total, all_inert)
        },
        (0, false),
    );
    assert!(portal_count >= 2);
    assert!(all_hidden_portals_inert);
}
