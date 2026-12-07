use super::*;

#[test]
fn benchmark_suite_produces_valid_metrics_and_json() {
    let metrics: Vec<BenchMetric> = vec![
        bench_reactive_signals_and_memos(200),
        bench_selector_o1(200),
        bench_layout_cache(20),
        bench_unicode_glyph_atlas(5),
        bench_software_full_redraw(2),
        bench_software_rasterizer(2),
        bench_hardware_gpu_batching(10),
        bench_game_ecs_physics(5),
        bench_game_particles(20),
        bench_game3d_pbr_bvh_raytrace(1),
        bench_game3d_cinematic_max_rt(1),
        bench_stress_long_list_100k(3),
        bench_stress_complex_layout_2000(3),
        bench_stress_bulk_reactive_1000(2),
        bench_stress_wasm_dynamic_hotswap(2),
        bench_stress_hidpi_4x_1440x3168(2),
        bench_stress_scroll_physics_and_hittest(10),
        bench_software_rounded_clip_cards(2),
        bench_software_primitives_image_vec(2),
        bench_software_portal_overlay_anim(4),
        bench_hardware_active_batching(10),
        bench_font_text_wrap_measure_cache(20),
        bench_app_smooth_scroll_fractional(10),
        bench_ui_markdown_codeblock_mount(2),
        bench_ui_view_macro_mount_500_nodes(2),
        bench_ui_router_freeze_switch(10),
        bench_ui_datatable_filter_select(6),
    ];
    let report: BenchReport = BenchReport::new(metrics);
    assert_eq!(report.get_metrics().len(), 27);
    for matrix_elems in report.get_metrics().iter() {
        assert!(matrix_elems.get_iterations() > 0);
        assert!(matrix_elems.get_ns_per_op() > 0.0);
        assert!(matrix_elems.get_ops_per_sec() > 0.0);
    }
    let json: String = report_to_json(&report);
    let expected_names: [&str; 27] = [
        "reactive_signal_memo_diamond",
        "reactive_selector_o1_switch",
        "layout_clean_subtree_cache",
        "font_unicode_cjk_atlas_pack",
        "render_software_full_redraw",
        "render_software_sdf_800x600",
        "render_hardware_gpu_batching",
        "game_ecs_physics_256_bodies",
        "game_particles_1024_pool",
        "game3d_pbr_bvh_raytrace",
        "game3d_cinematic_max_rt_125pct",
        "stress_long_list_virtual_100k",
        "stress_complex_layout_2000_nodes",
        "stress_bulk_reactive_1000_nodes",
        "stress_wasm_dynamic_load_hotswap",
        "stress_hidpi_4x_1440x3168_scroll",
        "stress_240hz_scroll_and_hittest",
        "render_software_rounded_clip_cards",
        "render_software_primitives_image_vec",
        "render_software_portal_overlay_anim",
        "render_hardware_active_batching",
        "font_text_wrap_measure_cache",
        "app_smooth_scroll_fractional",
        "ui_markdown_codeblock_mount",
        "ui_view_macro_mount_500_nodes",
        "ui_router_freeze_switch",
        "ui_datatable_filter_select",
    ];
    for expected in expected_names.iter() {
        assert!(json.contains(expected));
    }
    let filtered: BenchReport = run_filtered_benchmark_suite(Some("reactive_signal_memo_diamond"));
    assert_eq!(filtered.get_metrics().len(), 1);
    assert_eq!(
        filtered.get_metrics()[0].get_name().as_str(),
        "reactive_signal_memo_diamond"
    );
}

#[test]
fn round_zero_contracts_behave_as_specified() {
    reset_reactive_runtime();
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let style: TextStyle = TextStyle::default();
    let sample: &str = "Deterministic text measurement 跨端排版";
    let full: TextLayoutResult = measurer.measure(sample, style, Some(180.0));
    let fast_size: Size = measurer.measure_size(sample, style, Some(180.0));
    assert_eq!(fast_size, full.get_size());
    let mut tree: SceneTree = SceneTree::default();
    let mut custom_style: Style = Style::default();
    custom_style.get_mut_paint().set_opacity(0.42);
    let node_id: NodeId = tree.create_view(custom_style);
    let borrowed: &Style = tree.get_node(node_id).unwrap().style_ref();
    assert_eq!(*borrowed, custom_style);
    let sig: Signal<u32> = Signal::new(1);
    assert!(!sig.has_subscribers());
    let (scope, _memo): (Scope, Memo<u32>) = Scope::run(|_: Scope| {
        let derived: Memo<u32> = Memo::new(move || sig.get() * 2);
        let _: u32 = derived.get();
        derived
    });
    assert!(sig.has_subscribers());
    scope.dispose();
    assert!(!sig.has_subscribers());
}

#[test]
fn stress_matrix_reports_tail_percentiles_ab_parity_and_json() {
    let (ab_entry, ab_summary): (StressMatrixEntry, PartialDamageAbSummary) =
        stress_partial_single_row_update_ab(6);
    assert_eq!(
        ab_entry.get_name().as_str(),
        "stress_partial_single_row_update_ab"
    );
    assert!(
        ab_summary.get_bit_exact_parity(),
        "partial layout damage must match full redraw bit-exact: {}",
        ab_summary.get_detail()
    );
    assert_eq!(ab_summary.get_verified_steps(), 6);
    assert_eq!(
        ab_summary
            .get_candidate_partial_damage()
            .get_full_redraw_count(),
        0
    );
    assert!(
        ab_summary
            .get_candidate_partial_damage()
            .get_mean_dirty_area_ratio()
            < ab_summary
                .get_baseline_full_redraw()
                .get_mean_dirty_area_ratio()
    );
    let vlist_entry: StressMatrixEntry = stress_virtual_list_scroll_tail(6);
    assert_eq!(vlist_entry.get_latency().get_iterations(), 6);
    assert!(vlist_entry.get_latency().get_p50_us() > 0.0);
    let resize_entry: StressMatrixEntry = stress_window_resize_reflow(6);
    assert_eq!(resize_entry.get_latency().get_iterations(), 6);
    assert!(
        resize_entry.get_detail().contains("stale_bounds=0"),
        "expected zero stale bounds during resize bursts: {}",
        resize_entry.get_detail()
    );
    let term_entry: StressMatrixEntry = stress_terminal_tui_diff(10);
    assert_eq!(term_entry.get_latency().get_iterations(), 10);
    assert!(
        term_entry.get_detail().contains("idle_bytes=0"),
        "expected zero idle bytes on TUI flush: {}",
        term_entry.get_detail()
    );
    assert!(
        term_entry.get_detail().contains("idle_ok=10/10"),
        "expected 10/10 idle TUI frames: {}",
        term_entry.get_detail()
    );
    let report: StressMatrixReport = StressMatrixReport::new(
        vec![ab_entry, vlist_entry, resize_entry, term_entry],
        Some(ab_summary),
    );
    let json: String = stress_matrix_to_json(&report);
    for expected in [
        "stress_partial_single_row_update_ab",
        "stress_virtual_list_scroll_tail",
        "stress_window_resize_reflow",
        "stress_terminal_tui_diff",
        "p50_us",
        "p95_us",
        "p99_us",
        "over_6_94ms_count",
        "over_16_67ms_count",
        "bit_exact_parity",
    ] {
        assert!(json.contains(expected), "missing JSON key {expected}");
    }
    let text: String = format_stress_matrix_report(&report);
    assert!(text.contains("A/B Partial-Layout Damage Parity"));
    let filtered: StressMatrixReport = run_filtered_stress_matrix(Some("stress_terminal_tui_diff"));
    assert_eq!(filtered.get_entries().len(), 1);
    assert!(filtered.partial_damage_ab().is_none());
}

#[test]
fn stress_high_refresh_240hz_360hz_stability_reports_metrics_and_parity() {
    let scroll_entry: StressMatrixEntry = stress_scroll_240hz_stability(8);
    assert_eq!(
        scroll_entry.get_name().as_str(),
        "stress_scroll_240hz_stability"
    );
    assert_eq!(scroll_entry.get_latency().get_iterations(), 8);
    assert!(scroll_entry.get_latency().get_effective_fps() > 0.0);
    assert!(
        scroll_entry.get_detail().contains("layout_nodes=0"),
        "scroll must not relayout: {}",
        scroll_entry.get_detail()
    );
    assert!(
        scroll_entry.get_detail().contains("composite_only=8/8"),
        "expected pure composite-only scroll frames: {}",
        scroll_entry.get_detail()
    );
    let game2d_entry: StressMatrixEntry = stress_game2d_240hz_stability(8);
    assert_eq!(
        game2d_entry.get_name().as_str(),
        "stress_game2d_240hz_stability"
    );
    assert_eq!(game2d_entry.get_latency().get_iterations(), 8);
    assert!(game2d_entry.get_latency().get_effective_fps() > 0.0);
    let game3d_cpu: StressMatrixEntry = stress_game3d_240hz_stability(4);
    assert_eq!(
        game3d_cpu.get_name().as_str(),
        "stress_game3d_240hz_stability"
    );
    assert_eq!(game3d_cpu.get_latency().get_iterations(), 4);
    assert!(
        game3d_cpu.get_detail().contains("parity=true"),
        "3D CPU stability path must preserve bit-exact parity: {}",
        game3d_cpu.get_detail()
    );
    let game3d_gpu: StressMatrixEntry = stress_game3d_240hz_stability_gpu(8);
    assert_eq!(
        game3d_gpu.get_name().as_str(),
        "stress_game3d_240hz_stability_gpu"
    );
    assert_eq!(game3d_gpu.get_latency().get_iterations(), 8);
    assert!(
        game3d_gpu.get_detail().contains("cpu_rgba_bytes=0"),
        "3D GPU direct composite must upload zero CPU RGBA bytes: {}",
        game3d_gpu.get_detail()
    );
    assert!(
        game3d_gpu.get_detail().contains("gpu_direct=8/8"),
        "expected all frames on GPU direct-draw path: {}",
        game3d_gpu.get_detail()
    );
    let report: StressMatrixReport = StressMatrixReport::new(
        vec![scroll_entry, game2d_entry, game3d_cpu, game3d_gpu],
        None,
    );
    let json: String = stress_matrix_to_json(&report);
    for expected in [
        "stress_scroll_240hz_stability",
        "stress_game2d_240hz_stability",
        "stress_game3d_240hz_stability",
        "stress_game3d_240hz_stability_gpu",
        "jitter_us",
        "over_2_78ms_count",
        "over_4_17ms_count",
        "missed_240hz_pct",
        "missed_360hz_pct",
        "effective_fps",
    ] {
        assert!(json.contains(expected), "missing JSON key {expected}");
    }
}

#[test]
fn observability_report_v1_emits_validates_in_process_and_passes_python_schema_validator() {
    let (ab_entry, ab_summary): (StressMatrixEntry, PartialDamageAbSummary) =
        stress_partial_single_row_update_ab(4);
    let stress: StressMatrixReport = StressMatrixReport::new(vec![ab_entry], Some(ab_summary));
    let obs: ObservabilityReportV1 =
        emit_stress_observability_report(&stress, "test-commit-sha", "release");
    assert_eq!(
        obs.get_schema_version().as_str(),
        OBSERVABILITY_SCHEMA_VERSION_V1
    );
    assert_eq!(obs.get_status(), ObservabilityStatus::Pass);
    assert!(validate_observability_report(&obs).is_ok());
    let json_text: String = observability_report_to_json(&obs);
    assert!(json_text.contains("layout.invalidations"));
    assert!(json_text.contains("layout.passes"));
    assert!(json_text.contains("layout.changed_passes"));
    assert!(json_text.contains("layout.changed_nodes_total"));
    assert!(json_text.contains("destroyed_owner.live_objects"));
    let mut bad_obs: ObservabilityReportV1 = obs.clone();
    bad_obs.metrics.push(
        ObservabilityMetric::measured_common(
            "gpu.util_pct",
            "gpu_resources",
            ObservabilityUnit::Percent,
            "stress",
            ObservabilityStatistic::Mean,
            0.0,
        )
        .with_evidence_refs(vec!["missing-ev-id".to_string()]),
    );
    let errs: Vec<String> = validate_observability_report(&bad_obs).unwrap_err();
    assert!(errs.len() >= 2);
    let validator_script: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("observability")
        .join("scripts")
        .join("validate_report.py");
    let self_test_out: Output = Command::new("python3")
        .arg(&validator_script)
        .arg("--self-test")
        .output()
        .unwrap();
    assert!(
        self_test_out.status.success(),
        "validate_report.py --self-test failed: {}",
        String::from_utf8_lossy(&self_test_out.stderr)
    );
    let tmp_path: PathBuf = temp_dir().join("euv_obs_report_v1_test.json");
    write(&tmp_path, json_text.as_bytes()).unwrap();
    let val_out: Output = Command::new("python3")
        .arg(&validator_script)
        .arg(&tmp_path)
        .output()
        .unwrap();
    let _: Result<(), Error> = remove_file(&tmp_path);
    assert!(
        val_out.status.success(),
        "validate_report.py rejected emitted report: stdout={} stderr={}",
        String::from_utf8_lossy(&val_out.stdout),
        String::from_utf8_lossy(&val_out.stderr)
    );
}

#[test]
fn adaptive_observability_report_validates_unobservable_null_144hz_ref_and_python_validator() {
    assert!((BUDGET_144HZ_MS - TARGET_FRAME_INTERVAL_144HZ_MS).abs() < 1e-9);
    let mut metrics: AdaptiveFrameMetrics = AdaptiveFrameMetrics::with_context(
        ObservableMetric::Measured(144.0),
        PresentTimingSource::SubmissionProxy,
        AdaptiveRouterSnapshot::default(),
    );
    metrics.set_frame_callback_count(144);
    metrics.set_frame_callback_interval_ms(ObservableMetric::Proxy(6.94));
    metrics.set_actual_present_interval_p95_ms(ObservableMetric::Proxy(6.85));
    metrics.set_present_outcome(SurfacePresentOutcome::Submitted);
    metrics.set_upload_strategy(UploadStrategy::DirectGpu);
    metrics.set_texture_upload_bytes(0);
    let report: ObservabilityReportV1 = emit_adaptive_observability_report(
        &metrics,
        ObservabilityPlatform::Android,
        (
            "Android 15",
            "headless-simulation",
            "vulkan",
            "adaptive-shadow",
        ),
        ("test-adaptive-sha", "release"),
    );
    assert_eq!(report.get_status(), ObservabilityStatus::Inconclusive);
    assert!(report.adaptive_router_snapshot().is_some());
    assert!(validate_observability_report(&report).is_ok());
    let json_text: String = observability_report_to_json(&report);
    assert!(json_text.contains("\"status\": \"unobservable\""));
    assert!(json_text.contains("\"value\": null"));
    assert!(json_text.contains("\"timing_source\": \"submission_proxy\""));
    assert!(json_text.contains("\"frame.target_interval_ms\""));
    assert!(json_text.contains("\"adaptive_router\""));
    let mut fake_zero_report: ObservabilityReportV1 = report.clone();
    fake_zero_report.metrics.push(ObservabilityMetric {
        id: "gpu.exec_ms".to_string(),
        scope: "frame_interaction".to_string(),
        unit: ObservabilityUnit::Ms,
        status: ObservabilityMetricStatus::Unobservable,
        timing_source: Some("unobservable".to_string()),
        upload_strategy: None,
        window: "adaptive_frame_snapshot".to_string(),
        statistic: ObservabilityStatistic::Value,
        value: Some(0.0),
        baseline: None,
        after_drain: None,
        slope_per_cycle: None,
        samples: None,
        source: None,
        clock: None,
        sample_rate_hz: None,
        reason: Some("unavailable".to_string()),
        evidence_refs: Vec::new(),
        threshold: None,
    });
    assert!(validate_observability_report(&fake_zero_report).is_err());
    let mut bad_proxy_report: ObservabilityReportV1 = report.clone();
    bad_proxy_report.metrics.push(
        ObservabilityMetric::proxy_common(
            "frame.interval_ms",
            "frame_interaction",
            ObservabilityUnit::Ms,
            "adaptive_frame_snapshot",
            ObservabilityStatistic::P95,
            6.94,
        )
        .with_timing_source("compositor_measured"),
    );
    assert!(validate_observability_report(&bad_proxy_report).is_err());
    let validator_script: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("observability")
        .join("scripts")
        .join("validate_report.py");
    let tmp_path: PathBuf = temp_dir().join("euv_adaptive_obs_report_v1_test.json");
    write(&tmp_path, json_text.as_bytes()).unwrap();
    let val_out: Output = Command::new("python3")
        .arg(&validator_script)
        .arg(&tmp_path)
        .output()
        .unwrap();
    let _: Result<(), Error> = remove_file(&tmp_path);
    assert!(
        val_out.status.success(),
        "validate_report.py rejected adaptive report: stdout={} stderr={}",
        String::from_utf8_lossy(&val_out.stdout),
        String::from_utf8_lossy(&val_out.stderr)
    );
}

#[test]
fn parallel_ab_suite_verifies_real_gpu_parity_and_json() {
    let mut engine: GpuComputeLayoutEngine = GpuComputeLayoutEngine::probe();
    let workers: usize = global_engine_worker_pool().total_threads();
    let ab1: ParallelAbCaseResult = run_parallel_ab1_sparse_reactive(&mut engine, workers, 16);
    let ab3: ParallelAbCaseResult = run_parallel_ab3_massive_grid_20k(&mut engine, workers, 2);
    let ab6: ParallelAbCaseResult = run_parallel_ab6_pipelined_dirty_span(&mut engine, 16);
    if var_os("LLVM_PROFILE_FILE").is_none() {
        assert!(ab1.get_passed(), "ab1 failed: {ab1:?}");
        assert!(ab6.get_passed(), "ab6 failed: {ab6:?}");
    } else {
        assert_eq!(ab1.get_router_selected_lane(), "CpuSerial");
        assert_eq!(ab1.get_steady_state_allocs(), 0);
        if engine.is_hardware_compute_ready() {
            assert!(ab1.get_gpu_exec_ns() > 0);
            assert!(ab1.get_draw_calls() > 0);
        }
    }
    assert!(ab3.get_passed(), "ab3 failed: {ab3:?}");
    assert!(ab3.get_max_error_px() <= 0.01);
    assert!(ab6.get_upload_savings_ratio() >= 0.90);
    assert_eq!(ab6.get_steady_state_allocs(), 0);
    if engine.is_hardware_compute_ready() {
        assert!(ab3.get_gpu_exec_ns() > 0);
        assert!(ab3.get_draw_calls() > 0);
        assert!(ab6.get_gpu_exec_ns() > 0);
        assert!(ab6.get_draw_calls() > 0);
    }
    let report: ParallelAbReport = ParallelAbReport::new(
        if engine.is_hardware_compute_ready() {
            "MetalHardware".to_string()
        } else {
            "CpuReferenceParity".to_string()
        },
        engine.is_hardware_compute_ready(),
        allocation_tracking_active(),
        workers,
        vec![ab1, ab3, ab6],
        true,
    );
    let formatted: String = format_parallel_ab_report(&report);
    let json: String = parallel_ab_report_to_json(&report);
    assert!(formatted.contains(PARALLEL_AB1_NAME));
    assert!(json.contains(PARALLEL_AB3_NAME));
    assert!(json.contains(PARALLEL_AB6_NAME));
}
