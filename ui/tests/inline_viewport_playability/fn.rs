use super::*;

fn headless_app(width: u32, height: u32) -> App {
    let mut window: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_window(window);
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    match App::new(config) {
        Ok(app) => app,
        Err(error) => panic!("{}", error),
    }
}

fn find_canvas_by_label(app: &App, label: &str) -> NodeId {
    app.get_scene()
        .with_read(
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
                        props.get_label() == label
                            && matches!(props.get_role(), A11yRole::Canvas | A11yRole::Image)
                    }) {
                        return Some(node_id);
                    }
                }
                None
            },
            None,
        )
        .unwrap_or_else(|| panic!("missing canvas {label}"))
}

fn canvas_center(app: &App, canvas: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree.node_screen_bounds(canvas).unwrap_or_else(|| {
                tree.get_node(canvas)
                    .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                    .unwrap_or_default()
            });
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    )
}

fn pointer_down(app: &mut App, point: Point) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
}

fn pointer_move(app: &mut App, point: Point) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
}

fn pointer_cancel(app: &mut App) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerCancel(window_id, 0));
}

fn key_down(app: &mut App, code: KeyCode) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        window_id,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
}

fn key_up(app: &mut App, code: KeyCode) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyUp(
        window_id,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
}

fn assert_canvas_interaction_contract(app: &App, canvas: NodeId) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let node: &SceneNode = tree
                .get_node(canvas)
                .unwrap_or_else(|| panic!("canvas node"));
            assert!(node.get_interaction().get_focusable());
            assert!(node.style_ref().get_paint().get_stop_scroll_propagation());
        },
        (),
    );
}

fn count_visible_fullscreen_buttons(app: &App) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .filter(|(index, node): &(usize, &SceneNode)| {
                    if !node.get_alive() {
                        return false;
                    }
                    let node_id: NodeId = NodeId::new(*index as u32, node.get_generation());
                    tree.is_node_visible(node_id)
                        && node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                            props.get_role() == A11yRole::Button
                                && props.get_label() == "Fullscreen"
                        })
                })
                .count()
        },
        0,
    )
}

#[test]
fn fluid_inline_pointer_focus_enables_keyboard_and_cancel_stops_stirring() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let solver: Signal<EuvFluidSolverKind> = Signal::new(EuvFluidSolverKind::OceanBuoyancy);
    let status: Signal<String> = Signal::new(String::new());
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = headless_app(800, 600);
    let _: NodeId = app.mount(move || {
        EuvFluidViewport::new(tokens)
            .solver_sig(solver)
            .status_sig(status)
            .fullscreen_sig(fullscreen)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let canvas: NodeId = find_canvas_by_label(&app, "Interactive Fluid Simulation Canvas");
    assert_canvas_interaction_contract(&app, canvas);
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(canvas)
    );
    key_down(&mut app, KeyCode::Character('2'));
    key_up(&mut app, KeyCode::Character('2'));
    assert_eq!(solver.get_untracked(), EuvFluidSolverKind::SphLiquid);
    pointer_move(
        &mut app,
        Point::new(center.get_x() + 40.0, center.get_y() + 20.0),
    );
    let status_before_cancel: String = status.get_untracked();
    pointer_cancel(&mut app);
    pointer_move(
        &mut app,
        Point::new(center.get_x() + 60.0, center.get_y() + 30.0),
    );
    assert_eq!(status.get_untracked(), status_before_cancel);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn raytrace_inline_pointer_focus_enables_keyboard_and_cancel_stops_orbit() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let preset: Signal<EuvRaytracePreset> = Signal::new(EuvRaytracePreset::CornellBox);
    let stats: Signal<RaytraceStats> = Signal::new(RaytraceStats::default());
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = headless_app(800, 600);
    let _: NodeId = app.mount(move || {
        EuvRaytraceViewport::new(tokens)
            .preset_sig(preset)
            .stats_sig(stats)
            .fullscreen_sig(fullscreen)
            .render_width(96)
            .render_height(54)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let canvas: NodeId = find_canvas_by_label(&app, "Interactive Raytrace Canvas");
    assert_canvas_interaction_contract(&app, canvas);
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(canvas)
    );
    key_down(&mut app, KeyCode::Character('2'));
    key_up(&mut app, KeyCode::Character('2'));
    assert_eq!(preset.get_untracked(), EuvRaytracePreset::GlassGallery);
    pointer_move(
        &mut app,
        Point::new(center.get_x() + 40.0, center.get_y() + 20.0),
    );
    let stats_before_cancel: RaytraceStats = stats.get_untracked();
    pointer_cancel(&mut app);
    pointer_move(
        &mut app,
        Point::new(center.get_x() + 60.0, center.get_y() + 30.0),
    );
    assert_eq!(
        stats.get_untracked().get_total_rays(),
        stats_before_cancel.get_total_rays()
    );
    assert!(!fullscreen.get_untracked());
}

#[test]
fn viewport3d_inline_pointer_focus_and_cancel_keep_camera_deterministic() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let camera: Signal<EuvViewport3DCameraState> = Signal::new(EuvViewport3DCameraState::default());
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = headless_app(800, 600);
    let _: NodeId = app.mount(move || {
        view! {
            EuvViewport3D {
                title: "Inline Game".to_string()
                camera: camera
                fullscreen: fullscreen
                tokens: tokens
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let canvas: NodeId = find_canvas_by_label(&app, "Inline Game");
    assert_canvas_interaction_contract(&app, canvas);
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(canvas)
    );
    let yaw_before: f32 = camera.get_untracked().get_yaw_rad();
    pointer_move(
        &mut app,
        Point::new(center.get_x() + 50.0, center.get_y() + 10.0),
    );
    let yaw_after_drag: f32 = camera.get_untracked().get_yaw_rad();
    assert_ne!(yaw_after_drag, yaw_before);
    pointer_cancel(&mut app);
    pointer_move(
        &mut app,
        Point::new(center.get_x() + 80.0, center.get_y() + 20.0),
    );
    assert_eq!(camera.get_untracked().get_yaw_rad(), yaw_after_drag);
    key_down(&mut app, KeyCode::Character('w'));
    key_up(&mut app, KeyCode::Character('w'));
    assert!(!fullscreen.get_untracked());
}

#[test]
fn game_viewports_render_extreme_sizes_with_one_fullscreen_button() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    for kind in 0..3u8 {
        let mut app: App = headless_app(640, 480);
        let _: NodeId = app.mount(move || match kind {
            0 => EuvFluidViewport::new(tokens).mount(),
            1 => EuvRaytraceViewport::new(tokens)
                .render_width(64)
                .render_height(36)
                .mount(),
            _ => view! {
                EuvViewport3D {
                    title: "Extreme Game".to_string()
                    tokens: tokens
                }
            },
        });
        let _: FrameStats = app.step_frame().unwrap();
        let window_id: WindowId = app.get_window_state().get_id();
        for (width, height) in [(0u32, 0u32), (120u32, 200u32)] {
            app.dispatch_window_event(WindowEvent::Resized(window_id, width, height, 1.0));
            let _: FrameStats = app.step_frame().unwrap();
            assert_eq!(
                count_visible_fullscreen_buttons(&app),
                1,
                "viewport kind {kind} at {width}x{height}"
            );
        }
    }
}

fn mount_escape_test_viewport(kind: u8, tokens: ThemeTokens, fullscreen: Signal<bool>) -> App {
    let mut app: App = headless_app(800, 600);
    let _: NodeId = app.mount(move || match kind {
        0 => EuvFluidViewport::new(tokens)
            .fullscreen_sig(fullscreen)
            .mount(),
        1 => EuvRaytraceViewport::new(tokens)
            .fullscreen_sig(fullscreen)
            .render_width(96)
            .render_height(54)
            .mount(),
        _ => view! {
            EuvViewport3D {
                title: "Escape Game".to_string()
                fullscreen: fullscreen
                tokens: tokens
            }
        },
    });
    let _: FrameStats = app.step_frame().unwrap();
    app
}

fn escape_canvas_label(kind: u8) -> &'static str {
    match kind {
        0 => "Interactive Fluid Simulation Canvas",
        1 => "Interactive Raytrace Canvas",
        _ => "Escape Game",
    }
}

fn find_visible_button_by_label(app: &App, label: &str) -> NodeId {
    app.get_scene()
        .with_read(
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
        .unwrap_or_else(|| panic!("missing button {label}"))
}

#[test]
fn fluid_canvas_escape_exits_fullscreen_and_repeated_escape_stays_inline() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = mount_escape_test_viewport(0, tokens, fullscreen);
    let canvas: NodeId = find_canvas_by_label(&app, escape_canvas_label(0));
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(canvas)
    );
    key_down(&mut app, KeyCode::Character('F'));
    key_up(&mut app, KeyCode::Character('F'));
    assert!(fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn raytrace_canvas_escape_exits_fullscreen_and_repeated_escape_stays_inline() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = mount_escape_test_viewport(1, tokens, fullscreen);
    let canvas: NodeId = find_canvas_by_label(&app, escape_canvas_label(1));
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(canvas)
    );
    key_down(&mut app, KeyCode::Character('F'));
    key_up(&mut app, KeyCode::Character('F'));
    assert!(fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn viewport3d_canvas_escape_exits_fullscreen_and_repeated_escape_stays_inline() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = mount_escape_test_viewport(2, tokens, fullscreen);
    let canvas: NodeId = find_canvas_by_label(&app, escape_canvas_label(2));
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(canvas)
    );
    key_down(&mut app, KeyCode::Character('F'));
    key_up(&mut app, KeyCode::Character('F'));
    assert!(fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn fluid_inline_canvas_escape_is_noop() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = mount_escape_test_viewport(0, tokens, fullscreen);
    let canvas: NodeId = find_canvas_by_label(&app, escape_canvas_label(0));
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn raytrace_inline_canvas_escape_is_noop() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = mount_escape_test_viewport(1, tokens, fullscreen);
    let canvas: NodeId = find_canvas_by_label(&app, escape_canvas_label(1));
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn viewport3d_inline_canvas_escape_is_noop() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(false);
    let mut app: App = mount_escape_test_viewport(2, tokens, fullscreen);
    let canvas: NodeId = find_canvas_by_label(&app, escape_canvas_label(2));
    let center: Point = canvas_center(&app, canvas);
    pointer_down(&mut app, center);
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn fluid_fullscreen_button_escape_does_not_retoggle() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(true);
    let mut app: App = mount_escape_test_viewport(0, tokens, fullscreen);
    let button: NodeId = find_visible_button_by_label(&app, "Exit Fullscreen");
    let center: Point = canvas_center(&app, button);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(button)
    );
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn raytrace_fullscreen_button_escape_does_not_retoggle() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(true);
    let mut app: App = mount_escape_test_viewport(1, tokens, fullscreen);
    let button: NodeId = find_visible_button_by_label(&app, "Exit Fullscreen");
    let center: Point = canvas_center(&app, button);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(button)
    );
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}

#[test]
fn viewport3d_fullscreen_button_escape_does_not_retoggle() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fullscreen: Signal<bool> = Signal::new(true);
    let mut app: App = mount_escape_test_viewport(2, tokens, fullscreen);
    let button: NodeId = find_visible_button_by_label(&app, "Exit Fullscreen");
    let center: Point = canvas_center(&app, button);
    pointer_down(&mut app, center);
    assert_eq!(
        app.get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None),
        Some(button)
    );
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
    key_down(&mut app, KeyCode::Escape);
    key_up(&mut app, KeyCode::Escape);
    assert!(!fullscreen.get_untracked());
}
