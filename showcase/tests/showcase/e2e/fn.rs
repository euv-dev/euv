use super::*;

#[test]
fn real_interactive_e2e_clicking_navigates_all_nine_routes_and_exercises_every_feature() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let frame_overview: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_overview.get_frame_hash(), 0);
    let f_reactive_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_REACTIVE);
    assert_eq!(state.get_route().get_untracked(), ROUTE_REACTIVE);
    assert_ne!(
        f_reactive_0.get_frame_hash(),
        frame_overview.get_frame_hash()
    );
    let f_inc: FrameStats = click_label(&mut app, "Increment (+1)");
    assert_eq!(state.get_counter().get_untracked(), 2);
    assert_eq!(state.get_doubled().get(), 4);
    assert_ne!(f_inc.get_frame_hash(), f_reactive_0.get_frame_hash());
    let f_batch: FrameStats = click_label(&mut app, "Batch (+10)");
    assert_eq!(state.get_counter().get_untracked(), 12);
    assert_eq!(state.get_doubled().get(), 24);
    assert_ne!(f_batch.get_frame_hash(), f_inc.get_frame_hash());
    let _: FrameStats = click_label(&mut app, "Reset");
    assert_eq!(state.get_counter().get_untracked(), 0);
    let f_render_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_RENDER);
    assert_eq!(state.get_route().get_untracked(), ROUTE_RENDER);
    assert_eq!(state.get_render_mode_index().get_untracked(), 2);
    let f_render_hy: FrameStats = click_label(&mut app, "Hybrid");
    assert_eq!(state.get_render_mode_index().get_untracked(), 3);
    assert_ne!(f_render_hy.get_frame_hash(), f_render_0.get_frame_hash());
    let f_render_hw: FrameStats = click_label(&mut app, "GPU");
    assert_eq!(state.get_render_mode_index().get_untracked(), 2);
    assert_ne!(f_render_hw.get_frame_hash(), f_render_hy.get_frame_hash());
    let f_win_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_WINDOW);
    assert_eq!(state.get_route().get_untracked(), ROUTE_WINDOW);
    let f_island: FrameStats = click_label(&mut app, "Toggle Dynamic Island");
    assert!(state.get_island_active().get_untracked());
    assert_eq!(state.get_island_progress().get_untracked(), 50);
    assert_ne!(f_island.get_frame_hash(), f_win_0.get_frame_hash());
    let _: FrameStats = click_label(&mut app, "Register euv:// Protocol");
    assert!(
        state
            .get_protocol_status()
            .get_untracked()
            .contains("Registered")
    );
    let _: FrameStats = click_label(&mut app, "Request Camera Permission");
    let cam_perm_text: String = state.get_camera_perm_status().get_untracked();
    assert!(cam_perm_text.contains("NotDetermined"));
    assert!(!cam_perm_text.contains("Granted"));
    let _: FrameStats = click_label(&mut app, "Announce A11y + Haptic");
    assert_eq!(state.get_a11y_announcements().get_untracked(), 1);
    assert_eq!(state.get_haptic_pulses().get_untracked(), 1);
    let a11y: A11yTree = app.a11y_tree();
    assert!(a11y.get_nodes().len() >= 10);
    let f_forms_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_FORMS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_FORMS);
    let inp_pt: Point = find_input_center_by_placeholder(&app, PLACEHOLDER_USERNAME);
    let _: FrameStats = click_at(&mut app, inp_pt);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, "_ok!".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    let f_typed: FrameStats = app.step_frame().unwrap();
    assert!(state.get_username().get_untracked().ends_with("_ok"));
    assert_ne!(f_typed.get_frame_hash(), f_forms_0.get_frame_hash());
    let bio_pt: Point = find_input_center_by_placeholder(&app, "Write notes...");
    let _: FrameStats = click_at(&mut app, bio_pt);
    app.dispatch_window_event(WindowEvent::TextInput(wid, " + E2E".to_string()));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_bio().get_untracked().ends_with(" + E2E"));
    let _: FrameStats = click_label(&mut app, "Pin Config");
    assert!(state.get_pin_toggled().get_untracked());
    let _: FrameStats = click_label(&mut app, "Prefer Hardware GPU Pipeline");
    assert!(!state.get_hardware_accel().get_untracked());
    let _: FrameStats = scroll_and_click_label(&mut app, "Enable deterministic frame telemetry");
    assert!(!state.get_agree_terms().get_untracked());
    let f_themes_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_THEMES);
    assert_eq!(state.get_route().get_untracked(), ROUTE_THEMES);
    let initial_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    let f_scheme: FrameStats = click_label(&mut app, "Cycle Design Scheme");
    assert_ne!(
        state.get_theme().get_scheme().get_untracked(),
        initial_scheme
    );
    assert_ne!(f_scheme.get_frame_hash(), f_themes_0.get_frame_hash());
    let f_dark: FrameStats = click_label(&mut app, "Toggle Light / Dark");
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_ne!(f_dark.get_frame_hash(), f_scheme.get_frame_hash());
    let f_data_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_DATA);
    assert_eq!(state.get_route().get_untracked(), ROUTE_DATA);
    let prev_scroll: f32 = state.get_list_scroll_y().get_untracked();
    let f_scroll: FrameStats = click_label(&mut app, "Scroll Down (+160px)");
    assert!((state.get_list_scroll_y().get_untracked() - (prev_scroll + 160.0)).abs() < 0.01);
    assert_ne!(f_scroll.get_frame_hash(), f_data_0.get_frame_hash());
    let _: FrameStats = click_label(&mut app, "Back to Top");
    assert!(state.get_list_scroll_y().get_untracked().abs() < 0.01);
    let f_game_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_GAME);
    assert_eq!(state.get_route().get_untracked(), ROUTE_GAME);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    let f_game_1: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    assert_ne!(f_game_1.get_frame_hash(), f_game_0.get_frame_hash());
    let f_ov_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_OVERLAYS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERLAYS);
    let f_modal: FrameStats = click_label(&mut app, "Open Dialog Modal");
    assert!(state.get_modal_open().get_untracked());
    assert_ne!(f_modal.get_frame_hash(), f_ov_0.get_frame_hash());
    let _: FrameStats = click_label(&mut app, "Close Modal");
    assert!(!state.get_modal_open().get_untracked());
    let _: FrameStats = click_label(&mut app, "Toggle Toast Banner");
    assert!(state.get_toast_visible().get_untracked());
    let _: FrameStats = click_label(&mut app, "Toggle Drawer");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_drawer_open().get_untracked());
    let _: FrameStats = click_label(&mut app, "Close Drawer");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!state.get_drawer_open().get_untracked());
    let _: FrameStats = click_label(&mut app, "Toggle Sheet");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_sheet_open().get_untracked());
    let _: FrameStats = click_label(&mut app, "Close Sheet");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!state.get_sheet_open().get_untracked());
    let _: FrameStats = click_label(&mut app, "Alert Dialog");
    assert!(state.get_alert_dialog_open().get_untracked());
    let _: FrameStats = click_label(&mut app, "Continue");
    assert!(!state.get_alert_dialog_open().get_untracked());
    assert!(state.get_alert_dialog_confirmed().get_untracked());
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_DISPLAY);
    assert_eq!(state.get_route().get_untracked(), ROUTE_DISPLAY);
    let _: FrameStats = click_label(&mut app, "@euv-dev");
    assert!(state.get_hover_card_open().get_untracked());
    let f_dyn_0: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_DYNAMIC);
    assert_eq!(state.get_route().get_untracked(), ROUTE_DYNAMIC);
    let _: FrameStats = scroll_and_click_label(&mut app, "Download Partial WASM v1");
    assert_eq!(
        state.get_dynamic_hub().component_version(SLOT_WASM_WIDGET),
        1
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Increment Sibling (+1)");
    assert_eq!(state.get_sibling_counter().get_untracked(), 1);
    let f_dyn_banner_v1: FrameStats = scroll_and_click_label(&mut app, "Push Banner v1 (JSON)");
    assert_eq!(
        state.get_dynamic_hub().component_version(SLOT_PROMO_BANNER),
        1
    );
    assert_eq!(state.get_sibling_counter().get_untracked(), 1);
    assert_ne!(f_dyn_banner_v1.get_frame_hash(), f_dyn_0.get_frame_hash());
    let _: FrameStats = scroll_and_click_label(&mut app, "Claim Dynamic Offer");
    assert!(
        state
            .get_dynamic_action_log()
            .get_untracked()
            .contains("claim_offer")
    );
    let f_dyn_banner_v2: FrameStats = scroll_and_click_label(&mut app, "Push Banner v2 (Native)");
    assert_eq!(
        state.get_dynamic_hub().component_version(SLOT_PROMO_BANNER),
        2
    );
    assert_ne!(
        f_dyn_banner_v2.get_frame_hash(),
        f_dyn_banner_v1.get_frame_hash()
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Patch Metrics Widget");
    assert_eq!(
        state
            .get_dynamic_hub()
            .component_version(SLOT_METRICS_WIDGET),
        1
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Rollback Banner");
    assert_eq!(
        state.get_dynamic_hub().component_version(SLOT_PROMO_BANNER),
        1
    );
    let f_dyn_page_v1: FrameStats = scroll_and_click_label(&mut app, "Hot-Update Page (v1)");
    assert_eq!(state.get_dynamic_hub().page_version(ROUTE_DYNAMIC_PANEL), 1);
    assert_ne!(
        f_dyn_page_v1.get_frame_hash(),
        f_dyn_banner_v2.get_frame_hash()
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Apply Atomic Bundle");
    assert_eq!(
        state
            .get_dynamic_hub()
            .component_version(SLOT_METRICS_WIDGET),
        2
    );
    assert_eq!(state.get_dynamic_hub().page_version(ROUTE_DYNAMIC_PANEL), 2);
    let f_promo: FrameStats = scroll_and_click_label(&mut app, "Inject & Visit /promo-live");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_route().get_untracked(), ROUTE_PROMO_LIVE);
    assert!(state.get_dynamic_hub().has_dynamic_page(ROUTE_PROMO_LIVE));
    assert_ne!(f_promo.get_frame_hash(), f_dyn_page_v1.get_frame_hash());
    let _: FrameStats = click_label(&mut app, "Return to Dynamic OTA");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_route().get_untracked(), ROUTE_DYNAMIC);
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_OVERVIEW);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
}

#[test]
fn compact_route_menu_theme_scroll_focus_and_resize_regression_flow() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform_with_viewport(
            PlatformKind::Ios,
            RenderMode::Software,
            320,
            568,
            2.0,
            SafeAreaInsets::default(),
        )
        .unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let initial_mode: ThemeMode = state.get_theme().get_mode().get_untracked();
    let _: FrameStats = app.step_frame().unwrap();
    let menu_button: Point = find_a11y_center(&app, "Menu");
    let _: FrameStats = click_at(&mut app, menu_button);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = click_label(&mut app, NAV_LABEL_THEMES);
    assert_eq!(state.get_route().get_untracked(), ROUTE_THEMES);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(160.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 2600.0)));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let find_theme_input: fn(&App) -> Point = |app: &App| -> Point {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if let NodeKind::Input(input_state) = node.get_kind()
                        && input_state.get_placeholder().as_str() == THEMES_PREVIEW_INPUT
                        && let Some(bounds) =
                            tree.node_screen_bounds(NodeId::new(idx as u32, node.get_generation()))
                    {
                        return Point::new(
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        );
                    }
                }
                Point::new(-1.0, -1.0)
            },
            Point::new(-1.0, -1.0),
        )
    };
    let input: Point = find_theme_input(&app);
    assert!(
        input.get_x() >= 0.0 && input.get_y() >= 0.0 && input.get_y() <= 568.0,
        "theme preview input was not visible after scrolling: {input:?}"
    );
    let _: FrameStats = click_at(&mut app, input);
    let focused_before: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert!(focused_before.is_some());
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let scroll_before: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    node.get_alive() && matches!(node.get_kind(), NodeKind::ScrollView)
                })
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(scroll_before > 0.0);
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    assert_ne!(state.get_theme().get_mode().get_untracked(), initial_mode);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        focused_before
    );
    let scheme_button: Point = find_a11y_center(&app, BTN_SCHEME_A11Y);
    let _: FrameStats = click_at(&mut app, scheme_button);
    let focus_before_resize: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    let assert_menu_inside: fn(&App, u32, u32) = |app: &App, vw: u32, vh: u32| {
        let menus: Vec<Rect> = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_nodes()
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, node): (usize, &SceneNode)| {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if !node.get_alive()
                            || !tree.is_node_visible(nid)
                            || !node
                                .a11y_props_ref()
                                .is_some_and(|props: &A11yProps| props.get_role() == A11yRole::Menu)
                        {
                            return None;
                        }
                        tree.node_screen_bounds(nid)
                    })
                    .collect()
            },
            Vec::new(),
        );
        assert_eq!(
            menus.len(),
            1,
            "expected one visible scheme menu at {vw}x{vh}"
        );
        let menu: Rect = menus[0];
        assert!(
            menu.get_x() >= -0.5
                && menu.get_y() >= -0.5
                && menu.right() <= vw as f32 + 0.5
                && menu.bottom() <= vh as f32 + 0.5,
            "scheme menu outside {vw}x{vh}: {menu:?}"
        );
    };
    assert_menu_inside(&app, 320, 568);
    app.queue_window_command(WindowCommand::SetSize(wid, 568, 320));
    app.dispatch_window_event(WindowEvent::Resized(wid, 568, 320, 2.0));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_menu_inside(&app, 568, 320);
    assert_eq!(state.get_route().get_untracked(), ROUTE_THEMES);
    let focused_after: Option<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None);
    assert_eq!(focused_after, focus_before_resize);
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(state.get_theme().get_mode().get_untracked(), initial_mode);
    assert_menu_inside(&app, 568, 320);
    let pick_label: &str = scheme_display_label(DesignScheme::Cupertino);
    let pick_point: Point = find_a11y_center(&app, pick_label);
    assert!(pick_point.get_x() >= 0.0 && pick_point.get_y() <= 320.0);
    let _: FrameStats = click_at(&mut app, pick_point);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::Cupertino
    );
    assert_eq!(state.get_route().get_untracked(), ROUTE_THEMES);
    let scroll_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    node.get_alive() && matches!(node.get_kind(), NodeKind::ScrollView)
                })
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!((scroll_after - scroll_before).abs() <= 1.0);
    app.queue_window_command(WindowCommand::SetSize(wid, 959, 568));
    app.dispatch_window_event(WindowEvent::Resized(wid, 959, 568, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(find_a11y_center(&app, "Menu").get_x() >= 0.0);
    app.queue_window_command(WindowCommand::SetSize(wid, 960, 568));
    app.dispatch_window_event(WindowEvent::Resized(wid, 960, 568, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(find_a11y_center(&app, "Menu").get_x(), -1.0);
    assert_eq!(state.get_route().get_untracked(), ROUTE_THEMES);
}

#[test]
fn showcase_supports_render_mode_switching_and_theme_cycling() {
    ReactiveRuntime::reset();
    let sw_stats: FrameStats = run_headless_smoke(RenderMode::Software).unwrap();
    let hw_stats: FrameStats = run_headless_smoke(RenderMode::Hardware).unwrap();
    let hy_stats: FrameStats = run_headless_smoke(RenderMode::Hybrid).unwrap();
    assert_ne!(sw_stats.get_frame_hash(), 0);
    assert!(hw_stats.get_draw_batches() >= 1);
    assert!(hy_stats.get_draw_batches() >= 1);
    assert_ne!(hy_stats.get_frame_hash(), 0);
    let state: ShowcaseState = ShowcaseState::default();
    let initial: DesignScheme = state.get_theme().get_scheme().get_untracked();
    state.next_scheme();
    assert_ne!(state.get_theme().get_scheme().get_untracked(), initial);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    state.toggle_theme_mode();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let _: bool = state.get_render_mode_index().set(2);
    assert_eq!(state.selected_render_mode(), RenderMode::Hardware);
}

#[test]
fn instant_responsive_resize_adapts_shell_and_all_ten_pages_without_horizontal_overflow() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let f_desk: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_context().get_breakpoint().get_untracked(),
        Breakpoint::Expanded
    );
    app.queue_window_command(WindowCommand::SetSize(wid, 768, 1024));
    app.dispatch_window_event(WindowEvent::Resized(wid, 768, 1024, 1.0));
    let f_tab: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_context().get_breakpoint().get_untracked(),
        Breakpoint::Medium
    );
    assert_ne!(f_tab.get_frame_hash(), f_desk.get_frame_hash());
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let f_mob: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        app.get_context().get_breakpoint().get_untracked(),
        Breakpoint::Compact
    );
    assert_ne!(f_mob.get_frame_hash(), f_tab.get_frame_hash());
    let menu_pt: Point = find_a11y_center(&app, "Menu");
    let f_menu_open: FrameStats = click_at(&mut app, menu_pt);
    assert_ne!(f_menu_open.get_frame_hash(), f_mob.get_frame_hash());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = click_label(&mut app, NAV_LABEL_REACTIVE);
    assert_eq!(state.get_route().get_untracked(), ROUTE_REACTIVE);
    let routes: [&str; 16] = [
        ROUTE_OVERVIEW,
        ROUTE_CHARTS,
        ROUTE_MARKDOWN,
        ROUTE_REACTIVE,
        ROUTE_RENDER,
        ROUTE_WINDOW,
        ROUTE_FORMS,
        ROUTE_THEMES,
        ROUTE_DATA,
        ROUTE_GAME,
        ROUTE_GAME_3D,
        ROUTE_MEDIA,
        ROUTE_LAB,
        ROUTE_OVERLAYS,
        ROUTE_DYNAMIC,
        ROUTE_STRESS,
    ];
    let sizes: [(u32, u32, Breakpoint); 3] = [
        (390, 844, Breakpoint::Compact),
        (768, 1024, Breakpoint::Medium),
        (1280, 800, Breakpoint::Expanded),
    ];
    for (vw, vh, expected_bp) in sizes.into_iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            app.get_context().get_breakpoint().get_untracked(),
            expected_bp
        );
        for route in routes.iter() {
            let _: bool = state.get_route().set_if_changed((*route).to_string());
            let stats: FrameStats = app.step_frame().unwrap();
            assert_ne!(stats.get_frame_hash(), 0);
            let overflows: Vec<(f32, f32, String)> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut out: Vec<(f32, f32, String)> = Vec::new();
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if !tree.is_node_visible(nid) {
                            continue;
                        }
                        let mut clipped_by_scroll: bool = false;
                        let mut anc: Option<NodeId> = node.parent_id();
                        while let Some(pid) = anc {
                            if let Some(pnode) = tree.get_node(pid) {
                                let pb: Rect = pnode.get_layout_box().get_bounds();
                                if pnode.get_style().get_layout().get_overflow() == Overflow::Scroll
                                    && pb.get_width() > 0.0
                                    && pb.right() <= (vw as f32) + 1.5
                                {
                                    clipped_by_scroll = true;
                                    break;
                                }
                                anc = pnode.parent_id();
                            } else {
                                break;
                            }
                        }
                        if clipped_by_scroll {
                            continue;
                        }
                        let rect_bounds: Rect = node.get_layout_box().get_bounds();
                        if rect_bounds.get_width() > 0.0 && rect_bounds.right() > (vw as f32) + 1.5
                        {
                            let tag: String = match node.get_kind() {
                                NodeKind::Text(blend_factor) => format!("Text({blend_factor})"),
                                other => format!("{other:?}"),
                            };
                            out.push((rect_bounds.get_x(), rect_bounds.right(), tag));
                        }
                    }
                    out
                },
                Vec::new(),
            );
            assert!(
                overflows.is_empty(),
                "route `{route}` overflowed horizontally at {vw}x{vh}: {overflows:?}"
            );
        }
    }
}

#[test]
fn fast_wheel_scroll_scrollbar_slider_drag_animations_touch_scroll_and_game_keys_work_e2e() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_DATA);
    assert_eq!(state.get_route().get_untracked(), ROUTE_DATA);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!app.has_active_animations());
    let vlist_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if item_count.get_alive() && item_count.virtual_scroll_metrics().is_some() {
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if let Some(blue_val) = tree.node_screen_bounds(nid) {
                        return blue_val;
                    }
                }
            }
            Rect::default()
        },
        Rect::default(),
    );
    assert!(vlist_rect.get_width() > 100.0 && vlist_rect.get_height() > 100.0);
    let hover_pt: Point = Point::new(
        vlist_rect.get_x() + vlist_rect.get_width() * 0.5,
        vlist_rect.get_y() + vlist_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(hover_pt.get_x(), hover_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let start_scroll: f32 = state.get_list_scroll_y().get_untracked();
    for _ in 0..25 {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 96.0)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let end_scroll: f32 = state.get_list_scroll_y().get_untracked();
    assert!(
        end_scroll >= start_scroll + 2000.0,
        "fast wheel scroll stalled: start={start_scroll} end={end_scroll}"
    );
    let synced_metrics: Option<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().find_map(|scene_node: &SceneNode| {
                if scene_node.get_alive() {
                    scene_node.virtual_scroll_metrics()
                } else {
                    None
                }
            })
        },
        None,
    );
    assert!(
        synced_metrics
            .map(|(vy, total_h): (f32, f32)| (vy - end_scroll).abs() < 1.0 && total_h > 100_000.0)
            .unwrap_or(false)
    );
    let sb_x: f32 = vlist_rect.right() - 5.0;
    let sb_mid_y: f32 = vlist_rect.get_y() + vlist_rect.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(sb_x, sb_mid_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(sb_x, sb_mid_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let mid_scroll: f32 = state.get_list_scroll_y().get_untracked();
    assert!(
        mid_scroll > 1_400_000.0 && mid_scroll < 1_800_000.0,
        "virtual scrollbar mid-track click expected ~1.6M, got {mid_scroll}"
    );
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_FORMS);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let slider_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                if node_entry.get_alive()
                    && matches!(node_entry.get_kind(), NodeKind::Canvas(_))
                    && node_entry
                        .get_handlers()
                        .handler_for(&EventKind::PointerMove(Point::default()))
                        .is_some()
                {
                    let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                    if let Some(byte_val) = tree.node_screen_bounds(nid) {
                        return byte_val;
                    }
                }
            }
            Rect::default()
        },
        Rect::default(),
    );
    assert!(slider_bounds.get_width() > 80.0);
    let drag_start_x: f32 = slider_bounds.get_x() + slider_bounds.get_width() * 0.15;
    let drag_end_x: f32 = slider_bounds.get_x() + slider_bounds.get_width() * 0.88;
    let slider_mid_y: f32 = slider_bounds.get_y() + slider_bounds.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(drag_start_x, slider_mid_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let val_after_down: f32 = state.get_slider_value().get_untracked();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(drag_end_x, slider_mid_y + 42.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(drag_end_x, slider_mid_y + 42.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let val_after_drag: f32 = state.get_slider_value().get_untracked();
    assert!(
        val_after_down < 25.0 && val_after_drag > 80.0,
        "slider drag failed: down={val_after_down} drag={val_after_drag}"
    );
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_OVERLAYS);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = click_label(&mut app, "Open Dialog Modal");
    assert!(app.has_active_animations());
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!app.has_active_animations());
    let _: FrameStats = click_at(&mut app, Point::new(12.0, 12.0));
    assert!(!state.get_modal_open().get_untracked());
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!app.has_active_animations());
    let _: FrameStats = click_label(&mut app, "Alert Dialog");
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_alert_dialog_open().get_untracked());
    let _: FrameStats = click_at(&mut app, Point::new(12.0, 12.0));
    assert!(!state.get_alert_dialog_open().get_untracked());
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_GAME);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    let f_game_a: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let f_game_b: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
    ));
    assert_ne!(f_game_a.get_frame_hash(), f_game_b.get_frame_hash());
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 3.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_FORMS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_FORMS);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 195.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 195.0, 120.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 195.0, 120.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let mobile_scrolled: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|target_node: &SceneNode| {
                target_node.get_alive()
                    && target_node.get_layout_box().get_scroll_offset().get_y() > 50.0
            })
        },
        false,
    );
    assert!(
        mobile_scrolled,
        "touch pan drag failed to scroll mobile viewport"
    );
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_GAME_3D);
    assert_eq!(state.get_route().get_untracked(), ROUTE_GAME_3D);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let f3d_before: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), Modifiers::default(), false),
    ));
    let f3d_hood: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('c'), Modifiers::default(), false),
    ));
    assert_eq!(state.get_engine3d_camera_mode().get_untracked(), 1);
    assert_ne!(f3d_before.get_frame_hash(), f3d_hood.get_frame_hash());
    for expected_cam in [6_u8, 2, 3, 0] {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Character('c'), Modifiers::default(), false),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        app.dispatch_window_event(WindowEvent::KeyUp(
            wid,
            KeyEvent::new(KeyCode::Character('c'), Modifiers::default(), false),
        ));
        assert_eq!(
            state.get_engine3d_camera_mode().get_untracked(),
            expected_cam
        );
    }
    let _: bool = state.get_engine3d_import_queue().set_if_changed(1);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(
        state
            .get_engine3d_import_status()
            .get_untracked()
            .contains("Imported")
    );
    let _: bool = state.get_engine3d_import_queue().set_if_changed(2);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let f3d_after: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    assert_eq!(
        state
            .get_engine3d_quality()
            .get_untracked()
            .get_ray_tracing(),
        RayTracingMode::FullPathTracedGi
    );
    assert_ne!(f3d_before.get_frame_hash(), f3d_after.get_frame_hash());
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_MEDIA);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MEDIA);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = scroll_and_click_label(&mut app, "Next Frame");
    assert_eq!(state.get_media_gif().get_untracked().get_current_frame(), 1);
    let _: FrameStats = scroll_and_click_label(&mut app, "Trigger LIVE");
    assert!(state.get_media_live().get_untracked().get_active_motion());
    let _: FrameStats = scroll_and_click_label(&mut app, "Play Video");
    assert_eq!(
        state.get_media_video().get_untracked().get_state(),
        PlaybackState::Playing
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Play Audio");
    assert_eq!(
        state.get_media_audio().get_untracked().get_state(),
        PlaybackState::Playing
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Next Page");
    assert_eq!(state.get_media_pdf().get_untracked().get_current_page(), 1);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(10, 500.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(11, 560.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(11, 660.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(10, 500.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(11, 660.0, 400.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.get_media_pdf().get_untracked().get_zoom() > 1.0);
    assert_eq!(
        app.get_context()
            .get_gesture()
            .get_untracked()
            .map(|green_val: GestureEvent| green_val.get_kind()),
        Some(GestureEventKind::Pinch)
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Open euv Media Engine Spec");
    assert!(
        state
            .get_media_html_link_log()
            .get_untracked()
            .contains("euv://docs/media-engine")
    );
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_LAB);
    assert_eq!(state.get_route().get_untracked(), ROUTE_LAB);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_WINDOW);
    assert_eq!(state.get_route().get_untracked(), ROUTE_WINDOW);
    let stuck_hover_count: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|normal_vec: &&SceneNode| {
                    normal_vec.get_alive()
                        && normal_vec.get_interaction().get_hovered()
                        && normal_vec.get_style().get_paint().get_cursor() == CursorIcon::Pointer
                })
                .count()
        },
        0,
    );
    assert!(
        stuck_hover_count <= 1,
        "clicked sidebar items must never retain stuck hover states (found {stuck_hover_count})"
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(state.get_route().get_untracked(), ROUTE_LAB);
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_OVERLAYS);
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = click_label(&mut app, "Open Dialog Modal");
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_modal_open().get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        !state.get_modal_open().get_untracked(),
        "System Back must dismiss top EuvOverlayStack modal first"
    );
    assert_eq!(
        state.get_route().get_untracked(),
        ROUTE_OVERLAYS,
        "System Back consumed by modal must not pop the active route"
    );
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_LAB);
    let _: FrameStats = scroll_and_click_label(&mut app, "Increment Preserved Counter");
    let preserved_before: u32 = state.get_lab_resize_preserve_count().get_untracked();
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 3.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        state.get_lab_resize_preserve_count().get_untracked(),
        preserved_before,
        "Live viewport resize must update layout only without clearing data"
    );
}

#[test]
fn global_wasm_takeover_responds_to_clicks_and_restores_native_shell() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_DYNAMIC);
    assert_eq!(state.get_route().get_untracked(), ROUTE_DYNAMIC);
    let _: FrameStats = scroll_and_click_label(&mut app, "Download Global WASM v1");
    assert_eq!(
        state
            .get_wasm_manager()
            .global_version_signal()
            .get_untracked(),
        1
    );
    let _: FrameStats = click_label(&mut app, "Invoke Global WASM Action (+1)");
    assert!(
        state
            .get_wasm_fault_status()
            .get_untracked()
            .contains("state=1"),
        "expected Global WASM click to update state=1, got: {}",
        state.get_wasm_fault_status().get_untracked()
    );
    let has_state1: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive() && matches!(scene_node.get_kind(), NodeKind::Text(time_step) if time_step.contains("STATE #1"))
            })
        },
        false,
    );
    assert!(
        has_state1,
        "expected Global WASM UI to re-render live STATE #1 after click"
    );
    let _: FrameStats = click_label(&mut app, "Return to Native Shell");
    assert_eq!(
        state
            .get_wasm_manager()
            .global_version_signal()
            .get_untracked(),
        0
    );
    let alive_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|target_node: &&SceneNode| target_node.get_alive())
                .filter_map(|node_entry: &SceneNode| match node_entry.get_kind() {
                    NodeKind::Text(blend_factor) => Some(blend_factor.clone()),
                    _ => None,
                })
                .collect()
        },
        Vec::new(),
    );
    let has_brand: bool = alive_texts
        .iter()
        .any(|text_value: &String| text_value == SHOWCASE_BRAND);
    assert!(
        has_brand,
        "expected native EuvAppShell to be restored; alive_texts={alive_texts:?}"
    );
}

#[test]
fn responsive_five_widths_virtual_list_alignment_and_ai_schema_hooks_pass_zero_overflow() {
    let viewports: [(u32, u32); 5] = [
        (360, 800),
        (390, 844),
        (768, 1024),
        (1280, 800),
        (1440, 900),
    ];
    let routes: [&str; 16] = [
        ROUTE_OVERVIEW,
        ROUTE_CHARTS,
        ROUTE_MARKDOWN,
        ROUTE_LAB,
        ROUTE_REACTIVE,
        ROUTE_RENDER,
        ROUTE_WINDOW,
        ROUTE_FORMS,
        ROUTE_THEMES,
        ROUTE_DATA,
        ROUTE_GAME,
        ROUTE_GAME_3D,
        ROUTE_MEDIA,
        ROUTE_OVERLAYS,
        ROUTE_DYNAMIC,
        ROUTE_STRESS,
    ];
    for (vw, vh) in viewports.into_iter() {
        ReactiveRuntime::reset();
        let (mut app, state): (App, ShowcaseState) =
            create_showcase_app(true, RenderMode::Software).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 2.0));
        let _: FrameStats = app.step_frame().unwrap();
        let hooks: AiAppHooks = state.build_ai_hooks();
        for route in routes.into_iter() {
            let nav: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
                &mut app,
                AiSchemaRequest::ExecuteAction {
                    action: AiAction::Navigate {
                        route: route.to_string(),
                    },
                },
                Some(&hooks),
            );
            assert!(nav.get_ok());
            for _ in 0..8 {
                if !app.has_active_animations() {
                    break;
                }
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let snap: AiRuntimeSnapshot =
                AiSchemaProtocol::snapshot_with_hooks(&app, true, Some(&hooks));
            assert_eq!(snap.get_window().active_route_value(), Some(route));
            assert!(snap.get_reactive().get_live_signals() > 0);
            assert!(!snap.get_accessibility_tree().is_empty());
            assert!(snap.game_stats_value().is_some());
            let overflows: Vec<String> = snap
                .get_anomalies()
                .iter()
                .filter(|alpha_val: &&AiLayoutAnomaly| {
                    alpha_val.get_kind() == AiAnomalyKind::HorizontalOverflow
                })
                .map(|first_val: &AiLayoutAnomaly| first_val.get_message().clone())
                .collect();
            assert!(
                overflows.is_empty(),
                "Horizontal overflow at {vw}x{vh} route {route}: {overflows:?}"
            );
        }
        if vw == 1440 {
            let _: bool = state.get_route().set_if_changed(ROUTE_DATA.to_string());
            let _: FrameStats = app.step_frame().unwrap();
            let row20_y: f32 = find_text_center(&app, "Virtual Row #20").get_y();
            let row17_y: f32 = find_text_center(&app, "Virtual Row #17").get_y();
            assert!(
                row20_y > row17_y && row20_y > 0.0,
                "Expected Virtual Row #20 aligned inside viewport below clipped overscan"
            );
            let theme_resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
                &mut app,
                AiSchemaRequest::ExecuteAction {
                    action: AiAction::SetTheme {
                        scheme: Some("Linear".to_string()),
                        mode: Some("Dark".to_string()),
                    },
                },
                Some(&hooks),
            );
            assert!(theme_resp.get_ok());
            assert_eq!(
                state.get_theme().get_scheme().get_untracked(),
                DesignScheme::Linear
            );
            assert_eq!(
                state.get_theme().get_mode().get_untracked(),
                ThemeMode::Dark
            );
            let game_resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
                &mut app,
                AiSchemaRequest::ExecuteAction {
                    action: AiAction::GameControl {
                        command: "camera_mode".to_string(),
                        payload: AiSchemaProtocol::parse_json_value("2"),
                    },
                },
                Some(&hooks),
            );
            assert!(game_resp.get_ok());
            assert_eq!(state.get_engine3d_camera_mode().get_untracked(), 2);
        }
    }
}

#[test]
fn multitouch_lifecycle_stale_cleanup_and_smooth_scroll_inertia_never_freeze() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_LAB.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let touches_sig: Signal<Vec<(u64, Point)>> = app.get_context().get_active_touches();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 500.0, 360.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 580.0, 360.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, 640.0, 390.0),
    ));
    assert_eq!(touches_sig.get_untracked().len(), 3);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(2, 610.0, 370.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 610.0, 370.0),
    ));
    assert_eq!(touches_sig.get_untracked().len(), 2);
    app.reconcile_active_touch_ids(&[1]);
    assert_eq!(touches_sig.get_untracked().len(), 1);
    assert_eq!(touches_sig.get_untracked()[0].0, 1);
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
    assert!(touches_sig.get_untracked().is_empty());
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(10, 520.0, 360.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(11, 600.0, 360.0),
    ));
    app.dispatch_window_event(WindowEvent::Focused(wid, false));
    assert!(touches_sig.get_untracked().is_empty());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(520.0, 360.0),
    ));
    assert_eq!(touches_sig.get_untracked().len(), 1);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            0,
            PointerDevice::Mouse,
            Point::new(530.0, 360.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert!(touches_sig.get_untracked().is_empty());
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 2.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 195.0, 500.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, 240.0, 500.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, 240.0, 500.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 195.0, 340.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 195.0, 340.0),
    ));
    let scroll_at_release: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(
        scroll_at_release > 80.0,
        "expected multi-touch handoff drag to scroll without freeze, got {scroll_at_release}"
    );
    for _ in 0..12 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let scroll_after_fling: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(
        scroll_after_fling > scroll_at_release,
        "expected smooth inertial fling glide after lift: release={scroll_at_release} after={scroll_after_fling}"
    );
    assert!(touches_sig.get_untracked().is_empty());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, 195.0, 500.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(3, 195.0, 440.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(3, 195.0, 440.0),
    ));
    assert!(
        !app.has_active_animations(),
        "holding finger stationary before lift should cancel accidental fling"
    );
}

#[test]
fn interactive_stress_lab_buttons_execute_live_benchmarks_and_update_telemetry() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_STRESS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_STRESS);
    assert_eq!(state.get_stress_results().get_untracked().len(), 10);
    let _: FrameStats = scroll_and_click_label(&mut app, "Run 100k List");
    let _: FrameStats = scroll_and_click_label(&mut app, "Run 2k Layout");
    let _: FrameStats = scroll_and_click_label(&mut app, "Run Drawer Anim");
    let _: FrameStats = scroll_and_click_label(&mut app, "Run 240Hz Touch");
    let results: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    let ran_count: usize = results
        .iter()
        .filter(|red_val: &&StressCaseResult| {
            red_val.get_runs() > 0 && red_val.get_iterations() > 0
        })
        .count();
    assert_eq!(ran_count, 4);
    assert!(
        state
            .get_stress_summary()
            .get_untracked()
            .contains("tap_drift=0.00px")
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Reset Telemetry");
    let reset_rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    assert!(
        reset_rows
            .iter()
            .all(|radius_val: &StressCaseResult| radius_val.get_runs() == 0)
    );
}

#[test]
fn showcase_freeze_lifecycle_markdown_studio_3d_max_defaults_and_double_back_exit_work() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let q3d: RenderQualityConfig = state.get_engine3d_quality().get_untracked();
    assert_eq!(q3d.get_preset(), QualityPreset::Cinematic);
    assert_eq!(q3d.get_ray_tracing(), RayTracingMode::FullPathTracedGi);
    assert!((q3d.get_resolution_scale() - 1.0).abs() < 0.01);
    assert!(state.get_game3d_host().get_paused().get());
    assert!(state.get_game_host().get_paused().get());
    let _: FrameStats = click_label(&mut app, NAV_LABEL_MARKDOWN);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    assert!(state.get_lifecycle_freezes().get_untracked() >= 1);
    assert!(state.get_router().get_frozen_count().get_untracked() >= 1);
    let _: FrameStats = click_label(&mut app, "Switch Eva Light / Dark Bold");
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let _: FrameStats = click_label(&mut app, "Emit Custom Event");
    let banner: ShowcaseGlobalBanner = GlobalState::get::<ShowcaseGlobalBanner>().unwrap();
    assert_eq!(banner.get_pulses(), 1);
    assert_eq!(banner.get_last_source(), ROUTE_MARKDOWN);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    assert!(app.get_running());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(app.get_running());
    assert!(!app.get_context().get_exit_requested().get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    assert!(app.get_context().get_exit_requested().get_untracked());
    assert!(!app.get_running());
}

#[test]
fn twitter_bottom_nav_swipe_routing_live_fps_drawer_drag_and_dropdown_width_work() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let has_fps_badge: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && scene_node
                        .a11y_props_ref()
                        .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == "Live FPS")
            })
        },
        false,
    );
    assert!(has_fps_badge);
    let has_home_dir: bool = find_text_center(&app, HOME_DIR_TITLE).get_x() >= 0.0;
    assert!(has_home_dir);
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_MARKDOWN);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_OVERVIEW);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(77, 900.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(77, 420.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(77, 420.0, 400.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = click_label(&mut app, BNAV_HOME_LABEL);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    let _: FrameStats = click_label(&mut app, BNAV_DOCS_LABEL);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_OVERLAYS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERLAYS);
    let _: FrameStats = click_label(&mut app, "Quick Actions");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_dropdown_open().get_untracked());
    let (trigger_w, menu_w): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut trig: f32 = 0.0;
            let mut menu: f32 = 0.0;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() || node.get_style().get_layout().get_display() == Display::None
                {
                    continue;
                }
                if let Some(a11y) = node.a11y_props() {
                    if a11y.get_label() == "Quick Actions" {
                        trig = node.get_layout_box().get_bounds().get_width();
                    } else if a11y.get_role() == A11yRole::Menu && menu == 0.0 {
                        menu = node.get_layout_box().get_bounds().get_width();
                    }
                }
            }
            (trig, menu)
        },
        (0.0, 0.0),
    );
    assert!(trigger_w > 300.0);
    assert!((trigger_w - menu_w).abs() < 1.0);
    let _: FrameStats = click_at(&mut app, Point::new(8.0, 8.0));
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!state.get_dropdown_open().get_untracked());
    let _: FrameStats = click_label(&mut app, "Toggle Sheet");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_sheet_open().get_untracked());
    let sheet_grab_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive()
                    && node.get_style().get_paint().get_cursor() == CursorIcon::NsResize
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(blue_val) = tree.node_screen_bounds(nid)
                        && blue_val.get_width() > 20.0
                    {
                        return Point::new(
                            blue_val.get_x() + blue_val.get_width() * 0.5,
                            blue_val.get_y() + blue_val.get_height() * 0.5,
                        );
                    }
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    );
    assert!(sheet_grab_pt.get_x() >= 0.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(sheet_grab_pt.get_x(), sheet_grab_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(sheet_grab_pt.get_x(), sheet_grab_pt.get_y() - 120.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(sheet_grab_pt.get_x(), sheet_grab_pt.get_y() - 120.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(state.get_sheet_open().get_untracked());
    let expanded_grab_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive()
                    && node.get_style().get_paint().get_cursor() == CursorIcon::NsResize
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(byte_val) = tree.node_screen_bounds(nid)
                        && byte_val.get_width() > 20.0
                    {
                        return Point::new(
                            byte_val.get_x() + byte_val.get_width() * 0.5,
                            byte_val.get_y() + byte_val.get_height() * 0.5,
                        );
                    }
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    );
    assert!(expanded_grab_pt.get_y() < sheet_grab_pt.get_y() - 60.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(expanded_grab_pt.get_x(), expanded_grab_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(expanded_grab_pt.get_x(), expanded_grab_pt.get_y() + 260.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(expanded_grab_pt.get_x(), expanded_grab_pt.get_y() + 260.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(!state.get_sheet_open().get_untracked());
}

#[test]
fn theme_toggle_and_scheme_cycle_preserve_scroll_and_do_not_remount_pages() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let mounts_before: u32 = state.get_lifecycle_mounts().get_untracked();
    let md_scroll_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut best: Option<(f32, NodeId)> = None;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive()
                    || !matches!(item_count.get_kind(), NodeKind::ScrollView)
                    || item_count.get_style().get_layout().get_display() == Display::None
                {
                    continue;
                }
                let lb: LayoutBox = item_count.get_layout_box();
                let max_y: f32 = (lb.get_content_size().get_height()
                    - lb.get_content_bounds().get_height())
                .max(0.0);
                if max_y > 300.0
                    && best
                        .map(|node_id: (f32, NodeId)| max_y > node_id.0)
                        .unwrap_or(true)
                {
                    best = Some((max_y, NodeId::new(idx as u32, item_count.get_generation())));
                }
            }
            best.map(|target_node_id: (f32, NodeId)| target_node_id.1)
                .unwrap()
        },
        NodeId::default(),
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(md_scroll_id) {
                node.get_mut_layout_box()
                    .set_scroll_offset(Point::new(0.0, 260.0));
            }
        },
        (),
    );
    let f_light: FrameStats = app.step_frame().unwrap();
    state.toggle_theme_mode();
    let f_dark: FrameStats = app.step_frame().unwrap();
    assert_eq!(state.get_lifecycle_mounts().get_untracked(), mounts_before);
    assert_ne!(f_dark.get_frame_hash(), f_light.get_frame_hash());
    let scroll_after_dark: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(md_scroll_id)
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!((scroll_after_dark - 260.0).abs() <= 1.0);
    state.next_scheme();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(state.get_lifecycle_mounts().get_untracked(), mounts_before);
    let scroll_after_scheme: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(md_scroll_id)
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!((scroll_after_scheme - 260.0).abs() <= 1.0);
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let scroll_after_freeze: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(md_scroll_id)
                .map(|node_entry: &SceneNode| {
                    node_entry.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!((scroll_after_freeze - 260.0).abs() <= 1.0);
    let _: bool = state.get_cmd_palette_open().set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let expected_card_bg: Color =
        ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get())
            .get_palette()
            .get_card();
    let cmd_modal_matches_theme: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|normal_vec: &SceneNode| {
                normal_vec.get_alive()
                    && matches!(normal_vec.get_kind(), NodeKind::Text(time_step) if time_step == CMD_MODAL_TITLE)
                    && normal_vec.parent_id()
                        .and_then(|pid: NodeId| tree.get_node(pid))
                        .and_then(|point_val: &SceneNode| point_val.get_style().get_paint().background_color())
                        == Some(expected_card_bg)
            })
        },
        false,
    );
    assert!(cmd_modal_matches_theme);
}

#[test]
fn markdown_studio_renders_full_syntax_and_mermaid_with_zero_overflow() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    for (vp_w, vp_h) in [(360_u32, 800_u32), (1280_u32, 800_u32)].into_iter() {
        app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
        for _ in 0..20 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let has_doc_heading: bool = find_text_center(&app, MD_DOC_CARD_TITLE).get_x() >= 0.0;
        assert!(has_doc_heading);
        let md_large_canvases: usize = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_nodes()
                    .iter()
                    .enumerate()
                    .filter(|(idx, item_count): &(usize, &SceneNode)| {
                        let nid: NodeId = NodeId::new(*idx as u32, item_count.get_generation());
                        item_count.get_alive()
                            && tree.is_node_visible(nid)
                            && matches!(item_count.get_kind(), NodeKind::Canvas(_))
                            && item_count.get_layout_box().get_bounds().get_height() >= 120.0
                    })
                    .count()
            },
            0,
        );
        assert_eq!(md_large_canvases, 0);
        let overflows: Vec<(f32, f32, String)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<(f32, f32, String)> = Vec::new();
                for node in tree.get_nodes().iter() {
                    if !node.get_alive()
                        || node.get_style().get_layout().get_display() == Display::None
                    {
                        continue;
                    }
                    let mut clipped_by_scroll: bool = false;
                    let mut anc: Option<NodeId> = node.parent_id();
                    while let Some(pid) = anc {
                        if let Some(pnode) = tree.get_node(pid) {
                            let pb: Rect = pnode.get_layout_box().get_bounds();
                            if pnode.get_style().get_layout().get_overflow() == Overflow::Scroll
                                && pb.get_width() > 0.0
                                && pb.right() <= (vp_w as f32) + 1.5
                            {
                                clipped_by_scroll = true;
                                break;
                            }
                            anc = pnode.parent_id();
                        } else {
                            break;
                        }
                    }
                    if clipped_by_scroll {
                        continue;
                    }
                    let rect_bounds: Rect = node.get_layout_box().get_bounds();
                    if rect_bounds.get_width() > 0.0 && rect_bounds.right() > (vp_w as f32) + 1.5 {
                        out.push((
                            rect_bounds.get_x(),
                            rect_bounds.right(),
                            format!("{:?}", node.get_kind()),
                        ));
                    }
                }
                out
            },
            Vec::new(),
        );
        assert!(
            overflows.is_empty(),
            "overflow on /markdown at {vp_w}x{vp_h}: {overflows:?}"
        );
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_MERMAID.to_string());
    for (vp_w, vp_h) in [(360_u32, 800_u32), (1280_u32, 800_u32)].into_iter() {
        app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
        for _ in 0..20 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (mermaid_canvases, max_mermaid_y): (usize, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut cnt: usize = 0;
                let mut max_y: f32 = 0.0;
                for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                    let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                    if node_entry.get_alive()
                        && tree.is_node_visible(nid)
                        && matches!(node_entry.get_kind(), NodeKind::Canvas(_))
                        && node_entry.get_layout_box().get_bounds().get_height() >= 120.0
                    {
                        cnt += 1;
                        max_y = max_y.max(node_entry.get_layout_box().get_bounds().get_y());
                    }
                }
                (cnt, max_y)
            },
            (0, 0.0),
        );
        assert!(mermaid_canvases >= 1);
        assert!(max_mermaid_y < 8000.0);
        let overflows: Vec<(f32, f32, String)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<(f32, f32, String)> = Vec::new();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !node.get_alive() || !tree.is_node_visible(nid) {
                        continue;
                    }
                    let mut clipped_by_scroll: bool = false;
                    let mut anc: Option<NodeId> = node.parent_id();
                    while let Some(pid) = anc {
                        if let Some(pnode) = tree.get_node(pid) {
                            let pb: Rect = pnode.get_layout_box().get_bounds();
                            if pnode.get_style().get_layout().get_overflow() == Overflow::Scroll
                                && pb.get_width() > 0.0
                                && pb.right() <= (vp_w as f32) + 1.5
                            {
                                clipped_by_scroll = true;
                                break;
                            }
                            anc = pnode.parent_id();
                        } else {
                            break;
                        }
                    }
                    if clipped_by_scroll {
                        continue;
                    }
                    let clip_bounds: Rect = node.get_layout_box().get_bounds();
                    if clip_bounds.get_width() > 0.0 && clip_bounds.right() > (vp_w as f32) + 1.5 {
                        out.push((
                            clip_bounds.get_x(),
                            clip_bounds.right(),
                            format!("{:?}", node.get_kind()),
                        ));
                    }
                }
                out
            },
            Vec::new(),
        );
        assert!(
            overflows.is_empty(),
            "overflow on /mermaid at {vp_w}x{vp_h}: {overflows:?}"
        );
    }
}

#[test]
fn system_event_monitor_tracks_normalized_events_and_signals_live() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_SYSTEM.to_string());
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_system_event(SystemEvent::Background);
    assert_eq!(app.app_state(), AppState::Background);
    app.dispatch_system_event(SystemEvent::Foreground);
    assert_eq!(app.app_state(), AppState::Active);
    app.dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Offline));
    app.dispatch_system_event(SystemEvent::ThemeChanged(ThemeMode::Dark));
    app.dispatch_system_event(SystemEvent::MemoryWarning(MemoryPressure::Warning));
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(state.get_system_event_count().get_untracked() >= 6);
    let logs: Vec<String> = state.get_system_event_log().get_untracked();
    assert!(
        logs.iter()
            .any(|entry: &String| entry.contains("Background"))
    );
    assert!(
        logs.iter()
            .any(|entry: &String| entry.contains("Foreground"))
    );
    assert!(logs.iter().any(|entry: &String| entry.contains("Offline")));
    let has_monitor_heading: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(
                        scene_node.get_kind(),
                        NodeKind::Text(time_step) if time_step == "System Events & Lifecycle Monitor"
                    )
            })
        },
        false,
    );
    assert!(has_monitor_heading);
}

#[test]
fn showcase_background_freeze_suspends_all_stateful_pages_and_restores_losslessly() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    app.set_telemetry_enabled(true);
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    for _ in 0_u32..16 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(600.0, 420.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 360.0)));
    for _ in 0_u32..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let markdown_scroll_before: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|scene_node: &&SceneNode| {
                    scene_node.get_alive()
                        && scene_node.get_style().get_layout().get_overflow() == Overflow::Scroll
                        && scene_node.get_layout_box().get_bounds().get_width()
                            > SHELL_DESKTOP_SIDEBAR_WIDTH
                })
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(markdown_scroll_before > 10.0);
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_username().set_if_changed("alice_bg".to_string());
    let _: bool = state
        .get_bio()
        .set_if_changed("preserved across sleep".to_string());
    let _: bool = state.get_slider_value().set_if_changed(88.0);
    state.toggle_theme_mode();
    state.next_scheme();
    let expected_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    let _: bool = state.get_route().set_if_changed(ROUTE_STRESS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_MEDIA.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = {
        if let Some(mut updated_value) = (state.get_media_gif()).try_get_untracked() {
            {
                let gif: &mut GifAnimation = &mut updated_value;
                gif.set_playing(true);
            }
            (state.get_media_gif()).set(updated_value)
        } else {
            false
        }
    };
    let _: bool = {
        if let Some(mut updated_value) = (state.get_media_live()).try_get_untracked() {
            {
                let live: &mut LivePhotoAsset = &mut updated_value;
                live.set_motion_playing(true);
            }
            (state.get_media_live()).set(updated_value)
        } else {
            false
        }
    };
    let _: bool = {
        if let Some(mut updated_value) = (state.get_media_video()).try_get_untracked() {
            {
                let video: &mut VideoTrack = &mut updated_value;
                video.set_state(PlaybackState::Playing);
            }
            (state.get_media_video()).set(updated_value)
        } else {
            false
        }
    };
    let _: bool = {
        if let Some(mut updated_value) = (state.get_media_audio()).try_get_untracked() {
            {
                let audio: &mut AudioTrack = &mut updated_value;
                audio.set_state(PlaybackState::Playing);
            }
            (state.get_media_audio()).set(updated_value)
        } else {
            false
        }
    };
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME.to_string());
    for _ in 0_u32..6 {
        let _: FrameStats = app.step_game_frame(0.02).unwrap();
    }
    assert!(!state.get_game_host().is_paused());
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    for _ in 0_u32..6 {
        let _: FrameStats = app.step_game_frame(0.02).unwrap();
    }
    assert!(state.get_game_host().is_paused());
    assert!(!state.get_game3d_host().is_paused());
    let pre_bg_stats: FrameStats = app.step_game_frame(0.02).unwrap();
    let hash_before_bg: u64 = pre_bg_stats.get_frame_hash();
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    assert!(app.is_background_frozen());
    assert!(!app.should_pump_frames());
    assert!(app.is_platform_frame_pump_paused());
    assert!(state.get_bg_frozen().get_untracked());
    assert_eq!(state.get_bg_freeze_count().get_untracked(), 1);
    assert_eq!(state.get_bg_restore_count().get_untracked(), 0);
    assert!(state.get_game_host().is_paused());
    assert!(state.get_game3d_host().is_paused());
    assert!(!state.get_media_gif().get_untracked().get_playing());
    assert!(!state.get_media_live().get_untracked().get_active_motion());
    assert_eq!(
        state.get_media_video().get_untracked().get_state(),
        PlaybackState::Paused
    );
    assert_eq!(
        state.get_media_audio().get_untracked().get_state(),
        PlaybackState::Paused
    );
    let clock_before_bg: u64 = app.get_context().elapsed_ms();
    for _ in 0_u32..60 {
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let node_style: FrameStats = app.step_frame().unwrap();
        let tel: FrameTelemetry = app.last_frame_telemetry();
        assert_eq!(node_style.get_layout_nodes(), 0);
        assert_eq!(node_style.get_draw_commands(), 0);
        assert_eq!(node_style.get_draw_batches(), 0);
        assert_eq!(node_style.get_pixels_shaded(), 0);
        assert_eq!(node_style.get_frame_hash(), hash_before_bg);
        assert!(tel.get_is_idle());
        assert_eq!(tel.get_present_fps(), 0.0);
    }
    for _ in 0_u32..60 {
        let active_style: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert_eq!(active_style.get_layout_nodes(), 0);
        assert_eq!(active_style.get_draw_commands(), 0);
        assert_eq!(active_style.get_draw_batches(), 0);
        assert_eq!(active_style.get_pixels_shaded(), 0);
        assert_eq!(active_style.get_frame_hash(), hash_before_bg);
    }
    assert_eq!(app.get_context().elapsed_ms(), clock_before_bg);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    assert!(!app.is_background_frozen());
    assert!(app.should_pump_frames());
    assert!(!app.is_platform_frame_pump_paused());
    assert!(!state.get_bg_frozen().get_untracked());
    assert_eq!(state.get_bg_restore_count().get_untracked(), 1);
    assert_eq!(state.get_route().get_untracked(), ROUTE_GAME_3D);
    assert!(state.get_game_host().is_paused());
    assert!(!state.get_game3d_host().is_paused());
    assert!(state.get_media_gif().get_untracked().get_playing());
    assert!(state.get_media_live().get_untracked().get_active_motion());
    assert_eq!(
        state.get_media_video().get_untracked().get_state(),
        PlaybackState::Playing
    );
    assert_eq!(
        state.get_media_audio().get_untracked().get_state(),
        PlaybackState::Playing
    );
    assert_eq!(state.get_username().get_untracked(), "alice_bg");
    assert_eq!(state.get_bio().get_untracked(), "preserved across sleep");
    assert!((state.get_slider_value().get_untracked() - 88.0).abs() < 0.01);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        expected_scheme
    );
    let restore_stats: FrameStats = app.step_game_frame(600.0).unwrap();
    assert!(restore_stats.get_draw_commands() > 0);
    assert!(restore_stats.get_pixels_shaded() > 0);
    assert_eq!(app.get_context().elapsed_ms(), clock_before_bg);
    let resumed_stats: FrameStats = app.step_game_frame(0.02).unwrap();
    assert!(resumed_stats.get_pixels_shaded() > 0);
    assert!(app.get_context().elapsed_ms() > clock_before_bg);
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    for _ in 0_u32..16 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let markdown_scroll_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node_entry: &&SceneNode| {
                    node_entry.get_alive()
                        && node_entry.get_style().get_layout().get_overflow() == Overflow::Scroll
                        && node_entry.get_layout_box().get_bounds().get_width()
                            > SHELL_DESKTOP_SIDEBAR_WIDTH
                })
                .map(|item_count: &SceneNode| {
                    item_count.get_layout_box().get_scroll_offset().get_y()
                })
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!((markdown_scroll_after - markdown_scroll_before).abs() < 1.0);
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME.to_string());
    for _ in 0_u32..8 {
        let _: FrameStats = app.step_game_frame(0.02).unwrap();
    }
    assert!(!state.get_game_host().is_paused());
    assert!(state.get_game3d_host().is_paused());
    app.dispatch_system_event(SystemEvent::Background);
    assert!(state.get_game_host().is_paused());
    assert!(state.get_game3d_host().is_paused());
    app.dispatch_system_event(SystemEvent::Foreground);
    assert!(!state.get_game_host().is_paused());
    assert!(state.get_game3d_host().is_paused());
    let _: bool = state.get_route().set_if_changed(ROUTE_SYSTEM.to_string());
    for _ in 0_u32..16 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let has_freeze_telemetry: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|normal_vec: &SceneNode| {
                normal_vec.get_alive()
                    && matches!(
                        normal_vec.get_kind(),
                        NodeKind::Text(time_step) if time_step.contains("Background Freeze: ACTIVE | Freezes: 2 | Restores: 2")
                    )
            })
        },
        false,
    );
    assert!(has_freeze_telemetry);
}

#[test]
fn showcase_lazy_cold_start_icon_chrome_and_50_cycle_exit_reenter_stay_responsive() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_media_loaded().get());
    assert!(!state.get_wasm_registry_loaded().get());
    assert!(!state.get_stress_loaded().get());
    assert!(!state.get_charts_loaded().get());
    let mode_btn: Point = find_a11y_center(&app, BTN_MODE_A11Y);
    assert!(mode_btn.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, mode_btn);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let settings_btn: Point = find_a11y_center(&app, BTN_SETTINGS_A11Y);
    assert!(settings_btn.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, settings_btn);
    assert_eq!(state.get_route().get_untracked(), ROUTE_SETTINGS);
    let search_btn: Point = find_a11y_center(&app, BTN_SEARCH_A11Y);
    assert!(search_btn.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, search_btn);
    assert!(state.get_cmd_palette_open().get_untracked());
    assert!(EuvOverlayStack::dismiss_top());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_cmd_palette_open().get_untracked());
    for cycle in 0..25u32 {
        if cycle % 5 == 0 {
            let _: bool = state.get_cmd_palette_open().set_if_changed(true);
            EuvFullscreenContext::enter();
            let _: FrameStats = app.step_frame().unwrap();
        }
        app.dispatch_window_event(WindowEvent::System(SystemEvent::Inactive));
        app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
        app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
        if EuvFullscreenContext::is_active() {
            EuvFullscreenContext::reset();
        }
        if EuvOverlayStack::active_count() > 0 {
            let _: usize = EuvOverlayStack::dismiss_all();
        }
        let _: FrameStats = app.step_frame().unwrap();
    }
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert!(!EuvFullscreenContext::is_active());
    assert!(!state.get_bg_frozen().get_untracked());
    let mode_before_click: ThemeMode = state.get_theme().get_mode().get_untracked();
    let mode_btn_after: Point = find_a11y_center(&app, BTN_MODE_A11Y);
    assert!(mode_btn_after.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, mode_btn_after);
    assert_ne!(
        state.get_theme().get_mode().get_untracked(),
        mode_before_click
    );
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_MARKDOWN);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    for cycle in 0..50u32 {
        if cycle % 5 == 0 {
            EuvFullscreenContext::enter();
        }
        ReactiveRuntime::reset();
        let (mut re_app, re_state): (App, ShowcaseState) =
            create_showcase_app(true, RenderMode::Software).unwrap();
        let _: FrameStats = re_app.step_frame().unwrap();
        assert_eq!(EuvOverlayStack::active_count(), 0);
        assert!(!EuvFullscreenContext::is_active());
        if cycle % 10 == 0 || cycle == 49 {
            let _: FrameStats = open_nav_and_click(&mut re_app, NAV_LABEL_MARKDOWN);
            assert_eq!(re_state.get_route().get_untracked(), ROUTE_MARKDOWN);
        }
        re_app.dispatch_window_event(WindowEvent::System(SystemEvent::Terminate));
    }
}

#[test]
fn echarts_studio_lazy_loads_all_twenty_series_fullscreen_and_isolates_data_zoom_drag() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.get_charts_loaded().get());
    assert_eq!(ShowcaseState::breadcrumb_for_route(ROUTE_CHARTS), "Charts");
    assert!(find_text_center(&app, BTN_OPEN_CHARTS).get_x() >= 0.0);
    let _: FrameStats = scroll_and_click_label(&mut app, NAV_LABEL_CHARTS);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_route().get_untracked(), ROUTE_CHARTS);
    assert!(state.get_charts_loaded().get());
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_MARKDOWN);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_CHARTS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_CHARTS);
    let all_chart_canvases: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .filter(|(idx, item_count): &(usize, &SceneNode)| {
                    let nid: NodeId = NodeId::new(*idx as u32, item_count.get_generation());
                    item_count.get_alive()
                        && tree.is_node_visible(nid)
                        && matches!(item_count.get_kind(), NodeKind::Canvas(_))
                        && item_count.get_layout_box().get_bounds().get_height() >= 240.0
                })
                .count()
        },
        0,
    );
    assert!(
        all_chart_canvases >= 21,
        "expected all 21 chart cards covering all 20 ECharts series, found {all_chart_canvases}"
    );
    let cat_labels: [(&str, usize); 6] = [
        (CHARTS_CAT_CARTESIAN, 4),
        (CHARTS_CAT_FINANCIAL, 4),
        (CHARTS_CAT_RADIAL, 3),
        (CHARTS_CAT_HIERARCHY, 6),
        (CHARTS_CAT_GEO_FLOW, 4),
        (CHARTS_CAT_ALL, 21),
    ];
    for (cat_lbl, expected_min) in cat_labels.into_iter() {
        let stats: FrameStats = click_label(&mut app, cat_lbl);
        assert_ne!(stats.get_frame_hash(), 0);
        assert!(stats.get_draw_commands() >= 40);
        let cnt: usize = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_nodes()
                    .iter()
                    .enumerate()
                    .filter(|(idx, node_entry): &(usize, &SceneNode)| {
                        let nid: NodeId = NodeId::new(*idx as u32, node_entry.get_generation());
                        node_entry.get_alive()
                            && tree.is_node_visible(nid)
                            && matches!(node_entry.get_kind(), NodeKind::Canvas(_))
                            && node_entry.get_layout_box().get_bounds().get_height() >= 240.0
                    })
                    .count()
            },
            0,
        );
        assert_eq!(cnt, expected_min);
    }
    state.toggle_theme_mode();
    let f_dark: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_dark.get_frame_hash(), 0);
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 220.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 280.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let dz_canvas_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, normal_vec) in tree.get_nodes().iter().enumerate() {
                if normal_vec.get_alive()
                    && matches!(normal_vec.get_kind(), NodeKind::Canvas(_))
                    && !normal_vec
                        .style_ref()
                        .get_paint()
                        .get_stop_scroll_propagation()
                    && normal_vec
                        .get_handlers()
                        .handler_for(&EventKind::PointerDown(Point::default()))
                        .is_some()
                    && normal_vec.get_layout_box().get_bounds().get_height() >= 240.0
                {
                    let nid: NodeId = NodeId::new(idx as u32, normal_vec.get_generation());
                    if let Some(blue_val) = tree.node_screen_bounds(nid)
                        && blue_val.get_width() > 100.0
                        && blue_val.get_y() >= 52.0
                        && blue_val.bottom() <= 760.0
                    {
                        let vis_r: f32 = blue_val.right().min(378.0);
                        let vis_l: f32 = blue_val.get_x().max(12.0);
                        return Rect::new(
                            vis_l,
                            blue_val.get_y(),
                            (vis_r - vis_l).max(0.0),
                            blue_val.get_height(),
                        );
                    }
                }
            }
            Rect::default()
        },
        Rect::default(),
    );
    assert!(
        dz_canvas_rect.get_width() > 200.0,
        "expected visible DataZoom chart canvas inside mobile viewport, got {dz_canvas_rect:?}"
    );
    let drag_x0: f32 = dz_canvas_rect.get_x() + 20.0 + (dz_canvas_rect.get_width() - 40.0) * 0.85;
    let drag_y: f32 = dz_canvas_rect.bottom() - 27.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(41, drag_x0, drag_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(41, drag_x0 - 80.0, drag_y),
    ));
    let swipe_during_dz: f32 = app.get_context().get_swipe_drag_offset().get_untracked();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(41, drag_x0 - 80.0, drag_y),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        swipe_during_dz.abs() < 0.01,
        "dragging EuvEChart DataZoom must keep swipe_drag_offset == 0.0, got {swipe_during_dz}"
    );
    let ev_log: String = state.get_charts_event_log().get_untracked();
    assert!(
        ev_log.contains("DataZoom range:"),
        "expected DataZoom range update, got ev_log={ev_log:?} dz_canvas_rect={dz_canvas_rect:?}"
    );
    assert_eq!(state.get_route().get_untracked(), ROUTE_CHARTS);
    let fs_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, total_len) in tree.get_nodes().iter().enumerate() {
                if !total_len.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, total_len.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if total_len
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == "Fullscreen")
                    && let Some(byte_val) = tree.node_screen_bounds(nid)
                    && byte_val.get_width() > 0.0
                    && byte_val.get_y() >= 52.0
                    && byte_val.bottom() <= 760.0
                {
                    return Point::new(
                        byte_val.get_x() + byte_val.get_width() * 0.5,
                        byte_val.get_y() + byte_val.get_height() * 0.5,
                    );
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    );
    assert!(fs_pt.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, fs_pt);
    assert!(EuvFullscreenContext::is_active());
    assert!(app.is_immersive_fullscreen());
    for _ in 0..16_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (fs_bounds, chrome_hidden): (Option<Rect>, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut portal_rect: Option<Rect> = None;
            let mut visible_chrome: bool = false;
            for (idx, item_count_primary) in tree.get_nodes().iter().enumerate() {
                if !item_count_primary.get_alive() {
                    continue;
                }
                let lay: LayoutStyle = item_count_primary.style_ref().get_layout();
                let paint: PaintStyle = item_count_primary.style_ref().get_paint();
                if lay.get_z_index() == Z_INDEX_CHROME && lay.get_display() != Display::None {
                    visible_chrome = true;
                }
                if matches!(item_count_primary.get_kind(), NodeKind::Portal)
                    && lay.get_z_index() == Z_INDEX_FULLSCREEN
                    && lay.get_display() == Display::Flex
                {
                    assert_eq!(lay.get_padding(), Edges::all(0.0));
                    assert_eq!(lay.get_margin(), Edges::all(0.0));
                    assert_eq!(paint.get_radius(), CornerRadius::all(0.0));
                    assert_eq!(paint.get_border().get_width(), 0.0);
                    let nid: NodeId = NodeId::new(idx as u32, item_count_primary.get_generation());
                    portal_rect = tree.node_screen_bounds(nid);
                }
            }
            (portal_rect, !visible_chrome)
        },
        (None, false),
    );
    let fs_rect: Rect = fs_bounds.expect("chart fullscreen portal must fill viewport");
    assert!((fs_rect.get_x() - 0.0).abs() < 0.5);
    assert!((fs_rect.get_y() - 0.0).abs() < 0.5);
    assert!((fs_rect.get_width() - 390.0).abs() < 0.5);
    assert!((fs_rect.get_height() - 844.0).abs() < 0.5);
    assert!(chrome_hidden);
    let close_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count_secondary) in tree.get_nodes().iter().enumerate() {
                if !item_count_secondary.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count_secondary.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if item_count_secondary
                    .a11y_props_ref()
                    .is_some_and(|first_val: &A11yProps| first_val.get_label() == "Close")
                    && let Some(bounds_val) = tree.node_screen_bounds(nid)
                    && bounds_val.get_width() > 0.0
                    && bounds_val.get_height() > 0.0
                {
                    return Point::new(
                        bounds_val.get_x() + bounds_val.get_width() * 0.5,
                        bounds_val.get_y() + bounds_val.get_height() * 0.5,
                    );
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    );
    assert!(close_pt.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, close_pt);
    assert!(!EuvFullscreenContext::is_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let chrome_restored: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|scene_node: &&SceneNode| {
                    scene_node.get_alive()
                        && scene_node.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                        && scene_node.style_ref().get_layout().get_display() == Display::Flex
                })
                .count()
                >= 2
        },
        false,
    );
    assert!(chrome_restored);
}

#[test]
fn showcase_bottom_nav_resize_zero_pill_drift_and_page_scroll_chaining() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    fn check_showcase_pill(alpha_val: &App, expected_idx: usize, vp_w: f32) {
        let (dock, ind_opt, tabs): (Rect, Option<(Rect, f32)>, Vec<Rect>) =
            alpha_val.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut rect_bounds: Rect = Rect::default();
                    let mut ind: Option<(Rect, f32)> = None;
                    let mut t_list: Vec<Rect> = Vec::new();
                    for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                        if !item_count.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                        let lay: LayoutStyle = item_count.style_ref().get_layout();
                        let clip_bounds: Rect = tree
                            .node_screen_bounds(nid)
                            .unwrap_or_else(|| item_count.get_layout_box().get_bounds());
                        if lay.get_position() == Position::Fixed
                            && lay.get_z_index() == Z_INDEX_CHROME
                            && (clip_bounds.get_height() - 60.0).abs() < 1.5
                        {
                            rect_bounds = clip_bounds;
                        }
                        if lay.get_position() == Position::Absolute
                            && lay.get_z_index() == 0
                            && lay.get_height() == Length::Percent(100.0)
                            && clip_bounds.get_height() >= 40.0
                            && lay.get_display() == Display::Flex
                        {
                            let tx: f32 = item_count
                                .style_ref()
                                .get_paint()
                                .get_transform()
                                .get_translate_x();
                            ind = Some((clip_bounds, tx));
                        }
                        if lay.get_z_index() == 1
                            && lay.get_height() == Length::Percent(100.0)
                            && clip_bounds.get_width() > 10.0
                            && clip_bounds.get_height() >= 40.0
                        {
                            t_list.push(clip_bounds);
                        }
                    }
                    t_list.sort_by(|pos_x: &Rect, pos_y: &Rect| {
                        pos_x.get_x().total_cmp(&pos_y.get_x())
                    });
                    (rect_bounds, ind, t_list)
                },
                (Rect::default(), None, Vec::new()),
            );
        assert_eq!(tabs.len(), 5);
        let (ind_r, tx): (Rect, f32) = ind_opt.expect("showcase bottom nav pill must be visible");
        assert!(tx.abs() <= 0.5);
        assert!((ind_r.get_x() - tabs[expected_idx].get_x()).abs() <= 0.5);
        assert!((ind_r.get_width() - tabs[expected_idx].get_width()).abs() <= 0.5);
        assert!((ind_r.get_y() - tabs[expected_idx].get_y()).abs() <= 0.5);
        assert!(ind_r.get_x() >= dock.get_x() - 0.5);
        assert!(ind_r.right() <= dock.right() + 0.5);
        assert!(dock.right() <= vp_w + 0.5);
    }
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = click_label(&mut app, BNAV_STRESS_LABEL);
    assert_eq!(state.get_route().get_untracked(), ROUTE_STRESS);
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    for &(width_val, height_val, dpr) in &[
        (360_u32, 800_u32, 2.0_f32),
        (480, 800, 2.0),
        (768, 1024, 2.0),
        (360, 800, 3.0),
        (844, 390, 3.0),
        (390, 844, 3.0),
    ] {
        app.queue_window_command(WindowCommand::SetSize(wid, width_val, height_val));
        app.dispatch_window_event(WindowEvent::Resized(wid, width_val, height_val, dpr));
        let _: FrameStats = app.step_frame().unwrap();
        check_showcase_pill(&app, 3, width_val as f32);
    }
    let _: FrameStats = click_label(&mut app, BNAV_DOCS_LABEL);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    check_showcase_pill(&app, 1, 390.0);
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    let desktop_dock_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                let lay: LayoutStyle = scene_node.style_ref().get_layout();
                scene_node.get_alive()
                    && lay.get_position() == Position::Fixed
                    && lay.bottom_offset().is_some()
                    && lay.get_z_index() == Z_INDEX_CHROME
                    && lay.get_display() != Display::None
            })
        },
        false,
    );
    assert!(!desktop_dock_visible);
    let (page_scroll_opt, code_pt_opt): (Option<NodeId>, Option<Point>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut code_pt: Option<Point> = None;
                let mut page_scroll: Option<NodeId> = None;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if item_count.style_ref().get_layout().get_overflow() == Overflow::Scroll {
                        let layout_box: LayoutBox = item_count.get_layout_box();
                        let max_x: f32 = (layout_box.get_content_size().get_width()
                            - layout_box.get_content_bounds().get_width())
                        .max(0.0);
                        let max_y: f32 = (layout_box.get_content_size().get_height()
                            - layout_box.get_content_bounds().get_height())
                        .max(0.0);
                        if max_x > 20.0
                            && max_y <= 1.0
                            && code_pt.is_none()
                            && let Some(blue_val) = tree.node_screen_bounds(nid)
                            && blue_val.get_y() >= 60.0
                            && blue_val.bottom() <= 720.0
                        {
                            let mut walk: Option<NodeId> = item_count.parent_id();
                            while let Some(pid) = walk {
                                if let Some(pn) = tree.get_node(pid) {
                                    if pn.style_ref().get_layout().get_overflow()
                                        == Overflow::Scroll
                                    {
                                        let plb: LayoutBox = pn.get_layout_box();
                                        let pmax_y: f32 = (plb.get_content_size().get_height()
                                            - plb.get_content_bounds().get_height())
                                        .max(0.0);
                                        if pmax_y > 100.0 {
                                            page_scroll = Some(pid);
                                            code_pt = Some(Point::new(
                                                blue_val.get_x() + blue_val.get_width() * 0.5,
                                                blue_val.get_y() + blue_val.get_height() * 0.5,
                                            ));
                                            break;
                                        }
                                    }
                                    walk = pn.parent_id();
                                } else {
                                    break;
                                }
                            }
                        }
                    }
                }
                (page_scroll, code_pt)
            },
            (None, None),
        );
    if let (Some(page_id), Some(code_pt)) = (page_scroll_opt, code_pt_opt) {
        let before_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(page_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y()
            },
            0.0,
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(code_pt.get_x(), code_pt.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
        let _: FrameStats = app.step_frame().unwrap();
        let after_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(page_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y()
            },
            0.0,
        );
        assert!(after_y >= before_y + 100.0);
    }
}

#[test]
fn showcase_mounts_canonical_euv_brand_logo_image_and_window_icon() {
    ReactiveRuntime::reset();
    let (mut app, _state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let icon: ImageBuffer = app
        .get_config()
        .get_window()
        .icon_value()
        .expect("showcase window icon must be set");
    assert_eq!(icon.get_width(), EUV_BRAND_LOGO_SIZE);
    assert_eq!(icon.get_height(), EUV_BRAND_LOGO_SIZE);
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    let has_brand_image_node: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(
                        node.get_kind(),
                        NodeKind::Image(buf)
                            if buf.get_width() == EUV_BRAND_LOGO_SIZE
                                && buf.get_height() == EUV_BRAND_LOGO_SIZE
                    )
            })
        },
        false,
    );
    assert!(has_brand_image_node);
}

#[test]
fn showcase_defaults_to_max_performance_hardware_first_and_uncapped_high_refresh() {
    ReactiveRuntime::reset();
    let (mut default_app, _): (App, ShowcaseState) =
        ShowcaseState::create_app_default(true).unwrap();
    let default_cfg: RenderConfig = default_app.get_renderer().get_config();
    assert_eq!(default_cfg.get_mode(), RenderMode::Auto);
    assert!(default_cfg.get_dirty_rect_optimization());
    assert_eq!(default_cfg.get_max_fps(), 0);
    assert_eq!(default_app.fps_limit(), None);
    let _: FrameStats = default_app.step_frame().unwrap();
    for &plat in &[
        PlatformKind::MacOs,
        PlatformKind::Android,
        PlatformKind::Ios,
    ] {
        ReactiveRuntime::reset();
        let (mut app, _): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform(plat, RenderMode::Auto).unwrap();
        let config_spec: RenderConfig = app.get_renderer().get_config();
        assert_eq!(config_spec.get_mode(), RenderMode::Auto);
        assert_eq!(app.get_renderer().get_active_mode(), RenderMode::Hardware);
        assert!(config_spec.get_dirty_rect_optimization());
        assert_eq!(config_spec.get_max_fps(), 0);
        assert_eq!(app.fps_limit(), None);
        app.update_display_refresh_rate_hz(360.0);
        assert!((app.display_refresh_rate_hz() - 360.0).abs() < 0.1);
        let stats: FrameStats = app.step_frame().unwrap();
        assert_eq!(stats.get_active_mode(), RenderMode::Hardware);
    }
    ReactiveRuntime::reset();
    let (mut direct_app, _): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Hardware).unwrap();
    assert!(
        direct_app
            .get_renderer()
            .get_config()
            .get_direct_gpu_present()
    );
    let direct_stats: FrameStats = direct_app.step_frame().unwrap();
    assert!(direct_stats.get_gpu_direct_draw());
    assert_eq!(direct_stats.get_cpu_rgba_upload_bytes(), 0);
}

#[test]
fn showcase_page_render_and_fps_controls_are_strictly_component_scoped() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform(PlatformKind::MacOs, RenderMode::Auto).unwrap();
    app.update_display_refresh_rate_hz(240.0);
    let _: FrameStats = app.step_frame().unwrap();
    let initial_mode: RenderMode = app.get_renderer().get_active_mode();
    let initial_cfg: RenderConfig = app.get_renderer().get_config();
    assert_eq!(initial_mode, RenderMode::Hardware);
    assert_eq!(app.fps_limit(), None);
    let _: bool = state.get_route().set(ROUTE_WINDOW.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let expected_caps: [(usize, Option<u32>); 7] = [
        (1, Some(30)),
        (2, Some(60)),
        (3, Some(120)),
        (4, Some(144)),
        (5, Some(240)),
        (6, Some(360)),
        (0, None),
    ];
    for &(idx, expected_cap) in expected_caps.iter() {
        let _: bool = state.get_demo_fps_cap_index().set(idx);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(state.selected_demo_fps_cap(), expected_cap);
        assert_eq!(app.fps_limit(), None);
        assert_eq!(app.get_renderer().get_active_mode(), initial_mode);
        assert_eq!(app.get_renderer().get_config(), initial_cfg);
    }
    let _: bool = state.get_route().set(ROUTE_RENDER.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for &(idx, expected_mode) in &[
        (1_usize, RenderMode::Software),
        (2, RenderMode::Hardware),
        (3, RenderMode::Hybrid),
        (0, RenderMode::Auto),
    ] {
        let _: bool = state.get_render_mode_index().set(idx);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(state.selected_render_mode(), expected_mode);
        assert_eq!(app.get_renderer().get_active_mode(), initial_mode);
        assert_eq!(app.get_renderer().get_config(), initial_cfg);
    }
    let _: bool = state.get_route().set(ROUTE_FORMS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_hardware_accel().set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_renderer().get_active_mode(), initial_mode);
    assert_eq!(app.get_renderer().get_config(), initial_cfg);
    assert_eq!(app.fps_limit(), None);
    let _: bool = state.get_route().set(ROUTE_GAME_3D.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_engine3d_preset_idx().set(0);
    let _: bool = state.get_engine3d_rt_idx().set(0);
    let _: bool = state.get_engine3d_res_scale().set(75.0);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_renderer().get_active_mode(), initial_mode);
    assert_eq!(app.get_renderer().get_config(), initial_cfg);
    assert_eq!(app.fps_limit(), None);
}

#[test]
fn showcase_cases_architecture_tab_persists_across_routes_with_uniform_spacing() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_LAB);
    assert_eq!(state.get_route().get_untracked(), ROUTE_LAB);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    fn locate_nav_and_chart_bounds(
        alpha_val: &App,
    ) -> (Rect, Option<Rect>, Rect, Option<Color>, Option<bool>) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let mut tab_row_b: Rect = Rect::default();
                let mut panel_b: Option<Rect> = None;
                let mut chart_b: Rect = Rect::default();
                let mut arch_bg: Option<Color> = None;
                let mut arch_checked: Option<bool> = None;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if item_count
                        .a11y_props_ref()
                        .is_some_and(|first_val: &A11yProps| {
                            first_val.get_label() == "Architecture"
                        })
                    {
                        arch_bg = item_count.style_ref().get_paint().background_color();
                        arch_checked = item_count
                            .a11y_props()
                            .and_then(|area_val: A11yProps| area_val.checked_state());
                        if let Some(row_id) = item_count.parent_id() {
                            tab_row_b = tree.node_screen_bounds(row_id).unwrap_or_default();
                            if let Some(nav_id) =
                                tree.get_node(row_id).and_then(SceneNode::parent_id)
                            {
                                let nav_kids: Vec<NodeId> = tree.children_vec(nav_id);
                                if nav_kids.len() >= 2 {
                                    let pid: NodeId = nav_kids[1];
                                    if tree.is_node_visible(pid) {
                                        panel_b = tree.node_screen_bounds(pid);
                                    }
                                }
                            }
                        }
                    }
                    if let NodeKind::Text(blend_factor) = item_count.get_kind()
                        && blend_factor.as_str() == "Frame Rate Telemetry (Bar)"
                        && let Some(card_id) = item_count.parent_id()
                    {
                        chart_b = tree.node_screen_bounds(card_id).unwrap_or_default();
                    }
                }
                (tab_row_b, panel_b, chart_b, arch_bg, arch_checked)
            },
            (Rect::default(), None, Rect::default(), None, None),
        )
    }
    let (row_b0, panel_b0, chart_b0, _, checked0): (
        Rect,
        Option<Rect>,
        Rect,
        Option<Color>,
        Option<bool>,
    ) = locate_nav_and_chart_bounds(&app);
    assert!(row_b0.get_height() > 20.0);
    assert!(panel_b0.is_none());
    assert_eq!(checked0, Some(false));
    assert!(((chart_b0.get_y() - row_b0.bottom()) - SPACE_MD).abs() <= 1.0);
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..24 {
        let point_coords: Point = find_a11y_center(&app, "Architecture");
        if point_coords.get_y() >= 100.0 && point_coords.get_y() <= 640.0 {
            break;
        }
        let step_dy: f32 = (point_coords.get_y() - 320.0).clamp(-360.0, 360.0);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(32.0, 200.0),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, step_dy)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let arch_pt: Point = find_a11y_center(&app, "Architecture");
    assert!(arch_pt.get_y() >= 80.0 && arch_pt.get_y() <= 700.0);
    let _: FrameStats = click_at(&mut app, arch_pt);
    assert_eq!(state.get_lab_nav_menu_active().get_untracked(), Some(0));
    for _ in 0..16 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let pal: ThemePalette = state.get_theme().current_tokens().get_palette();
    let (row_b1, panel_b1_opt, chart_b1, arch_bg1, checked1): (
        Rect,
        Option<Rect>,
        Rect,
        Option<Color>,
        Option<bool>,
    ) = locate_nav_and_chart_bounds(&app);
    let panel_b1: Rect = panel_b1_opt.expect("Architecture detail card must be visible");
    assert_eq!(arch_bg1, Some(pal.get_primary()));
    assert_eq!(checked1, Some(true));
    assert!(panel_b1.get_height() > 20.0);
    assert!(panel_b1.get_y() >= row_b1.bottom());
    assert!((panel_b1.get_y() - row_b1.bottom()) <= SPACE_MD);
    assert!(((chart_b1.get_y() - row_b1.bottom()) - SPACE_MD).abs() <= 1.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(32.0, 200.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_OVERVIEW);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_LAB);
    assert_eq!(state.get_route().get_untracked(), ROUTE_LAB);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_lab_nav_menu_active().get_untracked(), Some(0));
    let (row_b2, panel_b2_opt, chart_b2, arch_bg2, checked2): (
        Rect,
        Option<Rect>,
        Rect,
        Option<Color>,
        Option<bool>,
    ) = locate_nav_and_chart_bounds(&app);
    let panel_b2: Rect = panel_b2_opt.expect("Architecture detail card must survive route switch");
    assert_eq!(arch_bg2, Some(pal.get_primary()));
    assert_eq!(checked2, Some(true));
    assert!(panel_b2.get_height() > 20.0);
    assert!(((chart_b2.get_y() - row_b2.bottom()) - SPACE_MD).abs() <= 1.0);
}

fn inspect_shell_autohide_state(
    alpha_val: &App,
) -> (Display, PointerEvents, Display, PointerEvents, f32) {
    alpha_val.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_top: bool = false;
            let mut top_disp: Display = Display::None;
            let mut top_pe: PointerEvents = PointerEvents::None;
            let mut bot_disp: Display = Display::None;
            let mut bot_pe: PointerEvents = PointerEvents::None;
            let mut outlet_h: f32 = 0.0;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                let lay: LayoutStyle = item_count.style_ref().get_layout();
                let paint: PaintStyle = item_count.style_ref().get_paint();
                if !found_top && lay.get_z_index() == Z_INDEX_CHROME && tree.child_count(nid) == 2 {
                    found_top = true;
                    top_disp = lay.get_display();
                    top_pe = paint.get_pointer_events();
                }
                if lay.get_z_index() == Z_INDEX_CHROME && lay.get_position() == Position::Fixed {
                    bot_disp = lay.get_display();
                    bot_pe = paint.get_pointer_events();
                }
                if matches!(item_count.get_kind(), NodeKind::ScrollView)
                    && lay.get_z_index() != Z_INDEX_CHROME
                    && tree.is_node_visible(nid)
                {
                    let mut has_scroll_ancestor: bool = false;
                    let mut cur: Option<NodeId> = item_count.parent_id();
                    while let Some(pid) = cur {
                        if let Some(pnode) = tree.get_node(pid) {
                            if matches!(pnode.get_kind(), NodeKind::ScrollView) {
                                has_scroll_ancestor = true;
                                break;
                            }
                            cur = pnode.parent_id();
                        } else {
                            break;
                        }
                    }
                    if !has_scroll_ancestor {
                        let height_val: f32 = item_count.get_layout_box().get_bounds().get_height();
                        if height_val > outlet_h {
                            outlet_h = height_val;
                        }
                    }
                }
            }
            (top_disp, top_pe, bot_disp, bot_pe, outlet_h)
        },
        (
            Display::None,
            PointerEvents::None,
            Display::None,
            PointerEvents::None,
            0.0,
        ),
    )
}

#[test]
fn narrow_desktop_keeps_both_navigation_bars_interactive_while_scrolling() {
    for platform in [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
    ] {
        ReactiveRuntime::reset();
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                390,
                844,
                1.0,
                SafeAreaInsets::default(),
            )
            .unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = app.step_frame().unwrap();
        let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
        for _ in 0..24 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let before: (Display, PointerEvents, Display, PointerEvents, f32) =
            inspect_shell_autohide_state(&app);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(195.0, 220.0),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 220.0)));
        for _ in 0..24 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let after: (Display, PointerEvents, Display, PointerEvents, f32) =
            inspect_shell_autohide_state(&app);
        assert_eq!(before, after, "{platform:?}");
        assert_eq!(
            (after.0, after.1, after.2, after.3),
            (
                Display::Flex,
                PointerEvents::Auto,
                Display::Flex,
                PointerEvents::Auto
            )
        );
        assert!(after.4 > 0.0 && after.4 < 844.0);
    }
}

#[test]
fn showcase_topbar_theme_reactivity_twitter_chrome_autohide_and_tables() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform(PlatformKind::Ios, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    fn inspect_showcase_topbar(
        alpha_val: &App,
    ) -> (Option<Color>, Option<Color>, Color, Option<Color>) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let mut bar_bg: Option<Color> = None;
                let mut div_bg: Option<Color> = None;
                let mut title_fg: Color = Color::rgba(0, 0, 0, 0);
                let mut btn_bg: Option<Color> = None;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if item_count.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                        && item_count.style_ref().get_layout().get_display() == Display::Flex
                        && tree.child_count(nid) == 2
                    {
                        let kids: Vec<NodeId> = tree.children_vec(nid);
                        let bar_id: NodeId = kids[0];
                        let div_id: NodeId = kids[1];
                        if let Some(bar_n) = tree.get_node(bar_id) {
                            bar_bg = bar_n.style_ref().get_paint().background_color();
                        }
                        if let Some(div_n) = tree.get_node(div_id) {
                            div_bg = div_n.style_ref().get_paint().background_color();
                        }
                        let mut stack: Vec<NodeId> = vec![bar_id];
                        while let Some(cur) = stack.pop() {
                            if let Some(tn) = tree.get_node(cur) {
                                if matches!(tn.get_kind(), NodeKind::Text(_))
                                    && tn.style_ref().get_text().get_font_size() >= 13.5
                                    && tn.style_ref().get_text().get_weight().is_bold()
                                {
                                    title_fg = tn.style_ref().get_text().get_color();
                                }
                                if tn.a11y_props_ref().is_some_and(|first_val: &A11yProps| {
                                    first_val.get_label() == BTN_SEARCH_A11Y
                                }) {
                                    btn_bg = tn.style_ref().get_paint().background_color();
                                }
                                stack.extend(tree.children_iter(cur));
                            }
                        }
                    }
                }
                (bar_bg, div_bg, title_fg, btn_bg)
            },
            (None, None, Color::rgba(0, 0, 0, 0), None),
        )
    }
    for (scheme, mode) in [
        (DesignScheme::Shadcn, ThemeMode::Dark),
        (DesignScheme::Stripe, ThemeMode::Dark),
        (DesignScheme::Stripe, ThemeMode::Light),
        (DesignScheme::Material, ThemeMode::Light),
    ]
    .into_iter()
    {
        state.get_theme().select_scheme(scheme);
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        let _: FrameStats = app.step_frame().unwrap();
        let expected: ThemePalette = ThemeTokens::resolve(scheme, mode).get_palette();
        let (bar_bg, div_bg, title_fg, btn_bg): (
            Option<Color>,
            Option<Color>,
            Color,
            Option<Color>,
        ) = inspect_showcase_topbar(&app);
        assert_eq!(bar_bg, Some(expected.get_card()));
        assert_eq!(div_bg, Some(expected.get_border()));
        assert_eq!(title_fg, expected.get_foreground());
        assert_eq!(btn_bg, Some(expected.get_background()));
    }
    let _: FrameStats = click_label(&mut app, BNAV_DOCS_LABEL);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td0, tp0, bd0, bp0, h0): (Display, PointerEvents, Display, PointerEvents, f32) =
        inspect_shell_autohide_state(&app);
    assert_eq!(td0, Display::Flex);
    assert_eq!(tp0, PointerEvents::Auto);
    assert_eq!(bd0, Display::Flex);
    assert_eq!(bp0, PointerEvents::Auto);
    assert!((h0 - 844.0).abs() <= 1.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 220.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 220.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td1, tp1, bd1, bp1, h1): (Display, PointerEvents, Display, PointerEvents, f32) =
        inspect_shell_autohide_state(&app);
    let max_scroll_y_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|scene_node: &&SceneNode| {
                    scene_node.get_alive() && matches!(scene_node.get_kind(), NodeKind::ScrollView)
                })
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert_eq!(
        td1,
        Display::None,
        "expected topbar hidden after scroll: td1={td1:?} tp1={tp1:?} bd1={bd1:?} bp1={bp1:?} h1={h1} max_scroll_y={max_scroll_y_after}"
    );
    assert_eq!(tp1, PointerEvents::None);
    assert_eq!(bd1, Display::None);
    assert_eq!(bp1, PointerEvents::None);
    assert!((h1 - 844.0).abs() <= 1.0);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td2, tp2, bd2, bp2, h2): (Display, PointerEvents, Display, PointerEvents, f32) =
        inspect_shell_autohide_state(&app);
    assert_eq!(td2, Display::Flex);
    assert_eq!(tp2, PointerEvents::Auto);
    assert_eq!(bd2, Display::Flex);
    assert_eq!(bp2, PointerEvents::Auto);
    assert!((h2 - h0).abs() <= 1.0);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 220.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td3, _, bd3, _, _): (Display, PointerEvents, Display, PointerEvents, f32) =
        inspect_shell_autohide_state(&app);
    assert_eq!(td3, Display::None);
    assert_eq!(bd3, Display::None);
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td4, tp4, bd4, bp4, _): (Display, PointerEvents, Display, PointerEvents, f32) =
        inspect_shell_autohide_state(&app);
    assert_eq!(td4, Display::Flex);
    assert_eq!(tp4, PointerEvents::Auto);
    assert_eq!(bd4, Display::Flex);
    assert_eq!(bp4, PointerEvents::Auto);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td5, tp5, bd5, bp5, _): (Display, PointerEvents, Display, PointerEvents, f32) =
        inspect_shell_autohide_state(&app);
    assert_eq!(td5, Display::Flex);
    assert_eq!(tp5, PointerEvents::Auto);
    assert_eq!(bd5, Display::Flex);
    assert_eq!(bp5, PointerEvents::Auto);
    let _: bool = state.get_route().set_if_changed(ROUTE_DATA.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..12 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let overview_table_fs: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if item_count
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == "Fullscreen")
                    && let Some(blue_val) = tree.node_screen_bounds(nid)
                    && blue_val.get_width() > 0.0
                    && blue_val.get_height() > 0.0
                {
                    return Point::new(
                        blue_val.get_x() + blue_val.get_width() * 0.5,
                        blue_val.get_y() + blue_val.get_height() * 0.5,
                    );
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    );
    if overview_table_fs.get_y() > 700.0 || overview_table_fs.get_y() < 60.0 {
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(195.0, 220.0),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(
            wid,
            Point::new(0.0, (overview_table_fs.get_y() - 280.0).max(0.0)),
        ));
        for _ in 0..36 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            if !app.has_active_animations() && !app.has_dirty_scene() {
                break;
            }
        }
    }
    let fs_pt_visible: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                if !node_entry.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node_entry
                    .a11y_props_ref()
                    .is_some_and(|first_val: &A11yProps| first_val.get_label() == "Fullscreen")
                    && let Some(byte_val) = tree.node_screen_bounds(nid)
                    && byte_val.get_y() >= 10.0
                    && byte_val.bottom() <= 834.0
                {
                    return Point::new(
                        byte_val.get_x() + byte_val.get_width() * 0.5,
                        byte_val.get_y() + byte_val.get_height() * 0.5,
                    );
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    );
    assert!(fs_pt_visible.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, fs_pt_visible);
    assert!(EuvFullscreenContext::is_active());
    let close_pt: Point = find_a11y_center(&app, "Close");
    assert!(close_pt.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, close_pt);
    assert!(!EuvFullscreenContext::is_active());
}

#[test]
fn ui_anomaly_auditor_passes_all_23_routes_light_dark_desktop_mobile_and_dynamic_states() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(false);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let mut violations: Vec<String> = Vec::new();
    let configs: [(&str, u32, u32, SafeAreaInsets, ThemeMode); 4] = [
        (
            "desktop-light",
            1440,
            900,
            SafeAreaInsets::default(),
            ThemeMode::Light,
        ),
        (
            "desktop-dark",
            1440,
            900,
            SafeAreaInsets::default(),
            ThemeMode::Dark,
        ),
        (
            "mobile-light",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            ThemeMode::Light,
        ),
        (
            "mobile-dark",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            ThemeMode::Dark,
        ),
    ];
    for (label, width_val, height_val, safe_area, mode) in configs {
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        app.dispatch_window_event(WindowEvent::Resized(wid, width_val, height_val, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_area));
        for _ in 0..4 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        for spec in SHOWCASE_ROUTES.iter() {
            let path: &str = spec.get_path();
            let _: bool = state.get_route().set_if_changed(path.to_string());
            for _ in 0..40 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                if !app.has_active_animations() {
                    break;
                }
            }
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
            if report.get_error_count() > 0 {
                for factor_val in report.get_findings().iter() {
                    if factor_val.get_severity() == UiAnomalySeverity::Error {
                        violations.push(format!(
                            "[{label} {path}] {:?} bounds={:?}: {}",
                            factor_val.get_rule(),
                            factor_val.get_bounds(),
                            factor_val.get_message()
                        ));
                    }
                }
            }
        }
    }
    let _: bool = state
        .get_theme()
        .get_mode()
        .set_if_changed(ThemeMode::Light);
    app.dispatch_window_event(WindowEvent::Resized(wid, 1440, 900, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
    let _: bool = state.get_route().set_if_changed(ROUTE_CHARTS.to_string());
    for _ in 0..40 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app.has_active_animations() {
            break;
        }
    }
    let dv_pt: Point = find_a11y_center(&app, "Data View");
    if dv_pt.get_x() >= 0.0 {
        let _: FrameStats = click_at(&mut app, dv_pt);
        for _ in 0..10 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            if !app.has_active_animations() {
                break;
            }
        }
        let dv_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
        for callback_ref in dv_report.get_findings().iter() {
            if callback_ref.get_severity() == UiAnomalySeverity::Error {
                violations.push(format!(
                    "[desktop-charts-dataview] {:?} bounds={:?}: {}",
                    callback_ref.get_rule(),
                    callback_ref.get_bounds(),
                    callback_ref.get_message()
                ));
            }
        }
        let _: FrameStats = click_at(&mut app, dv_pt);
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    for _ in 0..40 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app.has_active_animations() {
            break;
        }
    }
    let _: bool = state.get_reduced_motion().set(true);
    let _: bool = state.get_show_fps_hud().set(false);
    let _: bool = state.get_auto_hide_chrome().set(false);
    let _: bool = state.get_swipe_routing().set(false);
    for _ in 0..10 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app.has_active_animations() {
            break;
        }
    }
    assert!(ThemeTokens::is_reduced_motion());
    let settings_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
    for formatter_ref in settings_report.get_findings().iter() {
        if formatter_ref.get_severity() == UiAnomalySeverity::Error {
            violations.push(format!(
                "[desktop-settings-toggled] {:?} bounds={:?}: {}",
                formatter_ref.get_rule(),
                formatter_ref.get_bounds(),
                formatter_ref.get_message()
            ));
        }
    }
    let _: bool = state.get_reduced_motion().set(false);
    let _: bool = state.get_show_fps_hud().set(true);
    let _: bool = state.get_auto_hide_chrome().set(true);
    let _: bool = state.get_swipe_routing().set(true);
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    for _ in 0..40 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app.has_active_animations() {
            break;
        }
    }
    let forms_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
    for field_entry in forms_report.get_findings().iter() {
        if field_entry.get_severity() == UiAnomalySeverity::Error {
            violations.push(format!(
                "[desktop-forms] {:?} bounds={:?}: {}",
                field_entry.get_rule(),
                field_entry.get_bounds(),
                field_entry.get_message()
            ));
        }
    }
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
    ));
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    for _ in 0..40 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app.has_active_animations() {
            break;
        }
    }
    let menu_pt: Point = find_a11y_center(&app, "Toggle Navigation");
    if menu_pt.get_x() >= 0.0 {
        let _: FrameStats = click_at(&mut app, menu_pt);
        for _ in 0..40 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            if !app.has_active_animations() {
                break;
            }
        }
        let drawer_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
        for factor_val_primary in drawer_report.get_findings().iter() {
            if factor_val_primary.get_severity() == UiAnomalySeverity::Error {
                violations.push(format!(
                    "[mobile-drawer-open] {:?} bounds={:?}: {}",
                    factor_val_primary.get_rule(),
                    factor_val_primary.get_bounds(),
                    factor_val_primary.get_message()
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "UiAnomalyAuditor found {} errors across showcase:\n{}",
        violations.len(),
        violations.join("\n")
    );
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn settings_adaptive_render_diagnostics_and_toggle_pass_ui_anomaly_auditor() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let state: ShowcaseState = ShowcaseState::default();
    state.set_default_host_platform_idx(0);
    let wid: WindowId = app.get_window_state().get_id();
    let state_m: ShowcaseState = state.clone();
    let _: NodeId = app.mount(move || mount_showcase_root(&state_m));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    for _ in 0..40 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app.has_active_animations() {
            break;
        }
    }
    assert!(!state.get_adaptive_auto_switch().get_untracked());
    state.sync_adaptive_render_diagnostics(
        "Metal (GPU Direct)",
        "Metal (GPU Direct)",
        false,
        "Compositor Measured",
        "Direct GPU",
        (3, 2, 1),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let mut violations: Vec<String> = Vec::new();
    let matrix: [(&str, u32, u32, ThemeMode, bool); 8] = [
        (
            "desktop-light-recommend",
            1440,
            900,
            ThemeMode::Light,
            false,
        ),
        ("desktop-light-auto", 1440, 900, ThemeMode::Light, true),
        ("desktop-dark-recommend", 1440, 900, ThemeMode::Dark, false),
        ("desktop-dark-auto", 1440, 900, ThemeMode::Dark, true),
        ("mobile-light-recommend", 390, 844, ThemeMode::Light, false),
        ("mobile-light-auto", 390, 844, ThemeMode::Light, true),
        ("mobile-dark-recommend", 390, 844, ThemeMode::Dark, false),
        ("mobile-dark-auto", 390, 844, ThemeMode::Dark, true),
    ];
    for (label, width_val, height_val, mode, auto_sw) in matrix.into_iter() {
        app.dispatch_window_event(WindowEvent::Resized(wid, width_val, height_val, 1.0));
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        let _: bool = state.get_adaptive_auto_switch().set_if_changed(auto_sw);
        for _ in 0..20 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            if !app.has_active_animations() {
                break;
            }
        }
        let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        for factor_val in report.get_findings().iter() {
            if factor_val.get_severity() == UiAnomalySeverity::Error {
                violations.push(format!(
                    "[{label}] {:?} bounds={:?}: {}",
                    factor_val.get_rule(),
                    factor_val.get_bounds(),
                    factor_val.get_message()
                ));
            }
        }
    }
    let has_adaptive_title: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(scene_node.get_kind(), NodeKind::Text(time_step) if time_step == "Adaptive Rendering")
            })
        },
        false,
    );
    let has_handoff_text: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|target_node: &SceneNode| {
                target_node.get_alive() && matches!(target_node.get_kind(), NodeKind::Text(token_val) if token_val == "3 / 2 / 1")
            })
        },
        false,
    );
    assert!(has_adaptive_title);
    assert!(has_handoff_text);
    state.reset_preferences_to_defaults();
    assert!(!state.get_adaptive_auto_switch().get_untracked());
    assert!(
        violations.is_empty(),
        "UiAnomalyAuditor found {} errors on /settings adaptive card:\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn settings_adaptive_toggle_drives_real_router_and_web_coordinator_diagnostics() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Auto).unwrap();
    assert_eq!(
        app.adaptive_switch_mode(),
        AdaptiveSwitchMode::RecommendOnly
    );
    assert!(!state.get_adaptive_auto_switch().get_untracked());
    let _: bool = state.get_adaptive_auto_switch().set_if_changed(true);
    state.sync_adaptive_from_app(&mut app);
    assert_eq!(app.adaptive_switch_mode(), AdaptiveSwitchMode::AutoSwitch);
    assert_eq!(
        app.adaptive_router_snapshot().get_switch_mode(),
        AdaptiveSwitchMode::AutoSwitch
    );
    let _: bool = state.get_adaptive_auto_switch().set_if_changed(false);
    state.sync_adaptive_from_app(&mut app);
    assert_eq!(
        app.adaptive_switch_mode(),
        AdaptiveSwitchMode::RecommendOnly
    );
    let mut coord: ShowcaseWebDualCanvasCoordinator =
        ShowcaseWebDualCanvasCoordinator::with_initial_path(
            ShowcaseWebPresentationPath::GpuDirect,
            1440,
            900,
        );
    coord.record_raf_proxy_tick(0);
    state.sync_adaptive_from_web_coordinator(&mut app, &coord);
    assert_eq!(
        state.get_adaptive_active_backend().get_untracked(),
        "WebGL2 (GPU Direct)"
    );
    assert!(!state.get_adaptive_cpu_mirror_active().get_untracked());
    assert_eq!(
        state.get_adaptive_present_timing_source().get_untracked(),
        "Submission Proxy"
    );
    assert_eq!(
        state.get_adaptive_upload_strategy().get_untracked(),
        "Direct GPU"
    );
    assert!(coord.begin_switch(ShowcaseWebPresentationPath::Canvas2d, 1440, 900));
    assert!(coord.mark_standby_ready(1440, 900, 1));
    assert!(coord.commit_at_frame_boundary(1440, 900, 1));
    state.sync_adaptive_from_web_coordinator(&mut app, &coord);
    assert_eq!(
        state.get_adaptive_active_backend().get_untracked(),
        "Canvas 2D (Software)"
    );
    assert!(state.get_adaptive_cpu_mirror_active().get_untracked());
    assert_eq!(state.get_adaptive_handoff_successes().get_untracked(), 1);
    assert_eq!(state.get_adaptive_handoff_attempts().get_untracked(), 1);
}

#[test]
fn showcase_dual_pc_mobile_layout_and_topbar_icons_e2e() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    for (vw, vh) in [(1440_u32, 900_u32), (1024_u32, 768_u32)].into_iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
        let _: FrameStats = app.step_frame().unwrap();
        let (sidebar_w, bottom_vis, retained_icon_count): (f32, bool, usize) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut rail_w: f32 = 0.0;
                    let mut dock_vis: bool = false;
                    let mut icon_cnt: usize = 0;
                    for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                        if !item_count.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                        if !tree.is_node_visible(nid) {
                            continue;
                        }
                        let lay: LayoutStyle = item_count.style_ref().get_layout();
                        if matches!(item_count.get_kind(), NodeKind::ScrollView)
                            && lay.get_z_index() == Z_INDEX_CHROME
                        {
                            rail_w = item_count.get_layout_box().get_bounds().get_width();
                        }
                        if lay.get_position() == Position::Fixed
                            && lay.bottom_offset().is_some()
                            && lay.get_z_index() == Z_INDEX_CHROME
                        {
                            dock_vis = true;
                        }
                        if matches!(
                            item_count.get_kind(),
                            NodeKind::Canvas(CanvasCaching::RetainedStatic)
                        ) && item_count
                            .parent_id()
                            .and_then(|pid: NodeId| tree.get_node(pid))
                            .and_then(SceneNode::a11y_props_ref)
                            .is_some_and(|alpha_val: &A11yProps| {
                                let text_value: &str = alpha_val.get_label().as_str();
                                [
                                    BTN_SEARCH_A11Y,
                                    BTN_SCHEME_A11Y,
                                    BTN_MODE_A11Y,
                                    BTN_SETTINGS_A11Y,
                                ]
                                .contains(&text_value)
                            })
                        {
                            icon_cnt += 1;
                        }
                    }
                    (rail_w, dock_vis, icon_cnt)
                },
                (0.0, false, 0),
            );
        assert!(sidebar_w >= 220.0);
        assert!((sidebar_w - SHELL_DESKTOP_SIDEBAR_WIDTH).abs() <= 0.5);
        assert!(!bottom_vis);
        assert_eq!(retained_icon_count, 4);
        assert!(find_a11y_center(&app, "Menu").get_x() < 0.0);
    }
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_MARKDOWN);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
    let _: FrameStats = app.step_frame().unwrap();
    let (mob_rail_vis, mob_dock_vis, mob_top_h, mob_pad_t): (bool, bool, f32, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut rail_vis: bool = false;
                let mut dock_vis: bool = false;
                let mut top_h: f32 = 0.0;
                let mut pad_t: f32 = 0.0;
                for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                    if !node_entry.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    let lay: LayoutStyle = node_entry.style_ref().get_layout();
                    if matches!(node_entry.get_kind(), NodeKind::ScrollView)
                        && lay.get_z_index() == Z_INDEX_CHROME
                    {
                        rail_vis = true;
                    }
                    if lay.get_position() == Position::Fixed && lay.get_z_index() == Z_INDEX_CHROME
                    {
                        dock_vis = true;
                    }
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && !matches!(node_entry.get_kind(), NodeKind::ScrollView)
                        && tree.child_count(nid) == 2
                        && let Some(bar_id) = tree.first_child(nid)
                        && let Some(bar_n) = tree.get_node(bar_id)
                    {
                        top_h = tree
                            .node_screen_bounds(bar_id)
                            .map(|rect_bounds: Rect| rect_bounds.get_height())
                            .unwrap_or(0.0);
                        pad_t = bar_n.style_ref().get_layout().get_padding().get_top();
                    }
                }
                (rail_vis, dock_vis, top_h, pad_t)
            },
            (false, false, 0.0, 0.0),
        );
    assert!(!mob_rail_vis);
    assert!(mob_dock_vis);
    assert!((mob_top_h - MOBILE_HEADER_HEIGHT).abs() <= 0.5);
    assert!(mob_pad_t.abs() <= 0.1);
    let menu_pt: Point = find_a11y_center(&app, "Menu");
    assert!(menu_pt.get_x() >= 0.0);
    let _: FrameStats = click_at(&mut app, menu_pt);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(EuvOverlayStack::active_count() >= 1);
    app.queue_window_command(WindowCommand::SetSize(wid, 1440, 900));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1440, 900, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert_eq!(state.get_route().get_untracked(), ROUTE_MARKDOWN);
    let mode_btn: Point = find_a11y_center(&app, BTN_MODE_A11Y);
    assert!(mode_btn.get_x() >= 0.0);
    let f_light: FrameStats = app.step_frame().unwrap();
    let f_dark: FrameStats = click_at(&mut app, mode_btn);
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_ne!(f_light.get_frame_hash(), f_dark.get_frame_hash());
}

#[test]
fn showcase_topbar_palette_dropdown_and_settings_scheme_dropdown_pass_auditor() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1440, 900));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1440, 900, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let mut config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = config_spec.set_check_display_list_z_order(true);
    let palette_btn: Point = find_a11y_center(&app, BTN_SCHEME_A11Y);
    assert!(
        palette_btn.get_x() >= 0.0,
        "topbar Palette button must be visible"
    );
    let _: FrameStats = click_at(&mut app, palette_btn);
    let open_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
    assert_eq!(
        open_report.get_error_count(),
        0,
        "topbar Palette dropdown failed UiAnomalyAuditor: {:?}",
        open_report.get_findings()
    );
    let material_opt: Point = find_a11y_center(&app, "Material");
    assert!(
        material_opt.get_x() >= 0.0,
        "Material scheme option must be visible"
    );
    let _: FrameStats = click_at(&mut app, material_opt);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::Material
    );
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(
        find_a11y_center(&app, "Material").get_x() < 0.0,
        "topbar Palette dropdown must close after selection"
    );
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let settings_btn: Point = find_a11y_center(&app, SETTINGS_SCHEME_SELECT_A11Y);
    assert!(
        settings_btn.get_x() >= 0.0,
        "/settings scheme dropdown trigger must be visible"
    );
    let _: FrameStats = click_at(&mut app, settings_btn);
    let settings_open_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
    assert_eq!(
        settings_open_report.get_error_count(),
        0,
        "/settings open scheme dropdown failed UiAnomalyAuditor: {:?}",
        settings_open_report.get_findings()
    );
    let ant_opt: Point = find_a11y_center(&app, "Ant Design");
    assert!(
        ant_opt.get_x() >= 0.0,
        "Ant Design option must be visible in /settings dropdown"
    );
    let _: FrameStats = click_at(&mut app, ant_opt);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::AntDesign
    );
}

#[test]
fn test_all_platforms_unified_automation_control_protocol() {
    let platforms: [PlatformKind; 12] = [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::Ios,
        PlatformKind::IpadOs,
        PlatformKind::Android,
        PlatformKind::HarmonyOs,
        PlatformKind::Web,
        PlatformKind::MiniApp,
        PlatformKind::QuickApp,
        PlatformKind::Terminal,
        PlatformKind::Headless,
    ];
    for platform in platforms.into_iter() {
        ReactiveRuntime::reset();
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform(platform, RenderMode::Software)
                .expect("showcase app must initialize for platform");
        let _: FrameStats = app.step_frame().expect("initial frame must render");
        let hooks: AiAppHooks = state.build_ai_hooks();
        let init_cfg: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
            &mut app,
            AiSchemaRequest::GetConfig { keys: Vec::new() },
            Some(&hooks),
        );
        assert!(init_cfg.get_ok(), "GetConfig failed on {platform:?}");
        assert!(
            state.get_markdown_signals().get().is_none(),
            "GetConfig must preserve lazy signal allocation on {platform:?}"
        );
        assert!(
            state.get_charts_signals().get().is_none(),
            "GetConfig must preserve lazy charts allocation on {platform:?}"
        );
        let frame_before: u64 = app.get_renderer().get_last_stats().get_frame_index();
        let batch_json: &str = r#"{
            "op": "ExecuteBatch",
            "step_after_each": false,
            "include_snapshot": false,
            "actions": [
                {
                    "kind": "ApplyConfig",
                    "entries": {
                        "route": "/markdown",
                        "theme.scheme": "Linear",
                        "theme.mode": "Dark",
                        "shell.show_fps_hud": false,
                        "markdown.selectable": false,
                        "fps_limit": 60
                    }
                }
            ]
        }"#;
        let batch_out: String =
            AiSchemaProtocol::handle_json_with_hooks(&mut app, batch_json, Some(&hooks));
        assert!(
            batch_out.contains(r#""ok":true"#),
            "ExecuteBatch failed on {platform:?}: {batch_out}"
        );
        assert_eq!(
            app.get_renderer().get_last_stats().get_frame_index(),
            frame_before + 1,
            "Atomic ApplyConfig batch must step exactly 1 frame on {platform:?}"
        );
        assert_eq!(state.get_route().get_untracked(), "/markdown");
        assert_eq!(
            state.get_theme().get_scheme().get_untracked(),
            DesignScheme::Linear
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
        assert!(!state.get_show_fps_hud().get_untracked());
        assert!(!state.get_markdown_selectable().get_untracked());
        assert_eq!(app.fps_limit(), Some(60));
        let uri_out: String = dispatch_automation_uri(
            &mut app,
            &state,
            "euv://automation/config?route=%2Fcharts&theme.mode=Light&charts.category_idx=2&fps_limit=120",
        )
        .expect("euv://automation URI must execute");
        assert!(
            uri_out.contains(r#""ok":true"#),
            "URI dispatch failed on {platform:?}: {uri_out}"
        );
        assert_eq!(state.get_route().get_untracked(), "/charts");
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Light
        );
        assert_eq!(state.get_charts_category_idx().get_untracked(), 2);
        assert_eq!(app.fps_limit(), Some(120));
    }
}

fn maybe_dump_verify_rgba(app: &App, name: &str) {
    let dir: &Path = Path::new("/tmp/euv_verify_frames");
    if !dir.is_dir() {
        return;
    }
    if let Some(frame_pixels) = app.get_renderer().framebuffer() {
        let rgba_path: PathBuf = dir.join(format!("{name}.rgba"));
        drop(fs::write(rgba_path, frame_pixels.get_pixels().as_slice()));
        let meta_path: PathBuf = dir.join(format!("{name}.meta"));
        drop(fs::write(
            meta_path,
            format!(
                "{} {}\n",
                frame_pixels.get_width(),
                frame_pixels.get_height()
            ),
        ));
    }
}

fn assert_zero_hovered_nodes(app: &App, context: &str) {
    let (focus_hov, any_node_hov): (Option<NodeId>, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let f_hov: Option<NodeId> = tree.get_focus().hovered_node();
            let n_hov: bool = tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive() && scene_node.get_interaction().get_hovered()
            });
            (f_hov, n_hov)
        },
        (None, false),
    );
    assert!(
        focus_hov.is_none() && !any_node_hov,
        "expected zero hovered state during {context}, got focus={focus_hov:?} node_hovered={any_node_hov}"
    );
}

#[test]
fn eight_ui_bugs_touch_fling_hover_markdown_overlap_calendar_drawer_palette_and_charts() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let _: bool = state.get_reduced_motion().set(true);
    app.get_mut_renderer()
        .get_mut_software()
        .set_font_provider(NativeSystemFont::system());
    let wid: WindowId = app.get_window_state().get_id();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 2.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_THEMES.to_string());
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    maybe_dump_verify_rgba(&app, "verify_01_themes_palette");
    for role_lbl in ["Background", "Card", "Primary"] {
        let delta: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let NodeKind::Text(txt) = item_count.get_kind()
                        && txt.as_str() == role_lbl
                        && let Some(pid) = item_count.parent_id()
                        && let Some(card_b) = tree.node_screen_bounds(pid)
                        && (card_b.get_height() - 88.0).abs() < 4.0
                    {
                        let kids: Vec<NodeId> = tree.children_iter(pid).collect();
                        if kids.len() == 2
                            && let Some(top_b) = tree.node_screen_bounds(kids[0])
                            && let Some(bot_b) = tree.node_screen_bounds(kids[1])
                        {
                            let top_gap: f32 = top_b.get_y() - card_b.get_y();
                            let bot_gap: f32 = card_b.bottom() - bot_b.bottom();
                            return (top_gap - bot_gap).abs();
                        }
                    }
                }
                999.0
            },
            999.0,
        );
        assert!(
            delta <= 3.0,
            "Semantic Palette swatch {role_lbl} must be vertically centered, gap delta={delta}"
        );
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_DISPLAY.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(700.0, 420.0),
    ));
    for _ in 0..8 {
        let cal_pt: Point = find_text_center(&app, "Calendar Picker Surface");
        if cal_pt.get_y() > 80.0 && cal_pt.get_y() < 460.0 {
            break;
        }
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 320.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    maybe_dump_verify_rgba(&app, "verify_02a_calendar_before");
    let (day24_node, day24_pt): (NodeId, Point) = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                if !node_entry.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(blend_factor) = node_entry.get_kind()
                    && blend_factor.as_str() == "24"
                    && let Some(blue_val) = tree.node_screen_bounds(nid)
                    && blue_val.get_x() > 220.0
                    && blue_val.get_y() > 60.0
                    && blue_val.get_y() < 760.0
                {
                    return (
                        nid,
                        Point::new(
                            blue_val.get_x() + blue_val.get_width() * 0.5,
                            blue_val.get_y() + blue_val.get_height() * 0.5,
                        ),
                    );
                }
            }
            (NodeId::default(), Point::new(-1.0, -1.0))
        },
        (NodeId::default(), Point::new(-1.0, -1.0)),
    );
    assert!(day24_pt.get_x() > 0.0, "day 24 must be visible on /display");
    let _: FrameStats = click_at(&mut app, day24_pt);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    maybe_dump_verify_rgba(&app, "verify_02b_calendar_after_24");
    let (day24_after_txt, day24_after_b): (String, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let txt: String = tree
                .get_node(day24_node)
                .and_then(|scene_node: &SceneNode| match scene_node.get_kind() {
                    NodeKind::Text(source_val) => Some(source_val.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            let rect_bounds: Rect = tree.node_screen_bounds(day24_node).unwrap_or_default();
            (txt, rect_bounds)
        },
        (String::new(), Rect::default()),
    );
    assert_eq!(day24_after_txt, "24");
    assert!(
        day24_after_b.get_width() >= 14.0 && day24_after_b.get_height() <= 30.0,
        "selected day 24 must stay single-line full width, got {day24_after_b:?}"
    );
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    maybe_dump_verify_rgba(&app, "verify_03a_markdown_desktop_top");
    let eva_light_hl: Color = CodeThemePalette::resolve(ThemeMode::Light).get_line_highlight();
    let eva_dark_hl: Color = CodeThemePalette::resolve(ThemeMode::Dark).get_line_highlight();
    let shaded_code_rows: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|target_node: &&SceneNode| {
                    let bg: Option<Color> = target_node.style_ref().get_paint().background_color();
                    target_node.get_alive() && (bg == Some(eva_light_hl) || bg == Some(eva_dark_hl))
                })
                .count()
        },
        99,
    );
    assert_eq!(
        shaded_code_rows, 0,
        "code blocks must not render fixed shaded highlight row backgrounds"
    );
    for step_idx in 0..5usize {
        let rep: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        let mut errs: Vec<String> = Vec::new();
        for factor_val in rep.get_findings().iter() {
            if factor_val.get_severity() == UiAnomalySeverity::Error {
                errs.push(format!(
                    "{:?}: {}",
                    factor_val.get_rule(),
                    factor_val.get_message()
                ));
            }
        }
        assert!(
            errs.is_empty(),
            "/markdown desktop step {step_idx} UiAnomalyAuditor errors: {errs:?}"
        );
        if step_idx == 1 {
            maybe_dump_verify_rgba(&app, "verify_03b_markdown_desktop_scrolled");
        }
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(700.0, 420.0),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 480.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_CHARTS.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    maybe_dump_verify_rgba(&app, "verify_04a_charts_desktop");
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 2.0));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    maybe_dump_verify_rgba(&app, "verify_04b_charts_mobile");
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    maybe_dump_verify_rgba(&app, "verify_03c_markdown_mobile_top");
    for step_idx in 0..4usize {
        let rep: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        let mut errs: Vec<String> = Vec::new();
        for callback_ref in rep.get_findings().iter() {
            if callback_ref.get_severity() == UiAnomalySeverity::Error {
                errs.push(format!(
                    "{:?}: {}",
                    callback_ref.get_rule(),
                    callback_ref.get_message()
                ));
            }
        }
        assert!(
            errs.is_empty(),
            "/markdown mobile step {step_idx} UiAnomalyAuditor errors: {errs:?}"
        );
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::touch(1, 195.0, 620.0),
        ));
        for drag_step in 1..=5usize {
            let py: f32 = 620.0 - (drag_step as f32) * 72.0;
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::touch(1, 195.0, py),
            ));
            let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
        }
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::touch(1, 195.0, 260.0),
        ));
        for fling_i in 0..12usize {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            assert_zero_hovered_nodes(&app, &format!("markdown mobile fling frame {fling_i}"));
        }
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(195.0, 260.0),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert_zero_hovered_nodes(&app, "synthetic post-touch mouse move");
        if step_idx == 0 {
            maybe_dump_verify_rgba(&app, "verify_03d_markdown_mobile_scrolled");
        }
    }
    let _: bool = state.get_auto_hide_chrome().set(false);
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 440, 2.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    for _ in 0..4 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let nav_btn: Point = find_a11y_center(&app, "Menu");
    assert!(nav_btn.get_x() >= 0.0, "mobile Menu button must exist");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(2, nav_btn.get_x(), nav_btn.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(2, nav_btn.get_x(), nav_btn.get_y()),
    ));
    for _ in 0..6 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    maybe_dump_verify_rgba(&app, "verify_05a_mobile_drawer_open");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(3, 110.0, 340.0),
    ));
    for drag_step in 1..=6usize {
        let py: f32 = 340.0 - (drag_step as f32) * 38.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(3, 110.0, py),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(3, 110.0, 112.0),
    ));
    for fling_i in 0..10usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        assert_zero_hovered_nodes(&app, &format!("drawer fling frame {fling_i}"));
    }
    maybe_dump_verify_rgba(&app, "verify_05b_mobile_drawer_scrolled");
    let max_drawer_scroll_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut best: f32 = 0.0;
            for normal_vec in tree.get_nodes().iter() {
                if normal_vec.get_alive() && matches!(normal_vec.get_kind(), NodeKind::ScrollView) {
                    let clip_bounds: Rect = normal_vec.get_layout_box().get_bounds();
                    if clip_bounds.get_width() > 150.0 && clip_bounds.get_width() < 320.0 {
                        best = best.max(normal_vec.get_layout_box().get_scroll_offset().get_y());
                    }
                }
            }
            best
        },
        0.0,
    );
    assert!(
        max_drawer_scroll_y > 80.0,
        "mobile sidebar drawer must scroll vertically when overflowing, got scroll_y={max_drawer_scroll_y}"
    );
    let mut sig_tree: SceneTree = SceneTree::default();
    let sig_root: NodeId = sig_tree.get_root();
    let mut init_txt_st: Style = Style::default();
    init_txt_st
        .get_mut_text()
        .set_font_size(14.0)
        .set_weight(FontWeight::Normal);
    let sig_txt: NodeId = sig_tree.create_text("24".to_string(), init_txt_st);
    sig_tree.append_child(sig_root, sig_txt);
    let mut sig_eng: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = sig_eng.compute(&mut sig_tree, Size::new(400.0, 300.0));
    if let Some(tn) = sig_tree.get_node_mut(sig_txt) {
        tn.get_mut_style()
            .get_mut_text()
            .set_weight(FontWeight::Bold);
    }
    sig_tree.mark_dirty(sig_txt, DIRTY_PAINT);
    let promoted_bits: DirtyFlags = sig_tree
        .get_node(sig_txt)
        .map(SceneNode::get_dirty)
        .unwrap_or_default();
    assert!(
        promoted_bits.intersects(DIRTY_LAYOUT) && promoted_bits.intersects(DIRTY_TEXT),
        "mark_dirty(DIRTY_PAINT) must auto-promote DIRTY_LAYOUT | DIRTY_TEXT on weight mutation"
    );
    let mut shrink_tree: SceneTree = SceneTree::default();
    let shrink_root: NodeId = shrink_tree.get_root();
    let mut modal_st: Style = style! {
        Flex::Direction(FlexDirection::Column)
    };
    modal_st
        .get_mut_layout()
        .set_width(Length::Number(320.0))
        .set_max_height(Length::Number(240.0));
    let modal_id: NodeId = shrink_tree.create_view(modal_st);
    let mut hdr_st: Style = Style::default();
    hdr_st
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(48.0));
    let hdr_id: NodeId = shrink_tree.create_view(hdr_st);
    let mut sc_st: Style = style! {
        Flex::Direction(FlexDirection::Column)
    };
    sc_st
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_overflow(Overflow::Scroll);
    let sc_id: NodeId = shrink_tree.create_scroll_view(sc_st);
    let mut tall_st: Style = Style::default();
    tall_st
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(600.0))
        .set_flex_shrink(0.0);
    let tall_id: NodeId = shrink_tree.create_view(tall_st);
    shrink_tree.append_child(sc_id, tall_id);
    shrink_tree.append_child(modal_id, hdr_id);
    shrink_tree.append_child(modal_id, sc_id);
    shrink_tree.append_child(shrink_root, modal_id);
    let _: LayoutStats = sig_eng.compute(&mut shrink_tree, Size::new(400.0, 400.0));
    let sc_box: LayoutBox = shrink_tree
        .get_node(sc_id)
        .map(SceneNode::get_layout_box)
        .unwrap_or_default();
    assert!(
        (sc_box.get_bounds().get_height() - 192.0).abs() <= 1.0
            && sc_box.get_content_size().get_height() >= 599.0,
        "max_height modal ScrollView must flex-shrink to 192px while keeping 600px scrollable content: {sc_box:?}"
    );
    let mut inner_sc_st: Style = style! {
        Flex::Direction(FlexDirection::Column)
    };
    inner_sc_st
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(120.0))
        .set_overflow(Overflow::Scroll)
        .set_flex_shrink(0.0);
    let inner_sc_id: NodeId = shrink_tree.create_scroll_view(inner_sc_st);
    let mut inner_tall_st: Style = Style::default();
    inner_tall_st
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(300.0))
        .set_flex_shrink(0.0);
    let inner_tall_id: NodeId = shrink_tree.create_view(inner_tall_st);
    shrink_tree.append_child(inner_sc_id, inner_tall_id);
    shrink_tree.append_child(sc_id, inner_sc_id);
    let _: LayoutStats = sig_eng.compute(&mut shrink_tree, Size::new(400.0, 400.0));
    let dual_rep: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
        &shrink_tree,
        Size::new(400.0, 400.0),
        SafeAreaInsets::default(),
        Color::rgb(255, 255, 255),
        &audit_cfg,
    );
    let mut found_dual: bool = false;
    for formatter_ref in dual_rep.get_findings().iter() {
        if formatter_ref.get_rule().code() == "dual_scroll_region" {
            found_dual = true;
        }
    }
    assert!(
        found_dual,
        "UiAnomalyAuditor must detect nested DualScrollRegion"
    );
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn showcase_sidebar_last_item_bottom_gap_matches_compact_grid_across_postures() {
    let postures: [(&str, u32, u32, SafeAreaInsets, bool); 6] = [
        (
            "desktop_1280x800",
            1280,
            800,
            SafeAreaInsets::default(),
            false,
        ),
        (
            "iphone_390x844",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            true,
        ),
        (
            "duo_folded_portrait",
            466,
            678,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
            true,
        ),
        (
            "duo_folded_landscape",
            678,
            466,
            SafeAreaInsets::new(0.0, 0.0, 34.0, 84.0),
            true,
        ),
        (
            "duo_unfolded_portrait",
            669,
            951,
            SafeAreaInsets::new(82.0, 0.0, 34.0, 0.0),
            true,
        ),
        (
            "duo_unfolded_landscape",
            951,
            669,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
            true,
        ),
    ];
    for (posture_label, vp_w, vp_h, safe_insets, is_mobile) in postures {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        ThemeTokens::set_reduced_motion(true);
        let (mut app, state): (App, ShowcaseState) =
            create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
        let _: bool = state.get_reduced_motion().set(true);
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_insets));
        for _ in 0..4 {
            let _: FrameStats = app.step_frame().unwrap();
        }
        if is_mobile {
            let menu_btn: Point = find_a11y_center(&app, "Menu");
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::mouse(menu_btn.get_x(), menu_btn.get_y()),
            ));
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::mouse(menu_btn.get_x(), menu_btn.get_y()),
            ));
            for _ in 0..10 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
        }
        let scroll_id: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut found: NodeId = NodeId::default();
                for (node_idx, scene_node) in tree.get_nodes().iter().enumerate() {
                    if !scene_node.get_alive()
                        || !matches!(scene_node.get_kind(), NodeKind::ScrollView)
                    {
                        continue;
                    }
                    let node_id: NodeId = NodeId::new(node_idx as u32, scene_node.get_generation());
                    if !tree.is_node_visible(node_id) {
                        continue;
                    }
                    let screen_rect: Rect = tree.node_screen_bounds(node_id).unwrap_or_default();
                    if screen_rect.get_width() >= 180.0
                        && screen_rect.get_width() <= 320.0
                        && screen_rect.get_height() >= 200.0
                    {
                        found = node_id;
                    }
                }
                found
            },
            NodeId::default(),
        );
        assert_ne!(
            scroll_id,
            NodeId::default(),
            "{posture_label}: sidebar scroll missing"
        );
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(scroll_id, Point::new(0.0, 10_000.0));
            },
            (),
        );
        let _: FrameStats = app.step_frame().unwrap();
        let (scroll_bottom, last_row_bottom): (f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let scroll_rect: Rect = tree.node_screen_bounds(scroll_id).unwrap_or_default();
                let mut scan_stack: Vec<NodeId> = vec![scroll_id];
                let mut deepest_row_bottom: f32 = 0.0;
                while let Some(node_id) = scan_stack.pop() {
                    if let Some(scene_node) = tree.get_node(node_id) {
                        if !scene_node.get_alive() {
                            continue;
                        }
                        if matches!(scene_node.get_kind(), NodeKind::Text(_)) {
                            let row_id: NodeId = scene_node.parent_id().unwrap_or(node_id);
                            let row_rect: Rect =
                                tree.node_screen_bounds(row_id).unwrap_or_default();
                            if row_rect.bottom() > deepest_row_bottom {
                                deepest_row_bottom = row_rect.bottom();
                            }
                        }
                        for child_id in tree.children_iter(node_id) {
                            scan_stack.push(child_id);
                        }
                    }
                }
                (scroll_rect.bottom(), deepest_row_bottom)
            },
            (0.0, 0.0),
        );
        let expected_gap: f32 = safe_insets.get_bottom().max(SIDEBAR_BOTTOM_SPACER_PX);
        let actual_vp_gap: f32 = (vp_h as f32) - last_row_bottom;
        assert!(
            scroll_bottom <= (vp_h as f32) + 0.5,
            "{posture_label}: sidebar scroll bottom {scroll_bottom:.1}px exceeded viewport {vp_h}px"
        );
        assert!(
            (actual_vp_gap - expected_gap).abs() <= 1.0,
            "{posture_label}: sidebar bottom gap {actual_vp_gap:.1}px diverged from expected {expected_gap:.1}px"
        );
    }
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn showcase_markdown_webview_sheet_uses_public_docs_url_and_animates_open_close() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let _: bool = state.get_reduced_motion().set(false);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_MARKDOWN.to_string());
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let open_btn_id: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<NodeId> {
                for (node_idx, node_ref) in tree.get_nodes().iter().enumerate() {
                    if !node_ref.get_alive() {
                        continue;
                    }
                    if let NodeKind::Text(label_text) = node_ref.get_kind()
                        && label_text == "Open WebView Drawer"
                    {
                        return Some(NodeId::new(node_idx as u32, node_ref.get_generation()));
                    }
                }
                None
            },
            None,
        )
        .expect("Open WebView Drawer button must be mounted on Markdown showcase page");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.request_scroll_into_view(open_btn_id);
        },
        (),
    );
    for _ in 0..4 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let open_btn_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<Point> {
                let btn_rect: Rect = tree.node_screen_bounds(open_btn_id)?;
                Some(Point::new(
                    btn_rect.get_x() + btn_rect.get_width() * 0.5,
                    btn_rect.get_y() + btn_rect.get_height() * 0.5,
                ))
            },
            None,
        )
        .expect("Open WebView Drawer button must have valid screen bounds");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(open_btn_pt.get_x(), open_btn_pt.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(open_btn_pt.get_x(), open_btn_pt.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(
        SystemCapabilities::active_webview_sheet_target().map(|pair: (String, String)| pair.0),
        Some("https://euv-dev.github.io/euv/".to_string())
    );
    let open_has_trans: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.has_active_transitions(), false);
    assert!(
        open_has_trans,
        "clicking Open WebView Drawer must start enter animation"
    );
    assert!(SystemCapabilities::last_webview_sheet_frame().is_some());
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let close_btn_pt: Point = find_a11y_center(&app, "Close WebView");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(close_btn_pt.get_x(), close_btn_pt.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(close_btn_pt.get_x(), close_btn_pt.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let close_has_trans: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.has_active_transitions(), false);
    assert!(
        close_has_trans,
        "clicking Close WebView must start exit animation"
    );
    for _ in 0..35 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(SystemCapabilities::active_webview_sheet_target().is_none());
    assert!(SystemCapabilities::last_webview_sheet_frame().is_none());
}

#[test]
fn game3d_vehicle_toggle_switches_aventador_and_shelby_cobra() {
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_GAME_3D.to_string());
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_engine3d_vehicle_idx().get_untracked(), 0);
    let aventador_frame: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('v'), Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('v'), Modifiers::default(), false),
    ));
    assert_eq!(state.get_engine3d_vehicle_idx().get_untracked(), 1);
    let shelby_frame: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_ne!(
        aventador_frame.get_frame_hash(),
        shelby_frame.get_frame_hash()
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('v'), Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('v'), Modifiers::default(), false),
    ));
    assert_eq!(state.get_engine3d_vehicle_idx().get_untracked(), 0);
}

#[test]
fn game3d_boost_drift_controls_and_live_telemetry_update() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_GAME_3D.to_string());
    for _ in 0..6_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(state.get_engine3d_speed_kmh().get_untracked(), 0);
    assert_eq!(state.get_engine3d_boost_pct().get_untracked(), 100);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('w'),
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    for _ in 0..35_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let boosted_kmh: u16 = state.get_engine3d_speed_kmh().get_untracked();
    let boosted_pct: u8 = state.get_engine3d_boost_pct().get_untracked();
    let boost_state_bits: u8 = state.get_engine3d_drive_state().get_untracked();
    assert!(
        boosted_kmh >= 80,
        "Shift boost on /game3d must drive live speed telemetry >= 80 km/h (got {boosted_kmh})"
    );
    assert!(boosted_pct < 100);
    assert_eq!(boost_state_bits & 1, 1);
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(
            KeyCode::Unknown,
            Modifiers::new(false, false, false, false),
            false,
        ),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    let mut saw_drift: bool = false;
    for _ in 0..20_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if (state.get_engine3d_drive_state().get_untracked() & 2) != 0 {
            saw_drift = true;
        }
    }
    assert!(
        saw_drift,
        "Space handbrake key must engage live drift state"
    );
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
    ));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('r'), Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('r'), Modifiers::default(), false),
    ));
    assert_eq!(state.get_engine3d_speed_kmh().get_untracked(), 0);
    assert_eq!(state.get_engine3d_boost_pct().get_untracked(), 100);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('s'), Modifiers::default(), false),
    ));
    let mut saw_reverse: bool = false;
    for _ in 0..30_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if (state.get_engine3d_drive_state().get_untracked() & 4) != 0 {
            saw_reverse = true;
        }
    }
    assert!(
        saw_reverse,
        "holding S must engage live REVERSE telemetry state"
    );
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('s'), Modifiers::default(), false),
    ));
    ReactiveRuntime::reset();
}

#[test]
fn game3d_entry_route_switch_zero_hitch_and_cached_reentry() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let cov_scale: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        10.0
    } else if env::var_os("CI").is_some() {
        2.5
    } else {
        1.0
    };
    let entry_start: Instant = Instant::now();
    let _: bool = state.get_route().set(ROUTE_GAME_3D.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let first_entry_ms: f64 = entry_start.elapsed().as_secs_f64() * 1_000.0;
    assert!(
        first_entry_ms < 80.0 * cov_scale,
        "initial /game3d route-switch mount frame must stay hitch-free (took {first_entry_ms:.2} ms)"
    );
    for _ in 0..4_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let before_reentry_ptr: Option<(u32, u32, usize)> = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .find_map(|command: &DrawCommand| match command {
            DrawCommand::SharedImage {
                width,
                height,
                pixels,
                ..
            } if *width >= 160 && *height >= 160 => {
                Some((*width, *height, pixels.as_ptr() as usize))
            }
            _ => None,
        });
    assert!(before_reentry_ptr.is_some());
    assert_eq!(
        state.get_engine3d_import_status().get_untracked().as_str(),
        DEFAULT_ENGINE3D_STATUS
    );
    let _: bool = state.get_route().set(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let reentry_start: Instant = Instant::now();
    let _: bool = state.get_route().set(ROUTE_GAME_3D.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let reentry_ms: f64 = reentry_start.elapsed().as_secs_f64() * 1_000.0;
    let after_reentry_ptr: Option<(u32, u32, usize)> = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .find_map(|command: &DrawCommand| match command {
            DrawCommand::SharedImage {
                width,
                height,
                pixels,
                ..
            } if *width >= 160 && *height >= 160 => {
                Some((*width, *height, pixels.as_ptr() as usize))
            }
            _ => None,
        });
    assert_eq!(
        after_reentry_ptr, before_reentry_ptr,
        "cached /game3d re-entry must reuse pooled world frame without re-rasterizing"
    );
    assert!(
        reentry_ms < 60.0 * cov_scale,
        "cached /game3d re-entry must stay instant (took {reentry_ms:.2} ms)"
    );
    let cached_clone_start: Instant = Instant::now();
    let (_world, _buf, _ranges): (World3D, Arc<GpuWorld3dMeshBuffer>, Vec<(u32, u32)>) =
        World3D::create_open_world_city_with_gpu_cache();
    let cached_clone_ms: f64 = cached_clone_start.elapsed().as_secs_f64() * 1_000.0;
    assert!(
        cached_clone_ms < 25.0 * cov_scale,
        "cached World3D + GPU mesh buffer hydration must complete fast (took {cached_clone_ms:.2} ms)"
    );
    ReactiveRuntime::reset();
}

#[test]
fn all_game_routes_entry_zero_hitch_and_hydrate_via_deferred_scene() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let cov_scale: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        10.0
    } else if env::var_os("CI").is_some() {
        2.5
    } else {
        1.0
    };
    let game_routes: [&str; 4] = [ROUTE_GAME, ROUTE_GAME_3D, ROUTE_WATER, ROUTE_BLENDER];
    for &route in game_routes.iter() {
        let enter_start: Instant = Instant::now();
        let _: bool = state.get_route().set(route.to_string());
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let enter_ms: f64 = enter_start.elapsed().as_secs_f64() * 1_000.0;
        assert!(
            enter_ms < 80.0 * cov_scale,
            "initial {route} route-switch frame must stay hitch-free (took {enter_ms:.2} ms)"
        );
        for _ in 0..4usize {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let _: bool = state.get_route().set(ROUTE_OVERVIEW.to_string());
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let reentry_start: Instant = Instant::now();
        let _: bool = state.get_route().set(route.to_string());
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let reentry_ms: f64 = reentry_start.elapsed().as_secs_f64() * 1_000.0;
        assert!(
            reentry_ms < 60.0 * cov_scale,
            "cached {route} route re-entry must stay hitch-free (took {reentry_ms:.2} ms)"
        );
    }
    assert!(state.has_water_scene_initialized());
    assert!(state.has_blender_studio_initialized());
    assert_eq!(
        state.get_engine3d_import_status().get_untracked().as_str(),
        DEFAULT_ENGINE3D_STATUS
    );
    ReactiveRuntime::reset();
}

fn water_pixel_ptr(app: &App, width: u32, height: u32) -> Option<usize> {
    app.get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .find_map(|command: &DrawCommand| match command {
            DrawCommand::SharedImage {
                width: command_width,
                height: command_height,
                pixels,
                ..
            } if *command_width == width && *command_height == height => {
                Some(pixels.as_ptr() as usize)
            }
            _ => None,
        })
}

#[test]
fn cached_water_reentry_reuses_last_optical_frame_without_rerasterizing() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..4_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let water_stats: GyroLiquidStats = state.get_or_init_water_scene().stats();
    let render_width: u32 = water_stats.get_render_width();
    let render_height: u32 = water_stats.get_render_height();
    let cached_render_time_ms: f32 = water_stats.get_render_time_ms();
    assert!(render_width > 0 && render_height > 0);
    let cached_pixels: Option<usize> = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .find_map(|command: &DrawCommand| match command {
            DrawCommand::SharedImage {
                width,
                height,
                pixels,
                ..
            } if *width == render_width && *height == render_height => {
                Some(pixels.as_ptr() as usize)
            }
            _ => None,
        });
    let cached_pixels: usize = cached_pixels.expect("water optical frame command");
    let _: bool = state.get_route().set(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let reentry_frame: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_ne!(reentry_frame.get_frame_hash(), 0);
    assert!(!state.get_water_host().is_paused());
    let reentry_pixels: Option<usize> = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .find_map(|command: &DrawCommand| match command {
            DrawCommand::SharedImage {
                width,
                height,
                pixels,
                ..
            } if *width == render_width && *height == render_height => {
                Some(pixels.as_ptr() as usize)
            }
            _ => None,
        });
    assert_eq!(
        reentry_pixels,
        Some(cached_pixels),
        "cached /water re-entry must replay the last optical frame instead of rasterizing it again"
    );
    let reentry_stats: GyroLiquidStats = state.get_or_init_water_scene().stats();
    assert_eq!(
        reentry_stats.get_render_time_ms(),
        cached_render_time_ms,
        "cached /water re-entry must not invoke the optical rasterizer"
    );
    ReactiveRuntime::reset();
}

#[test]
fn cached_water_reentry_invalidates_resolution_scale_during_deferred_resume() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..4_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let water_scene: GyroLiquidGameScene = state.get_or_init_water_scene();
    let cached_stats: GyroLiquidStats = water_scene.stats();
    let cached_width: u32 = cached_stats.get_render_width();
    let cached_height: u32 = cached_stats.get_render_height();
    assert!(cached_width > 0 && cached_height > 0);
    let cached_pixels: usize = water_pixel_ptr(&app, cached_width, cached_height)
        .expect("cached water optical frame command");
    let _: bool = state.get_route().set(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    water_scene.set_resolution_scale(0.5);
    assert!((water_scene.resolution_scale() - 0.5).abs() < 0.001);
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let reentry_frame: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(state.get_water_host().is_resume_defer_active());
    assert_ne!(reentry_frame.get_frame_hash(), 0);
    let scaled_stats: GyroLiquidStats = water_scene.stats();
    assert!(
        scaled_stats.get_render_width() < cached_width
            && scaled_stats.get_render_height() < cached_height,
        "resolution changes must invalidate deferred resume paint: cached={cached_width}x{cached_height}, scaled={}x{}",
        scaled_stats.get_render_width(),
        scaled_stats.get_render_height()
    );
    let scaled_pixels: usize = water_pixel_ptr(
        &app,
        scaled_stats.get_render_width(),
        scaled_stats.get_render_height(),
    )
    .expect("resolution-scaled water optical frame command");
    assert_ne!(scaled_pixels, cached_pixels);
    ReactiveRuntime::reset();
}

#[test]
fn cached_water_reentry_invalidates_size_and_dpi_changes_during_deferred_resume() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..4_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let water_scene: GyroLiquidGameScene = state.get_or_init_water_scene();
    let initial_stats: GyroLiquidStats = water_scene.stats();
    let initial_pixels: usize = water_pixel_ptr(
        &app,
        initial_stats.get_render_width(),
        initial_stats.get_render_height(),
    )
    .expect("initial water optical frame command");
    let _: bool = state.get_route().set(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.queue_window_command(WindowCommand::SetSize(wid, 1100, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1100, 800, 1.0));
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(state.get_water_host().is_resume_defer_active());
    let resized_stats: GyroLiquidStats = water_scene.stats();
    assert!(
        resized_stats.get_render_width() != initial_stats.get_render_width()
            || resized_stats.get_render_height() != initial_stats.get_render_height()
    );
    let resized_pixels: usize = water_pixel_ptr(
        &app,
        resized_stats.get_render_width(),
        resized_stats.get_render_height(),
    )
    .expect("resized water optical frame command");
    assert_ne!(resized_pixels, initial_pixels);
    let _: bool = state.get_route().set(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1100, 800, 2.0));
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(state.get_water_host().is_resume_defer_active());
    let dpi_stats: GyroLiquidStats = water_scene.stats();
    assert!(
        dpi_stats.get_render_width() != resized_stats.get_render_width()
            || dpi_stats.get_render_height() != resized_stats.get_render_height()
    );
    let dpi_pixels: usize = water_pixel_ptr(
        &app,
        dpi_stats.get_render_width(),
        dpi_stats.get_render_height(),
    )
    .expect("DPI-scaled water optical frame command");
    assert_ne!(dpi_pixels, resized_pixels);
    ReactiveRuntime::reset();
}

#[test]
fn cached_water_gpu_reentry_bypasses_software_resume_paint_cache() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Hardware).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..4_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.has_water_scene_initialized());
    let _: bool = state.get_route().set(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: bool = state.get_route().set(ROUTE_WATER.to_string());
    let reentry_frame: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(state.get_water_host().is_resume_defer_active());
    assert!(reentry_frame.get_gpu_direct_draw());
    assert_eq!(reentry_frame.get_cpu_rgba_upload_bytes(), 0);
    ReactiveRuntime::reset();
}

#[test]
fn render_page_has_zero_graphic_over_text_overlaps_and_strict_blur_zorder_below_chrome() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(false);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set(ROUTE_RENDER.to_string());
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let cases: [(&str, u32, u32, SafeAreaInsets, bool); 4] = [
        ("desktop-fixed", 1280, 800, SafeAreaInsets::default(), false),
        (
            "desktop-autohide",
            1280,
            800,
            SafeAreaInsets::default(),
            true,
        ),
        ("tablet-fixed", 820, 1180, SafeAreaInsets::default(), false),
        (
            "mobile-autohide",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            true,
        ),
    ];
    for (label, vw, vh, sa, auto_hide) in cases {
        let _: bool = state.get_auto_hide_chrome().set_if_changed(auto_hide);
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, sa));
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                for nid in tree.scroll_nodes().to_vec() {
                    tree.set_scroll_offset(nid, Point::new(0.0, 0.0));
                }
            },
            (),
        );
        for _ in 0..12 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let region: Rect = Rect::new(0.0, 0.0, vw as f32, vh as f32);
        let unscrolled_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert!(
            unscrolled_report.is_clean(),
            "{label} unscrolled audit failed: {}",
            unscrolled_report.summary()
        );
        let unscrolled_dl: &DisplayList = app.get_renderer().get_display_list();
        let unscrolled_canvas_findings: Vec<UiAnomalyFinding> =
            UiAnomalyAuditor::audit_canvas_graphic_text_overlaps(unscrolled_dl, region);
        assert!(
            unscrolled_canvas_findings.is_empty(),
            "{label} unscrolled canvas overlaps: {unscrolled_canvas_findings:?}"
        );
        let target_blur_y: Option<f32> =
            unscrolled_dl
                .get_commands()
                .iter()
                .find_map(|command_item: &DrawCommand| match command_item {
                    DrawCommand::BackdropBlur { rect, .. } => Some(rect.get_y()),
                    _ => None,
                });
        let scroll_delta: f32 = target_blur_y.map_or(420.0, |by: f32| (by - 28.0).max(0.0));
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                for nid in tree.scroll_nodes().to_vec() {
                    if let Some(node) = tree.get_node(nid) {
                        let b: Rect = node.get_layout_box().get_bounds();
                        let ch: f32 = node.get_layout_box().get_content_size().get_height();
                        if b.get_width() > 280.0 && ch > b.get_height() + 40.0 {
                            tree.set_scroll_offset(nid, Point::new(0.0, scroll_delta));
                        }
                    }
                }
            },
            (),
        );
        for _ in 0..8 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let scrolled_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert!(
            scrolled_report.is_clean(),
            "{label} scrolled audit failed: {}",
            scrolled_report.summary()
        );
        let dl: &DisplayList = app.get_renderer().get_display_list();
        let scrolled_canvas_findings: Vec<UiAnomalyFinding> =
            UiAnomalyAuditor::audit_canvas_graphic_text_overlaps(dl, region);
        assert!(
            scrolled_canvas_findings.is_empty(),
            "{label} scrolled canvas overlaps: {scrolled_canvas_findings:?}"
        );
        let blur_idx_opt: Option<usize> = dl
            .get_commands()
            .iter()
            .position(|cmd: &DrawCommand| matches!(cmd, DrawCommand::BackdropBlur { .. }));
        if let Some(blur_idx) = blur_idx_opt {
            let topbar_text_idx: Option<usize> = dl.get_commands().iter().enumerate().find_map(
                |(idx, cmd): (usize, &DrawCommand)| match cmd {
                    DrawCommand::TextRun { rect, text, .. }
                        if rect.get_y() < sa.get_top() + 56.0
                            && (text.contains("Euv Studio") || text == "Render") =>
                    {
                        Some(idx)
                    }
                    _ => None,
                },
            );
            if let Some(tb_idx) = topbar_text_idx {
                assert!(
                    blur_idx < tb_idx,
                    "{label} BackdropBlur #{blur_idx} must precede topbar text #{tb_idx}"
                );
            }
            let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
                GraphicsBackend::Metal,
                vw,
                vh,
                RenderConfig::hardware(),
                false,
            );
            let (_, _): (usize, usize) = hw
                .render(dl, DamageRegion::full())
                .expect("hardware render");
            let hw_batches: &[GpuBatch] = hw.active_batches_slice();
            let hw_blur_pos: Option<usize> = hw_batches.iter().position(|batch_item: &GpuBatch| {
                batch_item
                    .get_primitives()
                    .iter()
                    .any(|prim_item: &GpuPrimitiveInstance| {
                        prim_item.prim_kind() == PrimKind::BackdropBlur
                    })
            });
            assert!(hw_blur_pos.is_some());
            let mut hy: HybridRenderer = HybridRenderer::with_backend(
                GraphicsBackend::Metal,
                vw,
                vh,
                RenderConfig::hybrid(),
            );
            let (_, _): (usize, usize) =
                hy.render(dl, DamageRegion::full()).expect("hybrid render");
            let hy_batches: &[GpuBatch] = hy.get_last_batches().as_slice();
            let hy_blur_pos: Option<usize> = hy_batches.iter().position(|batch_item: &GpuBatch| {
                batch_item
                    .get_primitives()
                    .iter()
                    .any(|prim_item: &GpuPrimitiveInstance| {
                        prim_item.prim_kind() == PrimKind::ImageTexture
                            && prim_item.texture_slot() == 2
                    })
            });
            assert!(hy_blur_pos.is_some());
            if let Some(hy_pos) = hy_blur_pos {
                assert!(
                    hy_pos + 1 < hy_batches.len(),
                    "{label} HybridRenderer blur tile must stay strictly before trailing chrome batches"
                );
            }
        }
    }
}

#[test]
fn all_showcase_routes_have_zero_canvas_graphic_over_text_overlaps_across_viewports() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let viewports: [(&str, u32, u32, SafeAreaInsets); 3] = [
        ("desktop", 1280, 800, SafeAreaInsets::default()),
        ("tablet", 820, 1180, SafeAreaInsets::default()),
        (
            "mobile",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        ),
    ];
    let mut violations: Vec<String> = Vec::new();
    for (vp_label, vw, vh, sa) in viewports {
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, sa));
        let region: Rect = Rect::new(0.0, 0.0, vw as f32, vh as f32);
        for spec in SHOWCASE_ROUTES.iter() {
            let _: bool = state
                .get_route()
                .set_if_changed(spec.get_path().to_string());
            for _ in 0..40 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                if !app.has_active_animations() {
                    break;
                }
            }
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            if report.get_error_count() > 0 {
                violations.push(format!(
                    "[{vp_label}] {} audit_app: {}",
                    spec.get_path(),
                    report.summary()
                ));
            }
            let dl: &DisplayList = app.get_renderer().get_display_list();
            let canvas_findings: Vec<UiAnomalyFinding> =
                UiAnomalyAuditor::audit_canvas_graphic_text_overlaps(dl, region);
            if !canvas_findings.is_empty() {
                violations.push(format!(
                    "[{vp_label}] {} canvas graphic-over-text ({}): {}",
                    spec.get_path(),
                    canvas_findings.len(),
                    canvas_findings[0]
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "Showcase canvas/blur audit failures:\n{}",
        violations.join("\n")
    );
}

fn showcase_top_chrome_visible(app_ref: &App) -> bool {
    app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, node): (usize, &SceneNode)| {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let lay: LayoutStyle = node.style_ref().get_layout();
                    let paint: PaintStyle = node.style_ref().get_paint();
                    node.get_alive()
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() == Display::Flex
                        && paint.get_pointer_events() == PointerEvents::Auto
                        && paint.get_opacity() > 0.5
                        && tree.is_node_visible(nid)
                        && tree.node_screen_bounds(nid).is_some_and(|bounds: Rect| {
                            bounds.get_y() <= 1.0
                                && bounds.get_height() >= 40.0
                                && bounds.get_height() <= 120.0
                        })
                })
        },
        false,
    )
}

#[test]
fn showcase_wide_native_mobile_and_web_chrome_auto_hide_contract() {
    let wide_cases: [(PlatformKind, bool); 7] = [
        (PlatformKind::Ios, true),
        (PlatformKind::IpadOs, true),
        (PlatformKind::Android, true),
        (PlatformKind::MacOs, true),
        (PlatformKind::Web, true),
        (PlatformKind::MiniApp, true),
        (PlatformKind::Headless, true),
    ];
    for (platform, expected_visible) in wide_cases {
        ReactiveRuntime::reset();
        ThemeTokens::set_reduced_motion(true);
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                1280,
                800,
                1.0,
                SafeAreaInsets::default(),
            )
            .unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            showcase_top_chrome_visible(&app),
            expected_visible,
            "{platform:?} initial wide chrome"
        );
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(195.0, 420.0),
        ));
        app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        let narrow_visible: bool = showcase_top_chrome_visible(&app);
        assert!(
            narrow_visible,
            "{platform:?} resize must reveal narrow chrome"
        );
        for _ in 0..5_usize {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
            let _: FrameStats = app.step_frame().unwrap();
        }
        assert_eq!(
            showcase_top_chrome_visible(&app),
            narrow_visible
                && !matches!(
                    platform,
                    PlatformKind::Ios
                        | PlatformKind::IpadOs
                        | PlatformKind::Android
                        | PlatformKind::Web
                        | PlatformKind::MiniApp
                ),
            "{platform:?} narrow chrome auto-hide"
        );
        app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        for _ in 0..5_usize {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
            let _: FrameStats = app.step_frame().unwrap();
        }
        assert_eq!(
            showcase_top_chrome_visible(&app),
            expected_visible,
            "{platform:?} reactive wide chrome must remain visible"
        );
        let _: bool = state.get_auto_hide_chrome().set(false);
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        for _ in 0..5_usize {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
            let _: FrameStats = app.step_frame().unwrap();
        }
        assert!(
            showcase_top_chrome_visible(&app),
            "{platform:?} disabled preference must keep narrow chrome visible"
        );
    }
}

#[test]
fn game3d_keyboard_car_city_cameras_time_weather_pause_zero_extra_buttons() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: bool = state.get_route().set(ROUTE_GAME_3D.to_string());
    for _ in 0..6_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let tap_key: fn(&mut App, WindowId, char) -> FrameStats =
        |target_app: &mut App, win_id: WindowId, ch: char| -> FrameStats {
            target_app.dispatch_window_event(WindowEvent::KeyDown(
                win_id,
                KeyEvent::new(KeyCode::Character(ch), Modifiers::default(), false),
            ));
            let fs: FrameStats = target_app.step_game_frame(1.0 / 60.0).unwrap();
            target_app.dispatch_window_event(WindowEvent::KeyUp(
                win_id,
                KeyEvent::new(KeyCode::Character(ch), Modifiers::default(), false),
            ));
            fs
        };
    for expected_car_cam in [1_u8, 6, 2, 3, 0] {
        let _: FrameStats = tap_key(&mut app, wid, 'c');
        assert_eq!(
            state.get_engine3d_camera_mode().get_untracked(),
            expected_car_cam
        );
    }
    for expected_city_cam in [7_u8, 8, 9, 10, 0] {
        let _: FrameStats = tap_key(&mut app, wid, 'k');
        assert_eq!(
            state.get_engine3d_camera_mode().get_untracked(),
            expected_city_cam
        );
    }
    for expected_tod in [0_u8, 1, 2, 3] {
        let _: FrameStats = tap_key(&mut app, wid, 't');
        assert_eq!(
            state.get_engine3d_time_preset_idx().get_untracked(),
            expected_tod
        );
    }
    for expected_weather in [0_u8, 1, 2, 3] {
        let _: FrameStats = tap_key(&mut app, wid, 'y');
        assert_eq!(
            state.get_engine3d_weather_idx().get_untracked(),
            expected_weather
        );
    }
    let _: FrameStats = tap_key(&mut app, wid, 'p');
    assert_eq!(state.get_engine3d_drive_state().get_untracked() & 8, 8);
    let _: FrameStats = tap_key(&mut app, wid, 'p');
    assert_eq!(state.get_engine3d_drive_state().get_untracked() & 8, 0);
    assert_eq!(
        ShowcaseState::map_web_dom_key("t", "KeyT"),
        KeyCode::Character('t')
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("y", "KeyY"),
        KeyCode::Character('y')
    );
    ReactiveRuntime::reset();
}

#[test]
fn showcase_all_26_pages_headless_ui_full_events_and_audit() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("create_showcase_app");
    let _: FrameStats = app.step_frame().unwrap();
    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    assert_eq!(SHOWCASE_ROUTES.len(), 28);

    let matrix: [(&str, u32, u32, SafeAreaInsets, ThemeMode); 2] = [
        (
            "desktop-light",
            1280,
            820,
            SafeAreaInsets::default(),
            ThemeMode::Light,
        ),
        (
            "mobile-dark",
            390,
            844,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
            ThemeMode::Dark,
        ),
    ];
    let mut failures: Vec<String> = Vec::new();
    let mut visited_count: usize = 0;

    for (label, vw, vh, safe_area, theme_mode) in matrix {
        let _: FrameStats = auto.resize(vw, vh, 1.0).unwrap();
        let _: FrameStats = auto.set_safe_area(safe_area).unwrap();
        let _: FrameStats = auto.set_theme(theme_mode).unwrap();
        let _: usize = auto.settle_animations(30).unwrap();
        let center_x: f32 = (vw as f32) * 0.55;
        let center_y: f32 = (vh as f32) * 0.45;

        for spec in SHOWCASE_ROUTES.iter() {
            let _: bool = state
                .get_route()
                .set_if_changed(spec.get_path().to_string());
            let _: FrameStats = auto.step().unwrap();
            let _: usize = auto.settle_animations(48).unwrap();

            let hash_before: Option<u64> = auto.capture_frame_hash();
            if hash_before.is_none() {
                failures.push(format!(
                    "[{label}] {} missing framebuffer hash",
                    spec.get_path()
                ));
            }
            if let Some((fb_w, fb_h, fb_px)) = auto.capture_rgba_snapshot() {
                if fb_w != vw || fb_h != vh || fb_px.len() != (vw * vh * 4) as usize {
                    failures.push(format!(
                        "[{label}] {} unexpected framebuffer {}x{} ({} bytes)",
                        spec.get_path(),
                        fb_w,
                        fb_h,
                        fb_px.len()
                    ));
                }
            } else {
                failures.push(format!(
                    "[{label}] {} missing RGBA snapshot",
                    spec.get_path()
                ));
            }

            if let Err(err) = auto.assert_no_ui_anomalies(&audit_cfg) {
                failures.push(format!(
                    "[{label}] {} initial audit: {err}",
                    spec.get_path()
                ));
            }

            let _: FrameStats = auto.right_click_at(center_x, center_y).unwrap();
            let _: FrameStats = auto.press_key(KeyCode::Escape).unwrap();
            let _: FrameStats = auto
                .press_key_with_modifiers(KeyCode::Tab, Modifiers::new(false, false, false, false))
                .unwrap();
            let wid: WindowId = auto.app_ref().get_window_state().get_id();
            let _: FrameStats = auto
                .dispatch_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse(center_x, center_y),
                ))
                .unwrap();
            let _: FrameStats = auto
                .dispatch_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)))
                .unwrap();
            let _: FrameStats = auto
                .dispatch_event(WindowEvent::Scroll(wid, Point::new(0.0, -120.0)))
                .unwrap();
            let _: FrameStats = auto.pointer_leave().unwrap();
            let _: usize = auto.settle_animations(30).unwrap();

            if spec.get_path() == ROUTE_FORMS && label == "desktop-light" {
                let inputs: Vec<AiLayoutNode> = auto.query_all(&UiSelector::kind("Input"));
                if let Some(first_input) = inputs.first() {
                    let center: Point = first_input.get_screen_bounds().center();
                    let _: FrameStats = auto.click_at(center.get_x(), center.get_y()).unwrap();
                    let _: FrameStats = auto.send_text_input("euv").unwrap();
                    let _: FrameStats = auto.dispatch_ime(ImeEvent::Enabled).unwrap();
                    let _: FrameStats = auto
                        .dispatch_ime(ImeEvent::Commit("-ok".to_string()))
                        .unwrap();
                    let _: FrameStats = auto.dispatch_ime(ImeEvent::Disabled).unwrap();
                    if auto.focused_node().is_none() {
                        failures.push(
                            "[desktop-light] /forms input failed to retain focus".to_string(),
                        );
                    }
                }
            }

            if let Err(err) = auto.assert_no_ui_anomalies(&audit_cfg) {
                failures.push(format!(
                    "[{label}] {} post-interaction audit: {err}",
                    spec.get_path()
                ));
            }
            visited_count += 1;
        }
    }

    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = auto.resize(1280, 820, 1.0).unwrap();
    let _: FrameStats = auto.set_safe_area(SafeAreaInsets::default()).unwrap();
    let _: FrameStats = auto.set_window_focused(false).unwrap();
    let _: FrameStats = auto.set_window_focused(true).unwrap();
    let _: FrameStats = auto.dispatch_lifecycle(LifecycleEvent::Paused).unwrap();
    let _: FrameStats = auto.dispatch_lifecycle(LifecycleEvent::Resumed).unwrap();
    let script: UiTestScript = UiTestScript::new(
        "showcase_headless_script".to_string(),
        vec![
            UiTestStep::SetTheme { dark: true },
            UiTestStep::SettleAnimations { max_frames: 24 },
            UiTestStep::SetTheme { dark: false },
            UiTestStep::SettleAnimations { max_frames: 24 },
            UiTestStep::AssertNoUiAnomalies,
        ],
    );
    let report: UiTestReport = auto.run_script(&script);
    if !report.get_passed() {
        failures.push(format!(
            "Declarative showcase script failed: {:?}",
            report.get_results()
        ));
    }

    assert_eq!(visited_count, 56);
    assert!(
        failures.is_empty(),
        "All-27-page headless UI test failures ({}):\n{}",
        failures.len(),
        failures.join("\n")
    );
    ReactiveRuntime::reset();
}

#[test]
fn showcase_dropdown_and_select_scroll_only_within_component_bounds() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    let (mut app, _state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 220));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 220, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let palette_btn: Point = find_a11y_center(&app, BTN_SCHEME_A11Y);
    assert!(
        palette_btn.get_x() >= 0.0,
        "topbar Palette dropdown trigger must be visible"
    );
    let _: FrameStats = click_at(&mut app, palette_btn);
    for _ in 0..24usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let popup_info: Option<(NodeId, Rect, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.scroll_nodes().iter().copied().find_map(|nid: NodeId| {
                if !tree.is_node_visible(nid) {
                    return None;
                }
                let mut cur: Option<NodeId> = Some(nid);
                let mut in_floating_portal: bool = false;
                while let Some(anc) = cur {
                    let Some(anc_node) = tree.get_node(anc) else {
                        break;
                    };
                    if anc_node.style_ref().get_layout().get_z_index() >= Z_INDEX_FLOATING {
                        in_floating_portal = true;
                        break;
                    }
                    cur = anc_node.parent_id();
                }
                if !in_floating_portal {
                    return None;
                }
                let node: &SceneNode = tree.get_node(nid)?;
                let max_y: f32 = node.get_layout_box().get_content_size().get_height()
                    - node.get_layout_box().get_content_bounds().get_height();
                if max_y > 8.0 {
                    tree.node_screen_bounds(nid)
                        .map(|rect: Rect| (nid, rect, max_y))
                } else {
                    None
                }
            })
        },
        None,
    );
    let (popup_id, popup_rect, _max_y): (NodeId, Rect, f32) = popup_info
        .expect("showcase topbar Palette dropdown must overflow at compact viewport height");
    let outside_x: f32 = if popup_rect.get_x() > 160.0 {
        (popup_rect.get_x() - 120.0).max(16.0)
    } else {
        (popup_rect.right() + 120.0).min(1240.0)
    };
    let outside_y: f32 = (popup_rect.get_y() + 24.0).min(200.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(outside_x, outside_y),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 96.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let outside_y_offset: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(popup_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        outside_y_offset.abs() <= 0.01,
        "showcase dropdown scrolled from outside at ({outside_x},{outside_y}): y={outside_y_offset}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            popup_rect.get_x() + popup_rect.get_width() * 0.5,
            popup_rect.get_y() + popup_rect.get_height() * 0.5,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 96.0)));
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let inside_y_offset: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(popup_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        inside_y_offset > 4.0,
        "showcase dropdown must still scroll inside bounds: y={inside_y_offset}"
    );
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}
