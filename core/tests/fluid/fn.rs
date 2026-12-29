use super::*;

#[test]
fn device_motion_sample_orientation_transforms_and_system_event_signal_pipeline() {
    let upright_0: DeviceMotionSample = DeviceMotionSample::from_device_axes(
        [0.0, -STANDARD_GRAVITY_MPS2, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.25],
        0,
        1_000,
    );
    assert!(upright_0.get_gravity_x().abs() < 1.0e-3);
    assert!((upright_0.get_gravity_y() - STANDARD_GRAVITY_MPS2).abs() < 1.0e-3);
    assert!((upright_0.get_gyro_z() - 1.25).abs() < 1.0e-3);
    assert!(upright_0.get_sensor_active());
    let upright_90: DeviceMotionSample = DeviceMotionSample::from_device_axes(
        [-STANDARD_GRAVITY_MPS2, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -2.0],
        90,
        2_000,
    );
    assert!(upright_90.get_gravity_x().abs() < 1.0e-3);
    assert!((upright_90.get_gravity_y() - STANDARD_GRAVITY_MPS2).abs() < 1.0e-3);
    let upright_180: DeviceMotionSample = DeviceMotionSample::from_device_axes(
        [0.0, STANDARD_GRAVITY_MPS2, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        180,
        3_000,
    );
    assert!(upright_180.get_gravity_x().abs() < 1.0e-3);
    assert!((upright_180.get_gravity_y() - STANDARD_GRAVITY_MPS2).abs() < 1.0e-3);
    let upright_270: DeviceMotionSample = DeviceMotionSample::from_device_axes(
        [STANDARD_GRAVITY_MPS2, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        270,
        4_000,
    );
    assert!(upright_270.get_gravity_x().abs() < 1.0e-3);
    assert!((upright_270.get_gravity_y() - STANDARD_GRAVITY_MPS2).abs() < 1.0e-3);
    let mut norm: SystemEventNormalizer = SystemEventNormalizer::default();
    let noisy: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [f32::NAN, 999.0, f32::INFINITY],
        [-500.0, 2.0, 0.0],
        [0.0, 0.0, 99.0],
        [0.0, 0.0, 0.0],
        5_000,
        true,
    );
    let first_out: Vec<SystemEvent> = norm.normalize(SystemEvent::DeviceMotion(noisy));
    assert_eq!(first_out.len(), 1);
    let second_out: Vec<SystemEvent> = norm.normalize(SystemEvent::DeviceMotion(noisy));
    assert_eq!(second_out.len(), 1);
    if let SystemEvent::DeviceMotion(clean) = first_out[0] {
        assert!(clean.get_gravity_x().is_finite());
        assert!(clean.get_gravity_y() <= 120.0);
        assert!(clean.get_gyro_z() <= 40.0);
    } else {
        panic!("expected DeviceMotion event");
    }
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 240).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let observed_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let obs_clone: Rc<Cell<u32>> = observed_count.clone();
    let _: NodeId = app.mount(move || {
        let _: SystemEventSubscription =
            SystemEventSubscription::on_device_motion(move |_: DeviceMotionSample| {
                obs_clone.set(obs_clone.get() + 1);
            });
        current_context().view(Style::default())
    });
    let tilt_right: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [STANDARD_GRAVITY_MPS2, 0.0, 0.0],
        [1.5, -0.5, 0.0],
        [0.0, 0.0, 2.5],
        [0.0, FRAC_PI_2, 0.0],
        10_000,
        true,
    );
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(tilt_right)));
    assert_eq!(observed_count.get(), 1);
    let sig_val: DeviceMotionSample = app.get_context().device_motion();
    assert!((sig_val.get_gravity_x() - STANDARD_GRAVITY_MPS2).abs() < 1.0e-3);
    assert!(sig_val.get_sensor_active());
    assert!((latest_device_motion().get_gravity_x() - STANDARD_GRAVITY_MPS2).abs() < 1.0e-3);
}

#[test]
fn fluid_hydrostatic_equilibrium_and_volume_conservation_across_all_gravity_orientations() {
    let mut solver: LiquidFluidSolver = LiquidFluidSolver::default();
    let initial_particles: usize = solver.get_particle_count();
    assert!(initial_particles >= 300);
    let width_val: f32 = solver.get_config().get_vessel_width_m();
    let height_val: f32 = solver.get_config().get_vessel_height_m();
    let dt: f32 = 1.0 / 60.0;
    let upright: DeviceMotionSample =
        DeviceMotionSample::from_gravity(0.0, STANDARD_GRAVITY_MPS2, 0.0);
    for _ in 0..75 {
        solver.apply_device_motion(upright, dt);
        solver.step(dt);
    }
    assert_eq!(solver.get_particle_count(), initial_particles);
    assert!(!solver.has_invalid_or_escaped_state());
    let (_, cy_up): (f32, f32) = solver.center_of_mass();
    assert!(
        cy_up > height_val * 0.62,
        "upright COM y={cy_up} expected > {}",
        height_val * 0.62
    );
    let right_90: DeviceMotionSample =
        DeviceMotionSample::from_gravity(STANDARD_GRAVITY_MPS2, 0.0, 0.0);
    for _ in 0..95 {
        solver.apply_device_motion(right_90, dt);
        solver.step(dt);
    }
    assert_eq!(solver.get_particle_count(), initial_particles);
    assert!(!solver.has_invalid_or_escaped_state());
    let (cx_right, _): (f32, f32) = solver.center_of_mass();
    assert!(
        cx_right > width_val * 0.62,
        "right-90 COM x={cx_right} expected > {}",
        width_val * 0.62
    );
    let left_90: DeviceMotionSample =
        DeviceMotionSample::from_gravity(-STANDARD_GRAVITY_MPS2, 0.0, 0.0);
    for _ in 0..105 {
        solver.apply_device_motion(left_90, dt);
        solver.step(dt);
    }
    assert_eq!(solver.get_particle_count(), initial_particles);
    assert!(!solver.has_invalid_or_escaped_state());
    let (cx_left, _): (f32, f32) = solver.center_of_mass();
    assert!(
        cx_left < width_val * 0.38,
        "left-90 COM x={cx_left} expected < {}",
        width_val * 0.38
    );
    let inverted: DeviceMotionSample =
        DeviceMotionSample::from_gravity(0.0, -STANDARD_GRAVITY_MPS2, 0.0);
    for _ in 0..105 {
        solver.apply_device_motion(inverted, dt);
        solver.step(dt);
    }
    assert_eq!(solver.get_particle_count(), initial_particles);
    assert!(!solver.has_invalid_or_escaped_state());
    let (_, cy_inv): (f32, f32) = solver.center_of_mass();
    assert!(
        cy_inv < height_val * 0.38,
        "inverted COM y={cy_inv} expected < {}",
        height_val * 0.38
    );
}

#[test]
fn fluid_rotational_slosh_and_linear_shake_produce_kinetic_energy_and_wave_tilt() {
    let mut solver: LiquidFluidSolver = LiquidFluidSolver::default();
    let dt: f32 = 1.0 / 60.0;
    let calm: DeviceMotionSample =
        DeviceMotionSample::from_gravity(0.0, STANDARD_GRAVITY_MPS2, 0.0);
    for _ in 0..90 {
        solver.apply_device_motion(calm, dt);
        solver.step(dt);
    }
    let calm_ke: f32 = solver.get_kinetic_energy_mj();
    let mut peak_ke: f32 = 0.0;
    let mut peak_wave: f32 = 0.0;
    let mut max_bubbles: usize = 0;
    for step_idx in 0..24 {
        let phase: f32 = (step_idx as f32) * 0.35;
        let sample: DeviceMotionSample = DeviceMotionSample::from_vectors(
            [
                STANDARD_GRAVITY_MPS2 * 0.30 * phase.sin(),
                STANDARD_GRAVITY_MPS2 * 0.95,
                0.0,
            ],
            [18.0 * phase.cos(), -8.0 * phase.sin(), 0.0],
            [0.0, 0.0, 7.5 * phase.cos()],
            [0.0, 0.30 * phase.sin(), 0.0],
            (step_idx as u64) * 16_666_667,
            true,
        );
        solver.apply_device_motion(sample, dt);
        solver.step(dt);
        peak_ke = peak_ke.max(solver.get_kinetic_energy_mj());
        peak_wave = peak_wave.max(solver.get_peak_wave_height_m());
        max_bubbles = max_bubbles.max(solver.get_bubble_count());
    }
    assert!(!solver.has_invalid_or_escaped_state());
    assert!(
        peak_ke > calm_ke + 15.0,
        "expected strong kinetic energy excitation: calm={calm_ke}, peak={peak_ke}"
    );
    assert!(
        peak_wave > 0.002,
        "expected measurable wave crest elevation: peak_wave={peak_wave}"
    );
    assert!(
        max_bubbles > 0,
        "expected energetic slosh to entrain foam/bubbles"
    );
    solver.apply_shake_impulse(20.0, -12.0);
    solver.apply_stir_impulse(0.5, 0.72, 1.4, -0.6);
    solver.step(dt);
    assert!(!solver.has_invalid_or_escaped_state());
}

#[test]
fn fluid_archimedes_buoyancy_lifts_floating_bodies_opposite_gravity() {
    let mut solver: LiquidFluidSolver = LiquidFluidSolver::default();
    let height_val: f32 = solver.get_config().get_vessel_height_m();
    let dt: f32 = 1.0 / 60.0;
    let start_deep_y: f32 = height_val * 0.84;
    solver.get_mut_buoyant_bodies()[0].set_y(start_deep_y);
    solver.get_mut_buoyant_bodies()[0].set_vy(0.0);
    let upright: DeviceMotionSample =
        DeviceMotionSample::from_gravity(0.0, STANDARD_GRAVITY_MPS2, 0.0);
    for _ in 0..110 {
        solver.apply_device_motion(upright, dt);
        solver.step(dt);
    }
    assert!(!solver.has_invalid_or_escaped_state());
    let orb: BuoyantBody = solver.get_buoyant_bodies()[0];
    let ice: BuoyantBody = solver.get_buoyant_bodies()[1];
    assert!(
        orb.get_y() < start_deep_y - height_val * 0.14,
        "buoyant orb failed to rise: start={start_deep_y}, final={}",
        orb.get_y()
    );
    assert!(
        orb.get_submerged_fraction() > 0.05 && orb.get_submerged_fraction() < 0.92,
        "orb should float near free surface: f_sub={}",
        orb.get_submerged_fraction()
    );
    assert!(
        ice.get_y() >= orb.get_y() - 0.005,
        "denser ice cube should sit at or deeper than light orb: orb_y={}, ice_y={}",
        orb.get_y(),
        ice.get_y()
    );
    let right_90: DeviceMotionSample =
        DeviceMotionSample::from_gravity(STANDARD_GRAVITY_MPS2, 0.0, 0.0);
    for _ in 0..120 {
        solver.apply_device_motion(right_90, dt);
        solver.step(dt);
    }
    let (com_x, _): (f32, f32) = solver.center_of_mass();
    let orb_after_rot: BuoyantBody = solver.get_buoyant_bodies()[0];
    assert!(
        orb_after_rot.get_x() < com_x + 0.015,
        "orb should float on upper side opposite +x gravity: orb_x={}, com_x={com_x}",
        orb_after_rot.get_x()
    );
}

#[test]
fn fluid_optical_renderer_refracts_caustics_resizes_and_supports_fullscreen_via_game_host() {
    let mut scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let input: InputState = InputState::default();
    scene.apply_shake_impulse(14.0, -6.0);
    for _ in 0..30 {
        scene.fixed_update(1.0 / 60.0, &input);
    }
    let lease_small: PooledFrameLease = scene.render_to_pooled_frame(360, 480, 1.0).unwrap();
    let stroke_width: usize = lease_small.get_width() as usize;
    let sh: usize = lease_small.get_height() as usize;
    let pixels: &[u8] = lease_small.as_slice();
    assert_eq!(pixels.len(), stroke_width * sh * 4);
    let mut air_blue_sum: u64 = 0;
    let mut air_count: u64 = 0;
    let mut water_blue_sum: u64 = 0;
    let mut water_red_sum: u64 = 0;
    let mut water_count: u64 = 0;
    let mut unique_luma: HashSet<u8> = HashSet::new();
    for pos_y in (sh / 8)..(sh / 4) {
        for pos_x in (stroke_width / 5)..(stroke_width * 4 / 5) {
            let idx: usize = (pos_y * stroke_width + pos_x) * 4;
            assert_eq!(pixels[idx + 3], 255);
            air_blue_sum += pixels[idx + 2] as u64;
            air_count += 1;
        }
    }
    for coord_y in (sh * 5 / 8)..(sh * 7 / 8) {
        for coord_x in (stroke_width / 5)..(stroke_width * 4 / 5) {
            let idx: usize = (coord_y * stroke_width + coord_x) * 4;
            assert_eq!(pixels[idx + 3], 255);
            water_red_sum += pixels[idx] as u64;
            water_blue_sum += pixels[idx + 2] as u64;
            water_count += 1;
            let luma: u8 =
                ((pixels[idx] as u16 + pixels[idx + 1] as u16 + pixels[idx + 2] as u16) / 3) as u8;
            let _: bool = unique_luma.insert(luma);
        }
    }
    let air_blue_avg: f32 = (air_blue_sum as f32) / (air_count.max(1) as f32);
    let water_blue_avg: f32 = (water_blue_sum as f32) / (water_count.max(1) as f32);
    let water_red_avg: f32 = (water_red_sum as f32) / (water_count.max(1) as f32);
    assert!(
        water_blue_avg > air_blue_avg + 14.0,
        "water should show rich aqua/sapphire Beer-Lambert tint vs air: water_b={water_blue_avg}, air_b={air_blue_avg}"
    );
    assert!(
        water_blue_avg > water_red_avg + 20.0,
        "Beer-Lambert red absorption must make blue dominate red in water: b={water_blue_avg}, r={water_red_avg}"
    );
    assert!(
        unique_luma.len() > 24,
        "water should have rich refracted/caustic/specular shading variation, got {} unique lumas",
        unique_luma.len()
    );
    lease_small.release_now();
    let lease_full: PooledFrameLease = scene.render_to_pooled_frame(1440, 900, 1.0).unwrap();
    assert!(lease_full.get_width() >= 320 && lease_full.get_height() >= 200);
    assert_eq!(
        lease_full.as_slice().len(),
        (lease_full.get_width() as usize) * (lease_full.get_height() as usize) * 4
    );
    lease_full.release_now();
    let lease_portrait: PooledFrameLease = scene.render_to_pooled_frame(360, 480, 0.5).unwrap();
    assert!(lease_portrait.get_height() > lease_portrait.get_width());
    lease_portrait.release_now();
    scene.set_fill_ratio(0.65);
    scene.set_viscosity(1.8);
    scene.set_surface_tension(1.4);
    scene.set_buoyant_bodies_enabled(false);
    assert_eq!(scene.stats().get_buoyant_body_count(), 0);
    scene.set_buoyant_bodies_enabled(true);
    assert_eq!(scene.stats().get_buoyant_body_count(), 2);
    scene.rotate_container_by(0.45);
    scene.set_virtual_tilt(0.35, 0.15);
    scene.reset_water();
    assert!(!scene.has_invalid_or_escaped_state());
    let host: GameEngineHost = GameEngineHost::new(scene.clone(), 1.0 / 60.0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let host_mount: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        host_mount.mount_viewport(
            Style::default()
                .width(Length::Number(640.0))
                .height(Length::Number(400.0)),
        )
    });
    app.attach_game_host(host);
    let frame_stats: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(frame_stats.get_pixels_shaded() > 0);
    let live: GyroLiquidStats = scene.stats();
    assert!(live.get_render_width() > 0 && live.get_render_height() > 0);
    assert!(live.get_particle_count() >= 300);
}

#[test]
fn fluid_steady_state_performance_and_stability() {
    let mut scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let input: InputState = InputState::default();
    scene.apply_shake_impulse(12.0, -5.0);
    for _ in 0..8 {
        scene.fixed_update(1.0 / 60.0, &input);
        if let Some(lease) = scene.render_to_pooled_frame(640, 400, 1.0) {
            lease.release_now();
        }
    }
    let mut total_sim_ms: f32 = 0.0;
    let mut total_render_ms: f32 = 0.0;
    let frames: u32 = 24;
    for _ in 0..frames {
        scene.fixed_update(1.0 / 60.0, &input);
        if let Some(lease) = scene.render_to_pooled_frame(640, 400, 1.0) {
            lease.release_now();
        }
        let node_style: GyroLiquidStats = scene.stats();
        total_sim_ms += node_style.get_sim_time_ms();
        total_render_ms += node_style.get_render_time_ms();
    }
    let avg_sim_ms: f32 = total_sim_ms / (frames as f32);
    let avg_render_ms: f32 = total_render_ms / (frames as f32);
    assert!(!scene.has_invalid_or_escaped_state());
    assert!(avg_sim_ms.is_finite() && avg_sim_ms >= 0.0);
    assert!(avg_render_ms.is_finite() && avg_render_ms >= 0.0);
    assert!(scene.stats().get_render_width() <= FLUID_RENDER_MAX_DIM);
}

#[test]
fn fluid_optical_renderer_scales_crisply_on_hidpi_viewports() {
    let (hi_w, hi_h): (u32, u32) = LiquidOpticalRenderer::resolve_render_dimensions(1920, 1080);
    assert!(hi_w > 640 && hi_w <= FLUID_RENDER_MAX_DIM, "hi_w={hi_w}");
    assert!(hi_h > 360 && hi_h <= FLUID_RENDER_MAX_DIM, "hi_h={hi_h}");
    let mut scene_1x: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let mut dl_1x: DisplayList = DisplayList::default();
    dl_1x.reset(Size::new(360.0, 300.0), 1.0);
    let mut ctx_1x: GameRenderContext<'_> =
        GameRenderContext::new(Rect::new(0.0, 0.0, 360.0, 300.0), &mut dl_1x);
    assert!((ctx_1x.scale_factor() - 1.0).abs() < 0.001);
    scene_1x.render(1.0, &mut ctx_1x);
    let w_1x: u32 = scene_1x.stats().get_render_width();
    let mut scene_3x: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let mut dl_3x: DisplayList = DisplayList::default();
    dl_3x.reset(Size::new(360.0, 300.0), 3.0);
    let mut ctx_3x: GameRenderContext<'_> =
        GameRenderContext::new(Rect::new(0.0, 0.0, 360.0, 300.0), &mut dl_3x);
    assert!((ctx_3x.scale_factor() - 3.0).abs() < 0.001);
    scene_3x.render(1.0, &mut ctx_3x);
    let w_3x: u32 = scene_3x.stats().get_render_width();
    assert!(w_3x > w_1x, "expected 3x render width {w_3x} > 1x {w_1x}");
}

#[test]
fn fluid_ocean_renders_blazing_sun_glitter_and_origami_paper_boat() {
    let mut scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let input: InputState = InputState::default();
    for _ in 0..20_usize {
        scene.fixed_update(1.0 / 60.0, &input);
    }
    let lease: PooledFrameLease = scene
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("ocean scene frame");
    let rw: usize = lease.get_width() as usize;
    let rh: usize = lease.get_height() as usize;
    let pixels: &[u8] = lease.as_slice();
    let mut sun_peak_luma: u8 = 0;
    for py in (rh * 36 / 100)..(rh * 56 / 100) {
        for px in (rw * 32 / 100)..(rw * 48 / 100) {
            let idx: usize = (py * rw + px) * 4;
            let luma: u8 = ((pixels[idx] as u16 * 77
                + pixels[idx + 1] as u16 * 150
                + pixels[idx + 2] as u16 * 29)
                >> 8) as u8;
            if luma > sun_peak_luma {
                sun_peak_luma = luma;
            }
        }
    }
    let mut glitter_pixels: usize = 0;
    for py in (rh * 58 / 100)..(rh * 95 / 100) {
        for px in (rw * 25 / 100)..(rw * 55 / 100) {
            let idx: usize = (py * rw + px) * 4;
            let luma: u16 = (pixels[idx] as u16 * 77
                + pixels[idx + 1] as u16 * 150
                + pixels[idx + 2] as u16 * 29)
                >> 8;
            if luma >= 205 {
                glitter_pixels += 1;
            }
        }
    }
    let mut boat_paper_pixels: usize = 0;
    for py in (rh * 48 / 100)..(rh * 76 / 100) {
        for px in (rw * 50 / 100)..(rw * 82 / 100) {
            let idx: usize = (py * rw + px) * 4;
            let r_ch: u8 = pixels[idx];
            let g_ch: u8 = pixels[idx + 1];
            let b_ch: u8 = pixels[idx + 2];
            if r_ch >= 145 && g_ch >= 140 && b_ch >= 130 && r_ch >= b_ch {
                boat_paper_pixels += 1;
            }
        }
    }
    lease.release_now();
    assert!(
        sun_peak_luma >= 235,
        "expected bright sunset sun peak, got {sun_peak_luma}"
    );
    assert!(
        glitter_pixels >= 80,
        "expected sparkling sun glitter ribbons, got {glitter_pixels}"
    );
    assert!(
        boat_paper_pixels >= 400,
        "expected visible 3D origami paper boat, got {boat_paper_pixels}"
    );
}

#[test]
fn fluid_ocean_eliminates_border_flicker_horizon_aliasing_and_rectangular_sun_glare() {
    for shader in [
        WGSL_UI_SHADER,
        MSL_UI_SHADER,
        GLSL_ES3_UI_FRAGMENT_SHADER,
        HLSL_UI_SHADER,
    ] {
        assert!(shader.contains("half_px"));
        assert!(shader.contains("ext_cov"));
    }
    assert!(MSL_GPU_SCENE_SHADER.contains("374761393u"));
    assert!(MSL_GPU_SCENE_SHADER.contains("px_span_z"));
    assert!(MSL_GPU_SCENE_SHADER.contains("px_span_x"));
    assert!(MSL_GPU_SCENE_SHADER.contains("-0.5 * nyq * nyq"));
    assert!(MSL_GPU_SCENE_SHADER.contains("normal_var"));
    assert!(MSL_GPU_SCENE_SHADER.contains("ndf1"));
    assert!(MSL_GPU_SCENE_SHADER.contains("ndf2"));
    assert!(MSL_GPU_SCENE_SHADER.contains("horiz_clear"));
    assert!(MSL_GPU_SCENE_SHADER.contains("128.0 / 255.0"));
    assert!(MSL_GPU_SCENE_SHADER.contains("edge_win"));
    assert!(!MSL_GPU_SCENE_SHADER.contains("sdot > 0.988"));
    assert!(!MSL_GPU_SCENE_SHADER.contains("horiz_fog > 0.01"));
    let mut has_pos_dx: bool = false;
    let mut has_neg_dx: bool = false;
    let mut has_pos_dz: bool = false;
    let mut has_neg_dz: bool = false;
    for wave in OCEAN_WAVE_SPECTRUM.iter() {
        if wave[0] > 0.1 {
            has_pos_dx = true;
        }
        if wave[0] < -0.1 {
            has_neg_dx = true;
        }
        if wave[1] > 0.1 {
            has_pos_dz = true;
        }
        if wave[1] < -0.1 {
            has_neg_dz = true;
        }
    }
    assert!(has_pos_dx && has_neg_dx && has_pos_dz && has_neg_dz);
    let mut solver: LiquidFluidSolver = LiquidFluidSolver::default();
    solver.apply_shake_impulse(16.0, -9.0);
    for _ in 0..24_usize {
        solver.step(1.0 / 60.0);
    }
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    solver.capture_snapshot_into(&mut snap);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut gpu_pass: GpuOceanScenePass = GpuOceanScenePass::default();
    renderer.build_gpu_ocean_pass_into(&snap, 1280, 720, &mut gpu_pass);
    let wake_w: usize = gpu_pass.get_wake_width() as usize;
    let wake_h: usize = gpu_pass.get_wake_height() as usize;
    let wake_rgba: &[u8] = gpu_pass.get_wake_rgba8().as_slice();
    assert_eq!(wake_rgba.len(), wake_w * wake_h * 4);
    for wy in 0..wake_h {
        for wx in 0..wake_w {
            if wx == 0 || wx + 1 == wake_w || wy == 0 || wy + 1 == wake_h {
                let idx: usize = (wy * wake_w + wx) * 4;
                assert_eq!(wake_rgba[idx], 128);
                assert_eq!(wake_rgba[idx + 1], 128);
                assert_eq!(wake_rgba[idx + 2], 0);
            }
        }
    }
    let mut scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let input: InputState = InputState::default();
    for _ in 0..15_usize {
        scene.fixed_update(1.0 / 60.0, &input);
    }
    let lease_a: PooledFrameLease = scene
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("ocean frame a");
    let rw: usize = lease_a.get_width() as usize;
    let rh: usize = lease_a.get_height() as usize;
    let frame_a: Vec<u8> = lease_a.as_slice().to_vec();
    lease_a.release_now();
    scene.fixed_update(1.0 / 60.0, &input);
    let lease_b: PooledFrameLease = scene
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("ocean frame b");
    let frame_b: &[u8] = lease_b.as_slice();
    let mut top_border_max_delta: u8 = 0;
    for py in 0..4_usize {
        for px in 0..rw {
            let idx: usize = (py * rw + px) * 4;
            for ch in 0..3_usize {
                let diff: u8 = frame_a[idx + ch].abs_diff(frame_b[idx + ch]);
                if diff > top_border_max_delta {
                    top_border_max_delta = diff;
                }
            }
        }
    }
    let hy: usize = ((rh as f32) * 0.545) as usize;
    let mut d2y_sum: f64 = 0.0;
    let mut d2y_cnt: usize = 0;
    for py in (hy + 2)..(hy + 22).min(rh.saturating_sub(2)) {
        for px in (rw / 5)..(rw * 4 / 5) {
            let i0: usize = ((py - 1) * rw + px) * 4;
            let i1: usize = (py * rw + px) * 4;
            let i2: usize = ((py + 1) * rw + px) * 4;
            let l0: f64 = 0.2126 * (frame_b[i0] as f64)
                + 0.7152 * (frame_b[i0 + 1] as f64)
                + 0.0722 * (frame_b[i0 + 2] as f64);
            let l1: f64 = 0.2126 * (frame_b[i1] as f64)
                + 0.7152 * (frame_b[i1 + 1] as f64)
                + 0.0722 * (frame_b[i1 + 2] as f64);
            let l2: f64 = 0.2126 * (frame_b[i2] as f64)
                + 0.7152 * (frame_b[i2 + 1] as f64)
                + 0.0722 * (frame_b[i2 + 2] as f64);
            d2y_sum += (l2 - 2.0 * l1 + l0).abs();
            d2y_cnt += 1;
        }
    }
    lease_b.release_now();
    let d2y_mean: f64 = d2y_sum / (d2y_cnt.max(1) as f64);
    assert!(
        top_border_max_delta <= 4,
        "expected flicker-free top border, got max delta {top_border_max_delta}"
    );
    assert!(
        d2y_mean < 4.5,
        "expected smooth anti-aliased far horizon, got mean |d2y|={d2y_mean:.3}"
    );
}

#[test]
fn fluid_origami_boat_watertight_geometry_and_per_pixel_depth_occlusion() {
    assert_eq!(BOAT_VERT_COUNT, 15);
    assert_eq!(BOAT_TRI_COUNT, 20);
    assert_eq!(BUOY_TRI_COUNT, 88);
    let mut solver: LiquidFluidSolver = LiquidFluidSolver::default();
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut gpu_pass: GpuOceanScenePass = GpuOceanScenePass::default();
    let near_m: f32 = BOAT_DEPTH_NEAR_M;
    let far_m: f32 = BOAT_DEPTH_FAR_M;
    let depth_scale: f32 = far_m / (far_m - near_m);
    let viewports: [(u32, u32); 2] = [(1280, 720), (390, 844)];
    let mut steady_capacity: usize = 0;
    for (pose_idx, &(vw, vh)) in viewports.iter().enumerate() {
        for tilt_step in 0..4_usize {
            let tilt_gx: f32 = ((tilt_step as f32) - 1.5) * 2.4;
            solver.set_gravity_x(tilt_gx);
            solver.set_gravity_y(STANDARD_GRAVITY_MPS2);
            for _ in 0..10_usize {
                solver.step(1.0 / 60.0);
            }
            solver.capture_snapshot_into(&mut snap);
            renderer.build_gpu_ocean_pass_into(&snap, vw, vh, &mut gpu_pass);
            let verts: &[GpuOceanBoatVertex] = gpu_pass.get_boat_vertices().as_slice();
            let expected_max_verts: usize = (BOAT_TRI_COUNT + BUOY_TRI_COUNT) * 3;
            assert!(
                verts.len().is_multiple_of(3)
                    && verts.len() >= BOAT_TRI_COUNT * 3
                    && verts.len() <= expected_max_verts
            );
            if pose_idx == 0 && tilt_step == 0 {
                steady_capacity = gpu_pass.get_boat_vertices().capacity();
            } else {
                assert_eq!(
                    gpu_pass.get_boat_vertices().capacity(),
                    steady_capacity,
                    "steady-state ocean boat/buoy vertex upload must not reallocate"
                );
            }
            for vert in verts.iter() {
                let ndc: [f32; 4] = vert.get_pos_ndc();
                assert!(ndc[0].is_finite() && ndc[1].is_finite());
                assert!(ndc[2].is_finite() && ndc[3].is_finite());
                assert!(ndc[3] >= near_m, "vertex depth w must stay >= near plane");
                assert!(
                    ndc[2] > 0.0 && ndc[2] < 1.0,
                    "encoded clip depth z must lie in (0, 1)"
                );
                let expected_z: f32 = (depth_scale * (1.0 - near_m / ndc[3])).clamp(0.001, 0.999);
                assert!(
                    (ndc[2] - expected_z).abs() < 1.0e-3,
                    "perspective depth z mismatch: got {}, expected {}",
                    ndc[2],
                    expected_z
                );
            }
            let boat_vert_limit: usize = verts.len().min(BOAT_TRI_COUNT * 3);
            let boat_tri_avail: usize = boat_vert_limit / 3;
            let boat_verts: &[GpuOceanBoatVertex] = &verts[..boat_vert_limit];
            let mut min_x: f32 = f32::INFINITY;
            let mut max_x: f32 = f32::NEG_INFINITY;
            let mut min_y: f32 = f32::INFINITY;
            let mut max_y: f32 = f32::NEG_INFINITY;
            for vert in boat_verts.iter() {
                let p: [f32; 4] = vert.get_pos_ndc();
                min_x = min_x.min(p[0]);
                max_x = max_x.max(p[0]);
                min_y = min_y.min(p[1]);
                max_y = max_y.max(p[1]);
            }
            let mut overlap_checked: usize = 0;
            let grid: usize = 48;
            for gy in 0..grid {
                let py: f32 = min_y + (max_y - min_y) * (((gy as f32) + 0.5) / (grid as f32));
                for gx in 0..grid {
                    let px: f32 = min_x + (max_x - min_x) * (((gx as f32) + 0.5) / (grid as f32));
                    let mut best_front_hull_z: f32 = f32::INFINITY;
                    let mut best_interior_z: f32 = f32::INFINITY;
                    for tri_idx in 0..boat_tri_avail {
                        let v0: [f32; 4] = boat_verts[tri_idx * 3].get_pos_ndc();
                        let v1: [f32; 4] = boat_verts[tri_idx * 3 + 1].get_pos_ndc();
                        let v2: [f32; 4] = boat_verts[tri_idx * 3 + 2].get_pos_ndc();
                        let area: f32 =
                            (v1[0] - v0[0]) * (v2[1] - v0[1]) - (v1[1] - v0[1]) * (v2[0] - v0[0]);
                        if area.abs() < 1.0e-7 {
                            continue;
                        }
                        let inv_a: f32 = 1.0 / area;
                        let b0: f32 =
                            ((v1[0] - px) * (v2[1] - py) - (v1[1] - py) * (v2[0] - px)) * inv_a;
                        let b1: f32 =
                            ((v2[0] - px) * (v0[1] - py) - (v2[1] - py) * (v0[0] - px)) * inv_a;
                        let b2: f32 = 1.0 - b0 - b1;
                        let min_bary: f32 = b0.min(b1).min(b2);
                        if min_bary < 0.002 {
                            continue;
                        }
                        let inv_w: f32 = b0 / v0[3] + b1 / v1[3] + b2 / v2[3];
                        let z_over_w: f32 =
                            (b0 * v0[2] / v0[3] + b1 * v1[2] / v1[3] + b2 * v2[2] / v2[3])
                                / inv_w.max(1.0e-6);
                        if (12..16).contains(&tri_idx) {
                            best_front_hull_z = best_front_hull_z.min(z_over_w);
                        } else if tri_idx < 12 {
                            best_interior_z = best_interior_z.min(z_over_w);
                        }
                    }
                    if best_front_hull_z.is_finite() && best_interior_z.is_finite() {
                        overlap_checked += 1;
                        assert!(
                            best_front_hull_z < best_interior_z,
                            "outer front hull depth {best_front_hull_z} must occlude inner cavity/sail depth {best_interior_z}"
                        );
                    }
                }
            }
            assert!(
                overlap_checked >= 20,
                "expected substantial front-hull/interior overlap region, got {overlap_checked}"
            );
        }
    }
}

#[test]
fn fluid_ocean_realism_and_coastal_horizon_parity_across_all_gpu_backends() {
    let glsl_shared: &str = include_str!("../../src/platform/backend/const.rs");
    let android_const: &str = include_str!("../../src/platform/android/const.rs");
    let windows_shader: &str = include_str!("../../src/platform/windows/const.rs");
    let metal_fn: &str = include_str!("../../src/render/gpu/fn.rs");
    let web_fn: &str = include_str!("../../src/platform/web/fn.rs");
    let linux_fn: &str = include_str!("../../src/platform/linux/fn.rs");
    let windows_fn: &str = include_str!("../../src/platform/windows/fn.rs");
    for &(name, alias_src) in [
        ("webgl2", web_fn),
        ("linux_gles3", linux_fn),
        ("android_gles3", android_const),
    ]
    .iter()
    {
        assert!(
            alias_src.contains("GLSL_ES3_SCENE_OCEAN_FRAG")
                && alias_src.contains("GLSL_ES3_SCENE_BOAT_VERT"),
            "{name} must bind canonical GLSL ES 3.00 ocean and boat shaders"
        );
    }
    let required_ocean_tokens: [&str; 18] = [
        "euv_coastal_island_h",
        "euv_ocean_swell_h",
        "euv_coastal_horizon",
        "sss_axis",
        "cloud_sun_vis",
        "kelvin_arms",
        "bow_curl",
        "buoy_xz",
        "374761393u",
        "-0.5 * nyq * nyq",
        "px_span_z",
        "px_span_x",
        "normal_var",
        "ndf1",
        "ndf2",
        "horiz_clear",
        "128.0 / 255.0",
        "edge_win",
    ];
    let backend_shaders: [(&str, &str); 3] = [
        ("metal", MSL_GPU_SCENE_SHADER),
        ("glsl_es300_shared", glsl_shared),
        ("windows_hlsl", windows_shader),
    ];
    for &(name, src) in backend_shaders.iter() {
        for &tok in required_ocean_tokens.iter() {
            assert!(
                src.contains(tok),
                "{name} ocean shader missing required token {tok}"
            );
        }
        assert!(
            !src.contains("sdot > 0.988"),
            "{name} reintroduced sdot > 0.988"
        );
        assert!(
            !src.contains("horiz_fog > 0.01"),
            "{name} reintroduced horiz_fog > 0.01"
        );
    }
    assert!(MSL_GPU_SCENE_SHADER.contains("v.pos_ndc.z * w, w"));
    assert!(glsl_shared.contains("(a_pos_ndc.z * 2.0 - 1.0) * w, w"));
    assert!(windows_shader.contains("v.pos_ndc.z * w, w"));
    assert!(metal_fn.contains("MTL_PIXEL_FORMAT_DEPTH32_FLOAT"));
    assert!(web_fn.contains("DEPTH_TEST"));
    assert!(linux_fn.contains("GL_DEPTH_TEST"));
    assert!(windows_fn.contains("depth_on_state"));
    let (sun_far_h, sun_near_h): (f32, f32) = eval_coastal_island_profile_filtered(-0.18, 0.0);
    assert!(sun_far_h < 0.025 && sun_near_h < 0.012);
    let (_, left_headland): (f32, f32) = eval_coastal_island_profile_filtered(-0.48, 0.0);
    let (_, right_headland): (f32, f32) = eval_coastal_island_profile_filtered(0.24, 0.0);
    let (_, lighthouse_bluff): (f32, f32) = eval_coastal_island_profile_filtered(0.165, 0.0);
    assert!(left_headland > 0.020);
    assert!(right_headland > 0.025);
    assert!(lighthouse_bluff > 0.020);
}

#[test]
fn fluid_snapshot_interpolation_smoothly_blends_continuous_bubbles_and_guards_recycled_slots() {
    let mut prev: FluidSimSnapshot = FluidSimSnapshot::default();
    let mut next: FluidSimSnapshot = FluidSimSnapshot::default();
    prev.set_vessel_width_m(0.10)
        .set_vessel_height_m(0.18)
        .set_particle_count(1)
        .set_bubble_count(2);
    next.set_vessel_width_m(0.10)
        .set_vessel_height_m(0.18)
        .set_particle_count(1)
        .set_bubble_count(2);
    let mut b0_prev: FluidBubble = FluidBubble::default();
    b0_prev
        .set_x(0.040)
        .set_y(0.120)
        .set_vx(0.01)
        .set_vy(-0.08)
        .set_radius(0.002)
        .set_age(0.10)
        .set_lifetime(1.0);
    let mut b0_next: FluidBubble = b0_prev;
    b0_next.set_x(0.044).set_y(0.112).set_age(0.12);
    let mut b1_prev: FluidBubble = FluidBubble::default();
    b1_prev
        .set_x(0.010)
        .set_y(0.150)
        .set_age(0.95)
        .set_lifetime(1.0);
    let mut b1_next: FluidBubble = FluidBubble::default();
    b1_next
        .set_x(0.085)
        .set_y(0.025)
        .set_age(0.01)
        .set_lifetime(1.0);
    prev.get_mut_bubbles()[0] = b0_prev;
    prev.get_mut_bubbles()[1] = b1_prev;
    next.get_mut_bubbles()[0] = b0_next;
    next.get_mut_bubbles()[1] = b1_next;
    let mut out: FluidSimSnapshot = FluidSimSnapshot::default();
    prev.interpolate_into(&next, 0.5, &mut out);
    assert!((out.get_bubbles()[0].get_x() - 0.042).abs() < 1.0e-5);
    assert!((out.get_bubbles()[0].get_y() - 0.116).abs() < 1.0e-5);
    assert!((out.get_bubbles()[0].get_age() - 0.11).abs() < 1.0e-5);
    assert!((out.get_bubbles()[1].get_x() - 0.085).abs() < 1.0e-5);
    assert!((out.get_bubbles()[1].get_y() - 0.025).abs() < 1.0e-5);
}

#[test]
fn fluid_water_eliminates_flashing_white_lines_and_enables_fast_gpu_and_wake_caching() {
    let windows_shader: &str = include_str!("../../src/platform/windows/const.rs");
    let metal_ocean_idx: usize = MSL_GPU_SCENE_SHADER
        .find("euv_scene_ocean_frag")
        .expect("metal ocean fragment shader must exist");
    let metal_ocean_end: usize = MSL_GPU_SCENE_SHADER
        .find("euv_scene_boat_vert")
        .expect("metal boat vertex shader must exist");
    let metal_ocean_body: &str = &MSL_GPU_SCENE_SHADER[metal_ocean_idx..metal_ocean_end];
    let glsl_ocean_body: &str = GLSL_ES3_SCENE_OCEAN_FRAG;
    let hlsl_ocean_idx: usize = windows_shader
        .find("float4 OceanPS")
        .expect("hlsl ocean pixel shader must exist");
    let hlsl_ocean_end: usize = windows_shader
        .find("HLSL_SCENE_BOAT_SHADER")
        .expect("hlsl boat shader marker must exist");
    let hlsl_ocean_body: &str = &windows_shader[hlsl_ocean_idx..hlsl_ocean_end];
    assert!(MSL_GPU_SCENE_SHADER.contains("euv_scene_ocean_sky_bake_frag"));
    assert!(MSL_GPU_SCENE_SHADER.contains("euv_sample_sky_lut"));
    assert!(MSL_GPU_SCENE_SHADER.contains("isfinite(hdr)"));
    assert!(metal_ocean_body.contains("wake_tex.sample(s_lin, wake_uv, level(0.0))"));
    assert!(glsl_ocean_body.contains("textureLod(u_wake_tex, wake_uv, 0.0)"));
    assert!(hlsl_ocean_body.contains("WakeTex.SampleLevel(LinearSampler, wake_uv, 0.0)"));
    assert!(!metal_ocean_body.contains("dfdx(norm)"));
    assert!(!metal_ocean_body.contains("dfdy(norm)"));
    assert!(!glsl_ocean_body.contains("dFdx(norm)"));
    assert!(!glsl_ocean_body.contains("dFdy(norm)"));
    assert!(!hlsl_ocean_body.contains("ddx(norm)"));
    assert!(!hlsl_ocean_body.contains("ddy(norm)"));
    for &(name, src) in [
        ("metal", metal_ocean_body),
        ("glsl", glsl_ocean_body),
        ("hlsl", hlsl_ocean_body),
    ]
    .iter()
    {
        assert!(
            src.contains("p_fade2"),
            "{name} missing smooth p_fade2 parallax blend"
        );
        assert!(
            src.contains("grazing_mask"),
            "{name} missing grazing_mask white-line guard"
        );
        assert!(
            src.contains("raw_ndv"),
            "{name} missing raw_ndv back-facing crest guard"
        );
        assert!(
            src.contains("curv * curv"),
            "{name} missing analytical wave curvature variance"
        );
        assert!(
            src.contains("tail_rms") || src.contains("EUV_OCEAN_TAIL_RMS"),
            "{name} missing early Nyquist tail_rms break"
        );
        assert!(
            !src.contains("sign(ky)"),
            "{name} still uses discontinuous sign(ky) in Kelvin wake"
        );
    }
    let mut sim: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    for _ in 0..30usize {
        sim.step(1.0 / 60.0);
    }
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    sim.capture_snapshot_into(&mut snap);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut gpu_pass: GpuOceanScenePass = GpuOceanScenePass::default();
    renderer.build_gpu_ocean_pass_into(&snap, 640, 360, &mut gpu_pass);
    assert_eq!(gpu_pass.get_wake_rgba8().len(), 96 * 72 * 4);
    assert_eq!(gpu_pass.get_wake_rgba8()[0], 128);
    assert_eq!(gpu_pass.get_wake_rgba8()[1], 128);
    assert_eq!(gpu_pass.get_wake_rgba8()[2], 0);
    assert_eq!(gpu_pass.get_wake_rgba8()[3], 255);
    let first_verts: usize = gpu_pass.get_boat_vertices().len();
    assert!(first_verts > 0);
    renderer.build_gpu_ocean_pass_into(&snap, 640, 360, &mut gpu_pass);
    assert_eq!(gpu_pass.get_wake_rgba8()[0], 128);
    assert_eq!(gpu_pass.get_boat_vertices().len(), first_verts);
    let mut frame: Vec<u8> = Vec::new();
    let (rw, rh): (u32, u32) = renderer.render_snapshot_into_vec(&snap, 320, 180, &mut frame);
    assert_eq!((rw, rh), (320, 180));
    let mut max_row_jump: f32 = 0.0;
    let horizon_row: usize = ((rh as f32) * 0.58) as usize;
    let bottom_row: usize = (rh as usize).saturating_sub(4);
    for y in horizon_row..bottom_row {
        let mut luma_a: f32 = 0.0;
        let mut luma_b: f32 = 0.0;
        let mut count: f32 = 0.0;
        for x in 40..((rw as usize).saturating_sub(40)) {
            let i0: usize = (y * (rw as usize) + x) * 4;
            let i1: usize = ((y + 1) * (rw as usize) + x) * 4;
            luma_a += f32::from(frame[i0]) * 0.2126
                + f32::from(frame[i0 + 1]) * 0.7152
                + f32::from(frame[i0 + 2]) * 0.0722;
            luma_b += f32::from(frame[i1]) * 0.2126
                + f32::from(frame[i1 + 1]) * 0.7152
                + f32::from(frame[i1 + 2]) * 0.0722;
            count += 1.0;
        }
        let row_diff: f32 = ((luma_a - luma_b) / count.max(1.0)).abs();
        max_row_jump = max_row_jump.max(row_diff);
    }
    assert!(
        max_row_jump < 18.0,
        "ocean scanlines must stay smooth with zero horizontal discontinuity jumps, got {max_row_jump:.2}"
    );
}

#[test]
fn fluid_water3d_distant_horizon_and_tilted_waterline_eliminate_jaggies_and_seam_cliffs() {
    let mut sim: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    for _ in 0..20usize {
        sim.step(1.0 / 60.0);
    }
    let mut snap_level: FluidSimSnapshot = FluidSimSnapshot::default();
    sim.capture_snapshot_into(&mut snap_level);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let w: u32 = 640;
    let h: u32 = 360;
    let mut level_fb: Vec<u8> = Vec::new();
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap_level, w, h, &mut level_fb);
    let w_usize: usize = w as usize;
    let h_usize: usize = h as usize;
    let luma_at = move |buf: &[u8], px: usize, py: usize| -> f32 {
        let off: usize = (py * w_usize + px) * 4;
        f32::from(buf[off]) * 0.2126
            + f32::from(buf[off + 1]) * 0.7152
            + f32::from(buf[off + 2]) * 0.0722
    };
    let hor_y: usize = ((h as f32) * 0.545).round() as usize;
    let mut max_seam_jump: f32 = 0.0;
    for px in 8..(w_usize - 8) {
        let above: f32 = luma_at(&level_fb, px, hor_y.saturating_sub(1));
        let on_line: f32 = luma_at(&level_fb, px, hor_y);
        let below: f32 = luma_at(&level_fb, px, (hor_y + 1).min(h_usize - 1));
        max_seam_jump = max_seam_jump
            .max((above - on_line).abs())
            .max((on_line - below).abs());
    }
    assert!(
        max_seam_jump < 20.0,
        "level horizon seam must dissolve smoothly without hard island/waterline cliff, got max_seam_jump={max_seam_jump:.2}"
    );
    let mut snap_tilted: FluidSimSnapshot = snap_level.clone();
    snap_tilted.set_gravity_x(1.37).set_gravity_y(9.71);
    let mut tilted_renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut tilted_fb: Vec<u8> = Vec::new();
    let _: (u32, u32) =
        tilted_renderer.render_snapshot_into_vec(&snap_tilted, w, h, &mut tilted_fb);
    let aspect: f32 = (w as f32) / (h as f32);
    let roll_tan: f32 = snap_tilted
        .get_gravity_x()
        .atan2(snap_tilted.get_gravity_y())
        .tan();
    let mut stair_spikes: usize = 0;
    let mut first_spike: (usize, usize, f32, f32, f32) = (0, 0, 0.0, 0.0, 0.0);
    for px in 4..(w_usize - 4) {
        let u: f32 = ((px as f32) + 0.5) / (w as f32);
        let dx: f32 = (u - 0.5) * 2.0 * aspect;
        let v_hor: f32 = 0.545 - 0.5 * dx * roll_tan;
        let cy: usize =
            ((v_hor * (h as f32)).round() as isize).clamp(3, (h_usize - 4) as isize) as usize;
        for py in cy.saturating_sub(2)..=(cy + 2).min(h_usize - 3) {
            let d_mid: f32 = (luma_at(&tilted_fb, px, py) - luma_at(&tilted_fb, px, py + 1)).abs();
            if d_mid > 14.0 {
                let d_up: f32 =
                    (luma_at(&tilted_fb, px, py - 1) - luma_at(&tilted_fb, px, py)).abs();
                let d_dn: f32 =
                    (luma_at(&tilted_fb, px, py + 1) - luma_at(&tilted_fb, px, py + 2)).abs();
                if d_up < d_mid * 0.20 && d_dn < d_mid * 0.20 {
                    if stair_spikes == 0 {
                        first_spike = (px, py, d_mid, d_up, d_dn);
                    }
                    stair_spikes += 1;
                    break;
                }
            }
        }
    }
    assert!(
        stair_spikes <= 4,
        "tilted 8-deg horizon must have <= 4 stair-step aliasing spikes, got {stair_spikes} (first={first_spike:?})"
    );
    assert!(MSL_GPU_SCENE_SHADER.contains("waterline_aa"));
    assert!(MSL_GPU_SCENE_SHADER.contains("ocean_dither"));
    assert!(MSL_GPU_SCENE_SHADER.contains("far_edge_aa"));
}

#[test]
fn fluid_water3d_eliminates_partial_sky_pop_and_regional_water_flicker() {
    let metal_ocean_idx: usize = MSL_GPU_SCENE_SHADER
        .find("euv_scene_ocean_frag")
        .expect("metal ocean fragment shader must exist");
    let metal_ocean_end: usize = MSL_GPU_SCENE_SHADER
        .find("euv_scene_boat_vert")
        .expect("metal boat vertex shader must exist");
    let metal_ocean_body: &str = &MSL_GPU_SCENE_SHADER[metal_ocean_idx..metal_ocean_end];
    assert!(
        !metal_ocean_body.contains("horiz_blend_early"),
        "metal ocean shader must reuse single atm_w pass without duplicate computation"
    );
    assert!(
        metal_ocean_body.contains("smoothstep(d_ry * 0.5, d_ry * 3.2, neg_ry_true)"),
        "metal ocean shader must use C1-continuous pixel_hor_aa"
    );
    assert!(
        metal_ocean_body.contains("smoothstep(160.0, 240.0, dist)"),
        "metal ocean shader must smoothly fade cloud_sun_vis before 240m cutoff"
    );
    assert!(
        metal_ocean_body.contains("smoothstep(95.0, 140.0, dist)"),
        "metal ocean shader must smoothly fade wake before 140m cutoff"
    );
    assert!(
        metal_ocean_body.contains("smoothstep(48.0, 68.0, dist)"),
        "metal ocean shader must smoothly fade shoal_w before 68m cutoff"
    );
    assert!(
        metal_ocean_body.contains("cap_curv"),
        "metal ocean shader must inject capillary curvature variance into normal_var"
    );
    assert!(
        metal_ocean_body.contains("grazing_mask > 0.001 && ndl > 0.001"),
        "metal ocean shader must guard dual-lobe GGX behind grazing_mask and ndl"
    );
    let mut sim: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    for _ in 0..20usize {
        sim.step(1.0 / 60.0);
    }
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    sim.capture_snapshot_into(&mut snap);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let width: u32 = 480;
    let height: u32 = 270;
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let mut prev_fb: Vec<u8> = Vec::new();
    let mut curr_fb: Vec<u8> = Vec::new();
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, width, height, &mut prev_fb);
    let hor_y: usize = ((height as f32) * 0.545).round() as usize;
    let sky_y1: usize = hor_y.saturating_sub(4);
    let tile_cols: usize = 8;
    let tile_rows: usize = 6;
    let tile_w: usize = (w_usize / tile_cols).max(1);
    let tile_h: usize = (h_usize / tile_rows).max(1);
    let mut tile_sums: [f64; 48] = [0.0; 48];
    let mut tile_counts: [usize; 48] = [0; 48];
    let mut sky_sum: f64 = 0.0;
    let mut sky_count: usize = 0;
    let mut peak_step_sky: f64 = 0.0;
    let mut full_sum: f64 = 0.0;
    let mut full_count: usize = 0;
    let mut spike_count: usize = 0;
    for _ in 0..18usize {
        sim.step(1.0 / 60.0);
        sim.capture_snapshot_into(&mut snap);
        let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, width, height, &mut curr_fb);
        let mut step_sky_sum: f64 = 0.0;
        let mut step_sky_count: usize = 0;
        for py in 2..h_usize.saturating_sub(2) {
            let ty: usize = (py / tile_h).min(tile_rows - 1);
            let row_off: usize = py * w_usize;
            for px in 4..w_usize.saturating_sub(4) {
                let off: usize = (row_off + px) * 4;
                let prev_l: f64 = f64::from(prev_fb[off]) * 0.2126
                    + f64::from(prev_fb[off + 1]) * 0.7152
                    + f64::from(prev_fb[off + 2]) * 0.0722;
                let curr_l: f64 = f64::from(curr_fb[off]) * 0.2126
                    + f64::from(curr_fb[off + 1]) * 0.7152
                    + f64::from(curr_fb[off + 2]) * 0.0722;
                let diff: f64 = (curr_l - prev_l).abs();
                full_sum += diff;
                full_count += 1;
                if diff > 24.0 {
                    spike_count += 1;
                }
                let tx: usize = (px / tile_w).min(tile_cols - 1);
                let tid: usize = ty * tile_cols + tx;
                tile_sums[tid] += diff;
                tile_counts[tid] += 1;
                if py < sky_y1 {
                    sky_sum += diff;
                    sky_count += 1;
                    step_sky_sum += diff;
                    step_sky_count += 1;
                }
            }
        }
        let step_sky_mean: f64 = step_sky_sum / (step_sky_count.max(1) as f64);
        peak_step_sky = peak_step_sky.max(step_sky_mean);
        prev_fb.copy_from_slice(&curr_fb);
    }
    let sky_mean: f64 = sky_sum / (sky_count.max(1) as f64);
    let full_mean: f64 = full_sum / (full_count.max(1) as f64);
    let spike_ratio: f64 = (spike_count as f64) / (full_count.max(1) as f64);
    let mut worst_tile: f64 = 0.0;
    for tid in 0..48usize {
        let tile_mean: f64 = tile_sums[tid] / (tile_counts[tid].max(1) as f64);
        worst_tile = worst_tile.max(tile_mean);
    }
    assert!(
        peak_step_sky < 0.08,
        "sky LUT must drift continuously with zero 10Hz rebake pop: peak_step_sky={peak_step_sky:.3}, sky_mean={sky_mean:.3}"
    );
    assert!(
        worst_tile < 3.2,
        "worst spatial tile temporal flicker must stay bounded without localized wake/capillary shimmer: worst_tile={worst_tile:.3}, full_mean={full_mean:.3}"
    );
    assert!(
        spike_ratio < 0.0018,
        "high-contrast temporal flicker spike ratio (|dL|>24) must stay minimal: spike_ratio={:.4}%",
        spike_ratio * 100.0
    );
}

#[test]
fn fluid_sky_lut_keyframe_rollover_odd_width_simd_tail_and_tilted_wake_coverage() {
    let mut sim: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    sim.apply_shake_impulse(16.0, -8.0);
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut fb: Vec<u8> = Vec::new();
    let odd_w: u32 = 163;
    let odd_h: u32 = 96;
    sim.step(1.0 / 60.0);
    sim.capture_snapshot_into(&mut snap);
    snap.set_sim_time_secs(0.0);
    let (rw0, rh0): (u32, u32) = renderer.render_snapshot_into_vec(&snap, odd_w, odd_h, &mut fb);
    assert_eq!((rw0, rh0), (odd_w, odd_h));
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, odd_w, odd_h, &mut fb);
    snap.set_sim_time_secs(0.30);
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, odd_w, odd_h, &mut fb);
    snap.set_sim_time_secs(1.25);
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, odd_w, odd_h, &mut fb);
    assert_eq!(fb.len(), (odd_w as usize) * (odd_h as usize) * 4);
    let mut t_cur: f32 = 1.25;
    for _ in 0..66usize {
        t_cur += 0.018;
        snap.set_sim_time_secs(t_cur);
        let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, 64, 48, &mut fb);
    }
    snap.set_sim_time_secs(2.60);
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, 64, 48, &mut fb);
    snap.set_sim_time_secs(0.10);
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap, odd_w, odd_h, &mut fb);
    let mut tilted: FluidSimSnapshot = snap.clone();
    tilted.set_gravity_x(2.8).set_gravity_y(9.4);
    tilted.set_sim_time_secs(0.20);
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&tilted, odd_w, odd_h, &mut fb);
    assert!(fb.iter().skip(3).step_by(4).all(|alpha: &u8| *alpha == 255));
}

#[test]
fn fluid_angle_wrap_non_finite_and_lazy_sky_luts_regressions() {
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    assert!(renderer.sky_lut.is_empty());
    assert!(renderer.refl_lut.is_empty());
    let mut sim: LiquidFluidSolver = LiquidFluidSolver::with_config(GyroLiquidConfig::default());
    sim.set_virtual_tilt(1.0e12, 0.0);
    sim.sync_virtual_motion(1.0 / 60.0);
    assert!(sim.get_angular_vel_cw().is_finite());
    sim.set_virtual_tilt(f32::INFINITY, 0.0);
    sim.sync_virtual_motion(1.0 / 60.0);
    assert!(sim.get_angular_vel_cw().is_finite());
    let mut snap_a: FluidSimSnapshot = FluidSimSnapshot::default();
    sim.capture_snapshot_into(&mut snap_a);
    let mut snap_b: FluidSimSnapshot = snap_a.clone();
    if snap_a.get_buoyant_body_count() > 0 {
        snap_a.get_mut_buoyant_bodies()[0].set_angle(0.0);
        snap_b.get_mut_buoyant_bodies()[0].set_angle(f32::INFINITY);
        let blended: FluidSimSnapshot = snap_a.interpolate(&snap_b, 0.5);
        assert!(blended.get_buoyant_bodies()[0].get_angle().is_finite());
    }
    let mut fb: Vec<u8> = Vec::new();
    let _: (u32, u32) = renderer.render_snapshot_into_vec(&snap_a, 32, 24, &mut fb);
    assert!(!renderer.sky_lut.is_empty());
    assert!(!renderer.refl_lut.is_empty());
}

#[test]
fn water_world_photorealistic_raymarch_seabed_caustics_origami_boat_buoy_and_cross_backend_parity()
{
    let boat_tris: usize = BOAT_TRIANGLES.len();
    let buoy_tris: usize = BUOY_TRIANGLES.len();
    assert_eq!(
        boat_tris, 20,
        "water world vessel must be the restored 20-triangle watertight origami paper boat (got {boat_tris} tris)"
    );
    assert!(
        buoy_tris >= 72,
        "water world navigation buoy must be a rounded multi-part maritime buoy (got {buoy_tris} tris)"
    );
    let windows_shader: &str = include_str!("../../src/platform/windows/const.rs");
    let glsl_shared: &str = include_str!("../../src/platform/backend/const.rs");
    let required_realism_tokens: [&str; 12] = [
        "euv_seabed_caustics",
        "raymarch_step",
        "beer_trans",
        "crepuscular",
        "ocean_bloom",
        "vignette",
        "jac",
        "break_j",
        "boat_wx",
        "hull_x",
        "wind_gust",
        "spindrift",
    ];
    for &(backend_name, src) in [
        ("metal", MSL_GPU_SCENE_SHADER),
        ("glsl_es300", glsl_shared),
        ("windows_hlsl", windows_shader),
    ]
    .iter()
    {
        for &tok in required_realism_tokens.iter() {
            assert!(
                src.contains(tok),
                "{backend_name} water shader missing photorealism/physics token {tok}"
            );
        }
        assert!(
            !src.contains("float3(0.55, 0.52, 0.48)") && !src.contains("vec3(0.55, 0.52, 0.48)"),
            "{backend_name} water shader must not use flat grey static triangle reflection"
        );
        assert!(
            !src.contains("cabin_band") && !src.contains("0.12, 0.24, 0.42"),
            "{backend_name} water shader must replace yacht navy-hull/cabin reflection with folded origami paper boat reflection"
        );
        assert!(
            !src.contains("r_hull * 16.5"),
            "{backend_name} water shader must replace fake screen-UV bullseye boat rings with world-space dispersive ripples"
        );
    }
    let mut solver: LiquidFluidSolver = LiquidFluidSolver::default();
    for _ in 0..12_usize {
        solver.step(1.0 / 60.0);
    }
    let mut snap: FluidSimSnapshot = FluidSimSnapshot::default();
    solver.capture_snapshot_into(&mut snap);
    let mut renderer: LiquidOpticalRenderer = LiquidOpticalRenderer::default();
    let mut rgba: Vec<u8> = Vec::new();
    let (rw, rh): (u32, u32) = renderer.render_snapshot_into_vec(&snap, 160, 120, &mut rgba);
    assert_eq!((rw, rh), (160, 120));
    assert_eq!(rgba.len(), 160 * 120 * 4);
    assert!(rgba.iter().skip(3).step_by(4).all(|a: &u8| *a == 255));
}

#[test]
fn fluid_ocean_physical_dispersion_amplitude_contrast_world_wake_and_breaking_whitecaps() {
    let g_acc: f32 = 9.81;
    let cap_coeff: f32 = 7.4e-5;
    let mut prev_phase_speed: f32 = f32::INFINITY;
    let mut forward_energy: f32 = 0.0;
    let mut total_energy: f32 = 0.0;
    let mut total_gerstner_qka: f32 = 0.0;
    for (idx, wave) in OCEAN_WAVE_SPECTRUM.iter().enumerate() {
        let dir_x: f32 = wave[0];
        let dir_z: f32 = wave[1];
        let k_val: f32 = wave[2];
        let amp: f32 = wave[3];
        let omega: f32 = wave[4];
        let dir_len: f32 = dir_x.hypot(dir_z);
        assert!(
            (dir_len - 1.0).abs() < 0.005,
            "wave {idx} direction must be unit length, got {dir_len}"
        );
        let expected_omega: f32 = (g_acc * k_val + cap_coeff * k_val * k_val * k_val).sqrt();
        let rel_err: f32 = (omega - expected_omega).abs() / expected_omega;
        assert!(
            rel_err < 0.03,
            "wave {idx} violates deep-water dispersion omega=sqrt(g*k+(sigma/rho)*k^3): got {omega}, expected {expected_omega}"
        );
        let phase_speed: f32 = omega / k_val;
        assert!(
            phase_speed < prev_phase_speed,
            "wave {idx} phase speed {phase_speed} must decrease monotonically with k={k_val}"
        );
        prev_phase_speed = phase_speed;
        let energy: f32 = amp * amp;
        total_energy += energy;
        if dir_z > 0.25 {
            forward_energy += energy;
        }
        let q_i: f32 = OCEAN_WAVE_GERSTNER_Q[idx];
        assert!(
            q_i > 0.0 && q_i <= 0.85,
            "wave {idx} Gerstner Q={q_i} must lie in (0, 0.85]"
        );
        total_gerstner_qka += q_i * k_val * amp;
    }
    assert!(
        forward_energy / total_energy > 0.92,
        "dominant ocean swells must propagate coherently without head-on standing waves: forward_ratio={}",
        forward_energy / total_energy
    );
    assert!(
        total_gerstner_qka < 0.85,
        "sum(Q*k*A)={total_gerstner_qka} must stay < 0.85 so Gerstner waves never self-fold"
    );
    let mut wave_phases: [f32; 8] = [0.0; 8];
    let sim_t: f32 = 2.4;
    for (idx, wave) in OCEAN_WAVE_SPECTRUM.iter().enumerate() {
        wave_phases[idx] = (sim_t * wave[4]).rem_euclid(TAU);
    }
    let mut min_h_calm: f32 = f32::INFINITY;
    let mut max_h_calm: f32 = f32::NEG_INFINITY;
    let mut min_h_storm: f32 = f32::INFINITY;
    let mut max_h_storm: f32 = f32::NEG_INFINITY;
    for iz in 0..24_usize {
        let wz: f32 = 3.0 + (iz as f32) * 0.95;
        for ix in 0..24_usize {
            let wx: f32 = -11.0 + (ix as f32) * 0.95;
            let calm_eval: [f32; 5] =
                eval_ocean_waves_aniso(wx, wz, &wave_phases, 1.0, (0.0, 1.0), (0.01, 0.01), 8);
            let storm_eval: [f32; 5] =
                eval_ocean_waves_aniso(wx, wz, &wave_phases, 1.75, (0.0, 1.0), (0.01, 0.01), 8);
            assert!(calm_eval.iter().all(|v: &f32| v.is_finite()));
            assert!(storm_eval.iter().all(|v: &f32| v.is_finite()));
            min_h_calm = min_h_calm.min(calm_eval[0]);
            max_h_calm = max_h_calm.max(calm_eval[0]);
            min_h_storm = min_h_storm.min(storm_eval[0]);
            max_h_storm = max_h_storm.max(storm_eval[0]);
        }
    }
    let calm_span: f32 = max_h_calm - min_h_calm;
    let storm_span: f32 = max_h_storm - min_h_storm;
    assert!(
        calm_span >= 0.85,
        "calm ocean swells must have dramatic peak-to-trough height >= 0.85m, got {calm_span:.3}m"
    );
    assert!(
        storm_span >= 1.35 && storm_span > calm_span * 1.30,
        "agitated swells must amplify dramatically >= 1.35m, got calm={calm_span:.3}m storm={storm_span:.3}m"
    );
    let mut scene_calm: GyroLiquidGameScene = GyroLiquidGameScene::default();
    let input: InputState = InputState::default();
    for _ in 0..25_usize {
        scene_calm.fixed_update(1.0 / 60.0, &input);
    }
    let lease_calm: PooledFrameLease = scene_calm
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("calm ocean frame");
    let rw: usize = lease_calm.get_width() as usize;
    let rh: usize = lease_calm.get_height() as usize;
    let calm_px: &[u8] = lease_calm.as_slice();
    let mut lumas: Vec<f32> = Vec::with_capacity(rw * rh / 2);
    let mut luma_sum: f64 = 0.0;
    let mut calm_foam_px: usize = 0;
    for py in (rh * 60 / 100)..(rh * 95 / 100) {
        for px in (rw * 6 / 100)..(rw * 94 / 100) {
            let in_boat_box: bool =
                py < (rh * 76 / 100) && px > (rw * 52 / 100) && px < (rw * 82 / 100);
            if in_boat_box {
                continue;
            }
            let off: usize = (py * rw + px) * 4;
            let r_ch: f32 = f32::from(calm_px[off]);
            let g_ch: f32 = f32::from(calm_px[off + 1]);
            let b_ch: f32 = f32::from(calm_px[off + 2]);
            let luma: f32 = 0.2126 * r_ch + 0.7152 * g_ch + 0.0722 * b_ch;
            lumas.push(luma);
            luma_sum += f64::from(luma);
            let outside_sun_lane: bool = px < (rw * 28 / 100) || px > (rw * 52 / 100);
            if outside_sun_lane && r_ch >= 145.0 && g_ch >= 160.0 && b_ch >= 170.0 {
                calm_foam_px += 1;
            }
        }
    }
    lease_calm.release_now();
    lumas.sort_by(|a: &f32, b: &f32| a.total_cmp(b));
    let mean_luma: f64 = luma_sum / (lumas.len().max(1) as f64);
    let p10_luma: f32 = lumas[lumas.len() / 10];
    let p98_luma: f32 = lumas[(lumas.len() * 98) / 100];
    assert!(
        (34.0..=112.0).contains(&mean_luma),
        "water must have rich deep cinematic exposure (not washed-out bright): mean_luma={mean_luma:.2}"
    );
    assert!(
        p10_luma <= 62.0 && p98_luma >= 165.0 && (p98_luma - p10_luma) >= 110.0,
        "water must show deep trough-to-crest contrast: p10={p10_luma:.1}, p98={p98_luma:.1}"
    );
    let mut scene_storm: GyroLiquidGameScene = GyroLiquidGameScene::default();
    scene_storm.apply_shake_impulse(22.0, -11.0);
    scene_storm.apply_stir_impulse(0.35, 0.72, 1.8, -0.9);
    for step_idx in 0..24_usize {
        if step_idx % 6 == 0 {
            scene_storm.apply_shake_impulse(18.0, -9.0);
            scene_storm.apply_stir_impulse(0.28 + (step_idx as f32) * 0.015, 0.76, 1.6, -0.7);
        }
        scene_storm.fixed_update(1.0 / 60.0, &input);
    }
    let lease_storm: PooledFrameLease = scene_storm
        .render_to_pooled_frame(640, 360, 1.0)
        .expect("storm ocean frame");
    let storm_px: &[u8] = lease_storm.as_slice();
    let mut storm_foam_px: usize = 0;
    for py in (rh * 60 / 100)..(rh * 95 / 100) {
        for px in (rw * 6 / 100)..(rw * 94 / 100) {
            let in_boat_box: bool =
                py < (rh * 76 / 100) && px > (rw * 52 / 100) && px < (rw * 82 / 100);
            let outside_sun_lane: bool = px < (rw * 28 / 100) || px > (rw * 52 / 100);
            if in_boat_box || !outside_sun_lane {
                continue;
            }
            let off: usize = (py * rw + px) * 4;
            if storm_px[off] >= 145 && storm_px[off + 1] >= 160 && storm_px[off + 2] >= 170 {
                storm_foam_px += 1;
            }
        }
    }
    lease_storm.release_now();
    assert!(
        storm_foam_px >= 220 && storm_foam_px > calm_foam_px,
        "agitated breaking swells must produce substantial visible whitecaps/foam: calm_foam={calm_foam_px}, storm_foam={storm_foam_px}"
    );
}
