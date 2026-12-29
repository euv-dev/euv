use super::*;

fn step_water_frames(app: &mut App, count: usize) -> FrameStats {
    let mut last: FrameStats = app.step_frame().unwrap();
    for _ in 0..count {
        last = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    last
}

fn scene_contains_text_fragment(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(text) = node.get_kind()
                    && text.contains(needle)
                {
                    return true;
                }
            }
            false
        },
        false,
    )
}

#[test]
fn water_route_is_lazy_at_boot_and_mounts_cleanly_across_viewports() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.has_water_scene_initialized());
    assert!(state.get_water_host().is_paused());
    assert_eq!(SHOWCASE_ROUTES.len(), 28);
    assert_eq!(ShowcaseState::breadcrumb_for_route(ROUTE_WATER), "Water");
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 6);
    assert!(state.has_water_scene_initialized());
    assert!(!state.get_water_host().is_paused());
    let viewports: [(u32, u32); 3] = [(390, 844), (1280, 800), (1920, 1080)];
    for &(vw, vh) in viewports.iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let stats: FrameStats = step_water_frames(&mut app, 4);
        assert_ne!(
            stats.get_frame_hash(),
            0,
            "water route rendered empty frame at {vw}x{vh}"
        );
    }
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    assert!(state.get_water_host().is_paused());
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    assert!(!state.get_water_host().is_paused());
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(state.get_water_host().is_paused());
}

#[test]
fn water_device_motion_events_rotate_gravity_and_update_telemetry() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 8);
    let sample_90: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [STANDARD_GRAVITY_MPS2, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.2],
        [0.0, PI * 0.5, 0.0],
        1_000_000_000,
        true,
    );
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(sample_90)));
    let _: FrameStats = step_water_frames(&mut app, 10);
    let stats_90: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(stats_90.get_sensor_active());
    assert!(
        stats_90.get_gravity_x() > 8.5 && stats_90.get_gravity_y().abs() < 1.5,
        "expected rotated 90deg gravity along +X, got ({}, {})",
        stats_90.get_gravity_x(),
        stats_90.get_gravity_y()
    );
    assert!(
        (stats_90.get_tilt_angle_deg() - 90.0).abs() < 5.0,
        "expected ~90deg tilt, got {}",
        stats_90.get_tilt_angle_deg()
    );
    assert!(scene_contains_text_fragment(&app, "Hardware IMU Active"));
    let sample_180: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [0.0, -STANDARD_GRAVITY_MPS2, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.8],
        [0.0, PI, 0.0],
        2_000_000_000,
        true,
    );
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(sample_180)));
    let _: FrameStats = step_water_frames(&mut app, 10);
    let stats_180: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(
        stats_180.get_gravity_y() < -8.5 && stats_180.get_gravity_x().abs() < 1.5,
        "expected inverted 180deg gravity along -Y, got ({}, {})",
        stats_180.get_gravity_x(),
        stats_180.get_gravity_y()
    );
    assert!(
        stats_180.get_tilt_angle_deg().abs() > 170.0,
        "expected ~180deg tilt, got {}",
        stats_180.get_tilt_angle_deg()
    );
    let scene: GyroLiquidGameScene = state.get_or_init_water_scene();
    assert!(!scene.has_invalid_or_escaped_state());
}

#[test]
fn water_interactive_controls_rotate_buoyancy_and_fullscreen_portal() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 8);
    assert!(!scene_contains_text_fragment(&app, "Shake"));
    assert!(!scene_contains_text_fragment(&app, "Rotate 90° CW"));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('e'), Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 8);
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('e'), Modifiers::default(), false),
    ));
    let rot_stats: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(
        rot_stats.get_gravity_x() > 8.0 && (rot_stats.get_tilt_angle_deg() - 90.0).abs() < 5.0,
        "expected E keyboard rotate to tilt gravity to +90deg, got gx={} tilt={}",
        rot_stats.get_gravity_x(),
        rot_stats.get_tilt_angle_deg()
    );
    assert!(
        rot_stats.get_kinetic_energy_mj() > 0.01,
        "expected keyboard rotate slosh to raise kinetic energy, got {}",
        rot_stats.get_kinetic_energy_mj()
    );
    assert!(state.get_water_buoyant_enabled().get_untracked());
    assert!(rot_stats.get_buoyant_body_count() > 0);
    let _: bool = state.get_water_buoyant_enabled().set_if_changed(false);
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert_eq!(
        state
            .get_water_stats()
            .get_untracked()
            .get_buoyant_body_count(),
        0
    );
    let _: bool = state.get_water_buoyant_enabled().set_if_changed(true);
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(
        state
            .get_water_stats()
            .get_untracked()
            .get_buoyant_body_count()
            > 0
    );
    let enter_pt: Point = find_a11y_center(&app, FULLSCREEN_BTN_ENTER_LABEL);
    let _: FrameStats = click_at(&mut app, enter_pt);
    let fs_stats: FrameStats = step_water_frames(&mut app, 4);
    assert!(state.get_water_fullscreen_open().get_untracked());
    assert!(EuvFullscreenContext::is_active());
    assert_ne!(fs_stats.get_frame_hash(), 0);
    let exit_pt: Point = find_a11y_center(&app, "Exit Fullscreen");
    let _: FrameStats = click_at(&mut app, exit_pt);
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(!state.get_water_fullscreen_open().get_untracked());
    assert!(!EuvFullscreenContext::is_active());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('f'), Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 3);
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('f'), Modifiers::default(), false),
    ));
    assert!(state.get_water_fullscreen_open().get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 3);
    assert!(!state.get_water_fullscreen_open().get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('r'), Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 4);
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('r'), Modifiers::default(), false),
    ));
    let reset_stats: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(reset_stats.get_tilt_angle_deg().abs() < 3.0);
    let scene: GyroLiquidGameScene = state.get_or_init_water_scene();
    assert!(!scene.has_invalid_or_escaped_state());
}

#[test]
fn water_and_game3d_four_sided_safe_area_controls_are_clickable() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let postures: [(u32, u32, SafeAreaInsets); 3] = [
        (393, 852, SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0)),
        (852, 393, SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0)),
        (951, 669, SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0)),
    ];
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 6);
    for &(vw, vh, safe) in postures.iter() {
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
        let _: FrameStats = step_water_frames(&mut app, 4);
        let _: bool = state.get_water_fullscreen_open().set_if_changed(true);
        let _: FrameStats = step_water_frames(&mut app, 4);
        let top_exit: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut best: Point = Point::new(-1.0, 1.0e6);
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_label() == "Exit Fullscreen")
                    {
                        let b: Rect = tree
                            .node_screen_bounds(nid)
                            .unwrap_or_else(|| node.get_layout_box().get_bounds());
                        if b.get_width() >= 24.0
                            && b.get_height() >= 24.0
                            && b.get_y() < best.get_y()
                        {
                            best = Point::new(
                                b.get_x() + b.get_width() * 0.5,
                                b.get_y() + b.get_height() * 0.5,
                            );
                        }
                    }
                }
                best
            },
            Point::new(-1.0, -1.0),
        );
        assert!(
            top_exit.get_x() >= safe.get_left()
                && top_exit.get_x() <= (vw as f32) - safe.get_right()
                && top_exit.get_y() >= safe.get_top()
                && top_exit.get_y() <= (vh as f32) - safe.get_bottom(),
            "water top-right exit button ({:.1},{:.1}) violated safe area at {vw}x{vh}",
            top_exit.get_x(),
            top_exit.get_y()
        );
        let _: FrameStats = click_at(&mut app, top_exit);
        let _: FrameStats = step_water_frames(&mut app, 4);
        assert!(
            !state.get_water_fullscreen_open().get_untracked(),
            "water top-right exit icon must close fullscreen at {vw}x{vh}"
        );
    }
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    let _: FrameStats = step_water_frames(&mut app, 24);
    app.dispatch_window_event(WindowEvent::Resized(wid, 852, 393, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
    ));
    let _: FrameStats = step_water_frames(&mut app, 6);
    let mut fs_pt_raw: Point = find_a11y_center(&app, FULLSCREEN_BTN_ENTER_LABEL);
    if fs_pt_raw.get_y() > 340.0 {
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(426.0, 200.0),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(
            wid,
            Point::new(0.0, fs_pt_raw.get_y() - 200.0),
        ));
        let _: FrameStats = step_water_frames(&mut app, 4);
        fs_pt_raw = find_a11y_center(&app, FULLSCREEN_BTN_ENTER_LABEL);
    }
    let _: FrameStats = click_at(&mut app, fs_pt_raw);
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(EuvFullscreenContext::is_active());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('c'), Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 4);
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('c'), Modifiers::default(), false),
    ));
    assert_eq!(state.get_engine3d_camera_mode().get_untracked(), 1);
    let exit_3d: Point = find_a11y_center(&app, "Exit Fullscreen");
    assert!(
        exit_3d.get_x() >= 59.0
            && exit_3d.get_x() <= 852.0 - 59.0
            && exit_3d.get_y() <= 393.0 - 21.0,
        "game3d fullscreen exit ({:.1},{:.1}) violated landscape safe area",
        exit_3d.get_x(),
        exit_3d.get_y()
    );
    let _: FrameStats = click_at(&mut app, exit_3d);
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(!EuvFullscreenContext::is_active());
}

#[test]
fn shader_precompilation_ui_cards_on_render_game3d_and_water_are_interactive() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_RENDER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 6);
    assert!(scene_contains_text_fragment(
        &app,
        "GPU Shader Precompilation & PSO Cache"
    ));
    let _: FrameStats = scroll_and_click_label(&mut app, "Precompile All");
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(scene_contains_text_fragment(&app, "PSO 4/4"));
    let _: FrameStats = scroll_and_click_label(&mut app, "Warmup Async");
    let _: FrameStats = step_water_frames(&mut app, 3);
    assert!(scene_contains_text_fragment(&app, "PSO 4/4"));
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    let _: FrameStats = step_water_frames(&mut app, 6);
    assert!(!scene_contains_text_fragment(&app, "Precompile 3D PSO"));
    assert!(!scene_contains_text_fragment(&app, "Fullscreen 3D"));
    assert!(find_a11y_center(&app, FULLSCREEN_BTN_ENTER_LABEL).get_x() >= 0.0);
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 6);
    assert!(!scene_contains_text_fragment(&app, "Shake"));
    assert!(!scene_contains_text_fragment(&app, "Precompile Ocean PSO"));
    assert!(find_a11y_center(&app, FULLSCREEN_BTN_ENTER_LABEL).get_x() >= 0.0);
    let report: Option<ShaderPrecompileReport> = NativeGpuDriver::shader_precompile_status();
    assert!(report.is_some_and(|rep: ShaderPrecompileReport| rep.get_ready_programs() == 4));
}

#[test]
fn water_top_right_exit_button_is_clickable_across_iphone_duo_postures() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let postures: [(u32, u32, SafeAreaInsets); 3] = [
        (466, 678, SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0)),
        (669, 951, SafeAreaInsets::new(82.0, 0.0, 34.0, 0.0)),
        (951, 669, SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0)),
    ];
    for &(vw, vh, safe) in postures.iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: bool = safe_sig.set(safe);
        let _: FrameStats = step_water_frames(&mut app, 4);
        let _: bool = state.get_water_fullscreen_open().set_if_changed(true);
        let _: FrameStats = step_water_frames(&mut app, 4);
        assert!(state.get_water_fullscreen_open().get_untracked());
        assert!(EuvFullscreenContext::is_active());
        let exit_bounds: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    let is_exit_btn: bool =
                        node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                            props.get_role() == A11yRole::Button
                                && props.get_label().as_str() == "Exit Fullscreen"
                        });
                    if is_exit_btn {
                        let bounds: Rect = tree
                            .node_screen_bounds(nid)
                            .unwrap_or_else(|| node.get_layout_box().get_bounds());
                        if bounds.get_width() > 0.0
                            && bounds.get_height() > 0.0
                            && bounds.get_y() < 200.0
                        {
                            return bounds;
                        }
                    }
                }
                Rect::default()
            },
            Rect::default(),
        );
        assert!(
            exit_bounds.get_width() >= 28.0 && exit_bounds.get_height() >= 28.0,
            "expected laid-out top-right exit button at {vw}x{vh}, got {:?}",
            exit_bounds
        );
        assert!(
            exit_bounds.get_x() + exit_bounds.get_width()
                <= (vw as f32) - safe.get_right() - SPACE_SM + 1.0,
            "top-right exit button must clear right safe rail at {vw}x{vh}, got {:?}",
            exit_bounds
        );
        assert!(
            exit_bounds.get_y() >= safe.get_top() + SPACE_SM - 1.0,
            "top-right exit button must clear top safe strip at {vw}x{vh}, got {:?}",
            exit_bounds
        );
        let tap_pt: Point = Point::new(
            exit_bounds.get_x() + exit_bounds.get_width() * 0.5,
            exit_bounds.get_y() + exit_bounds.get_height() * 0.5,
        );
        let _: FrameStats = click_at(&mut app, tap_pt);
        let _: FrameStats = step_water_frames(&mut app, 3);
        assert!(
            !state.get_water_fullscreen_open().get_untracked(),
            "clicking top-right exit button at {:?} must close water fullscreen at {vw}x{vh}",
            tap_pt
        );
        assert!(!EuvFullscreenContext::is_active());
    }
}

fn visible_content_button_labels(app: &App) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut labels: Vec<String> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                let Some(props) = node.a11y_props_ref() else {
                    continue;
                };
                if !matches!(
                    props.get_role(),
                    A11yRole::Button
                        | A11yRole::Switch
                        | A11yRole::Tab
                        | A11yRole::Checkbox
                        | A11yRole::Slider
                ) {
                    continue;
                }
                let label: &str = props.get_label().as_str();
                if matches!(
                    label,
                    "Search"
                        | "Switch Theme Color"
                        | "Toggle Theme Mode"
                        | "Open Settings"
                        | "Menu"
                        | "Close Navigation"
                ) {
                    continue;
                }
                let bounds: Rect = tree
                    .node_screen_bounds(nid)
                    .unwrap_or_else(|| node.get_layout_box().get_bounds());
                if !EuvFullscreenContext::is_active()
                    && (bounds.get_x() < SHELL_DESKTOP_SIDEBAR_WIDTH
                        || bounds.get_y() < MOBILE_HEADER_HEIGHT + SPACE_SM)
                {
                    continue;
                }
                if bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
                    labels.push(label.to_string());
                }
            }
            labels
        },
        Vec::new(),
    )
}

#[test]
fn all_game_pages_have_only_single_fullscreen_button_screen_keyboard_and_max_defaults() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = step_water_frames(&mut app, 4);
    let render_cfg: RenderConfig = default_showcase_render_config(RenderMode::Auto, true);
    assert!(render_cfg.get_hdr());
    assert_eq!(
        render_cfg.get_antialiasing(),
        AntialiasingMode::AnalyticalSdf
    );
    assert!(render_cfg.get_dirty_rect_optimization());
    assert_eq!(render_cfg.get_max_fps(), 0);
    assert_eq!(state.get_render_mode_index().get_untracked(), 2);
    assert_eq!(state.selected_render_mode(), RenderMode::Hardware);
    let q3d: RenderQualityConfig = state.get_engine3d_quality().get_untracked();
    assert_eq!(q3d.get_preset(), QualityPreset::Cinematic);
    assert_eq!(q3d.get_resolution_preset(), ResolutionPreset::Uhd4k);
    assert!((q3d.get_resolution_scale() - 1.0).abs() < 0.001);
    assert!(!q3d.get_dynamic_resolution());
    assert!((q3d.get_target_fps() - 60.0).abs() < 0.1);
    assert_eq!(q3d.get_ray_tracing(), RayTracingMode::FullPathTracedGi);
    assert_eq!(q3d.get_reflection_bounces(), 3);
    assert_eq!(q3d.get_upscaler(), UpscalerMode::Native);
    assert_eq!(q3d.get_anti_aliasing(), AntiAliasingMode::Tsr);
    assert!((q3d.get_draw_distance() - 520.0).abs() < 0.1);
    assert!((q3d.get_lod_bias() - 0.5).abs() < 0.01);
    assert!(q3d.get_volumetric_fog());
    assert!(q3d.get_virtual_shadow_maps());
    assert!(q3d.get_clustered_lighting());
    assert!(q3d.get_lumen_radiance_cache());
    let arena_2d: DemoPhysicsScene = DemoPhysicsScene::create_arena();
    assert_eq!(arena_2d.get_particles().get_capacity(), 4096);
    assert_eq!(arena_2d.get_shockwaves().len(), 16);
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let cases: [(&str, &[&str]); 3] = [
        (
            ROUTE_GAME,
            &[
                FULLSCREEN_BTN_ENTER_LABEL,
                "Fire",
                "Dash",
                "Pause",
                "Reset",
                "Sound: On",
            ],
        ),
        (
            ROUTE_GAME_3D,
            &[
                FULLSCREEN_BTN_ENTER_LABEL,
                "Boost",
                "Camera",
                "Vehicle",
                "Sound: On",
            ],
        ),
        (
            ROUTE_WATER,
            &[
                FULLSCREEN_BTN_ENTER_LABEL,
                "Tilt L",
                "Tilt R",
                "Splash",
                "Sound: On",
            ],
        ),
    ];
    for &(route_path, expected_labels) in cases.iter() {
        let _: bool = state.get_route().set_if_changed(route_path.to_string());
        let _: FrameStats = step_water_frames(&mut app, 24);
        let windowed_buttons: Vec<String> = visible_content_button_labels(&app);
        let expected_buttons: Vec<String> = expected_labels
            .iter()
            .map(|label: &&str| label.to_string())
            .collect();
        assert_eq!(
            windowed_buttons, expected_buttons,
            "route {route_path} must show one fullscreen button and inline quick actions in windowed mode, got {windowed_buttons:?}"
        );
        let audit_win: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        let win_errors: Vec<String> = audit_win
            .get_findings()
            .iter()
            .filter(|finding: &&UiAnomalyFinding| {
                finding.get_severity() == UiAnomalySeverity::Error
            })
            .map(|finding: &UiAnomalyFinding| finding.get_message().to_string())
            .collect();
        assert!(
            win_errors.is_empty(),
            "route {route_path} windowed audit errors: {win_errors:?}"
        );
        let fs_enter_pt: Point = find_a11y_center(&app, FULLSCREEN_BTN_ENTER_LABEL);
        let _: FrameStats = click_at(&mut app, fs_enter_pt);
        let _: FrameStats = step_water_frames(&mut app, 4);
        assert!(
            EuvFullscreenContext::is_active(),
            "route {route_path} failed to enter fullscreen"
        );
        let fs_buttons: Vec<String> = visible_content_button_labels(&app);
        assert_eq!(
            fs_buttons,
            vec!["Sound: On".to_string(), "Exit Fullscreen".to_string()],
            "route {route_path} must show Sound toggle and Exit Fullscreen button in fullscreen mode, got {fs_buttons:?}"
        );
        let fs_exit_pt: Point = find_a11y_center(&app, "Exit Fullscreen");
        let _: FrameStats = click_at(&mut app, fs_exit_pt);
        let _: FrameStats = step_water_frames(&mut app, 4);
        assert!(
            !EuvFullscreenContext::is_active(),
            "route {route_path} failed to exit fullscreen"
        );
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Character('f'), Modifiers::default(), false),
        ));
        let _: FrameStats = step_water_frames(&mut app, 3);
        app.dispatch_window_event(WindowEvent::KeyUp(
            wid,
            KeyEvent::new(KeyCode::Character('f'), Modifiers::default(), false),
        ));
        assert!(
            EuvFullscreenContext::is_active(),
            "route {route_path} F key must enter fullscreen"
        );
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Character('f'), Modifiers::default(), false),
        ));
        let _: FrameStats = step_water_frames(&mut app, 3);
        app.dispatch_window_event(WindowEvent::KeyUp(
            wid,
            KeyEvent::new(KeyCode::Character('f'), Modifiers::default(), false),
        ));
        assert!(
            !EuvFullscreenContext::is_active(),
            "route {route_path} F key must exit fullscreen"
        );
    }
    let water_stats: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(
        water_stats.get_particle_count() >= 450,
        "expected balanced high-FPS water particle density (>=450), got {}",
        water_stats.get_particle_count()
    );
    assert!(water_stats.get_buoyant_body_count() > 0);
    let water_frame_before: FrameStats = step_water_frames(&mut app, 2);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(640.0, 420.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(780.0, 380.0),
    ));
    let water_frame_after: FrameStats = step_water_frames(&mut app, 4);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(780.0, 380.0),
    ));
    assert_ne!(
        water_frame_before.get_frame_hash(),
        water_frame_after.get_frame_hash()
    );
}

#[cfg(any(
    target_os = "macos",
    target_os = "windows",
    all(target_os = "linux", not(target_env = "ohos"))
))]
#[test]
fn emulated_game_routes_mix_without_claiming_a_desktop_audio_device() {
    for platform in [PlatformKind::Android, PlatformKind::Ios] {
        ReactiveRuntime::reset();
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                390,
                844,
                1.0,
                SafeAreaInsets::default(),
            )
            .unwrap();
        let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
        let _: FrameStats = step_water_frames(&mut app, 6);
        let session: GameAudioSession = state.get_game_audio().clone();
        session.set_muted(false);
        session.set_continuous_bed(ContinuousAudioBed::water(0.4, 0.55));
        assert_eq!(
            session.metrics().get_driver_kind(),
            AudioDriverKind::PullMixer
        );
        let mut samples: [f32; 960] = [0.0; 960];
        assert_eq!(session.pull_interleaved_f32(&mut samples), 480);
        assert!(samples.iter().any(|sample: &f32| sample.abs() > 0.001));
        session.silence_and_pause();
    }
}

#[test]
fn headless_game_routes_do_not_consume_pcm_on_the_host_device() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 6);
    let session: GameAudioSession = state.get_game_audio().clone();
    session.set_continuous_bed(ContinuousAudioBed::water(0.4, 0.55));
    assert_eq!(
        session.metrics().get_driver_kind(),
        AudioDriverKind::PullMixer
    );
    let mut samples: [f32; 960] = [0.0; 960];
    assert_eq!(session.pull_interleaved_f32(&mut samples), 480);
    assert!(samples.iter().any(|value: &f32| value.abs() > 0.001));
    session.silence_and_pause();
}

#[test]
fn game_audio_all_three_scenes_triggers_mute_toggle_and_route_leave_silence() {
    ReactiveRuntime::reset();
    let water_audio: GameAudioSession = GameAudioSession::with_headless(true);
    let scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>> = Rc::new(RefCell::new(None));
    let signals_cell: Rc<Cell<Option<WaterSignals>>> = Rc::new(Cell::new(None));
    let motion_cell: Rc<Cell<Option<Signal<DeviceMotionSample>>>> = Rc::new(Cell::new(None));
    let mut lazy_water: LazyWaterScene = LazyWaterScene::create_hydrated(
        LazyWaterScene::max_quality_config(),
        scene_cell,
        signals_cell,
        motion_cell,
        water_audio.clone(),
    );
    let ev_wid: WindowId = WindowId::new(1);
    let mut key_q: InputState = InputState::new();
    key_q.ingest(&WindowEvent::KeyDown(
        ev_wid,
        KeyEvent::new(KeyCode::Character('q'), Modifiers::default(), false),
    ));
    lazy_water.fixed_update(1.0 / 60.0, &key_q);
    let mut key_e: InputState = InputState::new();
    key_e.ingest(&WindowEvent::KeyDown(
        ev_wid,
        KeyEvent::new(KeyCode::Character('e'), Modifiers::default(), false),
    ));
    lazy_water.fixed_update(1.0 / 60.0, &key_e);
    let mut key_space: InputState = InputState::new();
    key_space.ingest(&WindowEvent::KeyDown(
        ev_wid,
        KeyEvent::new(KeyCode::Space, Modifiers::default(), false),
    ));
    lazy_water.fixed_update(1.0 / 60.0, &key_space);
    let mut ptr_press: InputState = InputState::new();
    ptr_press.ingest(&WindowEvent::PointerMove(
        ev_wid,
        PointerEvent::mouse(100.0, 100.0),
    ));
    ptr_press.ingest(&WindowEvent::PointerDown(
        ev_wid,
        PointerEvent::mouse(100.0, 100.0),
    ));
    lazy_water.fixed_update(1.0 / 60.0, &ptr_press);
    let mut ptr_drag: InputState = ptr_press;
    ptr_drag.begin_frame();
    ptr_drag.ingest(&WindowEvent::PointerMove(
        ev_wid,
        PointerEvent::mouse(260.0, 140.0),
    ));
    lazy_water.fixed_update(1.0 / 60.0, &ptr_drag);
    let mut water_pcm: Vec<f32> = vec![0.0; 1_024 * 2];
    let _: usize = water_audio.pull_interleaved_f32(water_pcm.as_mut_slice());
    assert!(
        water_pcm.iter().any(|sample: &f32| sample.abs() > 0.005),
        "water scene SFX and continuous bed must synthesize non-zero PCM"
    );
    let fs_cell: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
    let mut lazy_2d: DemoPhysicsScene =
        DemoPhysicsScene::create_lazy_arena_with_fullscreen(fs_cell);
    let arena_audio: GameAudioSession = GameAudioSession::with_headless(true);
    lazy_2d.set_game_audio(arena_audio.clone());
    let mut dash_in: InputState = InputState::new();
    dash_in.ingest(&WindowEvent::KeyDown(
        ev_wid,
        KeyEvent::new(KeyCode::Character('e'), Modifiers::default(), false),
    ));
    lazy_2d.fixed_update(1.0 / 60.0, &dash_in);
    assert!(lazy_2d.get_initialized());
    let mut pause_in: InputState = InputState::new();
    pause_in.ingest(&WindowEvent::KeyDown(
        ev_wid,
        KeyEvent::new(KeyCode::Character('p'), Modifiers::default(), false),
    ));
    lazy_2d.fixed_update(1.0 / 60.0, &pause_in);
    assert!(lazy_2d.get_paused());
    lazy_2d.fixed_update(1.0 / 60.0, &InputState::new());
    lazy_2d.fixed_update(1.0 / 60.0, &pause_in);
    assert!(!lazy_2d.get_paused());
    let mut reset_in: InputState = InputState::new();
    reset_in.ingest(&WindowEvent::KeyDown(
        ev_wid,
        KeyEvent::new(KeyCode::Character('r'), Modifiers::default(), false),
    ));
    lazy_2d.fixed_update(1.0 / 60.0, &reset_in);
    assert_eq!(lazy_2d.get_wave(), 1);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    let _: FrameStats = step_water_frames(&mut app, 8);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('m'), Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 2);
    state.freeze_for_background();
    state.restore_from_foreground();
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert_eq!(
        state.get_game_audio().metrics().get_state(),
        AudioOutputState::Paused
    );
}

#[test]
fn game3d_software_fallback_avoids_double_scaling_and_raises_static_resolution_budget() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 2.0).unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    let _: FrameStats = step_water_frames(&mut app, 4);
    let full_frame: Option<(u32, u32, f32, f32)> = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .find_map(|command: &DrawCommand| match command {
            DrawCommand::SharedImage {
                rect,
                width,
                height,
                ..
            } if *width >= 160 && *height >= 160 => {
                Some((*width, *height, rect.get_width(), rect.get_height()))
            }
            DrawCommand::Image { rect, buffer, .. }
                if buffer.get_width() >= 160 && buffer.get_height() >= 160 =>
            {
                Some((
                    buffer.get_width(),
                    buffer.get_height(),
                    rect.get_width(),
                    rect.get_height(),
                ))
            }
            _ => None,
        });
    let (full_w, full_h, rect_w, rect_h): (u32, u32, f32, f32) =
        full_frame.expect("static 3D frame must emit rendered image command");
    let expected_w: u32 =
        ViewportMetrics::compute_lossless_physical_dim(f64::from(rect_w.max(64.0)), 2.0)
            .clamp(160, 16_384);
    let expected_h: u32 =
        ViewportMetrics::compute_lossless_physical_dim(f64::from(rect_h.max(64.0)), 2.0)
            .clamp(160, 16_384);
    assert_eq!(
        (full_w, full_h),
        (expected_w, expected_h),
        "software 3D frame must render exact 1:1 physical dimensions without silent pixel caps, got {full_w}x{full_h} for rect {rect_w}x{rect_h}"
    );
    let _: bool = state.get_engine3d_tsr_idx().set_if_changed(0);
    let _: bool = state.get_engine3d_res_scale().set_if_changed(67.0);
    let _: FrameStats = step_water_frames(&mut app, 3);
    let scaled_frame: Option<(u32, u32)> = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .find_map(|command: &DrawCommand| match command {
            DrawCommand::SharedImage { width, height, .. } if *width >= 160 && *height >= 160 => {
                Some((*width, *height))
            }
            DrawCommand::Image { buffer, .. }
                if buffer.get_width() >= 160 && buffer.get_height() >= 160 =>
            {
                Some((buffer.get_width(), buffer.get_height()))
            }
            _ => None,
        });
    let (scaled_w, scaled_h): (u32, u32) =
        scaled_frame.expect("scaled 3D frame must emit rendered image command");
    let single_scaled_w: u32 = ((rect_w * 2.0 * 0.67).floor() as u32).min(full_w);
    assert!(
        scaled_w >= (single_scaled_w * 85) / 100,
        "non-TSR CPU 3D must not double-scale resolution_scale: expected width >= ~{}, got {scaled_w}x{scaled_h}",
        (single_scaled_w * 85) / 100
    );
    let _: bool = state.get_engine3d_res_scale().set_if_changed(125.0);
    let _: FrameStats = step_water_frames(&mut app, 2);
    let _: bool = state.get_engine3d_tsr_idx().set_if_changed(1);
    let _: FrameStats = step_water_frames(&mut app, 2);
    let mut zero_scale_cfg: RenderQualityConfig = state.get_engine3d_quality().get_untracked();
    zero_scale_cfg.set_resolution_scale(0.0);
    let _: bool = state.get_engine3d_quality().set_if_changed(zero_scale_cfg);
    let _: FrameStats = step_water_frames(&mut app, 2);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 6);
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let (mut hw_app, hw_state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Hardware).unwrap();
    let _: bool = hw_state
        .get_route()
        .set_if_changed(ROUTE_GAME_3D.to_string());
    let hw_frame: FrameStats = step_water_frames(&mut hw_app, 4);
    assert_ne!(hw_frame.get_frame_hash(), 0);
    let direct_q_sig: Signal<RenderQualityConfig> = Signal::new(RenderQualityConfig::default());
    let mut direct_scene: DemoOpenWorld3DScene = DemoOpenWorld3DScene::create_city(
        direct_q_sig,
        Signal::new(17.2),
        Signal::new(0),
        Signal::new(String::new()),
        Signal::new(0),
    );
    let mut zero_q: RenderQualityConfig = RenderQualityConfig::default();
    zero_q.set_resolution_scale(0.0);
    zero_q.set_dynamic_resolution(false);
    let _: bool = direct_q_sig.set_if_changed(zero_q);
    let bounds: Rect = Rect::new(0.0, 0.0, 1280.0, 720.0);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(1280.0, 720.0), 1.0);
    dl.set_direct_gpu_scene_enabled(true);
    {
        let mut ctx: GameRenderContext<'_> = GameRenderContext::new(bounds, &mut dl);
        direct_scene.render(0.5, &mut ctx);
    }
    assert!(
        direct_scene
            .get_renderer()
            .get_last_stats()
            .get_render_width()
            >= 640
    );
    let mut hi_q: RenderQualityConfig = RenderQualityConfig::default();
    hi_q.set_resolution_scale(1.25);
    hi_q.set_anti_aliasing(AntiAliasingMode::Fxaa);
    hi_q.set_dynamic_resolution(false);
    let _: bool = direct_q_sig.set_if_changed(hi_q);
    dl.reset(Size::new(1280.0, 720.0), 1.0);
    dl.set_direct_gpu_scene_enabled(true);
    {
        let mut ctx: GameRenderContext<'_> = GameRenderContext::new(bounds, &mut dl);
        direct_scene.render(0.5, &mut ctx);
    }
    assert!(
        direct_scene
            .get_renderer()
            .get_last_stats()
            .get_render_width()
            >= 1280
    );
    let mut sw_q: RenderQualityConfig = RenderQualityConfig::default();
    sw_q.set_resolution_scale(1.0);
    sw_q.set_anti_aliasing(AntiAliasingMode::Fxaa);
    let _: bool = direct_q_sig.set_if_changed(sw_q);
    let mut held_leases: Vec<PooledFrameLease> = Vec::new();
    while let Some(lease) = direct_scene.get_frame_pool().acquire(160, 160, 999) {
        held_leases.push(lease);
    }
    dl.reset(Size::new(320.0, 180.0), 1.0);
    dl.set_direct_gpu_scene_enabled(false);
    {
        let mut ctx: GameRenderContext<'_> =
            GameRenderContext::new(Rect::new(0.0, 0.0, 320.0, 180.0), &mut dl);
        direct_scene.render(0.5, &mut ctx);
    }
    assert!(!dl.get_commands().is_empty());
    for lease in held_leases.into_iter() {
        lease.release_now();
    }
    let small_bounds: Rect = Rect::new(0.0, 0.0, 320.0, 180.0);
    for _ in 0..8_usize {
        direct_scene.set_last_render_ms(120.0);
        direct_scene.get_mut_gpu_target().mark_world_dirty();
        dl.reset(Size::new(320.0, 180.0), 1.0);
        dl.set_direct_gpu_scene_enabled(false);
        let mut ctx: GameRenderContext<'_> = GameRenderContext::new(small_bounds, &mut dl);
        direct_scene.render(0.5, &mut ctx);
    }
    let reuses_before: u64 = direct_scene.get_gpu_target().get_hud_only_reuses();
    direct_scene.set_last_render_ms(120.0);
    dl.reset(Size::new(320.0, 180.0), 1.0);
    dl.set_direct_gpu_scene_enabled(false);
    {
        let mut ctx: GameRenderContext<'_> = GameRenderContext::new(small_bounds, &mut dl);
        direct_scene.render(0.0, &mut ctx);
    }
    assert!(
        direct_scene.get_gpu_target().get_hud_only_reuses() > reuses_before,
        "cached /game3d re-entry must reuse pooled frame even after DRS mutates resolution_scale and lod_bias"
    );
    ReactiveRuntime::reset();
}

#[test]
fn frozen_game_routes_do_not_silence_active_game_audio_on_switch() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    let _: FrameStats = step_water_frames(&mut app, 24);
    assert_eq!(
        state.get_game_audio().metrics().get_state(),
        AudioOutputState::Running
    );
    let sound_pt: Point = find_a11y_center(&app, GAME_AUDIO_LABEL_ON);
    assert!(
        sound_pt.get_x() >= 0.0 && sound_pt.get_y() >= 0.0,
        "Sound: On toggle button must be visible"
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(sound_pt.get_x(), sound_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(sound_pt.get_x(), sound_pt.get_y()),
    ));
    let _: FrameStats = step_water_frames(&mut app, 2);
    assert!(state.get_game_audio().is_muted());
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(sound_pt.get_x(), sound_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(sound_pt.get_x(), sound_pt.get_y()),
    ));
    let _: FrameStats = step_water_frames(&mut app, 2);
    assert!(!state.get_game_audio().is_muted());
    assert_eq!(
        state.get_game_audio().metrics().get_state(),
        AudioOutputState::Running
    );
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME.to_string());
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert_eq!(
        state.get_game_audio().metrics().get_state(),
        AudioOutputState::Running
    );
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert_eq!(
        state.get_game_audio().metrics().get_state(),
        AudioOutputState::Running
    );
    let _: bool = state.get_water_fullscreen_open().set_if_changed(true);
    let _: FrameStats = step_water_frames(&mut app, 4);
    for _ in 0..2_usize {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Character('m'), Modifiers::default(), false),
        ));
        app.dispatch_window_event(WindowEvent::KeyUp(
            wid,
            KeyEvent::new(KeyCode::Character('m'), Modifiers::default(), false),
        ));
        let _: FrameStats = step_water_frames(&mut app, 2);
    }
    assert!(!state.get_game_audio().is_muted());
    let _: bool = state.get_water_fullscreen_open().set_if_changed(false);
    let _: FrameStats = step_water_frames(&mut app, 2);
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert_eq!(
        state.get_game_audio().metrics().get_state(),
        AudioOutputState::Running,
        "returning to an earlier frozen game route must not be silenced by later frozen game routes"
    );
    let _: bool = state.get_engine3d_fullscreen_open().set_if_changed(true);
    let _: FrameStats = step_water_frames(&mut app, 4);
    for _ in 0..2_usize {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Character('m'), Modifiers::default(), false),
        ));
        app.dispatch_window_event(WindowEvent::KeyUp(
            wid,
            KeyEvent::new(KeyCode::Character('m'), Modifiers::default(), false),
        ));
        let _: FrameStats = step_water_frames(&mut app, 2);
    }
    assert!(!state.get_game_audio().is_muted());
    let _: bool = state.get_engine3d_fullscreen_open().set_if_changed(false);
    let _: FrameStats = step_water_frames(&mut app, 2);
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert_eq!(
        state.get_game_audio().metrics().get_state(),
        AudioOutputState::Paused,
        "leaving game routes to a non-game route must still silence and pause game audio"
    );
    ReactiveRuntime::reset();
}

fn find_visible_node_and_bounds_by_a11y(app: &App, label: &str) -> (NodeId, Option<NodeId>, Rect) {
    app.get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == label)
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some((nid, node.parent_id(), bounds));
                    }
                }
                None
            },
            None,
        )
        .unwrap_or_else(|| panic!("missing visible control `{label}`"))
}

fn find_visible_bounds_by_a11y(app: &App, label: &str) -> Rect {
    find_visible_node_and_bounds_by_a11y(app, label).2
}

fn find_visible_sibling_bounds_by_a11y(app: &App, parent: NodeId, label: &str) -> Rect {
    app.get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() || node.parent_id() != Some(parent) {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == label)
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_width() > 0.0
                        && bounds.get_height() > 0.0
                    {
                        return Some(bounds);
                    }
                }
                None
            },
            None,
        )
        .unwrap_or_else(|| panic!("missing visible sibling control `{label}`"))
}

fn find_visible_text_container_and_overflow(
    app: &App,
    needle: &str,
) -> (Option<NodeId>, Rect, Rect, TextOverflow) {
    app.get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if let NodeKind::Text(text) = node.get_kind()
                        && text.contains(needle)
                        && let Some(text_bounds) = tree.node_screen_bounds(nid)
                        && let Some(parent_id) = node.parent_id()
                        && let Some(parent_node) = tree.get_node(parent_id)
                        && let Some(parent_bounds) = tree.node_screen_bounds(parent_id)
                        && parent_bounds.get_width() > 0.0
                        && parent_bounds.get_height() > 0.0
                    {
                        return Some((
                            parent_node.parent_id(),
                            parent_bounds,
                            text_bounds,
                            node.style_ref().text_ref().get_overflow(),
                        ));
                    }
                }
                None
            },
            None,
        )
        .unwrap_or_else(|| panic!("missing visible text containing `{needle}`"))
}

fn find_node_parent_id(app: &App, nid: NodeId) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| tree.get_node(nid).and_then(SceneNode::parent_id),
        None,
    )
}

fn rects_overlap_strict(a: Rect, b: Rect) -> bool {
    a.get_x() < b.get_x() + b.get_width() - 0.5
        && b.get_x() < a.get_x() + a.get_width() - 0.5
        && a.get_y() < b.get_y() + b.get_height() - 0.5
        && b.get_y() < a.get_y() + a.get_height() - 0.5
}

#[test]
fn water_and_game_top_bars_never_overlap_and_ellipsis_overflow_across_viewports() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 8);
    let viewports: [(u32, u32, SafeAreaInsets); 5] = [
        (320, 568, SafeAreaInsets::default()),
        (360, 740, SafeAreaInsets::default()),
        (390, 844, SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0)),
        (768, 1024, SafeAreaInsets::default()),
        (1280, 800, SafeAreaInsets::default()),
    ];
    for &(vw, vh, safe) in viewports.iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
        let _: bool = state.get_water_fullscreen_open().set_if_changed(false);
        let _: FrameStats = step_water_frames(&mut app, 4);
        let inline_labels: [&str; 4] = ["Tilt L", "Tilt R", "Splash", "Sound: On"];
        let inline_rects: Vec<Rect> = inline_labels
            .iter()
            .map(|lbl: &&str| find_visible_bounds_by_a11y(&app, lbl))
            .collect();
        for i in 0..inline_rects.len() {
            for j in (i + 1)..inline_rects.len() {
                assert!(
                    !rects_overlap_strict(inline_rects[i], inline_rects[j]),
                    "water inline toolbar buttons {i} and {j} overlapped at {vw}x{vh}: {:?} vs {:?}",
                    inline_rects[i],
                    inline_rects[j]
                );
            }
        }
        let _: bool = state.get_water_fullscreen_open().set_if_changed(true);
        for muted in [false, true] {
            let _: bool = state.get_game_audio_muted().set_if_changed(muted);
            let _: FrameStats = step_water_frames(&mut app, 4);
            let (chip_bar_parent, chip_bounds, text_bounds, chip_overflow): (
                Option<NodeId>,
                Rect,
                Rect,
                TextOverflow,
            ) = find_visible_text_container_and_overflow(&app, "Gyroscope Liquid Water ·");
            let (_, exit_parent, exit_bounds): (NodeId, Option<NodeId>, Rect) =
                find_visible_node_and_bounds_by_a11y(&app, "Exit Fullscreen");
            let cluster_id: NodeId = exit_parent.expect("water exit button must live in cluster");
            let cluster_bar_parent: Option<NodeId> = find_node_parent_id(&app, cluster_id);
            assert_eq!(chip_bar_parent, cluster_bar_parent);
            let audio_bounds: Rect =
                find_visible_sibling_bounds_by_a11y(&app, cluster_id, "Sound: On");
            assert_eq!(chip_overflow, TextOverflow::Ellipsis);
            assert!(
                text_bounds.get_width() <= chip_bounds.get_width() + 0.5,
                "water hud text exceeded chip at {vw}x{vh} (muted={muted})"
            );
            assert!(
                !rects_overlap_strict(chip_bounds, audio_bounds),
                "water hud chip overlapped audio button at {vw}x{vh} (muted={muted}): {chip_bounds:?} vs {audio_bounds:?}"
            );
            assert!(
                !rects_overlap_strict(audio_bounds, exit_bounds),
                "water audio button overlapped exit button at {vw}x{vh} (muted={muted}): {audio_bounds:?} vs {exit_bounds:?}"
            );
            assert!(
                chip_bounds.get_x() + chip_bounds.get_width() + SPACE_SM
                    <= audio_bounds.get_x() + 0.5,
                "water hud chip gap < SPACE_SM at {vw}x{vh} (muted={muted}): chip={chip_bounds:?}, audio={audio_bounds:?}"
            );
            assert!(
                audio_bounds.get_x() + audio_bounds.get_width() + SPACE_XS
                    <= exit_bounds.get_x() + 0.5,
                "water corner cluster gap < SPACE_XS at {vw}x{vh} (muted={muted}): audio={audio_bounds:?}, exit={exit_bounds:?}"
            );
            assert!(chip_bounds.get_x() >= -0.5);
            assert!(exit_bounds.get_x() + exit_bounds.get_width() <= (vw as f32) + 0.5);
        }
        let _: bool = state.get_water_fullscreen_open().set_if_changed(false);
        let _: FrameStats = step_water_frames(&mut app, 2);
    }
    let _: bool = state.get_game_audio_muted().set_if_changed(false);
    for (route_path, is_3d) in [(ROUTE_GAME, false), (ROUTE_GAME_3D, true)] {
        let _: bool = state.get_route().set_if_changed(route_path.to_string());
        app.queue_window_command(WindowCommand::SetSize(wid, 320, 568));
        app.dispatch_window_event(WindowEvent::Resized(wid, 320, 568, 1.0));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
        if is_3d {
            let _: bool = state.get_engine3d_fullscreen_open().set_if_changed(true);
        } else {
            let _: bool = state.get_game_fullscreen_open().set_if_changed(true);
        }
        let _: FrameStats = step_water_frames(&mut app, 6);
        let (_, exit_parent, exit_bounds): (NodeId, Option<NodeId>, Rect) =
            find_visible_node_and_bounds_by_a11y(&app, "Exit Fullscreen");
        let cluster_id: NodeId = exit_parent.expect("game exit button must live in cluster");
        let audio_bounds: Rect = find_visible_sibling_bounds_by_a11y(&app, cluster_id, "Sound: On");
        assert!(
            !rects_overlap_strict(audio_bounds, exit_bounds),
            "{route_path} fullscreen audio overlapped exit at 320x568: {audio_bounds:?} vs {exit_bounds:?}"
        );
        assert!(
            audio_bounds.get_x() + audio_bounds.get_width() + SPACE_XS <= exit_bounds.get_x() + 0.5
        );
        assert!(audio_bounds.get_x() >= -0.5);
        assert!(exit_bounds.get_x() + exit_bounds.get_width() <= 320.5);
        if is_3d {
            let _: bool = state.get_engine3d_fullscreen_open().set_if_changed(false);
        } else {
            let _: bool = state.get_game_fullscreen_open().set_if_changed(false);
        }
        let _: FrameStats = step_water_frames(&mut app, 2);
    }
    ReactiveRuntime::reset();
}
