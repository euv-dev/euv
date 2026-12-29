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
        bench_ui_echart_clipped_render(10),
        bench_ui_input_trailing_and_chat_mount(4),
        bench_ui_error_boundary_happy_path(12),
        bench_app_close_teardown(4),
        bench_text_update_damage_repaint(6),
    ];
    let report: BenchReport = BenchReport::new(metrics);
    assert_eq!(report.get_metrics().len(), 32);
    for matrix_elems in report.get_metrics().iter() {
        assert!(matrix_elems.get_iterations() > 0);
        assert!(matrix_elems.get_ns_per_op() > 0.0);
        assert!(matrix_elems.get_ops_per_sec() > 0.0);
    }
    let json: String = BenchReport::to_json(&report);
    let expected_names: [&str; 32] = [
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
        "ui_echart_clipped_render",
        "ui_input_trailing_and_chat_mount",
        "ui_error_boundary_happy_path",
        "app_close_teardown",
        "render_text_update_damage_repaint",
    ];
    for expected in expected_names.iter() {
        assert!(json.contains(expected));
    }
    let filtered: BenchReport = BenchReport::run_filtered(Some("reactive_signal_memo_diamond"));
    assert_eq!(filtered.get_metrics().len(), 1);
    assert_eq!(
        filtered.get_metrics()[0].get_name().as_str(),
        "reactive_signal_memo_diamond"
    );
    let chart_filt: BenchReport = BenchReport::run_filtered(Some("ui_echart_clipped_render"));
    assert_eq!(chart_filt.get_metrics().len(), 1);
    let chat_filt: BenchReport =
        BenchReport::run_filtered(Some("ui_input_trailing_and_chat_mount"));
    assert_eq!(chat_filt.get_metrics().len(), 1);
    let eb_filt: BenchReport = BenchReport::run_filtered(Some("ui_error_boundary_happy_path"));
    assert_eq!(eb_filt.get_metrics().len(), 1);
    let close_filt: BenchReport = BenchReport::run_filtered(Some("app_close_teardown"));
    assert_eq!(close_filt.get_metrics().len(), 1);
    let dmg_filt: BenchReport =
        BenchReport::run_filtered(Some("render_text_update_damage_repaint"));
    assert_eq!(dmg_filt.get_metrics().len(), 1);
    assert!(
        dmg_filt.get_metrics()[0]
            .get_detail()
            .contains("ghost_px=0")
    );
}

#[test]
fn round_zero_contracts_behave_as_specified() {
    ReactiveRuntime::reset();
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
    let vlist_entry: StressMatrixEntry = stress_virtual_list_scroll_tail(20);
    assert_eq!(vlist_entry.get_latency().get_iterations(), 20);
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
    let json: String = StressMatrixReport::to_json(&report);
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
    let text: String = StressMatrixReport::format_text(&report);
    assert!(text.contains("A/B Partial-Layout Damage Parity"));
    let filtered: StressMatrixReport =
        StressMatrixReport::run_filtered(Some("stress_terminal_tui_diff"));
    assert_eq!(filtered.get_entries().len(), 1);
    assert!(filtered.partial_damage_ab().is_none());
    let portal_entry: StressMatrixEntry = stress_floating_portal_overlay_240hz(24);
    assert_eq!(
        portal_entry.get_name().as_str(),
        "stress_floating_portal_overlay_240hz"
    );
    assert!(
        portal_entry
            .get_detail()
            .contains("sibling_displacements=0"),
        "floating portal overlays must keep exact 0 sibling displacements: {}",
        portal_entry.get_detail()
    );
    let chart_report: StressMatrixReport =
        StressMatrixReport::run_filtered(Some("stress_echart_clipped_card_240hz"));
    assert_eq!(chart_report.get_entries().len(), 1);
    let chart_entry: &StressMatrixEntry = &chart_report.get_entries()[0];
    assert!(
        chart_entry.get_detail().contains("overflows=0"),
        "clipped echart card must never overflow: {}",
        chart_entry.get_detail()
    );
    assert!(
        chart_entry.get_detail().contains("clip_imbalances=0"),
        "clipped echart display list must balance PushClip/PopClip: {}",
        chart_entry.get_detail()
    );
    let input_report: StressMatrixReport =
        StressMatrixReport::run_filtered(Some("stress_input_trailing_and_theme_switch_240hz"));
    assert_eq!(input_report.get_entries().len(), 1);
    assert!(input_report.get_entries()[0].get_latency().get_iterations() >= 12);
    let chat_report: StressMatrixReport =
        StressMatrixReport::run_filtered(Some("stress_chat_stream_markdown_240hz"));
    assert_eq!(chat_report.get_entries().len(), 1);
    assert!(chat_report.get_entries()[0].get_latency().get_iterations() >= 12);
    let pool_report: StressMatrixReport =
        StressMatrixReport::run_filtered(Some("stress_resource_pool_ui_isolation_240hz"));
    assert_eq!(pool_report.get_entries().len(), 1);
    assert!(pool_report.get_entries()[0].get_latency().get_iterations() >= 16);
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
    let json: String = StressMatrixReport::to_json(&report);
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
        ObservabilityReportV1::from_stress_matrix(&stress, "test-commit-sha", "release");
    assert_eq!(
        obs.get_schema_version().as_str(),
        OBSERVABILITY_SCHEMA_VERSION_V1
    );
    assert_eq!(obs.get_status(), ObservabilityStatus::Pass);
    assert!(ObservabilityReportV1::validate(&obs).is_ok());
    let json_text: String = ObservabilityReportV1::to_json(&obs);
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
    let errs: Vec<String> = ObservabilityReportV1::validate(&bad_obs).unwrap_err();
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
    let report: ObservabilityReportV1 = ObservabilityReportV1::from_adaptive_metrics(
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
    assert!(ObservabilityReportV1::validate(&report).is_ok());
    let json_text: String = ObservabilityReportV1::to_json(&report);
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
    assert!(ObservabilityReportV1::validate(&fake_zero_report).is_err());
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
    assert!(ObservabilityReportV1::validate(&bad_proxy_report).is_err());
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
    let workers: usize = EngineWorkerPool::global().total_threads();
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
    let formatted: String = ParallelAbReport::format_text(&report);
    let json: String = ParallelAbReport::to_json(&report);
    assert!(formatted.contains(PARALLEL_AB1_NAME));
    assert!(json.contains(PARALLEL_AB3_NAME));
    assert!(json.contains(PARALLEL_AB6_NAME));
}

#[test]
fn hotspot_stress_suite_covers_all_five_subsystems_and_visual_quality() {
    let layout_entry: HotspotStressEntry = hotspot_layout_dirty_subtree_10k(2);
    let deep_flex_entry: HotspotStressEntry = hotspot_layout_deep_flex_tree(2);
    let soa_entry: HotspotStressEntry = hotspot_layout_parallel_soa_10k(2);
    let text_entry: HotspotStressEntry = hotspot_layout_text_measure_cache(2);
    let hit_entry: HotspotStressEntry = hotspot_scene_hittest_10k_scroll_top(2);
    let ptr_entry: HotspotStressEntry = hotspot_scene_pointer_move_5k(2);
    let scroll_entry: HotspotStressEntry = hotspot_scene_scroll_dispatch_10k(2);
    let dirty_entry: HotspotStressEntry = hotspot_scene_dirty_propagation_10k(2);
    let dl_entry: HotspotStressEntry = hotspot_render_display_list_10k_scroll(2);
    let sw_entry: HotspotStressEntry = hotspot_render_software_1080p_multi_rect(2);
    let hw_entry: HotspotStressEntry = hotspot_render_hardware_5k_cull_text(2);
    let glyph_entry: HotspotStressEntry = hotspot_render_glyph_atlas_shaping_500(2);
    let fanout_entry: HotspotStressEntry = hotspot_reactive_fanout_1000(4);
    let diamond_entry: HotspotStressEntry = hotspot_reactive_deep_diamond_32(4);
    let (visual_entry, quality): (HotspotStressEntry, VisualQualityMetrics) =
        hotspot_visual_hidpi_quality(2);
    let backend_entry: HotspotStressEntry = hotspot_visual_backend_dispatch_overhead(2);
    let (water_entry, water_metrics): (HotspotStressEntry, Water3dHorizonMetrics) =
        hotspot_visual_water3d_horizon(2);
    assert!(quality.get_sharpness_1x() > 10.0);
    assert!(quality.get_sharpness_2x() > 10.0);
    assert!(quality.get_aa_edge_smoothness() >= 0.0);
    assert!(quality.get_ssim() >= 0.99);
    assert!(quality.get_psnr_db() >= 40.0);
    assert!(quality.get_framebuffer_bytes_2x() > 0);
    assert!(water_metrics.get_level_seam_max_jump() >= 0.0);
    assert!(water_metrics.get_level_seam_mean_jump() >= 0.0);
    assert!(water_metrics.get_tilted_jaggedness() >= 0.0);
    assert!(water_metrics.get_far_water_temporal_flicker() >= 0.0);
    assert!(water_metrics.get_far_water_max_flicker() >= 0.0);
    assert!(water_metrics.get_full_frame_temporal_flicker() >= 0.0);
    assert!(water_metrics.get_full_frame_max_flicker() >= 0.0);
    assert!(water_metrics.get_full_frame_spike_ratio() >= 0.0);
    assert!(water_metrics.get_sky_temporal_flicker() >= 0.0);
    assert!(water_metrics.get_sky_max_flicker() >= 0.0);
    assert!(water_metrics.get_peak_step_sky_flicker() >= 0.0);
    assert!(water_metrics.get_mid_water_temporal_flicker() >= 0.0);
    assert!(water_metrics.get_mid_water_max_flicker() >= 0.0);
    assert!(water_metrics.get_near_water_temporal_flicker() >= 0.0);
    assert!(water_metrics.get_near_water_max_flicker() >= 0.0);
    assert!(water_metrics.get_worst_tile_flicker() >= 0.0);
    assert!(water_metrics.get_worst_tile_x() < 8);
    assert!(water_metrics.get_worst_tile_y() < 6);
    assert!(water_metrics.get_near_water_sharpness() > 5.0);
    assert!(water_metrics.get_gpu_pass_prep_us() > 0.0);
    assert!(water_metrics.get_gpu_boat_verts() > 0);
    assert!(water_entry.get_detail().contains("tilt_jagg="));
    assert!(water_entry.get_detail().contains("worst_tile="));
    assert!(diamond_entry.get_detail().contains("sink_runs=4/4"));
    assert_eq!(soa_entry.get_iterations(), 2);
    assert_eq!(ptr_entry.get_iterations(), 2);
    assert_eq!(scroll_entry.get_iterations(), 2);
    let report: HotspotStressReport = HotspotStressReport::new(
        allocation_tracking_active(),
        vec![
            layout_entry,
            deep_flex_entry,
            soa_entry,
            text_entry,
            hit_entry,
            ptr_entry,
            scroll_entry,
            dirty_entry,
            dl_entry,
            sw_entry,
            hw_entry,
            glyph_entry,
            fanout_entry,
            diamond_entry,
            visual_entry,
            backend_entry,
            water_entry,
        ],
    );
    assert!(!report.is_empty());
    assert_eq!(report.len(), 17);
    assert_eq!(
        report.get_allocation_tracking(),
        allocation_tracking_active()
    );
    for entry in report.get_entries().iter() {
        assert!(!entry.get_name().is_empty());
        assert!(!entry.get_subsystem().is_empty());
        assert!(entry.get_iterations() > 0);
        assert!(entry.get_p50_us() >= 0.0);
        assert!(entry.get_p95_us() >= 0.0);
        assert!(entry.get_p99_us() >= 0.0);
        assert!(entry.get_max_us() >= 0.0);
        assert!(entry.get_mean_us() >= 0.0);
        assert!(entry.get_effective_fps() >= 0.0);
        assert!(entry.get_allocs_per_op() >= 0.0);
        assert!(entry.get_bytes_per_op() >= 0.0);
        let _: u64 = entry.get_peak_live_bytes();
    }
    let text_out: String = HotspotStressReport::format_text(&report);
    let json_out: String = HotspotStressReport::to_json(&report);
    assert!(text_out.contains(HOTSPOT_LAYOUT_DIRTY_10K));
    assert!(text_out.contains(HOTSPOT_LAYOUT_PARALLEL_SOA_10K));
    assert!(text_out.contains(HOTSPOT_SCENE_POINTER_ROUTE_5K));
    assert!(text_out.contains(HOTSPOT_SCENE_SCROLL_DISPATCH_10K));
    assert!(json_out.contains(HOTSPOT_VISUAL_HIDPI_QUALITY));
    assert!(json_out.contains(HOTSPOT_VISUAL_WATER3D_HORIZON));
    let empty_filtered: HotspotStressReport =
        HotspotStressReport::run_filtered(Some("no_matching_hotspot_scenario"));
    assert!(empty_filtered.is_empty());
    assert_eq!(empty_filtered.len(), 0);
    let empty_text: String = HotspotStressReport::format_text(&empty_filtered);
    assert!(!empty_text.is_empty());
    let single_filtered: HotspotStressReport =
        HotspotStressReport::run_filtered(Some(HOTSPOT_REACTIVE_DIAMOND_32));
    assert_eq!(single_filtered.len(), 1);
    let all_none: HotspotStressReport = HotspotStressReport::run_filtered(None);
    assert_eq!(all_none.len(), 17);
    let all_empty_str: HotspotStressReport = HotspotStressReport::run_filtered(Some(""));
    assert_eq!(all_empty_str.len(), 17);
}

#[test]
fn cold_start_white_screen_ttff_verifies_non_blank_pixels_and_reports_details() {
    let (entry, report): (StressMatrixEntry, ColdStartTtffReport) = stress_cold_start_ttff(2);
    assert!(entry.get_detail().contains("non_blank_px="));
    assert!(report.get_median().get_non_blank_pixels() > 10_000);
    let formatted: String = format_cold_start_ttff_report(&report);
    assert!(formatted.contains("non_blank_px="));
    let metric: BenchMetric = bench_cold_start_ttff(2);
    assert!(metric.get_detail().contains("non_blank_px="));
    assert!(report.get_median().get_total_ttff_ms() < TTFF_WHITE_SCREEN_BUDGET_P50_MS * 100.0);
    assert!(report.get_p95_total_ttff_ms() < TTFF_WHITE_SCREEN_BUDGET_P95_MS * 100.0);
}

#[test]
fn stress_bind_children_1k_diff_executes_and_filters_cleanly() {
    let direct: StressMatrixEntry = stress_bind_children_1k_diff(8);
    assert_eq!(direct.get_name(), "stress_bind_children_1000_diff");
    assert!(direct.get_detail().contains("bind_children_diff"));
    assert!(direct.get_detail().contains("rows=1000"));
    assert!(direct.get_latency().get_mean_us() >= 0.0);
    let filtered: StressMatrixReport =
        run_filtered_stress_matrix(Some("stress_bind_children_1000_diff"));
    assert_eq!(filtered.get_entries().len(), 1);
    assert_eq!(
        filtered.get_entries()[0].get_name(),
        "stress_bind_children_1000_diff"
    );
    assert!(filtered.get_entries()[0].get_detail().contains("rows=1000"));
}

#[test]
fn stress_guest_wasm_hot_swap_240hz_executes_and_filters_cleanly() {
    let direct: StressMatrixEntry = stress_guest_wasm_hot_swap_240hz(36);
    assert_eq!(direct.get_name(), "stress_guest_wasm_hot_swap_240hz");
    assert!(direct.get_detail().contains("guest_wasm_hot_swap"));
    assert!(direct.get_detail().contains("swaps=2"));
    assert!(direct.get_latency().get_iterations() == 36);
    assert!(direct.get_latency().get_mean_us() >= 0.0);
    let filtered: StressMatrixReport =
        run_filtered_stress_matrix(Some("stress_guest_wasm_hot_swap_240hz"));
    assert_eq!(filtered.get_entries().len(), 1);
    assert_eq!(
        filtered.get_entries()[0].get_name(),
        "stress_guest_wasm_hot_swap_240hz"
    );
}

#[test]
fn stress_ui_all_components_and_codeblock_scroll_fullscreen_execute_cleanly() {
    let entries: [StressMatrixEntry; 6] = [
        stress_ui_core_primitives_240hz(4),
        stress_ui_forms_inputs_240hz(4),
        stress_ui_navigation_overlays_240hz(4),
        stress_ui_data_ai_dev_240hz(4),
        stress_ui_visual_media_dynamic_240hz(4),
        stress_ui_codeblock_scroll_fullscreen_240hz(20),
    ];
    let expected_names: [&str; 6] = [
        STRESS_UI_CORE_PRIMITIVES_NAME,
        STRESS_UI_FORMS_INPUTS_NAME,
        STRESS_UI_NAV_OVERLAYS_NAME,
        STRESS_UI_DATA_AI_DEV_NAME,
        STRESS_UI_VISUAL_MEDIA_DYN_NAME,
        STRESS_UI_CODEBLOCK_SCROLL_FS_NAME,
    ];
    for (entry, expected) in entries.iter().zip(expected_names.iter()) {
        assert_eq!(entry.get_name(), *expected);
        assert!(entry.get_latency().get_iterations() >= 4);
        assert!(entry.get_latency().get_mean_us() >= 0.0);
    }
    assert!(entries[5].get_detail().contains("lines=2500"));
    assert!(entries[5].get_detail().contains("fs_toggles="));
    let filtered: StressMatrixReport =
        run_filtered_stress_matrix(Some(STRESS_UI_CODEBLOCK_SCROLL_FS_NAME));
    assert_eq!(filtered.get_entries().len(), 1);
    assert_eq!(
        filtered.get_entries()[0].get_name(),
        STRESS_UI_CODEBLOCK_SCROLL_FS_NAME
    );
    let bench_metric: BenchMetric = bench_ui_codeblock_scroll_fullscreen(4);
    assert_eq!(bench_metric.get_name(), BENCH_UI_CODEBLOCK_SCROLL_FS_NAME);
    assert!(bench_metric.get_ops_per_sec() > 0.0);
    let filtered_bench: BenchReport =
        run_filtered_benchmark_suite(Some(BENCH_UI_CODEBLOCK_SCROLL_FS_NAME));
    assert_eq!(filtered_bench.get_metrics().len(), 1);
    assert_eq!(
        filtered_bench.get_metrics()[0].get_name(),
        BENCH_UI_CODEBLOCK_SCROLL_FS_NAME
    );
}
