use super::*;

/// Initializes a headless `App` from `config_spec` and invokes `body`, returning `fallback` on platform error.
///
/// # Arguments
///
/// - `AppConfig` - Application configuration whose headless flag will be enabled.
/// - `R` - Fallback result returned if initialization fails.
/// - `F` - Benchmark closure receiving the initialized headless `App`.
///
/// # Returns
///
/// - `R` - Value returned by `body`, or `fallback` when initialization fails.
#[must_use]
pub(crate) fn run_headless_bench_app<R, F>(mut config_spec: AppConfig, fallback: R, body: F) -> R
where
    F: FnOnce(App) -> R,
{
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).map_or(fallback, body)
}

/// Benchmarks fine-grained `Signal` updates propagating through a diamond `Memo` graph.
///
/// # Arguments
///
/// - `usize` - Number of signal updates to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured latency and throughput telemetry.
#[must_use]
pub(crate) fn bench_reactive_signals_and_memos(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let source: Signal<i64> = Signal::new(0);
    let left: Memo<i64> = Memo::new(move || source.get() + 1);
    let right: Memo<i64> = Memo::new(move || source.get() * 2);
    let sum: Memo<i64> = Memo::new(move || left.get() + right.get());
    let start: Instant = Instant::now();
    let mut checksum: i64 = 0;
    for item_index in 1..=(count as i64) {
        let _: bool = source.set(item_index);
        checksum = checksum.wrapping_add(sum.get());
    }
    build_metric(
        BENCH_REACTIVE_NAME,
        count,
        start.elapsed(),
        format!("checksum={checksum}"),
    )
}

/// Benchmarks O(1) `Selector<usize>` active-index switching across 1,000 tracked rows.
///
/// # Arguments
///
/// - `usize` - Number of active-row switches to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured latency and throughput telemetry.
#[must_use]
pub(crate) fn bench_selector_o1(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let selected: Signal<usize> = Signal::new(0);
    let selector: Selector<usize> = Selector::new(move || selected.get());
    let start: Instant = Instant::now();
    let mut hits: usize = 0;
    for item_index in 0..count {
        let key: usize = item_index % 1_000;
        let _: bool = selected.set(key);
        if selector.is_selected(key) {
            hits += 1;
        }
    }
    build_metric(
        BENCH_SELECTOR_NAME,
        count,
        start.elapsed(),
        format!("hits={hits}"),
    )
}

/// Benchmarks retained layout engine clean-subtree caching across a 120-node UI tree.
///
/// # Arguments
///
/// - `usize` - Number of layout passes to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured latency and cache-hit telemetry.
#[must_use]
pub(crate) fn bench_layout_cache(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let container: NodeId = Context::with(ctx, || {
        let column_thirteenth_style: Style = style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(600.0))
            Space::Gap(Length::Number(SPACE_XS))
        };
        let row_eighth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(24.0))
        };
        view! {
            column {
                style: column_thirteenth_style
                for idx in 0..120usize {
                    row {
                        style: row_eighth_style
                        text {
                            { format!("{BENCH_ROW_LABEL} {idx}") }
                        }
                    }
                }
            }
        }
    });
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![container]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(800.0, 600.0);
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, viewport),
        LayoutStats::default(),
    );
    let start: Instant = Instant::now();
    let mut cache_hits: usize = 0;
    for _ in 0..count {
        let stats: LayoutStats = scene.with_write(
            |tree: &mut SceneTree| engine.compute(tree, viewport),
            LayoutStats::default(),
        );
        cache_hits += stats.get_subtrees_skipped();
    }
    build_metric(
        BENCH_LAYOUT_CACHE_NAME,
        count,
        start.elapsed(),
        format!("cache_hits={cache_hits}"),
    )
}

/// Benchmarks full 800x600 software SDF tile rasterization frames.
///
/// # Arguments
///
/// - `usize` - Number of rendered frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, FPS throughput, and pixel hash.
#[must_use]
pub(crate) fn bench_software_rasterizer(iterations: usize) -> BenchMetric {
    bench_render_pipeline(BENCH_SW_RASTER_NAME, RenderConfig::software(), iterations)
}

/// Benchmarks hardware GPU instanced draw-batch compilation frames.
///
/// # Arguments
///
/// - `usize` - Number of GPU frame submissions to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, FPS throughput, and batch count.
#[must_use]
pub(crate) fn bench_hardware_gpu_batching(iterations: usize) -> BenchMetric {
    bench_render_pipeline(BENCH_HW_BATCH_NAME, RenderConfig::hardware(), iterations)
}

/// Benchmarks Unicode + CJK glyph rasterization and GPU RGBA8 atlas shelf-packing.
///
/// # Arguments
///
/// - `usize` - Number of glyph-pack iterations to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured latency and packed glyph count.
#[must_use]
pub(crate) fn bench_unicode_glyph_atlas(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let sample_chars: [char; 8] = ['A', 'g', '9', '跨', '端', '原', '生', '框'];
    let provider: NativeSystemFont = NativeSystemFont::deterministic();
    let start: Instant = Instant::now();
    let mut packed_regions: usize = 0;
    for _ in 0..count {
        let mut atlas: GlyphAtlas = GlyphAtlas::default();
        for ch in sample_chars.iter() {
            let key: GlyphKey = GlyphKey::new(*ch, 160, false);
            let _: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &provider);
        }
        let packed: PackedGlyphAtlas = atlas.pack_rgba_atlas();
        packed_regions = packed.get_regions().len();
    }
    build_metric(
        BENCH_GLYPH_ATLAS_NAME,
        count,
        start.elapsed(),
        format!("packed_glyphs={packed_regions}"),
    )
}

/// Benchmarks full forced-redraw 800x600 software SDF tile rasterization frames.
///
/// # Arguments
///
/// - `usize` - Number of full raster frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured full-frame raster latency and FPS throughput.
#[must_use]
pub(crate) fn bench_software_full_redraw(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(BENCH_SW_FULL_NAME, count, Duration::ZERO, String::new()),
        move |mut app: App| {
            let _: NodeId = app.mount(|| {
                let column_twelfth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_LG))
                    Space::Gap(Length::Number(SPACE_MD))
                };
                view! {
                    column {
                        style: column_twelfth_style
                        EuvHeader {
                            title: BENCH_TITLE.to_string()
                            subtitle: BENCH_SUBTITLE.to_string()
                            tokens: tokens
                        }
                        EuvCard {
                            title: BENCH_TITLE.to_string()
                            tokens: tokens
                            subtitle: BENCH_SUBTITLE
                            EuvBadge {
                                label: BENCH_BADGE.to_string()
                                tone: EuvTone::Primary
                                tokens: tokens
                            }
                            EuvProgress {
                                value: 0.72
                                tokens: tokens
                            }
                        }
                    }
                }
            });
            let wid: WindowId = app.get_window_state().get_id();
            for _ in 0..BENCH_RENDER_WARMUP_FRAMES {
                app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
                let _: Result<FrameStats, PlatformError> = app.step_frame();
            }
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut last_hash: u64 = 0;
            let mut last_batches: usize = 0;
            for _ in 0..count {
                app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
                let stats: FrameStats = app.step_frame().unwrap_or_default();
                last_hash = stats.get_frame_hash();
                last_batches = stats.get_draw_batches();
            }
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            assert!(
                last_batches > 0,
                "render_software_full_redraw must execute non-zero draw batches"
            );
            let denom: f64 = count as f64;
            build_metric(
                BENCH_SW_FULL_NAME,
                count,
                elapsed,
                format!(
                    "batches={last_batches} allocs={:.1}/f bytes={:.0}B/f hash={last_hash:#018x}",
                    (alloc_snap.get_alloc_count() as f64) / denom,
                    (alloc_snap.get_bytes_allocated() as f64) / denom,
                ),
            )
            .with_allocations(alloc_snap)
        },
    )
}

/// Benchmarks 256 dynamic 2D rigid bodies stepping through spatial-hash broad-phase and narrow-phase collision resolution.
///
/// # Arguments
///
/// - `usize` - Number of fixed 60Hz physics ticks to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured physics tick latency and collision throughput.
#[must_use]
pub(crate) fn bench_game_ecs_physics(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let mut world: GameWorld = GameWorld::with_capacity(256);
    for idx in 0..256usize {
        let col: f32 = (idx % 16) as f32;
        let row: f32 = (idx / 16) as f32;
        let eid: EntityId = world.spawn(
            EntityTag::Enemy,
            Point::new(40.0 + col * 52.0, 40.0 + row * 40.0),
        );
        if let Some(ent) = world.get_entity_mut(eid) {
            ent.set_velocity(Velocity2D::new(
                if idx % 2 == 0 { 110.0 } else { -95.0 },
                if idx % 3 == 0 { 85.0 } else { -75.0 },
                0.0,
            ));
            ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.9, 0.02)));
            ent.set_collider(Some(Collider2D::circle(
                10.0,
                COLLISION_LAYER_ENEMY,
                COLLISION_LAYER_ALL,
                false,
            )));
        }
    }
    let mut phys_cfg: PhysicsConfig = PhysicsConfig::default();
    phys_cfg.set_arena_bounds(Some(Rect::new(0.0, 0.0, 960.0, 720.0)));
    let mut physics: PhysicsWorld2D = PhysicsWorld2D::with_config(phys_cfg);
    for _ in 0..2usize {
        let _: &[CollisionEvent] = physics.step_in_place(&mut world, 1.0 / 60.0);
    }
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let start: Instant = Instant::now();
    let mut total_collisions: usize = 0;
    for _ in 0..count {
        let evs: &[CollisionEvent] = physics.step_in_place(&mut world, 1.0 / 60.0);
        total_collisions += evs.len();
    }
    let elapsed: Duration = start.elapsed();
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let denom: f64 = count as f64;
    build_metric(
        BENCH_GAME_PHYSICS_NAME,
        count,
        elapsed,
        format!(
            "entities=256 collisions={total_collisions} allocs={:.1}/f bytes={:.0}B/f",
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
}

/// Benchmarks updating 1,024 continuously replenished zero-allocation pooled particles per frame.
///
/// # Arguments
///
/// - `usize` - Number of particle update steps to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured particle update latency, sustained active count, and allocation telemetry.
#[must_use]
pub(crate) fn bench_game_particles(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let origin: Point = Point::new(400.0, 300.0);
    let mut system: ParticleSystem = ParticleSystem::with_capacity(BENCH_PARTICLE_TARGET_ACTIVE);
    let mut config_spec: ParticleEmitterConfig = ParticleEmitterConfig::default();
    config_spec.set_min_life(2.0).set_max_life(4.0);
    system.emit_burst(origin, BENCH_PARTICLE_TARGET_ACTIVE, config_spec);
    for _ in 0..2usize {
        let warm_live: usize = system.update(1.0 / 60.0);
        if warm_live < BENCH_PARTICLE_TARGET_ACTIVE {
            system.emit_burst(
                origin,
                BENCH_PARTICLE_TARGET_ACTIVE - warm_live,
                config_spec,
            );
        }
    }
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let start: Instant = Instant::now();
    let mut live: usize = system.get_active_count();
    let mut min_active: usize = live;
    for _ in 0..count {
        live = system.update(1.0 / 60.0);
        if live < BENCH_PARTICLE_TARGET_ACTIVE {
            system.emit_burst(origin, BENCH_PARTICLE_TARGET_ACTIVE - live, config_spec);
            live = system.get_active_count();
        }
        min_active = min_active.min(live);
    }
    let elapsed: Duration = start.elapsed();
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    assert_eq!(
        live, BENCH_PARTICLE_TARGET_ACTIVE,
        "particle benchmark must sustain full active pool without decay"
    );
    let denom: f64 = count as f64;
    build_metric(
        BENCH_GAME_PARTICLES_NAME,
        count,
        elapsed,
        format!(
            "active_particles={live} min_active={min_active} allocs={:.1}/f bytes={:.0}B/f",
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
}

/// Applies deterministic throttle and alternating steering inputs so 3D benchmarks animate vehicle and camera motion.
///
/// # Arguments
///
/// - `&mut InputState` - Mutable game input state updated per frame.
/// - `usize` - Current simulation frame index.
fn drive_game3d_camera_input(input: &mut InputState, step: usize) {
    let wid: WindowId = WindowId::new(1);
    if step == 0 {
        input.ingest(&WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
        ));
    }
    let phase: usize = (step / 15) % 4;
    match phase {
        0 => {
            input.ingest(&WindowEvent::KeyUp(
                wid,
                KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
            ));
            input.ingest(&WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
            ));
        }
        2 => {
            input.ingest(&WindowEvent::KeyUp(
                wid,
                KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
            ));
            input.ingest(&WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
            ));
        }
        _ => {
            input.ingest(&WindowEvent::KeyUp(
                wid,
                KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
            ));
            input.ingest(&WindowEvent::KeyUp(
                wid,
                KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
            ));
        }
    }
}

/// Benchmarks the AAA 3D open-world PBR + BVH ray-traced shadows and reflections pipeline with warmup and live camera animation.
///
/// # Arguments
///
/// - `usize` - Number of warmed animated 3D ray-traced frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured 3D frame latency, triangle throughput, BVH ray count, and allocation telemetry.
#[must_use]
pub(crate) fn bench_game3d_pbr_bvh_raytrace(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let warmup: usize = if count >= 10 {
        BENCH_GAME3D_WARMUP_ITERS
    } else {
        1
    };
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let config_spec: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    for warm_step in 0..warmup {
        drive_game3d_camera_input(&mut input, warm_step);
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        let _: ImageBuffer = renderer.render_world(&mut world, 480, 270, &config_spec);
    }
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let start: Instant = Instant::now();
    let mut last_rays: usize = 0;
    let mut last_tris: usize = 0;
    for step in 0..count {
        drive_game3d_camera_input(&mut input, warmup + step);
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        let _: ImageBuffer = renderer.render_world(&mut world, 480, 270, &config_spec);
        let node_style: RenderStats3D = renderer.get_last_stats();
        last_rays = node_style.get_rays_traced();
        last_tris = node_style.get_triangles_drawn();
    }
    let elapsed: Duration = start.elapsed();
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let denom: f64 = count as f64;
    build_metric(
        BENCH_GAME_3D_RT_NAME,
        count,
        elapsed,
        format!(
            "warmup={warmup} tris={last_tris} rays={last_rays} allocs={:.1}/f bytes={:.0}B/f",
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
}

/// Benchmarks maxed-out `Cinematic` + `FullPathTracedGi` + `125%` scale animated 3D ray tracing after warmup.
///
/// # Arguments
///
/// - `usize` - Number of warmed animated max-settings 3D frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, FPS throughput, resolution, ray count, and allocation telemetry.
#[must_use]
pub(crate) fn bench_game3d_cinematic_max_rt(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let warmup: usize = if count >= 10 {
        BENCH_GAME3D_WARMUP_ITERS
    } else {
        1
    };
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    config_spec
        .set_ray_tracing(RayTracingMode::FullPathTracedGi)
        .set_resolution_scale(1.25);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(3);
    pool.preallocate(1200, 600);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    let mut fence_id: u64 = 0;
    for warm_step in 0..warmup {
        fence_id += 1;
        drive_game3d_camera_input(&mut input, warm_step);
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        if let Some(lease) =
            renderer.render_world_into_pool(&mut world, 960, 480, &config_spec, &pool, fence_id)
        {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
    }
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let start: Instant = Instant::now();
    let mut last_rays: usize = 0;
    let mut last_w: u32 = 0;
    let mut last_h: u32 = 0;
    for step in 0..count {
        fence_id += 1;
        drive_game3d_camera_input(&mut input, warmup + step);
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        if let Some(lease) =
            renderer.render_world_into_pool(&mut world, 960, 480, &config_spec, &pool, fence_id)
        {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
        let node_style: RenderStats3D = renderer.get_last_stats();
        last_rays = node_style.get_rays_traced();
        last_w = node_style.get_render_width();
        last_h = node_style.get_render_height();
    }
    let elapsed: Duration = start.elapsed();
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let denom: f64 = count as f64;
    build_metric(
        BENCH_GAME_3D_MAX_RT_NAME,
        count,
        elapsed,
        format!(
            "warmup={warmup} res={last_w}x{last_h} rays={last_rays} allocs={:.1}/f bytes={:.0}B/f",
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
}

/// Benchmarks the UE5-aligned dense open-world metropolis (`300+` buildings, clustered neon lights, Hi-Z occlusion culling, Lumen motion-vector probe reprojection, and sub-native TSR upscaling to `960x540`).
///
/// # Arguments
///
/// - `usize` - Number of warmed animated dense-city frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, Hi-Z occlusion culling, probe reprojection hits, and zero-alloc telemetry.
#[must_use]
pub(crate) fn bench_game3d_ue5_dense_city_hiz_tsr(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let warmup: usize = if count >= 10 {
        BENCH_GAME3D_WARMUP_ITERS
    } else {
        1
    };
    let mut world: World3D = World3D::create_dense_open_world_city(3);
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::High);
    config_spec
        .set_resolution_scale(0.67)
        .set_upscaler(UpscalerMode::Tsr)
        .set_ray_tracing(RayTracingMode::ShadowsAndReflections);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(3);
    pool.preallocate(960, 540);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    let mut fence_id: u64 = 0;
    for warm_step in 0..warmup {
        fence_id += 1;
        drive_game3d_camera_input(&mut input, warm_step);
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        if let Some(lease) = renderer.render_world_tsr_into_pool(
            &mut world,
            (960, 540),
            &config_spec,
            (&pool, fence_id),
        ) {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
    }
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let start: Instant = Instant::now();
    let mut total_hiz: usize = 0;
    let mut total_reproj: usize = 0;
    let mut total_rays: usize = 0;
    let mut last_lights: usize = 0;
    let mut last_tris: usize = 0;
    for step in 0..count {
        fence_id += 1;
        drive_game3d_camera_input(&mut input, warmup + step);
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        if let Some(lease) = renderer.render_world_tsr_into_pool(
            &mut world,
            (960, 540),
            &config_spec,
            (&pool, fence_id),
        ) {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
        let stats: RenderStats3D = renderer.get_last_stats();
        total_hiz += stats.get_hiz_culled_objects();
        total_reproj += stats.get_probe_reproj_hits();
        total_rays += stats.get_rays_traced();
        last_lights = stats.get_active_local_lights();
        last_tris = stats.get_triangles_drawn();
    }
    let elapsed: Duration = start.elapsed();
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let denom: f64 = count as f64;
    build_metric(
        BENCH_GAME_3D_UE5_DENSE_TSR_NAME,
        count,
        elapsed,
        format!(
            "objs={} hiz_culled={} tris={last_tris} rays={} reproj={} lights={last_lights} out=960x540_TSR allocs={:.1}/f bytes={:.0}B/f",
            world.get_objects().len(),
            total_hiz / count,
            total_rays / count,
            total_reproj / count,
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
}

/// Stress-benchmarks continuous scrolling of a 100,000-row `EuvVirtualList` through full layout and software rasterization.
///
/// # Arguments
///
/// - `usize` - Number of scrolled frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, throughput, and final virtual scroll offset.
#[must_use]
pub(crate) fn bench_stress_long_list_100k(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_STRESS_LONG_LIST_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let scroll_y: Signal<f32> = Signal::new(0.0);
            let _: NodeId = app.mount(|| {
                let vlist: EuvVirtualList =
                    EuvVirtualList::new(100_000, 36.0, scroll_y, tokens).viewport_height(680.0);
                vlist.mount_with(move |idx: usize| {
                let row_seventh_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(36.0))
                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
                    Flex::AlignItems(AlignItems::Center)
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                };
                let text_eleventh_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_foreground())
                };
                view! {
                    row {
                        style: row_seventh_style
                        text {
                            style: text_eleventh_style
                            { format!("{BENCH_ROW_LABEL} #{idx}") }
                        }
                    }
                }
            })
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut last_shaded: usize = 0;
            for step in 1..=count {
                let next_y: f32 = ((step as f32) * 144.0) % 3_500_000.0;
                let _: bool = scroll_y.set_if_changed(next_y);
                last_shaded = app
                    .step_frame()
                    .map_or(last_shaded, |stats: FrameStats| stats.get_pixels_shaded());
            }
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            let denom: f64 = count as f64;
            build_metric(
            BENCH_STRESS_LONG_LIST_NAME,
            count,
            elapsed,
            format!(
                "rows=100000 scroll_y={:.0}px shaded={last_shaded} allocs={:.1}/f bytes={:.0}B/f",
                scroll_y.get_untracked(),
                (alloc_snap.get_alloc_count() as f64) / denom,
                (alloc_snap.get_bytes_allocated() as f64) / denom,
            ),
        )
        .with_allocations(alloc_snap)
        },
    )
}

/// Stress-benchmarks a deeply nested 2,000-node Flex/Grid layout tree under repeated full and dirty-subtree layout passes.
///
/// # Arguments
///
/// - `usize` - Number of layout passes to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured per-pass layout latency and node count.
#[must_use]
pub(crate) fn bench_stress_complex_layout_2000(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let (leaf_nodes, page): (Vec<NodeId>, NodeId) = Context::with(ctx, || {
        let mut leaves: Vec<NodeId> = Vec::with_capacity(50);
        let mut sections: Vec<NodeId> = Vec::with_capacity(50);
        for section_idx in 0..50usize {
            let mut first_title: NodeId = NodeId::default();
            let grid_fifth_style: Style = style! {
                Layout::GridColumns(GridTracks::Count(4))
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            let column_eleventh_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_SM))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let row_sixth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
            };
            let text_ninth_style: Style = style! {
                Text::Size(Length::Number(13.0))
            };
            let text_tenth_style: Style = style! {
                Text::Size(Length::Number(11.0))
            };
            let grid_node: NodeId = view! {
                grid {
                    style: grid_fifth_style
                    for card_idx in 0..8usize {
                        column {
                            style: column_eleventh_style
                            row {
                                style: row_sixth_style
                                if card_idx == 0 {
                                    text {
                                        node_ref: first_title
                                        style: text_ninth_style
                                        { format!("{BENCH_CELL_LABEL} {section_idx}-{card_idx}") }
                                    }
                                } else {
                                    text {
                                        style: text_ninth_style
                                        { format!("{BENCH_CELL_LABEL} {section_idx}-{card_idx}") }
                                    }
                                }
                                text {
                                    style: text_tenth_style
                                    { format!("{section_idx}") }
                                }
                            }
                        }
                    }
                }
            };
            leaves.push(first_title);
            sections.push(grid_node);
        }
        let column_tenth_style: Style = style! {
            Width::Size(Length::Number(1280.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let p_node: NodeId = view! {
            column {
                style: column_tenth_style
                ..sections
            }
        };
        (leaves, p_node)
    });
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![page]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(1280.0, 800.0);
    let init_stats: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| engine.compute(tree, viewport),
        LayoutStats::default(),
    );
    let start: Instant = Instant::now();
    let mut total_computed: usize = 0;
    let mut total_skipped: usize = 0;
    for step in 0..count {
        let target: NodeId = leaf_nodes[step % leaf_nodes.len()];
        scene.with_write(
            |tree: &mut SceneTree| {
                tree.set_text(target, format!("{BENCH_CELL_LABEL} #{step}"));
                let stats: LayoutStats = engine.compute(tree, viewport);
                total_computed += stats.get_nodes_computed();
                total_skipped += stats.get_subtrees_skipped();
            },
            (),
        );
    }
    build_metric(
        BENCH_STRESS_COMPLEX_LAYOUT_NAME,
        count,
        start.elapsed(),
        format!(
            "initial_nodes={} avg_computed={} avg_skipped={}",
            init_stats.get_nodes_computed(),
            total_computed / count,
            total_skipped / count
        ),
    )
}

/// Stress-benchmarks bulk batched updates across 1,000 live reactive UI components with subscribed signals and memos.
///
/// # Arguments
///
/// - `usize` - Number of full 1,000-component batch update ticks to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured batch update + reactive flush + scene patch latency.
#[must_use]
pub(crate) fn bench_stress_bulk_reactive_1000(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_STRESS_BULK_REACTIVE_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let mut signals: Vec<Signal<u32>> = Vec::with_capacity(1_000);
            for idx in 0..1_000u32 {
                signals.push(Signal::new(idx));
            }
            let signals_mount: Vec<Signal<u32>> = signals.clone();
            let _: NodeId = app.mount(move || {
                let derived_memos: Vec<Memo<u32>> = signals_mount
                    .into_iter()
                    .map(|sig: Signal<u32>| {
                        Memo::new(move || sig.get().wrapping_mul(3).wrapping_add(1))
                    })
                    .collect();
                let scroll_fifth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(2.0))
                };
                let text_eighth_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Color(palette.get_foreground())
                };
                view! {
                    scroll {
                        style: scroll_fifth_style
                        for derived in derived_memos.into_iter() {
                            text {
                                style: text_eighth_style
                                { move || format!("{BENCH_CELL_LABEL} {}", derived.get()) }
                            }
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let start: Instant = Instant::now();
            let mut last_rev: u64 = 0;
            for tick in 1..=(count as u32) {
                ReactiveRuntime::batch(|| {
                    for (idx, sig) in signals.iter().enumerate() {
                        let _: bool = sig.set_if_changed(tick.wrapping_add(idx as u32));
                    }
                });
                ReactiveRuntime::flush_effects();
                let _: Result<FrameStats, PlatformError> = app.step_frame();
                last_rev = app.get_last_rendered_revision();
            }
            build_metric(
                BENCH_STRESS_BULK_REACTIVE_NAME,
                count,
                start.elapsed(),
                format!("components=1000 final_rev={last_rev}"),
            )
        },
    )
}

/// Stress-benchmarks end-to-end dynamic `.wasm` binary verification, sandbox execution, hot-swap, and rollback cycles.
///
/// # Arguments
///
/// - `usize` - Number of v1 -> v2 -> rollback hot-swap cycles to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured latency per full dynamic WASM hot-swap cycle.
#[must_use]
pub(crate) fn bench_stress_wasm_dynamic_hotswap(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_STRESS_WASM_LOAD_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
            let registry: RegistryWasmFetcher = RegistryWasmFetcher::default();
            let wasm_v1: Vec<u8> =
                WasmSandboxConfig::build_partial_widget_wasm(BENCH_WASM_TITLE_V1, 1, 0x2563EB);
            let wasm_v2: Vec<u8> =
                WasmSandboxConfig::build_partial_widget_wasm(BENCH_WASM_TITLE_V2, 2, 0x7C3AED);
            let csum_v1: u64 = WasmSandboxConfig::compute_checksum(&wasm_v1);
            let csum_v2: u64 = WasmSandboxConfig::compute_checksum(&wasm_v2);
            registry.register(
                BENCH_WASM_URL_V1.to_string(),
                wasm_v1,
                BENCH_WASM_ETAG_V1.to_string(),
                WasmFaultKind::None,
            );
            registry.register(
                BENCH_WASM_URL_V2.to_string(),
                wasm_v2,
                BENCH_WASM_ETAG_V2.to_string(),
                WasmFaultKind::None,
            );
            let manager: WasmDynamicManager = WasmDynamicManager::new(
                hub.clone(),
                Rc::new(registry),
                WasmSandboxConfig::default(),
            );
            let hub_slot: DynamicUpdateHub = hub;
            let _: NodeId = app.mount(move || {
                let text_seventh_style: Style = style! {
                    Text::Size(Length::Number(14.0))
                };
                view! {
                    slot {
                        id: BENCH_WASM_SLOT
                        hub: hub_slot
                        text {
                            style: text_seventh_style
                            { BENCH_TITLE }
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let start: Instant = Instant::now();
            let mut completed: usize = 0;
            for cycle in 0..count {
                let base_ver: u64 = ((cycle as u64) * 2) + 1;
                let mut req_v1: WasmDownloadRequest = WasmDownloadRequest::partial(
                    BENCH_WASM_URL_V1.to_string(),
                    BENCH_WASM_SLOT.to_string(),
                    base_ver,
                );
                let _: &mut WasmDownloadRequest = req_v1
                    .set_expected_checksum(csum_v1)
                    .set_allow_downgrade(true);
                let mut req_v2: WasmDownloadRequest = WasmDownloadRequest::partial(
                    BENCH_WASM_URL_V2.to_string(),
                    BENCH_WASM_SLOT.to_string(),
                    base_ver + 1,
                );
                let _: &mut WasmDownloadRequest = req_v2
                    .set_expected_checksum(csum_v2)
                    .set_allow_downgrade(true);
                let swapped: bool = manager.load_and_mount(req_v1, BENCH_WASM_SIGN_KEY).is_ok()
                    & manager.load_and_mount(req_v2, BENCH_WASM_SIGN_KEY).is_ok()
                    & manager
                        .rollback_partial(BENCH_WASM_SLOT, BENCH_WASM_ROLLBACK_REASON)
                        .is_ok();
                let _: Result<FrameStats, PlatformError> = app.step_frame();
                completed += usize::from(swapped);
            }
            build_metric(
                BENCH_STRESS_WASM_LOAD_NAME,
                count,
                start.elapsed(),
                format!("cycles={completed} cache={}", manager.cache_len()),
            )
        },
    )
}

/// Stress-benchmarks flagship mobile `1440x3168 @ 4.0x` multi-card shadowed UI scrolling in the multi-core software rasterizer.
///
/// # Arguments
///
/// - `usize` - Number of full scrolled 4x-DPI frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency and FPS throughput at `1440x3168`.
#[must_use]
pub(crate) fn bench_stress_hidpi_4x_1440x3168(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 792).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_STRESS_HIDPI_4X_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let mut scroll_id: NodeId = NodeId::default();
            let _: NodeId = app.mount(|| {
                let scroll_quaternary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_MD))
                    Paint::Background(tokens.get_palette().get_background())
                };
                view! {
                    scroll {
                        node_ref: scroll_id
                        style: scroll_quaternary_style
                        for idx in 0..16usize {
                            EuvCard {
                                title: format!("{BENCH_TITLE} #{idx}")
                                tokens: tokens
                                subtitle: BENCH_CARD_CAPTION
                                EuvBadge {
                                    label: BENCH_BADGE.to_string()
                                    tone: EuvTone::Primary
                                    tokens: tokens
                                }
                                EuvProgress {
                                    value: ((idx % 9) as f32 + 1.0) * 0.1
                                    tokens: tokens
                                }
                            }
                        }
                    }
                }
            });
            app.set_exact_physical_viewport(1440, 3168, 4.0);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut last_shaded: usize = 0;
            for step in 1..=count {
                let offset_y: f32 = ((step as f32) * 18.5) % 800.0;
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(scroll_id, Point::new(0.0, offset_y));
                    },
                    (),
                );
                last_shaded = app
                    .step_frame()
                    .map_or(last_shaded, |stats: FrameStats| stats.get_pixels_shaded());
            }
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            let denom: f64 = count as f64;
            build_metric(
                BENCH_STRESS_HIDPI_4X_NAME,
                count,
                elapsed,
                format!(
                    "res=1440x3168@4x shaded={last_shaded} allocs={:.1}/f bytes={:.0}B/f",
                    (alloc_snap.get_alloc_count() as f64) / denom,
                    (alloc_snap.get_bytes_allocated() as f64) / denom,
                ),
            )
            .with_allocations(alloc_snap)
        },
    )
}

/// Stress-benchmarks 240Hz touch-pan scroll physics, thumb-lift anti-reversal filtering, and 1,000-node scene hit-testing.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz input/hit-test ticks to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured input + hit-test latency and throughput.
#[must_use]
pub(crate) fn bench_stress_scroll_physics_and_hittest(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 792).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_STRESS_INPUT_HITTEST_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let _: NodeId = app.mount(|| {
                let scroll_tertiary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(4.0))
                };
                let row_fifth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(32.0))
                    Interact::Cursor(CursorIcon::Pointer)
                };
                view! {
                    scroll {
                        style: scroll_tertiary_style
                        for idx in 0..1_000usize {
                            row {
                                style: row_fifth_style
                                text {
                                    { format!("{BENCH_ROW_LABEL} {idx}") }
                                }
                            }
                        }
                    }
                }
            });
            let wid: WindowId = app.get_window_state().get_id();
            let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 120.0);
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut hits: usize = 0;
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::touch(1, 180.0, 620.0),
            ));
            for step in 0..count {
                let pos_y: f32 = 620.0 - ((step % 48) as f32) * 8.0;
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::touch(1, 180.0, pos_y),
                ));
                let found: bool = app.get_scene().with_read(
                    |tree: &SceneTree| {
                        LayoutEngine::hit_test_tree(tree, Point::new(180.0, 320.0)).is_some()
                    },
                    false,
                );
                hits += usize::from(found);
                if step % 2 == 0 {
                    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
                }
            }
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::touch(1, 180.0, 240.0),
            ));
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            let denom: f64 = count as f64;
            build_metric(
                BENCH_STRESS_INPUT_HITTEST_NAME,
                count,
                elapsed,
                format!(
                    "nodes=1000 hits={hits} allocs={:.1}/f bytes={:.0}B/f",
                    (alloc_snap.get_alloc_count() as f64) / denom,
                    (alloc_snap.get_bytes_allocated() as f64) / denom,
                ),
            )
            .with_allocations(alloc_snap)
        },
    )
}

/// Benchmarks forced 800x600 software redraw of 12 `Overflow::Hidden` rounded cards with borders, shadows, badges, progress bars, and wrapped text.
///
/// # Arguments
///
/// - `usize` - Number of full software redraw frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, throughput, and pixel hash.
#[must_use]
pub(crate) fn bench_software_rounded_clip_cards(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_SW_ROUNDED_CLIP_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let _: NodeId = app.mount(|| {
                let grid_quaternary_style: Style = style! {
                    Layout::GridColumns(GridTracks::Count(3))
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(palette.get_background())
                };
        let column_ninth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(16.0))
            Paint::Shadow(geometry.get_shadow_md())
            Layout::Overflow(Overflow::Hidden)
        };
        let row_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
        };
        let text_fifth_style: Style = style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(palette.get_card_foreground())
        };
        let text_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.0))
            Text::Color(palette.get_muted_foreground())
        };
        view! {
            grid {
                style: grid_quaternary_style
                for idx in 0..12usize {
                    column {
                        style: column_ninth_style
                        row {
                            style: row_quaternary_style
                            text {
                                style: text_fifth_style
                                { format!("{BENCH_TITLE} #{idx}") }
                            }
                            EuvBadge {
                                label: BENCH_BADGE.to_string()
                                tone: if idx % 2 == 0 { EuvTone::Primary } else { EuvTone::Success }
                                tokens: tokens
                            }
                        }
                        text {
                            style: text_sixth_style
                            { BENCH_CARD_WRAP_COPY }
                        }
                        EuvProgress {
                            value: ((idx % 8) as f32 + 1.0) * 0.11
                            tokens: tokens
                        }
                    }
                }
            }
        }
    });
            let wid: WindowId = app.get_window_state().get_id();
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let start: Instant = Instant::now();
            let mut last_hash: u64 = 0;
            let mut last_shaded: usize = 0;
            for _ in 0..count {
                app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
                let stats: FrameStats = app.step_frame().unwrap_or_default();
                last_hash = stats.get_frame_hash();
                last_shaded = stats.get_pixels_shaded();
            }
            build_metric(
                BENCH_SW_ROUNDED_CLIP_NAME,
                count,
                start.elapsed(),
                format!("cards=12 shaded={last_shaded} hash={last_hash:#018x}"),
            )
        },
    )
}

/// Benchmarks forced 800x600 software redraw of linear gradients, 1:1 & scaled rounded images, sprite regions, circles, thick AA lines, and filled triangles.
///
/// # Arguments
///
/// - `usize` - Number of full software redraw frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, throughput, and pixel hash.
#[must_use]
pub(crate) fn bench_software_primitives_image_vec(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_SW_PRIMITIVES_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let img_opaque: ImageBuffer = build_test_image_buffer(128, 128, 255);
            let img_rounded: ImageBuffer = build_test_image_buffer(96, 96, 224);
            let sprite_sheet: ImageBuffer = build_test_image_buffer(128, 128, 255);
            let img_canvas_opaque: ImageBuffer = img_opaque.clone();
            let img_canvas_scaled: ImageBuffer = img_rounded.clone();
            let canvas_sprites: ImageBuffer = sprite_sheet;
            let _: NodeId = app.mount(move || {
                let painter = move |bounds: Rect, display_list: &mut DisplayList| {
                    let bx: f32 = bounds.get_x();
                    let by: f32 = bounds.get_y();
                    display_list.push(DrawCommand::LinearGradientRect {
                        rect: Rect::new(bx + 8.0, by + 8.0, 240.0, 110.0),
                        gradient: LinearGradient::new(
                            0.0,
                            Color::rgb(37, 99, 235),
                            Color::rgb(124, 58, 237),
                        ),
                        radius: CornerRadius::all(14.0),
                    });
                    display_list.push(DrawCommand::LinearGradientRect {
                        rect: Rect::new(bx + 260.0, by + 8.0, 240.0, 110.0),
                        gradient: LinearGradient::new(
                            45.0,
                            Color::rgb(16, 185, 129),
                            Color::rgb(14, 165, 233),
                        ),
                        radius: CornerRadius::all(14.0),
                    });
                    display_list.push(DrawCommand::Image {
                        rect: Rect::new(bx + 516.0, by + 8.0, 128.0, 128.0),
                        buffer: img_canvas_opaque.clone(),
                        radius: CornerRadius::all(0.0),
                        opacity: 1.0,
                    });
                    display_list.push(DrawCommand::Image {
                        rect: Rect::new(bx + 654.0, by + 8.0, 130.0, 116.0),
                        buffer: img_canvas_scaled.clone(),
                        radius: CornerRadius::all(18.0),
                        opacity: 1.0,
                    });
                    for idx in 0..8usize {
                        let fx: f32 = bx + 12.0 + (idx as f32) * 94.0;
                        let tint: Color = if idx % 2 == 0 {
                            Color::rgb(255, 255, 255)
                        } else {
                            Color::rgba(220, 235, 255, 220)
                        };
                        display_list.push(DrawCommand::SpriteRegion {
                            rect: Rect::new(fx, by + 150.0, 76.0, 64.0),
                            buffer: canvas_sprites.clone(),
                            src_rect: Rect::new(
                                ((idx % 4) as f32) * 32.0,
                                ((idx / 4) as f32) * 64.0,
                                32.0,
                                64.0,
                            ),
                            tint,
                        });
                    }
                    for idx in 0..12usize {
                        let cx: f32 = bx + 42.0 + (idx as f32) * 62.0;
                        let cy: f32 = by + 258.0 + ((idx % 2) as f32) * 26.0;
                        display_list.push(DrawCommand::Circle {
                            center: Point::new(cx, cy),
                            radius: 14.0 + ((idx % 4) as f32) * 4.0,
                            color: Color::rgba(
                                59 + ((idx as u8) * 14),
                                130,
                                246 - ((idx as u8) * 12),
                                235,
                            ),
                        });
                    }
                    for idx in 0..16usize {
                        let lx: f32 = bx + 16.0 + (idx as f32) * 46.0;
                        display_list.push(DrawCommand::Line {
                            from: Point::new(lx, by + 312.0),
                            to: Point::new(lx + 72.0, by + 372.0),
                            color: Color::rgba(244, 63, 94, 230),
                            width: 2.5 + ((idx % 3) as f32) * 1.5,
                        });
                    }
                    for idx in 0..12usize {
                        let tx: f32 = bx + 18.0 + (idx as f32) * 62.0;
                        let ty: f32 = by + 392.0;
                        let (p0, p1, p2): (Point, Point, Point) = if idx % 2 == 0 {
                            (
                                Point::new(tx, ty + 48.0),
                                Point::new(tx + 28.0, ty),
                                Point::new(tx + 54.0, ty + 48.0),
                            )
                        } else {
                            (
                                Point::new(tx, ty),
                                Point::new(tx + 54.0, ty),
                                Point::new(tx + 27.0, ty + 48.0),
                            )
                        };
                        display_list.push(DrawCommand::Triangle {
                            p0,
                            p1,
                            p2,
                            color: Color::rgba(234, 179, 8, 225),
                        });
                    }
                };
                let column_eighth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(Color::rgb(15, 23, 42))
                };
                let row_tertiary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(104.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let view_tertiary_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Height::Size(Length::Percent(100.0))
                    Paint::Gradient(LinearGradient::new(
                        0.0,
                        Color::rgb(30, 64, 175),
                        Color::rgb(15, 23, 42),
                    ))
                    Paint::Radius(Length::Number(12.0))
                };
                let view_quaternary_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Height::Size(Length::Percent(100.0))
                    Paint::Gradient(LinearGradient::new(
                        135.0,
                        Color::rgb(168, 85, 247),
                        Color::rgb(236, 72, 153),
                    ))
                    Paint::Radius(Length::Number(12.0))
                };
                let image_style: Style = style! {
                    Width::Size(Length::Number(96.0))
                    Height::Size(Length::Number(96.0))
                };
                let image_secondary_style: Style = style! {
                    Width::Size(Length::Number(132.0))
                    Height::Size(Length::Number(96.0))
                    Paint::Radius(Length::Number(14.0))
                };
                let canvas_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Grow(FlexFactor::One)
                };
                view! {
                    column {
                        style: column_eighth_style
                        row {
                            style: row_tertiary_style
                            view {
                                style: view_tertiary_style
                            }
                            view {
                                style: view_quaternary_style
                            }
                            image {
                                source: img_opaque
                                style: image_style
                            }
                            image {
                                source: img_rounded
                                style: image_secondary_style
                            }
                        }
                        canvas {
                            style: canvas_style
                            painter: painter
                        }
                    }
                }
            });
            let wid: WindowId = app.get_window_state().get_id();
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let start: Instant = Instant::now();
            let mut last_hash: u64 = 0;
            let mut last_shaded: usize = 0;
            for _ in 0..count {
                app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
                let stats: FrameStats = app.step_frame().unwrap_or_default();
                last_hash = stats.get_frame_hash();
                last_shaded = stats.get_pixels_shaded();
            }
            build_metric(
                BENCH_SW_PRIMITIVES_NAME,
                count,
                start.elapsed(),
                format!("shaded={last_shaded} hash={last_hash:#018x}"),
            )
        },
    )
}

/// Benchmarks 720x1280@2x software `EuvDrawer` portal slide-in and slide-out animation over 8 shadowed cards.
///
/// # Arguments
///
/// - `usize` - Number of 120Hz animated overlay frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured portal animation frame latency and throughput.
#[must_use]
pub(crate) fn bench_software_portal_overlay_anim(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_SW_PORTAL_ANIM_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let drawer_open: Signal<bool> = Signal::new(false);
            let _: NodeId = app.mount(move || {
                let column_seventh_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let text_quaternary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_muted_foreground())
                };
                let drawer_body: NodeId = view! {
                    column {
                        style: column_seventh_style
                        text {
                            style: text_quaternary_style
                            { BENCH_DRAWER_BODY }
                        }
                        EuvBadge {
                            label: BENCH_BADGE.to_string()
                            tone: EuvTone::Primary
                            tokens: tokens
                        }
                        EuvProgress {
                            value: 0.68
                            tokens: tokens
                        }
                    }
                };
                let column_sixth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(palette.get_background())
                };
                let grid_tertiary_style: Style = style! {
                    Layout::GridColumns(GridTracks::Count(2))
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    column {
                        style: column_sixth_style
                        grid {
                            style: grid_tertiary_style
                            for idx in 0..8usize {
                                EuvCard {
                                    title: format!("{BENCH_TITLE} #{idx}")
                                    tokens: tokens
                                    subtitle: BENCH_CARD_CAPTION
                                    EuvBadge {
                                        label: BENCH_BADGE.to_string()
                                        tone: EuvTone::Primary
                                        tokens: tokens
                                    }
                                    EuvProgress {
                                        value: ((idx % 7) as f32 + 1.0) * 0.12
                                        tokens: tokens
                                    }
                                }
                            }
                        }
                        EuvDrawer {
                            open: drawer_open
                            title: BENCH_DRAWER_TITLE.to_string()
                            body: drawer_body
                            tokens: tokens
                        }
                    }
                }
            });
            app.set_exact_physical_viewport(720, 1280, 2.0);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let toggle_step: usize = (count / 2).max(1);
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut last_hash: u64 = 0;
            let mut last_shaded: usize = 0;
            let _: bool = drawer_open.set_if_changed(true);
            for step in 0..count {
                if step == toggle_step {
                    let _: bool = drawer_open.set_if_changed(false);
                }
                let stats: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap_or_default();
                last_hash = stats.get_frame_hash();
                last_shaded = stats.get_pixels_shaded();
            }
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            let denom: f64 = count as f64;
            build_metric(
        BENCH_SW_PORTAL_ANIM_NAME,
        count,
        elapsed,
        format!(
            "res=720x1280@2x shaded={last_shaded} allocs={:.1}/f bytes={:.0}B/f hash={last_hash:#018x}",
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
        },
    )
}

/// Benchmarks active per-frame dirty mutation through `PaintPass::build` and `HardwareRenderer::render` on every iteration.
///
/// # Arguments
///
/// - `usize` - Number of actively mutated hardware frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured active hardware batching latency and total draw batches.
#[must_use]
pub(crate) fn bench_hardware_active_batching(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_HW_ACTIVE_BATCH_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let mut accent_node: NodeId = NodeId::default();
            let _: NodeId = app.mount(|| {
                let column_fifth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(palette.get_background())
                };
                let view_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(12.0))
                    Paint::Radius(Length::Number(6.0))
                    Paint::Background(palette.get_primary())
                };
                let grid_secondary_style: Style = style! {
                    Layout::GridColumns(GridTracks::Count(2))
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    column {
                        style: column_fifth_style
                        EuvHeader {
                            title: BENCH_TITLE.to_string()
                            subtitle: BENCH_SUBTITLE.to_string()
                            tokens: tokens
                        }
                        view {
                            node_ref: accent_node
                            style: view_secondary_style
                        }
                        grid {
                            style: grid_secondary_style
                            for idx in 0..8usize {
                                EuvCard {
                                    title: format!("{BENCH_TITLE} #{idx}")
                                    tokens: tokens
                                    subtitle: BENCH_SUBTITLE
                                    EuvBadge {
                                        label: BENCH_BADGE.to_string()
                                        tone: EuvTone::Primary
                                        tokens: tokens
                                    }
                                    EuvProgress {
                                        value: ((idx % 7) as f32 + 1.0) * 0.12
                                        tokens: tokens
                                    }
                                }
                            }
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut last_batches: usize = 0;
            let mut total_batches: usize = 0;
            for step in 0..count {
                let next_opacity: f32 = if step % 2 == 0 { 0.85 } else { 1.0 };
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let _: bool =
                            tree.mutate_style(accent_node, |computed_style: &mut Style| {
                                let _: &mut PaintStyle =
                                    computed_style.get_mut_paint().set_opacity(next_opacity);
                            });
                    },
                    (),
                );
                let stats: FrameStats = app.step_frame().unwrap_or_default();
                last_batches = stats.get_draw_batches();
                total_batches += last_batches;
            }
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            let denom: f64 = count as f64;
            build_metric(
        BENCH_HW_ACTIVE_BATCH_NAME,
        count,
        elapsed,
        format!(
            "batches={last_batches} total_batches={total_batches} allocs={:.1}/f bytes={:.0}B/f",
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
        },
    )
}

/// Benchmarks `DeterministicTextMeasurer::measure` and `measure_size` on mixed ASCII/CJK paragraphs alongside hot `GlyphAtlas` hits.
///
/// # Arguments
///
/// - `usize` - Number of text measurement and glyph lookup iterations to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured latency, throughput, and checksum.
#[must_use]
pub(crate) fn bench_font_text_wrap_measure_cache(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let style: TextStyle = TextStyle::default();
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let hot_chars: [char; 12] = [
        'E', 'u', 'v', 'R', 's', 't', '0', '9', '跨', '端', '原', '生',
    ];
    let keys: Vec<GlyphKey> = hot_chars
        .iter()
        .map(|ch: &char| GlyphKey::new(*ch, 140, false))
        .collect();
    for key in keys.iter().copied() {
        let _: &RasterizedGlyph = atlas.get_or_rasterize(key);
    }
    let start: Instant = Instant::now();
    let mut checksum: f32 = 0.0;
    for _ in 0..count {
        let wrapped: TextLayoutResult = measurer.measure(BENCH_PARA_MIXED_A, style, Some(280.0));
        let sz_wrapped: Size = measurer.measure_size(BENCH_PARA_MIXED_B, style, Some(280.0));
        let sz_single: Size = measurer.measure_size(BENCH_PARA_SINGLE, style, None);
        checksum +=
            wrapped.get_size().get_height() + sz_wrapped.get_width() + sz_single.get_width();
        for key in keys.iter().copied() {
            let glyph: &RasterizedGlyph = atlas.get_or_rasterize(key);
            checksum += glyph.get_advance() as f32;
        }
    }
    build_metric(
        BENCH_FONT_WRAP_CACHE_NAME,
        count,
        start.elapsed(),
        format!("atlas_glyphs={} checksum={checksum:.0}", atlas.len()),
    )
}

/// Benchmarks fractional `+3.7px` wheel scrolling and active pointer hover moves at 240Hz across a 1,000-row scroll viewport.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz fractional scroll ticks to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured smooth-scroll latency and throughput.
#[must_use]
pub(crate) fn bench_app_smooth_scroll_fractional(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 792).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_APP_SMOOTH_SCROLL_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let _: NodeId = app.mount(|| {
                let scroll_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(4.0))
                };
                let row_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(32.0))
                    Interact::Cursor(CursorIcon::Pointer)
                };
                view! {
                    scroll {
                        style: scroll_secondary_style
                        for idx in 0..1_000usize {
                            row {
                                style: row_secondary_style
                                text {
                                    { format!("{BENCH_ROW_LABEL} #{idx}") }
                                }
                            }
                        }
                    }
                }
            });
            let wid: WindowId = app.get_window_state().get_id();
            let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 120.0);
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut total_layout_nodes: usize = 0;
            let mut total_batches: usize = 0;
            for step in 0..count {
                let hover_y: f32 = 120.0 + ((step % 40) as f32) * 8.0;
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse(180.0, hover_y),
                ));
                app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 3.7)));
                let stats: FrameStats = app.step_game_frame(1.0 / 240.0).unwrap_or_default();
                total_layout_nodes += stats.get_layout_nodes();
                total_batches += stats.get_draw_batches();
            }
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            let denom: f64 = count as f64;
            build_metric(
            BENCH_APP_SMOOTH_SCROLL_NAME,
            count,
            elapsed,
            format!(
                "rows=1000 layout_nodes={total_layout_nodes} batches={total_batches} allocs={:.1}/f bytes={:.0}B/f",
                (alloc_snap.get_alloc_count() as f64) / denom,
                (alloc_snap.get_bytes_allocated() as f64) / denom,
            ),
        )
        .with_allocations(alloc_snap)
        },
    )
}

/// Benchmarks parsing, mounting, and disposing a full GFM `EuvMarkdown` document containing a 6x4 table, task list, alert, and 60-line Rust `EuvCodeBlock`.
///
/// # Arguments
///
/// - `usize` - Number of mount + dispose cycles to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured Markdown mount latency and scene node count.
#[must_use]
pub(crate) fn bench_ui_markdown_codeblock_mount(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let start: Instant = Instant::now();
    let mut peak_nodes: usize = 0;
    for _ in 0..count {
        let (scope, root_node): (Scope, NodeId) = Context::with(ctx.clone(), || {
            Scope::run(|_: Scope| {
                view! {
                    EuvMarkdown {
                        source: BENCH_MARKDOWN_DOC.to_string()
                        tokens: tokens
                    }
                }
            })
        });
        let live: usize = scene.with_read(|tree: &SceneTree| tree.live_node_count(), 0);
        peak_nodes = peak_nodes.max(live);
        scope.dispose();
        scene.with_write(|tree: &mut SceneTree| tree.dispose_subtree(root_node), ());
    }
    build_metric(
        BENCH_UI_MARKDOWN_MOUNT_NAME,
        count,
        start.elapsed(),
        format!(
            "peak_nodes={peak_nodes} doc_bytes={}",
            BENCH_MARKDOWN_DOC.len()
        ),
    )
}

/// Benchmarks mounting and disposing a ~500-node declarative `view!` tree combining `style!` with `EuvCard`, `EuvButton`, `EuvBadge`, `EuvProgress`, `EuvTag`, and `EuvStatCard`.
///
/// # Arguments
///
/// - `usize` - Number of mount + dispose cycles to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured declarative mount latency and live node count per mount.
#[must_use]
pub(crate) fn bench_ui_view_macro_mount_500_nodes(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let start: Instant = Instant::now();
    let mut nodes_per_mount: usize = 0;
    for _ in 0..count {
        let (scope, root_node): (Scope, NodeId) = Context::with(ctx.clone(), || {
            Scope::run(|_: Scope| {
                let shell_style: Style = style! {
                    Flex::Direction(FlexDirection::Column)
                    Layout::Overflow(Overflow::Hidden)
                    Width::Size(Length::Number(1200.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(palette.get_background())
                };
                let strip_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Width::Size(Length::Percent(100.0))
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_sm()))
                    Space::Padding(Edges::all(SPACE_XS))
                };
                view! {
                    view {
                        style: shell_style
                        for idx in 0..27usize {
                            EuvCard {
                                title: format!("{BENCH_TITLE} #{idx}")
                                tokens: tokens
                                subtitle: BENCH_SUBTITLE
                                view {
                                    style: strip_style
                                    EuvButton {
                                        label: BENCH_BTN_LABEL.to_string()
                                        variant: EuvButtonVariant::Secondary
                                        size: EuvButtonSize::Small
                                        tokens: tokens
                                    }
                                    EuvBadge {
                                        label: BENCH_BADGE.to_string()
                                        tone: EuvTone::Primary
                                        tokens: tokens
                                    }
                                    EuvTag {
                                        label: BENCH_TAG_LABEL.to_string()
                                        tone: EuvTone::Neutral
                                        tokens: tokens
                                    }
                                }
                                EuvProgress {
                                    value: ((idx % 9) as f32 + 1.0) * 0.1
                                    tokens: tokens
                                }
                                EuvStatCard {
                                    label: BENCH_STAT_LABEL.to_string()
                                    value: format!("{}k", idx + 10)
                                    caption: BENCH_STAT_CAPTION.to_string()
                                    tokens: tokens
                                }
                            }
                        }
                    }
                }
            })
        });
        nodes_per_mount = scene.with_read(|tree: &SceneTree| tree.live_node_count(), 0);
        scope.dispose();
        scene.with_write(|tree: &mut SceneTree| tree.dispose_subtree(root_node), ());
    }
    build_metric(
        BENCH_UI_VIEW_MOUNT_500_NAME,
        count,
        start.elapsed(),
        format!("nodes_per_mount={nodes_per_mount}"),
    )
}

/// Benchmarks cycling across 8 `PageRetention::Freeze` routes in `EuvRouter` + `EuvRouterOutlet` paired with `EuvSidebarNav` and `EuvTabs`.
///
/// # Arguments
///
/// - `usize` - Number of route switches and frame steps to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured route switch latency and frozen route count.
#[must_use]
pub(crate) fn bench_ui_router_freeze_switch(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_UI_ROUTER_FREEZE_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let mut router: EuvRouter =
                EuvRouter::new(BENCH_ROUTE_PATHS[0]).with_default_retention(PageRetention::Freeze);
            for idx in 0..BENCH_ROUTE_PATHS.len() {
                let route_label: &'static str = BENCH_ROUTE_LABELS[idx];
                router = router.route(
                    BENCH_ROUTE_PATHS[idx],
                    route_label,
                    move |_matched: &EuvRouteMatch| {
                        let counter: Signal<u32> = Signal::new(idx as u32);
                        let label_text: Box<dyn Fn() -> String> =
                            Box::new(move || format!("{route_label} active={}", counter.get()));
                        let text_tertiary_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Text::Size(Length::Number(13.0))
                        };
                        view! {
                            EuvCard {
                                title: route_label.to_string()
                                tokens: tokens
                                subtitle: BENCH_SUBTITLE
                                text {
                                    style: text_tertiary_style
                                    { label_text }
                                }
                                EuvProgress {
                                    value: ((idx as f32) + 1.0) * 0.11
                                    tokens: tokens
                                }
                            }
                        }
                    },
                );
            }
            let active_tab: Signal<usize> = Signal::new(0);
            let router_mount: EuvRouter = router.clone();
            let _: NodeId = app.mount(move || {
                let nav_items: Vec<EuvNavItem> = BENCH_ROUTE_PATHS
                    .iter()
                    .zip(BENCH_ROUTE_LABELS.iter())
                    .map(|(path, label): (&&str, &&str)| {
                        EuvNavItem::new((*path).to_string(), (*label).to_string())
                    })
                    .collect();
                let tab_labels: Vec<String> = BENCH_ROUTE_LABELS
                    .iter()
                    .map(|label: &&str| (*label).to_string())
                    .collect();
                let outlet: EuvRouterOutlet =
                    router_mount.outlet(|_matrix_elems: &EuvRouteMatch| {
                        view! {
                            text {
                                { BENCH_FALLBACK_LABEL }
                            }
                        }
                    });
                let outlet_node: NodeId = outlet.mount();
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Space::Gap(Length::Number(SPACE_MD))
                };
                let column_tertiary_style: Style = style! {
                    Width::Size(Length::Number(180.0))
                };
                let column_quaternary_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    row {
                        style: row_style
                        column {
                            style: column_tertiary_style
                            EuvSidebarNav {
                                items: nav_items
                                active_route: router_mount.get_current_path()
                                tokens: tokens
                            }
                        }
                        column {
                            style: column_quaternary_style
                            EuvTabs {
                                labels: tab_labels
                                active: active_tab
                                tokens: tokens
                            }
                            { outlet_node }
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let start: Instant = Instant::now();
            for step in 0..count {
                let idx: usize = (step + 1) % BENCH_ROUTE_PATHS.len();
                router.push(BENCH_ROUTE_PATHS[idx]);
                let _: bool = active_tab.set_if_changed(idx);
                let _: Result<FrameStats, PlatformError> = app.step_frame();
            }
            build_metric(
                BENCH_UI_ROUTER_FREEZE_NAME,
                count,
                start.elapsed(),
                format!(
                    "routes=8 frozen={} switches={count}",
                    router.get_frozen_count().get_untracked()
                ),
            )
        },
    )
}

/// Benchmarks filter query updates, sort-order toggles, and single-row selection changes on a 120-row by 5-column `EuvDataTable`.
///
/// # Arguments
///
/// - `usize` - Number of alternating table mutation + frame steps to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured data table update latency and throughput.
#[must_use]
pub(crate) fn bench_ui_datatable_filter_select(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(
            BENCH_UI_DATATABLE_NAME,
            count,
            Duration::ZERO,
            String::new(),
        ),
        move |mut app: App| {
            let headers: Vec<String> = BENCH_TABLE_HEADERS
                .iter()
                .map(|height_val: &&str| (*height_val).to_string())
                .collect();
            let mut rows: Vec<Vec<String>> = Vec::with_capacity(120);
            for idx in 0..120usize {
                let team: &'static str = BENCH_TABLE_TEAMS[idx % BENCH_TABLE_TEAMS.len()];
                let status: &'static str = BENCH_TABLE_STATUSES[idx % BENCH_TABLE_STATUSES.len()];
                rows.push(vec![
                    format!("{idx:03}"),
                    format!("{team}-{idx:03}"),
                    team.to_string(),
                    format!("{}.{}ms", 1 + (idx % 9), idx % 10),
                    status.to_string(),
                ]);
            }
            let filter_sig: Signal<String> = Signal::new(String::new());
            let sort_sig: Signal<bool> = Signal::new(true);
            let selected_sig: Signal<Option<usize>> = Signal::new(None);
            let _: NodeId = app.mount(move || {
                let scroll_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                };
                view! {
                    scroll {
                        style: scroll_style
                        EuvDataTable {
                            headers: headers
                            rows: rows
                            filter: filter_sig
                            sort_ascending: sort_sig
                            selected_row: selected_sig
                            tokens: tokens
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let start: Instant = Instant::now();
            for step in 0..count {
                match step % 3 {
                    0 => {
                        let query: &'static str =
                            BENCH_TABLE_FILTERS[(step / 3) % BENCH_TABLE_FILTERS.len()];
                        let _: bool = filter_sig.set_if_changed(query.to_string());
                    }
                    1 => {
                        let next_sort: bool = !sort_sig.get_untracked();
                        let _: bool = sort_sig.set_if_changed(next_sort);
                    }
                    _ => {
                        let _: bool = selected_sig.set_if_changed(Some(step % 40));
                    }
                }
                let _: Result<FrameStats, PlatformError> = app.step_frame();
            }
            build_metric(
                BENCH_UI_DATATABLE_NAME,
                count,
                start.elapsed(),
                format!("rows=120 cols=5 updates={count}"),
            )
        },
    )
}

/// Benchmarks `render_echart_in_viewport` with strict viewport clipping across repeated narrow-card renders.
///
/// # Arguments
///
/// - `usize` - Number of clipped chart display-list renders to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured clipped chart render throughput and latency.
#[must_use]
pub(crate) fn bench_ui_echart_clipped_render(iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new(BENCH_ECHART_TITLE))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(vec![
            "Q1".to_string(),
            "Q2".to_string(),
            "Q3".to_string(),
            "Q4".to_string(),
            "Q5".to_string(),
            "Q6".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            BENCH_ECHART_SERIES,
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                14.0, 28.0, 22.0, 39.0, 31.0, 46.0,
            ])),
        ));
    let state: EuvChartState = EuvChartState::from_option(&opt);
    let bounds: Rect = Rect::new(0.0, 0.0, 480.0, 192.0);
    let visible: Rect = Rect::new(0.0, 0.0, 240.0, 192.0);
    let start: Instant = Instant::now();
    let mut total_cmds: usize = 0;
    for _ in 0..count {
        let mut dl: DisplayList = DisplayList::default();
        let _: EuvChartRenderResult =
            EuvChartState::render_in_viewport(&opt, &state, bounds, visible, tokens, &mut dl);
        total_cmds += dl.get_commands().len();
    }
    build_metric(
        BENCH_UI_ECHART_CLIP_NAME,
        count,
        start.elapsed(),
        format!("draws={total_cmds} visible=240x192"),
    )
}

/// Benchmarks mounting and stepping `EuvInput::trailing` paired with `EuvChatMessage` bubbles across frames.
///
/// # Arguments
///
/// - `usize` - Number of mount-and-frame cycles to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured trailing-input and chat-bubble mount throughput.
#[must_use]
pub(crate) fn bench_ui_input_trailing_and_chat_mount(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let start: Instant = Instant::now();
    let mut rendered_nodes: usize = 0;
    for _ in 0..count {
        ReactiveRuntime::reset();
        let val_sig: Signal<String> = Signal::new(String::from(BENCH_TITLE));
        let msg_sig: Signal<String> = Signal::new(String::from(BENCH_CHAT_BODY));
        let mut cfg: AppConfig = AppConfig::default();
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(420, 480);
        let _: &mut AppConfig = cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        rendered_nodes += App::new(cfg)
            .map(|mut app: App| {
                let _: NodeId = app.mount(move || {
                    let btn: NodeId = EuvButton::new(BENCH_TRAILING_BTN.to_string(), tokens)
                        .small()
                        .mount();
                    let inp: NodeId =
                        EuvInput::new(val_sig, BENCH_TRAILING_HINT.to_string(), tokens)
                            .trailing(btn)
                            .mount();
                    let msg: NodeId = EuvChatMessage::new(
                        ChatRole::Assistant,
                        msg_sig,
                        Signal::new(false),
                        tokens,
                    )
                    .author(BENCH_CHAT_AUTHOR)
                    .render();
                    view! {
                        column {
                            { msg }
                            { inp }
                        }
                    }
                });
                let _: Result<FrameStats, PlatformError> = app.step_frame();
                app.get_scene()
                    .with_read(|tree: &SceneTree| tree.live_node_count(), 0)
            })
            .unwrap_or(0);
    }
    build_metric(
        BENCH_UI_TRAILING_CHAT_NAME,
        count,
        start.elapsed(),
        format!("nodes={rendered_nodes}"),
    )
}

/// Benchmarks the steady-state healthy frame and event-dispatch overhead of `EuvErrorBoundary`.
///
/// # Arguments
///
/// - `usize` - Number of no-op click dispatch and frame-step iterations to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured happy-path error-boundary dispatch latency.
#[must_use]
pub(crate) fn bench_ui_error_boundary_happy_path(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let faults: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let faults_cb: Rc<Cell<u32>> = Rc::clone(&faults);
    let mut cfg: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 240);
    let _: &mut AppConfig = cfg.set_window(win);
    run_headless_bench_app(
        cfg,
        build_metric(
            BENCH_UI_ERROR_BOUNDARY_HAPPY_NAME,
            count,
            Duration::ZERO,
            BENCH_EB_ZERO_FAULTS.to_string(),
        ),
        move |mut app: App| {
            let wid: WindowId = app.get_window_state().get_id();
            let _: NodeId = app.mount(move || -> NodeId {
                let on_err = move |_rec: &FaultRecord, _tel: ErrorBoundaryTelemetry| {
                    faults_cb.set(faults_cb.get().saturating_add(1));
                };
                let content_fn = move || -> NodeId {
                    EuvButton::new(BENCH_EB_LABEL.to_string(), tokens)
                        .small()
                        .mount()
                };
                EuvErrorBoundary::new(BENCH_EB_NAME.to_string(), tokens)
                    .on_error(on_err)
                    .content(content_fn)
                    .mount()
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let ptr: PointerEvent = PointerEvent::mouse(24.0, 20.0);
            let start: Instant = Instant::now();
            for _ in 0..count {
                app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
                app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
                let _: Result<FrameStats, PlatformError> = app.step_frame();
            }
            let elapsed: Duration = start.elapsed();
            let fault_count: u32 = faults.get();
            drop(app);
            build_metric(
                BENCH_UI_ERROR_BOUNDARY_HAPPY_NAME,
                count,
                elapsed,
                format!("faults={fault_count}"),
            )
        },
    )
}

/// Benchmarks deterministic `CloseRequested` short-circuiting and `App::drop` teardown cost.
///
/// # Arguments
///
/// - `usize` - Number of mount-step-close-drop cycles to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured window close and drop teardown latency.
#[must_use]
pub(crate) fn bench_app_close_teardown(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    let mut total_elapsed: Duration = Duration::ZERO;
    let mut stopped_count: usize = 0;
    for _ in 0..count {
        ReactiveRuntime::reset();
        let mut cfg: AppConfig = AppConfig::default();
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(320, 200);
        let _: &mut AppConfig = cfg.set_window(win);
        let (stopped, elapsed): (usize, Duration) =
            run_headless_bench_app(cfg, (0usize, Duration::ZERO), |mut app: App| {
                let wid: WindowId = app.get_window_state().get_id();
                let _: NodeId = app.mount(|| -> NodeId {
                    view! {
                        text {
                            { BENCH_CLOSE_LABEL }
                        }
                    }
                });
                let _: Result<FrameStats, PlatformError> = app.step_frame();
                let start: Instant = Instant::now();
                app.dispatch_window_event(WindowEvent::CloseRequested(wid));
                let _: Result<FrameStats, PlatformError> = app.step_frame();
                let did_stop: usize = usize::from(!app.get_running());
                drop(app);
                (did_stop, start.elapsed())
            });
        stopped_count = stopped_count.saturating_add(stopped);
        total_elapsed = total_elapsed.saturating_add(elapsed);
    }
    build_metric(
        BENCH_APP_CLOSE_TEARDOWN_NAME,
        count,
        total_elapsed,
        format!("stopped={stopped_count}"),
    )
}

/// Benchmarks incremental partial-damage software text repainting and verifies zero stale ghost pixels against a fresh full redraw.
///
/// # Arguments
///
/// - `usize` - Number of alternating long/short reactive text update frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame latency, allocation stats, dirty area ratio, and ghost-pixel verification detail.
#[must_use]
pub(crate) fn bench_text_update_damage_repaint(iterations: usize) -> BenchMetric {
    let count: usize = iterations.max(1);
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg
        .set_window(win)
        .set_clear_color(Color::rgb(250, 250, 252));
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let Ok(mut app) = App::new(cfg) else {
        return build_metric(
            BENCH_TEXT_UPDATE_DAMAGE_NAME,
            count,
            Duration::ZERO,
            String::new(),
        );
    };
    app.set_partial_layout_damage(true);
    let label_sig: Signal<String> = Signal::new(BENCH_TEXT_DMG_LONG.to_string());
    let label_for_mount: Signal<String> = label_sig;
    let _: NodeId = app.mount(move || -> NodeId {
        let mut ctx: Context = Context::current();
        let root_style: Style = Style::default()
            .column()
            .width(Length::Number(640.0))
            .height(Length::Number(480.0))
            .padding(Edges::all(12.0))
            .background(Color::rgb(250, 250, 252));
        let root: NodeId = ctx.view(root_style);
        let mut hdr_style: Style = Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Number(28.0));
        let _: &mut TextStyle = hdr_style
            .get_mut_text()
            .set_font_size(16.0)
            .set_color(Color::rgb(17, 24, 39));
        let hdr: NodeId = ctx.text(BENCH_TEXT_DMG_HEADER.to_string(), hdr_style);
        ctx.append(root, hdr);
        let mut dyn_style: Style = Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Number(24.0))
            .background(Color::rgb(250, 250, 252));
        let _: &mut TextStyle = dyn_style
            .get_mut_text()
            .set_font_size(14.0)
            .set_color(Color::rgb(24, 24, 27));
        let dyn_node: NodeId = ctx.reactive_text(dyn_style, move || label_for_mount.get());
        ctx.append(root, dyn_node);
        let mut row_style: Style = Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Number(22.0));
        let _: &mut TextStyle = row_style
            .get_mut_text()
            .set_font_size(12.0)
            .set_color(Color::rgb(71, 85, 105));
        for row_idx in 0..16usize {
            let row_node: NodeId = ctx.text(format!("{BENCH_TEXT_DMG_ROW} #{row_idx}"), row_style);
            ctx.append(root, row_node);
        }
        root
    });
    for _ in 0..2usize {
        let _: Result<FrameStats, PlatformError> = app.step_frame();
    }
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let start: Instant = Instant::now();
    let mut dirty_ratio_sum: f64 = 0.0;
    let mut full_redraws: usize = 0;
    let mut total_shaded: usize = 0;
    for step_idx in 0..count {
        let next_text: &str = if step_idx % 2 == 0 {
            BENCH_TEXT_DMG_SHORT
        } else {
            BENCH_TEXT_DMG_LONG
        };
        let _: bool = label_sig.set(next_text.to_string());
        if let Ok(stats) = app.step_frame() {
            total_shaded = total_shaded.saturating_add(stats.get_pixels_shaded());
        }
        let tele: FrameTelemetry = app.last_frame_telemetry();
        dirty_ratio_sum += f64::from(tele.get_dirty_area_ratio());
        if tele.get_full_redraw_reason() != FullRedrawReason::None {
            full_redraws = full_redraws.saturating_add(1);
        }
    }
    let elapsed: Duration = start.elapsed();
    let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
    drop(alloc_guard);
    let _: bool = label_sig.set(BENCH_TEXT_DMG_SHORT.to_string());
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let ws: WindowState = app.get_window_state();
    let viewport: Size = Size::new(ws.get_logical_width(), ws.get_logical_height());
    let scale: f32 = ws.get_scale_factor().max(0.5);
    let clear_color: Color = app.get_config().get_clear_color();
    let ghost_px: usize = match app.get_renderer().framebuffer() {
        Some(actual_fb) => {
            let phys_w: u32 = actual_fb.get_width();
            let phys_h: u32 = actual_fb.get_height();
            let mut sw_cfg: RenderConfig = app.get_renderer().get_config();
            let _: &mut RenderConfig = sw_cfg
                .set_mode(RenderMode::Software)
                .set_direct_gpu_present(false);
            let font_provider: NativeSystemFont = app
                .get_renderer()
                .get_font_service()
                .get_font_provider()
                .clone();
            let expected_fb: Option<Framebuffer> =
                SystemFontInfo::with_native_text_metrics(false, scale, || {
                    let dl_opt: Option<DisplayList> = app.get_scene().with_read(
                        |tree: &SceneTree| {
                            let mut dl: DisplayList = DisplayList::default();
                            PaintPass::build(tree, viewport, scale, clear_color, &mut dl);
                            Some(dl)
                        },
                        None,
                    );
                    let dl: DisplayList = dl_opt?;
                    let mut sw: SoftwareRenderer =
                        SoftwareRenderer::with_font_provider(phys_w, phys_h, sw_cfg, font_provider);
                    let (_, _): (usize, usize) = sw.render_with_physical_size(
                        &dl,
                        DamageRegion::full(),
                        Some((phys_w, phys_h)),
                    );
                    Some(sw.get_framebuffer().clone())
                });
            match expected_fb {
                Some(ref_fb) => actual_fb
                    .get_pixels()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(ref_fb.get_pixels().as_chunks::<4>().0.iter())
                    .filter(|(left, right): &(&[u8; 4], &[u8; 4])| {
                        left[0].abs_diff(right[0]) > 1
                            || left[1].abs_diff(right[1]) > 1
                            || left[2].abs_diff(right[2]) > 1
                            || left[3].abs_diff(right[3]) > 1
                    })
                    .count(),
                None => usize::MAX,
            }
        }
        None => usize::MAX,
    };
    let mean_dirty: f64 = dirty_ratio_sum / (count as f64);
    build_metric(
        BENCH_TEXT_UPDATE_DAMAGE_NAME,
        count,
        elapsed,
        format!(
            "dirty_ratio={mean_dirty:.4} full_redraws={full_redraws} total_shaded={total_shaded} ghost_px={ghost_px}"
        ),
    )
    .with_allocations(alloc_snap)
}

/// Runs the complete reproducible benchmark and stress-test suite across reactivity, layout, virtual lists, WASM OTA, high-DPI rendering, input, UI, and game physics.
///
/// # Returns
///
/// - `BenchReport` - Aggregated benchmark results.
#[must_use]
pub(crate) fn run_full_benchmark_suite() -> BenchReport {
    run_filtered_benchmark_suite(None)
}

/// Runs the benchmark suite optionally restricted to metrics whose canonical name contains `filter`.
///
/// # Arguments
///
/// - `Option<&str>` - Optional case-sensitive substring filter; `None` executes all 35 benchmarks.
///
/// # Returns
///
/// - `BenchReport` - Aggregated results for all matching benchmarks.
#[must_use]
pub(crate) fn run_filtered_benchmark_suite(filter: Option<&str>) -> BenchReport {
    let entries: [BenchCase; 35] = [
        BenchCase {
            name: BENCH_REACTIVE_NAME,
            runner: || bench_reactive_signals_and_memos(10_000),
        },
        BenchCase {
            name: BENCH_SELECTOR_NAME,
            runner: || bench_selector_o1(10_000),
        },
        BenchCase {
            name: BENCH_LAYOUT_CACHE_NAME,
            runner: || bench_layout_cache(1_000),
        },
        BenchCase {
            name: BENCH_GLYPH_ATLAS_NAME,
            runner: || bench_unicode_glyph_atlas(100),
        },
        BenchCase {
            name: BENCH_SW_FULL_NAME,
            runner: || bench_software_full_redraw(20),
        },
        BenchCase {
            name: BENCH_SW_RASTER_NAME,
            runner: || bench_software_rasterizer(20),
        },
        BenchCase {
            name: BENCH_HW_BATCH_NAME,
            runner: || bench_hardware_gpu_batching(200),
        },
        BenchCase {
            name: BENCH_GAME_PHYSICS_NAME,
            runner: || bench_game_ecs_physics(200),
        },
        BenchCase {
            name: BENCH_GAME_PARTICLES_NAME,
            runner: || bench_game_particles(1_000),
        },
        BenchCase {
            name: BENCH_GAME_3D_RT_NAME,
            runner: || bench_game3d_pbr_bvh_raytrace(BENCH_GAME3D_DEFAULT_ITERS),
        },
        BenchCase {
            name: BENCH_GAME_3D_MAX_RT_NAME,
            runner: || bench_game3d_cinematic_max_rt(BENCH_GAME3D_DEFAULT_ITERS),
        },
        BenchCase {
            name: BENCH_GAME_3D_UE5_DENSE_TSR_NAME,
            runner: || bench_game3d_ue5_dense_city_hiz_tsr(BENCH_GAME3D_DEFAULT_ITERS),
        },
        BenchCase {
            name: BENCH_STRESS_LONG_LIST_NAME,
            runner: || bench_stress_long_list_100k(30),
        },
        BenchCase {
            name: BENCH_STRESS_COMPLEX_LAYOUT_NAME,
            runner: || bench_stress_complex_layout_2000(40),
        },
        BenchCase {
            name: BENCH_STRESS_BULK_REACTIVE_NAME,
            runner: || bench_stress_bulk_reactive_1000(20),
        },
        BenchCase {
            name: BENCH_STRESS_WASM_LOAD_NAME,
            runner: || bench_stress_wasm_dynamic_hotswap(30),
        },
        BenchCase {
            name: BENCH_STRESS_HIDPI_4X_NAME,
            runner: || bench_stress_hidpi_4x_1440x3168(15),
        },
        BenchCase {
            name: BENCH_STRESS_INPUT_HITTEST_NAME,
            runner: || bench_stress_scroll_physics_and_hittest(240),
        },
        BenchCase {
            name: BENCH_SW_ROUNDED_CLIP_NAME,
            runner: || bench_software_rounded_clip_cards(20),
        },
        BenchCase {
            name: BENCH_SW_PRIMITIVES_NAME,
            runner: || bench_software_primitives_image_vec(25),
        },
        BenchCase {
            name: BENCH_SW_PORTAL_ANIM_NAME,
            runner: || bench_software_portal_overlay_anim(30),
        },
        BenchCase {
            name: BENCH_HW_ACTIVE_BATCH_NAME,
            runner: || bench_hardware_active_batching(200),
        },
        BenchCase {
            name: BENCH_FONT_WRAP_CACHE_NAME,
            runner: || bench_font_text_wrap_measure_cache(2_000),
        },
        BenchCase {
            name: BENCH_APP_SMOOTH_SCROLL_NAME,
            runner: || bench_app_smooth_scroll_fractional(240),
        },
        BenchCase {
            name: BENCH_UI_MARKDOWN_MOUNT_NAME,
            runner: || bench_ui_markdown_codeblock_mount(40),
        },
        BenchCase {
            name: BENCH_UI_VIEW_MOUNT_500_NAME,
            runner: || bench_ui_view_macro_mount_500_nodes(50),
        },
        BenchCase {
            name: BENCH_UI_ROUTER_FREEZE_NAME,
            runner: || bench_ui_router_freeze_switch(100),
        },
        BenchCase {
            name: BENCH_UI_DATATABLE_NAME,
            runner: || bench_ui_datatable_filter_select(100),
        },
        BenchCase {
            name: BENCH_UI_ECHART_CLIP_NAME,
            runner: || bench_ui_echart_clipped_render(120),
        },
        BenchCase {
            name: BENCH_UI_TRAILING_CHAT_NAME,
            runner: || bench_ui_input_trailing_and_chat_mount(12),
        },
        BenchCase {
            name: BENCH_UI_ERROR_BOUNDARY_HAPPY_NAME,
            runner: || bench_ui_error_boundary_happy_path(120),
        },
        BenchCase {
            name: BENCH_APP_CLOSE_TEARDOWN_NAME,
            runner: || bench_app_close_teardown(24),
        },
        BenchCase {
            name: BENCH_TEXT_UPDATE_DAMAGE_NAME,
            runner: || bench_text_update_damage_repaint(120),
        },
        BenchCase {
            name: TTFF_BENCH_NAME,
            runner: || bench_cold_start_ttff(TTFF_DEFAULT_ITERS),
        },
        BenchCase {
            name: BENCH_UI_CODEBLOCK_SCROLL_FS_NAME,
            runner: || bench_ui_codeblock_scroll_fullscreen(32),
        },
    ];
    let mut metrics: Vec<BenchMetric> = Vec::with_capacity(entries.len());
    for entry in entries.iter() {
        let selected: bool = filter
            .map(|substr: &str| entry.name.contains(substr))
            .unwrap_or(true);
        if selected {
            metrics.push((entry.runner)());
        }
    }
    BenchReport::new(metrics)
}

/// Builds a deterministic RGBA8 test image buffer for image and sprite-sheet raster benchmarks.
///
/// # Arguments
///
/// - `u32` - Width in pixels.
/// - `u32` - Height in pixels.
/// - `u8` - Constant alpha channel value.
///
/// # Returns
///
/// - `ImageBuffer` - Populated deterministic RGBA8 pixel buffer.
fn build_test_image_buffer(width: u32, height: u32, alpha: u8) -> ImageBuffer {
    let pixel_count: usize = (width as usize).saturating_mul(height as usize);
    let mut pixels: Vec<u8> = Vec::with_capacity(pixel_count.saturating_mul(4));
    for pos_y in 0..height {
        for pos_x in 0..width {
            pixels.push(((pos_x.wrapping_mul(3) + pos_y) & 0xFF) as u8);
            pixels.push(((pos_y.wrapping_mul(3) + pos_x) & 0xFF) as u8);
            pixels.push(((pos_x ^ pos_y).wrapping_mul(5) & 0xFF) as u8);
            pixels.push(alpha);
        }
    }
    ImageBuffer::new(width, height, pixels)
}

/// Formats a `BenchReport` into an aligned terminal summary table.
///
/// # Arguments
///
/// - `&BenchReport` - Completed benchmark report.
///
/// # Returns
///
/// - `String` - Human-readable report table.
#[must_use]
pub(crate) fn format_bench_report(report: &BenchReport) -> String {
    let mut out: String = String::from(REPORT_HEADER);
    for matrix_elems in report.get_metrics().iter() {
        out.push_str(&format!(
            "{:32} iters={:6} avg={:10.1} ns/op  throughput={:10.0} ops/s  allocs={:6.1}/op ({:8.0}B/op)  {}\n",
            matrix_elems.get_name(),
            matrix_elems.get_iterations(),
            matrix_elems.get_ns_per_op(),
            matrix_elems.get_ops_per_sec(),
            matrix_elems.get_allocs_per_op(),
            matrix_elems.get_bytes_per_op(),
            matrix_elems.get_detail()
        ));
    }
    out
}

/// Serializes a `BenchReport` to formatted JSON.
///
/// # Arguments
///
/// - `&BenchReport` - Completed benchmark report.
///
/// # Returns
///
/// - `String` - Pretty-printed JSON string.
#[must_use]
pub(crate) fn report_to_json(report: &BenchReport) -> String {
    to_string_pretty(report).unwrap_or_default()
}

/// Shared rendering benchmark harness executing real filled, stroked, shadowed, and text batches on every measured frame.
///
/// # Arguments
///
/// - `&str` - Benchmark name.
/// - `RenderConfig` - Renderer pipeline configuration.
/// - `usize` - Number of active frames to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured frame telemetry guaranteed to execute non-zero draw batches.
fn bench_render_pipeline(name: &str, render: RenderConfig, iterations: usize) -> BenchMetric {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(render);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        build_metric(name, count, Duration::ZERO, String::new()),
        move |mut app: App| {
            let mut accent_node: NodeId = NodeId::default();
            let _: NodeId = app.mount(|| {
                let column_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(palette.get_background())
                };
                let view_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(10.0))
                    Paint::Radius(Length::Number(5.0))
                    Paint::Background(palette.get_primary())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                };
                let grid_style: Style = style! {
                    Layout::GridColumns(GridTracks::Count(2))
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let column_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Space::Gap(Length::Number(SPACE_XS))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(palette.get_card())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_md()))
                    Paint::Shadow(geometry.get_shadow_md())
                };
                let text_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(palette.get_card_foreground())
                };
                let text_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(11.0))
                    Text::Color(palette.get_muted_foreground())
                };
                view! {
                    column {
                        style: column_style
                        EuvHeader {
                            title: BENCH_TITLE.to_string()
                            subtitle: BENCH_SUBTITLE.to_string()
                            tokens: tokens
                        }
                        view {
                            node_ref: accent_node
                            style: view_style
                        }
                        grid {
                            style: grid_style
                            for idx in 0..4usize {
                                column {
                                    style: column_secondary_style
                                    text {
                                        style: text_style
                                        { format!("{BENCH_TITLE} #{idx}") }
                                    }
                                    text {
                                        style: text_secondary_style
                                        { BENCH_CARD_WRAP_COPY }
                                    }
                                    EuvBadge {
                                        label: BENCH_BADGE.to_string()
                                        tone: EuvTone::Primary
                                        tokens: tokens
                                    }
                                    EuvProgress {
                                        value: 0.72
                                        tokens: tokens
                                    }
                                }
                            }
                        }
                    }
                }
            });
            let wid: WindowId = app.get_window_state().get_id();
            for _ in 0..BENCH_RENDER_WARMUP_FRAMES {
                app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
                let _: Result<FrameStats, PlatformError> = app.step_frame();
            }
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let start: Instant = Instant::now();
            let mut last_hash: u64 = 0;
            let mut last_batches: usize = 0;
            let mut min_batches: usize = usize::MAX;
            let mut total_batches: usize = 0;
            for step in 0..count {
                let next_opacity: f32 = if step % 2 == 0 { 0.85 } else { 1.0 };
                app.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let _: bool =
                            tree.mutate_style(accent_node, |computed_style: &mut Style| {
                                let _: &mut PaintStyle =
                                    computed_style.get_mut_paint().set_opacity(next_opacity);
                            });
                    },
                    (),
                );
                app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
                let stats: FrameStats = app.step_frame().unwrap_or_default();
                last_hash = stats.get_frame_hash();
                last_batches = stats.get_draw_batches();
                min_batches = min_batches.min(last_batches);
                total_batches = total_batches.saturating_add(last_batches);
            }
            let elapsed: Duration = start.elapsed();
            let alloc_snap: AllocationSnapshot = alloc_guard.elapsed_snapshot();
            drop(alloc_guard);
            min_batches = if min_batches != usize::MAX {
                min_batches
            } else {
                0
            };
            assert!(
                last_batches > 0 && min_batches > 0,
                "render benchmark {name} must execute non-zero draw batches (last={last_batches}, min={min_batches})"
            );
            let denom: f64 = count as f64;
            build_metric(
        name,
        count,
        elapsed,
        format!(
            "batches={last_batches} min_batches={min_batches} total_batches={total_batches} allocs={:.1}/f bytes={:.0}B/f hash={last_hash:#018x}",
            (alloc_snap.get_alloc_count() as f64) / denom,
            (alloc_snap.get_bytes_allocated() as f64) / denom,
        ),
    )
    .with_allocations(alloc_snap)
        },
    )
}

/// Constructs a `BenchMetric` from elapsed wall time and iteration count.
///
/// # Arguments
///
/// - `&str` - Metric name.
/// - `usize` - Completed iterations.
/// - `Duration` - Total elapsed time.
/// - `String` - Extra metadata string.
///
/// # Returns
///
/// - `BenchMetric` - Computed timing metric.
fn build_metric(name: &str, iterations: usize, elapsed: Duration, detail: String) -> BenchMetric {
    BenchMetric::from_elapsed(name, iterations, elapsed, detail)
}
