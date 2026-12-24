use super::*;

fn headless_app() -> App {
    let mut window: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window
        .set_size(480, 240)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_window(window);
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    App::new(config).unwrap()
}

fn button_center(app: &App, node: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree.get_node(node).unwrap().get_layout_box().get_bounds();
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    )
}

fn move_pointer(app: &mut App, point: Point) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn press_pointer(app: &mut App, point: Point) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn release_pointer(app: &mut App, point: Point) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn click_button(app: &mut App, node: NodeId) {
    let center: Point = button_center(app, node);
    move_pointer(app, center);
    press_pointer(app, center);
    release_pointer(app, center);
}

fn node_text(app: &App, node: NodeId) -> String {
    app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(node).unwrap().get_kind() {
            NodeKind::Text(content) => content.clone(),
            _ => String::new(),
        },
        String::new(),
    )
}

fn has_visible_text(app: &App, content: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(index, node): (usize, &SceneNode)| {
                    if !node.get_alive()
                        || !matches!(node.get_kind(), NodeKind::Text(text) if text == content)
                    {
                        return false;
                    }
                    let mut current: Option<NodeId> =
                        Some(NodeId::new(index as u32, node.get_generation()));
                    let mut visible: bool = true;
                    while visible && let Some(node_id) = current {
                        let Some(current_node) = tree.get_node(node_id) else {
                            visible = false;
                            break;
                        };
                        visible = current_node.get_alive()
                            && current_node.style_ref().get_layout().get_display() != Display::None
                            && current_node.style_ref().get_paint().get_opacity() > 0.0;
                        current = current_node.parent_id();
                    }
                    visible
                })
        },
        false,
    )
}

fn click_handler_present(app: &App, node: NodeId) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .unwrap()
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .is_some()
        },
        false,
    )
}

fn first_child(app: &App, node: NodeId) -> Option<NodeId> {
    app.get_scene()
        .with_read(|tree: &SceneTree| tree.first_child(node), None)
}

fn node_opacity(app: &App, node: NodeId) -> f32 {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_opacity()
        },
        1.0,
    )
}

fn node_focusable(app: &App, node: NodeId) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .unwrap()
                .get_interaction()
                .get_focusable()
        },
        false,
    )
}

fn node_bounds(app: &App, node: NodeId) -> Rect {
    app.get_scene().with_read(
        |tree: &SceneTree| tree.get_node(node).unwrap().get_layout_box().get_bounds(),
        Rect::default(),
    )
}

fn focused_node(app: &App) -> Option<NodeId> {
    app.get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None)
}

fn press_key(app: &mut App, code: KeyCode) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        window_id,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn node_a11y_disabled(app: &App, node: NodeId) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .unwrap()
                .a11y_props_ref()
                .is_some_and(|props: &A11yProps| props.get_disabled())
        },
        false,
    )
}

fn node_cursor(app: &App, node: NodeId) -> CursorIcon {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_cursor()
        },
        CursorIcon::Default,
    )
}

fn paint_signature(paint: PaintStyle) -> (Option<Color>, Border, Option<Shadow>, Option<Border>) {
    (
        paint.background_color(),
        paint.get_border(),
        paint.box_shadow(),
        paint.focus_ring_border(),
    )
}

fn button_paint_signature(
    app: &App,
    node: NodeId,
) -> (Option<Color>, Border, Option<Shadow>, Option<Border>) {
    app.get_scene().with_read(
        |tree: &SceneTree| paint_signature(tree.get_node(node).unwrap().style_ref().get_paint()),
        (None, Border::default(), None, None),
    )
}

fn hover_paint_signature(
    app: &App,
    node: NodeId,
) -> (Option<Color>, Border, Option<Shadow>, Option<Border>) {
    app.get_scene().with_read(
        |tree: &SceneTree| paint_signature(tree.get_node(node).unwrap().hover_paint().unwrap()),
        (None, Border::default(), None, None),
    )
}

#[test]
fn custom_button_paint_overrides_remain_identical_across_states_and_all_themes() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let theme_mount: UiThemeState = theme.clone();
    let button_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let button_capture: Rc<Cell<NodeId>> = Rc::clone(&button_ref);
    let background: Color = Color::rgb(12, 34, 56);
    let border: Border = Border::new(3.0, Color::rgb(210, 120, 30));
    let shadow: Shadow = Shadow::new(2.0, 4.0, 9.0, 1.0, Color::rgba(20, 40, 60, 180));
    let focus_ring: Border = Border::new(5.0, Color::rgb(40, 200, 160));
    let custom_style: Style = style! {
        Paint::Background(background)
        Paint::Border(border)
        Paint::Shadow(shadow)
        Paint::FocusRing(focus_ring)
    };
    let expected: (Option<Color>, Border, Option<Shadow>, Option<Border>) =
        (Some(background), border, Some(shadow), Some(focus_ring));
    let mut app: App = headless_app();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let button: NodeId = EuvButton::new("Persist".to_string(), ThemeTokens::default())
            .style(custom_style)
            .mount();
        button_capture.set(button);
        button
    });
    let _: FrameStats = app.step_frame().unwrap();
    let button: NodeId = button_ref.get();
    assert_eq!(button_paint_signature(&app, button), expected);
    assert_eq!(hover_paint_signature(&app, button), expected);
    for scheme in DesignScheme::all().into_iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
            let _: bool = theme.get_scheme().set(scheme);
            let _: bool = theme.get_mode().set(mode);
            let _: FrameStats = app.step_frame().unwrap();
            assert_eq!(
                button_paint_signature(&app, button),
                expected,
                "{scheme:?} {mode:?} resting"
            );
            assert_eq!(
                hover_paint_signature(&app, button),
                expected,
                "{scheme:?} {mode:?} hover paint"
            );
            let center: Point = button_center(&app, button);
            move_pointer(&mut app, center);
            assert_eq!(
                button_paint_signature(&app, button),
                expected,
                "{scheme:?} {mode:?} hover"
            );
            press_pointer(&mut app, center);
            assert_eq!(
                button_paint_signature(&app, button),
                expected,
                "{scheme:?} {mode:?} press"
            );
            release_pointer(&mut app, center);
            move_pointer(&mut app, Point::new(1.0, 1.0));
            assert_eq!(
                button_paint_signature(&app, button),
                expected,
                "{scheme:?} {mode:?} leave"
            );
        }
    }
}

#[test]
fn static_loading_button_renders_status_and_suppresses_activation() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let clicks: Signal<u32> = Signal::new(0);
    let button_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let button_capture: Rc<Cell<NodeId>> = Rc::clone(&button_ref);
    let clicks_capture: Signal<u32> = clicks;
    let mut app: App = headless_app();
    let _: NodeId = app.mount(move || {
        let button: NodeId = EuvButton::new("Submit".to_string(), tokens)
            .loading(true)
            .on_click(move |_: &Event| {
                let _: bool = clicks_capture.set(clicks_capture.get_untracked() + 1);
            })
            .mount();
        button_capture.set(button);
        button
    });
    let _: FrameStats = app.step_frame().unwrap();
    let button: NodeId = button_ref.get();
    let label: NodeId = first_child(&app, button).unwrap();
    assert_eq!(node_text(&app, label), "Submit");
    assert_eq!(node_opacity(&app, label), 0.0);
    assert!(has_visible_text(&app, "Loading..."));
    assert!(!node_focusable(&app, button));
    assert!(!click_handler_present(&app, button));
    click_button(&mut app, button);
    click_button(&mut app, button);
    assert_eq!(clicks.get_untracked(), 0);
}

#[test]
fn reactive_loading_preserves_layout_and_restores_activation() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let loading: Signal<bool> = Signal::new(false);
    let clicks: Signal<u32> = Signal::new(0);
    let button_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let button_capture: Rc<Cell<NodeId>> = Rc::clone(&button_ref);
    let loading_capture: Signal<bool> = loading;
    let clicks_capture: Signal<u32> = clicks;
    let mut app: App = headless_app();
    let _: NodeId = app.mount(move || {
        let button: NodeId = EuvButton::new("Submit".to_string(), tokens)
            .loading_signal(loading_capture)
            .on_click(move |_: &Event| {
                let _: bool = clicks_capture.set(clicks_capture.get_untracked() + 1);
            })
            .mount();
        button_capture.set(button);
        button
    });
    let _: FrameStats = app.step_frame().unwrap();
    let button: NodeId = button_ref.get();
    let resting_bounds: Rect = node_bounds(&app, button);
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(button));
    click_button(&mut app, button);
    assert_eq!(clicks.get_untracked(), 1);
    let _: bool = loading.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(node_bounds(&app, button), resting_bounds);
    assert_eq!(node_opacity(&app, first_child(&app, button).unwrap()), 0.0);
    assert!(has_visible_text(&app, "Loading..."));
    assert!(!node_focusable(&app, button));
    assert!(!click_handler_present(&app, button));
    press_key(&mut app, KeyCode::Enter);
    press_key(&mut app, KeyCode::Space);
    click_button(&mut app, button);
    click_button(&mut app, button);
    assert_eq!(clicks.get_untracked(), 1);
    let _: bool = loading.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(node_bounds(&app, button), resting_bounds);
    assert_eq!(node_opacity(&app, first_child(&app, button).unwrap()), 1.0);
    assert!(!has_visible_text(&app, "Loading..."));
    assert!(node_focusable(&app, button));
    assert!(click_handler_present(&app, button));
    click_button(&mut app, button);
    assert_eq!(clicks.get_untracked(), 2);
}

#[test]
fn reactive_disabled_updates_activation_focus_and_accessibility() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let disabled: Signal<bool> = Signal::new(false);
    let clicks: Signal<u32> = Signal::new(0);
    let button_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let button_capture: Rc<Cell<NodeId>> = Rc::clone(&button_ref);
    let disabled_capture: Signal<bool> = disabled;
    let clicks_capture: Signal<u32> = clicks;
    let mut app: App = headless_app();
    let _: NodeId = app.mount(move || {
        let button: NodeId = EuvButton::new("Apply".to_string(), tokens)
            .disabled_signal(disabled_capture)
            .on_click(move |_: &Event| {
                let _: bool = clicks_capture.set(clicks_capture.get_untracked() + 1);
            })
            .mount();
        button_capture.set(button);
        button
    });
    let _: FrameStats = app.step_frame().unwrap();
    let button: NodeId = button_ref.get();
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(button));
    click_button(&mut app, button);
    assert_eq!(clicks.get_untracked(), 1);
    let _: bool = disabled.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!click_handler_present(&app, button));
    assert!(!node_focusable(&app, button));
    assert!(node_a11y_disabled(&app, button));
    assert_eq!(node_cursor(&app, button), CursorIcon::NotAllowed);
    assert_eq!(node_opacity(&app, button), 0.5);
    press_key(&mut app, KeyCode::Enter);
    press_key(&mut app, KeyCode::Space);
    click_button(&mut app, button);
    assert_eq!(clicks.get_untracked(), 1);
    let _: bool = disabled.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(click_handler_present(&app, button));
    assert!(node_focusable(&app, button));
    assert!(!node_a11y_disabled(&app, button));
    assert_eq!(node_cursor(&app, button), CursorIcon::Pointer);
    assert_eq!(node_opacity(&app, button), 1.0);
    click_button(&mut app, button);
    assert_eq!(clicks.get_untracked(), 2);
}

#[test]
fn every_enabled_non_loading_button_is_tab_reachable_without_on_click() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let expected_ref: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let excluded_ref: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let expected_capture: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&expected_ref);
    let excluded_capture: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&excluded_ref);
    let mut app: App = headless_app();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(4.0))
        });
        let variants: [EuvButtonVariant; 6] = [
            EuvButtonVariant::Primary,
            EuvButtonVariant::Secondary,
            EuvButtonVariant::Destructive,
            EuvButtonVariant::Outline,
            EuvButtonVariant::Ghost,
            EuvButtonVariant::Link,
        ];
        let sizes: [EuvButtonSize; 4] = [
            EuvButtonSize::Small,
            EuvButtonSize::Default,
            EuvButtonSize::Large,
            EuvButtonSize::Icon,
        ];
        for variant in variants.into_iter() {
            for size in sizes.into_iter() {
                let button: NodeId = EuvButton::new("Action".to_string(), tokens)
                    .variant(variant)
                    .size(size)
                    .mount();
                ctx.append(root, button);
                expected_capture.borrow_mut().push(button);
            }
        }
        let disabled: NodeId = EuvButton::new("Disabled".to_string(), tokens)
            .disabled(true)
            .mount();
        let loading: NodeId = EuvButton::new("Loading".to_string(), tokens)
            .loading(true)
            .mount();
        ctx.append(root, disabled);
        ctx.append(root, loading);
        excluded_capture.borrow_mut().push(disabled);
        excluded_capture.borrow_mut().push(loading);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let expected: Vec<NodeId> = expected_ref.borrow().clone();
    let excluded: Vec<NodeId> = excluded_ref.borrow().clone();
    let mut visited: Vec<NodeId> = Vec::new();
    for _ in 0..expected.len() {
        press_key(&mut app, KeyCode::Tab);
        if let Some(node) = focused_node(&app) {
            visited.push(node);
        }
    }
    assert_eq!(visited, expected);
    assert!(excluded.iter().all(|node: &NodeId| !visited.contains(node)));
}

#[test]
fn reactive_flags_take_precedence_over_static_disabled_and_loading() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let disabled: Signal<bool> = Signal::new(false);
    let loading: Signal<bool> = Signal::new(false);
    let disabled_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let loading_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let disabled_capture: Rc<Cell<NodeId>> = Rc::clone(&disabled_ref);
    let loading_capture: Rc<Cell<NodeId>> = Rc::clone(&loading_ref);
    let disabled_signal: Signal<bool> = disabled;
    let loading_signal: Signal<bool> = loading;
    let mut app: App = headless_app();
    let _: NodeId = app.mount(move || {
        let disabled_button: NodeId = EuvButton::new("Enabled".to_string(), tokens)
            .disabled(true)
            .disabled_signal(disabled_signal)
            .mount();
        let loading_button: NodeId = EuvButton::new("Ready".to_string(), tokens)
            .loading(true)
            .loading_signal(loading_signal)
            .mount();
        disabled_capture.set(disabled_button);
        loading_capture.set(loading_button);
        disabled_button
    });
    let _: FrameStats = app.step_frame().unwrap();
    let disabled_button: NodeId = disabled_ref.get();
    let loading_button: NodeId = loading_ref.get();
    assert!(node_focusable(&app, disabled_button));
    assert!(!node_a11y_disabled(&app, disabled_button));
    assert_eq!(node_cursor(&app, disabled_button), CursorIcon::Pointer);
    assert_eq!(node_opacity(&app, disabled_button), 1.0);
    assert!(node_focusable(&app, loading_button));
    assert!(!node_a11y_disabled(&app, loading_button));
    assert_eq!(node_cursor(&app, loading_button), CursorIcon::Pointer);
    assert_eq!(node_opacity(&app, loading_button), 1.0);
    assert!(!has_visible_text(&app, "Loading..."));
}
