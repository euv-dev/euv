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

#[test]
fn round8_secure_storage_rfc_vectors_ttl_and_persistence() {
    let mut rfc_key: [u8; 32] = [0; 32];
    for (idx, slot) in rfc_key.iter_mut().enumerate() {
        *slot = idx as u8;
    }
    let rfc_nonce: [u8; 12] = [
        0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x4a, 0x00, 0x00, 0x00, 0x00,
    ];
    let block: [u8; 64] = SecureStorage::chacha20_block_raw(&rfc_key, 1, &rfc_nonce);
    let expected_block: [u8; 64] = [
        0x10, 0xf1, 0xe7, 0xe4, 0xd1, 0x3b, 0x59, 0x15, 0x50, 0x0f, 0xdd, 0x1f, 0xa3, 0x20, 0x71,
        0xc4, 0xc7, 0xd1, 0xf4, 0xc7, 0x33, 0xc0, 0x68, 0x03, 0x04, 0x22, 0xaa, 0x9a, 0xc3, 0xd4,
        0x6c, 0x4e, 0xd2, 0x82, 0x64, 0x46, 0x07, 0x9f, 0xaa, 0x09, 0x14, 0xc2, 0xd7, 0x05, 0xd9,
        0x8b, 0x02, 0xa2, 0xb5, 0x12, 0x9c, 0xd1, 0xde, 0x16, 0x4e, 0xb9, 0xcb, 0xd0, 0x83, 0xe8,
        0xa2, 0x50, 0x3c, 0x4e,
    ];
    assert_eq!(block, expected_block);
    let tc1_key: [u8; 20] = [0x0b; 20];
    let tc1: [u8; 32] = SecureStorage::hmac_sha256_raw(&tc1_key, b"Hi There");
    assert_eq!(
        tc1,
        [
            0xb0, 0x34, 0x4c, 0x61, 0xd8, 0xdb, 0x38, 0x53, 0x5c, 0xa8, 0xaf, 0xce, 0xaf, 0x0b,
            0xf1, 0x2b, 0x88, 0x1d, 0xc2, 0x00, 0xc9, 0x83, 0x3d, 0xa7, 0x26, 0xe9, 0x37, 0x6c,
            0x2e, 0x32, 0xcf, 0xf7,
        ]
    );
    let tc2: [u8; 32] = SecureStorage::hmac_sha256_raw(b"Jefe", b"what do ya want for nothing?");
    assert_eq!(
        tc2,
        [
            0x5b, 0xdc, 0xc1, 0x46, 0xbf, 0x60, 0x75, 0x4e, 0x6a, 0x04, 0x24, 0x26, 0x08, 0x95,
            0x75, 0xc7, 0x5a, 0x00, 0x3f, 0x08, 0x9d, 0x27, 0x39, 0x83, 0x9d, 0xec, 0x58, 0xb9,
            0x64, 0xec, 0x38, 0x43,
        ]
    );
    let tc3_key: [u8; 20] = [0xaa; 20];
    let tc3_data: [u8; 50] = [0xdd; 50];
    let tc3: [u8; 32] = SecureStorage::hmac_sha256_raw(&tc3_key, &tc3_data);
    assert_eq!(
        tc3,
        [
            0x77, 0x3e, 0xa9, 0x1e, 0x36, 0x80, 0x0e, 0x46, 0x85, 0x4d, 0xb8, 0xeb, 0xd0, 0x91,
            0x81, 0xa7, 0x29, 0x59, 0x09, 0x8b, 0x3e, 0xf8, 0xc1, 0x22, 0xd9, 0x63, 0x55, 0x14,
            0xce, 0xd5, 0x65, 0xfe,
        ]
    );
    let tc6_key: [u8; 131] = [0xaa; 131];
    let tc6: [u8; 32] = SecureStorage::hmac_sha256_raw(
        &tc6_key,
        b"Test Using Larger Than Block-Size Key - Hash Key First",
    );
    assert_eq!(
        tc6,
        [
            0x60, 0xe4, 0x31, 0x59, 0x1e, 0xe0, 0xb6, 0x7f, 0x0d, 0x8a, 0x26, 0xaa, 0xcb, 0xf5,
            0xb7, 0x7f, 0x8e, 0x0b, 0xc6, 0x21, 0x37, 0x28, 0xc5, 0x14, 0x05, 0x46, 0x04, 0x0f,
            0x0e, 0xe3, 0x7f, 0x54,
        ]
    );
    let mut vault: SecureStorage =
        SecureStorage::from_passphrase("euv.test.vault".to_string(), "correct-horse-battery");
    let _: &mut SecureStorage = vault.set_ttl_ms(1_000);
    assert_eq!(
        vault.set("   ", b"x", 10),
        Err(SecureStorageError::EmptyKey)
    );
    assert_eq!(vault.get("", 10), Err(SecureStorageError::EmptyKey));
    assert_eq!(vault.get("missing", 10), Ok(None));
    assert_eq!(vault.get_utf8("missing", 10), Ok(None));
    assert_eq!(vault.set("api_token", b"sk-live-secret-1234", 100), Ok(()));
    assert_eq!(vault.set("raw_bin", &[0xff, 0xfe, 0x80], 100), Ok(()));
    assert_eq!(
        vault.get_utf8("api_token", 200),
        Ok(Some("sk-live-secret-1234".to_string()))
    );
    assert_eq!(
        vault.get_utf8("raw_bin", 200),
        Err(SecureStorageError::InvalidEnvelope)
    );
    let st_hit: SecureStorageStats = vault.stats();
    assert_eq!(st_hit.get_entry_count(), 2);
    assert_eq!(st_hit.get_cache_hits(), 2);
    assert_eq!(st_hit.get_cache_misses(), 0);
    assert_eq!(
        vault.get_utf8("api_token", 1_500),
        Ok(Some("sk-live-secret-1234".to_string()))
    );
    assert_eq!(vault.stats().get_cache_misses(), 1);
    vault.zeroize_cache();
    assert_eq!(vault.stats().get_cached_entries(), 0);
    let _: &mut SecureStorage = vault.set_ttl_ms(0);
    assert_eq!(vault.set("nocache", b"ephemeral", 2_000), Ok(()));
    assert_eq!(vault.stats().get_cached_entries(), 0);
    assert_eq!(
        vault.get_utf8("nocache", 2_001),
        Ok(Some("ephemeral".to_string()))
    );
    let keys: Vec<String> = vault.keys();
    assert_eq!(
        keys,
        vec![
            "api_token".to_string(),
            "nocache".to_string(),
            "raw_bin".to_string()
        ]
    );
    let blob: Vec<u8> = vault.export_encrypted_bytes();
    assert!(blob.starts_with(&SECURE_STORAGE_MAGIC));
    let mut restored: SecureStorage =
        SecureStorage::from_passphrase("euv.test.vault".to_string(), "correct-horse-battery");
    let imported: usize = restored.import_encrypted_bytes(&blob).unwrap();
    assert_eq!(imported, 3);
    assert_eq!(
        restored.get_utf8("api_token", 3_000),
        Ok(Some("sk-live-secret-1234".to_string()))
    );
    let mut wrong_key_vault: SecureStorage =
        SecureStorage::from_passphrase("euv.test.vault".to_string(), "wrong-passphrase");
    assert_eq!(
        wrong_key_vault.import_encrypted_bytes(&blob),
        Err(SecureStorageError::AuthenticationFailed)
    );
    let mut tampered: Vec<u8> = blob.clone();
    tampered[12] ^= 0x01;
    assert_eq!(
        restored.import_encrypted_bytes(&tampered),
        Err(SecureStorageError::AuthenticationFailed)
    );
    assert_eq!(
        restored.import_encrypted_bytes(b"short"),
        Err(SecureStorageError::InvalidEnvelope)
    );
    let mut bad_magic: Vec<u8> = blob.clone();
    bad_magic[0] = b'X';
    assert_eq!(
        restored.import_encrypted_bytes(&bad_magic),
        Err(SecureStorageError::InvalidEnvelope)
    );
    assert!(restored.delete("nocache"));
    assert!(!restored.delete("nocache"));
    assert!(!SecureStorageError::EmptyKey.to_string().is_empty());
    assert!(!SecureStorageError::InvalidEnvelope.to_string().is_empty());
    assert!(
        !SecureStorageError::AuthenticationFailed
            .to_string()
            .is_empty()
    );
    assert!(
        SecureStorageError::IoError("disk full".to_string())
            .to_string()
            .contains("disk full")
    );
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut sync_path: PathBuf = env::temp_dir();
        sync_path.push("euv_round8_vault_sync.bin");
        assert_eq!(restored.save_to_path(&sync_path), Ok(()));
        let mut loaded: SecureStorage =
            SecureStorage::from_passphrase("euv.test.vault".to_string(), "correct-horse-battery");
        assert_eq!(loaded.load_from_path(&sync_path), Ok(2));
        assert_eq!(
            loaded.get_utf8("api_token", 4_000),
            Ok(Some("sk-live-secret-1234".to_string()))
        );
        let mut async_path: PathBuf = env::temp_dir();
        async_path.push("euv_round8_vault_async.bin");
        let handle: JoinHandle<Result<(), SecureStorageError>> =
            loaded.save_async_to_path(async_path.clone());
        assert_eq!(handle.join().unwrap(), Ok(()));
        let mut async_loaded: SecureStorage =
            SecureStorage::from_passphrase("euv.test.vault".to_string(), "correct-horse-battery");
        assert_eq!(async_loaded.load_from_path(&async_path), Ok(2));
        let _: Result<(), io::Error> = fs::remove_file(&sync_path);
        let _: Result<(), io::Error> = fs::remove_file(&async_path);
    }
}

#[test]
fn round8_background_task_scheduler_and_os_service_bridges() {
    let mut sched: BackgroundTaskScheduler = BackgroundTaskScheduler::default();
    let low_pol: BackgroundTaskPolicy =
        BackgroundTaskPolicy::new(BackgroundTaskPriority::Low, 0, false, false, true, 1);
    let crit_pol: BackgroundTaskPolicy =
        BackgroundTaskPolicy::new(BackgroundTaskPriority::Critical, 0, false, false, true, 1);
    let net_pol: BackgroundTaskPolicy =
        BackgroundTaskPolicy::new(BackgroundTaskPriority::High, 500, true, true, true, 2);
    let t_low: u64 = sched
        .schedule_once("cache_gc".to_string(), low_pol, 100)
        .unwrap();
    let t_crit: u64 = sched
        .schedule_once("vault_flush".to_string(), crit_pol, 100)
        .unwrap();
    let t_net: u64 = sched
        .schedule_periodic("cloud_sync".to_string(), net_pol, 100, 500)
        .unwrap();
    assert_eq!(
        sched.task(t_net).unwrap().get_state(),
        BackgroundTaskState::Paused
    );
    assert_eq!(sched.active_count(), 3);
    let _: &mut BackgroundTaskScheduler = sched.set_low_power_mode(true);
    let due_lp: Vec<u64> = sched.tick(100, 2);
    assert_eq!(due_lp, vec![t_crit]);
    assert_eq!(
        sched.task(t_low).unwrap().get_state(),
        BackgroundTaskState::Paused
    );
    assert!(sched.record_outcome(t_crit, 150, None));
    assert_eq!(
        sched.task(t_crit).unwrap().get_state(),
        BackgroundTaskState::Completed
    );
    assert!(!sched.record_outcome(t_crit, 160, None));
    let _: &mut BackgroundTaskScheduler = sched
        .set_low_power_mode(false)
        .set_network_available(true)
        .set_charging(true);
    let due_next: Vec<u64> = sched.tick(200, 1);
    assert_eq!(due_next, vec![t_net]);
    assert!(sched.record_outcome(t_net, 250, Some("timeout".to_string())));
    assert_eq!(
        sched.task(t_net).unwrap().get_state(),
        BackgroundTaskState::Queued
    );
    assert_eq!(
        sched.task(t_net).unwrap().last_error_message(),
        Some("timeout")
    );
    let retry1: Vec<u64> = sched.tick(3_000, 2);
    assert_eq!(retry1, vec![t_net, t_low]);
    assert!(sched.record_outcome(t_net, 3_100, None));
    assert_eq!(sched.task(t_net).unwrap().get_run_count(), 1);
    assert_eq!(
        sched.task(t_net).unwrap().get_state(),
        BackgroundTaskState::Queued
    );
    assert!(sched.record_outcome(t_low, 3_100, Some("err1".to_string())));
    let retry_low: Vec<u64> = sched.tick(6_000, 2);
    assert!(retry_low.contains(&t_low));
    assert!(sched.record_outcome(t_low, 6_100, Some("err2".to_string())));
    assert_eq!(
        sched.task(t_low).unwrap().get_state(),
        BackgroundTaskState::Failed
    );
    assert!(sched.cancel(t_net));
    assert!(!sched.cancel(t_net));
    assert!(!sched.cancel(99_999));
    let mut pm: PermissionManager = PermissionManager::default();
    let _: &mut PermissionManager = pm.set_cache_ttl_ms(1_000);
    fn test_probe_bridge(perm: SystemPermission, _plat: PlatformKind) -> Option<PermissionStatus> {
        if perm == SystemPermission::Camera {
            Some(PermissionStatus::Granted)
        } else {
            Some(PermissionStatus::NotDetermined)
        }
    }
    PermissionManager::register_probe_bridge(test_probe_bridge);
    let cam_live: PermissionStatus =
        pm.check_live(SystemPermission::Camera, PlatformKind::MacOs, 100);
    assert_eq!(cam_live, PermissionStatus::Granted);
    let cam_cached: PermissionStatus =
        pm.check_live(SystemPermission::Camera, PlatformKind::MacOs, 500);
    assert_eq!(cam_cached, PermissionStatus::Granted);
    let req: PermissionDescriptor = pm.request(
        SystemPermission::Microphone,
        "Voice calls require microphone".to_string(),
        PlatformKind::Ios,
    );
    assert_eq!(req.get_status(), PermissionStatus::NotDetermined);
    assert!(pm.is_request_pending(SystemPermission::Microphone));
    pm.complete_os_response(SystemPermission::Microphone, PermissionStatus::Granted, 600);
    assert!(!pm.is_request_pending(SystemPermission::Microphone));
    assert_eq!(
        pm.check_live(SystemPermission::Microphone, PlatformKind::Ios, 700),
        PermissionStatus::Granted
    );
    pm.invalidate_cache();
    let mic_after: PermissionStatus =
        pm.check_live(SystemPermission::Microphone, PlatformKind::Ios, 2_000);
    assert_eq!(mic_after, PermissionStatus::NotDetermined);
    assert_eq!(
        pm.check_live(
            SystemPermission::MotionSensors,
            PlatformKind::Headless,
            2_000
        ),
        PermissionStatus::Unsupported
    );
    PermissionManager::clear_probe_bridge();
    let styles: [HapticStyle; 7] = [
        HapticStyle::Light,
        HapticStyle::Medium,
        HapticStyle::Heavy,
        HapticStyle::Selection,
        HapticStyle::Success,
        HapticStyle::Warning,
        HapticStyle::Error,
    ];
    for style in styles {
        assert!(!style.as_str().is_empty());
    }
    let mut ios_hub: PlatformServiceHub = PlatformServiceHub::new(PlatformKind::Ios);
    assert!(ios_hub.trigger_haptic(HapticStyle::Success));
    assert!(
        ios_hub
            .configure_tray(SystemTrayConfig::new("App".to_string()))
            .is_err()
    );
    let mut mac_hub: PlatformServiceHub = PlatformServiceHub::new(PlatformKind::MacOs);
    assert!(
        mac_hub
            .configure_tray(SystemTrayConfig::new("EUV".to_string()))
            .is_ok()
    );
    assert_eq!(mac_hub.file_dialog_api(), "NSOpenPanel/NSSavePanel");
    assert_eq!(ios_hub.file_dialog_api(), "UIDocumentPickerViewController");
    assert_eq!(
        PlatformServiceHub::new(PlatformKind::Windows).file_dialog_api(),
        "IFileOpenDialog/IFileSaveDialog"
    );
    assert_eq!(
        PlatformServiceHub::new(PlatformKind::Linux).file_dialog_api(),
        "org.freedesktop.portal.FileChooser"
    );
    assert_eq!(
        PlatformServiceHub::new(PlatformKind::Android).file_dialog_api(),
        "Intent.ACTION_OPEN_DOCUMENT"
    );
    assert_eq!(
        PlatformServiceHub::new(PlatformKind::Web).file_dialog_api(),
        "window.showOpenFilePicker"
    );
    assert_eq!(
        PlatformServiceHub::new(PlatformKind::HarmonyOs).file_dialog_api(),
        "ohos.file.picker.DocumentViewPicker"
    );
    assert_eq!(
        PlatformServiceHub::new(PlatformKind::Headless).file_dialog_api(),
        "euv.headless.file_dialog"
    );
    let mut opts: FileDialogOptions =
        FileDialogOptions::new(FileDialogMode::OpenFiles, "Choose Image".to_string());
    let filter: FileDialogFilter = FileDialogFilter::new(
        "Images".to_string(),
        vec!["png".to_string(), "webp".to_string()],
    );
    let _: &mut FileDialogOptions = opts.set_filters(vec![filter]);
    let headless_res: FileDialogResult = mac_hub.present_file_dialog(&opts);
    assert!(headless_res.get_cancelled());
    assert_eq!(headless_res.get_native_api(), "NSOpenPanel/NSSavePanel");
    fn mock_file_dialog(req: &FileDialogOptions) -> FileDialogResult {
        FileDialogResult::new(
            vec![format!("/tmp/{}.png", req.get_title())],
            false,
            String::new(),
        )
    }
    SystemCapabilities::register_file_dialog_bridge(mock_file_dialog);
    let picked: FileDialogResult = mac_hub.present_file_dialog(&opts);
    SystemCapabilities::clear_file_dialog_bridge();
    assert!(!picked.get_cancelled());
    assert_eq!(picked.get_paths(), &["/tmp/Choose Image.png".to_string()]);
    assert_eq!(picked.get_native_api(), "NSOpenPanel/NSSavePanel");
}

#[test]
fn round9_i18n_bundle_cldr_plurals_and_rtl_layout_mirroring() {
    assert_eq!(size_of::<LayoutStyle>(), 112);
    assert_eq!(I18nBundle::normalize_tag("zh_hans_cn"), "zh-Hans-CN");
    assert_eq!(I18nBundle::normalize_tag("EN-us"), "en-US");
    assert_eq!(I18nBundle::normalize_tag("  "), "");
    assert!(I18nBundle::is_rtl_locale("ar-SA"));
    assert!(I18nBundle::is_rtl_locale("he-IL"));
    assert!(I18nBundle::is_rtl_locale("ku-Arab-IQ"));
    assert!(!I18nBundle::is_rtl_locale("en-US"));
    assert!(!I18nBundle::is_rtl_locale(""));
    assert_eq!(I18nBundle::layout_direction("fa-IR"), LayoutDirection::Rtl);
    assert_eq!(I18nBundle::layout_direction("zh-CN"), LayoutDirection::Ltr);
    assert_eq!(I18nBundle::plural_category("en", 1), PluralCategory::One);
    assert_eq!(I18nBundle::plural_category("en", 2), PluralCategory::Other);
    assert_eq!(I18nBundle::plural_category("fr", 0), PluralCategory::One);
    assert_eq!(I18nBundle::plural_category("fr", 2), PluralCategory::Other);
    assert_eq!(I18nBundle::plural_category("zh", 1), PluralCategory::Other);
    assert_eq!(I18nBundle::plural_category("ru", 1), PluralCategory::One);
    assert_eq!(I18nBundle::plural_category("ru", 3), PluralCategory::Few);
    assert_eq!(I18nBundle::plural_category("ru", 11), PluralCategory::Many);
    assert_eq!(I18nBundle::plural_category("pl", 1), PluralCategory::One);
    assert_eq!(I18nBundle::plural_category("pl", 4), PluralCategory::Few);
    assert_eq!(I18nBundle::plural_category("pl", 12), PluralCategory::Many);
    assert_eq!(I18nBundle::plural_category("ar", 0), PluralCategory::Zero);
    assert_eq!(I18nBundle::plural_category("ar", 1), PluralCategory::One);
    assert_eq!(I18nBundle::plural_category("ar", 2), PluralCategory::Two);
    assert_eq!(I18nBundle::plural_category("ar", 5), PluralCategory::Few);
    assert_eq!(I18nBundle::plural_category("ar", 25), PluralCategory::Many);
    assert_eq!(
        I18nBundle::plural_category("ar", 100),
        PluralCategory::Other
    );
    let mut bundle: I18nBundle = I18nBundle::default();
    let empty_fb: I18nBundle = I18nBundle::with_fallback(String::new());
    assert_eq!(empty_fb.get_fallback_locale(), "en");
    assert_eq!(
        bundle.fallback_chain("zh-Hans-CN"),
        vec![
            "zh-Hans-CN".to_string(),
            "zh-Hans".to_string(),
            "zh".to_string(),
            "en".to_string()
        ]
    );
    bundle.register_message("", "ignored", "x");
    bundle.register_message("en", "greeting", "Hello {name}, {missing}");
    bundle.register_message("zh-Hans", "greeting", "NiHao {name}");
    bundle.register_plural("en", "items", PluralCategory::One, "{count} item");
    bundle.register_plural("en", "items", PluralCategory::Other, "{count} items");
    bundle.register_plural("zh", "items", PluralCategory::Other, "{count} xiang");
    bundle.register_plural("", "ignored", PluralCategory::Other, "x");
    assert_eq!(bundle.message_count(), 5);
    assert_eq!(bundle.translate("zh-Hans-CN", "greeting"), "NiHao {name}");
    assert_eq!(
        bundle.translate_args("en-US", "greeting", &[("name", "Ada")]),
        "Hello Ada, {missing}"
    );
    assert_eq!(bundle.translate("fr", "unknown_key"), "unknown_key");
    assert_eq!(bundle.translate_plural("en-US", "items", 1), "1 item");
    assert_eq!(
        bundle.translate_plural("en-US", "items", 1234),
        "1,234 items"
    );
    assert_eq!(bundle.translate_plural("zh-CN", "items", 5), "5 xiang");
    assert_eq!(
        bundle.translate_plural("en", "greeting", 2),
        "Hello {name}, {missing}"
    );
    assert_eq!(
        I18nBundle::format_number("en-US", 1234567.89, 2),
        "1,234,567.89"
    );
    assert_eq!(I18nBundle::format_number("de-DE", 1234.5, 2), "1.234,50");
    assert_eq!(I18nBundle::format_number("fr-FR", -1234.5, 1), "-1 234,5");
    assert_eq!(I18nBundle::format_number("en-US", f64::NAN, 0), "0");
    assert_eq!(I18nBundle::format_currency("en-US", 99.5, "USD"), "$99.50");
    assert_eq!(
        I18nBundle::format_currency("de-DE", 1200.0, "EUR"),
        "1.200,00 €"
    );
    assert_eq!(
        I18nBundle::format_currency("ja-JP", 1500.0, "JPY"),
        "¥1,500"
    );
    assert_eq!(I18nBundle::format_currency("en-GB", 42.0, "GBP"), "£42.00");
    assert_eq!(
        I18nBundle::format_currency("ko-KR", 5000.0, "KRW"),
        "₩5,000"
    );
    assert_eq!(
        I18nBundle::format_currency("en-US", 10.0, "CHF"),
        "CHF10.00"
    );
    assert_eq!(I18nBundle::format_date("zh-CN", 2026, 12, 5), "2026-12-05");
    assert_eq!(I18nBundle::format_date("en-US", 2026, 12, 5), "12/05/2026");
    assert_eq!(I18nBundle::format_date("de-DE", 2026, 12, 5), "05.12.2026");
    assert_eq!(I18nBundle::format_date("en-GB", 2026, 12, 5), "05/12/2026");
    let mut ls: LayoutStyle = LayoutStyle::default();
    let _: &mut LayoutStyle = ls
        .set_direction(LayoutDirection::Rtl)
        .set_padding(Edges::new(0.0, 12.0, 0.0, 4.0));
    assert_eq!(ls.get_direction(), LayoutDirection::Rtl);
    assert_eq!(ls.effective_flex_direction(), FlexDirection::RowReverse);
    assert_eq!(ls.effective_horizontal_padding(), (12.0, 4.0));
    let _: &mut LayoutStyle = ls.set_flex_direction(FlexDirection::RowReverse);
    assert_eq!(ls.effective_flex_direction(), FlexDirection::Row);
    let _: &mut LayoutStyle = ls.set_flex_direction(FlexDirection::Column);
    assert_eq!(ls.effective_flex_direction(), FlexDirection::Column);
    let _: &mut LayoutStyle = ls.set_flex_direction(FlexDirection::ColumnReverse);
    assert_eq!(ls.effective_flex_direction(), FlexDirection::ColumnReverse);
    let _: &mut LayoutStyle = ls.set_direction(LayoutDirection::Ltr);
    assert_eq!(ls.effective_horizontal_padding(), (4.0, 12.0));
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut row_st: Style = Style::default();
    let _: &mut LayoutStyle = row_st
        .get_mut_layout()
        .set_display(Display::Flex)
        .set_flex_direction(FlexDirection::Row)
        .set_direction(LayoutDirection::Rtl)
        .set_width(Length::Number(400.0))
        .set_height(Length::Number(60.0));
    let rtl_row: NodeId = tree.create_node(NodeKind::View, row_st);
    tree.append_child(root, rtl_row);
    let mut c1_st: Style = Style::default();
    let _: &mut LayoutStyle = c1_st
        .get_mut_layout()
        .set_width(Length::Number(100.0))
        .set_height(Length::Number(40.0));
    let c1: NodeId = tree.create_node(NodeKind::View, c1_st);
    let c2: NodeId = tree.create_node(NodeKind::View, c1_st);
    tree.append_child(rtl_row, c1);
    tree.append_child(rtl_row, c2);
    let mut grid_st: Style = Style::default();
    let _: &mut LayoutStyle = grid_st
        .get_mut_layout()
        .set_display(Display::Grid)
        .set_grid_columns(2)
        .set_direction(LayoutDirection::Rtl)
        .set_width(Length::Number(400.0));
    let rtl_grid: NodeId = tree.create_node(NodeKind::View, grid_st);
    tree.append_child(root, rtl_grid);
    let g1: NodeId = tree.create_node(NodeKind::View, c1_st);
    let g2: NodeId = tree.create_node(NodeKind::View, c1_st);
    tree.append_child(rtl_grid, g1);
    tree.append_child(rtl_grid, g2);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(400.0, 300.0));
    let c1_x: f32 = tree
        .get_node(c1)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_x();
    let c2_x: f32 = tree
        .get_node(c2)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_x();
    assert!(c1_x > c2_x);
    let g1_x: f32 = tree
        .get_node(g1)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_x();
    let g2_x: f32 = tree
        .get_node(g2)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_x();
    assert!(g1_x > g2_x);
}

#[test]
fn round9_a11y_incremental_bridge_pacing_and_memory_trim() {
    let targets: [(PlatformKind, &str); 6] = [
        (PlatformKind::MacOs, "NSAccessibility"),
        (PlatformKind::Windows, "UIAutomation"),
        (PlatformKind::Linux, "AT-SPI2"),
        (PlatformKind::Android, "AndroidAccessibilityNodeInfo"),
        (PlatformKind::HarmonyOs, "HarmonyAccessibility"),
        (PlatformKind::Web, "WebAriaShadowTree"),
    ];
    for (plat, expected) in targets {
        assert_eq!(A11yBridgeTarget::for_platform(plat).as_str(), expected);
    }
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let txt: NodeId = tree.create_node(NodeKind::Text("Initial".to_string()), Style::default());
    tree.append_child(root, txt);
    let live: NodeId = tree.create_node(NodeKind::View, Style::default());
    tree.append_child(root, live);
    let mut sync: A11yBridgeSync = A11yBridgeSync::default();
    let full_json: String = sync.sync_scene(&tree, PlatformKind::MacOs).unwrap();
    assert!(full_json.contains("Initial"));
    assert_eq!(sync.get_full_sync_count(), 1);
    assert!(sync.sync_scene(&tree, PlatformKind::MacOs).is_none());
    assert_eq!(sync.get_skipped_noop_frames(), 1);
    if let Some(node) = tree.get_node_mut(txt) {
        let _: &mut SceneNode = node.set_kind(NodeKind::Text("Updated".to_string()));
    }
    if let Some(node) = tree.get_node_mut(live) {
        let mut lp: A11yProps = A11yProps::new(A11yRole::Alert, "Saved".to_string());
        let _: &mut A11yProps = lp.set_live_region(A11yLiveRegion::Assertive);
        let _: &mut SceneNode = node.set_a11y(Some(lp));
    }
    let extra: NodeId = tree.create_node(NodeKind::Text("Added".to_string()), Style::default());
    tree.append_child(root, extra);
    let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(live));
    let patch: String = sync.sync_scene(&tree, PlatformKind::MacOs).unwrap();
    assert!(patch.contains("NSAccessibility"));
    assert!(patch.contains("Updated"));
    assert!(patch.contains("Added"));
    assert!(patch.contains("Saved"));
    assert_eq!(sync.get_incremental_patch_count(), 1);
    assert!(sync.get_bytes_saved_vs_full() > 0);
    tree.dispose_subtree(extra);
    let remove_patch: String = sync.sync_scene(&tree, PlatformKind::Windows).unwrap();
    assert!(remove_patch.contains("UIAutomation"));
    assert!(remove_patch.contains("\"removed\":["));
    sync.reset();
    assert!(sync.sync_scene(&tree, PlatformKind::Linux).is_some());
    assert_eq!(sync.get_full_sync_count(), 2);
    assert_eq!(RefreshRateTier::Idle0Hz.hz(), 0);
    assert_eq!(RefreshRateTier::Idle0Hz.frame_budget_us(), 0);
    assert_eq!(
        RefreshRateTier::from_hz_clamped(240),
        RefreshRateTier::Ultra240Hz
    );
    assert_eq!(
        RefreshRateTier::from_hz_clamped(144),
        RefreshRateTier::Gaming144Hz
    );
    assert_eq!(
        RefreshRateTier::from_hz_clamped(120),
        RefreshRateTier::ProMotion120Hz
    );
    assert_eq!(
        RefreshRateTier::from_hz_clamped(90),
        RefreshRateTier::Smooth90Hz
    );
    assert_eq!(
        RefreshRateTier::from_hz_clamped(60),
        RefreshRateTier::Standard60Hz
    );
    assert_eq!(
        RefreshRateTier::from_hz_clamped(30),
        RefreshRateTier::PowerSaver30Hz
    );
    let mut pacer: AdaptiveRefreshController = AdaptiveRefreshController::with_hardware_max_hz(240);
    let d_active: AdaptiveRefreshDecision = pacer.evaluate(100, true, false);
    assert_eq!(d_active.get_target_tier(), RefreshRateTier::Ultra240Hz);
    assert!(d_active.get_should_render());
    assert_eq!(d_active.next_wakeup_ms(), Some(4));
    for _ in 0..PACING_OVERRUN_STEP_DOWN_COUNT {
        pacer.record_frame_time_us(6_000);
    }
    assert_eq!(pacer.get_current_tier(), RefreshRateTier::Gaming144Hz);
    for _ in 0..(PACING_HEADROOM_STEP_UP_COUNT + 8) {
        pacer.record_frame_time_us(1_500);
    }
    assert_eq!(pacer.get_current_tier(), RefreshRateTier::Ultra240Hz);
    let _: &mut AdaptiveRefreshController = pacer.set_low_power_mode(true);
    let d_lp: AdaptiveRefreshDecision = pacer.evaluate(200, true, true);
    assert_eq!(d_lp.get_target_tier(), RefreshRateTier::Standard60Hz);
    let _: &mut AdaptiveRefreshController = pacer.set_low_power_mode(false);
    pacer.notify_activity(300);
    let d_boost: AdaptiveRefreshDecision = pacer.evaluate(350, false, false);
    assert_eq!(d_boost.get_target_tier(), RefreshRateTier::Ultra240Hz);
    assert!(!d_boost.get_should_render());
    let mut settled: AdaptiveRefreshDecision = AdaptiveRefreshDecision::default();
    for step in 0..PACING_DEFAULT_IDLE_THRESHOLD_FRAMES {
        settled = pacer.evaluate(1_000 + (step as u64) * 16, false, false);
    }
    assert_eq!(settled.get_target_tier(), RefreshRateTier::Idle0Hz);
    assert_eq!(settled.next_wakeup_ms(), None);
    let d_wake: AdaptiveRefreshDecision = pacer.evaluate(2_000, true, false);
    assert_eq!(d_wake.get_target_tier(), RefreshRateTier::Ultra240Hz);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |st: &mut SceneTree| st.create_text("Cache Trim Probe".to_string(), Style::default()),
            NodeId::default(),
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
    let norm_rep: MemoryTrimReport = app.trim_memory(MemoryPressure::Normal);
    assert!(!norm_rep.get_fragment_cache_cleared());
    let warn_rep: MemoryTrimReport = app.trim_memory(MemoryPressure::Warning);
    assert!(warn_rep.get_fragment_cache_cleared());
    let crit_rep: MemoryTrimReport = app.trim_memory(MemoryPressure::Critical);
    assert!(crit_rep.get_fragment_cache_cleared());
}

#[test]
fn round10_plugin_ecosystem_semver_capabilities_and_topological_order() {
    let mut registry: EuvPluginRegistry = EuvPluginRegistry::default();
    assert!(registry.is_empty());
    assert_eq!(registry.len(), 0);
    assert!(registry.is_capability_allowed(PluginCapability::UiComponents));
    let mut reg: EuvPluginRegistry = EuvPluginRegistry::for_host_version("0.77.12".to_string());
    assert!(EuvPluginManifest::validate_plugin_id("com.acme.chart-pro").is_ok());
    assert_eq!(
        EuvPluginManifest::validate_plugin_id("   "),
        Err(PluginRegistryError::EmptyId)
    );
    assert!(EuvPluginManifest::validate_plugin_id(".bad").is_err());
    assert!(EuvPluginManifest::validate_plugin_id("bad..id").is_err());
    assert!(EuvPluginManifest::validate_plugin_id("bad id!").is_err());
    assert_eq!(
        EuvPluginManifest::normalize_semver_core("v1.2.3-rc.1"),
        Some("1.2.3".to_string())
    );
    assert_eq!(EuvPluginManifest::normalize_semver_core("1.2"), None);
    assert_eq!(EuvPluginManifest::normalize_semver_core("a.b.c"), None);
    assert_eq!(
        EuvPluginManifest::compare_semver("0.77.12", "0.77.0").unwrap(),
        VersionLevel::Greater
    );
    assert!(EuvPluginManifest::compare_semver("bad", "1.0.0").is_err());
    assert!(
        EuvPluginManifest::version_satisfies_range("0.77.12", "0.77.0", Some("0.78.0")).unwrap()
    );
    assert!(!EuvPluginManifest::version_satisfies_range("0.76.9", "0.77.0", None).unwrap());
    assert!(
        !EuvPluginManifest::version_satisfies_range("0.79.0", "0.77.0", Some("0.78.0")).unwrap()
    );
    let mut base_plugin: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.base".to_string(),
        "Base Pack".to_string(),
        "1.2.0".to_string(),
        "0.77.0".to_string(),
    );
    let _: &mut EuvPluginManifest = base_plugin
        .set_max_euv_version(Some("0.80.0".to_string()))
        .set_author("EUV Team".to_string())
        .set_description("Shared base utilities".to_string())
        .set_capabilities(vec![
            PluginCapability::UiComponents,
            PluginCapability::ThemePack,
        ])
        .set_entry_point(PLUGIN_DEFAULT_ENTRY_POINT.to_string());
    assert_eq!(base_plugin.max_euv_version_ref(), Some("0.80.0"));
    let json_text: String = base_plugin.to_json_pretty().unwrap();
    let decoded: EuvPluginManifest = EuvPluginManifest::from_json_str(&json_text).unwrap();
    assert_eq!(decoded, base_plugin);
    let report_ok: PluginCompatibilityReport = reg.validate_manifest(&base_plugin);
    assert!(report_ok.is_compatible());
    assert!(report_ok.get_issues().is_empty());
    reg.register(base_plugin.clone()).unwrap();
    assert_eq!(
        reg.register(base_plugin.clone()),
        Err(PluginRegistryError::DuplicatePlugin(
            "com.euv.base".to_string()
        ))
    );
    let mut dep_spec: PluginDependencySpec =
        PluginDependencySpec::new("com.euv.base".to_string(), "1.0.0".to_string());
    let _: &mut PluginDependencySpec = dep_spec.set_max_version(Some("2.0.0".to_string()));
    assert_eq!(dep_spec.max_version_ref(), Some("2.0.0"));
    let mut ui_plugin: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.alpha-ui".to_string(),
        "Alpha UI".to_string(),
        "1.0.0".to_string(),
        "0.77.0".to_string(),
    );
    let _: &mut EuvPluginManifest = ui_plugin
        .set_capabilities(vec![PluginCapability::DevTools])
        .set_dependencies(vec![dep_spec]);
    reg.register(ui_plugin).unwrap();
    let sorted_ids: Vec<&str> = reg
        .list_sorted()
        .into_iter()
        .map(|m: &EuvPluginManifest| m.get_id().as_str())
        .collect();
    assert_eq!(sorted_ids, vec!["com.euv.alpha-ui", "com.euv.base"]);
    assert!(reg.find("com.euv.base").is_some());
    assert!(reg.is_enabled("com.euv.base"));
    let load_order: Vec<String> = reg.resolve_load_order().unwrap();
    assert_eq!(load_order, vec!["com.euv.base", "com.euv.alpha-ui"]);
    reg.set_enabled("com.euv.base", false).unwrap();
    assert!(!reg.is_enabled("com.euv.base"));
    assert!(matches!(
        reg.resolve_load_order(),
        Err(PluginRegistryError::DependencyMissing { .. })
    ));
    reg.set_enabled("com.euv.base", true).unwrap();
    assert!(matches!(
        reg.set_enabled("com.euv.missing", true),
        Err(PluginRegistryError::NotFound(_))
    ));
    let mut bad_dep_ver: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.future-consumer".to_string(),
        "Future Consumer".to_string(),
        "1.0.0".to_string(),
        "0.77.0".to_string(),
    );
    let _: &mut EuvPluginManifest = bad_dep_ver.set_dependencies(vec![PluginDependencySpec::new(
        "com.euv.base".to_string(),
        "2.0.0".to_string(),
    )]);
    let dep_report: PluginCompatibilityReport = reg.validate_manifest(&bad_dep_ver);
    assert_eq!(
        dep_report.get_status(),
        PluginCompatibilityStatus::DependencyIncompatible
    );
    reg.register(bad_dep_ver).unwrap();
    assert!(matches!(
        reg.resolve_load_order(),
        Err(PluginRegistryError::DependencyVersionMismatch { .. })
    ));
    assert!(reg.unregister("com.euv.future-consumer"));
    assert!(!reg.unregister("com.euv.future-consumer"));
    let mut too_new_host: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.legacy".to_string(),
        "Legacy".to_string(),
        "1.0.0".to_string(),
        "0.70.0".to_string(),
    );
    let _: &mut EuvPluginManifest = too_new_host.set_max_euv_version(Some("0.75.0".to_string()));
    assert_eq!(
        reg.validate_manifest(&too_new_host).get_status(),
        PluginCompatibilityStatus::HostTooNew
    );
    assert!(matches!(
        reg.register(too_new_host),
        Err(PluginRegistryError::HostVersionMismatch { .. })
    ));
    let too_old_host: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.future".to_string(),
        "Future".to_string(),
        "1.0.0".to_string(),
        "0.99.0".to_string(),
    );
    assert_eq!(
        reg.validate_manifest(&too_old_host).get_status(),
        PluginCompatibilityStatus::HostTooOld
    );
    let bad_schema: EuvPluginManifest = EuvPluginManifest::new(
        99,
        "".to_string(),
        "Bad".to_string(),
        "invalid".to_string(),
        "invalid".to_string(),
    );
    let bad_rep: PluginCompatibilityReport = reg.validate_manifest(&bad_schema);
    assert_eq!(
        bad_rep.get_status(),
        PluginCompatibilityStatus::InvalidManifest
    );
    assert!(!bad_rep.get_issues().is_empty());
    let mut bad_schema_id: EuvPluginManifest = EuvPluginManifest::new(
        99,
        "com.euv.bad-schema".to_string(),
        "Bad Schema".to_string(),
        "1.0.0".to_string(),
        "0.77.0".to_string(),
    );
    assert_eq!(
        reg.register(bad_schema_id.clone()),
        Err(PluginRegistryError::UnsupportedSchema(99))
    );
    let _: &mut EuvPluginManifest = bad_schema_id
        .set_schema_version(PLUGIN_MANIFEST_SCHEMA_V1)
        .set_version("not-semver".to_string());
    assert!(matches!(
        reg.register(bad_schema_id),
        Err(PluginRegistryError::InvalidVersion(_))
    ));
    reg.set_allowed_capabilities([PluginCapability::UiComponents]);
    assert!(!reg.is_capability_allowed(PluginCapability::NetworkAccess));
    let mut net_plugin: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.net".to_string(),
        "Net".to_string(),
        "1.0.0".to_string(),
        "0.77.0".to_string(),
    );
    let _: &mut EuvPluginManifest =
        net_plugin.set_capabilities(vec![PluginCapability::NetworkAccess]);
    assert_eq!(
        reg.validate_manifest(&net_plugin).get_status(),
        PluginCompatibilityStatus::CapabilityDenied
    );
    assert!(matches!(
        reg.register(net_plugin),
        Err(PluginRegistryError::CapabilityDenied { .. })
    ));
    let mut cyc_reg: EuvPluginRegistry = EuvPluginRegistry::for_host_version("0.77.12".to_string());
    let mut cyc_a: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.cyc-a".to_string(),
        "A".to_string(),
        "1.0.0".to_string(),
        "0.77.0".to_string(),
    );
    let _: &mut EuvPluginManifest = cyc_a.set_dependencies(vec![PluginDependencySpec::new(
        "com.euv.cyc-b".to_string(),
        "1.0.0".to_string(),
    )]);
    let mut cyc_b: EuvPluginManifest = EuvPluginManifest::new(
        PLUGIN_MANIFEST_SCHEMA_V1,
        "com.euv.cyc-b".to_string(),
        "B".to_string(),
        "1.0.0".to_string(),
        "0.77.0".to_string(),
    );
    let _: &mut EuvPluginManifest = cyc_b.set_dependencies(vec![PluginDependencySpec::new(
        "com.euv.cyc-a".to_string(),
        "1.0.0".to_string(),
    )]);
    cyc_reg.register(cyc_a).unwrap();
    cyc_reg.register(cyc_b).unwrap();
    let cyc_err: PluginRegistryError = cyc_reg.resolve_load_order().unwrap_err();
    assert!(matches!(cyc_err, PluginRegistryError::DependencyCycle(_)));
    assert!(cyc_err.to_string().contains("cyclic"));
    let _: &mut EuvPluginRegistry = registry.set_max_plugins(0);
    assert_eq!(
        registry.register(base_plugin),
        Err(PluginRegistryError::CapacityExceeded(0))
    );
    for err in [
        PluginRegistryError::EmptyId,
        PluginRegistryError::InvalidId("x".to_string()),
        PluginRegistryError::UnsupportedSchema(2),
        PluginRegistryError::InvalidVersion("x".to_string()),
        PluginRegistryError::DuplicatePlugin("x".to_string()),
        PluginRegistryError::HostVersionMismatch {
            plugin_id: "x".to_string(),
            host_version: "0.77.12".to_string(),
            min_euv_version: "0.99.0".to_string(),
            max_euv_version: None,
        },
        PluginRegistryError::CapabilityDenied {
            plugin_id: "x".to_string(),
            capability: PluginCapability::NetworkAccess,
        },
        PluginRegistryError::DependencyMissing {
            plugin_id: "a".to_string(),
            dependency_id: "b".to_string(),
        },
        PluginRegistryError::DependencyVersionMismatch {
            plugin_id: "a".to_string(),
            dependency_id: "b".to_string(),
            installed_version: "1.0.0".to_string(),
            min_version: "2.0.0".to_string(),
        },
        PluginRegistryError::NotFound("x".to_string()),
        PluginRegistryError::CapacityExceeded(1),
    ] {
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn round10_guest_abi_v2_ime_haptic_disabled_cursor_and_ancestor_text_selection() {
    for style in [
        HapticStyle::Light,
        HapticStyle::Medium,
        HapticStyle::Heavy,
        HapticStyle::Selection,
        HapticStyle::Success,
        HapticStyle::Warning,
        HapticStyle::Error,
    ] {
        let code: u32 = AppGuestHostBridge::haptic_style_to_code(style);
        let mut bridge: AppGuestHostBridge = AppGuestHostBridge::new();
        bridge.haptic(code);
    }
    let mut bridge: AppGuestHostBridge = AppGuestHostBridge::new();
    bridge.haptic(99);
    let action_bytes: Vec<u8> = AppGuestHostBridge::encode_native_action_command(
        NATIVE_ACTION_IME,
        IME_ACTION_SHOW,
        "10,20,240,40",
    );
    assert_eq!(
        AppGuestHostBridge::decode_native_action_command(&action_bytes),
        Some((
            NATIVE_ACTION_IME.to_string(),
            IME_ACTION_SHOW.to_string(),
            "10,20,240,40".to_string(),
        ))
    );
    assert_eq!(AppGuestHostBridge::decode_native_action_command(&[]), None);
    assert_eq!(
        AppGuestHostBridge::decode_native_action_command(&[0xFF, 0, 0, 0, 0]),
        None
    );
    let empty_kind_bytes: Vec<u8> = AppGuestHostBridge::encode_native_action_command("", "a", "b");
    assert_eq!(
        AppGuestHostBridge::decode_native_action_command(&empty_kind_bytes),
        None
    );
    bridge.push_window_command(&action_bytes);
    let ime_ctx_bytes: Vec<u8> =
        AppGuestHostBridge::encode_ime_context_command("hello world", 2, 5);
    assert_eq!(
        AppGuestHostBridge::decode_ime_context_command(&ime_ctx_bytes),
        Some(("hello world".to_string(), 2, 5))
    );
    assert_eq!(AppGuestHostBridge::decode_ime_context_command(&[]), None);
    assert_eq!(
        AppGuestHostBridge::decode_ime_context_command(&[APP_GUEST_WIN_CMD_IME_CONTEXT, 1, 2]),
        None
    );
    bridge.push_window_command(&ime_ctx_bytes);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let inner_clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let inner_clicks_cb: Rc<Cell<usize>> = Rc::clone(&inner_clicks);
    let ancestor_downs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let ancestor_downs_cb: Rc<Cell<usize>> = Rc::clone(&ancestor_downs);
    let mut text_node_id: NodeId = NodeId::default();
    let mut inner_btn_id: NodeId = NodeId::default();
    let mut dis_btn_id: NodeId = NodeId::default();
    let mut dis_input_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let mut root_st: Style = Style::default();
        let _: &mut LayoutStyle = root_st
            .get_mut_layout()
            .set_width(Length::Number(640.0))
            .set_height(Length::Number(480.0))
            .set_flex_direction(FlexDirection::Column)
            .set_row_gap(8.0);
        let root: NodeId = ctx.view(root_st);
        ctx.on_pointer_down(root, move |_: &Event| {
            ancestor_downs_cb.set(ancestor_downs_cb.get() + 1);
        });
        let mut bubble_st: Style = Style::default();
        let _: &mut LayoutStyle = bubble_st
            .get_mut_layout()
            .set_width(Length::Number(320.0))
            .set_padding(Edges::all(8.0))
            .set_flex_direction(FlexDirection::Column)
            .set_row_gap(8.0);
        let _: &mut TextStyle = bubble_st
            .get_mut_text()
            .set_text_select(Some(TextSelectMode::SelectAndCopy));
        let bubble: NodeId = ctx.view(bubble_st);
        let mut txt_st: Style = Style::default();
        let _: &mut TextStyle = txt_st.get_mut_text().set_font_size(16.0);
        let txt: NodeId = ctx.text("Selectable Alpha Beta".to_string(), txt_st);
        text_node_id = txt;
        let mut inner_st: Style = Style::default();
        let _: &mut LayoutStyle = inner_st
            .get_mut_layout()
            .set_width(Length::Number(120.0))
            .set_height(Length::Number(32.0));
        let _: &mut PaintStyle = inner_st.get_mut_paint().set_cursor(CursorIcon::Pointer);
        let inner_btn: NodeId = ctx.view(inner_st);
        inner_btn_id = inner_btn;
        ctx.on_click(inner_btn, move |_: &Event| {
            inner_clicks_cb.set(inner_clicks_cb.get() + 1);
        });
        let mut dis_st: Style = Style::default();
        let _: &mut LayoutStyle = dis_st
            .get_mut_layout()
            .set_width(Length::Number(120.0))
            .set_height(Length::Number(32.0));
        let _: &mut PaintStyle = dis_st
            .get_mut_paint()
            .set_background(Some(Color::rgb(52, 104, 204)))
            .set_cursor(CursorIcon::Pointer);
        let dis_btn: NodeId = ctx.view(dis_st);
        dis_btn_id = dis_btn;
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(dis_btn) {
                let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, "Disabled".to_string());
                let _: &mut A11yProps = a11y.set_disabled(true);
                let _: &mut SceneNode = node.set_a11y(Some(a11y));
            }
        });
        let mut inp_st: Style = Style::default();
        let _: &mut LayoutStyle = inp_st
            .get_mut_layout()
            .set_width(Length::Number(160.0))
            .set_height(Length::Number(32.0));
        let mut inp_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = inp_state.set_disabled(true);
        let dis_inp: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| tree.create_node(NodeKind::Input(inp_state), inp_st),
            NodeId::default(),
        );
        dis_input_id = dis_inp;
        ctx.append(bubble, txt);
        ctx.append(bubble, inner_btn);
        ctx.append(root, bubble);
        ctx.append(root, dis_btn);
        ctx.append(root, dis_inp);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (txt_box, inner_box, dis_btn_box, dis_inp_box): (Rect, Rect, Rect, Rect) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                (
                    tree.get_node(text_node_id)
                        .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                        .unwrap_or_default(),
                    tree.get_node(inner_btn_id)
                        .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                        .unwrap_or_default(),
                    tree.get_node(dis_btn_id)
                        .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                        .unwrap_or_default(),
                    tree.get_node(dis_input_id)
                        .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                        .unwrap_or_default(),
                )
            },
            (
                Rect::default(),
                Rect::default(),
                Rect::default(),
                Rect::default(),
            ),
        );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            dis_btn_box.get_x() + dis_btn_box.get_width() * 0.5,
            dis_btn_box.get_y() + dis_btn_box.get_height() * 0.5,
        ),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_last_cursor(), CursorIcon::NotAllowed);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            dis_inp_box.get_x() + dis_inp_box.get_width() * 0.5,
            dis_inp_box.get_y() + dis_inp_box.get_height() * 0.5,
        ),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_last_cursor(), CursorIcon::NotAllowed);
    let start_pt: Point = Point::new(
        txt_box.get_x() + 2.0,
        txt_box.get_y() + txt_box.get_height() * 0.5,
    );
    let end_pt: Point = Point::new(
        txt_box.get_x() + txt_box.get_width() - 2.0,
        txt_box.get_y() + txt_box.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            start_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            end_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            end_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let selected: String = app.get_scene().with_read(
        |tree: &SceneTree| tree.get_selected_text().unwrap_or_default(),
        String::new(),
    );
    assert!(!selected.is_empty());
    let btn_pt: Point = Point::new(
        inner_box.get_x() + inner_box.get_width() * 0.5,
        inner_box.get_y() + inner_box.get_height() * 0.5,
    );
    let btn_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        btn_pt,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, btn_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, btn_ev));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(inner_clicks.get(), 1);
    assert!(ancestor_downs.get() >= 1);
}

fn build_a11y_reconcile_fixture(
    a1_label: &str,
    a1_value: &str,
    a1_focused: bool,
    a1_role: A11yRole,
    include_a2: bool,
) -> A11yTree {
    let root_id: NodeId = NodeId::new(1, 1);
    let branch_a_id: NodeId = NodeId::new(2, 1);
    let branch_b_id: NodeId = NodeId::new(3, 1);
    let leaf_a1_id: NodeId = NodeId::new(4, 1);
    let leaf_b1_id: NodeId = NodeId::new(5, 1);
    let leaf_a2_id: NodeId = NodeId::new(6, 1);
    let bounds: Rect = Rect::new(0.0, 0.0, 100.0, 32.0);
    let mut a1_props: A11yProps = A11yProps::new(a1_role, a1_label.to_string());
    let _: &mut A11yProps = a1_props.set_value(a1_value.to_string());
    let mut branch_a_children: Vec<NodeId> = vec![leaf_a1_id];
    if include_a2 {
        branch_a_children.push(leaf_a2_id);
    }
    let mut nodes: Vec<A11yNode> = vec![
        A11yNode::new(
            root_id,
            A11yProps::new(A11yRole::Window, "Root".to_string()),
            bounds,
            false,
            vec![branch_a_id, branch_b_id],
        ),
        A11yNode::new(
            branch_a_id,
            A11yProps::new(A11yRole::Group, "Branch A".to_string()),
            bounds,
            false,
            branch_a_children,
        ),
        A11yNode::new(leaf_a1_id, a1_props, bounds, a1_focused, Vec::new()),
    ];
    if include_a2 {
        nodes.push(A11yNode::new(
            leaf_a2_id,
            A11yProps::new(A11yRole::TextInput, "Filter".to_string()),
            bounds,
            false,
            Vec::new(),
        ));
    }
    nodes.push(A11yNode::new(
        branch_b_id,
        A11yProps::new(A11yRole::Group, "Branch B".to_string()),
        bounds,
        false,
        vec![leaf_b1_id],
    ));
    nodes.push(A11yNode::new(
        leaf_b1_id,
        A11yProps::new(A11yRole::Button, "Sibling Action".to_string()),
        bounds,
        false,
        Vec::new(),
    ));
    A11yTree::new(
        root_id,
        nodes,
        if a1_focused { Some(leaf_a1_id) } else { None },
    )
}

#[test]
fn a11y_dom_reconcile_plan_handles_initial_noop_leaf_patch_tag_change_and_isolated_siblings() {
    let root_id: NodeId = NodeId::new(1, 1);
    let branch_a_id: NodeId = NodeId::new(2, 1);
    let branch_b_id: NodeId = NodeId::new(3, 1);
    let leaf_a1_id: NodeId = NodeId::new(4, 1);
    let leaf_b1_id: NodeId = NodeId::new(5, 1);
    let leaf_a2_id: NodeId = NodeId::new(6, 1);
    let tree_v1: A11yTree =
        build_a11y_reconcile_fixture("Ready", "v1", false, A11yRole::Group, false);
    let mut mounted: HashMap<NodeId, A11yDomTag> = HashMap::new();
    let init_diff: A11yTreeDiff = A11yTree::diff(None, &tree_v1);
    let init_plan: A11yDomReconcilePlan = tree_v1.plan_dom_reconcile(&init_diff, &mounted, false);
    assert!(init_plan.get_remove().is_empty());
    assert!(init_plan.get_patch_in_place().is_empty());
    assert_eq!(init_plan.get_create().len(), 5);
    assert!(init_plan.get_reorder_parents().contains(&None));
    assert!(init_plan.get_reorder_parents().contains(&Some(root_id)));
    assert!(init_plan.get_reorder_parents().contains(&Some(branch_a_id)));
    assert!(init_plan.get_reorder_parents().contains(&Some(branch_b_id)));
    for node in tree_v1.get_nodes().iter() {
        let _: Option<A11yDomTag> = mounted.insert(
            node.get_id(),
            A11yDomTag::from_role(node.get_props().get_role()),
        );
    }
    assert_eq!(mounted.get(&leaf_a1_id), Some(&A11yDomTag::Div));
    assert_eq!(mounted.get(&leaf_b1_id), Some(&A11yDomTag::Button));
    let noop_diff: A11yTreeDiff = A11yTree::diff(Some(&tree_v1), &tree_v1);
    let noop_plan: A11yDomReconcilePlan = tree_v1.plan_dom_reconcile(&noop_diff, &mounted, true);
    assert!(noop_plan.is_noop());
    let tree_v2: A11yTree =
        build_a11y_reconcile_fixture("Updated", "v2", true, A11yRole::Group, false);
    let leaf_diff: A11yTreeDiff = A11yTree::diff(Some(&tree_v1), &tree_v2);
    let leaf_plan: A11yDomReconcilePlan = tree_v2.plan_dom_reconcile(&leaf_diff, &mounted, true);
    assert_eq!(leaf_plan.get_patch_in_place(), &vec![leaf_a1_id]);
    assert!(leaf_plan.get_create().is_empty());
    assert!(leaf_plan.get_remove().is_empty());
    assert!(leaf_plan.get_reorder_parents().is_empty());
    let tree_v3: A11yTree =
        build_a11y_reconcile_fixture("Updated", "v2", true, A11yRole::Button, false);
    let tag_diff: A11yTreeDiff = A11yTree::diff(Some(&tree_v2), &tree_v3);
    let tag_plan: A11yDomReconcilePlan = tree_v3.plan_dom_reconcile(&tag_diff, &mounted, true);
    assert_eq!(tag_plan.get_remove(), &vec![leaf_a1_id]);
    assert_eq!(tag_plan.get_create(), &vec![leaf_a1_id]);
    assert!(tag_plan.get_patch_in_place().is_empty());
    assert_eq!(tag_plan.get_reorder_parents(), &vec![Some(branch_a_id)]);
    let _: Option<A11yDomTag> = mounted.insert(leaf_a1_id, A11yDomTag::Button);
    let tree_v4: A11yTree =
        build_a11y_reconcile_fixture("Updated", "v2", true, A11yRole::Button, true);
    let ins_diff: A11yTreeDiff = A11yTree::diff(Some(&tree_v3), &tree_v4);
    let ins_plan: A11yDomReconcilePlan = tree_v4.plan_dom_reconcile(&ins_diff, &mounted, true);
    assert!(ins_plan.get_remove().is_empty());
    assert_eq!(ins_plan.get_create(), &vec![leaf_a2_id]);
    assert_eq!(ins_plan.get_patch_in_place(), &vec![branch_a_id]);
    assert_eq!(ins_plan.get_reorder_parents(), &vec![Some(branch_a_id)]);
    assert!(!ins_plan.get_create().contains(&branch_b_id));
    assert!(!ins_plan.get_patch_in_place().contains(&branch_b_id));
    assert!(!ins_plan.get_patch_in_place().contains(&leaf_b1_id));
    assert!(!ins_plan.get_reorder_parents().contains(&Some(branch_b_id)));
    let _: Option<A11yDomTag> = mounted.insert(leaf_a2_id, A11yDomTag::Input);
    let rem_diff: A11yTreeDiff = A11yTree::diff(Some(&tree_v4), &tree_v3);
    let rem_plan: A11yDomReconcilePlan = tree_v3.plan_dom_reconcile(&rem_diff, &mounted, true);
    assert_eq!(rem_plan.get_remove(), &vec![leaf_a2_id]);
    assert!(rem_plan.get_create().is_empty());
    assert_eq!(rem_plan.get_patch_in_place(), &vec![branch_a_id]);
    assert_eq!(rem_plan.get_reorder_parents(), &vec![Some(branch_a_id)]);
    assert!(!rem_plan.get_remove().contains(&branch_b_id));
    assert!(!rem_plan.get_patch_in_place().contains(&branch_b_id));
    assert!(!rem_plan.get_patch_in_place().contains(&leaf_b1_id));
    assert!(!rem_plan.get_reorder_parents().contains(&Some(branch_b_id)));
}

#[test]
fn a11y_dom_reconcile_plan_covers_reinit_stale_mounted_added_existing_and_unmounted_updates() {
    let root_id: NodeId = NodeId::new(1, 1);
    let branch_a_id: NodeId = NodeId::new(2, 1);
    let branch_b_id: NodeId = NodeId::new(3, 1);
    let leaf_a1_id: NodeId = NodeId::new(4, 1);
    let leaf_b1_id: NodeId = NodeId::new(5, 1);
    let stale_id: NodeId = NodeId::new(99, 1);
    let ghost_id: NodeId = NodeId::new(100, 1);
    let tree_v1: A11yTree =
        build_a11y_reconcile_fixture("Ready", "v1", false, A11yRole::Group, false);
    let mut pre_mounted: HashMap<NodeId, A11yDomTag> = HashMap::new();
    let _: Option<A11yDomTag> = pre_mounted.insert(root_id, A11yDomTag::Div);
    let _: Option<A11yDomTag> = pre_mounted.insert(leaf_a1_id, A11yDomTag::Button);
    let _: Option<A11yDomTag> = pre_mounted.insert(stale_id, A11yDomTag::Div);
    let init_diff: A11yTreeDiff = A11yTree::diff(None, &tree_v1);
    let reinit_plan: A11yDomReconcilePlan =
        tree_v1.plan_dom_reconcile(&init_diff, &pre_mounted, false);
    assert!(reinit_plan.get_remove().contains(&stale_id));
    assert!(reinit_plan.get_remove().contains(&leaf_a1_id));
    assert!(reinit_plan.get_patch_in_place().contains(&root_id));
    assert!(reinit_plan.get_create().contains(&leaf_a1_id));
    assert!(reinit_plan.get_create().contains(&branch_a_id));
    let mut mounted: HashMap<NodeId, A11yDomTag> = HashMap::new();
    let _: Option<A11yDomTag> = mounted.insert(root_id, A11yDomTag::Div);
    let _: Option<A11yDomTag> = mounted.insert(branch_a_id, A11yDomTag::Button);
    let _: Option<A11yDomTag> = mounted.insert(branch_b_id, A11yDomTag::Button);
    let _: Option<A11yDomTag> = mounted.insert(leaf_a1_id, A11yDomTag::Div);
    let _: Option<A11yDomTag> = mounted.insert(stale_id, A11yDomTag::Div);
    let bounds: Rect = Rect::new(0.0, 0.0, 100.0, 32.0);
    let ghost_node: A11yNode = A11yNode::new(
        ghost_id,
        A11yProps::new(A11yRole::Group, "Ghost".to_string()),
        bounds,
        false,
        Vec::new(),
    );
    let branch_a_node: A11yNode = tree_v1
        .get_nodes()
        .iter()
        .find(|n: &&A11yNode| n.get_id() == branch_a_id)
        .unwrap()
        .clone();
    let branch_b_node: A11yNode = tree_v1
        .get_nodes()
        .iter()
        .find(|n: &&A11yNode| n.get_id() == branch_b_id)
        .unwrap()
        .clone();
    let leaf_a1_node: A11yNode = tree_v1
        .get_nodes()
        .iter()
        .find(|n: &&A11yNode| n.get_id() == leaf_a1_id)
        .unwrap()
        .clone();
    let leaf_b1_node: A11yNode = tree_v1
        .get_nodes()
        .iter()
        .find(|n: &&A11yNode| n.get_id() == leaf_b1_id)
        .unwrap()
        .clone();
    let mut custom_diff: A11yTreeDiff = A11yTreeDiff::default();
    let _: &mut A11yTreeDiff = custom_diff
        .set_removed(vec![stale_id, root_id])
        .set_added(vec![
            ghost_node.clone(),
            leaf_a1_node,
            branch_a_node.clone(),
        ])
        .set_updated(vec![branch_a_node, ghost_node, branch_b_node, leaf_b1_node]);
    let inc_plan: A11yDomReconcilePlan = tree_v1.plan_dom_reconcile(&custom_diff, &mounted, true);
    assert!(inc_plan.get_remove().contains(&stale_id));
    assert!(!inc_plan.get_remove().contains(&root_id));
    assert!(inc_plan.get_remove().contains(&branch_a_id));
    assert!(inc_plan.get_remove().contains(&branch_b_id));
    assert!(inc_plan.get_create().contains(&branch_a_id));
    assert!(inc_plan.get_create().contains(&branch_b_id));
    assert!(inc_plan.get_create().contains(&leaf_b1_id));
    assert!(inc_plan.get_patch_in_place().contains(&leaf_a1_id));
    assert!(inc_plan.get_reorder_parents().contains(&Some(branch_a_id)));
    assert!(inc_plan.get_reorder_parents().contains(&Some(branch_b_id)));
    let _: Option<A11yDomTag> = mounted.remove(&branch_b_id);
    let mut unmounted_parent_diff: A11yTreeDiff = A11yTreeDiff::default();
    let _: &mut A11yTreeDiff = unmounted_parent_diff.set_updated(vec![
        tree_v1
            .get_nodes()
            .iter()
            .find(|n: &&A11yNode| n.get_id() == branch_b_id)
            .unwrap()
            .clone(),
    ]);
    let unmounted_plan: A11yDomReconcilePlan =
        tree_v1.plan_dom_reconcile(&unmounted_parent_diff, &mounted, true);
    assert!(unmounted_plan.get_create().contains(&branch_b_id));
    assert!(
        unmounted_plan
            .get_reorder_parents()
            .contains(&Some(branch_b_id))
    );
    assert!(!unmounted_plan.is_noop());
    assert!(!reinit_plan.is_noop());
    assert!(!inc_plan.is_noop());
    let patch_only: A11yDomReconcilePlan = A11yDomReconcilePlan {
        patch_in_place: vec![root_id],
        ..A11yDomReconcilePlan::default()
    };
    assert!(!patch_only.is_noop());
    let reorder_only: A11yDomReconcilePlan = A11yDomReconcilePlan {
        reorder_parents: vec![None],
        ..A11yDomReconcilePlan::default()
    };
    assert!(!reorder_only.is_noop());
    let empty_tree: A11yTree = A11yTree::default();
    let empty_mounted: HashMap<NodeId, A11yDomTag> = HashMap::new();
    let empty_diff: A11yTreeDiff = A11yTreeDiff::default();
    let empty_reinit: A11yDomReconcilePlan =
        empty_tree.plan_dom_reconcile(&empty_diff, &empty_mounted, false);
    assert!(empty_reinit.is_noop());
    let input_id: NodeId = NodeId::new(11, 1);
    let child_id: NodeId = NodeId::new(12, 1);
    let dangling_id: NodeId = NodeId::new(13, 1);
    let input_node: A11yNode = A11yNode::new(
        input_id,
        A11yProps::new(A11yRole::TextInput, "Input".to_string()),
        bounds,
        false,
        vec![child_id],
    );
    let dup_group_node: A11yNode = A11yNode::new(
        child_id,
        A11yProps::new(A11yRole::Group, "Group".to_string()),
        bounds,
        false,
        vec![child_id, dangling_id],
    );
    let edge_tree: A11yTree = A11yTree::new(
        child_id,
        vec![
            dup_group_node.clone(),
            dup_group_node.clone(),
            input_node.clone(),
            input_node.clone(),
        ],
        None,
    );
    let mut edge_mounted: HashMap<NodeId, A11yDomTag> = HashMap::new();
    let _: Option<A11yDomTag> = edge_mounted.insert(child_id, A11yDomTag::Div);
    let edge_reinit: A11yDomReconcilePlan =
        edge_tree.plan_dom_reconcile(&empty_diff, &edge_mounted, false);
    assert_eq!(edge_reinit.get_patch_in_place(), &vec![child_id]);
    assert_eq!(edge_reinit.get_create(), &vec![input_id]);
    assert!(!edge_reinit.get_reorder_parents().contains(&Some(input_id)));
    let _: Option<A11yDomTag> = edge_mounted.insert(stale_id, A11yDomTag::Div);
    let mut rem_only_diff: A11yTreeDiff = A11yTreeDiff::default();
    let _: &mut A11yTreeDiff = rem_only_diff.set_removed(vec![stale_id, stale_id, ghost_id]);
    let rem_only_plan: A11yDomReconcilePlan =
        edge_tree.plan_dom_reconcile(&rem_only_diff, &edge_mounted, true);
    assert_eq!(rem_only_plan.get_remove(), &vec![stale_id]);
    let mut dup_inc_diff: A11yTreeDiff = A11yTreeDiff::default();
    let _: &mut A11yTreeDiff = dup_inc_diff
        .set_added(vec![
            dup_group_node.clone(),
            dup_group_node.clone(),
            input_node.clone(),
            input_node.clone(),
        ])
        .set_updated(vec![dup_group_node.clone(), dup_group_node]);
    let dup_inc_plan: A11yDomReconcilePlan =
        edge_tree.plan_dom_reconcile(&dup_inc_diff, &edge_mounted, true);
    assert_eq!(dup_inc_plan.get_patch_in_place(), &vec![child_id]);
    assert_eq!(dup_inc_plan.get_create(), &vec![input_id]);
    let mut input_upd_mounted: HashMap<NodeId, A11yDomTag> = HashMap::new();
    let _: Option<A11yDomTag> = input_upd_mounted.insert(input_id, A11yDomTag::Input);
    let mut input_upd_diff: A11yTreeDiff = A11yTreeDiff::default();
    let _: &mut A11yTreeDiff = input_upd_diff.set_updated(vec![input_node.clone(), input_node]);
    let input_same_plan: A11yDomReconcilePlan =
        edge_tree.plan_dom_reconcile(&input_upd_diff, &input_upd_mounted, true);
    assert_eq!(input_same_plan.get_patch_in_place(), &vec![input_id]);
    assert!(input_same_plan.get_reorder_parents().is_empty());
    let _: Option<A11yDomTag> = input_upd_mounted.insert(input_id, A11yDomTag::Div);
    let input_swap_plan: A11yDomReconcilePlan =
        edge_tree.plan_dom_reconcile(&input_upd_diff, &input_upd_mounted, true);
    assert_eq!(input_swap_plan.get_remove(), &vec![input_id]);
    assert_eq!(input_swap_plan.get_create(), &vec![input_id]);
    let empty_m2: HashMap<NodeId, A11yDomTag> = HashMap::new();
    let input_miss_plan: A11yDomReconcilePlan =
        edge_tree.plan_dom_reconcile(&input_upd_diff, &empty_m2, true);
    assert_eq!(input_miss_plan.get_create(), &vec![input_id]);
}
