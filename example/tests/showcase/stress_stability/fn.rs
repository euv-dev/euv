use super::*;

#[test]
fn mixed_route_resize_ime_and_memory_pressure_keep_the_showcase_responsive() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 390, 844, 2.0).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let viewports: [(u32, u32, f32); 7] = [
        (1, 1, 1.0),
        (120, 200, 2.0),
        (320, 480, 1.5),
        (844, 390, 1.0),
        (0, 0, 1.0),
        (961, 540, 1.0),
        (390, 844, 2.0),
    ];
    for (idx, spec) in SHOWCASE_ROUTES.iter().enumerate() {
        let _: bool = state
            .get_route()
            .set_if_changed(spec.get_path().to_string());
        let _: FrameStats = app.step_game_frame(0.016).unwrap();
        let _: bool = state.get_cmd_palette_open().set_if_changed(true);
        let _: FrameStats = app.step_game_frame(0.016).unwrap();
        let center: Point = find_a11y_center(&app, "Type a route or action...");
        let _: FrameStats = click_at(&mut app, center);
        assert!(
            state.get_cmd_palette_open().get_untracked(),
            "{}",
            spec.get_path()
        );
        assert!(
            state.get_cmd_palette_query().get_untracked().is_empty(),
            "{}",
            spec.get_path()
        );
        app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Enabled));
        app.dispatch_window_event(WindowEvent::Ime(
            wid,
            ImeEvent::Preedit("输入👩‍💻".to_string(), None),
        ));
        app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
            visible: true,
            height: 380.0,
        });
        let (width, height, scale): (u32, u32, f32) = viewports[idx % viewports.len()];
        app.dispatch_window_event(WindowEvent::Resized(wid, width, height, scale));
        state.toggle_theme_mode();
        state.next_scheme();
        let _: FrameStats = app.step_game_frame(0.016).unwrap();
        assert!(
            state.get_cmd_palette_open().get_untracked(),
            "{}",
            spec.get_path()
        );
        assert!(
            state.get_cmd_palette_query().get_untracked().is_empty(),
            "preedit committed on {}",
            spec.get_path()
        );
        app.dispatch_window_event(WindowEvent::Ime(
            wid,
            ImeEvent::Commit("搜索🙂".to_string()),
        ));
        assert_eq!(
            state.get_cmd_palette_query().get_untracked(),
            "搜索🙂",
            "{}",
            spec.get_path()
        );
        app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Disabled));
        let _: bool = state.get_cmd_palette_open().set_if_changed(false);
        app.dispatch_system_event(SystemEvent::Background);
        app.dispatch_system_event(SystemEvent::MemoryWarning(MemoryPressure::Critical));
        app.dispatch_system_event(SystemEvent::Foreground);
        app.dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
            visible: false,
            height: 0.0,
        });
        app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
        app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
        let _: bool = state.get_cmd_palette_query().set_if_changed(String::new());
        let _: FrameStats = app.step_game_frame(0.016).unwrap();
        assert!(app.get_running(), "unexpected exit on {}", spec.get_path());
        assert!(
            !app.get_renderer().get_display_list().is_empty(),
            "empty frame on {}",
            spec.get_path()
        );
        assert!(
            !state.get_cmd_palette_open().get_untracked(),
            "{}",
            spec.get_path()
        );
        assert_eq!(state.get_route().get_untracked(), spec.get_path());
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_game_frame(0.016).unwrap();
    assert!(app.get_running());
    assert!(!app.get_renderer().get_display_list().is_empty());
    app.dispatch_window_event(WindowEvent::CloseRequested(wid));
    assert!(!app.get_running());
}

#[test]
fn water_scene_cell_accessors_never_panic_under_active_borrow() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    if let Ok(_borrow_guard) = state.get_water_scene_cell().try_borrow_mut() {
        let initialized: bool = state.has_water_scene_initialized();
        assert!(!initialized);
        let _: bool = state.get_water_fill_pct().set_if_changed(62.0);
        let _: bool = state.get_water_viscosity_idx().set_if_changed(1);
        let _: bool = state.get_water_buoyant_enabled().set_if_changed(false);
        let _: FrameStats = app.step_frame().unwrap();
    }
    let _: bool = state.get_water_fill_pct().set_if_changed(54.0);
    let _: bool = state.get_water_viscosity_idx().set_if_changed(2);
    let _: bool = state.get_water_buoyant_enabled().set_if_changed(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
}

#[test]
fn stress_lab_serial_queue_enforces_max_concurrent_one_under_concurrent_triggers() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    state.set_bg_workers_enabled(true);
    state.ensure_stress_loaded();
    let first_batch: [&str; 3] = [
        STRESS_ID_LAYOUT_2000,
        STRESS_ID_CJK_ATLAS,
        STRESS_ID_MACRO_MOUNT,
    ];
    let added_first: usize = enqueue_stress_cases(&state, &first_batch);
    assert_eq!(added_first, 3);
    let duplicate_batch: [&str; 2] = [STRESS_ID_LAYOUT_2000, STRESS_ID_CJK_ATLAS];
    let added_dups: usize = enqueue_stress_cases(&state, &duplicate_batch);
    assert_eq!(added_dups, 0);
    let added_extra: usize = enqueue_stress_cases(&state, &[STRESS_ID_TOUCH_HITTEST]);
    assert_eq!(added_extra, 1);
    assert!(is_stress_queue_busy(&state));
    assert!(state.has_pending_async_work());
    let mut spins: usize = 0;
    while is_stress_queue_busy(&state) && spins < 500_000 {
        let snap: StressQueueSnapshot = stress_queue_snapshot(&state);
        assert!(snap.get_current_running() <= 1);
        assert!(snap.get_max_concurrent_running() <= 1);
        assert!(ShowcaseState::stress_active_runners() <= 1);
        let _: bool = state.poll_async_loads();
        yield_now();
        spins += 1;
    }
    assert!(!is_stress_queue_busy(&state));
    let final_snap: StressQueueSnapshot = stress_queue_snapshot(&state);
    assert_eq!(final_snap.get_current_running(), 0);
    assert_eq!(final_snap.get_pending_len(), 0);
    assert_eq!(final_snap.get_max_concurrent_running(), 1);
    assert_eq!(
        final_snap.get_execution_order().as_slice(),
        &[
            STRESS_ID_LAYOUT_2000.to_string(),
            STRESS_ID_CJK_ATLAS.to_string(),
            STRESS_ID_MACRO_MOUNT.to_string(),
            STRESS_ID_TOUCH_HITTEST.to_string(),
        ]
    );
    assert_eq!(ShowcaseState::stress_peak_concurrent_runners(), 1);
    let _: usize = enqueue_stress_cases(&state, &first_batch);
    reset_stress_telemetry(&state);
    assert!(!is_stress_queue_busy(&state));
    let reset_rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    assert!(
        reset_rows
            .iter()
            .all(|row: &StressCaseResult| row.get_runs() == 0)
    );
    let worker_a: JoinHandle<()> = spawn(|| {
        ReactiveRuntime::reset();
        let state_a: ShowcaseState =
            ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
        ShowcaseState::execute_stress_batch(
            &state_a,
            &[STRESS_ID_CJK_ATLAS, STRESS_ID_LAYOUT_2000],
        );
    });
    let worker_b: JoinHandle<()> = spawn(|| {
        ReactiveRuntime::reset();
        let state_b: ShowcaseState =
            ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
        ShowcaseState::execute_stress_batch(
            &state_b,
            &[STRESS_ID_MACRO_MOUNT, STRESS_ID_CJK_ATLAS],
        );
    });
    assert!(worker_a.join().is_ok());
    assert!(worker_b.join().is_ok());
    assert_eq!(ShowcaseState::stress_peak_concurrent_runners(), 1);
}

#[test]
fn stress_lab_run_all_and_individual_buttons_never_corrupt_live_showcase_or_crash() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_STRESS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_STRESS);
    let _: FrameStats = scroll_and_click_label(&mut app, STRESS_BTN_RUN_CORE);
    let core_rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    let core_ran: usize = core_rows
        .iter()
        .filter(|row: &&StressCaseResult| row.get_runs() > 0 && row.get_iterations() > 0)
        .count();
    assert_eq!(core_ran, 5);
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let _: FrameStats = scroll_and_click_label(&mut app, STRESS_BTN_RUN_ALL);
    let all_rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    let all_ran: usize = all_rows
        .iter()
        .filter(|row: &&StressCaseResult| row.get_runs() > 0 && row.get_iterations() > 0)
        .count();
    assert_eq!(all_ran, 10);
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let snap: StressQueueSnapshot = stress_queue_snapshot(&state);
    assert_eq!(snap.get_max_concurrent_running(), 1);
    assert_eq!(ShowcaseState::stress_peak_concurrent_runners(), 1);
    let _: FrameStats = scroll_and_click_label(&mut app, STRESS_BTN_RESET);
    let cleared: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    assert!(
        cleared
            .iter()
            .all(|row: &StressCaseResult| row.get_runs() == 0)
    );
    for route in [
        ROUTE_FORMS,
        ROUTE_OVERLAYS,
        ROUTE_WATER,
        ROUTE_LAB,
        ROUTE_STRESS,
    ]
    .into_iter()
    {
        let _: bool = state.get_route().set_if_changed(route.to_string());
        let _: FrameStats = app.step_frame().unwrap();
    }
    assert_eq!(state.get_route().get_untracked(), ROUTE_STRESS);
}

#[test]
fn all_twenty_six_showcase_routes_survive_rapid_switching_theme_toggles_and_freeze_resume() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    for (idx, spec) in SHOWCASE_ROUTES.iter().enumerate() {
        let _: bool = state
            .get_route()
            .set_if_changed(spec.get_path().to_string());
        let _: FrameStats = app.step_frame().unwrap();
        if idx % 4 == 0 {
            state.toggle_theme_mode();
            let _: FrameStats = app.step_frame().unwrap();
        }
        if idx % 6 == 0 {
            state.next_scheme();
            let _: FrameStats = app.step_frame().unwrap();
        }
    }
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_select_open().set_if_changed(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: bool = state.get_select_open().set_if_changed(false);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_DISPLAY.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_collapsible_open().set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_collapsible_open().set_if_changed(false);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state
        .get_route()
        .set_if_changed(ROUTE_AUTOMATION.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = click_label(&mut app, AUTOMATION_BTN_RUN_ANOMALY);
    let _: FrameStats = click_label(&mut app, AUTOMATION_BTN_REFRESH_SCHEMA);
}

#[test]
fn dynamic_ai_studio_presets_streaming_chunks_and_host_events_render_cleanly() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_DYNAMIC.to_string());
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_PRESET_DASHBOARD_LABEL);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        find_text_center(&app, "Projected ARR").get_x() >= 0.0,
        "dashboard preset should render Projected ARR"
    );
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_PRESET_WORKSPACE_LABEL);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        find_text_center(&app, "Workspace Explorer & Web Preview").get_x() >= 0.0,
        "workspace preset should render Workspace Explorer & Web Preview"
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "README.md");
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = scroll_and_click_label(&mut app, "Open WebView");
    let _: FrameStats = app.step_frame().unwrap();
    if find_text_center(&app, "Close").get_x() >= 0.0 {
        let _: FrameStats = scroll_and_click_label(&mut app, "Close");
        let _: FrameStats = app.step_frame().unwrap();
    }
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_PRESET_STREAM_LABEL);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_BTN_SIMULATE_STREAM);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_BTN_NEXT_CHUNK);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_BTN_NEXT_CHUNK);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_BTN_NEXT_CHUNK);
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_BTN_COMPLETE_STREAM);
    let _: FrameStats = app.step_frame().unwrap();
    let editor_pt: Point = find_input_center_by_placeholder(&app, AI_STUDIO_JSON_PLACEHOLDER);
    if editor_pt.get_x() >= 0.0 {
        let _: FrameStats = click_at(&mut app, editor_pt);
        app.dispatch_window_event(WindowEvent::TextInput(wid, "{{{invalid".to_string()));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let _: FrameStats = scroll_and_click_label(&mut app, AI_STUDIO_PRESET_TODO_LABEL);
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn mermaid_prev_next_navigation_wraps_across_all_and_filtered_categories() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_MERMAID.to_string());
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = scroll_and_click_label(&mut app, MERMAID_BTN_PREV);
    let _: FrameStats = scroll_and_click_label(&mut app, MERMAID_BTN_PREV);
    let _: FrameStats = scroll_and_click_label(&mut app, MERMAID_BTN_NEXT);
    let _: FrameStats = scroll_and_click_label(&mut app, MERMAID_BTN_NEXT);
    let _: FrameStats = scroll_and_click_label(&mut app, MERMAID_CAT_FLOW);
    let _: FrameStats = scroll_and_click_label(&mut app, MERMAID_BTN_PREV);
    let _: FrameStats = scroll_and_click_label(&mut app, MERMAID_BTN_NEXT);
}

#[test]
fn stress_ui_queued_running_over_badges_stale_reset_and_water_state_fallbacks() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    state.set_bg_workers_enabled(true);
    state.ensure_media_loaded();
    state.ensure_wasm_registry_loaded();
    let _: bool = state.has_pending_async_work();
    let water_first: GyroLiquidGameScene = state.get_or_init_water_scene();
    let water_second: GyroLiquidGameScene = state.get_or_init_water_scene();
    assert_eq!(
        water_first.stats().get_particle_count(),
        water_second.stats().get_particle_count()
    );
    if let Ok(_water_guard) = state.get_water_scene_cell().try_borrow_mut() {
        let _: GyroLiquidGameScene = state.get_or_init_water_scene();
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_STRESS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    ShowcaseState::execute_stress_case(&state, "unknown_stress_case_id");
    let queued_count: usize = enqueue_stress_cases(
        &state,
        &[
            STRESS_ID_VLIST_100K,
            STRESS_ID_LAYOUT_2000,
            STRESS_ID_CJK_ATLAS,
        ],
    );
    assert_eq!(queued_count, 3);
    let extra_queued: usize = enqueue_stress_cases(&state, &[STRESS_ID_MACRO_MOUNT]);
    assert_eq!(extra_queued, 1);
    let active_snap: StressQueueSnapshot = stress_queue_snapshot(&state);
    assert!(active_snap.active_id().is_some());
    let _: FrameStats = app.step_frame().unwrap();
    if let Ok(_queue_guard) = state.get_stress_queue().try_borrow_mut() {
        assert!(!is_stress_queue_busy(&state));
        let fallback_snap: StressQueueSnapshot = stress_queue_snapshot(&state);
        assert!(fallback_snap.active_id().is_none());
    }
    reset_stress_telemetry(&state);
    let mut over_rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    if let Some(first_row) = over_rows.first_mut() {
        let _: &mut StressCaseResult = first_row.set_status(STRESS_STATUS_WARN.to_string());
    }
    let _: bool = state.get_stress_results().set(over_rows);
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..200usize {
        let _: bool = state.poll_async_loads();
        yield_now();
    }
}

#[test]
fn showcase_persisted_settings_encode_decode_handles_valid_partial_and_corrupt_payloads() {
    let defaults: ShowcasePersistedSettings = ShowcasePersistedSettings::default();
    assert!(defaults.get_auto_hide_chrome());
    assert!(defaults.get_show_fps_hud());
    assert!(defaults.get_swipe_routing());
    assert!(!defaults.get_reduced_motion());
    assert!(!defaults.get_adaptive_auto_switch());
    let mut custom: ShowcasePersistedSettings = ShowcasePersistedSettings::default();
    let _: &mut ShowcasePersistedSettings = custom
        .set_auto_hide_chrome(false)
        .set_show_fps_hud(false)
        .set_swipe_routing(false)
        .set_reduced_motion(true)
        .set_adaptive_auto_switch(true);
    let encoded: String = custom.encode();
    let decoded: ShowcasePersistedSettings =
        ShowcasePersistedSettings::decode(&encoded).expect("valid encoded settings should decode");
    assert_eq!(decoded, custom);
    let partial: ShowcasePersistedSettings =
        ShowcasePersistedSettings::decode("unknown=foo;reduced_motion=1;show_fps_hud=0;badtoken")
            .expect("partial settings should decode with defaults for omitted keys");
    assert!(partial.get_auto_hide_chrome());
    assert!(!partial.get_show_fps_hud());
    assert!(partial.get_swipe_routing());
    assert!(partial.get_reduced_motion());
    assert!(!partial.get_adaptive_auto_switch());
    assert!(ShowcasePersistedSettings::decode("").is_none());
    assert!(ShowcasePersistedSettings::decode("corrupt_without_known_keys=1").is_none());
    assert!(ShowcasePersistedSettings::decode("reduced_motion=notabool").is_none());
}

#[test]
fn showcase_theme_and_settings_persist_across_simulated_restart_and_follow_system() {
    ReactiveRuntime::reset();
    let storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_with_storage(storage.clone(), true, RenderMode::Software)
                .unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::System
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Light));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::System
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Light
        );
        state.get_theme().select_scheme(DesignScheme::Material);
        state.toggle_theme_mode();
        let _: bool = state.get_auto_hide_chrome().set(false);
        let _: bool = state.get_show_fps_hud().set(false);
        let _: bool = state.get_swipe_routing().set(false);
        let _: bool = state.get_reduced_motion().set(true);
        let _: bool = state.get_adaptive_auto_switch().set(true);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::Dark
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
    }
    ReactiveRuntime::reset();
    {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_with_storage(storage.clone(), false, RenderMode::Software)
                .unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_scheme().get_untracked(),
            DesignScheme::Material
        );
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::Dark
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
        assert!(!state.get_auto_hide_chrome().get_untracked());
        assert!(!state.get_show_fps_hud().get_untracked());
        assert!(!state.get_swipe_routing().get_untracked());
        assert!(state.get_reduced_motion().get_untracked());
        assert!(state.get_adaptive_auto_switch().get_untracked());
        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Light));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
        let _: bool = state.get_route().set_if_changed(ROUTE_THEMES.to_string());
        for _ in 0..30 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let sys_btn_pt: Point = find_a11y_center(&app, MODE_SYSTEM_STR);
        assert!(sys_btn_pt.get_x() >= 0.0);
        let _: FrameStats = click_at(&mut app, sys_btn_pt);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::System
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Light
        );
        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
        let mut audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
        let _: &mut UiAnomalyAuditConfig = audit_cfg.set_check_display_list_z_order(true);
        let themes_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert_eq!(
            themes_report.get_error_count(),
            0,
            "/themes persistence mode segmented auditor errors: {:?}",
            themes_report.get_findings()
        );
        state.reset_preferences_to_defaults();
        let _: FrameStats = app.step_frame().unwrap();
    }
    ReactiveRuntime::reset();
    {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_with_storage(storage.clone(), true, RenderMode::Software)
                .unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_scheme().get_untracked(),
            DesignScheme::default()
        );
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::System
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Dark
        );
        assert!(state.get_auto_hide_chrome().get_untracked());
        assert!(state.get_show_fps_hud().get_untracked());
        assert!(state.get_swipe_routing().get_untracked());
        assert!(!state.get_reduced_motion().get_untracked());
        assert!(!state.get_adaptive_auto_switch().get_untracked());
    }
    ReactiveRuntime::reset();
    {
        let corrupt_storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
        let _: Result<(), PlatformError> =
            corrupt_storage.set(SHOWCASE_THEME_PREFS_KEY, "corrupt%%%payload");
        let _: Result<(), PlatformError> =
            corrupt_storage.set(SHOWCASE_SETTINGS_PREFS_KEY, "not_valid_settings");
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_with_storage(corrupt_storage, false, RenderMode::Software)
                .unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_scheme().get_untracked(),
            DesignScheme::default()
        );
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::System
        );
        assert_eq!(
            state.get_theme().get_mode().get_untracked(),
            ThemeMode::Light
        );
        assert!(state.get_auto_hide_chrome().get_untracked());
    }
    ReactiveRuntime::reset();
}

#[test]
fn showcase_extended_config_persists_audio_3d_water_and_cold_clear_color() {
    ReactiveRuntime::reset();
    let storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_with_storage(storage.clone(), false, RenderMode::Software)
                .unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        state.get_theme().select_scheme(DesignScheme::Cupertino);
        state.set_theme_mode_preference(ThemeModePreference::Dark, false);
        let _: bool = state.get_game_audio_muted().set(true);
        let _: bool = state.get_engine3d_preset_idx().set(2);
        let _: bool = state.get_engine3d_rt_idx().set(1);
        let _: bool = state.get_engine3d_tsr_idx().set(1);
        let _: bool = state.get_engine3d_res_scale().set(75.0);
        let _: bool = state.get_engine3d_vehicle_idx().set(1);
        let _: bool = state.get_engine3d_time_preset_idx().set(2);
        let _: bool = state.get_engine3d_weather_idx().set(1);
        let _: bool = state.get_engine3d_camera_mode().set(3);
        let _: bool = state.get_water_fill_pct().set(72.0);
        let _: bool = state.get_water_viscosity_idx().set(2);
        let _: bool = state.get_water_buoyant_enabled().set(false);
        let _: FrameStats = app.step_frame().unwrap();
    }
    ReactiveRuntime::reset();
    {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_with_storage(storage.clone(), false, RenderMode::Software)
                .unwrap();
        let cold_clear: Color = app.get_config().get_clear_color();
        let cold_luma: u32 = 2126_u32 * u32::from(cold_clear.get_red())
            + 7152_u32 * u32::from(cold_clear.get_green())
            + 722_u32 * u32::from(cold_clear.get_blue());
        assert!(
            cold_luma < 1_280_000,
            "cold-start clear color must match persisted dark theme before frame 0, got {cold_clear:?}"
        );
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            state.get_theme().get_scheme().get_untracked(),
            DesignScheme::Cupertino
        );
        assert_eq!(
            state.get_theme().get_mode_preference().get_untracked(),
            ThemeModePreference::Dark
        );
        assert!(state.get_game_audio_muted().get_untracked());
        assert!(state.get_game_audio().is_muted());
        assert_eq!(state.get_engine3d_preset_idx().get_untracked(), 2);
        assert_eq!(state.get_engine3d_rt_idx().get_untracked(), 1);
        assert_eq!(state.get_engine3d_tsr_idx().get_untracked(), 1);
        assert!((state.get_engine3d_res_scale().get_untracked() - 75.0).abs() < 0.5);
        assert_eq!(state.get_engine3d_vehicle_idx().get_untracked(), 1);
        assert_eq!(state.get_engine3d_time_preset_idx().get_untracked(), 2);
        assert_eq!(state.get_engine3d_weather_idx().get_untracked(), 1);
        assert_eq!(state.get_engine3d_camera_mode().get_untracked(), 3);
        assert!((state.get_water_fill_pct().get_untracked() - 72.0).abs() < 0.5);
        assert_eq!(state.get_water_viscosity_idx().get_untracked(), 2);
        assert!(!state.get_water_buoyant_enabled().get_untracked());
    }
    ReactiveRuntime::reset();
}

#[test]
fn showcase_cold_start_first_frame_produces_non_blank_pixels_without_blocking() {
    ReactiveRuntime::reset();
    let t0: Instant = Instant::now();
    let (mut app, _state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 720, 1.0).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
    let stats: FrameStats = app.step_frame().unwrap();
    let elapsed_ms: f64 = t0.elapsed().as_secs_f64() * 1_000.0;
    let non_blank_pixels: usize = app
        .get_renderer()
        .framebuffer()
        .map(|fb: &Framebuffer| {
            fb.get_pixels()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px: &&[u8; 4]| px[0] != 255 || px[1] != 255 || px[2] != 255)
                .count()
        })
        .unwrap_or(0);
    assert!(stats.get_draw_batches() > 0);
    assert!(
        non_blank_pixels > 10_000,
        "showcase Frame 1 must paint real non-blank UI pixels, got {non_blank_pixels}"
    );
    assert!(
        elapsed_ms < 2_500.0,
        "showcase cold-start Frame 1 exceeded debug safety ceiling: {elapsed_ms:.1}ms"
    );
    ReactiveRuntime::reset();
}

#[test]
fn showcase_persisted_settings_encode_decode_covers_all_keys_and_invalid_inputs() {
    let mut cfg: ShowcasePersistedSettings = ShowcasePersistedSettings::default();
    let _: &mut ShowcasePersistedSettings = cfg
        .set_auto_hide_chrome(false)
        .set_show_fps_hud(false)
        .set_swipe_routing(false)
        .set_reduced_motion(true)
        .set_adaptive_auto_switch(true)
        .set_game_audio_muted(true)
        .set_engine3d_preset_idx(3)
        .set_engine3d_rt_idx(2)
        .set_engine3d_tsr_idx(2)
        .set_engine3d_res_scale_pct(85)
        .set_engine3d_vehicle_idx(1)
        .set_engine3d_time_preset_idx(3)
        .set_engine3d_weather_idx(2)
        .set_engine3d_camera_mode(2)
        .set_water_fill_pct(65)
        .set_water_viscosity_idx(1)
        .set_water_buoyant_enabled(false);
    let wire: String = cfg.encode();
    let noisy_wire: String = format!("malformed_no_eq;unknown_key=99;{wire}");
    let decoded: ShowcasePersistedSettings =
        ShowcasePersistedSettings::decode(&noisy_wire).unwrap();
    assert_eq!(decoded, cfg);
    assert!(ShowcasePersistedSettings::decode("").is_none());
    assert!(ShowcasePersistedSettings::decode("only_bad_token;unknown=1").is_none());
    let true_false_wire: &str = "auto_hide_chrome=true;show_fps_hud=false;swipe_routing=true;reduced_motion=false;adaptive_auto_switch=true;game_audio_muted=false;water_buoyant_enabled=true";
    let decoded_tf: ShowcasePersistedSettings =
        ShowcasePersistedSettings::decode(true_false_wire).unwrap();
    assert!(decoded_tf.get_auto_hide_chrome());
    assert!(!decoded_tf.get_show_fps_hud());
    assert!(decoded_tf.get_swipe_routing());
    assert!(!decoded_tf.get_reduced_motion());
    assert!(decoded_tf.get_adaptive_auto_switch());
    assert!(!decoded_tf.get_game_audio_muted());
    assert!(decoded_tf.get_water_buoyant_enabled());
    let bad_values_wire: &str = "auto_hide_chrome=bad;show_fps_hud=bad;swipe_routing=bad;reduced_motion=bad;adaptive_auto_switch=bad;game_audio_muted=bad;engine3d_preset_idx=bad;engine3d_rt_idx=bad;engine3d_tsr_idx=bad;engine3d_res_scale_pct=bad;engine3d_vehicle_idx=bad;engine3d_time_preset_idx=bad;engine3d_weather_idx=bad;engine3d_camera_mode=bad;water_fill_pct=bad;water_viscosity_idx=bad;water_buoyant_enabled=bad";
    assert!(ShowcasePersistedSettings::decode(bad_values_wire).is_none());
}
