use super::*;

#[test]
fn measured_value_serializes_truthful_tagged_json_without_fake_zeros() {
    let measured_num: MeasuredValue<f64> = MeasuredValue::measured(1.25);
    let measured_json: Value = to_value(&measured_num).unwrap();
    assert_eq!(measured_json["status"], "measured");
    assert_eq!(measured_json["value"], 1.25);
    assert!(measured_json.get("reason").is_none());
    let unobs_num: MeasuredValue<u64> =
        MeasuredValue::unobservable("headless_cpu has no GPU validation layer");
    let unobs_json: Value = to_value(&unobs_num).unwrap();
    assert_eq!(unobs_json["status"], "unobservable");
    assert_eq!(
        unobs_json["reason"],
        "headless_cpu has no GPU validation layer"
    );
    assert!(unobs_json.get("value").is_none());
    let round_trip: MeasuredValue<u64> = from_value(unobs_json).unwrap();
    assert_eq!(round_trip, unobs_num);
}

#[test]
fn headless_verify_protocol_all_suites_pass_truthfully_under_ten_seconds() {
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_commit_sha("2c3980ce".to_string());
    let report: VerifyProtocolReportV1 = run_headless_verify_protocol(&cfg);
    assert_eq!(report.get_schema_version(), VERIFY_PROTOCOL_SCHEMA_V1);
    assert_eq!(
        report.get_execution_mode(),
        VerifyExecutionMode::HeadlessCpu
    );
    assert_eq!(report.get_suite_filter(), VerifySuiteFilter::All);
    assert_eq!(
        report.get_verdict(),
        VerifyVerdict::Pass,
        "failures={:?}",
        report.get_failures()
    );
    assert!(report.get_failures().is_empty());
    assert!(report.get_elapsed_ms() < 10_000);
    let ui: &UiConsistencySuiteReport = report.get_suites().get_ui_consistency();
    assert_eq!(ui.get_status(), VerifySuiteStatus::Pass);
    assert_eq!(ui.get_anomaly_error_count().as_measured(), Some(&0));
    assert_eq!(ui.get_overlap_count().as_measured(), Some(&0));
    assert_eq!(ui.get_clipping_overflow_count().as_measured(), Some(&0));
    assert_eq!(ui.get_blur_zorder_violation_count().as_measured(), Some(&0));
    assert_eq!(ui.get_theme_pairs_checked().as_measured(), Some(&34));
    assert!(
        ui.get_min_wcag_contrast_ratio()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            >= 4.5
    );
    assert_eq!(
        ui.get_single_fullscreen_button_violations().as_measured(),
        Some(&0)
    );
    let inter: &InteractionLogicSuiteReport = report.get_suites().get_interaction_logic();
    assert_eq!(inter.get_status(), VerifySuiteStatus::Pass);
    assert_eq!(
        inter.get_hover_invariance_violations().as_measured(),
        Some(&0)
    );
    assert_eq!(
        inter.get_route_pre_reveal_violations().as_measured(),
        Some(&0)
    );
    assert_eq!(
        inter
            .get_smooth_scroll_continuity_violations()
            .as_measured(),
        Some(&0)
    );
    assert!(
        inter
            .get_scrollbar_grab_max_jump_px()
            .as_measured()
            .copied()
            .unwrap_or(99.0)
            <= 0.001
    );
    assert_eq!(
        inter.get_webview_frame0_native_dispatches().as_measured(),
        Some(&0)
    );
    assert_eq!(
        inter.get_portal_pointer_move_max_rgb_drift().as_measured(),
        Some(&0.0)
    );
    assert_eq!(inter.get_boost_3d_dropout_count().as_measured(), Some(&0));
    assert_eq!(inter.get_npc_3d_deadlock_count().as_measured(), Some(&0));
    let perf: &PerfNonRegressionSuiteReport = report.get_suites().get_perf_non_regression();
    assert_eq!(perf.get_status(), VerifySuiteStatus::Pass);
    assert!(
        perf.get_frame_latency_p50_ms()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            > 0.0
    );
    assert!(
        perf.get_cold_ttff_ms()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            > 0.0
    );
    assert_eq!(perf.get_idle_live_fps().as_measured(), Some(&0.0));
    assert_eq!(perf.get_idle_present_fps().as_measured(), Some(&0.0));
    assert_eq!(perf.get_idle_redraw_count().as_measured(), Some(&0));
    assert!(!perf.get_idle_cpu_percent().is_measured());
    let vis: &VisualQualitySuiteReport = report.get_suites().get_visual_quality();
    assert_eq!(vis.get_status(), VerifySuiteStatus::Pass);
    assert!(
        vis.get_hidpi_sharpness_score()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            >= 10.0
    );
    assert!(
        vis.get_temporal_3d_flicker_variance()
            .as_measured()
            .copied()
            .unwrap_or(99.0)
            <= 1.5
    );
    assert!(
        vis.get_reference_ssim()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            >= 0.99
    );
    assert!(
        vis.get_reference_psnr_db()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            >= 40.0
    );
    assert!(!vis.get_gpu_validation_errors().is_measured());
    assert!(!vis.get_console_errors().is_measured());
    let validation_errs: Vec<String> = validate_verify_report_structure(&report, None);
    assert!(validation_errs.is_empty(), "{validation_errs:?}");
}

#[test]
fn evaluate_against_baseline_catches_latency_alloc_visual_and_ui_regressions() {
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_commit_sha("2c3980ce".to_string());
    let mut report: VerifyProtocolReportV1 = run_headless_verify_protocol(&cfg);
    let mut base_metrics: VerifyBaselineMetrics = VerifyBaselineMetrics::default();
    let _: &mut VerifyBaselineMetrics = base_metrics
        .set_frame_latency_p50_ms(1.0)
        .set_frame_latency_p95_ms(2.0)
        .set_frame_latency_p99_ms(3.0)
        .set_cold_ttff_ms(10.0)
        .set_hidpi_sharpness_score(50.0)
        .set_wcag_contrast_floor(4.5)
        .set_temporal_3d_flicker_variance(0.0)
        .set_reference_ssim(1.0)
        .set_reference_psnr_db(100.0);
    let baseline: VerifyBaselineV1 = VerifyBaselineV1::new(
        VERIFY_BASELINE_SCHEMA_V1.to_string(),
        "2c3980ce".to_string(),
        host_platform_tag(),
        "release".to_string(),
        "2026-12-05T09:00:00Z".to_string(),
        VerifyBaselineTolerances::default(),
        base_metrics,
    );
    let _: &mut PerfNonRegressionSuiteReport = report
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_frame_latency_p95_ms(MeasuredValue::measured(2.30))
        .set_steady_state_alloc_count(MeasuredValue::measured(3));
    let _: &mut VisualQualitySuiteReport = report
        .get_mut_suites()
        .get_mut_visual_quality()
        .set_hidpi_sharpness_score(MeasuredValue::measured(40.0))
        .set_reference_ssim(MeasuredValue::measured(0.91));
    let _: &mut UiConsistencySuiteReport = report
        .get_mut_suites()
        .get_mut_ui_consistency()
        .set_overlap_count(MeasuredValue::measured(2));
    let reg_failures: Vec<VerifyFailure> = evaluate_against_baseline(&report, &baseline);
    assert!(
        reg_failures
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "perf.frame_latency_p95_ms")
    );
    assert!(
        reg_failures
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "perf.steady_state_alloc_count")
    );
    assert!(
        reg_failures
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "visual.hidpi_sharpness_score")
    );
    assert!(
        reg_failures
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "visual.reference_ssim")
    );
    assert!(
        reg_failures
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "ui.overlap_count")
    );
    apply_baseline_evaluation(&mut report, &baseline);
    assert_eq!(report.get_verdict(), VerifyVerdict::Fail);
    assert_eq!(
        report.get_suites().get_perf_non_regression().get_status(),
        VerifySuiteStatus::Fail
    );
    assert_eq!(
        report.get_suites().get_visual_quality().get_status(),
        VerifySuiteStatus::Fail
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn live_verify_protocol_preserves_caller_signals_effects_and_scopes() {
    reset_reactive_runtime();
    let mut app: App = App::headless(AppConfig::default()).unwrap();
    let fires: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let effect_fires: Rc<Cell<usize>> = Rc::clone(&fires);
    let (scope, signal): (Scope, Signal<u32>) = Scope::run(|_scope: Scope| {
        let signal: Signal<u32> = Signal::new(7);
        let effect_fires: Rc<Cell<usize>> = Rc::clone(&effect_fires);
        let _effect: Effect = Effect::new(move || {
            let _value: u32 = signal.get();
            effect_fires.set(effect_fires.get().saturating_add(1));
        });
        signal
    });
    let before: ReactiveStats = reactive_stats();
    let report: VerifyProtocolReportV1 =
        run_live_verify_protocol(&mut app, VerifySuiteFilter::Ui, None);
    assert_eq!(report.get_execution_mode(), VerifyExecutionMode::LiveBridge);
    assert_eq!(signal.get(), 7);
    assert_eq!(fires.get(), 1);
    assert_eq!(reactive_stats(), before);
    let _: bool = signal.set(8);
    assert_eq!(signal.get(), 8);
    assert_eq!(fires.get(), 2);
    assert!(scope.id().slot().as_usize() < reactive_graph_metrics().get_scopes_capacity());
    scope.dispose();
}

#[test]
fn steady_state_alloc_delta_is_zero_without_new_allocations() {
    assert_eq!(
        crate::verify_protocol::steady_state_alloc_frame_delta(None, 1, 100),
        (0, Some((1, 100)))
    );
    assert_eq!(
        crate::verify_protocol::steady_state_alloc_frame_delta(Some((1, 100)), 1, 100),
        (0, Some((1, 100)))
    );
    assert_eq!(
        crate::verify_protocol::steady_state_alloc_frame_delta(Some((1, 100)), 2, 100),
        (0, Some((2, 100)))
    );
    assert_eq!(
        crate::verify_protocol::steady_state_alloc_frame_delta(Some((2, 100)), 3, 107),
        (7, Some((3, 107)))
    );
    assert_eq!(
        crate::verify_protocol::steady_state_alloc_delta(Some(107), 100),
        0
    );
}

#[test]
fn live_verify_request_config_honors_viewports_and_fail_fast() {
    let request: Value = from_str(
        r#"{"op":"verify_protocol","suite":"ui","viewports":true,"fail_fast":true,"commit_sha":"abc"}"#,
    )
    .unwrap();
    let config: VerifyRunConfig = crate::verify_protocol::verify_run_config_from_request(&request);
    assert_eq!(config.get_suite_filter(), VerifySuiteFilter::Ui);
    assert!(config.get_multi_viewport());
    assert!(config.get_fail_fast());
    assert_eq!(config.get_commit_sha(), "abc");
}

#[test]
fn universal_ai_protocol_dispatcher_serves_all_six_operations() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 320).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win);
    let mut app: App = App::headless(app_cfg).unwrap();
    app.set_telemetry_enabled(true);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let label: NodeId = ctx.text(
            "Protocol Host".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        ctx.append(root, label);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let verify_raw: String = dispatch_ai_protocol_json(
        Some(&mut app),
        None,
        r#"{"op":"verify_protocol","suite":"ui"}"#,
    );
    let verify_val: Value = from_str(&verify_raw).unwrap();
    assert_eq!(verify_val["schema_version"], VERIFY_PROTOCOL_SCHEMA_V1);
    assert_eq!(verify_val["execution_mode"], "live_bridge");
    let display_raw: String =
        dispatch_ai_protocol_json(Some(&mut app), None, r#"{"op":"display_snapshot"}"#);
    let display_val: Value = from_str(&display_raw).unwrap();
    assert_eq!(
        display_val["schema_version"],
        VERIFY_DISPLAY_SNAPSHOT_SCHEMA_V1
    );
    assert!(display_val["node_count"].as_u64().unwrap_or(0) >= 2);
    let events_raw: String =
        dispatch_ai_protocol_json(Some(&mut app), None, r#"{"op":"event_trace"}"#);
    let events_val: Value = from_str(&events_raw).unwrap();
    assert_eq!(events_val["schema_version"], VERIFY_EVENT_TRACE_SCHEMA_V1);
    let tele_raw: String =
        dispatch_ai_protocol_json(Some(&mut app), None, r#"{"op":"runtime_telemetry"}"#);
    let tele_val: Value = from_str(&tele_raw).unwrap();
    assert_eq!(
        tele_val["schema_version"],
        VERIFY_RUNTIME_TELEMETRY_SCHEMA_V1
    );
    assert_eq!(tele_val["layout_ms"]["status"], "measured");
    assert_eq!(tele_val["gpu_validation_errors"]["status"], "unobservable");
    let panics_raw: String =
        dispatch_ai_protocol_json(Some(&mut app), None, r#"{"op":"panic_forensics"}"#);
    let panics_val: Value = from_str(&panics_raw).unwrap();
    assert_eq!(
        panics_val["schema_version"],
        VERIFY_PANIC_FORENSICS_SCHEMA_V1
    );
    let act_raw: String = dispatch_ai_protocol_json(
        Some(&mut app),
        None,
        r#"{"op":"dispatch_action","action":{"kind":"StepFrames","count":1}}"#,
    );
    let act_val: Value = from_str(&act_raw).unwrap();
    assert_eq!(act_val["ok"], true);
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn dev_automation_bridge_exposes_all_five_verify_protocol_http_endpoints() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win);
    let mut app: App = App::headless(app_cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(COLOR_WHITE)
        });
        let label: NodeId = ctx.text(
            "Bridge Check".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        ctx.append(root, label);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let endpoints: [(&str, &str); 5] = [
        ("/euv/verify-protocol?suite=ui", VERIFY_PROTOCOL_SCHEMA_V1),
        ("/euv/display-snapshot", VERIFY_DISPLAY_SNAPSHOT_SCHEMA_V1),
        ("/euv/event-trace", VERIFY_EVENT_TRACE_SCHEMA_V1),
        ("/euv/runtime-telemetry", VERIFY_RUNTIME_TELEMETRY_SCHEMA_V1),
        ("/euv/panic-forensics", VERIFY_PANIC_FORENSICS_SCHEMA_V1),
    ];
    for (endpoint, expected_schema) in endpoints.into_iter() {
        let addr_clone: String = addr.clone();
        let path_owned: String = endpoint.to_string();
        let client_handle: JoinHandle<String> = Builder::new()
            .name("verify-http-test".to_string())
            .spawn(move || {
                let mut stream: TcpStream = TcpStream::connect(&addr_clone).unwrap();
                let req: String = format!(
                    "GET {path_owned} HTTP/1.1\r\nHost: {addr_clone}\r\nConnection: close\r\n\r\n"
                );
                stream.write_all(req.as_bytes()).unwrap();
                stream.flush().unwrap();
                let mut buf: Vec<u8> = Vec::new();
                let _: usize = stream.read_to_end(&mut buf).unwrap();
                String::from_utf8_lossy(&buf).into_owned()
            })
            .unwrap();
        for _ in 0..80usize {
            let _: usize = bridge.poll(&mut app);
            if client_handle.is_finished() {
                break;
            }
            sleep(Duration::from_millis(5));
        }
        let raw_http: String = client_handle.join().unwrap();
        assert!(raw_http.contains("200 OK"), "{endpoint}: {raw_http}");
        let body: &str = raw_http.split("\r\n\r\n").nth(1).unwrap_or("");
        let parsed: Value = from_str(body).unwrap();
        assert_eq!(parsed["ok"], true, "{endpoint}: {parsed}");
        assert_eq!(parsed["data"]["schema_version"], expected_schema);
    }
}
