use super::*;

fn focused_node(app: &App) -> Option<NodeId> {
    app.get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None)
}

fn focused_node_is_canvas(app: &App) -> bool {
    let focused: Option<NodeId> = focused_node(app);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            focused.is_some_and(|node_id: NodeId| {
                tree.get_node(node_id)
                    .is_some_and(|node: &SceneNode| matches!(node.get_kind(), NodeKind::Canvas(_)))
            })
        },
        false,
    )
}

fn primary_viewport_node(state: &ShowcaseState, route: &str) -> Option<NodeId> {
    state.primary_game_viewport(route)
}

fn primary_viewport_bounds(app: &App, state: &ShowcaseState, route: &str) -> Rect {
    let Some(viewport): Option<NodeId> = primary_viewport_node(state, route) else {
        panic!("primary viewport recorded for {route}");
    };
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(viewport).unwrap_or_else(|| {
                tree.get_node(viewport)
                    .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                    .unwrap_or_default()
            })
        },
        Rect::default(),
    )
}

fn dispatch_key(app: &mut App, code: KeyCode) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
}

fn release_key(app: &mut App, code: KeyCode) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyUp(
        wid,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
}

fn enter_route(app: &mut App, state: &ShowcaseState, route: &'static str, frames: usize) {
    let _: bool = state.get_route().set_if_changed(route.to_string());
    for _ in 0..frames.max(24) {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
}

fn visible_fullscreen_enter_count(app: &App) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .filter(|(idx, node): &(usize, &SceneNode)| {
                    if !node.get_alive() {
                        return false;
                    }
                    let node_id: NodeId = NodeId::new(*idx as u32, node.get_generation());
                    if !tree.is_node_visible(node_id) {
                        return false;
                    }
                    let has_label: bool = node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_label() == "Fullscreen");
                    has_label
                })
                .count()
        },
        0,
    )
}

fn find_button_node(app: &App, label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (index, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let node_id: NodeId = NodeId::new(index as u32, node.get_generation());
                if !tree.is_node_visible(node_id) {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == A11yRole::Button && props.get_label() == label
                }) {
                    return Some(node_id);
                }
            }
            None
        },
        None,
    )
}

fn first_text_color(tree: &SceneTree, root: NodeId) -> Option<Color> {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(node_id) = stack.pop() {
        let node: &SceneNode = tree.get_node(node_id)?;
        if let NodeKind::Text(_) = node.get_kind() {
            return Some(node.style_ref().get_text().get_color());
        }
        stack.extend(tree.children_iter(node_id));
    }
    None
}

#[test]
fn inline_controls_use_hover_invariant_outline_surface_across_all_themes() {
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            ReactiveRuntime::reset();
            let (mut app, state): (App, ShowcaseState) =
                create_showcase_app(true, RenderMode::Software).unwrap();
            state.get_theme().select_scheme(scheme);
            let _: bool = state.get_theme().get_mode().set_if_changed(mode);
            let _: FrameStats = app.step_frame().unwrap();
            let _: bool = state.get_route().set_if_changed(ROUTE_GAME.to_string());
            for _ in 0..4 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let expected: SurfaceColors = tokens.get_palette().interaction_colors(
                InteractionRole::OutlineSurface,
                false,
                false,
                false,
            );
            for label in ["Dash", "Sound: On"] {
                let node_id: NodeId = find_button_node(&app, label)
                    .unwrap_or_else(|| panic!("missing inline control {label}"));
                app.get_scene().with_read(
                    |tree: &SceneTree| {
                        let node: &SceneNode = tree.get_node(node_id).unwrap();
                        assert_eq!(
                            node.style_ref().get_paint().background_color(),
                            Some(expected.get_bg()),
                            "{scheme:?} {mode:?} {label} background"
                        );
                        assert_eq!(
                            node.style_ref().get_paint().get_border(),
                            Border::new(
                                tokens.get_geometry().get_border_width(),
                                expected.get_border()
                            ),
                            "{scheme:?} {mode:?} {label} border"
                        );
                        assert_eq!(
                            first_text_color(tree, node_id),
                            Some(expected.get_fg()),
                            "{scheme:?} {mode:?} {label} foreground"
                        );
                    },
                    (),
                );
                let hover_point: Point = find_a11y_center(&app, label);
                let window_id: WindowId = app.get_window_state().get_id();
                app.dispatch_window_event(WindowEvent::PointerMove(
                    window_id,
                    PointerEvent::mouse(hover_point.get_x(), hover_point.get_y()),
                ));
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                app.get_scene().with_read(
                    |tree: &SceneTree| {
                        let node: &SceneNode = tree.get_node(node_id).unwrap();
                        assert_eq!(
                            node.style_ref().get_paint().get_border(),
                            Border::new(
                                tokens.get_geometry().get_border_width(),
                                expected.get_border()
                            ),
                            "{scheme:?} {mode:?} {label} hover border"
                        );
                        assert_eq!(
                            first_text_color(tree, node_id),
                            Some(expected.get_fg()),
                            "{scheme:?} {mode:?} {label} hover foreground"
                        );
                    },
                    (),
                );
            }
            ReactiveRuntime::reset();
        }
    }
}

#[test]
fn route_entry_autofocuses_primary_game_viewports_before_pointer_click() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = open_nav_and_click(&mut app, NAV_LABEL_GAME);
    assert_eq!(state.get_route().get_untracked(), ROUTE_GAME);
    assert!(focused_node_is_canvas(&app));
    let routes: [&'static str; 4] = [ROUTE_GAME, ROUTE_GAME_3D, ROUTE_WATER, ROUTE_BLENDER];
    for route in routes {
        enter_route(&mut app, &state, route, 10);
        assert!(
            focused_node_is_canvas(&app),
            "route {route} must autofocus its viewport"
        );
        let wid: WindowId = app.get_window_state().get_id();
        match route {
            ROUTE_GAME => {
                app.dispatch_window_event(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::ArrowRight, Modifiers::default(), false),
                ));
                assert!(
                    state
                        .get_game_host()
                        .get_input()
                        .borrow()
                        .is_key_down(KeyCode::ArrowRight)
                );
                app.dispatch_window_event(WindowEvent::KeyUp(
                    wid,
                    KeyEvent::new(KeyCode::ArrowRight, Modifiers::default(), false),
                ));
            }
            ROUTE_GAME_3D => {
                app.dispatch_window_event(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
                ));
                assert!(
                    state
                        .get_game3d_host()
                        .get_input()
                        .borrow()
                        .is_key_down(KeyCode::Character('w'))
                );
                app.dispatch_window_event(WindowEvent::KeyUp(
                    wid,
                    KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
                ));
            }
            ROUTE_WATER => {
                app.dispatch_window_event(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::ArrowRight, Modifiers::default(), false),
                ));
                assert!(
                    state
                        .get_water_host()
                        .get_input()
                        .borrow()
                        .is_key_down(KeyCode::ArrowRight)
                );
                app.dispatch_window_event(WindowEvent::KeyUp(
                    wid,
                    KeyEvent::new(KeyCode::ArrowRight, Modifiers::default(), false),
                ));
            }
            ROUTE_BLENDER => {
                let before: f32 = state
                    .blender_group()
                    .get_camera()
                    .get_untracked()
                    .get_target()
                    .get_x();
                dispatch_key(&mut app, KeyCode::ArrowRight);
                let after: f32 = state
                    .blender_group()
                    .get_camera()
                    .get_untracked()
                    .get_target()
                    .get_x();
                assert_ne!(before, after);
                release_key(&mut app, KeyCode::ArrowRight);
            }
            _ => {}
        }
    }
    enter_route(&mut app, &state, ROUTE_OVERVIEW, 3);
    enter_route(&mut app, &state, ROUTE_GAME, 3);
    assert!(focused_node_is_canvas(&app));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    let _: Vec<(EventHandler, Event)> = app
        .get_scene()
        .with_write(|tree: &mut SceneTree| tree.update_focus(None), Vec::new());
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(focused_node_is_canvas(&app));
    ReactiveRuntime::reset();
}

#[test]
fn route_entry_preserves_explicit_input_click_focus_opt_out() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_FORMS, 4);
    let input_point: Point = find_input_center_by_placeholder(&app, "Enter handle...");
    let _: FrameStats = click_at(&mut app, input_point);
    assert!(state.get_input_focus_opt_out().get());
    enter_route(&mut app, &state, ROUTE_GAME, 3);
    assert!(!focused_node_is_canvas(&app));
    let bounds: Rect = primary_viewport_bounds(&app, &state, ROUTE_GAME);
    let _: FrameStats = click_at(
        &mut app,
        Point::new(
            bounds.get_x() + bounds.get_width() * 0.5,
            bounds.get_y() + bounds.get_height() * 0.5,
        ),
    );
    assert!(focused_node_is_canvas(&app));
    dispatch_key(&mut app, KeyCode::ArrowRight);
    assert!(
        state
            .get_game_host()
            .get_input()
            .borrow()
            .is_key_down(KeyCode::ArrowRight)
    );
    release_key(&mut app, KeyCode::ArrowRight);
    ReactiveRuntime::reset();
}

#[test]
fn inline_keyboard_controls_drive_each_route() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_GAME, 5);
    for code in [KeyCode::ArrowRight, KeyCode::Character('w'), KeyCode::Space] {
        dispatch_key(&mut app, code);
        assert!(state.get_game_host().get_input().borrow().is_key_down(code));
        release_key(&mut app, code);
    }
    enter_route(&mut app, &state, ROUTE_GAME_3D, 8);
    for code in [KeyCode::Character('w'), KeyCode::Space] {
        dispatch_key(&mut app, code);
        assert!(
            state
                .get_game3d_host()
                .get_input()
                .borrow()
                .is_key_down(code)
        );
        release_key(&mut app, code);
    }
    let camera_before: u8 = state.get_engine3d_camera_mode().get_untracked();
    dispatch_key(&mut app, KeyCode::Character('c'));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    release_key(&mut app, KeyCode::Character('c'));
    assert_ne!(
        state.get_engine3d_camera_mode().get_untracked(),
        camera_before
    );
    dispatch_key(&mut app, KeyCode::Character('1'));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    release_key(&mut app, KeyCode::Character('1'));
    assert_eq!(state.get_engine3d_vehicle_idx().get_untracked(), 0);
    dispatch_key(&mut app, KeyCode::Character('2'));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    release_key(&mut app, KeyCode::Character('2'));
    assert_eq!(state.get_engine3d_vehicle_idx().get_untracked(), 1);
    enter_route(&mut app, &state, ROUTE_WATER, 6);
    for code in [KeyCode::ArrowRight, KeyCode::Character('w'), KeyCode::Space] {
        dispatch_key(&mut app, code);
        assert!(
            state
                .get_water_host()
                .get_input()
                .borrow()
                .is_key_down(code)
        );
        release_key(&mut app, code);
    }
    enter_route(&mut app, &state, ROUTE_BLENDER, 6);
    let target_before: f32 = state
        .blender_group()
        .get_camera()
        .get_untracked()
        .get_target()
        .get_x();
    dispatch_key(&mut app, KeyCode::ArrowRight);
    release_key(&mut app, KeyCode::ArrowRight);
    assert_ne!(
        state
            .blender_group()
            .get_camera()
            .get_untracked()
            .get_target()
            .get_x(),
        target_before
    );
    dispatch_key(&mut app, KeyCode::Character('2'));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    release_key(&mut app, KeyCode::Character('2'));
    assert_eq!(state.get_blender_active_tab().get_untracked(), 1);
    dispatch_key(&mut app, KeyCode::Character('1'));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    release_key(&mut app, KeyCode::Character('1'));
    assert_eq!(state.get_blender_active_tab().get_untracked(), 0);
    ReactiveRuntime::reset();
}

#[test]
fn game_pointer_click_and_hold_fire_with_drag_aiming() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_GAME, 5);
    let bounds: Rect = primary_viewport_bounds(&app, &state, ROUTE_GAME);
    let before: Game2dPlayabilityStats = state.get_game_playability_stats().get();
    let click_point: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.25,
        bounds.get_y() + bounds.get_height() * 0.35,
    );
    let _: FrameStats = click_at(&mut app, click_point);
    let after_click: Game2dPlayabilityStats = state.get_game_playability_stats().get();
    assert!(after_click.get_fire_count() > before.get_fire_count());
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(click_point.get_x(), click_point.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let drag_point: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.8,
        bounds.get_y() + bounds.get_height() * 0.7,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(drag_point.get_x(), drag_point.get_y()),
    ));
    for _ in 0..12 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(drag_point.get_x(), drag_point.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let after_drag: Game2dPlayabilityStats = state.get_game_playability_stats().get();
    assert!(after_drag.get_fire_count() > after_click.get_fire_count());
    assert!((after_drag.get_aim_rad() - after_click.get_aim_rad()).abs() > 0.01);
    ReactiveRuntime::reset();
}

fn game_pointer_gesture_metrics(app: &mut App, state: &ShowcaseState) -> (u64, f32) {
    dispatch_key(app, KeyCode::Character('r'));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    release_key(app, KeyCode::Character('r'));
    let bounds: Rect = primary_viewport_bounds(app, state, ROUTE_GAME);
    let before: Game2dPlayabilityStats = state.get_game_playability_stats().get();
    assert_eq!(before.get_ticks(), 0);
    let click_point: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.25,
        bounds.get_y() + bounds.get_height() * 0.35,
    );
    let _: FrameStats = click_at(app, click_point);
    let after_click: Game2dPlayabilityStats = state.get_game_playability_stats().get();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(click_point.get_x(), click_point.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let drag_point: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.8,
        bounds.get_y() + bounds.get_height() * 0.7,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(drag_point.get_x(), drag_point.get_y()),
    ));
    for _ in 0..12 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(drag_point.get_x(), drag_point.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let after_drag: Game2dPlayabilityStats = state.get_game_playability_stats().get();
    let fire_delta: u64 = after_drag.get_fire_count() - before.get_fire_count();
    let aim_delta: f32 = (after_drag.get_aim_rad() - after_click.get_aim_rad()).abs();
    (fire_delta, aim_delta)
}

#[test]
fn game_fullscreen_pointer_drag_and_fire_match_inline() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_GAME, 5);
    let (inline_fire, inline_aim_delta): (u64, f32) =
        game_pointer_gesture_metrics(&mut app, &state);
    assert!(inline_fire > 0);
    assert!(inline_aim_delta > 0.1);
    let inline_viewport: NodeId = primary_viewport_node(&state, ROUTE_GAME).unwrap();
    let enter_point: Point = find_a11y_center(&app, "Fullscreen");
    let _: FrameStats = click_at(&mut app, enter_point);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_game_fullscreen_open().get_untracked());
    assert_ne!(
        primary_viewport_node(&state, ROUTE_GAME),
        Some(inline_viewport)
    );
    let (fullscreen_fire, fullscreen_aim_delta): (u64, f32) =
        game_pointer_gesture_metrics(&mut app, &state);
    assert!(fullscreen_fire > 0);
    assert!(
        fullscreen_aim_delta > 0.1,
        "fullscreen pointer drag changed aim by only {} radians",
        fullscreen_aim_delta
    );
    assert_eq!(fullscreen_fire, inline_fire);
    ReactiveRuntime::reset();
}

#[test]
fn inline_quick_action_buttons_exist_and_work() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_GAME, 5);
    for label in ["Fire", "Dash", "Pause", "Reset"] {
        assert!(
            find_a11y_center(&app, label).get_x() >= 0.0,
            "missing /game action {label}"
        );
    }
    let dash_before: u64 = state.get_game_playability_stats().get().get_dash_count();
    let _: FrameStats = click_label(&mut app, "Dash");
    assert!(state.get_game_playability_stats().get().get_dash_count() > dash_before);
    let _: FrameStats = click_label(&mut app, "Pause");
    assert!(state.get_game_playability_stats().get().get_paused());
    let reset_before: u64 = state.get_game_playability_stats().get().get_reset_count();
    let _: FrameStats = scroll_and_click_label(&mut app, "Reset");
    let reset_stats: Game2dPlayabilityStats = state.get_game_playability_stats().get();
    assert!(reset_stats.get_reset_count() > reset_before);
    assert!(!reset_stats.get_paused());
    let fire_before: u64 = reset_stats.get_fire_count();
    let _: FrameStats = click_label(&mut app, "Fire");
    assert!(state.get_game_playability_stats().get().get_fire_count() > fire_before);
    enter_route(&mut app, &state, ROUTE_GAME_3D, 8);
    for label in ["Boost", "Camera", "Vehicle"] {
        assert!(
            find_a11y_center(&app, label).get_x() >= 0.0,
            "missing /game3d action {label}"
        );
    }
    let camera_before: u8 = state.get_engine3d_camera_mode().get_untracked();
    let _: FrameStats = click_label(&mut app, "Camera");
    assert_ne!(
        state.get_engine3d_camera_mode().get_untracked(),
        camera_before
    );
    let vehicle_before: usize = state.get_engine3d_vehicle_idx().get_untracked();
    let _: FrameStats = click_label(&mut app, "Vehicle");
    assert_ne!(
        state.get_engine3d_vehicle_idx().get_untracked(),
        vehicle_before
    );
    let boost_point: Point = find_a11y_center(&app, "Boost");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(boost_point.get_x(), boost_point.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(state.get_engine3d_touch_boost().get_untracked());
    assert_ne!(state.get_engine3d_drive_state().get_untracked() & 1, 0);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(boost_point.get_x(), boost_point.get_y()),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(!state.get_engine3d_touch_boost().get_untracked());
    enter_route(&mut app, &state, ROUTE_WATER, 6);
    for label in ["Tilt L", "Tilt R", "Splash"] {
        assert!(
            find_a11y_center(&app, label).get_x() >= 0.0,
            "missing /water action {label}"
        );
    }
    let tilt_before: f32 = state.get_water_stats().get_untracked().get_tilt_angle_deg();
    let _: FrameStats = click_label(&mut app, "Tilt L");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let tilt_after_left: f32 = state.get_water_stats().get_untracked().get_tilt_angle_deg();
    assert!((tilt_after_left - tilt_before).abs() > 0.01);
    let _: FrameStats = click_label(&mut app, "Tilt R");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let tilt_after_right: f32 = state.get_water_stats().get_untracked().get_tilt_angle_deg();
    assert!((tilt_after_right - tilt_after_left).abs() > 0.01);
    let energy_before: f32 = state
        .get_water_stats()
        .get_untracked()
        .get_kinetic_energy_mj();
    let _: FrameStats = click_label(&mut app, "Splash");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(
        state
            .get_water_stats()
            .get_untracked()
            .get_kinetic_energy_mj()
            > energy_before
    );
    ReactiveRuntime::reset();
}

#[test]
fn fullscreen_entry_focuses_portal_and_exit_restores_inline_viewport() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_GAME, 5);
    let inline: NodeId = primary_viewport_node(&state, ROUTE_GAME).unwrap();
    let enter_point: Point = find_a11y_center(&app, "Fullscreen");
    let _: FrameStats = click_at(&mut app, enter_point);
    for _ in 0..3 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_game_fullscreen_open().get_untracked());
    assert!(focused_node_is_canvas(&app));
    assert_ne!(focused_node(&app), Some(inline));
    dispatch_key(&mut app, KeyCode::ArrowRight);
    assert!(
        state
            .get_game_host()
            .get_input()
            .borrow()
            .is_key_down(KeyCode::ArrowRight)
    );
    release_key(&mut app, KeyCode::ArrowRight);
    let exit_point: Point = find_a11y_center(&app, "Exit Fullscreen");
    let _: FrameStats = click_at(&mut app, exit_point);
    for _ in 0..3 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!state.get_game_fullscreen_open().get_untracked());
    assert_eq!(focused_node(&app), Some(inline));
    ReactiveRuntime::reset();
}

#[test]
fn extreme_viewports_render_without_panics_and_one_visible_fullscreen_enter() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let routes: [&'static str; 4] = [ROUTE_GAME, ROUTE_GAME_3D, ROUTE_WATER, ROUTE_BLENDER];
    let sizes: [(u32, u32); 2] = [(0, 0), (120, 200)];
    for route in routes {
        enter_route(&mut app, &state, route, 5);
        for (width, height) in sizes {
            app.dispatch_window_event(WindowEvent::Resized(wid, width, height, 1.0));
            for _ in 0..3 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            assert_eq!(
                visible_fullscreen_enter_count(&app),
                1,
                "route {route} at {width}x{height}"
            );
        }
    }
    assert!(!state.record_visible_game_viewport(ROUTE_GAME, "NonexistentViewportLabel"));
    enter_route(&mut app, &state, ROUTE_GAME, 4);
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    dispatch_key(&mut app, KeyCode::Space);
    for _ in 0..4 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    release_key(&mut app, KeyCode::Space);
    if let Ok(_guard) = state.get_primary_game_viewports().try_borrow_mut() {
        assert!(state.primary_game_viewport(ROUTE_GAME).is_none());
        state.record_primary_game_viewport(ROUTE_GAME, NodeId::default());
    }
    if let Some(vp_node) = state.primary_game_viewport(ROUTE_GAME) {
        state.record_primary_game_viewport(ROUTE_GAME, vp_node);
        let focus_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
        let focus_hits_c: Rc<Cell<u32>> = Rc::clone(&focus_hits);
        let inp_id: NodeId = app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(None);
                if let Some(node) = tree.get_node_mut(vp_node) {
                    node.get_mut_handlers()
                        .set_on_focus(Some(Rc::new(RefCell::new(move |_: &Event| {
                            focus_hits_c.set(focus_hits_c.get() + 1);
                        }))));
                }
                let created_inp: NodeId =
                    tree.create_node(NodeKind::Input(InputNodeState::default()), Style::default());
                if let Some(inp_node) = tree.get_node_mut(created_inp) {
                    inp_node.get_mut_interaction().set_focusable(true);
                }
                created_inp
            },
            NodeId::default(),
        );
        let _: bool = state.focus_primary_game_viewport_with_context(ROUTE_GAME, app.get_context());
        assert!(focus_hits.get() >= 1);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(inp_id));
            },
            (),
        );
        assert!(!state.focus_primary_game_viewport_with_context(ROUTE_GAME, app.get_context()));
    }
    ReactiveRuntime::reset();
}

fn measure_game2d_touch_travel(app_ref: &mut App, st: &ShowcaseState) -> f32 {
    dispatch_key(app_ref, KeyCode::Character('r'));
    let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
    release_key(app_ref, KeyCode::Character('r'));
    let bounds: Rect = primary_viewport_bounds(app_ref, st, ROUTE_GAME);
    let start_stats: Game2dPlayabilityStats = st.get_game_playability_stats().get();
    let touch_start: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.35,
        bounds.get_y() + bounds.get_height() * 0.50,
    );
    let touch_drag: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.80,
        bounds.get_y() + bounds.get_height() * 0.25,
    );
    let touch_center: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.50,
        bounds.get_y() + bounds.get_height() * 0.50,
    );
    let touch_oob: Point = Point::new(
        bounds.get_x() + bounds.get_width() + 40.0,
        bounds.get_y() + bounds.get_height() * 0.25,
    );
    let window_id: WindowId = app_ref.get_window_state().get_id();
    app_ref.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::touch(1, touch_center.get_x(), touch_center.get_y()),
    ));
    let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
    app_ref.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::touch(1, touch_center.get_x(), touch_center.get_y()),
    ));
    let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
    app_ref.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::touch(1, touch_start.get_x(), touch_start.get_y()),
    ));
    let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
    app_ref.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::touch(1, touch_drag.get_x(), touch_drag.get_y()),
    ));
    for _ in 0..14 {
        let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
    }
    app_ref.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::touch(1, touch_oob.get_x(), touch_oob.get_y()),
    ));
    for _ in 0..4 {
        let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
    }
    app_ref.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::touch(1, touch_oob.get_x(), touch_oob.get_y()),
    ));
    let _: FrameStats = app_ref.step_game_frame(1.0 / 60.0).unwrap();
    let end_stats: Game2dPlayabilityStats = st.get_game_playability_stats().get();
    (end_stats.get_player_x() - start_stats.get_player_x())
        .hypot(end_stats.get_player_y() - start_stats.get_player_y())
}

fn invoke_permission_button_click(app_ref: &mut App, nid: NodeId) {
    let handler_opt: Option<EventHandler> = app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(nid).and_then(|node_entry: &SceneNode| {
                node_entry
                    .get_handlers()
                    .handler_for(&EventKind::Click(Point::default()))
            })
        },
        None,
    );
    if let Some(handler) = handler_opt
        && let Ok(mut cb) = handler.try_borrow_mut()
    {
        cb(&Event::new(nid, EventKind::Click(Point::default())));
    }
    let _: FrameStats = app_ref.step_frame().unwrap();
}

#[test]
fn game_touch_drag_moves_player_in_inline_and_fullscreen() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_GAME, 5);
    let inline_travel: f32 = measure_game2d_touch_travel(&mut app, &state);
    assert!(
        inline_travel > 25.0,
        "expected inline 2D touch drag to move player >25px, moved {inline_travel:.2}px"
    );
    let enter_point: Point = find_a11y_center(&app, "Fullscreen");
    let _: FrameStats = click_at(&mut app, enter_point);
    for _ in 0..6 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(state.get_game_fullscreen_open().get_untracked());
    let fs_travel: f32 = measure_game2d_touch_travel(&mut app, &state);
    assert!(
        fs_travel > 25.0,
        "expected fullscreen 2D touch drag to move player >25px, moved {fs_travel:.2}px"
    );
    ReactiveRuntime::reset();
}

#[test]
fn window_permissions_request_and_deny_display_acquired_info() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 900, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    enter_route(&mut app, &state, ROUTE_WINDOW, 4);
    assert_eq!(
        state.get_permission_info_snapshots().get_untracked().len(),
        14
    );
    let _: FrameStats = click_label(&mut app, "Request Camera Permission");
    let cam_line: String = state.get_camera_perm_status().get_untracked();
    assert!(
        cam_line.contains("Acquired:"),
        "expected Camera permission card to show acquired capability info, got: {cam_line}"
    );
    let cam_slot: String = state.get_permission_info_snapshots().get_untracked()[0].clone();
    assert!(
        cam_slot.contains("Acquired:") && cam_slot.contains("1080p@30"),
        "expected Camera matrix slot to sync acquired info, got: {cam_slot}"
    );
    SystemCapabilities::cache_clipboard_text("euv-round3-clipboard-probe");
    let mut request_nodes: Vec<NodeId> = Vec::new();
    let mut deny_nodes: Vec<NodeId> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if let Some(a11y) = node.a11y_props_ref() {
                    if a11y.get_label() == "Request" {
                        request_nodes.push(nid);
                    } else if a11y.get_label() == "Deny" {
                        deny_nodes.push(nid);
                    }
                }
            }
        },
        (),
    );
    assert_eq!(request_nodes.len(), 14);
    assert_eq!(deny_nodes.len(), 14);
    for &req_nid in request_nodes.iter() {
        invoke_permission_button_click(&mut app, req_nid);
    }
    let after_req_infos: Vec<String> = state.get_permission_info_snapshots().get_untracked();
    for (idx, info) in after_req_infos.iter().enumerate() {
        assert!(
            info.contains("Acquired:") || info.contains("Unsupported on"),
            "permission slot {idx} missing acquired capability readout: {info}"
        );
    }
    assert!(
        after_req_infos[11].contains("Acquired:")
            && (after_req_infos[11].contains("clipboard")
                || after_req_infos[11].contains("Clipboard")),
        "expected ClipboardRead acquired readout, got: {}",
        after_req_infos[11]
    );
    invoke_permission_button_click(&mut app, deny_nodes[1]);
    let after_deny_mic: String = state.get_permission_info_snapshots().get_untracked()[1].clone();
    assert!(
        after_deny_mic.contains("Access Denied"),
        "expected Denied readout for Microphone, got: {after_deny_mic}"
    );
    assert_eq!(
        state.get_permission_statuses().get_untracked()[1],
        PermissionStatus::Denied
    );
    assert!(format_clipboard_acquired_info(None, "clipboard-read").contains("clipboard empty"));
    assert!(
        format_clipboard_acquired_info(Some(String::new()), "clipboard-read")
            .contains("clipboard empty")
    );
    assert!(
        format_clipboard_acquired_info(Some("short\ntext".to_string()), "clipboard-read")
            .contains("short text")
    );
    assert!(format_clipboard_acquired_info(Some("x".repeat(64)), "clipboard-read").contains("..."));
    let ctx_ref: &Context = app.get_context();
    let unsup_desc: PermissionDescriptor = PermissionDescriptor::new(
        SystemPermission::Bluetooth,
        PlatformKind::Web,
        "bluetooth".to_string(),
        "test".to_string(),
        PermissionStatus::Unsupported,
    );
    assert!(
        collect_acquired_permission_info(
            SystemPermission::Bluetooth,
            &unsup_desc,
            PlatformKind::Web,
            ctx_ref
        )
        .contains("Unsupported on")
    );
    let denied_desc: PermissionDescriptor = PermissionDescriptor::new(
        SystemPermission::Camera,
        PlatformKind::MacOs,
        "camera".to_string(),
        "test".to_string(),
        PermissionStatus::Denied,
    );
    assert!(
        collect_acquired_permission_info(
            SystemPermission::Camera,
            &denied_desc,
            PlatformKind::MacOs,
            ctx_ref
        )
        .contains("Access Denied")
    );
    let restricted_desc: PermissionDescriptor = PermissionDescriptor::new(
        SystemPermission::Camera,
        PlatformKind::MacOs,
        "camera".to_string(),
        "test".to_string(),
        PermissionStatus::Restricted,
    );
    assert!(
        collect_acquired_permission_info(
            SystemPermission::Camera,
            &restricted_desc,
            PlatformKind::MacOs,
            ctx_ref
        )
        .contains("Access Restricted")
    );
    assert!(!update_permission_vec_slot(
        state.get_permission_info_snapshots(),
        99,
        "oob".to_string()
    ));
    SystemCapabilities::clear_clipboard_cache();
    ReactiveRuntime::reset();
}

#[test]
fn showcase_representative_routes_pass_idle_layout_stability_audit() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 820, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let routes: [&str; 5] = [
        ROUTE_OVERVIEW,
        ROUTE_CONTROLS,
        ROUTE_DATA,
        ROUTE_SETTINGS,
        ROUTE_WINDOW,
    ];
    for route in routes {
        enter_route(&mut app, &state, route, 4);
        let stability: UiAnomalyReport =
            UiAnomalyAuditor::audit_idle_layout_stability(&mut app, 4, 0.5)
                .expect("idle layout stability probe must execute");
        assert!(
            stability.is_clean(),
            "route {route} exhibited idle layout jitter: {stability}"
        );
    }
    ReactiveRuntime::reset();
}
