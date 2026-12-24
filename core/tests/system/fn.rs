use super::*;

#[test]
fn accessibility_tree_compiles_scene_and_maps_roles_across_all_seven_platforms() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut btn_id: NodeId = NodeId::default();
    let mut hidden_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(240.0)),
        );
        btn_id = ctx.view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(40.0)),
        );
        let mut btn_a11y: A11yProps = A11yProps::new(A11yRole::Button, "Save File".to_string());
        btn_a11y.set_hint("Saves active workspace".to_string());
        ctx.set_a11y(btn_id, btn_a11y);
        hidden_id = ctx.text("Decorative".to_string(), Style::default());
        let mut hidden_a11y: A11yProps = A11yProps::new(A11yRole::Text, "Decorative".to_string());
        hidden_a11y.set_hidden(true);
        ctx.set_a11y(hidden_id, hidden_a11y);
        ctx.append(root, btn_id);
        ctx.append(root, hidden_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let tree: A11yTree = app.a11y_tree();
    let btn_node: &A11yNode = tree.find(btn_id).unwrap();
    assert_eq!(btn_node.get_props().get_role(), A11yRole::Button);
    assert_eq!(btn_node.get_props().get_label(), "Save File");
    assert_eq!(btn_node.get_props().get_hint(), "Saves active workspace");
    assert!(tree.find(hidden_id).is_none());
    for target in PlatformKind::all_targets().into_iter() {
        let native_role: &str = A11yRole::Button.native_role_name(target);
        assert!(!native_role.is_empty());
        let summary: String = tree.format_summary(target);
        assert!(summary.contains("Save File"));
    }
    app.get_mut_services()
        .announce_a11y("Saved successfully".to_string(), A11yLiveRegion::Polite);
    assert_eq!(app.get_services().get_announcements().len(), 1);
}

#[test]
fn protocol_registration_and_deep_link_dispatch_work_across_all_seven_platforms() {
    reset_reactive_runtime();
    let mut bad_reg: ProtocolRegistration = ProtocolRegistration::new(
        "javascript".to_string(),
        "Unsafe".to_string(),
        "dev.euv.bad".to_string(),
    );
    assert!(!bad_reg.is_valid_scheme());
    bad_reg.set_scheme("euv".to_string());
    bad_reg.set_universal_domains(vec!["app.euv.dev".to_string()]);
    assert!(bad_reg.is_valid_scheme());
    for target in PlatformKind::all_targets().into_iter() {
        let mut registry: ProtocolRegistry = ProtocolRegistry::new();
        let manifest: ProtocolManifestEntry = registry.register(bad_reg.clone(), target).unwrap();
        assert!(registry.is_registered("euv"));
        assert!(!manifest.get_mechanism().is_empty());
        assert!(manifest.get_descriptor().contains("euv"));
    }
    let parsed: DeepLinkEvent =
        DeepLinkEvent::parse("euv://studio/editor?tab=gpu&fps=120").unwrap();
    assert_eq!(parsed.get_scheme(), "euv");
    assert_eq!(parsed.get_host(), "studio");
    assert_eq!(parsed.get_path(), "/editor");
    assert_eq!(
        parsed.get_query().get("tab").map(String::as_str),
        Some("gpu")
    );
    assert_eq!(
        parsed.get_query().get("fps").map(String::as_str),
        Some("120")
    );
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    app.dispatch_window_event(WindowEvent::DeepLink(parsed.clone()));
    assert_eq!(app.get_deep_link().get_untracked(), Some(parsed));
}

#[test]
fn dynamic_island_permissions_haptics_biometrics_and_tray_adapt_per_platform() {
    let mut ios_hub: PlatformServiceHub = PlatformServiceHub::new(PlatformKind::Ios);
    let mut content: LiveActivityContent =
        LiveActivityContent::new("Render Export".to_string(), "Metal encoding...".to_string());
    content
        .set_compact_leading("euv".to_string())
        .set_compact_trailing("42%".to_string())
        .set_minimal_badge("42".to_string())
        .set_progress_percent(Some(42));
    let handle: LiveActivityHandle =
        ios_hub.start_live_activity("export-1".to_string(), content.clone());
    assert_eq!(handle.get_presentation(), IslandPresentationMode::Compact);
    assert!(handle.get_active());
    content.set_progress_percent(Some(100));
    assert!(ios_hub.update_live_activity("export-1", content));
    assert!(ios_hub.end_live_activity("export-1"));
    assert!(ios_hub.trigger_haptic(HapticStyle::Success));
    assert_eq!(ios_hub.biometric_kind(), BiometricKind::FaceId);
    assert!(
        ios_hub
            .configure_tray(SystemTrayConfig::new("euv".to_string()))
            .is_err()
    );
    let mut mac_hub: PlatformServiceHub = PlatformServiceHub::new(PlatformKind::MacOs);
    let mac_handle: LiveActivityHandle = mac_hub.start_live_activity(
        "sync-1".to_string(),
        LiveActivityContent::new("Sync".to_string(), "Done".to_string()),
    );
    assert_eq!(
        mac_handle.get_presentation(),
        IslandPresentationMode::FallbackStatusBar
    );
    assert_eq!(mac_hub.biometric_kind(), BiometricKind::TouchId);
    assert!(
        mac_hub
            .configure_tray(SystemTrayConfig::new("euv menu".to_string()))
            .is_ok()
    );
    assert!(mac_hub.tray_config().is_some());
    let mut android_hub: PlatformServiceHub = PlatformServiceHub::new(PlatformKind::Android);
    let android_handle: LiveActivityHandle = android_hub.start_live_activity(
        "upload-1".to_string(),
        LiveActivityContent::new("Upload".to_string(), "Active".to_string()),
    );
    assert_eq!(
        android_handle.get_presentation(),
        IslandPresentationMode::FallbackNotification
    );
    assert_eq!(android_hub.biometric_kind(), BiometricKind::Fingerprint);
    for target in PlatformKind::all_targets().into_iter() {
        let mut perms: PermissionManager = PermissionManager::new();
        let cam: PermissionDescriptor = perms.request(
            SystemPermission::Camera,
            "Capture native video frames".to_string(),
            target,
        );
        assert_eq!(cam.get_status(), PermissionStatus::NotDetermined);
        assert!(!cam.get_native_key().is_empty());
        assert_eq!(
            perms.check(SystemPermission::Camera, target),
            PermissionStatus::NotDetermined
        );
        perms.set_status(SystemPermission::Camera, PermissionStatus::Granted);
        assert_eq!(
            perms.check(SystemPermission::Camera, target),
            PermissionStatus::Granted
        );
        let recheck: PermissionDescriptor = perms.request(
            SystemPermission::Camera,
            "Capture native video frames".to_string(),
            target,
        );
        assert_eq!(recheck.get_status(), PermissionStatus::Granted);
        let hub: PlatformServiceHub = PlatformServiceHub::new(target);
        let share_res: String = hub
            .share(&SharePayload::new(
                "euv".to_string(),
                "Native Rust UI".to_string(),
            ))
            .unwrap();
        assert!(share_res.contains("euv"));
    }
    let caps_ios: PlatformCapabilities = PlatformCapabilities::for_platform(PlatformKind::Ios);
    assert!(caps_ios.get_dynamic_island());
    assert!(caps_ios.get_live_activities());
    assert!(caps_ios.get_accessibility_bridge());
    assert!(caps_ios.get_protocol_handler());
    assert_eq!(
        SystemPermission::Microphone.native_key(PlatformKind::Linux),
        "org.freedesktop.portal.Audio"
    );
    assert_eq!(
        SystemPermission::Contacts.native_key(PlatformKind::Linux),
        "org.freedesktop.portal.Contacts"
    );
    assert_eq!(
        SystemPermission::Calendar.native_key(PlatformKind::Linux),
        "org.freedesktop.portal.Calendar"
    );
    let mut linux_perms: PermissionManager = PermissionManager::new();
    let unsup: PermissionDescriptor = linux_perms.request(
        SystemPermission::MotionSensors,
        "Motion".to_string(),
        PlatformKind::Linux,
    );
    assert_eq!(unsup.get_status(), PermissionStatus::Unsupported);
}

#[test]
fn system_event_normalizer_enforces_canonical_order_and_deduplicates_events() {
    let mut norm: SystemEventNormalizer = SystemEventNormalizer::default();
    assert_eq!(norm.state(), AppState::Active);
    assert!(norm.is_visible());
    let bg_events: Vec<SystemEvent> = norm.normalize(SystemEvent::Background);
    assert_eq!(
        bg_events,
        vec![
            SystemEvent::Inactive,
            SystemEvent::Disappear,
            SystemEvent::Background,
        ]
    );
    assert_eq!(norm.state(), AppState::Background);
    assert!(!norm.is_visible());
    assert!(norm.normalize(SystemEvent::Background).is_empty());
    assert!(norm.normalize(SystemEvent::Inactive).is_empty());
    assert!(norm.normalize(SystemEvent::Disappear).is_empty());
    let fg_events: Vec<SystemEvent> = norm.normalize(SystemEvent::Foreground);
    assert_eq!(
        fg_events,
        vec![SystemEvent::Appear, SystemEvent::Foreground]
    );
    assert_eq!(norm.state(), AppState::Active);
    assert!(norm.is_visible());
    assert!(norm.normalize(SystemEvent::Appear).is_empty());
    assert!(norm.normalize(SystemEvent::Foreground).is_empty());
    assert_eq!(
        norm.normalize(SystemEvent::Inactive),
        vec![SystemEvent::Inactive]
    );
    assert_eq!(norm.state(), AppState::Inactive);
    assert_eq!(
        norm.normalize(SystemEvent::Background),
        vec![SystemEvent::Disappear, SystemEvent::Background]
    );
    assert_eq!(
        norm.normalize(SystemEvent::Appear),
        vec![SystemEvent::Appear]
    );
    assert_eq!(norm.state(), AppState::Inactive);
    assert!(norm.is_visible());
    assert_eq!(
        norm.normalize(SystemEvent::Foreground),
        vec![SystemEvent::Foreground]
    );
    assert_eq!(norm.state(), AppState::Active);
    assert_eq!(
        norm.normalize(SystemEvent::Terminate),
        vec![
            SystemEvent::Inactive,
            SystemEvent::Disappear,
            SystemEvent::Terminate,
        ]
    );
    assert_eq!(norm.state(), AppState::Terminated);
    assert!(!norm.is_visible());
    assert!(norm.normalize(SystemEvent::Appear).is_empty());
    assert!(norm.normalize(SystemEvent::Foreground).is_empty());
    assert!(norm.normalize(SystemEvent::BackPressed).is_empty());
    let mut env_norm: SystemEventNormalizer = SystemEventNormalizer::default();
    assert_eq!(
        env_norm.normalize(SystemEvent::FocusChanged(true)),
        vec![SystemEvent::FocusChanged(true)]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::FocusChanged(true))
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::FocusChanged(false)),
        vec![SystemEvent::FocusChanged(false)]
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::Resize {
            width: 390.0,
            height: 844.0,
            scale_factor: 3.0,
        }),
        vec![SystemEvent::Resize {
            width: 390.0,
            height: 844.0,
            scale_factor: 3.0,
        }]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::Resize {
                width: 390.0,
                height: 844.0,
                scale_factor: 3.0,
            })
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::Resize {
            width: 844.0,
            height: 390.0,
            scale_factor: 3.0,
        }),
        vec![
            SystemEvent::Resize {
                width: 844.0,
                height: 390.0,
                scale_factor: 3.0,
            },
            SystemEvent::OrientationChanged(ScreenOrientation::Landscape),
        ]
    );
    assert!(ScreenOrientation::Landscape.is_landscape());
    assert!(ScreenOrientation::Portrait.is_portrait());
    assert_eq!(
        ScreenOrientation::from_size(390.0, 844.0),
        ScreenOrientation::Portrait
    );
    assert_eq!(
        ScreenOrientation::from_size(844.0, 390.0),
        ScreenOrientation::Landscape
    );
    let insets: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    assert_eq!(
        env_norm.normalize(SystemEvent::SafeAreaChanged(insets)),
        vec![SystemEvent::SafeAreaChanged(insets)]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::SafeAreaChanged(insets))
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::ThemeChanged(ThemeMode::Dark)),
        vec![SystemEvent::ThemeChanged(ThemeMode::Dark)]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::ThemeChanged(ThemeMode::Dark))
            .is_empty()
    );
    assert!(
        env_norm
            .normalize(SystemEvent::LocaleChanged("   ".to_string()))
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::LocaleChanged("en-US".to_string())),
        vec![SystemEvent::LocaleChanged("en-US".to_string())]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::LocaleChanged("en-US".to_string()))
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::KeyboardVisibilityChanged {
            visible: true,
            height: 312.0,
        }),
        vec![SystemEvent::KeyboardVisibilityChanged {
            visible: true,
            height: 312.0,
        }]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::KeyboardVisibilityChanged {
                visible: true,
                height: 312.0,
            })
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::KeyboardVisibilityChanged {
            visible: false,
            height: 120.0,
        }),
        vec![SystemEvent::KeyboardVisibilityChanged {
            visible: false,
            height: 0.0,
        }]
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::LowPowerModeChanged(true)),
        vec![SystemEvent::LowPowerModeChanged(true)]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::LowPowerModeChanged(true))
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::NetworkStatusChanged(NetworkStatus::Wifi)),
        vec![SystemEvent::NetworkStatusChanged(NetworkStatus::Wifi)]
    );
    assert!(NetworkStatus::Wifi.is_online());
    assert!(!NetworkStatus::Offline.is_online());
    assert!(
        env_norm
            .normalize(SystemEvent::NetworkStatusChanged(NetworkStatus::Wifi))
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::MemoryWarning(MemoryPressure::Warning)),
        vec![SystemEvent::MemoryWarning(MemoryPressure::Warning)]
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::MemoryWarning(MemoryPressure::Critical)),
        vec![SystemEvent::MemoryWarning(MemoryPressure::Critical)]
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::BackPressed),
        vec![SystemEvent::BackPressed]
    );
    assert!(
        env_norm
            .normalize(SystemEvent::DeepLink(String::new()))
            .is_empty()
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::DeepLink("euv://open/home".to_string())),
        vec![SystemEvent::DeepLink("euv://open/home".to_string())]
    );
    assert_eq!(
        env_norm.normalize(SystemEvent::ClipboardChanged),
        vec![SystemEvent::ClipboardChanged]
    );
}

#[test]
fn scoped_system_event_hooks_reactive_signals_cleanup_and_freeze_work_end_to_end() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 700).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let all_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let appear_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let disappear_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fg_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let bg_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let inactive_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let terminate_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let last_focus: Rc<Cell<Option<bool>>> = Rc::new(Cell::new(None));
    let last_resize: Rc<Cell<(f32, f32, f32)>> = Rc::new(Cell::new((0.0, 0.0, 0.0)));
    let last_safe: Rc<Cell<SafeAreaInsets>> = Rc::new(Cell::new(SafeAreaInsets::default()));
    let last_orient: Rc<Cell<Option<ScreenOrientation>>> = Rc::new(Cell::new(None));
    let last_theme: Rc<Cell<Option<ThemeMode>>> = Rc::new(Cell::new(None));
    let last_locale: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let last_kb: Rc<Cell<(bool, f32)>> = Rc::new(Cell::new((false, 0.0)));
    let last_mem: Rc<Cell<Option<MemoryPressure>>> = Rc::new(Cell::new(None));
    let last_low_power: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let last_net: Rc<Cell<Option<NetworkStatus>>> = Rc::new(Cell::new(None));
    let back_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let last_link: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let clip_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let frozen_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let active_terminate_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let manual_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let state_sig_cell: Rc<Cell<Option<Signal<AppState>>>> = Rc::new(Cell::new(None));
    let theme_sig_cell: Rc<Cell<Option<Signal<ThemeMode>>>> = Rc::new(Cell::new(None));
    let net_sig_cell: Rc<Cell<Option<Signal<NetworkStatus>>>> = Rc::new(Cell::new(None));
    let kb_sig_cell: Rc<Cell<Option<Signal<f32>>>> = Rc::new(Cell::new(None));
    let safe_sig_cell: Rc<Cell<Option<Signal<SafeAreaInsets>>>> = Rc::new(Cell::new(None));
    let scope_a_cell: Rc<Cell<Option<Scope>>> = Rc::new(Cell::new(None));
    let scope_b_cell: Rc<Cell<Option<Scope>>> = Rc::new(Cell::new(None));
    let manual_sub_cell: Rc<Cell<Option<SystemEventSubscription>>> = Rc::new(Cell::new(None));
    let all_c: Rc<Cell<u32>> = all_count.clone();
    let app_c: Rc<Cell<u32>> = appear_count.clone();
    let dis_c: Rc<Cell<u32>> = disappear_count.clone();
    let fg_c: Rc<Cell<u32>> = fg_count.clone();
    let bg_c: Rc<Cell<u32>> = bg_count.clone();
    let inact_c: Rc<Cell<u32>> = inactive_count.clone();
    let term_c: Rc<Cell<u32>> = terminate_count.clone();
    let foc_c: Rc<Cell<Option<bool>>> = last_focus.clone();
    let res_c: Rc<Cell<(f32, f32, f32)>> = last_resize.clone();
    let safe_c: Rc<Cell<SafeAreaInsets>> = last_safe.clone();
    let ori_c: Rc<Cell<Option<ScreenOrientation>>> = last_orient.clone();
    let thm_c: Rc<Cell<Option<ThemeMode>>> = last_theme.clone();
    let loc_c: Rc<RefCell<String>> = last_locale.clone();
    let kb_c: Rc<Cell<(bool, f32)>> = last_kb.clone();
    let mem_c: Rc<Cell<Option<MemoryPressure>>> = last_mem.clone();
    let lp_c: Rc<Cell<bool>> = last_low_power.clone();
    let net_c: Rc<Cell<Option<NetworkStatus>>> = last_net.clone();
    let back_c: Rc<Cell<u32>> = back_count.clone();
    let link_c: Rc<RefCell<String>> = last_link.clone();
    let clip_c: Rc<Cell<u32>> = clip_count.clone();
    let frz_c: Rc<Cell<u32>> = frozen_hits.clone();
    let act_term_c: Rc<Cell<u32>> = active_terminate_hits.clone();
    let man_c: Rc<Cell<u32>> = manual_hits.clone();
    let st_sig_c: Rc<Cell<Option<Signal<AppState>>>> = state_sig_cell.clone();
    let th_sig_c: Rc<Cell<Option<Signal<ThemeMode>>>> = theme_sig_cell.clone();
    let nt_sig_c: Rc<Cell<Option<Signal<NetworkStatus>>>> = net_sig_cell.clone();
    let kb_sig_c: Rc<Cell<Option<Signal<f32>>>> = kb_sig_cell.clone();
    let sf_sig_c: Rc<Cell<Option<Signal<SafeAreaInsets>>>> = safe_sig_cell.clone();
    let sa_cell_c: Rc<Cell<Option<Scope>>> = scope_a_cell.clone();
    let sb_cell_c: Rc<Cell<Option<Scope>>> = scope_b_cell.clone();
    let ms_cell_c: Rc<Cell<Option<SystemEventSubscription>>> = manual_sub_cell.clone();
    let _: NodeId = app.mount(move || {
        st_sig_c.set(Some(use_app_state()));
        th_sig_c.set(Some(use_system_theme()));
        nt_sig_c.set(Some(use_network_status()));
        kb_sig_c.set(Some(use_keyboard_height()));
        sf_sig_c.set(Some(use_safe_area()));
        let (scope_a, _): (Scope, ()) = Scope::run(move |_reactive_scope: Scope| {
            let _: SystemEventSubscription = on_system_event(move |_system_event: &SystemEvent| {
                all_c.set(all_c.get() + 1);
            });
            let _: SystemEventSubscription = on_appear(move || {
                app_c.set(app_c.get() + 1);
            });
            let _: SystemEventSubscription = on_disappear(move || {
                dis_c.set(dis_c.get() + 1);
            });
            let _: SystemEventSubscription = on_foreground(move || {
                fg_c.set(fg_c.get() + 1);
            });
            let _: SystemEventSubscription = on_background(move || {
                bg_c.set(bg_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_inactive(move || {
                inact_c.set(inact_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_terminate(move || {
                term_c.set(term_c.get() + 1);
            });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_focus_change(move |focused: bool| {
                    foc_c.set(Some(focused));
                });
            let _: SystemEventSubscription = SystemEventSubscription::on_resize(
                move |width_val: f32, height_val: f32, source_val: f32| {
                    res_c.set((width_val, height_val, source_val));
                },
            );
            let _: SystemEventSubscription =
                SystemEventSubscription::on_safe_area_change(move |insets: SafeAreaInsets| {
                    safe_c.set(insets);
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_orientation_change(move |orient: ScreenOrientation| {
                    ori_c.set(Some(orient));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_theme_change(move |theme: ThemeMode| {
                    thm_c.set(Some(theme));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_locale_change(move |loc: &str| {
                    *loc_c.borrow_mut() = loc.to_string();
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_keyboard_change(move |vis: bool, span_height: f32| {
                    kb_c.set((vis, span_height));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_memory_warning(move |point_val: MemoryPressure| {
                    mem_c.set(Some(point_val));
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_low_power_change(move |en: bool| {
                    lp_c.set(en);
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_network_change(move |node_style: NetworkStatus| {
                    net_c.set(Some(node_style));
                });
            let _: SystemEventSubscription = SystemEventSubscription::on_system_back(move || {
                back_c.set(back_c.get() + 1);
            });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_deep_link(move |uri: &str| {
                    *link_c.borrow_mut() = uri.to_string();
                });
            let _: SystemEventSubscription =
                SystemEventSubscription::on_clipboard_change(move || {
                    clip_c.set(clip_c.get() + 1);
                });
        });
        let (scope_b, _): (Scope, ()) = Scope::run(move |_owner_scope: Scope| {
            let _: SystemEventSubscription = SystemEventSubscription::on_system_back(move || {
                frz_c.set(frz_c.get() + 1);
            });
            let _: SystemEventSubscription = SystemEventSubscription::on_terminate(move || {
                act_term_c.set(act_term_c.get() + 1);
            });
        });
        let manual_sub: SystemEventSubscription =
            SystemEventSubscription::on_system_back(move || {
                man_c.set(man_c.get() + 1);
            });
        sa_cell_c.set(Some(scope_a));
        sb_cell_c.set(Some(scope_b));
        ms_cell_c.set(Some(manual_sub));
        let mut ctx: Context = current_context();
        ctx.view(Style::default())
    });
    let state_sig: Signal<AppState> = state_sig_cell.get().unwrap();
    let theme_sig: Signal<ThemeMode> = theme_sig_cell.get().unwrap();
    let net_sig: Signal<NetworkStatus> = net_sig_cell.get().unwrap();
    let kb_sig: Signal<f32> = kb_sig_cell.get().unwrap();
    let safe_sig: Signal<SafeAreaInsets> = safe_sig_cell.get().unwrap();
    assert_eq!(app.app_state(), AppState::Active);
    assert_eq!(app.app_state_signal().get_untracked(), AppState::Active);
    assert_eq!(state_sig.get_untracked(), AppState::Active);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    assert_eq!(app.app_state(), AppState::Background);
    assert_eq!(state_sig.get_untracked(), AppState::Background);
    assert_eq!(inactive_count.get(), 1);
    assert_eq!(disappear_count.get(), 1);
    assert_eq!(bg_count.get(), 1);
    app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Resumed));
    assert_eq!(app.app_state(), AppState::Active);
    assert_eq!(appear_count.get(), 1);
    assert_eq!(fg_count.get(), 1);
    app.dispatch_window_event(WindowEvent::Focused(wid, false));
    assert_eq!(last_focus.get(), Some(false));
    app.dispatch_window_event(WindowEvent::Resized(wid, 800, 400, 2.0));
    assert_eq!(last_resize.get(), (800.0, 400.0, 2.0));
    app.dispatch_window_event(WindowEvent::Resized(wid, 400, 800, 2.0));
    assert_eq!(last_orient.get(), Some(ScreenOrientation::Portrait));
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe_insets));
    assert_eq!(last_safe.get(), safe_insets);
    assert_eq!(safe_sig.get_untracked(), safe_insets);
    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    assert_eq!(last_theme.get(), Some(ThemeMode::Dark));
    assert_eq!(theme_sig.get_untracked(), ThemeMode::Dark);
    app.dispatch_system_event(SystemEvent::LocaleChanged("ja-JP".to_string()));
    assert_eq!(last_locale.borrow().as_str(), "ja-JP");
    app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
        visible: true,
        height: 290.0,
    });
    assert_eq!(last_kb.get(), (true, 290.0));
    assert!((kb_sig.get_untracked() - 290.0).abs() < 0.01);
    app.dispatch_system_event(SystemEvent::MemoryWarning(MemoryPressure::Critical));
    assert_eq!(last_mem.get(), Some(MemoryPressure::Critical));
    app.dispatch_system_event(SystemEvent::LowPowerModeChanged(true));
    assert!(last_low_power.get());
    app.dispatch_system_event(SystemEvent::NetworkStatusChanged(NetworkStatus::Cellular));
    assert_eq!(last_net.get(), Some(NetworkStatus::Cellular));
    assert_eq!(net_sig.get_untracked(), NetworkStatus::Cellular);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    assert_eq!(back_count.get(), 1);
    assert_eq!(frozen_hits.get(), 1);
    assert_eq!(manual_hits.get(), 1);
    manual_sub_cell.get().unwrap().unsubscribe();
    let scope_b: Scope = scope_b_cell.get().unwrap();
    scope_b.freeze();
    app.dispatch_system_event(SystemEvent::BackPressed);
    assert_eq!(back_count.get(), 2);
    assert_eq!(frozen_hits.get(), 1);
    assert_eq!(manual_hits.get(), 1);
    scope_b.resume();
    app.dispatch_system_event(SystemEvent::BackPressed);
    assert_eq!(back_count.get(), 3);
    assert_eq!(frozen_hits.get(), 2);
    let parsed_link: DeepLinkEvent = DeepLinkEvent::parse("euv://docs/lifecycle").unwrap();
    app.dispatch_window_event(WindowEvent::DeepLink(parsed_link));
    assert_eq!(last_link.borrow().as_str(), "euv://docs/lifecycle");
    app.write_clipboard("copied-by-test").unwrap();
    assert_eq!(clip_count.get(), 1);
    assert!(all_count.get() >= 18);
    let scope_a: Scope = scope_a_cell.get().unwrap();
    scope_a.dispose();
    let count_before_dispose_events: u32 = all_count.get();
    app.dispatch_system_event(SystemEvent::Terminate);
    assert_eq!(app.app_state(), AppState::Terminated);
    assert_eq!(terminate_count.get(), 0);
    assert_eq!(active_terminate_hits.get(), 1);
    assert_eq!(all_count.get(), count_before_dispose_events);
    scope_b.dispose();
}

struct SubtreePageProbe {
    label: &'static str,
    log: Rc<RefCell<Vec<String>>>,
}

impl Lifecycle for SubtreePageProbe {
    fn on_appear(&self) {
        let Self { label, log } = self;
        log.borrow_mut().push(format!("lc:{label}:appear"));
    }

    fn on_disappear(&self) {
        let Self { label, log } = self;
        log.borrow_mut().push(format!("lc:{label}:disappear"));
    }
}

#[test]
fn page_and_subtree_visibility_dispatch_isolates_target_subtree() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let page_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let log_c: Rc<RefCell<Vec<String>>> = log.clone();
    let pa_c: Rc<Cell<NodeId>> = page_a_cell.clone();
    let pb_c: Rc<Cell<NodeId>> = page_b_cell.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(Style::default().column());
        let log_a1: Rc<RefCell<Vec<String>>> = log_c.clone();
        let log_a2: Rc<RefCell<Vec<String>>> = log_c.clone();
        let (scope_a, page_a): (Scope, NodeId) = Scope::run(move |_reactive_scope: Scope| {
            let _: SystemEventSubscription = on_appear(move || {
                log_a1.borrow_mut().push("hook:a:appear".to_string());
            });
            let _: SystemEventSubscription = on_disappear(move || {
                log_a2.borrow_mut().push("hook:a:disappear".to_string());
            });
            let mut inner: Context = current_context();
            inner.view(Style::default())
        });
        let log_b1: Rc<RefCell<Vec<String>>> = log_c.clone();
        let log_b2: Rc<RefCell<Vec<String>>> = log_c.clone();
        let (scope_b, page_b): (Scope, NodeId) = Scope::run(move |_owner_scope: Scope| {
            let _: SystemEventSubscription = on_appear(move || {
                log_b1.borrow_mut().push("hook:b:appear".to_string());
            });
            let _: SystemEventSubscription = on_disappear(move || {
                log_b2.borrow_mut().push("hook:b:disappear".to_string());
            });
            let mut inner: Context = current_context();
            inner.view(Style::default())
        });
        let probe_a: Rc<dyn Lifecycle> = Rc::new(SubtreePageProbe {
            label: "a",
            log: log_c.clone(),
        });
        let probe_b: Rc<dyn Lifecycle> = Rc::new(SubtreePageProbe {
            label: "b",
            log: log_c.clone(),
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(page_a, scope_a);
                tree.attach_lifecycle(page_a, probe_a);
                tree.attach_scope(page_b, scope_b);
                tree.attach_lifecycle(page_b, probe_b);
            },
            (),
        );
        ctx.append_many(root, &[page_a, page_b]);
        pa_c.set(page_a);
        pb_c.set(page_b);
        root
    });
    let page_a: NodeId = page_a_cell.get();
    let page_b: NodeId = page_b_cell.get();
    app.get_context().emit_subtree_disappear(page_a);
    app.get_context().emit_subtree_appear(page_b);
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "lc:a:disappear".to_string(),
            "hook:a:disappear".to_string(),
            "lc:b:appear".to_string(),
            "hook:b:appear".to_string(),
        ]
    );
    log.borrow_mut().clear();
    app.get_context().emit_page_disappear();
    app.get_context().emit_page_appear();
    assert!(
        log.borrow()
            .iter()
            .any(|content_text: &String| content_text == "lc:a:disappear")
    );
    assert!(
        log.borrow()
            .iter()
            .any(|scale_val: &String| scale_val == "lc:b:appear")
    );
}

#[test]
fn style_and_scene_soa_sizes_and_effect_table_recycling_meet_budgets() {
    assert_eq!(size_of::<CompactPaintStyle>(), 32);
    assert!(size_of::<LayoutStyle>() <= 112);
    assert_eq!(size_of::<NodeMeta>(), 8);
    assert_eq!(size_of::<NodeTopology>(), 24);
    let mut table: EffectTable = EffectTable::default();
    assert!(table.is_empty());
    let empty_id: u32 = table.insert(PaintEffectEntry::default());
    assert_eq!(empty_id, EFFECT_ID_NONE);
    let mut paint: PaintStyle = PaintStyle::default();
    paint
        .set_background(Some(Color::rgb(12, 34, 56)))
        .set_border(Border::new(2.0, Color::rgb(90, 91, 92)))
        .set_radius(CornerRadius::new(4.25, 8.5, 12.75, 16.0))
        .set_opacity(0.75)
        .set_cursor(CursorIcon::Pointer)
        .set_pointer_events(PointerEvents::None)
        .set_stop_scroll_propagation(true)
        .set_stop_event_propagation(true)
        .set_shadow(Some(Shadow::new(
            0.0,
            4.0,
            12.0,
            0.0,
            Color::rgba(0, 0, 0, 64),
        )));
    let entry: PaintEffectEntry = PaintEffectEntry::from_paint_and_blur(&paint, 6.0);
    let id1: u32 = table.insert(entry);
    assert_eq!(id1, 1);
    assert_eq!(table.len(), 1);
    assert_eq!(
        table.get(id1).map(PaintEffectEntry::get_backdrop_blur),
        Some(6.0)
    );
    let compact: CompactPaintStyle = CompactPaintStyle::from_paint(&paint, id1);
    assert_eq!(compact.background_color(), Some(Color::rgb(12, 34, 56)));
    assert_eq!(compact.border(), Border::new(2.0, Color::rgb(90, 91, 92)));
    assert_eq!(
        compact.corner_radius(),
        CornerRadius::new(4.25, 8.5, 12.75, 16.0)
    );
    assert_eq!(compact.cursor(), CursorIcon::Pointer);
    assert_eq!(compact.pointer_events(), PointerEvents::None);
    assert!(compact.stop_scroll_propagation());
    assert!(compact.stop_event_propagation());
    assert_eq!(compact.get_effect_id(), id1);
    let cleared_id: u32 = table.update(id1, PaintEffectEntry::default());
    assert_eq!(cleared_id, EFFECT_ID_NONE);
    assert!(table.is_empty());
    let reused_id: u32 = table.insert(entry);
    assert_eq!(reused_id, id1);
    let mut lay: LayoutStyle = LayoutStyle::default();
    lay.set_display(Display::Grid)
        .set_position(Position::Fixed)
        .set_flex_direction(FlexDirection::RowReverse)
        .set_flex_wrap(FlexWrap::Wrap)
        .set_justify_content(JustifyContent::SpaceEvenly)
        .set_align_items(AlignItems::Stretch)
        .set_align_self(AlignSelf::End)
        .set_overflow(Overflow::Scroll)
        .set_width(Length::Percent(50.0))
        .set_height(Length::Number(240.0))
        .set_min_width(Length::Number(100.0))
        .set_max_height(Length::Percent(90.0))
        .set_top(Some(12.0))
        .set_bottom(None)
        .set_aspect_ratio(Some(1.5));
    let lay_copy: LayoutStyle = lay;
    assert_eq!(lay, lay_copy);
    assert_eq!(lay.get_display(), Display::Grid);
    assert_eq!(lay.get_position(), Position::Fixed);
    assert_eq!(lay.get_flex_direction(), FlexDirection::RowReverse);
    assert_eq!(lay.get_flex_wrap(), FlexWrap::Wrap);
    assert_eq!(lay.get_justify_content(), JustifyContent::SpaceEvenly);
    assert_eq!(lay.get_align_items(), AlignItems::Stretch);
    assert_eq!(lay.get_align_self(), AlignSelf::End);
    assert_eq!(lay.get_overflow(), Overflow::Scroll);
    assert_eq!(lay.get_width(), Length::Percent(50.0));
    assert_eq!(lay.get_height(), Length::Number(240.0));
    assert_eq!(lay.get_min_width(), Length::Number(100.0));
    assert_eq!(lay.get_max_height(), Length::Percent(90.0));
    assert_eq!(lay.top_offset(), Some(12.0));
    assert_eq!(lay.bottom_offset(), None);
    assert_eq!(lay.aspect_ratio_value(), Some(1.5));
}

#[test]
fn scene_tree_intrusive_topology_nonzero_z_scroll_registry_hover_and_dirty_scroll_work() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let node_id: NodeId = tree.create_view(Style::default());
    let target_node_id: NodeId = tree.create_view(Style::default().z_index(5));
    let element_id: NodeId = tree.create_scroll_view(Style::default());
    let delta_val: NodeId = tree.create_view(Style::default());
    tree.append_children(root, &[node_id, target_node_id, element_id]);
    assert_eq!(tree.child_count(root), 3);
    assert!(tree.has_children(root));
    assert_eq!(tree.first_child(root), Some(node_id));
    assert_eq!(tree.last_child(root), Some(element_id));
    assert_eq!(tree.next_sibling(node_id), Some(target_node_id));
    assert_eq!(tree.prev_sibling(element_id), Some(target_node_id));
    assert_eq!(
        tree.children_vec(root),
        vec![node_id, target_node_id, element_id]
    );
    let rev: Vec<NodeId> = tree.children_iter(root).rev().collect();
    assert_eq!(rev, vec![element_id, target_node_id, node_id]);
    assert!(tree.has_nonzero_z_child(root));
    assert_eq!(tree.scroll_nodes(), &[element_id]);
    assert!(tree.replace_child(root, target_node_id, delta_val));
    assert_eq!(
        tree.children_vec(root),
        vec![node_id, delta_val, element_id]
    );
    assert!(!tree.has_nonzero_z_child(root));
    let _: bool = tree.mutate_style(delta_val, |computed_style: &mut Style| {
        let _: &mut LayoutStyle = computed_style.get_mut_layout().set_z_index(3);
    });
    assert!(tree.has_nonzero_z_child(root));
    let _: bool = tree.set_children_detached(root, &[element_id, node_id]);
    assert_eq!(tree.children_vec(root), vec![element_id, node_id]);
    assert!(!tree.has_nonzero_z_child(root));
    let nested: NodeId = tree.create_view(Style::default());
    tree.append_child(node_id, nested);
    assert!(tree.is_in_subtree(nested, node_id));
    assert!(!tree.is_in_subtree(element_id, node_id));
    tree.get_mut_focus().set_hovered(Some(nested));
    tree.get_mut_focus().set_pressed(Some(nested));
    tree.get_mut_focus().set_focused(Some(element_id));
    tree.get_node_mut(nested)
        .unwrap()
        .get_mut_interaction()
        .set_hovered(true);
    tree.clear_subtree_hover(node_id);
    assert_eq!(tree.get_focus().hovered_node(), None);
    assert_eq!(tree.get_focus().pressed_node(), None);
    assert_eq!(tree.get_focus().focused_node(), Some(element_id));
    assert!(
        !tree
            .get_node(nested)
            .unwrap()
            .get_interaction()
            .get_hovered()
    );
    assert_eq!(DIRTY_ANCESTOR_PAINT_TRIGGER & DIRTY_SCROLL, 0);
    let _: DamageRegion = tree.collect_paint_damage(1.0);
    tree.mark_dirty(element_id, DIRTY_SCROLL | DIRTY_COMPOSITE);
    let root_bits: u16 = tree.get_node(root).unwrap().get_dirty().get_bits();
    assert_ne!(root_bits & DIRTY_SUBTREE_COMPOSITE, 0);
    assert_eq!(root_bits & DIRTY_SUBTREE_PAINT, 0);
    let _: bool = tree.mutate_style(node_id, |element_style: &mut Style| {
        let _: &mut LayoutStyle = element_style
            .get_mut_layout()
            .set_overflow(Overflow::Scroll);
    });
    assert_eq!(tree.scroll_nodes(), &[element_id, node_id]);
    tree.dispose_subtree(element_id);
    assert_eq!(tree.scroll_nodes(), &[node_id]);
}

#[test]
fn retained_static_canvas_preserves_paint_fragment_whole_list_cache_hits() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let static_painter: CanvasDrawCallback = Rc::new(RefCell::new(
        |rect: Rect, display_list: &mut DisplayList| {
            display_list.push(DrawCommand::FillRoundedRect {
                rect,
                color: Color::rgb(10, 20, 30),
                radius: CornerRadius::default(),
                border: Border::default(),
            });
        },
    ));
    let static_cv: NodeId = tree.create_canvas_with_caching(
        Style::default()
            .width(Length::Number(32.0))
            .height(Length::Number(32.0)),
        CanvasCaching::RetainedStatic,
        static_painter,
    );
    tree.append_child(root, static_cv);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(200.0, 200.0);
    let _: LayoutStats = layout_engine.compute(&mut tree, box_size);
    let mut cache: PaintFragmentCache = PaintFragmentCache::default();
    let mut draw_commands: DisplayList = DisplayList::default();
    PaintPass::build_retained(
        &tree,
        box_size,
        1.0,
        COLOR_TRANSPARENT,
        false,
        &mut draw_commands,
        &mut cache,
    );
    assert_eq!(cache.get_whole_list_hits(), 0);
    PaintPass::build_retained(
        &tree,
        box_size,
        1.0,
        COLOR_TRANSPARENT,
        false,
        &mut draw_commands,
        &mut cache,
    );
    assert_eq!(cache.get_whole_list_hits(), 1);
    let dyn_painter: CanvasDrawCallback = Rc::new(RefCell::new(
        |_rect: Rect, _display_list: &mut DisplayList| {},
    ));
    let dyn_cv: NodeId = tree.create_canvas_with_caching(
        Style::default()
            .width(Length::Number(32.0))
            .height(Length::Number(32.0)),
        CanvasCaching::DynamicPerFrame,
        dyn_painter,
    );
    tree.append_child(root, dyn_cv);
    let _: LayoutStats = layout_engine.compute(&mut tree, box_size);
    PaintPass::build_retained(
        &tree,
        box_size,
        1.0,
        COLOR_TRANSPARENT,
        false,
        &mut draw_commands,
        &mut cache,
    );
    let hits_before_dyn: u64 = cache.get_whole_list_hits();
    PaintPass::build_retained(
        &tree,
        box_size,
        1.0,
        COLOR_TRANSPARENT,
        false,
        &mut draw_commands,
        &mut cache,
    );
    assert_eq!(cache.get_whole_list_hits(), hits_before_dyn);
}

#[test]
fn with_current_context_bind_children_scope_cleanup_and_keyed_reconciliation_work() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let list_sig: Signal<Vec<u32>> = Signal::new(vec![1, 2]);
    let keyed_sig: Signal<Vec<u32>> = Signal::new(vec![10, 20, 30]);
    let unkeyed_drops: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let keyed_drops: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let unkeyed_drops_c: Rc<Cell<u32>> = Rc::clone(&unkeyed_drops);
    let keyed_drops_c: Rc<Cell<u32>> = Rc::clone(&keyed_drops);
    let keyed_parent_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let keyed_parent_c: Rc<Cell<NodeId>> = Rc::clone(&keyed_parent_cell);
    let _: NodeId = app.mount(move || {
        let plat: PlatformKind = with_current_context(|ctx: &Context| ctx.get_platform());
        assert_eq!(plat, current_platform());
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(Style::default().column());
        let unkeyed_parent: NodeId = ctx.view(Style::default().column());
        let keyed_parent: NodeId = ctx.view(Style::default().column());
        ctx.append_many(root, &[unkeyed_parent, keyed_parent]);
        let ud: Rc<Cell<u32>> = Rc::clone(&unkeyed_drops_c);
        ctx.bind_children(unkeyed_parent, move || {
            let vals: Vec<u32> = list_sig.get();
            if vals.is_empty() {
                return Vec::new();
            }
            let ud_inner: Rc<Cell<u32>> = Rc::clone(&ud);
            on_cleanup(move || {
                ud_inner.set(ud_inner.get() + 1);
            });
            vals.into_iter()
                .map(|item_val: u32| {
                    with_current_context(|ui_context: &Context| {
                        ui_context.get_scene().with_write(
                            |scene_tree: &mut SceneTree| {
                                scene_tree.create_text(format!("u{item_val}"), Style::default())
                            },
                            NodeId::default(),
                        )
                    })
                })
                .collect()
        });
        let kd: Rc<Cell<u32>> = Rc::clone(&keyed_drops_c);
        ctx.bind_children_keyed(
            keyed_parent,
            move || keyed_sig.get(),
            |item: &u32| *item,
            move |item: u32| {
                let kd_inner: Rc<Cell<u32>> = Rc::clone(&kd);
                on_cleanup(move || {
                    kd_inner.set(kd_inner.get() + 1);
                });
                with_current_context(|active_context: &Context| {
                    active_context.get_scene().with_write(
                        |tree_ref: &mut SceneTree| {
                            tree_ref.create_text(format!("k{item}"), Style::default())
                        },
                        NodeId::default(),
                    )
                })
            },
        );
        keyed_parent_c.set(keyed_parent);
        root
    });
    let keyed_parent: NodeId = keyed_parent_cell.get();
    let initial_keyed: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(keyed_parent),
        Vec::new(),
    );
    assert_eq!(initial_keyed.len(), 3);
    assert_eq!(unkeyed_drops.get(), 0);
    let _: bool = list_sig.set(Vec::new());
    assert_eq!(unkeyed_drops.get(), 1);
    let _: bool = keyed_sig.set(vec![30, 10, 40]);
    let reordered_keyed: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(keyed_parent),
        Vec::new(),
    );
    assert_eq!(reordered_keyed.len(), 3);
    assert_eq!(reordered_keyed[0], initial_keyed[2]);
    assert_eq!(reordered_keyed[1], initial_keyed[0]);
    assert_ne!(reordered_keyed[2], initial_keyed[1]);
    assert_eq!(keyed_drops.get(), 1);
}

#[test]
fn open_external_url_validates_scheme_and_dispatches_bridge() {
    static LAST_CALL: Mutex<Option<(String, String, String)>> = Mutex::new(None);
    fn capture_bridge(kind: &str, arg1: &str, arg2: &str) -> bool {
        if let Ok(mut guard) = LAST_CALL.lock() {
            *guard = Some((kind.to_string(), arg1.to_string(), arg2.to_string()));
        }
        kind == NATIVE_ACTION_OPEN_URL
    }
    assert!(SystemCapabilities::is_valid_external_url(
        "https://github.com/euv-dev/euv"
    ));
    assert!(SystemCapabilities::is_valid_external_url(
        "http://localhost:8080/docs?v=1#top"
    ));
    assert!(!SystemCapabilities::is_valid_external_url(""));
    assert!(!SystemCapabilities::is_valid_external_url("   "));
    assert!(!SystemCapabilities::is_valid_external_url(
        "javascript:alert(1)"
    ));
    assert!(!SystemCapabilities::is_valid_external_url(
        "file:///etc/passwd"
    ));
    assert!(!SystemCapabilities::is_valid_external_url("https://"));
    assert!(!SystemCapabilities::is_valid_external_url(
        "https:///only-path"
    ));
    assert!(!SystemCapabilities::is_valid_external_url(
        "https://github.com/euv\nnewline"
    ));
    assert!(!SystemCapabilities::is_valid_external_url(
        "https://github.com/has space"
    ));
    if let Ok(mut guard) = LAST_CALL.lock() {
        *guard = None;
    }
    register_native_action_bridge(capture_bridge);
    assert!(!open_external_url("javascript:alert(1)"));
    assert!(!open_external_url(""));
    assert!(!open_external_url("https://example.com/\r\nbad"));
    let invalid_captured: Option<(String, String, String)> = LAST_CALL.lock().ok().and_then(
        |text_value: MutexGuard<'_, Option<(String, String, String)>>| text_value.clone(),
    );
    assert!(invalid_captured.is_none());
    assert!(open_external_url("  https://github.com/euv-dev/euv  "));
    let captured: Option<(String, String, String)> = LAST_CALL
        .lock()
        .ok()
        .and_then(|label_str: MutexGuard<'_, Option<(String, String, String)>>| label_str.clone());
    assert_eq!(
        captured,
        Some((
            NATIVE_ACTION_OPEN_URL.to_string(),
            "https://github.com/euv-dev/euv".to_string(),
            String::new(),
        ))
    );
    EXTERNAL_NATIVE_ACTION_BRIDGE.store(null_mut(), Ordering::Release);
}

#[test]
fn a11y_roles_props_diff_json_and_desktop_preferences_cover_all_platforms() {
    let all_roles: [A11yRole; 44] = [
        A11yRole::Group,
        A11yRole::Window,
        A11yRole::Region,
        A11yRole::Navigation,
        A11yRole::Heading,
        A11yRole::Text,
        A11yRole::Button,
        A11yRole::TextInput,
        A11yRole::Checkbox,
        A11yRole::Switch,
        A11yRole::Slider,
        A11yRole::Tab,
        A11yRole::TabList,
        A11yRole::TabPanel,
        A11yRole::List,
        A11yRole::ListItem,
        A11yRole::Dialog,
        A11yRole::Alert,
        A11yRole::ProgressBar,
        A11yRole::Image,
        A11yRole::ScrollView,
        A11yRole::Link,
        A11yRole::Menu,
        A11yRole::MenuItem,
        A11yRole::Canvas,
        A11yRole::Radio,
        A11yRole::RadioGroup,
        A11yRole::ComboBox,
        A11yRole::Table,
        A11yRole::Grid,
        A11yRole::Row,
        A11yRole::Cell,
        A11yRole::Tree,
        A11yRole::TreeItem,
        A11yRole::Tooltip,
        A11yRole::Status,
        A11yRole::Toolbar,
        A11yRole::Banner,
        A11yRole::Main,
        A11yRole::Complementary,
        A11yRole::ContentInfo,
        A11yRole::SpinButton,
        A11yRole::SearchBox,
        A11yRole::Separator,
    ];
    for role in all_roles.into_iter() {
        assert!(!role.as_str().is_empty());
        for target in PlatformKind::all_targets().into_iter() {
            assert!(!role.native_role_name(target).is_empty());
        }
    }
    assert_eq!(A11yLiveRegion::Off.as_str(), "off");
    assert_eq!(A11yLiveRegion::Polite.as_str(), "polite");
    assert_eq!(A11yLiveRegion::Assertive.as_str(), "assertive");
    let mut props: A11yProps = {
        let mut item_val: A11yProps =
            A11yProps::new(A11yRole::Slider, "Volume \"Main\"\n\\1\t\r".to_string());
        let _: &mut A11yProps = item_val.set_live_region(A11yLiveRegion::Polite);
        item_val = item_val.with_heading_level(2);
        let _: &mut A11yProps = item_val.set_hidden(false);
        let _: &mut A11yProps = item_val.set_disabled(false);
        let _: &mut A11yProps = item_val.set_checked(Some(true));
        let _: &mut A11yProps = item_val.set_expanded(Some(false));
        let _: &mut A11yProps = item_val.set_selected(Some(true));
        let _: &mut A11yProps = item_val.set_modal(true);
        let _: &mut A11yProps = item_val.set_busy(true);
        item_val
    }
    .with_value_range(0.0, 100.0, 42.0);
    let ctrl_id: NodeId = NodeId::new(7, 1);
    let desc_id: NodeId = NodeId::new(8, 1);
    let _: &mut A11yProps = props
        .set_pos_in_set(Some(2))
        .set_set_size(Some(5))
        .set_controls(Some(ctrl_id))
        .set_described_by(Some(desc_id));
    assert_eq!(props.checked_state(), Some(true));
    assert_eq!(props.expanded_state(), Some(false));
    assert_eq!(props.selected_state(), Some(true));
    assert_eq!(props.value_range(), (Some(0.0), Some(100.0), Some(42.0)));
    assert_eq!(props.set_position(), (Some(2), Some(5)));
    assert_eq!(props.controls_id(), Some(ctrl_id));
    assert_eq!(props.described_by_id(), Some(desc_id));
    assert!(props.get_modal());
    assert!(props.get_busy());

    let bad_prefs: A11yPreferences = A11yPreferences::new(true, false, true, f32::NAN).sanitized();
    assert_eq!(bad_prefs.get_font_scale(), 1.0);
    let hi_prefs: A11yPreferences = A11yPreferences::new(false, true, false, 9.0).sanitized();
    assert_eq!(hi_prefs.get_font_scale(), 3.0);
    let env_prefs: A11yPreferences = A11yPreferences::from_desktop_env(
        Some("true"),
        None,
        None,
        Some("Adwaita-HighContrast"),
        Some("gail:atk-bridge"),
        Some("0"),
    );
    assert!(env_prefs.get_reduced_motion());
    assert!(env_prefs.get_high_contrast());
    assert!(env_prefs.get_screen_reader_active());
    let suppressed_sr: A11yPreferences = A11yPreferences::from_desktop_env(
        Some("0"),
        Some("yes"),
        None,
        None,
        Some("atk-bridge"),
        Some("1"),
    );
    assert!(!suppressed_sr.get_reduced_motion());
    assert!(suppressed_sr.get_high_contrast());
    assert!(!suppressed_sr.get_screen_reader_active());
    let cur_env_prefs: A11yPreferences = A11yPreferences::from_current_desktop_env();
    assert!(cur_env_prefs.get_font_scale() >= 0.5);

    let n1: NodeId = NodeId::new(1, 0);
    let n2: NodeId = NodeId::new(2, 0);
    let t1: A11yTree = A11yTree::new(
        n1,
        vec![A11yNode::new(
            n1,
            props.clone(),
            Rect::new(0.0, 0.0, 100.0, 32.0),
            true,
            vec![n2],
        )],
        Some(n1),
    );
    let json_str: String = t1.to_bridge_json(PlatformKind::Web);
    assert!(json_str.contains("\"role\":\"Slider\""));
    assert!(json_str.contains("\"live\":\"polite\""));
    assert!(json_str.contains("\\\"Main\\\""));
    let d_init: A11yTreeDiff = A11yTree::diff(None, &t1);
    assert!(!d_init.is_empty());
    assert_eq!(d_init.get_added().len(), 1);
    assert_eq!(d_init.get_live_announcements().len(), 1);
    assert_eq!(d_init.focus_transition(), Some(Some(n1)));
    let d_same: A11yTreeDiff = A11yTree::diff(Some(&t1), &t1);
    assert!(d_same.is_empty());
    let mut props2: A11yProps = props.clone();
    let _: &mut A11yProps = props2.set_label("Volume Updated".to_string());
    let t2: A11yTree = A11yTree::new(
        n1,
        vec![A11yNode::new(
            n1,
            props2,
            Rect::new(0.0, 0.0, 100.0, 32.0),
            false,
            Vec::new(),
        )],
        None,
    );
    let d_upd: A11yTreeDiff = A11yTree::diff(Some(&t1), &t2);
    assert_eq!(d_upd.get_updated().len(), 1);
    assert_eq!(d_upd.get_live_announcements().len(), 1);
    assert_eq!(d_upd.focus_transition(), Some(None));
    let t3: A11yTree = A11yTree::new(n1, Vec::new(), None);
    let d_rem: A11yTreeDiff = A11yTree::diff(Some(&t2), &t3);
    assert_eq!(d_rem.get_removed(), &vec![n1]);
}

#[test]
fn app_a11y_modal_focus_trap_restore_actions_and_headless_bridge_sync() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let backend: HeadlessPlatform = HeadlessPlatform::default()
        .with_a11y_preferences(A11yPreferences::new(true, true, true, 1.25));
    let mut app: App = App::with_platform(cfg, Box::new(backend)).unwrap();
    let clicked: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicked_cb: Rc<Cell<u32>> = Rc::clone(&clicked);
    let changed_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let changed_cb: Rc<RefCell<String>> = Rc::clone(&changed_val);
    let inc_dec: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let inc_dec_cb: Rc<Cell<i32>> = Rc::clone(&inc_dec);
    let dismissed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let dismissed_cb: Rc<Cell<bool>> = Rc::clone(&dismissed);
    let scrolled: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let scrolled_cb: Rc<Cell<bool>> = Rc::clone(&scrolled);
    let modal_visible: Signal<bool> = Signal::new(false);
    let mut btn_a: NodeId = NodeId::default();
    let mut btn_disabled: NodeId = NodeId::default();
    let mut input_id: NodeId = NodeId::default();
    let mut slider_id: NodeId = NodeId::default();
    let mut scroll_id: NodeId = NodeId::default();
    let mut modal_root: NodeId = NodeId::default();
    let mut modal_btn_1: NodeId = NodeId::default();
    let mut modal_btn_2: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(480.0))
                .height(Length::Number(320.0)),
        );
        btn_a = ctx.view(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(32.0)),
        );
        ctx.set_focusable(btn_a, true);
        ctx.set_a11y(btn_a, A11yProps::new(A11yRole::Button, "Alpha".to_string()));
        ctx.on_click(btn_a, move |_: &Event| {
            clicked_cb.set(clicked_cb.get() + 1);
        });
        btn_disabled = ctx.view(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(32.0)),
        );
        ctx.set_focusable(btn_disabled, true);
        ctx.set_a11y(btn_disabled, {
            let mut item_val: A11yProps = A11yProps::new(A11yRole::Button, "Disabled".to_string());
            let _: &mut A11yProps = item_val.set_disabled(true);
            item_val
        });
        input_id = ctx.input(
            InputNodeState::new(
                "init".to_string(),
                "Name".to_string(),
                4,
                false,
                false,
                false,
            ),
            Style::default()
                .width(Length::Number(140.0))
                .height(Length::Number(32.0)),
        );
        ctx.set_focusable(input_id, true);
        ctx.on_change(input_id, move |ev: &Event| {
            if let EventKind::Change(text) = ev.get_kind() {
                *changed_cb.borrow_mut() = text.clone();
            }
        });
        slider_id = ctx.view(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(24.0)),
        );
        ctx.set_a11y(
            slider_id,
            A11yProps::new(A11yRole::Slider, "Level".to_string()),
        );
        ctx.on_key(slider_id, move |ev: &Event| {
            if let EventKind::KeyDown(KeyCode::ArrowRight, _) = ev.get_kind() {
                inc_dec_cb.set(inc_dec_cb.get() + 1);
            } else if let EventKind::KeyDown(KeyCode::ArrowLeft, _) = ev.get_kind() {
                inc_dec_cb.set(inc_dec_cb.get() - 1);
            }
        });
        scroll_id = ctx.scroll_view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(60.0)),
        );
        ctx.on_scroll(scroll_id, move |_: &Event| {
            scrolled_cb.set(true);
        });
        modal_root = ctx.view(
            Style::default()
                .column()
                .display(Display::None)
                .width(Length::Number(240.0))
                .height(Length::Number(120.0)),
        );
        ctx.set_a11y(modal_root, {
            let mut item_val: A11yProps =
                A11yProps::new(A11yRole::Dialog, "Confirm Dialog".to_string());
            let _: &mut A11yProps = item_val.set_modal(true);
            item_val
        });
        ctx.on_key(modal_root, move |ev: &Event| {
            if let EventKind::KeyDown(KeyCode::Escape, _) = ev.get_kind() {
                dismissed_cb.set(true);
            }
        });
        modal_btn_1 = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(28.0)),
        );
        ctx.set_focusable(modal_btn_1, true);
        ctx.set_a11y(
            modal_btn_1,
            A11yProps::new(A11yRole::Button, "Modal OK".to_string()),
        );
        modal_btn_2 = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(28.0)),
        );
        ctx.set_focusable(modal_btn_2, true);
        ctx.set_a11y(
            modal_btn_2,
            A11yProps::new(A11yRole::Button, "Modal Cancel".to_string()),
        );
        ctx.append(modal_root, modal_btn_1);
        ctx.append(modal_root, modal_btn_2);
        let h_mod: SceneHandle = ctx.get_scene().clone();
        let _: Effect = Effect::new(move || {
            let show: bool = modal_visible.get();
            h_mod.with_write(
                |tree: &mut SceneTree| {
                    if let Some(n) = tree.get_node_mut(modal_root) {
                        let _: &mut LayoutStyle = n
                            .get_mut_style()
                            .get_mut_layout()
                            .set_display(if show { Display::Flex } else { Display::None });
                        tree.mark_dirty(modal_root, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                },
                (),
            );
        });
        ctx.append(root, btn_a);
        ctx.append(root, btn_disabled);
        ctx.append(root, input_id);
        ctx.append(root, slider_id);
        ctx.append(root, scroll_id);
        ctx.append(root, modal_root);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let prefs: A11yPreferences = app.a11y_preferences();
    assert!(prefs.get_reduced_motion());
    assert!(prefs.get_high_contrast());
    assert!(prefs.get_screen_reader_active());
    assert_eq!(prefs.get_font_scale(), 1.25);

    let wid: WindowId = app.get_window_state().get_id();
    let tab_ev: WindowEvent = WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Tab, Modifiers::default(), false),
    );
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(btn_a));
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(input_id));

    assert!(app.dispatch_a11y_action(btn_a, A11yAction::Focus));
    assert_eq!(app.a11y_tree().focused_node(), Some(btn_a));
    let _: bool = modal_visible.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(modal_btn_1));
    app.dispatch_window_event(tab_ev.clone());
    assert_eq!(app.a11y_tree().focused_node(), Some(modal_btn_2));
    app.dispatch_window_event(tab_ev);
    assert_eq!(app.a11y_tree().focused_node(), Some(modal_btn_1));
    assert!(app.dispatch_a11y_action(modal_root, A11yAction::Dismiss));
    assert!(dismissed.get());
    let _: bool = modal_visible.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.a11y_tree().focused_node(), Some(btn_a));

    assert!(app.dispatch_a11y_action(btn_a, A11yAction::Click));
    assert_eq!(clicked.get(), 1);
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::Click));
    assert!(app.dispatch_a11y_action(input_id, A11yAction::SetValue("Ada".to_string())));
    assert_eq!(changed_val.borrow().as_str(), "Ada");
    assert!(app.dispatch_a11y_action(slider_id, A11yAction::Increment));
    assert!(app.dispatch_a11y_action(slider_id, A11yAction::Decrement));
    assert_eq!(inc_dec.get(), 0);
    assert!(app.dispatch_a11y_action(scroll_id, A11yAction::ScrollBy(0.0, 24.0)));
    assert!(scrolled.get());
    assert!(app.dispatch_a11y_action(btn_a, A11yAction::Blur));
    assert_eq!(app.a11y_tree().focused_node(), None);
    app.get_mut_services()
        .announce_a11y("Ready".to_string(), A11yLiveRegion::Assertive);
    let _: A11yTreeDiff = app.sync_accessibility_to_platform();
    assert!(app.get_services().get_announcements().is_empty());

    let props_only: NodeId = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let tree_root: NodeId = tree.get_root();
            let id: NodeId = tree.create_node(NodeKind::View, Style::default());
            tree.append_child(tree_root, id);
            if let Some(node) = tree.get_node_mut(id) {
                let _: &mut SceneNode = node.set_a11y(Some(A11yProps::new(
                    A11yRole::ComboBox,
                    "Picker".to_string(),
                )));
            }
            id
        },
        NodeId::default(),
    );
    assert!(app.dispatch_a11y_action(props_only, A11yAction::SetValue("Option B".to_string())));
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::Focus));
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::Increment));
    assert!(!app.dispatch_a11y_action(btn_disabled, A11yAction::SetValue("X".to_string())));
    assert!(!app.dispatch_a11y_action(NodeId::new(999_999, 0), A11yAction::Click));
    assert!(!app.dispatch_a11y_action(btn_a, A11yAction::Blur));
    let _: bool = app.dispatch_a11y_action(btn_a, A11yAction::ScrollBy(0.0, 12.0));

    let sample_tree: A11yTree = app.a11y_tree();
    let sample_diff: A11yTreeDiff = A11yTree::diff(Some(&A11yTree::default()), &sample_tree);
    let sample_ann: A11yAnnouncement =
        A11yAnnouncement::new("Bridge check".to_string(), A11yLiveRegion::Polite);
    let mut term: TerminalPlatform = TerminalPlatform::default();
    term.sync_accessibility(wid, &sample_tree, &sample_diff);
    term.announce_accessibility(wid, &sample_ann);
    let _: A11yPreferences = term.accessibility_preferences();
    assert!(term.poll_accessibility_actions().is_empty());
    let mut harmony: HarmonyPlatform = HarmonyPlatform::default();
    harmony.sync_accessibility(wid, &sample_tree, &sample_diff);
    harmony.announce_accessibility(wid, &sample_ann);
    let _: A11yPreferences = harmony.accessibility_preferences();
    assert!(harmony.poll_accessibility_actions().is_empty());
    #[cfg(target_os = "macos")]
    {
        let mut mac: MacOsPlatform = MacOsPlatform::default();
        mac.sync_accessibility(wid, &sample_tree, &sample_diff);
        mac.announce_accessibility(wid, &sample_ann);
        let mac_prefs: A11yPreferences = mac.accessibility_preferences();
        assert!(mac_prefs.get_font_scale() >= 0.5);
        assert!(mac.poll_accessibility_actions().is_empty());
    }
}

#[test]
fn a11y_tree_sync_in_place_matches_full_diff_across_mutations_and_structure_changes() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let btn: NodeId = tree.create_node(NodeKind::View, Style::default());
    tree.append_child(root, btn);
    if let Some(node) = tree.get_node_mut(btn) {
        let handler: EventHandler = Rc::new(RefCell::new(|_ev: &Event| {}));
        let _: &mut EventHandlers = node.get_mut_handlers().set_on_click(Some(handler));
    }
    let btn_txt: NodeId = tree.create_node(NodeKind::Text("Save".to_string()), Style::default());
    tree.append_child(btn, btn_txt);
    let inp: NodeId =
        tree.create_node(NodeKind::Input(InputNodeState::default()), Style::default());
    tree.append_child(root, inp);
    let img: NodeId = tree.create_node(NodeKind::Image(ImageBuffer::default()), Style::default());
    tree.append_child(root, img);
    let canvas: NodeId =
        tree.create_node(NodeKind::Canvas(CanvasCaching::default()), Style::default());
    tree.append_child(root, canvas);
    let scroll: NodeId = tree.create_node(NodeKind::ScrollView, Style::default());
    tree.append_child(root, scroll);
    let portal: NodeId = tree.create_node(NodeKind::Portal, Style::default());
    tree.append_child(root, portal);
    let live: NodeId = tree.create_node(NodeKind::View, Style::default());
    tree.append_child(root, live);
    if let Some(node) = tree.get_node_mut(live) {
        let mut lp: A11yProps = A11yProps::new(A11yRole::Status, "Idle".to_string());
        let _: &mut A11yProps = lp.set_live_region(A11yLiveRegion::Polite);
        let _: &mut SceneNode = node.set_a11y(Some(lp));
    }
    let mut snap: A11yTree = A11yTree::from_scene(&tree);
    let steady: A11yTreeDiff = snap.sync_in_place(&tree);
    assert!(steady.is_empty());
    let fresh_steady: A11yTree = A11yTree::from_scene(&tree);
    assert!(A11yTree::diff(Some(&snap), &fresh_steady).is_empty());
    if let Some(node) = tree.get_node_mut(btn_txt) {
        let _: &mut SceneNode = node.set_kind(NodeKind::Text("Saved".to_string()));
    }
    if let Some(node) = tree.get_node_mut(live) {
        let mut lp: A11yProps = A11yProps::new(A11yRole::Status, "Done".to_string());
        let _: &mut A11yProps = lp.set_live_region(A11yLiveRegion::Polite);
        let _: &mut SceneNode = node.set_a11y(Some(lp));
    }
    let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(inp));
    let mut_diff: A11yTreeDiff = snap.sync_in_place(&tree);
    assert!(!mut_diff.is_empty());
    assert_eq!(mut_diff.focus_transition(), Some(Some(inp)));
    assert_eq!(mut_diff.get_live_announcements().len(), 1);
    assert_eq!(mut_diff.get_live_announcements()[0].get_message(), "Done");
    assert_eq!(snap, A11yTree::from_scene(&tree));
    let extra: NodeId = tree.create_node(NodeKind::Text("Added".to_string()), Style::default());
    tree.append_child(root, extra);
    let add_diff: A11yTreeDiff = snap.sync_in_place(&tree);
    assert_eq!(add_diff.get_added().len(), 1);
    assert_eq!(snap, A11yTree::from_scene(&tree));
}
