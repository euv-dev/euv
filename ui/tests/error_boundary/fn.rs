use super::*;

fn ui_collect_texts(tree: &SceneTree, root: NodeId) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(text) = node.get_kind() {
                out.push(text.clone());
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    out
}

fn ui_find_text_center(tree: &SceneTree, target: &str) -> Option<Point> {
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(text) = node.get_kind()
                && text == target
            {
                let b: Rect = node.get_layout_box().get_bounds();
                return Some(Point::new(
                    b.get_x() + b.get_width() * 0.5,
                    b.get_y() + b.get_height() * 0.5,
                ));
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    None
}

fn ui_click_pt(app: &mut App, wid: WindowId, pt: Point) {
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
}

#[test]
fn euv_error_boundary_default_fallback_details_retry_and_circuit_breaker_flow() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let armed: Signal<bool> = Signal::new(true);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(720, 480).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        EuvErrorBoundary::new("ui-card-eb".to_string(), tokens)
            .max_retries(2)
            .content(move || {
                if armed.get_untracked() {
                    panic!("ui-card-simulated-panic");
                }
                let mut ctx: Context = Context::current();
                ctx.text("ui-card-recovered-clean".to_string(), Style::default())
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let first_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| ui_collect_texts(tree, tree.get_root()),
        Vec::new(),
    );
    assert!(
        first_texts
            .iter()
            .any(|line: &String| line == ERROR_BOUNDARY_TITLE_ISOLATED)
    );
    assert!(
        first_texts
            .iter()
            .any(|line: &String| line == "ui-card-simulated-panic")
    );
    let details_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| ui_find_text_center(tree, ERROR_BOUNDARY_DETAILS_SHOW),
            None,
        )
        .expect("Show Details button should exist");
    ui_click_pt(&mut app, wid, details_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let expanded_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| ui_collect_texts(tree, tree.get_root()),
        Vec::new(),
    );
    assert!(
        expanded_texts
            .iter()
            .any(|line: &String| line.contains("scope=ui-card-eb"))
    );
    let retry_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| ui_find_text_center(tree, ERROR_BOUNDARY_ACTION_RETRY),
            None,
        )
        .expect("Try Again button should exist");
    ui_click_pt(&mut app, wid, retry_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let tripped_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| ui_collect_texts(tree, tree.get_root()),
        Vec::new(),
    );
    assert!(
        tripped_texts
            .iter()
            .any(|line: &String| line == ERROR_BOUNDARY_TITLE_TRIPPED)
    );
    let reset_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| ui_find_text_center(tree, ERROR_BOUNDARY_ACTION_RESET),
            None,
        )
        .expect("Force Reset button should exist");
    let _: bool = armed.set(false);
    ui_click_pt(&mut app, wid, reset_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let ok_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| ui_collect_texts(tree, tree.get_root()),
        Vec::new(),
    );
    assert!(
        ok_texts
            .iter()
            .any(|line: &String| line == "ui-card-recovered-clean")
    );
}

#[test]
fn catmull_rom_clamped_prevents_negative_overshoot_below_baseline() {
    let baseline_y: f32 = 200.0;
    let plot_top_y: f32 = 20.0;
    let pts: Vec<Point> = vec![
        Point::new(0.0, baseline_y),
        Point::new(40.0, baseline_y),
        Point::new(80.0, 40.0),
        Point::new(120.0, baseline_y),
        Point::new(160.0, baseline_y),
    ];
    let sampled: Vec<Point> = sample_catmull_rom_clamped(&pts, 12, plot_top_y, baseline_y);
    assert!(sampled.len() > pts.len());
    for pt in sampled.iter() {
        assert!(pt.get_y() >= plot_top_y - 0.001);
        assert!(pt.get_y() <= baseline_y + 0.001);
    }
}

#[test]
fn input_trailing_action_button_updates_concentric_radius_on_live_theme_switch() {
    ReactiveRuntime::reset();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Cupertino, ThemeMode::Light);
    UiThemeState::provide(theme_state.clone());
    let init_tokens: ThemeTokens = ReactiveRuntime::untracked(|| theme_state.get_tokens().get());
    let value: Signal<String> = Signal::new(String::new());
    let btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_capture: Rc<Cell<NodeId>> = Rc::clone(&btn_ref);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(640, 240).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let action_btn: NodeId = EuvButton::new("Save".to_string(), init_tokens)
            .size(EuvButtonSize::Small)
            .mount();
        btn_capture.set(action_btn);
        EuvInput::new(value, "API Key".to_string(), init_tokens)
            .trailing(action_btn)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let cupertino_radius: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(btn_ref.get())
                .map(|node: &SceneNode| node.get_style().get_paint().get_radius().get_top_left())
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    let expected_concentric: f32 =
        concentric_radius(init_tokens.get_geometry().get_radius_md(), CONTROL_INSET);
    assert!((cupertino_radius - expected_concentric).abs() < 0.01);
    let _: bool = theme_state.get_scheme().set(DesignScheme::Fluent);
    let _: bool = theme_state.get_mode().set(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    let (after_radius, after_hover_radius): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(btn_ref.get())
                .map(|node: &SceneNode| {
                    let base_r: f32 = node.get_style().get_paint().get_radius().get_top_left();
                    let hov_r: f32 = node
                        .hover_paint()
                        .map(|hov: PaintStyle| hov.get_radius().get_top_left())
                        .unwrap_or(base_r);
                    (base_r, hov_r)
                })
                .unwrap_or((-1.0, -1.0))
        },
        (-1.0, -1.0),
    );
    assert!((after_radius - expected_concentric).abs() < 0.01);
    assert!((after_hover_radius - expected_concentric).abs() < 0.01);
    UiThemeState::clear_provided();
}
