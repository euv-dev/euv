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
                width: Length::Percent(100.0)
                height: Length::Percent(100.0)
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
                width: Length::Percent(100.0)
                height: Length::Percent(100.0)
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
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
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
                let (ob, ov): (Rect, Overflow) = tree
                    .get_node(outlet_slot.get())
                    .map(|n: &SceneNode| {
                        (
                            n.get_layout_box().get_bounds(),
                            n.style_ref().get_layout().get_overflow(),
                        )
                    })
                    .unwrap_or((Rect::default(), Overflow::Visible));
                let nb: Rect = tree
                    .get_node(nav_slot.get())
                    .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                    .unwrap_or_default();
                (ob, ov, nb)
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
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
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
