use super::*;

#[test]
fn chrome_policy_iphone_duo_folded_right_rail_is_frameless_persistent_and_below_signal() {
    let safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0);
    let metrics: ShellViewportMetrics =
        ShellViewportMetrics::new(466.0, 678.0, safe, true, false, false, true);
    let layout: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&metrics);
    assert_eq!(layout.get_posture(), ChromePosture::SideSafeRailRight);
    assert_eq!(layout.get_dock_placement(), NavDockPlacement::RightSafeRail);
    assert_eq!(layout.get_dock_orientation(), NavDockOrientation::Vertical);
    assert!(layout.get_show_dock());
    assert!(layout.get_dock_frameless());
    assert!(!layout.get_dock_allow_auto_hide());
    assert!(!layout.get_top_bar_in_safe_area());
    assert!(layout.get_top_bar_allow_auto_hide());
    assert!(layout.get_dock_left() >= 382.0);
    assert!(layout.get_dock_left() + layout.get_dock_width() <= 466.0);
    let dock_top_opt: Option<f32> = layout.get_dock_top();
    let dock_top: f32 = dock_top_opt.expect("vertical rail sets dock_top");
    let dock_center_x: f32 = layout.get_dock_left() + layout.get_dock_width() * 0.5;
    assert!((dock_center_x - 418.0).abs() <= 1.0);
    assert!(dock_top >= CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_PORTRAIT);
    let top_gap: f32 = dock_top - CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_PORTRAIT;
    let bot_gap: f32 = 678.0 - (dock_top + layout.get_dock_height());
    assert!(
        (top_gap - bot_gap).abs() <= 2.0,
        "folded portrait rail must be vertically centered in remaining space below signal cluster: top_gap={top_gap}, bot_gap={bot_gap}"
    );
    assert!(
        dock_top + layout.get_dock_height() <= 678.0 - CHROME_SIDE_RAIL_BOTTOM_CORNER_GAP + 0.5
    );
    assert!((layout.get_route_stage_insets().get_right() - 84.0).abs() < 0.01);
    assert!((layout.get_top_divider_right_inset() - 84.0).abs() < 0.01);
    assert_eq!(layout.get_dock_hide_dx(), 0.0);
    assert_eq!(layout.get_dock_hide_dy(), 0.0);
    let scrolled: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(466.0, 678.0, safe, true, false, true, true),
    );
    assert!(scrolled.get_show_dock());
    assert!(!scrolled.get_dock_allow_auto_hide());
    assert!(scrolled.get_dock_frameless());
}

#[test]
fn chrome_policy_iphone_duo_left_safe_area_docks_rail_on_left_and_fallback_places_nav_at_bottom() {
    let left_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 0.0, 34.0, 84.0);
    let left_land: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(678.0, 466.0, left_safe, true, false, false, false),
    );
    assert_eq!(left_land.get_posture(), ChromePosture::SideSafeRailLeft);
    assert_eq!(
        left_land.get_dock_placement(),
        NavDockPlacement::LeftSafeRail
    );
    assert_eq!(
        left_land.get_dock_orientation(),
        NavDockOrientation::Vertical
    );
    assert!(left_land.get_dock_frameless());
    assert!(!left_land.get_dock_allow_auto_hide());
    assert!(left_land.get_dock_left() >= 4.0);
    assert!(left_land.get_dock_left() + left_land.get_dock_width() <= 84.0);
    let left_center_x: f32 = left_land.get_dock_left() + left_land.get_dock_width() * 0.5;
    assert!((left_center_x - 48.0).abs() <= 1.0);
    let left_top_opt: Option<f32> = left_land.get_dock_top();
    let left_top: f32 = left_top_opt.expect("left rail sets dock_top");
    assert!(
        left_top >= CHROME_SIDE_RAIL_CAMERA_CLEARANCE,
        "folded landscape left rail must clear top-left camera hole, got {left_top}"
    );
    assert!((left_land.get_route_stage_insets().get_left() - 84.0).abs() < 0.01);
    assert!((left_land.get_top_divider_left_inset() - 84.0).abs() < 0.01);
    let sym_iphone_land: SafeAreaInsets = SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0);
    let sym_layout: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(852.0, 393.0, sym_iphone_land, true, false, false, false),
    );
    assert_eq!(sym_layout.get_posture(), ChromePosture::StandardMobile);
    assert_eq!(
        sym_layout.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
    assert!(!sym_layout.get_dock_frameless());
}

#[test]
fn chrome_policy_iphone_duo_top_safe_area_hosts_topbar_avoiding_top_right_and_docks_nav_at_bottom()
{
    let top_safe: SafeAreaInsets = SafeAreaInsets::new(82.0, 0.0, 34.0, 0.0);
    let unfolded_portrait: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(669.0, 951.0, top_safe, true, false, false, false),
    );
    assert_eq!(
        unfolded_portrait.get_posture(),
        ChromePosture::TopSafeHeader
    );
    assert!(unfolded_portrait.get_top_bar_in_safe_area());
    assert!(!unfolded_portrait.get_top_bar_allow_auto_hide());
    assert!((unfolded_portrait.get_mobile_header_height() - 82.0).abs() < 0.01);
    let hdr_pad: Edges = unfolded_portrait.get_mobile_header_padding();
    assert!(hdr_pad.get_right() >= CHROME_TOP_SAFE_MIN_RIGHT_AVOIDANCE);
    assert!(
        hdr_pad.get_right() <= CHROME_TOP_SAFE_RIGHT_AVOIDANCE + 0.5,
        "unfolded top-safe header right padding must tightly match safe area, got {}",
        hdr_pad.get_right()
    );
    assert!(hdr_pad.get_left() >= CHROME_TOP_SAFE_LEFT_CORNER_PAD);
    assert!(hdr_pad.get_top() + SHELL_TOPBAR_CONTROL_HEIGHT + hdr_pad.get_bottom() <= 82.5);
    assert_eq!(
        unfolded_portrait.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
    assert_eq!(
        unfolded_portrait.get_dock_orientation(),
        NavDockOrientation::Horizontal
    );
    assert!(!unfolded_portrait.get_dock_frameless());
    assert!(unfolded_portrait.get_dock_allow_auto_hide());
    assert!(unfolded_portrait.get_dock_bottom().is_some());
    let folded_top: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(466.0, 678.0, top_safe, true, false, false, true),
    );
    assert_eq!(folded_top.get_posture(), ChromePosture::TopSafeHeader);
    assert!(folded_top.get_top_bar_in_safe_area());
    assert!(
        folded_top.get_mobile_header_padding().get_right() >= CHROME_TOP_SAFE_MIN_RIGHT_AVOIDANCE
    );
    assert!(
        folded_top.get_mobile_header_padding().get_right() <= CHROME_TOP_SAFE_RIGHT_AVOIDANCE + 0.5
    );
    assert_eq!(
        folded_top.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
}

#[test]
fn chrome_policy_unfolded_landscape_and_split_screen_postures() {
    let side_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0);
    let unfolded_land: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(951.0, 669.0, side_safe, true, false, false, false),
    );
    assert_eq!(
        unfolded_land.get_posture(),
        ChromePosture::SideSafeRailRight
    );
    assert_eq!(
        unfolded_land.get_dock_orientation(),
        NavDockOrientation::Vertical
    );
    assert!(unfolded_land.get_dock_frameless());
    assert!(!unfolded_land.get_dock_allow_auto_hide());
    assert!(unfolded_land.get_dock_left() >= 867.0);
    assert!(
        unfolded_land.get_mobile_header_padding().get_left() >= CHROME_LANDSCAPE_CORNER_H_PAD,
        "unfolded landscape top-bar left logo must clear 55dp rounded corner, got {}",
        unfolded_land.get_mobile_header_padding().get_left()
    );
    assert!(
        unfolded_land.get_mobile_header_padding().get_top() >= CHROME_LANDSCAPE_CORNER_TOP_PAD,
        "unfolded landscape top-bar must clear top corner curve, got {}",
        unfolded_land.get_mobile_header_padding().get_top()
    );
    let land_top_opt: Option<f32> = unfolded_land.get_dock_top();
    let land_top: f32 = land_top_opt.expect("dock_top set");
    assert!(land_top >= CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_PORTRAIT);
    let folded_land: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(678.0, 466.0, side_safe, true, false, false, false),
    );
    assert_eq!(folded_land.get_posture(), ChromePosture::SideSafeRailRight);
    let folded_top_opt: Option<f32> = folded_land.get_dock_top();
    let fl_top: f32 = folded_top_opt.expect("dock_top set");
    assert!(fl_top >= CHROME_SIDE_RAIL_EDGE_INSET);
    assert!(
        fl_top + folded_land.get_dock_height() <= 466.0 - CHROME_SIDE_RAIL_CAMERA_CLEARANCE + 0.5,
        "folded landscape right rail must stay clear above bottom-right camera hole, bottom={}",
        fl_top + folded_land.get_dock_height()
    );
    let split_right: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(334.0, 951.0, side_safe, true, false, false, true),
    );
    assert_eq!(split_right.get_posture(), ChromePosture::SideSafeRailRight);
    assert!(split_right.get_dock_frameless());
    assert!(!split_right.get_dock_allow_auto_hide());
    assert!(split_right.get_dock_left() >= 250.0);
    let split_left_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 0.0, 34.0, 0.0);
    let split_left: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
        &ShellViewportMetrics::new(334.0, 951.0, split_left_safe, true, false, false, true),
    );
    assert_eq!(split_left.get_posture(), ChromePosture::StandardMobile);
    assert_eq!(
        split_left.get_dock_placement(),
        NavDockPlacement::BottomHorizontal
    );
    assert!(!split_left.get_dock_frameless());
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
    assert!(!iphone.get_top_bar_in_safe_area());
    assert!(!iphone.get_dock_frameless());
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
    assert!(!miniapp.get_top_bar_in_safe_area());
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
    let duo_right: FullscreenSafeLayout = resolve_fullscreen_safe_layout(
        Size::new(466.0, 678.0),
        SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
    );
    assert!(duo_right.get_corner_clearance() >= CHROME_FULLSCREEN_CORNER_H_MIN);
    assert!(duo_right.get_header_padding().get_top() >= CHROME_FULLSCREEN_CORNER_V_MIN + SPACE_SM);
    assert!(duo_right.get_header_padding().get_left() >= CHROME_FULLSCREEN_CORNER_H_MIN + SPACE_SM);
    assert!(duo_right.get_header_padding().get_right() >= 84.0 + SPACE_SM);
    assert!(duo_right.get_footer_padding().get_bottom() >= 34.0 + SPACE_SM);
    let duo_top: FullscreenSafeLayout = resolve_fullscreen_safe_layout(
        Size::new(669.0, 951.0),
        SafeAreaInsets::new(82.0, 0.0, 34.0, 0.0),
    );
    assert!(duo_top.get_header_padding().get_top() >= 82.0 + SPACE_SM);
    assert!(duo_top.get_header_padding().get_right() >= CHROME_FULLSCREEN_CORNER_H_MIN + SPACE_SM);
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
fn shell_and_router_outlet_enforce_frameless_right_rail_top_safe_header_and_clipped_routes() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let router: EuvRouter = EuvRouter::new("/home")
        .route("/home", "Home", |_: &EuvRouteMatch| {
            let page_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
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
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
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
    let theme_mount: UiThemeState = theme_state.clone();
    let outlet_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nav_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outlet_writer: Rc<Cell<NodeId>> = Rc::clone(&outlet_slot);
    let nav_writer: Rc<Cell<NodeId>> = Rc::clone(&nav_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(466, 678).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let sidebar: NodeId = view! {
            column {
                text { "Nav" }
            }
        };
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet = router_mount.outlet(|_: &EuvRouteMatch| {
                view! {
                    text { "Fallback" }
                }
            });
            let _: &mut EuvRouterOutlet =
                outlet_val.set_route_order(vec!["/home".to_string(), "/explore".to_string()]);
            outlet_val
        }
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
            .theme(theme_mount)
            .bottom_nav(nav)
            .route_signal(Some(route_sig))
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    theme_state.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    router.push("/explore");
    let _: FrameStats = app.step_frame().unwrap();
    let (outlet_bounds, outlet_overflow, nav_bounds, host_border_w, host_has_shadow, host_has_bg): (
        Rect,
        Overflow,
        Rect,
        f32,
        bool,
        bool,
    ) = app.get_scene().with_read(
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
            let host_id: Option<NodeId> = tree
                .get_node(nav_slot.get())
                .and_then(SceneNode::parent_id);
            let (bw, sh, bg): (f32, bool, bool) = host_id
                .and_then(|id: NodeId| tree.get_node(id))
                .map(|n: &SceneNode| {
                    let pt: PaintStyle = n.style_ref().get_paint();
                    (
                        pt.get_border().get_width(),
                        pt.box_shadow().is_some(),
                        pt.background_color().is_some(),
                    )
                })
                .unwrap_or((1.0, true, true));
            (ob, ov, nb, bw, sh, bg)
        },
        (Rect::default(), Overflow::Visible, Rect::default(), 1.0, true, true),
    );
    assert_eq!(outlet_overflow, Overflow::Hidden);
    assert!(
        outlet_bounds.get_x() + outlet_bounds.get_width() <= 382.5,
        "route stage must stop before right 84dp safe rail, got {:?}",
        outlet_bounds
    );
    assert!(
        nav_bounds.get_x() >= 382.0 && nav_bounds.get_x() + nav_bounds.get_width() <= 466.5,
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
    assert_eq!(
        host_border_w, 0.0,
        "right safe rail must be borderless even after theme toggle"
    );
    assert!(
        !host_has_shadow,
        "right safe rail must have no card drop shadow"
    );
    assert!(
        !host_has_bg,
        "right safe rail must have no opaque card background"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 669, 951, 1.0));
    let _: bool = safe_sig.set(SafeAreaInsets::new(82.0, 0.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (top_safe_outlet, top_safe_nav, top_safe_host_bw): (Rect, Rect, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let ob: Rect = tree
                    .get_node(outlet_slot.get())
                    .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                    .unwrap_or_default();
                let nb: Rect = tree
                    .get_node(nav_slot.get())
                    .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                    .unwrap_or_default();
                let bw: f32 = tree
                    .get_node(nav_slot.get())
                    .and_then(SceneNode::parent_id)
                    .and_then(|id: NodeId| tree.get_node(id))
                    .map(|n: &SceneNode| n.style_ref().get_paint().get_border().get_width())
                    .unwrap_or(0.0);
                (ob, nb, bw)
            },
            (Rect::default(), Rect::default(), 0.0),
        );
    assert!(
        top_safe_outlet.get_y() >= 82.0 && top_safe_outlet.get_y() <= 86.0,
        "top-safe header must fit inside the 82dp top safe strip without extra header height, got outlet {:?}",
        top_safe_outlet
    );
    assert!(
        top_safe_nav.get_width() > top_safe_nav.get_height(),
        "unfolded portrait without right safe area must dock nav horizontally at bottom, got {:?}",
        top_safe_nav
    );
    assert!(
        top_safe_nav.get_y() > 800.0,
        "unfolded portrait nav must be positioned at the bottom, got {:?}",
        top_safe_nav
    );
    assert!(
        top_safe_host_bw > 0.0,
        "bottom floating capsule must restore its framed border when leaving right safe rail"
    );
    app.dispatch_window_event(WindowEvent::Resized(wid, 678, 466, 1.0));
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 0.0, 34.0, 84.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (left_outlet, left_nav, left_host_bw): (Rect, Rect, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ob: Rect = tree
                .get_node(outlet_slot.get())
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            let nb: Rect = tree
                .get_node(nav_slot.get())
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default();
            let bw: f32 = tree
                .get_node(nav_slot.get())
                .and_then(SceneNode::parent_id)
                .and_then(|id: NodeId| tree.get_node(id))
                .map(|n: &SceneNode| n.style_ref().get_paint().get_border().get_width())
                .unwrap_or(1.0);
            (ob, nb, bw)
        },
        (Rect::default(), Rect::default(), 1.0),
    );
    assert!(
        left_outlet.get_x() >= 83.5,
        "route stage must start after left 84dp safe rail, got {:?}",
        left_outlet
    );
    assert!(
        left_nav.get_x() >= 4.0 && left_nav.get_x() + left_nav.get_width() <= 84.5,
        "left safe-area rail must sit inside left 84dp safe strip, got {:?}",
        left_nav
    );
    assert!(
        left_nav.get_y() >= CHROME_SIDE_RAIL_CAMERA_CLEARANCE - 0.5,
        "folded landscape left rail must clear top-left camera hole, got {:?}",
        left_nav
    );
    assert_eq!(left_host_bw, 0.0, "left safe rail must be borderless");
    app.dispatch_window_event(WindowEvent::Resized(wid, 678, 466, 1.0));
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let right_land_nav: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(nav_slot.get())
                .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    assert!(
        right_land_nav.get_x() >= 594.0,
        "folded landscape right rail must sit inside right 84dp safe strip, got {:?}",
        right_land_nav
    );
    assert!(
        right_land_nav.get_y() + right_land_nav.get_height()
            <= 466.0 - CHROME_SIDE_RAIL_CAMERA_CLEARANCE + 0.5,
        "folded landscape right rail must stay clear above bottom-right camera hole, got {:?}",
        right_land_nav
    );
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

#[test]
fn safe_area_dock_and_top_safe_header_never_auto_hide_on_scroll() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/home".to_string());
    let nav_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nav_writer: Rc<Cell<NodeId>> = Rc::clone(&nav_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(466, 678).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let sidebar: NodeId = view! {
            column {
                text { "Nav" }
            }
        };
        let mut tall_rows: Vec<NodeId> = Vec::with_capacity(40);
        for idx in 0..40 {
            let lbl: String = format!("Row {idx}");
            let r_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(64.0))
            };
            tall_rows.push(view! {
                row {
                    style: r_st
                    text { { lbl } }
                }
            });
        }
        let body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(8.0))
        };
        let content: NodeId = view! {
            column {
                style: body_st
                ..tall_rows
            }
        };
        let nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new("/home".to_string(), "Home".to_string()),
                EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
                EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            ],
            route_sig,
            tokens,
        )
        .mount();
        nav_writer.set(nav);
        EuvAppShell::new("Euv".to_string(), sidebar, content, tokens)
            .bottom_nav(nav)
            .route_signal(Some(route_sig))
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let wid: WindowId = app.get_window_state().get_id();
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(180.0, 320.0),
    ));
    for _ in 0..6 {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 48.0)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let (host_disp, host_pe, host_op): (Display, PointerEvents, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(nav_slot.get())
                .and_then(SceneNode::parent_id)
                .and_then(|id: NodeId| tree.get_node(id))
                .map(|n: &SceneNode| {
                    (
                        n.style_ref().get_layout().get_display(),
                        n.style_ref().get_paint().get_pointer_events(),
                        n.style_ref().get_paint().get_opacity(),
                    )
                })
                .unwrap_or((Display::None, PointerEvents::None, 0.0))
        },
        (Display::None, PointerEvents::None, 0.0),
    );
    assert_eq!(
        host_disp,
        Display::Flex,
        "right safe-area rail must stay Flex after scrolling down"
    );
    assert_eq!(
        host_pe,
        PointerEvents::Auto,
        "right safe-area rail must stay clickable after scrolling down"
    );
    assert!(
        host_op > 0.95,
        "right safe-area rail must remain opaque after scrolling down, got {host_op}"
    );
}

#[test]
fn chrome_show_and_hide_never_jumps_content_position_across_postures() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/home".to_string());
    let anchor_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let anchor_writer: Rc<Cell<NodeId>> = Rc::clone(&anchor_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let sidebar: NodeId = view! {
            column {
                text { "Nav" }
            }
        };
        let mut rows: Vec<NodeId> = Vec::with_capacity(48);
        for idx in 0..48 {
            let lbl: String = format!("ZeroJump Row {idx}");
            let r_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(56.0))
            };
            let row_id: NodeId = view! {
                row {
                    style: r_st
                    text { { lbl } }
                }
            };
            if idx == 0 {
                anchor_writer.set(row_id);
            }
            rows.push(row_id);
        }
        let body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(8.0))
        };
        let content: NodeId = view! {
            column {
                style: body_st
                ..rows
            }
        };
        let nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new("/home".to_string(), "Home".to_string()),
                EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
                EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            ],
            route_sig,
            tokens,
        )
        .mount();
        EuvAppShell::new("Euv".to_string(), sidebar, content, tokens)
            .bottom_nav(nav)
            .route_signal(Some(route_sig))
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let wid: WindowId = app.get_window_state().get_id();
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let cases: [(u32, u32, SafeAreaInsets, f32, &str); 3] = [
        (
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            195.0,
            "iphone_standard",
        ),
        (
            466,
            678,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
            180.0,
            "iphone_duo_folded",
        ),
        (
            669,
            951,
            SafeAreaInsets::new(82.0, 0.0, 34.0, 0.0),
            300.0,
            "iphone_duo_unfolded_top",
        ),
    ];
    for (vw, vh, safe, ptr_x, label) in cases.into_iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: bool = safe_sig.set(safe);
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(ptr_x, 320.0),
        ));
        fn read_anchor_and_scroll(a: &App, anchor_id: NodeId) -> (f32, f32) {
            a.get_scene().with_read(
                |tree: &SceneTree| {
                    let y: f32 = tree
                        .node_screen_bounds(anchor_id)
                        .map(|r: Rect| r.get_y())
                        .unwrap_or(f32::NAN);
                    let mut sy: f32 = 0.0;
                    for n in tree.get_nodes().iter() {
                        if n.get_alive()
                            && matches!(n.get_kind(), NodeKind::ScrollView)
                            && n.style_ref().get_layout().get_z_index() != Z_INDEX_CHROME
                        {
                            sy = n.get_layout_box().get_scroll_offset().get_y();
                            break;
                        }
                    }
                    (y, sy)
                },
                (f32::NAN, 0.0),
            )
        }
        let anchor_id: NodeId = anchor_slot.get();
        let (y0, s0): (f32, f32) = read_anchor_and_scroll(&app, anchor_id);
        let expected_top_floor: f32 = if safe.get_top() >= CHROME_TOP_SAFE_HEADER_MIN_HEIGHT {
            safe.get_top()
        } else if safe.get_top() > 0.0 {
            safe.get_top()
                + SHELL_TOPBAR_CONTROL_HEIGHT
                + SHELL_TOPBAR_SAFE_TOP_GAP
                + SHELL_TOPBAR_SAFE_BOTTOM_GAP
        } else {
            MOBILE_HEADER_HEIGHT
        };
        assert!(
            y0 >= expected_top_floor - 0.5,
            "{label}: initial content y ({y0}) must clear top bar ({expected_top_floor})"
        );
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
        let _: FrameStats = app.step_frame().unwrap();
        for _ in 0..24 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (y_hid, s_hid): (f32, f32) = read_anchor_and_scroll(&app, anchor_id);
        let dy_hide: f32 = s_hid - s0;
        assert!(
            (y_hid - (y0 - dy_hide)).abs() <= 0.5,
            "{label}: hiding chrome jumped content! y0={y0}, y_hid={y_hid}, scroll_dy={dy_hide}"
        );
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
        let _: FrameStats = app.step_frame().unwrap();
        for _ in 0..24 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (y_rev, s_rev): (f32, f32) = read_anchor_and_scroll(&app, anchor_id);
        let dy_rev: f32 = s_rev - s_hid;
        assert!(
            (y_rev - (y_hid - dy_rev)).abs() <= 0.5,
            "{label}: revealing chrome jumped content! y_hid={y_hid}, y_rev={y_rev}, scroll_dy={dy_rev}"
        );
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -400.0)));
        let _: FrameStats = app.step_frame().unwrap();
    }
}

#[test]
fn frameless_command_and_landscape_drawer_clear_curved_corners() {
    let tokens: ThemeTokens = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light)
        .get_tokens()
        .get();
    let standalone_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let frameless_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let standalone_writer: Rc<Cell<NodeId>> = Rc::clone(&standalone_slot);
    let frameless_writer: Rc<Cell<NodeId>> = Rc::clone(&frameless_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(951, 669).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let sel_a: Signal<Option<usize>> = Signal::new(None);
        let sel_b: Signal<Option<usize>> = Signal::new(None);
        let standalone_cmd: NodeId =
            EuvCommand::new(vec!["Overview".to_string()], sel_a, tokens).mount();
        let frameless_cmd: NodeId = EuvCommand::new(vec!["Overview".to_string()], sel_b, tokens)
            .frameless(true)
            .mount();
        standalone_writer.set(standalone_cmd);
        frameless_writer.set(frameless_cmd);
        let sidebar: NodeId = view! {
            column {
                text { "Navigation" }
            }
        };
        let content: NodeId = view! {
            column {
                { standalone_cmd }
                { frameless_cmd }
            }
        };
        EuvAppShell::new("Euv".to_string(), sidebar, content, tokens).mount()
    });
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (
        standalone_bw,
        standalone_bg,
        frameless_bw,
        frameless_bg,
        frameless_sh,
        frameless_pad,
        drawer_pad,
    ): (f32, bool, f32, bool, bool, Edges, Edges) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let (sbw, sbg): (f32, bool) = tree
                .get_node(standalone_slot.get())
                .map(|node: &SceneNode| {
                    let pt: PaintStyle = node.style_ref().get_paint();
                    (pt.get_border().get_width(), pt.background_color().is_some())
                })
                .unwrap_or((0.0, false));
            let (fbw, fbg, fsh, fpad): (f32, bool, bool, Edges) = tree
                .get_node(frameless_slot.get())
                .map(|node: &SceneNode| {
                    let pt: PaintStyle = node.style_ref().get_paint();
                    let ly: LayoutStyle = node.style_ref().get_layout();
                    (
                        pt.get_border().get_width(),
                        pt.background_color().is_some(),
                        pt.box_shadow().is_some(),
                        ly.get_padding(),
                    )
                })
                .unwrap_or((1.0, true, true, Edges::all(1.0)));
            let mut dpad: Edges = Edges::all(0.0);
            let drawer_bw: f32 = tokens.get_geometry().get_border_width();
            let expected_left: f32 = CHROME_LANDSCAPE_CORNER_H_PAD - drawer_bw;
            let expected_top: f32 = (CHROME_LANDSCAPE_CORNER_TOP_PAD - drawer_bw).max(0.0);
            for node in tree.get_nodes().iter() {
                if node.get_alive() && matches!(node.get_kind(), NodeKind::ScrollView) {
                    let pad: Edges = node.style_ref().get_layout().get_padding();
                    if (pad.get_left() - expected_left).abs() <= 0.5
                        && (pad.get_top() - expected_top).abs() <= 0.5
                    {
                        dpad = pad;
                        break;
                    }
                }
            }
            (sbw, sbg, fbw, fbg, fsh, fpad, dpad)
        },
        (
            0.0,
            false,
            1.0,
            true,
            true,
            Edges::all(1.0),
            Edges::all(0.0),
        ),
    );
    assert!(
        standalone_bw > 0.0 && standalone_bg,
        "standalone EuvCommand must retain card border and background"
    );
    assert_eq!(
        frameless_bw, 0.0,
        "frameless EuvCommand must have zero border"
    );
    assert!(
        !frameless_bg,
        "frameless EuvCommand must have no background"
    );
    assert!(
        !frameless_sh,
        "frameless EuvCommand must have no box shadow"
    );
    assert_eq!(
        frameless_pad,
        Edges::all(0.0),
        "frameless EuvCommand must have zero inset padding"
    );
    let drawer_bw: f32 = tokens.get_geometry().get_border_width();
    assert!(
        (drawer_pad.get_left() + drawer_bw - CHROME_LANDSCAPE_CORNER_H_PAD).abs() <= 0.5
            && (drawer_pad.get_top() + drawer_bw - CHROME_LANDSCAPE_CORNER_TOP_PAD).abs() <= 0.5,
        "landscape drawer logo origin must match curved-corner top bar badge, got {:?}",
        drawer_pad
    );
    let split_left: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            469.0,
            669.0,
            SafeAreaInsets::new(20.0, 0.0, 0.0, 0.0),
            true,
            false,
            false,
            true,
        ));
    assert!(
        split_left.get_mobile_header_padding().get_left() >= 19.0,
        "left split-screen header logo must clear 55dp top-left curved corner, got {:?}",
        split_left.get_mobile_header_padding()
    );
    assert!(
        split_left.get_mobile_header_padding().get_right() >= 19.0,
        "left split-screen header actions must clear top-right Split View corner, got {:?}",
        split_left.get_mobile_header_padding()
    );
    let split_right: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            469.0,
            669.0,
            SafeAreaInsets::new(0.0, 84.0, 0.0, 0.0),
            true,
            false,
            false,
            true,
        ));
    assert!(
        split_right.get_mobile_header_padding().get_left() >= CHROME_SPLIT_CORNER_H_PAD - 0.5,
        "right split-screen header logo must clear top-left Split View corner, got {:?}",
        split_right.get_mobile_header_padding()
    );
    assert!(
        split_right.get_mobile_header_padding().get_top() >= CHROME_LANDSCAPE_CORNER_TOP_PAD - 0.5,
        "right split-screen header must push down slightly from top curved bezel, got {:?}",
        split_right.get_mobile_header_padding()
    );
    let iphone_portrait: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            393.0,
            852.0,
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
            true,
            false,
            false,
            true,
        ));
    assert!(
        (iphone_portrait.get_mobile_header_padding().get_left() - SPACE_SM).abs() < 0.01,
        "standard tall-safe-area iPhone portrait must keep canonical SPACE_SM padding, got {:?}",
        iphone_portrait.get_mobile_header_padding()
    );
}

#[test]
fn sidebar_drawer_logo_matches_top_bar_logo_across_all_postures() {
    set_reduced_motion(true);
    let tokens: ThemeTokens = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light)
        .get_tokens()
        .get();
    let drawer_sig_slot: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
    let drawer_sig_writer: Rc<Cell<Option<Signal<bool>>>> = Rc::clone(&drawer_sig_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(951, 669).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let route: Signal<String> = Signal::new("/home".to_string());
        let drawer_open: Signal<bool> = Signal::new(false);
        drawer_sig_writer.set(Some(drawer_open));
        let bottom_nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new("/home".to_string(), "Home".to_string()),
                EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
                EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            ],
            route,
            tokens,
        )
        .mount();
        let sidebar: NodeId = view! {
            column {
                text { "Overview" }
            }
        };
        let content: NodeId = view! {
            column {
                text { "Body" }
            }
        };
        let mut shell: EuvAppShell =
            EuvAppShell::new("Euv Studio".to_string(), sidebar, content, tokens)
                .bottom_nav(bottom_nav);
        let _: &mut EuvAppShell = shell
            .set_route_signal(Some(route))
            .set_drawer_open(Some(drawer_open));
        shell.mount()
    });
    let drawer_open: Signal<bool> = drawer_sig_slot.get().expect("drawer signal mounted");
    fn find_visible_badge_bounds(app_ref: &App) -> Vec<Rect> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<Rect> = Vec::new();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    let is_brand_media: bool = matches!(node.get_kind(), NodeKind::Canvas(_))
                        || matches!(node.get_kind(), NodeKind::Image(_));
                    if !node.get_alive() || !is_brand_media {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let Some(pid) = node.parent_id()
                        && let Some(pb) = tree.node_screen_bounds(pid)
                        && (pb.get_width() - SHELL_BRAND_BADGE_SIZE).abs() <= 0.5
                        && (pb.get_height() - SHELL_BRAND_BADGE_SIZE).abs() <= 0.5
                        && node.get_layout_box().get_bounds().get_width() >= 24.0
                    {
                        out.push(pb);
                    }
                }
                out
            },
            Vec::new(),
        )
    }
    let postures: [(&str, u32, u32, SafeAreaInsets); 7] = [
        (
            "unfolded-land",
            951,
            669,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
        ),
        (
            "unfolded-port",
            669,
            951,
            SafeAreaInsets::new(82.0, 0.0, 34.0, 0.0),
        ),
        (
            "split-left",
            469,
            669,
            SafeAreaInsets::new(20.0, 0.0, 0.0, 0.0),
        ),
        (
            "split-right",
            469,
            669,
            SafeAreaInsets::new(0.0, 84.0, 0.0, 0.0),
        ),
        (
            "folded-land-left",
            678,
            466,
            SafeAreaInsets::new(0.0, 0.0, 34.0, 84.0),
        ),
        (
            "folded-port",
            466,
            678,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
        ),
        (
            "iphone-port",
            393,
            852,
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        ),
    ];
    for (label, w, h, safe) in postures.iter().copied() {
        let _: bool = drawer_open.set_if_changed(false);
        app.dispatch_window_event(WindowEvent::Resized(wid, w, h, 3.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let closed_badges: Vec<Rect> = find_visible_badge_bounds(&app);
        assert_eq!(
            closed_badges.len(),
            1,
            "{label}: expected 1 visible top brand badge when closed, got {closed_badges:?}"
        );
        let top_badge: Rect = closed_badges[0];
        let _: bool = drawer_open.set_if_changed(true);
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let open_badges: Vec<Rect> = find_visible_badge_bounds(&app);
        assert_eq!(
            open_badges.len(),
            2,
            "{label}: expected 2 visible brand badges when drawer open, got {open_badges:?}"
        );
        let drawer_badge: Rect = open_badges[1];
        assert!(
            (drawer_badge.get_x() - top_badge.get_x()).abs() <= 0.5
                && (drawer_badge.get_y() - top_badge.get_y()).abs() <= 0.5,
            "{label}: drawer brand badge {drawer_badge:?} must match top bar brand badge {top_badge:?}"
        );
    }
    set_reduced_motion(false);
}

#[test]
fn left_safe_rail_stays_visible_and_closes_drawer_on_tab_tap() {
    set_reduced_motion(true);
    let tokens: ThemeTokens = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light)
        .get_tokens()
        .get();
    let route_slot: Rc<Cell<Option<Signal<String>>>> = Rc::new(Cell::new(None));
    let route_writer: Rc<Cell<Option<Signal<String>>>> = Rc::clone(&route_slot);
    let drawer_slot: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
    let drawer_writer: Rc<Cell<Option<Signal<bool>>>> = Rc::clone(&drawer_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(678, 466).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let route: Signal<String> = Signal::new("/home".to_string());
        let drawer_open: Signal<bool> = Signal::new(false);
        route_writer.set(Some(route));
        drawer_writer.set(Some(drawer_open));
        let bottom_nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new("/home".to_string(), "Home".to_string()),
                EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
                EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            ],
            route,
            tokens,
        )
        .mount();
        let sidebar: NodeId = view! {
            column {
                text { "Overview" }
            }
        };
        let content: NodeId = view! {
            column {
                text { "Main" }
            }
        };
        let mut shell: EuvAppShell =
            EuvAppShell::new("Euv Studio".to_string(), sidebar, content, tokens)
                .bottom_nav(bottom_nav);
        let _: &mut EuvAppShell = shell
            .set_route_signal(Some(route))
            .set_drawer_open(Some(drawer_open));
        shell.mount()
    });
    let route_sig: Signal<String> = route_slot.get().expect("route mounted");
    let drawer_open: Signal<bool> = drawer_slot.get().expect("drawer mounted");
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(0.0, 0.0, 34.0, 84.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = drawer_open.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (portal_rect, docs_tab_rect, home_tab_rect): (Rect, Rect, Rect) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut p_rect: Rect = Rect::default();
                let mut d_rect: Rect = Rect::default();
                let mut h_rect: Rect = Rect::default();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if matches!(node.get_kind(), NodeKind::Portal)
                        && node.style_ref().get_layout().get_z_index() == Z_INDEX_DRAWER
                        && let Some(b) = tree.node_screen_bounds(nid)
                    {
                        p_rect = b;
                    }
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_role() == A11yRole::Tab
                        && let Some(b) = tree.node_screen_bounds(nid)
                    {
                        if a11y.get_label() == "Docs" {
                            d_rect = b;
                        } else if a11y.get_label() == "Home" {
                            h_rect = b;
                        }
                    }
                }
                (p_rect, d_rect, h_rect)
            },
            (Rect::default(), Rect::default(), Rect::default()),
        );
    assert!(
        portal_rect.get_x() >= 83.5,
        "drawer portal must start after left safe-area rail so left rail stays uncovered, got {portal_rect:?}"
    );
    assert!(
        docs_tab_rect.get_width() > 20.0 && docs_tab_rect.right() <= 84.5,
        "Docs tab must stay inside left safe-area strip while drawer is open, got {docs_tab_rect:?}"
    );
    let docs_center: Point = Point::new(
        docs_tab_rect.get_x() + docs_tab_rect.get_width() * 0.5,
        docs_tab_rect.get_y() + docs_tab_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, docs_center.get_x(), docs_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, docs_center.get_x(), docs_center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        route_sig.get_untracked(),
        "/docs",
        "tapping Docs on left safe rail while drawer is open must navigate to /docs"
    );
    assert!(
        !drawer_open.get_untracked(),
        "tapping Docs on left safe rail while drawer is open must close the drawer"
    );
    let _: bool = drawer_open.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(drawer_open.get_untracked());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, docs_center.get_x(), docs_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, docs_center.get_x(), docs_center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        !drawer_open.get_untracked(),
        "tapping already-active Docs tab on left safe rail must also close the open drawer"
    );
    assert!(
        home_tab_rect.get_width() > 20.0 && home_tab_rect.right() <= 84.5,
        "Home tab must remain visible inside left safe-area strip, got {home_tab_rect:?}"
    );
    set_reduced_motion(false);
}

#[test]
fn command_palette_modal_has_compact_height_and_zero_bottom_void() {
    set_reduced_motion(true);
    let tokens: ThemeTokens = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light)
        .get_tokens()
        .get();
    let open_slot: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
    let open_writer: Rc<Cell<Option<Signal<bool>>>> = Rc::clone(&open_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(951, 669).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let open: Signal<bool> = Signal::new(true);
        open_writer.set(Some(open));
        let sel: Signal<Option<usize>> = Signal::new(None);
        let items: Vec<String> = (1..=24)
            .map(|i: usize| format!("Go to Route {i}"))
            .collect();
        let body: NodeId = EuvCommand::new(items, sel, tokens).frameless(true).mount();
        EuvModal::new(open, "Command Palette".to_string(), body, tokens).mount()
    });
    let _: Option<Signal<bool>> = open_slot.get();
    for (label, w, h, safe) in [
        (
            "unfolded-land",
            951u32,
            669u32,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
        ),
        (
            "folded-land",
            678u32,
            466u32,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
        ),
    ]
    .into_iter()
    {
        app.dispatch_window_event(WindowEvent::Resized(wid, w, h, 3.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let (dlg_bounds, dlg_content_bounds, scroll_bounds): (Rect, Rect, Rect) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut db: Rect = Rect::default();
                    let mut dcb: Rect = Rect::default();
                    let mut sb: Rect = Rect::default();
                    for node in tree.get_nodes().iter() {
                        if !node.get_alive() {
                            continue;
                        }
                        if node
                            .a11y_props_ref()
                            .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Dialog)
                        {
                            db = node.get_layout_box().get_bounds();
                            dcb = node.get_layout_box().get_content_bounds();
                        }
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            sb = node.get_layout_box().get_bounds();
                        }
                    }
                    (db, dcb, sb)
                },
                (Rect::default(), Rect::default(), Rect::default()),
            );
        assert!(
            dlg_bounds.get_height() <= 410.0,
            "{label}: Command Palette modal must stay compact (<= 410dp), got {dlg_bounds:?}"
        );
        let bottom_void: f32 = (dlg_content_bounds.bottom() - scroll_bounds.bottom()).abs();
        assert!(
            bottom_void <= 1.0,
            "{label}: Command Palette scroll must fill modal content with zero bottom blank void, got void={bottom_void} (dialog_content={dlg_content_bounds:?}, scroll={scroll_bounds:?})"
        );
    }
    set_reduced_motion(false);
}

#[test]
fn standard_mobile_immersive_scroll_renders_behind_top_status_and_bottom_system_bars() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(true);
    let tokens: ThemeTokens = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light)
        .get_tokens()
        .get();
    let route_sig: Signal<String> = Signal::new("/feed".to_string());
    let outlet_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outlet_writer: Rc<Cell<NodeId>> = Rc::clone(&outlet_slot);
    let first_row_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let first_row_writer: Rc<Cell<NodeId>> = Rc::clone(&first_row_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(393, 852).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
        let router: EuvRouter =
            EuvRouter::new("/feed").route("/feed", "Feed", move |_: &EuvRouteMatch| {
                let mut rows: Vec<NodeId> = Vec::with_capacity(40);
                for idx in 0..40usize {
                    let row_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(56.0))
                    };
                    let label_str: String = format!("Immersive Item {idx}");
                    let row_node: NodeId = view! {
                        row {
                            style: row_style
                            text { { label_str } }
                        }
                    };
                    if idx == 0 {
                        first_row_writer.set(row_node);
                    }
                    rows.push(row_node);
                }
                let col_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    column {
                        style: col_style
                        ..rows
                    }
                }
            });
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet = router.outlet(|_: &EuvRouteMatch| {
                view! {
                    text { "Fallback" }
                }
            });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        outlet_writer.set(outlet);
        let sidebar: NodeId = view! {
            column {
                text { "Nav" }
            }
        };
        let nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new("/feed".to_string(), "Feed".to_string()),
                EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
                EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            ],
            route_sig,
            tokens,
        )
        .mount();
        EuvAppShell::new("Euv".to_string(), sidebar, outlet, tokens)
            .bottom_nav(nav)
            .route_signal(Some(route_sig))
            .page_padding(page_pad)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let postures: [(&str, u32, u32, SafeAreaInsets); 3] = [
        (
            "iphone-portrait",
            393,
            852,
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        ),
        (
            "android-portrait",
            412,
            915,
            SafeAreaInsets::new(44.0, 0.0, 24.0, 0.0),
        ),
        (
            "iphone-landscape",
            852,
            393,
            SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
        ),
    ];
    for (label, vw, vh, safe) in postures.into_iter() {
        let resolved: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
            &ShellViewportMetrics::new(vw as f32, vh as f32, safe, true, false, false, vw < 768),
        );
        assert_eq!(resolved.get_posture(), ChromePosture::StandardMobile);
        assert_eq!(
            resolved.get_route_stage_insets(),
            Edges::all(0.0),
            "{label}: standard mobile must keep full-bleed zero route_stage_insets"
        );
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 3.0));
        let _: bool = safe_sig.set(safe);
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let outlet_id: NodeId = outlet_slot.get();
        let first_row_id: NodeId = first_row_slot.get();
        let (outlet_rect, first_rect): (Rect, Rect) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let ob: Rect = tree.node_screen_bounds(outlet_id).unwrap_or_default();
                let fb: Rect = tree.node_screen_bounds(first_row_id).unwrap_or_default();
                (ob, fb)
            },
            (Rect::default(), Rect::default()),
        );
        assert!(
            outlet_rect.get_x().abs() <= 0.5
                && outlet_rect.get_y().abs() <= 0.5
                && (outlet_rect.get_width() - (vw as f32)).abs() <= 0.5
                && (outlet_rect.get_height() - (vh as f32)).abs() <= 0.5,
            "{label}: standard mobile route stage must span full immersive viewport 0..{vw}x{vh}, got {outlet_rect:?}"
        );
        assert!(
            first_rect.get_y() >= resolved.get_mobile_header_height(),
            "{label}: initial row must sit below top header, got y={}",
            first_rect.get_y()
        );
        if safe.get_left() > 0.0 {
            assert!(
                first_rect.get_x() >= safe.get_left() + SPACE_SM - 0.5,
                "{label}: landscape card content must still respect left safe inset, got x={}",
                first_rect.get_x()
            );
        }
        if safe.get_top() > 0.0 {
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse((vw as f32) * 0.5, (vh as f32) * 0.5),
            ));
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 220.0)));
            let _: FrameStats = app.step_frame().unwrap();
            let _: FrameStats = app.step_frame().unwrap();
            let has_content_behind_status_bar: bool = app.get_scene().with_read(
                |tree: &SceneTree| -> bool {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        if let NodeKind::Text(lbl) = node.get_kind()
                            && lbl.starts_with("Immersive Item ")
                        {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            if let Some(item_rect) = tree.node_screen_bounds(nid)
                                && item_rect.get_y() >= 0.0
                                && item_rect.get_y() < safe.get_top()
                            {
                                return true;
                            }
                        }
                    }
                    false
                },
                false,
            );
            assert!(
                has_content_behind_status_bar,
                "{label}: scrolled content must render behind top system bar (0..{}) in immersive scroll mode",
                safe.get_top()
            );
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -400.0)));
            let _: FrameStats = app.step_frame().unwrap();
        }
    }
    set_reduced_motion(false);
}

#[test]
fn brand_logo_targets_have_symmetric_padding_centering_and_pc_topbar_never_auto_hides_on_scroll() {
    ReactiveRuntime::reset();
    set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let geometry: ThemeGeometry = tokens.get_geometry();
    let pc_layout: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            1440.0,
            900.0,
            SafeAreaInsets::default(),
            false,
            false,
            false,
            false,
        ));
    assert_eq!(pc_layout.get_posture(), ChromePosture::Desktop);
    assert!(
        !pc_layout.get_top_bar_allow_auto_hide(),
        "PC/Desktop top navbar must never auto-hide on scroll"
    );
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let drawer_sig: Signal<bool> = Signal::new(false);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items, route_sig, tokens).mount();
        let body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(2600.0))
        };
        let body: NodeId = view! {
            column {
                style: body_st
                text { "Tall Desktop Feed" }
            }
        };
        EuvAppShell::new("Euv Studio".to_string(), sb, body, tokens)
            .route(route_sig)
            .drawer_open(drawer_sig)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(720.0, 420.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 260.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..16 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_desktop_brand: bool = false;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == "Euv Studio")
                    && let Some(row_id) = node.parent_id()
                    && let Some(row_node) = tree.get_node(row_id)
                {
                    let badge_b: Rect = tree.node_screen_bounds(nid).unwrap();
                    let row_b: Rect = tree.node_screen_bounds(row_id).unwrap();
                    let pad: Edges = row_node.style_ref().get_layout().get_padding();
                    let rad: f32 = row_node.style_ref().get_paint().get_radius().get_top_left();
                    assert!((pad.get_left() - SHELL_BRAND_PAD_H).abs() <= 0.1);
                    assert!((pad.get_right() - SHELL_BRAND_PAD_H).abs() <= 0.1);
                    assert!((pad.get_top() - SHELL_BRAND_PAD_V).abs() <= 0.1);
                    assert!((pad.get_bottom() - SHELL_BRAND_PAD_V).abs() <= 0.1);
                    assert!((rad - geometry.get_radius_md()).abs() <= 0.1);
                    let top_gap: f32 = badge_b.get_y() - row_b.get_y();
                    let bot_gap: f32 = row_b.bottom() - badge_b.bottom();
                    assert!(
                        (top_gap - bot_gap).abs() <= 0.5,
                        "desktop brand row must vertically center emblem: top={top_gap} bot={bot_gap}"
                    );
                    assert!(
                        row_b.get_y() >= 0.0 && row_b.get_y() < SHELL_DESKTOP_HEADER_HEIGHT,
                        "desktop topbar brand must remain persistently visible at top after scroll: {row_b:?}"
                    );
                    found_desktop_brand = true;
                }
            }
            assert!(found_desktop_brand);
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = drawer_sig.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut checked_rows: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == "Euv Studio")
                    && let Some(row_id) = node.parent_id()
                    && let Some(row_node) = tree.get_node(row_id)
                {
                    let badge_b: Rect = tree.node_screen_bounds(nid).unwrap();
                    let row_b: Rect = tree.node_screen_bounds(row_id).unwrap();
                    let pad: Edges = row_node.style_ref().get_layout().get_padding();
                    let rad: f32 = row_node.style_ref().get_paint().get_radius().get_top_left();
                    assert!((pad.get_left() - SHELL_BRAND_PAD_H).abs() <= 0.1);
                    assert!((pad.get_right() - SHELL_BRAND_PAD_H).abs() <= 0.1);
                    assert!((pad.get_top() - SHELL_BRAND_PAD_V).abs() <= 0.1);
                    assert!((pad.get_bottom() - SHELL_BRAND_PAD_V).abs() <= 0.1);
                    assert!((rad - geometry.get_radius_md()).abs() <= 0.1);
                    let top_gap: f32 = badge_b.get_y() - row_b.get_y();
                    let bot_gap: f32 = row_b.bottom() - badge_b.bottom();
                    assert!(
                        (top_gap - bot_gap).abs() <= 0.5,
                        "mobile/drawer brand row must vertically center emblem: top={top_gap} bot={bot_gap}"
                    );
                    checked_rows += 1;
                }
            }
            assert_eq!(checked_rows, 2);
        },
        (),
    );
    set_reduced_motion(false);
}

#[test]
fn pc_wide_and_ultrawide_euv_page_centers_within_max_width() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let page_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_write: Rc<Cell<NodeId>> = Rc::clone(&page_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(1920, 1080)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let sb: NodeId = EuvSidebarNav::new(
            vec![EuvNavItem::new("/".to_string(), "Home".to_string())],
            route_sig,
            tokens,
        )
        .mount();
        let page: NodeId = EuvPage::new("Overview".to_string(), "Wide".to_string(), tokens).mount();
        page_write.set(page);
        EuvAppShell::new("Euv Studio".to_string(), sb, page, tokens)
            .route(route_sig)
            .mount()
    });
    for (vw, vh) in [
        (1920_u32, 1080_u32),
        (2560_u32, 1440_u32),
        (3840_u32, 2160_u32),
    ]
    .into_iter()
    {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        let page_id: NodeId = page_slot.get();
        let (stage_rect, page_rect): (Rect, Rect) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let p_rect: Rect = tree.node_screen_bounds(page_id).unwrap();
                let parent_id: NodeId = tree.get_node(page_id).unwrap().parent_id().unwrap();
                let s_rect: Rect = tree.node_screen_bounds(parent_id).unwrap();
                (s_rect, p_rect)
            },
            (Rect::default(), Rect::default()),
        );
        assert!(
            (page_rect.get_width() - SHELL_CONTENT_MAX_WIDTH).abs() <= 1.0,
            "at {vw}x{vh}, EuvPage must clamp to SHELL_CONTENT_MAX_WIDTH={SHELL_CONTENT_MAX_WIDTH}, got {}",
            page_rect.get_width()
        );
        let left_gutter: f32 = page_rect.get_x() - stage_rect.get_x();
        let right_gutter: f32 = stage_rect.right() - page_rect.right();
        assert!(
            left_gutter > 100.0 && (left_gutter - right_gutter).abs() <= 2.0,
            "at {vw}x{vh}, EuvPage must be centered with balanced gutters: left={left_gutter} right={right_gutter}"
        );
    }
}

#[test]
fn pc_docs_right_toc_stays_sticky_below_persistent_navbar_on_scroll() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/markdown".to_string());
    let active_slug: Signal<String> = Signal::new("intro".to_string());
    let scroll_tick: Signal<u64> = Signal::new(0);
    let toc_host_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toc_host_write: Rc<Cell<NodeId>> = Rc::clone(&toc_host_slot);
    let wide_row_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let wide_row_write: Rc<Cell<NodeId>> = Rc::clone(&wide_row_slot);
    let prose_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let prose_write: Rc<Cell<NodeId>> = Rc::clone(&prose_slot);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let sb: NodeId = EuvSidebarNav::new(
            vec![EuvNavItem::new("/markdown".to_string(), "Docs".to_string())],
            route_sig,
            tokens,
        )
        .mount();
        let toc_items: Vec<EuvDocTocItem> = vec![
            EuvDocTocItem::new(2, "intro".to_string(), "Introduction".to_string()),
            EuvDocTocItem::new(2, "layout".to_string(), "Layout Spec".to_string()),
            EuvDocTocItem::new(2, "tokens".to_string(), "Design Tokens".to_string()),
        ];
        let toc_widget: NodeId = EuvDocToc::new(toc_items, active_slug, tokens)
            .title("On This Page")
            .mount();
        let mut wide_row: NodeId = NodeId::default();
        let mut prose_col: NodeId = NodeId::default();
        let mut toc_host: NodeId = NodeId::default();
        let row_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Start)
            Space::Gap(Length::Number(SPACE_LG))
        };
        let prose_st: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Number(DOCS_PROSE_MAX_WIDTH))
            Height::Size(Length::Number(2600.0))
        };
        let toc_host_st: Style = style! {
            Width::Size(Length::Number(DOCS_TOC_WIDTH))
            Flex::Shrink(FlexFactor::None)
        };
        let docs_body: NodeId = view! {
            row {
                node_ref: wide_row
                style: row_st
                column {
                    node_ref: prose_col
                    style: prose_st
                    text { "Long Documentation Prose" }
                }
                column {
                    node_ref: toc_host
                    style: toc_host_st
                    { toc_widget }
                }
            }
        };
        wide_row_write.set(wide_row);
        prose_write.set(prose_col);
        toc_host_write.set(toc_host);
        let page_st: Style = style! {
            Width::Max(Length::Number(DOCS_SHELL_MAX_WIDTH))
        };
        let page: NodeId = EuvPage::new("Docs".to_string(), "Sticky TOC".to_string(), tokens)
            .style(page_st)
            .section(docs_body)
            .mount();
        let attached_scroll: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
        let enter_scene: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_enter(page, move |_: &Event| {
            if attached_scroll.get().is_some() {
                return;
            }
            enter_scene.with_write(
                |tree: &mut SceneTree| {
                    let mut cur: Option<NodeId> =
                        tree.get_node(page).and_then(SceneNode::parent_id);
                    while let Some(nid) = cur {
                        if let Some(n) = tree.get_node(nid) {
                            if matches!(n.get_kind(), NodeKind::ScrollView) {
                                let prev_opt: Option<EventHandler> = n
                                    .get_handlers()
                                    .handler_for(&EventKind::Scroll(Point::default()));
                                let wrapped: EventHandler =
                                    Rc::new(RefCell::new(move |ev: &Event| {
                                        if let Some(prev) = prev_opt.as_ref()
                                            && let Ok(mut guard) = prev.try_borrow_mut()
                                        {
                                            guard(ev);
                                        }
                                        let next_t: u64 =
                                            scroll_tick.get_untracked().wrapping_add(1);
                                        let _: bool = scroll_tick.set(next_t);
                                    }));
                                if let Some(n_mut) = tree.get_node_mut(nid) {
                                    n_mut.get_mut_handlers().set_on_scroll(Some(wrapped));
                                    attached_scroll.set(Some(nid));
                                }
                                break;
                            }
                            cur = n.parent_id();
                        } else {
                            break;
                        }
                    }
                },
                (),
            );
        });
        let scene_sticky: SceneHandle = ctx.get_scene().clone();
        let (sticky_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let _: u64 = scroll_tick.get();
                scene_sticky.with_write(
                    |tree: &mut SceneTree| {
                        let mut cur: Option<NodeId> =
                            tree.get_node(page).and_then(SceneNode::parent_id);
                        let mut scroll_id: Option<NodeId> = None;
                        while let Some(nid) = cur {
                            if let Some(n) = tree.get_node(nid) {
                                if matches!(n.get_kind(), NodeKind::ScrollView) {
                                    scroll_id = Some(nid);
                                    break;
                                }
                                cur = n.parent_id();
                            } else {
                                break;
                            }
                        }
                        if let Some(sid) = scroll_id
                            && let Some(scroll_rect) = tree.node_screen_bounds(sid)
                            && let Some(w_rect) = tree.node_screen_bounds(wide_row)
                        {
                            let toc_h: f32 = tree
                                .get_node(toc_host)
                                .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height())
                                .unwrap_or(0.0);
                            let pin_y: f32 = scroll_rect.get_y() + SPACE_MD;
                            let max_s: f32 = (w_rect.get_height() - toc_h).max(0.0);
                            let sticky_y: f32 = (pin_y - w_rect.get_y()).clamp(0.0, max_s);
                            if let Some(hn) = tree.get_node_mut(toc_host) {
                                hn.get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::new(0.0, sticky_y, 1.0, 1.0, 0.0));
                                tree.mark_dirty(toc_host, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(page, sticky_scope);
            },
            (),
        );
        EuvAppShell::new("Euv Studio".to_string(), sb, page, tokens)
            .route(route_sig)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let toc_id: NodeId = toc_host_slot.get();
    let prose_id: NodeId = prose_slot.get();
    let wide_id: NodeId = wide_row_slot.get();
    let prose_w: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(prose_id)
                .map(|r: Rect| r.get_width())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        (640.0..=DOCS_PROSE_MAX_WIDTH + 0.5).contains(&prose_w),
        "PC docs prose column must stay within ergonomic reading measure <= {DOCS_PROSE_MAX_WIDTH}, got {prose_w}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(700.0, 420.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 520.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (toc_y_after, wide_y_after): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ty: f32 = tree
                .node_screen_bounds(toc_id)
                .map(|r: Rect| r.get_y())
                .unwrap_or(f32::NAN);
            let wy: f32 = tree
                .node_screen_bounds(wide_id)
                .map(|r: Rect| r.get_y())
                .unwrap_or(f32::NAN);
            (ty, wy)
        },
        (f32::NAN, f32::NAN),
    );
    let expected_pin_y: f32 = SHELL_DESKTOP_HEADER_HEIGHT + 1.0 + SPACE_MD;
    assert!(
        wide_y_after < 0.0,
        "article row must have scrolled upward off-top, got wide_y={wide_y_after}"
    );
    assert!(
        (toc_y_after - expected_pin_y).abs() <= 1.5,
        "sticky right TOC must remain pinned at navbar_height + SPACE_MD ({expected_pin_y}), got {toc_y_after}"
    );
}

#[test]
fn brand_target_hover_and_press_apply_symmetric_padding_across_logo_and_text_in_all_postures() {
    set_reduced_motion(true);
    let postures: [(&str, PlatformKind, u32, u32, SafeAreaInsets); 4] = [
        (
            "mobile-plain",
            PlatformKind::Ios,
            390,
            844,
            SafeAreaInsets::default(),
        ),
        (
            "mobile-island",
            PlatformKind::Ios,
            390,
            844,
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        ),
        (
            "landscape-corner",
            PlatformKind::Ios,
            844,
            390,
            SafeAreaInsets::new(0.0, 44.0, 21.0, 44.0),
        ),
        (
            "desktop",
            PlatformKind::MacOs,
            1440,
            900,
            SafeAreaInsets::default(),
        ),
    ];
    for (label, platform_kind, vw, vh, safe) in postures.into_iter() {
        ReactiveRuntime::reset();
        let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let tokens: ThemeTokens = theme_state.get_tokens().get();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let route_sig: Signal<String> = Signal::new("/home".to_string());
        let drawer_sig: Signal<bool> = Signal::new(false);
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(vw, vh).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let backend: Box<dyn PlatformBackend> =
            Box::new(HeadlessPlatform::emulating(platform_kind, 2.0, safe));
        let mut app: App = App::with_platform(cfg, backend).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let theme_for_shell: UiThemeState = theme_state.clone();
        let _: NodeId = app.mount(move || {
            let items: Vec<EuvNavItem> = vec![
                EuvNavItem::new("/home".to_string(), "Home".to_string()),
                EuvNavItem::new("/charts".to_string(), "Charts".to_string()),
            ];
            let sb: NodeId = EuvSidebarNav::new(items, route_sig, tokens).mount();
            let body_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1200.0))
            };
            let body: NodeId = view! {
                column {
                    style: body_st
                    text { "Brand Hover Body" }
                }
            };
            let on_brand = move |_: &Event| {
                let _: bool = route_sig.set_if_changed("/home".to_string());
            };
            EuvAppShell::new("Euv Studio".to_string(), sb, body, tokens)
                .theme(theme_for_shell)
                .route(route_sig)
                .drawer_open(drawer_sig)
                .on_brand_click(on_brand)
                .mount()
        });
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let (row_id, badge_rect, row_rect, row_pad, row_rad, badge_cursor, auto_tint_off): (
            NodeId,
            Rect,
            Rect,
            Edges,
            f32,
            CursorIcon,
            bool,
        ) = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Group && a.get_label() == "Euv Studio"
                    }) && let Some(pid) = node.parent_id()
                        && let Some(pnode) = tree.get_node(pid)
                    {
                        return (
                            pid,
                            tree.node_screen_bounds(nid).unwrap_or_default(),
                            tree.node_screen_bounds(pid).unwrap_or_default(),
                            pnode.style_ref().get_layout().get_padding(),
                            pnode.style_ref().get_paint().get_radius().get_top_left(),
                            node.style_ref().get_paint().get_cursor(),
                            pnode
                                .style_ref()
                                .get_paint()
                                .get_disable_auto_interactive_tint(),
                        );
                    }
                }
                (
                    NodeId::default(),
                    Rect::default(),
                    Rect::default(),
                    Edges::all(0.0),
                    0.0,
                    CursorIcon::Default,
                    false,
                )
            },
            (
                NodeId::default(),
                Rect::default(),
                Rect::default(),
                Edges::all(0.0),
                0.0,
                CursorIcon::Default,
                false,
            ),
        );
        assert_ne!(row_id, NodeId::default(), "{label}: brand row missing");
        assert_eq!(
            auto_tint_off,
            label == "desktop",
            "{label}: auto-tint opt-out mismatch"
        );
        assert_eq!(
            badge_cursor,
            CursorIcon::Default,
            "{label}: inner badge must not hijack pointer hover from padded brand row"
        );
        assert!(
            (row_pad.get_top() - SHELL_BRAND_PAD_V).abs() <= 0.1,
            "{label}: pad={row_pad:?}"
        );
        assert!(
            (row_pad.get_bottom() - SHELL_BRAND_PAD_V).abs() <= 0.1,
            "{label}: pad={row_pad:?}"
        );
        assert!(
            (row_pad.get_left() - SHELL_BRAND_PAD_H).abs() <= 0.1,
            "{label}: pad={row_pad:?}"
        );
        assert!(
            (row_pad.get_right() - SHELL_BRAND_PAD_H).abs() <= 0.1,
            "{label}: pad={row_pad:?}"
        );
        assert!(
            (row_rad - geometry.get_radius_md()).abs() <= 0.1,
            "{label}: radius={row_rad}"
        );
        assert!(
            (row_rect.get_height() - SHELL_BRAND_TARGET_HEIGHT).abs() <= 0.5,
            "{label}: brand target height must equal {SHELL_BRAND_TARGET_HEIGHT}, got {row_rect:?}"
        );
        assert!(
            badge_rect.get_y() - row_rect.get_y() >= SHELL_BRAND_PAD_V - 0.5
                && row_rect.bottom() - badge_rect.bottom() >= SHELL_BRAND_PAD_V - 0.5
                && badge_rect.get_x() - row_rect.get_x() >= SHELL_BRAND_PAD_H - 0.5,
            "{label}: emblem must sit symmetrically inside padded brand row: badge={badge_rect:?} row={row_rect:?}"
        );
        let probes: [(&str, Point); 2] = [
            (
                "logo",
                Point::new(
                    badge_rect.get_x() + badge_rect.get_width() * 0.5,
                    badge_rect.get_y() + badge_rect.get_height() * 0.5,
                ),
            ),
            (
                "text",
                Point::new(
                    (row_rect.right() - SHELL_BRAND_PAD_H - 6.0).max(badge_rect.right() + 4.0),
                    row_rect.get_y() + row_rect.get_height() * 0.5,
                ),
            ),
        ];
        for (probe_name, pt) in probes.into_iter() {
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(pt.get_x(), pt.get_y()),
            ));
            let _: FrameStats = app.step_frame().unwrap();
            let hov_bg: Option<Color> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(row_id)
                        .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
                },
                None,
            );
            if label == "desktop" {
                assert!(
                    hov_bg.is_none_or(|c: Color| c.get_alpha() == 0),
                    "{label}/{probe_name}: hovering desktop brand must keep transparent resting background, got {hov_bg:?}"
                );
            } else {
                assert!(
                    hov_bg.is_some_and(|c: Color| c.get_alpha() > 0),
                    "{label}/{probe_name}: hovering brand must fill enclosing padded row, got {hov_bg:?}"
                );
            }
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::mouse(pt.get_x(), pt.get_y()),
            ));
            let _: FrameStats = app.step_frame().unwrap();
            let prs_bg: Option<Color> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(row_id)
                        .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
                },
                None,
            );
            if label == "desktop" {
                assert!(
                    prs_bg.is_none_or(|c: Color| c.get_alpha() == 0),
                    "{label}/{probe_name}: pressing desktop brand must keep transparent resting background, got {prs_bg:?}"
                );
            } else {
                assert!(
                    prs_bg.is_some_and(|c: Color| c.get_alpha() > 0),
                    "{label}/{probe_name}: pressing brand must fill enclosing padded row, got {prs_bg:?}"
                );
            }
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::mouse(pt.get_x(), pt.get_y()),
            ));
            let _: FrameStats = app.step_frame().unwrap();
        }
        let cancel_pt: Point = probes[0].1;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(cancel_pt.get_x(), cancel_pt.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(cancel_pt.get_x(), cancel_pt.get_y()),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let (pressed_node_opt, pressed_bg): (Option<NodeId>, Option<Color>) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    (
                        tree.get_focus().pressed_node(),
                        tree.get_node(row_id)
                            .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color()),
                    )
                },
                (None, None),
            );
        assert_eq!(pressed_node_opt, Some(row_id));
        if label == "desktop" {
            assert!(
                pressed_bg.is_none_or(|c: Color| c.get_alpha() == 0),
                "{label}: pressing desktop brand before cancel must keep transparent resting background, got {pressed_bg:?}"
            );
        } else {
            assert!(
                pressed_bg.is_some_and(|c: Color| c.get_alpha() > 0),
                "{label}: pressing brand before cancel must fill enclosing padded row, got {pressed_bg:?}"
            );
        }
        app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
        let _: FrameStats = app.step_frame().unwrap();
        let (after_pressed_opt, after_bg, after_is_pressed): (Option<NodeId>, Option<Color>, bool) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let row_node: Option<&SceneNode> = tree.get_node(row_id);
                    (
                        tree.get_focus().pressed_node(),
                        row_node
                            .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color()),
                        row_node.is_some_and(|n: &SceneNode| n.get_interaction().get_pressed()),
                    )
                },
                (None, None, true),
            );
        assert!(after_pressed_opt.is_none());
        assert!(!after_is_pressed);
        assert!(
            after_bg.is_none_or(|c: Color| c.get_alpha() == 0),
            "{label}: cancelling brand press must clear row background, got {after_bg:?}"
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse((vw as f32) * 0.5, (vh as f32) * 0.8),
        ));
        let _: FrameStats = app.step_frame().unwrap();
    }
    set_reduced_motion(false);
}

#[test]
fn route_switch_always_reveals_hidden_top_and_bottom_chrome_across_all_triggers() {
    ReactiveRuntime::reset();
    set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/a".to_string());
    let router: EuvRouter = EuvRouter::new("/a");
    let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let router_for_app: EuvRouter = router.clone();
    let router_sync: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/a".to_string(), "PageA".to_string()),
            EuvNavItem::new("/b".to_string(), "PageB".to_string()),
            EuvNavItem::new("/c".to_string(), "PageC".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bnav: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        let r_push: EuvRouter = router_sync.clone();
        let r_path: Signal<String> = router_sync.get_current_path();
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let target: String = route_sig.get();
                if r_push.get_current_path().get_untracked() != target {
                    r_push.push(&target);
                }
            });
            Effect::new(move || {
                let rp: String = r_path.get();
                if route_sig.get_untracked() != rp {
                    let _: bool = route_sig.set_if_changed(rp);
                }
            })
        });
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_for_app.outlet(move |matched: &EuvRouteMatch| {
                    let label: String = format!("Route {}", matched.get_path());
                    let body_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(2600.0))
                    };
                    view! {
                        column {
                            style: body_st
                            text { { label } }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outlet, sync_scope);
            },
            (),
        );
        EuvAppShell::new("Euv Studio".to_string(), sb, outlet, tokens)
            .route(route_sig)
            .page_padding(page_pad)
            .bottom_nav(bnav)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    fn inspect_chrome(app_ref: &App) -> (bool, bool, f32) {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut top_vis: bool = false;
                let mut bot_vis: bool = false;
                let mut active_scroll_y: f32 = 0.0;
                for (idx, n) in tree.get_nodes().iter().enumerate() {
                    if !n.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    let lay: LayoutStyle = n.style_ref().get_layout();
                    let paint: PaintStyle = n.style_ref().get_paint();
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() == Display::Flex
                        && paint.get_pointer_events() == PointerEvents::Auto
                        && paint.get_opacity() > 0.5
                        && tree.is_node_visible(nid)
                        && tree.node_screen_bounds(nid).is_some_and(|b: Rect| {
                            b.get_y() <= 1.0
                                && b.get_height() >= MOBILE_HEADER_HEIGHT - 1.0
                                && b.get_height() <= 120.0
                        })
                    {
                        top_vis = true;
                    }
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_position() == Position::Fixed
                        && lay.get_display() == Display::Flex
                        && paint.get_pointer_events() == PointerEvents::Auto
                        && paint.get_opacity() > 0.5
                        && tree.is_node_visible(nid)
                        && tree
                            .node_screen_bounds(nid)
                            .is_some_and(|b: Rect| b.get_y() > 500.0 && b.get_height() >= 48.0)
                    {
                        bot_vis = true;
                    }
                    if matches!(n.get_kind(), NodeKind::ScrollView)
                        && lay.get_display() != Display::None
                        && lay.get_z_index() != Z_INDEX_CHROME
                        && tree.is_node_visible(nid)
                    {
                        active_scroll_y = n.get_layout_box().get_scroll_offset().get_y();
                    }
                }
                (top_vis, bot_vis, active_scroll_y)
            },
            (false, false, 0.0),
        )
    }
    let (init_top, init_bot, init_sy): (bool, bool, f32) = inspect_chrome(&app);
    assert!(init_top && init_bot && init_sy <= 0.5);
    let _: bool = route_sig.set_if_changed("/b".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..4usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let (hid_top, hid_bot, b_sy): (bool, bool, f32) = inspect_chrome(&app);
    assert!(
        !hid_top && !hid_bot && b_sy > 60.0,
        "scrolling down on /b must hide both chrome bars: top={hid_top} bot={hid_bot} sy={b_sy}"
    );
    let _: bool = route_sig.set_if_changed("/a".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (back_a_top, back_a_bot, a_sy): (bool, bool, f32) = inspect_chrome(&app);
    assert!(
        back_a_top && back_a_bot && a_sy <= 0.5,
        "switching back to /a (scroll_y=0) via route signal must reveal BOTH top and bottom bars: top={back_a_top} bot={back_a_bot} sy={a_sy}"
    );
    let _: bool = route_sig.set_if_changed("/c".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..4usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let (hid_c_top, hid_c_bot, _): (bool, bool, f32) = inspect_chrome(&app);
    assert!(!hid_c_top && !hid_c_bot);
    let _: bool = router.back();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (back_router_top, back_router_bot, _): (bool, bool, f32) = inspect_chrome(&app);
    assert!(
        back_router_top && back_router_bot,
        "router.back() must reveal BOTH top and bottom chrome bars"
    );
    let mut tracker: ChromeScrollAutoHideState = ChromeScrollAutoHideState::default();
    let probe_node: NodeId = NodeId::new(1, 1);
    assert_eq!(
        tracker.on_scroll(probe_node, 100.0, 32.0, false),
        Some(true)
    );
    assert_eq!(tracker.on_scroll(probe_node, 0.0, 0.0, true), Some(false));
    set_reduced_motion(false);
}

#[test]
fn active_touch_fling_route_switch_cancels_inertia_and_keeps_chrome_revealed() {
    ReactiveRuntime::reset();
    set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let router: EuvRouter = EuvRouter::new("/").with_default_retention(PageRetention::Freeze);
    let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let router_for_app: EuvRouter = router.clone();
    let router_sync: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bnav: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        let r_push: EuvRouter = router_sync.clone();
        let r_path: Signal<String> = router_sync.get_current_path();
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let target: String = route_sig.get();
                if r_push.get_current_path().get_untracked() != target {
                    r_push.push(&target);
                }
            });
            Effect::new(move || {
                let rp: String = r_path.get();
                if route_sig.get_untracked() != rp {
                    let _: bool = route_sig.set_if_changed(rp);
                }
            })
        });
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_for_app.outlet(move |matched: &EuvRouteMatch| {
                    let label: String = format!("Route {}", matched.get_path());
                    let body_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(3200.0))
                    };
                    view! {
                        column {
                            style: body_st
                            text { { label } }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outlet, sync_scope);
            },
            (),
        );
        EuvAppShell::new("Euv Studio".to_string(), sb, outlet, tokens)
            .route(route_sig)
            .page_padding(page_pad)
            .bottom_nav(bnav)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    for _ in 0..4usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: bool = route_sig.set_if_changed("/markdown".to_string());
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let mut touch_y: f32 = 680.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(41, 195.0, touch_y),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..12usize {
        touch_y -= 28.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(41, 195.0, touch_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(41, 195.0, touch_y),
    ));
    for _ in 0..3usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let fling_speed_before_switch: f32 = app
        .get_scroll_velocity()
        .get_x()
        .hypot(app.get_scroll_velocity().get_y());
    assert!(
        fling_speed_before_switch > 100.0,
        "expected active touch fling before route switch, got speed={fling_speed_before_switch}"
    );
    let _: bool = route_sig.set_if_changed("/".to_string());
    for _ in 0..45usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (top_vis, bot_vis, active_scroll_y): (bool, bool, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut top_ok: bool = false;
            let mut bot_ok: bool = false;
            let mut scroll_y: f32 = -1.0;
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if !n.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                let lay: LayoutStyle = n.style_ref().get_layout();
                let paint: PaintStyle = n.style_ref().get_paint();
                if lay.get_z_index() == Z_INDEX_CHROME
                    && lay.get_display() == Display::Flex
                    && paint.get_pointer_events() == PointerEvents::Auto
                    && paint.get_opacity() > 0.85
                    && tree.is_node_interactive(nid)
                {
                    if tree.node_screen_bounds(nid).is_some_and(|b: Rect| {
                        b.get_y() <= 1.0
                            && b.get_height() >= MOBILE_HEADER_HEIGHT - 1.0
                            && b.get_height() <= 120.0
                    }) {
                        top_ok = true;
                    }
                    if lay.get_position() == Position::Fixed
                        && tree
                            .node_screen_bounds(nid)
                            .is_some_and(|b: Rect| b.get_y() > 500.0 && b.get_height() >= 48.0)
                    {
                        bot_ok = true;
                    }
                }
                if matches!(n.get_kind(), NodeKind::ScrollView)
                    && lay.get_z_index() != Z_INDEX_CHROME
                    && tree.is_node_interactive(nid)
                {
                    scroll_y = n.get_layout_box().get_scroll_offset().get_y();
                }
            }
            (top_ok, bot_ok, scroll_y)
        },
        (false, false, -1.0),
    );
    let fling_speed_after: f32 = app
        .get_scroll_velocity()
        .get_x()
        .hypot(app.get_scroll_velocity().get_y());
    assert!(
        fling_speed_after <= 0.01,
        "route switch must immediately cancel departing fling inertia, got speed={fling_speed_after}"
    );
    assert!(
        (0.0..=0.5).contains(&active_scroll_y),
        "destination route / must stay at scroll_y=0 with zero leaked inertia, got {active_scroll_y}"
    );
    assert!(
        top_vis && bot_vis,
        "both top and bottom navbars must remain permanently visible after mid-fling route switch: top={top_vis} bot={bot_vis}"
    );
    ReactiveRuntime::reset();
}

#[test]
fn route_switch_chrome_reveal_preserves_bottom_nav_indicator_transition() {
    ReactiveRuntime::reset();
    set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let router: EuvRouter = EuvRouter::new("/").with_default_retention(PageRetention::Freeze);
    let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(951, 669).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(0.0, 82.0, 21.0, 0.0),
    ));
    let bnav_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bnav_write: Rc<Cell<NodeId>> = Rc::clone(&bnav_cell);
    let router_for_app: EuvRouter = router.clone();
    let router_sync: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
            EuvNavItem::new("/charts".to_string(), "Charts".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bnav: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        bnav_write.set(bnav);
        let r_push: EuvRouter = router_sync.clone();
        let r_path: Signal<String> = router_sync.get_current_path();
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let target: String = route_sig.get();
                if r_push.get_current_path().get_untracked() != target {
                    r_push.push(&target);
                }
            });
            Effect::new(move || {
                let rp: String = r_path.get();
                if route_sig.get_untracked() != rp {
                    let _: bool = route_sig.set_if_changed(rp);
                }
            })
        });
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_for_app.outlet(move |matched: &EuvRouteMatch| {
                    let label: String = format!("Route {}", matched.get_path());
                    let body_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(2800.0))
                    };
                    view! {
                        column {
                            style: body_st
                            text { { label } }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outlet, sync_scope);
            },
            (),
        );
        EuvAppShell::new("Euv Studio".to_string(), sb, outlet, tokens)
            .route(route_sig)
            .page_padding(page_pad)
            .bottom_nav(bnav)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    for _ in 0..4usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: bool = route_sig.set_if_changed("/markdown".to_string());
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(500.0, 340.0),
    ));
    for _ in 0..6usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let top_hidden_before_switch: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if !n.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                let lay: LayoutStyle = n.style_ref().get_layout();
                let paint: PaintStyle = n.style_ref().get_paint();
                if lay.get_z_index() == Z_INDEX_CHROME
                    && lay.get_display() == Display::Flex
                    && paint.get_pointer_events() == PointerEvents::Auto
                    && paint.get_opacity() > 0.5
                    && tree.is_node_interactive(nid)
                    && tree.node_screen_bounds(nid).is_some_and(|b: Rect| {
                        b.get_y() <= 1.0
                            && b.get_height() >= MOBILE_HEADER_HEIGHT - 1.0
                            && b.get_height() <= 120.0
                    })
                {
                    return false;
                }
            }
            true
        },
        false,
    );
    assert!(
        top_hidden_before_switch,
        "scrolling /markdown must auto-hide topbar before testing chrome-reveal pill transition"
    );
    let _: bool = route_sig.set_if_changed("/".to_string());
    for _ in 0..45usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let bnav_id: NodeId = bnav_cell.get();
    let (ind_tx, ind_ty, ind_y, home_y, docs_y, top_vis): (f32, f32, f32, f32, f32, bool) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut children: Vec<NodeId> = Vec::new();
                children.extend(tree.children_iter(bnav_id));
                let track: NodeId = children[0];
                let home_slot: NodeId = children[1];
                let docs_slot: NodeId = children[2];
                let mut track_kids: Vec<NodeId> = Vec::new();
                track_kids.extend(tree.children_iter(track));
                let slot_anchor: NodeId = track_kids[1];
                let indicator: NodeId = tree.children_iter(slot_anchor).next().unwrap();
                let tr: Transform2D = tree
                    .get_node(indicator)
                    .map(|n: &SceneNode| n.style_ref().get_paint().get_transform())
                    .unwrap_or_default();
                let ind_rect: Rect = tree.node_screen_bounds(indicator).unwrap_or_default();
                let home_rect: Rect = tree.node_screen_bounds(home_slot).unwrap_or_default();
                let docs_rect: Rect = tree.node_screen_bounds(docs_slot).unwrap_or_default();
                let mut top_ok: bool = false;
                for (idx, n) in tree.get_nodes().iter().enumerate() {
                    if !n.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    let lay: LayoutStyle = n.style_ref().get_layout();
                    let paint: PaintStyle = n.style_ref().get_paint();
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() == Display::Flex
                        && paint.get_pointer_events() == PointerEvents::Auto
                        && paint.get_opacity() > 0.85
                        && tree.is_node_interactive(nid)
                        && tree.node_screen_bounds(nid).is_some_and(|b: Rect| {
                            b.get_y() <= 1.0
                                && b.get_height() >= MOBILE_HEADER_HEIGHT - 1.0
                                && b.get_height() <= 120.0
                        })
                    {
                        top_ok = true;
                    }
                }
                (
                    tr.get_translate_x(),
                    tr.get_translate_y(),
                    ind_rect.get_y(),
                    home_rect.get_y(),
                    docs_rect.get_y(),
                    top_ok,
                )
            },
            (999.0, 999.0, -1.0, -1.0, -1.0, false),
        );
    assert!(
        top_vis,
        "topbar must reveal cleanly after scrolled /markdown -> / switch on iPhone Duo posture"
    );
    assert!(
        ind_tx.abs() <= 0.5 && ind_ty.abs() <= 0.5,
        "EuvBottomNav active indicator must finish sliding to (0, 0) instead of freezing: tx={ind_tx} ty={ind_ty}"
    );
    assert!(
        (ind_y - home_y).abs() <= 6.0 && (ind_y - docs_y).abs() > 20.0,
        "indicator pill must align over Home ({home_y}) and never stay stranded on Docs ({docs_y}): ind_y={ind_y}"
    );
    ReactiveRuntime::reset();
}

#[test]
fn app_shell_hides_mobile_bottom_nav_while_soft_keyboard_visible_and_restores_on_hide() {
    ReactiveRuntime::reset();
    set_reduced_motion(true);
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(390, 844)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("mobile keyboard shell app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let nav_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nav_capture: Rc<Cell<NodeId>> = Rc::clone(&nav_slot);
    let _: NodeId = app.mount(move || {
        let sidebar_node: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Home".to_string())]
                active_route: route_sig
                tokens: tokens
            }
        };
        let bottom_nav_node: NodeId = view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()).section("H"),
                    EuvNavItem::new("/forms".to_string(), "Forms".to_string()).section("F"),
                ]
                active_route: route_sig
                tokens: tokens
            }
        };
        nav_capture.set(bottom_nav_node);
        let body_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let main_node: NodeId = view! {
            column {
                style: body_style
                text { "Forms" }
            }
        };
        view! {
            EuvAppShell {
                brand: "Euv Studio".to_string()
                sidebar: sidebar_node
                main_content: main_node
                tokens: tokens
                bottom_nav: bottom_nav_node
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let _: FrameStats = app.step_frame().expect("settled frame");
    let read_host_state: fn(&App, NodeId) -> (Display, PointerEvents, f32) =
        |target_app: &App, nav_id: NodeId| -> (Display, PointerEvents, f32) {
            target_app.get_scene().with_read(
                |tree: &SceneTree| {
                    let host_id: NodeId = tree
                        .get_node(nav_id)
                        .and_then(SceneNode::parent_id)
                        .expect("bottom_bar_host parent");
                    let host_node: &SceneNode = tree.get_node(host_id).expect("host node");
                    let disp: Display = host_node.style_ref().get_layout().get_display();
                    let pe: PointerEvents = host_node.style_ref().get_paint().get_pointer_events();
                    let height_px: f32 = tree
                        .node_screen_bounds(host_id)
                        .map(|rect_val: Rect| rect_val.get_height())
                        .unwrap_or(0.0);
                    (disp, pe, height_px)
                },
                (Display::None, PointerEvents::None, 0.0),
            )
        };
    let (init_disp, init_pe, init_h): (Display, PointerEvents, f32) =
        read_host_state(&app, nav_slot.get());
    assert_eq!(init_disp, Display::Flex);
    assert_eq!(init_pe, PointerEvents::Auto);
    assert!(init_h >= 40.0);
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 320.0,
    });
    let _: FrameStats = app.step_frame().expect("keyboard open frame 1");
    let _: FrameStats = app.step_frame().expect("keyboard open frame 2");
    let (kb_disp, kb_pe, _): (Display, PointerEvents, f32) = read_host_state(&app, nav_slot.get());
    assert_eq!(kb_disp, Display::None);
    assert_eq!(kb_pe, PointerEvents::None);
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    let _: FrameStats = app.step_frame().expect("keyboard hide frame 1");
    let _: FrameStats = app.step_frame().expect("keyboard hide frame 2");
    let (restored_disp, restored_pe, restored_h): (Display, PointerEvents, f32) =
        read_host_state(&app, nav_slot.get());
    assert_eq!(restored_disp, Display::Flex);
    assert_eq!(restored_pe, PointerEvents::Auto);
    assert!(restored_h >= 40.0);
    ReactiveRuntime::reset();
}

fn empty_chrome_snapshot() -> ChromeNodeSnapshot {
    ChromeNodeSnapshot {
        display: Display::None,
        pointer_events: PointerEvents::None,
        opacity: 0.0,
        transform: Transform2D::default(),
        has_transition: false,
        visible: false,
        interactive: false,
    }
}

fn capture_chrome_node_snapshot(tree: &SceneTree, node_id: NodeId) -> ChromeNodeSnapshot {
    let has_transition: bool = tree
        .get_transitions()
        .iter()
        .any(|transition: &NodeTransition| transition.get_node() == node_id);
    let visible: bool = tree.is_node_visible(node_id);
    let interactive: bool = tree.is_node_interactive(node_id);
    tree.get_node(node_id)
        .map(|node_ref: &SceneNode| {
            let lay: LayoutStyle = node_ref.style_ref().get_layout();
            let paint: PaintStyle = node_ref.style_ref().get_paint();
            ChromeNodeSnapshot {
                display: lay.get_display(),
                pointer_events: paint.get_pointer_events(),
                opacity: paint.get_opacity(),
                transform: paint.get_transform(),
                has_transition,
                visible,
                interactive,
            }
        })
        .unwrap_or(ChromeNodeSnapshot {
            display: Display::None,
            pointer_events: PointerEvents::None,
            opacity: 0.0,
            transform: Transform2D::default(),
            has_transition,
            visible,
            interactive,
        })
}

fn find_mobile_chrome_nodes(app_ref: &App, bnav_id: NodeId) -> (NodeId, NodeId, NodeId) {
    app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            let bot_host: NodeId = tree
                .get_node(bnav_id)
                .and_then(SceneNode::parent_id)
                .expect("bottom_bar_host parent");
            let mut top_bar_chrome: NodeId = NodeId::default();
            for (idx, node_ref) in tree.get_nodes().iter().enumerate() {
                if !node_ref.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node_ref.get_generation());
                let lay: LayoutStyle = node_ref.style_ref().get_layout();
                if lay.get_z_index() == Z_INDEX_CHROME
                    && lay.get_display() == Display::Flex
                    && lay.get_position() != Position::Fixed
                    && tree.child_count(nid) == 2
                {
                    top_bar_chrome = nid;
                    break;
                }
            }
            assert_ne!(
                top_bar_chrome,
                NodeId::default(),
                "expected active mobile top_bar_chrome node"
            );
            let top_portal: NodeId = tree
                .get_node(top_bar_chrome)
                .and_then(SceneNode::parent_id)
                .expect("top_chrome_portal parent");
            (top_portal, top_bar_chrome, bot_host)
        },
        (NodeId::default(), NodeId::default(), NodeId::default()),
    )
}

fn read_chrome_pair(
    app_ref: &App,
    top_bar_id: NodeId,
    bot_host_id: NodeId,
) -> (ChromeNodeSnapshot, ChromeNodeSnapshot) {
    app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            (
                capture_chrome_node_snapshot(tree, top_bar_id),
                capture_chrome_node_snapshot(tree, bot_host_id),
            )
        },
        (empty_chrome_snapshot(), empty_chrome_snapshot()),
    )
}

fn assert_chrome_settled_visible(snap: ChromeNodeSnapshot, label: &str) {
    assert_eq!(
        snap.display,
        Display::Flex,
        "{label}: expected Display::Flex"
    );
    assert_eq!(
        snap.pointer_events,
        PointerEvents::Auto,
        "{label}: expected PointerEvents::Auto"
    );
    assert!(
        (snap.opacity - 1.0).abs() <= 0.001,
        "{label}: expected opacity == 1.0, got {}",
        snap.opacity
    );
    assert_eq!(
        snap.transform,
        Transform2D::default(),
        "{label}: expected identity Transform2D, got {:?}",
        snap.transform
    );
    assert!(
        !snap.has_transition,
        "{label}: expected zero pending reveal/hide transition"
    );
    assert!(snap.visible, "{label}: expected is_node_visible == true");
    assert!(
        snap.interactive,
        "{label}: expected is_node_interactive == true"
    );
}

fn scroll_mobile_page_to_hide_chrome(
    target_app: &mut App,
    wid: WindowId,
    top_bar_id: NodeId,
    bot_host_id: NodeId,
) {
    target_app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..5usize {
        target_app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
        let _: FrameStats = target_app.step_game_frame(1.0 / 60.0).unwrap();
    }
    for _ in 0..30usize {
        let _: FrameStats = target_app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (top_snap, bot_snap): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(target_app, top_bar_id, bot_host_id);
    assert_eq!(top_snap.display, Display::None);
    assert_eq!(bot_snap.display, Display::None);
}

fn assert_latest_builder_record(
    records: &RefCell<Vec<BuilderChromeRecord>>,
    expected_path: &str,
    trigger_label: &str,
) {
    let guard: Ref<'_, Vec<BuilderChromeRecord>> = records.borrow();
    let latest: &BuilderChromeRecord = guard.last().expect("destination builder snapshot recorded");
    assert_eq!(latest.path.as_str(), expected_path, "{trigger_label}: path");
    assert_eq!(
        latest.portal_display,
        Display::Flex,
        "{trigger_label}: top_chrome_portal must be Display::Flex before destination builds"
    );
    assert_eq!(
        latest.portal_pointer_events,
        PointerEvents::Auto,
        "{trigger_label}: top_chrome_portal must be PointerEvents::Auto before destination builds"
    );
    assert_chrome_settled_visible(latest.top, &format!("{trigger_label} top_bar_chrome"));
    assert_chrome_settled_visible(latest.bottom, &format!("{trigger_label} bottom_bar_host"));
}

#[test]
fn route_switch_pre_reveals_top_and_bottom_chrome_before_destination_builder_executes() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/a".to_string());
    let router: EuvRouter = EuvRouter::new("/a").with_default_retention(PageRetention::Destroy);
    let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let bnav_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bnav_write: Rc<Cell<NodeId>> = Rc::clone(&bnav_cell);
    let top_portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let top_bar_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bot_host_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let top_portal_read: Rc<Cell<NodeId>> = Rc::clone(&top_portal_cell);
    let top_bar_read: Rc<Cell<NodeId>> = Rc::clone(&top_bar_cell);
    let bot_host_read: Rc<Cell<NodeId>> = Rc::clone(&bot_host_cell);
    let builder_snapshots: Rc<RefCell<Vec<BuilderChromeRecord>>> =
        Rc::new(RefCell::new(Vec::new()));
    let builder_snaps_write: Rc<RefCell<Vec<BuilderChromeRecord>>> = Rc::clone(&builder_snapshots);
    let router_for_app: EuvRouter = router.clone();
    let router_sync: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/a".to_string(), "PageA".to_string()),
            EuvNavItem::new("/b".to_string(), "PageB".to_string()),
            EuvNavItem::new("/c".to_string(), "PageC".to_string()),
            EuvNavItem::new("/d".to_string(), "PageD".to_string()),
            EuvNavItem::new("/e".to_string(), "PageE".to_string()),
            EuvNavItem::new("/f".to_string(), "PageF".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bnav: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        bnav_write.set(bnav);
        let r_push: EuvRouter = router_sync.clone();
        let r_path: Signal<String> = router_sync.get_current_path();
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let target: String = route_sig.get();
                if r_push.get_current_path().get_untracked() != target {
                    r_push.push(&target);
                }
            });
            Effect::new(move || {
                let rp: String = r_path.get();
                if route_sig.get_untracked() != rp {
                    let _: bool = route_sig.set_if_changed(rp);
                }
            })
        });
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_for_app.outlet(move |matched: &EuvRouteMatch| {
                    let top_id: NodeId = top_bar_read.get();
                    let bot_id: NodeId = bot_host_read.get();
                    let portal_id: NodeId = top_portal_read.get();
                    if top_id != NodeId::default() && bot_id != NodeId::default() {
                        let record: BuilderChromeRecord = Context::current().get_scene().with_read(
                            |tree: &SceneTree| {
                                let (p_disp, p_pe): (Display, PointerEvents) = tree
                                    .get_node(portal_id)
                                    .map(|n: &SceneNode| {
                                        (
                                            n.style_ref().get_layout().get_display(),
                                            n.style_ref().get_paint().get_pointer_events(),
                                        )
                                    })
                                    .unwrap_or((Display::None, PointerEvents::None));
                                BuilderChromeRecord {
                                    path: matched.get_path().clone(),
                                    portal_display: p_disp,
                                    portal_pointer_events: p_pe,
                                    top: capture_chrome_node_snapshot(tree, top_id),
                                    bottom: capture_chrome_node_snapshot(tree, bot_id),
                                }
                            },
                            BuilderChromeRecord {
                                path: matched.get_path().clone(),
                                portal_display: Display::None,
                                portal_pointer_events: PointerEvents::None,
                                top: empty_chrome_snapshot(),
                                bottom: empty_chrome_snapshot(),
                            },
                        );
                        if let Ok(mut list) = builder_snaps_write.try_borrow_mut() {
                            list.push(record);
                        }
                    }
                    let label: String = format!("Route {}", matched.get_path());
                    let body_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(2800.0))
                    };
                    view! {
                        column {
                            style: body_st
                            text { { label } }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outlet, sync_scope);
            },
            (),
        );
        EuvAppShell::new("Euv Studio".to_string(), sb, outlet, tokens)
            .route(route_sig)
            .page_padding(page_pad)
            .bottom_nav(bnav)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    for _ in 0..3usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (top_portal_id, top_bar_id, bot_host_id): (NodeId, NodeId, NodeId) =
        find_mobile_chrome_nodes(&app, bnav_cell.get());
    top_portal_cell.set(top_portal_id);
    top_bar_cell.set(top_bar_id);
    bot_host_cell.set(bot_host_id);
    let baseline_pad: Edges = page_pad.get_untracked();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    router.push("/b");
    assert_latest_builder_record(&builder_snapshots, "/b", "router.push(/b)");
    assert_eq!(page_pad.get_untracked(), baseline_pad);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let backed: bool = router.back();
    assert!(backed);
    assert_latest_builder_record(&builder_snapshots, "/a", "router.back()");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let forwarded: bool = router.forward();
    assert!(forwarded);
    assert_latest_builder_record(&builder_snapshots, "/b", "router.forward()");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    router.replace("/c");
    assert_latest_builder_record(&builder_snapshots, "/c", "router.replace(/c)");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let _: bool = route_sig.set_if_changed("/d".to_string());
    assert_latest_builder_record(&builder_snapshots, "/d", "route_sig.set(/d)");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let _: bool = router.get_current_path().set_if_changed("/e".to_string());
    assert_latest_builder_record(&builder_snapshots, "/e", "router.current_path.set(/e)");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..4usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    router.push("/f");
    assert_latest_builder_record(
        &builder_snapshots,
        "/f",
        "mid-hide-transition router.push(/f)",
    );
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let sys_backed: bool = router.handle_system_back();
    assert!(sys_backed);
    assert_latest_builder_record(&builder_snapshots, "/d", "router.handle_system_back()");
    assert_eq!(page_pad.get_untracked(), baseline_pad);
    ReactiveRuntime::reset();
}

#[test]
fn horizontal_swipe_drag_pre_reveals_chrome_before_route_commits_and_ignores_invalid_boundary() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/a".to_string());
    let router: EuvRouter = EuvRouter::new("/a").with_default_retention(PageRetention::Freeze);
    let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let route_order: Vec<String> = vec!["/a".to_string(), "/b".to_string(), "/c".to_string()];
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let bnav_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bnav_write: Rc<Cell<NodeId>> = Rc::clone(&bnav_cell);
    let top_bar_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bot_host_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let top_bar_read: Rc<Cell<NodeId>> = Rc::clone(&top_bar_cell);
    let bot_host_read: Rc<Cell<NodeId>> = Rc::clone(&bot_host_cell);
    let preview_builder_snaps: Rc<RefCell<Vec<BuilderChromeRecord>>> =
        Rc::new(RefCell::new(Vec::new()));
    let preview_snaps_write: Rc<RefCell<Vec<BuilderChromeRecord>>> =
        Rc::clone(&preview_builder_snaps);
    let router_for_app: EuvRouter = router.clone();
    let router_sync: EuvRouter = router.clone();
    let order_for_outlet: Vec<String> = route_order.clone();
    let order_for_shell: Vec<String> = route_order;
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/a".to_string(), "PageA".to_string()),
            EuvNavItem::new("/b".to_string(), "PageB".to_string()),
            EuvNavItem::new("/c".to_string(), "PageC".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bnav: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        bnav_write.set(bnav);
        let r_push: EuvRouter = router_sync.clone();
        let r_path: Signal<String> = router_sync.get_current_path();
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let target: String = route_sig.get();
                if r_push.get_current_path().get_untracked() != target {
                    r_push.push(&target);
                }
            });
            Effect::new(move || {
                let rp: String = r_path.get();
                if route_sig.get_untracked() != rp {
                    let _: bool = route_sig.set_if_changed(rp);
                }
            })
        });
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_for_app.outlet(move |matched: &EuvRouteMatch| {
                    let top_id: NodeId = top_bar_read.get();
                    let bot_id: NodeId = bot_host_read.get();
                    if top_id != NodeId::default() && bot_id != NodeId::default() {
                        let record: BuilderChromeRecord = Context::current().get_scene().with_read(
                            |tree: &SceneTree| BuilderChromeRecord {
                                path: matched.get_path().clone(),
                                portal_display: Display::Flex,
                                portal_pointer_events: PointerEvents::Auto,
                                top: capture_chrome_node_snapshot(tree, top_id),
                                bottom: capture_chrome_node_snapshot(tree, bot_id),
                            },
                            BuilderChromeRecord {
                                path: matched.get_path().clone(),
                                portal_display: Display::None,
                                portal_pointer_events: PointerEvents::None,
                                top: empty_chrome_snapshot(),
                                bottom: empty_chrome_snapshot(),
                            },
                        );
                        if let Ok(mut list) = preview_snaps_write.try_borrow_mut() {
                            list.push(record);
                        }
                    }
                    let label: String = format!("Swipe {}", matched.get_path());
                    let body_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(2800.0))
                    };
                    view! {
                        column {
                            style: body_st
                            text { { label } }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_route_order(order_for_outlet);
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outlet, sync_scope);
            },
            (),
        );
        EuvAppShell::new("Euv Studio".to_string(), sb, outlet, tokens)
            .route(route_sig)
            .page_padding(page_pad)
            .bottom_nav(bnav)
            .swipe_routes(order_for_shell)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    for _ in 0..3usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (_, top_bar_id, bot_host_id): (NodeId, NodeId, NodeId) =
        find_mobile_chrome_nodes(&app, bnav_cell.get());
    top_bar_cell.set(top_bar_id);
    bot_host_cell.set(bot_host_id);
    let swipe_drag_sig: Signal<f32> = app.get_context().get_swipe_drag_offset();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let _: bool = swipe_drag_sig.set(24.0);
    let (bound_top, bound_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_eq!(
        bound_top.display,
        Display::None,
        "invalid right overscroll on first route must keep top bar hidden"
    );
    assert_eq!(
        bound_bot.display,
        Display::None,
        "invalid right overscroll on first route must keep bottom bar hidden"
    );
    let _: bool = swipe_drag_sig.set(0.0);
    let _: bool = swipe_drag_sig.set(-16.0);
    assert_eq!(route_sig.get_untracked().as_str(), "/a");
    assert_eq!(router.get_current_path().get_untracked().as_str(), "/a");
    let (drag_top, drag_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(drag_top, "swipe_drag_sig(-16.0) top_bar_chrome");
    assert_chrome_settled_visible(drag_bot, "swipe_drag_sig(-16.0) bottom_bar_host");
    let preview_guard: Ref<'_, Vec<BuilderChromeRecord>> = preview_builder_snaps.borrow();
    let preview_rec: &BuilderChromeRecord = preview_guard
        .last()
        .expect("adjacent /b preview builder ran");
    assert_eq!(preview_rec.path.as_str(), "/b");
    assert_chrome_settled_visible(preview_rec.top, "drag preview /b builder top_bar_chrome");
    assert_chrome_settled_visible(
        preview_rec.bottom,
        "drag preview /b builder bottom_bar_host",
    );
    drop(preview_guard);
    let _: bool = swipe_drag_sig.set(0.0);
    for _ in 0..25usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    router.push("/c");
    for _ in 0..25usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let _: bool = swipe_drag_sig.set(-24.0);
    let (end_bound_top, end_bound_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_eq!(
        end_bound_top.display,
        Display::None,
        "invalid left overscroll on last route must keep top bar hidden"
    );
    assert_eq!(
        end_bound_bot.display,
        Display::None,
        "invalid left overscroll on last route must keep bottom bar hidden"
    );
    let _: bool = swipe_drag_sig.set(0.0);
    let _: bool = swipe_drag_sig.set(16.0);
    assert_eq!(route_sig.get_untracked().as_str(), "/c");
    let (back_drag_top, back_drag_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(back_drag_top, "swipe_drag_sig(+16.0) on /c top");
    assert_chrome_settled_visible(back_drag_bot, "swipe_drag_sig(+16.0) on /c bot");
    ReactiveRuntime::reset();
}

#[test]
fn standalone_shell_swipe_drag_and_swipe_gesture_pre_reveal_chrome_without_router() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/a".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let bnav_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bnav_write: Rc<Cell<NodeId>> = Rc::clone(&bnav_cell);
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/a".to_string(), "PageA".to_string()),
            EuvNavItem::new("/b".to_string(), "PageB".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bnav: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        bnav_write.set(bnav);
        let body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(2800.0))
        };
        let body: NodeId = view! {
            column {
                style: body_st
                text { "Standalone Body" }
            }
        };
        EuvAppShell::new("Feed".to_string(), sb, body, tokens)
            .route(route_sig)
            .bottom_nav(bnav)
            .swipe_routes(vec!["/a".to_string(), "/b".to_string()])
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    for _ in 0..3usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (_, top_bar_id, bot_host_id): (NodeId, NodeId, NodeId) =
        find_mobile_chrome_nodes(&app, bnav_cell.get());
    let swipe_drag_sig: Signal<f32> = app.get_context().get_swipe_drag_offset();
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let _: bool = swipe_drag_sig.set(24.0);
    let (overscroll_top, overscroll_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_eq!(overscroll_top.display, Display::None);
    assert_eq!(overscroll_bot.display, Display::None);
    let _: bool = swipe_drag_sig.set(0.0);
    let _: bool = swipe_drag_sig.set(-14.0);
    assert_eq!(route_sig.get_untracked().as_str(), "/a");
    let (drag_top, drag_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(drag_top, "standalone swipe drag top");
    assert_chrome_settled_visible(drag_bot, "standalone swipe drag bot");
    let _: bool = swipe_drag_sig.set(0.0);
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    let gesture_sig: Signal<Option<GestureEvent>> = app.get_context().get_gesture();
    let mut swipe_left_event: GestureEvent = GestureEvent::default();
    let _: &mut GestureEvent = swipe_left_event
        .set_kind(GestureEventKind::SwipeLeft)
        .set_origin(Point::new(300.0, 420.0))
        .set_delta(Point::new(-160.0, 0.0))
        .set_sequence(1);
    let _: bool = gesture_sig.set(Some(swipe_left_event));
    assert_eq!(route_sig.get_untracked().as_str(), "/b");
    let (gest_top, gest_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(gest_top, "standalone SwipeLeft top");
    assert_chrome_settled_visible(gest_bot, "standalone SwipeLeft bot");
    ReactiveRuntime::reset();
}

#[test]
fn chrome_pre_reveal_respects_fullscreen_soft_keyboard_and_keeps_same_page_scroll_animation() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/a".to_string());
    let router: EuvRouter = EuvRouter::new("/a").with_default_retention(PageRetention::Freeze);
    let page_pad: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let route_order: Vec<String> = vec!["/a".to_string(), "/b".to_string(), "/c".to_string()];
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let bnav_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bnav_write: Rc<Cell<NodeId>> = Rc::clone(&bnav_cell);
    let router_for_app: EuvRouter = router.clone();
    let router_sync: EuvRouter = router.clone();
    let order_for_outlet: Vec<String> = route_order.clone();
    let order_for_shell: Vec<String> = route_order;
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/a".to_string(), "PageA".to_string()),
            EuvNavItem::new("/b".to_string(), "PageB".to_string()),
            EuvNavItem::new("/c".to_string(), "PageC".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bnav: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        bnav_write.set(bnav);
        let r_push: EuvRouter = router_sync.clone();
        let r_path: Signal<String> = router_sync.get_current_path();
        let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                let target: String = route_sig.get();
                if r_push.get_current_path().get_untracked() != target {
                    r_push.push(&target);
                }
            });
            Effect::new(move || {
                let rp: String = r_path.get();
                if route_sig.get_untracked() != rp {
                    let _: bool = route_sig.set_if_changed(rp);
                }
            })
        });
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_for_app.outlet(move |matched: &EuvRouteMatch| {
                    let label: String = format!("Guard {}", matched.get_path());
                    let body_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(2800.0))
                    };
                    view! {
                        column {
                            style: body_st
                            text { { label } }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_route_order(order_for_outlet);
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(page_pad));
            outlet_val
        }
        .mount();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(outlet, sync_scope);
            },
            (),
        );
        EuvAppShell::new("Euv Studio".to_string(), sb, outlet, tokens)
            .route(route_sig)
            .page_padding(page_pad)
            .bottom_nav(bnav)
            .swipe_routes(order_for_shell)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    for _ in 0..3usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (_, top_bar_id, bot_host_id): (NodeId, NodeId, NodeId) =
        find_mobile_chrome_nodes(&app, bnav_cell.get());
    enter_fullscreen();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    router.push("/b");
    let _: bool = app.get_context().get_swipe_drag_offset().set(-20.0);
    let (fs_top, fs_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_eq!(
        fs_top.display,
        Display::None,
        "fullscreen must keep top bar hidden across route switch"
    );
    assert_eq!(
        fs_bot.display,
        Display::None,
        "fullscreen must keep bottom bar hidden across route switch"
    );
    let _: bool = app.get_context().get_swipe_drag_offset().set(0.0);
    exit_fullscreen();
    for _ in 0..5usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..5usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 320.0,
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    router.push("/c");
    let (kb_top, kb_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(kb_top, "keyboard open route switch top_bar_chrome");
    assert_eq!(
        kb_bot.display,
        Display::None,
        "soft keyboard open must keep mobile bottom_bar_host hidden during route switch"
    );
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: false,
        height: 0.0,
    });
    for _ in 0..5usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (kb_restored_top, kb_restored_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(kb_restored_top, "keyboard closed top");
    assert_chrome_settled_visible(kb_restored_bot, "keyboard closed bot");
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..5usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (pre_up_top, pre_up_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_eq!(pre_up_top.display, Display::None);
    assert_eq!(pre_up_bot.display, Display::None);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -40.0)));
    let (anim_top, anim_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert!(
        anim_top.has_transition,
        "same-page scroll-up reveal must keep smooth top bar slide-in transition"
    );
    assert!(
        anim_bot.has_transition,
        "same-page scroll-up reveal must keep smooth bottom bar slide-in transition"
    );
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (settled_up_top, settled_up_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(settled_up_top, "same-page scroll-up settled top");
    assert_chrome_settled_visible(settled_up_bot, "same-page scroll-up settled bot");
    scroll_mobile_page_to_hide_chrome(&mut app, wid, top_bar_id, bot_host_id);
    router.push("/b");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 40.0)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 40.0)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let (restored_sup_top, restored_sup_bot): (ChromeNodeSnapshot, ChromeNodeSnapshot) =
        read_chrome_pair(&app, top_bar_id, bot_host_id);
    assert_chrome_settled_visible(restored_sup_top, "frozen scrolled-page restore top");
    assert_chrome_settled_visible(restored_sup_bot, "frozen scrolled-page restore bot");
    ReactiveRuntime::reset();
}

fn begin_ime_capture() {
    fn capture(kind: &str, arg1: &str, _arg2: &str) -> bool {
        if kind != NATIVE_ACTION_IME {
            return false;
        }
        IME_CALLS.with_borrow_mut(|calls: &mut Option<Vec<(String, String)>>| {
            if let Some(log) = calls {
                log.push((kind.to_string(), arg1.to_string()));
                return true;
            }
            false
        })
    }
    IME_CALLS.set(Some(Vec::new()));
    SystemCapabilities::register_native_action_bridge(capture);
}

fn finish_ime_capture() -> Vec<(String, String)> {
    IME_CALLS.take().expect("IME observer must be active")
}

#[test]
fn router_route_switch_clears_text_input_focus_and_hides_ime() {
    ReactiveRuntime::reset();
    begin_ime_capture();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let router: EuvRouter = EuvRouter::new("/forms")
        .with_default_retention(PageRetention::Freeze)
        .route("/forms", "Forms", move |_: &EuvRouteMatch| {
            let input_sig: Signal<String> = Signal::new(String::new());
            EuvInput::new(input_sig, "Type query".to_string(), tokens).mount()
        })
        .route("/charts", "Charts", move |_: &EuvRouteMatch| {
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| tree.create_text("Charts".to_string(), Style::default()),
                NodeId::default(),
            )
        });
    let router_mount: EuvRouter = router.clone();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(400, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless router ime app");
    let _: NodeId = app.mount(move || {
        router_mount
            .outlet(|_: &EuvRouteMatch| {
                let ctx: Context = Context::current();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| tree.create_view(Style::default()),
                    NodeId::default(),
                )
            })
            .mount()
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let input_node_opt: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .find_map(|(idx, node): (usize, &SceneNode)| {
                    if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                        Some(NodeId::new(idx as u32, node.get_generation()))
                    } else {
                        None
                    }
                })
        },
        None,
    );
    let input_node: NodeId = input_node_opt.expect("mounted /forms text input");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_focused(Some(input_node));
            if let Some(node_ref) = tree.get_node_mut(input_node) {
                node_ref.get_mut_interaction().set_focused(true);
            }
        },
        (),
    );
    let focused_before: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert_eq!(focused_before, Some(input_node));
    router.push("/charts");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let focused_after: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert!(
        focused_after.is_none(),
        "route change must blur active text input focus"
    );
    let saw_ime_hide: bool = finish_ime_capture()
        .iter()
        .any(|(kind, arg): &(String, String)| kind == NATIVE_ACTION_IME && arg == "hide");
    assert!(
        saw_ime_hide,
        "route change must dispatch native ime hide action when leaving focused text input"
    );
    ReactiveRuntime::reset();
}

#[test]
fn outside_tap_dispatches_ime_hide_even_after_hardware_kb_hide() {
    ReactiveRuntime::reset();
    begin_ime_capture();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(400, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless outside-tap ime app");
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .direction(FlexDirection::Column)
                .width(Length::Number(400.0))
                .height(Length::Number(800.0)),
        );
        let header: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(80.0)),
        );
        let input_sig: Signal<String> = Signal::new(String::new());
        let input_node: NodeId =
            EuvInput::new(input_sig, "Tap outside".to_string(), tokens).mount();
        ctx.append_many(root, &[header, input_node]);
        root
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let input_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .find_map(|node: &SceneNode| {
                    if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                        Some(node.get_layout_box().get_bounds())
                    } else {
                        None
                    }
                })
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let ix: f32 = input_rect.get_x() + input_rect.get_width() * 0.5;
    let iy: f32 = input_rect.get_y() + input_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, ix, iy),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::touch(1, ix, iy)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(app.is_ime_active());
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Disabled));
    assert!(!app.is_ime_active());
    begin_ime_capture();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 120.0, 24.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 120.0, 24.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let focused_after: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert!(focused_after.is_none());
    let saw_hide: bool = finish_ime_capture()
        .iter()
        .any(|(kind, arg): &(String, String)| kind == NATIVE_ACTION_IME && arg == "hide");
    assert!(
        saw_hide,
        "tapping outside focused input after ImeEvent::Disabled must still dispatch native ime hide"
    );
    ReactiveRuntime::reset();
}

#[test]
fn frozen_route_reentry_does_not_restore_input_focus_or_pop_ime() {
    ReactiveRuntime::reset();
    begin_ime_capture();
    assert!(SystemCapabilities::dispatch_native_action(
        NATIVE_ACTION_IME,
        "hide",
        ""
    ));
    assert!(
        !spawn(|| SystemCapabilities::dispatch_native_action(NATIVE_ACTION_IME, "show", ""))
            .join()
            .unwrap(),
        "an unrelated UI thread must not dispatch into the current IME observer"
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let router: EuvRouter = EuvRouter::new("/forms")
        .with_default_retention(PageRetention::Freeze)
        .route("/forms", "Forms", move |_: &EuvRouteMatch| {
            let input_sig: Signal<String> = Signal::new(String::new());
            EuvInput::new(input_sig, "Frozen input".to_string(), tokens).mount()
        })
        .route("/settings", "Settings", move |_: &EuvRouteMatch| {
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| tree.create_text("Settings".to_string(), Style::default()),
                NodeId::default(),
            )
        });
    let router_mount: EuvRouter = router.clone();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(400, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless frozen reentry ime app");
    let _: NodeId = app.mount(move || {
        router_mount
            .outlet(|_: &EuvRouteMatch| {
                let ctx: Context = Context::current();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| tree.create_view(Style::default()),
                    NodeId::default(),
                )
            })
            .mount()
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let input_node: NodeId =
        app.get_scene()
            .with_read(
                |tree: &SceneTree| {
                    tree.get_nodes().iter().enumerate().find_map(
                        |(idx, node): (usize, &SceneNode)| {
                            if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                                Some(NodeId::new(idx as u32, node.get_generation()))
                            } else {
                                None
                            }
                        },
                    )
                },
                None,
            )
            .expect("mounted /forms input");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_focused(Some(input_node));
            if let Some(node_ref) = tree.get_node_mut(input_node) {
                node_ref.get_mut_interaction().set_focused(true);
            }
        },
        (),
    );
    router.push("/settings");
    for _ in 0..8_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let focused_on_settings: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert!(focused_on_settings.is_none());
    begin_ime_capture();
    router.push("/forms");
    for _ in 0..12_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let focused_after_reentry: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert!(
        focused_after_reentry.is_none(),
        "re-entering frozen /forms route without tap must not restore input focus"
    );
    let saw_spontaneous_show: bool = finish_ime_capture()
        .iter()
        .any(|(kind, arg): &(String, String)| kind == NATIVE_ACTION_IME && arg == "show");
    assert!(
        !saw_spontaneous_show,
        "re-entering frozen /forms route without tap must not pop IME"
    );
    assert!(!app.is_ime_active());
    ReactiveRuntime::reset();
}

#[test]
fn mobile_virtual_keyboard_shrink_never_morphs_into_watch_compact() {
    let phone_safe: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 0.0, 0.0);
    let portrait_cases: [(f32, f32); 4] = [
        (320.0, 250.0),
        (375.0, 260.0),
        (390.0, 280.0),
        (430.0, 295.0),
    ];
    for (vp_w, vp_h) in portrait_cases {
        let resolved: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
            &ShellViewportMetrics::new(vp_w, vp_h, phone_safe, true, false, false, true),
        );
        assert_ne!(
            resolved.get_posture(),
            ChromePosture::WatchCompact,
            "portrait phone {vp_w}x{vp_h} under soft keyboard must not enter WatchCompact"
        );
        assert_eq!(resolved.get_posture(), ChromePosture::StandardMobile);
        assert_eq!(
            resolved.get_dock_placement(),
            NavDockPlacement::BottomHorizontal
        );
        assert!(!resolved.get_dock_icon_only());
    }
    let landscape_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 59.0, 0.0, 59.0);
    let landscape_cases: [(f32, f32); 2] = [(844.0, 180.0), (667.0, 160.0)];
    for (vp_w, vp_h) in landscape_cases {
        let resolved: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
            &ShellViewportMetrics::new(vp_w, vp_h, landscape_safe, true, false, false, false),
        );
        assert_ne!(
            resolved.get_posture(),
            ChromePosture::WatchCompact,
            "landscape phone {vp_w}x{vp_h} under soft keyboard must not enter WatchCompact"
        );
        assert_eq!(resolved.get_posture(), ChromePosture::StandardMobile);
        let fullscreen: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(Size::new(vp_w, vp_h), landscape_safe);
        assert_eq!(
            fullscreen.get_corner_clearance(),
            CHROME_FULLSCREEN_CORNER_H_MIN
        );
    }
    let split_pane: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            280.0,
            680.0,
            SafeAreaInsets::default(),
            true,
            false,
            false,
            true,
        ));
    assert_eq!(split_pane.get_posture(), ChromePosture::StandardMobile);
    let watch_safe: SafeAreaInsets = SafeAreaInsets::new(24.0, 24.0, 24.0, 24.0);
    let watch_cases: [(f32, f32); 4] = [
        (227.0, 227.0),
        (205.0, 251.0),
        (251.0, 205.0),
        (280.0, 330.0),
    ];
    for (vp_w, vp_h) in watch_cases {
        let resolved: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
            &ShellViewportMetrics::new(vp_w, vp_h, watch_safe, true, false, false, true),
        );
        assert_eq!(
            resolved.get_posture(),
            ChromePosture::WatchCompact,
            "smartwatch {vp_w}x{vp_h} must still resolve to WatchCompact"
        );
        assert!(resolved.get_dock_icon_only());
    }
}

#[test]
fn mobile_web_bottom_only_safe_area_keeps_top_header_flush_without_breaking_cutouts() {
    let bottom_only_cases: [(f32, f32, f32, bool); 5] = [
        (390.0, 750.0, 34.0, true),
        (393.0, 852.0, 21.0, true),
        (430.0, 844.0, 34.0, true),
        (768.0, 1024.0, 20.0, false),
        (1280.0, 800.0, 34.0, false),
    ];
    for (vp_w, vp_h, bottom_inset, is_compact) in bottom_only_cases {
        let safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 0.0, bottom_inset, 0.0);
        let resolved: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(
            &ShellViewportMetrics::new(vp_w, vp_h, safe, true, false, false, is_compact),
        );
        assert!(
            (resolved.get_mobile_header_height() - MOBILE_HEADER_HEIGHT).abs() < 0.01,
            "bottom-only safe area at {vp_w}x{vp_h} must keep MOBILE_HEADER_HEIGHT, got {}",
            resolved.get_mobile_header_height()
        );
        assert_eq!(
            resolved.get_mobile_header_padding(),
            Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM),
            "bottom-only safe area at {vp_w}x{vp_h} must not inject curved-corner top/side gap"
        );
        assert!(
            resolved.get_content_extra_bottom_pad() >= bottom_inset,
            "bottom-only safe area at {vp_w}x{vp_h} must preserve bottom clearance"
        );
        if vp_w < DESKTOP_LAYOUT_BREAKPOINT {
            let dock_bottom_val: f32 = resolved.get_dock_bottom().unwrap_or(0.0);
            assert!(
                dock_bottom_val >= bottom_inset,
                "mobile/tablet bottom dock must still clear home bar ({bottom_inset}dp), got {dock_bottom_val}"
            );
        }
        let fs_layout: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(Size::new(vp_w, vp_h), safe);
        assert_eq!(fs_layout.get_corner_clearance(), 0.0);
        assert_eq!(
            fs_layout.get_header_padding(),
            Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD)
        );
        assert!(
            (fs_layout.get_footer_padding().get_bottom() - (bottom_inset + SPACE_SM)).abs() < 0.01
        );
        assert!((fs_layout.get_body_padding().get_bottom() - bottom_inset).abs() < 0.01);
    }
    let notch_portrait: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            390.0,
            844.0,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            true,
            false,
            false,
            true,
        ));
    assert!(notch_portrait.get_mobile_header_padding().get_top() >= 47.0);
    let landscape_cutout: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            844.0,
            390.0,
            SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
            true,
            false,
            false,
            false,
        ));
    assert!(
        landscape_cutout.get_mobile_header_padding().get_left() >= 59.0
            && landscape_cutout.get_mobile_header_padding().get_right() >= 59.0
            && landscape_cutout.get_mobile_header_padding().get_top()
                >= CHROME_LANDSCAPE_CORNER_TOP_PAD
    );
    let side_rail: ResolvedChromeLayout =
        EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
            951.0,
            669.0,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
            true,
            false,
            false,
            false,
        ));
    assert_eq!(side_rail.get_posture(), ChromePosture::SideSafeRailRight);
    assert!(
        side_rail.get_mobile_header_padding().get_top() >= CHROME_LANDSCAPE_CORNER_TOP_PAD
            && side_rail.get_mobile_header_padding().get_left() >= CHROME_LANDSCAPE_CORNER_H_PAD
    );
}

#[test]
fn mobile_web_app_shell_top_bar_sits_flush_at_canvas_top_with_bottom_safe_area() {
    set_reduced_motion(true);
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/home".to_string());
    let web_bottom_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 0.0, 34.0, 0.0);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 750).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
        PlatformKind::Web,
        3.0,
        web_bottom_safe,
    ));
    let mut app: App = App::with_platform(cfg, backend).expect("mobile web shell app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let bottom_nav: NodeId = EuvBottomNav::new(
            vec![
                EuvNavItem::new("/home".to_string(), "Home".to_string()),
                EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
            ],
            route_sig,
            tokens,
        )
        .mount();
        let sidebar: NodeId = view! {
            column {
                text { "Navigation" }
            }
        };
        let content: NodeId = view! {
            column {
                text { "Mobile Web Body" }
            }
        };
        EuvAppShell::new("EuvWebTest".to_string(), sidebar, content, tokens)
            .bottom_nav(bottom_nav)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, web_bottom_safe));
    let _: FrameStats = app.step_frame().expect("mobile web shell frame 1");
    let _: FrameStats = app.step_frame().expect("mobile web shell frame 2");
    let (top_bar_bounds, top_bar_pad, [portal_y, brand_text_y, dock_bottom_opt]): (
        Option<Rect>,
        Option<Edges>,
        [Option<f32>; 3],
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_portal_y: Option<f32> = None;
            let mut found_top_bar: Option<(Rect, Edges)> = None;
            let mut found_brand_y: Option<f32> = None;
            let mut found_dock_bottom: Option<f32> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let lay: LayoutStyle = node.style_ref().get_layout();
                if matches!(node.get_kind(), NodeKind::Portal)
                    && lay.get_display() == Display::Flex
                    && lay.get_position() == Position::Absolute
                    && lay.top_offset() == Some(0.0)
                {
                    found_portal_y = tree.node_screen_bounds(nid).map(|rect: Rect| rect.get_y());
                }
                if lay.get_position() == Position::Fixed
                    && lay.get_display() == Display::Flex
                    && let Some(bot) = lay.bottom_offset()
                {
                    found_dock_bottom = Some(bot);
                }
                if let NodeKind::Text(text_val) = node.get_kind()
                    && text_val == "EuvWebTest"
                    && tree.is_node_interactive(nid)
                {
                    let sb: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                    if sb.get_width() > 0.0 && sb.get_height() > 0.0 {
                        found_brand_y = Some(sb.get_y());
                        if let Some(brand_row_id) = node.parent_id()
                            && let Some(brand_row) = tree.get_node(brand_row_id)
                            && let Some(top_bar_id) = brand_row.parent_id()
                            && let Some(top_bar_node) = tree.get_node(top_bar_id)
                            && let Some(top_bar_rect) = tree.node_screen_bounds(top_bar_id)
                        {
                            found_top_bar = Some((
                                top_bar_rect,
                                top_bar_node.style_ref().get_layout().get_padding(),
                            ));
                        }
                    }
                }
            }
            (
                found_top_bar.map(|(rect, _): (Rect, Edges)| rect),
                found_top_bar.map(|(_, pad): (Rect, Edges)| pad),
                [found_portal_y, found_brand_y, found_dock_bottom],
            )
        },
        (None, None, [None, None, None]),
    );
    assert_eq!(portal_y, Some(0.0), "top_chrome_portal must sit at y = 0");
    let bar_rect: Rect = top_bar_bounds.expect("mobile web top_bar must be laid out");
    let bar_pad: Edges = top_bar_pad.expect("mobile web top_bar padding must exist");
    assert!(
        bar_rect.get_y().abs() < 0.01,
        "mobile web top_bar must sit flush at Canvas y=0, got {:?}",
        bar_rect
    );
    assert!(
        (bar_rect.get_height() - MOBILE_HEADER_HEIGHT).abs() < 0.01,
        "mobile web top_bar must keep MOBILE_HEADER_HEIGHT (44dp) without extra top gap, got {}",
        bar_rect.get_height()
    );
    assert_eq!(
        bar_pad,
        Edges::new(0.0, SPACE_SM, 0.0, SPACE_SM),
        "mobile web top_bar must have zero top padding and standard SPACE_SM horizontal padding"
    );
    let brand_y: f32 = brand_text_y.expect("brand text must be visible in top bar");
    assert!(
        brand_y < 18.0,
        "brand text must be centered inside flush 44dp top bar, not pushed down by corner gap, got y={brand_y}"
    );
    assert!(
        dock_bottom_opt.unwrap_or(0.0) >= 34.0,
        "bottom dock must still clear 34dp home indicator, got {:?}",
        dock_bottom_opt
    );
    let notch_safe: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, notch_safe));
    let _: FrameStats = app.step_frame().expect("notch safe frame 1");
    let _: FrameStats = app.step_frame().expect("notch safe frame 2");
    let notch_bar_pad: Option<Edges> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let NodeKind::Text(text_val) = node.get_kind()
                    && text_val == "EuvWebTest"
                    && tree.is_node_interactive(nid)
                    && let Some(brand_row_id) = node.parent_id()
                    && let Some(brand_row) = tree.get_node(brand_row_id)
                    && let Some(top_bar_id) = brand_row.parent_id()
                    && let Some(top_bar_node) = tree.get_node(top_bar_id)
                {
                    return Some(top_bar_node.style_ref().get_layout().get_padding());
                }
            }
            None
        },
        None,
    );
    assert!(
        notch_bar_pad.is_some_and(|pad: Edges| pad.get_top() >= 47.0),
        "real top safe-area inset must still push top_bar controls below notch, got {:?}",
        notch_bar_pad
    );
    ReactiveRuntime::reset();
}

#[test]
fn mobile_web_landscape_and_side_safe_area_keep_top_bar_flush_without_losing_cutout_clearance() {
    set_reduced_motion(true);
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let cases: [(&str, u32, u32, SafeAreaInsets, f32, f32); 2] = [
        (
            "symmetric-landscape-browser",
            844,
            390,
            SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
            59.0,
            59.0,
        ),
        (
            "asymmetric-punchhole-browser",
            844,
            390,
            SafeAreaInsets::new(0.0, 0.0, 0.0, 36.0),
            36.0,
            0.0,
        ),
    ];
    for (label, vp_w, vp_h, web_safe, min_left, min_right) in cases {
        let route_sig: Signal<String> = Signal::new("/home".to_string());
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win
            .set_size(vp_w, vp_h)
            .set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
            PlatformKind::Web,
            3.0,
            web_safe,
        ));
        let mut app: App = App::with_platform(cfg, backend).expect("mobile web landscape shell");
        let wid: WindowId = app.get_window_state().get_id();
        let _: NodeId = app.mount(move || {
            let bottom_nav: NodeId = EuvBottomNav::new(
                vec![
                    EuvNavItem::new("/home".to_string(), "Home".to_string()),
                    EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
                ],
                route_sig,
                tokens,
            )
            .mount();
            let sidebar: NodeId = view! {
                column {
                    text { "Navigation" }
                }
            };
            let content: NodeId = view! {
                column {
                    text { "Landscape Web Body" }
                }
            };
            EuvAppShell::new("EuvWebLand".to_string(), sidebar, content, tokens)
                .bottom_nav(bottom_nav)
                .auto_hide_chrome_on_scroll(true)
                .mount()
        });
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, web_safe));
        let _: FrameStats = app.step_frame().expect("landscape frame 1");
        let _: FrameStats = app.step_frame().expect("landscape frame 2");
        let found: Option<(Rect, Edges)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let NodeKind::Text(text_val) = node.get_kind()
                        && text_val == "EuvWebLand"
                        && tree.is_node_interactive(nid)
                        && let Some(brand_row_id) = node.parent_id()
                        && let Some(brand_row) = tree.get_node(brand_row_id)
                        && let Some(top_bar_id) = brand_row.parent_id()
                        && let Some(top_bar_node) = tree.get_node(top_bar_id)
                        && let Some(top_bar_rect) = tree.node_screen_bounds(top_bar_id)
                    {
                        return Some((
                            top_bar_rect,
                            top_bar_node.style_ref().get_layout().get_padding(),
                        ));
                    }
                }
                None
            },
            None,
        );
        let (bar_rect, bar_pad): (Rect, Edges) =
            found.expect("mobile web landscape top_bar must exist");
        assert!(
            bar_rect.get_y().abs() < 0.01,
            "{label}: top_bar must sit at Canvas y=0, got {:?}",
            bar_rect
        );
        assert!(
            bar_pad.get_top().abs() < 0.01,
            "{label}: web top_bar with safe.top==0 must have 0 top padding, got {:?}",
            bar_pad
        );
        assert!(
            (bar_rect.get_height() - MOBILE_HEADER_HEIGHT).abs() < 0.01,
            "{label}: web top_bar must keep MOBILE_HEADER_HEIGHT (44dp), got {}",
            bar_rect.get_height()
        );
        assert!(
            bar_pad.get_left() >= min_left + SPACE_SM - 0.01
                && bar_pad.get_right() >= min_right + SPACE_SM - 0.01,
            "{label}: web top_bar must preserve side cutout clearance, got {:?}",
            bar_pad
        );
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        reset_fullscreen_state();
    }
}

#[test]
fn modal_stop_event_and_composer_preedit_and_input_caret_preserved() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let modal_open: Signal<bool> = Signal::new(true);
    let alert_open: Signal<bool> = Signal::new(false);
    let alert_confirmed: Signal<bool> = Signal::new(false);
    let draft_sig: Signal<String> = Signal::new("hello".to_string());
    let stream_sig: Signal<bool> = Signal::new(false);
    let dis_draft: Signal<String> = Signal::new(String::new());
    let inp_sig: Signal<String> = Signal::new("abcdef".to_string());
    let sent: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let sent_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&sent);
    let modal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let alert_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let comp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dis_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let m_cap: Rc<Cell<NodeId>> = Rc::clone(&modal_ref);
    let a_cap: Rc<Cell<NodeId>> = Rc::clone(&alert_ref);
    let c_cap: Rc<Cell<NodeId>> = Rc::clone(&comp_ref);
    let d_cap: Rc<Cell<NodeId>> = Rc::clone(&dis_ref);
    let i_cap: Rc<Cell<NodeId>> = Rc::clone(&inp_ref);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(800, 600)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("modal and input headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let body: NodeId = view! { text { "Dialog Content" } };
        let m_id: NodeId = EuvModal::new(modal_open, "Title".to_string(), body, tokens).mount();
        let a_id: NodeId =
            EuvAlertDialog::new(alert_open, "Confirm".to_string(), alert_confirmed, tokens).mount();
        let c_id: NodeId = EuvChatComposer::new(draft_sig, stream_sig, tokens)
            .on_send(move |txt: &str| {
                if let Ok(mut guard) = sent_cb.try_borrow_mut() {
                    guard.push(txt.to_string());
                }
            })
            .mount();
        let mut dis_comp: EuvChatComposer = EuvChatComposer::new(dis_draft, stream_sig, tokens);
        let _: &mut EuvChatComposer = dis_comp.set_disabled(true);
        let d_id: NodeId = dis_comp.mount();
        let i_id: NodeId = EuvInput::new(inp_sig, "Type".to_string(), tokens).mount();
        m_cap.set(m_id);
        a_cap.set(a_id);
        c_cap.set(c_id);
        d_cap.set(d_id);
        i_cap.set(i_id);
        view! {
            column {
                { c_id }
                { d_id }
                { i_id }
                { m_id }
                { a_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame 1");
    let (modal_stops, alert_pe, alert_stops, comp_inp, text_inp, dis_flags): (
        bool,
        PointerEvents,
        bool,
        NodeId,
        NodeId,
        (bool, bool),
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            fn find_first_input(tree: &SceneTree, root: NodeId) -> NodeId {
                let mut st: Vec<NodeId> = vec![root];
                while let Some(nid) = st.pop() {
                    if let Some(n) = tree.get_node(nid) {
                        if matches!(n.get_kind(), NodeKind::Input(_)) {
                            return nid;
                        }
                        st.extend(tree.children_iter(nid));
                    }
                }
                NodeId::default()
            }
            let m_card: NodeId = tree
                .children_iter(modal_ref.get())
                .next()
                .unwrap_or_default();
            let a_card: NodeId = tree
                .children_iter(alert_ref.get())
                .next()
                .unwrap_or_default();
            let m_stop: bool = tree.get_node(m_card).is_some_and(|n: &SceneNode| {
                n.style_ref().get_paint().get_stop_event_propagation()
            });
            let a_pe: PointerEvents = tree
                .get_node(alert_ref.get())
                .map(|n: &SceneNode| n.style_ref().get_paint().get_pointer_events())
                .unwrap_or(PointerEvents::Auto);
            let a_stop: bool = tree.get_node(a_card).is_some_and(|n: &SceneNode| {
                n.style_ref().get_paint().get_stop_event_propagation()
            });
            let c_in: NodeId = find_first_input(tree, comp_ref.get());
            let t_in: NodeId = find_first_input(tree, inp_ref.get());
            let d_in: NodeId = find_first_input(tree, dis_ref.get());
            let df: (bool, bool) = tree
                .get_node(d_in)
                .map(|n: &SceneNode| {
                    let is_dis: bool =
                        matches!(n.get_kind(), NodeKind::Input(s) if s.get_disabled());
                    (is_dis, n.get_interaction().get_focusable())
                })
                .unwrap_or((false, true));
            (m_stop, a_pe, a_stop, c_in, t_in, df)
        },
        (
            false,
            PointerEvents::Auto,
            false,
            NodeId::default(),
            NodeId::default(),
            (false, true),
        ),
    );
    assert!(modal_stops);
    assert_eq!(alert_pe, PointerEvents::None);
    assert!(alert_stops);
    assert_eq!(dis_flags, (true, false));
    assert_ne!(text_inp, NodeId::default());
    let modal_card: NodeId = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let card_id: NodeId = tree
                .children_iter(modal_ref.get())
                .next()
                .unwrap_or_default();
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(card_id));
            card_id
        },
        NodeId::default(),
    );
    assert_ne!(modal_card, NodeId::default());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("frame esc");
    assert!(!modal_open.get_untracked());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(comp_inp));
            if let Some(n) = tree.get_node_mut(comp_inp)
                && let NodeKind::Input(s) = n.get_mut_kind()
            {
                let _: &mut InputNodeState = s.set_preedit("ni".to_string());
            }
            if let Some(n) = tree.get_node_mut(text_inp)
                && let NodeKind::Input(s) = n.get_mut_kind()
            {
                let _: &mut InputNodeState = s.set_caret(2);
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: bool = inp_sig.set("ABCDEF".to_string());
    let _: FrameStats = app.step_frame().expect("frame after enter");
    assert!(sent.borrow().is_empty());
    let caret_after: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(text_inp)
                .and_then(|n: &SceneNode| match n.get_kind() {
                    NodeKind::Input(s) => Some(s.get_caret()),
                    _ => None,
                })
                .unwrap_or(0)
        },
        0,
    );
    assert_eq!(caret_after, 2);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    set_reduced_motion(false);
}

#[test]
fn webview_sheet_reopen_at_full_opacity_skips_scrim_fade_and_url_update_reattaches_webview() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(430, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
        PlatformKind::Ios,
        3.0,
        safe_insets,
    ));
    let mut app: App = App::with_platform(cfg, backend).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let scrim_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scrim_out: Rc<Cell<NodeId>> = Rc::clone(&scrim_cell);
    let _: NodeId = app.mount(move || {
        let sheet_node: NodeId = view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: "Docs Sheet".to_string()
                tokens: tokens
            }
        };
        scrim_out.set(sheet_node);
        sheet_node
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scrim_id: NodeId = scrim_cell.get();
    let _: bool = open_sig.set(true);
    for _ in 0..60usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app
            .get_scene()
            .with_read(SceneTree::has_active_transitions, false)
        {
            break;
        }
    }
    let (settled_disp, settled_op, body_id): (Display, f32, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
            (
                scrim_ref.style_ref().get_layout().get_display(),
                scrim_ref.style_ref().get_paint().get_opacity(),
                tree.active_webview_node().unwrap_or_default(),
            )
        },
        (Display::None, 0.0, NodeId::default()),
    );
    assert_eq!(settled_disp, Display::Flex);
    assert!(settled_op >= 0.99);
    assert_ne!(body_id, NodeId::default());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_active_webview_node(None);
        },
        (),
    );
    let _: bool = url_sig.set("https://euv-dev.github.io/euv/docs".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let (reattached, url_disp, url_op, url_trans): (Option<NodeId>, Display, f32, bool) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
                (
                    tree.active_webview_node(),
                    scrim_ref.style_ref().get_layout().get_display(),
                    scrim_ref.style_ref().get_paint().get_opacity(),
                    tree.has_active_transitions(),
                )
            },
            (None, Display::None, 0.0, true),
        );
    assert_eq!(reattached, Some(body_id));
    assert_eq!(url_disp, Display::Flex);
    assert!(url_op >= 0.99);
    assert!(!url_trans);
    assert_eq!(
        SystemCapabilities::active_webview_sheet_target().map(|pair: (String, String)| pair.0),
        Some("https://euv-dev.github.io/euv/docs".to_string())
    );
    let _: bool = open_sig.set(false);
    let (closing_disp, closing_op, closing_pe): (Display, f32, PointerEvents) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
                (
                    scrim_ref.style_ref().get_layout().get_display(),
                    scrim_ref.style_ref().get_paint().get_opacity(),
                    scrim_ref.style_ref().get_paint().get_pointer_events(),
                )
            },
            (Display::None, 0.0, PointerEvents::Auto),
        );
    assert_eq!(closing_disp, Display::Flex);
    assert!(closing_op >= 0.99);
    assert_eq!(closing_pe, PointerEvents::None);
    let _: bool = open_sig.set(true);
    let (reopen_disp, reopen_op, reopen_pe, reopen_wv, reopen_trans): (
        Display,
        f32,
        PointerEvents,
        Option<NodeId>,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
            (
                scrim_ref.style_ref().get_layout().get_display(),
                scrim_ref.style_ref().get_paint().get_opacity(),
                scrim_ref.style_ref().get_paint().get_pointer_events(),
                tree.active_webview_node(),
                tree.has_active_transitions(),
            )
        },
        (Display::None, 0.0, PointerEvents::None, None, false),
    );
    assert_eq!(reopen_disp, Display::Flex);
    assert!(reopen_op >= 0.99);
    assert_eq!(reopen_pe, PointerEvents::Auto);
    assert_eq!(reopen_wv, Some(body_id));
    assert!(reopen_trans);
    for _ in 0..40usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (after_disp, after_op, after_pe, after_trans): (Display, f32, PointerEvents, bool) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
                (
                    scrim_ref.style_ref().get_layout().get_display(),
                    scrim_ref.style_ref().get_paint().get_opacity(),
                    scrim_ref.style_ref().get_paint().get_pointer_events(),
                    tree.has_active_transitions(),
                )
            },
            (Display::None, 0.0, PointerEvents::None, true),
        );
    assert_eq!(after_disp, Display::Flex);
    assert!(after_op >= 0.99);
    assert_eq!(after_pe, PointerEvents::Auto);
    assert!(!after_trans);
    set_reduced_motion(false);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    SystemCapabilities::clear_link_action_history();
}

#[test]
fn mobile_bottom_nav_auto_hide_collapses_height_releases_scroll_padding_and_syncs_signal() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let safe_mobile: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    let shown_policy: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve_for_platform(
        &ShellViewportMetrics::new(390.0, 844.0, safe_mobile, true, false, false, true),
        PlatformKind::Ios,
    );
    let hidden_policy: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve_for_platform(
        &ShellViewportMetrics::new(390.0, 844.0, safe_mobile, true, false, true, true),
        PlatformKind::Ios,
    );
    assert!(shown_policy.get_content_extra_bottom_pad() > 34.0 + SHELL_BOTTOM_NAV_HEIGHT);
    assert!(
        (hidden_policy.get_content_extra_bottom_pad()
            - shown_policy.get_content_extra_bottom_pad())
        .abs()
            <= 0.01
    );

    let safe_watch: SafeAreaInsets = SafeAreaInsets::new(10.0, 12.0, 14.0, 12.0);
    let watch_shown: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve_for_platform(
        &ShellViewportMetrics::new(220.0, 260.0, safe_watch, true, false, false, true),
        PlatformKind::Wearable,
    );
    let watch_hidden: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve_for_platform(
        &ShellViewportMetrics::new(220.0, 260.0, safe_watch, true, false, true, true),
        PlatformKind::Wearable,
    );
    assert!(watch_shown.get_content_extra_bottom_pad() > 14.0);
    assert!(
        (watch_hidden.get_content_extra_bottom_pad() - watch_shown.get_content_extra_bottom_pad())
            .abs()
            <= 0.01
    );

    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(0.0));
    let chrome_hidden_sig: Signal<bool> = Signal::new(false);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_system_event(SystemEvent::SafeAreaChanged(safe_mobile));
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
            EuvNavItem::new("/lab".to_string(), "Lab".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        let body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(2400.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let body: NodeId = view! {
            column {
                style: body_st
                text { "Scrollable Content" }
            }
        };
        EuvAppShell::new("Release".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .bottom_nav(bottom)
            .page_padding(page_pad_sig)
            .auto_hide_chrome_on_scroll(true)
            .chrome_hidden_signal(chrome_hidden_sig)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();

    let read_dock_state: fn(&App) -> (Display, Length, PointerEvents) =
        |app_ref: &App| -> (Display, Length, PointerEvents) {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| -> (Display, Length, PointerEvents) {
                    for node in tree.get_nodes().iter() {
                        if !node.get_alive() {
                            continue;
                        }
                        let lay: LayoutStyle = node.style_ref().get_layout();
                        let paint: PaintStyle = node.style_ref().get_paint();
                        if lay.get_z_index() == Z_INDEX_CHROME
                            && lay.get_position() == Position::Fixed
                            && lay.bottom_offset().is_some()
                        {
                            return (
                                lay.get_display(),
                                lay.get_height(),
                                paint.get_pointer_events(),
                            );
                        }
                    }
                    (Display::None, Length::Auto, PointerEvents::None)
                },
                (Display::None, Length::Auto, PointerEvents::None),
            )
        };

    assert!(!chrome_hidden_sig.get_untracked());
    let (init_disp, init_h, init_pe): (Display, Length, PointerEvents) = read_dock_state(&app);
    assert_eq!(init_disp, Display::Flex);
    assert_eq!(init_h, Length::Number(SHELL_BOTTOM_NAV_HEIGHT));
    assert_eq!(init_pe, PointerEvents::Auto);
    let init_bottom_pad: f32 = page_pad_sig.get_untracked().get_bottom();
    assert!(init_bottom_pad >= SPACE_SM + 34.0 + SHELL_BOTTOM_NAV_HEIGHT);

    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().unwrap();

    assert!(chrome_hidden_sig.get_untracked());
    let (_, _, hid_pe): (Display, Length, PointerEvents) = read_dock_state(&app);
    assert_eq!(hid_pe, PointerEvents::None);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (settled_disp, _, settled_pe): (Display, Length, PointerEvents) = read_dock_state(&app);
    assert_eq!(settled_disp, Display::None);
    assert_eq!(settled_pe, PointerEvents::None);
    let hidden_bottom_pad: f32 = page_pad_sig.get_untracked().get_bottom();
    assert!(
        (hidden_bottom_pad - init_bottom_pad).abs() <= 0.5,
        "bottom scroll padding must remain stable across scroll auto-hide to prevent mid-scroll relayout jank: init={init_bottom_pad}, hidden={hidden_bottom_pad}"
    );

    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    let _: FrameStats = app.step_frame().unwrap();

    assert!(!chrome_hidden_sig.get_untracked());
    let (rev_disp, rev_h, rev_pe): (Display, Length, PointerEvents) = read_dock_state(&app);
    assert_eq!(rev_disp, Display::Flex);
    assert_eq!(rev_h, Length::Number(SHELL_BOTTOM_NAV_HEIGHT));
    assert_eq!(rev_pe, PointerEvents::Auto);
    let restored_bottom_pad: f32 = page_pad_sig.get_untracked().get_bottom();
    assert!((restored_bottom_pad - init_bottom_pad).abs() <= 0.5);

    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn headless_euv_ui_full_component_e2e_matrix_across_mobile_and_desktop() {
    let viewports: [(&str, u32, u32, SafeAreaInsets, ThemeMode); 2] = [
        (
            "mobile-360x800-light",
            360_u32,
            800_u32,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            ThemeMode::Light,
        ),
        (
            "desktop-1440x900-dark",
            1440_u32,
            900_u32,
            SafeAreaInsets::default(),
            ThemeMode::Dark,
        ),
    ];

    let source_5000: String = (0..5_000_usize)
        .map(|idx: usize| format!("pub fn fn_{idx:04}() -> usize {{ {idx} }}"))
        .collect::<Vec<String>>()
        .join("\n");

    let audit_scene_and_dl: fn(&App, &str) -> (usize, usize, usize) =
        |app_ref: &App, label: &str| -> (usize, usize, usize) {
            let (alive, scene_blur, bad_bounds): (usize, usize, usize) =
                app_ref.get_scene().with_read(
                    |tree: &SceneTree| -> (usize, usize, usize) {
                        let mut alive_cnt: usize = 0;
                        let mut blur_cnt: usize = 0;
                        let mut invalid_cnt: usize = 0;
                        for (idx, node) in tree.get_nodes().iter().enumerate() {
                            if !node.get_alive() {
                                continue;
                            }
                            alive_cnt += 1;
                            if let Some(shadow) = node.style_ref().get_paint().box_shadow()
                                && shadow.get_blur_radius() > 0.0
                            {
                                blur_cnt += 1;
                            }
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            if tree.is_node_visible(nid)
                                && let Some(rect) = tree.node_screen_bounds(nid)
                            {
                                let ok: bool = rect.get_x().is_finite()
                                    && rect.get_y().is_finite()
                                    && rect.get_width().is_finite()
                                    && rect.get_height().is_finite()
                                    && rect.get_width() >= 0.0
                                    && rect.get_height() >= 0.0;
                                if !ok {
                                    invalid_cnt += 1;
                                }
                            }
                        }
                        (alive_cnt, blur_cnt, invalid_cnt)
                    },
                    (0, 0, 0),
                );
            let dl_blur: usize = app_ref
                .get_renderer()
                .get_display_list()
                .get_commands()
                .iter()
                .filter(|cmd: &&DrawCommand| {
                    matches!(cmd, DrawCommand::BoxShadow { shadow, .. } if shadow.get_blur_radius() > 0.0)
                })
                .count();
            assert_eq!(
                scene_blur, 0,
                "{label}: found {scene_blur} blurry scene box_shadows"
            );
            assert_eq!(
                dl_blur, 0,
                "{label}: found {dl_blur} blurry DisplayList BoxShadow commands"
            );
            assert_eq!(
                bad_bounds, 0,
                "{label}: found {bad_bounds} non-finite/negative visible node bounds"
            );
            (alive, scene_blur + dl_blur, bad_bounds)
        };

    for (label, vp_w, vp_h, safe_insets, mode) in viewports.into_iter() {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        reset_fullscreen_state();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let route_sig: Signal<String> = Signal::new("/".to_string());
        let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(0.0));
        let chrome_hidden_sig: Signal<bool> = Signal::new(false);
        let input_sig: Signal<String> = Signal::new("initial".to_string());
        let btn_clicks: Signal<u32> = Signal::new(0);
        let select_val: Signal<usize> = Signal::new(0);
        let select_open: Signal<bool> = Signal::new(false);
        let modal_open: Signal<bool> = Signal::new(false);
        let drawer_open: Signal<bool> = Signal::new(false);
        let popover_open: Signal<bool> = Signal::new(false);
        let grid_filter: Signal<String> = Signal::new(String::new());
        let grid_sorts: Signal<Vec<EuvDataGridSort>> = Signal::new(Vec::new());
        let grid_sel: Signal<Vec<usize>> = Signal::new(vec![0]);
        let grid_page: Signal<usize> = Signal::new(1);
        let grid_hidden: Signal<Vec<String>> = Signal::new(Vec::new());
        let audio_sig: Signal<AudioTrack> = Signal::new(AudioTrack::sample_synth_wav());
        let video_sig: Signal<VideoTrack> = Signal::new(VideoTrack::sample_hdr_video());
        let eb_armed: Signal<bool> = Signal::new(true);

        let audio_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let video_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let audio_cap: Rc<Cell<NodeId>> = Rc::clone(&audio_node_cell);
        let video_cap: Rc<Cell<NodeId>> = Rc::clone(&video_node_cell);
        let code_src: String = source_5000.clone();

        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win
            .set_size(vp_w, vp_h)
            .set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_system_event(SystemEvent::SafeAreaChanged(safe_insets));

        let _: NodeId = app.mount(move || {
            let nav_items: Vec<EuvNavItem> = vec![
                EuvNavItem::new("/".to_string(), "Home".to_string()),
                EuvNavItem::new("/data".to_string(), "Data".to_string()),
                EuvNavItem::new("/media".to_string(), "Media".to_string()),
            ];
            let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
            let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();

            let lead_badge: NodeId =
                EuvBadge::new("GET".to_string(), EuvTone::Primary, tokens).mount();
            let trail_btn: NodeId = EuvButton::new("Run".to_string(), tokens)
                .small()
                .on_click(move |_: &Event| {
                    let next: u32 = btn_clicks.get_untracked().saturating_add(1);
                    let _: bool = btn_clicks.set_if_changed(next);
                })
                .mount();
            let input_node: NodeId = EuvInput::new(input_sig, "Endpoint".to_string(), tokens)
                .leading(lead_badge)
                .trailing(trail_btn)
                .mount();
            let primary_btn: NodeId = EuvButton::new("Primary Action".to_string(), tokens)
                .on_click(move |_: &Event| {
                    let next: u32 = btn_clicks.get_untracked().saturating_add(1);
                    let _: bool = btn_clicks.set_if_changed(next);
                })
                .mount();
            let select_node: NodeId = EuvSelect::new(
                vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
                select_val,
                select_open,
                tokens,
            )
            .mount();

            let pop_trig: NodeId = EuvButton::new("Popover".to_string(), tokens)
                .small()
                .mount();
            let pop_body: NodeId = view! { text { "Popover Details" } };
            let popover_node: NodeId =
                EuvPopover::new(popover_open, pop_trig, pop_body, tokens).mount();
            let modal_body: NodeId = view! { text { "Modal Body Content" } };
            let modal_node: NodeId =
                EuvModal::new(modal_open, "E2E Modal".to_string(), modal_body, tokens).mount();
            let drawer_body: NodeId = view! { text { "Drawer Body Content" } };
            let drawer_node: NodeId =
                EuvDrawer::new(drawer_open, "E2E Drawer".to_string(), drawer_body, tokens).mount();

            let cols: Vec<EuvDataGridColumn> = vec![
                EuvDataGridColumn::new("name".to_string(), "Name".to_string()),
                EuvDataGridColumn::new("score".to_string(), "Score".to_string()).numeric(true),
            ];
            let rows: Vec<Vec<String>> = vec![
                vec!["Alpha".to_string(), "98".to_string()],
                vec!["Beta".to_string(), "76".to_string()],
                vec!["Gamma".to_string(), "89".to_string()],
            ];
            let grid_node: NodeId = EuvDataGrid::new(cols, rows, tokens)
                .page_size(2)
                .filter(grid_filter)
                .sorts(grid_sorts)
                .selected_rows(grid_sel)
                .page(grid_page)
                .hidden_columns(grid_hidden)
                .render();

            let code_block: NodeId = EuvCodeBlock::new(code_src, tokens)
                .language(EuvCodeLanguage::Rust)
                .size_mode(EuvCodeBlockSizeMode::Fixed)
                .fill_height(true)
                .mount();
            let code_wrap_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(220.0))
                Flex::Direction(FlexDirection::Column)
            };
            let code_host: NodeId = view! {
                column {
                    style: code_wrap_st
                    { code_block }
                }
            };

            let audio_node: NodeId = EuvAudioPlayer::new(audio_sig, tokens).mount();
            let video_node: NodeId = EuvVideoPlayer::new(video_sig, tokens).mount();
            audio_cap.set(audio_node);
            video_cap.set(video_node);

            let chart_pts: Vec<EuvChartPoint> = vec![
                EuvChartPoint::new("Q1".to_string(), 24.0),
                EuvChartPoint::new("Q2".to_string(), 48.0),
                EuvChartPoint::new("Q3".to_string(), 36.0),
                EuvChartPoint::new("Q4".to_string(), 62.0),
            ];
            let bar_chart: NodeId = EuvChart::new(
                "Revenue".to_string(),
                EuvChartKind::Bar,
                chart_pts.clone(),
                tokens,
            )
            .mount();
            let line_chart: NodeId =
                EuvChart::new("Trend".to_string(), EuvChartKind::Line, chart_pts, tokens).mount();

            let eb_node: NodeId = EuvErrorBoundary::new("matrix-eb".to_string(), tokens)
                .max_retries(2)
                .content(move || {
                    if eb_armed.get_untracked() {
                        panic!("matrix-isolated-panic");
                    }
                    let mut ctx: Context = Context::current();
                    ctx.text("matrix-recovered".to_string(), Style::default())
                })
                .mount();

            let feed_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_MD))
            };
            let body: NodeId = view! {
                column {
                    style: feed_st
                    { input_node }
                    { primary_btn }
                    { select_node }
                    { popover_node }
                    { modal_node }
                    { drawer_node }
                    { grid_node }
                    { code_host }
                    { audio_node }
                    { video_node }
                    { bar_chart }
                    { line_chart }
                    { eb_node }
                }
            };
            EuvAppShell::new("E2E Matrix".to_string(), sidebar, body, tokens)
                .route(route_sig)
                .bottom_nav(bottom)
                .page_padding(page_pad_sig)
                .auto_hide_chrome_on_scroll(true)
                .chrome_hidden_signal(chrome_hidden_sig)
                .mount()
        });

        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let (alive_init, _, _): (usize, usize, usize) = audit_scene_and_dl(&app, label);
        assert!(
            alive_init < 2_500,
            "{label}: 5000-line virtualized code block must stay bounded (<2500 live nodes), got {alive_init}"
        );

        let _: bool = input_sig.set("https://api.euv.dev".to_string());
        let _: bool = select_open.set(true);
        let _: bool = popover_open.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        let _: (usize, usize, usize) = audit_scene_and_dl(&app, label);

        let _: bool = select_val.set(2);
        let _: bool = select_open.set(false);
        let _: bool = popover_open.set(false);
        let _: bool = modal_open.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        let _: (usize, usize, usize) = audit_scene_and_dl(&app, label);

        let _: bool = modal_open.set(false);
        let _: bool = drawer_open.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        let _: (usize, usize, usize) = audit_scene_and_dl(&app, label);

        let _: bool = drawer_open.set(false);
        let _: bool = grid_filter.set("alpha".to_string());
        let mut next_audio: AudioTrack = audio_sig.get_untracked();
        next_audio.toggle_play();
        let _: bool = audio_sig.set(next_audio);
        let mut next_video: VideoTrack = video_sig.get_untracked();
        next_video.toggle_play();
        let _: bool = video_sig.set(next_video);
        let _: FrameStats = app.step_frame().unwrap();
        let _: (usize, usize, usize) = audit_scene_and_dl(&app, label);
        assert!(app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(audio_node_cell.get()).is_some()
                    && tree.get_node(video_node_cell.get()).is_some()
            },
            false,
        ));

        let _: bool = eb_armed.set(false);
        if vp_w < 960 {
            let init_pad_b: f32 = page_pad_sig.get_untracked().get_bottom();
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse((vp_w as f32) * 0.5, (vp_h as f32) * 0.4),
            ));
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
            let _: FrameStats = app.step_frame().unwrap();
            assert!(chrome_hidden_sig.get_untracked());
            let hid_pad_b: f32 = page_pad_sig.get_untracked().get_bottom();
            assert!((init_pad_b - hid_pad_b).abs() <= 0.5);
            let _: (usize, usize, usize) = audit_scene_and_dl(&app, label);

            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
            let _: FrameStats = app.step_frame().unwrap();
            assert!(!chrome_hidden_sig.get_untracked());
            let _: (usize, usize, usize) = audit_scene_and_dl(&app, label);
        }

        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        reset_fullscreen_state();
    }
}

#[test]
fn narrow_mobile_320dp_wrapping_containment_and_iphone_duo_vertical_rail_divider() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    ThemeTokens::set_reduced_motion(true);

    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/home".to_string());
    let tab_sig: Signal<usize> = Signal::new(0);
    let step_sig: Signal<usize> = Signal::new(1);
    let crumb_sig: Signal<usize> = Signal::new(2);
    let toast_vis: Signal<bool> = Signal::new(true);
    let modal_open: Signal<bool> = Signal::new(false);

    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = safe_sig.set(SafeAreaInsets::new(24.0, 0.0, 16.0, 0.0));

    let _: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/home".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
            EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();
        let card: NodeId = EuvCard::new(
            "超长移动端窄屏标题自动换行与容器溢出严格约束验证卡片".to_string(),
            tokens,
        )
        .subtitle("Subtitle verifying zero horizontal overflow on 320dp viewports".to_string())
        .child(
            EuvTag::new(
                "VeryLongMobileTagLabelThatMustClampWithin320dpContainer".to_string(),
                EuvTone::Primary,
                tokens,
            )
            .mount(),
        )
        .mount();
        let stat: NodeId = EuvStatCard::new(
            "Cumulative High-Throughput Tokens".to_string(),
            "987,654,321,000".to_string(),
            "Zero horizontal spill on narrow 320dp screens".to_string(),
            tokens,
        )
        .mount();
        let tabs: NodeId = EuvTabs::new(
            vec![
                "Overview".to_string(),
                "Appearance".to_string(),
                "Connections".to_string(),
                "Permissions".to_string(),
                "Diagnostics".to_string(),
            ],
            tab_sig,
            tokens,
        )
        .mount();
        let alert: NodeId = EuvAlert::new(
            "Narrow Mobile Alert Wrapping Check".to_string(),
            "This alert description wraps cleanly inside 320dp without clipping its border."
                .to_string(),
            EuvTone::Warning,
            tokens,
        )
        .mount();
        let desc: NodeId = EuvDescriptions::new(
            vec![EuvDescriptionItem::new(
                "Active Release Endpoint".to_string(),
                "https://github.com/euv-dev/euv/releases/download/v0.75.3/euv-0.75.3-guest.wasm"
                    .to_string(),
            )],
            tokens,
        )
        .columns(1)
        .mount();
        let timeline: NodeId = EuvTimeline::new(
            vec![EuvTimelineItem::new(
                "Atomic Hot-Swap Completed".to_string(),
                "2026-12-21 21:30:00".to_string(),
                "Verified guest module rendered with native host font metrics on 320dp."
                    .to_string(),
            )],
            tokens,
        )
        .mount();
        let crumbs: NodeId = EuvBreadcrumb::new(
            vec![
                "Workspace".to_string(),
                "Packages".to_string(),
                "VeryLongBreadcrumbSegmentTitleFor320dpContainment".to_string(),
            ],
            tokens,
        )
        .active(crumb_sig)
        .mount();
        let steps: NodeId = EuvSteps::new(
            vec![
                "Configure Provider".to_string(),
                "Verify Narrow 320dp Wrapping".to_string(),
                "Deploy Production Build".to_string(),
            ],
            step_sig,
            tokens,
        )
        .mount();
        let toast: NodeId = EuvToast::new(
            toast_vis,
            "Very long notification toast message that must wrap cleanly inside 92 percent of a 320dp screen"
                .to_string(),
            EuvTone::Primary,
            tokens,
        )
        .mount();
        let modal_body: NodeId = view! { text { "Compact modal body" } };
        let modal: NodeId = EuvModal::new(
            modal_open,
            "Long Modal Title Checking Wrapping On Narrow Mobile".to_string(),
            modal_body,
            tokens,
        )
        .mount();
        let body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
        };
        let body: NodeId = view! {
            column {
                style: body_st
                { card }
                { stat }
                { tabs }
                { alert }
                { desc }
                { timeline }
                { crumbs }
                { steps }
                { toast }
                { modal }
            }
        };
        EuvAppShell::new("Euv".to_string(), sidebar, body, tokens)
            .bottom_nav(bottom)
            .route_signal(Some(route_sig))
            .mount()
    });

    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let overflow_320: Vec<(u32, f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut bad: Vec<(u32, f32, f32)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(rect) = tree.node_screen_bounds(nid) {
                    let right_edge: f32 = rect.get_x() + rect.get_width();
                    if rect.get_width() > 0.5 && (rect.get_x() < -1.0 || right_edge > 321.5) {
                        bad.push((idx as u32, rect.get_x(), right_edge));
                    }
                }
            }
            bad
        },
        Vec::new(),
    );
    assert!(
        overflow_320.is_empty(),
        "320dp narrow mobile components must stay strictly within viewport bounds, found overflows: {:?}",
        overflow_320
    );

    let find_duo_divider: fn(&App) -> Option<Rect> = |app_ref: &App| -> Option<Rect> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                for node in tree.get_nodes().iter() {
                    if !node.get_alive() {
                        continue;
                    }
                    let lay: LayoutStyle = node.style_ref().get_layout();
                    if lay.get_position() == Position::Fixed
                        && lay.get_display() == Display::Flex
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && matches!(lay.get_width(), Length::Number(w) if w > 0.5 && w <= 2.5)
                        && matches!(lay.get_height(), Length::Number(h) if h >= 600.0)
                    {
                        return Some(node.get_layout_box().get_bounds());
                    }
                }
                None
            },
            None,
        )
    };
    assert!(
        find_duo_divider(&app).is_none(),
        "standard 320dp mobile must not show vertical side rail divider"
    );

    app.dispatch_window_event(WindowEvent::Resized(wid, 466, 678, 1.0));
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let duo_div: Rect = find_duo_divider(&app)
        .expect("iPhone Duo RightSafeRail posture must render crisp 1px vertical rail divider");
    assert!(
        (duo_div.get_x() - 382.0).abs() <= 1.5,
        "vertical rail divider must align cleanly with inner edge of 84dp right strip (x=382), got {:?}",
        duo_div
    );
    assert!(
        duo_div.get_height() >= 676.0,
        "vertical rail divider must span full viewport height on iPhone Duo, got {:?}",
        duo_div
    );

    ThemeTokens::set_reduced_motion(false);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn mobile_scroll_auto_hide_chrome_toggle_never_oscillates_or_relayouts_short_pages() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    ThemeTokens::set_reduced_motion(false);

    let safe_mobile: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    for &(label, content_h, expect_hide) in &[
        ("short-overflow-55dp", 670.0_f32, false),
        ("medium-overflow-95dp", 710.0_f32, true),
        ("tall-overflow-1600dp", 2200.0_f32, true),
    ] {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        reset_fullscreen_state();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let route_sig: Signal<String> = Signal::new("/game3d".to_string());
        let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(0.0));
        let chrome_hidden_sig: Signal<bool> = Signal::new(false);
        let body_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let body_out: Rc<Cell<NodeId>> = Rc::clone(&body_cell);
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(PlatformKind::Ios, 3.0, safe_mobile);
        let mut app: App = App::with_platform(cfg, Box::new(backend)).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_mobile));
        let _: NodeId = app.mount(move || {
            let items: Vec<EuvNavItem> = vec![
                EuvNavItem::new("/".to_string(), "Home".to_string()),
                EuvNavItem::new("/game3d".to_string(), "3D".to_string()),
            ];
            let sidebar: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
            let bottom: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
            let body_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(content_h))
                Space::Gap(Length::Number(SPACE_MD))
            };
            let body: NodeId = view! {
                column {
                    style: body_st
                    text { "Racing Viewport" }
                }
            };
            body_out.set(body);
            EuvAppShell::new("Euv".to_string(), sidebar, body, tokens)
                .route(route_sig)
                .bottom_nav(bottom)
                .page_padding(page_pad_sig)
                .auto_hide_chrome_on_scroll(true)
                .chrome_hidden_signal(chrome_hidden_sig)
                .mount()
        });
        let _: FrameStats = app.step_frame().unwrap();
        let _: FrameStats = app.step_frame().unwrap();

        let body_id: NodeId = body_cell.get();
        let init_pad: Edges = page_pad_sig.get_untracked();
        let init_body_rect: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(body_id)
                    .map(|n: &SceneNode| n.layout_box_ref().get_bounds())
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        let scroll_id: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.scroll_nodes()
                    .iter()
                    .copied()
                    .find(|nid: &NodeId| {
                        tree.is_node_visible(*nid) && tree.is_in_subtree(body_id, *nid)
                    })
                    .unwrap_or_default()
            },
            NodeId::default(),
        );
        assert_ne!(
            scroll_id,
            NodeId::default(),
            "{label}: missing scroll container"
        );

        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(195.0, 500.0),
        ));
        let mut prev_y: f32 = 0.0;
        let mut hide_flips: u32 = 0;
        let mut prev_hidden: bool = chrome_hidden_sig.get_untracked();
        for _ in 0..16u32 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 24.0)));
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            let cur_y: f32 = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id)
                        .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                        .unwrap_or(0.0)
                },
                0.0,
            );
            assert!(
                cur_y + 0.5 >= prev_y,
                "{label}: upward swipe must never snap scroll_y backward (prev={prev_y}, cur={cur_y})"
            );
            prev_y = cur_y;
            let cur_pad: Edges = page_pad_sig.get_untracked();
            assert!(
                (cur_pad.get_bottom() - init_pad.get_bottom()).abs() <= 0.1
                    && (cur_pad.get_top() - init_pad.get_top()).abs() <= 0.1,
                "{label}: page padding shifted mid-scroll (init={:?}, cur={:?})",
                init_pad,
                cur_pad
            );
            let cur_body_rect: Rect = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(body_id)
                        .map(|n: &SceneNode| n.layout_box_ref().get_bounds())
                        .unwrap_or_default()
                },
                Rect::default(),
            );
            assert!(
                (cur_body_rect.get_height() - init_body_rect.get_height()).abs() <= 0.5
                    && (cur_body_rect.get_y() - init_body_rect.get_y()).abs() <= 0.5,
                "{label}: body layout shifted during upward scroll (init={:?}, cur={:?})",
                init_body_rect,
                cur_body_rect
            );
            let cur_hidden: bool = chrome_hidden_sig.get_untracked();
            if cur_hidden != prev_hidden {
                hide_flips = hide_flips.saturating_add(1);
                prev_hidden = cur_hidden;
            }
        }
        assert!(
            hide_flips <= 1,
            "{label}: chrome_hidden oscillated during sustained upward scroll ({hide_flips} flips)"
        );
        assert_eq!(
            chrome_hidden_sig.get_untracked(),
            expect_hide,
            "{label}: unexpected settled chrome_hidden state"
        );
        for _ in 0..20u32 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        assert_eq!(
            chrome_hidden_sig.get_untracked(),
            expect_hide,
            "{label}: chrome_hidden drifted after settling frames"
        );
        let settled_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_id)
                    .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                    .unwrap_or(0.0)
            },
            0.0,
        );
        assert!(
            settled_y >= prev_y - 0.5,
            "{label}: scroll_y bounced backward while settling (prev={prev_y}, settled={settled_y})"
        );
        for _ in 0..10u32 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let final_settled_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_id)
                    .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                    .unwrap_or(0.0)
            },
            0.0,
        );
        assert!(
            (final_settled_y - settled_y).abs() <= 0.5,
            "{label}: scroll_y failed to converge after settling (settled={settled_y}, final={final_settled_y})"
        );

        for _ in 0..16u32 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -24.0)));
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        for _ in 0..10u32 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        assert!(
            !chrome_hidden_sig.get_untracked(),
            "{label}: scrolling back to top must reveal chrome cleanly"
        );
    }

    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}
