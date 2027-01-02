use super::*;

#[test]
fn platform_kind_supports_all_13_targets_and_capabilities_matrix() {
    let legacy_seven: [PlatformKind; 7] = PlatformKind::all_targets();
    assert_eq!(legacy_seven.len(), 7);
    let all_thirteen: [PlatformKind; 13] = PlatformKind::all_supported_targets();
    assert_eq!(all_thirteen.len(), 13);
    for kind in all_thirteen {
        let id: &str = kind.as_str();
        assert_eq!(PlatformKind::from_str_id(id), Some(kind));
        let caps: PlatformCapabilities = PlatformCapabilities::for_platform(kind);
        let backend: Box<dyn PlatformBackend> = GpuFrameSubmission::create_platform_for_kind(kind);
        assert_eq!(backend.kind(), kind);
        if kind.is_wearable() {
            assert!(caps.get_rotary_input());
            assert!(caps.get_always_on_display());
            assert_eq!(kind.form_factor(), DeviceFormFactor::Watch);
        }
        if kind.is_mini_container() {
            assert!(caps.get_capsule_chrome());
            assert!(caps.get_local_storage());
            assert_eq!(kind.form_factor(), DeviceFormFactor::MiniProgram);
        }
        if kind.is_terminal() {
            assert!(caps.get_terminal_cells());
            assert_eq!(kind.form_factor(), DeviceFormFactor::Terminal);
        }
        if kind.is_harmony() {
            assert!(caps.get_distributed_continuation());
            assert!(caps.get_local_storage());
        }
        let a11y_role: &str = A11yRole::Button.native_role_name(kind);
        assert!(!a11y_role.is_empty());
        let perm_key: &str = SystemPermission::Notifications.native_key(kind);
        assert!(!perm_key.is_empty());
        let proto: ProtocolRegistration = ProtocolRegistration::new(
            "euv".to_string(),
            "Euv App".to_string(),
            "dev.euv".to_string(),
        );
        let entry: ProtocolManifestEntry = proto.platform_descriptor(kind);
        assert!(!entry.get_descriptor().is_empty());
        let hub: PlatformServiceHub = PlatformServiceHub::new(kind);
        assert_eq!(hub.get_platform(), kind);
    }
    assert_eq!(
        PlatformKind::from_str_id("ohos"),
        Some(PlatformKind::HarmonyOs)
    );
    assert_eq!(
        PlatformKind::from_str_id("watch"),
        Some(PlatformKind::Wearable)
    );
    assert_eq!(
        PlatformKind::from_str_id("tui"),
        Some(PlatformKind::Terminal)
    );
    assert_eq!(
        PlatformKind::from_str_id("cli"),
        Some(PlatformKind::TerminalCli)
    );
}

#[test]
fn terminal_tui_and_static_cli_mode_resolution_streams_and_exit_code() {
    let tui_probe: TerminalTtyProbe = TerminalTtyProbe::new(
        true,
        true,
        true,
        TerminalColorCapability::TrueColor,
        false,
        120,
        40,
    );
    assert_eq!(
        tui_probe.resolve_mode(TerminalHostMode::Auto),
        TerminalHostMode::InteractiveTui
    );
    assert!(tui_probe.allows_ansi());
    let mut tui_host: TerminalPlatform =
        TerminalPlatform::from_probe(TerminalHostMode::Auto, tui_probe);
    assert_eq!(tui_host.kind(), PlatformKind::Terminal);
    assert_eq!(tui_host.host_vendor_name(), TERMINAL_VENDOR_TUI);
    assert_eq!(tui_host.render_mode(), TerminalRenderMode::InteractiveTui);
    let tui_state: WindowState = tui_host
        .create_window(&WindowConfig::default())
        .expect("create tui window");
    let tui_win: WindowId = tui_state.get_id();
    let raw: RawWindowHandle = tui_host.raw_window_handle(tui_win);
    assert_eq!(
        raw,
        RawWindowHandle::TerminalPty {
            fd: UNIX_STDOUT_FD,
            is_tty: true,
        }
    );
    tui_host.handle_terminal_resize(100, 30);
    let resize_events: Vec<WindowEvent> = tui_host.poll_events();
    assert!(resize_events.iter().any(
        |window_event: &WindowEvent| matches!(window_event, WindowEvent::Resized(id, 800, 480, _) if *id == tui_win)
    ));
    assert!(
        resize_events
            .iter()
            .any(|host_event: &WindowEvent| matches!(
                host_event,
                WindowEvent::System(SystemEvent::Resize { .. })
            ))
    );
    let pipe_probe: TerminalTtyProbe = TerminalTtyProbe::new(
        false,
        false,
        true,
        TerminalColorCapability::None,
        false,
        80,
        24,
    );
    assert_eq!(
        pipe_probe.resolve_mode(TerminalHostMode::Auto),
        TerminalHostMode::StaticCli
    );
    assert!(!pipe_probe.allows_ansi());
    let mut cli_host: TerminalPlatform =
        TerminalPlatform::from_probe(TerminalHostMode::Auto, pipe_probe);
    assert_eq!(cli_host.kind(), PlatformKind::TerminalCli);
    assert_eq!(cli_host.host_vendor_name(), TERMINAL_VENDOR_CLI);
    assert_eq!(cli_host.render_mode(), TerminalRenderMode::StaticPlainText);
    let cli_state: WindowState = cli_host
        .create_window(&WindowConfig::default())
        .expect("create cli window");
    let cli_win: WindowId = cli_state.get_id();
    cli_host
        .present_terminal_output(cli_win, "\x1b[31mERROR\x1b[0m\n")
        .expect("present cli");
    cli_host.write_stderr("diagnostic line\n").expect("stderr");
    assert_eq!(cli_host.stdout_text(), "\x1b[31mERROR\x1b[0m\n");
    assert_eq!(cli_host.stderr_text(), "diagnostic line\n");
    cli_host.request_exit_with_code(42);
    assert_eq!(cli_host.get_exit_code(), 42);
    let exit_events: Vec<WindowEvent> = cli_host.poll_events();
    assert!(exit_events.iter().any(|ui_event: &WindowEvent| matches!(
        ui_event,
        WindowEvent::System(SystemEvent::Terminate)
    )));
    let no_color_probe: TerminalTtyProbe = TerminalTtyProbe::new(
        false,
        true,
        true,
        TerminalColorCapability::TrueColor,
        true,
        80,
        24,
    );
    assert!(!no_color_probe.allows_ansi());
    let no_color_host: TerminalPlatform =
        TerminalPlatform::from_probe(TerminalHostMode::StaticCli, no_color_probe);
    assert_eq!(
        no_color_host.render_mode(),
        TerminalRenderMode::StaticPlainText
    );
}

#[test]
fn terminal_raw_guard_restores_on_normal_drop_and_panic_unwind() {
    let normal_sink: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    {
        let guard: TerminalRawGuard =
            TerminalRawGuard::enter_captured(true, true, true, true, Some(Rc::clone(&normal_sink)));
        assert!(!guard.get_restored());
        let entered: String = normal_sink.borrow().clone();
        assert!(entered.contains(TERMINAL_SEQ_ENTER_ALT_SCREEN));
        assert!(entered.contains(TERMINAL_SEQ_HIDE_CURSOR));
        assert!(entered.contains(TERMINAL_SEQ_ENABLE_MOUSE));
        assert!(entered.contains(TERMINAL_SEQ_ENABLE_PASTE));
    }
    let after_normal: String = normal_sink.borrow().clone();
    assert!(after_normal.contains(TERMINAL_SEQ_DISABLE_PASTE));
    assert!(after_normal.contains(TERMINAL_SEQ_DISABLE_MOUSE));
    assert!(after_normal.contains(TERMINAL_SEQ_SHOW_CURSOR));
    assert!(after_normal.contains(TERMINAL_SEQ_LEAVE_ALT_SCREEN));
    assert!(after_normal.contains(TERMINAL_SEQ_RESET_SGR));
    let panic_sink: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let panic_sink_clone: Rc<RefCell<String>> = Rc::clone(&panic_sink);
    let unwind_res: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(move || {
        let _guard: TerminalRawGuard =
            TerminalRawGuard::enter_captured(true, true, true, true, Some(panic_sink_clone));
        panic!("simulated tui panic");
    }));
    assert!(unwind_res.is_err());
    let after_panic: String = panic_sink.borrow().clone();
    assert!(after_panic.contains(TERMINAL_SEQ_LEAVE_ALT_SCREEN));
    assert!(after_panic.contains(TERMINAL_SEQ_SHOW_CURSOR));
    assert!(after_panic.contains(TERMINAL_SEQ_DISABLE_MOUSE));
}

#[test]
fn terminal_vt_parser_decodes_keys_utf8_mouse_sgr_paste_and_split_chunks() {
    let wid: WindowId = WindowId::new(1);
    let mut parser: TerminalInputParser = TerminalInputParser::default();
    let utf8_events: Vec<WindowEvent> = parser.feed(wid, "A中".as_bytes());
    assert!(
        utf8_events
            .iter()
            .any(|window_event: &WindowEvent| matches!(window_event, WindowEvent::TextInput(_, source_val) if source_val == "A"))
    );
    assert!(
        utf8_events
            .iter()
            .any(|host_event: &WindowEvent| matches!(host_event, WindowEvent::TextInput(_, scale_val) if scale_val == "中"))
    );
    let part1: Vec<WindowEvent> = parser.feed(wid, b"\x1b[");
    assert!(part1.is_empty());
    let part2: Vec<WindowEvent> = parser.feed(wid, b"A\x1b[Z\x1b[3~");
    assert!(part2.iter().any(
        |ui_event: &WindowEvent| matches!(ui_event, WindowEvent::KeyDown(_, entry_index) if entry_index.get_code() == KeyCode::ArrowUp)
    ));
    assert!(part2.iter().any(|dispatched_event: &WindowEvent| matches!(
        dispatched_event,
        WindowEvent::KeyDown(_, axis_index) if axis_index.get_code() == KeyCode::Tab && axis_index.get_modifiers().get_shift()
    )));
    assert!(part2.iter().any(
        |event_item: &WindowEvent| matches!(event_item, WindowEvent::KeyDown(_, key_val) if key_val.get_code() == KeyCode::Delete)
    ));
    let mouse_events: Vec<WindowEvent> = parser.feed(
        wid,
        b"\x1b[<0;10;5M\x1b[<32;11;5M\x1b[<0;11;5m\x1b[<65;11;5M",
    );
    assert!(
        mouse_events
            .iter()
            .any(|window_event_primary: &WindowEvent| matches!(
                window_event_primary,
                WindowEvent::PointerDown(_, _)
            ))
    );
    assert!(
        mouse_events
            .iter()
            .any(|window_event_secondary: &WindowEvent| matches!(
                window_event_secondary,
                WindowEvent::PointerMove(_, _)
            ))
    );
    assert!(
        mouse_events
            .iter()
            .any(|window_event_next: &WindowEvent| matches!(
                window_event_next,
                WindowEvent::PointerUp(_, _)
            ))
    );
    assert!(
        mouse_events
            .iter()
            .any(|window_event_alt: &WindowEvent| matches!(
                window_event_alt,
                WindowEvent::Scroll(_, delta) if delta.get_y() > 0.0
            ))
    );
    let paste_events: Vec<WindowEvent> = parser.feed(wid, b"\x1b[200~hello world\x1b[201~");
    assert!(
        paste_events.iter().any(
            |window_event_inner: &WindowEvent| matches!(window_event_inner, WindowEvent::TextInput(_, series_item) if series_item == "hello world")
        )
    );
    let ctrl_c_events: Vec<WindowEvent> = parser.feed(wid, b"\x03");
    assert!(
        ctrl_c_events
            .iter()
            .any(|window_event_local: &WindowEvent| matches!(
                window_event_local,
                WindowEvent::CloseRequested(_)
            ))
    );
    assert!(
        ctrl_c_events
            .iter()
            .any(|window_event_cur: &WindowEvent| matches!(
                window_event_cur,
                WindowEvent::System(SystemEvent::Terminate)
            ))
    );
}

#[test]
fn wearable_all_vendors_round_safe_area_crown_aod_and_gestures() {
    let vendors: [WearableVendor; 9] = WearableVendor::all_vendors();
    assert_eq!(vendors.len(), 9);
    for vendor in vendors {
        let mut host: WearablePlatform = WearablePlatform::for_vendor(vendor);
        assert_eq!(host.kind(), PlatformKind::Wearable);
        assert_eq!(host.host_vendor_name(), vendor.as_str());
        let win_state: WindowState = host
            .create_window(&WindowConfig::default())
            .expect("create wearable window");
        let wid: WindowId = win_state.get_id();
        let state: WindowState = host.window_state(wid).expect("wearable state");
        let safe: SafeAreaInsets = state.get_safe_area();
        if host.get_profile().get_shape() == WearableShape::Round {
            let expected_margin: f32 =
                (host.get_profile().get_logical_width() as f32) * (1.0 - FRAC_1_SQRT_2) * 0.5;
            assert!((safe.get_top() - expected_margin).abs() < 0.25);
            assert!((safe.get_left() - expected_margin).abs() < 0.25);
        }
        let scale: f32 = host.get_profile().compact_scale();
        assert!((WEARABLE_MIN_COMPACT_SCALE..=WEARABLE_MAX_COMPACT_SCALE).contains(&scale));
    }
    let round_chin: SafeAreaInsets =
        WearablePlatform::compute_safe_area(WearableShape::Round, 200.0, 200.0, 40.0);
    assert!(round_chin.get_bottom() >= 40.0);
    let mut watch: WearablePlatform = WearablePlatform::for_vendor(WearableVendor::WearOs);
    let _: WindowState = watch
        .create_window(&WindowConfig::default())
        .expect("wearos win");
    let scroll_evs: Vec<WindowEvent> = watch.handle_crown_input(WearableCrownInput::new(
        2.0,
        4.0,
        WearableCrownMode::Scroll,
        true,
    ));
    assert!(scroll_evs.iter().any(|window_event: &WindowEvent| matches!(
        window_event,
        WindowEvent::Scroll(_, point_val) if point_val.get_y() > 0.0
    )));
    let frac_evs: Vec<WindowEvent> = watch.handle_crown_input(WearableCrownInput::new(
        0.5,
        1.0,
        WearableCrownMode::FocusStep,
        true,
    ));
    assert!(frac_evs.is_empty());
    let step_evs: Vec<WindowEvent> = watch.handle_crown_input(WearableCrownInput::new(
        0.6,
        1.0,
        WearableCrownMode::FocusStep,
        true,
    ));
    assert!(step_evs.iter().any(|host_event: &WindowEvent| matches!(
        host_event,
        WindowEvent::KeyDown(_, entry_index) if entry_index.get_code() == KeyCode::Tab && !entry_index.get_modifiers().get_shift()
    )));
    let dir_evs: Vec<WindowEvent> = watch.handle_crown_input(WearableCrownInput::new(
        -1.0,
        -2.0,
        WearableCrownMode::DirectionalStep,
        true,
    ));
    assert!(dir_evs.iter().any(
        |ui_event: &WindowEvent| matches!(ui_event, WindowEvent::KeyDown(_, axis_index) if axis_index.get_code() == KeyCode::ArrowUp)
    ));
    let aod_evs: Vec<WindowEvent> = watch.enter_ambient();
    assert!(watch.is_frame_pump_paused());
    assert_eq!(
        watch.get_ambient_mode(),
        WearableAmbientMode::AlwaysOnAmbient
    );
    assert!(
        aod_evs
            .iter()
            .any(|dispatched_event: &WindowEvent| matches!(
                dispatched_event,
                WindowEvent::System(SystemEvent::LowPowerModeChanged(true))
            ))
    );
    let pulse: Option<WindowEvent> = watch.pulse_ambient_tick();
    assert!(matches!(pulse, Some(WindowEvent::RedrawRequested(_))));
    let wake_evs: Vec<WindowEvent> =
        watch.handle_hardware_gesture(WearableHardwareGesture::WristRaise);
    assert!(!watch.is_frame_pump_paused());
    assert_eq!(watch.get_ambient_mode(), WearableAmbientMode::Interactive);
    assert!(wake_evs.iter().any(|event_item: &WindowEvent| matches!(
        event_item,
        WindowEvent::System(SystemEvent::Foreground)
    )));
    let palm_evs: Vec<WindowEvent> =
        watch.handle_hardware_gesture(WearableHardwareGesture::PalmCover);
    assert!(watch.is_frame_pump_paused());
    assert_eq!(watch.get_ambient_mode(), WearableAmbientMode::ScreenOff);
    assert!(
        palm_evs
            .iter()
            .any(|window_event_primary: &WindowEvent| matches!(
                window_event_primary,
                WindowEvent::System(SystemEvent::Background)
            ))
    );
    let back_evs: Vec<WindowEvent> =
        watch.handle_hardware_gesture(WearableHardwareGesture::SideButtonPress);
    assert!(
        back_evs
            .iter()
            .any(|window_event_secondary: &WindowEvent| matches!(
                window_event_secondary,
                WindowEvent::System(SystemEvent::BackPressed)
            ))
    );
}

#[test]
fn wearable_vendor_from_str_id_and_vivo_blueos_round_and_gt_parity() {
    let cases: [(&str, WearableVendor); 21] = [
        ("vivo", WearableVendor::VivoBlueOsWatch),
        ("vivo-watch", WearableVendor::VivoBlueOsWatch),
        ("blueos", WearableVendor::VivoBlueOsWatch),
        ("blueos-watch", WearableVendor::VivoBlueOsWatch),
        ("vivo-blueos", WearableVendor::VivoBlueOsWatch),
        ("  BlueOS-Watch  ", WearableVendor::VivoBlueOsWatch),
        ("oppo", WearableVendor::OppoColorOsWatch),
        ("oppo-watch", WearableVendor::OppoColorOsWatch),
        ("coloros-watch", WearableVendor::OppoColorOsWatch),
        ("wearos", WearableVendor::WearOs),
        ("watchos", WearableVendor::WatchOs),
        ("harmony-watch", WearableVendor::HarmonyWatch),
        ("harmony-wearable", WearableVendor::HarmonyWatch),
        ("vela", WearableVendor::HyperOsVela),
        ("hyperos-vela", WearableVendor::HyperOsVela),
        ("garmin", WearableVendor::GarminConnectIq),
        ("zeppos", WearableVendor::AmazfitZeppOs),
        ("amazfit", WearableVendor::AmazfitZeppOs),
        ("generic", WearableVendor::GenericWearable),
        ("generic-wearable", WearableVendor::GenericWearable),
        ("VIVO", WearableVendor::VivoBlueOsWatch),
    ];
    for (raw, expected) in cases {
        assert_eq!(WearableVendor::from_str_id(raw), Some(expected));
    }
    assert_eq!(WearableVendor::from_str_id("unknown-watch"), None);
    for vendor in WearableVendor::all_vendors() {
        assert_eq!(WearableVendor::from_str_id(vendor.as_str()), Some(vendor));
        assert!(!vendor.runtime_ecosystem().is_empty());
    }
    assert!(
        WearableVendor::VivoBlueOsWatch
            .runtime_ecosystem()
            .contains("BlueOS")
    );
    let round_profile: WearableProfile = WearableProfile::vivo_watch_round();
    assert_eq!(round_profile.get_vendor(), WearableVendor::VivoBlueOsWatch);
    assert_eq!(round_profile.get_shape(), WearableShape::Round);
    assert_eq!(round_profile.get_logical_width(), 233);
    assert_eq!(round_profile.get_logical_height(), 233);
    assert!((round_profile.get_scale_factor() - 2.0).abs() < 0.001);
    assert!(round_profile.get_has_rotary_crown());
    assert!(round_profile.get_supports_aod());
    let mut round_host: WearablePlatform = WearablePlatform::vivo_blueos();
    assert_eq!(round_host.kind(), PlatformKind::Wearable);
    assert_eq!(round_host.host_vendor_name(), WEARABLE_VENDOR_VIVO_WATCH);
    let round_state: WindowState = round_host
        .create_window(&WindowConfig::default())
        .expect("vivo blueos round window");
    let round_wid: WindowId = round_state.get_id();
    assert_eq!(round_state.get_physical_width(), 466);
    assert_eq!(round_state.get_physical_height(), 466);
    assert_eq!(
        round_host.raw_window_handle(round_wid),
        RawWindowHandle::WearableSurface {
            native_handle: 0,
            vendor_tag: 6,
        }
    );
    let round_safe: SafeAreaInsets = round_state.get_safe_area();
    let expected_round_margin: f32 = 233.0 * (1.0 - FRAC_1_SQRT_2) * 0.5;
    assert!((round_safe.get_top() - expected_round_margin).abs() < 0.25);
    assert!((round_safe.get_left() - expected_round_margin).abs() < 0.25);
    let round_scale: f32 = round_profile.compact_scale();
    assert!((WEARABLE_MIN_COMPACT_SCALE..=WEARABLE_MAX_COMPACT_SCALE).contains(&round_scale));
    let crown_scroll: Vec<WindowEvent> = round_host.handle_crown_input(WearableCrownInput::new(
        1.5,
        3.0,
        WearableCrownMode::Scroll,
        true,
    ));
    assert!(
        crown_scroll
            .iter()
            .any(|window_event: &WindowEvent| matches!(
                window_event,
                WindowEvent::Scroll(id, point_val) if *id == round_wid && point_val.get_y() > 0.0
            ))
    );
    let crown_focus: Vec<WindowEvent> = round_host.handle_crown_input(WearableCrownInput::new(
        1.0,
        2.0,
        WearableCrownMode::FocusStep,
        true,
    ));
    assert!(crown_focus.iter().any(|host_event: &WindowEvent| matches!(
        host_event,
        WindowEvent::KeyDown(id, entry_index) if *id == round_wid && entry_index.get_code() == KeyCode::Tab
    )));
    assert_eq!(round_host.get_haptic_detent_count(), 2);
    let aod_evs: Vec<WindowEvent> = round_host.enter_ambient();
    assert!(round_host.is_frame_pump_paused());
    assert_eq!(
        round_host.get_ambient_mode(),
        WearableAmbientMode::AlwaysOnAmbient
    );
    assert!((round_host.display_refresh_rate_hz() - WEARABLE_AOD_REFRESH_HZ).abs() < 0.001);
    assert!(aod_evs.iter().any(|ui_event: &WindowEvent| matches!(
        ui_event,
        WindowEvent::System(SystemEvent::LowPowerModeChanged(true))
    )));
    let ambient_pulse: Option<WindowEvent> = round_host.pulse_ambient_tick();
    assert!(matches!(
        ambient_pulse,
        Some(WindowEvent::RedrawRequested(id)) if id == round_wid
    ));
    let palm_evs: Vec<WindowEvent> =
        round_host.handle_hardware_gesture(WearableHardwareGesture::PalmCover);
    assert!(round_host.is_frame_pump_paused());
    assert_eq!(
        round_host.get_ambient_mode(),
        WearableAmbientMode::ScreenOff
    );
    assert!(
        palm_evs
            .iter()
            .any(|dispatched_event: &WindowEvent| matches!(
                dispatched_event,
                WindowEvent::System(SystemEvent::Background)
            ))
    );
    let gt_profile: WearableProfile = WearableProfile::vivo_watch_gt();
    assert_eq!(gt_profile.get_vendor(), WearableVendor::VivoBlueOsWatch);
    assert_eq!(gt_profile.get_shape(), WearableShape::Squircle);
    assert_eq!(gt_profile.get_logical_width(), 195);
    assert_eq!(gt_profile.get_logical_height(), 225);
    let mut gt_host: WearablePlatform = WearablePlatform::from_profile(gt_profile);
    let gt_state: WindowState = gt_host
        .create_window(&WindowConfig::default())
        .expect("vivo blueos gt window");
    let gt_wid: WindowId = gt_state.get_id();
    assert_eq!(gt_state.get_physical_width(), 390);
    assert_eq!(gt_state.get_physical_height(), 450);
    assert_eq!(
        gt_host.raw_window_handle(gt_wid),
        RawWindowHandle::WearableSurface {
            native_handle: 0,
            vendor_tag: 6,
        }
    );
    let gt_safe: SafeAreaInsets = gt_state.get_safe_area();
    assert!(gt_safe.get_top() > 0.0);
    assert!(gt_safe.get_left() > 0.0);
    let gt_scale: f32 = gt_profile.compact_scale();
    assert!((WEARABLE_MIN_COMPACT_SCALE..=WEARABLE_MAX_COMPACT_SCALE).contains(&gt_scale));
}

#[test]
fn harmony_all_7_device_types_avoid_area_xcomponent_and_lifecycle() {
    let devices: [HarmonyDeviceType; 7] = HarmonyDeviceType::all_device_types();
    assert_eq!(devices.len(), 7);
    for device in devices {
        let mut host: HarmonyPlatform = HarmonyPlatform::for_device_type(device);
        assert_eq!(host.kind(), PlatformKind::HarmonyOs);
        assert_eq!(
            host.get_profile().get_device_type().form_factor(),
            device.form_factor()
        );
        let win_state: WindowState = host
            .create_window(&WindowConfig::default())
            .expect("create harmony window");
        let wid: WindowId = win_state.get_id();
        host.attach_xcomponent(0x1000, 0x2000, 1080, 2340);
        assert_eq!(
            host.raw_window_handle(wid),
            RawWindowHandle::HarmonyXComponent {
                native_window: 0x1000,
                xcomponent: 0x2000,
            }
        );
        let _: Vec<WindowEvent> = host.handle_lifecycle_hook(HarmonyLifecycleHook::OnBackground);
        assert!(host.is_frame_pump_paused());
        let _: Vec<WindowEvent> = host.handle_lifecycle_hook(HarmonyLifecycleHook::OnForeground);
        assert!(!host.is_frame_pump_paused());
    }
    let mut foldable: HarmonyPlatform =
        HarmonyPlatform::for_device_type(HarmonyDeviceType::Foldable);
    let win_state: WindowState = foldable
        .create_window(&WindowConfig::default())
        .expect("foldable win");
    let wid: WindowId = win_state.get_id();
    let cfg_evs: Vec<WindowEvent> =
        foldable.handle_lifecycle_hook(HarmonyLifecycleHook::OnConfigurationUpdate {
            theme: ThemeMode::Dark,
            locale: "zh-CN".to_string(),
            density: 3.0,
            fold_state: Some(HarmonyFoldState::Folded),
        });
    assert_eq!(foldable.get_fold_state(), HarmonyFoldState::Folded);
    assert!(cfg_evs.iter().any(|window_event: &WindowEvent| matches!(
        window_event,
        WindowEvent::System(SystemEvent::ThemeChanged(ThemeMode::Dark))
    )));
    assert!(cfg_evs.iter().any(|host_event: &WindowEvent| matches!(
        host_event,
        WindowEvent::System(SystemEvent::LocaleChanged(loc)) if loc == "zh-CN"
    )));
    assert!(cfg_evs.iter().any(|ui_event: &WindowEvent| matches!(
        ui_event,
        WindowEvent::Resized(id, 390, 844, _) if *id == wid
    )));
    let raw_avoid: HarmonyAvoidArea = HarmonyAvoidArea::new(132, 0, 84, 0, 0);
    let resolved: SafeAreaInsets =
        resolve_harmony_avoid_area(HarmonyDeviceType::Phone, raw_avoid, 3.0, 390, 844, false);
    assert!((resolved.get_top() - 44.0).abs() < 0.01);
    assert!((resolved.get_bottom() - 28.0).abs() < 0.01);
    let immersive: SafeAreaInsets =
        resolve_harmony_avoid_area(HarmonyDeviceType::Phone, raw_avoid, 3.0, 390, 844, true);
    assert_eq!(immersive, SafeAreaInsets::default());
    assert_eq!(harmony_keycode_to_euv(HARMONY_KEYCODE_BACK), KeyCode::Back);
    assert_eq!(
        harmony_memory_level_to_pressure(HARMONY_MEMORY_CRITICAL),
        MemoryPressure::Critical
    );
    let destroy_evs: Vec<WindowEvent> =
        foldable.handle_lifecycle_hook(HarmonyLifecycleHook::OnWindowStageDestroy);
    assert!(foldable.is_frame_pump_paused());
    assert!(
        destroy_evs
            .iter()
            .any(|dispatched_event: &WindowEvent| matches!(
                dispatched_event,
                WindowEvent::System(SystemEvent::Disappear)
            ))
    );
    foldable
        .storage_set("session", "active")
        .expect("harmony storage set");
    assert_eq!(foldable.storage_get("session"), Some("active".to_string()));
    foldable.navigate_to("/settings").expect("harmony nav push");
    assert_eq!(foldable.current_route(), "/settings");
    foldable.navigate_back(1).expect("harmony nav back");
    assert_eq!(foldable.current_route(), "/");
}

#[test]
fn miniapp_all_vendors_capsule_safe_area_commands_and_lifecycle() {
    let vendors: [MiniAppVendor; 13] = MiniAppVendor::all_vendors();
    assert_eq!(vendors.len(), 13);
    for vendor in vendors {
        let mut host: MiniAppPlatform = MiniAppPlatform::for_vendor(vendor);
        assert_eq!(host.kind(), PlatformKind::MiniApp);
        assert_eq!(host.host_vendor_name(), vendor.as_str());
        assert!(!vendor.global_namespace().is_empty());
        assert!(!vendor.template_extension().is_empty());
        let win_state: WindowState = host
            .create_window(&WindowConfig::default())
            .expect("miniapp win");
        let wid: WindowId = win_state.get_id();
        let state: WindowState = host.window_state(wid).expect("miniapp state");
        let capsule_bottom: f32 = host.get_system_info().get_capsule().get_bottom();
        assert!(state.get_safe_area().get_top() >= capsule_bottom + MINIAPP_CAPSULE_BOTTOM_GAP_DP);
        let _: Vec<WindowEvent> = host.handle_lifecycle_hook(MiniAppLifecycleHook::OnShow {
            query_uri: Some("euv://home?tab=1".to_string()),
        });
        assert!(!host.is_frame_pump_paused());
        let hide_evs: Vec<WindowEvent> = host.handle_lifecycle_hook(MiniAppLifecycleHook::OnHide);
        assert!(host.is_frame_pump_paused());
        assert!(hide_evs.iter().any(|window_event: &WindowEvent| matches!(
            window_event,
            WindowEvent::System(SystemEvent::Background)
        )));
        let unload_evs: Vec<WindowEvent> =
            host.handle_lifecycle_hook(MiniAppLifecycleHook::OnUnload);
        assert!(unload_evs.iter().any(|host_event: &WindowEvent| matches!(
            host_event,
            WindowEvent::System(SystemEvent::Terminate)
        )));
    }
    let mut wx: MiniAppPlatform = MiniAppPlatform::for_vendor(MiniAppVendor::WeChat);
    let win_state: WindowState = wx.create_window(&WindowConfig::default()).expect("wx win");
    let wid: WindowId = win_state.get_id();
    wx.storage_set("token", "abc").expect("wx storage");
    assert_eq!(wx.storage_get("token"), Some("abc".to_string()));
    wx.navigate_to("/pages/detail").expect("wx nav");
    assert_eq!(wx.current_route(), "/pages/detail");
    wx.navigate_back(1).expect("wx back");
    wx.apply_command(WindowCommand::SetTitle(wid, "Euv Mini".to_string()))
        .expect("wx title");
    wx.write_clipboard("copied").expect("wx clip");
    let cmds: Vec<MiniAppHostCommand> = wx.drain_host_commands();
    assert!(cmds.iter().any(|char_item: &MiniAppHostCommand| matches!(
        char_item,
        MiniAppHostCommand::SetStorageSync { key, value } if key == "token" && value == "abc"
    )));
    assert!(cmds.iter().any(|color_item: &MiniAppHostCommand| matches!(
        color_item,
        MiniAppHostCommand::NavigateTo(url) if url == "/pages/detail"
    )));
    assert!(cmds.iter().any(|cell_item: &MiniAppHostCommand| matches!(
        cell_item,
        MiniAppHostCommand::SetNavigationBarTitle(blend_factor) if blend_factor == "Euv Mini"
    )));
    assert!(
        cmds.iter()
            .any(|component_val: &MiniAppHostCommand| matches!(
                component_val,
                MiniAppHostCommand::SetClipboardData(time_step) if time_step == "copied"
            ))
    );
}

#[test]
fn quickapp_alliance_and_huawei_design_scale_features_and_lifecycle() {
    let features: [QuickAppFeatureModule; 9] = QuickAppFeatureModule::core_features();
    assert_eq!(features.len(), 9);
    for feat in features {
        assert!(feat.manifest_name().starts_with("system."));
    }
    for vendor in QuickAppVendor::all_vendors() {
        let mut host: QuickAppPlatform = QuickAppPlatform::for_vendor(vendor);
        assert_eq!(host.kind(), PlatformKind::QuickApp);
        assert_eq!(host.host_vendor_name(), vendor.as_str());
        let win_state: WindowState = host
            .create_window(&WindowConfig::default())
            .expect("qa win");
        let wid: WindowId = win_state.get_id();
        let metrics: QuickAppDeviceMetrics = host.get_device_metrics();
        let half_dp: f32 = quickapp_design_px_to_dp(375.0, &metrics);
        let expected_half: f32 = (metrics.logical_width() as f32) * 0.5;
        assert!((half_dp - expected_half).abs() < 0.5);
        let safe: SafeAreaInsets = resolve_quickapp_safe_area(&metrics);
        assert!(safe.get_top() > 0.0);
        host.handle_design_touch(0, &[(1, 375.0, 500.0)]);
        host.handle_ime_commit("quick".to_string());
        let polled: Vec<WindowEvent> = host.poll_events();
        assert!(polled.iter().any(|window_event: &WindowEvent| matches!(
            window_event,
            WindowEvent::PointerDown(id, _) if *id == wid
        )));
        assert!(polled.iter().any(|host_event: &WindowEvent| matches!(
            host_event,
            WindowEvent::TextInput(_, source_val) if source_val == "quick"
        )));
        let _: Vec<WindowEvent> = host.handle_lifecycle_hook(QuickAppLifecycleHook::OnHide);
        assert!(host.is_frame_pump_paused());
        let _: Vec<WindowEvent> = host.handle_lifecycle_hook(QuickAppLifecycleHook::OnShow);
        assert!(!host.is_frame_pump_paused());
        host.storage_set("k", "v").expect("qa set");
        assert_eq!(host.storage_get("k"), Some("v".to_string()));
        host.navigate_to("/Detail").expect("qa push");
        assert_eq!(host.current_route(), "/Detail");
        let cmds: Vec<QuickAppHostCommand> = host.drain_host_commands();
        assert!(cmds.iter().any(|char_item: &QuickAppHostCommand| matches!(
            char_item,
            QuickAppHostCommand::RouterPush(tex_u) if tex_u == "/Detail"
        )));
        assert!(cmds.iter().any(|color_item: &QuickAppHostCommand| matches!(
            color_item,
            QuickAppHostCommand::StorageSet { key, value } if key == "k" && value == "v"
        )));
    }
}

#[test]
fn harmony_pc_miniapp_13_quickapp_wearable_and_ios_metal_archive_guard() {
    assert!(!metal_binary_archive_allowed("Apple M3", true));
    assert!(!metal_binary_archive_allowed("Apple Simulator GPU", false));
    assert!(!metal_binary_archive_allowed("Apple Virtual GPU", false));
    assert!(metal_binary_archive_allowed("Apple M3 Pro", false));
    assert!(metal_binary_archive_allowed("Apple A18 Pro", false));
    assert_eq!(
        HarmonyDeviceType::from_str_id("pc"),
        Some(HarmonyDeviceType::Pc2In1)
    );
    assert_eq!(
        HarmonyDeviceType::from_str_id("harmony-pc"),
        Some(HarmonyDeviceType::Pc2In1)
    );
    assert_eq!(
        HarmonyDeviceType::from_str_id("2in1"),
        Some(HarmonyDeviceType::Pc2In1)
    );
    assert_eq!(
        WearableVendor::from_str_id("apple-watch"),
        Some(WearableVendor::WatchOs)
    );
    assert_eq!(
        WearableVendor::from_str_id("galaxy-watch"),
        Some(WearableVendor::WearOs)
    );
    assert_eq!(
        WearableVendor::from_str_id("mi-watch"),
        Some(WearableVendor::HyperOsVela)
    );
    assert!(MiniAppVendor::Alipay.uses_alipay_event_syntax());
    assert!(MiniAppVendor::DingTalk.uses_alipay_event_syntax());
    assert!(MiniAppVendor::Taobao.uses_alipay_event_syntax());
    assert!(!MiniAppVendor::WeChat.uses_alipay_event_syntax());
    assert_eq!(
        MiniAppVendor::from_str_id("lark"),
        Some(MiniAppVendor::Feishu)
    );
    assert_eq!(
        MiniAppVendor::from_str_id("xiaohongshu"),
        Some(MiniAppVendor::Xiaohongshu)
    );
    assert_eq!(
        MiniAppVendor::from_str_id("jingdong"),
        Some(MiniAppVendor::Jd)
    );
    for vendor in MiniAppVendor::all_vendors() {
        assert_eq!(MiniAppVendor::from_str_id(vendor.as_str()), Some(vendor));
        assert!(!vendor.style_extension().is_empty());
        assert!(!vendor.config_file_name().is_empty());
        assert!(!vendor.wasm_global_name().is_empty());
    }
    let mut wx: MiniAppPlatform = MiniAppPlatform::for_vendor(MiniAppVendor::WeChat);
    let _: WindowState = wx.create_window(&WindowConfig::default()).expect("wx win");
    wx.show_toast("saved");
    wx.open_url("https://euv-dev.github.io/euv/");
    wx.handle_device_motion(DeviceMotionSample::default());
    let motion_evs: Vec<WindowEvent> = wx.poll_events();
    assert!(motion_evs.iter().any(|window_event: &WindowEvent| matches!(
        window_event,
        WindowEvent::System(SystemEvent::DeviceMotion(_))
    )));
    let wx_cmds: Vec<MiniAppHostCommand> = wx.drain_host_commands();
    assert!(
        wx_cmds
            .iter()
            .any(|char_item: &MiniAppHostCommand| matches!(
                char_item,
                MiniAppHostCommand::ShowToast(matrix_elems) if matrix_elems == "saved"
            ))
    );
    assert!(
        wx_cmds
            .iter()
            .any(|color_item: &MiniAppHostCommand| matches!(
                color_item,
                MiniAppHostCommand::OpenUrl(tex_u) if tex_u == "https://euv-dev.github.io/euv/"
            ))
    );
    assert_eq!(
        QuickAppVendor::from_str_id("xiaomi"),
        Some(QuickAppVendor::Alliance)
    );
    assert_eq!(
        QuickAppVendor::from_str_id("huawei"),
        Some(QuickAppVendor::Huawei)
    );
    let mut qa: QuickAppPlatform = QuickAppPlatform::for_vendor(QuickAppVendor::Huawei);
    let qa_state: WindowState = qa.create_window(&WindowConfig::default()).expect("qa win");
    let qa_wid: WindowId = qa_state.get_id();
    qa.handle_device_motion(DeviceMotionSample::default());
    qa.handle_resize(1200, 2600, 3.0);
    let _: Vec<WindowEvent> =
        qa.handle_lifecycle_hook(QuickAppLifecycleHook::OnNetworkChanged(NetworkStatus::Wifi));
    qa.apply_command(WindowCommand::SetIme(
        qa_wid,
        true,
        Rect::new(0.0, 0.0, 100.0, 32.0),
    ))
    .expect("qa ime");
    let qa_cmds: Vec<QuickAppHostCommand> = qa.drain_host_commands();
    assert!(
        qa_cmds
            .iter()
            .any(|cell_item: &QuickAppHostCommand| matches!(
                cell_item,
                QuickAppHostCommand::ShowKeyboard { enabled: true, .. }
            ))
    );
    let mut pc: HarmonyPlatform = HarmonyPlatform::for_device_type(HarmonyDeviceType::Pc2In1);
    assert!(pc.is_pc_desktop());
    let caps: PlatformCapabilities = pc.capabilities();
    assert!(caps.get_multi_window());
    assert!(caps.get_hover_pointer());
    assert!(caps.get_hardware_keyboard());
    let win_state: WindowState = pc
        .create_window(&WindowConfig::default())
        .expect("harmony pc win");
    let wid: WindowId = win_state.get_id();
    let hover_evs: Vec<WindowEvent> = pc.handle_mouse_event(HARMONY_MOUSE_MOVE, 0, 640.0, 360.0);
    assert!(hover_evs.iter().any(|host_event: &WindowEvent| matches!(
        host_event,
        WindowEvent::PointerMove(id, _) if *id == wid
    )));
    let press_evs: Vec<WindowEvent> = pc.handle_mouse_event(
        HARMONY_MOUSE_PRESS,
        HARMONY_MOUSE_BUTTON_RIGHT,
        640.0,
        360.0,
    );
    assert!(press_evs.iter().any(|ui_event: &WindowEvent| matches!(
        ui_event,
        WindowEvent::PointerDown(id, point_val) if *id == wid && point_val.get_button() == PointerButton::Secondary
    )));
    let scroll_ev: WindowEvent = pc.handle_scroll_event(0.0, 120.0);
    assert!(matches!(
        scroll_ev,
        WindowEvent::Scroll(id, delta_val) if id == wid && delta_val.get_y() > 0.0
    ));
    assert_eq!(
        harmony_keycode_to_euv(HARMONY_KEYCODE_A),
        KeyCode::Character('a')
    );
    assert_eq!(
        HarmonyPlatform::cursor_to_pointer_style(CursorIcon::Pointer),
        HARMONY_POINTER_STYLE_HAND_POINTING
    );
    pc.apply_command(WindowCommand::SetTitle(wid, "Euv Harmony PC".to_string()))
        .expect("pc title");
    pc.apply_command(WindowCommand::SetCursor(wid, CursorIcon::Pointer))
        .expect("pc cursor");
    pc.apply_command(WindowCommand::SetFullscreen(
        wid,
        FullscreenMode::Borderless,
    ))
    .expect("pc fullscreen");
    let pc_cmds: Vec<HarmonyHostCommand> = pc.drain_host_commands();
    assert!(
        pc_cmds
            .iter()
            .any(|component_val: &HarmonyHostCommand| matches!(
                component_val,
                HarmonyHostCommand::SetWindowTitle(blend_factor) if blend_factor == "Euv Harmony PC"
            ))
    );
    assert!(
        pc_cmds
            .iter()
            .any(|char_item_primary: &HarmonyHostCommand| matches!(
                char_item_primary,
                HarmonyHostCommand::SetCursor(CursorIcon::Pointer)
            ))
    );
    assert!(
        pc_cmds
            .iter()
            .any(|char_item_secondary: &HarmonyHostCommand| matches!(
                char_item_secondary,
                HarmonyHostCommand::SetWindowMode(HarmonyWindowMode::Fullscreen)
            ))
    );
    let min_evs: Vec<WindowEvent> = pc.handle_lifecycle_hook(
        HarmonyLifecycleHook::OnWindowModeChanged(HarmonyWindowMode::Minimized),
    );
    assert!(pc.is_frame_pump_paused());
    assert!(
        min_evs
            .iter()
            .any(|dispatched_event: &WindowEvent| matches!(
                dispatched_event,
                WindowEvent::System(SystemEvent::Inactive)
            ))
    );
    let _: Vec<WindowEvent> = pc.handle_lifecycle_hook(HarmonyLifecycleHook::OnWindowModeChanged(
        HarmonyWindowMode::Floating,
    ));
    assert_eq!(pc.get_window_mode(), HarmonyWindowMode::Floating);
    assert!(!pc.is_frame_pump_paused());
}

fn notif_click_route_test_lock() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(|poisoned: PoisonError<MutexGuard<'static, ()>>| poisoned.into_inner())
}

#[test]
fn desktop_notification_click_route_queue_sanitizes_caps_and_drains() {
    let _guard: MutexGuard<'static, ()> = notif_click_route_test_lock();
    let _: Vec<String> = drain_pending_notification_click_routes();
    assert!(drain_pending_notification_click_routes().is_empty());
    assert!(!enqueue_notification_click_route(""));
    assert!(!enqueue_notification_click_route("   \r\n\t  "));
    assert!(enqueue_notification_click_route(
        "  euv://settings?tab=updates\r\n|extra  "
    ));
    let sanitized: Vec<String> = drain_pending_notification_click_routes();
    assert_eq!(
        sanitized,
        vec!["euv://settings?tab=updates   extra".to_string()]
    );
    assert!(drain_pending_notification_click_routes().is_empty());
    let total: usize = NOTIFICATION_CLICK_ROUTE_QUEUE_CAP + 5;
    for idx in 0..total {
        assert!(enqueue_notification_click_route(&format!(
            "euv://item/{idx}"
        )));
    }
    let drained: Vec<String> = drain_pending_notification_click_routes();
    assert_eq!(drained.len(), NOTIFICATION_CLICK_ROUTE_QUEUE_CAP);
    assert_eq!(drained.first().map(String::as_str), Some("euv://item/5"));
    assert_eq!(
        drained.last().map(String::as_str),
        Some(format!("euv://item/{}", total - 1).as_str())
    );
    assert!(drain_pending_notification_click_routes().is_empty());
}

#[test]
fn headless_app_step_frame_dispatches_notification_click_routes() {
    let _guard: MutexGuard<'static, ()> = notif_click_route_test_lock();
    let _: Vec<String> = drain_pending_notification_click_routes();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(240, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let received_links: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let links_clone: Rc<RefCell<Vec<String>>> = Rc::clone(&received_links);
    let _: NodeId = app.mount(move || {
        let links_inner: Rc<RefCell<Vec<String>>> = Rc::clone(&links_clone);
        let _: SystemEventSubscription = SystemEventSubscription::on_deep_link(move |uri: &str| {
            links_inner.borrow_mut().push(uri.to_string());
        });
        let mut ctx: Context = current_context();
        ctx.view(Style::default())
    });
    assert!(enqueue_notification_click_route(
        "euv://settings?tab=updates"
    ));
    assert!(enqueue_notification_click_route("/settings"));
    let _: FrameStats = app.step_frame().expect("step frame");
    let expected: DeepLinkEvent = DeepLinkEvent::parse("euv://settings?tab=updates").unwrap();
    assert_eq!(app.deep_link(), Some(expected));
    let observed: Vec<String> = received_links.borrow().clone();
    assert!(
        observed
            .iter()
            .any(|uri: &String| uri == "euv://settings?tab=updates")
    );
    assert!(observed.iter().any(|uri: &String| uri == "/settings"));
}

#[test]
fn linux_gdbus_notification_args_and_signal_parsers_roundtrip() {
    let args_click: Vec<String> = build_gdbus_notify_args(
        "Euv App",
        0,
        "Download '1'\nDone",
        "Tap to open",
        Some(42),
        true,
        "dl-1",
    );
    assert_eq!(args_click.first().map(String::as_str), Some("call"));
    assert!(args_click.iter().any(|a: &String| a == "--session"));
    assert!(
        args_click
            .iter()
            .any(|a: &String| a == "org.freedesktop.Notifications.Notify")
    );
    assert!(
        args_click
            .iter()
            .any(|a: &String| a == "['default', 'Open']")
    );
    assert!(args_click.iter().any(|a: &String| {
        a.contains("'x-canonical-private-synchronous': <'dl-1'>")
            && a.contains("'value': <int32 42>")
    }));
    assert!(
        args_click
            .iter()
            .any(|a: &String| a.contains("\\'1\\'") && !a.contains('\n'))
    );
    let args_plain: Vec<String> =
        build_gdbus_notify_args("Euv", 9, "Done", "Body", None, false, "");
    assert!(args_plain.iter().any(|a: &String| a == "9"));
    assert!(args_plain.iter().any(|a: &String| a == "[]"));
    assert!(args_plain.iter().any(|a: &String| a == "{}"));
    assert_eq!(parse_gdbus_notify_id("(uint32 42,)"), Some(42));
    assert_eq!(parse_gdbus_notify_id("(7,)"), Some(7));
    assert_eq!(parse_gdbus_notify_id("(uint32 0,)"), None);
    assert_eq!(parse_gdbus_notify_id("invalid"), None);
    assert_eq!(
        parse_gdbus_action_invoked(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.ActionInvoked (uint32 42, 'default')"
        ),
        Some((42, "default".to_string()))
    );
    assert_eq!(
        parse_gdbus_action_invoked(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.ActionInvoked (9, \"open\")"
        ),
        Some((9, "open".to_string()))
    );
    assert_eq!(
        parse_gdbus_action_invoked(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.ActionInvoked (uint32 0, 'default')"
        ),
        None
    );
    assert_eq!(
        parse_gdbus_action_invoked(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.ActionInvoked (uint32 5, '')"
        ),
        None
    );
    assert_eq!(
        parse_gdbus_action_invoked(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.OtherSignal (uint32 5, 'default')"
        ),
        None
    );
    assert_eq!(
        parse_gdbus_notification_closed(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.NotificationClosed (uint32 42, uint32 2)"
        ),
        Some((42, 2))
    );
    assert_eq!(
        parse_gdbus_notification_closed(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.NotificationClosed (7, 1)"
        ),
        Some((7, 1))
    );
    assert_eq!(
        parse_gdbus_notification_closed(
            "/org/freedesktop/Notifications: org.freedesktop.Notifications.NotificationClosed (uint32 0, uint32 1)"
        ),
        None
    );
    assert_eq!(parse_gdbus_notification_closed("unrelated line"), None);
}

#[cfg(target_os = "macos")]
#[test]
fn macos_un_notification_guards_unbundled_test_process() {
    assert!(!macos_has_app_bundle_id());
    assert!(!macos_dispatch_un_notification(
        "notif-test-1",
        "Euv",
        "Body",
        "euv://home"
    ));
}

#[test]
fn notification_click_route_queue_enforces_empty_guard_fifo_and_capacity() {
    let _: Vec<String> = drain_pending_notification_click_routes();
    assert!(drain_pending_notification_click_routes().is_empty());
    assert!(!enqueue_notification_click_route(""));
    assert!(!enqueue_notification_click_route("   \r\n  "));
    let total: usize = NOTIFICATION_CLICK_ROUTE_QUEUE_CAP + 4;
    for idx in 0..total {
        assert!(enqueue_notification_click_route(&format!(
            "euv://route/{idx}"
        )));
    }
    let drained: Vec<String> = drain_pending_notification_click_routes();
    assert_eq!(drained.len(), NOTIFICATION_CLICK_ROUTE_QUEUE_CAP);
    assert_eq!(drained[0], "euv://route/4");
    assert_eq!(
        drained[NOTIFICATION_CLICK_ROUTE_QUEUE_CAP - 1],
        format!("euv://route/{}", total - 1)
    );
    assert!(drain_pending_notification_click_routes().is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_un_notification_delegate_and_completion_blocks_work() {
    static WILL_PRESENT_OPTS: AtomicUsize = AtomicUsize::new(0);
    static DID_RECEIVE_HITS: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn record_will_present(_block: *mut c_void, opts: usize) {
        WILL_PRESENT_OPTS.store(opts, Ordering::SeqCst);
    }
    unsafe extern "C" fn record_did_receive(_block: *mut c_void) {
        let _: usize = DID_RECEIVE_HITS.fetch_add(1, Ordering::SeqCst);
    }
    assert!(!macos_ensure_un_delegate(null_mut()));
    WILL_PRESENT_OPTS.store(0, Ordering::SeqCst);
    DID_RECEIVE_HITS.store(0, Ordering::SeqCst);
    let mut present_block: MacOsObjCBlockLiteral = MacOsObjCBlockLiteral {
        _isa: null_mut(),
        _flags: 0,
        _reserved: 0,
        invoke: record_will_present as *const c_void,
        _descriptor: null(),
    };
    let mut receive_block: MacOsObjCBlockLiteral = MacOsObjCBlockLiteral {
        _isa: null_mut(),
        _flags: 0,
        _reserved: 0,
        invoke: record_did_receive as *const c_void,
        _descriptor: null(),
    };
    unsafe {
        macos_un_will_present(
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            (&mut present_block as *mut MacOsObjCBlockLiteral).cast::<c_void>(),
        );
        macos_un_did_receive_response(
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            (&mut receive_block as *mut MacOsObjCBlockLiteral).cast::<c_void>(),
        );
    }
    assert_eq!(
        WILL_PRESENT_OPTS.load(Ordering::SeqCst),
        MACOS_UN_PRESENT_OPTIONS
    );
    assert_eq!(DID_RECEIVE_HITS.load(Ordering::SeqCst), 1);
}

#[test]
fn web_runtime_and_platform_audio_bridge_capture_errors_are_honest() {
    let mut queue: WebDeferredEventQueue = WebDeferredEventQueue::default();
    assert!(queue.is_empty());
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.dropped_overflow_count(), 0);
    for idx in 0..(WEB_DEFERRED_EVENT_CAP + 4) {
        queue.push(WebDeferredEvent::TextInput(format!("ev-{idx}")));
    }
    assert!(!queue.is_empty());
    assert_eq!(queue.len(), WEB_DEFERRED_EVENT_CAP);
    assert_eq!(queue.dropped_overflow_count(), 4);
    let mut drained: Vec<WebDeferredEvent> = Vec::new();
    let drained_count: usize = queue.drain_into(&mut drained);
    assert_eq!(drained_count, WEB_DEFERRED_EVENT_CAP);
    assert!(queue.is_empty());
    let mut tracker: WebFrameErrorTracker = WebFrameErrorTracker::default();
    assert!(!tracker.is_paused_at_cap());
    assert!(!tracker.is_backoff_active(100.0));
    assert!(!tracker.try_recover_on_wakeup(100.0));
    let c1: u32 = tracker.record_error(1000.0);
    assert_eq!(c1, 1);
    assert!(WebFrameErrorTracker::should_log_error(c1));
    assert!(tracker.is_backoff_active(1010.0));
    assert!(!tracker.is_backoff_active(5000.0));
    let mut last_count: u32 = c1;
    while last_count < WEB_FRAME_ERROR_BACKOFF_CAP {
        last_count = tracker.record_error(2000.0);
    }
    assert!(tracker.is_paused_at_cap());
    assert!(tracker.is_backoff_active(999_999.0));
    assert!(WebFrameErrorTracker::should_log_error(
        WEB_FRAME_ERROR_BACKOFF_CAP
    ));
    assert!(!WebFrameErrorTracker::should_log_error(
        WEB_FRAME_ERROR_LOG_LIMIT + 1
    ));
    assert!(!tracker.try_recover_on_wakeup(2000.0));
    assert!(tracker.try_recover_on_wakeup(2000.0 + WEB_FRAME_ERROR_BACKOFF_MAX_MS + 10.0));
    assert!(!tracker.is_paused_at_cap());
    assert!(!tracker.is_backoff_active(3000.0));
    let speech_errs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let speech_errs_c: Rc<RefCell<Vec<String>>> = Rc::clone(&speech_errs);
    let started_bridge: bool = WebSpeechBridge::web_speech_start_continuous_stt_with_error(
        "en-US",
        Rc::new(|_: String, _: bool| {}),
        Rc::new(move |err: String| {
            speech_errs_c.borrow_mut().push(err);
        }),
    );
    assert!(!started_bridge);
    WebSpeechBridge::web_speech_stop();
    assert_eq!(speech_errs.borrow().len(), 1);
    assert!(!AudioCaptureError::NotStarted.to_string().is_empty());
    assert!(!AudioCaptureError::Disconnected.to_string().is_empty());
    assert!(
        AudioCaptureError::DeviceError("mic unplugged".to_string())
            .to_string()
            .contains("mic unplugged")
    );
    PlatformAudioBridge::clear_hooks();
    assert!(!PlatformAudioBridge::audio_capture_start(
        AudioInputConfig::default()
    ));
    assert_eq!(
        PlatformAudioBridge::audio_capture_read_pcm(320),
        Err(AudioCaptureError::NotStarted)
    );
    PlatformAudioBridge::audio_capture_enable_fallback_loopback(true);
    assert!(PlatformAudioBridge::audio_capture_start(
        AudioInputConfig::default()
    ));
    assert_eq!(PlatformAudioBridge::audio_capture_read_pcm(320), Ok(None));
    PlatformAudioBridge::audio_capture_push_fallback_frame(AudioCaptureFrame::new(
        16_000,
        1,
        vec![100, -100, 200],
        0,
    ));
    let frame_opt: Option<AudioCaptureFrame> =
        PlatformAudioBridge::audio_capture_read_pcm(320).expect("fallback frame ok");
    assert_eq!(
        frame_opt
            .as_ref()
            .map(|f: &AudioCaptureFrame| f.get_samples_i16().len()),
        Some(3)
    );
    PlatformAudioBridge::audio_capture_report_error(AudioCaptureError::Disconnected);
    assert_eq!(
        PlatformAudioBridge::audio_capture_read_pcm(320),
        Err(AudioCaptureError::Disconnected)
    );
    PlatformAudioBridge::audio_capture_report_error(AudioCaptureError::DeviceError(
        "overrun".to_string(),
    ));
    assert_eq!(
        PlatformAudioBridge::audio_capture_read_pcm(320),
        Err(AudioCaptureError::DeviceError("overrun".to_string()))
    );
    PlatformAudioBridge::clear_hooks();
}
