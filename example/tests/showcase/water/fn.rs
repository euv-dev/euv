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
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!state.has_water_scene_initialized());
    assert!(state.get_water_host().is_paused());
    assert_eq!(SHOWCASE_ROUTES.len(), 23);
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 8);
    assert!(!scene_contains_text_fragment(&app, "Shake"));
    let _: FrameStats = scroll_and_click_label(&mut app, "Rotate 90°");
    let _: FrameStats = step_water_frames(&mut app, 8);
    let rot_stats: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(
        rot_stats.get_gravity_x() > 8.0 && (rot_stats.get_tilt_angle_deg() - 90.0).abs() < 5.0,
        "expected Rotate 90° button to tilt gravity to +90deg, got gx={} tilt={}",
        rot_stats.get_gravity_x(),
        rot_stats.get_tilt_angle_deg()
    );
    assert!(
        rot_stats.get_kinetic_energy_mj() > 0.01,
        "expected Rotate 90° slosh to raise kinetic energy, got {}",
        rot_stats.get_kinetic_energy_mj()
    );
    assert!(state.get_water_buoyant_enabled().get_untracked());
    assert!(rot_stats.get_buoyant_body_count() > 0);
    let _: FrameStats = scroll_and_click_label(&mut app, "Buoyant Objects (Orb & Ice Cube)");
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(!state.get_water_buoyant_enabled().get_untracked());
    assert_eq!(
        state
            .get_water_stats()
            .get_untracked()
            .get_buoyant_body_count(),
        0
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Buoyant Objects (Orb & Ice Cube)");
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(state.get_water_buoyant_enabled().get_untracked());
    assert!(
        state
            .get_water_stats()
            .get_untracked()
            .get_buoyant_body_count()
            > 0
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Fullscreen");
    let fs_stats: FrameStats = step_water_frames(&mut app, 4);
    assert!(state.get_water_fullscreen_open().get_untracked());
    assert!(is_fullscreen_active());
    assert_ne!(fs_stats.get_frame_hash(), 0);
    let _: FrameStats = click_label(&mut app, "Exit Fullscreen");
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(!state.get_water_fullscreen_open().get_untracked());
    assert!(!is_fullscreen_active());
    let _: FrameStats = scroll_and_click_label(&mut app, "Fullscreen");
    let _: FrameStats = step_water_frames(&mut app, 3);
    assert!(state.get_water_fullscreen_open().get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = step_water_frames(&mut app, 3);
    assert!(!state.get_water_fullscreen_open().get_untracked());
    let _: FrameStats = scroll_and_click_label(&mut app, "Reset Water");
    let _: FrameStats = step_water_frames(&mut app, 4);
    let reset_stats: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(reset_stats.get_tilt_angle_deg().abs() < 3.0);
    let scene: GyroLiquidGameScene = state.get_or_init_water_scene();
    assert!(!scene.has_invalid_or_escaped_state());
}

#[test]
fn water_and_game3d_four_sided_safe_area_controls_are_clickable() {
    reset_reactive_runtime();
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
    let _: FrameStats = step_water_frames(&mut app, 8);
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
    let _: FrameStats = step_water_frames(&mut app, 4);
    let _: FrameStats = scroll_and_click_label(&mut app, "TSR 67%");
    let _: FrameStats = scroll_and_click_label(&mut app, "Rainy Night");
    let _: FrameStats = step_water_frames(&mut app, 6);
    assert_eq!(state.get_engine3d_tsr_idx().get_untracked(), 1);
    assert_eq!(state.get_engine3d_atmosphere_idx().get_untracked(), 1);
    app.dispatch_window_event(WindowEvent::Resized(wid, 852, 393, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0),
    ));
    let _: FrameStats = step_water_frames(&mut app, 6);
    let fs_pt_raw: Point = find_text_center(&app, "Fullscreen 3D");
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
    }
    let _: FrameStats = click_label(&mut app, "Fullscreen 3D");
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(is_fullscreen_active());
    let _: FrameStats = click_label(&mut app, "Camera");
    let _: FrameStats = step_water_frames(&mut app, 4);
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
    assert!(!is_fullscreen_active());
}

#[test]
fn shader_precompilation_ui_cards_on_render_game3d_and_water_are_interactive() {
    reset_reactive_runtime();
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
    assert!(scene_contains_text_fragment(
        &app,
        "3D PBR Shader Precompilation"
    ));
    let _: FrameStats = scroll_and_click_label(&mut app, "Precompile 3D PSO");
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(scene_contains_text_fragment(&app, "PSO 4/4"));
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 6);
    assert!(!scene_contains_text_fragment(&app, "Shake"));
    let _: FrameStats = scroll_and_click_label(&mut app, "Precompile Ocean PSO");
    let _: FrameStats = step_water_frames(&mut app, 4);
    assert!(scene_contains_text_fragment(&app, "Ocean PSO"));
    assert!(scene_contains_text_fragment(&app, "(4/4)"));
}

#[test]
fn water_top_right_exit_button_is_clickable_across_iphone_duo_postures() {
    reset_reactive_runtime();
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
        assert!(is_fullscreen_active());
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
            exit_bounds.get_width() >= 32.0 && exit_bounds.get_height() >= 32.0,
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
        assert!(!is_fullscreen_active());
    }
}
