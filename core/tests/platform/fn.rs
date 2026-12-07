use super::*;

#[test]
fn cold_start_and_atomic_island_safe_area_never_regresses_to_zero() {
    let cold: SafeAreaInsets = resolve_mobile_safe_area(
        SafeAreaInsets::default(),
        SafeAreaInsets::default(),
        0.0,
        28.0,
        false,
    );
    assert!((cold.get_top() - 28.0).abs() < 0.01);
    let atomic_island: SafeAreaInsets = resolve_mobile_safe_area(
        SafeAreaInsets::new(36.0, 0.0, 24.0, 0.0),
        SafeAreaInsets::new(56.0, 0.0, 24.0, 0.0),
        54.0,
        28.0,
        false,
    );
    assert!((atomic_island.get_top() - 56.0).abs() < 0.01);
    assert!((atomic_island.get_bottom() - 24.0).abs() < 0.01);
    let cutout_dominant: SafeAreaInsets = resolve_mobile_safe_area(
        SafeAreaInsets::new(0.0, 0.0, 20.0, 0.0),
        SafeAreaInsets::new(32.0, 0.0, 20.0, 0.0),
        62.0,
        28.0,
        false,
    );
    assert!((cutout_dominant.get_top() - 62.0).abs() < 0.01);
    let fs_insets: SafeAreaInsets = resolve_mobile_safe_area(
        SafeAreaInsets::new(56.0, 0.0, 24.0, 0.0),
        SafeAreaInsets::new(56.0, 0.0, 24.0, 0.0),
        56.0,
        28.0,
        true,
    );
    assert_eq!(fs_insets, SafeAreaInsets::default());
    let px_resolved: SafeAreaInsets =
        resolve_safe_area_from_px([0, 0, 72, 0], [168, 0, 72, 0], 162, 108, 3.0, false);
    assert!((px_resolved.get_top() - 56.0).abs() < 0.01);
    assert!((px_resolved.get_bottom() - 24.0).abs() < 0.01);
    let px_cold_start: SafeAreaInsets =
        resolve_safe_area_from_px([0, 0, 0, 0], [0, 0, 0, 0], 0, 108, 3.0, false);
    assert!((px_cold_start.get_top() - 36.0).abs() < 0.01);
}

#[test]
fn web_safe_area_css_parser_is_strictly_zero_when_absent_and_exact_when_present() {
    assert_eq!(parse_css_safe_area_px(""), 0.0);
    assert_eq!(parse_css_safe_area_px("0"), 0.0);
    assert_eq!(parse_css_safe_area_px("0px"), 0.0);
    assert_eq!(parse_css_safe_area_px("  0.0px  "), 0.0);
    assert_eq!(parse_css_safe_area_px("-12px"), 0.0);
    assert_eq!(parse_css_safe_area_px("env(safe-area-inset-top, 0px)"), 0.0);
    assert_eq!(parse_css_safe_area_px("var(--euv-safe-top)"), 0.0);
    assert_eq!(parse_css_safe_area_px("calc(0px + 10px)"), 0.0);
    assert_eq!(parse_css_safe_area_px("NaN"), 0.0);
    assert_eq!(parse_css_safe_area_px("999px"), 0.0);
    assert!((parse_css_safe_area_px("47px") - 47.0).abs() < 0.01);
    assert!((parse_css_safe_area_px("59.5px") - 59.5).abs() < 0.01);
    let zero_browser: SafeAreaInsets = parse_web_safe_area_css("0px", "0px", "0px", "0px");
    assert_eq!(zero_browser, SafeAreaInsets::default());
    assert_eq!(zero_browser.get_top(), 0.0);
    let notched_browser: SafeAreaInsets = parse_web_safe_area_css("59px", "0px", "34px", "0px");
    assert!((notched_browser.get_top() - 59.0).abs() < 0.01);
    assert!((notched_browser.get_bottom() - 34.0).abs() < 0.01);
    assert_eq!(notched_browser.get_left(), 0.0);
    assert_eq!(notched_browser.get_right(), 0.0);
}

#[test]
fn high_refresh_display_mode_selection_and_frame_pacing_have_no_60hz_cap() {
    let current: DisplayModeInfo = DisplayModeInfo::new(1, 1440, 3200, 60.0);
    let supported: [DisplayModeInfo; 5] = [
        DisplayModeInfo::new(1, 1440, 3200, 60.0),
        DisplayModeInfo::new(2, 1440, 3200, 90.0),
        DisplayModeInfo::new(3, 1440, 3200, 120.0),
        DisplayModeInfo::new(4, 1440, 3200, 144.0),
        DisplayModeInfo::new(5, 1080, 2400, 240.0),
    ];
    let best: DisplayModeInfo = select_highest_refresh_mode(current, &supported);
    assert_eq!(best.mode_id(), 4);
    assert_eq!(best.physical_size(), (1440, 3200));
    assert!((best.refresh_rate_hz() - 144.0).abs() < 0.01);
    let rates: [(f32, f32, u64); 5] = [
        (60.0, 60.0, 16_666_667),
        (90.0, 60.0, 11_111_111),
        (120.0, 80.0, 8_333_333),
        (144.0, 80.0, 6_944_444),
        (240.0, 80.0, 4_166_667),
    ];
    for &(hz, expected_min, expected_ns) in rates.iter() {
        let pacing: FramePacingConfig = compute_frame_pacing(hz);
        assert!((pacing.preferred_hz() - hz).abs() < 0.01);
        assert!((pacing.max_hz() - hz).abs() < 0.01);
        assert!((pacing.min_hz() - expected_min).abs() < 0.01);
        assert!((pacing.frame_interval_secs() - (1.0 / hz)).abs() < 1e-6);
        assert_eq!(pacing.frame_interval_nanos(), expected_ns);
    }
    let fallback: FramePacingConfig = compute_frame_pacing(f32::NAN);
    assert!((fallback.preferred_hz() - FALLBACK_REFRESH_RATE_HZ).abs() < 0.01);
}

#[test]
fn android_and_ios_touch_cancellation_and_multi_touch_pointer_id_lifecycle() {
    let wid: WindowId = WindowId::new(1);
    let mut tracker: TouchPointerTracker = TouchPointerTracker::default();
    let down_ev: Vec<WindowEvent> =
        tracker.handle_android_motion(wid, ANDROID_ACTION_DOWN, 0, &[(4, 100.0, 120.0)]);
    assert_eq!(down_ev.len(), 1);
    assert_eq!(tracker.active_ids(), &[5]);
    let pdown_ev: Vec<WindowEvent> = tracker.handle_android_motion(
        wid,
        ANDROID_ACTION_POINTER_DOWN,
        1,
        &[(4, 100.0, 120.0), (7, 240.0, 180.0)],
    );
    assert_eq!(pdown_ev.len(), 1);
    assert_eq!(tracker.active_ids(), &[5, 8]);
    let pup_ev: Vec<WindowEvent> = tracker.handle_android_motion(
        wid,
        ANDROID_ACTION_POINTER_UP,
        1,
        &[(4, 102.0, 122.0), (7, 244.0, 184.0)],
    );
    assert_eq!(pup_ev.len(), 1);
    if let WindowEvent::PointerUp(_, ptr) = pup_ev[0] {
        assert_eq!(ptr.get_pointer_id(), 8);
    } else {
        panic!("expected PointerUp for actionIndex 1");
    }
    assert_eq!(tracker.active_ids(), &[5]);
    let up_ev: Vec<WindowEvent> =
        tracker.handle_android_motion(wid, ANDROID_ACTION_UP, 0, &[(4, 104.0, 124.0)]);
    assert_eq!(up_ev.len(), 1);
    assert!(matches!(up_ev[0], WindowEvent::PointerUp(_, _)));
    assert_eq!(tracker.active_count(), 0);
    let _: Vec<WindowEvent> =
        tracker.handle_android_motion(wid, ANDROID_ACTION_DOWN, 0, &[(1, 10.0, 20.0)]);
    let _: Vec<WindowEvent> = tracker.handle_android_motion(
        wid,
        ANDROID_ACTION_POINTER_DOWN,
        1,
        &[(1, 10.0, 20.0), (2, 30.0, 40.0)],
    );
    let cancel_ev: Vec<WindowEvent> = tracker.handle_android_motion(
        wid,
        ANDROID_ACTION_CANCEL,
        0,
        &[(1, 10.0, 20.0), (2, 30.0, 40.0)],
    );
    assert_eq!(cancel_ev.len(), 3);
    assert_eq!(cancel_ev[0], WindowEvent::PointerCancel(wid, 2));
    assert_eq!(cancel_ev[1], WindowEvent::PointerCancel(wid, 3));
    assert_eq!(cancel_ev[2], WindowEvent::PointerCancel(wid, 0));
    assert_eq!(tracker.active_count(), 0);
    let _: Vec<WindowEvent> =
        tracker.handle_ios_touches_began(wid, &[(101, 50.0, 60.0), (202, 150.0, 160.0)]);
    assert_eq!(tracker.active_ids(), &[101, 202]);
    let ios_partial: Vec<WindowEvent> = tracker.handle_ios_touches_cancelled(wid, &[101], &[202]);
    assert_eq!(ios_partial, vec![WindowEvent::PointerCancel(wid, 101)]);
    assert_eq!(tracker.active_ids(), &[202]);
    let focus_cancel: Vec<WindowEvent> = tracker.cancel_all_on_focus_loss(wid);
    assert_eq!(
        focus_cancel,
        vec![
            WindowEvent::PointerCancel(wid, 202),
            WindowEvent::PointerCancel(wid, 0),
        ]
    );
    assert_eq!(tracker.active_count(), 0);
}

#[test]
fn headless_platform_reports_high_refresh_and_handles_fullscreen_command() {
    let mut plat: HeadlessPlatform = HeadlessPlatform::emulating(
        PlatformKind::Android,
        3.0,
        SafeAreaInsets::new(48.0, 0.0, 24.0, 0.0),
    )
    .with_refresh_rate_hz(144.0);
    assert!((plat.display_refresh_rate_hz() - 144.0).abs() < 0.01);
    let config_spec: WindowConfig = WindowConfig::default();
    let state: WindowState = plat.create_window(&config_spec).unwrap();
    assert_eq!(state.get_display().get_refresh_rate_hz(), 144);
    assert!((state.get_safe_area().get_top() - 48.0).abs() < 0.01);
    let wid: WindowId = state.get_id();
    plat.apply_command(WindowCommand::SetFullscreen(
        wid,
        FullscreenMode::Borderless,
    ))
    .unwrap();
    assert_eq!(
        plat.window_state(wid).unwrap().get_fullscreen(),
        FullscreenMode::Borderless
    );
    plat.apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Windowed))
        .unwrap();
    assert_eq!(
        plat.window_state(wid).unwrap().get_fullscreen(),
        FullscreenMode::Windowed
    );
}

#[test]
fn renderer_lazily_sizes_inactive_modes_and_supports_mode_switching() {
    let caps: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::Android);
    let mut renderer: Renderer = Renderer::new(
        PlatformKind::Android,
        caps,
        1440,
        3200,
        RenderConfig::software(),
    );
    assert_eq!(
        renderer.software().unwrap().get_framebuffer().get_width(),
        1440
    );
    assert_eq!(
        renderer.software().unwrap().get_framebuffer().get_height(),
        3200
    );
    assert!(renderer.hybrid().is_none());
    assert!(renderer.hardware().is_none());
    assert!(!renderer.has_fallback_software());
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let child: NodeId = tree.create_node(
        NodeKind::View,
        Style::default()
            .width(Length::Px(120.0))
            .height(Length::Px(60.0))
            .background(Color::hex(0x4F46E5)),
    );
    tree.append_child(root, child);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let lstats: LayoutStats = engine.compute(&mut tree, Size::new(360.0, 640.0));
    renderer.switch_mode(PlatformKind::Android, caps, RenderMode::Hybrid);
    assert!(renderer.hybrid().is_some());
    assert!(renderer.hardware().is_none());
    let stats: FrameStats = renderer
        .render_frame(
            &tree,
            Size::new(360.0, 640.0),
            1.0,
            COLOR_WHITE,
            lstats,
            DamageRegion::full(),
        )
        .unwrap();
    assert!(stats.get_pixels_shaded() > 0);
    assert_eq!(
        renderer
            .hybrid()
            .unwrap()
            .get_software()
            .get_framebuffer()
            .get_width(),
        360
    );
    assert_eq!(
        renderer
            .hybrid()
            .unwrap()
            .get_software()
            .get_framebuffer()
            .get_height(),
        640
    );
}

#[test]
fn fifty_cycle_same_process_exit_reenter_keeps_sessions_and_ui_interactive() {
    let mut coord: MobileSessionLifecycle = MobileSessionLifecycle::default();
    let mut prev_owner: u64 = 0;
    let mut prev_gen: u64 = 0;
    let wid: WindowId = WindowId::new(1);
    for cycle in 1_u64..=50_u64 {
        let owner_id: u64 = cycle * 10;
        let session_gen: u64 = coord.begin_session(owner_id);
        assert_eq!(coord.active_session_generation(), cycle);
        assert!(coord.is_active_owner(owner_id, session_gen));
        if prev_owner != 0 {
            let stale_cleared: bool = coord.end_session(prev_owner, prev_gen);
            assert!(!stale_cleared);
            assert!(coord.is_active_owner(owner_id, session_gen));
        }
        coord.on_surface_created();
        assert!(coord.is_surface_attached());
        let loop_g1: u64 = coord.on_resume();
        assert!(coord.is_loop_running());
        assert!(coord.activate_session(owner_id, session_gen));
        let _: Vec<WindowEvent> = coord.touch_tracker_mut().handle_android_motion(
            wid,
            ANDROID_ACTION_DOWN,
            0,
            &[(0, 40.0, 40.0)],
        );
        assert_eq!(coord.touch_tracker().active_count(), 1);
        let pause_cancels: Vec<WindowEvent> = coord.on_pause(wid);
        assert!(!pause_cancels.is_empty());
        assert!(!coord.is_loop_running());
        assert_eq!(coord.touch_tracker().active_count(), 0);
        assert!(coord.loop_generation() > loop_g1);
        coord.on_background();
        let _: Vec<WindowEvent> = coord.on_surface_destroyed(wid);
        assert!(!coord.is_surface_attached());
        coord.on_terminate();
        assert!(coord.should_recreate_handle());
        if cycle % 2 == 0 {
            let ended: bool = coord.end_session(owner_id, session_gen);
            assert!(ended);
            assert_eq!(coord.active_owner_id(), 0);
            prev_owner = 0;
            prev_gen = 0;
        } else {
            prev_owner = owner_id;
            prev_gen = session_gen;
        }
    }
    if prev_owner != 0 {
        assert!(coord.end_session(prev_owner, prev_gen));
    }
    let mut total_clicks: u32 = 0;
    for cycle in 0_u32..50_u32 {
        reset_reactive_runtime();
        let clicked: Signal<u32> = Signal::new(0);
        let mut win: WindowConfig = WindowConfig::default();
        win.set_title("Euv Studio".to_string())
            .set_size(390, 844)
            .set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let backend: Box<dyn PlatformBackend> = Box::new(
            HeadlessPlatform::emulating(
                PlatformKind::Android,
                3.0,
                SafeAreaInsets::new(48.0, 0.0, 24.0, 0.0),
            )
            .with_refresh_rate_hz(120.0),
        );
        let mut app: App = App::with_platform(config_spec, backend).unwrap();
        let _: NodeId = app.mount(|| {
            let mut ctx: Context = current_context();
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Px(390.0))
                    .height(Length::Px(844.0)),
            );
            let node_id: NodeId = ctx.view(
                Style::default()
                    .width(Length::Px(160.0))
                    .height(Length::Px(48.0))
                    .background(Color::hex(0x4F46E5)),
            );
            ctx.on_click(node_id, move |_: &UiEvent| {
                let _: bool = clicked.set(clicked.get_untracked() + 1);
            });
            ctx.append(root, node_id);
            root
        });
        let app_wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
        app.dispatch_window_event(WindowEvent::PointerDown(
            app_wid,
            PointerEvent::touch(1, 40.0, 24.0),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            app_wid,
            PointerEvent::touch(1, 40.0, 24.0),
        ));
        assert_eq!(clicked.get(), 1, "cycle {cycle} button must respond");
        total_clicks += clicked.get();
        app.dispatch_system_event(SystemEvent::Inactive);
        app.dispatch_system_event(SystemEvent::Background);
        app.dispatch_system_event(SystemEvent::Appear);
        app.dispatch_system_event(SystemEvent::Foreground);
        let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
        app.dispatch_window_event(WindowEvent::PointerDown(
            app_wid,
            PointerEvent::touch(2, 40.0, 24.0),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            app_wid,
            PointerEvent::touch(2, 40.0, 24.0),
        ));
        assert_eq!(
            clicked.get(),
            2,
            "cycle {cycle} button must stay interactive after background resume"
        );
        app.dispatch_system_event(SystemEvent::Terminate);
        drop(app);
    }
    assert_eq!(total_clicks, 50);
    reset_reactive_runtime();
}

#[test]
fn ultra_high_refresh_240hz_360hz_480hz_pacing_and_smooth_scroll_have_zero_ceiling() {
    let current: DisplayModeInfo = DisplayModeInfo::new(1, 2560, 1440, 60.0);
    let supported: [DisplayModeInfo; 5] = [
        DisplayModeInfo::new(1, 2560, 1440, 60.0),
        DisplayModeInfo::new(2, 2560, 1440, 144.0),
        DisplayModeInfo::new(3, 2560, 1440, 240.0),
        DisplayModeInfo::new(4, 2560, 1440, 360.0),
        DisplayModeInfo::new(5, 2560, 1440, 480.0),
    ];
    let best: DisplayModeInfo = select_highest_refresh_mode(current, &supported);
    assert_eq!(best.mode_id(), 5);
    assert!((best.refresh_rate_hz() - 480.0).abs() < 0.01);
    for &(hz, expected_ns) in &[
        (240.0_f32, 4_166_667_u64),
        (360.0_f32, 2_777_778_u64),
        (480.0_f32, 2_083_333_u64),
        (540.0_f32, 1_851_852_u64),
    ] {
        let pacing: FramePacingConfig = compute_frame_pacing(hz);
        assert!((pacing.preferred_hz() - hz).abs() < 0.01);
        assert!((pacing.max_hz() - hz).abs() < 0.01);
        assert_eq!(pacing.frame_interval_nanos(), expected_ns);
        let mut ctrl: FramePacingController = FramePacingController::new(hz, true, None, 2);
        let decision: PacingDecision = ctrl.evaluate(FramePacingTrigger::Vsync, expected_ns);
        assert_eq!(decision.get_action(), PacingAction::StepAndRender);
        assert!(ctrl.should_bypass_software_gate());
        assert!((ctrl.display_period_ns() as i64 - expected_ns as i64).abs() <= 2);
    }
    let mut capped_ctrl: FramePacingController =
        FramePacingController::new(240.0, true, Some(60), 2);
    let period_240: u64 = capped_ctrl.display_period_ns();
    let mut now_ns: u64 = period_240;
    let first_go: PacingDecision = capped_ctrl.evaluate(FramePacingTrigger::Vsync, now_ns);
    assert_eq!(first_go.get_action(), PacingAction::StepAndRender);
    capped_ctrl.notify_present_completed();
    for _ in 0..3 {
        now_ns += period_240;
        let skip: PacingDecision = capped_ctrl.evaluate(FramePacingTrigger::Vsync, now_ns);
        assert_eq!(skip.get_action(), PacingAction::SkipUserCap);
    }
    now_ns += period_240;
    let second_go: PacingDecision = capped_ctrl.evaluate(FramePacingTrigger::Vsync, now_ns);
    assert_eq!(second_go.get_action(), PacingAction::StepAndRender);
    assert!((second_go.get_sim_dt_secs() - (1.0 / 60.0)).abs() < 0.001);
    assert_eq!(capped_ctrl.get_stats().get_missed_vsync_intervals(), 0);
    let baseline: RenderSemanticsContract = RenderSemanticsContract::default();
    let mut policy: FallbackPolicyEngine = FallbackPolicyEngine::with_display_hz(360.0, baseline);
    assert!((policy.get_active_cadence_hz() - 360.0).abs() < 0.01);
    let mut stepped_hz: Option<f32> = None;
    for item_index in 0..u64::from(FALLBACK_DEFAULT_OVERRUN_STREAK) + 2 {
        if let FallbackAction::AdjustPresentCadence { target_hz } =
            policy.record_frame_duration_ms(4.5, 100 + item_index * 5)
        {
            stepped_hz = Some(target_hz);
        }
    }
    assert_eq!(stepped_hz, Some(240.0));
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let backend: Box<dyn PlatformBackend> = Box::new(
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default())
            .with_refresh_rate_hz(360.0),
    );
    let mut app: App = App::with_platform(config_spec, backend).unwrap();
    assert!((app.display_refresh_rate_hz() - 360.0).abs() < 0.1);
    assert!((app.target_hz() - 360.0).abs() < 0.1);
    let mut scroll_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let node_id: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .height(Length::Px(320.0))
                .overflow(Overflow::Scroll),
        );
        scroll_id = node_id;
        for idx in 0..40usize {
            let row: NodeId = ctx.view(
                Style::default()
                    .width(Length::Px(400.0))
                    .height(Length::Px(48.0))
                    .background(if idx % 2 == 0 {
                        Color::rgb(245, 247, 250)
                    } else {
                        Color::rgb(255, 255, 255)
                    }),
            );
            ctx.append(node_id, row);
        }
        node_id
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(200.0, 160.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
    let mut prev_y: f32 = 0.0;
    let mut distinct_substeps: usize = 0;
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 360.0).unwrap();
        let cur_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y()
            },
            0.0,
        );
        if cur_y > prev_y + 0.05 {
            distinct_substeps += 1;
        }
        prev_y = cur_y;
    }
    assert!(distinct_substeps >= 16);
    assert!(prev_y > 60.0);
    reset_reactive_runtime();
}

#[test]
fn focus_loss_cancels_active_pointers_and_modifier_copy_works() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::headless(config_spec).unwrap();
    let cancelled: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cancelled_cb: Rc<Cell<u32>> = cancelled.clone();
    let text_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let text_id_cb: Rc<Cell<NodeId>> = text_id_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Px(480.0))
                .height(Length::Px(320.0)),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Px(200.0))
                .height(Length::Px(80.0)),
        );
        let callback_fn: Rc<Cell<u32>> = cancelled_cb.clone();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    let down_handler: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {}));
                    let cancel_handler: UiEventHandler =
                        Rc::new(RefCell::new(move |_: &UiEvent| {
                            callback_fn.set(callback_fn.get().saturating_add(1));
                        }));
                    node.get_mut_handlers()
                        .set_on_pointer_down(Some(down_handler));
                    node.get_mut_handlers()
                        .set_on_pointer_cancel(Some(cancel_handler));
                }
            },
            (),
        );
        let txt: NodeId = ctx.text(
            "Copyable Euv Text".to_string(),
            Style::default()
                .width(Length::Px(300.0))
                .height(Length::Px(40.0))
                .selectable(true),
        );
        text_id_cb.set(txt);
        ctx.append(root, node_id);
        ctx.append(root, txt);
        root
    });
    let text_id: NodeId = text_id_cell.get();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(40.0, 40.0),
    ));
    app.dispatch_window_event(WindowEvent::Focused(wid, false));
    assert_eq!(cancelled.get(), 1);
    app.dispatch_window_event(WindowEvent::Focused(wid, true));
    let selected: bool = app
        .get_scene()
        .with_write(|tree: &mut SceneTree| tree.select_all_text(text_id), false);
    assert!(selected);
    let ctrl_mods: Modifiers = Modifiers::new(false, true, false, false);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), ctrl_mods, false),
    ));
    assert_eq!(app.read_clipboard().as_deref(), Some("Copyable Euv Text"));
    reset_reactive_runtime();
}

#[test]
fn harmony_wearable_miniapp_quickapp_single_channel_and_simulated_profile_honesty() {
    let harmony_phone: HarmonyPlatform = HarmonyPlatform::for_device_type(HarmonyDeviceType::Phone);
    let harmony_caps: HostChannelCapabilities = harmony_phone.host_channel_capabilities();
    assert!(harmony_caps.get_simulated_profile());
    assert!(!harmony_caps.get_direct_gpu_verified_on_device());
    let harmony_sel: HostChannelSelection =
        harmony_phone.select_render_channel(Some(HostRenderChannel::GpuDirect));
    assert!(harmony_sel.get_simulated_profile());
    assert!(!harmony_sel.get_direct_gpu_verified_on_device());

    let sw_profile: HarmonyDeviceProfile = HarmonyDeviceProfile::new(
        HarmonyDeviceType::Watch,
        466,
        466,
        2.0,
        60.0,
        HarmonyGraphicsApi::SoftwareBuffer,
    );
    let mut harmony_sw: HarmonyPlatform =
        HarmonyPlatform::for_device_type(HarmonyDeviceType::Watch);
    harmony_sw.set_profile(sw_profile);
    let harmony_sw_caps: HostChannelCapabilities = harmony_sw.host_channel_capabilities();
    assert!(harmony_sw_caps.is_single_channel());
    assert_eq!(harmony_sw_caps.get_supported_channels().len(), 1);
    assert!(!harmony_sw_caps.can_probe_alternate_channels());
    assert!(harmony_sw_caps.probe_candidates().is_empty());
    let harmony_sw_sel: HostChannelSelection =
        harmony_sw.select_render_channel(Some(HostRenderChannel::GpuDirect));
    assert_eq!(
        harmony_sw_sel.get_selected(),
        HostRenderChannel::SoftwareBuffer
    );
    assert!(harmony_sw_sel.get_single_channel_locked());
    assert!(harmony_sw_sel.get_probing_disabled());

    for vendor in [
        WearableVendor::GarminConnectIq,
        WearableVendor::AmazfitZeppOs,
        WearableVendor::HyperOsVela,
        WearableVendor::VivoBlueOsWatch,
        WearableVendor::GenericWearable,
    ] {
        let watch: WearablePlatform = WearablePlatform::for_vendor(vendor);
        let caps: HostChannelCapabilities = watch.host_channel_capabilities();
        assert!(caps.is_single_channel());
        assert!(!caps.can_probe_alternate_channels());
        assert!(caps.probe_candidates().is_empty());
        assert!(caps.get_simulated_profile());
        assert!(!caps.get_direct_gpu_verified_on_device());
        let sel: HostChannelSelection =
            watch.select_render_channel(Some(HostRenderChannel::GpuDirect));
        assert_eq!(sel.get_selected(), HostRenderChannel::SoftwareBuffer);
        assert!(sel.get_single_channel_locked());
        assert!(sel.get_probing_disabled());
    }

    let wear_os: WearablePlatform = WearablePlatform::for_vendor(WearableVendor::WearOs);
    let wear_os_caps: HostChannelCapabilities = wear_os.host_channel_capabilities();
    assert!(wear_os_caps.get_simulated_profile());
    assert!(!wear_os_caps.get_direct_gpu_verified_on_device());

    let wechat: MiniAppPlatform = MiniAppPlatform::for_vendor(MiniAppVendor::WeChat);
    let wechat_caps: HostChannelCapabilities = wechat.host_channel_capabilities();
    assert!(wechat_caps.is_single_channel());
    assert!(!wechat_caps.can_probe_alternate_channels());
    assert!(wechat_caps.probe_candidates().is_empty());
    assert!(wechat_caps.get_simulated_profile());
    assert!(!wechat_caps.get_direct_gpu_verified_on_device());
    let wechat_sel: HostChannelSelection =
        wechat.select_render_channel(Some(HostRenderChannel::WebGl2));
    assert_eq!(wechat_sel.get_selected(), HostRenderChannel::Canvas2d);
    assert!(wechat_sel.get_single_channel_locked());
    assert!(wechat_sel.get_probing_disabled());

    let quickapp: QuickAppPlatform = QuickAppPlatform::for_vendor(QuickAppVendor::Alliance);
    let quickapp_caps: HostChannelCapabilities = quickapp.host_channel_capabilities();
    assert!(quickapp_caps.is_single_channel());
    assert!(!quickapp_caps.can_probe_alternate_channels());
    assert!(quickapp_caps.probe_candidates().is_empty());
    assert!(quickapp_caps.get_simulated_profile());
    assert!(!quickapp_caps.get_direct_gpu_verified_on_device());

    let forged_sim: HostChannelCapabilities = HostChannelCapabilities::from_host_declaration(
        "mock-host",
        vec![
            HostRenderChannel::GpuDirect,
            HostRenderChannel::SoftwareBuffer,
        ],
        HostRenderChannel::GpuDirect,
        HostVisualEquivalenceGate::default(),
        true,
        true,
    );
    assert!(forged_sim.get_simulated_profile());
    assert!(!forged_sim.get_direct_gpu_verified_on_device());
    assert!(
        !forged_sim
            .select_channel(None)
            .get_direct_gpu_verified_on_device()
    );

    let mut broken_blur_gate: HostVisualEquivalenceGate = HostVisualEquivalenceGate::default();
    broken_blur_gate.set_blur_equivalent(false);
    assert!(!broken_blur_gate.is_visually_equivalent());
    let gated_caps: HostChannelCapabilities = HostChannelCapabilities::from_host_declaration(
        "gated-host",
        vec![
            HostRenderChannel::GpuDirect,
            HostRenderChannel::SoftwareBuffer,
        ],
        HostRenderChannel::GpuDirect,
        broken_blur_gate,
        false,
        true,
    );
    assert!(!gated_caps.can_probe_alternate_channels());
    assert!(gated_caps.probe_candidates().is_empty());
    let gated_sel: HostChannelSelection =
        gated_caps.select_channel(Some(HostRenderChannel::GpuDirect));
    assert_eq!(gated_sel.get_selected(), HostRenderChannel::SoftwareBuffer);
    assert!(!gated_sel.get_visual_equivalence_passed());
    assert!(gated_sel.get_probing_disabled());
}

#[cfg(target_os = "linux")]
#[test]
fn wayland_shm_double_buffer_commit_damage_skip_and_fail_contract() {
    struct MockCommit {
        buffer: usize,
        rects: Vec<(i32, i32, i32, i32)>,
    }

    struct MockWaylandOps {
        next_handle: usize,
        created_buffers: Vec<(i32, i32, i32, u32)>,
        commits: Vec<MockCommit>,
        release_ptrs: Vec<(usize, usize)>,
        fail_next_commit: bool,
        fail_next_dispatch: bool,
        destroyed_count: usize,
    }

    impl WaylandShmCommitOps for MockWaylandOps {
        fn create_pool_and_buffer(
            &mut self,
            desc: WaylandShmBufferDescriptor,
        ) -> Result<(usize, usize), PlatformError> {
            assert!(desc.get_fd() >= 0);
            assert!(desc.get_size() > 0);
            let pool: usize = self.next_handle;
            let buffer: usize = self.next_handle + 1;
            self.next_handle += 2;
            self.created_buffers.push((
                desc.get_width(),
                desc.get_height(),
                desc.get_stride(),
                desc.get_format(),
            ));
            self.release_ptrs
                .push((buffer, desc.get_release_flag_ptr()));
            Ok((pool, buffer))
        }

        fn attach_damage_commit_flush(
            &mut self,
            buffer: usize,
            damage_rects: &[(i32, i32, i32, i32)],
        ) -> Result<(), PlatformError> {
            if self.fail_next_commit {
                self.fail_next_commit = false;
                return Err(PlatformError::SurfaceError(
                    "mock wayland flush failure".to_string(),
                ));
            }
            self.commits.push(MockCommit {
                buffer,
                rects: damage_rects.to_vec(),
            });
            Ok(())
        }

        fn dispatch_pending(&mut self) -> Result<(), PlatformError> {
            if self.fail_next_dispatch {
                self.fail_next_dispatch = false;
                return Err(PlatformError::SurfaceError(
                    "mock wayland display error".to_string(),
                ));
            }
            Ok(())
        }

        fn destroy_pool_and_buffer(&mut self, _pool: usize, _buffer: usize) {
            self.destroyed_count += 1;
        }
    }

    let mut ops: MockWaylandOps = MockWaylandOps {
        next_handle: 100,
        created_buffers: Vec::new(),
        commits: Vec::new(),
        release_ptrs: Vec::new(),
        fail_next_commit: false,
        fail_next_dispatch: false,
        destroyed_count: 0,
    };
    let mut swapchain: WaylandShmSwapchain =
        WaylandShmSwapchain::with_format(WL_SHM_FORMAT_XRGB8888);
    let mut framebuffer: Framebuffer = Framebuffer::allocate(64, 64);
    framebuffer.clear(Color::rgba(0x12, 0x34, 0x56, 0x80));

    let empty_damage: DamageRegion = DamageRegion::default();
    let skip_tel: LinuxPresentTelemetry = swapchain
        .present_framebuffer(&framebuffer, empty_damage, &mut ops)
        .unwrap();
    assert_eq!(
        skip_tel.get_outcome(),
        LinuxPresentOutcome::SkippedUnchanged
    );
    assert!(skip_tel.get_cpu_mirror_active());
    assert_eq!(skip_tel.get_upload_bytes(), 0);
    assert_eq!(skip_tel.get_dirty_rect_count(), 0);
    assert_eq!(skip_tel.get_skipped_unchanged_frames(), 1);
    assert!(ops.commits.is_empty());

    let tel0: LinuxPresentTelemetry = swapchain
        .present_framebuffer(&framebuffer, DamageRegion::full(), &mut ops)
        .unwrap();
    assert_eq!(tel0.get_outcome(), LinuxPresentOutcome::Submitted);
    assert_eq!(tel0.get_mode(), LinuxPresentationMode::WaylandShmSoftware);
    assert!(tel0.get_cpu_mirror_active());
    assert_eq!(tel0.get_committed_buffer_slot(), 0);
    assert_eq!(tel0.get_upload_bytes(), 64 * 64 * 4);
    assert_eq!(tel0.get_dirty_rect_count(), 1);
    assert!(swapchain.is_slot_busy(0));
    assert!(!swapchain.is_slot_busy(1));
    let slot0_bytes: &[u8] = swapchain.slot_bytes(0).unwrap();
    assert_eq!(&slot0_bytes[0..4], &[0x56, 0x34, 0x12, 0xFF]);
    assert_eq!(ops.commits.len(), 1);
    assert!(ops.commits[0].buffer != 0);
    assert_eq!(ops.commits[0].rects, vec![(0, 0, 64, 64)]);

    framebuffer.clear(Color::rgba(0xAA, 0xBB, 0xCC, 0xFF));
    let mut multi_damage: DamageRegion = DamageRegion::default();
    multi_damage.add_rect(Rect::new(0.0, 0.0, 4.0, 4.0));
    multi_damage.add_rect(Rect::new(48.0, 48.0, 4.0, 4.0));
    let tel1: LinuxPresentTelemetry = swapchain
        .present_framebuffer(&framebuffer, multi_damage, &mut ops)
        .unwrap();
    assert_eq!(tel1.get_outcome(), LinuxPresentOutcome::Submitted);
    assert_eq!(tel1.get_committed_buffer_slot(), 1);
    assert_eq!(tel1.get_dirty_rect_count(), 2);
    assert!(swapchain.is_slot_busy(0));
    assert!(swapchain.is_slot_busy(1));
    assert_eq!(ops.commits.len(), 2);
    assert_ne!(ops.commits[0].buffer, ops.commits[1].buffer);
    assert_eq!(ops.commits[1].rects, vec![(0, 0, 4, 4), (48, 48, 4, 4)]);

    let busy_err: Result<LinuxPresentTelemetry, PlatformError> =
        swapchain.present_framebuffer(&framebuffer, DamageRegion::full(), &mut ops);
    assert!(busy_err.is_err());

    swapchain.release_slot(0);
    assert!(!swapchain.is_slot_busy(0));
    ops.fail_next_commit = true;
    let flush_err: Result<LinuxPresentTelemetry, PlatformError> =
        swapchain.present_framebuffer(&framebuffer, DamageRegion::full(), &mut ops);
    assert!(flush_err.is_err());
    assert!(!swapchain.is_slot_busy(0));

    let tel2: LinuxPresentTelemetry = swapchain
        .present_framebuffer(&framebuffer, multi_damage, &mut ops)
        .unwrap();
    assert_eq!(tel2.get_outcome(), LinuxPresentOutcome::Submitted);
    assert_eq!(tel2.get_committed_buffer_slot(), 0);
    assert_eq!(tel2.get_submitted_frames(), 3);

    let mut missing_native: NativeWaylandShmTransport = NativeWaylandShmTransport::new(0, 0, 0, 4);
    let mut swapchain_fail: WaylandShmSwapchain =
        WaylandShmSwapchain::with_format(WL_SHM_FORMAT_ARGB8888);
    let missing_err: Result<LinuxPresentTelemetry, PlatformError> =
        swapchain_fail.present_framebuffer(&framebuffer, DamageRegion::full(), &mut missing_native);
    assert!(missing_err.is_err());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_metal_direct_and_cpu_mirror_telemetry_contract() {
    assert_eq!(
        MacOsPlatform::select_presentation_path(RenderMode::Auto, true),
        MacOsPresentationPath::GpuDirect
    );
    assert_eq!(
        MacOsPlatform::select_presentation_path(RenderMode::Hardware, true),
        MacOsPresentationPath::GpuDirect
    );
    assert_eq!(
        MacOsPlatform::select_presentation_path(RenderMode::Software, true),
        MacOsPresentationPath::SoftwareCgImage
    );
    assert_eq!(
        MacOsPlatform::select_presentation_path(RenderMode::Auto, false),
        MacOsPresentationPath::SoftwareCgImage
    );
    let driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    assert_eq!(driver.backend(), GraphicsBackend::Metal);
    if driver.get_adapter().get_hardware_verified() {
        assert_ne!(driver.get_device_handle(), 0);
        assert_ne!(driver.get_pipeline_handle(), 0);
    } else {
        assert_eq!(driver.get_adapter().get_device_name(), GPU_DEVICE_FALLBACK);
        assert_eq!(driver.get_device_handle(), 0);
        assert_eq!(driver.get_pipeline_handle(), 0);
    }
    let plat: MacOsPlatform = MacOsPlatform::default();
    assert!(plat.cpu_mirror_active(WindowId::new(999)));
    assert!(plat.last_present_telemetry(WindowId::new(999)).is_none());
}

#[cfg(target_os = "windows")]
#[test]
fn windows_dxgi_direct_and_cpu_mirror_telemetry_contract() {
    assert_eq!(
        WindowsPlatform::select_presentation_path(RenderMode::Auto, true),
        WindowsPresentationPath::GpuDirect
    );
    assert_eq!(
        WindowsPlatform::select_presentation_path(RenderMode::Software, true),
        WindowsPresentationPath::SoftwareGdi
    );
    assert_eq!(
        WindowsPlatform::select_presentation_path(RenderMode::Auto, false),
        WindowsPresentationPath::SoftwareGdi
    );
    let plat: WindowsPlatform = WindowsPlatform::default();
    assert!(plat.cpu_mirror_active(WindowId::new(999)));
    assert!(plat.last_present_telemetry(WindowId::new(999)).is_none());
}

#[test]
fn headless_platform_present_mode_defaults_to_immediate_and_switches_cleanly() {
    let mut headless: HeadlessPlatform = HeadlessPlatform::default();
    assert_eq!(headless.present_mode(), PresentMode::Immediate);
    headless.set_present_mode(PresentMode::Mailbox);
    assert_eq!(headless.present_mode(), PresentMode::Mailbox);
    headless.set_present_mode(PresentMode::VSync);
    assert_eq!(headless.present_mode(), PresentMode::VSync);
}

#[cfg(target_os = "linux")]
#[test]
fn wayland_triple_buffered_shm_swapchain_sustains_uncapped_burst() {
    let mut swapchain: WaylandShmSwapchain =
        WaylandShmSwapchain::with_ring_slots(WL_SHM_FORMAT_XRGB8888, 3);
    let mut fb: Framebuffer = Framebuffer::allocate(16, 16);
    fb.clear(Color::rgba(32, 64, 96, 255));
    struct BurstShmOps {
        next_id: usize,
        commits: usize,
    }
    impl WaylandShmCommitOps for BurstShmOps {
        fn create_pool_and_buffer(
            &mut self,
            _desc: WaylandShmBufferDescriptor,
        ) -> Result<(usize, usize), PlatformError> {
            self.next_id += 1;
            Ok((self.next_id, self.next_id + 1000))
        }
        fn attach_damage_commit_flush(
            &mut self,
            _buffer: usize,
            _damage_rects: &[(i32, i32, i32, i32)],
        ) -> Result<(), PlatformError> {
            self.commits += 1;
            Ok(())
        }
        fn dispatch_pending(&mut self) -> Result<(), PlatformError> {
            Ok(())
        }
        fn destroy_pool_and_buffer(&mut self, _pool: usize, _buffer: usize) {}
    }
    let mut ops: BurstShmOps = BurstShmOps {
        next_id: 0,
        commits: 0,
    };
    for expected_slot in 0..3u8 {
        let tel: LinuxPresentTelemetry = swapchain
            .present_framebuffer(&fb, DamageRegion::full(), &mut ops)
            .unwrap();
        assert_eq!(tel.get_outcome(), LinuxPresentOutcome::Submitted);
        assert_eq!(tel.get_committed_buffer_slot(), expected_slot);
    }
    assert_eq!(ops.commits, 3);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_uncapped_present_mode_defaults_to_non_blocking_display_sync_off() {
    let mut plat: MacOsPlatform = MacOsPlatform::default();
    assert_eq!(plat.present_mode(), PresentMode::Immediate);
    assert!(!metal_preferred_display_sync_enabled_for_mode(
        PresentMode::Immediate
    ));
    assert!(!metal_preferred_display_sync_enabled_for_mode(
        PresentMode::Mailbox
    ));
    assert!(metal_preferred_display_sync_enabled_for_mode(
        PresentMode::VSync
    ));
    plat.set_present_mode(PresentMode::VSync);
    assert_eq!(plat.present_mode(), PresentMode::VSync);
}

#[test]
fn native_live_resize_trampoline_and_terminal_timeout_contracts() {
    assert!(!notify_native_live_resize(NativeLiveResizeAction::Begin {
        native_window: 0x1234,
    }));
    let mut term: TerminalPlatform = TerminalPlatform::with_mode(TerminalHostMode::StaticCli);
    let polled: Vec<WindowEvent> = term.wait_for_events_timeout(1);
    assert!(polled.is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_metal_live_resize_transaction_flag_defaults_false_and_toggles() {
    let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    assert!(!driver.get_present_with_transaction());
    driver.set_present_with_transaction(true);
    assert!(driver.get_present_with_transaction());
    driver.set_present_with_transaction(false);
    assert!(!driver.get_present_with_transaction());
}
