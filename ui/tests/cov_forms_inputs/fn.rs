use super::*;

fn cov_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).expect("headless app init")
}

fn cov_visible_nodes(tree: &SceneTree) -> Vec<NodeId> {
    let mut out: Vec<NodeId> = Vec::new();
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            continue;
        }
        out.push(nid);
        let children: Vec<NodeId> = tree.children_vec(nid);
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    out
}

fn cov_visible_texts(app: &App) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut texts: Vec<String> = Vec::new();
            for nid in cov_visible_nodes(tree).into_iter() {
                if let Some(node) = tree.get_node(nid)
                    && let NodeKind::Text(content) = node.get_kind()
                {
                    texts.push(content.clone());
                }
            }
            texts
        },
        Vec::new(),
    )
}

fn cov_find_a11y(app: &App, role: Option<A11yRole>, exact_label: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for nid in cov_visible_nodes(tree).into_iter() {
                if let Some(node) = tree.get_node(nid)
                    && let Some(props) = node.a11y_props_ref()
                {
                    let role_ok: bool = role.is_none_or(|r: A11yRole| props.get_role() == r);
                    if role_ok && props.get_label().as_str() == exact_label {
                        return Some(nid);
                    }
                }
            }
            None
        },
        None,
    )
}

fn cov_find_a11y_nth(
    app: &App,
    role: Option<A11yRole>,
    exact_label: &str,
    ordinal: usize,
) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut seen: usize = 0;
            for nid in cov_visible_nodes(tree).into_iter() {
                if let Some(node) = tree.get_node(nid)
                    && let Some(props) = node.a11y_props_ref()
                {
                    let role_ok: bool = role.is_none_or(|r: A11yRole| props.get_role() == r);
                    if role_ok && props.get_label().as_str() == exact_label {
                        if seen == ordinal {
                            return Some(nid);
                        }
                        seen += 1;
                    }
                }
            }
            None
        },
        None,
    )
}

fn cov_find_text(app: &App, exact_text: &str) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for nid in cov_visible_nodes(tree).into_iter() {
                if let Some(node) = tree.get_node(nid)
                    && let NodeKind::Text(content) = node.get_kind()
                    && content.as_str() == exact_text
                {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn cov_find_role_in_subtree(tree: &SceneTree, root: NodeId, role: A11yRole) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None {
            continue;
        }
        if node
            .a11y_props_ref()
            .is_some_and(|p: &A11yProps| p.get_role() == role)
        {
            return Some(nid);
        }
        let children: Vec<NodeId> = tree.children_vec(nid);
        for child in children.into_iter().rev() {
            stack.push(child);
        }
    }
    None
}

fn cov_bounds(app: &App, node_id: NodeId) -> Rect {
    app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(node_id).unwrap_or_default(),
        Rect::default(),
    )
}

fn cov_center(app: &App, node_id: NodeId) -> Point {
    let rect: Rect = cov_bounds(app, node_id);
    Point::new(
        rect.get_x() + rect.get_width() * 0.5,
        rect.get_y() + rect.get_height() * 0.5,
    )
}

fn cov_click_point(app: &mut App, pt: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::mouse(pt.get_x(), pt.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
    let _: FrameStats = app.step_frame().expect("hover step frame");
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
    let _: FrameStats = app.step_frame().expect("click step frame");
}

fn cov_click_node(app: &mut App, node_id: NodeId) {
    let pt: Point = cov_center(app, node_id);
    assert!(
        cov_bounds(app, node_id).get_width() > 0.0 && cov_bounds(app, node_id).get_height() > 0.0,
        "target node {node_id:?} has zero bounds"
    );
    cov_click_point(app, pt);
}

fn cov_hover_node(app: &mut App, node_id: NodeId) {
    let wid: WindowId = app.get_window_state().get_id();
    let pt: Point = cov_center(app, node_id);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(pt.get_x(), pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("hover step frame");
}

fn cov_key(app: &mut App, code: KeyCode) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("key step frame");
}

fn cov_text(app: &mut App, s: &str) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, s.to_string()));
    let _: FrameStats = app.step_frame().expect("text step frame");
}

fn cov_scroll_at(app: &mut App, pt: Point, dx: f32, dy: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(pt.get_x(), pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
    let _: FrameStats = app.step_frame().expect("scroll step frame");
}

fn cov_scroll_y(app: &App, node_id: NodeId) -> f32 {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or_default()
        },
        0.0,
    )
}

#[test]
fn cov_rating_star_clicks_hover_clamping_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let rating: Signal<usize> = Signal::new(0);
    let clamped_zero: Signal<usize> = Signal::new(9);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let r1: NodeId = EuvRating::new(rating, 5, tok).mount();
        let r2: NodeId = EuvRating::new(clamped_zero, 0, tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { r1 }
                { r2 }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let star_4: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Rate 4 of 5").unwrap();
    let star_2: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Rate 2 of 5").unwrap();
    let star_1: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Rate 1 of 5").unwrap();
    let clamped_star: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Rate 1 of 1").unwrap();
    cov_hover_node(&mut app, star_2);
    assert_eq!(rating.get_untracked(), 0);
    cov_click_node(&mut app, star_4);
    assert_eq!(rating.get_untracked(), 4);
    cov_click_node(&mut app, star_1);
    assert_eq!(rating.get_untracked(), 1);
    cov_click_node(&mut app, clamped_star);
    assert_eq!(clamped_zero.get_untracked(), 1);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_eq!(rating.get_untracked(), 1);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_color_picker_preset_swatch_click_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Linear, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let c_blue: Color = Color::hex(0x2563EB);
    let c_red: Color = Color::hex(0xEF4444);
    let c_green: Color = Color::hex(0x10B981);
    let color_sig: Signal<Color> = Signal::new(c_blue);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let picker: NodeId = EuvColorPicker::new(color_sig, tok)
            .presets(vec![c_blue, c_red, c_green])
            .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { picker }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(cov_visible_texts(&app).contains(&"#2563EB".to_string()));
    let red_swatch: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "#EF4444").unwrap();
    cov_click_node(&mut app, red_swatch);
    assert_eq!(color_sig.get_untracked(), c_red);
    assert!(cov_visible_texts(&app).contains(&"#EF4444".to_string()));
    let light_border: Color = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(red_swatch)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_border()
                .get_color()
        },
        COLOR_TRANSPARENT,
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let (dark_bg, dark_border): (Option<Color>, Color) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let p: PaintStyle = tree.get_node(red_swatch).unwrap().style_ref().get_paint();
            (p.background_color(), p.get_border().get_color())
        },
        (None, COLOR_TRANSPARENT),
    );
    assert_eq!(dark_bg, Some(c_red));
    assert_ne!(light_border, dark_border);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_time_picker_stepper_clicks_wrap_and_presets() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let time_sig: Signal<(u8, u8)> = Signal::new((23, 55));
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let tp: NodeId = EuvTimePicker::new(time_sig, tok).mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { tp }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(cov_visible_texts(&app).contains(&"23:55".to_string()));
    let hour_minus: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "-", 0).unwrap();
    let hour_plus: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "+", 0).unwrap();
    let min_minus: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "-", 1).unwrap();
    let min_plus: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "+", 1).unwrap();
    cov_click_node(&mut app, hour_plus);
    assert_eq!(time_sig.get_untracked(), (0, 55));
    cov_click_node(&mut app, hour_minus);
    assert_eq!(time_sig.get_untracked(), (23, 55));
    cov_click_node(&mut app, min_plus);
    assert_eq!(time_sig.get_untracked(), (23, 0));
    cov_click_node(&mut app, min_minus);
    assert_eq!(time_sig.get_untracked(), (23, 55));
    let _: bool = time_sig.set((14, 59));
    let _: FrameStats = app.step_frame().expect("set 14:59");
    cov_click_node(&mut app, min_plus);
    assert_eq!(time_sig.get_untracked(), (14, 4));
    let preset_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "12:30").unwrap();
    cov_click_node(&mut app, preset_btn);
    assert_eq!(time_sig.get_untracked(), (12, 30));
    assert!(cov_visible_texts(&app).contains(&"12:30".to_string()));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_tag_input_add_cjk_dedup_empty_backspace_and_remove() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let tags_sig: Signal<Vec<String>> = Signal::new(Vec::new());
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let ti: NodeId = EuvTagInput::new(tags_sig, tok)
            .placeholder("Type tag")
            .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { ti }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let input_node: NodeId = cov_find_a11y(&app, Some(A11yRole::TextInput), "Type tag").unwrap();
    let add_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Add").unwrap();
    cov_click_node(&mut app, input_node);
    cov_text(&mut app, "   ");
    cov_click_node(&mut app, add_btn);
    assert!(tags_sig.get_untracked().is_empty());
    cov_click_node(&mut app, input_node);
    cov_key(&mut app, KeyCode::Backspace);
    cov_key(&mut app, KeyCode::Backspace);
    cov_key(&mut app, KeyCode::Backspace);
    cov_text(&mut app, "Rust");
    cov_click_node(&mut app, add_btn);
    assert_eq!(tags_sig.get_untracked(), vec!["Rust".to_string()]);
    cov_click_node(&mut app, input_node);
    cov_text(&mut app, "Rust");
    cov_click_node(&mut app, add_btn);
    assert_eq!(tags_sig.get_untracked(), vec!["Rust".to_string()]);
    cov_click_node(&mut app, input_node);
    cov_text(&mut app, "界面组件X");
    cov_key(&mut app, KeyCode::Backspace);
    cov_click_node(&mut app, add_btn);
    assert_eq!(
        tags_sig.get_untracked(),
        vec!["Rust".to_string(), "界面组件".to_string()]
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let rm_cjk: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Remove 界面组件").unwrap();
    cov_click_node(&mut app, rm_cjk);
    assert_eq!(tags_sig.get_untracked(), vec!["Rust".to_string()]);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_slider_pointer_drag_boundaries_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let val_norm: Signal<f32> = Signal::new(25.0);
    let val_rev: Signal<f32> = Signal::new(50.0);
    let val_nan: Signal<f32> = Signal::new(f32::NAN);
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let s1: NodeId = EuvSlider::new(val_norm, 0.0, 100.0, tok).mount();
        let s2: NodeId = EuvSlider::new(val_rev, 80.0, 20.0, tok).mount();
        let s3: NodeId = EuvSlider::new(val_nan, f32::NAN, f32::INFINITY, tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { s1 }
                { s2 }
                { s3 }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let track1: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Slider), "Slider", 0).unwrap();
    let track2: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Slider), "Slider", 1).unwrap();
    let track3: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Slider), "Slider", 2).unwrap();
    let b1: Rect = cov_bounds(&app, track1);
    let wid: WindowId = app.get_window_state().get_id();
    let y1: f32 = b1.get_y() + b1.get_height() * 0.5;
    let x_near_right: f32 = b1.get_x() + b1.get_width() * 0.85;
    let x_near_left: f32 = b1.get_x() + b1.get_width() * 0.15;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(x_near_right, y1),
    ));
    let _: FrameStats = app.step_frame().expect("drag down");
    assert!(val_norm.get_untracked() > 70.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(x_near_left, y1),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(x_near_left, y1),
    ));
    let _: FrameStats = app.step_frame().expect("drag up");
    assert!(val_norm.get_untracked() < 30.0);
    cov_key(&mut app, KeyCode::ArrowRight);
    cov_click_node(&mut app, track2);
    let v2: f32 = val_rev.get_untracked();
    assert!(v2.is_finite() && (20.0..=80.0).contains(&v2));
    cov_click_node(&mut app, track3);
    let v3: f32 = val_nan.get_untracked();
    assert!(v3.is_finite() && (0.0..=100.0).contains(&v3));
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_radio_group_pointer_keyboard_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let sel: Signal<usize> = Signal::new(0);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let rg: NodeId = EuvRadioGroup::new(
            vec![
                "Fast".to_string(),
                "Balanced".to_string(),
                "Quality".to_string(),
            ],
            sel,
            tok,
        )
        .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { rg }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let opt_fast: NodeId = cov_find_a11y(&app, Some(A11yRole::Checkbox), "Fast").unwrap();
    let opt_bal: NodeId = cov_find_a11y(&app, Some(A11yRole::Checkbox), "Balanced").unwrap();
    let opt_qual: NodeId = cov_find_a11y(&app, Some(A11yRole::Checkbox), "Quality").unwrap();
    cov_click_node(&mut app, opt_bal);
    assert_eq!(sel.get_untracked(), 1);
    let bal_checked: Option<bool> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(opt_bal)
                .and_then(|n: &SceneNode| n.a11y_props_ref())
                .and_then(|p: &A11yProps| p.checked_state())
        },
        None,
    );
    assert_eq!(bal_checked, Some(true));
    cov_click_node(&mut app, opt_qual);
    assert_eq!(sel.get_untracked(), 2);
    cov_key(&mut app, KeyCode::ArrowUp);
    cov_key(&mut app, KeyCode::ArrowDown);
    cov_click_node(&mut app, opt_fast);
    assert_eq!(sel.get_untracked(), 0);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let fast_hover_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(opt_fast)
                .and_then(|n: &SceneNode| n.hover_paint())
                .and_then(|p: PaintStyle| p.background_color())
        },
        None,
    );
    let dark_hover_expected: Color = theme
        .current_tokens()
        .get_palette()
        .interaction_colors(InteractionRole::GhostSurface, false, true, false)
        .get_bg();
    assert_eq!(fast_hover_bg, Some(dark_hover_expected));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_select_fifty_plus_options_wheel_scroll_keyboard_and_pick() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let options: Vec<String> = (0..60usize)
        .map(|i: usize| format!("Choice {i:02}"))
        .collect();
    let sel: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(640, 480);
    let _: NodeId = app.mount(move || {
        let select_node: NodeId = EuvSelect::new(options.clone(), sel, open, tok).mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { select_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let trigger: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Select").unwrap();
    cov_click_node(&mut app, trigger);
    assert!(open.get_untracked());
    assert!(EuvOverlayStack::active_count() >= 1);
    let portal_id: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                cov_visible_nodes(tree).into_iter().find(|&nid: &NodeId| {
                    tree.get_node(nid).is_some_and(|n: &SceneNode| {
                        matches!(n.get_kind(), NodeKind::Portal)
                            && n.style_ref().get_layout().get_overflow() == Overflow::Scroll
                    })
                })
            },
            None,
        )
        .expect("visible scrollable select portal");
    let portal_pt: Point = cov_center(&app, portal_id);
    assert_eq!(cov_scroll_y(&app, portal_id), 0.0);
    cov_scroll_at(&mut app, portal_pt, 0.0, 240.0);
    assert!(cov_scroll_y(&app, portal_id) > 0.0);
    let choice_10: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "Choice 10").unwrap();
    cov_click_node(&mut app, choice_10);
    assert_eq!(sel.get_untracked(), 10);
    assert!(!open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    cov_click_node(&mut app, trigger);
    assert!(open.get_untracked());
    cov_key(&mut app, KeyCode::ArrowDown);
    cov_key(&mut app, KeyCode::Enter);
    assert_eq!(sel.get_untracked(), 11);
    assert!(!open.get_untracked());
    cov_click_node(&mut app, trigger);
    assert!(open.get_untracked());
    cov_key(&mut app, KeyCode::Escape);
    assert!(!open.get_untracked());
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_textarea_multiline_cjk_utf8_input_backspace_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let value: Signal<String> = Signal::new(String::new());
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let ta: NodeId = EuvTextarea::new(value, "Multiline notes".to_string(), tok).mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { ta }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let ta_node: NodeId =
        cov_find_a11y(&app, Some(A11yRole::TextInput), "Multiline notes").unwrap();
    cov_click_node(&mut app, ta_node);
    cov_text(&mut app, "你好世界");
    cov_key(&mut app, KeyCode::Enter);
    cov_text(&mut app, "第二行🚀");
    assert_eq!(value.get_untracked(), "你好世界\n第二行🚀");
    cov_key(&mut app, KeyCode::Backspace);
    assert_eq!(value.get_untracked(), "你好世界\n第二行");
    let light_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(ta_node)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color()
        },
        None,
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let dark_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(ta_node)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color()
        },
        None,
    );
    assert_ne!(light_bg, dark_bg);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_form_and_label_required_optional_cjk_and_empty() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let user_sig: Signal<String> = Signal::new("alice".to_string());
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let req_lbl: NodeId = EuvLabel::new("用户名".to_string(), true, tok).mount();
        let opt_lbl: NodeId = EuvLabel::new("Nickname".to_string(), false, tok).mount();
        let inp: NodeId = EuvInput::new(user_sig, "Enter name".to_string(), tok).mount();
        let filled_form: NodeId = EuvForm::new(tok)
            .field(req_lbl)
            .field(inp)
            .field(opt_lbl)
            .mount();
        let empty_form: NodeId = EuvForm::new(tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { filled_form }
                { empty_form }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"用户名".to_string()));
    assert!(texts.contains(&"Nickname".to_string()));
    let star_count: usize = texts.iter().filter(|s: &&String| s.as_str() == "*").count();
    assert_eq!(star_count, 1);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_toggle_click_keyboard_release_outside_cancel_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let pressed: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let tg: NodeId = EuvToggle::new(pressed, "Bold".to_string(), tok).mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            row {
                style: wrap_st
                { tg }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let toggle_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Bold").unwrap();
    cov_click_node(&mut app, toggle_btn);
    assert!(pressed.get_untracked());
    cov_key(&mut app, KeyCode::Space);
    assert!(!pressed.get_untracked());
    cov_key(&mut app, KeyCode::Enter);
    assert!(pressed.get_untracked());
    let wid: WindowId = app.get_window_state().get_id();
    let inside_pt: Point = cov_center(&app, toggle_btn);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inside_pt.get_x(), inside_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(inside_pt.get_x(), inside_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(580.0, 280.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(580.0, 280.0),
    ));
    let _: FrameStats = app.step_frame().expect("release outside frame");
    assert!(pressed.get_untracked());
    let light_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(toggle_btn)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color()
        },
        None,
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let dark_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(toggle_btn)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color()
        },
        None,
    );
    assert_ne!(light_bg, dark_bg);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_checkbox_enabled_keyboard_disabled_suppression_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let enabled_chk: Signal<bool> = Signal::new(false);
    let disabled_chk: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let c1: NodeId = EuvCheckbox::new(enabled_chk, "Accept Terms".to_string(), tok).mount();
        let c2: NodeId = EuvCheckbox::new(disabled_chk, "Locked Option".to_string(), tok)
            .disabled(true)
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { c1 }
                { c2 }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let c1_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Checkbox), "Accept Terms").unwrap();
    let c2_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Checkbox), "Locked Option").unwrap();
    cov_click_node(&mut app, c1_node);
    assert!(enabled_chk.get_untracked());
    cov_key(&mut app, KeyCode::Space);
    assert!(!enabled_chk.get_untracked());
    cov_click_node(&mut app, c2_node);
    assert!(!disabled_chk.get_untracked());
    cov_key(&mut app, KeyCode::Space);
    assert!(!disabled_chk.get_untracked());
    let c2_disabled: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(c2_node)
                .and_then(|n: &SceneNode| n.a11y_props_ref())
                .is_some_and(|p: &A11yProps| p.get_disabled())
        },
        false,
    );
    assert!(c2_disabled);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_segmented_pointer_keyboard_narrow_viewport_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let sel: Signal<usize> = Signal::new(0);
    let mut app: App = cov_app(260, 240);
    let _: NodeId = app.mount(move || {
        let seg: NodeId = EuvSegmented::new(
            vec![
                "Day".to_string(),
                "Week".to_string(),
                "Month".to_string(),
                "Quarter".to_string(),
                "Year".to_string(),
                "All".to_string(),
            ],
            sel,
            tok,
        )
        .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: wrap_st
                { seg }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let tab_list: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| cov_find_role_in_subtree(tree, tree.get_root(), A11yRole::TabList),
            None,
        )
        .expect("tablist");
    let list_bounds: Rect = cov_bounds(&app, tab_list);
    let tab_day: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "Day").unwrap();
    let tab_week: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "Week").unwrap();
    let tab_all: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "All").unwrap();
    let day_b: Rect = cov_bounds(&app, tab_day);
    let all_b: Rect = cov_bounds(&app, tab_all);
    assert!((day_b.get_y() - all_b.get_y()).abs() < 1.0);
    assert!(all_b.right() <= list_bounds.right() + 0.5);
    cov_click_node(&mut app, tab_week);
    assert_eq!(sel.get_untracked(), 1);
    cov_key(&mut app, KeyCode::ArrowRight);
    cov_key(&mut app, KeyCode::ArrowLeft);
    cov_click_node(&mut app, tab_all);
    assert_eq!(sel.get_untracked(), 5);
    let light_track: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(tab_list)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color()
        },
        None,
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let dark_track: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(tab_list)
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color()
        },
        None,
    );
    assert_ne!(light_track, dark_track);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_search_bar_loading_clear_submit_and_disabled_suppression() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let q_en: Signal<String> = Signal::new("rust".to_string());
    let loading_sig: Signal<bool> = Signal::new(false);
    let q_dis: Signal<String> = Signal::new("locked".to_string());
    let submitted: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let submitted_c: Rc<RefCell<String>> = Rc::clone(&submitted);
    let cleared: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let cleared_c: Rc<Cell<usize>> = Rc::clone(&cleared);
    let dis_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let dis_sub: Rc<Cell<usize>> = Rc::clone(&dis_hits);
    let dis_clr: Rc<Cell<usize>> = Rc::clone(&dis_hits);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let sb_en: NodeId = EuvSearchBar::new(q_en, tok)
            .placeholder("Active search")
            .loading_signal(Some(loading_sig))
            .shortcut("⌘K")
            .on_submit(move |val: &str| {
                *submitted_c.borrow_mut() = val.to_string();
            })
            .on_clear(move |_: &Event| {
                cleared_c.set(cleared_c.get() + 1);
            })
            .mount();
        let sb_dis: NodeId = EuvSearchBar::new(q_dis, tok)
            .placeholder("Disabled search")
            .disabled(true)
            .on_submit(move |_: &str| {
                dis_sub.set(dis_sub.get() + 1);
            })
            .on_clear(move |_: &Event| {
                dis_clr.set(dis_clr.get() + 1);
            })
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { sb_en }
                { sb_dis }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let count_canvases: fn(&App) -> usize = |a: &App| -> usize {
        a.get_scene().with_read(
            |tree: &SceneTree| {
                cov_visible_nodes(tree)
                    .into_iter()
                    .filter(|&nid: &NodeId| {
                        tree.get_node(nid).is_some_and(|n: &SceneNode| {
                            matches!(n.get_kind(), NodeKind::Canvas(_))
                        })
                    })
                    .count()
            },
            0,
        )
    };
    let canvases_idle: usize = count_canvases(&app);
    let _: bool = loading_sig.set(true);
    let _: FrameStats = app.step_frame().expect("loading frame");
    assert!(count_canvases(&app) > canvases_idle);
    let _: bool = loading_sig.set(false);
    let _: FrameStats = app.step_frame().expect("idle again");
    assert_eq!(count_canvases(&app), canvases_idle);
    let en_inp: NodeId = cov_find_a11y(&app, Some(A11yRole::TextInput), "Active search").unwrap();
    cov_click_node(&mut app, en_inp);
    cov_key(&mut app, KeyCode::Enter);
    assert_eq!(submitted.borrow().as_str(), "rust");
    let clear_en: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Clear search", 0).unwrap();
    cov_click_node(&mut app, clear_en);
    assert_eq!(q_en.get_untracked(), "");
    assert_eq!(cleared.get(), 1);
    let dis_inp: NodeId =
        cov_find_a11y(&app, Some(A11yRole::TextInput), "Disabled search").unwrap();
    cov_click_node(&mut app, dis_inp);
    cov_text(&mut app, "nope");
    cov_key(&mut app, KeyCode::Enter);
    let clear_dis: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Clear search").unwrap();
    cov_click_node(&mut app, clear_dis);
    assert_eq!(q_dis.get_untracked(), "locked");
    assert_eq!(dis_hits.get(), 0);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_multi_select_pointer_toggle_max_tags_chip_remove_filter_and_disabled() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let sel: Signal<Vec<usize>> = Signal::new(Vec::new());
    let open: Signal<bool> = Signal::new(false);
    let query: Signal<String> = Signal::new(String::new());
    let dis_sel: Signal<Vec<usize>> = Signal::new(vec![0]);
    let dis_open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(720, 520);
    let _: NodeId = app.mount(move || {
        let ms: NodeId = EuvMultiSelect::new(
            vec![
                "Alpha".to_string(),
                "Beta".to_string(),
                "Gamma".to_string(),
                "Delta".to_string(),
            ],
            sel,
            open,
            tok,
        )
        .query(Some(query))
        .max_tags(2)
        .mount();
        let ms_dis: NodeId = EuvMultiSelect::new(
            vec!["Pinned".to_string(), "Other".to_string()],
            dis_sel,
            dis_open,
            tok,
        )
        .disabled(true)
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { ms }
                { ms_dis }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let trig: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Multi-select dropdown", 0).unwrap();
    cov_click_node(&mut app, trig);
    assert!(open.get_untracked());
    for opt_lbl in ["Alpha", "Beta", "Gamma"] {
        let opt: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), opt_lbl).unwrap();
        cov_click_node(&mut app, opt);
    }
    assert_eq!(sel.get_untracked(), vec![0, 1, 2]);
    assert!(cov_visible_texts(&app).contains(&"+1".to_string()));
    let filter_inp: NodeId =
        cov_find_a11y(&app, Some(A11yRole::TextInput), "Filter options...").unwrap();
    cov_click_node(&mut app, filter_inp);
    cov_text(&mut app, "del");
    assert!(cov_find_a11y(&app, Some(A11yRole::ListItem), "Delta").is_some());
    assert!(cov_find_a11y(&app, Some(A11yRole::ListItem), "Alpha").is_none());
    cov_click_point(&mut app, Point::new(700.0, 500.0));
    assert!(!open.get_untracked());
    cov_click_node(&mut app, trig);
    assert!(open.get_untracked());
    cov_key(&mut app, KeyCode::Escape);
    assert!(!open.get_untracked());
    let rm_alpha: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Remove Alpha").unwrap();
    cov_click_node(&mut app, rm_alpha);
    assert_eq!(sel.get_untracked(), vec![1, 2]);
    let dis_trig: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Multi-select dropdown", 1).unwrap();
    cov_click_node(&mut app, dis_trig);
    assert!(!dis_open.get_untracked());
    let dis_rm: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Remove Pinned").unwrap();
    cov_click_node(&mut app, dis_rm);
    assert_eq!(dis_sel.get_untracked(), vec![0]);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_date_range_picker_presets_escape_and_disabled() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let range: Signal<EuvDateRange> = Signal::new(EuvDateRange::default());
    let open: Signal<bool> = Signal::new(false);
    let dis_range: Signal<EuvDateRange> = Signal::new(EuvDateRange::default());
    let dis_open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(720, 560);
    let _: NodeId = app.mount(move || {
        let drp: NodeId = EuvDateRangePicker::new(range, open, tok)
            .anchor_today(EuvCalendarDate::new(2026, 12, 15))
            .mount();
        let drp_dis: NodeId = EuvDateRangePicker::new(dis_range, dis_open, tok)
            .anchor_today(EuvCalendarDate::new(2026, 12, 15))
            .disabled(true)
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { drp }
                { drp_dis }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let trig: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Date range picker", 0).unwrap();
    cov_click_node(&mut app, trig);
    assert!(open.get_untracked());
    let preset_today: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Today").unwrap();
    cov_click_node(&mut app, preset_today);
    assert_eq!(
        range.get_untracked().start_date(),
        Some(EuvCalendarDate::new(2026, 12, 15))
    );
    assert_eq!(
        range.get_untracked().end_date(),
        Some(EuvCalendarDate::new(2026, 12, 15))
    );
    assert!(!open.get_untracked());
    cov_click_node(&mut app, trig);
    assert!(open.get_untracked());
    let preset_7d: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Last 7 Days").unwrap();
    cov_click_node(&mut app, preset_7d);
    assert_eq!(
        range.get_untracked().start_date(),
        Some(EuvCalendarDate::new(2026, 12, 9))
    );
    assert_eq!(
        range.get_untracked().end_date(),
        Some(EuvCalendarDate::new(2026, 12, 15))
    );
    assert!(!open.get_untracked());
    cov_click_node(&mut app, trig);
    assert!(open.get_untracked());
    cov_key(&mut app, KeyCode::Escape);
    assert!(!open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let clear_btn: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Clear date range").unwrap();
    cov_click_node(&mut app, clear_btn);
    assert!(range.get_untracked().is_empty());
    let dis_trig: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Date range picker", 1).unwrap();
    cov_click_node(&mut app, dis_trig);
    assert!(!dis_open.get_untracked());
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_date_range_picker_real_day_clicks_select_normalized_range() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let range: Signal<EuvDateRange> = Signal::new(EuvDateRange::default());
    let open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(720, 560);
    let _: NodeId = app.mount(move || {
        let drp: NodeId = EuvDateRangePicker::new(range, open, tok)
            .anchor_today(EuvCalendarDate::new(2026, 12, 15))
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { drp }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let trig: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Date range picker").unwrap();
    cov_click_node(&mut app, trig);
    assert!(open.get_untracked());
    let day_18: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "2026-12-18").unwrap();
    cov_click_node(&mut app, day_18);
    let day_10: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "2026-12-10").unwrap();
    cov_click_node(&mut app, day_10);
    assert_eq!(
        range.get_untracked().start_date(),
        Some(EuvCalendarDate::new(2026, 12, 10))
    );
    assert_eq!(
        range.get_untracked().end_date(),
        Some(EuvCalendarDate::new(2026, 12, 18))
    );
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_file_upload_pick_retry_remove_disabled_and_limits() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let files: Signal<Vec<EuvUploadFileItem>> = Signal::new(vec![
        EuvUploadFileItem::new("f1".to_string(), "spec.pdf".to_string(), 1024)
            .progress(40)
            .status(EuvUploadStatus::Error)
            .error_message("Network error"),
    ]);
    let dis_files: Signal<Vec<EuvUploadFileItem>> = Signal::new(vec![
        EuvUploadFileItem::new("f2".to_string(), "locked.png".to_string(), 512)
            .status(EuvUploadStatus::Done),
    ]);
    let pick_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let pick_c: Rc<Cell<usize>> = Rc::clone(&pick_count);
    let removed: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let removed_c: Rc<RefCell<String>> = Rc::clone(&removed);
    let dis_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let dis_pick: Rc<Cell<usize>> = Rc::clone(&dis_hits);
    let dis_rm: Rc<Cell<usize>> = Rc::clone(&dis_hits);
    let mut app: App = cov_app(720, 520);
    let _: NodeId = app.mount(move || {
        let up_en: NodeId = EuvFileUpload::new(files, tok)
            .accept(vec![".pdf".to_string()])
            .max_size_bytes(4096)
            .max_files(2)
            .on_pick(move |_: &Event| {
                pick_c.set(pick_c.get() + 1);
            })
            .on_remove(move |id: &str| {
                *removed_c.borrow_mut() = id.to_string();
            })
            .mount();
        let up_dis: NodeId = EuvFileUpload::new(dis_files, tok)
            .disabled(true)
            .on_pick(move |_: &Event| {
                dis_pick.set(dis_pick.get() + 1);
            })
            .on_remove(move |_: &str| {
                dis_rm.set(dis_rm.get() + 1);
            })
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { up_en }
                { up_dis }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let drop_en: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Upload files dropzone", 0).unwrap();
    cov_click_node(&mut app, drop_en);
    assert_eq!(pick_count.get(), 1);
    let rm_en: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Remove", 0).unwrap();
    cov_click_node(&mut app, rm_en);
    assert_eq!(removed.borrow().as_str(), "f1");
    assert!(files.get_untracked().is_empty());
    let drop_dis: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Upload files dropzone", 1).unwrap();
    cov_click_node(&mut app, drop_dis);
    let rm_dis: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Remove").unwrap();
    cov_click_node(&mut app, rm_dis);
    assert_eq!(dis_hits.get(), 0);
    assert_eq!(dis_files.get_untracked().len(), 1);
    let accept: Vec<String> = vec![".pdf".to_string()];
    assert!(EuvFileUpload::validate_candidate("", 100, 0, &accept, 4096, 2).is_err());
    assert!(EuvFileUpload::validate_candidate("a.exe", 100, 0, &accept, 4096, 2).is_err());
    assert!(EuvFileUpload::validate_candidate("big.pdf", 8192, 0, &accept, 4096, 2).is_err());
    assert!(EuvFileUpload::validate_candidate("ok.pdf", 100, 2, &accept, 4096, 2).is_err());
    let res_ok: Result<(), String> = EuvFileUpload::try_add_file(
        files,
        EuvUploadFileItem::new("ok1".to_string(), "ok.pdf".to_string(), 512),
        &accept,
        4096,
        2,
    );
    assert!(res_ok.is_ok());
    assert_eq!(files.get_untracked().len(), 1);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_transfer_select_move_left_right_disabled_and_filter() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let target_keys: Signal<Vec<String>> = Signal::new(Vec::new());
    let mut app: App = cov_app(780, 480);
    let _: NodeId = app.mount(move || {
        let tr: NodeId = EuvTransfer::new(
            vec![
                EuvTransferItem::new("a".to_string(), "Alpha".to_string()),
                EuvTransferItem::new("b".to_string(), "Beta".to_string()),
                EuvTransferItem::new("c".to_string(), "Locked".to_string()).disabled(true),
            ],
            target_keys,
            tok,
        )
        .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { tr }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let row_alpha: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "Alpha").unwrap();
    cov_click_node(&mut app, row_alpha);
    let row_locked: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "Locked").unwrap();
    cov_click_node(&mut app, row_locked);
    let move_right: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Move selected to target").unwrap();
    cov_click_node(&mut app, move_right);
    assert_eq!(target_keys.get_untracked(), vec!["a".to_string()]);
    let row_alpha_tgt: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "Alpha").unwrap();
    cov_click_node(&mut app, row_alpha_tgt);
    let move_left: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Move selected to source").unwrap();
    cov_click_node(&mut app, move_left);
    assert!(target_keys.get_untracked().is_empty());
    let src_search: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::TextInput), "Search items...", 0).unwrap();
    cov_click_node(&mut app, src_search);
    cov_text(&mut app, "bet");
    assert!(cov_find_a11y(&app, Some(A11yRole::ListItem), "Beta").is_some());
    assert!(cov_find_a11y(&app, Some(A11yRole::ListItem), "Alpha").is_none());
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_form_field_reactive_states_required_disabled_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let err_sig: Signal<Option<String>> = Signal::new(None);
    let state_sig: Signal<EuvValidationState> = Signal::new(EuvValidationState::Idle);
    let val_sig: Signal<String> = Signal::new(String::new());
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let inp: NodeId = EuvInput::new(val_sig, "Email".to_string(), tok).mount();
        let f1: NodeId = EuvFormField::new("Work Email".to_string(), tok)
            .required(true)
            .hint("Use company domain".to_string())
            .error(Some(err_sig))
            .validation_state(Some(state_sig))
            .child(inp)
            .mount();
        let f2: NodeId = EuvFormField::new("Locked Field".to_string(), tok)
            .disabled(true)
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { f1 }
                { f2 }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(cov_visible_texts(&app).contains(&"Use company domain".to_string()));
    assert!(cov_visible_texts(&app).contains(&"*".to_string()));
    let _: bool = state_sig.set(EuvValidationState::Warning("External domain".to_string()));
    let _: FrameStats = app.step_frame().expect("warn frame");
    assert!(cov_visible_texts(&app).contains(&"External domain".to_string()));
    let _: bool = err_sig.set(Some("Invalid email".to_string()));
    let _: FrameStats = app.step_frame().expect("err frame");
    let alert_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Alert), "Invalid email").unwrap();
    let live_reg: A11yLiveRegion = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(alert_node)
                .and_then(|n: &SceneNode| n.a11y_props_ref())
                .map(|p: &A11yProps| p.get_live_region())
                .unwrap_or(A11yLiveRegion::Off)
        },
        A11yLiveRegion::Off,
    );
    assert_eq!(live_reg, A11yLiveRegion::Assertive);
    let dis_grp: NodeId = cov_find_a11y(&app, Some(A11yRole::Group), "Locked Field").unwrap();
    let dis_pe: PointerEvents = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(dis_grp)
                .unwrap()
                .style_ref()
                .get_paint()
                .get_pointer_events()
        },
        PointerEvents::Auto,
    );
    assert_eq!(dis_pe, PointerEvents::None);
    let light_lbl: Color = app.get_scene().with_read(
        |tree: &SceneTree| {
            let n: NodeId = cov_find_text(&app, "Work Email").unwrap();
            tree.get_node(n).unwrap().style_ref().get_text().get_color()
        },
        COLOR_TRANSPARENT,
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let dark_lbl: Color = app.get_scene().with_read(
        |tree: &SceneTree| {
            let n: NodeId = cov_find_text(&app, "Work Email").unwrap();
            tree.get_node(n).unwrap().style_ref().get_text().get_color()
        },
        COLOR_TRANSPARENT,
    );
    assert_ne!(light_lbl, dark_lbl);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_rich_select_and_cascader_real_pointer_keyboard_disabled_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let rich_sel: Signal<String> = Signal::new(String::new());
    let rich_open: Signal<bool> = Signal::new(false);
    let rich_cb: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let rich_cb_c: Rc<RefCell<String>> = Rc::clone(&rich_cb);
    let casc_path: Signal<Vec<String>> = Signal::new(Vec::new());
    let casc_open: Signal<bool> = Signal::new(false);
    let dis_casc_open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(760, 520);
    let _: NodeId = app.mount(move || {
        let rich: NodeId = EuvRichSelect::new(
            vec![
                EuvRichSelectOption::new("opt_a".to_string(), "Option A".to_string())
                    .description("First choice")
                    .swatch(Color::hex(0x2563EB)),
                EuvRichSelectOption::new("opt_b".to_string(), "Option B".to_string())
                    .icon(EuvIconName::Check)
                    .avatar("OB"),
            ],
            rich_sel,
            rich_open,
            tok,
        )
        .on_change(move |v: &str| {
            *rich_cb_c.borrow_mut() = v.to_string();
        })
        .mount();
        let casc: NodeId = EuvCascader::new(
            vec![
                EuvCascaderOption::new("cn".to_string(), "中国".to_string())
                    .child(EuvCascaderOption::new("sh".to_string(), "上海".to_string())),
            ],
            casc_path,
            casc_open,
            tok,
        )
        .mount();
        let casc_dis: NodeId = EuvCascader::new(
            vec![EuvCascaderOption::new("us".to_string(), "USA".to_string())],
            Signal::new(Vec::new()),
            dis_casc_open,
            tok,
        )
        .disabled(true)
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { rich }
                { casc }
                { casc_dis }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let rich_trig: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Rich option selector").unwrap();
    cov_click_node(&mut app, rich_trig);
    assert!(rich_open.get_untracked());
    let opt_b: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "Option B").unwrap();
    cov_click_node(&mut app, opt_b);
    assert_eq!(rich_sel.get_untracked(), "opt_b");
    assert_eq!(rich_cb.borrow().as_str(), "opt_b");
    assert!(!rich_open.get_untracked());
    let casc_trig: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Hierarchical cascader", 0).unwrap();
    cov_click_node(&mut app, casc_trig);
    assert!(casc_open.get_untracked());
    let row_cn: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "中国").unwrap();
    cov_click_node(&mut app, row_cn);
    let row_sh: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "上海").unwrap();
    cov_click_node(&mut app, row_sh);
    assert_eq!(
        casc_path.get_untracked(),
        vec!["cn".to_string(), "sh".to_string()]
    );
    assert!(!casc_open.get_untracked());
    let clear_casc: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Clear selection").unwrap();
    cov_click_node(&mut app, clear_casc);
    assert!(casc_path.get_untracked().is_empty());
    let dis_trig: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Hierarchical cascader", 1).unwrap();
    cov_click_node(&mut app, dis_trig);
    assert!(!dis_casc_open.get_untracked());
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_range_slider_drag_keyboard_disabled_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let range_en: Signal<(f32, f32)> = Signal::new((20.0, 80.0));
    let range_dis: Signal<(f32, f32)> = Signal::new((30.0, 70.0));
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let rs_en: NodeId = EuvRangeSlider::new(range_en, 0.0, 100.0, tok)
            .step(5.0)
            .min_separation(10.0)
            .mount();
        let rs_dis: NodeId = EuvRangeSlider::new(range_dis, 0.0, 100.0, tok)
            .step(5.0)
            .disabled(true)
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { rs_en }
                { rs_dis }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let tr_en: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Slider), "Range slider", 0).unwrap();
    let tr_dis: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Slider), "Range slider", 1).unwrap();
    let b_en: Rect = cov_bounds(&app, tr_en);
    let pt_left: Point = Point::new(
        b_en.get_x() + b_en.get_width() * 0.1,
        b_en.get_y() + b_en.get_height() * 0.5,
    );
    cov_click_point(&mut app, pt_left);
    assert!(range_en.get_untracked().0 < 20.0);
    let b_dis: Rect = cov_bounds(&app, tr_dis);
    let pt_dis: Point = Point::new(
        b_dis.get_x() + b_dis.get_width() * 0.1,
        b_dis.get_y() + b_dis.get_height() * 0.5,
    );
    cov_click_point(&mut app, pt_dis);
    cov_key(&mut app, KeyCode::ArrowRight);
    assert_eq!(range_dis.get_untracked(), (30.0, 70.0));
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_calendar_and_date_picker_day_clicks_month_bounds_escape() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let day_28: Signal<u32> = Signal::new(1);
    let day_29: Signal<u32> = Signal::new(1);
    let day_31: Signal<u32> = Signal::new(1);
    let dp_day: Signal<u32> = Signal::new(5);
    let dp_open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(760, 900);
    let _: NodeId = app.mount(move || {
        let c28: NodeId = EuvCalendar::new("Feb 2025".to_string(), 0, day_28, tok).mount();
        let c29: NodeId = EuvCalendar::new("Feb 2024".to_string(), 29, day_29, tok).mount();
        let c31: NodeId = EuvCalendar::new("Jan 2026".to_string(), 45, day_31, tok).mount();
        let dp: NodeId = EuvDatePicker::new("Nov 2026".to_string(), dp_day, dp_open, tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { dp }
                { c28 }
                { c29 }
                { c31 }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"28".to_string()));
    assert!(texts.contains(&"29".to_string()));
    assert!(texts.contains(&"31".to_string()));
    assert!(!texts.contains(&"32".to_string()));
    let cell_31: NodeId = cov_find_text(&app, "31").unwrap();
    cov_click_node(&mut app, cell_31);
    assert_eq!(day_31.get_untracked(), 31);
    let dp_trig: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Pick Date").unwrap();
    cov_click_node(&mut app, dp_trig);
    assert!(dp_open.get_untracked());
    assert!(EuvOverlayStack::active_count() >= 1);
    let dp_day_cell: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let portal: NodeId =
                    cov_visible_nodes(tree).into_iter().find(|&nid: &NodeId| {
                        tree.get_node(nid)
                            .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Portal))
                    })?;
                let mut stack: Vec<NodeId> = vec![portal];
                while let Some(nid) = stack.pop() {
                    if let Some(n) = tree.get_node(nid) {
                        if let NodeKind::Text(t) = n.get_kind()
                            && t.as_str() == "18"
                        {
                            return Some(nid);
                        }
                        stack.extend(tree.children_vec(nid));
                    }
                }
                None
            },
            None,
        )
        .expect("date picker day 18");
    cov_click_node(&mut app, dp_day_cell);
    assert_eq!(dp_day.get_untracked(), 18);
    cov_key(&mut app, KeyCode::Escape);
    assert!(!dp_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_toggle_group_native_select_questionnaire_and_input_otp() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let tg_sel: Signal<usize> = Signal::new(0);
    let ns_sel: Signal<usize> = Signal::new(0);
    let ns_empty_sel: Signal<usize> = Signal::new(0);
    let q_sel: Signal<Option<usize>> = Signal::new(None);
    let otp_zero: Signal<String> = Signal::new(String::new());
    let otp_one: Signal<String> = Signal::new(String::new());
    let otp_six: Signal<String> = Signal::new(String::new());
    let mut app: App = cov_app(720, 720);
    let _: NodeId = app.mount(move || {
        let tg: NodeId = EuvToggleGroup::new(
            vec![
                "Left".to_string(),
                "Center".to_string(),
                "Right".to_string(),
            ],
            tg_sel,
            tok,
        )
        .mount();
        let ns: NodeId = EuvNativeSelect::new(
            vec![
                "Small".to_string(),
                "Medium".to_string(),
                "Large".to_string(),
            ],
            ns_sel,
            tok,
        )
        .mount();
        let ns_empty: NodeId = EuvNativeSelect::new(Vec::new(), ns_empty_sel, tok).mount();
        let quest: NodeId = EuvQuestionnaire::new(
            "请评价体验".to_string(),
            vec![
                "非常满意".to_string(),
                "一般".to_string(),
                "需要改进".to_string(),
            ],
            q_sel,
            tok,
        )
        .mount();
        let o0: NodeId = EuvInputOtp::new(otp_zero, 0, tok).mount();
        let o1: NodeId = EuvInputOtp::new(otp_one, 1, tok).mount();
        let o6: NodeId = EuvInputOtp::new(otp_six, 6, tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { tg }
                { ns }
                { ns_empty }
                { quest }
                { o0 }
                { o1 }
                { o6 }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let tg_right: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Right").unwrap();
    cov_click_node(&mut app, tg_right);
    assert_eq!(tg_sel.get_untracked(), 2);
    cov_key(&mut app, KeyCode::ArrowLeft);
    let ns_btn: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Native Select", 0).unwrap();
    cov_click_node(&mut app, ns_btn);
    assert_eq!(ns_sel.get_untracked(), 1);
    cov_click_node(&mut app, ns_btn);
    assert_eq!(ns_sel.get_untracked(), 2);
    cov_click_node(&mut app, ns_btn);
    assert_eq!(ns_sel.get_untracked(), 0);
    let ns_empty_btn: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Native Select", 1).unwrap();
    cov_click_node(&mut app, ns_empty_btn);
    assert_eq!(ns_empty_sel.get_untracked(), 0);
    let cjk_opt: NodeId = cov_find_text(&app, "非常满意").unwrap();
    cov_click_node(&mut app, cjk_opt);
    assert_eq!(q_sel.get_untracked(), Some(0));
    let otp_six_inp: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::TextInput), "One-time passcode", 2).unwrap();
    cov_click_node(&mut app, otp_six_inp);
    cov_text(&mut app, "ab12中文3456789");
    assert_eq!(otp_six.get_untracked(), "123456");
    cov_key(&mut app, KeyCode::Backspace);
    assert_eq!(otp_six.get_untracked(), "12345");
    let otp_one_inp: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::TextInput), "One-time passcode", 1).unwrap();
    cov_click_node(&mut app, otp_one_inp);
    cov_text(&mut app, "98765");
    assert_eq!(otp_one.get_untracked(), "9876");
    let otp_zero_inp: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::TextInput), "One-time passcode", 0).unwrap();
    cov_click_node(&mut app, otp_zero_inp);
    cov_text(&mut app, "123456");
    assert_eq!(otp_zero.get_untracked(), "1234");
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_combobox_200_options_filter_wheel_scroll_and_selection() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let options: Vec<String> = (0..200usize)
        .map(|i: usize| format!("Item {i:03}"))
        .collect();
    let sel: Signal<usize> = Signal::new(0);
    let open: Signal<bool> = Signal::new(false);
    let query: Signal<String> = Signal::new(String::new());
    let mut app: App = cov_app(640, 480);
    let _: NodeId = app.mount(move || {
        let cb: NodeId = EuvCombobox::new(options.clone(), sel, open, tok)
            .placeholder("Filter 200 items")
            .query(query)
            .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { cb }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let trig: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Combobox").unwrap();
    cov_click_node(&mut app, trig);
    assert!(open.get_untracked());
    let scroll_list: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                cov_visible_nodes(tree).into_iter().find(|&nid: &NodeId| {
                    tree.get_node(nid).is_some_and(|n: &SceneNode| {
                        n.style_ref().get_layout().get_overflow() == Overflow::Scroll
                            && !matches!(n.get_kind(), NodeKind::Input(_))
                    })
                })
            },
            None,
        )
        .expect("combobox scroll container");
    let list_pt: Point = cov_center(&app, scroll_list);
    cov_scroll_at(&mut app, list_pt, 0.0, 320.0);
    assert!(cov_scroll_y(&app, scroll_list) > 0.0);
    let inp: NodeId = cov_find_a11y(&app, Some(A11yRole::TextInput), "Filter 200 items").unwrap();
    cov_click_node(&mut app, inp);
    cov_text(&mut app, "142");
    assert!(cov_find_text(&app, "Item 142").is_some());
    assert!(cov_find_text(&app, "Item 001").is_none());
    let item_142: NodeId = cov_find_text(&app, "Item 142").unwrap();
    cov_click_node(&mut app, item_142);
    assert_eq!(sel.get_untracked(), 142);
    assert!(!open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}
