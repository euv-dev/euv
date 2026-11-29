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
fn water_interactive_controls_rotate_shake_buoyancy_and_fullscreen_portal() {
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_water_frames(&mut app, 8);
    let _: FrameStats = scroll_and_click_label(&mut app, "Rotate 90°");
    let _: FrameStats = step_water_frames(&mut app, 8);
    let rot_stats: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(
        rot_stats.get_gravity_x() > 8.0 && (rot_stats.get_tilt_angle_deg() - 90.0).abs() < 5.0,
        "expected Rotate 90° button to tilt gravity to +90deg, got gx={} tilt={}",
        rot_stats.get_gravity_x(),
        rot_stats.get_tilt_angle_deg()
    );
    let _: FrameStats = scroll_and_click_label(&mut app, "Shake");
    let _: FrameStats = step_water_frames(&mut app, 6);
    let shake_stats: GyroLiquidStats = state.get_water_stats().get_untracked();
    assert!(
        shake_stats.get_kinetic_energy_mj() > 0.01,
        "expected Shake impulse to raise kinetic energy, got {}",
        shake_stats.get_kinetic_energy_mj()
    );
    assert!(state.get_water_buoyant_enabled().get_untracked());
    assert!(shake_stats.get_buoyant_body_count() > 0);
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
