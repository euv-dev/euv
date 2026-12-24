use super::*;

#[test]
fn password_input_initial_a11y_snapshot_contains_zero_plaintext_bytes() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let secret: String = "S3cr3t-Password".to_string();
    let value: Signal<String> = Signal::new(secret.clone());
    let input_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_capture: Rc<Cell<NodeId>> = Rc::clone(&input_ref);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(640, 480).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).unwrap();
    let _: NodeId = app.mount(move || {
        let input: NodeId = EuvInput::new(value, "Password".to_string(), tokens)
            .password(true)
            .mount();
        input_capture.set(input);
        input
    });
    let _: FrameStats = app.step_frame().unwrap();
    let input_id: NodeId = input_ref.get();
    let snapshot: String = format!("{:?}", app.a11y_tree());
    let a11y_value: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(input_id)
                .and_then(|node: &SceneNode| node.a11y_props_ref())
                .map(|props: &A11yProps| props.get_value().to_string())
                .unwrap_or_default()
        },
        String::new(),
    );
    assert!(
        !snapshot
            .as_bytes()
            .windows(secret.len())
            .any(|window: &[u8]| window == secret.as_bytes())
    );
    assert!(
        !a11y_value
            .as_bytes()
            .windows(secret.len())
            .any(|window: &[u8]| window == secret.as_bytes())
    );
}

#[test]
fn focused_input_has_visible_semantic_ring_with_three_to_one_contrast_in_light_and_dark() {
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            ReactiveRuntime::reset();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let geometry: ThemeGeometry = tokens.get_geometry();
            let value: Signal<String> = Signal::new(String::new());
            let input_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let input_capture: Rc<Cell<NodeId>> = Rc::clone(&input_ref);
            let mut config: AppConfig = AppConfig::default();
            config.set_window(WindowConfig::default().set_size(640, 480).clone());
            let _: &mut AppConfig = config.set_mode(AppMode::Headless);
            let mut app: App = App::new(config).unwrap();
            let _: NodeId = app.mount(move || {
                let input: NodeId = EuvInput::new(value, "Email".to_string(), tokens).mount();
                input_capture.set(input);
                input
            });
            let _: FrameStats = app.step_frame().unwrap();
            let input_id: NodeId = input_ref.get();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
                },
                (),
            );
            let _: FrameStats = app.step_frame().unwrap();
            let (ring, focused): (Option<Border>, bool) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let node: &SceneNode = tree.get_node(input_id).unwrap();
                    (
                        node.style_ref().get_paint().focus_ring_border(),
                        node.get_interaction().get_focused(),
                    )
                },
                (None, false),
            );
            assert!(focused, "{mode:?} input must receive focus");
            let ring: Border = ring.expect("focused input must have a visible focus ring");
            assert!(
                ring.get_width() > 0.0,
                "{mode:?} ring width must be positive"
            );
            assert_eq!(ring.get_color(), palette.get_ring(), "{mode:?} ring token");
            assert_eq!(
                ring.get_width(),
                geometry.get_ring_width(),
                "{mode:?} ring width token"
            );
            let surface: SurfaceColors = palette.surface(SurfaceRole::Card);
            let inner_contrast: f32 = contrast_ratio(ring.get_color(), surface.get_bg());
            let outer_contrast: f32 = contrast_ratio(ring.get_color(), palette.get_background());
            assert!(
                inner_contrast >= 3.0,
                "{mode:?} inner ring contrast {inner_contrast:.2}"
            );
            assert!(
                outer_contrast >= 3.0,
                "{mode:?} outer ring contrast {outer_contrast:.2}"
            );
        }
    }
}

#[test]
fn focused_textarea_has_visible_semantic_ring_with_three_to_one_contrast_in_light_and_dark() {
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            ReactiveRuntime::reset();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let geometry: ThemeGeometry = tokens.get_geometry();
            let value: Signal<String> = Signal::new(String::new());
            let area_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let area_capture: Rc<Cell<NodeId>> = Rc::clone(&area_ref);
            let mut config: AppConfig = AppConfig::default();
            config.set_window(WindowConfig::default().set_size(640, 480).clone());
            let _: &mut AppConfig = config.set_mode(AppMode::Headless);
            let mut app: App = App::new(config).unwrap();
            let _: NodeId = app.mount(move || {
                let area: NodeId = EuvTextarea::new(value, "Notes".to_string(), tokens).mount();
                area_capture.set(area);
                area
            });
            let _: FrameStats = app.step_frame().unwrap();
            let area_id: NodeId = area_ref.get();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(area_id));
                },
                (),
            );
            let _: FrameStats = app.step_frame().unwrap();
            let (ring, focused): (Option<Border>, bool) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let node: &SceneNode = tree.get_node(area_id).unwrap();
                    (
                        node.style_ref().get_paint().focus_ring_border(),
                        node.get_interaction().get_focused(),
                    )
                },
                (None, false),
            );
            assert!(focused, "{mode:?} textarea must receive focus");
            let ring: Border = ring.expect("focused textarea must have a visible focus ring");
            assert!(
                ring.get_width() > 0.0,
                "{mode:?} ring width must be positive"
            );
            assert_eq!(ring.get_color(), palette.get_ring(), "{mode:?} ring token");
            assert_eq!(
                ring.get_width(),
                geometry.get_ring_width(),
                "{mode:?} ring width token"
            );
            let surface: SurfaceColors = palette.surface(SurfaceRole::Card);
            let inner_contrast: f32 = contrast_ratio(ring.get_color(), surface.get_bg());
            let outer_contrast: f32 = contrast_ratio(ring.get_color(), palette.get_background());
            assert!(
                inner_contrast >= 3.0,
                "{mode:?} inner ring contrast {inner_contrast:.2}"
            );
            assert!(
                outer_contrast >= 3.0,
                "{mode:?} outer ring contrast {outer_contrast:.2}"
            );
        }
    }
}

#[test]
fn password_input_reactive_value_and_theme_updates_keep_a11y_plaintext_free() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = use_theme(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme.get_tokens().get();
    let initial_secret: String = "Initial-Password".to_string();
    let next_secret: String = "Replacement-Password".to_string();
    let value: Signal<String> = Signal::new(initial_secret.clone());
    let input_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_capture: Rc<Cell<NodeId>> = Rc::clone(&input_ref);
    let mounted_theme: UiThemeState = theme.clone();
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(640, 480).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).unwrap();
    let _: NodeId = app.mount(move || {
        provide_theme(mounted_theme);
        let input: NodeId = EuvInput::new(value, "Password".to_string(), tokens)
            .password(true)
            .mount();
        input_capture.set(input);
        input
    });
    let _: FrameStats = app.step_frame().unwrap();
    let input_id: NodeId = input_ref.get();
    let initial_snapshot: String = format!("{:?}", app.a11y_tree());
    assert!(
        !initial_snapshot
            .as_bytes()
            .windows(initial_secret.len())
            .any(|window: &[u8]| window == initial_secret.as_bytes())
    );
    let _: bool = value.set(next_secret.clone());
    let _: FrameStats = app.step_frame().unwrap();
    let value_snapshot: String = format!("{:?}", app.a11y_tree());
    assert!(
        !value_snapshot
            .as_bytes()
            .windows(next_secret.len())
            .any(|window: &[u8]| window == next_secret.as_bytes())
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().unwrap();
    let theme_snapshot: String = format!("{:?}", app.a11y_tree());
    let a11y_value: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(input_id)
                .and_then(|node: &SceneNode| node.a11y_props_ref())
                .map(|props: &A11yProps| props.get_value().to_string())
                .unwrap_or_default()
        },
        String::new(),
    );
    for secret in [&initial_secret, &next_secret] {
        assert!(
            !theme_snapshot
                .as_bytes()
                .windows(secret.len())
                .any(|window: &[u8]| window == secret.as_bytes())
        );
        assert!(
            !a11y_value
                .as_bytes()
                .windows(secret.len())
                .any(|window: &[u8]| window == secret.as_bytes())
        );
    }
    assert!(
        a11y_value.is_empty(),
        "password accessibility value must stay masked"
    );
}

#[test]
fn non_password_controls_keep_a11y_values_visible() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let input_value: Signal<String> = Signal::new("visible input".to_string());
    let area_value: Signal<String> = Signal::new("visible notes".to_string());
    let input_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let area_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_capture: Rc<Cell<NodeId>> = Rc::clone(&input_ref);
    let area_capture: Rc<Cell<NodeId>> = Rc::clone(&area_ref);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(640, 480).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).unwrap();
    let _: NodeId = app.mount(move || {
        let input: NodeId = EuvInput::new(input_value, "Email".to_string(), tokens).mount();
        let area: NodeId = EuvTextarea::new(area_value, "Notes".to_string(), tokens).mount();
        input_capture.set(input);
        area_capture.set(area);
        input
    });
    let _: FrameStats = app.step_frame().unwrap();
    let input_id: NodeId = input_ref.get();
    let area_id: NodeId = area_ref.get();
    let (input_a11y, area_a11y): (String, String) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let input_value: String = tree
                .get_node(input_id)
                .and_then(|node: &SceneNode| node.a11y_props_ref())
                .map(|props: &A11yProps| props.get_value().to_string())
                .unwrap_or_default();
            let area_value: String = tree
                .get_node(area_id)
                .and_then(|node: &SceneNode| node.a11y_props_ref())
                .map(|props: &A11yProps| props.get_value().to_string())
                .unwrap_or_default();
            (input_value, area_value)
        },
        (String::new(), String::new()),
    );
    assert_eq!(input_a11y, "visible input");
    assert_eq!(area_a11y, "visible notes");
    let _: bool = input_value.set("updated input".to_string());
    let _: bool = area_value.set("updated notes".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let (input_a11y, area_a11y): (String, String) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let input_value: String = tree
                .get_node(input_id)
                .and_then(|node: &SceneNode| node.a11y_props_ref())
                .map(|props: &A11yProps| props.get_value().to_string())
                .unwrap_or_default();
            let area_value: String = tree
                .get_node(area_id)
                .and_then(|node: &SceneNode| node.a11y_props_ref())
                .map(|props: &A11yProps| props.get_value().to_string())
                .unwrap_or_default();
            (input_value, area_value)
        },
        (String::new(), String::new()),
    );
    assert_eq!(input_a11y, "updated input");
    assert_eq!(area_a11y, "updated notes");
}

#[test]
fn focused_control_rings_track_theme_updates_across_all_schemes() {
    for scheme in DesignScheme::all() {
        ReactiveRuntime::reset();
        let theme: UiThemeState = use_theme(scheme, ThemeMode::Light);
        let tokens: ThemeTokens = theme.get_tokens().get();
        let input_value: Signal<String> = Signal::new(String::new());
        let area_value: Signal<String> = Signal::new(String::new());
        let input_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let area_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let input_capture: Rc<Cell<NodeId>> = Rc::clone(&input_ref);
        let area_capture: Rc<Cell<NodeId>> = Rc::clone(&area_ref);
        let mounted_theme: UiThemeState = theme.clone();
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(640, 480).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).unwrap();
        let _: NodeId = app.mount(move || {
            provide_theme(mounted_theme);
            let input: NodeId = EuvInput::new(input_value, "Email".to_string(), tokens).mount();
            let area: NodeId = EuvTextarea::new(area_value, "Notes".to_string(), tokens).mount();
            input_capture.set(input);
            area_capture.set(area);
            input
        });
        let _: FrameStats = app.step_frame().unwrap();
        let input_id: NodeId = input_ref.get();
        let area_id: NodeId = area_ref.get();
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_id));
            },
            (),
        );
        theme.toggle_mode();
        let _: FrameStats = app.step_frame().unwrap();
        let dark_tokens: ThemeTokens = ThemeTokens::resolve(scheme, ThemeMode::Dark);
        let dark_palette: ThemePalette = dark_tokens.get_palette();
        let dark_geometry: ThemeGeometry = dark_tokens.get_geometry();
        let (input_ring, area_ring, input_focused): (Option<Border>, Option<Border>, bool) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let input: &SceneNode = tree.get_node(input_id).unwrap();
                    let area: &SceneNode = tree.get_node(area_id).unwrap();
                    (
                        input.style_ref().get_paint().focus_ring_border(),
                        area.style_ref().get_paint().focus_ring_border(),
                        input.get_interaction().get_focused(),
                    )
                },
                (None, None, false),
            );
        assert!(
            input_focused,
            "{scheme:?} focused input must stay focused after theme update"
        );
        for ring in [input_ring, area_ring] {
            let ring: Border = ring.expect("theme update must preserve semantic focus rings");
            assert_eq!(
                ring.get_color(),
                dark_palette.get_ring(),
                "{scheme:?} dark ring token"
            );
            assert_eq!(
                ring.get_width(),
                dark_geometry.get_ring_width(),
                "{scheme:?} dark ring width"
            );
            let surface: SurfaceColors = dark_palette.surface(SurfaceRole::Card);
            assert!(contrast_ratio(ring.get_color(), surface.get_bg()) >= 3.0);
            assert!(contrast_ratio(ring.get_color(), dark_palette.get_background()) >= 3.0);
        }
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(area_id));
            },
            (),
        );
        theme.toggle_mode();
        let _: FrameStats = app.step_frame().unwrap();
        let light_tokens: ThemeTokens = ThemeTokens::resolve(scheme, ThemeMode::Light);
        let light_palette: ThemePalette = light_tokens.get_palette();
        let light_geometry: ThemeGeometry = light_tokens.get_geometry();
        let (input_ring, area_ring, area_focused): (Option<Border>, Option<Border>, bool) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let input: &SceneNode = tree.get_node(input_id).unwrap();
                    let area: &SceneNode = tree.get_node(area_id).unwrap();
                    (
                        input.style_ref().get_paint().focus_ring_border(),
                        area.style_ref().get_paint().focus_ring_border(),
                        area.get_interaction().get_focused(),
                    )
                },
                (None, None, false),
            );
        assert!(
            area_focused,
            "{scheme:?} focused textarea must stay focused after theme update"
        );
        for ring in [input_ring, area_ring] {
            let ring: Border = ring.expect("theme update must preserve semantic focus rings");
            assert_eq!(
                ring.get_color(),
                light_palette.get_ring(),
                "{scheme:?} light ring token"
            );
            assert_eq!(
                ring.get_width(),
                light_geometry.get_ring_width(),
                "{scheme:?} light ring width"
            );
            let surface: SurfaceColors = light_palette.surface(SurfaceRole::Card);
            assert!(contrast_ratio(ring.get_color(), surface.get_bg()) >= 3.0);
            assert!(contrast_ratio(ring.get_color(), light_palette.get_background()) >= 3.0);
        }
    }
}

#[test]
fn password_input_clears_placeholder_initial_value_and_toggles_plaintext_without_overlap() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let placeholder_text: String = "Secret token...".to_string();
    let value: Signal<String> = Signal::new(placeholder_text.clone());
    let root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_capture: Rc<Cell<NodeId>> = Rc::clone(&root_ref);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(480, 320).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).unwrap();
    let _: NodeId = app.mount(move || {
        let pwd: NodeId = EuvInput::new(value, placeholder_text, tokens)
            .password(true)
            .mount();
        root_capture.set(pwd);
        pwd
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(value.get_untracked().is_empty());
    let _: bool = value.set("my_secret_123".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let root_id: NodeId = root_ref.get();
    let (input_id, btn_id, input_bounds, btn_bounds, initial_masked): (
        NodeId,
        NodeId,
        Rect,
        Rect,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(root_id);
            let in_id: NodeId = children[0];
            let toggle_id: NodeId = children[1];
            let in_node: &SceneNode = tree.get_node(in_id).unwrap();
            let toggle_node: &SceneNode = tree.get_node(toggle_id).unwrap();
            let masked: bool = match in_node.get_kind() {
                NodeKind::Input(st) => st.get_password(),
                _ => false,
            };
            (
                in_id,
                toggle_id,
                in_node.get_layout_box().get_bounds(),
                toggle_node.get_layout_box().get_bounds(),
                masked,
            )
        },
        (
            NodeId::default(),
            NodeId::default(),
            Rect::default(),
            Rect::default(),
            false,
        ),
    );
    assert!(initial_masked);
    assert!(input_bounds.get_width() > 0.0);
    assert!(btn_bounds.get_width() > 0.0);
    assert!(input_bounds.right() <= btn_bounds.get_x() + 0.5);
    let click_x: f32 = btn_bounds.get_x() + btn_bounds.get_width() * 0.5;
    let click_y: f32 = btn_bounds.get_y() + btn_bounds.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let click_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(click_x, click_y),
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, click_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, click_ev));
    let _: FrameStats = app.step_frame().unwrap();
    let (masked_after_show, btn_label_show): (bool, String) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let masked: bool = match tree.get_node(input_id).unwrap().get_kind() {
                NodeKind::Input(st) => st.get_password(),
                _ => true,
            };
            let lbl: String = tree
                .get_node(btn_id)
                .and_then(|n: &SceneNode| n.a11y_props_ref())
                .map(|p: &A11yProps| p.get_label().to_string())
                .unwrap_or_default();
            (masked, lbl)
        },
        (true, String::new()),
    );
    assert!(!masked_after_show);
    assert_eq!(btn_label_show, "Hide password");
    app.dispatch_window_event(WindowEvent::PointerDown(wid, click_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, click_ev));
    let _: FrameStats = app.step_frame().unwrap();
    let masked_after_hide: bool = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(input_id).unwrap().get_kind() {
            NodeKind::Input(st) => st.get_password(),
            _ => false,
        },
        false,
    );
    assert!(masked_after_hide);
}

#[test]
fn input_trailing_slot_renders_inline_without_text_overlap_or_wrap() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let value: Signal<String> = Signal::new("https://devhub.vip".to_string());
    let clicked: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let clicked_cb: Rc<Cell<bool>> = Rc::clone(&clicked);
    let root_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_capture: Rc<Cell<NodeId>> = Rc::clone(&root_ref);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(420, 240).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).unwrap();
    let _: NodeId = app.mount(move || {
        let on_go = move |_: &Event| {
            clicked_cb.set(true);
        };
        let go_btn: NodeId = EuvButton::new("Go".to_string(), tokens)
            .size(EuvButtonSize::Small)
            .on_click(on_go)
            .mount();
        let field: NodeId = EuvInput::new(value, "Endpoint URL".to_string(), tokens)
            .trailing(go_btn)
            .mount();
        root_capture.set(field);
        field
    });
    let _: FrameStats = app.step_frame().unwrap();
    let root_id: NodeId = root_ref.get();
    let (root_bounds, input_bounds, slot_bounds): (Rect, Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(root_id);
            assert_eq!(children.len(), 2);
            let root_b: Rect = tree
                .get_node(root_id)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let in_b: Rect = tree
                .get_node(children[0])
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let slot_b: Rect = tree
                .get_node(children[1])
                .unwrap()
                .get_layout_box()
                .get_bounds();
            (root_b, in_b, slot_b)
        },
        (Rect::default(), Rect::default(), Rect::default()),
    );
    assert!(input_bounds.get_width() > 0.0);
    assert!(slot_bounds.get_width() > 0.0);
    assert!(input_bounds.right() <= slot_bounds.get_x() + 0.5);
    assert!(slot_bounds.right() <= root_bounds.right() + 0.5);
    assert!((input_bounds.get_y() - slot_bounds.get_y()).abs() <= 2.0);
    let cx: f32 = slot_bounds.get_x() + slot_bounds.get_width() * 0.5;
    let cy: f32 = slot_bounds.get_y() + slot_bounds.get_height() * 0.5;
    let wid: WindowId = app.get_window_state().get_id();
    let click_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(cx, cy),
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, click_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, click_ev));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(clicked.get());
}

#[test]
fn euv_textarea_vertical_scroll_advances_offset_and_repaints() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut lines: Vec<String> = Vec::with_capacity(30);
    for idx in 1..=30 {
        lines.push(format!(
            "Line {idx:02}: scrollable multiline textarea content"
        ));
    }
    let text_sig: Signal<String> = Signal::new(lines.join("\n"));
    let area_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let area_capture: Rc<Cell<NodeId>> = Rc::clone(&area_ref);
    let mut config: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = config
        .get_mut_window()
        .set_size(480, 320)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("textarea app");
    let _: NodeId = app.mount(move || {
        let area: NodeId = EuvTextarea::new(text_sig, "Notes".to_string(), tokens).mount();
        area_capture.set(area);
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: root_st
                { area }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init textarea frame");
    let area_id: NodeId = area_ref.get();
    let bounds: Rect = app
        .get_scene()
        .node_screen_bounds(area_id)
        .expect("textarea bounds");
    let mut dl_before: DisplayList = DisplayList::default();
    let vp: Size = app.get_window_state().logical_size();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl_before);
        },
        (),
    );
    let first_y_before: f32 = dl_before
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text.contains("Line 01") => {
                Some(rect.get_y())
            }
            _ => None,
        })
        .expect("Line 01 painted before scroll");
    let wid: WindowId = app.get_window_state().get_id();
    let center: Point = Point::new(
        bounds.get_x() + bounds.get_width() * 0.5,
        bounds.get_y() + bounds.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 120.0)));
    let _: FrameStats = app.step_frame().expect("scrolled textarea frame");
    let scroll_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(area_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        scroll_y > 40.0,
        "EuvTextarea vertical wheel scroll must advance scroll_y, got {scroll_y}"
    );
    let mut dl_after: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl_after);
        },
        (),
    );
    let first_y_after: f32 = dl_after
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text.contains("Line 01") => {
                Some(rect.get_y())
            }
            _ => None,
        })
        .expect("Line 01 painted after scroll");
    assert!(
        first_y_after < first_y_before - 30.0,
        "scrolled textarea paint y must shift upward (before={first_y_before}, after={first_y_after}, scroll_y={scroll_y})"
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("scrolled textarea click frame");
}
