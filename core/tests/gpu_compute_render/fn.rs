use super::*;

#[test]
fn gpu_compute_abi_struct_sizes_match_hardware_contract() {
    assert_eq!(size_of::<GpuLayoutNodeInput>(), 64);
    assert_eq!(size_of::<GpuLayoutNodeOutput>(), 32);
    assert_eq!(size_of::<GpuVisualStyleInput>(), 48);
    assert_eq!(size_of::<GpuDrawIndirectArgs>(), 16);
    assert_eq!(size_of::<GpuLevelUniform>(), 64);
    assert_eq!(size_of::<GpuPrimitiveInstance>(), 64);
}

fn build_test_compute_scene(
    mode: GpuLayoutMode,
    child_count: usize,
    grid_cols: f32,
    pick_point: Option<[f32; 2]>,
) -> GpuComputeSceneInput {
    let total_nodes: usize = 1 + child_count;
    let mut nodes: Vec<GpuLayoutNodeInput> = Vec::with_capacity(total_nodes);
    let mut visuals: Vec<GpuVisualStyleInput> = Vec::with_capacity(total_nodes);
    let root_flags: u32 = pack_gpu_layout_flags(
        mode,
        GpuJustifyMode::Start,
        GpuAlignMode::Stretch,
        true,
        true,
        true,
    );
    nodes.push(GpuLayoutNodeInput {
        parent_bfs: u32::MAX,
        first_child: 1,
        child_count: child_count as u32,
        flags_kind: root_flags,
        pref_min_size: [640.0, 480.0, 0.0, 0.0],
        pad_gap_flex: [8.0, 8.0, 4.0, 4.0],
        extra_or_intrinsic: [grid_cols, 0.0, 0.0, 0.0],
    });
    visuals.push(GpuVisualStyleInput {
        color_rgba: GpuPrimitiveInstance::pack_color_rgba8(Color::rgb(24, 32, 48)),
        aux_color_rgba: 0,
        uv_rect: [0, 0, u16::MAX, u16::MAX],
        radii_border: [GpuPrimitiveInstance::pack_u16_q4(6.0); 4],
        kind_flags: GpuPrimitiveInstance::pack_kind_flags(PrimKind::RoundedRect, 0, 0, 0),
        extra_param: 0,
        clip_ancestor_bfs: u32::MAX,
        scroll_layer_id: 0,
        opacity_q16: u16::MAX as u32,
        z_order_bias: 0,
    });
    let child_mode: GpuLayoutMode = match mode {
        GpuLayoutMode::DataViz => GpuLayoutMode::DataViz,
        GpuLayoutMode::Spring => GpuLayoutMode::Spring,
        _ => GpuLayoutMode::Block,
    };
    for child_idx in 0..child_count {
        let child_flags: u32 = pack_gpu_layout_flags(
            child_mode,
            GpuJustifyMode::Start,
            GpuAlignMode::Start,
            true,
            true,
            true,
        );
        let (pref_min_size, pad_gap_flex, extra_or_intrinsic): ([f32; 4], [f32; 4], [f32; 4]) =
            match mode {
                GpuLayoutMode::DataViz => (
                    [20.0, 20.0, 0.0, 0.0],
                    [0.0, 0.0, 0.0, 0.0],
                    [
                        ((child_idx + 1) as f32) / (child_count as f32),
                        0.0,
                        0.0,
                        0.0,
                    ],
                ),
                GpuLayoutMode::Spring => (
                    [
                        20.0 + (child_idx as f32) * 18.0,
                        24.0 + (child_idx as f32) * 10.0,
                        40.0,
                        28.0,
                    ],
                    [180.0, 18.0, 0.0, 0.0],
                    [1.0, 0.0, 1.0, 0.0],
                ),
                _ => (
                    [48.0, 28.0, 16.0, 16.0],
                    [2.0, 2.0, 0.0, if child_idx % 2 == 0 { 1.0 } else { 0.0 }],
                    [0.0, 0.0, 48.0, 28.0],
                ),
            };
        nodes.push(GpuLayoutNodeInput {
            parent_bfs: 0,
            first_child: 0,
            child_count: 0,
            flags_kind: child_flags,
            pref_min_size,
            pad_gap_flex,
            extra_or_intrinsic,
        });
        visuals.push(GpuVisualStyleInput {
            color_rgba: GpuPrimitiveInstance::pack_color_rgba8(Color::rgb(
                40 + ((child_idx * 17) % 180) as u8,
                110,
                220,
            )),
            aux_color_rgba: 0,
            uv_rect: [0, 0, u16::MAX, u16::MAX],
            radii_border: [GpuPrimitiveInstance::pack_u16_q4(4.0); 4],
            kind_flags: GpuPrimitiveInstance::pack_kind_flags(PrimKind::RoundedRect, 0, 0, 0),
            extra_param: 0,
            clip_ancestor_bfs: u32::MAX,
            scroll_layer_id: 0,
            opacity_q16: u16::MAX as u32,
            z_order_bias: 0,
        });
    }
    GpuComputeSceneInput {
        nodes,
        visuals,
        level_offsets: vec![0, 1, total_nodes as u32],
        viewport_size: [640.0, 480.0],
        root_boundary_rect: [0.0, 0.0, 640.0, 480.0],
        dt_secs: 1.0 / 120.0,
        pick_point,
        clear_color: Color::rgb(8, 12, 20),
    }
}

#[test]
fn cpu_reference_compute_layout_supports_all_modes_and_hit_test() {
    let modes: [(GpuLayoutMode, f32); 5] = [
        (GpuLayoutMode::Grid, 4.0),
        (GpuLayoutMode::FlexRow, 1.0),
        (GpuLayoutMode::FlexColumn, 1.0),
        (GpuLayoutMode::DataViz, 1.0),
        (GpuLayoutMode::Spring, 1.0),
    ];
    for (mode, cols) in modes {
        let scene: GpuComputeSceneInput = build_test_compute_scene(mode, 16, cols, None);
        let res: GpuComputeDispatchResult = execute_cpu_reference_compute(&scene);
        assert_eq!(res.get_outputs().len(), 17);
        assert_eq!(res.get_indirect_args().get_vertex_count(), 6);
        assert_eq!(
            res.get_indirect_args().get_instance_count() as usize,
            res.get_primitives().len()
        );
        assert!(res.get_indirect_args().get_instance_count() >= 1);
        let target_rect: [f32; 4] = res.get_outputs()[1].get_rect();
        let probe: [f32; 2] = [
            target_rect[0] + target_rect[2] * 0.5,
            target_rect[1] + target_rect[3] * 0.5,
        ];
        let hit_scene: GpuComputeSceneInput = build_test_compute_scene(mode, 16, cols, Some(probe));
        let hit_res: GpuComputeDispatchResult = execute_cpu_reference_compute(&hit_scene);
        assert_ne!(hit_res.get_hit_node_bfs(), GPU_HIT_TEST_MISS);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn metal_gpu_compute_layout_and_indirect_draw_parity_across_all_modes() {
    let mut engine: GpuComputeLayoutEngine = GpuComputeLayoutEngine::probe();
    assert!(engine.is_hardware_compute_ready());
    let modes: [(GpuLayoutMode, f32); 5] = [
        (GpuLayoutMode::Grid, 4.0),
        (GpuLayoutMode::FlexRow, 1.0),
        (GpuLayoutMode::FlexColumn, 1.0),
        (GpuLayoutMode::DataViz, 1.0),
        (GpuLayoutMode::Spring, 1.0),
    ];
    for (mode, cols) in modes {
        let base_scene: GpuComputeSceneInput = build_test_compute_scene(mode, 32, cols, None);
        let cpu_ref: GpuComputeDispatchResult = execute_cpu_reference_compute(&base_scene);
        let target_rect: [f32; 4] = cpu_ref.get_outputs()[2].get_rect();
        let pick_xy: [f32; 2] = [
            target_rect[0] + target_rect[2] * 0.5,
            target_rect[1] + target_rect[3] * 0.5,
        ];
        let scene: GpuComputeSceneInput = build_test_compute_scene(mode, 32, cols, Some(pick_xy));
        let cpu_with_pick: GpuComputeDispatchResult = execute_cpu_reference_compute(&scene);
        let gpu_res: GpuComputeDispatchResult = engine.dispatch(&scene, true);
        assert_eq!(
            gpu_res.get_backend_kind(),
            GpuComputeBackendKind::MetalHardware
        );
        assert!(gpu_res.get_gpu_compute_ns() > 0);
        assert!(gpu_res.get_gpu_render_ns() > 0);
        assert!(gpu_res.get_draw_calls() > 0);
        assert!(gpu_res.get_offscreen_non_zero_pixels() > 0);
        assert_eq!(gpu_res.get_indirect_args().get_vertex_count(), 6);
        assert_eq!(
            gpu_res.get_indirect_args().get_instance_count(),
            cpu_with_pick.get_indirect_args().get_instance_count()
        );
        let max_err: f32 = max_layout_output_error_px(
            gpu_res.get_outputs().as_slice(),
            cpu_with_pick.get_outputs().as_slice(),
        );
        assert!(max_err <= 0.01);
        assert_eq!(gpu_res.get_hit_node_bfs(), cpu_with_pick.get_hit_node_bfs());
    }
}

#[cfg(target_os = "macos")]
#[test]
fn metal_dual_kawase_blur_down_and_up_and_render_graph_execution() {
    let mut driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    assert!(driver.get_blur_pipeline_handle() != 0);
    assert!(driver.get_blur_up_pipeline_handle() != 0);
    assert!(driver.supports_backdrop_blur_pass());
    assert!(driver.precompiled_pipeline_count() >= 2);
    hydrate_metal_scene_3d_pipelines_if_needed(&mut driver);
    assert_eq!(driver.precompiled_pipeline_count(), 4);
    assert_ne!(driver.get_scene_depth_stencil_handle(), 0);
    hydrate_metal_scene_3d_pipelines_if_needed(&mut driver);
    assert!(metal_should_serialize_binary_archive(
        false,
        true,
        true,
        "Apple M4 Max"
    ));
    assert!(!metal_should_serialize_binary_archive(
        true,
        true,
        true,
        "Apple M4 Max"
    ));
    assert!(!metal_should_serialize_binary_archive(
        false,
        false,
        true,
        "Apple M4 Max"
    ));
    assert!(!metal_should_serialize_binary_archive(
        false,
        true,
        false,
        "Apple M4 Max"
    ));
    assert!(!metal_should_serialize_binary_archive(
        false,
        true,
        true,
        "Apple Simulator"
    ));
    unsafe {
        metal_finish_binary_archive(null_mut(), null_mut(), false, false, "Apple M4 Max");
    }
    let old_depth: usize = driver.get_scene_depth_stencil_handle();
    release_native_gpu_object(old_depth);
    let NativeGpuDriver {
        scene_depth_stencil_handle,
        pbr_scene_resources,
        ..
    } = &mut driver;
    *scene_depth_stencil_handle = 0;
    release_native_gpu_object(pbr_scene_resources.pipelines[0]);
    pbr_scene_resources.pipelines[0] = 0;
    hydrate_metal_scene_3d_pipelines_if_needed(&mut driver);
    assert_ne!(driver.get_scene_depth_stencil_handle(), 0);
    let report: ShaderPrecompileReport =
        NativeGpuDriver::precompile_shaders(GraphicsBackend::Metal);
    assert_eq!(report.get_hardware_compiled_programs(), 4);
    let warmed_driver: NativeGpuDriver = NativeGpuDriver::probe(GraphicsBackend::Metal);
    assert_eq!(warmed_driver.precompiled_pipeline_count(), 4);
    let mut graph: RenderGraph = RenderGraph::default();
    assert_eq!(graph.get_max_frames_in_flight(), 2);
    let mut compute_engine: GpuComputeLayoutEngine = GpuComputeLayoutEngine::probe();
    let compute_scene: GpuComputeSceneInput =
        build_test_compute_scene(GpuLayoutMode::Grid, 24, 4.0, None);
    let mut batch: GpuBatch = GpuBatch::default();
    batch.set_scissor(Rect::new(0.0, 0.0, 320.0, 240.0));
    let quad: GpuQuadInstance = GpuQuadInstance {
        rect: [16.0, 16.0, 120.0, 80.0],
        clip: [0.0, 0.0, 320.0, 240.0],
        color: [0.2, 0.5, 0.9, 1.0],
        secondary_color: [0.0; 4],
        radii: [8.0; 4],
        stroke_or_blur: 0.0,
        angle_rad: 0.0,
        kind: GpuPrimitiveKind::RoundedRect as u32,
        reserved: 0,
    };
    batch
        .get_mut_primitives()
        .push(GpuPrimitiveInstance::from_quad_instance(&quad, 0, 0));
    let blur_pass: GpuBackdropBlurPass = GpuBackdropBlurPass {
        bounds: Rect::new(24.0, 24.0, 96.0, 64.0),
        input_bounds: Rect::new(16.0, 16.0, 112.0, 80.0),
        clip_rect: Rect::new(0.0, 0.0, 320.0, 240.0),
        radii: [8.0; 4],
        blur_radius: 12.0,
        layer_id: 0,
    };
    let target: RenderGraphFrameTarget =
        RenderGraphFrameTarget::new(320, 240, Color::rgb(12, 16, 24));
    let receipt: RenderGraphExecutionReceipt = graph
        .execute_frame(
            &mut driver,
            target,
            &[batch],
            &[blur_pass],
            Some((&mut compute_engine, &compute_scene)),
        )
        .expect("render graph execute_frame");
    assert!(
        receipt
            .get_executed_passes()
            .contains(&RenderGraphPassKind::ComputeLayout)
    );
    assert!(
        receipt
            .get_executed_passes()
            .contains(&RenderGraphPassKind::DualKawaseBackdropBlur)
    );
    assert!(
        receipt
            .get_executed_passes()
            .contains(&RenderGraphPassKind::UberUiDirectAndIndirect)
    );
    assert_eq!(receipt.get_blur_passes_executed(), 1);
    assert!(receipt.get_draw_calls() >= 3);
    assert!(receipt.get_submitted_fence_id() > 0);
    assert!(receipt.get_gpu_compute_ns() > 0);
}

#[test]
fn subtree_partition_planner_mixed_cpu_and_gpu_predicates() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let chrome_style: Style = Style::default().column();
    let chrome_root: NodeId = tree.create_view(chrome_style);
    tree.append_child(root, chrome_root);
    for _ in 0..8usize {
        let mut text_style: Style = Style::default();
        text_style.get_mut_text().set_overflow(TextOverflow::Wrap);
        let text_node: NodeId = tree.create_text("Header label".to_string(), text_style);
        tree.append_child(chrome_root, text_node);
    }
    let mut grid_style: Style = Style::default();
    grid_style.get_mut_layout().set_display(Display::Grid);
    grid_style.get_mut_layout().set_grid_columns(8);
    let grid_root: NodeId = tree.create_view(grid_style);
    tree.append_child(root, grid_root);
    let mut cell_style: Style = Style::default();
    cell_style.get_mut_layout().set_width(Length::Number(40.0));
    cell_style.get_mut_layout().set_height(Length::Number(24.0));
    cell_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(30, 64, 175)));
    for _ in 0..560usize {
        let cell: NodeId = tree.create_view(cell_style);
        tree.append_child(grid_root, cell);
    }
    let mut cfg: SubtreePartitionConfig = SubtreePartitionConfig::default();
    cfg.set_hardware_compute_ready(true);
    let planner: SubtreePartitionPlanner = SubtreePartitionPlanner::with_config(cfg);
    let plan: SubtreePartitionPlan = planner.plan_tree(&tree);
    assert!(plan.get_requires_mixed_coexec());
    assert_eq!(plan.get_gpu_subtree_count(), 1);
    assert_eq!(plan.get_cpu_subtree_count(), 1);
    assert!(plan.get_gpu_node_count() >= 561);
    let chrome_entry: &SubtreePartitionEntry = plan
        .get_entries()
        .iter()
        .find(|entry: &&SubtreePartitionEntry| entry.get_root_node() == chrome_root)
        .expect("chrome entry");
    assert_eq!(chrome_entry.get_lane(), SubtreeLane::CpuSubtree);
    assert_eq!(
        chrome_entry.reject_reason_value(),
        Some(GpuSubtreeRejectReason::TextWrapRatioExceeded)
    );
    let gpu_scene: GpuComputeSceneInput =
        SubtreePartitionPlanner::build_gpu_compute_scene_from_subtree(
            &tree, grid_root, 1280.0, 720.0, 0.0, 0.0,
        );
    assert_eq!(gpu_scene.get_nodes().len(), 561);
    let cpu_res: GpuComputeDispatchResult = execute_cpu_reference_compute(&gpu_scene);
    assert_eq!(cpu_res.get_outputs().len(), 561);
    let mut throttled_cfg: SubtreePartitionConfig = cfg;
    throttled_cfg.set_thermal_throttled(true);
    let throttled_plan: SubtreePartitionPlan =
        SubtreePartitionPlanner::with_config(throttled_cfg).plan_tree(&tree);
    assert_eq!(throttled_plan.get_gpu_subtree_count(), 0);
    let mut forced_planner: SubtreePartitionPlanner = SubtreePartitionPlanner::with_config(cfg);
    forced_planner.register_boundary(LayoutBoundary::new(
        grid_root,
        LayoutBoundaryHint::ForceCpu,
        true,
        true,
    ));
    let forced_plan: SubtreePartitionPlan = forced_planner.plan_tree(&tree);
    assert_eq!(forced_plan.get_gpu_subtree_count(), 0);
}

#[test]
fn adaptive_execution_router_cost_equations_hysteresis_backoff_and_zero_noise_oscillation() {
    let mut router: AdaptiveExecutionRouter = AdaptiveExecutionRouter::default();
    assert_eq!(router.get_active_lane(), ExecutionLane::CpuSerial);
    let gpu_heavy: ExecutionWorkloadFeatures = ExecutionWorkloadFeatures {
        dirty_nodes: 12_000,
        visible_nodes: 12_000,
        tree_depth: 4,
        gpu_eligible_nodes: 12_000,
        cpu_chrome_nodes: 0,
        dirty_upload_bytes: 32_768,
        wrapping_text_ratio: 0.0,
        worker_threads: 8,
        gpu_compute_available: true,
        thermal_throttled: false,
    };
    for step in 0..4u64 {
        let dec: ExecutionRouterDecision = router.evaluate(gpu_heavy, step * 16);
        assert!(!dec.get_switched());
        assert_eq!(dec.get_active_lane(), ExecutionLane::CpuSerial);
    }
    let switch_dec: ExecutionRouterDecision = router.evaluate(gpu_heavy, 80);
    assert!(switch_dec.get_switched());
    assert_eq!(switch_dec.get_active_lane(), ExecutionLane::GpuCompute);
    let small_scene: ExecutionWorkloadFeatures = ExecutionWorkloadFeatures {
        dirty_nodes: 24,
        visible_nodes: 24,
        tree_depth: 2,
        gpu_eligible_nodes: 24,
        cpu_chrome_nodes: 0,
        dirty_upload_bytes: 1_536,
        wrapping_text_ratio: 0.0,
        worker_threads: 8,
        gpu_compute_available: true,
        thermal_throttled: false,
    };
    for step in 0..6u64 {
        let dec: ExecutionRouterDecision = router.evaluate(small_scene, 100 + step * 16);
        assert!(!dec.get_switched());
        assert_eq!(dec.get_active_lane(), ExecutionLane::GpuCompute);
    }
    let after_dwell: ExecutionRouterDecision = router.evaluate(small_scene, 420);
    assert!(after_dwell.get_switched());
    assert_eq!(after_dwell.get_active_lane(), ExecutionLane::CpuSerial);
    router.observe_frame(50_000.0, 0, 0, small_scene, true, 436);
    assert_eq!(router.get_total_regressions(), 1);
    assert!(router.get_backoff_until_ms() >= 1_436);
    let mut noisy_router: AdaptiveExecutionRouter = AdaptiveExecutionRouter::default();
    let borderline: ExecutionWorkloadFeatures = ExecutionWorkloadFeatures {
        dirty_nodes: 1_200,
        visible_nodes: 1_200,
        tree_depth: 3,
        gpu_eligible_nodes: 1_200,
        cpu_chrome_nodes: 0,
        dirty_upload_bytes: 8_192,
        wrapping_text_ratio: 0.02,
        worker_threads: 4,
        gpu_compute_available: true,
        thermal_throttled: false,
    };
    let mut switches_after_warmup: u64 = 0;
    for frame in 0..240u64 {
        let jitter: f64 = if frame % 2 == 0 { 1.10 } else { 0.90 };
        let dec: ExecutionRouterDecision = noisy_router.evaluate(borderline, frame * 16);
        if frame >= 40 && dec.get_switched() {
            switches_after_warmup += 1;
        }
        noisy_router.observe_frame(
            140.0 * jitter,
            (140_000.0 * jitter) as u64,
            50_000,
            borderline,
            false,
            frame * 16,
        );
    }
    assert_eq!(switches_after_warmup, 0);
    let mut failover_router: AdaptiveExecutionRouter = AdaptiveExecutionRouter::default();
    failover_router.set_active_lane(ExecutionLane::GpuCompute);
    let mut thermal_workload: ExecutionWorkloadFeatures = gpu_heavy;
    thermal_workload.set_thermal_throttled(true);
    let fail_dec: ExecutionRouterDecision = failover_router.evaluate(thermal_workload, 16);
    assert!(fail_dec.get_fault_failover());
    assert_eq!(fail_dec.get_active_lane(), ExecutionLane::CpuParallel);
    assert!(failover_router.can_probe(4.0, 16.6));
    assert!(!failover_router.can_probe(12.0, 16.6));
    failover_router.set_consecutive_deadline_misses(3);
    assert!(failover_router.can_probe(15.0, 16.6));
}

#[test]
fn dirty_span_coalescer_saves_over_90_percent_and_incremental_glyph_atlas_tracks_dirty_rects() {
    let mut coalescer: DirtySpanCoalescer = DirtySpanCoalescer::default();
    let mut prims: Vec<GpuPrimitiveInstance> = Vec::with_capacity(1_000);
    for idx in 0..1_000usize {
        let mut prim: GpuPrimitiveInstance = GpuPrimitiveInstance::default();
        prim.set_rect([(idx as f32) * 2.0, 10.0, 20.0, 20.0]);
        prims.push(prim);
    }
    let first_spans: usize = coalescer.diff_and_coalesce(prims.as_slice()).len();
    assert_eq!(first_spans, 1);
    let clean_spans: usize = coalescer.diff_and_coalesce(prims.as_slice()).len();
    assert_eq!(clean_spans, 0);
    assert_eq!(coalescer.get_last_dirty_bytes(), 0);
    for prim in &mut prims[500..510] {
        prim.set_color_rgba(0xFF00_FF00);
    }
    let partial_spans: usize = coalescer.diff_and_coalesce(prims.as_slice()).len();
    assert_eq!(partial_spans, 1);
    assert!(coalescer.last_savings_ratio() > 0.90);
    let mut gpu_atlas: IncrementalGpuGlyphAtlas = IncrementalGpuGlyphAtlas::default();
    let mut cpu_atlas: GlyphAtlas = GlyphAtlas::default();
    let font: NativeSystemFont = NativeSystemFont::deterministic();
    let style: TextStyle = TextStyle::default();
    let key_a: GlyphKey = GlyphKey::from_text_style('A', 18.0, style);
    let glyph_a: RasterizedGlyph = cpu_atlas.get_or_rasterize_with(key_a, &font).clone();
    let placement_a: GpuGlyphPlacement = gpu_atlas.insert_or_get(key_a, &glyph_a);
    assert!(placement_a.get_width() > 0);
    assert!(placement_a.get_uv_rect()[2] > placement_a.get_uv_rect()[0]);
    let dirty_first: Vec<PixelDirtyRect> = gpu_atlas.take_dirty_rects();
    assert!(!dirty_first.is_empty());
    let _: GpuGlyphPlacement = gpu_atlas.insert_or_get(key_a, &glyph_a);
    let dirty_second: Vec<PixelDirtyRect> = gpu_atlas.take_dirty_rects();
    assert!(dirty_second.is_empty());
}

#[test]
fn shader_precompile_report_is_honest_on_non_compiled_backends() {
    let headless: ShaderPrecompileReport = precompile_shaders(GraphicsBackend::Headless);
    assert_eq!(headless.get_hardware_compiled_programs(), 0);
    assert!(!headless.get_hardware_gpu());
    for entry in headless.get_entries().iter() {
        assert_eq!(entry.get_state(), ShaderCompileState::ValidatedFallback);
    }
    #[cfg(target_os = "macos")]
    {
        let vulkan_on_mac: ShaderPrecompileReport = precompile_shaders(GraphicsBackend::Vulkan);
        assert_eq!(vulkan_on_mac.get_hardware_compiled_programs(), 0);
        for entry in vulkan_on_mac.get_entries().iter() {
            assert_eq!(entry.get_state(), ShaderCompileState::ValidatedFallback);
        }
    }
}

#[test]
fn hardware_renderer_zero_quad_duplication_and_per_glyph_atlas_and_hidpi_precision() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 240.0), 2.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(8.0, 8.0, 120.0, 48.0),
        color: Color::rgb(37, 99, 235),
        radius: CornerRadius::all(12.0),
        border: Border::new(1.0, Color::rgb(15, 23, 42)),
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 16.0, 200.0, 32.0),
        text: "HiDPI".to_string(),
        style: TextStyle::default(),
    });
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Headless,
        640,
        480,
        RenderConfig::hardware_direct(),
        false,
    );
    let (batches, _): (usize, usize) = hw
        .render_with_physical_size(&dl, DamageRegion::full(), Some((640, 480)))
        .expect("hw render");
    assert!(batches >= 1);
    let mut glyph_prims: usize = 0;
    for batch in hw.active_batches_slice().iter() {
        assert!(batch.get_instances().is_empty());
        assert!(!batch.get_primitives().is_empty());
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() == PrimKind::GlyphAlpha8 {
                let uv: [u16; 4] = prim.get_uv_rect();
                assert!(uv[2] > uv[0]);
                assert!(uv[3] > uv[1]);
                glyph_prims += 1;
            }
        }
    }
    assert!(glyph_prims >= 5);
    let encoded_192: u16 = GpuPrimitiveInstance::encode_clip_radius_6bit(192.0);
    let decoded_192: f32 = GpuPrimitiveInstance::decode_clip_radius_6bit(encoded_192);
    assert!((decoded_192 - 192.0).abs() <= 1.0);
    let tri_quad: GpuQuadInstance = GpuQuadInstance {
        rect: [0.0, 0.0, 5120.0, 2880.0],
        clip: [0.0, 0.0, 5120.0, 2880.0],
        color: [1.0, 0.0, 0.0, 1.0],
        secondary_color: [1733.25, 912.5, 0.0, 0.0],
        radii: [4100.0, 2500.0, 320.0, 2400.0],
        stroke_or_blur: 0.0,
        angle_rad: 0.0,
        kind: GpuPrimitiveKind::Triangle as u32,
        reserved: 3,
    };
    let tri_prim: GpuPrimitiveInstance = GpuPrimitiveInstance::from_quad_instance(&tri_quad, 0, 0);
    let rb: [u16; 4] = tri_prim.get_radii_border();
    let decoded_p0_x: f32 = (rb[0] as f32 / 65535.0) * 5120.0;
    let decoded_p0_y: f32 = (rb[1] as f32 / 65535.0) * 2880.0;
    assert!((decoded_p0_x - 1733.25).abs() < 0.5);
    assert!((decoded_p0_y - 912.5).abs() < 0.5);
}

#[test]
fn hybrid_renderer_uses_real_native_gpu_driver_and_full_command_coverage() {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 240.0), 1.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    dl.push(DrawCommand::PushRoundedClip {
        rect: Rect::new(4.0, 4.0, 312.0, 232.0),
        radius: CornerRadius::all(12.0),
    });
    dl.push(DrawCommand::Line {
        from: Point::new(10.0, 10.0),
        to: Point::new(120.0, 40.0),
        color: Color::rgb(15, 23, 42),
        width: 2.0,
    });
    dl.push(DrawCommand::Triangle {
        p0: Point::new(20.0, 60.0),
        p1: Point::new(80.0, 60.0),
        p2: Point::new(50.0, 110.0),
        color: Color::rgb(37, 99, 235),
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 120.0, 180.0, 24.0),
        text: "Hybrid".to_string(),
        style: TextStyle::default(),
    });
    dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(160.0, 20.0, 80.0, 60.0),
        radius: CornerRadius::all(8.0),
        blur_radius: 6.0,
    });
    dl.push(DrawCommand::PopClip);
    let mut hybrid: HybridRenderer =
        HybridRenderer::with_backend(GraphicsBackend::Headless, 320, 240, RenderConfig::hybrid());
    let (submitted, _): (usize, usize) = hybrid
        .render_with_physical_size(&dl, DamageRegion::full(), Some((320, 240)))
        .expect("hybrid render");
    assert!(submitted >= 1);
    assert!(hybrid.get_driver().get_submitted_frames() >= 1);
    assert!(hybrid.get_last_cpu_tile_count() >= 1);
    assert!(!hybrid.get_last_batches().is_empty());
    let mut total_prims: usize = 0;
    for batch in hybrid.get_last_batches().iter() {
        assert!(batch.get_instances().is_empty());
        total_prims += batch.get_primitives().len();
    }
    assert!(total_prims >= 8);
}

#[test]
fn app_runner_direct_gpu_presentation_and_device_lost_recovery() {
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg.set_width(320);
    win_cfg.set_height(240);
    win_cfg.set_render(RenderConfig::hardware_direct());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg.clone());
    let direct_counters: Arc<DirectGpuSpyCounters> = DirectGpuSpyCounters::new_shared();
    let spy: DirectGpuSpyBackend = DirectGpuSpyBackend::new(direct_counters.clone(), false);
    let mut app: App = App::with_platform(app_cfg.clone(), Box::new(spy)).expect("direct app");
    let stats: FrameStats = app.step_frame().expect("direct step");
    assert!(stats.get_gpu_direct_draw());
    assert_eq!(direct_counters.gpu_presents.load(Ordering::Relaxed), 1);
    assert_eq!(direct_counters.fb_presents.load(Ordering::Relaxed), 0);
    let fault_counters: Arc<DirectGpuSpyCounters> = DirectGpuSpyCounters::new_shared();
    let fault_spy: DirectGpuSpyBackend = DirectGpuSpyBackend::new(fault_counters.clone(), true);
    let mut fault_app: App = App::with_platform(app_cfg, Box::new(fault_spy)).expect("fault app");
    let _: FrameStats = fault_app.step_frame().expect("fault recovery step");
    assert_eq!(fault_counters.gpu_presents.load(Ordering::Relaxed), 1);
    assert_eq!(fault_counters.fb_presents.load(Ordering::Relaxed), 1);
    assert!(fault_app.get_renderer().get_cpu_fallback_frames() >= 1);
}

#[test]
fn runner_idle_has_pending_work_and_passive_hover_zero_dirty_paint() {
    let _guard: MutexGuard<'static, ()> = super::super::idle_settle::r#fn::lock_idle_settle_tests();
    reset_reactive_runtime();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg.set_width(400);
    win_cfg.set_height(300);
    win_cfg.set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless app");
    let (passive_id, hover_id): (NodeId, NodeId) = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let mut passive_style: Style = Style::default();
            passive_style
                .get_mut_layout()
                .set_width(Length::Number(150.0));
            passive_style
                .get_mut_layout()
                .set_height(Length::Number(80.0));
            passive_style
                .get_mut_layout()
                .set_overflow(Overflow::Scroll);
            passive_style
                .get_mut_paint()
                .set_background(Some(Color::rgb(30, 41, 59)));
            let passive_node: NodeId = tree.create_view(passive_style);
            tree.append_child(root, passive_node);
            let mut hover_style: Style = Style::default();
            hover_style
                .get_mut_layout()
                .set_width(Length::Number(150.0));
            hover_style
                .get_mut_layout()
                .set_height(Length::Number(80.0));
            hover_style
                .get_mut_paint()
                .set_background(Some(Color::rgb(51, 65, 85)));
            let hover_node: NodeId = tree.create_view(hover_style);
            let mut hover_paint: PaintStyle = PaintStyle::default();
            hover_paint.set_background(Some(Color::rgb(59, 130, 246)));
            if let Some(node) = tree.get_node_mut(hover_node) {
                node.set_hover_style(Some(hover_paint));
            }
            tree.append_child(root, hover_node);
            (passive_node, hover_node)
        },
        (NodeId::default(), NodeId::default()),
    );
    let _: FrameStats = app.step_frame().expect("initial render");
    let _: bool = take_frame_needed();
    assert!(!app.has_dirty_scene());
    assert!(!app.has_active_animations());
    assert!(!app.has_active_scroll_motion());
    if !is_frame_needed() {
        assert!(!app.has_pending_work());
    }
    let passive_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(passive_id)
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let hover_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(hover_id)
                .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let win_id: WindowId = app.get_window_state().get_id();
    let passive_move: WindowEvent = WindowEvent::PointerMove(
        win_id,
        PointerEvent::mouse(passive_bounds.get_x() + 10.0, passive_bounds.get_y() + 10.0),
    );
    app.dispatch_window_event(passive_move);
    let passive_dirty: bool = app.get_scene().with_read(
        |tree: &SceneTree| !tree.get_dirty_paint_nodes().is_empty(),
        true,
    );
    assert!(!passive_dirty);
    let hover_move: WindowEvent = WindowEvent::PointerMove(
        win_id,
        PointerEvent::mouse(hover_bounds.get_x() + 10.0, hover_bounds.get_y() + 10.0),
    );
    app.dispatch_window_event(hover_move);
    let hover_dirty: bool = app.get_scene().with_read(
        |tree: &SceneTree| !tree.get_dirty_paint_nodes().is_empty(),
        false,
    );
    assert!(hover_dirty);
    assert!(app.has_pending_work());
    reset_reactive_runtime();
}

#[test]
fn clipped_scroll_fast_path_ignores_non_intersecting_and_hidden_portals() {
    reset_reactive_runtime();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg.set_width(400);
    win_cfg.set_height(400);
    win_cfg.set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("scroll app");
    app.set_telemetry_enabled(true);
    let scroll_id: NodeId = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let mut root_style: Style = Style::default().column();
            root_style.get_mut_layout().set_width(Length::Number(400.0));
            root_style
                .get_mut_layout()
                .set_height(Length::Number(400.0));
            tree.set_style(root, root_style);
            let mut portal_style: Style = Style::default();
            portal_style.get_mut_layout().set_position(Position::Fixed);
            portal_style.get_mut_layout().set_top(Some(0.0));
            portal_style.get_mut_layout().set_left(Some(0.0));
            portal_style
                .get_mut_layout()
                .set_width(Length::Number(400.0));
            portal_style
                .get_mut_layout()
                .set_height(Length::Number(40.0));
            portal_style
                .get_mut_paint()
                .set_background(Some(Color::rgb(15, 23, 42)));
            let top_portal: NodeId = tree.create_portal(portal_style);
            tree.append_child(root, top_portal);
            let mut hidden_portal_style: Style = Style::default();
            hidden_portal_style
                .get_mut_layout()
                .set_position(Position::Fixed);
            hidden_portal_style
                .get_mut_layout()
                .set_width(Length::Number(400.0));
            hidden_portal_style
                .get_mut_layout()
                .set_height(Length::Number(400.0));
            hidden_portal_style.get_mut_paint().set_opacity(0.0);
            let hidden_portal: NodeId = tree.create_portal(hidden_portal_style);
            tree.append_child(root, hidden_portal);
            let mut scroll_style: Style = Style::default().column();
            scroll_style
                .get_mut_layout()
                .set_position(Position::Absolute);
            scroll_style.get_mut_layout().set_top(Some(50.0));
            scroll_style.get_mut_layout().set_left(Some(0.0));
            scroll_style
                .get_mut_layout()
                .set_width(Length::Number(400.0));
            scroll_style
                .get_mut_layout()
                .set_height(Length::Number(300.0));
            scroll_style.get_mut_layout().set_overflow(Overflow::Scroll);
            let scroll_node: NodeId = tree.create_view(scroll_style);
            tree.append_child(root, scroll_node);
            let mut item_style: Style = Style::default();
            item_style.get_mut_layout().set_width(Length::Number(380.0));
            item_style.get_mut_layout().set_height(Length::Number(48.0));
            item_style
                .get_mut_paint()
                .set_background(Some(Color::rgb(37, 99, 235)));
            for _ in 0..20usize {
                let item: NodeId = tree.create_view(item_style);
                tree.append_child(scroll_node, item);
            }
            scroll_node
        },
        NodeId::default(),
    );
    let _: FrameStats = app.step_frame().expect("first frame");
    let _: bool = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 24.0));
            true
        },
        false,
    );
    let _: FrameStats = app.step_frame().expect("scroll frame");
    let tel: FrameTelemetry = app.get_last_frame_telemetry();
    assert_eq!(tel.get_full_redraw_reason(), FullRedrawReason::None);
    assert!(tel.get_dirty_area_ratio() < 0.99);
    reset_reactive_runtime();
}

#[test]
fn set_direct_gpu_present_post_init_enables_per_glyph_atlas_and_emits_glyphs() {
    reset_reactive_runtime();
    let mut render_cfg: RenderConfig = RenderConfig::default();
    render_cfg.set_mode(RenderMode::Hardware);
    render_cfg.set_direct_gpu_present(false);
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg.set_width(400);
    win_cfg.set_height(240);
    win_cfg.set_render(render_cfg);
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("hardware app");
    {
        let hw: &HardwareRenderer = app.get_renderer().hardware().expect("hardware renderer");
        assert!(!hw.get_per_glyph_atlas());
        assert!(hw.get_enable_readback());
    }
    let _: () = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let mut root_style: Style = Style::default().column();
            root_style.get_mut_layout().set_width(Length::Number(400.0));
            root_style
                .get_mut_layout()
                .set_height(Length::Number(240.0));
            tree.set_style(root, root_style);
            let mut text_style: Style = Style::default();
            text_style.get_mut_text().set_font_size(16.0);
            text_style.get_mut_text().set_color(Color::rgb(15, 23, 42));
            let label: NodeId = tree.create_text("euv 0.52 direct".to_string(), text_style);
            tree.append_child(root, label);
        },
        (),
    );
    app.get_mut_renderer().set_direct_gpu_present(true);
    {
        let hw: &HardwareRenderer = app.get_renderer().hardware().expect("hardware renderer");
        assert!(hw.get_per_glyph_atlas());
        assert!(!hw.get_enable_readback());
    }
    let _: FrameStats = app.step_frame().expect("direct gpu frame");
    let hw: &HardwareRenderer = app.get_renderer().hardware().expect("hardware renderer");
    assert!(hw.get_gpu_glyph_atlas().get_placements().len() >= 10);
    let mut glyph_prims: usize = 0;
    for batch in hw.active_batches_slice().iter() {
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() == PrimKind::GlyphAlpha8 {
                let uv: [u16; 4] = prim.get_uv_rect();
                assert!(uv[2] > uv[0]);
                assert!(uv[3] > uv[1]);
                glyph_prims += 1;
            }
        }
    }
    assert!(glyph_prims >= 10);
    app.get_mut_renderer().set_direct_gpu_present(false);
    let hw_after: &HardwareRenderer = app.get_renderer().hardware().expect("hardware renderer");
    assert!(!hw_after.get_per_glyph_atlas());
    assert!(hw_after.get_enable_readback());
    reset_reactive_runtime();
}

#[test]
fn hardware_renderer_per_glyph_atlas_emits_ellipsis_for_overflowing_single_line_text() {
    let mut style: TextStyle = TextStyle::default();
    style.set_font_size(14.0);
    style.set_overflow(TextOverflow::Ellipsis);
    let long_label: &str = "Cross-Platform Target Matrix (No-Ellipsis Fullscreen Stress Test)";
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 120.0), 2.0);
    dl.push(DrawCommand::Clear(COLOR_WHITE));
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(8.0, 8.0, 96.0, 24.0),
        text: long_label.to_string(),
        style,
    });
    let mut hw: HardwareRenderer = HardwareRenderer::with_backend(
        GraphicsBackend::Headless,
        640,
        240,
        RenderConfig::hardware_direct(),
        false,
    );
    let (batches, _): (usize, usize) = hw
        .render_with_physical_size(&dl, DamageRegion::full(), Some((640, 240)))
        .expect("hw render ellipsis");
    assert!(batches >= 1);
    let mut glyph_count: usize = 0;
    let mut max_glyph_right: f32 = 0.0;
    for batch in hw.active_batches_slice().iter() {
        for prim in batch.get_primitives().iter() {
            if prim.prim_kind() == PrimKind::GlyphAlpha8 {
                let r: [f32; 4] = prim.get_rect();
                max_glyph_right = max_glyph_right.max(r[0] + r[2]);
                glyph_count += 1;
            }
        }
    }
    let dot_glyph_present: bool = hw
        .get_gpu_glyph_atlas()
        .get_placements()
        .keys()
        .any(|key: &GlyphKey| key.get_codepoint() == '.');
    assert!(dot_glyph_present);
    assert!(glyph_count >= 4);
    assert!(glyph_count < 30);
    assert!(max_glyph_right <= (8.0 + 96.0) * 2.0 + 8.0);
}
