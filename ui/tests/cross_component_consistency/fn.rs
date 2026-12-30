use super::*;

fn headless_app(width: u32, height: u32) -> App {
    let mut window: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_window(window);
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    App::new(config).unwrap()
}

fn find_a11y_node(app: &App, role: A11yRole, label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            fn find(tree: &SceneTree, node: NodeId, role: A11yRole, label: &str) -> Option<NodeId> {
                let current: &SceneNode = tree.get_node(node)?;
                if current.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == role && props.get_label() == label
                }) {
                    return Some(node);
                }
                for child in tree.children_iter(node) {
                    if let Some(found) = find(tree, child, role, label) {
                        return Some(found);
                    }
                }
                None
            }
            find(tree, tree.get_root(), role, label)
        },
        None,
    )
}

fn node_focusable(app: &App, node: NodeId) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .is_some_and(|current: &SceneNode| current.get_interaction().get_focusable())
        },
        false,
    )
}

fn node_a11y_disabled(app: &App, node: NodeId) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .and_then(|current: &SceneNode| current.a11y_props_ref())
                .is_some_and(|props: &A11yProps| props.get_disabled())
        },
        false,
    )
}

fn focused_node(app: &App) -> Option<NodeId> {
    app.get_scene()
        .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None)
}

fn node_center(app: &App, node: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree.node_screen_bounds(node).unwrap_or_default();
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    )
}

fn find_text_node(app: &App, content: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            fn find(tree: &SceneTree, node: NodeId, content: &str) -> Option<NodeId> {
                let current: &SceneNode = tree.get_node(node)?;
                if matches!(current.get_kind(), NodeKind::Text(text) if text == content) {
                    return Some(node);
                }
                for child in tree.children_iter(node) {
                    if let Some(found) = find(tree, child, content) {
                        return Some(found);
                    }
                }
                None
            }
            find(tree, tree.get_root(), content)
        },
        None,
    )
}

fn text_color(app: &App, node: NodeId) -> Color {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .map(|current: &SceneNode| current.style_ref().get_text().get_color())
                .unwrap_or_default()
        },
        Color::default(),
    )
}

fn node_bounds(app: &App, node: NodeId) -> Rect {
    app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(node).unwrap_or_default(),
        Rect::default(),
    )
}

fn node_background(app: &App, node: NodeId) -> Option<Color> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .and_then(|current: &SceneNode| current.style_ref().get_paint().background_color())
        },
        None,
    )
}

fn node_border(app: &App, node: NodeId) -> Border {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .map(|current: &SceneNode| current.style_ref().get_paint().get_border())
                .unwrap_or_default()
        },
        Border::default(),
    )
}

fn child_nodes(app: &App, node: NodeId) -> Vec<NodeId> {
    app.get_scene()
        .with_read(|tree: &SceneTree| tree.children_vec(node), Vec::new())
}

fn press_key(app: &mut App, code: KeyCode) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        window_id,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn press_text(app: &mut App, text: &str) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(window_id, text.to_string()));
    let _: FrameStats = app.step_frame().unwrap();
}

fn click_node(app: &mut App, node: NodeId) {
    let point: Point = node_center(app, node);
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn hover_node(app: &mut App, node: NodeId) {
    let point: Point = node_center(app, node);
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn press_pointer_node(app: &mut App, node: NodeId) {
    let point: Point = node_center(app, node);
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn release_pointer_node(app: &mut App, node: NodeId) {
    let point: Point = node_center(app, node);
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
}

fn cancel_active_pointer(app: &mut App) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerCancel(window_id, 0));
    let _: FrameStats = app.step_frame().unwrap();
}

fn node_display(app: &App, node: NodeId) -> Display {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node)
                .map(|current: &SceneNode| current.style_ref().get_layout().get_display())
                .unwrap_or(Display::None)
        },
        Display::None,
    )
}

#[test]
fn disabled_text_inputs_are_skipped_by_tab_and_reject_pointer_text_and_keys() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let input_value: Signal<String> = Signal::new("input".to_string());
    let autocomplete_value: Signal<String> = Signal::new("auto".to_string());
    let search_value: Signal<String> = Signal::new("search".to_string());
    let mention_value: Signal<String> = Signal::new("mention".to_string());
    let button_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let button_capture: Rc<Cell<NodeId>> = Rc::clone(&button_ref);
    let mut app: App = headless_app(640, 480);
    let _: NodeId = app.mount(move || {
        let input: NodeId = EuvInput::new(input_value, "Disabled input".to_string(), tokens)
            .disabled(true)
            .mount();
        let autocomplete: NodeId =
            EuvAutocomplete::new(autocomplete_value, vec!["alpha".to_string()], tokens)
                .placeholder("Disabled autocomplete".to_string())
                .disabled(true)
                .mount();
        let search: NodeId = EuvSearchBar::new(search_value, tokens)
            .placeholder("Disabled search".to_string())
            .disabled(true)
            .mount();
        let mention: NodeId = EuvMentionInput::new(
            mention_value,
            vec![EuvMentionCandidate::new(
                "alice".to_string(),
                "Alice".to_string(),
            )],
            tokens,
        )
        .placeholder("Disabled mention".to_string())
        .disabled(true)
        .mount();
        let button: NodeId = EuvButton::new("Enabled".to_string(), tokens).mount();
        button_capture.set(button);
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                { input }
                { autocomplete }
                { search }
                { mention }
                { button }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let disabled_nodes: Vec<NodeId> = [
        ("Disabled input", input_value),
        ("Disabled autocomplete", autocomplete_value),
        ("Disabled search", search_value),
        ("Disabled mention", mention_value),
    ]
    .into_iter()
    .map(|(label, value): (&str, Signal<String>)| {
        let node: NodeId = find_a11y_node(&app, A11yRole::TextInput, label).unwrap();
        assert!(node_a11y_disabled(&app, node), "{label}");
        assert!(!node_focusable(&app, node), "{label}");
        click_node(&mut app, node);
        assert_ne!(focused_node(&app), Some(node), "{label}");
        press_text(&mut app, "X");
        press_key(&mut app, KeyCode::Backspace);
        assert_eq!(
            value.get_untracked().as_str(),
            match label {
                "Disabled input" => "input",
                "Disabled autocomplete" => "auto",
                "Disabled search" => "search",
                "Disabled mention" => "mention",
                _ => unreachable!(),
            }
        );
        node
    })
    .collect();
    assert_eq!(disabled_nodes.len(), 4);
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(button_ref.get()));
}

#[test]
fn field_labels_and_static_errors_follow_live_theme_without_geometry_drift() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let value: Signal<String> = Signal::new(String::new());
    let mut app: App = headless_app(360, 240);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let input: NodeId = EuvInput::new(value, "Name".to_string(), tokens).mount();
        EuvField::new("Full name".to_string(), input, tokens)
            .error("Required".to_string())
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let label: NodeId = find_text_node(&app, "Full name").unwrap();
    let error: NodeId = find_text_node(&app, "Required").unwrap();
    let label_bounds: Rect = node_bounds(&app, label);
    let error_bounds: Rect = node_bounds(&app, error);
    let light: ThemeTokens = theme.current_tokens();
    let light_palette: ThemePalette = light.get_palette();
    assert_eq!(text_color(&app, label), light_palette.get_foreground());
    assert_eq!(
        text_color(&app, error),
        light_palette
            .readable_foreground_with(light_palette.get_destructive(), light_palette.get_card())
    );
    theme.select_scheme(DesignScheme::Cupertino);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let dark: ThemeTokens = theme.current_tokens();
    let dark_palette: ThemePalette = dark.get_palette();
    assert_eq!(text_color(&app, label), dark_palette.get_foreground());
    assert_eq!(
        text_color(&app, error),
        dark_palette
            .readable_foreground_with(dark_palette.get_destructive(), dark_palette.get_card())
    );
    assert_eq!(node_bounds(&app, label), label_bounds);
    assert_eq!(node_bounds(&app, error), error_bounds);
    clear_provided_theme();
}

#[test]
fn input_group_chrome_and_addons_follow_live_theme_without_geometry_drift() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let value: Signal<String> = Signal::new("euv".to_string());
    let group_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let group_capture: Rc<Cell<NodeId>> = Rc::clone(&group_ref);
    let mut app: App = headless_app(360, 160);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let group: NodeId = EuvInputGroup::new(value, tokens)
            .prefix("https://".to_string())
            .suffix(".dev".to_string())
            .mount();
        group_capture.set(group);
        group
    });
    let _: FrameStats = app.step_frame().unwrap();
    let group: NodeId = group_ref.get();
    let prefix: NodeId = find_text_node(&app, "https://").unwrap();
    let suffix: NodeId = find_text_node(&app, ".dev").unwrap();
    let group_bounds: Rect = node_bounds(&app, group);
    let prefix_bounds: Rect = node_bounds(&app, prefix);
    let suffix_bounds: Rect = node_bounds(&app, suffix);
    let light: ThemeTokens = theme.current_tokens();
    let light_palette: ThemePalette = light.get_palette();
    let light_muted: SurfaceColors = light_palette.surface(SurfaceRole::Muted);
    assert_eq!(node_background(&app, group), Some(light_palette.get_card()));
    assert_eq!(
        node_border(&app, group).get_color(),
        light_palette.get_border()
    );
    assert_eq!(text_color(&app, prefix), light_muted.get_fg());
    assert_eq!(text_color(&app, suffix), light_muted.get_fg());
    theme.select_scheme(DesignScheme::Cupertino);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let dark: ThemeTokens = theme.current_tokens();
    let dark_palette: ThemePalette = dark.get_palette();
    let dark_muted: SurfaceColors = dark_palette.surface(SurfaceRole::Muted);
    assert_eq!(node_background(&app, group), Some(dark_palette.get_card()));
    assert_eq!(
        node_border(&app, group).get_color(),
        dark_palette.get_border()
    );
    assert_eq!(text_color(&app, prefix), dark_muted.get_fg());
    assert_eq!(text_color(&app, suffix), dark_muted.get_fg());
    assert_eq!(node_bounds(&app, group), group_bounds);
    assert_eq!(node_bounds(&app, prefix), prefix_bounds);
    assert_eq!(node_bounds(&app, suffix), suffix_bounds);
    clear_provided_theme();
}

#[test]
fn combobox_trigger_and_popup_follow_live_theme_without_geometry_drift() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(true);
    let combo_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let combo_capture: Rc<Cell<NodeId>> = Rc::clone(&combo_ref);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let combo: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            open,
            tokens,
        )
        .mount();
        combo_capture.set(combo);
        combo
    });
    let _: FrameStats = app.step_frame().unwrap();
    let combo: NodeId = combo_ref.get();
    let children: Vec<NodeId> = child_nodes(&app, combo);
    let trigger: NodeId = children[0];
    let popup: NodeId = children[1];
    let trigger_text: NodeId = find_text_node(&app, "Rust").unwrap();
    let trigger_bounds: Rect = node_bounds(&app, trigger);
    let popup_bounds: Rect = node_bounds(&app, popup);
    let light: ThemeTokens = theme.current_tokens();
    let light_palette: ThemePalette = light.get_palette();
    assert_eq!(
        node_background(&app, trigger),
        Some(light_palette.get_background())
    );
    assert_eq!(
        node_border(&app, trigger).get_color(),
        light_palette.get_border()
    );
    assert_eq!(
        text_color(&app, trigger_text),
        light_palette.get_foreground()
    );
    assert_eq!(node_background(&app, popup), Some(light_palette.get_card()));
    assert_eq!(
        node_border(&app, popup).get_color(),
        light_palette.get_border()
    );
    theme.select_scheme(DesignScheme::Cupertino);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let dark: ThemeTokens = theme.current_tokens();
    let dark_palette: ThemePalette = dark.get_palette();
    assert_eq!(
        node_background(&app, trigger),
        Some(dark_palette.get_background())
    );
    assert_eq!(
        node_border(&app, trigger).get_color(),
        dark_palette.get_border()
    );
    assert_eq!(
        text_color(&app, trigger_text),
        dark_palette.get_foreground()
    );
    assert_eq!(node_background(&app, popup), Some(dark_palette.get_card()));
    assert_eq!(
        node_border(&app, popup).get_color(),
        dark_palette.get_border()
    );
    assert_eq!(node_bounds(&app, trigger), trigger_bounds);
    assert_eq!(node_bounds(&app, popup), popup_bounds);
    let foreground: Color = text_color(&app, trigger_text);
    let border: Border = node_border(&app, trigger);
    click_node(&mut app, trigger);
    assert_eq!(text_color(&app, trigger_text), foreground);
    assert_eq!(node_border(&app, trigger), border);
    clear_provided_theme();
}

#[test]
fn date_picker_trigger_and_calendar_follow_live_theme_without_geometry_drift() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let selected_day: Signal<u32> = Signal::new(12);
    let open: Signal<bool> = Signal::new(true);
    let picker_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let picker_capture: Rc<Cell<NodeId>> = Rc::clone(&picker_ref);
    let mut app: App = headless_app(360, 640);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let picker: NodeId =
            EuvDatePicker::new("Nov 2026".to_string(), selected_day, open, tokens).mount();
        picker_capture.set(picker);
        picker
    });
    let _: FrameStats = app.step_frame().unwrap();
    let picker: NodeId = picker_ref.get();
    let children: Vec<NodeId> = child_nodes(&app, picker);
    let trigger: NodeId = children[0];
    let popup: NodeId = children[1];
    let trigger_text: NodeId = child_nodes(&app, trigger)[0];
    let calendar: NodeId = child_nodes(&app, popup)[0];
    let month: NodeId = find_text_node(&app, "Nov 2026").unwrap();
    let trigger_bounds: Rect = node_bounds(&app, trigger);
    let calendar_bounds: Rect = node_bounds(&app, calendar);
    let light: ThemeTokens = theme.current_tokens();
    let light_palette: ThemePalette = light.get_palette();
    assert_eq!(
        node_background(&app, trigger),
        Some(light_palette.get_background())
    );
    assert_eq!(
        node_border(&app, trigger).get_color(),
        light_palette.get_border()
    );
    assert_eq!(
        text_color(&app, trigger_text),
        light_palette.get_foreground()
    );
    assert_eq!(
        node_background(&app, calendar),
        Some(light_palette.get_card())
    );
    assert_eq!(
        node_border(&app, calendar).get_color(),
        light_palette.get_border()
    );
    assert_eq!(text_color(&app, month), light_palette.get_card_foreground());
    theme.select_scheme(DesignScheme::Cupertino);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let dark: ThemeTokens = theme.current_tokens();
    let dark_palette: ThemePalette = dark.get_palette();
    assert_eq!(
        node_background(&app, trigger),
        Some(dark_palette.get_background())
    );
    assert_eq!(
        node_border(&app, trigger).get_color(),
        dark_palette.get_border()
    );
    assert_eq!(
        text_color(&app, trigger_text),
        dark_palette.get_foreground()
    );
    assert_eq!(
        node_background(&app, calendar),
        Some(dark_palette.get_card())
    );
    assert_eq!(
        node_border(&app, calendar).get_color(),
        dark_palette.get_border()
    );
    assert_eq!(text_color(&app, month), dark_palette.get_card_foreground());
    assert_eq!(node_bounds(&app, trigger), trigger_bounds);
    assert_eq!(node_bounds(&app, calendar), calendar_bounds);
    let foreground: Color = text_color(&app, trigger_text);
    let border: Border = node_border(&app, trigger);
    click_node(&mut app, trigger);
    assert_eq!(text_color(&app, trigger_text), foreground);
    assert_eq!(node_border(&app, trigger), border);
    clear_provided_theme();
}

#[test]
fn select_keyboard_open_navigate_select_and_escape_match_pointer_state() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(false);
    let select_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let select_capture: Rc<Cell<NodeId>> = Rc::clone(&select_ref);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        let select: NodeId = EuvSelect::new(
            vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
            selected,
            open,
            tokens,
        )
        .mount();
        select_capture.set(select);
        select
    });
    let _: FrameStats = app.step_frame().unwrap();
    let select: NodeId = select_ref.get();
    let trigger: NodeId = child_nodes(&app, select)[0];
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(trigger));
    press_key(&mut app, KeyCode::Enter);
    assert!(open.get_untracked());
    press_key(&mut app, KeyCode::ArrowDown);
    press_key(&mut app, KeyCode::Enter);
    assert_eq!(selected.get_untracked(), 1);
    assert!(!open.get_untracked());
    press_key(&mut app, KeyCode::Enter);
    assert!(open.get_untracked());
    press_key(&mut app, KeyCode::Escape);
    assert!(!open.get_untracked());
    assert_eq!(selected.get_untracked(), 1);
}

#[test]
fn select_and_combobox_triggers_expose_consistent_button_semantics() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let select_open: Signal<bool> = Signal::new(false);
    let combo_open: Signal<bool> = Signal::new(false);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        let select: NodeId =
            EuvSelect::new(vec!["Alpha".to_string()], selected, select_open, tokens).mount();
        let combo: NodeId =
            EuvCombobox::new(vec!["Rust".to_string()], selected, combo_open, tokens).mount();
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                { select }
                { combo }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(find_a11y_node(&app, A11yRole::Button, "Select").is_some());
    assert!(find_a11y_node(&app, A11yRole::Button, "Combobox").is_some());
}

#[test]
fn floating_menus_keep_logical_geometry_across_narrow_resize_and_hidpi() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let select_open: Signal<bool> = Signal::new(true);
    let combo_open: Signal<bool> = Signal::new(true);
    let date_open: Signal<bool> = Signal::new(true);
    let day: Signal<u32> = Signal::new(12);
    let wrappers_ref: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let wrappers_capture: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&wrappers_ref);
    let mut app: App = headless_app(280, 640);
    let _: NodeId = app.mount(move || {
        let select: NodeId = EuvSelect::new(
            vec!["Alpha".to_string(), "Beta".to_string()],
            selected,
            select_open,
            tokens,
        )
        .mount();
        let combo: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            combo_open,
            tokens,
        )
        .mount();
        let date: NodeId =
            EuvDatePicker::new("Nov 2026".to_string(), day, date_open, tokens).mount();
        wrappers_capture.borrow_mut().extend([select, combo, date]);
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                { select }
                { combo }
                { date }
            }
        }
    });
    for _ in 0..6 {
        let _: FrameStats = app.step_game_frame(0.05).unwrap();
    }
    let wrappers: Vec<NodeId> = wrappers_ref.borrow().clone();
    let initial: Vec<(NodeId, Rect, Rect)> = wrappers
        .iter()
        .map(|wrapper: &NodeId| {
            let children: Vec<NodeId> = child_nodes(&app, *wrapper);
            (
                *wrapper,
                node_bounds(&app, children[0]),
                node_bounds(&app, children[1]),
            )
        })
        .collect();
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(window_id, 280, 640, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_window_state().get_scale_factor(), 2.0);
    for (wrapper, trigger_before, popup_before) in initial.iter() {
        let children: Vec<NodeId> = child_nodes(&app, *wrapper);
        assert_eq!(node_bounds(&app, children[0]), *trigger_before);
        assert_eq!(node_bounds(&app, children[1]), *popup_before);
    }
    app.dispatch_window_event(WindowEvent::Resized(window_id, 320, 480, 3.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_window_state().get_scale_factor(), 3.0);
    for wrapper in wrappers {
        let children: Vec<NodeId> = child_nodes(&app, wrapper);
        let trigger: Rect = node_bounds(&app, children[0]);
        let popup: Rect = node_bounds(&app, children[1]);
        let expected_width: f32 = trigger.get_width().min(320.0 - 16.0);
        assert!(
            (popup.get_width() - expected_width).abs() <= 1.0,
            "wrapper={wrapper:?} trigger={trigger:?} popup={popup:?} expected_width={expected_width}"
        );
        assert!(popup.get_x() >= 0.0 && popup.right() <= 321.0);
        assert!(popup.get_y() >= 0.0 && popup.bottom() <= 481.0);
    }
}

#[test]
fn modal_and_sheet_keep_live_theme_and_geometry_across_hidpi_resize() {
    for sheet in [false, true] {
        ReactiveRuntime::reset();
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let mounted_theme: UiThemeState = theme.clone();
        let tokens: ThemeTokens = theme.current_tokens();
        let open: Signal<bool> = Signal::new(true);
        let mut app: App = headless_app(320, 640);
        let root: NodeId = app.mount(move || {
            provide_theme(mounted_theme);
            let body: NodeId = view! { text { "Body" } };
            if sheet {
                EuvSheet::new(open, "Sheet".to_string(), body, tokens).mount()
            } else {
                EuvModal::new(open, "Modal".to_string(), body, tokens).mount()
            }
        });
        for _ in 0..6 {
            let _: FrameStats = app.step_game_frame(0.05).unwrap();
        }
        let initial_bounds: Rect = node_bounds(&app, root);
        assert_eq!(
            node_background(&app, root),
            Some(theme.current_tokens().get_palette().get_overlay())
        );
        assert!(initial_bounds.get_x() >= 0.0 && initial_bounds.right() <= 321.0);
        assert!(initial_bounds.get_y() >= 0.0 && initial_bounds.bottom() <= 641.0);
        let window_id: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Resized(window_id, 320, 640, 2.0));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(app.get_window_state().get_scale_factor(), 2.0);
        assert_eq!(node_bounds(&app, root), initial_bounds);
        theme.select_scheme(DesignScheme::Cupertino);
        theme.toggle_mode();
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(
            node_background(&app, root),
            Some(theme.current_tokens().get_palette().get_overlay())
        );
        assert_eq!(node_bounds(&app, root), initial_bounds);
        let _: bool = open.set(false);
        for _ in 0..12 {
            let _: FrameStats = app.step_game_frame(0.05).unwrap();
        }
        let (display, pointer_events): (Display, PointerEvents) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let node: &SceneNode = tree.get_node(root).unwrap();
                (
                    node.style_ref().get_layout().get_display(),
                    node.style_ref().get_paint().get_pointer_events(),
                )
            },
            (Display::None, PointerEvents::None),
        );
        assert_eq!(display, Display::None);
        assert_eq!(pointer_events, PointerEvents::None);
        clear_provided_theme();
    }
}

#[test]
fn dropdown_keyboard_open_navigate_select_and_escape_match_pointer_state() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<Option<usize>> = Signal::new(None);
    let open: Signal<bool> = Signal::new(false);
    let dropdown_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dropdown_capture: Rc<Cell<NodeId>> = Rc::clone(&dropdown_ref);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        let dropdown: NodeId = EuvDropdown::new(
            "Actions".to_string(),
            vec![
                "Edit".to_string(),
                "Duplicate".to_string(),
                "Archive".to_string(),
            ],
            tokens,
        )
        .open(open)
        .selected(selected)
        .mount();
        dropdown_capture.set(dropdown);
        dropdown
    });
    let _: FrameStats = app.step_frame().unwrap();
    let dropdown: NodeId = dropdown_ref.get();
    let trigger: NodeId = child_nodes(&app, dropdown)[0];
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(trigger));
    press_key(&mut app, KeyCode::Enter);
    assert!(open.get_untracked());
    press_key(&mut app, KeyCode::ArrowDown);
    press_key(&mut app, KeyCode::Enter);
    assert_eq!(selected.get_untracked(), Some(1));
    assert!(!open.get_untracked());
    press_key(&mut app, KeyCode::Enter);
    assert!(open.get_untracked());
    press_key(&mut app, KeyCode::Escape);
    assert!(!open.get_untracked());
    assert_eq!(selected.get_untracked(), Some(1));
}

#[test]
fn combobox_mixed_pointer_and_keyboard_filter_navigation_selects_visible_option() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let query: Signal<String> = Signal::new(String::new());
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(false);
    let combo_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let combo_capture: Rc<Cell<NodeId>> = Rc::clone(&combo_ref);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        let combo: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string(), "Gleam".to_string()],
            selected,
            open,
            tokens,
        )
        .query(query)
        .placeholder("Search".to_string())
        .mount();
        combo_capture.set(combo);
        combo
    });
    let _: FrameStats = app.step_frame().unwrap();
    let combo: NodeId = combo_ref.get();
    let trigger: NodeId = child_nodes(&app, combo)[0];
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(trigger));
    press_key(&mut app, KeyCode::Enter);
    assert!(open.get_untracked());
    let input: NodeId = find_a11y_node(&app, A11yRole::TextInput, "Search").unwrap();
    click_node(&mut app, input);
    assert_eq!(focused_node(&app), Some(input));
    press_text(&mut app, "Z");
    assert_eq!(query.get_untracked(), "Z");
    press_key(&mut app, KeyCode::Escape);
    assert!(!open.get_untracked());
    let _: bool = open.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    click_node(&mut app, input);
    assert_eq!(focused_node(&app), Some(input));
    press_key(&mut app, KeyCode::ArrowDown);
    press_key(&mut app, KeyCode::Enter);
    assert_eq!(selected.get_untracked(), 1);
    assert!(!open.get_untracked());
    let _: bool = selected.set(0);
    let _: bool = query.set(String::new());
    let _: bool = open.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    click_node(&mut app, input);
    let option: NodeId = find_text_node(&app, "Zig").unwrap();
    click_node(&mut app, option);
    assert_eq!(selected.get_untracked(), 1);
    assert!(!open.get_untracked());
}

#[test]
fn combobox_external_selection_updates_active_visible_option() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(true);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            open,
            tokens,
        )
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(find_text_node(&app, "* Rust").is_some());
    let _: bool = selected.set(1);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(find_text_node(&app, "* Zig").is_some());
    assert!(find_text_node(&app, "* Rust").is_none());
}

#[test]
fn combobox_trigger_pointer_activation_from_focused_input_closes_without_reopening() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(true);
    let combo_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let combo_capture: Rc<Cell<NodeId>> = Rc::clone(&combo_ref);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        let combo: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            open,
            tokens,
        )
        .placeholder("Search".to_string())
        .mount();
        combo_capture.set(combo);
        combo
    });
    let _: FrameStats = app.step_frame().unwrap();
    let combo: NodeId = combo_ref.get();
    let children: Vec<NodeId> = child_nodes(&app, combo);
    let trigger: NodeId = children[0];
    let popup: NodeId = children[1];
    let backdrop: NodeId = children[2];
    let input: NodeId = find_a11y_node(&app, A11yRole::TextInput, "Search").unwrap();
    click_node(&mut app, input);
    assert_eq!(focused_node(&app), Some(input));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(backdrop_node) = tree.get_node_mut(backdrop) {
                let _: &mut PaintStyle = backdrop_node
                    .get_mut_style()
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None);
            }
        },
        (),
    );
    press_pointer_node(&mut app, trigger);
    assert_eq!(focused_node(&app), Some(trigger));
    release_pointer_node(&mut app, trigger);
    assert!(!open.get_untracked());
    assert_eq!(node_display(&app, backdrop), Display::None);
    for _ in 0..12 {
        let _: FrameStats = app.step_game_frame(0.05).unwrap();
    }
    assert_eq!(node_display(&app, popup), Display::None);
}

#[test]
fn combobox_option_hover_does_not_keep_popup_open_after_tab_blur() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(true);
    let button_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let button_capture: Rc<Cell<NodeId>> = Rc::clone(&button_ref);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        let combo: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            open,
            tokens,
        )
        .placeholder("Search".to_string())
        .mount();
        let button: NodeId = EuvButton::new("Outside".to_string(), tokens).mount();
        button_capture.set(button);
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                { combo }
                { button }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let input: NodeId = find_a11y_node(&app, A11yRole::TextInput, "Search").unwrap();
    let option: NodeId = find_text_node(&app, "Zig").unwrap();
    click_node(&mut app, input);
    assert_eq!(focused_node(&app), Some(input));
    hover_node(&mut app, option);
    press_key(&mut app, KeyCode::Tab);
    assert!(open.get_untracked());
    press_key(&mut app, KeyCode::Tab);
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(button_ref.get()));
    assert!(!open.get_untracked());
}

#[test]
fn combobox_option_pointer_release_selects_after_input_blur() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(true);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            open,
            tokens,
        )
        .placeholder("Search".to_string())
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let input: NodeId = find_a11y_node(&app, A11yRole::TextInput, "Search").unwrap();
    let option: NodeId = find_text_node(&app, "Zig").unwrap();
    click_node(&mut app, input);
    assert_eq!(focused_node(&app), Some(input));
    press_pointer_node(&mut app, option);
    assert!(open.get_untracked());
    assert_eq!(selected.get_untracked(), 0);
    release_pointer_node(&mut app, option);
    assert_eq!(selected.get_untracked(), 1);
    assert!(!open.get_untracked());
}

#[test]
fn combobox_pointer_cancel_does_not_select_and_later_tab_blur_closes() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(true);
    let button_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let button_capture: Rc<Cell<NodeId>> = Rc::clone(&button_ref);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        let combo: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            open,
            tokens,
        )
        .placeholder("Search".to_string())
        .mount();
        let button: NodeId = EuvButton::new("Outside".to_string(), tokens).mount();
        button_capture.set(button);
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                { combo }
                { button }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let input: NodeId = find_a11y_node(&app, A11yRole::TextInput, "Search").unwrap();
    let option: NodeId = find_text_node(&app, "Zig").unwrap();
    click_node(&mut app, input);
    press_pointer_node(&mut app, option);
    cancel_active_pointer(&mut app);
    assert_eq!(selected.get_untracked(), 0);
    assert!(open.get_untracked());
    press_key(&mut app, KeyCode::Tab);
    assert_eq!(focused_node(&app), Some(button_ref.get()));
    assert!(!open.get_untracked());
}

#[test]
fn combobox_escape_from_pointer_focused_option_closes_without_selecting() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::default();
    let selected: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(true);
    let mut app: App = headless_app(360, 480);
    let _: NodeId = app.mount(move || {
        EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string()],
            selected,
            open,
            tokens,
        )
        .placeholder("Search".to_string())
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let input: NodeId = find_a11y_node(&app, A11yRole::TextInput, "Search").unwrap();
    let option: NodeId = find_text_node(&app, "Zig").unwrap();
    click_node(&mut app, input);
    press_pointer_node(&mut app, option);
    assert!(open.get_untracked());
    press_key(&mut app, KeyCode::Escape);
    assert_eq!(selected.get_untracked(), 0);
    assert!(!open.get_untracked());
}

#[test]
fn round10_cross_viewport_light_dark_trailing_input_chart_and_chat_e2e() {
    let viewports: [(u32, u32); 5] = [
        (320, 640),
        (390, 844),
        (768, 1024),
        (1280, 800),
        (1920, 1080),
    ];
    for (vw, vh) in viewports {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            ReactiveRuntime::reset();
            let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, mode);
            let mounted_theme: UiThemeState = theme.clone();
            let tokens: ThemeTokens = theme.current_tokens();
            let val_sig: Signal<String> = Signal::new("https://devhub.vip".to_string());
            let card_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let chart_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let input_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let card_cap: Rc<Cell<NodeId>> = Rc::clone(&card_ref);
            let chart_cap: Rc<Cell<NodeId>> = Rc::clone(&chart_ref);
            let input_cap: Rc<Cell<NodeId>> = Rc::clone(&input_ref);
            let mut app: App = headless_app(vw, vh);
            let _: NodeId = app.mount(move || {
                provide_theme(mounted_theme);
                let pal: ThemePalette = tokens.get_palette();
                let action_btn: NodeId = EuvButton::new("Go".to_string(), tokens)
                    .ghost()
                    .small()
                    .mount();
                let inp_node: NodeId = EuvInput::new(val_sig, "Endpoint".to_string(), tokens)
                    .trailing(action_btn)
                    .mount();
                input_cap.set(inp_node);
                let opt: EuvChartOption = EuvChartOption::default()
                    .title(EuvChartTitle::new("Cross-Viewport Metric"))
                    .x_axis(EuvChartAxis::category(vec![
                        "A".to_string(),
                        "B".to_string(),
                        "C".to_string(),
                        "D".to_string(),
                    ]))
                    .y_axis(EuvChartAxis::default())
                    .add_series(EuvChartSeries::new(
                        "Ops",
                        EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                            12.0, 25.0, 19.0, 34.0,
                        ])),
                    ));
                let chart_node: NodeId = EuvEChart::new(opt, tokens)
                    .style(style! { Height::Size(Length::Number(180.0)) })
                    .mount();
                chart_cap.set(chart_node);
                let msg_node: NodeId = EuvChatMessage::new(
                    ChatRole::User,
                    Signal::new("Verify multi-viewport containment.".to_string()),
                    Signal::new(false),
                    tokens,
                )
                .author("User")
                .render();
                let card_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Flex::Direction(FlexDirection::Column)
                    Space::Gap(Length::Number(SPACE_SM))
                    Space::Padding(Edges::all(SPACE_SM))
                    Paint::Background(pal.get_card())
                    Layout::Overflow(Overflow::Hidden)
                };
                let mut card_id: NodeId = NodeId::default();
                let root: NodeId = view! {
                    column {
                        node_ref: card_id
                        style: card_st
                        { inp_node }
                        { chart_node }
                        { msg_node }
                    }
                };
                card_cap.set(card_id);
                root
            });
            let _: FrameStats = app.step_frame().unwrap();
            let card_rect: Rect = node_bounds(&app, card_ref.get());
            let chart_rect: Rect = node_bounds(&app, chart_ref.get());
            let input_rect: Rect = node_bounds(&app, input_ref.get());
            let card_right: f32 = card_rect.get_x() + card_rect.get_width();
            assert!(
                chart_rect.get_x() + chart_rect.get_width() <= card_right + 1.0,
                "chart overflowed card at {vw}x{vh} {mode:?}"
            );
            assert!(
                input_rect.get_x() + input_rect.get_width() <= card_right + 1.0,
                "trailing input overflowed card at {vw}x{vh} {mode:?}"
            );
            theme.toggle_mode();
            let _: FrameStats = app.step_frame().unwrap();
            clear_provided_theme();
        }
    }
}

#[test]
fn responsive_grid_equalizes_same_row_card_heights_and_widths() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let card_a_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let card_b_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let card_a_cap: Rc<Cell<NodeId>> = Rc::clone(&card_a_ref);
    let card_b_cap: Rc<Cell<NodeId>> = Rc::clone(&card_b_ref);
    let mut app: App = headless_app(840, 600);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let pal: ThemePalette = tokens.get_palette();
        let card_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(pal.get_card())
            Paint::Border(Border::new(1.0, pal.get_border()))
        };
        let txt_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Overflow(TextOverflow::Wrap)
        };
        let short_card: NodeId = view! {
            column {
                style: card_st
                text {
                    style: txt_st
                    "Short"
                }
            }
        };
        let tall_card: NodeId = view! {
            column {
                style: card_st
                text {
                    style: txt_st
                    "Line 1"
                }
                text {
                    style: txt_st
                    "Line 2"
                }
                text {
                    style: txt_st
                    "Line 3"
                }
                text {
                    style: txt_st
                    "Line 4"
                }
                text {
                    style: txt_st
                    "Line 5"
                }
            }
        };
        card_a_cap.set(short_card);
        card_b_cap.set(tall_card);
        let fixed_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(48.0))
            Paint::Background(pal.get_card())
        };
        let fixed_card: NodeId = view! {
            column {
                style: fixed_st
            }
        };
        EuvResponsiveGrid::new(tokens)
            .cols_compact(2)
            .cols_medium(2)
            .cols_expanded(2)
            .gap(SPACE_SM)
            .children(vec![short_card, tall_card, fixed_card])
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let rect_a: Rect = node_bounds(&app, card_a_ref.get());
    let rect_b: Rect = node_bounds(&app, card_b_ref.get());
    assert!((rect_a.get_width() - rect_b.get_width()).abs() <= 1.0);
    assert!(
        (rect_a.get_height() - rect_b.get_height()).abs() <= 1.0,
        "same-row cards must share height: a={} b={}",
        rect_a.get_height(),
        rect_b.get_height()
    );
    clear_provided_theme();
}

#[test]
fn euv_chart_and_mermaid_never_overflow_narrow_card() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let card_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chart_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let mermaid_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let card_cap: Rc<Cell<NodeId>> = Rc::clone(&card_ref);
    let chart_cap: Rc<Cell<NodeId>> = Rc::clone(&chart_ref);
    let mermaid_cap: Rc<Cell<NodeId>> = Rc::clone(&mermaid_ref);
    let mut app: App = headless_app(320, 720);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let pal: ThemePalette = tokens.get_palette();
        let mut pts: Vec<EuvChartPoint> = Vec::with_capacity(20);
        for idx in 0..20usize {
            pts.push(EuvChartPoint::new(
                format!("Label-{idx:02}"),
                ((idx + 1) * 7) as f32,
            ));
        }
        let chart_node: NodeId = view! {
            EuvChart {
                title: "Dense Series".to_string()
                kind: EuvChartKind::Bar
                data: pts
                tokens: tokens
            }
        };
        let empty_chart: NodeId = view! {
            EuvChart {
                title: "Empty".to_string()
                kind: EuvChartKind::Line
                data: Vec::new()
                tokens: tokens
            }
        };
        let tiny_box_st: Style = style! {
            Width::Size(Length::Number(2.0))
            Height::Size(Length::Number(2.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let tiny_chart: NodeId = view! {
            EuvChart {
                title: "Tiny".to_string()
                kind: EuvChartKind::Area
                data: vec![EuvChartPoint::new("A".to_string(), 10.0)]
                tokens: tokens
            }
        };
        let tiny_wrap: NodeId = view! {
            column {
                style: tiny_box_st
                { tiny_chart }
            }
        };
        let mermaid_node: NodeId = EuvMermaid::new(
            "graph LR\n  A[VeryLongNodeAlpha] --> B[VeryLongNodeBeta] --> C[VeryLongNodeGamma] --> D[VeryLongNodeDelta]".to_string(),
            tokens,
        )
        .mount();
        chart_cap.set(chart_node);
        mermaid_cap.set(mermaid_node);
        let card_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_SM))
            Paint::Background(pal.get_card())
            Layout::Overflow(Overflow::Hidden)
        };
        let mut card_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                node_ref: card_id
                style: card_st
                { chart_node }
                { empty_chart }
                { tiny_wrap }
                { mermaid_node }
            }
        };
        card_cap.set(card_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let card_rect: Rect = node_bounds(&app, card_ref.get());
    let chart_rect: Rect = node_bounds(&app, chart_ref.get());
    let mermaid_rect: Rect = node_bounds(&app, mermaid_ref.get());
    let card_right: f32 = card_rect.get_x() + card_rect.get_width();
    assert!(chart_rect.get_x() + chart_rect.get_width() <= card_right + 1.0);
    assert!(mermaid_rect.get_x() + mermaid_rect.get_width() <= card_right + 1.0);
    let has_clip: bool = app
        .get_renderer()
        .get_display_list()
        .get_commands()
        .iter()
        .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::PushClip(_)));
    assert!(has_clip, "EuvChart painter must push clip to bounds");
    clear_provided_theme();
}

#[test]
fn euv_input_trailing_actions_concentric_fit_and_zero_text_overlap() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let geo: ThemeGeometry = tokens.get_geometry();
    let value: Signal<String> = Signal::new(
        "https://api.example.com/v1/very/long/endpoint/path/for/overlap/check".to_string(),
    );
    let root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_a_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_b_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_cap: Rc<Cell<NodeId>> = Rc::clone(&root_ref);
    let btn_a_cap: Rc<Cell<NodeId>> = Rc::clone(&btn_a_ref);
    let btn_b_cap: Rc<Cell<NodeId>> = Rc::clone(&btn_b_ref);
    let mut app: App = headless_app(400, 200);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let btn_a: NodeId = EuvButton::new("Run".to_string(), tokens)
            .variant(EuvButtonVariant::Primary)
            .mount();
        let btn_b: NodeId = EuvButton::new("Git".to_string(), tokens)
            .outline()
            .small()
            .mount();
        let btn_c: NodeId = EuvButton::new("X".to_string(), tokens)
            .size(EuvButtonSize::Icon)
            .mount();
        let tall_square_st: Style = style! {
            Width::Size(Length::Number(20.0))
            Height::Size(Length::Number(48.0))
            Paint::Radius(Length::Number(0.0))
        };
        let tall_square: NodeId = view! {
            view {
                style: tall_square_st
            }
        };
        let single_btn: NodeId = EuvButton::new("Go".to_string(), tokens).small().mount();
        btn_a_cap.set(btn_a);
        btn_b_cap.set(btn_b);
        let inp: NodeId = EuvInput::new(value, "Command".to_string(), tokens)
            .trailing(single_btn)
            .trailing_actions(vec![btn_a, btn_b])
            .trailing_action(btn_c)
            .trailing_action(tall_square)
            .mount();
        root_cap.set(inp);
        inp
    });
    let _: FrameStats = app.step_frame().unwrap();
    let root_rect: Rect = node_bounds(&app, root_ref.get());
    let btn_a_rect: Rect = node_bounds(&app, btn_a_ref.get());
    let btn_b_rect: Rect = node_bounds(&app, btn_b_ref.get());
    let expected_rad: f32 = concentric_radius(geo.get_radius_md().max(0.0), CONTROL_INSET);
    let (in_rect, btn_a_rad, btn_b_rad): (Rect, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(root_ref.get());
            let in_b: Rect = tree
                .get_node(children[0])
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let rad_a: f32 = tree
                .get_node(btn_a_ref.get())
                .unwrap()
                .style_ref()
                .get_paint()
                .get_radius()
                .get_top_left();
            let rad_b: f32 = tree
                .get_node(btn_b_ref.get())
                .unwrap()
                .style_ref()
                .get_paint()
                .get_radius()
                .get_top_left();
            (in_b, rad_a, rad_b)
        },
        (Rect::default(), 0.0, 0.0),
    );
    assert!(in_rect.right() <= btn_a_rect.get_x() + 0.5);
    assert!(btn_a_rect.right() <= btn_b_rect.get_x() + 0.5);
    assert!(btn_b_rect.right() <= root_rect.right() + 0.5);
    assert!(btn_a_rect.get_height() <= root_rect.get_height() - 2.0 * CONTROL_INSET + 0.5);
    assert!((btn_a_rad - expected_rad).abs() <= 0.5);
    assert!((btn_b_rad - expected_rad).abs() <= 0.5);
    clear_provided_theme();
}

#[test]
fn euv_button_unifies_rectangular_corner_radius_across_sizes() {
    let tokens: ThemeTokens = ThemeTokens::default();
    let geo: ThemeGeometry = tokens.get_geometry();
    let expected: CornerRadius = CornerRadius::all(geo.get_radius_md().max(0.0));
    let small_r: CornerRadius = EuvButton::new("Sm".to_string(), tokens)
        .small()
        .resolved_style()
        .get_paint()
        .get_radius();
    let default_r: CornerRadius = EuvButton::new("Md".to_string(), tokens)
        .resolved_style()
        .get_paint()
        .get_radius();
    let large_r: CornerRadius = EuvButton::new("Lg".to_string(), tokens)
        .large()
        .resolved_style()
        .get_paint()
        .get_radius();
    let icon_r: CornerRadius = EuvButton::new("Ic".to_string(), tokens)
        .size(EuvButtonSize::Icon)
        .resolved_style()
        .get_paint()
        .get_radius();
    assert_eq!(small_r, expected);
    assert_eq!(default_r, expected);
    assert_eq!(large_r, expected);
    assert_eq!(icon_r, CornerRadius::all(RADIUS_PILL));
}

fn find_first_kind_input(tree: &SceneTree, root: NodeId) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if matches!(node.get_kind(), NodeKind::Input(_)) {
            return Some(nid);
        }
        for child in tree.children_vec(nid).into_iter().rev() {
            stack.push(child);
        }
    }
    None
}

fn find_first_a11y_role_in_subtree(
    tree: &SceneTree,
    root: NodeId,
    role: A11yRole,
) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if node
            .a11y_props_ref()
            .is_some_and(|props: &A11yProps| props.get_role() == role)
        {
            return Some(nid);
        }
        for child in tree.children_vec(nid).into_iter().rev() {
            stack.push(child);
        }
    }
    None
}

fn assert_trailing_inline_and_disjoint(
    tree: &SceneTree,
    wrapper: NodeId,
    trailing_btn: NodeId,
    multiline: bool,
) {
    let input_id: NodeId = find_first_kind_input(tree, wrapper).expect("inner input missing");
    let wrap_b: Rect = tree
        .get_node(wrapper)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let in_node: &SceneNode = tree.get_node(input_id).unwrap();
    let in_b: Rect = in_node.get_layout_box().get_bounds();
    let in_content: Rect = in_node.get_layout_box().get_content_bounds();
    let btn_b: Rect = tree
        .get_node(trailing_btn)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert!(in_b.get_width() > 0.0);
    assert!(btn_b.get_width() > 0.0);
    assert!(btn_b.get_height() > 0.0);
    assert!(in_b.right() <= btn_b.get_x() + 0.5);
    assert!(in_content.right() <= btn_b.get_x() - SPACE_SM + 0.5);
    assert!(btn_b.right() <= wrap_b.right() + 0.5);
    assert!(btn_b.get_y() >= wrap_b.get_y() - 0.5);
    assert!(btn_b.bottom() <= wrap_b.bottom() + 0.5);
    if !multiline {
        let in_cy: f32 = in_b.get_y() + in_b.get_height() * 0.5;
        let btn_cy: f32 = btn_b.get_y() + btn_b.get_height() * 0.5;
        assert!((in_cy - btn_cy).abs() <= 2.5);
    } else {
        assert!(btn_b.bottom() >= wrap_b.bottom() - CONTROL_INSET - 4.0);
    }
}

#[test]
fn euv_input_trailing_fill_and_icon_buttons_never_overlap_or_wrap_across_widths() {
    for &(vw, mode) in &[
        (260_u32, ThemeMode::Light),
        (320_u32, ThemeMode::Dark),
        (768_u32, ThemeMode::Light),
        (1440_u32, ThemeMode::Dark),
    ] {
        ReactiveRuntime::reset();
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, mode);
        let mounted_theme: UiThemeState = theme.clone();
        let tokens: ThemeTokens = theme.current_tokens();
        let geo: ThemeGeometry = tokens.get_geometry();
        let pal: ThemePalette = tokens.get_palette();
        let value: Signal<String> = Signal::new("x".repeat(200));
        let root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let fill_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let icon_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let tall_root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let tall_btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let r_cap: Rc<Cell<NodeId>> = Rc::clone(&root_ref);
        let f_cap: Rc<Cell<NodeId>> = Rc::clone(&fill_ref);
        let i_cap: Rc<Cell<NodeId>> = Rc::clone(&icon_ref);
        let tr_cap: Rc<Cell<NodeId>> = Rc::clone(&tall_root_ref);
        let tb_cap: Rc<Cell<NodeId>> = Rc::clone(&tall_btn_ref);
        let mut app: App = headless_app(vw, 240);
        let _: NodeId = app.mount(move || {
            provide_theme(mounted_theme);
            let fill_btn: NodeId = EuvButton::new("Go".to_string(), tokens)
                .secondary()
                .small()
                .fill(true)
                .mount();
            let icon_btn: NodeId = EuvButton::new("X".to_string(), tokens)
                .ghost()
                .size(EuvButtonSize::Icon)
                .mount();
            f_cap.set(fill_btn);
            i_cap.set(icon_btn);
            let inp: NodeId = EuvInput::new(value, "Secret endpoint".to_string(), tokens)
                .password(true)
                .trailing(fill_btn)
                .trailing_action(icon_btn)
                .mount();
            r_cap.set(inp);
            let tall_btn: NodeId = EuvButton::new("Run".to_string(), tokens).mount();
            tb_cap.set(tall_btn);
            let wrap_override: Style = style! {
                Height::Size(Length::Number(48.0))
                Flex::Wrap(FlexWrap::Wrap)
            };
            let tall_inp: NodeId = EuvInput::new(value, "Tall input".to_string(), tokens)
                .style(wrap_override)
                .trailing(tall_btn)
                .mount();
            tr_cap.set(tall_inp);
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: col_st
                    { inp }
                    { tall_inp }
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        let expected_h: f32 = (geo.get_control_md() - 2.0 * CONTROL_INSET).max(24.0);
        let expected_r: f32 = ThemeTokens::concentric_radius(geo.get_radius_md(), CONTROL_INSET);
        let inner_input_id: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| {
                let root_id: NodeId = root_ref.get();
                let fill_id: NodeId = fill_ref.get();
                let icon_id: NodeId = icon_ref.get();
                assert_trailing_inline_and_disjoint(tree, root_id, fill_id, false);
                assert_trailing_inline_and_disjoint(tree, root_id, icon_id, false);
                assert_trailing_inline_and_disjoint(
                    tree,
                    tall_root_ref.get(),
                    tall_btn_ref.get(),
                    false,
                );
                let fill_b: Rect = tree
                    .get_node(fill_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let icon_b: Rect = tree
                    .get_node(icon_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let tall_b: Rect = tree
                    .get_node(tall_btn_ref.get())
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                assert!(fill_b.right() <= icon_b.get_x() + 0.5);
                assert!(icon_b.get_height() <= expected_h + 0.5);
                assert!((icon_b.get_width() - icon_b.get_height()).abs() <= 0.5);
                assert!(tall_b.get_height() <= 48.0 - 2.0 * CONTROL_INSET + 0.5);
                let fill_r: f32 = tree
                    .get_node(fill_id)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_radius()
                    .get_top_left();
                let icon_r: f32 = tree
                    .get_node(icon_id)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_radius()
                    .get_top_left();
                assert!((fill_r - expected_r).abs() <= 0.5);
                assert!(icon_r >= RADIUS_PILL * 0.5);
                find_first_kind_input(tree, root_id).unwrap()
            },
            NodeId::default(),
        );
        let in_b: Rect = node_bounds(&app, inner_input_id);
        let wid: WindowId = app.get_window_state().get_id();
        let tap: PointerEvent = PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(in_b.get_x() + 10.0, in_b.get_y() + in_b.get_height() * 0.5),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, tap));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, tap));
        let _: FrameStats = app.step_frame().unwrap();
        let focused_border: Color = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root_ref.get())
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_border()
                    .get_color()
            },
            COLOR_TRANSPARENT,
        );
        assert_eq!(focused_border, pal.get_ring());
        let outside: PointerEvent = PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(2.0, 220.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, outside));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, outside));
        let _: FrameStats = app.step_frame().unwrap();
        let blurred_border: Color = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root_ref.get())
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_border()
                    .get_color()
            },
            COLOR_TRANSPARENT,
        );
        assert_eq!(blurred_border, pal.surface(SurfaceRole::Card).get_border());
        clear_provided_theme();
    }
}

#[test]
fn all_input_components_support_inline_trailing_slot_without_overlap_or_wrap() {
    for &vw in &[320_u32, 960_u32] {
        ReactiveRuntime::reset();
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let mounted_theme: UiThemeState = theme.clone();
        let tokens: ThemeTokens = theme.current_tokens();
        let long_text: String = "alpha-beta-gamma-".repeat(12);
        let ta_sig: Signal<String> = Signal::new(long_text.clone());
        let sb_sig: Signal<String> = Signal::new(long_text.clone());
        let ac_sig: Signal<String> = Signal::new(long_text.clone());
        let m1_sig: Signal<String> = Signal::new(long_text.clone());
        let m2_sig: Signal<String> = Signal::new(long_text.clone());
        let ig_sig: Signal<String> = Signal::new(long_text);
        let tags_sig: Signal<Vec<String>> = Signal::new(vec!["ui".to_string()]);
        let num_sig: Signal<i64> = Signal::new(4);
        let sel_sig: Signal<usize> = Signal::new(0);
        let sel_open: Signal<bool> = Signal::new(true);
        let refs: Rc<RefCell<Vec<(NodeId, NodeId, bool)>>> = Rc::new(RefCell::new(Vec::new()));
        let tag_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let tbl_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let num_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let sel_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let refs_cap: Rc<RefCell<Vec<(NodeId, NodeId, bool)>>> = Rc::clone(&refs);
        let tag_cap: Rc<Cell<NodeId>> = Rc::clone(&tag_ref);
        let tbl_cap: Rc<Cell<NodeId>> = Rc::clone(&tbl_ref);
        let num_cap: Rc<Cell<NodeId>> = Rc::clone(&num_ref);
        let sel_cap: Rc<Cell<NodeId>> = Rc::clone(&sel_ref);
        let mut app: App = headless_app(vw, 900);
        let _: NodeId = app.mount(move || {
            provide_theme(mounted_theme);
            let b_ta: NodeId = EuvButton::new("Send".to_string(), tokens).small().mount();
            let ta: NodeId = EuvTextarea::new(ta_sig, "Notes".to_string(), tokens)
                .trailing(b_ta)
                .mount();
            let b_sb: NodeId = EuvButton::new("Go".to_string(), tokens).small().mount();
            let sb: NodeId = EuvSearchBar::new(sb_sig, tokens).trailing(b_sb).mount();
            let b_ac: NodeId = EuvButton::new("Add".to_string(), tokens)
                .secondary()
                .small()
                .mount();
            let ac: NodeId = EuvAutocomplete::new(ac_sig, vec!["alpha".to_string()], tokens)
                .trailing(b_ac)
                .mount();
            let b_m1: NodeId = EuvButton::new("Post".to_string(), tokens).small().mount();
            let m1: NodeId = EuvMentionInput::new(m1_sig, Vec::new(), tokens)
                .trailing(b_m1)
                .mount();
            let b_m2: NodeId = EuvButton::new("Post".to_string(), tokens).small().mount();
            let m2: NodeId = EuvMentionInput::new(m2_sig, Vec::new(), tokens)
                .multiline(true)
                .trailing(b_m2)
                .mount();
            let b_ig: NodeId = EuvButton::new("Copy".to_string(), tokens)
                .secondary()
                .small()
                .mount();
            let ig: NodeId = EuvInputGroup::new(ig_sig, tokens)
                .prefix("https://")
                .suffix(".dev")
                .trailing(b_ig)
                .mount();
            let tag_node: NodeId = EuvTagInput::new(tags_sig, tokens).mount();
            let tbl_node: NodeId = EuvDataTable::new(
                vec!["Name".to_string()],
                vec![vec!["Core".to_string()]],
                tokens,
            )
            .mount();
            let num_node: NodeId = EuvNumberInput::new(num_sig, tokens).mount();
            let sel_node: NodeId = EuvSelect::new(
                vec!["One".to_string(), "Two".to_string()],
                sel_sig,
                sel_open,
                tokens,
            )
            .mount();
            refs_cap.borrow_mut().extend_from_slice(&[
                (ta, b_ta, true),
                (sb, b_sb, false),
                (ac, b_ac, false),
                (m1, b_m1, false),
                (m2, b_m2, true),
                (ig, b_ig, false),
            ]);
            tag_cap.set(tag_node);
            tbl_cap.set(tbl_node);
            num_cap.set(num_node);
            sel_cap.set(sel_node);
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: col_st
                    { ta }
                    { sb }
                    { ac }
                    { m1 }
                    { m2 }
                    { ig }
                    { tag_node }
                    { tbl_node }
                    { num_node }
                    { sel_node }
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        let pairs: Vec<(NodeId, NodeId, bool)> = refs.borrow().clone();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                for (wrapper, btn, multiline) in pairs {
                    assert_trailing_inline_and_disjoint(tree, wrapper, btn, multiline);
                }
                let tag_input_wrap: NodeId = tree.children_vec(tag_ref.get())[1];
                let tag_add: NodeId =
                    find_first_a11y_role_in_subtree(tree, tag_input_wrap, A11yRole::Button)
                        .expect("tag add button missing");
                assert_trailing_inline_and_disjoint(tree, tag_input_wrap, tag_add, false);
                let tbl_input_wrap: NodeId = tree.children_vec(tbl_ref.get())[0];
                let tbl_sort: NodeId =
                    find_first_a11y_role_in_subtree(tree, tbl_input_wrap, A11yRole::Button)
                        .expect("table sort button missing");
                assert_trailing_inline_and_disjoint(tree, tbl_input_wrap, tbl_sort, false);
                let num_wrap: &SceneNode = tree.get_node(num_ref.get()).unwrap();
                assert_eq!(
                    num_wrap.style_ref().get_layout().get_flex_wrap(),
                    FlexWrap::NoWrap
                );
                let num_children: Vec<NodeId> = tree.children_vec(num_ref.get());
                let readout_r: f32 = tree
                    .get_node(num_children[1])
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .get_radius()
                    .get_top_left();
                assert!((readout_r - tokens.get_geometry().get_radius_md()).abs() <= 0.01);
                let sel_children: Vec<NodeId> = tree.children_vec(sel_ref.get());
                let sel_portal: &SceneNode = tree.get_node(sel_children[1]).unwrap();
                assert!(matches!(sel_portal.get_kind(), NodeKind::Portal));
                assert_ne!(
                    sel_portal.style_ref().get_layout().get_position(),
                    Position::Relative
                );
                let sel_trig_w: f32 = tree
                    .get_node(sel_children[0])
                    .unwrap()
                    .get_layout_box()
                    .get_bounds()
                    .get_width();
                let sel_menu_w: f32 = sel_portal.get_layout_box().get_bounds().get_width();
                assert!((sel_trig_w - sel_menu_w).abs() <= 1.0);
            },
            (),
        );
        clear_provided_theme();
    }
}

fn dispatch_mouse(app: &mut App, wid: WindowId, kind: u8, x: f32, y: f32) {
    let ev: PointerEvent = PointerEvent::mouse(x, y);
    let wev: WindowEvent = match kind {
        0 => WindowEvent::PointerMove(wid, ev),
        1 => WindowEvent::PointerDown(wid, ev),
        _ => WindowEvent::PointerUp(wid, ev),
    };
    app.dispatch_window_event(wev);
}

#[test]
fn sliding_overlay_drag_expand_cancel_scrim_lifecycle_and_reduced_motion() {
    for is_drawer in [false, true] {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        set_reduced_motion(false);
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let mounted_theme: UiThemeState = theme.clone();
        let tokens: ThemeTokens = theme.current_tokens();
        let open: Signal<bool> = Signal::new(true);
        let modal_open: Signal<bool> = Signal::new(true);
        let root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let modal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let root_cap: Rc<Cell<NodeId>> = Rc::clone(&root_ref);
        let modal_cap: Rc<Cell<NodeId>> = Rc::clone(&modal_ref);
        let mut app: App = headless_app(800, 800);
        let _: NodeId = app.mount(move || {
            provide_theme(mounted_theme);
            let body: NodeId = view! { text { "Overlay Body" } };
            let overlay: NodeId = if is_drawer {
                EuvDrawer::new(open, "Drawer".to_string(), body, tokens).mount()
            } else {
                EuvSheet::new(open, "Sheet".to_string(), body, tokens).mount()
            };
            root_cap.set(overlay);
            let m_body: NodeId = view! { text { "Modal Body" } };
            let modal: NodeId =
                EuvModal::new(modal_open, "Modal".to_string(), m_body, tokens).mount();
            modal_cap.set(modal);
            let wrap_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
            };
            view! {
                column {
                    style: wrap_st
                    { modal }
                    { overlay }
                }
            }
        });
        for _ in 0..4 {
            let _: FrameStats = app.step_game_frame(0.05).unwrap();
        }
        let wid: WindowId = app.get_window_state().get_id();
        let scrim: NodeId = root_ref.get();
        let modal: NodeId = modal_ref.get();
        let panel: NodeId = child_nodes(&app, scrim)[0];
        let grabber: NodeId = child_nodes(&app, panel)[0];
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(mnode) = tree.get_node_mut(modal) {
                    let _: &mut LayoutStyle = mnode
                        .get_mut_style()
                        .get_mut_layout()
                        .set_display(Display::None);
                }
            },
            (),
        );
        let _: bool = modal_open.set(false);
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(
            wid,
            SafeAreaInsets::new(12.0, 10.0, 20.0, 8.0),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let init_bounds: Rect = node_bounds(&app, panel);
        let init_ext: f32 = if is_drawer {
            init_bounds.get_width()
        } else {
            init_bounds.get_height()
        };
        let gc: Point = node_center(&app, grabber);
        let (gx, gy): (f32, f32) = (gc.get_x(), gc.get_y());
        dispatch_mouse(&mut app, wid, 0, gx, gy);
        dispatch_mouse(&mut app, wid, 1, gx, gy);
        if is_drawer {
            dispatch_mouse(&mut app, wid, 0, gx - 80.0, gy);
            dispatch_mouse(&mut app, wid, 2, gx - 80.0, gy);
        } else {
            dispatch_mouse(&mut app, wid, 0, gx, gy - 80.0);
            dispatch_mouse(&mut app, wid, 2, gx, gy - 80.0);
        }
        let _: FrameStats = app.step_frame().unwrap();
        assert!(open.get_untracked());
        let exp_bounds: Rect = node_bounds(&app, panel);
        let exp_ext: f32 = if is_drawer {
            exp_bounds.get_width()
        } else {
            exp_bounds.get_height()
        };
        assert!(exp_ext >= init_ext);
        let gc2: Point = node_center(&app, grabber);
        let (gx2, gy2): (f32, f32) = (gc2.get_x(), gc2.get_y());
        dispatch_mouse(&mut app, wid, 0, gx2, gy2);
        dispatch_mouse(&mut app, wid, 1, gx2, gy2);
        if is_drawer {
            dispatch_mouse(&mut app, wid, 0, gx2 + 80.0, gy2);
            dispatch_mouse(&mut app, wid, 2, gx2 + 80.0, gy2);
        } else {
            dispatch_mouse(&mut app, wid, 0, gx2, gy2 + 80.0);
            dispatch_mouse(&mut app, wid, 2, gx2, gy2 + 80.0);
        }
        let _: FrameStats = app.step_frame().unwrap();
        assert!(open.get_untracked());
        let gc3: Point = node_center(&app, grabber);
        let (gx3, gy3): (f32, f32) = (gc3.get_x(), gc3.get_y());
        dispatch_mouse(&mut app, wid, 0, gx3, gy3);
        dispatch_mouse(&mut app, wid, 1, gx3, gy3);
        if is_drawer {
            dispatch_mouse(&mut app, wid, 0, gx3 + 2.0, gy3);
            dispatch_mouse(&mut app, wid, 2, gx3 + 2.0, gy3);
        } else {
            dispatch_mouse(&mut app, wid, 0, gx3, gy3 + 2.0);
            dispatch_mouse(&mut app, wid, 2, gx3, gy3 + 2.0);
        }
        let _: FrameStats = app.step_frame().unwrap();
        assert!(open.get_untracked());
        let gc4: Point = node_center(&app, grabber);
        let (gx4, gy4): (f32, f32) = (gc4.get_x(), gc4.get_y());
        dispatch_mouse(&mut app, wid, 0, gx4, gy4);
        dispatch_mouse(&mut app, wid, 1, gx4, gy4);
        if is_drawer {
            dispatch_mouse(&mut app, wid, 0, gx4 + 40.0, gy4);
        } else {
            dispatch_mouse(&mut app, wid, 0, gx4, gy4 + 40.0);
        }
        cancel_active_pointer(&mut app);
        cancel_active_pointer(&mut app);
        assert!(open.get_untracked());
        let gc5: Point = node_center(&app, grabber);
        let (gx5, gy5): (f32, f32) = (gc5.get_x(), gc5.get_y());
        dispatch_mouse(&mut app, wid, 0, gx5, gy5);
        dispatch_mouse(&mut app, wid, 1, gx5, gy5);
        if is_drawer {
            dispatch_mouse(&mut app, wid, 0, gx5 + 30.0, gy5);
        } else {
            dispatch_mouse(&mut app, wid, 0, gx5, gy5 + 30.0);
        }
        app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Paused));
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::Lifecycle(LifecycleEvent::Resumed));
        let _: FrameStats = app.step_frame().unwrap();
        cancel_active_pointer(&mut app);
        dispatch_mouse(&mut app, wid, 0, 8.0, 8.0);
        dispatch_mouse(&mut app, wid, 1, 8.0, 8.0);
        dispatch_mouse(&mut app, wid, 2, 8.0, 8.0);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(!open.get_untracked());
        let _: bool = open.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        set_reduced_motion(true);
        let _: bool = open.set(false);
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(node_display(&app, scrim), Display::None);
        set_reduced_motion(false);
        let _: bool = open.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(snode) = tree.get_node_mut(scrim) {
                    let _: &mut LayoutStyle = snode
                        .get_mut_style()
                        .get_mut_layout()
                        .set_display(Display::None);
                }
            },
            (),
        );
        let _: bool = open.set(false);
        let _: FrameStats = app.step_frame().unwrap();
        let _: bool = open.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        theme.select_scheme(DesignScheme::Cupertino);
        theme.toggle_mode();
        let _: FrameStats = app.step_frame().unwrap();
        clear_provided_theme();
    }
    set_reduced_motion(false);
}

#[test]
fn trailing_slot_builders_focus_blur_theme_and_percent_width_normalization() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let bare_ta_sig: Signal<String> = Signal::new("bare".to_string());
    let wrap_ta_sig: Signal<String> = Signal::new("wrap".to_string());
    let sb_sig: Signal<String> = Signal::new("find".to_string());
    let ac_sig: Signal<String> = Signal::new("al".to_string());
    let mn_sig: Signal<String> = Signal::new("hello".to_string());
    let ig_sig: Signal<String> = Signal::new("host".to_string());
    let sw_sig: Signal<bool> = Signal::new(false);
    let cb_sig: Signal<bool> = Signal::new(false);
    let bare_ta_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let wrap_ta_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pct_btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sw_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cb_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bare_cap: Rc<Cell<NodeId>> = Rc::clone(&bare_ta_ref);
    let wrap_cap: Rc<Cell<NodeId>> = Rc::clone(&wrap_ta_ref);
    let pct_cap: Rc<Cell<NodeId>> = Rc::clone(&pct_btn_ref);
    let sw_cap: Rc<Cell<NodeId>> = Rc::clone(&sw_ref);
    let cb_cap: Rc<Cell<NodeId>> = Rc::clone(&cb_ref);
    let mut app: App = headless_app(640, 1200);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let bare_ta: NodeId = EuvTextarea::new(bare_ta_sig, "Bare".to_string(), tokens).mount();
        bare_cap.set(bare_ta);
        let b1: NodeId = EuvButton::new("One".to_string(), tokens).small().mount();
        let b2: NodeId = EuvButton::new("Two".to_string(), tokens)
            .ghost()
            .small()
            .mount();
        let custom_ta_st: Style = style! {
            Paint::Radius(Length::Number(16.0))
        };
        let wrap_ta: NodeId = EuvTextarea::new(wrap_ta_sig, "Wrapped".to_string(), tokens)
            .style(custom_ta_st)
            .trailing_action(b1)
            .trailing_actions(vec![b2])
            .mount();
        wrap_cap.set(wrap_ta);
        let neg_btn: NodeId = EuvButton::new("Neg".to_string(), tokens).small().mount();
        let neg_ta: NodeId = EuvTextarea::new(wrap_ta_sig, "Neg".to_string(), tokens)
            .style(style! { Paint::Radius(Length::Number(-2.0)) })
            .trailing_action(neg_btn)
            .mount();
        let sb_b1: NodeId = EuvButton::new("S1".to_string(), tokens).small().mount();
        let sb_b2: NodeId = EuvButton::new("S2".to_string(), tokens).small().mount();
        let sb: NodeId = EuvSearchBar::new(sb_sig, tokens)
            .trailing_action(sb_b1)
            .trailing_actions(vec![sb_b2])
            .mount();
        let ac_b1: NodeId = EuvButton::new("A1".to_string(), tokens).small().mount();
        let ac_b2: NodeId = EuvButton::new("A2".to_string(), tokens).small().mount();
        let ac: NodeId = EuvAutocomplete::new(ac_sig, vec!["alpha".to_string()], tokens)
            .trailing_action(ac_b1)
            .trailing_actions(vec![ac_b2])
            .mount();
        let mn_b1: NodeId = EuvButton::new("M1".to_string(), tokens).small().mount();
        let mn_b2: NodeId = EuvButton::new("M2".to_string(), tokens).small().mount();
        let mn: NodeId = EuvMentionInput::new(mn_sig, Vec::new(), tokens)
            .trailing_action(mn_b1)
            .trailing_actions(vec![mn_b2])
            .mount();
        let ig_b1: NodeId = EuvButton::new("I1".to_string(), tokens).small().mount();
        let ig_b2: NodeId = EuvButton::new("I2".to_string(), tokens).small().mount();
        Context::current().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(btn_node) = tree.get_node_mut(ig_b2) {
                    let _: &mut LayoutStyle = btn_node
                        .get_mut_style()
                        .get_mut_layout()
                        .set_width(Length::Percent(100.0));
                }
            },
            (),
        );
        pct_cap.set(ig_b2);
        let ig: NodeId = EuvInputGroup::new(ig_sig, tokens)
            .trailing_action(ig_b1)
            .trailing_actions(vec![ig_b2])
            .mount();
        let sw: NodeId = EuvSwitch::new(sw_sig, "Switch".to_string(), tokens).mount();
        let cb: NodeId = EuvCheckbox::new(cb_sig, "Check".to_string(), tokens).mount();
        sw_cap.set(sw);
        cb_cap.set(cb);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { wrap_ta }
                { bare_ta }
                { neg_ta }
                { sb }
                { ac }
                { mn }
                { ig }
                { sw }
                { cb }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let pct_w: Length = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pct_btn_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_width()
        },
        Length::Auto,
    );
    assert_eq!(pct_w, Length::Auto);
    let inner_ta: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| find_first_kind_input(tree, wrap_ta_ref.get()).unwrap(),
        NodeId::default(),
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            for nid in [bare_ta_ref.get(), inner_ta, sw_ref.get(), cb_ref.get()] {
                if let Some(node) = tree.get_node_mut(nid) {
                    let _: &mut SceneNode = node.set_a11y(None);
                }
            }
        },
        (),
    );
    let _: bool = bare_ta_sig.set("bare-updated".to_string());
    let _: bool = wrap_ta_sig.set("wrap-updated".to_string());
    let _: bool = sw_sig.set(true);
    let _: bool = cb_sig.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    click_node(&mut app, inner_ta);
    assert_eq!(focused_node(&app), Some(inner_ta));
    assert_eq!(
        node_border(&app, wrap_ta_ref.get()).get_color(),
        theme.current_tokens().get_palette().get_ring()
    );
    theme.select_scheme(DesignScheme::DaisyUi);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    theme.select_scheme(DesignScheme::Monochrome);
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    dispatch_mouse(&mut app, wid, 1, 2.0, 1180.0);
    dispatch_mouse(&mut app, wid, 2, 2.0, 1180.0);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        node_border(&app, wrap_ta_ref.get()).get_color(),
        theme
            .current_tokens()
            .get_palette()
            .surface(SurfaceRole::Card)
            .get_border()
    );
    clear_provided_theme();
}

#[test]
fn scroll_area_and_app_drop_release_scene_handle_without_rc_cycle() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let scene: SceneHandle = SceneHandle::new_tree();
    let weak_scene: WeakSceneHandle = scene.downgrade();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let sentinel: Rc<u8> = Rc::new(1);
    let weak_sentinel: Weak<u8> = Rc::downgrade(&sentinel);
    let (area, scroll_handler): (NodeId, EventHandler) = Context::with(ctx.clone(), || {
        let child: NodeId = view! { text { "Scroll Item" } };
        let mut child_ctx: Context = Context::current();
        child_ctx.on_click(child, move |_: &Event| {
            let _: u8 = *sentinel;
        });
        let scroll_id: NodeId = EuvScrollArea::new(tokens).child(child).mount();
        let handler: EventHandler = child_ctx.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_id)
                    .and_then(|node: &SceneNode| {
                        node.get_handlers()
                            .handler_for(&EventKind::Scroll(Point::default()))
                    })
                    .unwrap()
            },
            Rc::new(RefCell::new(|_: &Event| {})),
        );
        (scroll_id, handler)
    });
    assert_eq!(scene.strong_count(), 2);
    scene.with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(area, Point::new(42.0, 90.0));
        },
        (),
    );
    if let Ok(mut cb) = scroll_handler.try_borrow_mut() {
        cb(&Event::new(area, EventKind::Scroll(Point::default())));
    }
    let clamped: Point = scene.with_read(
        |tree: &SceneTree| {
            tree.get_node(area)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    );
    assert!((clamped.get_x() - 0.0).abs() <= 0.01);
    drop(ctx);
    drop(scene);
    assert!(weak_scene.upgrade().is_none());
    assert!(weak_sentinel.upgrade().is_none());
    if let Ok(mut cb) = scroll_handler.try_borrow_mut() {
        cb(&Event::new(area, EventKind::Scroll(Point::default())));
    }
    drop(scroll_handler);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let app_tokens: ThemeTokens = theme.current_tokens();
    let inp_sig: Signal<String> = Signal::new("hello world".to_string());
    let ta_sig: Signal<String> = Signal::new("notes".to_string());
    let tog_sig: Signal<bool> = Signal::new(false);
    let sheet_open: Signal<bool> = Signal::new(false);
    let drawer_open: Signal<bool> = Signal::new(false);
    let child_sentinel: Rc<u8> = Rc::new(2);
    let weak_child: Weak<u8> = Rc::downgrade(&child_sentinel);
    let detached_sentinel: Rc<u8> = Rc::new(3);
    let weak_detached: Weak<u8> = Rc::downgrade(&detached_sentinel);
    let mut app: App = headless_app(640, 800);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let detached_child: NodeId = view! { text { "Detached" } };
        let mut mount_ctx: Context = Context::current();
        mount_ctx.on_click(detached_child, move |_: &Event| {
            let _: u8 = *detached_sentinel;
        });
        let _: NodeId = EuvScrollArea::new(app_tokens).child(detached_child).mount();
        let live_child: NodeId = view! { text { "Live" } };
        mount_ctx.on_click(live_child, move |_: &Event| {
            let _: u8 = *child_sentinel;
        });
        let live_area: NodeId = EuvScrollArea::new(app_tokens).child(live_child).mount();
        let footer: NodeId = EuvFooter::new("Footer".to_string(), app_tokens).mount();
        let toggle: NodeId = EuvToggle::new(tog_sig, "Toggle".to_string(), app_tokens).mount();
        let input: NodeId = EuvInput::new(inp_sig, "Ctx field".to_string(), app_tokens).mount();
        let textarea: NodeId =
            EuvTextarea::new(ta_sig, "Ctx notes".to_string(), app_tokens).mount();
        let s_body: NodeId = view! { text { "S" } };
        let d_body: NodeId = view! { text { "D" } };
        let sheet: NodeId = EuvSheet::new(sheet_open, "S".to_string(), s_body, app_tokens).mount();
        let drawer: NodeId =
            EuvDrawer::new(drawer_open, "D".to_string(), d_body, app_tokens).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { input }
                { textarea }
                { live_area }
                { toggle }
                { footer }
                { sheet }
                { drawer }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let inp_node: NodeId = find_a11y_node(&app, A11yRole::TextInput, "Ctx field").unwrap();
    let inp_pt: Point = node_center(&app, inp_node);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            inp_pt,
            PointerButton::Secondary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            inp_pt,
            PointerButton::Secondary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(find_a11y_node(&app, A11yRole::Menu, INPUT_CTX_MENU_A11Y).is_some());
    let sel_all: NodeId = find_a11y_node(&app, A11yRole::MenuItem, INPUT_CTX_LABEL_SELECT_ALL)
        .expect("select all menu item missing");
    click_node(&mut app, sel_all);
    assert!(find_a11y_node(&app, A11yRole::Menu, INPUT_CTX_MENU_A11Y).is_none());
    let ctx_menu_handler: EventHandler = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inp_node)
                .and_then(|node: &SceneNode| {
                    node.get_handlers()
                        .handler_for(&EventKind::ContextMenu(Point::default()))
                })
                .unwrap()
        },
        Rc::new(RefCell::new(|_: &Event| {})),
    );
    let weak_app_scene: WeakSceneHandle = app.get_scene().downgrade();
    assert!(weak_app_scene.upgrade().is_some());
    drop(app);
    assert!(weak_app_scene.upgrade().is_none());
    assert!(weak_child.upgrade().is_none());
    assert!(weak_detached.upgrade().is_none());
    if let Ok(mut cb) = ctx_menu_handler.try_borrow_mut() {
        cb(&Event::new(
            inp_node,
            EventKind::ContextMenu(Point::new(10.0, 10.0)),
        ));
    }
    drop(ctx_menu_handler);
    EuvOverlayStack::clear();
    clear_provided_theme();
}

#[test]
fn mobile_portrait_cards_and_grids_auto_fit_without_viewport_stretch() {
    for &(vw, vh) in &[(390_u32, 844_u32), (412_u32, 915_u32)] {
        ReactiveRuntime::reset();
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let mounted_theme: UiThemeState = theme.clone();
        let tokens: ThemeTokens = theme.current_tokens();
        let solo_card_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let solo_grid_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let solo_card_cap: Rc<Cell<NodeId>> = Rc::clone(&solo_card_ref);
        let solo_grid_cap: Rc<Cell<NodeId>> = Rc::clone(&solo_grid_ref);
        let mut solo_app: App = headless_app(vw, vh);
        let _: NodeId = solo_app.mount(move || {
            provide_theme(mounted_theme);
            let card: NodeId = EuvCard::new("Explore Diff".to_string(), tokens)
                .subtitle("Inspect workspace Git changes".to_string())
                .mount();
            let grid: NodeId = EuvResponsiveGrid::new(tokens)
                .cols_compact(1)
                .cols_medium(2)
                .cols_expanded(2)
                .gap(SPACE_SM)
                .child(card)
                .mount();
            solo_card_cap.set(card);
            solo_grid_cap.set(grid);
            let host_st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
            };
            view! {
                column {
                    style: host_st
                    { grid }
                }
            }
        });
        let _: FrameStats = solo_app.step_frame().unwrap();
        let solo_card_b: Rect = node_bounds(&solo_app, solo_card_ref.get());
        let solo_grid_b: Rect = node_bounds(&solo_app, solo_grid_ref.get());
        assert!(
            solo_card_b.get_width() > 200.0
                && solo_card_b.get_height() > 40.0
                && solo_card_b.get_height() <= 180.0,
            "solo EuvCard stretched at {vw}x{vh}: {solo_card_b:?}"
        );
        assert!(
            solo_grid_b.get_height() > 40.0 && solo_grid_b.get_height() <= 180.0,
            "solo EuvResponsiveGrid stretched at {vw}x{vh}: {solo_grid_b:?}"
        );
        clear_provided_theme();
        ReactiveRuntime::reset();
        let scroll_theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let scroll_theme_mount: UiThemeState = scroll_theme.clone();
        let scroll_tokens: ThemeTokens = scroll_theme.current_tokens();
        let tracked_cards: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
        let tracked_cap: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&tracked_cards);
        let mut scroll_app: App = headless_app(vw, vh);
        let _: NodeId = scroll_app.mount(move || {
            provide_theme(scroll_theme_mount);
            let standalone: NodeId = EuvCard::new("Standalone".to_string(), scroll_tokens)
                .subtitle("Compact two-line summary".to_string())
                .mount();
            let mut grid_cards: Vec<NodeId> = Vec::with_capacity(4);
            for idx in 0..4usize {
                let item: NodeId = EuvCard::new(format!("Starter {idx}"), scroll_tokens)
                    .subtitle("Quick action card description".to_string())
                    .mount();
                grid_cards.push(item);
            }
            let grid: NodeId = EuvResponsiveGrid::new(scroll_tokens)
                .cols_compact(1)
                .cols_medium(2)
                .cols_expanded(3)
                .gap(SPACE_SM)
                .children(grid_cards.clone())
                .mount();
            let stat_a: NodeId = EuvStatCard::new(
                "Active".to_string(),
                "42".to_string(),
                "Nominal".to_string(),
                scroll_tokens,
            )
            .mount();
            let stat_b: NodeId = EuvStatCard::new(
                "Latency".to_string(),
                "12 ms".to_string(),
                "Steady".to_string(),
                scroll_tokens,
            )
            .mount();
            let stat_grid: NodeId = EuvStatGrid::new().card(stat_a).card(stat_b).mount();
            let inner_card: NodeId = EuvCard::new("Scroll Child".to_string(), scroll_tokens)
                .subtitle("Inside EuvScrollArea".to_string())
                .mount();
            let area_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(400.0))
            };
            let mut area_desc: EuvScrollArea = EuvScrollArea::new(scroll_tokens).child(inner_card);
            let _: &mut EuvScrollArea = area_desc.set_style(Some(area_st));
            let area_node: NodeId = area_desc.mount();
            if let Ok(mut list) = tracked_cap.try_borrow_mut() {
                list.push(standalone);
                list.extend(grid_cards);
                list.push(stat_a);
                list.push(stat_b);
                list.push(inner_card);
            }
            let scroll_st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                scroll {
                    style: scroll_st
                    { standalone }
                    { grid }
                    { stat_grid }
                    { area_node }
                }
            }
        });
        let _: FrameStats = scroll_app.step_frame().unwrap();
        let ids: Vec<NodeId> = tracked_cards
            .try_borrow()
            .map(|list: Ref<'_, Vec<NodeId>>| list.clone())
            .unwrap_or_default();
        assert_eq!(ids.len(), 8);
        for (idx, card_id) in ids.into_iter().enumerate() {
            let bounds: Rect = node_bounds(&scroll_app, card_id);
            assert!(
                bounds.get_width() > 200.0
                    && bounds.get_height() > 40.0
                    && bounds.get_height() <= 180.0,
                "card[{idx}] stretched at {vw}x{vh}: {bounds:?}"
            );
        }
        clear_provided_theme();
    }
}

fn mount_test_leading_icon(pointer_events: PointerEvents) -> NodeId {
    let icon_st: Style = style! {
        Width::Size(Length::Number(16.0))
        Height::Size(Length::Number(16.0))
        Flex::Shrink(FlexFactor::None)
        Interact::PointerEvents(pointer_events)
    };
    let paint_icon = move |_: Rect, _: &mut DisplayList| {};
    view! {
        canvas {
            style: icon_st
            painter: paint_icon
        }
    }
}

fn assert_leading_slot_metrics(
    tree: &SceneTree,
    wrapper: NodeId,
    icon_id: NodeId,
    expected_pad_x: f32,
    expected_right_pad: Option<f32>,
) {
    let wrap_node: &SceneNode = tree.get_node(wrapper).unwrap();
    let wrap_b: Rect = wrap_node.get_layout_box().get_bounds();
    let wrap_content: Rect = wrap_node.get_layout_box().get_content_bounds();
    let icon_b: Rect = tree
        .get_node(icon_id)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let input_id: NodeId = find_first_kind_input(tree, wrapper).expect("inner input missing");
    let in_node: &SceneNode = tree.get_node(input_id).unwrap();
    let in_b: Rect = in_node.get_layout_box().get_bounds();
    let in_content: Rect = in_node.get_layout_box().get_content_bounds();
    assert!((icon_b.get_width() - 16.0).abs() <= 0.5);
    assert!((icon_b.get_height() - 16.0).abs() <= 0.5);
    assert!(((icon_b.get_x() - wrap_content.get_x()) - expected_pad_x).abs() <= 0.5);
    assert!(in_b.get_x() >= icon_b.right() - 0.5);
    assert!(((in_content.get_x() - icon_b.right()) - SPACE_SM).abs() <= 0.5);
    assert!(in_content.get_width() > 0.0);
    assert!(icon_b.get_y() >= wrap_b.get_y() - 0.5);
    assert!(icon_b.bottom() <= wrap_b.bottom() + 0.5);
    let icon_cy: f32 = icon_b.get_y() + icon_b.get_height() * 0.5;
    let in_cy: f32 = in_b.get_y() + in_b.get_height() * 0.5;
    assert!((icon_cy - in_cy).abs() <= 2.5);
    if let Some(right_pad) = expected_right_pad {
        assert!(((in_b.right() - in_content.right()) - right_pad).abs() <= 0.5);
    }
}

#[test]
fn euv_input_leading_slot_spacing_combinations_and_zero_overlap_across_widths() {
    for &(vw, size, pad_x) in &[
        (220_u32, EuvInputSize::Sm, SPACE_SM),
        (220_u32, EuvInputSize::Md, SPACE_MD),
        (640_u32, EuvInputSize::Md, SPACE_MD),
        (640_u32, EuvInputSize::Lg, SPACE_LG),
    ] {
        ReactiveRuntime::reset();
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let mounted_theme: UiThemeState = theme.clone();
        let tokens: ThemeTokens = theme.current_tokens();
        let val_only: Signal<String> = Signal::new("query".to_string());
        let val_tr: Signal<String> = Signal::new("q".repeat(200));
        let val_pw: Signal<String> = Signal::new("secret-token".to_string());
        let only_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let only_icon_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let tr_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let tr_icon_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let tr_btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let pw_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let pw_icon_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let only_cap: Rc<Cell<NodeId>> = Rc::clone(&only_ref);
        let only_icon_cap: Rc<Cell<NodeId>> = Rc::clone(&only_icon_ref);
        let tr_cap: Rc<Cell<NodeId>> = Rc::clone(&tr_ref);
        let tr_icon_cap: Rc<Cell<NodeId>> = Rc::clone(&tr_icon_ref);
        let tr_btn_cap: Rc<Cell<NodeId>> = Rc::clone(&tr_btn_ref);
        let pw_cap: Rc<Cell<NodeId>> = Rc::clone(&pw_ref);
        let pw_icon_cap: Rc<Cell<NodeId>> = Rc::clone(&pw_icon_ref);
        let mut app: App = headless_app(vw, 260);
        let _: NodeId = app.mount(move || {
            provide_theme(mounted_theme);
            let icon_only: NodeId = mount_test_leading_icon(PointerEvents::None);
            only_icon_cap.set(icon_only);
            let lead_only: NodeId = view! {
                EuvInput {
                    value: val_only
                    placeholder: "Search".to_string()
                    size: size
                    leading: icon_only
                    tokens: tokens
                }
            };
            only_cap.set(lead_only);
            let icon_tr: NodeId = mount_test_leading_icon(PointerEvents::None);
            tr_icon_cap.set(icon_tr);
            let go_btn: NodeId = EuvButton::new("Go".to_string(), tokens).small().mount();
            tr_btn_cap.set(go_btn);
            let lead_tr: NodeId = EuvInput::new(val_tr, "Search commands".to_string(), tokens)
                .size(size)
                .leading(icon_tr)
                .trailing(go_btn)
                .mount();
            tr_cap.set(lead_tr);
            let icon_pw: NodeId = mount_test_leading_icon(PointerEvents::None);
            pw_icon_cap.set(icon_pw);
            let lead_pw: NodeId = EuvInput::new(val_pw, "API token".to_string(), tokens)
                .size(size)
                .password(true)
                .leading(icon_pw)
                .mount();
            pw_cap.set(lead_pw);
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: col_st
                    { lead_only }
                    { lead_tr }
                    { lead_pw }
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        let only_children: Vec<NodeId> = child_nodes(&app, only_ref.get());
        assert_eq!(only_children.len(), 2);
        assert!(!node_focusable(&app, only_children[0]));
        let tr_children: Vec<NodeId> = child_nodes(&app, tr_ref.get());
        assert_eq!(tr_children.len(), 3);
        let pw_children: Vec<NodeId> = child_nodes(&app, pw_ref.get());
        assert_eq!(pw_children.len(), 3);
        app.get_scene().with_read(
            |tree: &SceneTree| {
                assert_leading_slot_metrics(
                    tree,
                    only_ref.get(),
                    only_icon_ref.get(),
                    pad_x,
                    Some(pad_x),
                );
                assert_leading_slot_metrics(
                    tree,
                    tr_ref.get(),
                    tr_icon_ref.get(),
                    pad_x,
                    Some(SPACE_SM),
                );
                assert_trailing_inline_and_disjoint(tree, tr_ref.get(), tr_btn_ref.get(), false);
                assert_leading_slot_metrics(
                    tree,
                    pw_ref.get(),
                    pw_icon_ref.get(),
                    pad_x,
                    Some(SPACE_XS),
                );
                let pw_in_id: NodeId = find_first_kind_input(tree, pw_ref.get()).unwrap();
                let pw_in_content: Rect = tree
                    .get_node(pw_in_id)
                    .unwrap()
                    .get_layout_box()
                    .get_content_bounds();
                let pw_wrap_b: Rect = tree
                    .get_node(pw_ref.get())
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let toggle_b: Rect = tree
                    .get_node(pw_children[2])
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                assert!(pw_in_content.right() <= toggle_b.get_x() - SPACE_XS + 0.5);
                assert!(toggle_b.right() <= pw_wrap_b.right() + 0.5);
            },
            (),
        );
        clear_provided_theme();
    }
}

#[test]
fn euv_input_leading_slot_click_focus_action_passthrough_theme_and_disabled() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Cupertino, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let geo: ThemeGeometry = tokens.get_geometry();
    let val_a: Signal<String> = Signal::new(String::new());
    let val_b: Signal<String> = Signal::new(String::new());
    let prefix_clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let clicks_cap: Rc<Cell<usize>> = Rc::clone(&prefix_clicks);
    let active_root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let icon_none_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let icon_auto_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let prefix_btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let disabled_root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let disabled_icon_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let active_root_cap: Rc<Cell<NodeId>> = Rc::clone(&active_root_ref);
    let icon_none_cap: Rc<Cell<NodeId>> = Rc::clone(&icon_none_ref);
    let icon_auto_cap: Rc<Cell<NodeId>> = Rc::clone(&icon_auto_ref);
    let prefix_btn_cap: Rc<Cell<NodeId>> = Rc::clone(&prefix_btn_ref);
    let disabled_root_cap: Rc<Cell<NodeId>> = Rc::clone(&disabled_root_ref);
    let disabled_icon_cap: Rc<Cell<NodeId>> = Rc::clone(&disabled_icon_ref);
    let mut app: App = headless_app(420, 240);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let icon_none: NodeId = mount_test_leading_icon(PointerEvents::None);
        icon_none_cap.set(icon_none);
        let icon_auto_st: Style = style! {
            Width::Size(Length::Number(16.0))
            Height::Size(Length::Number(16.0))
            Flex::Shrink(FlexFactor::None)
        };
        let icon_auto: NodeId = view! {
            view {
                style: icon_auto_st
            }
        };
        icon_auto_cap.set(icon_auto);
        let prefix_btn: NodeId = EuvButton::new("Cmd".to_string(), tokens)
            .small()
            .on_click(move |_: &Event| {
                clicks_cap.set(clicks_cap.get() + 1);
            })
            .mount();
        prefix_btn_cap.set(prefix_btn);
        let active_input: NodeId = EuvInput::new(val_a, "Search commands".to_string(), tokens)
            .leading(icon_none)
            .leading_actions(vec![icon_auto])
            .leading_action(prefix_btn)
            .mount();
        active_root_cap.set(active_input);
        let dis_icon: NodeId = mount_test_leading_icon(PointerEvents::None);
        disabled_icon_cap.set(dis_icon);
        let dis_input: NodeId = EuvInput::new(val_b, "Disabled search".to_string(), tokens)
            .disabled(true)
            .leading(dis_icon)
            .mount();
        disabled_root_cap.set(dis_input);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { active_input }
                { dis_input }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let expected_rad: f32 = concentric_radius(geo.get_radius_md().max(0.0), CONTROL_INSET);
    let (active_inner, disabled_inner, prefix_rad, prefix_h, root_h): (
        NodeId,
        NodeId,
        f32,
        f32,
        f32,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let a_in: NodeId = find_first_kind_input(tree, active_root_ref.get()).unwrap();
            let d_in: NodeId = find_first_kind_input(tree, disabled_root_ref.get()).unwrap();
            let p_node: &SceneNode = tree.get_node(prefix_btn_ref.get()).unwrap();
            let p_rad: f32 = p_node.style_ref().get_paint().get_radius().get_top_left();
            let p_h: f32 = p_node.get_layout_box().get_bounds().get_height();
            let r_h: f32 = tree
                .get_node(active_root_ref.get())
                .unwrap()
                .get_layout_box()
                .get_bounds()
                .get_height();
            (a_in, d_in, p_rad, p_h, r_h)
        },
        (NodeId::default(), NodeId::default(), -1.0, 0.0, 0.0),
    );
    assert!((prefix_rad - expected_rad).abs() <= 0.5);
    assert!(prefix_h <= root_h - 2.0 * CONTROL_INSET + 0.5);
    click_node(&mut app, icon_none_ref.get());
    assert_eq!(focused_node(&app), Some(active_inner));
    let caret_vis: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.get_caret_visible(), false);
    assert!(caret_vis);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(None);
        },
        (),
    );
    click_node(&mut app, icon_auto_ref.get());
    assert_eq!(focused_node(&app), Some(active_inner));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(None);
        },
        (),
    );
    click_node(&mut app, prefix_btn_ref.get());
    assert_eq!(prefix_clicks.get(), 1);
    assert_ne!(focused_node(&app), Some(active_inner));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(None);
        },
        (),
    );
    click_node(&mut app, disabled_icon_ref.get());
    assert_ne!(focused_node(&app), Some(disabled_inner));
    let _: bool = theme.get_scheme().set(DesignScheme::Fluent);
    let _: bool = theme.get_mode().set(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    let after_rad: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(prefix_btn_ref.get())
                .map(|node: &SceneNode| node.style_ref().get_paint().get_radius().get_top_left())
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!((after_rad - expected_rad).abs() <= 0.5);
    clear_provided_theme();
}

fn find_active_fullscreen_portal(app: &App) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() || !matches!(node.get_kind(), NodeKind::Portal) {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let layout: LayoutStyle = node.style_ref().get_layout();
                if layout.get_display() != Display::None
                    && layout.get_z_index() == Z_INDEX_FULLSCREEN
                {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn find_scroll_views_in_subtree(tree: &SceneTree, root: NodeId) -> Vec<NodeId> {
    let mut out: Vec<NodeId> = Vec::new();
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if matches!(node.get_kind(), NodeKind::ScrollView) {
            out.push(nid);
        }
        for child in tree.children_vec(nid).into_iter().rev() {
            stack.push(child);
        }
    }
    out
}

fn scroll_metrics(app: &App, node_id: NodeId) -> (f32, f32, f32, f32) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let lb: LayoutBox = tree
                .get_node(node_id)
                .expect("scroll node missing")
                .get_layout_box();
            let off: Point = lb.get_scroll_offset();
            let max_x: f32 =
                (lb.get_content_size().get_width() - lb.get_content_bounds().get_width()).max(0.0);
            let max_y: f32 = (lb.get_content_size().get_height()
                - lb.get_content_bounds().get_height())
            .max(0.0);
            (off.get_x(), off.get_y(), max_x, max_y)
        },
        (0.0, 0.0, 0.0, 0.0),
    )
}

fn drive_scroll_to_axis_end(
    app: &mut App,
    viewport_scroll_node: NodeId,
    scroll_node: NodeId,
    delta: Point,
    horizontal: bool,
) -> (f32, f32) {
    let vp_w: f32 = app.get_window_state().get_logical_width().max(2.0);
    let vp_h: f32 = app.get_window_state().get_logical_height().max(2.0);
    let bounds: Rect = node_bounds(app, viewport_scroll_node);
    let hover_x: f32 = (bounds.get_x() + bounds.get_width() * 0.65).clamp(1.0, vp_w - 1.0);
    let hover_y: f32 = (bounds.get_y() + bounds.get_height() * 0.5).clamp(1.0, vp_h - 1.0);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(hover_x, hover_y),
    ));
    for _ in 0..160_usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, delta));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let (sx, sy, max_x, max_y): (f32, f32, f32, f32) = scroll_metrics(app, scroll_node);
        if horizontal {
            if sx >= max_x - 1.5 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                return (sx, max_x);
            }
        } else if sy >= max_y - 1.5 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            return (sy, max_y);
        }
    }
    let (sx, sy, max_x, max_y): (f32, f32, f32, f32) = scroll_metrics(app, scroll_node);
    if horizontal { (sx, max_x) } else { (sy, max_y) }
}

#[test]
fn euv_code_block_tokenizer_utf8_long_line_fast_path_and_fixed_fill_height() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let mut lines: Vec<String> = vec![
        "let ok: &str = \"hello\\nworld\";".to_string(),
        "let bad_utf8 = \"unterminated\\中".to_string(),
        "let bad_esc = \"trailing\\\"".to_string(),
        format!("let minified: &str = \"{}\";", "a".repeat(2_400)),
    ];
    for idx in 0..24_usize {
        lines.push(format!("let line_{idx:02}: usize = {idx};"));
    }
    let source: String = lines.join("\n");
    let container_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let block_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let container_cap: Rc<Cell<NodeId>> = Rc::clone(&container_ref);
    let block_cap: Rc<Cell<NodeId>> = Rc::clone(&block_ref);
    let mut app: App = headless_app(480, 320);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let code_node: NodeId = EuvCodeBlock::new(source, tokens)
            .language(EuvCodeLanguage::Rust)
            .size_mode(EuvCodeBlockSizeMode::Fixed)
            .fill_height(true)
            .mount();
        block_cap.set(code_node);
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(240.0))
            Flex::Direction(FlexDirection::Column)
        };
        let host: NodeId = view! {
            column {
                style: host_st
                { code_node }
            }
        };
        container_cap.set(host);
        host
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (
        scroll_basis,
        scroll_h_len,
        scroll_bottom,
        host_bottom,
        h_pad_bottom,
        gutter_pad_bottom,
        long_line_spans,
        v_scroll_id,
    ): (Length, Length, f32, f32, f32, f32, usize, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrolls: Vec<NodeId> = find_scroll_views_in_subtree(tree, block_ref.get());
            assert!(scrolls.len() >= 2);
            let v_scroll: NodeId = scrolls[0];
            let h_scroll: NodeId = scrolls[1];
            let v_lay: LayoutStyle = tree.get_node(v_scroll).unwrap().style_ref().get_layout();
            let v_bounds: Rect = tree.node_screen_bounds(v_scroll).unwrap();
            let h_bounds: Rect = tree.node_screen_bounds(container_ref.get()).unwrap();
            let h_pad_b: f32 = tree
                .get_node(h_scroll)
                .unwrap()
                .style_ref()
                .get_layout()
                .get_padding()
                .get_bottom();
            let body_row: NodeId = tree.children_vec(v_scroll)[0];
            let body_children: Vec<NodeId> = tree.children_vec(body_row);
            let g_pad_b: f32 = tree
                .get_node(body_children[0])
                .unwrap()
                .style_ref()
                .get_layout()
                .get_padding()
                .get_bottom();
            let code_col: NodeId = tree.children_vec(h_scroll)[0];
            let code_rows: Vec<NodeId> = tree.children_vec(code_col);
            let long_spans: usize = tree.children_vec(code_rows[3]).len();
            (
                v_lay.get_flex_basis(),
                v_lay.get_height(),
                v_bounds.bottom(),
                h_bounds.bottom(),
                h_pad_b,
                g_pad_b,
                long_spans,
                v_scroll,
            )
        },
        (
            Length::Auto,
            Length::Auto,
            0.0,
            0.0,
            -1.0,
            -2.0,
            999,
            NodeId::default(),
        ),
    );
    assert_eq!(scroll_basis, Length::Number(0.0));
    assert_eq!(scroll_h_len, Length::Auto);
    assert!(scroll_bottom <= host_bottom + 0.5);
    assert!((h_pad_bottom - gutter_pad_bottom).abs() <= 0.01);
    assert_eq!(long_line_spans, 1);
    let (_, _, _, max_y): (f32, f32, f32, f32) = scroll_metrics(&app, v_scroll_id);
    assert!(max_y > 100.0);
    reset_fullscreen_state();
    clear_provided_theme();
}

#[test]
fn euv_code_block_fullscreen_300_lines_scrolls_to_bottom_horizontally_and_updates_safe_area() {
    ReactiveRuntime::reset();
    EuvOverlayStack::dismiss_all();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Dark);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let wide_seg: String = "segment_payload_0123456789_".repeat(6);
    let mut lines: Vec<String> = Vec::with_capacity(300);
    for idx in 0..300_usize {
        lines.push(format!("let row_{idx:03}: &str = \"{wide_seg}{idx:03}\";"));
    }
    let source: String = lines.join("\n");
    let mut app: App = headless_app(640, 420);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let code_node: NodeId = EuvCodeBlock::new(source, tokens)
            .language(EuvCodeLanguage::Rust)
            .mount();
        let page_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            scroll {
                style: page_st
                { code_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let fs_btn: NodeId = find_a11y_node(&app, A11yRole::Button, "Fullscreen").unwrap();
    click_node(&mut app, fs_btn);
    let _: FrameStats = app.step_frame().unwrap();
    let portal: NodeId = find_active_fullscreen_portal(&app).unwrap();
    let scrolls: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| find_scroll_views_in_subtree(tree, portal),
        Vec::new(),
    );
    assert!(scrolls.len() >= 2);
    let body_scroll: NodeId = scrolls[0];
    let code_h_scroll: NodeId = scrolls[1];
    let (_, _, _, init_max_y): (f32, f32, f32, f32) = scroll_metrics(&app, body_scroll);
    let (_, _, init_max_x, _): (f32, f32, f32, f32) = scroll_metrics(&app, code_h_scroll);
    assert!(init_max_y > 1_000.0);
    assert!(init_max_x > 100.0);
    let (end_y, max_y): (f32, f32) = drive_scroll_to_axis_end(
        &mut app,
        body_scroll,
        body_scroll,
        Point::new(0.0, 600.0),
        false,
    );
    assert!(end_y >= max_y - 1.5);
    let (end_x, max_x): (f32, f32) = drive_scroll_to_axis_end(
        &mut app,
        body_scroll,
        code_h_scroll,
        Point::new(300.0, 0.0),
        true,
    );
    assert!(end_x >= max_x - 1.5);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 720, 480, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(24.0, 12.0, 20.0, 12.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Resized(wid, 720, 480, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let (portal_w, portal_h, body_pad_bottom, code_col_pad_bottom): (Length, Length, f32, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let p_lay: LayoutStyle = tree.get_node(portal).unwrap().style_ref().get_layout();
                let b_pad: Edges = tree
                    .get_node(body_scroll)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_padding();
                let inner_pad_b: f32 = tree
                    .children_iter(code_h_scroll)
                    .next()
                    .and_then(|cid: NodeId| tree.get_node(cid))
                    .map(|n: &SceneNode| n.style_ref().get_layout().get_padding().get_bottom())
                    .unwrap_or(0.0);
                (
                    p_lay.get_width(),
                    p_lay.get_height(),
                    b_pad.get_bottom(),
                    inner_pad_b,
                )
            },
            (Length::Auto, Length::Auto, 0.0, 0.0),
        );
    assert_eq!(portal_w, Length::Number(720.0));
    assert_eq!(portal_h, Length::Number(480.0));
    assert!(body_pad_bottom.abs() < 0.01);
    assert!(code_col_pad_bottom >= SPACE_MD + 20.0 - 0.5);
    EuvOverlayStack::dismiss_all();
    reset_fullscreen_state();
    clear_provided_theme();
}

#[test]
fn euv_table_markdown_table_and_mermaid_fullscreen_scroll_and_resize() {
    let headers: Vec<String> = (0..6_usize)
        .map(|ci: usize| format!("Column_{ci}_Header_Wide"))
        .collect();
    let rows: Vec<Vec<String>> = (0..300_usize)
        .map(|ri: usize| {
            (0..6_usize)
                .map(|ci: usize| format!("cell_value_{ri:03}_{ci}_extended_width_token"))
                .collect()
        })
        .collect();
    for use_markdown in [false, true] {
        ReactiveRuntime::reset();
        EuvOverlayStack::dismiss_all();
        reset_fullscreen_state();
        clear_provided_theme();
        let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
        let mounted_theme: UiThemeState = theme.clone();
        let tokens: ThemeTokens = theme.current_tokens();
        let hdr_c: Vec<String> = headers.clone();
        let rows_c: Vec<Vec<String>> = rows.clone();
        let mut app: App = headless_app(640, 420);
        let _: NodeId = app.mount(move || {
            provide_theme(mounted_theme);
            let table_node: NodeId = if use_markdown {
                EuvMarkdownTable::new(hdr_c, vec![EuvMarkdownAlign::Left; 6], rows_c, tokens)
                    .mount()
            } else {
                EuvTable::new(hdr_c, rows_c, tokens).mount()
            };
            let page_st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_SM))
            };
            view! {
                scroll {
                    style: page_st
                    { table_node }
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        let fs_btn: NodeId = find_a11y_node(&app, A11yRole::Button, "Fullscreen").unwrap();
        click_node(&mut app, fs_btn);
        let _: FrameStats = app.step_frame().unwrap();
        let portal: NodeId = find_active_fullscreen_portal(&app).unwrap();
        let scrolls: Vec<NodeId> = app.get_scene().with_read(
            |tree: &SceneTree| find_scroll_views_in_subtree(tree, portal),
            Vec::new(),
        );
        assert!(!scrolls.is_empty());
        let body_scroll: NodeId = scrolls[0];
        let scroll_basis: Length = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(body_scroll)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_flex_basis()
            },
            Length::Auto,
        );
        assert_eq!(scroll_basis, Length::Number(0.0));
        let (_, _, init_max_x, init_max_y): (f32, f32, f32, f32) =
            scroll_metrics(&app, body_scroll);
        assert!(init_max_y > 1_000.0);
        assert!(init_max_x > 100.0);
        let (end_y, max_y): (f32, f32) = drive_scroll_to_axis_end(
            &mut app,
            body_scroll,
            body_scroll,
            Point::new(0.0, 600.0),
            false,
        );
        assert!(end_y >= max_y - 1.5);
        let (end_x, max_x): (f32, f32) = drive_scroll_to_axis_end(
            &mut app,
            body_scroll,
            body_scroll,
            Point::new(300.0, 0.0),
            true,
        );
        assert!(end_x >= max_x - 1.5);
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(
            wid,
            SafeAreaInsets::new(24.0, 12.0, 20.0, 12.0),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let body_pad_b: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(body_scroll)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_padding()
                    .get_bottom()
            },
            0.0,
        );
        assert!(body_pad_b >= SPACE_MD + 20.0 - 0.5);
        EuvOverlayStack::dismiss_all();
        reset_fullscreen_state();
        clear_provided_theme();
    }
    ReactiveRuntime::reset();
    EuvOverlayStack::dismiss_all();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounted_theme: UiThemeState = theme.clone();
    let tokens: ThemeTokens = theme.current_tokens();
    let mut app: App = headless_app(640, 420);
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let mermaid_node: NodeId =
            EuvMermaid::new("graph TD\n  A[Start] --> B[End]\n".to_string(), tokens).mount();
        let page_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            scroll {
                style: page_st
                { mermaid_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let fs_btn: NodeId = find_a11y_node(&app, A11yRole::Button, "Fullscreen").unwrap();
    click_node(&mut app, fs_btn);
    let _: FrameStats = app.step_frame().unwrap();
    let portal: NodeId = find_active_fullscreen_portal(&app).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 740, 460, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Resized(wid, 740, 460, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let (portal_w, portal_h): (Length, Length) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let p_lay: LayoutStyle = tree.get_node(portal).unwrap().style_ref().get_layout();
            (p_lay.get_width(), p_lay.get_height())
        },
        (Length::Auto, Length::Auto),
    );
    assert_eq!(portal_w, Length::Number(740.0));
    assert_eq!(portal_h, Length::Number(460.0));
    EuvOverlayStack::dismiss_all();
    reset_fullscreen_state();
    clear_provided_theme();
}
