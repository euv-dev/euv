use super::*;

fn find_label_center(app: &App, label: &str) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() || node.get_style().get_layout().get_display() == Display::None
                {
                    continue;
                }
                if let NodeKind::Text(text) = node.get_kind()
                    && text.as_str() == label
                {
                    let rect_bounds: Rect = node.get_layout_box().get_bounds();
                    if rect_bounds.get_width() > 0.0 && rect_bounds.get_height() > 0.0 {
                        return Point::new(
                            rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                            rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                        );
                    }
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    )
}

fn click_text(app: &mut App, label: &str) -> FrameStats {
    let point_coords: Point = find_label_center(app, label);
    assert!(
        point_coords.get_x() >= 0.0 && point_coords.get_y() >= 0.0,
        "expected visible dynamic label `{label}`"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let cursor_point: PointerEvent =
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, cursor_point));
    app.step_frame().unwrap()
}

fn make_headless_app() -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).unwrap()
}

#[test]
fn component_level_dynamic_update_is_surgical_preserves_siblings_and_rolls_back() {
    reset_reactive_runtime();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let sibling_state: Signal<i32> = Signal::new(42);
    let mounts_a: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let mounts_b: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let mounts_a_fb: Rc<Cell<u32>> = mounts_a.clone();
    let mounts_b_fb: Rc<Cell<u32>> = mounts_b.clone();
    let captured_actions: Rc<RefCell<Vec<DynamicActionEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let captured_c: Rc<RefCell<Vec<DynamicActionEvent>>> = captured_actions.clone();
    hub.on_action(move |ui_event: &DynamicActionEvent| {
        if let Ok(mut list) = captured_c.try_borrow_mut() {
            list.push(ui_event.clone());
        }
    });
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .padding(Edges::all(12.0))
                .gap(8.0),
        );
        let slot_a: NodeId = DynamicComponentSlot::new(
            "slot_a".to_string(),
            Rc::new(move || {
                mounts_a_fb.set(mounts_a_fb.get() + 1);
                let mut ui_context: Context = current_context();
                ui_context.text("Fallback A".to_string(), Style::default().font_size(14.0))
            }),
        )
        .mount();
        let slot_b: NodeId = DynamicComponentSlot::new(
            "slot_b".to_string(),
            Rc::new(move || {
                mounts_b_fb.set(mounts_b_fb.get() + 1);
                let mut active_context: Context = current_context();
                active_context.text("Fallback B".to_string(), Style::default().font_size(14.0))
            }),
        )
        .mount();
        let sib: NodeId = ctx.reactive_text(Style::default().font_size(13.0), move || {
            format!("Sibling={}", sibling_state.get())
        });
        ctx.append(root, slot_a);
        ctx.append(root, slot_b);
        ctx.append(root, sib);
        root
    });
    let f0: FrameStats = app.step_frame().unwrap();
    assert_ne!(f0.get_frame_hash(), 0);
    assert_eq!(mounts_a.get(), 1);
    assert_eq!(mounts_b.get(), 1);
    let mut btn_spec: DynamicNodeSpec =
        DynamicNodeSpec::button("Upgrade Pro".to_string(), "upgrade_pro".to_string());
    btn_spec.set_payload("tier-1".to_string());
    let spec_v1: DynamicNodeSpec = DynamicNodeSpec::card("Banner v1".to_string())
        .child(DynamicNodeSpec::badge("LIVE".to_string()))
        .child(btn_spec);
    let mut upd_v1: DynamicComponentUpdate =
        DynamicComponentUpdate::new("slot_a".to_string(), 1, spec_v1);
    upd_v1.sign();
    let json_v1: String = upd_v1.to_json().unwrap();
    let applied_v1: u64 = hub.apply_component_json(&json_v1).unwrap();
    assert_eq!(applied_v1, 1);
    let f1: FrameStats = app.step_frame().unwrap();
    assert_ne!(f1.get_frame_hash(), f0.get_frame_hash());
    assert_eq!(mounts_b.get(), 1);
    assert_eq!(sibling_state.get_untracked(), 42);
    let _: FrameStats = click_text(&mut app, "Upgrade Pro");
    let count_actions: usize = captured_actions
        .try_borrow()
        .map(|line_item: Ref<'_, Vec<DynamicActionEvent>>| line_item.len())
        .unwrap_or(0);
    assert_eq!(count_actions, 1);
    let last: DynamicActionEvent = hub.last_action().get_untracked().unwrap();
    assert_eq!(last.get_source_id().as_str(), "slot_a");
    assert_eq!(last.get_action().as_str(), "upgrade_pro");
    assert_eq!(last.get_payload().as_str(), "tier-1");
    let applied_v2: u64 = hub
        .swap_component_builder("slot_a".to_string(), 2, || {
            let mut char_item: Context = current_context();
            char_item.text(
                "Native Hot-Swap v2".to_string(),
                Style::default().font_size(16.0).color(Color::hex(0x059669)),
            )
        })
        .unwrap();
    assert_eq!(applied_v2, 2);
    assert_eq!(hub.component_history_len("slot_a"), 2);
    let f2: FrameStats = app.step_frame().unwrap();
    assert_ne!(f2.get_frame_hash(), f1.get_frame_hash());
    assert_eq!(mounts_b.get(), 1);
    let rb1: u64 = hub.rollback_component("slot_a").unwrap();
    assert_eq!(rb1, 1);
    let f_rb1: FrameStats = app.step_frame().unwrap();
    assert_eq!(f_rb1.get_frame_hash(), f1.get_frame_hash());
    let rb0: u64 = hub.rollback_component("slot_a").unwrap();
    assert_eq!(rb0, 0);
    let f_rb0: FrameStats = app.step_frame().unwrap();
    assert_eq!(f_rb0.get_frame_hash(), f0.get_frame_hash());
    assert_eq!(mounts_b.get(), 1);
    assert!(matches!(
        hub.rollback_component("slot_a"),
        Err(DynamicUpdateError::NoHistoryToRollback(_))
    ));
}

#[test]
fn page_level_dynamic_update_swaps_active_page_and_injects_new_runtime_routes() {
    reset_reactive_runtime();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let mut router: Router = Router::at("/home".to_string());
    let route_sig: Signal<String> = router.get_current();
    let _: NodeId = app.mount(move || {
        DynamicPageOutlet::new(
            route_sig,
            Rc::new(|path: &str| {
                let mut ui_context: Context = current_context();
                ui_context.text(
                    format!("Compiled Fallback Route: {path}"),
                    Style::default().font_size(15.0),
                )
            }),
        )
        .mount()
    });
    let f_home_0: FrameStats = app.step_frame().unwrap();
    let mut home_v1: DynamicPageUpdate = DynamicPageUpdate::new(
        "/home".to_string(),
        "Home Live v1".to_string(),
        1,
        DynamicNodeSpec::card("Dynamic Home v1".to_string())
            .child(DynamicNodeSpec::text("Updated live in place".to_string())),
    );
    home_v1.sign();
    let home_json: String = home_v1.to_json().unwrap();
    assert_eq!(hub.apply_page_json(&home_json).unwrap(), 1);
    assert_eq!(hub.page_title("/home").as_deref(), Some("Home Live v1"));
    let f_home_1: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_home_1.get_frame_hash(), f_home_0.get_frame_hash());
    let mut camp_btn: DynamicNodeSpec =
        DynamicNodeSpec::button("Launch Campaign".to_string(), "start_campaign".to_string());
    camp_btn.set_payload("autumn-sale".to_string());
    let mut camp_v1: DynamicPageUpdate = DynamicPageUpdate::new(
        "/campaign-live".to_string(),
        "Autumn Campaign".to_string(),
        1,
        DynamicNodeSpec::column().child(
            DynamicNodeSpec::card("Injected Campaign Page".to_string())
                .child(DynamicNodeSpec::divider())
                .child(camp_btn),
        ),
    );
    camp_v1.sign();
    assert_eq!(hub.apply_page(camp_v1).unwrap(), 1);
    assert!(hub.has_dynamic_page("/campaign-live"));
    assert_eq!(
        hub.registered_routes(),
        vec!["/campaign-live".to_string(), "/home".to_string()]
    );
    router.push("/campaign-live".to_string());
    let f_camp_1: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_camp_1.get_frame_hash(), f_home_1.get_frame_hash());
    let _: FrameStats = click_text(&mut app, "Launch Campaign");
    let act: DynamicActionEvent = hub.last_action().get_untracked().unwrap();
    assert_eq!(act.get_source_id().as_str(), "/campaign-live");
    assert_eq!(act.get_action().as_str(), "start_campaign");
    assert_eq!(
        hub.swap_page_builder(
            "/campaign-live".to_string(),
            "Autumn Campaign v2".to_string(),
            2,
            || {
                let mut color_item: Context = current_context();
                color_item.text(
                    "Native Campaign v2".to_string(),
                    Style::default().font_size(18.0).color(Color::hex(0xDC2626)),
                )
            },
        )
        .unwrap(),
        2
    );
    let f_camp_2: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_camp_2.get_frame_hash(), f_camp_1.get_frame_hash());
    assert_eq!(hub.rollback_page("/campaign-live").unwrap(), 1);
    assert_eq!(hub.rollback_page("/campaign-live").unwrap(), 0);
    assert!(!hub.has_dynamic_page("/campaign-live"));
}

#[test]
fn atomic_bundle_validates_checksums_versions_and_rejects_partial_commits() {
    reset_reactive_runtime();
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let mut comp_v1: DynamicComponentUpdate = DynamicComponentUpdate::new(
        "header_cta".to_string(),
        1,
        DynamicNodeSpec::button("Get Started".to_string(), "cta_go".to_string()),
    );
    comp_v1.sign();
    let mut page_v1: DynamicPageUpdate = DynamicPageUpdate::new(
        "/pricing-live".to_string(),
        "Pricing v1".to_string(),
        1,
        DynamicNodeSpec::card("Pricing Tiers".to_string()),
    );
    page_v1.sign();
    let bundle: DynamicUpdateBundle = DynamicUpdateBundle::new("release-001".to_string(), 1)
        .push_component(comp_v1)
        .push_page(page_v1);
    let bundle_json: String = bundle.to_json().unwrap();
    let tel: DynamicTelemetry = hub.apply_bundle_json(&bundle_json).unwrap();
    assert_eq!(tel.get_components_applied(), 1);
    assert_eq!(tel.get_pages_applied(), 1);
    assert_eq!(hub.component_version("header_cta"), 1);
    assert_eq!(hub.page_version("/pricing-live"), 1);
    let mut good_comp: DynamicComponentUpdate = DynamicComponentUpdate::new(
        "header_cta".to_string(),
        2,
        DynamicNodeSpec::button("Should Rollback".to_string(), "cta_v2".to_string()),
    );
    good_comp.sign();
    let mut bad_page: DynamicPageUpdate = DynamicPageUpdate::new(
        "/pricing-live".to_string(),
        "Corrupted".to_string(),
        2,
        DynamicNodeSpec::card("Tampered Payload".to_string()),
    );
    bad_page.set_checksum(0xDEAD_BEEF_CAFE_BABE);
    let bad_bundle: DynamicUpdateBundle = DynamicUpdateBundle::new("release-bad".to_string(), 2)
        .push_component(good_comp)
        .push_page(bad_page);
    let err: DynamicUpdateError = hub.apply_bundle(bad_bundle).unwrap_err();
    assert!(matches!(err, DynamicUpdateError::ChecksumMismatch { .. }));
    assert_eq!(hub.component_version("header_cta"), 1);
    assert_eq!(hub.page_version("/pricing-live"), 1);
    let mut regressed: DynamicComponentUpdate = DynamicComponentUpdate::new(
        "header_cta".to_string(),
        1,
        DynamicNodeSpec::text("Old v1".to_string()),
    );
    regressed.sign();
    assert!(matches!(
        hub.apply_component(regressed.clone()),
        Err(DynamicUpdateError::VersionRegression { .. })
    ));
    regressed.set_allow_downgrade(true);
    assert_eq!(hub.apply_component(regressed).unwrap(), 1);
    assert!(hub.telemetry().get_untracked().get_rejected() >= 2);
}

#[test]
fn dynamic_slot_disposes_previous_reactive_scope_and_cleanups_on_swap() {
    reset_reactive_runtime();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let cleanups: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cleanups_fb: Rc<Cell<u32>> = cleanups.clone();
    let _: NodeId = app.mount(move || {
        DynamicComponentSlot::new(
            "scoped_widget".to_string(),
            Rc::new(move || {
                let c_flag: Rc<Cell<u32>> = cleanups_fb.clone();
                on_cleanup(move || {
                    c_flag.set(c_flag.get() + 1);
                });
                let mut ui_context: Context = current_context();
                ui_context.text("Scoped Fallback".to_string(), Style::default())
            }),
        )
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(cleanups.get(), 0);
    let cleanups_v1: Rc<Cell<u32>> = cleanups.clone();
    assert_eq!(
        hub.swap_component_builder("scoped_widget".to_string(), 1, move || {
            let c_flag: Rc<Cell<u32>> = cleanups_v1.clone();
            on_cleanup(move || {
                c_flag.set(c_flag.get() + 1);
            });
            let mut color_item: Context = current_context();
            color_item.text("Scoped v1".to_string(), Style::default())
        })
        .unwrap(),
        1
    );
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(cleanups.get(), 1);
    assert_eq!(hub.rollback_component("scoped_widget").unwrap(), 0);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(cleanups.get(), 2);
}

#[test]
fn dynamic_wasm_partial_and_global_cover_all_production_cases() {
    reset_reactive_runtime();
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec
        .get_mut_window()
        .set_size(800, 600)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let registry: RegistryWasmFetcher = RegistryWasmFetcher::default();
    let signing_key: &str = "test-prod-key";
    let p_v1: Vec<u8> = build_partial_widget_wasm("Partial Widget v1", 1, 0x2563EB);
    let p_v2: Vec<u8> = build_partial_widget_wasm("Partial Widget v2", 2, 0x7C3AED);
    let g_v1: Vec<u8> = build_global_app_wasm("Global Shell v1", 1);
    let g_v2: Vec<u8> = build_global_app_wasm("Global Shell v2", 2);
    registry.register(
        "euv-cdn://p/v1.wasm".to_string(),
        p_v1.clone(),
        "e1".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://p/v2.wasm".to_string(),
        p_v2.clone(),
        "e2".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://g/v1.wasm".to_string(),
        g_v1.clone(),
        "g1".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://g/v2.wasm".to_string(),
        g_v2.clone(),
        "g2".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://f/retry.wasm".to_string(),
        p_v1.clone(),
        "fr".to_string(),
        WasmFaultKind::TimeoutOnceThenSucceed,
    );
    registry.register(
        "euv-cdn://f/500.wasm".to_string(),
        p_v1.clone(),
        "f5".to_string(),
        WasmFaultKind::Http500,
    );
    registry.register(
        "euv-cdn://f/corrupt.wasm".to_string(),
        build_faulty_wasm(WasmFaultKind::CorruptedMagic),
        "fc".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://f/tamper.wasm".to_string(),
        p_v1.clone(),
        "ft".to_string(),
        WasmFaultKind::TamperedChecksum,
    );
    registry.register(
        "euv-cdn://f/abi.wasm".to_string(),
        build_faulty_wasm(WasmFaultKind::AbiMismatch),
        "fa".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://f/noexp.wasm".to_string(),
        build_faulty_wasm(WasmFaultKind::MissingExport),
        "fe".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://f/fuel.wasm".to_string(),
        build_faulty_wasm(WasmFaultKind::InfiniteLoopOutOfFuel),
        "ff".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://f/trap.wasm".to_string(),
        build_faulty_wasm(WasmFaultKind::ExecutionTrap),
        "fp".to_string(),
        WasmFaultKind::None,
    );
    registry.register(
        "euv-cdn://f/big.wasm".to_string(),
        build_faulty_wasm(WasmFaultKind::OversizedBinary),
        "fb".to_string(),
        WasmFaultKind::None,
    );
    let mgr: WasmDynamicManager = WasmDynamicManager::new(
        hub.clone(),
        Rc::new(registry.clone()),
        WasmSandboxConfig::default(),
    );
    let hub_mount: DynamicUpdateHub = hub.clone();
    let _: NodeId = app.mount(move || {
        let mut partial_cfg: DynamicComponentSlot = DynamicComponentSlot::new(
            "slot_a".to_string(),
            Rc::new(|| {
                let mut ui_context: Context = current_context();
                ui_context.text("Native Fallback A".to_string(), Style::default())
            }),
        );
        partial_cfg.set_hub(Some(hub_mount.clone()));
        let partial_slot: NodeId = partial_cfg.mount();
        let mut global_cfg: DynamicComponentSlot = DynamicComponentSlot::new(
            WASM_GLOBAL_ROOT_SLOT.to_string(),
            Rc::new(move || partial_slot),
        );
        global_cfg.set_hub(Some(hub_mount));
        global_cfg.mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mut req_p1: WasmDownloadRequest =
        WasmDownloadRequest::partial("euv-cdn://p/v1.wasm".to_string(), "slot_a".to_string(), 1);
    let _: &mut WasmDownloadRequest = req_p1
        .set_expected_checksum(compute_wasm_checksum(&p_v1))
        .set_expected_signature(compute_wasm_signature(&p_v1, 1, signing_key));
    assert_eq!(mgr.load_and_mount(req_p1.clone(), signing_key).unwrap(), 1);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(hub.component_version("slot_a"), 1);
    let partial_scope: WasmDynamicScope = WasmDynamicScope::Partial {
        slot_id: "slot_a".to_string(),
    };
    assert_eq!(mgr.dispatch_wasm_event(&partial_scope, 1).unwrap(), 1);
    let _: FrameStats = app.step_frame().unwrap();
    let req_downgrade: WasmDownloadRequest =
        WasmDownloadRequest::partial("euv-cdn://p/v1.wasm".to_string(), "slot_a".to_string(), 1);
    assert!(matches!(
        mgr.load_and_mount(req_downgrade, signing_key),
        Err(WasmDynamicError::VersionRegression {
            current: 1,
            incoming: 1
        })
    ));
    let mut req_p2: WasmDownloadRequest =
        WasmDownloadRequest::partial("euv-cdn://p/v2.wasm".to_string(), "slot_a".to_string(), 2);
    let _: &mut WasmDownloadRequest = req_p2
        .set_expected_checksum(compute_wasm_checksum(&p_v2))
        .set_expected_signature(compute_wasm_signature(&p_v2, 2, signing_key));
    assert_eq!(mgr.load_and_mount(req_p2, signing_key).unwrap(), 2);
    assert_eq!(mgr.rollback_partial("slot_a", "test").unwrap(), 1);
    registry.set_offline(true);
    let mut req_p1_downgrade: WasmDownloadRequest = req_p1;
    let _: &mut WasmDownloadRequest = req_p1_downgrade.set_allow_downgrade(true);
    assert_eq!(
        mgr.load_and_mount(req_p1_downgrade, signing_key).unwrap(),
        1
    );
    assert!(mgr.telemetry().get_untracked().get_cache_hits() >= 1);
    registry.set_offline(false);
    let req_retry: WasmDownloadRequest = WasmDownloadRequest::partial(
        "euv-cdn://f/retry.wasm".to_string(),
        "slot_a".to_string(),
        3,
    );
    assert_eq!(mgr.load_and_mount(req_retry, signing_key).unwrap(), 3);
    assert!(mgr.telemetry().get_untracked().get_retries_performed() >= 1);
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial("ftp://bad".to_string(), "slot_a".to_string(), 4),
            signing_key
        ),
        Err(WasmDynamicError::InvalidUrl(_))
    ));
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial(
                "euv-cdn://f/500.wasm".to_string(),
                "slot_a".to_string(),
                4
            ),
            signing_key
        ),
        Err(WasmDynamicError::HttpStatus { status: 500, .. })
    ));
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial(
                "euv-cdn://f/corrupt.wasm".to_string(),
                "slot_a".to_string(),
                4
            ),
            signing_key
        ),
        Err(WasmDynamicError::InvalidWasmBinary(_))
    ));
    assert!(matches!(
        mgr.load_and_mount(
            {
                let mut item_val: WasmDownloadRequest = WasmDownloadRequest::partial(
                    "euv-cdn://f/tamper.wasm".to_string(),
                    "slot_a".to_string(),
                    4,
                );
                let _: &mut WasmDownloadRequest =
                    item_val.set_expected_checksum(compute_wasm_checksum(&p_v1));
                item_val
            },
            signing_key
        ),
        Err(WasmDynamicError::ChecksumMismatch { .. })
    ));
    assert!(matches!(
        mgr.load_and_mount(
            {
                let mut item_val: WasmDownloadRequest = WasmDownloadRequest::partial(
                    "euv-cdn://p/v1.wasm".to_string(),
                    "slot_a".to_string(),
                    4,
                );
                let _: &mut WasmDownloadRequest =
                    item_val.set_expected_signature("euv-sig-v1:invalid".to_string());
                item_val
            },
            signing_key
        ),
        Err(WasmDynamicError::SignatureInvalid { .. })
    ));
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial(
                "euv-cdn://f/abi.wasm".to_string(),
                "slot_a".to_string(),
                4
            ),
            signing_key
        ),
        Err(WasmDynamicError::AbiMismatch {
            expected: 1,
            actual: 99
        })
    ));
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial(
                "euv-cdn://f/noexp.wasm".to_string(),
                "slot_a".to_string(),
                4
            ),
            signing_key
        ),
        Err(WasmDynamicError::MissingExport(_))
    ));
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial(
                "euv-cdn://f/fuel.wasm".to_string(),
                "slot_a".to_string(),
                4
            ),
            signing_key
        ),
        Err(WasmDynamicError::OutOfFuel { .. })
    ));
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial(
                "euv-cdn://f/trap.wasm".to_string(),
                "slot_a".to_string(),
                4
            ),
            signing_key
        ),
        Err(WasmDynamicError::ExecutionTrap(_))
    ));
    assert!(matches!(
        mgr.load_and_mount(
            WasmDownloadRequest::partial(
                "euv-cdn://f/big.wasm".to_string(),
                "slot_a".to_string(),
                4
            ),
            signing_key
        ),
        Err(WasmDynamicError::BinaryTooLarge { .. })
    ));
    let cancel_gen: u64 = mgr.cancel_scope(&partial_scope);
    assert!(cancel_gen > 0);
    mgr.unmount_partial("slot_a");
    assert_eq!(hub.component_version("slot_a"), 0);
    let mut req_g1: WasmDownloadRequest =
        WasmDownloadRequest::global("euv-cdn://g/v1.wasm".to_string(), 1);
    let _: &mut WasmDownloadRequest = req_g1
        .set_expected_checksum(compute_wasm_checksum(&g_v1))
        .set_expected_signature(compute_wasm_signature(&g_v1, 1, signing_key));
    assert_eq!(mgr.load_and_mount(req_g1, signing_key).unwrap(), 1);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mgr.global_version_signal().get_untracked(), 1);
    let mut req_g2: WasmDownloadRequest =
        WasmDownloadRequest::global("euv-cdn://g/v2.wasm".to_string(), 2);
    let _: &mut WasmDownloadRequest = req_g2
        .set_expected_checksum(compute_wasm_checksum(&g_v2))
        .set_expected_signature(compute_wasm_signature(&g_v2, 2, signing_key));
    assert_eq!(mgr.load_and_mount(req_g2, signing_key).unwrap(), 2);
    assert!(
        mgr.load_and_mount(
            WasmDownloadRequest::global("euv-cdn://f/trap.wasm".to_string(), 3),
            signing_key
        )
        .is_err()
    );
    assert_eq!(mgr.global_version_signal().get_untracked(), 2);
    assert!(matches!(
        mgr.state_signal(&WasmDynamicScope::Global).get_untracked(),
        WasmLoadState::RolledBack {
            active_version: 2,
            ..
        }
    ));
    assert_eq!(mgr.rollback_global("manual").unwrap(), 1);
    mgr.restore_native_global();
    assert_eq!(mgr.global_version_signal().get_untracked(), 0);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn http_wasm_fetcher_downloads_real_wasm_over_local_tcp_and_renders_natively() {
    reset_reactive_runtime();
    let wasm_bytes: Vec<u8> = build_partial_widget_wasm("Live HTTP Downloaded WASM", 1, 0x059669);
    let body_clone: Vec<u8> = wasm_bytes.clone();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let handle: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut req_buf: [u8; 512] = [0; 512];
            let _: Result<usize, io::Error> = Read::read(&mut stream, &mut req_buf);
            let header: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/wasm\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body_clone.len()
            );
            let _: Result<(), io::Error> = Write::write_all(&mut stream, header.as_bytes());
            let _: Result<(), io::Error> = Write::write_all(&mut stream, &body_clone);
        }
    });
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec
        .get_mut_window()
        .set_size(800, 600)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let mgr: WasmDynamicManager = WasmDynamicManager::new(
        hub.clone(),
        Rc::new(HttpWasmFetcher::default()),
        WasmSandboxConfig::default(),
    );
    let url: String = format!("http://127.0.0.1:{}/widget.wasm", addr.port());
    let mut req: WasmDownloadRequest =
        WasmDownloadRequest::partial(url, "http_slot".to_string(), 1);
    let _: &mut WasmDownloadRequest = req.set_expected_checksum(compute_wasm_checksum(&wasm_bytes));
    assert_eq!(mgr.load_and_mount(req, "").unwrap(), 1);
    assert_eq!(hub.component_version("http_slot"), 1);
    let _: Result<(), Box<dyn Any + Send>> = handle.join();
    let _: FrameStats = app.step_frame().unwrap();
}

fn make_card_release_manifest(
    release_seq: u64,
    mode: DeliveryChannelMode,
    card_a: (&str, &[u8]),
    card_b: (&str, &[u8]),
    pages: (&[u8], &[u8]),
    signing_key: &[u8],
) -> (ReleaseManifest, BTreeMap<String, Vec<u8>>) {
    let (card_a_ver, card_a_bytes): (&str, &[u8]) = card_a;
    let (card_b_ver, card_b_bytes): (&str, &[u8]) = card_b;
    let (page_a_bytes, page_b_bytes): (&[u8], &[u8]) = pages;
    let art_kind: ArtifactKind = match mode {
        DeliveryChannelMode::WasmComponent => ArtifactKind::WasmComponent,
        DeliveryChannelMode::DeclarativeData => ArtifactKind::DeclarativeSpec,
    };
    let page_a_sha: String = sha256_hex(page_a_bytes);
    let page_b_sha: String = sha256_hex(page_b_bytes);
    let card_a_sha: String = sha256_hex(card_a_bytes);
    let card_b_sha: String = sha256_hex(card_b_bytes);
    let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let _: Option<Vec<u8>> = blobs.insert(page_a_sha.clone(), page_a_bytes.to_vec());
    let _: Option<Vec<u8>> = blobs.insert(page_b_sha.clone(), page_b_bytes.to_vec());
    let _: Option<Vec<u8>> = blobs.insert(card_a_sha.clone(), card_a_bytes.to_vec());
    let _: Option<Vec<u8>> = blobs.insert(card_b_sha.clone(), card_b_bytes.to_vec());
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "shop".to_string(),
        "prod".to_string(),
        default_track_for(DYNAMIC_HOST_ABI_V1, mode),
        release_seq,
        mode,
    );
    manifest
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
    let _: &mut ReleaseManifest = manifest
        .insert_artifact(
            BlobArtifact::new(
                "page-a".to_string(),
                "1.0.0".to_string(),
                page_a_sha,
                page_a_bytes.len() as u64,
                art_kind,
            )
            .with_contract("euv:page-a/v1", 1, 1, 1, 1),
        )
        .insert_artifact(
            BlobArtifact::new(
                "page-b".to_string(),
                "1.0.0".to_string(),
                page_b_sha,
                page_b_bytes.len() as u64,
                art_kind,
            )
            .with_contract("euv:page-b/v1", 1, 1, 1, 1),
        )
        .insert_artifact(
            BlobArtifact::new(
                "card".to_string(),
                card_a_ver.to_string(),
                card_a_sha,
                card_a_bytes.len() as u64,
                art_kind,
            )
            .with_contract(PRODUCT_CARD_INTERFACE_ID, 1, 1, 1, 1),
        );
    if card_b_ver != card_a_ver {
        let _: &mut ReleaseManifest = manifest.insert_artifact(
            BlobArtifact::new(
                "card".to_string(),
                card_b_ver.to_string(),
                card_b_sha,
                card_b_bytes.len() as u64,
                art_kind,
            )
            .with_contract(PRODUCT_CARD_INTERFACE_ID, 1, 1, 1, 1),
        );
    }
    let route_a: RouteManifest =
        RouteManifest::new("/route-a".to_string(), "page-a@1.0.0".to_string())
            .with_slot("product-card".to_string(), format!("card@{card_a_ver}"));
    let route_b: RouteManifest =
        RouteManifest::new("/route-b".to_string(), "page-b@1.0.0".to_string())
            .with_slot("product-card".to_string(), format!("card@{card_b_ver}"));
    let _: &mut ReleaseManifest = manifest.insert_route(route_a).unwrap();
    let _: &mut ReleaseManifest = manifest.insert_route(route_b).unwrap();
    let _: &mut ReleaseManifest = manifest.sign(signing_key).unwrap();
    (manifest, blobs)
}

#[test]
fn sha256_hmac_sha256_and_constant_time_eq_match_fips_and_rfc4231_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    let key_case1: [u8; 20] = [0x0b; 20];
    assert_eq!(
        hmac_sha256_hex(&key_case1, b"Hi There"),
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    );
    assert_eq!(
        hmac_sha256_hex(b"Jefe", b"what do ya want for nothing?"),
        "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
    );
    let key_case3: [u8; 20] = [0xaa; 20];
    let data_case3: [u8; 50] = [0xdd; 50];
    assert_eq!(
        hmac_sha256_hex(&key_case3, &data_case3),
        "773ea91e36800e46854db8ebd09181a72959098b3ef8c122d9635514ced565fe"
    );
    let key_case6: [u8; 131] = [0xaa; 131];
    assert_eq!(
        hmac_sha256_hex(
            &key_case6,
            b"Test Using Larger Than Block-Size Key - Hash Key First"
        ),
        "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
    );
    assert!(constant_time_eq(b"secret-token", b"secret-token"));
    assert!(!constant_time_eq(b"secret-token", b"secret-tokeN"));
    assert!(!constant_time_eq(b"short", b"longer-slice"));
    let sig: String = sign_release_payload(b"canonical-release-payload", b"release-signing-key");
    assert!(verify_release_signature(
        b"canonical-release-payload",
        &sig,
        b"release-signing-key"
    ));
    assert!(!verify_release_signature(
        b"tampered-release-payload",
        &sig,
        b"release-signing-key"
    ));
    assert!(!verify_release_signature(
        b"canonical-release-payload",
        &sig,
        b"wrong-key"
    ));
}

#[test]
fn route_a_hot_swaps_card_v1_to_v2_while_route_b_stays_pinned_and_gc_reclaims_old_generation() {
    reset_reactive_runtime();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let store: BusinessStateStore = BusinessStateStore::default();
    let mut runtime: DynamicReleaseRuntime =
        DynamicReleaseRuntime::new(hub.clone(), store.clone(), WasmSandboxConfig::default());
    let key: &[u8] = b"unit-test-release-key";
    let page_a_wasm: Vec<u8> = build_partial_widget_wasm("Page A Shell", 1, 0x1D4ED8);
    let page_b_wasm: Vec<u8> = build_partial_widget_wasm("Page B Shell", 1, 0x0F766E);
    let card_v1_wasm: Vec<u8> = build_partial_widget_wasm("Product Card v1", 1, 0x2563EB);
    let card_v2_wasm: Vec<u8> = build_partial_widget_wasm("Product Card v2", 2, 0x7C3AED);
    let (m101, blobs101): (ReleaseManifest, BTreeMap<String, Vec<u8>>) = make_card_release_manifest(
        101,
        DeliveryChannelMode::WasmComponent,
        ("1.0.0", &card_v1_wasm),
        ("1.0.0", &card_v1_wasm),
        (&page_a_wasm, &page_b_wasm),
        key,
    );
    assert_eq!(
        runtime
            .install_initial_release(m101.clone(), &blobs101, DYNAMIC_HOST_ABI_V1)
            .unwrap(),
        101
    );
    let captured_events: Rc<RefCell<Vec<ProductCardEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let events_a: Rc<RefCell<Vec<ProductCardEvent>>> = captured_events.clone();
    let _: NodeId = app.mount(move || {
        let mut cx: Context = current_context();
        let root: NodeId = cx.view(Style::default().column().width(Length::Percent(100.0)));
        let slot_a: NodeId = cx.mount_dynamic::<ProductCardContract, _>(
            SlotKey::new(SlotKey::from_str_key("product-card").scoped_for_route("/route-a")),
            ProductCardProps::new("sku-42".to_string(), 3),
            move |ui_event: ProductCardEvent| {
                if let Ok(mut list) = events_a.try_borrow_mut() {
                    list.push(ui_event);
                }
            },
        );
        let slot_b: NodeId = cx.mount_dynamic::<ProductCardContract, _>(
            SlotKey::new(SlotKey::from_str_key("product-card").scoped_for_route("/route-b")),
            ProductCardProps::new("sku-42".to_string(), 3),
            |_: ProductCardEvent| {},
        );
        cx.append(root, slot_a);
        cx.append(root, slot_b);
        root
    });
    let pin_a: RoutePinHandle = runtime.open_route("A#tab-1", "/route-a").unwrap();
    let pin_b: RoutePinHandle = runtime.open_route("B#tab-1", "/route-b").unwrap();
    assert_eq!(pin_a.get_generation_id(), 101);
    assert_eq!(pin_b.get_generation_id(), 101);
    assert_eq!(
        runtime
            .pinned_slot_artifact("A#tab-1", "product-card")
            .as_deref(),
        Some("card@1.0.0")
    );
    assert_eq!(
        runtime
            .pinned_slot_artifact("B#tab-1", "product-card")
            .as_deref(),
        Some("card@1.0.0")
    );
    let f101: FrameStats = app.step_frame().unwrap();
    let (m102, blobs102): (ReleaseManifest, BTreeMap<String, Vec<u8>>) = make_card_release_manifest(
        102,
        DeliveryChannelMode::WasmComponent,
        ("2.0.0", &card_v2_wasm),
        ("1.0.0", &card_v1_wasm),
        (&page_a_wasm, &page_b_wasm),
        key,
    );
    let mut warmed102: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    for (art_key, art) in m102.get_artifacts().iter() {
        let bytes: &Vec<u8> = blobs102.get(art.get_sha256()).unwrap();
        let parsed: WasmParsedModule =
            parse_wasm_binary(bytes, &WasmSandboxConfig::default()).unwrap();
        let _: Option<WarmedArtifact> =
            warmed102.insert(art_key.clone(), WarmedArtifact::Wasm(Arc::new(parsed)));
    }
    let cand102: PreparedReleaseCandidate = PreparedReleaseCandidate {
        manifest: m102.clone(),
        manifest_sha256: m102.manifest_sha256().unwrap(),
        warmed_artifacts: warmed102,
        affected_routes: m102.affected_routes_since(Some(&m101)),
        newly_fetched_hashes: vec![sha256_hex(&card_v2_wasm)],
        reused_cached_hashes: vec![
            sha256_hex(&page_a_wasm),
            sha256_hex(&page_b_wasm),
            sha256_hex(&card_v1_wasm),
        ],
        migrated_ui_states: BTreeMap::new(),
        snapshot_business_revision: 0,
        snapshot_entity_revisions: BTreeMap::new(),
        prepared_on_thread: UPDATE_WORKER_THREAD_NAME.to_string(),
    };
    let report102: ActivationReport = runtime
        .activate_release(cand102, &InteractionSafePoint::default())
        .unwrap();
    assert!(!report102.get_deferred());
    assert_eq!(report102.get_swapped_routes(), &vec!["A#tab-1".to_string()]);
    assert_eq!(
        report102.get_unchanged_pinned_routes(),
        &vec!["B#tab-1".to_string()]
    );
    assert_eq!(runtime.pinned_generation_for_route("A#tab-1"), Some(102));
    assert_eq!(runtime.pinned_generation_for_route("B#tab-1"), Some(101));
    assert_eq!(
        runtime
            .pinned_slot_artifact("A#tab-1", "product-card")
            .as_deref(),
        Some("card@2.0.0")
    );
    assert_eq!(
        runtime
            .pinned_slot_artifact("B#tab-1", "product-card")
            .as_deref(),
        Some("card@1.0.0")
    );
    assert_eq!(runtime.retained_generation_count(), 2);
    let f102: FrameStats = app.step_frame().unwrap();
    assert_ne!(f102.get_frame_hash(), f101.get_frame_hash());
    let denied_action: CrossRouteAction = CrossRouteAction::new(
        "/route-b".to_string(),
        "forbidden_nav".to_string(),
        json!({}),
        102,
        Arc::new(AtomicBool::new(false)),
    );
    assert!(matches!(
        runtime.dispatch_cross_route_action(
            &denied_action,
            &["open_detail".to_string()],
            "B#tab-2"
        ),
        Err(DynamicReleaseError::MissingCapability(_))
    ));
    let cancelled_token: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let stale_action: CrossRouteAction = CrossRouteAction::new(
        "/route-b".to_string(),
        "open_detail".to_string(),
        json!({}),
        101,
        cancelled_token,
    );
    assert!(matches!(
        runtime.dispatch_cross_route_action(&stale_action, &["open_detail".to_string()], "B#tab-2"),
        Err(DynamicReleaseError::UnsafeSwapPoint(_))
    ));
    let reclaimed: usize = runtime.close_route("B#tab-1");
    assert_eq!(reclaimed, 1);
    assert_eq!(runtime.retained_generation_count(), 1);
}

#[test]
fn host_business_state_survives_hot_swap_and_rollback_with_nested_safe_point_recovery() {
    reset_reactive_runtime();
    let app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let store: BusinessStateStore = BusinessStateStore::default();
    let mut runtime: DynamicReleaseRuntime =
        DynamicReleaseRuntime::new(hub, store.clone(), WasmSandboxConfig::default());
    let key: &[u8] = b"state-recovery-test-key";
    let page_a_spec: Vec<u8> = to_string(&DynamicNodeSpec::card("Page A Data".to_string()))
        .unwrap()
        .into_bytes();
    let page_b_spec: Vec<u8> = to_string(&DynamicNodeSpec::card("Page B Data".to_string()))
        .unwrap()
        .into_bytes();
    let card_v1_spec: Vec<u8> = to_string(&DynamicNodeSpec::card("Data Card v1".to_string()))
        .unwrap()
        .into_bytes();
    let card_v2_spec: Vec<u8> = to_string(&DynamicNodeSpec::card("Data Card v2".to_string()))
        .unwrap()
        .into_bytes();
    let (m101, blobs101): (ReleaseManifest, BTreeMap<String, Vec<u8>>) = make_card_release_manifest(
        101,
        DeliveryChannelMode::DeclarativeData,
        ("1.0.0", &card_v1_spec),
        ("1.0.0", &card_v1_spec),
        (&page_a_spec, &page_b_spec),
        key,
    );
    let wasm_manifest: ReleaseManifest = make_card_release_manifest(
        101,
        DeliveryChannelMode::WasmComponent,
        (
            "1.0.0",
            &build_partial_widget_wasm("Wasm Blocked", 1, 0x2563EB),
        ),
        (
            "1.0.0",
            &build_partial_widget_wasm("Wasm Blocked", 1, 0x2563EB),
        ),
        (
            &build_partial_widget_wasm("Page A", 1, 0x2563EB),
            &build_partial_widget_wasm("Page B", 1, 0x2563EB),
        ),
        key,
    )
    .0;
    assert!(matches!(
        wasm_manifest.validate_for_host(
            DYNAMIC_HOST_ABI_V1,
            &[],
            DeliveryChannelMode::DeclarativeData,
            DEFAULT_MAX_ARTIFACT_BYTES
        ),
        Err(DynamicReleaseError::UnsupportedDeliveryMode { .. })
    ));
    assert_eq!(
        runtime
            .install_initial_release(m101.clone(), &blobs101, DYNAMIC_HOST_ABI_V1)
            .unwrap(),
        101
    );
    let _: RoutePinHandle = runtime.open_route("A#tab-1", "/route-a").unwrap();
    assert_eq!(
        store
            .seed_entity("order:42", json!({ "quantity": 3, "saved": false }))
            .unwrap(),
        1
    );
    let sub_old: u64 = store
        .subscribe_entity("order:42", 101, vec!["quantity".to_string()])
        .unwrap();
    let begin: CommandOutcome = store
        .begin_operation({
            let mut item_val: BusinessCommand = BusinessCommand::new(
                "order:42".to_string(),
                "SaveOrder".to_string(),
                json!({ "quantity": 5 }),
            );
            let _: &mut BusinessCommand = item_val.set_expected_revision(Some(1));
            let _: &mut BusinessCommand =
                item_val.set_idempotency_key("save-order-42-v1".to_string());
            let _: &mut BusinessCommand = item_val.set_origin_generation(101);
            item_val
        })
        .unwrap();
    let in_flight_op: OperationId = match begin {
        CommandOutcome::Pending { operation_id, .. } => operation_id,
        other => panic!("expected Pending outcome, got {other:?}"),
    };
    let addr: StableAddress = StableAddress::new(
        "A#tab-1".to_string(),
        vec!["order:42".to_string(), "editor".to_string()],
        "address".to_string(),
        None,
    );
    assert_eq!(addr.canonical(), "A#tab-1/order:42/editor/address");
    assert_eq!(StableAddress::parse(&addr.canonical()).unwrap(), addr);
    let ui_snap_v1: ComponentUiStateSnapshot = {
        let mut item_val: ComponentUiStateSnapshot = ComponentUiStateSnapshot::new(addr.clone(), 1)
            .with_scroll("item-10".to_string(), 144.5);
        let _: &mut ComponentUiStateSnapshot =
            item_val.set_focused_node_key(Some("street_input".to_string()));
        item_val
    }
    .with_draft_field("street".to_string(), "123 Main St".to_string());
    let mut ui_map: BTreeMap<String, ComponentUiStateSnapshot> = BTreeMap::new();
    let _: Option<ComponentUiStateSnapshot> = ui_map.insert(addr.canonical(), ui_snap_v1.clone());
    let nested_snap: NestedStateSnapshot = runtime.capture_nested_snapshot("/route-a", ui_map);
    let mut migrator: DefaultStateMigrator = DefaultStateMigrator::default();
    let _: &mut DefaultStateMigrator =
        migrator.add_field_rename(1, 2, "street".to_string(), "street_line_1".to_string());
    let migrated_v2: ComponentUiStateSnapshot = migrator.migrate(1, 2, &ui_snap_v1).unwrap();
    assert_eq!(
        migrated_v2
            .get_form_draft()
            .get("street_line_1")
            .map(String::as_str),
        Some("123 Main St")
    );
    assert!(matches!(
        migrator.migrate(1, 5, &ui_snap_v1),
        Err(DynamicReleaseError::StateMigrationFailed(_))
    ));
    let completed: CommandOutcome = store
        .complete_operation(
            in_flight_op,
            json!({ "quantity": 5, "saved": true }),
            vec!["quantity".to_string(), "saved".to_string()],
        )
        .unwrap();
    assert!(matches!(
        completed,
        CommandOutcome::Committed {
            revision: 2,
            deduplicated: false,
            ..
        }
    ));
    let replay_idem: CommandOutcome = store
        .commit_command(
            {
                let mut item_val: BusinessCommand = BusinessCommand::new(
                    "order:42".to_string(),
                    "SaveOrder".to_string(),
                    json!({ "quantity": 5 }),
                );
                let _: &mut BusinessCommand =
                    item_val.set_idempotency_key("save-order-42-v1".to_string());
                item_val
            },
            json!({ "quantity": 99 }),
            vec!["quantity".to_string()],
        )
        .unwrap();
    assert!(matches!(
        replay_idem,
        CommandOutcome::Committed {
            revision: 2,
            deduplicated: true,
            ..
        }
    ));
    let conflict: CommandOutcome = store
        .commit_command(
            {
                let mut item_val: BusinessCommand = BusinessCommand::new(
                    "order:42".to_string(),
                    "SetQuantity".to_string(),
                    json!({ "quantity": 4 }),
                );
                let _: &mut BusinessCommand = item_val.set_expected_revision(Some(1));
                item_val
            },
            json!({ "quantity": 4 }),
            vec!["quantity".to_string()],
        )
        .unwrap();
    assert!(matches!(
        conflict,
        CommandOutcome::RejectedRevisionConflict {
            expected: 1,
            actual: 2,
            ..
        }
    ));
    let (m102, _): (ReleaseManifest, BTreeMap<String, Vec<u8>>) = make_card_release_manifest(
        102,
        DeliveryChannelMode::DeclarativeData,
        ("2.0.0", &card_v2_spec),
        ("1.0.0", &card_v1_spec),
        (&page_a_spec, &page_b_spec),
        key,
    );
    let mut warmed102: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    let _: Option<WarmedArtifact> = warmed102.insert(
        "card@2.0.0".to_string(),
        WarmedArtifact::Declarative(DynamicNodeSpec::card("Data Card v2".to_string())),
    );
    let mut migrated_map: BTreeMap<String, ComponentUiStateSnapshot> = BTreeMap::new();
    let _: Option<ComponentUiStateSnapshot> = migrated_map.insert(addr.canonical(), migrated_v2);
    let mut snap_revs: BTreeMap<String, u64> = BTreeMap::new();
    for (eid, (erev, _)) in nested_snap.get_entity_snapshots().iter() {
        let _: Option<u64> = snap_revs.insert(eid.clone(), *erev);
    }
    let cand102: PreparedReleaseCandidate = PreparedReleaseCandidate {
        manifest: m102.clone(),
        manifest_sha256: m102.manifest_sha256().unwrap(),
        warmed_artifacts: warmed102,
        affected_routes: vec!["/route-a".to_string()],
        newly_fetched_hashes: Vec::new(),
        reused_cached_hashes: Vec::new(),
        migrated_ui_states: migrated_map,
        snapshot_business_revision: nested_snap.get_business_revision(),
        snapshot_entity_revisions: snap_revs,
        prepared_on_thread: UPDATE_WORKER_THREAD_NAME.to_string(),
    };
    let mut unsafe_gesture: InteractionSafePoint = InteractionSafePoint::default();
    unsafe_gesture.set_active_gesture(true);
    let deferred: ActivationReport = runtime
        .activate_release(cand102.clone(), &unsafe_gesture)
        .unwrap();
    assert!(deferred.get_deferred());
    assert!(runtime.has_deferred_candidate());
    assert_eq!(runtime.active_release_seq(), 101);
    let safe_report: ActivationReport = runtime
        .activate_release(cand102, &InteractionSafePoint::default())
        .unwrap();
    assert!(!safe_report.get_deferred());
    assert_eq!(safe_report.get_caught_up_deltas(), 1);
    assert_eq!(runtime.pinned_generation_for_route("A#tab-1"), Some(102));
    assert_eq!(
        runtime
            .restored_ui_state(&addr.canonical())
            .and_then(|source_val: &ComponentUiStateSnapshot| source_val
                .get_form_draft()
                .get("street_line_1"))
            .map(String::as_str),
        Some("123 Main St")
    );
    assert_eq!(store.delivered_revisions(sub_old), vec![2]);
    let (mut m103, _): (ReleaseManifest, BTreeMap<String, Vec<u8>>) = make_card_release_manifest(
        103,
        DeliveryChannelMode::DeclarativeData,
        ("1.0.0", &card_v1_spec),
        ("1.0.0", &card_v1_spec),
        (&page_a_spec, &page_b_spec),
        key,
    );
    m103.set_rollback_of(Some(101));
    let _: &mut ReleaseManifest = m103.sign(key).unwrap();
    let mut warmed103: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    let _: Option<WarmedArtifact> = warmed103.insert(
        "card@1.0.0".to_string(),
        WarmedArtifact::Declarative(DynamicNodeSpec::card("Data Card v1".to_string())),
    );
    let cand103: PreparedReleaseCandidate = PreparedReleaseCandidate {
        manifest: m103.clone(),
        manifest_sha256: m103.manifest_sha256().unwrap(),
        warmed_artifacts: warmed103,
        affected_routes: vec!["/route-a".to_string()],
        newly_fetched_hashes: Vec::new(),
        reused_cached_hashes: Vec::new(),
        migrated_ui_states: BTreeMap::new(),
        snapshot_business_revision: store.global_revision(),
        snapshot_entity_revisions: BTreeMap::new(),
        prepared_on_thread: UPDATE_WORKER_THREAD_NAME.to_string(),
    };
    let rb_report: ActivationReport = runtime
        .activate_release(cand103, &InteractionSafePoint::default())
        .unwrap();
    assert!(!rb_report.get_deferred());
    assert_eq!(
        runtime
            .pinned_slot_artifact("A#tab-1", "product-card")
            .as_deref(),
        Some("card@1.0.0")
    );
    let (live_rev, live_state): (u64, Value) = store.read_entity("order:42").unwrap();
    assert_eq!(live_rev, 2);
    assert_eq!(live_state["quantity"], json!(5));
    assert_eq!(live_state["saved"], json!(true));
}

#[test]
fn steady_state_scroll_frames_perform_zero_dynamic_calls_serializations_or_manifest_lookups() {
    reset_reactive_runtime();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let store: BusinessStateStore = BusinessStateStore::default();
    let mut runtime: DynamicReleaseRuntime =
        DynamicReleaseRuntime::new(hub, store, WasmSandboxConfig::default());
    let key: &[u8] = b"steady-scroll-key";
    let page_a_wasm: Vec<u8> = build_partial_widget_wasm("Page A", 1, 0x1D4ED8);
    let page_b_wasm: Vec<u8> = build_partial_widget_wasm("Page B", 1, 0x0F766E);
    let card_v1_wasm: Vec<u8> = build_partial_widget_wasm("Scrollable Dynamic Card", 1, 0x2563EB);
    let (m101, blobs101): (ReleaseManifest, BTreeMap<String, Vec<u8>>) = make_card_release_manifest(
        101,
        DeliveryChannelMode::WasmComponent,
        ("1.0.0", &card_v1_wasm),
        ("1.0.0", &card_v1_wasm),
        (&page_a_wasm, &page_b_wasm),
        key,
    );
    let _: u64 = runtime
        .install_initial_release(m101, &blobs101, DYNAMIC_HOST_ABI_V1)
        .unwrap();
    let _: NodeId = app.mount(move || {
        let mut cx: Context = current_context();
        let scroller: NodeId = cx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Number(300.0)),
        );
        let dyn_slot: NodeId = cx.mount_dynamic::<ProductCardContract, _>(
            SlotKey::new(SlotKey::from_str_key("product-card").scoped_for_route("/route-a")),
            ProductCardProps::new("sku-scroll".to_string(), 1),
            |_: ProductCardEvent| {},
        );
        cx.append(scroller, dyn_slot);
        for idx in 0..30 {
            let item: NodeId = cx.text(
                format!("Row item {idx}"),
                Style::default().height(Length::Number(32.0)),
            );
            cx.append(scroller, item);
        }
        scroller
    });
    let _: RoutePinHandle = runtime.open_route("A#scroll", "/route-a").unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let before: DynamicFrameMetrics = DynamicFrameMetrics::snapshot();
    let wid: WindowId = app.get_window_state().get_id();
    for step in 0..20 {
        let delta_y: f32 = if step % 2 == 0 { 24.0 } else { 16.0 };
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, delta_y)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let after: DynamicFrameMetrics = DynamicFrameMetrics::snapshot();
    let delta: DynamicFrameMetrics = after.delta_since(before);
    assert_eq!(delta.get_dynamic_module_calls(), 0);
    assert_eq!(delta.get_boundary_serializations(), 0);
    assert_eq!(delta.get_manifest_lookups(), 0);
}

#[test]
fn hot_update_proxy_env_resolution_auth_and_client_config_work() {
    let cfg_direct: HotUpdateProxyConfig = resolve_proxy_env_from(|name: &str| match name {
        "EUV_UPDATE_URL" => Some("http://10.0.0.5:8787/".to_string()),
        _ => None,
    });
    assert_eq!(cfg_direct.get_server_url(), "http://10.0.0.5:8787");
    assert_eq!(cfg_direct.proxy_url_str(), None);
    assert_eq!(cfg_direct.effective_web_base_url(), "http://10.0.0.5:8787");

    let cfg_proxy: HotUpdateProxyConfig = resolve_proxy_env_from(|name: &str| match name {
        "EUV_UPDATE_URL" => Some("http://127.0.0.1:8787".to_string()),
        "EUV_PROXY_URL" => Some("http://127.0.0.1:7890/".to_string()),
        "HTTP_PROXY" => Some("http://ignored:8080".to_string()),
        _ => None,
    });
    assert_eq!(cfg_proxy.proxy_url_str(), Some("http://127.0.0.1:7890"));
    assert_eq!(cfg_proxy.effective_web_base_url(), "http://127.0.0.1:7890");

    let cfg_https_fallback: HotUpdateProxyConfig =
        resolve_proxy_env_from(|name: &str| match name {
            "HTTPS_PROXY" => Some("https://edge.proxy.dev/ota/".to_string()),
            _ => None,
        });
    assert_eq!(
        cfg_https_fallback.proxy_url_str(),
        Some("https://edge.proxy.dev/ota")
    );
    assert_eq!(
        cfg_https_fallback.effective_web_base_url(),
        "https://edge.proxy.dev/ota"
    );

    assert_eq!(
        encode_proxy_basic_auth("dev:secret"),
        "Basic ZGV2OnNlY3JldA=="
    );
    assert_eq!(
        encode_proxy_basic_auth("Basic ZGV2OnNlY3JldA=="),
        "Basic ZGV2OnNlY3JldA=="
    );
    assert_eq!(encode_proxy_basic_auth("Bearer tok123"), "Bearer tok123");

    let with_auth: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
        "http://127.0.0.1:8787".to_string(),
        Some("http://127.0.0.1:7890".to_string()),
        Some("dev:secret".to_string()),
        "canary".to_string(),
        true,
        15,
    );
    let client_cfg: UpdateClientConfig =
        with_auth.to_client_config("demo".to_string(), b"key-1".to_vec());
    assert_eq!(client_cfg.get_base_url(), "http://127.0.0.1:8787");
    assert_eq!(client_cfg.get_channel(), "canary");
    assert_eq!(client_cfg.proxy_url_str(), Some("http://127.0.0.1:7890"));
    assert_eq!(client_cfg.proxy_auth_str(), Some("dev:secret"));
    let all_platforms: [PlatformKind; 13] = [
        PlatformKind::Web,
        PlatformKind::Android,
        PlatformKind::Ios,
        PlatformKind::IpadOs,
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::HarmonyOs,
        PlatformKind::Wearable,
        PlatformKind::MiniApp,
        PlatformKind::QuickApp,
        PlatformKind::Terminal,
        PlatformKind::TerminalCli,
    ];
    for platform in all_platforms.iter().copied() {
        let plat_cfg: UpdateClientConfig =
            with_auth.to_platform_client_config(platform, "demo".to_string(), b"key-1".to_vec());
        assert_eq!(plat_cfg.proxy_url_str(), Some("http://127.0.0.1:7890"));
        assert_eq!(plat_cfg.proxy_auth_str(), Some("dev:secret"));
        let transport: HttpReleaseTransport = HttpReleaseTransport::from_client_config(&plat_cfg);
        assert_eq!(transport.proxy_url_str(), Some("http://127.0.0.1:7890"));
        assert_eq!(transport.proxy_auth_str(), Some("dev:secret"));
        let expected_mode: DeliveryChannelMode = match platform {
            PlatformKind::Ios
            | PlatformKind::IpadOs
            | PlatformKind::Wearable
            | PlatformKind::MiniApp
            | PlatformKind::QuickApp => DeliveryChannelMode::DeclarativeData,
            _ => DeliveryChannelMode::WasmComponent,
        };
        assert_eq!(plat_cfg.get_delivery_mode(), expected_mode);
    }
}

#[test]
fn wasm_vm_executes_rustc_style_globals_memory_copy_grow_select_and_byte_ops() {
    fn encode_section(id: u8, payload: &[u8]) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.push(id);
        write_uleb128(&mut out, payload.len() as u32);
        out.extend_from_slice(payload);
        out
    }
    let mut wasm: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    write_uleb128(&mut type_sec, 1);
    type_sec.extend_from_slice(&[0x60, 0x00, 0x01, 0x7F]);
    wasm.extend_from_slice(&encode_section(1, &type_sec));
    let mut func_sec: Vec<u8> = Vec::new();
    write_uleb128(&mut func_sec, 1);
    write_uleb128(&mut func_sec, 0);
    wasm.extend_from_slice(&encode_section(3, &func_sec));
    let mut mem_sec: Vec<u8> = Vec::new();
    write_uleb128(&mut mem_sec, 1);
    mem_sec.push(0x00);
    write_uleb128(&mut mem_sec, 1);
    wasm.extend_from_slice(&encode_section(5, &mem_sec));
    let mut global_sec: Vec<u8> = Vec::new();
    write_uleb128(&mut global_sec, 1);
    global_sec.push(0x7F);
    global_sec.push(0x01);
    global_sec.push(0x41);
    write_sleb128(&mut global_sec, 4096);
    global_sec.push(0x0B);
    wasm.extend_from_slice(&encode_section(6, &global_sec));
    let mut exp_sec: Vec<u8> = Vec::new();
    write_uleb128(&mut exp_sec, 1);
    let name: &[u8] = b"run_probe";
    write_uleb128(&mut exp_sec, name.len() as u32);
    exp_sec.extend_from_slice(name);
    exp_sec.push(0x00);
    write_uleb128(&mut exp_sec, 0);
    wasm.extend_from_slice(&encode_section(7, &exp_sec));
    let mut body: Vec<u8> = Vec::new();
    write_uleb128(&mut body, 1);
    write_uleb128(&mut body, 2);
    body.push(0x7F);
    body.push(0x23);
    write_uleb128(&mut body, 0);
    body.push(0x41);
    write_sleb128(&mut body, 64);
    body.push(0x6B);
    body.push(0x22);
    write_uleb128(&mut body, 0);
    body.push(0x24);
    write_uleb128(&mut body, 0);
    body.push(0x20);
    write_uleb128(&mut body, 0);
    body.push(0x41);
    write_sleb128(&mut body, 0xAB);
    body.push(0x3A);
    write_uleb128(&mut body, 0);
    write_uleb128(&mut body, 0);
    body.push(0x20);
    write_uleb128(&mut body, 0);
    body.push(0x41);
    write_sleb128(&mut body, 16);
    body.push(0x6A);
    body.push(0x20);
    write_uleb128(&mut body, 0);
    body.push(0x41);
    write_sleb128(&mut body, 1);
    body.push(0xFC);
    write_uleb128(&mut body, 0x0A);
    body.push(0x00);
    body.push(0x00);
    body.push(0x20);
    write_uleb128(&mut body, 0);
    body.push(0x2D);
    write_uleb128(&mut body, 0);
    write_uleb128(&mut body, 16);
    body.push(0x41);
    write_sleb128(&mut body, 1);
    body.push(0x40);
    body.push(0x00);
    body.push(0x6A);
    body.push(0x41);
    write_sleb128(&mut body, 999);
    body.push(0x41);
    write_sleb128(&mut body, 1);
    body.push(0x1B);
    body.push(0x21);
    write_uleb128(&mut body, 1);
    body.push(0x20);
    write_uleb128(&mut body, 1);
    body.push(0x3F);
    body.push(0x00);
    body.push(0x6A);
    body.push(0x0B);
    let mut code_sec: Vec<u8> = Vec::new();
    write_uleb128(&mut code_sec, 1);
    write_uleb128(&mut code_sec, body.len() as u32);
    code_sec.extend_from_slice(&body);
    wasm.extend_from_slice(&encode_section(10, &code_sec));
    let sandbox: WasmSandboxConfig = WasmSandboxConfig::default();
    let parsed: WasmParsedModule = parse_wasm_binary(&wasm, &sandbox).unwrap();
    assert_eq!(parsed.get_globals().len(), 1);
    assert_eq!(parsed.get_globals()[0].get_init_i32(), 4096);
    let out: WasmExecutionOutput =
        execute_wasm_export(&parsed, "run_probe", &[], &sandbox).unwrap();
    assert_eq!(out.get_return_value(), 0xAB + 1 + 2);
}

#[test]
fn hub_apply_prepared_release_handles_wasm_and_disk_cache_cold_start_with_previous_fallback() {
    reset_reactive_runtime();
    let key: &[u8] = b"euv-core-ota-test-key";
    let wasm_bytes: Vec<u8> = build_partial_widget_wasm("Live WASM Banner v1", 1, 0x2563EB);
    let wasm_sha: String = sha256_hex(&wasm_bytes);
    let mut art_v1: BlobArtifact = BlobArtifact::new(
        "promo_banner".to_string(),
        "1.0.0".to_string(),
        wasm_sha.clone(),
        wasm_bytes.len() as u64,
        ArtifactKind::WasmComponent,
    );
    let _: &mut BlobArtifact = art_v1
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_entrypoint(WASM_EXPORT_RENDER.to_string());
    let mut r1: RouteManifest = RouteManifest::new(
        "/dynamic-panel".to_string(),
        "promo_banner@1.0.0".to_string(),
    );
    let _: &mut RouteManifest = r1
        .set_slot_bindings(BTreeMap::from([(
            "promo_banner".to_string(),
            "promo_banner@1.0.0".to_string(),
        )]))
        .set_transitive_hashes(BTreeSet::from([wasm_sha.clone()]));
    let mut m1: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "euv-showcase".to_string(),
        "prod".to_string(),
        default_track_for(DYNAMIC_HOST_ABI_V1, DeliveryChannelMode::WasmComponent),
        1,
        DeliveryChannelMode::WasmComponent,
    );
    let _: &mut ReleaseManifest = m1
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_artifacts(BTreeMap::from([("promo_banner@1.0.0".to_string(), art_v1)]))
        .set_routes(BTreeMap::from([("/dynamic-panel".to_string(), r1)]));
    let _: &mut ReleaseManifest = m1.sign(key).unwrap();
    let m1_json: String = to_string_pretty(&m1).unwrap();
    let blobs_v1: BTreeMap<String, Vec<u8>> =
        BTreeMap::from([(wasm_sha.clone(), wasm_bytes.clone())]);

    let decl_spec: DynamicNodeSpec = DynamicNodeSpec::card("Declarative Banner v2".to_string());
    let decl_bytes: Vec<u8> = to_string_pretty(&decl_spec).unwrap().into_bytes();
    let decl_sha: String = sha256_hex(&decl_bytes);
    let mut art_v2: BlobArtifact = BlobArtifact::new(
        "promo_banner".to_string(),
        "2.0.0".to_string(),
        decl_sha.clone(),
        decl_bytes.len() as u64,
        ArtifactKind::DeclarativeSpec,
    );
    let _: &mut BlobArtifact = art_v2
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
    let mut r2: RouteManifest = RouteManifest::new(
        "/dynamic-panel".to_string(),
        "promo_banner@2.0.0".to_string(),
    );
    let _: &mut RouteManifest = r2
        .set_slot_bindings(BTreeMap::from([(
            "promo_banner".to_string(),
            "promo_banner@2.0.0".to_string(),
        )]))
        .set_transitive_hashes(BTreeSet::from([decl_sha.clone()]));
    let mut m2: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "euv-showcase".to_string(),
        "prod".to_string(),
        default_track_for(DYNAMIC_HOST_ABI_V1, DeliveryChannelMode::DeclarativeData),
        2,
        DeliveryChannelMode::DeclarativeData,
    );
    let _: &mut ReleaseManifest = m2
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_artifacts(BTreeMap::from([("promo_banner@2.0.0".to_string(), art_v2)]))
        .set_routes(BTreeMap::from([("/dynamic-panel".to_string(), r2)]));
    let _: &mut ReleaseManifest = m2.sign(key).unwrap();

    let cache_dir: PathBuf = env::temp_dir().join("euv_core_ota_cache_fallback_test");
    let _: io::Result<()> = fs::remove_dir_all(&cache_dir);
    let mut client_cfg: UpdateClientConfig = UpdateClientConfig::with_defaults(
        "http://127.0.0.1:8787".to_string(),
        "euv-showcase".to_string(),
        "prod".to_string(),
        key.to_vec(),
    );
    let _: &mut UpdateClientConfig = client_cfg.set_cache_dir(Some(cache_dir.clone()));

    let cand1: PreparedReleaseCandidate =
        UpdateClientConfig::prepare_verified_release_from_blobs(&client_cfg, &m1_json, &blobs_v1)
            .unwrap();
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let applied_v1: usize = hub.apply_prepared_release(&cand1).unwrap();
    assert_eq!(applied_v1, 2);
    assert_eq!(hub.component_version("promo_banner"), 1);
    assert_eq!(hub.page_version("/dynamic-panel"), 1);

    let blobs_dir: PathBuf = cache_dir.join(HOT_UPDATE_CACHE_BLOBS_DIR);
    fs::create_dir_all(&blobs_dir).unwrap();
    fs::write(blobs_dir.join(&wasm_sha), &wasm_bytes).unwrap();
    fs::write(blobs_dir.join(&decl_sha), &decl_bytes).unwrap();
    persist_active_manifest(&cache_dir, &m1).unwrap();
    persist_active_manifest(&cache_dir, &m2).unwrap();

    let cold_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let restored_v2: PreparedReleaseCandidate = cold_hub
        .restore_cached_hot_updates(&client_cfg)
        .unwrap()
        .expect("cold start restores v2 from active_manifest.json");
    assert_eq!(restored_v2.get_manifest().get_release_seq(), 2);
    assert!(restored_v2.is_restored_from_cache());
    assert_eq!(cold_hub.component_version("promo_banner"), 2);
    assert!(
        cold_hub
            .hot_update_status_signal()
            .get_untracked()
            .get_restored_from_cache()
    );

    fs::write(
        cache_dir.join(HOT_UPDATE_CACHE_ACTIVE_MANIFEST),
        b"{corrupt",
    )
    .unwrap();
    let fallback_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let restored_v1: PreparedReleaseCandidate = fallback_hub
        .restore_cached_hot_updates(&client_cfg)
        .unwrap()
        .expect("corrupt active manifest falls back to previous_manifest.json");
    assert_eq!(restored_v1.get_manifest().get_release_seq(), 1);
    assert_eq!(fallback_hub.component_version("promo_banner"), 1);
    let _: io::Result<()> = fs::remove_dir_all(&cache_dir);
}

#[test]
fn round7_guest_abi_wire_roundtrip_gradients_dashed_filedrop_gamepad_and_keycodes() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 240.0), 2.0);
    dl.push(DrawCommand::RadialGradientRect {
        rect: Rect::new(4.0, 8.0, 80.0, 60.0),
        gradient: RadialGradient::new(
            0.4,
            0.6,
            0.75,
            Color::rgba(255, 100, 20, 255),
            Color::rgba(10, 20, 40, 255),
        ),
        radius: CornerRadius::all(6.0),
    });
    dl.push(DrawCommand::ConicGradientRect {
        rect: Rect::new(92.0, 8.0, 80.0, 60.0),
        gradient: ConicGradient::new(
            0.5,
            0.5,
            30.0,
            Color::rgba(40, 200, 255, 255),
            Color::rgba(220, 40, 180, 255),
        ),
        radius: CornerRadius::all(12.0),
    });
    dl.push(DrawCommand::DashedLine {
        from: Point::new(10.0, 100.0),
        to: Point::new(200.0, 140.0),
        color: Color::rgba(200, 220, 240, 255),
        width: 2.5,
        dash: StrokeDash::new(8.0, 4.0, 1.5),
    });
    let mut wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&dl, &mut wire).unwrap();
    let mut decoded: DisplayList = DisplayList::default();
    DisplayListWireCodec::decode_into(&wire, &mut decoded).unwrap();
    assert_eq!(decoded.get_commands(), dl.get_commands());
    let wid: WindowId = WindowId::new(7);
    let mods: Modifiers = Modifiers::default();
    let events: Vec<GuestHostEvent> = vec![
        GuestHostEvent::Window(WindowEvent::FileDrop(
            wid,
            FileDropEvent::Hovered(vec!["a.rs".to_string()], Point::new(12.0, 24.0)),
        )),
        GuestHostEvent::Window(WindowEvent::FileDrop(
            wid,
            FileDropEvent::Dropped(vec!["b.rs".to_string()], Point::new(30.0, 40.0)),
        )),
        GuestHostEvent::Window(WindowEvent::FileDrop(wid, FileDropEvent::Cancelled)),
        GuestHostEvent::Window(WindowEvent::Gamepad(
            wid,
            GamepadEvent::Connected {
                id: 3,
                name: "Controller".to_string(),
            },
        )),
        GuestHostEvent::Window(WindowEvent::Gamepad(
            wid,
            GamepadEvent::Disconnected { id: 3 },
        )),
        GuestHostEvent::Window(WindowEvent::Gamepad(
            wid,
            GamepadEvent::Button {
                id: 3,
                button: GamepadButton::RightTrigger,
                pressed: true,
                value: 0.9,
            },
        )),
        GuestHostEvent::Window(WindowEvent::Gamepad(
            wid,
            GamepadEvent::Axis {
                id: 3,
                axis: GamepadAxis::RightStickY,
                value: -0.4,
            },
        )),
        GuestHostEvent::Window(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::F12, mods, false),
        )),
        GuestHostEvent::Window(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::NumpadEnter, mods, false),
        )),
        GuestHostEvent::Window(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::MediaPlayPause, mods, false),
        )),
        GuestHostEvent::Window(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::VolumeMute, mods, false),
        )),
    ];
    let mut ev_buf: Vec<u8> = Vec::new();
    for ev in events.iter() {
        GuestHostEventCodec::encode(ev, &mut ev_buf).unwrap();
        let back: GuestHostEvent = GuestHostEventCodec::decode(&ev_buf).unwrap();
        assert_eq!(&back, ev);
    }
    let all_extended_keys: [KeyCode; 38] = [
        KeyCode::Insert,
        KeyCode::CapsLock,
        KeyCode::PrintScreen,
        KeyCode::F1,
        KeyCode::F2,
        KeyCode::F3,
        KeyCode::F4,
        KeyCode::F5,
        KeyCode::F6,
        KeyCode::F7,
        KeyCode::F8,
        KeyCode::F9,
        KeyCode::F10,
        KeyCode::F11,
        KeyCode::F12,
        KeyCode::Numpad0,
        KeyCode::Numpad1,
        KeyCode::Numpad2,
        KeyCode::Numpad3,
        KeyCode::Numpad4,
        KeyCode::Numpad5,
        KeyCode::Numpad6,
        KeyCode::Numpad7,
        KeyCode::Numpad8,
        KeyCode::Numpad9,
        KeyCode::NumpadAdd,
        KeyCode::NumpadSubtract,
        KeyCode::NumpadMultiply,
        KeyCode::NumpadDivide,
        KeyCode::NumpadDecimal,
        KeyCode::NumpadEnter,
        KeyCode::MediaPlayPause,
        KeyCode::MediaStop,
        KeyCode::MediaNextTrack,
        KeyCode::MediaPrevTrack,
        KeyCode::VolumeUp,
        KeyCode::VolumeDown,
        KeyCode::VolumeMute,
    ];
    for code in all_extended_keys {
        let key_ev: GuestHostEvent =
            GuestHostEvent::Window(WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, true)));
        GuestHostEventCodec::encode(&key_ev, &mut ev_buf).unwrap();
        let back: GuestHostEvent = GuestHostEventCodec::decode(&ev_buf).unwrap();
        assert_eq!(back, key_ev);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn ota_https_base_url_and_socket_port_resolution_validate_scheme_and_control_chars() {
    assert_eq!(
        parse_update_base_url("http://127.0.0.1:8787/").unwrap(),
        (false, "127.0.0.1:8787", "")
    );
    assert_eq!(
        parse_update_base_url("HTTPS://ota.example.com:8443/v2/edge/").unwrap(),
        (true, "ota.example.com:8443", "v2/edge")
    );
    assert_eq!(
        parse_update_base_url("HtTp://localhost/prefix").unwrap(),
        (false, "localhost", "prefix")
    );
    assert!(parse_update_base_url("https://").is_err());
    assert!(parse_update_base_url("https:///only-path").is_err());
    assert!(parse_update_base_url("ftp://example.com").is_err());
    assert!(parse_update_base_url("https://example.com/ota\r\nX-Injected: 1").is_err());
    assert!(parse_update_base_url("https://example.com/ota\0bad").is_err());
    assert!(parse_update_base_url("https://example.com/ota bad").is_err());
    let http_addrs: Vec<SocketAddr> =
        resolve_http_socket_addrs("127.0.0.1", DEFAULT_UPDATE_HTTP_PORT).unwrap();
    assert_eq!(http_addrs[0].port(), 80);
    let https_addrs: Vec<SocketAddr> =
        resolve_http_socket_addrs("127.0.0.1", DEFAULT_UPDATE_HTTPS_PORT).unwrap();
    assert_eq!(https_addrs[0].port(), 443);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn ota_curl_get_and_sse_args_status_parser_and_sse_line_processor() {
    let get_args: Vec<String> = build_ota_curl_get_args(
        "https://ota.example.com/v1/blobs/abc",
        &[("Range", "bytes=128-")],
        4_500,
        Some("http://proxy.local:7890"),
        Some("dev:secret"),
    )
    .unwrap();
    assert!(get_args.iter().any(|arg: &String| arg == "-sS"));
    assert!(get_args.iter().any(|arg: &String| arg == "--location"));
    assert!(
        get_args
            .windows(2)
            .any(|pair: &[String]| { pair[0] == "--connect-timeout" && pair[1] == "5" })
    );
    assert!(
        get_args
            .windows(2)
            .any(|pair: &[String]| { pair[0] == "--max-time" && pair[1] == "5" })
    );
    assert!(get_args.windows(2).any(|pair: &[String]| {
        pair[0] == "-w" && pair[1] == "\n__EUV_HTTP_STATUS__:%{http_code}"
    }));
    assert!(
        get_args.windows(2).any(|pair: &[String]| {
            pair[0] == "--proxy" && pair[1] == "http://proxy.local:7890"
        })
    );
    assert!(get_args.windows(2).any(|pair: &[String]| {
        pair[0] == "--proxy-header" && pair[1].starts_with("Proxy-Authorization: Basic ")
    }));
    assert!(
        get_args
            .windows(2)
            .any(|pair: &[String]| { pair[0] == "-H" && pair[1] == "Range: bytes=128-" })
    );
    assert_eq!(
        get_args.last().map(String::as_str),
        Some("https://ota.example.com/v1/blobs/abc")
    );
    assert!(
        build_ota_curl_get_args(
            "https://ota.example.com/v1/blobs/abc",
            &[("Range", "bytes=0-\r\nInjected: yes")],
            1_000,
            None,
            None,
        )
        .is_err()
    );
    assert!(
        build_ota_curl_get_args(
            "https://ota.example.com/v1/blobs/abc",
            &[],
            1_000,
            Some("http://proxy.local:7890"),
            Some("user:pass\0bad"),
        )
        .is_err()
    );
    let sse_args: Vec<String> = build_ota_curl_sse_args(
        "https://ota.example.com/v1/projects/app/channels/prod/events",
        Some("42"),
        3_000,
        Some("https://proxy.example.com:8443"),
        Some("Bearer tok123"),
    )
    .unwrap();
    assert!(sse_args.iter().any(|arg: &String| arg == "-sS"));
    assert!(sse_args.iter().any(|arg: &String| arg == "-N"));
    assert!(sse_args.iter().any(|arg: &String| arg == "--no-buffer"));
    assert!(
        sse_args
            .windows(2)
            .any(|pair: &[String]| { pair[0] == "-H" && pair[1] == "Last-Event-ID: 42" })
    );
    assert!(sse_args.windows(2).any(|pair: &[String]| {
        pair[0] == "--proxy-header" && pair[1] == "Proxy-Authorization: Bearer tok123"
    }));
    assert!(
        build_ota_curl_sse_args(
            "https://ota.example.com/events",
            Some("42\nbad"),
            3_000,
            None,
            None,
        )
        .is_err()
    );
    let raw_bin: Vec<u8> = [
        b"\x00asm\x01\x00\x00\x00\n__EUV_HTTP_STATUS__:999-body".as_slice(),
        b"\n__EUV_HTTP_STATUS__:206",
    ]
    .concat();
    let (status_ok, body_ok): (u16, Vec<u8>) = parse_curl_status_response(&raw_bin).unwrap();
    assert_eq!(status_ok, 206);
    assert_eq!(
        body_ok,
        b"\x00asm\x01\x00\x00\x00\n__EUV_HTTP_STATUS__:999-body"
    );
    assert_eq!(
        parse_curl_status_response(b"\n__EUV_HTTP_STATUS__:200").unwrap(),
        (200, Vec::new())
    );
    assert!(parse_curl_status_response(b"body-without-marker").is_err());
    assert!(parse_curl_status_response(b"body\n__EUV_HTTP_STATUS__:000").is_err());
    assert!(parse_curl_status_response(b"body\n__EUV_HTTP_STATUS__:abc").is_err());
    let mut cur_id: Option<String> = None;
    let mut cur_event: Option<String> = None;
    let mut cur_data: String = String::new();
    let base_url: &str = "https://ota.example.com";
    assert!(
        process_sse_wire_line(
            ": keepalive\n",
            base_url,
            &mut cur_id,
            &mut cur_event,
            &mut cur_data
        )
        .is_none()
    );
    assert!(
        process_sse_wire_line(
            "id: 77\r\n",
            base_url,
            &mut cur_id,
            &mut cur_event,
            &mut cur_data
        )
        .is_none()
    );
    assert!(
        process_sse_wire_line(
            "event: release.activated\n",
            base_url,
            &mut cur_id,
            &mut cur_event,
            &mut cur_data
        )
        .is_none()
    );
    let evt_json: String = to_string(&ReleaseActivatedEvent {
        event_schema: 1,
        project: "app".to_string(),
        channel: "prod".to_string(),
        track: "default".to_string(),
        from_release: 76,
        to_release: 77,
        manifest_sha256: "a".repeat(64),
        affected_routes: vec!["/".to_string()],
        server_url: base_url.to_string(),
        advertised_urls: Vec::new(),
    })
    .unwrap();
    let split_idx: usize = evt_json.find(',').unwrap() + 1;
    let part_one: String = format!("data: {}\n", &evt_json[..split_idx]);
    let part_two: String = format!("data: {}\n", &evt_json[split_idx..]);
    assert!(
        process_sse_wire_line(
            &part_one,
            base_url,
            &mut cur_id,
            &mut cur_event,
            &mut cur_data
        )
        .is_none()
    );
    assert!(
        process_sse_wire_line(
            &part_two,
            base_url,
            &mut cur_id,
            &mut cur_event,
            &mut cur_data
        )
        .is_none()
    );
    let (cursor, parsed_evt): (String, ReleaseActivatedEvent) =
        process_sse_wire_line("\r\n", base_url, &mut cur_id, &mut cur_event, &mut cur_data)
            .unwrap();
    assert_eq!(cursor, "77");
    assert_eq!(parsed_evt.get_to_release(), 77);
    assert!(cur_id.is_none());
    assert!(cur_event.is_none());
    assert!(cur_data.is_empty());
    let _: Option<(String, ReleaseActivatedEvent)> = process_sse_wire_line(
        "event: heartbeat\n",
        base_url,
        &mut cur_id,
        &mut cur_event,
        &mut cur_data,
    );
    let _: Option<(String, ReleaseActivatedEvent)> = process_sse_wire_line(
        &format!("data: {evt_json}\n"),
        base_url,
        &mut cur_id,
        &mut cur_event,
        &mut cur_data,
    );
    assert!(
        process_sse_wire_line("", base_url, &mut cur_id, &mut cur_event, &mut cur_data).is_none()
    );
}

#[test]
fn mount_dynamic_unsubscribes_action_listener_when_owner_scope_disposes_and_remounts() {
    reset_reactive_runtime();
    let mut app: App = make_headless_app();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let show_slot: Signal<bool> = Signal::new(true);
    let fired_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fired_for_cb: Rc<Cell<u32>> = Rc::clone(&fired_count);
    let slot_key_str: String = SlotKey::from_str_key("product-card").scoped_for_route("/cleanup");
    let slot_key_mount: String = slot_key_str.clone();
    let _: NodeId = app.mount(move || {
        let mut cx: Context = current_context();
        let root: NodeId = cx.view(Style::default().column());
        let fired_inner: Rc<Cell<u32>> = Rc::clone(&fired_for_cb);
        let key_inner: String = slot_key_mount.clone();
        cx.bind_children(root, move || {
            if !show_slot.get() {
                return Vec::new();
            }
            let mut inner_cx: Context = current_context();
            let fired_handler: Rc<Cell<u32>> = Rc::clone(&fired_inner);
            let node: NodeId = inner_cx.mount_dynamic::<ProductCardContract, _>(
                SlotKey::new(key_inner.clone()),
                ProductCardProps::new("sku-clean".to_string(), 1),
                move |_ev: ProductCardEvent| {
                    fired_handler.set(fired_handler.get().saturating_add(1));
                },
            );
            vec![node]
        });
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let action_evt: DynamicActionEvent = DynamicActionEvent::new(
        slot_key_str.clone(),
        PRODUCT_CARD_ACTION_INC.to_string(),
        String::new(),
    );
    assert_eq!(hub.inner.borrow().action_handlers.len(), 1);
    hub.dispatch_action(action_evt.clone());
    assert_eq!(fired_count.get(), 1);
    let _: bool = show_slot.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(hub.inner.borrow().action_handlers.len(), 0);
    hub.dispatch_action(action_evt.clone());
    assert_eq!(fired_count.get(), 1);
    for cycle in 0..3u32 {
        let _: bool = show_slot.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(hub.inner.borrow().action_handlers.len(), 1);
        hub.dispatch_action(action_evt.clone());
        assert_eq!(fired_count.get(), 2 + cycle);
        let _: bool = show_slot.set(false);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(hub.inner.borrow().action_handlers.len(), 0);
    }
    hub.dispatch_action(action_evt);
    assert_eq!(fired_count.get(), 4);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_https_ota_get_and_sse_curl_paths_handle_refused_endpoints_and_headers() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let closed_port: u16 = listener.local_addr().unwrap().port();
    drop(listener);
    let authority: String = format!("127.0.0.1:{closed_port}");
    assert!(parse_curl_status_response(b"body\n__EUV_HTTP_STATUS__:\xff").is_err());
    assert!(
        build_ota_curl_get_args(
            "https://ota.example.com/v1/manifest",
            &[("Bad\r\nHeader", "v")],
            1_000,
            None,
            None,
        )
        .is_err()
    );
    assert!(
        build_ota_curl_get_args(
            "https://ota.example.com/v1/manifest",
            &[],
            1_000,
            Some("http://127.0.0.1:8080"),
            Some("bad\nauth"),
        )
        .is_err()
    );
    assert!(
        build_ota_curl_sse_args(
            "https://ota.example.com/v1/events",
            Some("bad\r\nid"),
            1_000,
            None,
            None,
        )
        .is_err()
    );
    assert!(
        build_ota_curl_sse_args(
            "https://ota.example.com/v1/events",
            None,
            1_000,
            Some("http://127.0.0.1:8080"),
            Some("bad\rauth"),
        )
        .is_err()
    );
    let sse_args: Vec<String> = build_ota_curl_sse_args(
        "https://ota.example.com/v1/events",
        Some("42"),
        2_000,
        Some("http://127.0.0.1:8080"),
        Some("user:pass"),
    )
    .unwrap();
    assert!(
        sse_args
            .iter()
            .any(|arg: &String| arg.contains("Last-Event-ID: 42"))
    );
    assert!(sse_args.iter().any(|arg: &String| arg == "--proxy"));
    assert!(
        sse_args
            .iter()
            .any(|arg: &String| arg.contains("Proxy-Authorization: Basic"))
    );
    let get_res: Result<(u16, Vec<u8>), DynamicReleaseError> = http_get_once_with_proxy(
        true,
        &authority,
        "/v1/projects/app/channels/prod/manifest",
        &[("X-Client", "test")],
        1_000,
        None,
        None,
    );
    assert!(get_res.is_err());
    let mut cfg: UpdateClientConfig = UpdateClientConfig::with_defaults(
        format!("https://{authority}"),
        "app".to_string(),
        "prod".to_string(),
        b"test-key".to_vec(),
    );
    let _: &mut UpdateClientConfig = cfg.set_http_timeout_ms(500).set_reconnect_backoff_ms(500);
    let attention: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let mut handle: UpdateWorkerHandle = start_updates_with_attention(
        cfg,
        Arc::new(DefaultStateMigrator::default()),
        None,
        Arc::clone(&attention),
    )
    .unwrap();
    let deadline: Instant = Instant::now() + Duration::from_secs(3);
    while handle.sse_connect_count() == 0 && Instant::now() < deadline {
        sleep(Duration::from_millis(20));
    }
    assert!(handle.sse_connect_count() >= 1);
    handle.stop();
}
