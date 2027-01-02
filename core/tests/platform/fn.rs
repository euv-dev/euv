use super::*;

#[cfg(target_os = "macos")]
static MACOS_IME_TEST_SERIAL: Mutex<()> = Mutex::new(());

#[test]
fn cold_start_and_atomic_island_safe_area_never_regresses_to_zero() {
    let cold: SafeAreaInsets = PlatformCapabilities::resolve_mobile_safe_area(
        SafeAreaInsets::default(),
        SafeAreaInsets::default(),
        0.0,
        28.0,
        false,
    );
    assert!((cold.get_top() - 28.0).abs() < 0.01);
    let atomic_island: SafeAreaInsets = PlatformCapabilities::resolve_mobile_safe_area(
        SafeAreaInsets::new(36.0, 0.0, 24.0, 0.0),
        SafeAreaInsets::new(56.0, 0.0, 24.0, 0.0),
        54.0,
        28.0,
        false,
    );
    assert!((atomic_island.get_top() - 56.0).abs() < 0.01);
    assert!((atomic_island.get_bottom() - 24.0).abs() < 0.01);
    let cutout_dominant: SafeAreaInsets = PlatformCapabilities::resolve_mobile_safe_area(
        SafeAreaInsets::new(0.0, 0.0, 20.0, 0.0),
        SafeAreaInsets::new(32.0, 0.0, 20.0, 0.0),
        62.0,
        28.0,
        false,
    );
    assert!((cutout_dominant.get_top() - 62.0).abs() < 0.01);
    let fs_insets: SafeAreaInsets = PlatformCapabilities::resolve_mobile_safe_area(
        SafeAreaInsets::new(56.0, 0.0, 24.0, 0.0),
        SafeAreaInsets::new(56.0, 0.0, 24.0, 0.0),
        56.0,
        28.0,
        true,
    );
    assert_eq!(fs_insets, SafeAreaInsets::default());
    let px_resolved: SafeAreaInsets = PlatformCapabilities::resolve_safe_area_from_px(
        [0, 0, 72, 0],
        [168, 0, 72, 0],
        162,
        108,
        3.0,
        false,
    );
    assert!((px_resolved.get_top() - 56.0).abs() < 0.01);
    assert!((px_resolved.get_bottom() - 24.0).abs() < 0.01);
    let px_cold_start: SafeAreaInsets = PlatformCapabilities::resolve_safe_area_from_px(
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        0,
        108,
        3.0,
        false,
    );
    assert!((px_cold_start.get_top() - 36.0).abs() < 0.01);
}

#[test]
fn web_safe_area_css_parser_is_strictly_zero_when_absent_and_exact_when_present() {
    assert_eq!(PlatformCapabilities::parse_css_safe_area_px(""), 0.0);
    assert_eq!(PlatformCapabilities::parse_css_safe_area_px("0"), 0.0);
    assert_eq!(PlatformCapabilities::parse_css_safe_area_px("0px"), 0.0);
    assert_eq!(
        PlatformCapabilities::parse_css_safe_area_px("  0.0px  "),
        0.0
    );
    assert_eq!(PlatformCapabilities::parse_css_safe_area_px("-12px"), 0.0);
    assert_eq!(
        PlatformCapabilities::parse_css_safe_area_px("env(safe-area-inset-top, 0px)"),
        0.0
    );
    assert_eq!(
        PlatformCapabilities::parse_css_safe_area_px("var(--euv-safe-top)"),
        0.0
    );
    assert_eq!(
        PlatformCapabilities::parse_css_safe_area_px("calc(0px + 10px)"),
        0.0
    );
    assert_eq!(PlatformCapabilities::parse_css_safe_area_px("NaN"), 0.0);
    assert_eq!(PlatformCapabilities::parse_css_safe_area_px("999px"), 0.0);
    assert!((PlatformCapabilities::parse_css_safe_area_px("47px") - 47.0).abs() < 0.01);
    assert!((PlatformCapabilities::parse_css_safe_area_px("59.5px") - 59.5).abs() < 0.01);
    let zero_browser: SafeAreaInsets =
        PlatformCapabilities::parse_web_safe_area_css("0px", "0px", "0px", "0px");
    assert_eq!(zero_browser, SafeAreaInsets::default());
    assert_eq!(zero_browser.get_top(), 0.0);
    let notched_browser: SafeAreaInsets =
        PlatformCapabilities::parse_web_safe_area_css("59px", "0px", "34px", "0px");
    assert!((notched_browser.get_top() - 59.0).abs() < 0.01);
    assert!((notched_browser.get_bottom() - 34.0).abs() < 0.01);
    assert_eq!(notched_browser.get_left(), 0.0);
    assert_eq!(notched_browser.get_right(), 0.0);
    let android_tab: SafeAreaInsets = PlatformCapabilities::sanitize_web_safe_area_insets(
        SafeAreaInsets::new(36.0, 0.0, 24.0, 0.0),
        false,
        755.0,
        915.0,
        0.0,
    );
    assert_eq!(android_tab, SafeAreaInsets::new(0.0, 0.0, 24.0, 0.0));
    let ios_tab_leaked: SafeAreaInsets = PlatformCapabilities::sanitize_web_safe_area_insets(
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        false,
        793.0,
        852.0,
        0.0,
    );
    assert_eq!(ios_tab_leaked, SafeAreaInsets::new(0.0, 0.0, 34.0, 0.0));
    let pwa_standalone: SafeAreaInsets = PlatformCapabilities::sanitize_web_safe_area_insets(
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        true,
        852.0,
        852.0,
        0.0,
    );
    assert_eq!(pwa_standalone, SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0));
    let full_bleed_tab: SafeAreaInsets = PlatformCapabilities::sanitize_web_safe_area_insets(
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        false,
        852.0,
        852.0,
        0.0,
    );
    assert_eq!(full_bleed_tab, SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0));
    let landscape_tab: SafeAreaInsets = PlatformCapabilities::sanitize_web_safe_area_insets(
        SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
        false,
        340.0,
        393.0,
        0.0,
    );
    assert_eq!(landscape_tab, SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0));
    let offset_canvas: SafeAreaInsets = PlatformCapabilities::sanitize_web_safe_area_insets(
        SafeAreaInsets::new(47.0, 0.0, 0.0, 0.0),
        true,
        844.0,
        844.0,
        47.0,
    );
    assert_eq!(offset_canvas, SafeAreaInsets::default());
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
    let best: DisplayModeInfo =
        PlatformCapabilities::select_highest_refresh_mode(current, &supported);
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
    );
    let _: &mut HeadlessPlatform = plat.set_refresh_rate_hz(144.0);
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
            .width(Length::Number(120.0))
            .height(Length::Number(60.0))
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
        let clicked: Rc<Cell<u32>> = Rc::new(Cell::new(0));
        let clicked_cb: Rc<Cell<u32>> = Rc::clone(&clicked);
        let mut win: WindowConfig = WindowConfig::default();
        win.set_title("Euv Studio".to_string())
            .set_size(390, 844)
            .set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let mut headless: HeadlessPlatform = HeadlessPlatform::emulating(
            PlatformKind::Android,
            3.0,
            SafeAreaInsets::new(48.0, 0.0, 24.0, 0.0),
        );
        let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(120.0);
        let backend: Box<dyn PlatformBackend> = Box::new(headless);
        let mut app: App = App::with_platform(config_spec, backend).unwrap();
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = current_context();
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Number(390.0))
                    .height(Length::Number(844.0)),
            );
            let node_id: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(160.0))
                    .height(Length::Number(48.0))
                    .background(Color::hex(0x4F46E5)),
            );
            ctx.on_click(node_id, move |_: &Event| {
                clicked_cb.set(clicked_cb.get() + 1);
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
    let best: DisplayModeInfo =
        PlatformCapabilities::select_highest_refresh_mode(current, &supported);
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
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(360.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let mut app: App = App::with_platform(config_spec, backend).unwrap();
    assert!((app.display_refresh_rate_hz() - 360.0).abs() < 0.1);
    assert!((app.target_hz() - 360.0).abs() < 0.1);
    let mut scroll_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let node_id: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(320.0))
                .overflow(Overflow::Scroll),
        );
        scroll_id = node_id;
        for idx in 0..40usize {
            let row: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(400.0))
                    .height(Length::Number(48.0))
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
}

#[test]
fn focus_loss_cancels_active_pointers_and_modifier_copy_works() {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let cancelled: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cancelled_cb: Rc<Cell<u32>> = cancelled.clone();
    let text_id_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let text_id_cb: Rc<Cell<NodeId>> = text_id_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(480.0))
                .height(Length::Number(320.0)),
        );
        let node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(80.0)),
        );
        let callback_fn: Rc<Cell<u32>> = cancelled_cb.clone();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(node_id) {
                    let down_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {}));
                    let cancel_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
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
                .width(Length::Number(300.0))
                .height(Length::Number(40.0))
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
fn headless_platform_present_mode_defaults_to_vsync_and_switches_cleanly() {
    let mut headless: HeadlessPlatform = HeadlessPlatform::default();
    assert_eq!(headless.present_mode(), PresentMode::VSync);
    headless.set_present_mode(PresentMode::Mailbox);
    assert_eq!(headless.present_mode(), PresentMode::Mailbox);
    headless.set_present_mode(PresentMode::Immediate);
    assert_eq!(headless.present_mode(), PresentMode::Immediate);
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
fn macos_present_mode_defaults_to_vsync_and_supports_immediate_opt_in() {
    let mut plat: MacOsPlatform = MacOsPlatform::default();
    assert_eq!(plat.present_mode(), PresentMode::VSync);
    assert!(!metal_preferred_display_sync_enabled_for_mode(
        PresentMode::Immediate
    ));
    assert!(!metal_preferred_display_sync_enabled_for_mode(
        PresentMode::Mailbox
    ));
    assert!(metal_preferred_display_sync_enabled_for_mode(
        PresentMode::VSync
    ));
    plat.set_present_mode(PresentMode::Immediate);
    assert_eq!(plat.present_mode(), PresentMode::Immediate);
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

#[test]
fn canonical_glsl_es3_scene_shaders_preserve_unified_pbr_and_ocean_contracts() {
    let shaders: [&str; 7] = [
        GLSL_ES3_SCENE_FULLSCREEN_VERT,
        GLSL_ES3_SCENE_OCEAN_FRAG,
        GLSL_ES3_SCENE_BOAT_VERT,
        GLSL_ES3_SCENE_BOAT_FRAG,
        GLSL_ES3_SCENE_3D_SKY_FRAG,
        GLSL_ES3_SCENE_3D_MESH_VERT,
        GLSL_ES3_SCENE_3D_MESH_FRAG,
    ];
    for shader in shaders.iter() {
        assert!(shader.starts_with("#version 300 es"));
    }
    assert!(GLSL_ES3_SCENE_OCEAN_FRAG.contains("EUV_OCEAN_WAVES"));
    assert!(GLSL_ES3_SCENE_3D_MESH_FRAG.contains("max(length(to_cam), 0.0001)"));
    assert!(GLSL_ES3_SCENE_3D_MESH_FRAG.contains("float clearcoat"));
    assert!(GLSL_ES3_SCENE_3D_MESH_FRAG.contains("contact_ao"));
}

#[test]
fn coalesce_window_events_merges_bursts_and_preserves_discrete_order() {
    let w1: WindowId = WindowId::new(1);
    let w2: WindowId = WindowId::new(2);
    let move_a: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(10.0, 20.0),
        PointerButton::default(),
        0.0,
        Modifiers::default(),
    );
    let move_b: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(40.0, 55.0),
        PointerButton::default(),
        0.0,
        Modifiers::default(),
    );
    let move_other_ptr: PointerEvent = PointerEvent::new(
        2,
        PointerDevice::Touch,
        Point::new(70.0, 80.0),
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    let down_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(40.0, 55.0),
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    let mut events: Vec<WindowEvent> = vec![
        WindowEvent::PointerMove(w1, move_a),
        WindowEvent::PointerMove(w1, move_b),
        WindowEvent::PointerMove(w1, move_other_ptr),
        WindowEvent::PointerDown(w1, down_ev),
        WindowEvent::Scroll(w1, Point::new(0.0, 12.5)),
        WindowEvent::Scroll(w1, Point::new(-2.5, 7.5)),
        WindowEvent::Scroll(w2, Point::new(1.0, 1.0)),
        WindowEvent::Resized(w1, 800, 600, 2.0),
        WindowEvent::Resized(w1, 1024, 768, 2.0),
        WindowEvent::RedrawRequested(w1),
        WindowEvent::RedrawRequested(w1),
    ];
    coalesce_window_events(&mut events);
    assert_eq!(events.len(), 7);
    assert_eq!(events[0], WindowEvent::PointerMove(w1, move_b));
    assert_eq!(events[1], WindowEvent::PointerMove(w1, move_other_ptr));
    assert_eq!(events[2], WindowEvent::PointerDown(w1, down_ev));
    assert_eq!(events[3], WindowEvent::Scroll(w1, Point::new(-2.5, 20.0)));
    assert_eq!(events[4], WindowEvent::Scroll(w2, Point::new(1.0, 1.0)));
    assert_eq!(events[5], WindowEvent::Resized(w1, 1024, 768, 2.0));
    assert_eq!(events[6], WindowEvent::RedrawRequested(w1));
    let mut queue: Vec<WindowEvent> = Vec::with_capacity(16);
    let empty_drained: Vec<WindowEvent> = drain_events_preserving_capacity(&mut queue);
    assert!(empty_drained.is_empty());
    assert!(queue.capacity() >= 16);
    queue.push(WindowEvent::RedrawRequested(w1));
    queue.push(WindowEvent::RedrawRequested(w1));
    let drained: Vec<WindowEvent> = drain_events_preserving_capacity(&mut queue);
    assert_eq!(drained, vec![WindowEvent::RedrawRequested(w1)]);
    assert!(queue.is_empty());
}

#[test]
fn should_upload_atlas_skips_unchanged_revisions_and_triggers_on_changes() {
    let empty_rects: [PixelDirtyRect; 0] = [];
    let dirty_rects: [PixelDirtyRect; 1] = [PixelDirtyRect::new(0, 0, 16, 16)];
    assert!(!should_upload_atlas(0, 0, 0, 1, 0, 512, &empty_rects));
    assert!(should_upload_atlas(0, 0, 0, 1, 512, 512, &empty_rects));
    assert!(!should_upload_atlas(5, 512, 512, 5, 512, 512, &empty_rects));
    assert!(should_upload_atlas(5, 512, 512, 5, 512, 512, &dirty_rects));
    assert!(should_upload_atlas(5, 512, 512, 6, 512, 512, &empty_rects));
    assert!(should_upload_atlas(5, 512, 512, 5, 1024, 512, &empty_rects));
}

#[test]
fn shared_backend_pixel_scissor_damage_and_pbr_packers_are_exact_and_reusable() {
    assert_eq!(
        compute_clamped_scissor_rect(Rect::default(), 1920, 1080),
        (0, 0, 1920, 1080)
    );
    assert_eq!(
        compute_clamped_scissor_rect(Rect::new(10.2, 20.8, 100.3, 50.1), 1920, 1080),
        (10, 20, 101, 51)
    );
    assert_eq!(
        compute_clamped_scissor_rect(Rect::new(1900.0, 1070.0, 100.0, 50.0), 1920, 1080),
        (1900, 1070, 20, 10)
    );
    let mut fb: Framebuffer = Framebuffer::allocate(4, 4);
    fb.clear(Color::rgba(0x11, 0x22, 0x33, 0x44));
    let mut bgra: Vec<u8> = Vec::with_capacity(64);
    GpuFrameSubmission::pack_rgba_subrect_to_bgra_into(&fb, 1, 1, 2, 2, false, &mut bgra);
    assert_eq!(bgra.len(), 16);
    assert_eq!(&bgra[0..4], &[0x33, 0x22, 0x11, 0x44]);
    let cap_after_first: usize = bgra.capacity();
    GpuFrameSubmission::pack_rgba_subrect_to_bgra_into(&fb, 0, 0, 2, 2, true, &mut bgra);
    assert_eq!(bgra.capacity(), cap_after_first);
    assert_eq!(&bgra[0..4], &[0x33, 0x22, 0x11, 0xFF]);
    let mut rects: Vec<(u32, u32, u32, u32)> = Vec::new();
    GpuFrameSubmission::normalize_damage_rects_into(&fb, DamageRegion::full(), &mut rects);
    assert_eq!(rects, vec![(0, 0, 4, 4)]);
    let mut partial: DamageRegion = DamageRegion::default();
    partial.add_rect(Rect::new(1.0, 1.0, 2.0, 2.0));
    GpuFrameSubmission::normalize_damage_rects_into(&fb, partial, &mut rects);
    assert_eq!(rects, vec![(1, 1, 2, 2)]);
    let mut tex_scratch: Vec<f32> = Vec::new();
    let morphs: [[f32; 4]; 2] = [[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]];
    let morph_rows: usize =
        GpuFrameSubmission::pack_pbr_morph_deltas_into(&morphs, &mut tex_scratch);
    assert_eq!(morph_rows, 1);
    assert_eq!(tex_scratch.len(), 256 * 4);
    assert_eq!(
        &tex_scratch[0..8],
        &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
    );
    let mut bone: [f32; 16] = [0.0; 16];
    bone[0] = 1.0;
    bone[5] = 1.0;
    bone[10] = 1.0;
    bone[15] = 1.0;
    let bone_rows: usize =
        GpuFrameSubmission::pack_pbr_bone_matrices_into(&[bone], &mut tex_scratch);
    assert_eq!(bone_rows, 1);
    assert_eq!(tex_scratch.len(), 256 * 4);
    assert_eq!(tex_scratch[0], 1.0);
    assert_eq!(tex_scratch[15], 1.0);
    let mut batch: GpuBatch = GpuBatch::default();
    batch.set_scissor(Rect::new(0.0, 0.0, 100.0, 100.0));
    batch
        .get_mut_primitives()
        .push(GpuPrimitiveInstance::default());
    let mut prim_scratch: Vec<GpuPrimitiveInstance> = Vec::new();
    let mut range_scratch: Vec<(u32, u32, Rect, [f32; 2], bool)> = Vec::new();
    let has_blur: bool = GpuFrameSubmission::flatten_gpu_batches_into(
        &[batch],
        &mut prim_scratch,
        &mut range_scratch,
    );
    assert!(!has_blur);
    assert_eq!(prim_scratch.len(), 1);
    assert_eq!(range_scratch.len(), 1);
    assert_eq!(range_scratch[0].0, 0);
    assert_eq!(range_scratch[0].1, 1);
}

#[test]
fn gpu_ocean_shaders_enforce_slope_aware_horizon_aa_far_early_out_and_ign_dithering() {
    let hlsl_src: &str = include_str!("../../src/platform/windows/const.rs");
    let web_src: &str = include_str!("../../src/platform/web/fn.rs");
    for &(label, src, deriv_tok) in [
        ("glsl_es3", GLSL_ES3_SCENE_OCEAN_FRAG, "dFdx(ray.y)"),
        ("windows_hlsl", hlsl_src, "ddx(ray.y)"),
    ]
    .iter()
    {
        assert!(
            src.contains(deriv_tok),
            "{label} ocean shader must compute roll-aware screen-space derivative {deriv_tok}"
        );
        assert!(
            src.contains("far_aa") && src.contains("near_aa") && src.contains("waterline_fade"),
            "{label} ocean shader must apply 2D slope-aware coastal AA and waterline fade on both far and near islands"
        );
        assert!(
            src.contains("euv_horizon_sky_col")
                && src.contains("smoothstep(d_ry * 1.0, d_ry * 2.65, neg_ry_true)")
                && src.contains("if (atm_w >= 0.995)")
                && !src.contains("neg_ry_true <= d_ry * 1.10"),
            "{label} ocean shader must use C1-continuous horizon AA and early-out only at atm_w >= 0.995 without luminance pop"
        );
        assert!(
            src.contains("refl_cloud_w")
                && src.contains("cs_fade")
                && src.contains("cap_curv")
                && src.contains("0.0028 + eff_nvar * 0.88")
                && src.contains("neg_ry_true < 0.098"),
            "{label} ocean shader must smoothly fade cloud reflections/shadows, damp capillary GGX fireflies, and cull far reflections"
        );
        assert!(
            src.contains("cap_span") && src.contains("52.9829189"),
            "{label} ocean shader must use directional capillary span and IGN dithering"
        );
        assert!(
            src.contains("smoothstep(22.0, 44.0, dist)")
                && src.contains("smoothstep(48.0, 68.0, dist)"),
            "{label} ocean shader must smoothly ramp coastal reflections and shoal tint without distance pops"
        );
        assert!(
            !src.contains("sign(ky)") && !src.contains("sdot > 0.988"),
            "{label} ocean shader must never reintroduce discontinuous sign(ky) or hard sun cutoff"
        );
    }
    for &(label, src) in [
        ("glsl_mesh3d", GLSL_ES3_SCENE_3D_MESH_FRAG),
        ("windows_hlsl", hlsl_src),
    ]
    .iter()
    {
        assert!(
            src.contains("1.26, 0.88, 0.44")
                && src.contains("0.012, 0.014, 0.018")
                && src.contains("1.28, 0.88, 0.42")
                && src.contains("0.068, 0.165, 0.056")
                && src.contains("1.0 / (1.0 + fw_xz * 0.42)"),
            "{label} 3D racing shader must enforce Tokyo C1 wet road texture, warm window glow, sunlit foliage, and lively ocean ripples"
        );
    }
    assert!(
        web_src.contains("ocean_res.boat_vbo_cap = byte_len.max(1024).next_power_of_two();\n                            gl.buffer_data_with_i32("),
        "WebGL2 boat VBO must reallocate only inside the capacity growth guard"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn macos_ime_hover_event_translation_and_lifecycle_full_coverage() {
    let _ime_test_guard: MutexGuard<'_, ()> = MACOS_IME_TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison: PoisonError<MutexGuard<'_, ()>>| poison.into_inner());
    unsafe extern "C" {
        fn objc_msgSend();
    }
    static MOCK_WIN_NUM: AtomicUsize = AtomicUsize::new(0);
    static MOCK_WIN_VISIBLE: AtomicBool = AtomicBool::new(true);
    static MOCK_WIN_MINI: AtomicBool = AtomicBool::new(false);
    static MOCK_WIN_KEY: AtomicBool = AtomicBool::new(true);
    static MOCK_WIN_SCALE_BITS: AtomicU32 = AtomicU32::new(2.0f32.to_bits());
    static MOCK_WIN_SCREEN_X_BITS: AtomicU64 = AtomicU64::new(100.0f64.to_bits());
    static MOCK_WIN_SCREEN_Y_BITS: AtomicU64 = AtomicU64::new(100.0f64.to_bits());
    static MOCK_VIEW_W_BITS: AtomicU64 = AtomicU64::new(800.0f64.to_bits());
    static MOCK_VIEW_H_BITS: AtomicU64 = AtomicU64::new(600.0f64.to_bits());
    static MOCK_VIEW_CTX_PTR: AtomicUsize = AtomicUsize::new(0);
    static MOCK_VIEW_CONSUME_IME: AtomicBool = AtomicBool::new(false);
    static MOCK_EV_TYPE: AtomicUsize = AtomicUsize::new(0);
    static MOCK_EV_WIN_PTR: AtomicUsize = AtomicUsize::new(0);
    static MOCK_EV_MODS: AtomicUsize = AtomicUsize::new(0);
    static MOCK_EV_LOC_X_BITS: AtomicU64 = AtomicU64::new(100.0f64.to_bits());
    static MOCK_EV_LOC_Y_BITS: AtomicU64 = AtomicU64::new(100.0f64.to_bits());
    static MOCK_EV_KEY_CODE: AtomicU32 = AtomicU32::new(0);
    static MOCK_EV_CHARS_PTR: AtomicUsize = AtomicUsize::new(0);
    static MOCK_EV_UNMOD_PTR: AtomicUsize = AtomicUsize::new(0);
    static MOCK_EV_SCROLL_X_BITS: AtomicU64 = AtomicU64::new(0);
    static MOCK_EV_SCROLL_Y_BITS: AtomicU64 = AtomicU64::new(0);
    static MOCK_EV_PRECISE: AtomicBool = AtomicBool::new(true);
    static MOCK_CTX_HANDLED: AtomicUsize = AtomicUsize::new(0);
    static MOCK_APP_SENT: AtomicUsize = AtomicUsize::new(0);
    static TEST_NS_STR_CACHE: OnceLock<usize> = OnceLock::new();
    unsafe extern "C" fn mock_win_number(_s: *mut c_void, _c: *mut c_void) -> isize {
        MOCK_WIN_NUM.load(Ordering::Acquire) as isize
    }
    unsafe extern "C" fn mock_win_is_mini(_s: *mut c_void, _c: *mut c_void) -> i8 {
        i8::from(MOCK_WIN_MINI.load(Ordering::Acquire))
    }
    unsafe extern "C" fn mock_win_is_visible(_s: *mut c_void, _c: *mut c_void) -> i8 {
        i8::from(MOCK_WIN_VISIBLE.load(Ordering::Acquire))
    }
    unsafe extern "C" fn mock_win_is_key(_s: *mut c_void, _c: *mut c_void) -> i8 {
        i8::from(MOCK_WIN_KEY.load(Ordering::Acquire))
    }
    unsafe extern "C" fn mock_win_scale(_s: *mut c_void, _c: *mut c_void) -> f64 {
        f64::from(f32::from_bits(MOCK_WIN_SCALE_BITS.load(Ordering::Acquire)))
    }
    unsafe extern "C" fn mock_win_screen(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn mock_win_to_screen(
        _s: *mut c_void,
        _c: *mut c_void,
        _pt: CgPoint,
    ) -> CgPoint {
        CgPoint {
            x: f64::from_bits(MOCK_WIN_SCREEN_X_BITS.load(Ordering::Acquire)),
            y: f64::from_bits(MOCK_WIN_SCREEN_Y_BITS.load(Ordering::Acquire)),
        }
    }
    unsafe extern "C" fn mock_win_from_screen(
        _s: *mut c_void,
        _c: *mut c_void,
        pt: CgPoint,
    ) -> CgPoint {
        pt
    }
    unsafe extern "C" fn mock_win_rect_to_screen(
        _s: *mut c_void,
        _c: *mut c_void,
        rect: CgRect,
    ) -> CgRect {
        CgRect {
            origin: CgPoint {
                x: rect.origin.x + 40.0,
                y: rect.origin.y + 50.0,
            },
            size: rect.size,
        }
    }
    unsafe extern "C" fn mock_win_frame(_s: *mut c_void, _c: *mut c_void) -> CgRect {
        CgRect {
            origin: CgPoint { x: 40.0, y: 50.0 },
            size: CgSize {
                width: 800.0,
                height: 600.0,
            },
        }
    }
    unsafe extern "C" fn mock_win_make_first(
        _s: *mut c_void,
        _c: *mut c_void,
        _r: *mut c_void,
    ) -> i8 {
        1
    }
    unsafe extern "C" fn mock_win_style_mask(_s: *mut c_void, _c: *mut c_void) -> usize {
        15
    }
    unsafe extern "C" fn mock_win_void_usize(_s: *mut c_void, _c: *mut c_void, _v: usize) {}
    unsafe extern "C" fn mock_win_void_bool(_s: *mut c_void, _c: *mut c_void, _v: i8) {}
    unsafe extern "C" fn mock_win_void_ptr(
        _s: *mut c_void,
        _c: *mut c_void,
        _v: *mut c_void,
    ) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn mock_win_void_rect_bool(
        _s: *mut c_void,
        _c: *mut c_void,
        _r: CgRect,
        _d: i8,
    ) {
    }
    unsafe extern "C" fn mock_view_bounds(_s: *mut c_void, _c: *mut c_void) -> CgRect {
        CgRect {
            origin: CgPoint { x: 0.0, y: 0.0 },
            size: CgSize {
                width: f64::from_bits(MOCK_VIEW_W_BITS.load(Ordering::Acquire)),
                height: f64::from_bits(MOCK_VIEW_H_BITS.load(Ordering::Acquire)),
            },
        }
    }
    unsafe extern "C" fn mock_view_convert(
        _s: *mut c_void,
        _c: *mut c_void,
        pt: CgPoint,
        _from: *mut c_void,
    ) -> CgPoint {
        pt
    }
    unsafe extern "C" fn mock_view_convert_rect(
        _s: *mut c_void,
        _c: *mut c_void,
        rect: CgRect,
        _to: *mut c_void,
    ) -> CgRect {
        rect
    }
    unsafe extern "C" fn mock_view_input_ctx(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        MOCK_VIEW_CTX_PTR.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn mock_view_interpret(
        _s: *mut c_void,
        _c: *mut c_void,
        _arr: *mut c_void,
    ) -> *mut c_void {
        if MOCK_VIEW_CONSUME_IME.load(Ordering::Acquire) {
            let ime_cls: *mut c_void = macos_ime_view_class();
            if !ime_cls.is_null() {
                let raw: *mut c_void = objc_send_ptr0(ime_cls, objc_sel("alloc\0"));
                let ime_v: *mut c_void = objc_send_ptr0(raw, objc_sel("init\0"));
                let txt: *mut c_void = macos_ns_string("汉");
                unsafe {
                    let ins: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, NsRange) =
                        transmute(objc_msgSend as *const ());
                    ins(
                        ime_v,
                        objc_sel("insertText:replacementRange:\0"),
                        txt,
                        NsRange {
                            location: 0,
                            length: 0,
                        },
                    );
                }
                let _: *mut c_void = objc_send_ptr0(ime_v, objc_sel("release\0"));
            }
        }
        null_mut()
    }
    unsafe extern "C" fn mock_ctx_handle(_s: *mut c_void, _c: *mut c_void, _ev: *mut c_void) -> i8 {
        MOCK_CTX_HANDLED.fetch_add(1, Ordering::Relaxed);
        1
    }
    unsafe extern "C" fn mock_ctx_noop(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        MOCK_CTX_HANDLED.fetch_add(1, Ordering::Relaxed);
        null_mut()
    }
    unsafe extern "C" fn mock_app_send(
        _s: *mut c_void,
        _c: *mut c_void,
        _ev: *mut c_void,
    ) -> *mut c_void {
        MOCK_APP_SENT.fetch_add(1, Ordering::Relaxed);
        null_mut()
    }
    unsafe extern "C" fn mock_ev_type(_s: *mut c_void, _c: *mut c_void) -> usize {
        MOCK_EV_TYPE.load(Ordering::Acquire)
    }
    unsafe extern "C" fn mock_ev_win(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        MOCK_EV_WIN_PTR.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn mock_ev_mods(_s: *mut c_void, _c: *mut c_void) -> usize {
        MOCK_EV_MODS.load(Ordering::Acquire)
    }
    unsafe extern "C" fn mock_ev_loc(_s: *mut c_void, _c: *mut c_void) -> CgPoint {
        CgPoint {
            x: f64::from_bits(MOCK_EV_LOC_X_BITS.load(Ordering::Acquire)),
            y: f64::from_bits(MOCK_EV_LOC_Y_BITS.load(Ordering::Acquire)),
        }
    }
    unsafe extern "C" fn mock_ev_keycode(_s: *mut c_void, _c: *mut c_void) -> u16 {
        MOCK_EV_KEY_CODE.load(Ordering::Acquire) as u16
    }
    unsafe extern "C" fn mock_ev_chars(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        MOCK_EV_CHARS_PTR.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn mock_ev_unmod(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        MOCK_EV_UNMOD_PTR.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn mock_ev_sx(_s: *mut c_void, _c: *mut c_void) -> f64 {
        f64::from_bits(MOCK_EV_SCROLL_X_BITS.load(Ordering::Acquire))
    }
    unsafe extern "C" fn mock_ev_sy(_s: *mut c_void, _c: *mut c_void) -> f64 {
        f64::from_bits(MOCK_EV_SCROLL_Y_BITS.load(Ordering::Acquire))
    }
    unsafe extern "C" fn mock_ev_precise(_s: *mut c_void, _c: *mut c_void) -> i8 {
        i8::from(MOCK_EV_PRECISE.load(Ordering::Acquire))
    }
    assert!(!macos_point_inside_content_bounds(
        f32::NAN,
        10.0,
        800.0,
        600.0
    ));
    assert!(!macos_point_inside_content_bounds(
        10.0,
        f32::INFINITY,
        800.0,
        600.0
    ));
    assert!(!macos_point_inside_content_bounds(10.0, 10.0, 0.0, 600.0));
    assert!(!macos_point_inside_content_bounds(10.0, 10.0, 800.0, -1.0));
    assert!(!macos_point_inside_content_bounds(-0.1, 10.0, 800.0, 600.0));
    assert!(!macos_point_inside_content_bounds(
        800.0, 10.0, 800.0, 600.0
    ));
    assert!(macos_point_inside_content_bounds(0.0, 0.0, 800.0, 600.0));
    assert!(macos_point_inside_content_bounds(
        799.5, 599.5, 800.0, 600.0
    ));
    assert!(!macos_window_number_is_unoccluded(0, 0));
    assert!(!macos_window_number_is_unoccluded(-5, -5));
    assert!(!macos_window_number_is_unoccluded(10, 11));
    assert!(macos_window_number_is_unoccluded(42, 42));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        0,
        100,
        42,
        42,
        Point::new(10.0, 10.0),
        Size::new(800.0, 600.0),
    ));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        99,
        100,
        42,
        42,
        Point::new(10.0, 10.0),
        Size::new(800.0, 600.0),
    ));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        100,
        100,
        42,
        43,
        Point::new(10.0, 10.0),
        Size::new(800.0, 600.0),
    ));
    assert!(!MacOsPlatform::pointer_event_targets_unoccluded_window(
        100,
        100,
        42,
        42,
        Point::new(900.0, 10.0),
        Size::new(800.0, 600.0),
    ));
    assert!(MacOsPlatform::pointer_event_targets_unoccluded_window(
        100,
        100,
        42,
        42,
        Point::new(10.0, 10.0),
        Size::new(800.0, 600.0),
    ));
    assert_eq!(
        objc_send_point0(null_mut(), objc_sel("mouseLocation\0")).x,
        0.0
    );
    assert_eq!(
        objc_send_point_point1(
            null_mut(),
            objc_sel("convertPointToScreen:\0"),
            CgPoint::default()
        )
        .x,
        0.0
    );
    assert_eq!(
        objc_send_point_from_view(
            null_mut(),
            objc_sel("convertPoint:fromView:\0"),
            CgPoint { x: 7.0, y: 9.0 },
            null_mut(),
        )
        .x,
        7.0
    );
    assert_eq!(
        objc_send_window_number_at_point(
            null_mut(),
            objc_sel("windowNumberAtPoint:belowWindowWithWindowNumber:\0"),
            CgPoint::default(),
            0,
        ),
        0
    );
    objc_send_void_ptr1(null_mut(), objc_sel("addTrackingArea:\0"), null_mut());
    assert!(!objc_send_bool1(
        null_mut(),
        objc_sel("handleEvent:\0"),
        null_mut()
    ));
    assert!(macos_extract_ns_text(null_mut()).is_empty());
    macos_install_tracking_area(null_mut());
    macos_sync_metal_layer_metrics(0, 100, 100, 2.0);
    assert!(!macos_window_is_unoccluded_at_window_point(
        null_mut(),
        CgPoint::default()
    ));
    assert!(!macos_live_cursor_inside_unoccluded_window(
        null_mut(),
        null_mut(),
        800.0,
        600.0,
    ));
    macos_with_autorelease_pool(|| {
        let s1: *mut c_void = macos_cached_ns_string(&TEST_NS_STR_CACHE, "euv.cached.key");
        let s2: *mut c_void = macos_cached_ns_string(&TEST_NS_STR_CACHE, "euv.cached.key");
        assert!(!s1.is_null());
        assert_eq!(s1, s2);
        assert_eq!(macos_extract_ns_text(s1), "euv.cached.key");
        let attr_cls: *mut c_void = objc_class("NSAttributedString\0");
        if !attr_cls.is_null() {
            let alloc_a: *mut c_void = objc_send_ptr0(attr_cls, objc_sel("alloc\0"));
            let attr_s: *mut c_void = objc_send_ptr1(
                alloc_a,
                objc_sel("initWithString:\0"),
                macos_ns_string("attr-ok"),
            );
            assert_eq!(macos_extract_ns_text(attr_s), "attr-ok");
            let _: *mut c_void = objc_send_ptr0(attr_s, objc_sel("release\0"));
        }
        let cs: usize = macos_create_device_rgb_space();
        assert_ne!(cs, 0);
        let layer_cls: *mut c_void = objc_class("CAMetalLayer\0");
        let metal_layer: *mut c_void = objc_send_ptr0(layer_cls, objc_sel("layer\0"));
        assert!(!metal_layer.is_null());
        macos_sync_metal_layer_metrics(metal_layer as usize, 640, 480, 2.0);
        let super_obj: *mut c_void = objc_class("NSObject\0");
        let win_cls: *mut c_void = if !objc_class("EuvCovMockWin\0").is_null() {
            objc_class("EuvCovMockWin\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvCovMockWin".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("windowNumber\0"),
                    mock_win_number as *const c_void,
                    c"q@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("isMiniaturized\0"),
                    mock_win_is_mini as *const c_void,
                    c"c@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("isVisible\0"),
                    mock_win_is_visible as *const c_void,
                    c"c@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("isKeyWindow\0"),
                    mock_win_is_key as *const c_void,
                    c"c@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("backingScaleFactor\0"),
                    mock_win_scale as *const c_void,
                    c"d@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("screen\0"),
                    mock_win_screen as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("convertPointToScreen:\0"),
                    mock_win_to_screen as *const c_void,
                    c"{CGPoint=dd}@:{CGPoint=dd}".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("convertPointFromScreen:\0"),
                    mock_win_from_screen as *const c_void,
                    c"{CGPoint=dd}@:{CGPoint=dd}".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("frame\0"),
                    mock_win_frame as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("makeFirstResponder:\0"),
                    mock_win_make_first as *const c_void,
                    c"c@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("styleMask\0"),
                    mock_win_style_mask as *const c_void,
                    c"Q@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setStyleMask:\0"),
                    mock_win_void_usize as *const c_void,
                    c"v@:Q".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setTitlebarAppearsTransparent:\0"),
                    mock_win_void_bool as *const c_void,
                    c"v@:c".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setTitleVisibility:\0"),
                    mock_win_void_usize as *const c_void,
                    c"v@:q".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setTitle:\0"),
                    mock_win_void_ptr as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("toggleFullScreen:\0"),
                    mock_win_void_ptr as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setFrame:display:\0"),
                    mock_win_void_rect_bool as *const c_void,
                    c"v@:{CGRect={CGPoint=dd}{CGSize=dd}}c".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("convertRectToScreen:\0"),
                    mock_win_rect_to_screen as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:{CGRect={CGPoint=dd}{CGSize=dd}}".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setBackgroundColor:\0"),
                    mock_win_void_ptr as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setOpaque:\0"),
                    mock_win_void_bool as *const c_void,
                    c"v@:c".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("contentView\0"),
                    mock_win_screen as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("zoom:\0"),
                    mock_win_void_ptr as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("makeKeyAndOrderFront:\0"),
                    mock_win_void_ptr as *const c_void,
                    c"v@:@".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let view_cls: *mut c_void = if !objc_class("EuvCovMockView\0").is_null() {
            objc_class("EuvCovMockView\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvCovMockView".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("bounds\0"),
                    mock_view_bounds as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("convertPoint:fromView:\0"),
                    mock_view_convert as *const c_void,
                    c"{CGPoint=dd}@:{CGPoint=dd}@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("inputContext\0"),
                    mock_view_input_ctx as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("interpretKeyEvents:\0"),
                    mock_view_interpret as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("convertRect:toView:\0"),
                    mock_view_convert_rect as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:{CGRect={CGPoint=dd}{CGSize=dd}}@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("window\0"),
                    mock_win_screen as *const c_void,
                    c"@@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let ctx_cls: *mut c_void = if !objc_class("EuvCovMockInputCtx\0").is_null() {
            objc_class("EuvCovMockInputCtx\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvCovMockInputCtx".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("handleEvent:\0"),
                    mock_ctx_handle as *const c_void,
                    c"c@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("activate\0"),
                    mock_ctx_noop as *const c_void,
                    c"v@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("discardMarkedText\0"),
                    mock_ctx_noop as *const c_void,
                    c"v@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("invalidateCharacterCoordinates\0"),
                    mock_ctx_noop as *const c_void,
                    c"v@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let app_cls: *mut c_void = if !objc_class("EuvCovMockApp\0").is_null() {
            objc_class("EuvCovMockApp\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvCovMockApp".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("sendEvent:\0"),
                    mock_app_send as *const c_void,
                    c"v@:@".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let ev_cls: *mut c_void = if !objc_class("EuvCovMockEvent\0").is_null() {
            objc_class("EuvCovMockEvent\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvCovMockEvent".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("type\0"),
                    mock_ev_type as *const c_void,
                    c"Q@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("window\0"),
                    mock_ev_win as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("modifierFlags\0"),
                    mock_ev_mods as *const c_void,
                    c"Q@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("locationInWindow\0"),
                    mock_ev_loc as *const c_void,
                    c"{CGPoint=dd}@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("keyCode\0"),
                    mock_ev_keycode as *const c_void,
                    c"S@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("characters\0"),
                    mock_ev_chars as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("charactersIgnoringModifiers\0"),
                    mock_ev_unmod as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("scrollingDeltaX\0"),
                    mock_ev_sx as *const c_void,
                    c"d@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("scrollingDeltaY\0"),
                    mock_ev_sy as *const c_void,
                    c"d@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("hasPreciseScrollingDeltas\0"),
                    mock_ev_precise as *const c_void,
                    c"c@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let mock_win: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(win_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_view: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(view_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_ctx: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(ctx_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_app: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(app_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_ev: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(ev_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        MOCK_VIEW_CTX_PTR.store(mock_ctx as usize, Ordering::Release);
        let ime_cls_a: *mut c_void = macos_ime_view_class();
        let ime_cls_b: *mut c_void = macos_ime_view_class();
        assert!(!ime_cls_a.is_null());
        assert_eq!(ime_cls_a, ime_cls_b);
        let ime_alloc: *mut c_void = objc_send_ptr0(ime_cls_a, objc_sel("alloc\0"));
        let ime_view: *mut c_void = unsafe {
            let init_f: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) -> *mut c_void =
                transmute(objc_msgSend as *const ());
            init_f(
                ime_alloc,
                objc_sel("initWithFrame:\0"),
                CgRect {
                    origin: CgPoint { x: 0.0, y: 0.0 },
                    size: CgSize {
                        width: 800.0,
                        height: 600.0,
                    },
                },
            )
        };
        assert!(!ime_view.is_null());
        macos_install_tracking_area(ime_view);
        assert!(objc_send_bool0(
            ime_view,
            objc_sel("acceptsFirstResponder\0")
        ));
        assert!(objc_send_bool0(ime_view, objc_sel("canBecomeKeyView\0")));
        macos_set_ime_state(0, 0, false, Rect::new(12.0, 24.0, 120.0, 22.0));
        assert!(!objc_send_bool0(ime_view, objc_sel("hasMarkedText\0")));
        let empty_mr: NsRange = unsafe {
            let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> NsRange =
                transmute(objc_msgSend as *const ());
            f(ime_view, objc_sel("markedRange\0"))
        };
        assert_eq!(empty_mr.length, 0);
        let sel_r: NsRange = unsafe {
            let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> NsRange =
                transmute(objc_msgSend as *const ());
            f(ime_view, objc_sel("selectedRange\0"))
        };
        assert_eq!(sel_r.location, 0);
        assert!(!objc_send_ptr0(ime_view, objc_sel("validAttributesForMarkedText\0")).is_null());
        let attr_sub: *mut c_void = unsafe {
            let f: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                NsRange,
                *mut NsRange,
            ) -> *mut c_void = transmute(objc_msgSend as *const ());
            f(
                ime_view,
                objc_sel("attributedSubstringForProposedRange:actualRange:\0"),
                sel_r,
                null_mut(),
            )
        };
        assert!(attr_sub.is_null());
        let char_idx: usize = unsafe {
            let f: unsafe extern "C" fn(*mut c_void, *mut c_void, CgPoint) -> usize =
                transmute(objc_msgSend as *const ());
            f(
                ime_view,
                objc_sel("characterIndexForPoint:\0"),
                CgPoint { x: 5.0, y: 5.0 },
            )
        };
        assert_eq!(char_idx, 0);
        let mut actual_r: NsRange = NsRange::default();
        let rect_no_win: CgRect = unsafe {
            let f: unsafe extern "C" fn(*mut c_void, *mut c_void, NsRange, *mut NsRange) -> CgRect =
                transmute(objc_msgSend as *const ());
            f(
                ime_view,
                objc_sel("firstRectForCharacterRange:actualRange:\0"),
                NsRange {
                    location: 1,
                    length: 2,
                },
                &mut actual_r,
            )
        };
        assert_eq!(actual_r.location, 1);
        assert!(rect_no_win.size.width >= 2.0);
        macos_set_ime_state(
            mock_win as usize,
            mock_view as usize,
            true,
            Rect::new(15.0, 30.0, 90.0, 20.0),
        );
        let rect_with_win: CgRect = unsafe {
            let f: unsafe extern "C" fn(*mut c_void, *mut c_void, NsRange, *mut NsRange) -> CgRect =
                transmute(objc_msgSend as *const ());
            f(
                ime_view,
                objc_sel("firstRectForCharacterRange:actualRange:\0"),
                NsRange {
                    location: 0,
                    length: 1,
                },
                null_mut(),
            )
        };
        assert!((rect_with_win.origin.x - 55.0).abs() < 0.01);
        unsafe {
            let ins: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, NsRange) =
                transmute(objc_msgSend as *const ());
            let mark: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                NsRange,
                NsRange,
            ) = transmute(objc_msgSend as *const ());
            let do_cmd: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
                transmute(objc_msgSend as *const ());
            let set_sz: unsafe extern "C" fn(*mut c_void, *mut c_void, CgSize) =
                transmute(objc_msgSend as *const ());
            ins(
                ime_view,
                objc_sel("insertText:replacementRange:\0"),
                macos_ns_string("\x01\u{F700}"),
                sel_r,
            );
            ins(
                ime_view,
                objc_sel("insertText:replacementRange:\0"),
                macos_ns_string("hello"),
                sel_r,
            );
            mark(
                ime_view,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                macos_ns_string("你好"),
                NsRange {
                    location: 0,
                    length: 2,
                },
                sel_r,
            );
            assert!(objc_send_bool0(ime_view, objc_sel("hasMarkedText\0")));
            let mr_fn: unsafe extern "C" fn(*mut c_void, *mut c_void) -> NsRange =
                transmute(objc_msgSend as *const ());
            assert_eq!(mr_fn(ime_view, objc_sel("markedRange\0")).length, 2);
            ins(
                ime_view,
                objc_sel("insertText:replacementRange:\0"),
                macos_ns_string("世界"),
                sel_r,
            );
            mark(
                ime_view,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                macos_ns_string(""),
                sel_r,
                sel_r,
            );
            let _: *mut c_void = objc_send_ptr0(ime_view, objc_sel("unmarkText\0"));
            do_cmd(
                ime_view,
                objc_sel("doCommandBySelector:\0"),
                objc_sel("insertNewline:\0"),
            );
            set_sz(
                ime_view,
                objc_sel("setFrameSize:\0"),
                CgSize {
                    width: 640.0,
                    height: 480.0,
                },
            );
            mark(
                ime_view,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                macos_ns_string("拼"),
                NsRange {
                    location: 0,
                    length: 1,
                },
                sel_r,
            );
        }
        macos_set_ime_state(
            mock_win as usize,
            mock_view as usize,
            false,
            Rect::default(),
        );
        let ns_win_cls: *mut c_void = objc_class("NSWindow\0");
        let probed_pt: CgPoint = CgPoint { x: 100.0, y: 100.0 };
        let top_at_100: isize = objc_send_window_number_at_point(
            ns_win_cls,
            objc_sel("windowNumberAtPoint:belowWindowWithWindowNumber:\0"),
            probed_pt,
            0,
        );
        MOCK_WIN_NUM.store(0, Ordering::Release);
        assert!(!macos_window_is_unoccluded_at_window_point(
            mock_win, probed_pt
        ));
        assert!(!macos_live_cursor_inside_unoccluded_window(
            mock_win, mock_view, 800.0, 600.0
        ));
        let unoccluded_num: isize = if top_at_100 > 0 { top_at_100 } else { 1 };
        MOCK_WIN_NUM.store(unoccluded_num as usize, Ordering::Release);
        let _: bool = macos_window_is_unoccluded_at_window_point(mock_win, probed_pt);
        let _: bool = macos_live_cursor_inside_unoccluded_window(mock_win, mock_view, 800.0, 600.0);
        let mut mac_plat: MacOsPlatform = MacOsPlatform::default();
        let wid: WindowId = WindowId::new(77);
        let mut w_cfg: WindowConfig = WindowConfig::default();
        w_cfg.set_visible(false);
        let w_state: WindowState = WindowState::from_config(wid, &w_cfg, 2.0);
        let mut metal_driver: Option<Arc<RwLock<NativeGpuDriver>>> = None;
        let mut drv: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
        if drv.get_device_handle() != 0 && drv.get_pipeline_handle() != 0 {
            drv.attach_metal_layer(metal_layer as usize);
            metal_driver = Some(Arc::new(RwLock::new(drv)));
        }
        let _: Option<MacOsWindowRecord> = mac_plat.get_mut_windows().insert(
            wid,
            MacOsWindowRecord {
                config: w_cfg,
                state: w_state,
                ns_window: mock_win as usize,
                ns_view: mock_view as usize,
                metal_layer: metal_layer as usize,
                ns_delegate: 0,
                revealed: false,
                pointer_inside: true,
                pointer_locked: false,
                last_screen_ptr: 0,
                saved_windowed_frame: None,
                saved_style_mask: 0,
                presentation_path: MacOsPresentationPath::GpuDirect,
                cpu_mirror_active: false,
                last_telemetry: MacOsPresentTelemetry::default(),
                metal_driver,
                cached_glyph_atlas: (0, 0, 0),
                cached_image_atlas: (0, 0, 0),
            },
        );
        let mut out_ev: Vec<WindowEvent> = Vec::new();
        MOCK_EV_TYPE.store(15, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_WIN_PTR.store(0x1234, Ordering::Release);
        MOCK_EV_TYPE.store(5, Ordering::Release);
        let _: bool =
            macos_translate_single_event(mock_ev, mac_plat.get_mut_windows(), &mut out_ev);
        assert!(out_ev.contains(&WindowEvent::PointerLeave(wid)));
        out_ev.clear();
        MOCK_EV_WIN_PTR.store(mock_win as usize, Ordering::Release);
        MOCK_EV_LOC_X_BITS.store(120.0f64.to_bits(), Ordering::Release);
        MOCK_EV_LOC_Y_BITS.store(120.0f64.to_bits(), Ordering::Release);
        MOCK_EV_MODS.store(0, Ordering::Release);
        unsafe {
            let mark: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                NsRange,
                NsRange,
            ) = transmute(objc_msgSend as *const ());
            mark(
                ime_view,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                macos_ns_string("中"),
                NsRange {
                    location: 0,
                    length: 1,
                },
                sel_r,
            );
        }
        for ev_t in [1usize, 2, 3, 4, 5, 5, 6, 6, 9, 22, 22, 99] {
            MOCK_EV_TYPE.store(ev_t, Ordering::Release);
            MOCK_EV_SCROLL_X_BITS.store(0.0f64.to_bits(), Ordering::Release);
            MOCK_EV_SCROLL_Y_BITS.store((-2.0f64).to_bits(), Ordering::Release);
            MOCK_EV_PRECISE.store(
                ev_t == 22 && out_ev.len().is_multiple_of(2),
                Ordering::Release,
            );
            let _: bool =
                macos_translate_single_event(mock_ev, mac_plat.get_mut_windows(), &mut out_ev);
        }
        MOCK_EV_TYPE.store(22, Ordering::Release);
        MOCK_EV_PRECISE.store(false, Ordering::Release);
        MOCK_EV_MODS.store(1 << 17, Ordering::Release);
        let _: bool =
            macos_translate_single_event(mock_ev, mac_plat.get_mut_windows(), &mut out_ev);
        MOCK_EV_MODS.store(0, Ordering::Release);
        MOCK_EV_LOC_X_BITS.store(9999.0f64.to_bits(), Ordering::Release);
        MOCK_EV_TYPE.store(5, Ordering::Release);
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.set_pointer_inside(true);
        }
        let _: bool =
            macos_translate_single_event(mock_ev, mac_plat.get_mut_windows(), &mut out_ev);
        let a_ns: *mut c_void = macos_ns_string("a");
        let c_ns: *mut c_void = macos_ns_string("c");
        let q_ns: *mut c_void = macos_ns_string("q");
        let sp_ns: *mut c_void = macos_ns_string(" ");
        MOCK_EV_TYPE.store(10, Ordering::Release);
        MOCK_EV_KEY_CODE.store(49, Ordering::Release);
        MOCK_EV_CHARS_PTR.store(sp_ns as usize, Ordering::Release);
        MOCK_EV_UNMOD_PTR.store(sp_ns as usize, Ordering::Release);
        MOCK_EV_MODS.store(1 << 18, Ordering::Release);
        assert!(macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_MODS.store(0, Ordering::Release);
        macos_set_ime_state(mock_win as usize, mock_view as usize, true, Rect::default());
        MOCK_EV_KEY_CODE.store(0, Ordering::Release);
        MOCK_EV_CHARS_PTR.store(a_ns as usize, Ordering::Release);
        MOCK_EV_UNMOD_PTR.store(a_ns as usize, Ordering::Release);
        MOCK_VIEW_CONSUME_IME.store(true, Ordering::Release);
        {
            let mut state: RwLockWriteGuard<'static, MacOsImeState> =
                MACOS_IME_STATE.blocking_write();
            state.pending_events.clear();
            state.consumed_keydown = false;
        }
        let mock_event_ptr: usize = mock_ev as usize;
        let mut contended_keydown_events: Vec<WindowEvent> = Vec::new();
        {
            let windows: &mut HashMap<WindowId, MacOsWindowRecord> = mac_plat.get_mut_windows();
            let ime_guard: RwLockWriteGuard<'static, MacOsImeState> =
                MACOS_IME_STATE.blocking_write();
            let (done_tx, done_rx): (
                mpsc::Sender<Vec<WindowEvent>>,
                mpsc::Receiver<Vec<WindowEvent>>,
            ) = mpsc::channel();
            thread::scope(|scope: &thread::Scope<'_, '_>| {
                let translator: thread::ScopedJoinHandle<'_, ()> = scope.spawn(move || {
                    let mut translated: Vec<WindowEvent> = Vec::new();
                    let _: bool = macos_translate_single_event(
                        mock_event_ptr as *mut c_void,
                        windows,
                        &mut translated,
                    );
                    let _: Result<(), mpsc::SendError<Vec<WindowEvent>>> = done_tx.send(translated);
                });
                let blocked: bool = done_rx.recv_timeout(Duration::from_millis(100)).is_err();
                drop(ime_guard);
                assert!(
                    blocked,
                    "keydown translation must wait for IME state instead of emitting an unconsumed fallback"
                );
                translator
                    .join()
                    .expect("contended keydown translator joined");
                contended_keydown_events = done_rx
                    .recv_timeout(Duration::from_secs(2))
                    .expect("contended keydown events");
            });
        }
        assert!(contended_keydown_events.iter().any(
            |event: &WindowEvent| matches!(event, WindowEvent::Ime(_, ImeEvent::Commit(text)) if text == "汉")
        ));
        assert!(
            !contended_keydown_events
                .iter()
                .any(|event: &WindowEvent| matches!(event, WindowEvent::KeyDown(..)))
        );
        MOCK_VIEW_CONSUME_IME.store(true, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_VIEW_CONSUME_IME.store(true, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        macos_set_ime_state(0, 0, false, Rect::default());
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_KEY_CODE.store(49, Ordering::Release);
        MOCK_EV_CHARS_PTR.store(macos_ns_string("\x01") as usize, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_KEY_CODE.store(8, Ordering::Release);
        MOCK_EV_CHARS_PTR.store(c_ns as usize, Ordering::Release);
        MOCK_EV_UNMOD_PTR.store(c_ns as usize, Ordering::Release);
        MOCK_EV_MODS.store(1 << 20, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_KEY_CODE.store(12, Ordering::Release);
        MOCK_EV_CHARS_PTR.store(q_ns as usize, Ordering::Release);
        MOCK_EV_UNMOD_PTR.store(q_ns as usize, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        assert_eq!(out_ev.last(), Some(&WindowEvent::CloseRequested(wid)));
        let w_ns: *mut c_void = macos_ns_string("w");
        MOCK_EV_KEY_CODE.store(13, Ordering::Release);
        MOCK_EV_CHARS_PTR.store(w_ns as usize, Ordering::Release);
        MOCK_EV_UNMOD_PTR.store(w_ns as usize, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        assert_eq!(out_ev.last(), Some(&WindowEvent::CloseRequested(wid)));
        for extra_mod in [(1 << 20) | (1 << 18), (1 << 20) | (1 << 19), 1 << 18] {
            MOCK_EV_MODS.store(extra_mod, Ordering::Release);
            MOCK_EV_KEY_CODE.store(12, Ordering::Release);
            MOCK_EV_CHARS_PTR.store(q_ns as usize, Ordering::Release);
            MOCK_EV_UNMOD_PTR.store(q_ns as usize, Ordering::Release);
            let _: bool =
                macos_translate_single_event(mock_ev, mac_plat.get_mut_windows(), &mut out_ev);
        }
        MOCK_EV_MODS.store(1 << 20, Ordering::Release);
        let h_ns: *mut c_void = macos_ns_string("h");
        MOCK_EV_KEY_CODE.store(4, Ordering::Release);
        MOCK_EV_CHARS_PTR.store(h_ns as usize, Ordering::Release);
        MOCK_EV_UNMOD_PTR.store(h_ns as usize, Ordering::Release);
        assert!(macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_TYPE.store(11, Ordering::Release);
        MOCK_EV_MODS.store(0, Ordering::Release);
        assert!(!macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_MODS.store(1 << 20, Ordering::Release);
        assert!(macos_translate_single_event(
            mock_ev,
            mac_plat.get_mut_windows(),
            &mut out_ev
        ));
        MOCK_EV_TYPE.store(12, Ordering::Release);
        macos_dispatch_single_event(mock_app, mock_ev, mac_plat.get_mut_windows(), &mut out_ev);
        assert!(MOCK_APP_SENT.load(Ordering::Relaxed) >= 1);
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetIme(
                    WindowId::new(999),
                    true,
                    Rect::default()
                ))
                .is_err()
        );
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetIme(
                    wid,
                    true,
                    Rect::new(4.0, 8.0, 60.0, 18.0)
                ))
                .is_ok()
        );
        MOCK_VIEW_W_BITS.store(900.0f64.to_bits(), Ordering::Release);
        MOCK_VIEW_H_BITS.store(700.0f64.to_bits(), Ordering::Release);
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetFullscreen(
                    wid,
                    FullscreenMode::Borderless
                ))
                .is_ok()
        );
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Windowed))
                .is_ok()
        );
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetPointerLock(WindowId::new(999), true))
                .is_err()
        );
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetPointerLock(wid, true))
                .is_ok()
        );
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetPointerLock(wid, true))
                .is_ok()
        );
        unsafe extern "C" fn mock_ev_delta_x(_this: *mut c_void, _sel: *mut c_void) -> f64 {
            6.5
        }
        unsafe extern "C" fn mock_ev_delta_y(_this: *mut c_void, _sel: *mut c_void) -> f64 {
            -3.25
        }
        let delta_ev_cls: *mut c_void = if !objc_class("EuvCovMockDeltaEvent\0").is_null() {
            objc_class("EuvCovMockDeltaEvent\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(ev_cls, c"EuvCovMockDeltaEvent".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("deltaX\0"),
                    mock_ev_delta_x as *const c_void,
                    c"d@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("deltaY\0"),
                    mock_ev_delta_y as *const c_void,
                    c"d@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let delta_ev: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(delta_ev_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        out_ev.clear();
        MOCK_EV_WIN_PTR.store(mock_win as usize, Ordering::Release);
        MOCK_EV_LOC_X_BITS.store(120.0f64.to_bits(), Ordering::Release);
        MOCK_EV_LOC_Y_BITS.store(120.0f64.to_bits(), Ordering::Release);
        MOCK_EV_MODS.store(0, Ordering::Release);
        MOCK_EV_TYPE.store(5, Ordering::Release);
        let _: bool =
            macos_translate_single_event(delta_ev, mac_plat.get_mut_windows(), &mut out_ev);
        let _: bool =
            macos_translate_single_event(delta_ev, mac_plat.get_mut_windows(), &mut out_ev);
        MOCK_EV_TYPE.store(6, Ordering::Release);
        let _: bool =
            macos_translate_single_event(delta_ev, mac_plat.get_mut_windows(), &mut out_ev);
        MOCK_EV_TYPE.store(9, Ordering::Release);
        let _: bool =
            macos_translate_single_event(delta_ev, mac_plat.get_mut_windows(), &mut out_ev);
        assert!(out_ev.iter().any(|ev: &WindowEvent| matches!(
            ev,
            WindowEvent::PointerMove(_, ptr) if ptr.get_raw_delta().is_some()
        )));
        let _: *mut c_void = objc_send_ptr0(delta_ev, objc_sel("release\0"));
        assert!(
            mac_plat
                .apply_command(WindowCommand::SetPointerLock(wid, false))
                .is_ok()
        );
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.set_pointer_inside(true);
            rec.get_mut_state().set_focused(false);
        }
        MOCK_WIN_MINI.store(true, Ordering::Release);
        let ev_mini: Vec<WindowEvent> = mac_plat.finish_native_events(Vec::new());
        assert!(ev_mini.contains(&WindowEvent::PointerLeave(wid)));
        MOCK_WIN_MINI.store(false, Ordering::Release);
        MOCK_WIN_VISIBLE.store(true, Ordering::Release);
        MOCK_WIN_KEY.store(true, Ordering::Release);
        MOCK_VIEW_W_BITS.store(960.0f64.to_bits(), Ordering::Release);
        MOCK_VIEW_H_BITS.store(720.0f64.to_bits(), Ordering::Release);
        let ev_norm: Vec<WindowEvent> =
            mac_plat.finish_native_events(vec![WindowEvent::RedrawRequested(wid)]);
        assert!(ev_norm.iter().any(
            |ev: &WindowEvent| matches!(ev, WindowEvent::Resized(id, 960, 720, _) if *id == wid)
        ));
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.set_pointer_inside(true);
            rec.set_revealed(true);
            rec.get_mut_config().set_visible(true);
        }
        MOCK_WIN_KEY.store(false, Ordering::Release);
        MOCK_WIN_VISIBLE.store(false, Ordering::Release);
        let ev_close: Vec<WindowEvent> = mac_plat.finish_native_events(Vec::new());
        assert!(ev_close.contains(&WindowEvent::CloseRequested(wid)));
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.get_mut_config().set_visible(false);
        }
        let mut sub: GpuFrameSubmission = GpuFrameSubmission::default();
        sub.set_width(64);
        sub.set_height(64);
        let _: Result<GpuPresentReceipt, PlatformError> = mac_plat.present_gpu_frame(wid, &sub);
        let _: Option<String> = mac_plat.read_clipboard();
        macos_set_ime_state(0, 0, false, Rect::default());
        mac_plat.get_mut_windows().clear();
        let _: *mut c_void = objc_send_ptr0(ime_view, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_win, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_view, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_ctx, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_app, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_ev, objc_sel("release\0"));
    });
}

#[cfg(target_os = "macos")]
#[test]
fn macos_resize_syncs_metal_layer_frame_and_resets_stuck_transaction_without_white_screen() {
    unsafe extern "C" {
        fn objc_msgSend();
        fn class_getMethodImplementation(cls: *mut c_void, name: *mut c_void) -> *const c_void;
    }
    static MOCK_LIVE_RESIZE: AtomicBool = AtomicBool::new(false);
    static MOCK_HOST_WIN: AtomicUsize = AtomicUsize::new(0);
    static MOCK_HOST_LAYER: AtomicUsize = AtomicUsize::new(0);
    static MOCK_LAYER_SCALE_CALLS: AtomicUsize = AtomicUsize::new(0);
    static MOCK_LAYER_SIZE_CALLS: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn mock_resize_win_in_live(_s: *mut c_void, _c: *mut c_void) -> i8 {
        i8::from(MOCK_LIVE_RESIZE.load(Ordering::Acquire))
    }
    unsafe extern "C" fn mock_resize_win_scale(_s: *mut c_void, _c: *mut c_void) -> f64 {
        2.0
    }
    unsafe extern "C" fn mock_resize_win_screen(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn mock_resize_win_no(_s: *mut c_void, _c: *mut c_void) -> i8 {
        0
    }
    unsafe extern "C" fn mock_resize_win_yes(_s: *mut c_void, _c: *mut c_void) -> i8 {
        1
    }
    unsafe extern "C" fn mock_resize_win_num(_s: *mut c_void, _c: *mut c_void) -> isize {
        0
    }
    unsafe extern "C" fn mock_resize_view_win(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        MOCK_HOST_WIN.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn mock_resize_view_layer(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        MOCK_HOST_LAYER.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn mock_layer_set_scale(_s: *mut c_void, _c: *mut c_void, _scale: f64) {
        MOCK_LAYER_SCALE_CALLS.fetch_add(1, Ordering::Relaxed);
    }
    unsafe extern "C" fn mock_layer_set_size(_s: *mut c_void, _c: *mut c_void, _size: CgSize) {
        MOCK_LAYER_SIZE_CALLS.fetch_add(1, Ordering::Relaxed);
    }
    fn record_live_resize(ctx_addr: usize, action: NativeLiveResizeAction) {
        let slot: &mut Option<NativeLiveResizeAction> =
            unsafe { &mut *(ctx_addr as *mut Option<NativeLiveResizeAction>) };
        *slot = Some(action);
    }
    let mac_fn_src: &str = include_str!("../../src/platform/macos/fn.rs");
    assert!(
        mac_fn_src.contains("NS_VIEW_LAYER_CONTENTS_REDRAW_NEVER")
            && !mac_fn_src.contains("NS_VIEW_LAYER_CONTENTS_REDRAW_DURING_VIEW_RESIZE"),
        "macOS CAMetalLayer content view must use NSViewLayerContentsRedrawNever so AppKit never clears Metal backing during resize"
    );
    assert!(
        mac_fn_src.contains("NS_VIEW_WIDTH_HEIGHT_SIZABLE"),
        "macOS EuvImeView must set NSViewWidthSizable | NSViewHeightSizable autoresizing mask"
    );
    macos_with_autorelease_pool(|| {
        let ime_cls: *mut c_void = macos_ime_view_class();
        assert!(!ime_cls.is_null());
        let set_frame_imp: *const c_void =
            unsafe { class_getMethodImplementation(ime_cls, objc_sel("setFrameSize:\0")) };
        assert!(!set_frame_imp.is_null());
        unsafe {
            let imp_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, CgSize) =
                transmute(set_frame_imp);
            imp_fn(
                null_mut(),
                objc_sel("setFrameSize:\0"),
                CgSize {
                    width: 640.0,
                    height: 480.0,
                },
            );
        }
        let super_obj: *mut c_void = objc_class("NSObject\0");
        let win_cls: *mut c_void = if !objc_class("EuvResizeMockWin\0").is_null() {
            objc_class("EuvResizeMockWin\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvResizeMockWin".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("inLiveResize\0"),
                    mock_resize_win_in_live as *const c_void,
                    c"c@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("backingScaleFactor\0"),
                    mock_resize_win_scale as *const c_void,
                    c"d@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("screen\0"),
                    mock_resize_win_screen as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("isMiniaturized\0"),
                    mock_resize_win_no as *const c_void,
                    c"c@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("isVisible\0"),
                    mock_resize_win_yes as *const c_void,
                    c"c@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("isKeyWindow\0"),
                    mock_resize_win_yes as *const c_void,
                    c"c@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("windowNumber\0"),
                    mock_resize_win_num as *const c_void,
                    c"q@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let layer_mock_cls: *mut c_void = if !objc_class("EuvResizeMockLayer\0").is_null() {
            objc_class("EuvResizeMockLayer\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvResizeMockLayer".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setContentsScale:\0"),
                    mock_layer_set_scale as *const c_void,
                    c"v@:d".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setDrawableSize:\0"),
                    mock_layer_set_size as *const c_void,
                    c"v@:{CGSize=dd}".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let mock_view_cls: *mut c_void = if !objc_class("EuvResizeMockHostView\0").is_null() {
            objc_class("EuvResizeMockHostView\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvResizeMockHostView".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("window\0"),
                    mock_resize_view_win as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("layer\0"),
                    mock_resize_view_layer as *const c_void,
                    c"@@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let mock_win: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(win_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_plain_win: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(super_obj, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_no_getter_layer: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(layer_mock_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_host_view: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(mock_view_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let raw_view: *mut c_void = objc_send_ptr0(ime_cls, objc_sel("alloc\0"));
        let view_ptr: *mut c_void = unsafe {
            let init_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) -> *mut c_void =
                transmute(objc_msgSend as *const ());
            init_fn(
                raw_view,
                objc_sel("initWithFrame:\0"),
                CgRect {
                    origin: CgPoint { x: 0.0, y: 0.0 },
                    size: CgSize {
                        width: 640.0,
                        height: 480.0,
                    },
                },
            )
        };
        assert!(!view_ptr.is_null());
        macos_ime_view_sync_after_frame_resize(
            null_mut(),
            CgSize {
                width: 640.0,
                height: 480.0,
            },
        );
        MOCK_HOST_WIN.store(0, Ordering::Release);
        MOCK_HOST_LAYER.store(0, Ordering::Release);
        macos_ime_view_sync_after_frame_resize(
            mock_host_view,
            CgSize {
                width: 0.0,
                height: 480.0,
            },
        );
        macos_ime_view_sync_after_frame_resize(
            mock_host_view,
            CgSize {
                width: 640.0,
                height: 0.0,
            },
        );
        macos_ime_view_sync_after_frame_resize(
            mock_host_view,
            CgSize {
                width: 640.0,
                height: 480.0,
            },
        );
        let prev_scale_calls: usize = MOCK_LAYER_SCALE_CALLS.load(Ordering::Relaxed);
        let prev_size_calls: usize = MOCK_LAYER_SIZE_CALLS.load(Ordering::Relaxed);
        macos_sync_metal_layer_metrics(mock_no_getter_layer as usize, 800, 600, 2.0);
        assert!(MOCK_LAYER_SCALE_CALLS.load(Ordering::Relaxed) > prev_scale_calls);
        assert!(MOCK_LAYER_SIZE_CALLS.load(Ordering::Relaxed) > prev_size_calls);
        let layer_cls: *mut c_void = objc_class("CAMetalLayer\0");
        let metal_layer: *mut c_void = objc_send_ptr0(layer_cls, objc_sel("layer\0"));
        assert!(!metal_layer.is_null());
        let _: *mut c_void = objc_send_ptr1(view_ptr, objc_sel("setLayer:\0"), metal_layer);
        objc_send_void_bool(view_ptr, objc_sel("setWantsLayer:\0"), true);
        macos_sync_metal_layer_metrics(metal_layer as usize, 1280, 960, 2.0);
        macos_sync_metal_layer_metrics(metal_layer as usize, 1280, 960, 2.0);
        macos_sync_metal_layer_metrics(metal_layer as usize, 1280, 720, 2.0);
        MOCK_HOST_LAYER.store(metal_layer as usize, Ordering::Release);
        MOCK_HOST_WIN.store(mock_plain_win as usize, Ordering::Release);
        macos_ime_view_sync_after_frame_resize(
            mock_host_view,
            CgSize {
                width: 800.0,
                height: 600.0,
            },
        );
        MOCK_HOST_WIN.store(mock_win as usize, Ordering::Release);
        MOCK_LIVE_RESIZE.store(false, Ordering::Release);
        macos_ime_view_sync_after_frame_resize(
            mock_host_view,
            CgSize {
                width: 840.0,
                height: 620.0,
            },
        );
        MOCK_LIVE_RESIZE.store(true, Ordering::Release);
        macos_ime_view_sync_after_frame_resize(
            mock_host_view,
            CgSize {
                width: 900.0,
                height: 680.0,
            },
        );
        let mut captured_action: Option<NativeLiveResizeAction> = None;
        {
            let ctx_addr: usize =
                (&mut captured_action as *mut Option<NativeLiveResizeAction>) as usize;
            let _guard: LiveResizeTrampolineGuard =
                install_live_resize_trampoline(record_live_resize, ctx_addr);
            macos_ime_view_sync_after_frame_resize(
                mock_host_view,
                CgSize {
                    width: 960.0,
                    height: 720.0,
                },
            );
        }
        assert_eq!(
            captured_action,
            Some(NativeLiveResizeAction::Resize {
                native_window: mock_win as usize,
                logical_width: 960,
                logical_height: 720,
                physical_width: 1920,
                physical_height: 1440,
                scale_factor: 2.0,
            })
        );
        objc_send_void_size(
            view_ptr,
            objc_sel("setFrameSize:\0"),
            CgSize {
                width: 960.0,
                height: 720.0,
            },
        );
        let layer_frame: Option<CgRect> = macos_objc_rect(metal_layer, objc_sel("frame\0"));
        let lf: CgRect = layer_frame.expect("CAMetalLayer must expose frame after setFrameSize:");
        assert!((lf.size.width - 960.0).abs() < 0.5);
        assert!((lf.size.height - 720.0).abs() < 0.5);
        objc_send_void_bool(metal_layer, objc_sel("setPresentsWithTransaction:\0"), true);
        assert!(objc_send_bool0(
            metal_layer,
            objc_sel("presentsWithTransaction\0")
        ));
        let mut mac_plat: MacOsPlatform = MacOsPlatform::default();
        let wid: WindowId = WindowId::new(77);
        let mut cfg: WindowConfig = WindowConfig::default();
        cfg.set_title("resize-test".to_string());
        cfg.set_width(640);
        cfg.set_height(480);
        cfg.set_visible(false);
        let state: WindowState = WindowState::from_config(wid, &cfg, 2.0);
        mac_plat.get_mut_windows().insert(
            wid,
            MacOsWindowRecord {
                config: cfg,
                state,
                ns_window: mock_win as usize,
                ns_view: view_ptr as usize,
                metal_layer: metal_layer as usize,
                ns_delegate: 0,
                revealed: false,
                pointer_inside: false,
                pointer_locked: false,
                last_screen_ptr: 0,
                saved_windowed_frame: None,
                saved_style_mask: 0,
                presentation_path: MacOsPresentationPath::GpuDirect,
                cpu_mirror_active: false,
                last_telemetry: MacOsPresentTelemetry::default(),
                metal_driver: None,
                cached_glyph_atlas: (0, 0, 0),
                cached_image_atlas: (0, 0, 0),
            },
        );
        let attached: bool = mac_plat.attach_metal_direct_driver(wid);
        let mut ext_tex_handle: usize = 0;
        if attached {
            let drv_tx: bool = mac_plat
                .get_windows()
                .get(&wid)
                .and_then(|rec: &MacOsWindowRecord| rec.metal_driver.as_ref())
                .and_then(|arc: &Arc<RwLock<NativeGpuDriver>>| try_safe_rwlock_read(arc))
                .map(|drv: RwLockReadGuard<'_, NativeGpuDriver>| {
                    ext_tex_handle = drv.get_glyph_rgba8_texture_handle();
                    drv.get_present_with_transaction()
                })
                .unwrap_or(false);
            assert!(drv_tx);
        }
        MOCK_LIVE_RESIZE.store(true, Ordering::Release);
        let events_live: Vec<WindowEvent> = mac_plat.finish_native_events(Vec::new());
        assert!(events_live.iter().any(
            |ev: &WindowEvent| matches!(ev, WindowEvent::Resized(id, 960, 720, _) if *id == wid)
        ));
        assert!(objc_send_bool0(
            metal_layer,
            objc_sel("presentsWithTransaction\0")
        ));
        MOCK_LIVE_RESIZE.store(false, Ordering::Release);
        let events_settled: Vec<WindowEvent> = mac_plat.finish_native_events(Vec::new());
        assert!(
            !events_settled.iter().any(
                |ev: &WindowEvent| matches!(ev, WindowEvent::Resized(id, _, _, _) if *id == wid)
            )
        );
        assert!(
            !objc_send_bool0(metal_layer, objc_sel("presentsWithTransaction\0")),
            "finish_native_events must reset stuck presentsWithTransaction when window is not in live resize"
        );
        if attached {
            let drv_tx_after: bool = mac_plat
                .get_windows()
                .get(&wid)
                .and_then(|rec: &MacOsWindowRecord| rec.metal_driver.as_ref())
                .and_then(|arc: &Arc<RwLock<NativeGpuDriver>>| try_safe_rwlock_read(arc))
                .map(|drv: RwLockReadGuard<'_, NativeGpuDriver>| drv.get_present_with_transaction())
                .unwrap_or(true);
            assert!(!drv_tx_after);
        }
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.get_mut_state().set_physical_width(1918);
        }
        let events_pw: Vec<WindowEvent> = mac_plat.finish_native_events(Vec::new());
        assert!(events_pw.iter().any(
            |ev: &WindowEvent| matches!(ev, WindowEvent::Resized(id, 960, 720, _) if *id == wid)
        ));
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.get_mut_state().set_physical_height(1438);
        }
        let events_ph: Vec<WindowEvent> = mac_plat.finish_native_events(Vec::new());
        assert!(events_ph.iter().any(
            |ev: &WindowEvent| matches!(ev, WindowEvent::Resized(id, 960, 720, _) if *id == wid)
        ));
        if attached {
            if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
                rec.set_ns_window(0);
                rec.set_presentation_path(MacOsPresentationPath::SoftwareCgImage);
            }
            let mut sub: GpuFrameSubmission = GpuFrameSubmission::default();
            sub.set_width(64);
            sub.set_height(64);
            sub.set_external_texture_handle(ext_tex_handle);
            let _: Result<GpuPresentReceipt, PlatformError> = mac_plat.present_gpu_frame(wid, &sub);
            let recovered_arc: Arc<RwLock<NativeGpuDriver>> =
                Arc::new(RwLock::new(NativeGpuDriver::probe(GraphicsBackend::Metal)));
            let recovered_clone: Arc<RwLock<NativeGpuDriver>> = Arc::clone(&recovered_arc);
            let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(move || {
                let _lock: RwLockWriteGuard<'_, NativeGpuDriver> =
                    safe_rwlock_write(&recovered_clone)
                        .unwrap_or_else(|| recovered_clone.blocking_write());
                panic!("panic while holding metal driver write guard");
            }));
            assert!(try_safe_rwlock_read(&recovered_arc).is_some());
            if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
                rec.metal_driver = Some(recovered_arc);
            }
            let present_after_panic: Result<GpuPresentReceipt, PlatformError> =
                mac_plat.present_gpu_frame(wid, &sub);
            assert!(
                present_after_panic.is_ok(),
                "tokio lock must remain usable after writer panic"
            );
        }
        MOCK_HOST_LAYER.store(0, Ordering::Release);
        MOCK_HOST_WIN.store(0, Ordering::Release);
        MOCK_LIVE_RESIZE.store(false, Ordering::Release);
        mac_plat.get_mut_windows().clear();
        let _: *mut c_void = objc_send_ptr0(view_ptr, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_host_view, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_no_getter_layer, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_plain_win, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_win, objc_sel("release\0"));
    });
}

#[test]
fn cross_platform_prefs_storage_and_os_dark_mode_parsers_cover_all_platforms() {
    assert_eq!(
        resolve_default_prefs_path_for(
            Some("  /custom/euv.json  "),
            Some("/Users/dev"),
            None,
            None,
            true,
            false
        ),
        Some(PathBuf::from("/custom/euv.json"))
    );
    assert_eq!(
        resolve_default_prefs_path_for(Some("   "), Some("/Users/dev"), None, None, true, false),
        Some(PathBuf::from(
            "/Users/dev/Library/Application Support/euv/prefs.json"
        ))
    );
    assert_eq!(
        resolve_default_prefs_path_for(None, None, None, None, true, false),
        None
    );
    assert_eq!(
        resolve_default_prefs_path_for(
            None,
            Some("C:\\Users\\dev"),
            None,
            Some("C:\\Users\\dev\\AppData\\Roaming"),
            false,
            true
        ),
        Some(
            PathBuf::from("C:\\Users\\dev\\AppData\\Roaming")
                .join("euv")
                .join("prefs.json")
        )
    );
    assert_eq!(
        resolve_default_prefs_path_for(None, Some("C:\\Users\\dev"), None, Some(""), false, true),
        Some(
            PathBuf::from("C:\\Users\\dev")
                .join("euv")
                .join("prefs.json")
        )
    );
    assert_eq!(
        resolve_default_prefs_path_for(None, None, None, None, false, true),
        None
    );
    assert_eq!(
        resolve_default_prefs_path_for(
            None,
            Some("/home/dev"),
            Some("/xdg/cfg"),
            None,
            false,
            false
        ),
        Some(PathBuf::from("/xdg/cfg/euv/prefs.json"))
    );
    assert_eq!(
        resolve_default_prefs_path_for(None, Some("/home/dev"), Some(" "), None, false, false),
        Some(PathBuf::from("/home/dev/.config/euv/prefs.json"))
    );
    assert_eq!(
        resolve_default_prefs_path_for(None, None, None, None, false, false),
        None
    );
    let _: Option<PathBuf> = resolve_default_prefs_path();
    let mem_handle: PlatformStorageHandle = PlatformStorageHandle::default();
    assert_eq!(mem_handle.get("missing"), None);
    assert!(mem_handle.set("theme", "dark").is_ok());
    assert_eq!(mem_handle.get("theme"), Some("dark".to_string()));
    assert!(mem_handle.remove("theme").is_ok());
    assert_eq!(mem_handle.get("theme"), None);
    assert!(mem_handle.set("a", "1").is_ok());
    assert!(mem_handle.clear().is_ok());
    assert_eq!(mem_handle.get("a"), None);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |dur: Duration| dur.as_nanos());
    let base_dir: PathBuf = env::temp_dir().join(format!("euv-platform-prefs-test-{stamp}"));
    let _: Result<(), io::Error> = fs::remove_dir_all(&base_dir);
    let prefs_file: PathBuf = base_dir.join("nested").join("prefs.json");
    assert!(load_prefs_json_map(&prefs_file).is_empty());
    let disk_handle: PlatformStorageHandle =
        PlatformStorageHandle::disk_json_at(prefs_file.clone());
    assert_eq!(disk_handle.get("ui.theme"), None);
    assert!(disk_handle.remove("nonexistent").is_ok());
    assert!(disk_handle.set("ui.theme", "solarized-dark").is_ok());
    assert!(disk_handle.set("ui.mode", "system").is_ok());
    let restarted_handle: PlatformStorageHandle =
        PlatformStorageHandle::disk_json_at(prefs_file.clone());
    assert_eq!(
        restarted_handle.get("ui.theme"),
        Some("solarized-dark".to_string())
    );
    assert_eq!(restarted_handle.get("ui.mode"), Some("system".to_string()));
    assert!(restarted_handle.remove("ui.mode").is_ok());
    assert_eq!(restarted_handle.get("ui.mode"), None);
    assert_eq!(
        restarted_handle.get("ui.theme"),
        Some("solarized-dark".to_string())
    );
    assert!(restarted_handle.clear().is_ok());
    assert_eq!(restarted_handle.get("ui.theme"), None);
    assert!(fs::write(&prefs_file, "{corrupted json").is_ok());
    assert!(load_prefs_json_map(&prefs_file).is_empty());
    assert!(fs::write(&prefs_file, "[1, 2, 3]").is_ok());
    assert!(load_prefs_json_map(&prefs_file).is_empty());
    assert!(fs::write(&prefs_file, r#"{"valid":"yes","num":7,"flag":true}"#).is_ok());
    let filtered: BTreeMap<String, String> = load_prefs_json_map(&prefs_file);
    assert_eq!(filtered.get("valid").map(String::as_str), Some("yes"));
    assert_eq!(filtered.len(), 1);
    let blocker_file: PathBuf = base_dir.join("not-a-dir");
    assert!(fs::write(&blocker_file, "x").is_ok());
    let impossible_path: PathBuf = blocker_file.join("prefs.json");
    let bad_handle: PlatformStorageHandle = PlatformStorageHandle::disk_json_at(impossible_path);
    assert!(bad_handle.set("k", "v").is_err());
    let _: Result<(), io::Error> = fs::remove_dir_all(&base_dir);
    assert_eq!(parse_theme_mode_token("DARK"), Some(ThemeMode::Dark));
    assert_eq!(parse_theme_mode_token("prefer-dark"), Some(ThemeMode::Dark));
    assert_eq!(parse_theme_mode_token("true"), Some(ThemeMode::Dark));
    assert_eq!(parse_theme_mode_token("Light"), Some(ThemeMode::Light));
    assert_eq!(
        parse_theme_mode_token("prefer-light"),
        Some(ThemeMode::Light)
    );
    assert_eq!(parse_theme_mode_token("0"), Some(ThemeMode::Light));
    assert_eq!(parse_theme_mode_token("auto"), None);
    assert_eq!(parse_colorfgbg_theme("15;0"), Some(ThemeMode::Dark));
    assert_eq!(parse_colorfgbg_theme("15;default;8"), Some(ThemeMode::Dark));
    assert_eq!(parse_colorfgbg_theme("0;15"), Some(ThemeMode::Light));
    assert_eq!(parse_colorfgbg_theme("0;7"), Some(ThemeMode::Light));
    assert_eq!(parse_colorfgbg_theme("15;232"), Some(ThemeMode::Dark));
    assert_eq!(parse_colorfgbg_theme("0;255"), Some(ThemeMode::Light));
    assert_eq!(parse_colorfgbg_theme("15;16"), Some(ThemeMode::Dark));
    assert_eq!(parse_colorfgbg_theme("0;231"), Some(ThemeMode::Light));
    assert_eq!(parse_colorfgbg_theme("15;999"), None);
    assert_eq!(parse_colorfgbg_theme("bad"), None);
    assert_eq!(
        GpuFrameSubmission::parse_gtk_settings_ini_theme(
            "[Settings]\n# comment\n; alt\ninvalid_line\ngtk-application-prefer-dark-theme = 1\n"
        ),
        Some(ThemeMode::Dark)
    );
    assert_eq!(
        GpuFrameSubmission::parse_gtk_settings_ini_theme(
            "gtk-application-prefer-dark-theme=false\n"
        ),
        Some(ThemeMode::Light)
    );
    assert_eq!(
        GpuFrameSubmission::parse_gtk_settings_ini_theme(
            "gtk-application-prefer-dark-theme=maybe\n"
        ),
        None
    );
    assert_eq!(
        GpuFrameSubmission::parse_gtk_settings_ini_theme("[Settings]\n"),
        None
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(
            Some("dark"),
            Some("Adwaita:light"),
            None,
            None,
            None
        ),
        ThemeMode::Dark
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(None, Some("Adwaita:dark"), None, None, None),
        ThemeMode::Dark
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(None, Some("Yaru-light"), None, None, None),
        ThemeMode::Light
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(
            None,
            Some("Adwaita"),
            Some("prefer-dark"),
            None,
            None
        ),
        ThemeMode::Dark
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(None, None, Some("breeze-light"), None, None),
        ThemeMode::Light
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(
            None,
            None,
            None,
            Some("gtk-application-prefer-dark-theme=true"),
            None
        ),
        ThemeMode::Dark
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(None, None, None, None, Some("15;0")),
        ThemeMode::Dark
    );
    assert_eq!(
        GpuFrameSubmission::parse_linux_theme_hints(None, None, None, None, None),
        ThemeMode::Light
    );
    assert_eq!(
        GpuFrameSubmission::parse_windows_light_theme_registry(Some(0)),
        ThemeMode::Dark
    );
    assert_eq!(
        GpuFrameSubmission::parse_windows_light_theme_registry(Some(1)),
        ThemeMode::Light
    );
    assert_eq!(
        GpuFrameSubmission::parse_windows_light_theme_registry(None),
        ThemeMode::Light
    );
    assert_eq!(
        parse_macos_appearance_name(Some("NSAppearanceNameDarkAqua"), None),
        ThemeMode::Dark
    );
    assert_eq!(
        parse_macos_appearance_name(Some("NSAppearanceNameAqua"), Some("Dark")),
        ThemeMode::Light
    );
    assert_eq!(
        parse_macos_appearance_name(None, Some("Dark")),
        ThemeMode::Dark
    );
    assert_eq!(
        parse_macos_appearance_name(Some("  "), Some("Light")),
        ThemeMode::Light
    );
    assert_eq!(parse_macos_appearance_name(None, None), ThemeMode::Light);
    let _: ThemeMode = GpuFrameSubmission::detect_linux_system_theme();
    let _: ThemeMode = detect_terminal_system_theme(ThemeMode::Dark);
}

#[test]
fn platform_backends_persist_preferences_and_emit_system_dark_mode_changes() {
    let shared_storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let mut headless_a: HeadlessPlatform = {
        let mut item_val: HeadlessPlatform = HeadlessPlatform::default();
        let _: &mut HeadlessPlatform = item_val
            .set_storage(shared_storage.clone())
            .set_theme(ThemeMode::Dark);
        item_val
    };
    assert!(headless_a.system_prefers_dark());
    headless_a.set_system_dark_mode(true);
    assert!(headless_a.poll_events().is_empty());
    headless_a.set_system_dark_mode(false);
    assert!(!headless_a.system_prefers_dark());
    let no_win_events: Vec<WindowEvent> = headless_a.poll_events();
    assert!(
        no_win_events.contains(&WindowEvent::System(SystemEvent::ThemeChanged(
            ThemeMode::Light
        )))
    );
    let ws: WindowState = headless_a
        .create_window(&WindowConfig::default())
        .expect("headless window");
    let wid: WindowId = ws.get_id();
    headless_a.set_system_dark_mode(true);
    let with_win_events: Vec<WindowEvent> = headless_a.poll_events();
    assert!(with_win_events.contains(&WindowEvent::ThemeChanged(wid, ThemeMode::Dark)));
    assert!(headless_a.storage_set("pref.scheme", "obsidian").is_ok());
    assert_eq!(
        headless_a.read_persisted_value("pref.scheme"),
        Some("obsidian".to_string())
    );
    assert!(
        headless_a
            .write_persisted_value("pref.mode", "system")
            .is_ok()
    );
    let mut headless_b: HeadlessPlatform = HeadlessPlatform::default();
    let _: &mut HeadlessPlatform = headless_b.set_storage(shared_storage);
    assert_eq!(
        headless_b.storage_get("pref.scheme"),
        Some("obsidian".to_string())
    );
    assert_eq!(
        headless_b.read_persisted_value("pref.mode"),
        Some("system".to_string())
    );
    assert!(headless_b.storage_remove("pref.mode").is_ok());
    assert_eq!(headless_b.read_persisted_value("pref.mode"), None);
    assert!(headless_b.storage_clear().is_ok());
    assert_eq!(headless_b.storage_get("pref.scheme"), None);
    let mut term: TerminalPlatform = TerminalPlatform::with_mode(TerminalHostMode::StaticCli);
    assert!(term.write_persisted_value("tk", "tv").is_ok());
    assert_eq!(term.read_persisted_value("tk"), Some("tv".to_string()));
    assert_eq!(term.persistent_storage().get("tk"), Some("tv".to_string()));
    assert!(term.remove_persisted_value("tk").is_ok());
    assert!(term.clear_persisted_values().is_ok());
    let initial_term_dark: bool = term.system_prefers_dark();
    term.set_system_dark_mode(initial_term_dark);
    term.set_system_dark_mode(!initial_term_dark);
    let term_ev_1: Vec<WindowEvent> = term.poll_events();
    assert!(!term_ev_1.is_empty());
    let term_ws: WindowState = term
        .create_window(&WindowConfig::default())
        .expect("term window");
    term.set_system_dark_mode(initial_term_dark);
    let term_ev_2: Vec<WindowEvent> = term.poll_events();
    assert!(term_ev_2.iter().any(
        |ev: &WindowEvent| matches!(ev, WindowEvent::ThemeChanged(id, _) if *id == term_ws.get_id())
    ));
    let mut harmony: HarmonyPlatform = HarmonyPlatform::default();
    assert!(harmony.write_persisted_value("hk", "hv").is_ok());
    assert_eq!(harmony.read_persisted_value("hk"), Some("hv".to_string()));
    assert_eq!(
        harmony.persistent_storage().get("hk"),
        Some("hv".to_string())
    );
    assert!(harmony.remove_persisted_value("hk").is_ok());
    assert!(harmony.clear_persisted_values().is_ok());
    let mut mini: MiniAppPlatform = MiniAppPlatform::default();
    assert!(mini.write_persisted_value("mk", "mv").is_ok());
    assert_eq!(mini.read_persisted_value("mk"), Some("mv".to_string()));
    assert_eq!(mini.persistent_storage().get("mk"), Some("mv".to_string()));
    assert!(mini.remove_persisted_value("mk").is_ok());
    assert!(mini.clear_persisted_values().is_ok());
    let mut quick: QuickAppPlatform = QuickAppPlatform::default();
    assert!(quick.write_persisted_value("qk", "qv").is_ok());
    assert_eq!(quick.read_persisted_value("qk"), Some("qv".to_string()));
    assert_eq!(quick.persistent_storage().get("qk"), Some("qv".to_string()));
    assert!(quick.remove_persisted_value("qk").is_ok());
    assert!(quick.clear_persisted_values().is_ok());
    let mut watch: WearablePlatform = WearablePlatform::default();
    assert!(watch.system_prefers_dark());
    assert!(watch.write_persisted_value("wk", "wv").is_ok());
    assert_eq!(watch.read_persisted_value("wk"), Some("wv".to_string()));
    assert_eq!(watch.persistent_storage().get("wk"), Some("wv".to_string()));
    assert!(watch.remove_persisted_value("wk").is_ok());
    assert!(watch.clear_persisted_values().is_ok());
    #[cfg(target_os = "macos")]
    {
        let mac: MacOsPlatform = MacOsPlatform::default();
        let _: bool = mac.system_prefers_dark();
        let _: PlatformStorageHandle = mac.persistent_storage();
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn in_memory_storage_waits_for_contended_locks_without_losing_updates() {
    let shared: Arc<RwLock<HashMap<String, String>>> = Arc::new(RwLock::new(HashMap::new()));
    let storage: PlatformStorageHandle = PlatformStorageHandle::from_shared_map(shared.clone());
    let (held_tx, held_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (release_tx, release_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder_map: Arc<RwLock<HashMap<String, String>>> = Arc::clone(&shared);
    let holder: thread::JoinHandle<()> = thread::spawn(move || {
        let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> =
            safe_rwlock_write(&holder_map).unwrap();
        let _: Option<String> = guard.insert("existing".to_string(), "value".to_string());
        let _: Result<(), mpsc::SendError<()>> = held_tx.send(());
        let _: Result<(), mpsc::RecvTimeoutError> = release_rx.recv_timeout(Duration::from_secs(2));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = held_rx.recv_timeout(Duration::from_secs(1));
    let read_result: Option<String> = storage.get("existing");
    let _: Result<(), mpsc::SendError<()>> = release_tx.send(());
    let _: Result<(), Box<dyn Any + Send>> = holder.join();
    assert_eq!(read_result.as_deref(), Some("value"));
    let (held_tx, held_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (release_tx, release_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder_map: Arc<RwLock<HashMap<String, String>>> = Arc::clone(&shared);
    let holder: thread::JoinHandle<()> = thread::spawn(move || {
        let guard: RwLockReadGuard<'_, HashMap<String, String>> =
            safe_rwlock_read(&holder_map).unwrap();
        let _: Result<(), mpsc::SendError<()>> = held_tx.send(());
        let _: Result<(), mpsc::RecvTimeoutError> = release_rx.recv_timeout(Duration::from_secs(2));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = held_rx.recv_timeout(Duration::from_secs(1));
    storage.set("new", "stored").unwrap();
    storage.remove("existing").unwrap();
    storage.clear().unwrap();
    let _: Result<(), mpsc::SendError<()>> = release_tx.send(());
    let _: Result<(), Box<dyn Any + Send>> = holder.join();
    let final_map: HashMap<String, String> = safe_rwlock_read(&shared).unwrap().clone();
    assert!(final_map.is_empty());
}

#[test]
fn gpu_present_receipt_distinguishes_minimize_skip_from_device_lost() {
    let minimize_skip: GpuPresentReceipt = GpuPresentReceipt::new(true, 0, 0, 0, 0, false);
    assert!(minimize_skip.get_presented());
    assert!(!minimize_skip.get_device_lost());
    assert_eq!(minimize_skip.get_draw_calls(), 0);
    let device_lost: GpuPresentReceipt = GpuPresentReceipt::new(false, 0, 0, 0, 0, true);
    assert!(!device_lost.get_presented());
    assert!(device_lost.get_device_lost());
    let fallback: GpuPresentReceipt = GpuPresentReceipt::default();
    assert!(!fallback.get_presented());
    assert!(!fallback.get_device_lost());
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn test_linux_egl_err_context_lost() -> u32 {
    0x300E
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn test_linux_egl_err_bad_surface() -> u32 {
    0x300D
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn test_linux_egl_err_success() -> u32 {
    0x3000
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn test_linux_wl_egl_resize_spy(
    win: *mut c_void,
    w: i32,
    h: i32,
    _dx: i32,
    _dy: i32,
) {
    if !win.is_null() {
        let slot: &mut (i32, i32) = unsafe { &mut *(win as *mut (i32, i32)) };
        *slot = (w, h);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_egl_error_classification_detects_surface_and_context_loss() {
    assert!(LinuxPlatform::is_egl_device_lost_error(0x300E));
    assert!(LinuxPlatform::is_egl_device_lost_error(0x300D));
    assert!(LinuxPlatform::is_egl_device_lost_error(0x300B));
    assert!(!LinuxPlatform::is_egl_device_lost_error(0x3000));
    assert!(!LinuxPlatform::is_egl_device_lost_error(0x3001));
    let x11_rc: i32 = unsafe { linux_x11_nonfatal_error_handler(null_mut(), null_mut()) };
    assert_eq!(x11_rc, 0);
    let _: usize = linux_x11_syms().lib;
    let _: bool = linux_egl_gles_syms().get_ready();
    assert!(linux_egl_create_surface(false, 1, 1, 0, 100).is_none());
    assert!(linux_egl_create_surface(false, 1, 1, 100, 0).is_none());
    let mut syms: LinuxEglGlesSyms = LinuxEglGlesSyms::default();
    let err_no_fn: PlatformError = unsafe { linux_egl_failure_error(&syms) };
    assert!(matches!(err_no_fn, PlatformError::SurfaceError(_)));
    syms.egl_get_error = test_linux_egl_err_context_lost as *const () as usize;
    let err_lost: PlatformError = unsafe { linux_egl_failure_error(&syms) };
    assert!(matches!(err_lost, PlatformError::SurfaceError(ref msg) if msg.contains("lost")));
    syms.egl_get_error = test_linux_egl_err_bad_surface as *const () as usize;
    let err_bad_surf: PlatformError = unsafe { linux_egl_failure_error(&syms) };
    assert!(matches!(err_bad_surf, PlatformError::SurfaceError(ref msg) if msg.contains("lost")));
    syms.egl_get_error = test_linux_egl_err_success as *const () as usize;
    let err_ok: PlatformError = unsafe { linux_egl_failure_error(&syms) };
    assert!(matches!(err_ok, PlatformError::SurfaceError(ref msg) if !msg.contains("lost")));
    let mut observed: (i32, i32) = (0, 0);
    syms.wl_egl_window_resize = test_linux_wl_egl_resize_spy as *const () as usize;
    let mut surf: LinuxEglGlesSurface = LinuxEglGlesSurface::default();
    surf.set_is_wayland(true);
    surf.set_wl_egl_window((&mut observed as *mut (i32, i32)) as usize);
    let (w1, h1): (u32, u32) = unsafe { linux_egl_sync_surface_size(&syms, &mut surf, 0, 32_768) };
    assert_eq!((w1, h1), (1, 16_384));
    assert_eq!(observed, (1, 16_384));
    assert_eq!((surf.get_width(), surf.get_height()), (1, 16_384));
    let (w2, h2): (u32, u32) = unsafe { linux_egl_sync_surface_size(&syms, &mut surf, 1, 16_384) };
    assert_eq!((w2, h2), (1, 16_384));
    surf.set_is_wayland(false);
    let (w3, h3): (u32, u32) = unsafe { linux_egl_sync_surface_size(&syms, &mut surf, 1280, 720) };
    assert_eq!((w3, h3), (1280, 720));
    assert_eq!((surf.get_width(), surf.get_height()), (1280, 720));
    let mut linux: LinuxPlatform = LinuxPlatform::default();
    let wid: WindowId = WindowId::new(1);
    let cfg: WindowConfig = WindowConfig::default();
    let state: WindowState = WindowState::from_config(wid, &cfg, 1.0);
    let rec: LinuxWindowRecord = LinuxWindowRecord {
        config: cfg,
        state,
        is_wayland: false,
        display: 0,
        window: 0,
        gc: 0,
        visual: 0,
        depth: 24,
        wm_delete_atom: 0,
        revealed: false,
        mit_shm_available: false,
        wayland_vulkan_wsi: false,
        xlib_vulkan_wsi: false,
        wl_compositor: 0,
        wl_shm: 0,
        wl_surface_version: 0,
        wayland_output_refresh_milli_hz: 0,
        wayland_presentation_time_ns: 0,
        wayland_frame_callback_pending: false,
        presentation_mode: LinuxPresentationMode::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: LinuxPresentTelemetry::default(),
        wayland_shm: None,
        egl_gles: Some(Arc::new(RwLock::new(LinuxEglGlesSurface::default()))),
        xdg_wm_base: 0,
        xdg_surface: 0,
        xdg_toplevel: 0,
        xdg_state: None,
        pointer_locked: false,
        pointer_lock_center: (0, 0),
    };
    let _: Option<LinuxWindowRecord> = linux.get_mut_windows().insert(wid, rec);
    let zero_sub: GpuFrameSubmission = GpuFrameSubmission::default();
    let skip_receipt: GpuPresentReceipt = linux
        .present_gpu_frame(wid, &zero_sub)
        .expect("0x0 submission skips cleanly");
    assert!(skip_receipt.get_presented());
    assert!(!skip_receipt.get_device_lost());
    let ok_receipt: GpuPresentReceipt = linux
        .map_gpu_present_result(wid, Ok((LinuxPresentTelemetry::default(), 3, 12)))
        .expect("ok receipt");
    assert!(ok_receipt.get_presented());
    assert_eq!(ok_receipt.get_draw_calls(), 3);
    assert_eq!(ok_receipt.get_uploaded_instances(), 12);
    let lost_receipt: GpuPresentReceipt = linux
        .map_gpu_present_result(wid, Err(err_lost))
        .expect("device lost receipt");
    assert!(!lost_receipt.get_presented());
    assert!(lost_receipt.get_device_lost());
    assert!(
        linux
            .get_windows()
            .get(&wid)
            .is_some_and(|w: &LinuxWindowRecord| w.egl_gles.is_none())
    );
    let fallback_receipt: GpuPresentReceipt = linux
        .map_gpu_present_result(wid, Err(err_ok))
        .expect("fallback receipt");
    assert!(!fallback_receipt.get_presented());
    assert!(!fallback_receipt.get_device_lost());
    let prop_err: Result<GpuPresentReceipt, PlatformError> =
        linux.map_gpu_present_result(wid, Err(PlatformError::WindowNotFound(wid.get_value())));
    assert!(prop_err.is_err());
    assert!(linux.apply_command(WindowCommand::Close(wid)).is_ok());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_metal_drawable_clamping_and_zero_dimension_submission_guard() {
    assert_eq!(MacOsPlatform::clamp_metal_drawable_dimension(0), 1);
    assert_eq!(MacOsPlatform::clamp_metal_drawable_dimension(1), 1);
    assert_eq!(MacOsPlatform::clamp_metal_drawable_dimension(2560), 2560);
    assert_eq!(
        MacOsPlatform::clamp_metal_drawable_dimension(16_384),
        16_384
    );
    assert_eq!(
        MacOsPlatform::clamp_metal_drawable_dimension(65_535),
        16_384
    );
    let mut mac: MacOsPlatform = MacOsPlatform::default();
    let submission: GpuFrameSubmission = GpuFrameSubmission::default();
    let receipt: GpuPresentReceipt = mac
        .present_gpu_frame(WindowId::new(1), &submission)
        .expect("0x0 submission skips cleanly");
    assert!(receipt.get_presented());
    assert!(!receipt.get_device_lost());
    assert_eq!(receipt.get_draw_calls(), 0);
}

#[cfg(target_os = "windows")]
#[test]
fn win32_dxgi_hr_classification_detects_device_removed_and_reset() {
    assert!(WindowsPlatform::is_dxgi_device_lost_hr(
        0x887A_0005_u32 as i32
    ));
    assert!(WindowsPlatform::is_dxgi_device_lost_hr(
        0x887A_0007_u32 as i32
    ));
    assert!(!WindowsPlatform::is_dxgi_device_lost_hr(0));
    assert!(!WindowsPlatform::is_dxgi_device_lost_hr(-1));
}

#[test]
fn app_config_retain_data_on_uninstall_defaults_true_and_desktop_prefs_survive_reinstall() {
    let default_cfg: AppConfig = AppConfig::default();
    assert!(default_cfg.get_retain_data_on_uninstall());
    let disabled_cfg: AppConfig = {
        let mut retain_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = retain_cfg.set_retain_data_on_uninstall(false);
        retain_cfg
    };
    assert!(!disabled_cfg.get_retain_data_on_uninstall());
    let reenabled_cfg: AppConfig = {
        let mut retain_cfg: AppConfig = disabled_cfg;
        let _: &mut AppConfig = retain_cfg.set_retain_data_on_uninstall(true);
        retain_cfg
    };
    assert!(reenabled_cfg.get_retain_data_on_uninstall());
    let mut mut_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = mut_cfg.set_retain_data_on_uninstall(false);
    assert!(!mut_cfg.get_retain_data_on_uninstall());
    let mac_path: PathBuf =
        resolve_default_prefs_path_for(None, Some("/Users/tester"), None, None, true, false)
            .expect("macos prefs path");
    assert_eq!(
        mac_path,
        PathBuf::from("/Users/tester/Library/Application Support/euv/prefs.json")
    );
    let win_path: PathBuf = resolve_default_prefs_path_for(
        None,
        Some("C:\\Users\\tester"),
        None,
        Some("C:\\Users\\tester\\AppData\\Roaming"),
        false,
        true,
    )
    .expect("windows prefs path");
    assert_eq!(
        win_path,
        PathBuf::from("C:\\Users\\tester\\AppData\\Roaming")
            .join("euv")
            .join("prefs.json")
    );
    let linux_xdg_path: PathBuf = resolve_default_prefs_path_for(
        None,
        Some("/home/tester"),
        Some("/home/tester/.custom-cfg"),
        None,
        false,
        false,
    )
    .expect("linux xdg prefs path");
    assert_eq!(
        linux_xdg_path,
        PathBuf::from("/home/tester/.custom-cfg/euv/prefs.json")
    );
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let prefs_file: PathBuf = env::temp_dir()
        .join(format!("euv-retention-test-{stamp}"))
        .join("euv")
        .join("prefs.json");
    let first_install: PlatformStorageHandle =
        PlatformStorageHandle::disk_json_at(prefs_file.clone());
    assert!(first_install.set("theme", "dark").is_ok());
    assert!(first_install.set("session_token", "abc123").is_ok());
    drop(first_install);
    let reinstall_handle: PlatformStorageHandle =
        PlatformStorageHandle::disk_json_at(prefs_file.clone());
    assert_eq!(reinstall_handle.get("theme"), Some("dark".to_string()));
    assert_eq!(
        reinstall_handle.get("session_token"),
        Some("abc123".to_string())
    );
    if let Some(root_dir) = prefs_file.parent().and_then(Path::parent) {
        let _: io::Result<()> = fs::remove_dir_all(root_dir);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn macos_ime_transient_contention_never_drops_state_or_composition() {
    let _ime_test_guard: MutexGuard<'_, ()> = MACOS_IME_TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison: PoisonError<MutexGuard<'_, ()>>| poison.into_inner());
    macos_with_autorelease_pool(|| {
        unsafe extern "C" {
            fn objc_msgSend();
        }
        let ime_class: *mut c_void = macos_ime_view_class();
        assert!(!ime_class.is_null());
        let ime_alloc: *mut c_void = objc_send_ptr0(ime_class, objc_sel("alloc\0"));
        let ime_view: *mut c_void = unsafe {
            let init_view: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) -> *mut c_void =
                transmute(objc_msgSend as *const ());
            init_view(
                ime_alloc,
                objc_sel("initWithFrame:\0"),
                CgRect {
                    origin: CgPoint { x: 0.0, y: 0.0 },
                    size: CgSize {
                        width: 800.0,
                        height: 600.0,
                    },
                },
            )
        };
        assert!(!ime_view.is_null());
        {
            let mut reset: RwLockWriteGuard<'_, MacOsImeState> = MACOS_IME_STATE.blocking_write();
            *reset = MacOsImeState::default();
        }
        let expected_rect: Rect = Rect::new(12.0, 24.0, 120.0, 22.0);
        let state_guard: RwLockWriteGuard<'_, MacOsImeState> = MACOS_IME_STATE.blocking_write();
        let (started_tx, started_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
        let (state_done_tx, state_done_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) =
            mpsc::channel();
        let state_writer: thread::JoinHandle<()> = thread::spawn(move || {
            started_tx.send(()).expect("SetIme writer started");
            macos_set_ime_state(0, 0, true, expected_rect);
            let _: Result<(), mpsc::SendError<()>> = state_done_tx.send(());
        });
        started_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("SetIme writer reached the contended path");
        assert_eq!(
            state_done_rx.recv_timeout(Duration::from_millis(100)),
            Err(mpsc::RecvTimeoutError::Timeout),
            "SetIme must wait for transient IME contention instead of dropping its state transition"
        );
        drop(state_guard);
        state_writer.join().expect("contended SetIme writer joined");
        state_done_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("contended SetIme completion");
        {
            let state: RwLockReadGuard<'_, MacOsImeState> = MACOS_IME_STATE.blocking_read();
            assert!(state.active);
            assert_eq!(state.cursor_rect, expected_rect);
        }
        let ime_view_ptr: usize = ime_view as usize;
        let marked_string: *mut c_void = macos_ns_string("你");
        let replacement_string: *mut c_void = macos_ns_string("好");
        let replacement_string_ptr: usize = replacement_string as usize;
        unsafe {
            let mark_text: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                NsRange,
                NsRange,
            ) = transmute(objc_msgSend as *const ());
            mark_text(
                ime_view,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                marked_string,
                NsRange {
                    location: 0,
                    length: 1,
                },
                NsRange {
                    location: 0,
                    length: 0,
                },
            );
        }
        let read_guard: RwLockWriteGuard<'_, MacOsImeState> = MACOS_IME_STATE.blocking_write();
        let (read_done_tx, read_done_rx): (mpsc::Sender<bool>, mpsc::Receiver<bool>) =
            mpsc::channel();
        let marked_reader: thread::JoinHandle<()> = thread::spawn(move || {
            let has_marked: bool =
                objc_send_bool0(ime_view_ptr as *mut c_void, objc_sel("hasMarkedText\0"));
            let _: Result<(), mpsc::SendError<bool>> = read_done_tx.send(has_marked);
        });
        let blocked: bool = read_done_rx
            .recv_timeout(Duration::from_millis(100))
            .is_err();
        drop(read_guard);
        assert!(
            blocked,
            "marked-text queries must wait for contention instead of reporting false absence"
        );
        marked_reader
            .join()
            .expect("contended marked-text reader joined");
        assert!(
            read_done_rx
                .recv_timeout(Duration::from_secs(2))
                .expect("contended marked-text result")
        );
        let write_guard: RwLockWriteGuard<'_, MacOsImeState> = MACOS_IME_STATE.blocking_write();
        let (write_done_tx, write_done_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) =
            mpsc::channel();
        let composition_writer: thread::JoinHandle<()> = thread::spawn(move || {
            unsafe {
                let mark_text: unsafe extern "C" fn(
                    *mut c_void,
                    *mut c_void,
                    *mut c_void,
                    NsRange,
                    NsRange,
                ) = transmute(objc_msgSend as *const ());
                mark_text(
                    ime_view_ptr as *mut c_void,
                    objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                    replacement_string_ptr as *mut c_void,
                    NsRange {
                        location: 0,
                        length: 1,
                    },
                    NsRange {
                        location: 0,
                        length: 0,
                    },
                );
            }
            let _: Result<(), mpsc::SendError<()>> = write_done_tx.send(());
        });
        assert!(
            write_done_rx
                .recv_timeout(Duration::from_millis(100))
                .is_err(),
            "composition callbacks must wait for contention instead of dropping preedit and consumed state"
        );
        drop(write_guard);
        composition_writer
            .join()
            .expect("contended composition writer joined");
        write_done_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("contended composition completion");
        {
            let state: RwLockReadGuard<'_, MacOsImeState> = MACOS_IME_STATE.blocking_read();
            assert_eq!(state.marked_text, "好");
            assert!(state.consumed_keydown);
            assert!(matches!(
                state.pending_events.last(),
                Some(ImeEvent::Preedit(text, _)) if text == "好"
            ));
        }
        let mut reset: RwLockWriteGuard<'_, MacOsImeState> = MACOS_IME_STATE.blocking_write();
        *reset = MacOsImeState::default();
    });
}

#[cfg(target_os = "linux")]
#[test]
fn linux_platform_live_system_theme_sync_updates_windows_and_throttles() {
    let mut linux: LinuxPlatform = LinuxPlatform::default();
    let initial: ThemeMode = linux.get_last_theme();
    let toggled: ThemeMode = match initial {
        ThemeMode::Dark => ThemeMode::Light,
        ThemeMode::Light => ThemeMode::Dark,
    };
    let _: Vec<WindowEvent> = linux.poll_events();
    let _: Vec<WindowEvent> = linux.wait_for_events_timeout(0);
    if let Some(expired) = Instant::now().checked_sub(Duration::from_millis(1_000)) {
        linux.last_system_poll = expired;
    }
    linux.sync_system_theme_if_due();
    linux.apply_system_theme(initial);
    linux.apply_system_theme(toggled);
    assert_eq!(linux.get_last_theme(), toggled);
    let sys_events: Vec<WindowEvent> = linux.wait_for_events();
    assert!(sys_events.iter().any(|ev: &WindowEvent| matches!(
        ev,
        WindowEvent::System(SystemEvent::ThemeChanged(mode)) if *mode == toggled
    )));
    let wid: WindowId = WindowId::new(1);
    let cfg: WindowConfig = WindowConfig::default();
    let state: WindowState = WindowState::from_config(wid, &cfg, 1.0);
    let rec: LinuxWindowRecord = LinuxWindowRecord {
        config: cfg,
        state,
        is_wayland: false,
        display: 0,
        window: 0,
        gc: 0,
        visual: 0,
        depth: 24,
        wm_delete_atom: 0,
        revealed: false,
        mit_shm_available: false,
        wayland_vulkan_wsi: false,
        xlib_vulkan_wsi: false,
        wl_compositor: 0,
        wl_shm: 0,
        wl_surface_version: 0,
        wayland_output_refresh_milli_hz: 0,
        wayland_presentation_time_ns: 0,
        wayland_frame_callback_pending: false,
        presentation_mode: LinuxPresentationMode::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: LinuxPresentTelemetry::default(),
        wayland_shm: None,
        egl_gles: None,
        xdg_wm_base: 0,
        xdg_surface: 0,
        xdg_toplevel: 0,
        xdg_state: None,
        pointer_locked: false,
        pointer_lock_center: (0, 0),
    };
    let _: Option<LinuxWindowRecord> = linux.get_mut_windows().insert(wid, rec);
    linux.apply_system_theme(initial);
    assert_eq!(
        linux
            .get_windows()
            .get(&wid)
            .expect("window present")
            .get_state()
            .get_system_theme(),
        initial
    );
    let win_events: Vec<WindowEvent> = linux.poll_events();
    assert!(win_events.iter().any(|ev: &WindowEvent| matches!(
        ev,
        WindowEvent::ThemeChanged(ev_wid, mode) if *ev_wid == wid && *mode == initial
    )));
}

#[test]
fn decode_utf16_wm_char_handles_bmp_emoji_surrogate_pairs_and_controls() {
    let mut pending: Option<u16> = None;
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, b'A' as u16),
        Some('A')
    );
    assert_eq!(pending, None);
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0x4E2D),
        Some('中')
    );
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0x000D),
        None
    );
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0xDE00),
        None
    );
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0xD83D),
        None
    );
    assert_eq!(pending, Some(0xD83D));
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0xDE00),
        Some('😀')
    );
    assert_eq!(pending, None);
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0xD83D),
        None
    );
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0xD83D),
        None
    );
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0xDE80),
        Some('🚀')
    );
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, 0xD83D),
        None
    );
    assert_eq!(
        GpuFrameSubmission::decode_utf16_wm_char(&mut pending, b'!' as u16),
        Some('!')
    );
    assert_eq!(pending, None);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_drain_pending_ime_events_delivers_async_emoji_commits() {
    let wid1: WindowId = WindowId::new(11);
    let wid2: WindowId = WindowId::new(22);
    let cfg: WindowConfig = WindowConfig::default();
    let rec1: MacOsWindowRecord = MacOsWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid1, &cfg, 2.0),
        ns_window: 0x1001,
        ns_view: 0x2001,
        metal_layer: 0,
        ns_delegate: 0,
        revealed: false,
        pointer_inside: false,
        pointer_locked: false,
        last_screen_ptr: 0,
        saved_windowed_frame: None,
        saved_style_mask: 0,
        presentation_path: MacOsPresentationPath::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: MacOsPresentTelemetry::default(),
        metal_driver: None,
        cached_glyph_atlas: (0, 0, 0),
        cached_image_atlas: (0, 0, 0),
    };
    let rec2: MacOsWindowRecord = MacOsWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid2, &cfg, 2.0),
        ns_window: 0x1002,
        ns_view: 0x2002,
        metal_layer: 0,
        ns_delegate: 0,
        revealed: false,
        pointer_inside: false,
        pointer_locked: false,
        last_screen_ptr: 0,
        saved_windowed_frame: None,
        saved_style_mask: 0,
        presentation_path: MacOsPresentationPath::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: MacOsPresentTelemetry::default(),
        metal_driver: None,
        cached_glyph_atlas: (0, 0, 0),
        cached_image_atlas: (0, 0, 0),
    };
    let mut windows: HashMap<WindowId, MacOsWindowRecord> = HashMap::new();
    let _: Option<MacOsWindowRecord> = windows.insert(wid1, rec1);
    let _: Option<MacOsWindowRecord> = windows.insert(wid2, rec2);
    let mut out: Vec<WindowEvent> = Vec::new();
    {
        let mut guard: RwLockWriteGuard<'static, MacOsImeState> = MACOS_IME_STATE.blocking_write();
        guard.pending_events.clear();
        guard.active_window_ptr = 0x1002;
    }
    macos_drain_pending_ime_events(&windows, &mut out);
    assert!(out.is_empty());
    {
        let mut guard: RwLockWriteGuard<'static, MacOsImeState> = MACOS_IME_STATE.blocking_write();
        guard
            .pending_events
            .push(ImeEvent::Commit("😀👨‍👩‍👧‍👦👍🏽🇨🇳".to_string()));
        guard.active_window_ptr = 0x1002;
    }
    macos_drain_pending_ime_events(&windows, &mut out);
    assert_eq!(out.len(), 1);
    assert!(matches!(
        &out[0],
        WindowEvent::Ime(wid, ImeEvent::Commit(txt)) if *wid == wid2 && txt == "😀👨‍👩‍👧‍👦👍🏽🇨🇳"
    ));
    out.clear();
    {
        let mut guard: RwLockWriteGuard<'static, MacOsImeState> = MACOS_IME_STATE.blocking_write();
        guard
            .pending_events
            .push(ImeEvent::Commit("🚀".to_string()));
        guard.active_window_ptr = 0;
    }
    macos_drain_pending_ime_events(&windows, &mut out);
    assert_eq!(out.len(), 1);
    assert!(matches!(
        &out[0],
        WindowEvent::Ime(_, ImeEvent::Commit(txt)) if txt == "🚀"
    ));
}

#[cfg(target_os = "macos")]
#[test]
fn macos_close_teardown_clears_ime_and_color_space_safely() {
    let _ime_test_guard: MutexGuard<'_, ()> = MACOS_IME_TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison: PoisonError<MutexGuard<'_, ()>>| poison.into_inner());
    let mut platform: MacOsPlatform = MacOsPlatform::default();
    let wid: WindowId = WindowId::new(99);
    let cfg: WindowConfig = WindowConfig::default();
    let mut rec: MacOsWindowRecord = MacOsWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid, &cfg, 2.0),
        ns_window: 0,
        ns_view: 0,
        metal_layer: 0,
        ns_delegate: 0,
        revealed: false,
        pointer_inside: false,
        pointer_locked: false,
        last_screen_ptr: 0,
        saved_windowed_frame: None,
        saved_style_mask: 0,
        presentation_path: MacOsPresentationPath::SoftwareCgImage,
        cpu_mirror_active: true,
        last_telemetry: MacOsPresentTelemetry::default(),
        metal_driver: None,
        cached_glyph_atlas: (0, 0, 0),
        cached_image_atlas: (0, 0, 0),
    };
    let cs: usize = macos_create_device_rgb_space();
    assert_ne!(cs, 0);
    platform.set_cached_color_space(cs);
    macos_clear_ime_for_window(0);
    macos_set_ime_state(0x1234, 0, true, Rect::new(0.0, 0.0, 10.0, 10.0));
    macos_clear_ime_for_window(0x9999);
    macos_clear_ime_for_window(0x1234);
    rec.set_revealed(true);
    let wid2: WindowId = WindowId::new(100);
    let rec2: MacOsWindowRecord = MacOsWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid2, &cfg, 2.0),
        ns_window: 0,
        ns_view: 0x5678,
        metal_layer: 0,
        ns_delegate: 0,
        revealed: false,
        pointer_inside: false,
        pointer_locked: false,
        last_screen_ptr: 0,
        saved_windowed_frame: None,
        saved_style_mask: 0,
        presentation_path: MacOsPresentationPath::SoftwareCgImage,
        cpu_mirror_active: true,
        last_telemetry: MacOsPresentTelemetry::default(),
        metal_driver: None,
        cached_glyph_atlas: (0, 0, 0),
        cached_image_atlas: (0, 0, 0),
    };
    let _: Option<MacOsWindowRecord> = platform.get_mut_windows().insert(wid, rec);
    let _: Option<MacOsWindowRecord> = platform.get_mut_windows().insert(wid2, rec2);
    assert!(platform.apply_command(WindowCommand::Close(wid2)).is_ok());
    assert_eq!(platform.get_cached_color_space(), cs);
    assert_eq!(
        OBJC_SEL_SET_RELEASED_WHEN_CLOSED,
        "setReleasedWhenClosed:\0"
    );
    assert!(platform.apply_command(WindowCommand::Close(wid)).is_ok());
    assert!(platform.get_windows().is_empty());
    assert_eq!(platform.get_cached_color_space(), 0);
    assert_eq!(platform.get_display_link(), 0);
    assert!(platform.apply_command(WindowCommand::Close(wid)).is_err());
    macos_release_color_space(0);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_close_teardown_clears_surfaces_and_closes_wake_pipe_on_last_window() {
    let mut linux: LinuxPlatform = LinuxPlatform::default();
    let (wake_r, wake_w): (i32, i32) = (linux.get_wake_read_fd(), linux.get_wake_write_fd());
    linux_close_wake_pipe(-1, -1);
    let (single_r, single_w): (i32, i32) = linux_create_wake_pipe();
    assert!(single_r >= 0 && single_w >= 0);
    linux_close_wake_pipe(single_r, -1);
    linux_close_wake_pipe(-1, single_w);
    assert!(wake_r >= 0 && wake_w >= 0);
    let cfg: WindowConfig = WindowConfig::default();
    let wid_x11: WindowId = WindowId::new(201);
    let wid_wl: WindowId = WindowId::new(202);
    let rec_x11: LinuxWindowRecord = LinuxWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid_x11, &cfg, 1.0),
        is_wayland: false,
        display: 0,
        window: 0,
        gc: 0,
        visual: 0,
        depth: 24,
        wm_delete_atom: 0,
        revealed: false,
        mit_shm_available: false,
        wayland_vulkan_wsi: false,
        xlib_vulkan_wsi: false,
        wl_compositor: 0,
        wl_shm: 0,
        wl_surface_version: 0,
        wayland_output_refresh_milli_hz: 0,
        wayland_presentation_time_ns: 0,
        wayland_frame_callback_pending: false,
        presentation_mode: LinuxPresentationMode::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: LinuxPresentTelemetry::default(),
        wayland_shm: None,
        egl_gles: None,
        xdg_wm_base: 0,
        xdg_surface: 0,
        xdg_toplevel: 0,
        xdg_state: None,
        pointer_locked: false,
        pointer_lock_center: (0, 0),
    };
    let mut rec_wl: LinuxWindowRecord = rec_x11.clone();
    rec_wl.set_is_wayland(true);
    let _: Option<LinuxWindowRecord> = linux.get_mut_windows().insert(wid_x11, rec_x11);
    let _: Option<LinuxWindowRecord> = linux.get_mut_windows().insert(wid_wl, rec_wl);
    assert!(linux.apply_command(WindowCommand::Close(wid_x11)).is_ok());
    assert_eq!(linux.get_wake_read_fd(), wake_r);
    assert_eq!(linux.get_wake_write_fd(), wake_w);
    assert!(linux.apply_command(WindowCommand::Close(wid_wl)).is_ok());
    assert!(linux.get_windows().is_empty());
    assert_eq!(linux.get_wake_read_fd(), -1);
    assert_eq!(linux.get_wake_write_fd(), -1);
    assert!(linux.apply_command(WindowCommand::Close(wid_wl)).is_err());
    let mut linux_no_pipe: LinuxPlatform = LinuxPlatform::default();
    linux_close_wake_pipe(
        linux_no_pipe.get_wake_read_fd(),
        linux_no_pipe.get_wake_write_fd(),
    );
    linux_no_pipe.set_wake_read_fd(-1);
    linux_no_pipe.set_wake_write_fd(-1);
    let wid_only: WindowId = WindowId::new(203);
    let rec_only: LinuxWindowRecord = LinuxWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid_only, &cfg, 1.0),
        is_wayland: false,
        display: 0,
        window: 0,
        gc: 0,
        visual: 0,
        depth: 24,
        wm_delete_atom: 0,
        revealed: false,
        mit_shm_available: false,
        wayland_vulkan_wsi: false,
        xlib_vulkan_wsi: false,
        wl_compositor: 0,
        wl_shm: 0,
        wl_surface_version: 0,
        wayland_output_refresh_milli_hz: 0,
        wayland_presentation_time_ns: 0,
        wayland_frame_callback_pending: false,
        presentation_mode: LinuxPresentationMode::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: LinuxPresentTelemetry::default(),
        wayland_shm: None,
        egl_gles: None,
        xdg_wm_base: 0,
        xdg_surface: 0,
        xdg_toplevel: 0,
        xdg_state: None,
        pointer_locked: false,
        pointer_lock_center: (0, 0),
    };
    let _: Option<LinuxWindowRecord> = linux_no_pipe.get_mut_windows().insert(wid_only, rec_only);
    assert!(
        linux_no_pipe
            .apply_command(WindowCommand::Close(wid_only))
            .is_ok()
    );
    assert_eq!(linux_no_pipe.get_wake_read_fd(), -1);
    assert_eq!(linux_no_pipe.get_wake_write_fd(), -1);
}

#[cfg(target_os = "linux")]
fn make_headless_linux_record(wid: WindowId, is_wayland: bool) -> LinuxWindowRecord {
    let cfg: WindowConfig = WindowConfig::default();
    LinuxWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid, &cfg, 1.0),
        is_wayland,
        display: 0,
        window: 0,
        gc: 0,
        visual: 0,
        depth: 24,
        wm_delete_atom: 0,
        revealed: false,
        mit_shm_available: false,
        wayland_vulkan_wsi: false,
        xlib_vulkan_wsi: false,
        wl_compositor: 0,
        wl_shm: 0,
        wl_surface_version: 0,
        wayland_output_refresh_milli_hz: 0,
        wayland_presentation_time_ns: 0,
        wayland_frame_callback_pending: false,
        presentation_mode: LinuxPresentationMode::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: LinuxPresentTelemetry::default(),
        wayland_shm: None,
        egl_gles: None,
        xdg_wm_base: 0,
        xdg_surface: 0,
        xdg_toplevel: 0,
        xdg_state: None,
        pointer_locked: false,
        pointer_lock_center: (0, 0),
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_shm_ring_tracks_per_slot_dirty_rects_and_commit_failure() {
    struct RingOps {
        next_handle: usize,
        fail_next_commit: bool,
    }
    impl WaylandShmCommitOps for RingOps {
        fn create_pool_and_buffer(
            &mut self,
            desc: WaylandShmBufferDescriptor,
        ) -> Result<(usize, usize), PlatformError> {
            assert!(desc.get_fd() >= 0 && desc.get_size() > 0);
            let Self { next_handle, .. } = self;
            let pool: usize = *next_handle;
            let buffer: usize = *next_handle + 1;
            *next_handle += 2;
            Ok((pool, buffer))
        }
        fn attach_damage_commit_flush(
            &mut self,
            _buffer: usize,
            _damage_rects: &[(i32, i32, i32, i32)],
        ) -> Result<(), PlatformError> {
            let Self {
                fail_next_commit, ..
            } = self;
            if *fail_next_commit {
                *fail_next_commit = false;
                return Err(PlatformError::SurfaceError("mock commit fail".to_string()));
            }
            Ok(())
        }
        fn dispatch_pending(&mut self) -> Result<(), PlatformError> {
            Ok(())
        }
        fn destroy_pool_and_buffer(&mut self, _pool: usize, _buffer: usize) {}
    }
    let mut ops: RingOps = RingOps {
        next_handle: 10,
        fail_next_commit: false,
    };
    let mut swapchain: WaylandShmSwapchain =
        WaylandShmSwapchain::with_ring_slots(WL_SHM_FORMAT_XRGB8888, 3);
    let fb: Framebuffer = Framebuffer::allocate(16, 16);
    for _ in 0..3usize {
        let _: LinuxPresentTelemetry = swapchain
            .present_framebuffer(&fb, DamageRegion::full(), &mut ops)
            .unwrap();
    }
    for slot in 0..3usize {
        swapchain.release_slot(slot);
    }
    let mut d0: DamageRegion = DamageRegion::default();
    d0.add_rect(Rect::new(0.0, 0.0, 2.0, 2.0));
    let mut d1: DamageRegion = DamageRegion::default();
    d1.add_rect(Rect::new(8.0, 8.0, 2.0, 2.0));
    let _: LinuxPresentTelemetry = swapchain.present_framebuffer(&fb, d0, &mut ops).unwrap();
    let _: LinuxPresentTelemetry = swapchain.present_framebuffer(&fb, d1, &mut ops).unwrap();
    assert_eq!(swapchain.slots[2].pending_dirty_rects.len(), 2);
    let tel2: LinuxPresentTelemetry = swapchain.present_framebuffer(&fb, d0, &mut ops).unwrap();
    assert_eq!(tel2.get_committed_buffer_slot(), 2);
    assert!(swapchain.slots[2].pending_dirty_rects.is_empty());
    assert_eq!(swapchain.slots[0].pending_dirty_rects.len(), 2);
    assert_eq!(swapchain.slots[1].pending_dirty_rects.len(), 1);
    swapchain.release_slot(0);
    ops.fail_next_commit = true;
    assert!(swapchain.present_framebuffer(&fb, d0, &mut ops).is_err());
    assert!(!swapchain.slots[0].has_full_copy);
    assert!(swapchain.slots[0].pending_dirty_rects.is_empty());
    let retry: LinuxPresentTelemetry = swapchain.present_framebuffer(&fb, d0, &mut ops).unwrap();
    assert_eq!(retry.get_upload_bytes(), 16 * 16 * 4);
    assert!(swapchain.slots[0].has_full_copy);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_shm_ring_overflow_resets_stale_slot_to_full_copy() {
    struct NoopOps {
        next_handle: usize,
    }
    impl WaylandShmCommitOps for NoopOps {
        fn create_pool_and_buffer(
            &mut self,
            _desc: WaylandShmBufferDescriptor,
        ) -> Result<(usize, usize), PlatformError> {
            let Self { next_handle } = self;
            let pool: usize = *next_handle;
            let buffer: usize = *next_handle + 1;
            *next_handle += 2;
            Ok((pool, buffer))
        }
        fn attach_damage_commit_flush(
            &mut self,
            _buffer: usize,
            _damage_rects: &[(i32, i32, i32, i32)],
        ) -> Result<(), PlatformError> {
            Ok(())
        }
        fn dispatch_pending(&mut self) -> Result<(), PlatformError> {
            Ok(())
        }
        fn destroy_pool_and_buffer(&mut self, _pool: usize, _buffer: usize) {}
    }
    let mut ops: NoopOps = NoopOps { next_handle: 100 };
    let mut swapchain: WaylandShmSwapchain =
        WaylandShmSwapchain::with_ring_slots(WL_SHM_FORMAT_XRGB8888, 3);
    let fb: Framebuffer = Framebuffer::allocate(16, 16);
    for _ in 0..3usize {
        let _: LinuxPresentTelemetry = swapchain
            .present_framebuffer(&fb, DamageRegion::full(), &mut ops)
            .unwrap();
    }
    let mut patch: DamageRegion = DamageRegion::default();
    patch.add_rect(Rect::new(0.0, 0.0, 2.0, 2.0));
    for step in 0..66usize {
        swapchain.release_slot(step % 2);
        let _: LinuxPresentTelemetry = swapchain.present_framebuffer(&fb, patch, &mut ops).unwrap();
    }
    assert!(!swapchain.slots[2].has_full_copy);
    assert!(swapchain.slots[2].pending_dirty_rects.is_empty());
    swapchain.release_slot(2);
    let tel: LinuxPresentTelemetry = swapchain.present_framebuffer(&fb, patch, &mut ops).unwrap();
    assert_eq!(tel.get_committed_buffer_slot(), 2);
    assert_eq!(tel.get_upload_bytes(), 16 * 16 * 4);
    assert!(swapchain.slots[2].has_full_copy);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_cursor_shapes_and_dispatch_handle_missing_and_mock_syms() {
    let all: [CursorIcon; 14] = [
        CursorIcon::Default,
        CursorIcon::Pointer,
        CursorIcon::Text,
        CursorIcon::Crosshair,
        CursorIcon::Move,
        CursorIcon::NotAllowed,
        CursorIcon::EwResize,
        CursorIcon::NsResize,
        CursorIcon::ColResize,
        CursorIcon::RowResize,
        CursorIcon::EResize,
        CursorIcon::WResize,
        CursorIcon::Grab,
        CursorIcon::Grabbing,
    ];
    for cursor in all {
        assert_eq!(
            linux_x11_cursor_shape(cursor).is_none(),
            cursor == CursorIcon::Default
        );
    }
    linux_x11_set_cursor(0, 0, CursorIcon::ColResize);
    let empty: LinuxX11Syms = LinuxX11Syms::default();
    linux_x11_set_cursor_with_syms(&empty, 1, 7, CursorIcon::Pointer);
    linux_x11_set_cursor_with_syms(&empty, 1, 7, CursorIcon::Default);
    static RETURN_ZERO: AtomicBool = AtomicBool::new(true);
    static COUNTS: [AtomicUsize; 5] = [const { AtomicUsize::new(0) }; 5];
    unsafe extern "C" fn mock_create(_dpy: *mut c_void, shape: u32) -> u64 {
        let _: usize = COUNTS[0].fetch_add(1, Ordering::AcqRel);
        if RETURN_ZERO.swap(false, Ordering::AcqRel) {
            0
        } else {
            u64::from(shape)
        }
    }
    unsafe extern "C" fn mock_define(_dpy: *mut c_void, _win: u64, _cur: u64) -> i32 {
        let _: usize = COUNTS[1].fetch_add(1, Ordering::AcqRel);
        0
    }
    unsafe extern "C" fn mock_undef(_dpy: *mut c_void, _win: u64) -> i32 {
        let _: usize = COUNTS[2].fetch_add(1, Ordering::AcqRel);
        0
    }
    unsafe extern "C" fn mock_free(_dpy: *mut c_void, _cur: u64) -> i32 {
        let _: usize = COUNTS[3].fetch_add(1, Ordering::AcqRel);
        0
    }
    unsafe extern "C" fn mock_flush(_dpy: *mut c_void) -> i32 {
        let _: usize = COUNTS[4].fetch_add(1, Ordering::AcqRel);
        0
    }
    let syms: LinuxX11Syms = LinuxX11Syms {
        create_font_cursor: mock_create as *const () as usize,
        define_cursor: mock_define as *const () as usize,
        undefine_cursor: mock_undef as *const () as usize,
        free_cursor: mock_free as *const () as usize,
        flush: mock_flush as *const () as usize,
        ..LinuxX11Syms::default()
    };
    linux_x11_set_cursor_with_syms(&syms, 1, 7, CursorIcon::Pointer);
    linux_x11_set_cursor_with_syms(&syms, 1, 7, CursorIcon::RowResize);
    linux_x11_set_cursor_with_syms(&syms, 1, 7, CursorIcon::Default);
    assert_eq!(COUNTS[0].load(Ordering::Acquire), 2);
    assert_eq!(COUNTS[1].load(Ordering::Acquire), 1);
    assert_eq!(COUNTS[2].load(Ordering::Acquire), 1);
    assert_eq!(COUNTS[3].load(Ordering::Acquire), 1);
    assert_eq!(COUNTS[4].load(Ordering::Acquire), 3);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_platform_set_cursor_and_drop_teardown_are_headless_safe() {
    let mut linux: LinuxPlatform = LinuxPlatform::default();
    let missing: WindowId = WindowId::new(999);
    assert!(
        linux
            .apply_command(WindowCommand::SetCursor(missing, CursorIcon::Pointer))
            .is_err()
    );
    let wid_x11: WindowId = WindowId::new(301);
    let wid_wl: WindowId = WindowId::new(302);
    let _: Option<LinuxWindowRecord> = linux
        .get_mut_windows()
        .insert(wid_x11, make_headless_linux_record(wid_x11, false));
    let _: Option<LinuxWindowRecord> = linux
        .get_mut_windows()
        .insert(wid_wl, make_headless_linux_record(wid_wl, true));
    assert!(
        linux
            .apply_command(WindowCommand::SetCursor(wid_x11, CursorIcon::ColResize))
            .is_ok()
    );
    assert!(
        linux
            .apply_command(WindowCommand::SetCursor(wid_wl, CursorIcon::Grab))
            .is_ok()
    );
    drop(linux);
    let linux_empty: LinuxPlatform = LinuxPlatform::default();
    drop(linux_empty);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_ime_context_bg_color_and_deferred_fullscreen_coverage() {
    let _ime_test_guard: MutexGuard<'_, ()> = MACOS_IME_TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison: PoisonError<MutexGuard<'_, ()>>| poison.into_inner());
    unsafe extern "C" {
        fn objc_msgSend();
        fn class_getMethodImplementation(cls: *mut c_void, name: *mut c_void) -> *const c_void;
    }
    static COV2_STYLE_MASK: AtomicUsize = AtomicUsize::new(15);
    static COV2_WIN_VIEW_PTR: AtomicUsize = AtomicUsize::new(0);
    static COV2_VIEW_WIN_PTR: AtomicUsize = AtomicUsize::new(0);
    static COV2_VIEW_CTX_PTR: AtomicUsize = AtomicUsize::new(0);
    static COV2_VIEW_W_BITS: AtomicU64 = AtomicU64::new(800.0f64.to_bits());
    static COV2_VIEW_H_BITS: AtomicU64 = AtomicU64::new(600.0f64.to_bits());
    static COV2_NOTIF_OBJ_PTR: AtomicUsize = AtomicUsize::new(0);
    static COV2_ACTIVATE_CALLS: AtomicUsize = AtomicUsize::new(0);
    static COV2_INVALIDATE_CALLS: AtomicUsize = AtomicUsize::new(0);
    static COV2_ZOOM_CALLS: AtomicUsize = AtomicUsize::new(0);
    static COV2_TOGGLE_FS_CALLS: AtomicUsize = AtomicUsize::new(0);
    static COV2_BG_SET_CALLS: AtomicUsize = AtomicUsize::new(0);
    static COV2_OPAQUE_SET_CALLS: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn cov2_win_style_mask(_s: *mut c_void, _c: *mut c_void) -> usize {
        COV2_STYLE_MASK.load(Ordering::Acquire)
    }
    unsafe extern "C" fn cov2_win_scale(_s: *mut c_void, _c: *mut c_void) -> f64 {
        2.0
    }
    unsafe extern "C" fn cov2_win_null(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn cov2_win_content_view(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        COV2_WIN_VIEW_PTR.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn cov2_win_frame(_s: *mut c_void, _c: *mut c_void) -> CgRect {
        CgRect {
            origin: CgPoint { x: 40.0, y: 50.0 },
            size: CgSize {
                width: 800.0,
                height: 600.0,
            },
        }
    }
    unsafe extern "C" fn cov2_win_rect_to_screen(
        _s: *mut c_void,
        _c: *mut c_void,
        rect: CgRect,
    ) -> CgRect {
        CgRect {
            origin: CgPoint {
                x: rect.origin.x + 40.0,
                y: rect.origin.y + 50.0,
            },
            size: rect.size,
        }
    }
    unsafe extern "C" fn cov2_win_make_first(
        _s: *mut c_void,
        _c: *mut c_void,
        _r: *mut c_void,
    ) -> i8 {
        1
    }
    unsafe extern "C" fn cov2_win_void_usize(_s: *mut c_void, _c: *mut c_void, _v: usize) {}
    unsafe extern "C" fn cov2_win_void_bool(_s: *mut c_void, _c: *mut c_void, _v: i8) {}
    unsafe extern "C" fn cov2_win_set_opaque(_s: *mut c_void, _c: *mut c_void, _v: i8) {
        COV2_OPAQUE_SET_CALLS.fetch_add(1, Ordering::Relaxed);
    }
    unsafe extern "C" fn cov2_win_set_bg(
        _s: *mut c_void,
        _c: *mut c_void,
        _col: *mut c_void,
    ) -> *mut c_void {
        COV2_BG_SET_CALLS.fetch_add(1, Ordering::Relaxed);
        null_mut()
    }
    unsafe extern "C" fn cov2_win_zoom(
        _s: *mut c_void,
        _c: *mut c_void,
        _arg: *mut c_void,
    ) -> *mut c_void {
        COV2_ZOOM_CALLS.fetch_add(1, Ordering::Relaxed);
        null_mut()
    }
    unsafe extern "C" fn cov2_win_toggle_fs(
        _s: *mut c_void,
        _c: *mut c_void,
        _arg: *mut c_void,
    ) -> *mut c_void {
        COV2_TOGGLE_FS_CALLS.fetch_add(1, Ordering::Relaxed);
        null_mut()
    }
    unsafe extern "C" fn cov2_win_set_title(
        _s: *mut c_void,
        _c: *mut c_void,
        _t: *mut c_void,
    ) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn cov2_win_set_frame(_s: *mut c_void, _c: *mut c_void, _r: CgRect, _d: i8) {}
    unsafe extern "C" fn cov2_view_bounds(_s: *mut c_void, _c: *mut c_void) -> CgRect {
        CgRect {
            origin: CgPoint { x: 0.0, y: 0.0 },
            size: CgSize {
                width: f64::from_bits(COV2_VIEW_W_BITS.load(Ordering::Acquire)),
                height: f64::from_bits(COV2_VIEW_H_BITS.load(Ordering::Acquire)),
            },
        }
    }
    unsafe extern "C" fn cov2_view_convert_rect(
        _s: *mut c_void,
        _c: *mut c_void,
        rect: CgRect,
        _to: *mut c_void,
    ) -> CgRect {
        rect
    }
    unsafe extern "C" fn cov2_view_window(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        COV2_VIEW_WIN_PTR.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn cov2_view_input_ctx(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        COV2_VIEW_CTX_PTR.load(Ordering::Acquire) as *mut c_void
    }
    unsafe extern "C" fn cov2_ctx_activate(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        COV2_ACTIVATE_CALLS.fetch_add(1, Ordering::Relaxed);
        null_mut()
    }
    unsafe extern "C" fn cov2_ctx_invalidate(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        COV2_INVALIDATE_CALLS.fetch_add(1, Ordering::Relaxed);
        null_mut()
    }
    unsafe extern "C" fn cov2_ctx_discard(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn cov2_notif_object(_s: *mut c_void, _c: *mut c_void) -> *mut c_void {
        COV2_NOTIF_OBJ_PTR.load(Ordering::Acquire) as *mut c_void
    }
    COV2_STYLE_MASK.store(15, Ordering::Release);
    COV2_VIEW_W_BITS.store(800.0f64.to_bits(), Ordering::Release);
    COV2_VIEW_H_BITS.store(600.0f64.to_bits(), Ordering::Release);
    COV2_ACTIVATE_CALLS.store(0, Ordering::Release);
    COV2_INVALIDATE_CALLS.store(0, Ordering::Release);
    COV2_ZOOM_CALLS.store(0, Ordering::Release);
    COV2_TOGGLE_FS_CALLS.store(0, Ordering::Release);
    COV2_BG_SET_CALLS.store(0, Ordering::Release);
    COV2_OPAQUE_SET_CALLS.store(0, Ordering::Release);
    macos_with_autorelease_pool(|| {
        let super_obj: *mut c_void = objc_class("NSObject\0");
        let win_cls: *mut c_void = if !objc_class("EuvImeCov2MockWin\0").is_null() {
            objc_class("EuvImeCov2MockWin\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvImeCov2MockWin".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("styleMask\0"),
                    cov2_win_style_mask as *const c_void,
                    c"Q@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setStyleMask:\0"),
                    cov2_win_void_usize as *const c_void,
                    c"v@:Q".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("backingScaleFactor\0"),
                    cov2_win_scale as *const c_void,
                    c"d@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("screen\0"),
                    cov2_win_null as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("contentView\0"),
                    cov2_win_content_view as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("frame\0"),
                    cov2_win_frame as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("convertRectToScreen:\0"),
                    cov2_win_rect_to_screen as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:{CGRect={CGPoint=dd}{CGSize=dd}}".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("makeFirstResponder:\0"),
                    cov2_win_make_first as *const c_void,
                    c"c@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setTitlebarAppearsTransparent:\0"),
                    cov2_win_void_bool as *const c_void,
                    c"v@:c".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setTitleVisibility:\0"),
                    cov2_win_void_usize as *const c_void,
                    c"v@:q".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setTitle:\0"),
                    cov2_win_set_title as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setFrame:display:\0"),
                    cov2_win_set_frame as *const c_void,
                    c"v@:{CGRect={CGPoint=dd}{CGSize=dd}}c".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setBackgroundColor:\0"),
                    cov2_win_set_bg as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("makeKeyAndOrderFront:\0"),
                    cov2_win_set_title as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("setOpaque:\0"),
                    cov2_win_set_opaque as *const c_void,
                    c"v@:c".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("zoom:\0"),
                    cov2_win_zoom as *const c_void,
                    c"v@:@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("toggleFullScreen:\0"),
                    cov2_win_toggle_fs as *const c_void,
                    c"v@:@".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let view_cls: *mut c_void = if !objc_class("EuvImeCov2MockView\0").is_null() {
            objc_class("EuvImeCov2MockView\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvImeCov2MockView".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("bounds\0"),
                    cov2_view_bounds as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("convertRect:toView:\0"),
                    cov2_view_convert_rect as *const c_void,
                    c"{CGRect={CGPoint=dd}{CGSize=dd}}@:{CGRect={CGPoint=dd}{CGSize=dd}}@".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("window\0"),
                    cov2_view_window as *const c_void,
                    c"@@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("inputContext\0"),
                    cov2_view_input_ctx as *const c_void,
                    c"@@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let ctx_cls: *mut c_void = if !objc_class("EuvImeCov2MockCtx\0").is_null() {
            objc_class("EuvImeCov2MockCtx\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvImeCov2MockCtx".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("activate\0"),
                    cov2_ctx_activate as *const c_void,
                    c"v@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("invalidateCharacterCoordinates\0"),
                    cov2_ctx_invalidate as *const c_void,
                    c"v@:".as_ptr(),
                );
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("discardMarkedText\0"),
                    cov2_ctx_discard as *const c_void,
                    c"v@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let notif_cls: *mut c_void = if !objc_class("EuvImeCov2MockNotif\0").is_null() {
            objc_class("EuvImeCov2MockNotif\0")
        } else {
            unsafe {
                let c: *mut c_void =
                    objc_allocateClassPair(super_obj, c"EuvImeCov2MockNotif".as_ptr(), 0);
                let _: i8 = class_addMethod(
                    c,
                    objc_sel("object\0"),
                    cov2_notif_object as *const c_void,
                    c"@@:".as_ptr(),
                );
                objc_registerClassPair(c);
                c
            }
        };
        let mock_win: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(win_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_view: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(view_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_ctx: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(ctx_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let mock_notif: *mut c_void = objc_send_ptr0(
            objc_send_ptr0(notif_cls, objc_sel("alloc\0")),
            objc_sel("init\0"),
        );
        let layer_cls: *mut c_void = objc_class("CAMetalLayer\0");
        let metal_layer: *mut c_void = objc_send_ptr0(layer_cls, objc_sel("layer\0"));
        COV2_WIN_VIEW_PTR.store(0, Ordering::Release);
        COV2_VIEW_WIN_PTR.store(mock_win as usize, Ordering::Release);
        COV2_VIEW_CTX_PTR.store(mock_ctx as usize, Ordering::Release);
        unsafe {
            macos_delegate_did_move(null_mut(), null_mut(), null_mut());
            COV2_NOTIF_OBJ_PTR.store(0, Ordering::Release);
            macos_delegate_did_move(null_mut(), null_mut(), mock_notif);
            COV2_NOTIF_OBJ_PTR.store(mock_win as usize, Ordering::Release);
            macos_delegate_did_move(null_mut(), null_mut(), mock_notif);
            assert_eq!(COV2_INVALIDATE_CALLS.load(Ordering::Relaxed), 0);
            COV2_WIN_VIEW_PTR.store(mock_view as usize, Ordering::Release);
            macos_delegate_did_move(null_mut(), null_mut(), mock_notif);
            assert_eq!(COV2_INVALIDATE_CALLS.load(Ordering::Relaxed), 1);
        }
        macos_apply_window_background_color(0, 0, COLOR_WHITE);
        assert_eq!(COV2_BG_SET_CALLS.load(Ordering::Relaxed), 0);
        macos_apply_window_background_color(
            mock_win as usize,
            metal_layer as usize,
            Color::rgba(20, 30, 40, 255),
        );
        macos_apply_window_background_color(mock_win as usize, 0, Color::rgba(20, 30, 40, 128));
        assert_eq!(COV2_BG_SET_CALLS.load(Ordering::Relaxed), 2);
        assert_eq!(COV2_OPAQUE_SET_CALLS.load(Ordering::Relaxed), 2);
        macos_set_ime_state(0, 0, false, Rect::default());
        macos_set_ime_state(
            mock_win as usize,
            mock_view as usize,
            true,
            Rect::new(10.0, 20.0, 2.0, 18.0),
        );
        assert_eq!(COV2_ACTIVATE_CALLS.load(Ordering::Relaxed), 1);
        assert_eq!(COV2_INVALIDATE_CALLS.load(Ordering::Relaxed), 2);
        macos_set_ime_state(
            mock_win as usize,
            mock_view as usize,
            true,
            Rect::new(10.0, 20.0, 2.0, 18.0),
        );
        assert_eq!(COV2_ACTIVATE_CALLS.load(Ordering::Relaxed), 1);
        assert_eq!(COV2_INVALIDATE_CALLS.load(Ordering::Relaxed), 2);
        macos_set_ime_state(
            mock_win as usize,
            mock_view as usize,
            true,
            Rect::new(28.0, 20.0, 2.0, 18.0),
        );
        assert_eq!(COV2_ACTIVATE_CALLS.load(Ordering::Relaxed), 1);
        assert_eq!(COV2_INVALIDATE_CALLS.load(Ordering::Relaxed), 3);
        macos_sync_ime_context(0, "ignored", 0, 0);
        macos_sync_ime_context((mock_win as usize).wrapping_add(16), "ignored", 0, 0);
        macos_sync_ime_context(mock_win as usize, "ab好😀", 2, 1);
        macos_sync_ime_context(mock_win as usize, "ab好😀", 2, 1);
        let ime_cls: *mut c_void = macos_ime_view_class();
        let ime_view: *mut c_void = unsafe {
            let alloc_v: *mut c_void = objc_send_ptr0(ime_cls, objc_sel("alloc\0"));
            let init_f: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) -> *mut c_void =
                transmute(objc_msgSend as *const ());
            init_f(
                alloc_v,
                objc_sel("initWithFrame:\0"),
                CgRect {
                    origin: CgPoint { x: 0.0, y: 0.0 },
                    size: CgSize {
                        width: 800.0,
                        height: 600.0,
                    },
                },
            )
        };
        unsafe {
            let attr_f: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                NsRange,
                *mut NsRange,
            ) -> *mut c_void = transmute(objc_msgSend as *const ());
            let mark_f: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                NsRange,
                NsRange,
            ) = transmute(objc_msgSend as *const ());
            let ins_f: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, NsRange) =
                transmute(objc_msgSend as *const ());
            let mut actual: NsRange = NsRange {
                location: 0,
                length: 0,
            };
            let oob: *mut c_void = attr_f(
                ime_view,
                objc_sel("attributedSubstringForProposedRange:actualRange:\0"),
                NsRange {
                    location: MACOS_NS_NOT_FOUND,
                    length: 1,
                },
                &mut actual,
            );
            assert!(oob.is_null());
            assert_eq!(actual.location, MACOS_NS_NOT_FOUND);
            assert_eq!(actual.length, 0);
            let sub1: *mut c_void = attr_f(
                ime_view,
                objc_sel("attributedSubstringForProposedRange:actualRange:\0"),
                NsRange {
                    location: 1,
                    length: 2,
                },
                &mut actual,
            );
            assert!(!sub1.is_null());
            assert_eq!(macos_extract_ns_text(sub1), "b好");
            assert_eq!(actual.location, 1);
            assert_eq!(actual.length, 2);
            mark_f(
                ime_view,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                macos_ns_string("拼"),
                NsRange {
                    location: MACOS_NS_NOT_FOUND,
                    length: 0,
                },
                NsRange {
                    location: MACOS_NS_NOT_FOUND,
                    length: 0,
                },
            );
            let sub2: *mut c_void = attr_f(
                ime_view,
                objc_sel("attributedSubstringForProposedRange:actualRange:\0"),
                NsRange {
                    location: 1,
                    length: 3,
                },
                &mut actual,
            );
            assert!(!sub2.is_null());
            assert_eq!(macos_extract_ns_text(sub2), "b拼好");
            let first_imp: *const c_void = class_getMethodImplementation(
                ime_cls,
                objc_sel("firstRectForCharacterRange:actualRange:\0"),
            );
            let first_f: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                NsRange,
                *mut NsRange,
            ) -> CgRect = transmute(first_imp);
            let r_null: CgRect = first_f(
                null_mut(),
                null_mut(),
                NsRange {
                    location: MACOS_NS_NOT_FOUND,
                    length: 0,
                },
                &mut actual,
            );
            assert_eq!(actual.location, 2);
            assert_eq!(actual.length, 1);
            assert!((r_null.origin.x - 68.0).abs() < 0.01);
            let r_view: CgRect = first_f(
                mock_view,
                null_mut(),
                NsRange {
                    location: 0,
                    length: 1,
                },
                null_mut(),
            );
            assert!((r_view.origin.x - 68.0).abs() < 0.01);
            let _: *mut c_void = objc_send_ptr0(ime_view, objc_sel("unmarkText\0"));
            mark_f(
                ime_view,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                macos_ns_string("abc"),
                NsRange {
                    location: 0,
                    length: MACOS_NS_NOT_FOUND,
                },
                NsRange {
                    location: MACOS_NS_NOT_FOUND,
                    length: 0,
                },
            );
            let _: *mut c_void = objc_send_ptr0(ime_view, objc_sel("unmarkText\0"));
            macos_sync_ime_context(mock_win as usize, "cafe", 4, 0);
            ins_f(
                ime_view,
                objc_sel("insertText:replacementRange:\0"),
                macos_ns_string("é"),
                NsRange {
                    location: 3,
                    length: 1,
                },
            );
            macos_sync_ime_context(mock_win as usize, "", 0, 0);
            ins_f(
                ime_view,
                objc_sel("insertText:replacementRange:\0"),
                macos_ns_string("z"),
                NsRange {
                    location: 0,
                    length: 2,
                },
            );
        }
        let mut mac_plat: MacOsPlatform = MacOsPlatform::default();
        let wid: WindowId = WindowId::new(88);
        let zero_wid: WindowId = WindowId::new(89);
        let missing_wid: WindowId = WindowId::new(90);
        let mut w_cfg: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = w_cfg.set_visible(false).set_decorations(true);
        let mut w_state: WindowState = WindowState::from_config(wid, &w_cfg, 2.0);
        let _: &mut WindowState = w_state.set_safe_area(SafeAreaInsets::new(28.0, 0.0, 0.0, 0.0));
        let _: Option<MacOsWindowRecord> = mac_plat.get_mut_windows().insert(
            wid,
            MacOsWindowRecord {
                config: w_cfg.clone(),
                state: w_state,
                ns_window: mock_win as usize,
                ns_view: mock_view as usize,
                metal_layer: metal_layer as usize,
                ns_delegate: 0,
                revealed: false,
                pointer_inside: false,
                pointer_locked: false,
                last_screen_ptr: 0,
                saved_windowed_frame: None,
                saved_style_mask: 0,
                presentation_path: MacOsPresentationPath::GpuDirect,
                cpu_mirror_active: false,
                last_telemetry: MacOsPresentTelemetry::default(),
                metal_driver: None,
                cached_glyph_atlas: (0, 0, 0),
                cached_image_atlas: (0, 0, 0),
            },
        );
        let _: Option<MacOsWindowRecord> = mac_plat.get_mut_windows().insert(
            zero_wid,
            MacOsWindowRecord {
                config: w_cfg.clone(),
                state: WindowState::from_config(zero_wid, &w_cfg, 2.0),
                ns_window: 0,
                ns_view: 0,
                metal_layer: 0,
                ns_delegate: 0,
                revealed: false,
                pointer_inside: false,
                pointer_locked: false,
                last_screen_ptr: 0,
                saved_windowed_frame: None,
                saved_style_mask: 0,
                presentation_path: MacOsPresentationPath::GpuDirect,
                cpu_mirror_active: false,
                last_telemetry: MacOsPresentTelemetry::default(),
                metal_driver: None,
                cached_glyph_atlas: (0, 0, 0),
                cached_image_atlas: (0, 0, 0),
            },
        );
        let mut drained_events: Vec<WindowEvent> = Vec::new();
        macos_drain_pending_ime_events(mac_plat.get_windows(), &mut drained_events);
        let bs_count: usize = drained_events
            .iter()
            .filter(|ev: &&WindowEvent| {
                matches!(ev, WindowEvent::KeyDown(_, ke) if ke.get_code() == KeyCode::Backspace)
            })
            .count();
        assert_eq!(bs_count, 3);
        assert!(drained_events.iter().any(|ev: &WindowEvent| {
            matches!(ev, WindowEvent::Ime(_, ImeEvent::Commit(txt)) if txt == "拼")
        }));
        assert!(drained_events.iter().any(|ev: &WindowEvent| {
            matches!(ev, WindowEvent::Ime(_, ImeEvent::Commit(txt)) if txt == "é")
        }));
        mac_plat.set_window_background_color(missing_wid, COLOR_WHITE);
        mac_plat.set_window_background_color(wid, Color::rgb(10, 20, 30));
        assert_eq!(COV2_BG_SET_CALLS.load(Ordering::Relaxed), 3);
        mac_plat.sync_ime_context(missing_wid, "x", 0, 0);
        mac_plat.sync_ime_context(wid, "hi", 1, 0);
        assert!(
            mac_plat
                .apply_command_or_defer_modal(WindowCommand::ToggleMaximize(missing_wid))
                .is_err()
        );
        assert!(
            mac_plat
                .apply_command_or_defer_modal(WindowCommand::ToggleMaximize(zero_wid))
                .unwrap()
                .is_none()
        );
        let zoom_tok: (WindowId, NativeModalToken) = mac_plat
            .apply_command_or_defer_modal(WindowCommand::ToggleMaximize(wid))
            .unwrap()
            .unwrap();
        assert_eq!(zoom_tok.0, wid);
        assert!(
            mac_plat
                .apply_command_or_defer_modal(WindowCommand::SetCursor(wid, CursorIcon::Pointer))
                .unwrap()
                .is_none()
        );
        COV2_VIEW_W_BITS.store(1024.0f64.to_bits(), Ordering::Release);
        COV2_VIEW_H_BITS.store(768.0f64.to_bits(), Ordering::Release);
        let _: Option<(WindowId, NativeModalToken)> = mac_plat
            .apply_command_or_defer_modal(WindowCommand::SetFullscreen(
                wid,
                FullscreenMode::Borderless,
            ))
            .unwrap();
        let enter_fs_tok: (WindowId, NativeModalToken) = mac_plat
            .apply_command_or_defer_modal(WindowCommand::SetFullscreen(
                wid,
                FullscreenMode::Exclusive,
            ))
            .unwrap()
            .unwrap();
        let _: () = mac_plat
            .apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Exclusive))
            .unwrap();
        COV2_STYLE_MASK.store(15 | NS_WINDOW_STYLE_FULLSCREEN, Ordering::Release);
        let exit_fs_tok: (WindowId, NativeModalToken) = mac_plat
            .apply_command_or_defer_modal(WindowCommand::SetFullscreen(
                wid,
                FullscreenMode::Windowed,
            ))
            .unwrap()
            .unwrap();
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.get_mut_state()
                .set_fullscreen(FullscreenMode::Exclusive);
        }
        let _: () = mac_plat
            .apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Windowed))
            .unwrap();
        COV2_STYLE_MASK.store(15, Ordering::Release);
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.set_saved_windowed_frame(Some(CgRect {
                origin: CgPoint { x: 40.0, y: 50.0 },
                size: CgSize {
                    width: 800.0,
                    height: 600.0,
                },
            }));
            rec.set_saved_style_mask(15);
            let _: &mut WindowState = rec.get_mut_state().set_safe_area(SafeAreaInsets::default());
        }
        let _: () = mac_plat
            .apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Windowed))
            .unwrap();
        let native_win_cls_a: *mut c_void = macos_native_window_class();
        let native_win_cls_b: *mut c_void = macos_native_window_class();
        assert!(!native_win_cls_a.is_null());
        assert_eq!(native_win_cls_a, native_win_cls_b);
        let key_imp: *mut c_void = objc_send_ptr1(
            native_win_cls_a,
            objc_sel("instanceMethodForSelector:\0"),
            objc_sel("canBecomeKeyWindow\0"),
        );
        assert!(!key_imp.is_null());
        let yes_res: i8 = unsafe {
            let f: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i8 = transmute(key_imp);
            f(null_mut(), objc_sel("canBecomeKeyWindow\0"))
        };
        assert_eq!(yes_res, 1);
        COV2_STYLE_MASK.store(NS_WINDOW_STYLE_BORDERLESS, Ordering::Release);
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.set_saved_windowed_frame(Some(CgRect {
                origin: CgPoint { x: 20.0, y: 20.0 },
                size: CgSize {
                    width: 720.0,
                    height: 540.0,
                },
            }));
            rec.set_saved_style_mask(NS_WINDOW_STYLE_BORDERLESS);
        }
        let _: () = mac_plat
            .apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Windowed))
            .unwrap();
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.set_saved_windowed_frame(None);
        }
        let _: () = mac_plat
            .apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Windowed))
            .unwrap();
        if let Some(rec) = mac_plat.get_mut_windows().get_mut(&wid) {
            rec.get_mut_config().set_decorations(false);
            rec.get_mut_config().set_resizable(false);
            rec.set_saved_windowed_frame(None);
        }
        let _: () = mac_plat
            .apply_command(WindowCommand::SetFullscreen(wid, FullscreenMode::Windowed))
            .unwrap();
        let zero_wid: WindowId = WindowId::new(9888);
        let zero_cfg: WindowConfig = WindowConfig::default();
        let zero_state: WindowState = WindowState::from_config(zero_wid, &zero_cfg, 1.0);
        let _: Option<MacOsWindowRecord> = mac_plat.get_mut_windows().insert(
            zero_wid,
            MacOsWindowRecord {
                config: zero_cfg,
                state: zero_state,
                ns_window: 0,
                ns_view: 0,
                metal_layer: 0,
                ns_delegate: 0,
                revealed: false,
                pointer_inside: false,
                pointer_locked: false,
                last_screen_ptr: 0,
                saved_windowed_frame: None,
                saved_style_mask: 0,
                presentation_path: MacOsPresentationPath::GpuDirect,
                cpu_mirror_active: false,
                last_telemetry: MacOsPresentTelemetry::default(),
                metal_driver: None,
                cached_glyph_atlas: (0, 0, 0),
                cached_image_atlas: (0, 0, 0),
            },
        );
        let _: () = mac_plat
            .apply_command(WindowCommand::SetFullscreen(
                zero_wid,
                FullscreenMode::Windowed,
            ))
            .unwrap();
        let fs_insets: SafeAreaInsets = macos_fullscreen_safe_area_for_window(mock_win);
        assert!(fs_insets.get_top() >= MACOS_FULLSCREEN_MIN_TOP_INSET);
        macos_dispatch_retained_modal_events(&[
            zoom_tok.1,
            enter_fs_tok.1,
            exit_fs_tok.1,
            NativeModalToken::MacOsEvent(0),
        ]);
        assert_eq!(COV2_ZOOM_CALLS.load(Ordering::Relaxed), 1);
        assert_eq!(COV2_TOGGLE_FS_CALLS.load(Ordering::Relaxed), 4);
        macos_set_ime_state(0, 0, false, Rect::default());
        mac_plat.get_mut_windows().clear();
        let _: *mut c_void = objc_send_ptr0(ime_view, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_notif, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_ctx, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_view, objc_sel("release\0"));
        let _: *mut c_void = objc_send_ptr0(mock_win, objc_sel("release\0"));
    });
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xim_spot_scaling_and_null_guard_paths() {
    let p1: X11Point =
        LinuxImeWindowState::x11_scale_spot_location(Rect::new(10.0, 20.0, 80.0, 24.0), 1.0);
    assert_eq!((p1.get_x(), p1.get_y()), (10, 44));
    let p2: X11Point =
        LinuxImeWindowState::x11_scale_spot_location(Rect::new(10.5, 20.25, 50.0, 18.0), 2.0);
    assert_eq!((p2.get_x(), p2.get_y()), (21, 77));
    let p_clamp: X11Point = LinuxImeWindowState::x11_scale_spot_location(
        Rect::new(-50_000.0, 40_000.0, 10.0, 5_000.0),
        2.0,
    );
    assert_eq!((p_clamp.get_x(), p_clamp.get_y()), (i16::MIN, i16::MAX));
    let p_nan: X11Point = LinuxImeWindowState::x11_scale_spot_location(
        Rect::new(f32::NAN, f32::INFINITY, 10.0, f32::NEG_INFINITY),
        1.5,
    );
    assert_eq!((p_nan.get_x(), p_nan.get_y()), (0, 0));
    let empty: LinuxX11Syms = LinuxX11Syms::default();
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&empty, 0, 1, false),
        (0, 0)
    );
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&empty, 1, 0, false),
        (0, 0)
    );
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&empty, 1, 7, false),
        (0, 0)
    );
    LinuxImeWindowState::x11_set_ime(&empty, (1, 0), (false, true), Rect::default(), 1.0);
    LinuxImeWindowState::x11_destroy_ime(&empty, 0, 0);
}

#[cfg(target_os = "linux")]
static X11_OPEN_MOCK_STATE: [AtomicUsize; 7] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_mods(_m: *const c_char) -> *mut c_char {
    let _: usize = X11_OPEN_MOCK_STATE[2].fetch_add(1, Ordering::AcqRel);
    null_mut()
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_open(
    _d: *mut c_void,
    _db: *mut c_void,
    _rn: *mut c_char,
    _rc: *mut c_char,
) -> *mut c_void {
    X11_OPEN_MOCK_STATE[0].load(Ordering::Acquire) as *mut c_void
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_close(_im: *mut c_void) -> i32 {
    let _: usize = X11_OPEN_MOCK_STATE[3].fetch_add(1, Ordering::AcqRel);
    let prev: usize = X11_OPEN_MOCK_STATE[4].load(Ordering::Acquire);
    X11_OPEN_MOCK_STATE[4].store(prev * 10 + 2, Ordering::Release);
    0
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_create(
    _im: *mut c_void,
    _k1: *const c_char,
    style: u64,
    _k2: *const c_char,
    _w: u64,
    _k3: *const c_char,
) -> *mut c_void {
    X11_OPEN_MOCK_STATE[5].store(style as usize, Ordering::Release);
    let mode: usize = X11_OPEN_MOCK_STATE[1].load(Ordering::Acquire);
    if mode == 1 {
        0x2001 as *mut c_void
    } else if mode == 2 && style == 0x0408 {
        0x2002 as *mut c_void
    } else {
        null_mut()
    }
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_destroy_ic(_ic: *mut c_void) {
    let prev: usize = X11_OPEN_MOCK_STATE[4].load(Ordering::Acquire);
    X11_OPEN_MOCK_STATE[4].store(prev * 10 + 1, Ordering::Release);
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_free(_p: *mut c_void) -> i32 {
    let _: usize = X11_OPEN_MOCK_STATE[6].fetch_add(1, Ordering::AcqRel);
    0
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_va_noop(
    _u: i32,
    _k: *const c_char,
    _p: *mut X11Point,
    _e: *const c_void,
) -> *mut c_void {
    0x3000 as *mut c_void
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xim_open_fallback_and_destroy_order() {
    let syms: LinuxX11Syms = LinuxX11Syms {
        set_locale_modifiers: mock_x11_mods as *const () as usize,
        open_im: mock_x11_open as *const () as usize,
        close_im: mock_x11_close as *const () as usize,
        create_ic: mock_x11_create as *const () as usize,
        destroy_ic: mock_x11_destroy_ic as *const () as usize,
        va_create_nested_list: mock_x11_va_noop as *const () as usize,
        free: mock_x11_free as *const () as usize,
        ..LinuxX11Syms::default()
    };
    X11_OPEN_MOCK_STATE[0].store(0, Ordering::Release);
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&syms, 0x10, 42, true),
        (0, 0)
    );
    assert!(X11_OPEN_MOCK_STATE[2].load(Ordering::Acquire) >= 1);
    X11_OPEN_MOCK_STATE[0].store(0x1001, Ordering::Release);
    X11_OPEN_MOCK_STATE[1].store(1, Ordering::Release);
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&syms, 0x10, 42, false),
        (0x1001, 0x2001)
    );
    assert_eq!(X11_OPEN_MOCK_STATE[5].load(Ordering::Acquire), 0x0404);
    let no_va: LinuxX11Syms = LinuxX11Syms {
        va_create_nested_list: 0,
        ..syms
    };
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&no_va, 0x10, 42, false),
        (0x1001, 0x2001)
    );
    X11_OPEN_MOCK_STATE[1].store(2, Ordering::Release);
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&syms, 0x10, 42, false),
        (0x1001, 0x2002)
    );
    assert_eq!(X11_OPEN_MOCK_STATE[5].load(Ordering::Acquire), 0x0408);
    X11_OPEN_MOCK_STATE[1].store(0, Ordering::Release);
    let close_before: usize = X11_OPEN_MOCK_STATE[3].load(Ordering::Acquire);
    assert_eq!(
        LinuxImeWindowState::x11_open_im_ic(&syms, 0x10, 42, false),
        (0, 0)
    );
    assert_eq!(
        X11_OPEN_MOCK_STATE[3].load(Ordering::Acquire),
        close_before + 1
    );
    X11_OPEN_MOCK_STATE[4].store(0, Ordering::Release);
    LinuxImeWindowState::x11_destroy_ime(&syms, 0x1001, 0x2001);
    assert_eq!(X11_OPEN_MOCK_STATE[4].load(Ordering::Acquire), 12);
}

#[cfg(target_os = "linux")]
static X11_SET_IME_STATE: [AtomicI32; 8] = [
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
    AtomicI32::new(0),
];

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_focus(_ic: *mut c_void) {
    let _: i32 = X11_SET_IME_STATE[0].fetch_add(1, Ordering::AcqRel);
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_unfocus(_ic: *mut c_void) {
    let _: i32 = X11_SET_IME_STATE[1].fetch_add(1, Ordering::AcqRel);
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_va_spot(
    _u: i32,
    _k: *const c_char,
    pt: *mut X11Point,
    _e: *const c_void,
) -> *mut c_void {
    if !pt.is_null() {
        let p: X11Point = unsafe { *pt };
        X11_SET_IME_STATE[6].store(i32::from(p.get_x()), Ordering::Release);
        X11_SET_IME_STATE[7].store(i32::from(p.get_y()), Ordering::Release);
    }
    0x3000 as *mut c_void
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_set_vals(
    _ic: *mut c_void,
    _k: *const c_char,
    _v: *mut c_void,
    _e: *const c_void,
) -> *mut c_char {
    let _: i32 = X11_SET_IME_STATE[2].fetch_add(1, Ordering::AcqRel);
    null_mut()
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_reset(_ic: *mut c_void) -> *mut c_char {
    let _: i32 = X11_SET_IME_STATE[3].fetch_add(1, Ordering::AcqRel);
    0x4000 as *mut c_char
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_free2(_p: *mut c_void) -> i32 {
    let _: i32 = X11_SET_IME_STATE[4].fetch_add(1, Ordering::AcqRel);
    0
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_flush(_d: *mut c_void) -> i32 {
    let _: i32 = X11_SET_IME_STATE[5].fetch_add(1, Ordering::AcqRel);
    0
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xim_set_ime_focus_spot_and_reset() {
    let syms: LinuxX11Syms = LinuxX11Syms {
        set_ic_focus: mock_x11_focus as *const () as usize,
        unset_ic_focus: mock_x11_unfocus as *const () as usize,
        set_ic_values: mock_x11_set_vals as *const () as usize,
        va_create_nested_list: mock_x11_va_spot as *const () as usize,
        utf8_reset_ic: mock_x11_reset as *const () as usize,
        free: mock_x11_free2 as *const () as usize,
        flush: mock_x11_flush as *const () as usize,
        ..LinuxX11Syms::default()
    };
    LinuxImeWindowState::x11_set_ime(
        &syms,
        (0x10, 0x2001),
        (false, true),
        Rect::new(15.0, 25.0, 60.0, 20.0),
        2.0,
    );
    assert_eq!(
        (
            X11_SET_IME_STATE[0].load(Ordering::Acquire),
            X11_SET_IME_STATE[2].load(Ordering::Acquire)
        ),
        (1, 1)
    );
    assert_eq!(
        (
            X11_SET_IME_STATE[6].load(Ordering::Acquire),
            X11_SET_IME_STATE[7].load(Ordering::Acquire)
        ),
        (30, 90)
    );
    LinuxImeWindowState::x11_set_ime(&syms, (0x10, 0x2001), (true, false), Rect::default(), 2.0);
    assert_eq!(
        (
            X11_SET_IME_STATE[3].load(Ordering::Acquire),
            X11_SET_IME_STATE[4].load(Ordering::Acquire)
        ),
        (1, 2)
    );
    assert_eq!(
        (
            X11_SET_IME_STATE[1].load(Ordering::Acquire),
            X11_SET_IME_STATE[5].load(Ordering::Acquire)
        ),
        (1, 2)
    );
    LinuxImeWindowState::x11_set_ime(&syms, (0x10, 0x2001), (false, false), Rect::default(), 2.0);
    assert_eq!(
        (
            X11_SET_IME_STATE[3].load(Ordering::Acquire),
            X11_SET_IME_STATE[1].load(Ordering::Acquire)
        ),
        (1, 2)
    );
}

#[cfg(target_os = "linux")]
static X11_UTF8_FILTER: AtomicI32 = AtomicI32::new(0);

#[cfg(target_os = "linux")]
static X11_UTF8_MODE: AtomicU32 = AtomicU32::new(0);

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_filter(_ev: *mut c_void, _win: u64) -> i32 {
    X11_UTF8_FILTER.load(Ordering::Acquire)
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_utf8(
    _ic: *mut c_void,
    _ev: *mut c_void,
    buf: *mut c_char,
    bytes: i32,
    keysym: *mut u64,
    status: *mut i32,
) -> i32 {
    let dst: &mut [u8] = unsafe { from_raw_parts_mut(buf.cast::<u8>(), bytes.max(0) as usize) };
    match X11_UTF8_MODE.load(Ordering::Acquire) {
        1 => {
            let s: &[u8] = "你好世界".as_bytes();
            dst[..s.len()].copy_from_slice(s);
            unsafe {
                (*keysym, *status) = (0, X11_LOOKUP_CHARS);
            }
            s.len() as i32
        }
        2 => {
            let big: String = format!("{}😀!", "汉字测试".repeat(7));
            let raw: &[u8] = big.as_bytes();
            if (bytes as usize) < raw.len() {
                unsafe {
                    (*keysym, *status) = (0, X11_BUFFER_OVERFLOW);
                }
            } else {
                dst[..raw.len()].copy_from_slice(raw);
                unsafe {
                    (*keysym, *status) = (0, X11_LOOKUP_CHARS);
                }
            }
            raw.len() as i32
        }
        3 => {
            dst[0] = b'a';
            unsafe {
                (*keysym, *status) = (0x61, X11_LOOKUP_BOTH);
            }
            1
        }
        4 => {
            unsafe {
                (*keysym, *status) = (0xFF0D, X11_LOOKUP_KEYSYM);
            }
            0
        }
        _ => {
            unsafe {
                (*keysym, *status) = (0, X11_LOOKUP_NONE);
            }
            0
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xim_filter_and_utf8_lookup_overflow_dispatch() {
    let syms: LinuxX11Syms = LinuxX11Syms {
        filter_event: mock_x11_filter as *const () as usize,
        utf8_lookup_string: mock_x11_utf8 as *const () as usize,
        ..LinuxX11Syms::default()
    };
    let wid: WindowId = WindowId::new(71);
    let mut rec: LinuxWindowRecord = make_headless_linux_record(wid, false);
    rec.set_window(0x55);
    let mut windows: HashMap<WindowId, LinuxWindowRecord> = HashMap::from([(wid, rec)]);
    let mut ime: HashMap<WindowId, LinuxImeWindowState> =
        HashMap::from([(wid, LinuxImeWindowState::new_x11(0x100, 0x200))]);
    let mut evs: Vec<WindowEvent> = Vec::new();
    X11_UTF8_FILTER.store(1, Ordering::Release);
    LinuxImeWindowState::x11_dispatch_raw(
        &syms,
        (2, 0x55, 0, 38),
        &mut windows,
        &mut ime,
        &mut evs,
    );
    assert!(evs.is_empty());
    X11_UTF8_FILTER.store(0, Ordering::Release);
    X11_UTF8_MODE.store(1, Ordering::Release);
    LinuxImeWindowState::x11_dispatch_raw(&syms, (2, 0x55, 0, 0), &mut windows, &mut ime, &mut evs);
    assert!(matches!(&evs[0], WindowEvent::TextInput(id, t) if *id == wid && t == "你好世界"));
    evs.clear();
    X11_UTF8_MODE.store(2, Ordering::Release);
    LinuxImeWindowState::x11_dispatch_raw(&syms, (2, 0x55, 0, 0), &mut windows, &mut ime, &mut evs);
    assert!(
        matches!(&evs[0], WindowEvent::TextInput(id, t) if *id == wid && *t == format!("{}😀!", "汉字测试".repeat(7)))
    );
    evs.clear();
    X11_UTF8_MODE.store(3, Ordering::Release);
    LinuxImeWindowState::x11_dispatch_raw(
        &syms,
        (2, 0x55, 0, 38),
        &mut windows,
        &mut ime,
        &mut evs,
    );
    assert_eq!(evs.len(), 2);
    evs.clear();
    LinuxImeWindowState::x11_dispatch_raw(
        &syms,
        (2, 0x55, 4, 38),
        &mut windows,
        &mut ime,
        &mut evs,
    );
    assert_eq!(evs.len(), 1);
    evs.clear();
    X11_UTF8_MODE.store(4, Ordering::Release);
    LinuxImeWindowState::x11_dispatch_raw(
        &syms,
        (2, 0x55, 0, 36),
        &mut windows,
        &mut ime,
        &mut evs,
    );
    assert!(
        matches!(evs[0], WindowEvent::KeyDown(id, k) if id == wid && k.get_code() == KeyCode::Enter)
    );
    evs.clear();
    X11_UTF8_MODE.store(0, Ordering::Release);
    LinuxImeWindowState::x11_dispatch_raw(&syms, (2, 0x55, 0, 0), &mut windows, &mut ime, &mut evs);
    assert!(evs.is_empty());
}

#[cfg(target_os = "linux")]
static X11_FALLBACK_STATE: [AtomicUsize; 3] = [
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
];

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_fb_focus(_ic: *mut c_void) {
    let _: usize = X11_FALLBACK_STATE[1].fetch_add(1, Ordering::AcqRel);
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_fb_unfocus(_ic: *mut c_void) {
    let _: usize = X11_FALLBACK_STATE[2].fetch_add(1, Ordering::AcqRel);
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_x11_fb_lookup(
    _ev: *mut c_void,
    buf: *mut c_char,
    bytes: i32,
    keysym: *mut u64,
    _c: *mut c_void,
) -> i32 {
    let dst: &mut [u8] = unsafe { from_raw_parts_mut(buf.cast::<u8>(), bytes.max(0) as usize) };
    match X11_FALLBACK_STATE[0].load(Ordering::Acquire) {
        1 => {
            dst[0] = b'z';
            unsafe {
                *keysym = 0x7A;
            }
            1
        }
        2 => {
            unsafe {
                *keysym = 0xFF08;
            }
            0
        }
        3 => {
            let s: &[u8] = "é".as_bytes();
            dst[..s.len()].copy_from_slice(s);
            unsafe {
                *keysym = 0;
            }
            s.len() as i32
        }
        _ => {
            unsafe {
                *keysym = 0;
            }
            0
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xim_fallback_lookup_and_focus_sync() {
    let syms: LinuxX11Syms = LinuxX11Syms {
        lookup_string: mock_x11_fb_lookup as *const () as usize,
        set_ic_focus: mock_x11_fb_focus as *const () as usize,
        unset_ic_focus: mock_x11_fb_unfocus as *const () as usize,
        ..LinuxX11Syms::default()
    };
    let wid: WindowId = WindowId::new(72);
    let mut rec: LinuxWindowRecord = make_headless_linux_record(wid, false);
    rec.set_window(0x66);
    let mut windows: HashMap<WindowId, LinuxWindowRecord> = HashMap::from([(wid, rec)]);
    let mut ime: HashMap<WindowId, LinuxImeWindowState> = HashMap::new();
    let mut evs: Vec<WindowEvent> = Vec::new();
    X11_FALLBACK_STATE[0].store(1, Ordering::Release);
    LinuxImeWindowState::x11_dispatch_raw(
        &syms,
        (3, 0x66, 0, 52),
        &mut windows,
        &mut ime,
        &mut evs,
    );
    assert!(matches!(evs[0], WindowEvent::KeyUp(id, _) if id == wid));
    evs.clear();
    for mode in [1_usize, 2, 3, 0] {
        X11_FALLBACK_STATE[0].store(mode, Ordering::Release);
        LinuxImeWindowState::x11_dispatch_raw(
            &syms,
            (2, 0x66, 0, 52),
            &mut windows,
            &mut ime,
            &mut evs,
        );
    }
    assert!(evs.iter().any(
        |ev: &WindowEvent| matches!(ev, WindowEvent::TextInput(id, t) if *id == wid && t == "z")
    ));
    assert!(evs.iter().any(
        |ev: &WindowEvent| matches!(ev, WindowEvent::TextInput(id, t) if *id == wid && t == "é")
    ));
    assert!(evs.iter().any(|ev: &WindowEvent| matches!(*ev, WindowEvent::KeyDown(id, k) if id == wid && k.get_code() == KeyCode::Backspace)));
    evs.clear();
    let _: Option<LinuxImeWindowState> =
        ime.insert(wid, LinuxImeWindowState::new_x11(0x100, 0x200));
    LinuxImeWindowState::x11_dispatch_raw(&syms, (9, 0x66, 0, 0), &mut windows, &mut ime, &mut evs);
    LinuxImeWindowState::x11_dispatch_raw(
        &syms,
        (10, 0x66, 0, 0),
        &mut windows,
        &mut ime,
        &mut evs,
    );
    assert_eq!(
        (
            X11_FALLBACK_STATE[1].load(Ordering::Acquire),
            X11_FALLBACK_STATE[2].load(Ordering::Acquire)
        ),
        (1, 1)
    );
    assert!(
        evs.iter()
            .any(|ev: &WindowEvent| matches!(*ev, WindowEvent::Focused(id, true) if id == wid))
    );
    assert!(
        evs.iter()
            .any(|ev: &WindowEvent| matches!(*ev, WindowEvent::Focused(id, false) if id == wid))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_ime_logical_coords_and_utf16_surrounding_window() {
    assert_eq!(
        WaylandImeState::logical_cursor_rect(Rect::new(12.4, 34.6, 0.0, 0.2)),
        (12, 35, 1, 1)
    );
    assert_eq!(
        WaylandImeState::logical_cursor_rect(Rect::new(-2_000_000.0, 2_000_000.0, 40.0, 24.0)),
        (-1_000_000, 1_000_000, 40, 24)
    );
    assert_eq!(
        WaylandImeState::logical_cursor_rect(Rect::new(
            f32::NAN,
            f32::INFINITY,
            f32::NAN,
            f32::NEG_INFINITY
        )),
        (0, 0, 1, 1)
    );
    let (surr_e, cur_e, anc_e): (String, usize, usize) =
        WaylandImeState::encode_surrounding_utf16("a😀b", 1, 2);
    assert_eq!((surr_e.as_str(), anc_e, cur_e), ("a😀b", 1, 5));
    let (_, cur_m, anc_m): (String, usize, usize) =
        WaylandImeState::encode_surrounding_utf16("a😀b", 2, 0);
    assert_eq!((anc_m, cur_m), (5, 5));
    let (surr_nul, _, _): (String, usize, usize) =
        WaylandImeState::encode_surrounding_utf16("hi\0!", 0, 0);
    assert_eq!(surr_nul, "hi!");
    let huge: String = "汉字😀".repeat(600);
    let (surr_w, cur_w, anc_w): (String, usize, usize) =
        WaylandImeState::encode_surrounding_utf16(&huge, 900, 2);
    assert!(surr_w.len() <= WL_IME_MAX_SURROUNDING_BYTES);
    assert!(surr_w.is_char_boundary(cur_w) && surr_w.is_char_boundary(anc_w));
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_ime_double_buffer_serial_and_delete_surrounding() {
    let mut state: WaylandImeState = WaylandImeState::new_for_seat(0x900, 7);
    assert_eq!(state.get_wl_seat(), 0x900);
    state.on_preedit_string(Some("ni好".to_string()), 1, 4);
    assert!(state.drain_events().is_empty() && !state.get_preedit_active());
    state.on_done(99);
    assert!(state.drain_events().is_empty() && !state.get_preedit_active());
    state.on_preedit_string(Some("ni好".to_string()), 1, 4);
    state.on_done(0);
    assert!(state.get_preedit_active());
    assert_eq!(
        state.drain_events(),
        vec![WaylandImeEmittedEvent::Ime(ImeEvent::Preedit(
            "ni好".to_string(),
            Some((1, 2))
        ))]
    );
    state.on_preedit_string(Some("拼".to_string()), -1, -1);
    state.on_done(0);
    assert_eq!(
        state.drain_events(),
        vec![WaylandImeEmittedEvent::Ime(ImeEvent::Preedit(
            "拼".to_string(),
            None
        ))]
    );
    let st_arc: Arc<RwLock<WaylandImeState>> = Arc::new(RwLock::new(state));
    WaylandImeWire::default().sync_surrounding((0, 0), &st_arc, "你好世界", (2, 0));
    let mut g: RwLockWriteGuard<'_, WaylandImeState> = SafeSync::rwlock_write(&st_arc).unwrap();
    g.on_delete_surrounding_text(3, 3);
    g.on_commit_string(Some("新".to_string()));
    g.on_preedit_string(Some("音".to_string()), 0, 3);
    assert!(g.drain_events().is_empty());
    g.on_done(0);
    assert_eq!(g.drain_events().len(), 5);
    g.on_preedit_string(None, -1, -1);
    g.on_done(0);
    assert!(!g.get_preedit_active());
    let _: Vec<WaylandImeEmittedEvent> = g.drain_events();
    g.on_preedit_string(Some("a".to_string()), 0, 1);
    g.on_done(0);
    let _: Vec<WaylandImeEmittedEvent> = g.drain_events();
    g.on_done(0);
    assert!(!g.get_preedit_active());
    let mut empty_surr: WaylandImeState = WaylandImeState::default();
    empty_surr.on_delete_surrounding_text(2, 1);
    empty_surr.on_done(0);
    assert_eq!(empty_surr.drain_events().len(), 3);
}

#[cfg(target_os = "linux")]
static WL_MOCK_NEXT_P: AtomicUsize = AtomicUsize::new(0x5000);

#[cfg(target_os = "linux")]
static WL_MOCK_OPS: Mutex<Vec<(usize, u32)>> = Mutex::new(Vec::new());

#[cfg(target_os = "linux")]
static WL_MOCK_DESTROY: Mutex<Vec<usize>> = Mutex::new(Vec::new());

#[cfg(target_os = "linux")]
static WL_MOCK_FLUSH: AtomicUsize = AtomicUsize::new(0);

#[cfg(target_os = "linux")]
static WL_MOCK_LOCK: Mutex<()> = Mutex::new(());

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_wl_marshal_fn(
    proxy: *mut c_void,
    op: u32,
    iface: *const c_void,
    _v: u32,
    _f: u32,
) -> *mut c_void {
    if let Ok(mut log) = WL_MOCK_OPS.lock() {
        log.push((proxy as usize, op));
    }
    if !iface.is_null() {
        WL_MOCK_NEXT_P.fetch_add(0x10, Ordering::AcqRel) as *mut c_void
    } else {
        null_mut()
    }
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_wl_listen_fn(_p: *mut c_void, _l: *const c_void, _d: *mut c_void) -> i32 {
    0
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_wl_destroy_fn(proxy: *mut c_void) {
    if let Ok(mut log) = WL_MOCK_DESTROY.lock() {
        log.push(proxy as usize);
    }
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn mock_wl_flush_fn(_d: *mut c_void) -> i32 {
    let _: usize = WL_MOCK_FLUSH.fetch_add(1, Ordering::AcqRel);
    0
}

#[cfg(target_os = "linux")]
fn make_mock_wl_wire() -> WaylandImeWire {
    WaylandImeWire {
        proxy_marshal_flags: mock_wl_marshal_fn as *const () as usize,
        proxy_add_listener: mock_wl_listen_fn as *const () as usize,
        proxy_destroy: mock_wl_destroy_fn as *const () as usize,
        display_flush: mock_wl_flush_fn as *const () as usize,
        seat_interface: 0,
        keyboard_interface: 0,
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_seat_keyboard_registry_and_null_guard_callbacks() {
    let _serial: MutexGuard<'_, ()> = WL_MOCK_LOCK.lock().unwrap();
    unsafe extern "C" {
        fn dup(oldfd: i32) -> i32;
    }
    let wire: WaylandImeWire = make_mock_wl_wire();
    let empty_wire: WaylandImeWire = WaylandImeWire::default();
    let _ = WaylandImeState::dispatch_registry_global(&empty_wire, "", 0, 0);
    unsafe {
        empty_wire.seat_caps(null_mut(), null_mut(), 0);
        (WaylandImeState::listeners().0.capabilities)(null_mut(), null_mut(), 0);
        (WaylandImeState::listeners().0.name)(null_mut(), null_mut(), null());
        (WaylandImeState::listeners().1.keymap)(null_mut(), null_mut(), 1, -1, 0);
        (WaylandImeState::listeners().1.enter)(null_mut(), null_mut(), 0, null_mut(), null_mut());
        (WaylandImeState::listeners().1.leave)(null_mut(), null_mut(), 0, null_mut());
        (WaylandImeState::listeners().1.key)(null_mut(), null_mut(), 0, 0, 0, 0);
        (WaylandImeState::listeners().1.modifiers)(null_mut(), null_mut(), 0, 0, 0, 0, 0);
        (WaylandImeState::listeners().1.repeat_info)(null_mut(), null_mut(), 0, 0);
        (WaylandImeState::listeners().2.enter)(null_mut(), null_mut(), null_mut());
        (WaylandImeState::listeners().2.leave)(null_mut(), null_mut(), null_mut());
        (WaylandImeState::listeners().2.preedit_string)(null_mut(), null_mut(), null(), -1, -1);
        (WaylandImeState::listeners().2.commit_string)(null_mut(), null_mut(), null());
        (WaylandImeState::listeners().2.delete_surrounding_text)(null_mut(), null_mut(), 0, 0);
        (WaylandImeState::listeners().2.done)(null_mut(), null_mut(), 0);
    }
    let (seat, seat_ver, _): (usize, u32, usize) =
        WaylandImeState::dispatch_registry_global(&wire, "wl_seat", 10, 9);
    assert!(seat != 0 && seat_ver == 7);
    let wire_exp: WaylandImeWire = WaylandImeWire {
        seat_interface: 0xDEAD,
        keyboard_interface: 0xBEEF,
        ..wire
    };
    let (seat_e, ver_e, _): (usize, u32, usize) =
        WaylandImeState::dispatch_registry_global(&wire_exp, "wl_seat", 11, 4);
    assert!(seat_e != 0 && ver_e == 4);
    let (_, _, mgr): (usize, u32, usize) =
        WaylandImeState::dispatch_registry_global(&wire, "zwp_text_input_manager_v3", 12, 1);
    assert!(mgr != 0);
    assert_eq!(wire.setup_ime_raw(0, 0, mgr), (0, 0));
    let (ti0, raw0): (usize, usize) = wire.setup_ime_raw(seat, 7, 0);
    assert!(ti0 == 0 && raw0 != 0);
    let _drop0: Arc<RwLock<WaylandImeState>> =
        unsafe { Arc::from_raw(raw0 as *const RwLock<WaylandImeState>) };
    let (ti, raw): (usize, usize) = wire.setup_ime_raw(seat, 7, mgr);
    assert!(ti != 0 && raw != 0);
    let st: Arc<RwLock<WaylandImeState>> =
        unsafe { Arc::from_raw(raw as *const RwLock<WaylandImeState>) };
    let data: *mut c_void = Arc::as_ptr(&st).cast_mut().cast();
    let null_f: File = File::open("/dev/null").unwrap();
    let dup_fd: i32 = unsafe { dup(null_f.as_raw_fd()) };
    assert!(dup_fd >= 0);
    unsafe {
        wire.seat_caps(data, seat as *mut c_void, WL_SEAT_CAPABILITY_KEYBOARD);
        (WaylandImeState::listeners().1.keymap)(data, null_mut(), 1, dup_fd, 0);
        (WaylandImeState::listeners().1.enter)(data, null_mut(), 1, null_mut(), null_mut());
        (WaylandImeState::listeners().1.modifiers)(data, null_mut(), 2, 0x05, 0, 0, 0);
        (WaylandImeState::listeners().1.repeat_info)(data, null_mut(), 30, 400);
        (WaylandImeState::listeners().1.leave)(data, null_mut(), 3, null_mut());
    }
    {
        let rd: RwLockReadGuard<'_, WaylandImeState> = SafeSync::rwlock_read(&st).unwrap();
        assert!(rd.get_wl_keyboard() != 0 && !rd.get_keyboard_focused());
        assert_eq!(
            (
                rd.get_keyboard_mods_depressed(),
                rd.get_keyboard_repeat_rate(),
                rd.get_keyboard_repeat_delay()
            ),
            (0x05, 30, 400)
        );
    }
    unsafe {
        wire.seat_caps(data, seat as *mut c_void, 0);
    }
    assert_eq!(SafeSync::rwlock_read(&st).unwrap().get_wl_keyboard(), 0);
    unsafe {
        wire_exp.seat_caps(data, seat as *mut c_void, WL_SEAT_CAPABILITY_KEYBOARD);
    }
    assert!(SafeSync::rwlock_read(&st).unwrap().get_wl_keyboard() != 0);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_ime_wire_set_sync_and_drain_events() {
    let _serial: MutexGuard<'_, ()> = WL_MOCK_LOCK.lock().unwrap();
    let wire: WaylandImeWire = make_mock_wl_wire();
    WL_MOCK_FLUSH.store(0, Ordering::Release);
    let (ti, raw): (usize, usize) = wire.setup_ime_raw(0x6100, 7, 0x6200);
    let st: Arc<RwLock<WaylandImeState>> =
        unsafe { Arc::from_raw(raw as *const RwLock<WaylandImeState>) };
    let data: *mut c_void = Arc::as_ptr(&st).cast_mut().cast();
    WL_MOCK_OPS.lock().unwrap().clear();
    wire.sync_surrounding((0x700, ti), &st, "hello", (5, 0));
    assert!(WL_MOCK_OPS.lock().unwrap().is_empty());
    wire.set_ime((0x700, ti), &st, true, Rect::new(20.0, 40.0, 120.0, 28.0));
    let en_ops: Vec<u32> = WL_MOCK_OPS
        .lock()
        .unwrap()
        .iter()
        .map(|e: &(usize, u32)| e.1)
        .collect();
    assert_eq!(
        en_ops,
        vec![
            ZWP_TEXT_INPUT_V3_OPCODE_ENABLE,
            ZWP_TEXT_INPUT_V3_OPCODE_SET_CURSOR_RECTANGLE,
            ZWP_TEXT_INPUT_V3_OPCODE_SET_SURROUNDING_TEXT,
            ZWP_TEXT_INPUT_V3_OPCODE_COMMIT
        ]
    );
    assert_eq!(
        (
            SafeSync::rwlock_read(&st).unwrap().get_commit_serial(),
            WL_MOCK_FLUSH.load(Ordering::Acquire)
        ),
        (1, 1)
    );
    WL_MOCK_OPS.lock().unwrap().clear();
    wire.sync_surrounding((0x700, ti), &st, "hello!", (6, 0));
    let sync_ops: Vec<u32> = WL_MOCK_OPS
        .lock()
        .unwrap()
        .iter()
        .map(|e: &(usize, u32)| e.1)
        .collect();
    assert_eq!(
        sync_ops,
        vec![
            ZWP_TEXT_INPUT_V3_OPCODE_SET_SURROUNDING_TEXT,
            ZWP_TEXT_INPUT_V3_OPCODE_SET_TEXT_CHANGE_CAUSE,
            ZWP_TEXT_INPUT_V3_OPCODE_COMMIT
        ]
    );
    let pe_c: CString = CString::new("测试").unwrap();
    let cm_c: CString = CString::new("确认").unwrap();
    unsafe {
        (WaylandImeState::listeners().2.enter)(data, null_mut(), null_mut());
        (WaylandImeState::listeners().2.preedit_string)(data, null_mut(), pe_c.as_ptr(), 0, 6);
        (WaylandImeState::listeners().2.commit_string)(data, null_mut(), cm_c.as_ptr());
        (WaylandImeState::listeners().2.delete_surrounding_text)(data, null_mut(), 1, 0);
        (WaylandImeState::listeners().2.done)(data, null_mut(), 2);
    }
    assert!(SafeSync::rwlock_read(&st).unwrap().get_entered());
    let (wid_wl, wid_x11): (WindowId, WindowId) = (WindowId::new(81), WindowId::new(82));
    let mut rec_wl: LinuxWindowRecord = make_headless_linux_record(wid_wl, true);
    rec_wl.set_display(0x700);
    let windows: HashMap<WindowId, LinuxWindowRecord> = HashMap::from([
        (wid_wl, rec_wl),
        (wid_x11, make_headless_linux_record(wid_x11, false)),
    ]);
    let mut ime_map: HashMap<WindowId, LinuxImeWindowState> = HashMap::from([
        (
            wid_wl,
            LinuxImeWindowState::new_wayland(0x6100, 7, 0x6200, ti, Some(Arc::clone(&st))),
        ),
        (wid_x11, LinuxImeWindowState::new_x11(0, 0)),
    ]);
    let mut evs: Vec<WindowEvent> = Vec::new();
    wire.drain_events(&windows, &mut ime_map, &mut evs);
    assert!(evs.iter().any(
        |ev: &WindowEvent| matches!(*ev, WindowEvent::Ime(id, ImeEvent::Enabled) if id == wid_wl)
    ));
    assert!(evs.iter().any(|ev: &WindowEvent| matches!(ev, WindowEvent::Ime(id, ImeEvent::Commit(t)) if *id == wid_wl && t == "确认")));
    assert_eq!(SafeSync::rwlock_read(&st).unwrap().get_commit_serial(), 3);
    unsafe {
        (WaylandImeState::listeners().2.leave)(data, null_mut(), null_mut());
    }
    assert_eq!(SafeSync::rwlock_write(&st).unwrap().drain_events().len(), 2);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_ime_wire_disable_and_child_before_parent_teardown() {
    let _serial: MutexGuard<'_, ()> = WL_MOCK_LOCK.lock().unwrap();
    let wire: WaylandImeWire = make_mock_wl_wire();
    let (ti, raw): (usize, usize) = wire.setup_ime_raw(0x6100, 7, 0x6200);
    let st: Arc<RwLock<WaylandImeState>> =
        unsafe { Arc::from_raw(raw as *const RwLock<WaylandImeState>) };
    let data: *mut c_void = Arc::as_ptr(&st).cast_mut().cast();
    unsafe {
        wire.seat_caps(data, 0x6100 as *mut c_void, WL_SEAT_CAPABILITY_KEYBOARD);
    }
    WL_MOCK_OPS.lock().unwrap().clear();
    wire.set_ime((0x700, ti), &st, false, Rect::default());
    let dis_ops: Vec<u32> = WL_MOCK_OPS
        .lock()
        .unwrap()
        .iter()
        .map(|e: &(usize, u32)| e.1)
        .collect();
    assert_eq!(
        dis_ops,
        vec![
            ZWP_TEXT_INPUT_V3_OPCODE_DISABLE,
            ZWP_TEXT_INPUT_V3_OPCODE_COMMIT
        ]
    );
    WL_MOCK_OPS.lock().unwrap().clear();
    let mut ime_v7: LinuxImeWindowState =
        LinuxImeWindowState::new_wayland(0x6100, 7, 0x6200, ti, Some(st));
    wire.destroy_ime(&mut ime_v7);
    let d_ops: Vec<(usize, u32)> = WL_MOCK_OPS.lock().unwrap().clone();
    assert_eq!(
        (d_ops.len(), d_ops[0], d_ops[1], d_ops[2].1, d_ops[3]),
        (
            4,
            (ti, ZWP_TEXT_INPUT_V3_OPCODE_DESTROY),
            (0x6200, ZWP_TEXT_INPUT_MANAGER_V3_OPCODE_DESTROY),
            WL_KEYBOARD_OPCODE_RELEASE,
            (0x6100, WL_SEAT_OPCODE_RELEASE)
        )
    );
    let (_, raw_v2): (usize, usize) = wire.setup_ime_raw(0x8100, 2, 0);
    let st_v2: Arc<RwLock<WaylandImeState>> =
        unsafe { Arc::from_raw(raw_v2 as *const RwLock<WaylandImeState>) };
    let data_v2: *mut c_void = Arc::as_ptr(&st_v2).cast_mut().cast();
    unsafe {
        wire.seat_caps(data_v2, 0x8100 as *mut c_void, WL_SEAT_CAPABILITY_KEYBOARD);
    }
    let kbd_v2: usize = SafeSync::rwlock_read(&st_v2).unwrap().get_wl_keyboard();
    WL_MOCK_DESTROY.lock().unwrap().clear();
    let mut ime_v2: LinuxImeWindowState =
        LinuxImeWindowState::new_wayland(0x8100, 2, 0, 0, Some(st_v2));
    wire.destroy_ime(&mut ime_v2);
    assert_eq!(*WL_MOCK_DESTROY.lock().unwrap(), vec![kbd_v2, 0x8100]);
    let mut ime_none: LinuxImeWindowState =
        LinuxImeWindowState::new_wayland(0x1, 7, 0x2, 0x3, None);
    WaylandImeWire::default().destroy_ime(&mut ime_none);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_platform_set_ime_sync_context_poll_and_close() {
    let mut linux: LinuxPlatform = LinuxPlatform::default();
    assert!(
        linux
            .apply_command(WindowCommand::SetIme(
                WindowId::new(999),
                true,
                Rect::default()
            ))
            .is_err()
    );
    let (pw_wl, pw_x11): (WindowId, WindowId) = (WindowId::new(91), WindowId::new(92));
    let _: Option<LinuxWindowRecord> = linux
        .get_mut_windows()
        .insert(pw_wl, make_headless_linux_record(pw_wl, true));
    let _: Option<LinuxWindowRecord> = linux
        .get_mut_windows()
        .insert(pw_x11, make_headless_linux_record(pw_x11, false));
    let plat_st: Arc<RwLock<WaylandImeState>> =
        Arc::new(RwLock::new(WaylandImeState::new_for_seat(0, 7)));
    let _: Option<LinuxImeWindowState> = linux.get_mut_ime_windows().insert(
        pw_wl,
        LinuxImeWindowState::new_wayland(0, 7, 0, 0, Some(Arc::clone(&plat_st))),
    );
    let _: Option<LinuxImeWindowState> = linux
        .get_mut_ime_windows()
        .insert(pw_x11, LinuxImeWindowState::new_x11(0, 0));
    linux
        .apply_command(WindowCommand::SetIme(
            pw_wl,
            true,
            Rect::new(10.0, 20.0, 50.0, 20.0),
        ))
        .unwrap();
    assert!(SafeSync::rwlock_read(&plat_st).unwrap().get_enabled());
    linux.sync_ime_context(pw_wl, "你好", 2, 0);
    linux.sync_ime_context(pw_x11, "ignored", 0, 0);
    linux.sync_ime_context(WindowId::new(999), "missing", 0, 0);
    linux
        .apply_command(WindowCommand::SetIme(
            pw_x11,
            true,
            Rect::new(5.0, 5.0, 20.0, 16.0),
        ))
        .unwrap();
    let data: *mut c_void = Arc::as_ptr(&plat_st).cast_mut().cast();
    let cm_c: CString = CString::new("好").unwrap();
    unsafe {
        (WaylandImeState::listeners().2.commit_string)(data, null_mut(), cm_c.as_ptr());
        (WaylandImeState::listeners().2.done)(data, null_mut(), 0);
    }
    let polled: Vec<WindowEvent> = linux.poll_events();
    assert!(polled.iter().any(|ev: &WindowEvent| matches!(ev, WindowEvent::Ime(id, ImeEvent::Commit(t)) if *id == pw_wl && t == "好")));
    linux.apply_command(WindowCommand::Close(pw_wl)).unwrap();
    linux.apply_command(WindowCommand::Close(pw_x11)).unwrap();
    assert!(linux.get_ime_windows().is_empty());
}

#[cfg(target_os = "linux")]
#[test]
fn linux_platform_accessibility_sync_announce_and_preferences() {
    let mut linux: LinuxPlatform = LinuxPlatform::default();
    let wid: WindowId = WindowId::new(93);
    let tree: A11yTree = A11yTree::default();
    let diff: A11yTreeDiff = A11yTreeDiff::default();
    linux.sync_accessibility(wid, &tree, &diff);
    let announcement: A11yAnnouncement =
        A11yAnnouncement::new("Linux Orca ready".to_string(), A11yLiveRegion::Polite);
    linux.announce_accessibility(wid, &announcement);
    let prefs: A11yPreferences = linux.accessibility_preferences();
    assert!(prefs.get_font_scale() >= 1.0);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wayland_legacy_compatibility_guards_reject_missing_marshal_or_surface() {
    assert!(!linux_wayland_syms_usable(0, 1, 1));
    assert!(!linux_wayland_syms_usable(1, 0, 1));
    assert!(!linux_wayland_syms_usable(1, 1, 0));
    assert!(linux_wayland_syms_usable(1, 1, 1));
    assert!(!linux_wayland_surface_ready(0, 1));
    assert!(!linux_wayland_surface_ready(1, 0));
    assert!(linux_wayland_surface_ready(1, 1));
}

#[cfg(target_os = "macos")]
#[test]
fn macos_selector_guards_and_legacy_os_queries_succeed() {
    assert!(!objc_responds_to(null_mut(), null_mut()));
    assert!(macos_display_refresh_rate_hz() >= 24.0);
    assert!(macos_window_refresh_rate_hz(null_mut()) >= 24.0);
    let _: bool = macos_low_power_mode();
    let prefs: A11yPreferences = macos_query_a11y_preferences();
    assert!(prefs.get_font_scale() >= 1.0);
    let theme: ThemeMode = macos_system_theme();
    assert!(matches!(theme, ThemeMode::Light | ThemeMode::Dark));
}

#[cfg(target_os = "windows")]
#[test]
fn windows_dynamic_dpi_query_falls_back_cleanly() {
    assert!(win32_dpi_for_window(0) >= 96);
}

#[test]
fn pointer_lock_command_coalescing_and_guest_abi_roundtrip() {
    let wid: WindowId = WindowId::new(1);
    let mut p1: PointerEvent = PointerEvent::mouse(10.0, 10.0);
    p1.set_raw_delta(Some(Point::new(3.0, -2.0)));
    let mut p2: PointerEvent = PointerEvent::mouse(15.0, 12.0);
    p2.set_raw_delta(Some(Point::new(5.5, 4.0)));
    let p3: PointerEvent = PointerEvent::mouse(20.0, 14.0);
    let mut queue: Vec<WindowEvent> = vec![
        WindowEvent::PointerMove(wid, p1),
        WindowEvent::PointerMove(wid, p2),
        WindowEvent::PointerMove(wid, p3),
    ];
    coalesce_window_events(&mut queue);
    assert_eq!(queue.len(), 1);
    match &queue[0] {
        WindowEvent::PointerMove(_, merged) => {
            assert_eq!(merged.get_raw_delta(), Some(Point::new(8.5, 2.0)));
            assert_eq!(merged.get_position(), Point::new(20.0, 14.0));
        }
        other => panic!("expected coalesced PointerMove, got {other:?}"),
    }
    let mut raw_lock: Vec<u8> = Vec::new();
    let lock_ev: GuestHostEvent =
        GuestHostEvent::Window(WindowEvent::PointerLockChanged(wid, true));
    GuestHostEventCodec::encode(&lock_ev, &mut raw_lock).unwrap();
    assert_eq!(GuestHostEventCodec::decode(&raw_lock).unwrap(), lock_ev);
    let mut raw_move: Vec<u8> = Vec::new();
    let move_ev: GuestHostEvent = GuestHostEvent::Window(WindowEvent::PointerMove(wid, p1));
    GuestHostEventCodec::encode(&move_ev, &mut raw_move).unwrap();
    assert_eq!(GuestHostEventCodec::decode(&raw_move).unwrap(), move_ev);
    let mut bridge: AppGuestHostBridge = AppGuestHostBridge::new();
    let encoded_cmd: Vec<u8> =
        AppGuestHostBridge::encode_window_command(&WindowCommand::SetPointerLock(wid, true))
            .expect("SetPointerLock must encode over guest bridge");
    assert_eq!(bridge.push_window_command(&encoded_cmd), 0);
    assert_eq!(
        bridge.drain_pending_window_commands(),
        vec![WindowCommand::SetPointerLock(wid, true)]
    );
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    app.set_exact_physical_viewport(960, 540, 2.0);
    assert_eq!(app.get_window_state().get_physical_width(), 960);
    assert_eq!(app.get_window_state().get_physical_height(), 540);
    app.set_pointer_lock(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(app.is_pointer_locked());
    app.set_pointer_lock(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!app.is_pointer_locked());
}

#[test]
fn web_form_factor_classification_and_mobile_detection() {
    assert_eq!(
        PlatformKind::classify_web_form_factor(
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X)",
            5,
            true,
            390.0,
        ),
        DeviceFormFactor::Phone
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor(
            "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Mobile Safari/537.36",
            5,
            true,
            412.0,
        ),
        DeviceFormFactor::Phone
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Safari/605.1.15",
            5,
            true,
            820.0,
        ),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor(
            "Mozilla/5.0 (Linux; Android 14; Pixel Tablet) AppleWebKit/537.36 Safari/537.36",
            5,
            true,
            800.0,
        ),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor(
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/130.0.0.0 Safari/537.36",
            0,
            false,
            1080.0,
        ),
        DeviceFormFactor::Browser
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("CustomBrowser/1.0", 2, true, 375.0),
        DeviceFormFactor::Phone
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("CustomBrowser/1.0", 2, true, 768.0),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("Mozilla/5.0 (iPod touch)", 5, true, 320.0),
        DeviceFormFactor::Phone
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("Mozilla/5.0 (iPad; CPU OS 17_0)", 5, true, 768.0),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("Mozilla/5.0 Silk/100.0", 5, true, 800.0),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("Mozilla/5.0 (OpenHarmony)", 5, true, 380.0),
        DeviceFormFactor::Phone
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("Mozilla/5.0 (HarmonyOS)", 5, true, 900.0),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("GenericMobile/1.0 Mobile", 0, false, 0.0),
        DeviceFormFactor::Phone
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("CustomTouch/1.0", 2, true, 0.0),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("CustomTouch/1.0", 2, true, f32::NAN),
        DeviceFormFactor::Tablet
    );
    assert_eq!(
        PlatformKind::classify_web_form_factor("CustomBigTouch/1.0", 2, true, 1440.0),
        DeviceFormFactor::Browser
    );
    PlatformKind::set_web_form_factor_override(Some(DeviceFormFactor::Phone));
    assert_eq!(PlatformKind::Web.form_factor(), DeviceFormFactor::Phone);
    assert!(PlatformKind::Web.is_mobile());
    assert!(PlatformKind::Web.is_mobile_or_tablet());
    PlatformKind::set_web_form_factor_override(Some(DeviceFormFactor::Tablet));
    assert_eq!(PlatformKind::Web.form_factor(), DeviceFormFactor::Tablet);
    assert!(PlatformKind::Web.is_mobile());
    assert!(PlatformKind::Web.is_mobile_or_tablet());
    PlatformKind::set_web_form_factor_override(Some(DeviceFormFactor::Browser));
    assert_eq!(PlatformKind::Web.form_factor(), DeviceFormFactor::Browser);
    assert!(!PlatformKind::Web.is_mobile());
    assert!(!PlatformKind::Web.is_mobile_or_tablet());
    PlatformKind::set_web_form_factor_override(None);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_color_to_pixel_and_initial_bg_cover_all_depths_and_themes() {
    let dark_px_24: u64 = linux_x11_color_to_pixel(LINUX_INIT_BG_DARK, 24);
    assert_eq!(dark_px_24, 0x0009_090B);
    let dark_px_32: u64 = linux_x11_color_to_pixel(LINUX_INIT_BG_DARK, 32);
    assert_eq!(dark_px_32, 0xFF09_090B);
    let light_px_24: u64 = linux_x11_color_to_pixel(LINUX_INIT_BG_LIGHT, 24);
    assert_eq!(light_px_24, 0x00FA_FAFA);
    let light_px_32: u64 = linux_x11_color_to_pixel(LINUX_INIT_BG_LIGHT, 32);
    assert_eq!(light_px_32, 0xFFFA_FAFA);
    let sample: Color = Color::rgba(0x12, 0x34, 0x56, 0x80);
    assert_eq!(linux_x11_color_to_pixel(sample, 32), 0x8012_3456);
    assert_eq!(linux_x11_color_to_pixel(sample, 24), 0x0012_3456);
    assert_eq!(
        linux_x11_color_to_pixel(Color::rgba(255, 0, 0, 255), 16),
        0xF800
    );
    assert_eq!(
        linux_x11_color_to_pixel(Color::rgba(0, 255, 0, 255), 16),
        0x07E0
    );
    assert_eq!(
        linux_x11_color_to_pixel(Color::rgba(0, 0, 255, 255), 16),
        0x001F
    );
    assert_eq!(
        linux_x11_color_to_pixel(Color::rgba(255, 255, 255, 255), 16),
        0xFFFF
    );
    assert_eq!(
        linux_x11_color_to_pixel(Color::rgba(255, 0, 0, 255), 15),
        0x7C00
    );
    assert_eq!(
        linux_x11_color_to_pixel(Color::rgba(0, 255, 0, 255), 15),
        0x03E0
    );
    assert_eq!(
        linux_x11_color_to_pixel(Color::rgba(0, 0, 255, 255), 15),
        0x001F
    );
    assert_eq!(linux_x11_color_to_pixel(Color::rgba(0, 0, 0, 255), 15), 0);
    let cfg_auto: WindowConfig = WindowConfig::default();
    assert_eq!(
        linux_initial_window_bg_color(&cfg_auto, ThemeMode::Dark),
        LINUX_INIT_BG_DARK
    );
    assert_eq!(
        linux_initial_window_bg_color(&cfg_auto, ThemeMode::Light),
        LINUX_INIT_BG_LIGHT
    );
    let mut cfg_dark: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = cfg_dark.set_preferred_theme(Some(ThemeMode::Dark));
    assert_eq!(
        linux_initial_window_bg_color(&cfg_dark, ThemeMode::Light),
        LINUX_INIT_BG_DARK
    );
    let mut cfg_light: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = cfg_light.set_preferred_theme(Some(ThemeMode::Light));
    assert_eq!(
        linux_initial_window_bg_color(&cfg_light, ThemeMode::Dark),
        LINUX_INIT_BG_LIGHT
    );
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_window_background_and_raise_with_syms_respect_clear_and_null_guards() {
    static BG_CALLS: AtomicUsize = AtomicUsize::new(0);
    static CLEAR_CALLS: AtomicUsize = AtomicUsize::new(0);
    static RAISE_CALLS: AtomicUsize = AtomicUsize::new(0);
    static FLUSH_CALLS: AtomicUsize = AtomicUsize::new(0);
    static LAST_PIXEL: AtomicU64 = AtomicU64::new(0);
    static LAST_WINDOW: AtomicU64 = AtomicU64::new(0);
    unsafe extern "C" fn mock_set_bg(_dpy: *mut c_void, win: u64, pixel: u64) -> i32 {
        let _: usize = BG_CALLS.fetch_add(1, Ordering::AcqRel);
        LAST_WINDOW.store(win, Ordering::Release);
        LAST_PIXEL.store(pixel, Ordering::Release);
        0
    }
    unsafe extern "C" fn mock_clear(_dpy: *mut c_void, _win: u64) -> i32 {
        let _: usize = CLEAR_CALLS.fetch_add(1, Ordering::AcqRel);
        0
    }
    unsafe extern "C" fn mock_raise(_dpy: *mut c_void, win: u64) -> i32 {
        let _: usize = RAISE_CALLS.fetch_add(1, Ordering::AcqRel);
        LAST_WINDOW.store(win, Ordering::Release);
        0
    }
    unsafe extern "C" fn mock_flush(_dpy: *mut c_void) -> i32 {
        let _: usize = FLUSH_CALLS.fetch_add(1, Ordering::AcqRel);
        0
    }
    BG_CALLS.store(0, Ordering::Release);
    CLEAR_CALLS.store(0, Ordering::Release);
    RAISE_CALLS.store(0, Ordering::Release);
    FLUSH_CALLS.store(0, Ordering::Release);
    LAST_PIXEL.store(0, Ordering::Release);
    LAST_WINDOW.store(0, Ordering::Release);
    let empty: LinuxX11Syms = LinuxX11Syms::default();
    linux_x11_set_window_background(0, 0, LINUX_INIT_BG_DARK, 24, true);
    linux_x11_set_window_background_with_syms(&empty, 1, 77, LINUX_INIT_BG_DARK, 24, true);
    linux_x11_raise_window_with_syms(&empty, 1, 77);
    let syms: LinuxX11Syms = LinuxX11Syms {
        set_window_background: mock_set_bg as *const () as usize,
        clear_window: mock_clear as *const () as usize,
        raise_window: mock_raise as *const () as usize,
        flush: mock_flush as *const () as usize,
        ..LinuxX11Syms::default()
    };
    linux_x11_set_window_background_with_syms(&syms, 0, 77, LINUX_INIT_BG_DARK, 24, true);
    linux_x11_set_window_background_with_syms(&syms, 1, 0, LINUX_INIT_BG_DARK, 24, true);
    linux_x11_raise_window_with_syms(&syms, 0, 77);
    linux_x11_raise_window_with_syms(&syms, 1, 0);
    assert_eq!(BG_CALLS.load(Ordering::Acquire), 0);
    assert_eq!(CLEAR_CALLS.load(Ordering::Acquire), 0);
    assert_eq!(RAISE_CALLS.load(Ordering::Acquire), 0);
    assert_eq!(FLUSH_CALLS.load(Ordering::Acquire), 0);
    linux_x11_set_window_background_with_syms(&syms, 1, 42, LINUX_INIT_BG_DARK, 24, true);
    assert_eq!(BG_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(CLEAR_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(FLUSH_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(LAST_WINDOW.load(Ordering::Acquire), 42);
    assert_eq!(LAST_PIXEL.load(Ordering::Acquire), 0x0009_090B);
    linux_x11_set_window_background_with_syms(&syms, 1, 43, LINUX_INIT_BG_LIGHT, 32, false);
    assert_eq!(BG_CALLS.load(Ordering::Acquire), 2);
    assert_eq!(CLEAR_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(FLUSH_CALLS.load(Ordering::Acquire), 2);
    assert_eq!(LAST_WINDOW.load(Ordering::Acquire), 43);
    assert_eq!(LAST_PIXEL.load(Ordering::Acquire), 0xFFFA_FAFA);
    linux_x11_raise_window_with_syms(&syms, 1, 99);
    assert_eq!(RAISE_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(FLUSH_CALLS.load(Ordering::Acquire), 3);
    assert_eq!(LAST_WINDOW.load(Ordering::Acquire), 99);
    let no_flush: LinuxX11Syms = LinuxX11Syms {
        set_window_background: mock_set_bg as *const () as usize,
        raise_window: mock_raise as *const () as usize,
        ..LinuxX11Syms::default()
    };
    linux_x11_set_window_background_with_syms(&no_flush, 1, 44, LINUX_INIT_BG_DARK, 24, true);
    linux_x11_raise_window_with_syms(&no_flush, 1, 45);
    assert_eq!(BG_CALLS.load(Ordering::Acquire), 3);
    assert_eq!(CLEAR_CALLS.load(Ordering::Acquire), 1);
    assert_eq!(RAISE_CALLS.load(Ordering::Acquire), 2);
    assert_eq!(FLUSH_CALLS.load(Ordering::Acquire), 3);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_platform_background_color_set_visible_and_active_wake_fd_are_headless_safe() {
    let mut linux: LinuxPlatform = LinuxPlatform::default();
    let wake_fd: i32 = linux.get_wake_write_fd();
    if wake_fd >= 0 {
        assert!(LINUX_ACTIVE_WAKE_WRITE_FD.load(Ordering::Acquire) >= 0);
        assert!(linux_wake_active_event_loop());
    }
    let wid_x11: WindowId = WindowId::new(701);
    let wid_wl: WindowId = WindowId::new(702);
    let wid_missing: WindowId = WindowId::new(703);
    let mut rec_x11: LinuxWindowRecord = make_headless_linux_record(wid_x11, false);
    rec_x11.set_revealed(false);
    let _: Option<LinuxWindowRecord> = linux.get_mut_windows().insert(wid_x11, rec_x11);
    let _: Option<LinuxWindowRecord> = linux
        .get_mut_windows()
        .insert(wid_wl, make_headless_linux_record(wid_wl, true));
    linux.set_window_background_color(wid_missing, LINUX_INIT_BG_DARK);
    linux.set_window_background_color(wid_wl, LINUX_INIT_BG_DARK);
    linux.set_window_background_color(wid_x11, LINUX_INIT_BG_DARK);
    if let Some(rec) = linux.get_mut_windows().get_mut(&wid_x11) {
        rec.set_revealed(true);
    }
    linux.set_window_background_color(wid_x11, LINUX_INIT_BG_LIGHT);
    linux
        .apply_command(WindowCommand::SetVisible(wid_x11, true))
        .expect("x11 visible");
    linux
        .apply_command(WindowCommand::SetVisible(wid_wl, true))
        .expect("wl visible");
    linux
        .apply_command(WindowCommand::Close(wid_wl))
        .expect("close wl");
    linux
        .apply_command(WindowCommand::Close(wid_x11))
        .expect("close x11");
    drop(linux);
}

#[cfg(target_os = "windows")]
#[test]
fn windows_colorref_luminance_initial_bg_and_zero_hwnd_guards_succeed() {
    assert_eq!(
        win32_color_to_colorref(Color::rgba(0x12, 0x34, 0x56, 0xFF)),
        0x0056_3412
    );
    assert_eq!(win32_color_to_colorref(WIN32_INIT_BG_DARK), 0x000B_0909);
    assert_eq!(win32_color_to_colorref(WIN32_INIT_BG_LIGHT), 0x00FA_FAFA);
    assert!(win32_color_is_dark(WIN32_INIT_BG_DARK));
    assert!(!win32_color_is_dark(WIN32_INIT_BG_LIGHT));
    assert!(win32_color_is_dark(Color::rgba(0, 0, 0, 255)));
    assert!(!win32_color_is_dark(Color::rgba(255, 255, 255, 255)));
    let cfg_auto: WindowConfig = WindowConfig::default();
    assert_eq!(
        win32_initial_window_bg_color(&cfg_auto, ThemeMode::Dark),
        WIN32_INIT_BG_DARK
    );
    assert_eq!(
        win32_initial_window_bg_color(&cfg_auto, ThemeMode::Light),
        WIN32_INIT_BG_LIGHT
    );
    let mut cfg_dark: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = cfg_dark.set_preferred_theme(Some(ThemeMode::Dark));
    assert_eq!(
        win32_initial_window_bg_color(&cfg_dark, ThemeMode::Light),
        WIN32_INIT_BG_DARK
    );
    let mut cfg_light: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = cfg_light.set_preferred_theme(Some(ThemeMode::Light));
    assert_eq!(
        win32_initial_window_bg_color(&cfg_light, ThemeMode::Dark),
        WIN32_INIT_BG_LIGHT
    );
    win32_apply_window_background_color(0, WIN32_INIT_BG_DARK);
    win32_release_window_background_brush(0);
    let mut win: WindowsPlatform = WindowsPlatform::default();
    win.set_window_background_color(WindowId::new(999), WIN32_INIT_BG_DARK);
}

#[cfg(target_os = "linux")]
fn make_linux_xdnd_window(
    wid: WindowId,
    dpy: *mut c_void,
    win: u64,
    scale: f32,
) -> LinuxWindowRecord {
    let mut rec: LinuxWindowRecord = make_headless_linux_record(wid, false);
    let _: &mut WindowState = rec.get_mut_state().set_scale_factor(scale);
    rec.set_display(dpy as usize);
    rec.set_window(win);
    rec.set_wm_delete_atom(999);
    rec.set_revealed(true);
    rec
}

#[cfg(target_os = "linux")]
fn make_linux_xdnd_client_raw(
    dpy: *mut c_void,
    win: u64,
    msg_type: u64,
    data: [u64; 5],
) -> X11EventRaw {
    let mut raw: X11EventRaw = X11EventRaw { pad: [0; 24] };
    unsafe {
        let slot: &mut X11ClientMessageEvent = &mut *(&raw mut raw).cast::<X11ClientMessageEvent>();
        (slot.event_type, slot.send_event, slot.display) = (X11_CLIENT_MESSAGE, 1, dpy);
        (slot.window, slot.message_type, slot.format, slot.data) = (win, msg_type, 32, data);
    }
    raw
}

#[cfg(target_os = "linux")]
fn make_linux_xdnd_selection_raw(
    dpy: *mut c_void,
    requestor: u64,
    selection: u64,
    target: u64,
    property: u64,
) -> X11EventRaw {
    let mut raw: X11EventRaw = X11EventRaw { pad: [0; 24] };
    unsafe {
        let slot: &mut X11SelectionEvent = &mut *(&raw mut raw).cast::<X11SelectionEvent>();
        (slot.event_type, slot.send_event, slot.display) = (X11_SELECTION_NOTIFY, 1, dpy);
        (
            slot.requestor,
            slot.selection,
            slot.target,
            slot.property,
            slot.time,
        ) = (requestor, selection, target, property, 123);
    }
    raw
}

#[cfg(target_os = "linux")]
fn make_linux_xdnd_destroy_raw(dpy: *mut c_void, win: u64) -> X11EventRaw {
    let mut raw: X11EventRaw = X11EventRaw { pad: [0; 24] };
    unsafe {
        let slot: &mut X11KeyOrButtonEvent = &mut *(&raw mut raw).cast::<X11KeyOrButtonEvent>();
        (slot.event_type, slot.display, slot.window, slot.same_screen) =
            (X11_DESTROY_NOTIFY, dpy, win, 1);
    }
    raw
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn linux_xdnd_mock_intern(
    _dpy: *mut c_void,
    name: *const c_char,
    _only_if_exists: i32,
) -> u64 {
    let bytes: &[u8] = unsafe { CStr::from_ptr(name).to_bytes() };
    match bytes {
        b"XdndAware" => 1,
        b"XdndEnter" => 2,
        b"XdndPosition" => 3,
        b"XdndStatus" => 4,
        b"XdndLeave" => 5,
        b"XdndDrop" => 6,
        b"XdndFinished" => 7,
        b"XdndSelection" => 8,
        b"XdndActionCopy" => 9,
        b"XdndTypeList" => 10,
        b"text/uri-list" => 11,
        b"EUV_XDND_SELECTION" => 12,
        _ => 0,
    }
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn linux_xdnd_mock_screen(_dpy: *mut c_void) -> i32 {
    0
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn linux_xdnd_mock_root(_dpy: *mut c_void, _screen: i32) -> u64 {
    0x9000
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn linux_xdnd_mock_translate(
    _dpy: *mut c_void,
    _src_w: u64,
    _dst_w: u64,
    sx: i32,
    sy: i32,
    dx: *mut i32,
    dy: *mut i32,
    ch: *mut u64,
) -> i32 {
    unsafe {
        (*dx, *dy, *ch) = (sx - 100, sy - 200, 0);
    }
    1
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn linux_xdnd_mock_noop_ptr(_ptr: *mut c_void) -> i32 {
    0
}

#[cfg(target_os = "linux")]
unsafe extern "C" fn linux_xdnd_mock_convert_noop(
    _dpy: *mut c_void,
    _sel: u64,
    _tgt: u64,
    _prop: u64,
    _req: u64,
    _time: u64,
) -> i32 {
    0
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xdnd_init_hover_and_leave_roundtrip_via_mock_syms() {
    static CHANGE_PROP_COUNT: AtomicUsize = AtomicUsize::new(0);
    static CHANGE_PROP_VER: AtomicU64 = AtomicU64::new(0);
    static SEND_COUNT: AtomicUsize = AtomicUsize::new(0);
    static URI_PAYLOAD: &[u8] =
        b"file:///home/user/hello%20world.png\r\nfile://localhost/tmp/%E4%B8%AD%E6%96%87.txt\r\n";
    unsafe extern "C" fn mock_change_prop(
        _: *mut c_void,
        _: u64,
        _: u64,
        _: u64,
        _: i32,
        _: i32,
        data: *const u8,
        _: i32,
    ) -> i32 {
        let _: usize = CHANGE_PROP_COUNT.fetch_add(1, Ordering::AcqRel);
        if !data.is_null() {
            CHANGE_PROP_VER.store(unsafe { *data.cast::<u64>() }, Ordering::Release);
        }
        0
    }
    unsafe extern "C" fn mock_get_prop(
        _: *mut c_void,
        _: u64,
        prop: u64,
        _: isize,
        _: isize,
        _: i32,
        _: u64,
        ty: *mut u64,
        fmt: *mut i32,
        nitems: *mut usize,
        after: *mut usize,
        ret: *mut *mut u8,
    ) -> i32 {
        unsafe {
            *after = 0;
            if prop == 12 {
                (*ty, *fmt, *nitems, *ret) =
                    (11, 8, URI_PAYLOAD.len(), URI_PAYLOAD.as_ptr().cast_mut());
                0
            } else {
                (*ty, *fmt, *nitems, *ret) = (0, 0, 0, null_mut());
                1
            }
        }
    }
    unsafe extern "C" fn mock_send(
        _: *mut c_void,
        _: u64,
        _: i32,
        _: isize,
        _: *mut X11EventRaw,
    ) -> i32 {
        let _: usize = SEND_COUNT.fetch_add(1, Ordering::AcqRel);
        0
    }
    let syms: LinuxX11Syms = LinuxX11Syms {
        default_screen: linux_xdnd_mock_screen as *const () as usize,
        root_window: linux_xdnd_mock_root as *const () as usize,
        flush: linux_xdnd_mock_noop_ptr as *const () as usize,
        free: linux_xdnd_mock_noop_ptr as *const () as usize,
        intern_atom: linux_xdnd_mock_intern as *const () as usize,
        change_property: mock_change_prop as *const () as usize,
        get_window_property: mock_get_prop as *const () as usize,
        convert_selection: linux_xdnd_mock_convert_noop as *const () as usize,
        send_event: mock_send as *const () as usize,
        translate_coordinates: linux_xdnd_mock_translate as *const () as usize,
        ..LinuxX11Syms::default()
    };
    let (dpy, win, src, wid): (*mut c_void, u64, u64, WindowId) = (
        0x1234usize as *mut c_void,
        0x7701,
        0x8801,
        WindowId::new(881),
    );
    let mut windows: HashMap<WindowId, LinuxWindowRecord> =
        HashMap::from([(wid, make_linux_xdnd_window(wid, dpy, win, 2.0))]);
    let mut ime: HashMap<WindowId, LinuxImeWindowState> = HashMap::new();
    let mut events: Vec<WindowEvent> = Vec::new();
    unsafe {
        linux_x11_init_xdnd(&syms, null_mut(), win);
        linux_x11_init_xdnd(&syms, dpy, 0);
        linux_x11_init_xdnd(&LinuxX11Syms::default(), dpy, win);
        linux_x11_init_xdnd(&syms, dpy, win);
    }
    assert_eq!(CHANGE_PROP_COUNT.load(Ordering::Acquire), 1);
    assert_eq!(CHANGE_PROP_VER.load(Ordering::Acquire), 5);
    let packed: u64 = (340u64 << 16) | 560u64;
    let mut seq: [X11EventRaw; 6] = [
        make_linux_xdnd_client_raw(dpy, win, 500, [999, 0, 0, 0, 0]),
        make_linux_xdnd_client_raw(dpy, win, 2, [src, 5 << 24, 11, 0, 0]),
        make_linux_xdnd_client_raw(dpy, win, 3, [src, 0, packed, 42, 9]),
        make_linux_xdnd_selection_raw(dpy, win, 8, 11, 12),
        make_linux_xdnd_client_raw(dpy, win, 5, [src, 0, 0, 0, 0]),
        make_linux_xdnd_destroy_raw(dpy, win),
    ];
    for raw in seq.iter_mut() {
        unsafe {
            linux_x11_process_raw_event_with_syms(&syms, raw, &mut windows, &mut ime, &mut events);
        }
    }
    assert_eq!(
        events,
        vec![
            WindowEvent::CloseRequested(wid),
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Hovered(
                    vec![
                        "/home/user/hello world.png".to_string(),
                        "/tmp/中文.txt".to_string()
                    ],
                    Point::new(120.0, 180.0),
                ),
            ),
            WindowEvent::FileDrop(wid, FileDropEvent::Cancelled),
            WindowEvent::System(SystemEvent::Terminate),
        ]
    );
    assert!(SEND_COUNT.load(Ordering::Acquire) >= 1);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xdnd_type_list_and_drop_roundtrip_via_mock_syms() {
    static TYPE_LIST_HIT: [u64; 3] = [90, 11, 92];
    static TYPE_LIST_MISS: [u64; 2] = [90, 91];
    static URI_DROP: &[u8] = b"file:///tmp/dropped.png\r\n";
    static MODE: AtomicUsize = AtomicUsize::new(1);
    static LAST_FIN_FLAGS: AtomicU64 = AtomicU64::new(99);
    unsafe extern "C" fn mock_get_prop(
        _: *mut c_void,
        _: u64,
        prop: u64,
        _: isize,
        _: isize,
        _: i32,
        _: u64,
        ty: *mut u64,
        fmt: *mut i32,
        nitems: *mut usize,
        after: *mut usize,
        ret: *mut *mut u8,
    ) -> i32 {
        unsafe {
            *after = 0;
            if prop == 10 {
                let slice: &[u64] = if MODE.load(Ordering::Acquire) == 1 {
                    &TYPE_LIST_HIT
                } else {
                    &TYPE_LIST_MISS
                };
                (*ty, *fmt, *nitems, *ret) =
                    (4, 32, slice.len(), slice.as_ptr().cast::<u8>().cast_mut());
                0
            } else if prop == 12 {
                (*ty, *fmt, *nitems, *ret) = (11, 8, URI_DROP.len(), URI_DROP.as_ptr().cast_mut());
                0
            } else {
                (*ty, *fmt, *nitems, *ret) = (0, 0, 0, null_mut());
                1
            }
        }
    }
    unsafe extern "C" fn mock_send(
        _: *mut c_void,
        _: u64,
        _: i32,
        _: isize,
        ev: *mut X11EventRaw,
    ) -> i32 {
        let cm: X11ClientMessageEvent = unsafe { *ev.cast::<X11ClientMessageEvent>() };
        if cm.message_type == 7 {
            LAST_FIN_FLAGS.store(cm.data[1], Ordering::Release);
        }
        0
    }
    let syms: LinuxX11Syms = LinuxX11Syms {
        free: linux_xdnd_mock_noop_ptr as *const () as usize,
        intern_atom: linux_xdnd_mock_intern as *const () as usize,
        get_window_property: mock_get_prop as *const () as usize,
        convert_selection: linux_xdnd_mock_convert_noop as *const () as usize,
        send_event: mock_send as *const () as usize,
        ..LinuxX11Syms::default()
    };
    let (dpy, win, src, wid): (*mut c_void, u64, u64, WindowId) = (
        0x2345usize as *mut c_void,
        0x7702,
        0x8802,
        WindowId::new(882),
    );
    let mut windows: HashMap<WindowId, LinuxWindowRecord> =
        HashMap::from([(wid, make_linux_xdnd_window(wid, dpy, win, 0.0))]);
    let mut ime: HashMap<WindowId, LinuxImeWindowState> = HashMap::new();
    let mut events: Vec<WindowEvent> = Vec::new();
    unsafe {
        linux_x11_init_xdnd(&syms, dpy, win);
    }
    let packed: u64 = (120u64 << 16) | 240u64;
    let mut seq: [X11EventRaw; 7] = [
        make_linux_xdnd_client_raw(dpy, win, 2, [src, (5 << 24) | 1, 90, 91, 92]),
        make_linux_xdnd_client_raw(dpy, win, 3, [src, 0, packed, 10, 9]),
        make_linux_xdnd_client_raw(dpy, win, 6, [src, 0, 11, 0, 0]),
        make_linux_xdnd_selection_raw(dpy, win, 8, 11, 12),
        make_linux_xdnd_client_raw(dpy, win, 2, [src, (5 << 24) | 1, 90, 91, 92]),
        make_linux_xdnd_client_raw(dpy, win, 6, [src, 0, 12, 0, 0]),
        make_linux_xdnd_destroy_raw(dpy, win),
    ];
    for (idx, raw) in seq.iter_mut().enumerate() {
        if idx == 4 {
            MODE.store(2, Ordering::Release);
        }
        unsafe {
            linux_x11_process_raw_event_with_syms(&syms, raw, &mut windows, &mut ime, &mut events);
        }
    }
    assert_eq!(
        events,
        vec![
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Dropped(
                    vec!["/tmp/dropped.png".to_string()],
                    Point::new(120.0, 240.0)
                )
            ),
            WindowEvent::System(SystemEvent::Terminate),
        ]
    );
    assert_eq!(LAST_FIN_FLAGS.load(Ordering::Acquire), 0);
}

#[cfg(target_os = "linux")]
#[test]
fn linux_x11_xdnd_missing_syms_and_property_guards() {
    let (dpy, win, src, wid): (*mut c_void, u64, u64, WindowId) = (
        0x3456usize as *mut c_void,
        0x7703,
        0x8803,
        WindowId::new(883),
    );
    let empty: LinuxX11Syms = LinuxX11Syms::default();
    let intern_only: LinuxX11Syms = LinuxX11Syms {
        intern_atom: linux_xdnd_mock_intern as *const () as usize,
        ..LinuxX11Syms::default()
    };
    linux_x11_flush_if_present(&empty, null_mut());
    linux_x11_flush_if_present(&empty, dpy);
    assert!(linux_x11_read_property_bytes(&empty, null_mut(), win, 12, true, 0, 8).is_none());
    assert!(linux_x11_read_property_bytes(&empty, dpy, 0, 12, true, 0, 8).is_none());
    assert!(linux_x11_read_property_bytes(&empty, dpy, win, 0, true, 0, 8).is_none());
    assert!(linux_x11_read_property_bytes(&empty, dpy, win, 12, true, 0, 8).is_none());
    let mut windows: HashMap<WindowId, LinuxWindowRecord> =
        HashMap::from([(wid, make_linux_xdnd_window(wid, dpy, win, 0.0))]);
    let mut ime: HashMap<WindowId, LinuxImeWindowState> = HashMap::new();
    let mut events: Vec<WindowEvent> = Vec::new();
    unsafe {
        linux_x11_init_xdnd(&intern_only, dpy, win);
    }
    let packed: u64 = (100u64 << 16) | 200u64;
    let mut seq: [X11EventRaw; 6] = [
        make_linux_xdnd_client_raw(dpy, win, 2, [src, (5 << 24) | 1, 90, 91, 92]),
        make_linux_xdnd_client_raw(dpy, win, 2, [src, 5 << 24, 11, 0, 0]),
        make_linux_xdnd_client_raw(dpy, win, 3, [src, 0, packed, 13, 9]),
        make_linux_xdnd_client_raw(dpy, win, 6, [src, 0, 14, 0, 0]),
        make_linux_xdnd_destroy_raw(dpy, win),
        make_linux_xdnd_selection_raw(dpy, win, 8, 11, 12),
    ];
    for raw in seq.iter_mut() {
        unsafe {
            linux_x11_process_raw_event_with_syms(&empty, raw, &mut windows, &mut ime, &mut events);
        }
    }
    assert_eq!(
        events,
        vec![
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Hovered(Vec::new(), Point::new(100.0, 200.0))
            ),
            WindowEvent::System(SystemEvent::Terminate),
        ]
    );
}

#[test]
fn web_runtime_queue_error_tracker_and_speech_bridge_contracts() {
    let mut queue: WebDeferredEventQueue = WebDeferredEventQueue::default();
    assert!(queue.is_empty());
    for idx in 0..(WEB_DEFERRED_EVENT_CAP + 4) {
        queue.push(WebDeferredEvent::TextInput(format!("ev-{idx}")));
    }
    assert_eq!(queue.len(), WEB_DEFERRED_EVENT_CAP);
    assert_eq!(queue.dropped_overflow_count(), 4);
    let mut drained: Vec<WebDeferredEvent> = Vec::new();
    let drained_count: usize = queue.drain_into(&mut drained);
    assert_eq!(drained_count, WEB_DEFERRED_EVENT_CAP);
    assert!(queue.is_empty());
    assert_eq!(
        drained.first(),
        Some(&WebDeferredEvent::TextInput("ev-4".to_string()))
    );
    let mut tracker: WebFrameErrorTracker = WebFrameErrorTracker::default();
    assert!(!tracker.is_backoff_active(1000.0));
    let first: u32 = tracker.record_error(1000.0);
    assert_eq!(first, 1);
    assert!(WebFrameErrorTracker::should_log_error(first));
    assert!(tracker.is_backoff_active(1050.0));
    assert!(!tracker.is_backoff_active(1100.0));
    for step in 2..=WEB_FRAME_ERROR_BACKOFF_CAP {
        let cnt: u32 = tracker.record_error(1000.0 + f64::from(step) * 5000.0);
        assert_eq!(cnt, step);
    }
    assert!(tracker.is_paused_at_cap());
    assert!(tracker.is_backoff_active(tracker.get_next_retry_ms() + 100.0));
    assert!(!tracker.try_recover_on_wakeup(tracker.get_next_retry_ms() - 1.0));
    assert!(tracker.try_recover_on_wakeup(tracker.get_next_retry_ms()));
    assert!(!tracker.is_paused_at_cap());
    assert_eq!(tracker.get_consecutive_errors(), 0);
    let err_slot: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let err_cb_slot: Rc<RefCell<Option<String>>> = Rc::clone(&err_slot);
    let started: bool = WebSpeechBridge::web_speech_start_continuous_stt_with_error(
        "en-US",
        Rc::new(|_txt: String, _is_final: bool| {}),
        Rc::new(move |reason: String| {
            *err_cb_slot.borrow_mut() = Some(reason);
        }),
    );
    assert!(!started);
    assert_eq!(
        err_slot.borrow().as_deref(),
        Some("speech_recognition_unavailable")
    );
    WebSpeechBridge::web_speech_stop();
}

#[test]
fn secure_storage_and_bg_task_report_honest_os_backing() {
    let mut vault: SecureStorage =
        SecureStorage::with_master_key("os-backing-test".to_string(), [7u8; 32]);
    assert!(!vault.is_os_backed());
    vault.set("tok", b"secret", 10).expect("set secret");
    let mut sched: BackgroundTaskScheduler = BackgroundTaskScheduler::default();
    assert!(!sched.is_os_backed());
    let task_id: u64 = sched
        .schedule_once("sync-job".to_string(), BackgroundTaskPolicy::default(), 50)
        .expect("schedule task");
    let handled: bool = SystemCapabilities::dispatch_native_action("keychain", "set", "tok");
    assert_eq!(vault.is_os_backed(), handled);
    let bg_handled: bool =
        SystemCapabilities::dispatch_native_action("bg_task", "schedule", "sync-job");
    assert_eq!(sched.is_os_backed(), bg_handled);
    assert!(sched.cancel(task_id));
}
