use super::*;

#[test]
fn chrome_policy_iphone_duo_folded_right_signal_rail_docks_vertically_below_signal_icons() {
    let safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 80.0, 0.0, 0.0);
    let metrics: ShellViewportMetrics =
        ShellViewportMetrics::new(466.0, 678.0, safe, true, false, false, true);
    let layout: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&metrics);
    assert_eq!(layout.get_posture(), ChromePosture::SideSafeRailRight);
    assert_eq!(layout.get_dock_placement(), NavDockPlacement::RightSafeRail);
    assert_eq!(layout.get_dock_orientation(), NavDockOrientation::Vertical);
    assert!(layout.get_show_dock());
    assert!(layout.get_dock_left() >= 386.0);
    assert!(layout.get_dock_left() + layout.get_dock_width() <= 466.0);
    let dock_top: f32 = layout.get_dock_top().expect("vertical rail sets dock_top");
    assert!(dock_top >= CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_PORTRAIT);
    assert!(
        dock_top + layout.get_dock_height() <= 678.0 - CHROME_SIDE_RAIL_BOTTOM_CORNER_GAP + 0.5
    );
    assert!((layout.get_route_stage_insets().get_right() - 80.0).abs() < 0.01);
    assert!((layout.get_top_divider_right_inset() - 80.0).abs() < 0.01);
    assert!(layout.get_dock_hide_dx() > 0.0);
    assert_eq!(layout.get_dock_hide_dy(), 0.0);
}

#[test]
fn chrome_policy_iphone_duo_folded_rotated_180_left_signal_rail() {
    let safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 0.0, 0.0, 80.0);
    let metrics: ShellViewportMetrics =
        ShellViewportMetrics::new(466.0, 678.0, safe, true, false, false, true);
    let layout: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&metrics);
    assert_eq!(layout.get_posture(), ChromePosture::SideSafeRailLeft);
    assert_eq!(layout.get_dock_placement(), NavDockPlacement::LeftSafeRail);
    assert_eq!(layout.get_dock_orientation(), NavDockOrientation::Vertical);
    assert!(layout.get_dock_left() >= 0.0);
    assert!(layout.get_dock_left() + layout.get_dock_width() <= 80.0);
    let dock_top: f32 = layout.get_dock_top().expect("left rail sets dock_top");
    assert!(dock_top >= CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_PORTRAIT);
    assert!((layout.get_route_stage_insets().get_left() - 80.0).abs() < 0.01);
    assert!(layout.get_dock_hide_dx() < 0.0);
}

#[test]
fn chrome_policy_iphone_duo_landscape_top_and_bottom_signal_strips() {
    let top_safe: SafeAreaInsets = SafeAreaInsets::new(80.0, 0.0, 0.0, 0.0);
    let top_metrics: ShellViewportMetrics =
        ShellViewportMetrics::new(678.0, 466.0, top_safe, true, false, false, false);
    let top_layout: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&top_metrics);
    assert_eq!(top_layout.get_posture(), ChromePosture::TopSafeRail);
    assert_eq!(
        top_layout.get_dock_placement(),
        NavDockPlacement::TopSafeStrip
    );
    assert_eq!(
        top_layout.get_dock_orientation(),
        NavDockOrientation::Horizontal
    );
    assert!(top_layout.get_dock_left() >= CHROME_HORIZONTAL_SIGNAL_CLEARANCE);
    let dock_top: f32 = top_layout.get_dock_top().expect("top strip sets dock_top");
    assert!(dock_top + top_layout.get_dock_height() <= 80.0);
    let top_hidden_metrics: ShellViewportMetrics =
        ShellViewportMetrics::new(678.0, 466.0, top_safe, true, false, true, false);
    let top_hidden: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&top_hidden_metrics);
    assert!((top_hidden.get_route_stage_insets().get_top() - 80.0).abs() < 0.01);
    let bottom_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 0.0, 80.0, 0.0);
    let bottom_metrics: ShellViewportMetrics =
        ShellViewportMetrics::new(678.0, 466.0, bottom_safe, true, false, false, false);
    let bottom_layout: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&bottom_metrics);
    assert_eq!(bottom_layout.get_posture(), ChromePosture::BottomSafeRail);
    assert_eq!(
        bottom_layout.get_dock_placement(),
        NavDockPlacement::BottomSafeStrip
    );
    assert_eq!(
        bottom_layout.get_dock_orientation(),
        NavDockOrientation::Horizontal
    );
    assert!(bottom_layout.get_dock_left() >= CHROME_HORIZONTAL_SIGNAL_CLEARANCE);
    assert!((bottom_layout.get_route_stage_insets().get_bottom() - 80.0).abs() < 0.01);
}

#[test]
fn chrome_policy_unfolded_and_split_screen_postures() {
    let side_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 80.0, 0.0, 0.0);
    let unfolded_side: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(669.0, 951.0, side_safe, true, false, false, false),
    );
    assert_eq!(
        unfolded_side.get_posture(),
        ChromePosture::SideSafeRailRight
    );
    assert_eq!(
        unfolded_side.get_dock_orientation(),
        NavDockOrientation::Vertical
    );
    assert!(unfolded_side.get_dock_left() >= 589.0);
    let split_side: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(334.0, 951.0, side_safe, true, false, false, true),
    );
    assert_eq!(split_side.get_posture(), ChromePosture::SideSafeRailRight);
    assert_eq!(
        split_side.get_dock_orientation(),
        NavDockOrientation::Vertical
    );
    assert!(split_side.get_dock_left() >= 254.0);
    let top_bottom_safe: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    let unfolded_portrait: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(669.0, 951.0, top_bottom_safe, true, false, false, false),
    );
    assert_eq!(
        unfolded_portrait.get_posture(),
        ChromePosture::StandardMobile
    );
    assert_eq!(
        unfolded_portrait.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
    let split_clean: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(334.0, 951.0, top_bottom_safe, true, false, false, true),
    );
    assert_eq!(split_clean.get_posture(), ChromePosture::StandardMobile);
    assert_eq!(
        split_clean.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
}

#[test]
fn chrome_policy_preserves_standard_mobile_miniapp_quickapp_watch_and_desktop() {
    let iphone_safe: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    let iphone: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
        390.0,
        844.0,
        iphone_safe,
        true,
        false,
        false,
        true,
    ));
    assert_eq!(iphone.get_posture(), ChromePosture::StandardMobile);
    assert_eq!(
        iphone.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
    assert!(!iphone.get_dock_icon_only());
    let miniapp_safe: SafeAreaInsets = SafeAreaInsets::new(86.0, 0.0, 24.0, 0.0);
    let miniapp: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
        390.0,
        844.0,
        miniapp_safe,
        true,
        false,
        false,
        true,
    ));
    assert_eq!(miniapp.get_posture(), ChromePosture::StandardMobile);
    assert_eq!(
        miniapp.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
    let quickapp_safe: SafeAreaInsets = SafeAreaInsets::new(28.0, 0.0, 0.0, 0.0);
    let quickapp: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(360.0, 800.0, quickapp_safe, true, false, false, true),
    );
    assert_eq!(quickapp.get_posture(), ChromePosture::StandardMobile);
    assert_eq!(
        quickapp.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
    let watch_safe: SafeAreaInsets = SafeAreaInsets::new(33.0, 33.0, 33.0, 33.0);
    let watch: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
        227.0, 227.0, watch_safe, true, false, false, true,
    ));
    assert_eq!(watch.get_posture(), ChromePosture::WatchCompact);
    assert_eq!(
        watch.get_dock_placement(),
        NavDockPlacement::WatchBottomCompact
    );
    assert!(watch.get_dock_icon_only());
    assert!(watch.get_dock_left() >= 12.0);
    assert!(watch.get_dock_left() + watch.get_dock_width() <= 227.0 - 12.0);
    let desktop: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
        1440.0,
        900.0,
        SafeAreaInsets::default(),
        true,
        false,
        false,
        false,
    ));
    assert_eq!(desktop.get_posture(), ChromePosture::Desktop);
    assert_eq!(desktop.get_dock_placement(), NavDockPlacement::Hidden);
    assert!(!desktop.get_show_dock());
}

#[test]
fn fullscreen_safe_layout_protects_large_display_corners_and_preserves_desktop() {
    let desktop: FullscreenSafeLayout =
        resolve_fullscreen_safe_layout(Size::new(1440.0, 900.0), SafeAreaInsets::default());
    assert_eq!(desktop.get_corner_clearance(), 0.0);
    assert_eq!(
        desktop.get_header_padding(),
        Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD)
    );
    let duo: FullscreenSafeLayout = resolve_fullscreen_safe_layout(
        Size::new(466.0, 678.0),
        SafeAreaInsets::new(0.0, 80.0, 0.0, 0.0),
    );
    assert!(duo.get_corner_clearance() >= CHROME_FULLSCREEN_CORNER_H_MIN);
    assert!(duo.get_header_padding().get_top() >= CHROME_FULLSCREEN_CORNER_V_MIN + SPACE_SM);
    assert!(duo.get_header_padding().get_left() >= CHROME_FULLSCREEN_CORNER_H_MIN + SPACE_SM);
    assert!(duo.get_header_padding().get_right() >= 80.0 + SPACE_SM);
    assert!(duo.get_footer_padding().get_bottom() >= CHROME_FULLSCREEN_CORNER_V_MIN + SPACE_SM);
    let iphone: FullscreenSafeLayout = resolve_fullscreen_safe_layout(
        Size::new(393.0, 852.0),
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
    );
    assert!(iphone.get_header_padding().get_top() >= 59.0 + SPACE_SM);
    assert!(iphone.get_header_padding().get_left() >= CHROME_FULLSCREEN_CORNER_H_MIN + SPACE_SM);
    assert!(iphone.get_footer_padding().get_bottom() >= 34.0 + SPACE_SM);
    let watch: FullscreenSafeLayout = resolve_fullscreen_safe_layout(
        Size::new(227.0, 227.0),
        SafeAreaInsets::new(33.0, 33.0, 33.0, 33.0),
    );
    assert!(watch.get_corner_clearance() >= 18.0);
    assert!(watch.get_header_padding().get_top() >= 33.0);
}

#[test]
fn shell_and_router_outlet_clip_route_transitions_outside_safe_area_and_dock_nav_vertically() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let router: EuvRouter = EuvRouter::new("/home")
        .route("/home", "Home", |_: &EuvRouteMatch| {
            let page_st: Style = style! {
                Width(Length::Percent(100.0))
                Height(Length::Percent(100.0))
            };
            view! {
                column {
                    style: page_st
                    text { "Home Page" }
                }
            }
        })
        .route("/explore", "Explore", |_: &EuvRouteMatch| {
            let page_st: Style = style! {
                Width(Length::Percent(100.0))
                Height(Length::Percent(100.0))
            };
            view! {
                column {
                    style: page_st
                    text { "Explore Page" }
                }
            }
        });
    let route_sig: Signal<String> = router.get_current_path();
    let router_mount: EuvRouter = router.clone();
    let outlet_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nav_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outlet_writer: Rc<Cell<NodeId>> = Rc::clone(&outlet_slot);
    let nav_writer: Rc<Cell<NodeId>> = Rc::clone(&nav_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(466, 678).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut app: App = App::headless(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let sidebar: NodeId = view! {
            column {
                text { "Nav" }
            }
        };
        let outlet: NodeId = router_mount
            .outlet(|_: &EuvRouteMatch| {
                view! {
                    text { "Fallback" }
                }
            })
            .with_route_order(vec!["/home".to_string(), "/explore".to_string()])
            .mount();
        outlet_writer.set(outlet);
        let nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new("/home".to_string(), "Home".to_string()),
                EuvNavItem::new("/explore".to_string(), "Explore".to_string()),
                EuvNavItem::new("/chart".to_string(), "Chart".to_string()),
                EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
                EuvNavItem::new("/more".to_string(), "More".to_string()),
            ],
            route_sig,
            tokens,
        )
        .mount();
        nav_writer.set(nav);
        EuvAppShell::new("Euv".to_string(), sidebar, outlet, tokens)
            .bottom_nav(nav)
            .route_signal(Some(route_sig))
            .mount()
    });
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 80.0, 0.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    router.push("/explore");
    let _: FrameStats = app.step_frame().unwrap();
    let (outlet_bounds, outlet_overflow, nav_bounds): (Rect, Overflow, Rect) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let (ob, overflow_mode): (Rect, Overflow) = tree
                    .get_node(outlet_slot.get())
                    .map(|scene_node: &SceneNode| {
                        (
                            scene_node.get_layout_box().get_bounds(),
                            scene_node.style_ref().get_layout().get_overflow(),
                        )
                    })
                    .unwrap_or((Rect::default(), Overflow::Visible));
                let nb: Rect = tree
                    .get_node(nav_slot.get())
                    .map(|target_node: &SceneNode| target_node.get_layout_box().get_bounds())
                    .unwrap_or_default();
                (ob, overflow_mode, nb)
            },
            (Rect::default(), Overflow::Visible, Rect::default()),
        );
    assert_eq!(outlet_overflow, Overflow::Hidden);
    assert!(
        outlet_bounds.get_x() + outlet_bounds.get_width() <= 386.5,
        "route transition stage must stop before right 80dp safe rail, got {:?}",
        outlet_bounds
    );
    assert!(
        nav_bounds.get_x() >= 386.0 && nav_bounds.get_x() + nav_bounds.get_width() <= 466.5,
        "vertical nav rail must stay inside right safe rail, got {:?}",
        nav_bounds
    );
    assert!(
        nav_bounds.get_y() >= CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_PORTRAIT - 0.5,
        "vertical nav rail must stay below signal cluster, got {:?}",
        nav_bounds
    );
    assert!(
        nav_bounds.get_height() > nav_bounds.get_width(),
        "vertical nav rail must orient vertically, got {:?}",
        nav_bounds
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: bool = safe_sig.set(SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let portrait_nav_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(nav_slot.get())
                .map(|node_entry: &SceneNode| node_entry.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    assert!(
        portrait_nav_bounds.get_width() > portrait_nav_bounds.get_height(),
        "standard mobile portrait must keep horizontal bottom nav, got {:?}",
        portrait_nav_bounds
    );
}

#[test]
fn chrome_auto_hide_boundary_reverse_scroll_and_sidebar_active_viewport_zero_jitter() {
    reset_reactive_runtime();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_signal: Signal<String> = Signal::new("/item-28".to_string());
    let mut window_config: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window_config
        .set_size(390, 844)
        .set_render(RenderConfig::software());
    let mut app_config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_config.set_window(window_config);
    let mut app: App = App::headless(app_config).unwrap();
    let window_id: WindowId = app.get_window_state().get_id();
    let sidebar_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let probe_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tabs_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let action_row_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sidebar_writer: Rc<Cell<NodeId>> = Rc::clone(&sidebar_slot);
    let probe_writer: Rc<Cell<NodeId>> = Rc::clone(&probe_slot);
    let tabs_writer: Rc<Cell<NodeId>> = Rc::clone(&tabs_slot);
    let action_row_writer: Rc<Cell<NodeId>> = Rc::clone(&action_row_slot);
    let _: NodeId = app.mount(move || {
        let mut nav_items: Vec<EuvNavItem> = Vec::with_capacity(32);
        for item_index in 0..32usize {
            nav_items.push(EuvNavItem::new(
                format!("/item-{item_index}"),
                format!("Section Entry {item_index}"),
            ));
        }
        let sidebar_node: NodeId =
            EuvSidebarNav::new(nav_items.clone(), route_signal, tokens).mount();
        sidebar_writer.set(sidebar_node);
        let bottom_node: NodeId =
            EuvBottomNav::new(nav_items[0..5].to_vec(), route_signal, tokens).mount();
        let active_tab: Signal<usize> = Signal::new(0);
        let tabs_node: NodeId = EuvTabs::new(
            vec![
                "Overview".to_string(),
                "Metrics".to_string(),
                "Latency".to_string(),
                "Diagnostics".to_string(),
            ],
            active_tab,
            tokens,
        )
        .mount();
        tabs_writer.set(tabs_node);
        let button_alpha: NodeId = EuvButton::new("Deploy".to_string(), tokens).mount();
        let button_beta: NodeId = EuvButton::new("Rollback Service".to_string(), tokens).mount();
        let button_gamma: NodeId = EuvButton::new("Inspect".to_string(), tokens).mount();
        let action_row_node: NodeId = EuvActionRow::default()
            .child(button_alpha)
            .child(button_beta)
            .child(button_gamma)
            .mount();
        action_row_writer.set(action_row_node);
        let mut probe_node: NodeId = NodeId::default();
        let feed_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(2200.0))
            Gap(SPACE_MD)
        };
        let probe_style: Style = style! {
            Width(Length::Percent(100.0))
            Height(Length::Px(48.0))
        };
        let content_node: NodeId = view! {
            column {
                style: feed_style
                { tabs_node }
                { action_row_node }
                row {
                    node_ref: probe_node
                    style: probe_style
                    text { "ZeroJitterAnchor" }
                }
            }
        };
        probe_writer.set(probe_node);
        EuvAppShell::new("Studio".to_string(), sidebar_node, content_node, tokens)
            .route(route_signal)
            .bottom_nav(bottom_node)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (tab_rects, button_rects): (Vec<Rect>, Vec<Rect>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let tab_bounds: Vec<Rect> = tree
                .children_iter(tabs_slot.get())
                .filter_map(|child_id: NodeId| tree.node_screen_bounds(child_id))
                .collect();
            let action_bounds: Vec<Rect> = tree
                .children_iter(action_row_slot.get())
                .filter_map(|child_id: NodeId| tree.node_screen_bounds(child_id))
                .collect();
            (tab_bounds, action_bounds)
        },
        (Vec::new(), Vec::new()),
    );
    assert_eq!(tab_rects.len(), 4);
    for tab_rect in tab_rects.iter() {
        assert!((tab_rect.get_y() - tab_rects[0].get_y()).abs() <= 0.5);
        assert!((tab_rect.get_width() - tab_rects[0].get_width()).abs() <= 1.0);
    }
    assert_eq!(button_rects.len(), 3);
    for button_rect in button_rects.iter() {
        assert!((button_rect.get_y() - button_rects[0].get_y()).abs() <= 0.5);
        assert!((button_rect.get_width() - button_rects[0].get_width()).abs() <= 1.0);
    }
    let read_probe_layout_bounds: fn(&App, NodeId) -> Rect =
        |target_app: &App, probe_node: NodeId| -> Rect {
            target_app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(probe_node)
                        .map(|node_ref: &SceneNode| node_ref.get_layout_box().get_bounds())
                        .unwrap_or_default()
                },
                Rect::default(),
            )
        };
    let initial_probe_bounds: Rect = read_probe_layout_bounds(&app, probe_slot.get());
    app.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::touch(1, 195.0, 520.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::touch(1, 195.0, 340.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let hidden_probe_bounds: Rect = read_probe_layout_bounds(&app, probe_slot.get());
    assert!((hidden_probe_bounds.get_x() - initial_probe_bounds.get_x()).abs() <= 0.01);
    assert!((hidden_probe_bounds.get_y() - initial_probe_bounds.get_y()).abs() <= 0.01);
    assert!((hidden_probe_bounds.get_width() - initial_probe_bounds.get_width()).abs() <= 0.01);
    assert!((hidden_probe_bounds.get_height() - initial_probe_bounds.get_height()).abs() <= 0.01);
    for step_index in 0..14 {
        let next_y: f32 = 340.0 - ((step_index + 1) as f32) * 140.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            window_id,
            PointerEvent::touch(1, 195.0, next_y),
        ));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let read_main_scroll_y: fn(&App) -> f32 = |target_app: &App| -> f32 {
        target_app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut max_scroll_y: f32 = 0.0;
                for node_ref in tree.get_nodes().iter() {
                    if node_ref.get_alive() && matches!(node_ref.get_kind(), NodeKind::ScrollView) {
                        max_scroll_y =
                            max_scroll_y.max(node_ref.get_layout_box().get_scroll_offset().get_y());
                    }
                }
                max_scroll_y
            },
            0.0,
        )
    };
    let bottom_scroll_y: f32 = read_main_scroll_y(&app);
    assert!(bottom_scroll_y > 1200.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::touch(1, 195.0, -1500.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::touch(1, 195.0, -1720.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let reversed_from_bottom_y: f32 = read_main_scroll_y(&app);
    assert!(
        reversed_from_bottom_y > 900.0 && reversed_from_bottom_y <= bottom_scroll_y,
        "continuous touch reversal at bottom must scroll without lifting finger"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::touch(1, 195.0, -1560.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let resumed_up_y: f32 = read_main_scroll_y(&app);
    assert!(resumed_up_y < bottom_scroll_y - 40.0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::touch(1, 195.0, -1560.0),
    ));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let revealed_probe_bounds: Rect = read_probe_layout_bounds(&app, probe_slot.get());
    assert!((revealed_probe_bounds.get_y() - initial_probe_bounds.get_y()).abs() <= 0.01);
    app.queue_window_command(WindowCommand::SetSize(window_id, 1280, 640));
    app.dispatch_window_event(WindowEvent::Resized(window_id, 1280, 640, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let active_in_viewport: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rail_id: NodeId = tree
                .get_node(sidebar_slot.get())
                .and_then(SceneNode::parent_id)
                .unwrap_or_default();
            let rail_bounds: Rect = tree.node_screen_bounds(rail_id).unwrap_or_default();
            let mut item_bounds_opt: Option<Rect> = None;
            for (node_index, node_ref) in tree.get_nodes().iter().enumerate() {
                if node_ref.get_alive()
                    && matches!(node_ref.get_kind(), NodeKind::Text(label) if label == "Section Entry 28")
                {
                    let text_id: NodeId = NodeId::new(node_index as u32, node_ref.get_generation());
                    item_bounds_opt = tree.node_screen_bounds(text_id);
                    break;
                }
            }
            if let Some(item_bounds) = item_bounds_opt {
                item_bounds.get_y() >= rail_bounds.get_y() - 1.0
                    && item_bounds.bottom() <= rail_bounds.bottom() + 1.0
            } else {
                false
            }
        },
        false,
    );
    assert!(active_in_viewport);
    drop(sidebar_slot);
}

#[test]
fn markdown_hyperlinks_and_external_link_components_open_webview_sheet_and_system_browser() {
    reset_reactive_runtime();
    EuvOverlayStack::clear();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let sheet_open: Signal<bool> = Signal::new(false);
    let sheet_url: Signal<String> = Signal::new(String::new());
    let launched_urls: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let launched_for_ext: Rc<RefCell<Vec<String>>> = Rc::clone(&launched_urls);
    let mut window_config: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window_config
        .set_size(420, 820)
        .set_render(RenderConfig::software());
    let mut app_config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_config.set_window(window_config);
    let mut app: App = App::headless(app_config).unwrap();
    let window_id: WindowId = app.get_window_state().get_id();
    let sheet_open_md: Signal<bool> = sheet_open;
    let sheet_url_md: Signal<String> = sheet_url;
    let inline_target_url: String = format!("{}://{}/spec", "http", "127.0.0.1:8080");
    let drawer_target_url: String = format!("{}://{}/drawer", "http", "127.0.0.1:8080");
    let system_target_url: String = format!("{}://{}/system", "http", "127.0.0.1:8080");
    let inline_expected: String = inline_target_url.clone();
    let drawer_expected: String = drawer_target_url.clone();
    let system_expected: String = system_target_url.clone();
    let _: NodeId = app.mount(move || {
        let on_md_link: Box<dyn Fn(&str)> = Box::new(move |target_url: &str| {
            let _: bool = sheet_url_md.set(target_url.to_string());
            let _: bool = sheet_open_md.set(true);
        });
        let markdown_node: NodeId = EuvMarkdown::new(
            format!("Read [InlineSpec]({inline_target_url}) now."),
            tokens,
        )
        .on_link(on_md_link)
        .mount();
        let sheet_open_btn: Signal<bool> = sheet_open;
        let sheet_url_btn: Signal<String> = sheet_url;
        let drawer_link_node: NodeId = EuvButton::new("DrawerPreview".to_string(), tokens)
            .on_click(move |_: &UiEvent| {
                let _: bool = sheet_url_btn.set(drawer_target_url.clone());
                let _: bool = sheet_open_btn.set(true);
            })
            .mount();
        let browser_capture: Rc<RefCell<Vec<String>>> = Rc::clone(&launched_for_ext);
        let browser_link_node: NodeId = EuvExternalLink::new(
            "SystemLaunch".to_string(),
            system_target_url.clone(),
            tokens,
        )
        .on_open(move |opened_url: &str, _launched_ok: bool| {
            browser_capture.borrow_mut().push(opened_url.to_string());
        })
        .mount();
        let webview_sheet_node: NodeId =
            EuvWebViewSheet::new(sheet_open, sheet_url, "Preview".to_string(), tokens).mount();
        let page_style: Style = style! {
            Width(Length::Px(420.0))
            Height(Length::Px(820.0))
            Padding(Edges::all(16.0))
            Gap(12.0)
        };
        view! {
            column {
                style: page_style
                { markdown_node }
                { drawer_link_node }
                { browser_link_node }
                { webview_sheet_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let find_text_center: fn(&App, &str) -> Point = |target_app: &App, label: &str| -> Point {
        target_app
            .get_scene()
            .with_read(
                |tree: &SceneTree| {
                    for (node_index, node_ref) in tree.get_nodes().iter().enumerate() {
                        if node_ref.get_alive()
                            && matches!(node_ref.get_kind(), NodeKind::Text(text_val) if text_val.contains(label))
                        {
                            let node_id: NodeId =
                                NodeId::new(node_index as u32, node_ref.get_generation());
                            if let Some(bounds) = tree.node_screen_bounds(node_id) {
                                return Some(Point::new(
                                    bounds.get_x() + bounds.get_width() * 0.5,
                                    bounds.get_y() + bounds.get_height() * 0.5,
                                ));
                            }
                        }
                    }
                    None
                },
                None,
            )
            .expect("target link label must exist")
    };
    let click_at: fn(&mut App, WindowId, Point) =
        |target_app: &mut App, target_window: WindowId, point: Point| {
            let pointer: PointerEvent = PointerEvent::mouse(point.get_x(), point.get_y());
            target_app.dispatch_window_event(WindowEvent::PointerMove(target_window, pointer));
            target_app.dispatch_window_event(WindowEvent::PointerDown(target_window, pointer));
            target_app.dispatch_window_event(WindowEvent::PointerUp(target_window, pointer));
            let _: FrameStats = target_app.step_frame().unwrap();
        };
    let inline_center: Point = find_text_center(&app, "InlineSpec");
    click_at(&mut app, window_id, inline_center);
    assert!(sheet_open.get_untracked());
    assert_eq!(sheet_url.get_untracked(), inline_expected);
    let _: bool = sheet_open.set(false);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let drawer_center: Point = find_text_center(&app, "DrawerPreview");
    click_at(&mut app, window_id, drawer_center);
    assert!(sheet_open.get_untracked());
    assert_eq!(sheet_url.get_untracked(), drawer_expected);
    let _: bool = sheet_open.set(false);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let system_center: Point = find_text_center(&app, "SystemLaunch");
    click_at(&mut app, window_id, system_center);
    assert_eq!(launched_urls.borrow().as_slice(), &[system_expected]);
}
