use super::*;

fn headless_app(width: u32, height: u32) -> App {
    let mut window: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = window
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_window(window);
    App::headless(config).unwrap()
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
        reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
    reset_reactive_runtime();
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
            reset_reactive_runtime();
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
