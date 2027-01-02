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
    let report: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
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
    assert_eq!(
        ui.get_orphan_input_button_violations().as_measured(),
        Some(&0)
    );
    assert_eq!(ui.get_interior_blank_void_count().as_measured(), Some(&0));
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
    assert_eq!(
        inter.get_fullscreen_parity_violations().as_measured(),
        Some(&0)
    );
    assert_eq!(
        inter.get_fullscreen_close_click_failures().as_measured(),
        Some(&0)
    );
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
    assert!(
        perf.get_fullscreen_open_p95_ms()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            > 0.0
    );
    assert_eq!(
        perf.get_fullscreen_idle_redraw_count().as_measured(),
        Some(&0)
    );
    assert_eq!(
        perf.get_fullscreen_full_viewport_blur_count().as_measured(),
        Some(&0)
    );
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
    assert_eq!(vis.get_stale_ghost_pixel_count().as_measured(), Some(&0));
    let validation_errs: Vec<String> = VerifyProtocolReportV1::validate_structure(&report, None);
    assert!(validation_errs.is_empty(), "{validation_errs:?}");
}

#[test]
fn evaluate_against_baseline_catches_latency_alloc_visual_and_ui_regressions() {
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_commit_sha("2c3980ce".to_string());
    let mut report: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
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
    VerifyProtocolReportV1::apply_baseline_evaluation(&mut report, &baseline);
    VerifyProtocolReportV1::install_wasm_ai_protocol_bridge();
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

fn fill_framebuffer_rect(
    framebuffer: &mut Framebuffer,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    rgba: [u8; 4],
) {
    let framebuffer_width: u32 = framebuffer.get_width();
    let pixels: &mut Vec<u8> = framebuffer.get_mut_pixels();
    for row in y..y + height {
        for column in x..x + width {
            let start: usize =
                (row as usize) * (framebuffer_width as usize) * 4 + (column as usize) * 4;
            if let Some(dst) = pixels.get_mut(start..start + 4) {
                dst.copy_from_slice(&rgba);
            }
        }
    }
}

#[test]
fn independent_visual_reference_matches_live_probe_and_reports_metrics() {
    let (ssim, psnr_db, passed): (f64, f64, bool) =
        VerifyProtocolReportV1::evaluate_hidpi_visual_reference_probe();
    println!("clean_reference ssim={ssim:.8} psnr_db={psnr_db:.4}");
    assert!(passed);
    assert!(ssim >= 0.99);
    assert!(psnr_db >= 40.0);
}

#[test]
fn visual_reference_gate_rejects_color_mutation() {
    let reference: Framebuffer = render_hidpi_visual_reference_framebuffer();
    let mut probe: Framebuffer = reference.clone();
    fill_framebuffer_rect(&mut probe, 40, 40, 80, 32, [249, 250, 251, 255]);
    let (ssim, psnr_db, passed): (f64, f64, bool) =
        evaluate_visual_reference_against_probe(&reference, &probe);
    println!("color_mutation ssim={ssim:.8} psnr_db={psnr_db:.4}");
    assert!(!passed);
}

#[test]
fn visual_reference_gate_rejects_layout_shift_mutation() {
    let reference: Framebuffer = render_hidpi_visual_reference_framebuffer();
    let mut probe: Framebuffer = reference.clone();
    fill_framebuffer_rect(&mut probe, 32, 32, 240, 48, VERIFY_VISUAL_PROBE_CLEAR_RGBA);
    fill_framebuffer_rect(&mut probe, 48, 32, 240, 48, [24, 24, 27, 255]);
    let (ssim, psnr_db, passed): (f64, f64, bool) =
        evaluate_visual_reference_against_probe(&reference, &probe);
    println!("layout_mutation ssim={ssim:.8} psnr_db={psnr_db:.4}");
    assert!(!passed);
}

#[test]
fn visual_reference_gate_rejects_missing_element_mutation() {
    let reference: Framebuffer = render_hidpi_visual_reference_framebuffer();
    let mut probe: Framebuffer = reference.clone();
    fill_framebuffer_rect(&mut probe, 288, 208, 128, 32, [17, 24, 39, 255]);
    let (ssim, psnr_db, passed): (f64, f64, bool) =
        evaluate_visual_reference_against_probe(&reference, &probe);
    println!("missing_element_mutation ssim={ssim:.8} psnr_db={psnr_db:.4}");
    assert!(!passed);
}

#[test]
fn visual_reference_gate_rejects_contrast_degradation_mutation() {
    let reference: Framebuffer = render_hidpi_visual_reference_framebuffer();
    let mut probe: Framebuffer = reference.clone();
    fill_framebuffer_rect(&mut probe, 64, 144, 192, 192, [229, 231, 235, 255]);
    let (ssim, psnr_db, passed): (f64, f64, bool) =
        evaluate_visual_reference_against_probe(&reference, &probe);
    println!("contrast_mutation ssim={ssim:.8} psnr_db={psnr_db:.4}");
    assert!(!passed);
}

#[test]
fn display_snapshot_serializes_all_current_a11y_roles_distinctly() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 480).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let roles: [A11yRole; 24] = [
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
    ];
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        });
        for role in roles {
            let node: NodeId = ctx.view(style! {
                Width::Size(Length::Number(40.0))
                Height::Size(Length::Number(20.0))
            });
            ctx.set_a11y(node, A11yProps::new(role, format!("role-{role:?}")));
            ctx.append(root, node);
        }
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let snapshot: VerifyDisplaySnapshotV1 = capture_display_snapshot(&app);
    let snapshot_json: Value = to_value(&snapshot).unwrap();
    let serialized_nodes: &Vec<Value> = snapshot_json["nodes"].as_array().unwrap();
    let role_labels: Vec<String> = serialized_nodes
        .iter()
        .filter(|node: &&Value| {
            node["label"]
                .as_str()
                .is_some_and(|label: &str| label.starts_with("role-"))
        })
        .map(|node: &Value| node["role"].as_str().unwrap_or("").to_string())
        .collect();
    assert_eq!(role_labels.len(), 24);
    let unique_roles: HashSet<String> = role_labels.into_iter().collect();
    assert_eq!(unique_roles.len(), 24);
}

#[test]
fn display_snapshot_dark_theme_contrast_matches_anomaly_auditor() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg
        .set_window(win)
        .set_clear_color(Color::hex(0x111827));
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(Color::hex(0x111827))
        });
        let card: NodeId = ctx.view(style! {
            Width::Size(Length::Number(240.0))
            Height::Size(Length::Number(120.0))
            Space::Padding(Edges::all(16.0))
            Paint::Background(Color::hex(0x1F2937))
        });
        let text: NodeId = ctx.text(
            "Dark theme contrast".to_string(),
            style! {
                Text::Size(Length::Number(16.0))
                Text::Color(Color::hex(0xF9FAFB))
            },
        );
        ctx.append(card, text);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let snapshot: VerifyDisplaySnapshotV1 = capture_display_snapshot(&app);
    let summary: &VerifyDisplayNodeSummary = snapshot
        .get_nodes()
        .iter()
        .find(|node: &&VerifyDisplayNodeSummary| node.get_label() == "Dark theme contrast")
        .unwrap();
    let expected_contrast: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let node: &SceneNode = tree
                .get_nodes()
                .get(summary.get_node_id() as usize)
                .unwrap();
            let node_id: NodeId = NodeId::new(summary.get_node_id(), node.get_generation());
            let effective_bg: Color = UiAnomalyAuditor::effective_background_color(
                tree,
                node_id,
                app.get_config().get_clear_color(),
            );
            UiAnomalyAuditor::wcag_contrast_ratio(
                node.style_ref().get_text().get_color(),
                effective_bg,
            )
        },
        0.0,
    );
    assert!(summary.get_wcag_contrast() >= 4.5);
    assert!((summary.get_wcag_contrast() - expected_contrast).abs() < 0.001);
}

#[test]
fn display_snapshot_intersects_nested_scroll_and_hidden_clip_bounds() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(240, 240).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        });
        let outer: NodeId = ctx.view(style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(20.0), None, None, Some(20.0)))
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(120.0))
            Layout::Overflow(Overflow::Scroll)
        });
        let inner: NodeId = ctx.view(style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(10.0), None, None, Some(10.0)))
            Width::Size(Length::Number(100.0))
            Height::Size(Length::Number(100.0))
            Layout::Overflow(Overflow::Hidden)
        });
        let child: NodeId = ctx.view(style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(50.0), None, None, Some(50.0)))
            Width::Size(Length::Number(80.0))
            Height::Size(Length::Number(80.0))
        });
        ctx.append(inner, child);
        ctx.append(outer, inner);
        ctx.append(root, outer);
        ctx.set_a11y(
            child,
            A11yProps::new(A11yRole::Group, "clip-child".to_string()),
        );
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let snapshot: VerifyDisplaySnapshotV1 = capture_display_snapshot(&app);
    let summary: &VerifyDisplayNodeSummary = snapshot
        .get_nodes()
        .iter()
        .find(|node: &&VerifyDisplayNodeSummary| node.get_label() == "clip-child")
        .unwrap();
    let clipped_json: Value = to_value(summary).unwrap();
    let clipped: AiRect = from_value(clipped_json["clipped_bounds"].clone()).unwrap();
    assert_eq!(clipped.get_x(), 80.0);
    assert_eq!(clipped.get_y(), 80.0);
    assert_eq!(clipped.get_width(), 50.0);
    assert_eq!(clipped.get_height(), 50.0);
}

#[test]
fn live_ui_anomaly_counts_replace_headless_counts_without_double_counting() {
    let mut ui: UiConsistencySuiteReport = UiConsistencySuiteReport::default();
    let _: &mut UiConsistencySuiteReport = ui
        .set_anomaly_error_count(MeasuredValue::measured(7))
        .set_anomaly_warning_count(MeasuredValue::measured(9));
    crate::verify_protocol::apply_live_ui_anomaly_counts(&mut ui, 2, 3);
    assert_eq!(ui.get_anomaly_error_count().as_measured(), Some(&2));
    assert_eq!(ui.get_anomaly_warning_count().as_measured(), Some(&3));
}

#[test]
fn live_verify_keeps_unobservable_gpu_and_console_metrics_unobservable() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let report: VerifyProtocolReportV1 =
        VerifyProtocolReportV1::run_live(&mut app, VerifySuiteFilter::Visual, None);
    let visual: &VisualQualitySuiteReport = report.get_suites().get_visual_quality();
    assert!(!visual.get_gpu_validation_errors().is_measured());
    assert!(!visual.get_console_errors().is_measured());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn live_verify_protocol_preserves_caller_signals_effects_and_scopes() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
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
    let before: ReactiveStats = ReactiveRuntime::global_stats();
    let report: VerifyProtocolReportV1 =
        VerifyProtocolReportV1::run_live(&mut app, VerifySuiteFilter::Ui, None);
    assert_eq!(report.get_execution_mode(), VerifyExecutionMode::LiveBridge);
    assert_eq!(signal.get(), 7);
    assert_eq!(fires.get(), 1);
    assert_eq!(ReactiveRuntime::global_stats(), before);
    let _: bool = signal.set(8);
    assert_eq!(signal.get(), 8);
    assert_eq!(fires.get(), 2);
    assert!(
        scope.id().slot().as_usize()
            < ReactiveRuntime::global_graph_metrics().get_scopes_capacity()
    );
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
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 320).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    app.set_telemetry_enabled(true);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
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
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 300).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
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
        for _ in 0..500usize {
            let _: usize = bridge.poll(&mut app);
            if client_handle.is_finished() {
                break;
            }
            sleep(Duration::from_millis(10));
        }
        let raw_http: String = client_handle.join().unwrap();
        assert!(raw_http.contains("200 OK"), "{endpoint}: {raw_http}");
        let body: &str = raw_http.split("\r\n\r\n").nth(1).unwrap_or("");
        let parsed: Value = from_str(body).unwrap();
        assert_eq!(parsed["ok"], true, "{endpoint}: {parsed}");
        assert_eq!(parsed["data"]["schema_version"], expected_schema);
    }
}

#[test]
fn verify_protocol_three_d_ghost_unobservable_and_dispatch_new_ops() {
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_suite_filter(VerifySuiteFilter::ThreeD);
    let rep: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
    assert!(
        !rep.get_suites()
            .get_visual_quality()
            .get_stale_ghost_pixel_count()
            .is_measured()
    );
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 180).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(180.0))
                .background(COLOR_WHITE),
        );
        let mut eb_cfg: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named("vp-eb");
        let _: &mut SceneErrorBoundaryConfig = eb_cfg.set_max_consecutive_faults(1);
        let eb: NodeId = ctx.mount_error_boundary(
            eb_cfg,
            || -> NodeId {
                panic!("vp-boom");
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut inner: Context = Context::current();
                inner.text("fb".to_string(), Style::default())
            },
        );
        ctx.append(root, eb);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let tele: VerifyRuntimeTelemetryV1 = capture_runtime_telemetry(&app);
    assert_eq!(tele.get_error_boundary_count(), 1);
    assert_eq!(tele.get_tripped_error_boundaries(), 1);
    for req in [
        "{\"op\":\"diagnostics\"}",
        "{\"op\":\"explain_hit_test\",\"x\":10.0,\"y\":10.0}",
        "{\"op\":\"audit_anomalies\",\"strict\":false}",
        "{\"op\":\"schema_request\",\"request\":{\"op\":\"DescribeSchema\"}}",
    ] {
        let out: String = dispatch_ai_protocol_json(Some(&mut app), None, req);
        let val: Value = from_str(&out).unwrap();
        assert_eq!(val["ok"], true, "{req}: {out}");
    }
    let no_app: String = dispatch_ai_protocol_json(None, None, "{\"op\":\"diagnostics\"}");
    let no_app_val: Value = from_str(&no_app).unwrap();
    assert_eq!(no_app_val["ok"], false);
    for op_req in [
        "{\"op\":\"display_snapshot\"}",
        "{\"op\":\"runtime_telemetry\"}",
        "{\"op\":\"dispatch_action\",\"action\":{\"kind\":\"StepFrames\",\"count\":1}}",
        "{\"op\":\"schema_request\",\"request\":{\"op\":\"DescribeSchema\"}}",
    ] {
        let out: String = dispatch_ai_protocol_json(None, None, op_req);
        assert_eq!(from_str::<Value>(&out).unwrap()["ok"], false, "{op_req}");
    }
    for bad_req in [
        "{\"op\":\"explain_hit_test\",\"x\":\"bad\"}",
        "{\"op\":\"schema_request\"}",
        "{\"op\":\"schema_request\",\"request\":{\"op\":\"UnknownOp\"}}",
    ] {
        let out: String = dispatch_ai_protocol_json(Some(&mut app), None, bad_req);
        assert_eq!(from_str::<Value>(&out).unwrap()["ok"], false, "{bad_req}");
    }
    let live_3d: VerifyProtocolReportV1 =
        VerifyProtocolReportV1::run_live(&mut app, VerifySuiteFilter::ThreeD, None);
    assert!(
        !live_3d
            .get_suites()
            .get_visual_quality()
            .get_stale_ghost_pixel_count()
            .is_measured()
    );
    let mut no_fb_rc: RenderConfig = RenderConfig::software();
    let _: &mut RenderConfig = no_fb_rc.set_direct_gpu_present(true);
    let mut no_fb_win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = no_fb_win.set_size(120, 80).set_render(no_fb_rc);
    let mut no_fb_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = no_fb_cfg.set_window(no_fb_win);
    let _: &mut AppConfig = no_fb_cfg.set_mode(AppMode::Headless);
    let mut no_fb_app: App = App::new(no_fb_cfg).unwrap();
    let live_nofb: VerifyProtocolReportV1 =
        VerifyProtocolReportV1::run_live(&mut no_fb_app, VerifySuiteFilter::Visual, None);
    assert!(
        !live_nofb
            .get_suites()
            .get_visual_quality()
            .get_stale_ghost_pixel_count()
            .is_measured()
    );
    let mut vis_cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = vis_cfg.set_suite_filter(VerifySuiteFilter::Visual);
    let mut fake_rep: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&vis_cfg);
    let _: &mut VisualQualitySuiteReport = fake_rep
        .get_mut_suites()
        .get_mut_visual_quality()
        .set_stale_ghost_pixel_count(MeasuredValue::unobservable("missing"));
    let _: &mut VerifyProtocolReportV1 = fake_rep.set_verdict(VerifyVerdict::Pass);
    assert!(!VerifyProtocolReportV1::validate_structure(&fake_rep, None).is_empty());
    let _: &mut VisualQualitySuiteReport = fake_rep
        .get_mut_suites()
        .get_mut_visual_quality()
        .set_stale_ghost_pixel_count(MeasuredValue::measured(3));
    let baseline: VerifyBaselineV1 = VerifyBaselineV1::new(
        VERIFY_BASELINE_SCHEMA_V1.to_string(),
        "local".to_string(),
        host_platform_tag(),
        "release".to_string(),
        "2026-12-05T09:00:00Z".to_string(),
        VerifyBaselineTolerances::default(),
        VerifyBaselineMetrics::default(),
    );
    VerifyProtocolReportV1::apply_baseline_evaluation(&mut fake_rep, &baseline);
    assert_eq!(fake_rep.get_verdict(), VerifyVerdict::Fail);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let empty_fb: Framebuffer = Framebuffer::default();
        assert_eq!(write_fail_only_diagnostic_ppm(&empty_fb, 999_999), None);
        let ok_fb: Framebuffer = Framebuffer::allocate(4, 4);
        let written: String = write_fail_only_diagnostic_ppm(&ok_fb, 999_999).unwrap();
        assert!(Path::new(&written).exists());
        drop(fs::remove_file(&written));
    }
}

#[test]
fn verify_protocol_checks_verifier_version_idle_rss_long_scroll_and_soak_gates() {
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_suite_filter(VerifySuiteFilter::Perf);
    let report: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
    assert_eq!(
        report.get_verifier_version(),
        VERIFY_PROTOCOL_VERIFIER_VERSION
    );
    assert!(VerifyProtocolReportV1::validate_structure(&report, None).is_empty());
    let perf: &PerfNonRegressionSuiteReport = report.get_suites().get_perf_non_regression();
    assert_eq!(perf.get_status(), VerifySuiteStatus::Pass);
    assert!(!perf.get_idle_cpu_percent().is_measured());
    assert!(!perf.get_idle_rss_bytes().is_measured());
    assert!(
        perf.get_long_scroll_latency_p95_ms()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            > 0.0
    );
    assert_eq!(
        perf.get_soak_frames_completed().as_measured(),
        Some(&VERIFY_DEFAULT_MIN_SOAK_FRAMES)
    );
    assert_eq!(perf.get_soak_live_node_drift().as_measured(), Some(&0));
    assert!(
        perf.get_soak_latency_p95_ms()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            > 0.0
    );
    let mut legacy_rep_val: Value = to_value(&report).unwrap();
    let _: Option<Value> = legacy_rep_val
        .as_object_mut()
        .unwrap()
        .remove("verifier_version");
    let legacy_rep: VerifyProtocolReportV1 = from_value(legacy_rep_val).unwrap();
    assert_eq!(
        legacy_rep.get_verifier_version(),
        VERIFY_PROTOCOL_VERIFIER_VERSION
    );
    let mut legacy_tol_val: Value = to_value(VerifyBaselineTolerances::default()).unwrap();
    let tol_obj: &mut Map<String, Value> = legacy_tol_val.as_object_mut().unwrap();
    for key in [
        "max_idle_rss_bytes",
        "max_long_scroll_latency_p95_ms",
        "min_soak_frames",
        "max_soak_latency_p95_ms",
    ] {
        let _: Option<Value> = tol_obj.remove(key);
    }
    let legacy_tol: VerifyBaselineTolerances = from_value(legacy_tol_val).unwrap();
    assert_eq!(
        legacy_tol.get_max_idle_rss_bytes(),
        VERIFY_DEFAULT_MAX_IDLE_RSS_BYTES
    );
    assert_eq!(
        legacy_tol.get_max_long_scroll_latency_p95_ms(),
        VERIFY_DEFAULT_MAX_LONG_SCROLL_P95_MS
    );
    assert_eq!(
        legacy_tol.get_min_soak_frames(),
        VERIFY_DEFAULT_MIN_SOAK_FRAMES
    );
    assert_eq!(
        legacy_tol.get_max_soak_latency_p95_ms(),
        VERIFY_DEFAULT_MAX_SOAK_LATENCY_P95_MS
    );
    let mut bad_ver: VerifyProtocolReportV1 = report.clone();
    let _: &mut VerifyProtocolReportV1 = bad_ver.set_verifier_version("   ".to_string());
    assert!(!VerifyProtocolReportV1::validate_structure(&bad_ver, None).is_empty());
    let mut bad_headless_rss: VerifyProtocolReportV1 = report.clone();
    let _: &mut PerfNonRegressionSuiteReport = bad_headless_rss
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_idle_rss_bytes(MeasuredValue::measured(1024));
    assert!(!VerifyProtocolReportV1::validate_structure(&bad_headless_rss, None).is_empty());
    let mut bad_zero_rss: VerifyProtocolReportV1 = report.clone();
    let _: &mut VerifyProtocolReportV1 =
        bad_zero_rss.set_execution_mode(VerifyExecutionMode::LiveBridge);
    let _: &mut PerfNonRegressionSuiteReport = bad_zero_rss
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_idle_rss_bytes(MeasuredValue::measured(0));
    assert!(!VerifyProtocolReportV1::validate_structure(&bad_zero_rss, None).is_empty());
    let mut bad_unobs: VerifyProtocolReportV1 = report.clone();
    let _: &mut PerfNonRegressionSuiteReport = bad_unobs
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_long_scroll_latency_p95_ms(MeasuredValue::measured(0.0))
        .set_soak_latency_p95_ms(MeasuredValue::unobservable("missing"))
        .set_soak_frames_completed(MeasuredValue::unobservable("missing"))
        .set_soak_live_node_drift(MeasuredValue::unobservable("missing"));
    assert!(VerifyProtocolReportV1::validate_structure(&bad_unobs, None).len() >= 4);
    let mut bad_drift: VerifyProtocolReportV1 = report.clone();
    let _: &mut PerfNonRegressionSuiteReport = bad_drift
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_soak_live_node_drift(MeasuredValue::measured(2));
    assert!(!VerifyProtocolReportV1::validate_structure(&bad_drift, None).is_empty());
    let baseline: VerifyBaselineV1 = VerifyBaselineV1::new(
        VERIFY_BASELINE_SCHEMA_V1.to_string(),
        "local".to_string(),
        host_platform_tag(),
        "release".to_string(),
        "2026-12-05T09:00:00Z".to_string(),
        VerifyBaselineTolerances::default(),
        VerifyBaselineMetrics::default(),
    );
    let mut over: VerifyProtocolReportV1 = report.clone();
    let _: &mut PerfNonRegressionSuiteReport = over
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_idle_cpu_percent(MeasuredValue::measured(2.5))
        .set_idle_rss_bytes(MeasuredValue::measured(
            VERIFY_DEFAULT_MAX_IDLE_RSS_BYTES + 1,
        ))
        .set_long_scroll_latency_p95_ms(MeasuredValue::measured(25.0))
        .set_soak_frames_completed(MeasuredValue::measured(10))
        .set_soak_live_node_drift(MeasuredValue::measured(3))
        .set_soak_latency_p95_ms(MeasuredValue::measured(30.0));
    let reg: Vec<VerifyFailure> = evaluate_against_baseline(&over, &baseline);
    for expected_rule in [
        "perf.idle_cpu_percent",
        "perf.idle_rss_bytes",
        "perf.long_scroll_latency_p95_ms",
        "perf.soak_frames_completed",
        "perf.soak_live_node_drift",
        "perf.soak_latency_p95_ms",
    ] {
        assert!(
            reg.iter()
                .any(|item: &VerifyFailure| item.get_rule_id() == expected_rule),
            "missing rule {expected_rule}: {reg:?}"
        );
    }
    let _: &mut PerfNonRegressionSuiteReport = over
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_idle_rss_bytes(MeasuredValue::measured(0));
    assert!(
        evaluate_against_baseline(&over, &baseline)
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "perf.idle_rss_bytes")
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(160, 120).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        ctx.text("LivePerf".to_string(), Style::default())
    });
    let _: FrameStats = app.step_frame().unwrap();
    let ok_hooks: AiAppHooks = AiAppHooks::default()
        .on_idle_cpu_percent(|| Some(0.25))
        .on_idle_rss_bytes(|| Some(64 * 1024 * 1024));
    let live_ok: VerifyProtocolReportV1 =
        VerifyProtocolReportV1::run_live(&mut app, VerifySuiteFilter::Perf, Some(&ok_hooks));
    assert_eq!(live_ok.get_verdict(), VerifyVerdict::Pass);
    assert_eq!(
        live_ok
            .get_suites()
            .get_perf_non_regression()
            .get_idle_cpu_percent()
            .as_measured(),
        Some(&0.25)
    );
    assert_eq!(
        live_ok
            .get_suites()
            .get_perf_non_regression()
            .get_idle_rss_bytes()
            .as_measured(),
        Some(&(64 * 1024 * 1024))
    );
    let bad_hooks: AiAppHooks = AiAppHooks::default()
        .on_idle_cpu_percent(|| Some(5.0))
        .on_idle_rss_bytes(|| Some(VERIFY_DEFAULT_MAX_IDLE_RSS_BYTES + 1024));
    let live_bad: VerifyProtocolReportV1 =
        VerifyProtocolReportV1::run_live(&mut app, VerifySuiteFilter::Perf, Some(&bad_hooks));
    assert_eq!(live_bad.get_verdict(), VerifyVerdict::Fail);
    assert_eq!(
        live_bad.get_suites().get_perf_non_regression().get_status(),
        VerifySuiteStatus::Fail
    );
    assert!(
        live_bad
            .get_failures()
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "perf.idle_cpu_percent")
    );
    assert!(
        live_bad
            .get_failures()
            .iter()
            .any(|item: &VerifyFailure| item.get_rule_id() == "perf.idle_rss_bytes")
    );
    let invalid_hooks: AiAppHooks = AiAppHooks::default()
        .on_idle_cpu_percent(|| Some(f64::NAN))
        .on_idle_rss_bytes(|| Some(0));
    let live_inv: VerifyProtocolReportV1 =
        VerifyProtocolReportV1::run_live(&mut app, VerifySuiteFilter::Perf, Some(&invalid_hooks));
    assert!(
        !live_inv
            .get_suites()
            .get_perf_non_regression()
            .get_idle_cpu_percent()
            .is_measured()
    );
    assert!(
        !live_inv
            .get_suites()
            .get_perf_non_regression()
            .get_idle_rss_bytes()
            .is_measured()
    );
    let compact_json: String =
        dispatch_ai_protocol_json(Some(&mut app), None, "{\"op\":\"compact_snapshot\"}");
    assert_eq!(from_str::<Value>(&compact_json).unwrap()["ok"], true);
    let compact_no_app: String =
        dispatch_ai_protocol_json(None, None, "{\"op\":\"compact_snapshot\"}");
    assert_eq!(from_str::<Value>(&compact_no_app).unwrap()["ok"], false);
}

#[test]
fn verify_suite_filter_dynamic_ui_probe_and_schema() {
    assert_eq!(VerifySuiteFilter::DynamicUi.as_str(), "dynamic_ui");
    assert_eq!(
        VerifySuiteFilter::parse_filter("dynamic_ui"),
        Some(VerifySuiteFilter::DynamicUi)
    );
    assert_eq!(
        VerifySuiteFilter::parse_filter("dynamic-ui"),
        Some(VerifySuiteFilter::DynamicUi)
    );
    assert!(VerifySuiteFilter::DynamicUi.includes_ui());
    assert!(VerifySuiteFilter::DynamicUi.includes_dynamic_ui());
    assert!(!VerifySuiteFilter::Ui.includes_dynamic_ui());
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_suite_filter(VerifySuiteFilter::DynamicUi);
    let report: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
    assert_eq!(report.get_verdict(), VerifyVerdict::Pass);
    assert_eq!(report.get_suite_filter(), VerifySuiteFilter::DynamicUi);
    assert_eq!(
        report.get_suites().get_ui_consistency().get_status(),
        VerifySuiteStatus::Pass
    );
    assert!(report.get_failures().is_empty());
}

#[test]
fn verify_protocol_fullscreen_metrics_catch_injected_parity_blur_and_idle_regressions() {
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_suite_filter(VerifySuiteFilter::All);
    let mut report: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
    assert_eq!(report.get_verdict(), VerifyVerdict::Pass);
    assert_eq!(
        report
            .get_suites()
            .get_interaction_logic()
            .get_fullscreen_parity_violations()
            .as_measured(),
        Some(&0)
    );
    assert_eq!(
        report
            .get_suites()
            .get_interaction_logic()
            .get_fullscreen_close_click_failures()
            .as_measured(),
        Some(&0)
    );
    assert!(
        report
            .get_suites()
            .get_perf_non_regression()
            .get_fullscreen_open_p95_ms()
            .as_measured()
            .copied()
            .unwrap_or(0.0)
            > 0.0
    );
    assert_eq!(
        report
            .get_suites()
            .get_perf_non_regression()
            .get_fullscreen_idle_redraw_count()
            .as_measured(),
        Some(&0)
    );
    assert_eq!(
        report
            .get_suites()
            .get_perf_non_regression()
            .get_fullscreen_full_viewport_blur_count()
            .as_measured(),
        Some(&0)
    );
    let _: &mut InteractionLogicSuiteReport = report
        .get_mut_suites()
        .get_mut_interaction_logic()
        .set_fullscreen_parity_violations(MeasuredValue::measured(2))
        .set_fullscreen_close_click_failures(MeasuredValue::measured(1));
    let _: &mut PerfNonRegressionSuiteReport = report
        .get_mut_suites()
        .get_mut_perf_non_regression()
        .set_fullscreen_idle_redraw_count(MeasuredValue::measured(3))
        .set_fullscreen_full_viewport_blur_count(MeasuredValue::measured(1));
    let validation_errs: Vec<String> = VerifyProtocolReportV1::validate_structure(&report, None);
    assert!(
        validation_errs
            .iter()
            .any(|msg: &String| msg.contains("fullscreen_idle_redraw_count")),
        "{validation_errs:?}"
    );
    assert!(
        validation_errs
            .iter()
            .any(|msg: &String| msg.contains("fullscreen_full_viewport_blur_count")),
        "{validation_errs:?}"
    );
    let baseline: VerifyBaselineV1 = VerifyBaselineV1::new(
        VERIFY_BASELINE_SCHEMA_V1.to_string(),
        "local".to_string(),
        host_platform_tag(),
        "release".to_string(),
        "2026-12-05T09:00:00Z".to_string(),
        VerifyBaselineTolerances::default(),
        VerifyBaselineMetrics::default(),
    );
    let reg_failures: Vec<VerifyFailure> = evaluate_against_baseline(&report, &baseline);
    for expected_rule in [
        "interaction.fullscreen_parity_violations",
        "interaction.fullscreen_close_click_failures",
        "perf.fullscreen_idle_redraw_count",
        "perf.fullscreen_full_viewport_blur_count",
    ] {
        assert!(
            reg_failures
                .iter()
                .any(|item: &VerifyFailure| item.get_rule_id() == expected_rule),
            "missing baseline failure for {expected_rule}: {reg_failures:?}"
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn verify_run_lock_guard_blocks_cleanly_and_recovers_from_mutex_poison() {
    let poison_thread: JoinHandle<()> = Builder::new()
        .name("verify-lock-poison".to_string())
        .spawn(|| {
            let _guard: VerifyRunLockGuard = VerifyRunLockGuard::acquire();
            panic!("intentional poison");
        })
        .unwrap();
    assert!(poison_thread.join().is_err());
    let recovered_guard: VerifyRunLockGuard = VerifyRunLockGuard::acquire();
    drop(recovered_guard);
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_suite_filter(VerifySuiteFilter::ThreeD);
    let rep: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
    assert_eq!(rep.get_verdict(), VerifyVerdict::Pass);
}

#[test]
fn verify_protocol_legacy_json_deserialization_populates_unobservable_and_tolerance_defaults() {
    let mut cfg: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = cfg.set_suite_filter(VerifySuiteFilter::ThreeD);
    let rep: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&cfg);
    let mut val: Value = to_value(&rep).expect("serialize report");
    if let Some(root_obj) = val.as_object_mut() {
        let _: Option<Value> = root_obj.remove("verifier_version");
        if let Some(suites) = root_obj.get_mut("suites").and_then(Value::as_object_mut) {
            if let Some(inter) = suites
                .get_mut("interaction_logic")
                .and_then(Value::as_object_mut)
            {
                let _: Option<Value> = inter.remove("fullscreen_parity_violations");
                let _: Option<Value> = inter.remove("fullscreen_close_click_failures");
            }
            if let Some(perf) = suites
                .get_mut("perf_non_regression")
                .and_then(Value::as_object_mut)
            {
                let _: Option<Value> = perf.remove("fullscreen_open_p95_ms");
                let _: Option<Value> = perf.remove("fullscreen_idle_redraw_count");
                let _: Option<Value> = perf.remove("fullscreen_full_viewport_blur_count");
            }
        }
    }
    let raw_json: String = to_string(&val).expect("stringify legacy report");
    let decoded: VerifyProtocolReportV1 =
        from_str(&raw_json).expect("deserialize legacy report with defaults");
    assert_eq!(
        decoded.get_verifier_version(),
        VERIFY_PROTOCOL_VERIFIER_VERSION
    );
    assert!(
        decoded
            .get_suites()
            .get_interaction_logic()
            .get_fullscreen_parity_violations()
            .as_measured()
            .is_none()
    );
    assert!(
        decoded
            .get_suites()
            .get_perf_non_regression()
            .get_fullscreen_open_p95_ms()
            .as_measured()
            .is_none()
    );
    let mut tol_val: Value =
        to_value(VerifyBaselineTolerances::default()).expect("serialize tolerances");
    if let Some(obj) = tol_val.as_object_mut() {
        let _: Option<Value> = obj.remove("max_idle_rss_bytes");
        let _: Option<Value> = obj.remove("max_long_scroll_latency_p95_ms");
        let _: Option<Value> = obj.remove("min_soak_frames");
        let _: Option<Value> = obj.remove("max_soak_latency_p95_ms");
    }
    let tol: VerifyBaselineTolerances =
        from_str(&to_string(&tol_val).expect("stringify tolerances"))
            .expect("legacy tolerances json");
    assert!(tol.get_max_idle_rss_bytes() > 0);
    assert!(tol.get_max_long_scroll_latency_p95_ms() > 0.0);
    assert!(tol.get_min_soak_frames() > 0);
    assert!(tol.get_max_soak_latency_p95_ms() > 0.0);
}
