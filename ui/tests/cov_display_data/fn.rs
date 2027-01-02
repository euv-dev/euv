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
    let b: Rect = cov_bounds(app, node_id);
    assert!(
        b.get_width() > 0.0 && b.get_height() > 0.0,
        "target node {node_id:?} has zero bounds"
    );
    let pt: Point = cov_center(app, node_id);
    cov_click_point(app, pt);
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

fn cov_scroll_offset(app: &App, node_id: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    )
}

fn cov_node_bg(app: &App, node_id: NodeId) -> Option<Color> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
        },
        None,
    )
}

fn cov_node_border_color(app: &App, node_id: NodeId) -> Color {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .map(|n: &SceneNode| n.style_ref().get_paint().get_border().get_color())
                .unwrap_or(COLOR_TRANSPARENT)
        },
        COLOR_TRANSPARENT,
    )
}

fn cov_node_text_color(app: &App, node_id: NodeId) -> Color {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .map(|n: &SceneNode| n.style_ref().get_text().get_color())
                .unwrap_or(COLOR_TRANSPARENT)
        },
        COLOR_TRANSPARENT,
    )
}

fn cov_remap_root_theme(app: &mut App, old_tok: ThemeTokens, new_tok: ThemeTokens) {
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            UiThemeState::remap_subtree_in_place(tree, root, old_tok, new_tok);
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("theme remap step frame");
}

#[test]
fn cov_avatar_sizes_cjk_empty_and_live_theme_repaint() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let a_sm: NodeId = EuvAvatar::new("AB".to_string(), 24.0, light_tok).mount();
        let a_cjk: NodeId = EuvAvatar::new("中文".to_string(), 40.0, light_tok).mount();
        let a_empty: NodeId = EuvAvatar::new(String::new(), 56.0, light_tok).mount();
        *ids_m.borrow_mut() = vec![a_sm, a_cjk, a_empty];
        let row_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            row {
                style: row_st
                { a_sm }
                { a_cjk }
                { a_empty }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    assert!((cov_bounds(&app, mounted[0]).get_width() - 24.0).abs() < 0.5);
    assert!((cov_bounds(&app, mounted[0]).get_height() - 24.0).abs() < 0.5);
    assert!((cov_bounds(&app, mounted[1]).get_width() - 40.0).abs() < 0.5);
    assert!((cov_bounds(&app, mounted[2]).get_width() - 56.0).abs() < 0.5);
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"AB".to_string()));
    assert!(texts.contains(&"中文".to_string()));
    let light_bg: Option<Color> = cov_node_bg(&app, mounted[0]);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    let dark_bg: Option<Color> = cov_node_bg(&app, mounted[0]);
    assert_ne!(light_bg, dark_bg);
    assert_eq!(
        dark_bg,
        Some(
            dark_tok
                .get_palette()
                .surface(SurfaceRole::Primary)
                .get_bg()
        )
    );
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_empty_kbd_and_skeleton_boundaries_and_live_theme_repaint() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 480);
    let _: NodeId = app.mount(move || {
        let emp_cjk: NodeId = EuvEmpty::new(
            "暂无记录".to_string(),
            "请调整筛选条件".to_string(),
            light_tok,
        )
        .mount();
        let emp_blank: NodeId = EuvEmpty::new(String::new(), String::new(), light_tok).mount();
        let kbd_cmd: NodeId = EuvKbd::new("⌘K".to_string(), light_tok).mount();
        let kbd_cjk: NodeId = EuvKbd::new("回车".to_string(), light_tok).mount();
        let kbd_blank: NodeId = EuvKbd::new(String::new(), light_tok).mount();
        let sk_default: NodeId = EuvSkeleton::new(light_tok).mount();
        let mut sk_custom_desc: EuvSkeleton = EuvSkeleton::new(light_tok);
        let _: &mut EuvSkeleton = sk_custom_desc.set_style(Some(style! {
            Width::Size(Length::Number(180.0))
            Height::Size(Length::Number(24.0))
        }));
        let sk_custom: NodeId = sk_custom_desc.mount();
        *ids_m.borrow_mut() = vec![
            emp_cjk, emp_blank, kbd_cmd, kbd_cjk, kbd_blank, sk_default, sk_custom,
        ];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { emp_cjk }
                { emp_blank }
                { kbd_cmd }
                { kbd_cjk }
                { kbd_blank }
                { sk_default }
                { sk_custom }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"暂无记录".to_string()));
    assert!(texts.contains(&"请调整筛选条件".to_string()));
    assert!(texts.contains(&"⌘K".to_string()));
    assert!(texts.contains(&"回车".to_string()));
    assert!((cov_bounds(&app, mounted[6]).get_width() - 180.0).abs() < 0.5);
    assert!((cov_bounds(&app, mounted[6]).get_height() - 24.0).abs() < 0.5);
    let sk_hidden: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(mounted[5])
                .and_then(|n: &SceneNode| n.a11y_props_ref())
                .is_some_and(|p: &A11yProps| p.get_hidden())
        },
        false,
    );
    assert!(sk_hidden);
    let light_emp_border: Color = cov_node_border_color(&app, mounted[0]);
    let light_kbd_bg: Option<Color> = cov_node_bg(&app, mounted[2]);
    let light_sk_bg: Option<Color> = cov_node_bg(&app, mounted[5]);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_emp_border, cov_node_border_color(&app, mounted[0]));
    assert_ne!(light_kbd_bg, cov_node_bg(&app, mounted[2]));
    assert_ne!(light_sk_bg, cov_node_bg(&app, mounted[5]));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_list_and_tag_all_tones_empty_cjk_and_live_theme_repaint() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 480);
    let _: NodeId = app.mount(move || {
        let list_empty: NodeId = EuvList::new(Vec::new(), light_tok).mount();
        let list_one: NodeId = EuvList::new(vec!["Single".to_string()], light_tok).mount();
        let list_multi: NodeId = EuvList::new(
            vec![
                "First".to_string(),
                "列表项二".to_string(),
                "Third".to_string(),
            ],
            light_tok,
        )
        .mount();
        let custom_surf: SurfaceColors = SurfaceColors::new(
            Color::hex(0x1E293B),
            Color::hex(0xF8FAFC),
            Color::hex(0x38BDF8),
        );
        let t_neu: NodeId = EuvTag::new("Neutral".to_string(), EuvTone::Neutral, light_tok).mount();
        let t_pri: NodeId = EuvTag::new("Primary".to_string(), EuvTone::Primary, light_tok).mount();
        let t_suc: NodeId = EuvTag::new("成功".to_string(), EuvTone::Success, light_tok).mount();
        let t_wrn: NodeId = EuvTag::new("Warning".to_string(), EuvTone::Warning, light_tok).mount();
        let t_dst: NodeId =
            EuvTag::new("Danger".to_string(), EuvTone::Destructive, light_tok).mount();
        let t_cus: NodeId =
            EuvTag::new(String::new(), EuvTone::Custom(custom_surf), light_tok).mount();
        *ids_m.borrow_mut() = vec![
            list_empty, list_one, list_multi, t_neu, t_pri, t_suc, t_wrn, t_dst, t_cus,
        ];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { list_empty }
                { list_one }
                { list_multi }
                { t_neu }
                { t_pri }
                { t_suc }
                { t_wrn }
                { t_dst }
                { t_cus }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let (c_empty, c_one, c_multi): (usize, usize, usize) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.children_vec(mounted[0]).len(),
                tree.children_vec(mounted[1]).len(),
                tree.children_vec(mounted[2]).len(),
            )
        },
        (0, 0, 0),
    );
    assert_eq!(c_empty, 0);
    assert_eq!(c_one, 1);
    assert_eq!(c_multi, 5);
    assert_ne!(
        cov_node_border_color(&app, mounted[3]),
        cov_node_border_color(&app, mounted[5])
    );
    assert_ne!(
        cov_node_border_color(&app, mounted[5]),
        cov_node_border_color(&app, mounted[7])
    );
    assert_eq!(
        cov_node_border_color(&app, mounted[8]),
        Color::hex(0x38BDF8)
    );
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"列表项二".to_string()));
    assert!(texts.contains(&"成功".to_string()));
    let light_list_bg: Option<Color> = cov_node_bg(&app, mounted[2]);
    let light_tag_bg: Option<Color> = cov_node_bg(&app, mounted[3]);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_list_bg, cov_node_bg(&app, mounted[2]));
    assert_ne!(light_tag_bg, cov_node_bg(&app, mounted[3]));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_typography_all_variants_cjk_empty_and_live_theme_repaint() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 420);
    let _: NodeId = app.mount(move || {
        let mut custom_ts: TextStyle = TextStyle::default();
        let _: &mut TextStyle = custom_ts
            .set_font_size(20.0)
            .set_weight(FontWeight::Bold)
            .set_color(Color::hex(0x0EA5E9));
        let h1: NodeId =
            EuvTypography::new("主标题 H1".to_string(), EuvTypographyVariant::H1, light_tok)
                .mount();
        let h2: NodeId = EuvTypography::new(
            "Section H2".to_string(),
            EuvTypographyVariant::H2,
            light_tok,
        )
        .mount();
        let h3: NodeId = EuvTypography::new(
            "Subsection H3".to_string(),
            EuvTypographyVariant::H3,
            light_tok,
        )
        .mount();
        let body: NodeId = EuvTypography::new(
            "正文内容".to_string(),
            EuvTypographyVariant::Body,
            light_tok,
        )
        .mount();
        let cap: NodeId = EuvTypography::new(
            "Caption note".to_string(),
            EuvTypographyVariant::Caption,
            light_tok,
        )
        .mount();
        let cus: NodeId = EuvTypography::new(
            String::new(),
            EuvTypographyVariant::Custom(custom_ts),
            light_tok,
        )
        .mount();
        *ids_m.borrow_mut() = vec![h1, h2, h3, body, cap, cus];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
        };
        view! {
            column {
                style: col_st
                { h1 }
                { h2 }
                { h3 }
                { body }
                { cap }
                { cus }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let sizes: Vec<f32> = app.get_scene().with_read(
        |tree: &SceneTree| {
            mounted
                .iter()
                .map(|nid: &NodeId| {
                    tree.get_node(*nid)
                        .unwrap()
                        .style_ref()
                        .get_text()
                        .get_font_size()
                })
                .collect()
        },
        Vec::new(),
    );
    assert!(sizes[0] >= sizes[1]);
    assert!(sizes[1] >= sizes[2]);
    assert!(sizes[2] >= sizes[3]);
    assert!(sizes[3] >= sizes[4]);
    assert!((sizes[5] - 20.0).abs() < 0.01);
    let light_h1_col: Color = cov_node_text_color(&app, mounted[0]);
    let light_cap_col: Color = cov_node_text_color(&app, mounted[4]);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_h1_col, cov_node_text_color(&app, mounted[0]));
    assert_ne!(light_cap_col, cov_node_text_color(&app, mounted[4]));
    assert_eq!(cov_node_text_color(&app, mounted[5]), Color::hex(0x0EA5E9));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_timeline_empty_cjk_and_live_theme_repaint() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let mut app: App = cov_app(640, 420);
    let _: NodeId = app.mount(move || {
        let empty_tl: NodeId = EuvTimeline::new(Vec::new(), light_tok).mount();
        let filled_tl: NodeId = EuvTimeline::new(
            vec![
                EuvTimelineItem::new(
                    "Build Started".to_string(),
                    "09:00".to_string(),
                    "Compiling workspace".to_string(),
                ),
                EuvTimelineItem::new(
                    "发布完成".to_string(),
                    "09:12".to_string(),
                    "全部节点上线".to_string(),
                ),
            ],
            light_tok,
        )
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { empty_tl }
                { filled_tl }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"Build Started".to_string()));
    assert!(texts.contains(&"发布完成".to_string()));
    assert!(texts.contains(&"全部节点上线".to_string()));
    let title_id: NodeId = cov_find_text(&app, "Build Started").unwrap();
    let light_fg: Color = cov_node_text_color(&app, title_id);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_fg, cov_node_text_color(&app, title_id));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_tree_pointer_expand_collapse_collapsed_default_keyboard_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let sel_collapsed: Signal<Option<String>> = Signal::new(None);
    let sel_expanded: Signal<Option<String>> = Signal::new(Some("docs".to_string()));
    let mut app: App = cov_app(640, 520);
    let _: NodeId = app.mount(move || {
        let tree_closed: NodeId = EuvTree::new(
            vec![EuvTreeNode::new(
                "src".to_string(),
                vec![
                    EuvTreeNode::new("lib.rs".to_string(), Vec::new()),
                    EuvTreeNode::new(
                        "核心".to_string(),
                        vec![EuvTreeNode::new("engine.rs".to_string(), Vec::new())],
                    ),
                ],
            )],
            tok,
        )
        .selected(sel_collapsed)
        .default_expanded(false)
        .mount();
        let tree_open: NodeId = EuvTree::new(
            vec![EuvTreeNode::new(
                "docs".to_string(),
                vec![EuvTreeNode::new("guide.md".to_string(), Vec::new())],
            )],
            tok,
        )
        .selected(sel_expanded)
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { tree_closed }
                { tree_open }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(cov_find_text(&app, "src").is_some());
    assert!(cov_find_text(&app, "lib.rs").is_none());
    assert!(cov_find_text(&app, "guide.md").is_some());
    let src_row: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "src").unwrap();
    cov_click_node(&mut app, src_row);
    assert_eq!(sel_collapsed.get_untracked(), Some("src".to_string()));
    assert!(cov_find_text(&app, "lib.rs").is_some());
    assert!(cov_find_text(&app, "engine.rs").is_none());
    let core_row: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "核心").unwrap();
    cov_click_node(&mut app, core_row);
    assert!(cov_find_text(&app, "engine.rs").is_some());
    cov_key(&mut app, KeyCode::Space);
    assert!(cov_find_text(&app, "engine.rs").is_none());
    cov_key(&mut app, KeyCode::Enter);
    assert!(cov_find_text(&app, "engine.rs").is_some());
    let leaf_row: NodeId = cov_find_a11y(&app, Some(A11yRole::Link), "lib.rs").unwrap();
    cov_click_node(&mut app, leaf_row);
    assert_eq!(sel_collapsed.get_untracked(), Some("lib.rs".to_string()));
    let docs_row: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "docs").unwrap();
    let light_sel_bg: Option<Color> = cov_node_bg(&app, docs_row);
    cov_click_node(&mut app, docs_row);
    assert!(cov_find_text(&app, "guide.md").is_none());
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let dark_sel_bg: Option<Color> = cov_node_bg(&app, docs_row);
    assert_ne!(light_sel_bg, dark_sel_bg);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_alert_all_tones_a11y_live_region_cjk_and_live_theme_repaint() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let mut app: App = cov_app(640, 560);
    let _: NodeId = app.mount(move || {
        let a_neu: NodeId = EuvAlert::new(
            "Info Notice".to_string(),
            "Standard info".to_string(),
            EuvTone::Neutral,
            light_tok,
        )
        .mount();
        let a_suc: NodeId = EuvAlert::new(
            "同步成功".to_string(),
            "数据已保存".to_string(),
            EuvTone::Success,
            light_tok,
        )
        .mount();
        let a_wrn: NodeId = EuvAlert::new(
            "Quota Warning".to_string(),
            "Near limit".to_string(),
            EuvTone::Warning,
            light_tok,
        )
        .mount();
        let a_err: NodeId = EuvAlert::new(
            "Critical Failure".to_string(),
            "Disk offline".to_string(),
            EuvTone::Destructive,
            light_tok,
        )
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { a_neu }
                { a_suc }
                { a_wrn }
                { a_err }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let info_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Alert), "Info Notice").unwrap();
    let err_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Alert), "Critical Failure").unwrap();
    let (info_reg, err_reg): (A11yLiveRegion, A11yLiveRegion) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let r1: A11yLiveRegion = tree
                .get_node(info_node)
                .unwrap()
                .a11y_props_ref()
                .unwrap()
                .get_live_region();
            let r2: A11yLiveRegion = tree
                .get_node(err_node)
                .unwrap()
                .a11y_props_ref()
                .unwrap()
                .get_live_region();
            (r1, r2)
        },
        (A11yLiveRegion::Off, A11yLiveRegion::Off),
    );
    assert_eq!(info_reg, A11yLiveRegion::Polite);
    assert_eq!(err_reg, A11yLiveRegion::Assertive);
    assert!(cov_visible_texts(&app).contains(&"同步成功".to_string()));
    let light_bg: Option<Color> = cov_node_bg(&app, info_node);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_bg, cov_node_bg(&app, info_node));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_progress_clamping_bounds_inf_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let p_neg: NodeId = EuvProgress::new(-0.75, light_tok).mount();
        let p_ninf: NodeId = EuvProgress::new(f32::NEG_INFINITY, light_tok).mount();
        let p_half: NodeId = EuvProgress::new(0.5, light_tok).mount();
        let p_over: NodeId = EuvProgress::new(1.75, light_tok).mount();
        let p_inf: NodeId = EuvProgress::new(f32::INFINITY, light_tok).mount();
        *ids_m.borrow_mut() = vec![p_neg, p_ninf, p_half, p_over, p_inf];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { p_neg }
                { p_ninf }
                { p_half }
                { p_over }
                { p_inf }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let labels: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            mounted
                .iter()
                .map(|nid: &NodeId| {
                    tree.get_node(*nid)
                        .unwrap()
                        .a11y_props_ref()
                        .unwrap()
                        .get_label()
                        .clone()
                })
                .collect()
        },
        Vec::new(),
    );
    assert_eq!(
        labels,
        vec![
            "0%".to_string(),
            "0%".to_string(),
            "50%".to_string(),
            "100%".to_string(),
            "100%".to_string(),
        ]
    );
    let light_dl_color: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let cb: CanvasDrawCallback = tree.get_node(mounted[3])?.canvas_callback()?;
            let mut dl: DisplayList = DisplayList::default();
            (cb.borrow_mut())(Rect::new(0.0, 0.0, 200.0, 8.0), &mut dl);
            dl.get_commands()
                .iter()
                .find_map(|cmd: &DrawCommand| match *cmd {
                    DrawCommand::FillRoundedRect { color, .. } => Some(color),
                    _ => None,
                })
        },
        None,
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark frame");
    let dark_dl_color: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let cb: CanvasDrawCallback = tree.get_node(mounted[3])?.canvas_callback()?;
            let mut dl: DisplayList = DisplayList::default();
            (cb.borrow_mut())(Rect::new(0.0, 0.0, 200.0, 8.0), &mut dl);
            dl.get_commands()
                .iter()
                .find_map(|cmd: &DrawCommand| match *cmd {
                    DrawCommand::FillRoundedRect { color, .. } => Some(color),
                    _ => None,
                })
        },
        None,
    );
    assert_ne!(light_dl_color, dark_dl_color);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_progress_nan_clamps_to_finite_draw_commands() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let node_m: Rc<Cell<NodeId>> = Rc::clone(&node_cell);
    let mut app: App = cov_app(640, 200);
    let _: NodeId = app.mount(move || {
        let p_nan: NodeId = EuvProgress::new(f32::NAN, tok).mount();
        node_m.set(p_nan);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { p_nan }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let pid: NodeId = node_cell.get();
    let all_finite: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let Some(cb) = tree.get_node(pid).and_then(SceneNode::canvas_callback) else {
                return false;
            };
            let mut dl: DisplayList = DisplayList::default();
            (cb.borrow_mut())(Rect::new(0.0, 0.0, 200.0, 8.0), &mut dl);
            !dl.get_commands().is_empty()
                && dl
                    .get_commands()
                    .iter()
                    .all(|cmd: &DrawCommand| match *cmd {
                        DrawCommand::PushClip(r) => {
                            r.get_x().is_finite()
                                && r.get_y().is_finite()
                                && r.get_width().is_finite()
                                && r.get_height().is_finite()
                        }
                        DrawCommand::FillRoundedRect { rect, .. } => {
                            rect.get_x().is_finite()
                                && rect.get_y().is_finite()
                                && rect.get_width().is_finite()
                                && rect.get_height().is_finite()
                        }
                        _ => true,
                    })
        },
        false,
    );
    assert!(
        all_finite,
        "EuvProgress(NaN) must emit only finite geometry"
    );
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_card_header_and_stat_card_cjk_empty_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 520);
    let _: NodeId = app.mount(move || {
        let body_txt: NodeId = view! {
            text { "卡片正文" }
        };
        let card_full: NodeId = EuvCard::new("概览卡片".to_string(), light_tok)
            .subtitle("副标题说明")
            .child(body_txt)
            .mount();
        let card_empty: NodeId = EuvCard::new(String::new(), light_tok).mount();
        let hdr_full: NodeId = EuvHeader::new(
            "控制面板".to_string(),
            "实时运行指标".to_string(),
            light_tok,
        )
        .mount();
        let hdr_no_sub: NodeId =
            EuvHeader::new("Minimal Header".to_string(), String::new(), light_tok).mount();
        let stat_full: NodeId = EuvStatCard::new(
            "延迟".to_string(),
            "12.4 ms".to_string(),
            "-8% vs yesterday".to_string(),
            light_tok,
        )
        .mount();
        let stat_no_cap: NodeId = EuvStatCard::new(
            "Errors".to_string(),
            "0".to_string(),
            String::new(),
            light_tok,
        )
        .mount();
        *ids_m.borrow_mut() = vec![
            card_full,
            card_empty,
            hdr_full,
            hdr_no_sub,
            stat_full,
            stat_no_cap,
        ];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { hdr_full }
                { hdr_no_sub }
                { card_full }
                { card_empty }
                { stat_full }
                { stat_no_cap }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"概览卡片".to_string()));
    assert!(texts.contains(&"副标题说明".to_string()));
    assert!(texts.contains(&"卡片正文".to_string()));
    assert!(texts.contains(&"12.4 ms".to_string()));
    assert!(texts.contains(&"-8% vs yesterday".to_string()));
    assert!(cov_find_a11y(&app, Some(A11yRole::Heading), "控制面板").is_some());
    let cap_txt_id: NodeId = cov_find_text(&app, "-8% vs yesterday").unwrap();
    let light_cap_fg: Color = cov_node_text_color(&app, cap_txt_id);
    let light_card_bg: Option<Color> = cov_node_bg(&app, mounted[0]);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("reactive stat card dark frame");
    let dark_cap_fg: Color = cov_node_text_color(&app, cap_txt_id);
    assert_ne!(light_cap_fg, dark_cap_fg);
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_card_bg, cov_node_bg(&app, mounted[0]));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_data_grid_sort_select_search_pagination_2d_wheel_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let filter_sig: Signal<String> = Signal::new(String::new());
    let sorts_sig: Signal<Vec<EuvDataGridSort>> = Signal::new(Vec::new());
    let sel_sig: Signal<Vec<usize>> = Signal::new(Vec::new());
    let page_sig: Signal<usize> = Signal::new(1);
    let mut rows: Vec<Vec<String>> = vec![
        vec![
            "Charlie".to_string(),
            "30".to_string(),
            "Tokyo".to_string(),
            "Core".to_string(),
            "Active".to_string(),
        ],
        vec![
            "Alpha".to_string(),
            "5".to_string(),
            "上海".to_string(),
            "UI".to_string(),
            "Active".to_string(),
        ],
        vec![
            "Bravo".to_string(),
            "100".to_string(),
            "London".to_string(),
            "Render".to_string(),
            "Idle".to_string(),
        ],
    ];
    for i in 3..12usize {
        rows.push(vec![
            format!("Row {i:02}"),
            format!("{}", i * 10),
            format!("Region {i}"),
            "Team".to_string(),
            "Ok".to_string(),
        ]);
    }
    let mut app: App = cov_app(520, 480);
    let _: NodeId = app.mount(move || {
        let grid: NodeId = EuvDataGrid::new(
            vec![
                EuvDataGridColumn::new("name".to_string(), "Name".to_string()).width(180.0),
                EuvDataGridColumn::new("score".to_string(), "Score".to_string())
                    .width(160.0)
                    .numeric(true),
                EuvDataGridColumn::new("city".to_string(), "City".to_string()).width(180.0),
                EuvDataGridColumn::new("team".to_string(), "Team".to_string()).width(160.0),
                EuvDataGridColumn::new("status".to_string(), "Status".to_string()).width(160.0),
            ],
            rows.clone(),
            tok,
        )
        .page_size(5)
        .filter(filter_sig)
        .sorts(sorts_sig)
        .selected_rows(sel_sig)
        .page(page_sig)
        .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: wrap_st
                { grid }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let sort_score: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Sort column Score").unwrap();
    cov_click_node(&mut app, sort_score);
    assert_eq!(sorts_sig.get_untracked().len(), 1);
    assert_eq!(
        sorts_sig.get_untracked()[0].get_direction(),
        EuvDataGridSortDir::Ascending
    );
    let sort_score_2: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Sort column Score").unwrap();
    cov_click_node(&mut app, sort_score_2);
    assert_eq!(
        sorts_sig.get_untracked()[0].get_direction(),
        EuvDataGridSortDir::Descending
    );
    let row0_chk: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Checkbox), "Select row", 0).unwrap();
    cov_click_node(&mut app, row0_chk);
    assert_eq!(sel_sig.get_untracked().len(), 1);
    let sel_all: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Checkbox), "Select all visible rows").unwrap();
    cov_click_node(&mut app, sel_all);
    assert_eq!(sel_sig.get_untracked().len(), 12);
    let clear_sel: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Clear").unwrap();
    cov_click_node(&mut app, clear_sel);
    assert!(sel_sig.get_untracked().is_empty());
    let scroll_frame: NodeId = app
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
        .expect("datagrid scroll frame");
    let scroll_pt: Point = cov_center(&app, scroll_frame);
    cov_scroll_at(&mut app, scroll_pt, 120.0, 40.0);
    assert!(cov_scroll_offset(&app, scroll_frame).get_x() > 0.0);
    let next_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Next").unwrap();
    cov_click_node(&mut app, next_btn);
    assert_eq!(page_sig.get_untracked(), 2);
    let search_inp: NodeId =
        cov_find_a11y(&app, Some(A11yRole::TextInput), "Filter rows...").unwrap();
    cov_click_node(&mut app, search_inp);
    cov_text(&mut app, "上海");
    assert!(cov_find_text(&app, "Alpha").is_some());
    assert!(cov_find_text(&app, "Charlie").is_none());
    cov_text(&mut app, "不存在");
    assert!(cov_visible_texts(&app).contains(&"No matching rows".to_string()));
    let region: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Region), "Interactive data grid").unwrap();
    let light_bg: Option<Color> = cov_node_bg(&app, region);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_bg, cov_node_bg(&app, region));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_kanban_board_card_click_move_wip_limit_empty_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let cols_sig: Signal<Vec<EuvKanbanColumn>> = Signal::new(vec![
        EuvKanbanColumn::new("todo".to_string(), "Backlog".to_string())
            .wip_limit(Some(1))
            .card(
                EuvKanbanCard::new("c1".to_string(), "修复渲染".to_string())
                    .description("Check frame pacing")
                    .priority(EuvKanbanPriority::Urgent)
                    .assignee("Alice Chen")
                    .tags(vec!["bug".to_string()]),
            )
            .card(
                EuvKanbanCard::new("c2".to_string(), "Write docs".to_string())
                    .priority(EuvKanbanPriority::Low),
            ),
        EuvKanbanColumn::new("doing".to_string(), "In Progress".to_string())
            .wip_limit(Some(2))
            .card(
                EuvKanbanCard::new("c3".to_string(), "Optimize layout".to_string())
                    .priority(EuvKanbanPriority::High),
            ),
        EuvKanbanColumn::new("done".to_string(), "Done".to_string()),
    ]);
    let sel_sig: Signal<Option<String>> = Signal::new(None);
    let selected_log: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let selected_log_c: Rc<RefCell<String>> = Rc::clone(&selected_log);
    let moved_log: Rc<RefCell<Vec<(String, usize, usize)>>> = Rc::new(RefCell::new(Vec::new()));
    let moved_log_c: Rc<RefCell<Vec<(String, usize, usize)>>> = Rc::clone(&moved_log);
    let mut app: App = cov_app(1120, 640);
    let _: NodeId = app.mount(move || {
        let board: NodeId = EuvKanbanBoard::new(cols_sig, tok)
            .selected_card(sel_sig)
            .on_select(move |id: &str| {
                *selected_log_c.borrow_mut() = id.to_string();
            })
            .on_move(move |id: &str, from: usize, to: usize| {
                moved_log_c.borrow_mut().push((id.to_string(), from, to));
            })
            .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { board }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let init_texts: Vec<String> = cov_visible_texts(&app);
    assert!(init_texts.contains(&"2/1".to_string()));
    assert!(init_texts.contains(&"No cards in column".to_string()));
    assert!(EuvKanbanBoard::is_over_wip(&cols_sig.get_untracked()[0]));
    let card_1: NodeId = cov_find_a11y(&app, Some(A11yRole::ListItem), "修复渲染").unwrap();
    cov_click_node(&mut app, card_1);
    assert_eq!(sel_sig.get_untracked(), Some("c1".to_string()));
    assert_eq!(selected_log.borrow().as_str(), "c1");
    let next_btn: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Next ->", 0).unwrap();
    cov_click_node(&mut app, next_btn);
    assert_eq!(moved_log.borrow().as_slice(), &[("c1".to_string(), 0, 1)]);
    assert_eq!(cols_sig.get_untracked()[0].get_cards().len(), 1);
    assert_eq!(cols_sig.get_untracked()[1].get_cards().len(), 2);
    assert!(!EuvKanbanBoard::is_over_wip(&cols_sig.get_untracked()[0]));
    let prev_btn_in_col1: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "<- Prev", 1).unwrap();
    cov_click_node(&mut app, prev_btn_in_col1);
    assert_eq!(cols_sig.get_untracked()[0].get_cards().len(), 2);
    let col_backlog: NodeId = cov_find_a11y(&app, Some(A11yRole::List), "Backlog").unwrap();
    let light_col_bg: Option<Color> = cov_node_bg(&app, col_backlog);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    let col_backlog_dark: NodeId = cov_find_a11y(&app, Some(A11yRole::List), "Backlog").unwrap();
    assert_ne!(light_col_bg, cov_node_bg(&app, col_backlog_dark));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_property_inspector_group_collapse_expand_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let open_t: Signal<bool> = Signal::new(true);
    let open_m: Signal<bool> = Signal::new(false);
    let visible_sig: Signal<bool> = Signal::new(true);
    let count_sig: Signal<i64> = Signal::new(4);
    let rough_sig: Signal<f32> = Signal::new(0.5);
    let name_sig: Signal<String> = Signal::new("Mesh01".to_string());
    let blend_sig: Signal<usize> = Signal::new(0);
    let tint_sig: Signal<Color> = Signal::new(Color::hex(0x2563EB));
    let mut app: App = cov_app(640, 760);
    let _: NodeId = app.mount(move || {
        let mut insp: EuvPropertyInspector = EuvPropertyInspector::new(
            vec![
                EuvPropertyGroup::new("Transform".to_string())
                    .open_signal(open_t)
                    .field(EuvPropertyField::bool_field("Visible", visible_sig))
                    .field(EuvPropertyField::number_field(
                        "LOD",
                        count_sig,
                        Some(0),
                        Some(8),
                        1,
                    ))
                    .field(EuvPropertyField::read_only("Node ID", "mesh_001")),
                EuvPropertyGroup::new("材质属性".to_string())
                    .collapsed(true)
                    .open_signal(open_m)
                    .field(EuvPropertyField::slider_field(
                        "Roughness",
                        rough_sig,
                        0.0,
                        1.0,
                        "%",
                    ))
                    .field(EuvPropertyField::text_field(
                        "Label",
                        name_sig,
                        "Material name",
                    ))
                    .field(EuvPropertyField::enum_field(
                        "Blend",
                        vec!["Opaque".to_string(), "Alpha".to_string()],
                        blend_sig,
                    ))
                    .field(EuvPropertyField::color_field(
                        "Tint",
                        tint_sig,
                        vec![Color::hex(0x2563EB), Color::hex(0xEF4444)],
                    )),
            ],
            tok,
        );
        let _: &mut EuvPropertyInspector = insp.set_title("Scene Inspector".to_string());
        let insp_node: NodeId = insp.mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { insp_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(cov_find_text(&app, "mesh_001").is_some());
    assert!(cov_find_text(&app, "Roughness").is_none());
    let tog_0: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Toggle property group", 0).unwrap();
    cov_click_node(&mut app, tog_0);
    assert!(!open_t.get_untracked());
    assert!(cov_find_text(&app, "mesh_001").is_none());
    let tog_1: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Toggle property group", 1).unwrap();
    cov_click_node(&mut app, tog_1);
    assert!(open_m.get_untracked());
    assert!(cov_find_text(&app, "Roughness").is_some());
    let expand_all: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Expand All").unwrap();
    cov_click_node(&mut app, expand_all);
    assert!(open_t.get_untracked() && open_m.get_untracked());
    assert!(cov_find_text(&app, "mesh_001").is_some());
    let collapse_all: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Collapse All").unwrap();
    cov_click_node(&mut app, collapse_all);
    assert!(!open_t.get_untracked() && !open_m.get_untracked());
    let region: NodeId = cov_find_a11y(&app, Some(A11yRole::Region), "Scene Inspector").unwrap();
    let light_bg: Option<Color> = cov_node_bg(&app, region);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_bg, cov_node_bg(&app, region));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_tour_next_prev_skip_finish_escape_and_overlay_stack() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open: Signal<bool> = Signal::new(true);
    let step: Signal<usize> = Signal::new(0);
    let finished: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let finished_c: Rc<Cell<usize>> = Rc::clone(&finished);
    let mut app: App = cov_app(720, 480);
    let _: NodeId = app.mount(move || {
        let tour: NodeId = EuvTour::new(
            open,
            step,
            vec![
                EuvTourStep::new("Welcome".to_string(), "Step one guide".to_string())
                    .target_label("Toolbar"),
                EuvTourStep::new("工作区".to_string(), "第二步说明".to_string())
                    .target_label("Canvas"),
                EuvTourStep::new("Ready".to_string(), "All set".to_string()),
            ],
            tok,
        )
        .on_finish(move || {
            finished_c.set(finished_c.get() + 1);
        })
        .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: wrap_st
                { tour }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert_eq!(EuvOverlayStack::active_count(), 1);
    assert!(cov_visible_texts(&app).contains(&"Step 1 / 3".to_string()));
    let next_1: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Next").unwrap();
    cov_click_node(&mut app, next_1);
    assert_eq!(step.get_untracked(), 1);
    assert!(cov_visible_texts(&app).contains(&"工作区".to_string()));
    let prev_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Previous").unwrap();
    cov_click_node(&mut app, prev_btn);
    assert_eq!(step.get_untracked(), 0);
    let next_2: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Next").unwrap();
    cov_click_node(&mut app, next_2);
    let next_3: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Next").unwrap();
    cov_click_node(&mut app, next_3);
    assert_eq!(step.get_untracked(), 2);
    let finish_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Finish").unwrap();
    cov_click_node(&mut app, finish_btn);
    assert!(!open.get_untracked());
    assert_eq!(finished.get(), 1);
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let _: bool = step.set(0);
    let _: bool = open.set(true);
    let _: FrameStats = app.step_frame().expect("reopen for skip");
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let skip_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Skip").unwrap();
    cov_click_node(&mut app, skip_btn);
    assert!(!open.get_untracked());
    assert_eq!(finished.get(), 1);
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let _: bool = open.set(true);
    let _: FrameStats = app.step_frame().expect("reopen for escape");
    let dialog_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Dialog), "Guided Tour").unwrap();
    cov_click_node(&mut app, dialog_node);
    cov_key(&mut app, KeyCode::Escape);
    assert!(!open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_notification_center_unread_filter_select_empty_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let entries: Signal<Vec<EuvNotificationEntry>> = Signal::new(vec![
        EuvNotificationEntry::new(
            "n1".to_string(),
            "部署完成".to_string(),
            "生产集群已更新".to_string(),
        )
        .timestamp("2m ago")
        .tone(EuvTone::Success),
        EuvNotificationEntry::new(
            "n2".to_string(),
            "Build Failed".to_string(),
            "Unit test failed".to_string(),
        )
        .tone(EuvTone::Destructive),
        EuvNotificationEntry::new(
            "n3".to_string(),
            "Old Alert".to_string(),
            "Already read".to_string(),
        )
        .read(true),
    ]);
    let unread_only: Signal<bool> = Signal::new(false);
    let picked: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let picked_c: Rc<RefCell<String>> = Rc::clone(&picked);
    let mut app: App = cov_app(680, 620);
    let _: NodeId = app.mount(move || {
        let nc: NodeId = EuvNotificationCenter::new(entries, tok)
            .unread_only(unread_only)
            .on_select(move |entry: &EuvNotificationEntry| {
                *picked_c.borrow_mut() = entry.get_id().clone();
            })
            .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { nc }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(cov_visible_texts(&app).contains(&"2 unread".to_string()));
    let btn_unread: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Unread").unwrap();
    cov_click_node(&mut app, btn_unread);
    assert!(unread_only.get_untracked());
    assert!(cov_find_text(&app, "Old Alert").is_none());
    assert!(cov_find_text(&app, "部署完成").is_some());
    let first_body_txt: NodeId = cov_find_text(&app, "生产集群已更新").unwrap();
    cov_click_node(&mut app, first_body_txt);
    assert_eq!(picked.borrow().as_str(), "n1");
    assert!(cov_visible_texts(&app).contains(&"1 unread".to_string()));
    let mark_all: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Mark all read").unwrap();
    cov_click_node(&mut app, mark_all);
    assert!(cov_visible_texts(&app).contains(&"0 unread".to_string()));
    assert!(cov_visible_texts(&app).contains(&"All caught up".to_string()));
    let btn_all: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "All").unwrap();
    cov_click_node(&mut app, btn_all);
    assert!(!unread_only.get_untracked());
    let dismiss_first: NodeId =
        cov_find_a11y_nth(&app, Some(A11yRole::Button), "Dismiss", 0).unwrap();
    cov_click_node(&mut app, dismiss_first);
    assert_eq!(entries.get_untracked().len(), 2);
    let region: NodeId = cov_find_a11y(&app, Some(A11yRole::Region), "Notifications").unwrap();
    let light_bg: Option<Color> = cov_node_bg(&app, region);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_bg, cov_node_bg(&app, region));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_result_all_statuses_actions_and_empty_state_action_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let pri_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let pri_c: Rc<Cell<usize>> = Rc::clone(&pri_hits);
    let sec_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let sec_c: Rc<Cell<usize>> = Rc::clone(&sec_hits);
    let cta_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let cta_c: Rc<Cell<usize>> = Rc::clone(&cta_hits);
    let mut app: App = cov_app(720, 960);
    let _: NodeId = app.mount(move || {
        let btn_pri: NodeId = EuvButton::new("Retry Now".to_string(), tok)
            .on_click(move |_: &Event| {
                pri_c.set(pri_c.get() + 1);
            })
            .mount();
        let btn_sec: NodeId = EuvButton::new("View Logs".to_string(), tok)
            .outline()
            .on_click(move |_: &Event| {
                sec_c.set(sec_c.get() + 1);
            })
            .mount();
        let mut r_ok: EuvResult = EuvResult::new(
            EuvResultStatus::Success,
            "Payment Approved".to_string(),
            tok,
        )
        .primary_action(btn_pri)
        .secondary_action(btn_sec);
        let _: &mut EuvResult = r_ok.set_subtitle("Receipt sent".to_string());
        let r_info: NodeId =
            EuvResult::new(EuvResultStatus::Info, "Queued".to_string(), tok).mount();
        let r_warn: NodeId =
            EuvResult::new(EuvResultStatus::Warning, "Partial Sync".to_string(), tok).mount();
        let r_err: NodeId =
            EuvResult::new(EuvResultStatus::Error, "操作失败".to_string(), tok).mount();
        let cta_btn: NodeId = EuvButton::new("Create Project".to_string(), tok)
            .on_click(move |_: &Event| {
                cta_c.set(cta_c.get() + 1);
            })
            .mount();
        let mut es: EuvEmptyState = EuvEmptyState::new("暂无项目".to_string(), tok).action(cta_btn);
        let _: &mut EuvEmptyState = es
            .set_description("点击下方按钮创建".to_string())
            .set_icon(Some(EuvIconName::Search));
        let es_node: NodeId = es.mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { r_ok.mount() }
                { r_info }
                { r_warn }
                { r_err }
                { es_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let pal: ThemePalette = tok.get_palette();
    assert_ne!(
        EuvResult::status_surface(EuvResultStatus::Success, pal).get_bg(),
        EuvResult::status_surface(EuvResultStatus::Error, pal).get_bg()
    );
    assert_ne!(
        EuvResult::status_surface(EuvResultStatus::Info, pal).get_bg(),
        EuvResult::status_surface(EuvResultStatus::Warning, pal).get_bg()
    );
    assert!(cov_find_a11y(&app, Some(A11yRole::Alert), "Payment Approved").is_some());
    assert!(cov_find_a11y(&app, Some(A11yRole::Alert), "操作失败").is_some());
    let b_pri: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Retry Now").unwrap();
    let b_sec: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "View Logs").unwrap();
    let b_cta: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Create Project").unwrap();
    cov_click_node(&mut app, b_pri);
    cov_click_node(&mut app, b_sec);
    cov_click_node(&mut app, b_cta);
    assert_eq!(pri_hits.get(), 1);
    assert_eq!(sec_hits.get(), 1);
    assert_eq!(cta_hits.get(), 1);
    let es_region: NodeId = cov_find_a11y(&app, Some(A11yRole::Region), "暂无项目").unwrap();
    let light_es_bg: Option<Color> = cov_node_bg(&app, es_region);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_es_bg, cov_node_bg(&app, es_region));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_data_table_live_theme_sort_filter_select_and_cjk() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let filter_sig: Signal<String> = Signal::new(String::new());
    let sort_asc: Signal<bool> = Signal::new(true);
    let sel_row: Signal<Option<usize>> = Signal::new(None);
    let mut app: App = cov_app(680, 460);
    let _: NodeId = app.mount(move || {
        let dt: NodeId = EuvDataTable::new(
            vec!["Service".to_string(), "Region".to_string()],
            vec![
                vec!["星尘网关".to_string(), "上海".to_string()],
                vec!["Alpha API".to_string(), "Tokyo".to_string()],
                vec!["Zeta Worker".to_string(), "北京".to_string()],
            ],
            tok,
        )
        .filter(filter_sig)
        .sort_ascending(sort_asc)
        .selected_row(sel_row)
        .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { dt }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let sort_btn: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Toggle Sort (A-Z / Z-A)").unwrap();
    cov_click_node(&mut app, sort_btn);
    assert!(!sort_asc.get_untracked());
    let cjk_cell: NodeId = cov_find_text(&app, "星尘网关").unwrap();
    cov_click_node(&mut app, cjk_cell);
    assert_eq!(sel_row.get_untracked(), Some(0));
    let hdr_txt: NodeId = cov_find_text(&app, "Service").unwrap();
    let light_hdr_fg: Color = cov_node_text_color(&app, hdr_txt);
    let light_sel_fg: Color = cov_node_text_color(&app, cjk_cell);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_hdr_fg, cov_node_text_color(&app, hdr_txt));
    assert_ne!(light_sel_fg, cov_node_text_color(&app, cjk_cell));
    let filter_inp: NodeId =
        cov_find_a11y(&app, Some(A11yRole::TextInput), "Filter table rows...").unwrap();
    cov_click_node(&mut app, filter_inp);
    cov_text(&mut app, "上海");
    assert!(cov_find_text(&app, "星尘网关").is_some());
    assert!(cov_find_text(&app, "Alpha API").is_none());
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_item_marker_attachment_bubble_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let item_clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let item_clicks_c: Rc<Cell<usize>> = Rc::clone(&item_clicks);
    let att_vis: Signal<bool> = Signal::new(true);
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(680, 680);
    let _: NodeId = app.mount(move || {
        let item_node: NodeId = EuvItem::new("GPU Pipeline".to_string(), light_tok)
            .leading("GP")
            .description("Shader compiler settings")
            .trailing("v2.4")
            .on_click(move |_: &Event| {
                item_clicks_c.set(item_clicks_c.get() + 1);
            })
            .mount();
        let m_neu: NodeId = EuvMarker::new(
            "01".to_string(),
            "Neutral".to_string(),
            EuvTone::Neutral,
            light_tok,
        )
        .mount();
        let m_pri: NodeId = EuvMarker::new(
            "02".to_string(),
            "Primary".to_string(),
            EuvTone::Primary,
            light_tok,
        )
        .mount();
        let m_suc: NodeId = EuvMarker::new(
            "03".to_string(),
            "正常".to_string(),
            EuvTone::Success,
            light_tok,
        )
        .mount();
        let m_wrn: NodeId = EuvMarker::new(
            "04".to_string(),
            "Warning".to_string(),
            EuvTone::Warning,
            light_tok,
        )
        .mount();
        let m_err: NodeId = EuvMarker::new(
            "05".to_string(),
            "Critical".to_string(),
            EuvTone::Destructive,
            light_tok,
        )
        .mount();
        let att_node: NodeId = EuvAttachment::new(
            "ultra_long_architecture_report_2026_中文附件名称_final_revision_09.tar.gz".to_string(),
            "18.4 MB".to_string(),
            att_vis,
            light_tok,
        )
        .mount();
        let bub_in: NodeId = EuvBubble::new(
            "助手".to_string(),
            "你好，渲染管线已就绪。".to_string(),
            light_tok,
        )
        .timestamp("14:30")
        .outgoing(false)
        .mount();
        let bub_out: NodeId = EuvBubble::new(
            "开发者".to_string(),
            "收到，开始压测。".to_string(),
            light_tok,
        )
        .timestamp("14:31")
        .outgoing(true)
        .mount();
        *ids_m.borrow_mut() = vec![
            item_node, m_neu, m_pri, m_suc, m_wrn, m_err, att_node, bub_in, bub_out,
        ];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { item_node }
                { m_neu }
                { m_pri }
                { m_suc }
                { m_wrn }
                { m_err }
                { att_node }
                { bub_in }
                { bub_out }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    cov_click_node(&mut app, mounted[0]);
    assert_eq!(item_clicks.get(), 1);
    let (in_just, out_just): (JustifyContent, JustifyContent) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(mounted[7])
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_justify_content(),
                tree.get_node(mounted[8])
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_justify_content(),
            )
        },
        (JustifyContent::Start, JustifyContent::Start),
    );
    assert_eq!(in_just, JustifyContent::Start);
    assert_eq!(out_just, JustifyContent::End);
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"助手 · 14:30".to_string()));
    assert!(texts.contains(&"开发者 · 14:31".to_string()));
    assert!(texts.contains(&"正常".to_string()));
    let light_att_bg: Option<Color> = cov_node_bg(&app, mounted[6]);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_att_bg, cov_node_bg(&app, mounted[6]));
    let rm_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Remove").unwrap();
    cov_click_node(&mut app, rm_btn);
    assert!(!att_vis.get_untracked());
    assert!(cov_find_text(&app, "18.4 MB").is_none());
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_trace_empty_overlapping_and_live_theme_repaint() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 420);
    let _: NodeId = app.mount(move || {
        let t_empty: NodeId =
            EuvTrace::new("Empty Trace".to_string(), Vec::new(), light_tok).mount();
        let t_overlap: NodeId = EuvTrace::new(
            "Frame Waterfall".to_string(),
            vec![
                EuvTraceSpan::new("layout".to_string(), 1.25, -0.2, 0.65, EuvTone::Primary),
                EuvTraceSpan::new("paint".to_string(), 2.50, 0.25, 0.90, EuvTone::Warning),
                EuvTraceSpan::new("着色器".to_string(), 0.80, 0.85, 0.50, EuvTone::Destructive),
            ],
            light_tok,
        )
        .mount();
        *ids_m.borrow_mut() = vec![t_empty, t_overlap];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { t_empty }
                { t_overlap }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"Empty Trace".to_string()));
    assert!(texts.contains(&"Frame Waterfall".to_string()));
    assert!(texts.contains(&"1.25ms".to_string()));
    assert!(texts.contains(&"着色器".to_string()));
    let light_bg: Option<Color> = cov_node_bg(&app, mounted[1]);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_bg, cov_node_bg(&app, mounted[1]));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_trace_nan_span_produces_finite_layout_bounds() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let tr: NodeId = EuvTrace::new(
            "NaN Guard".to_string(),
            vec![EuvTraceSpan::new(
                "broken_span".to_string(),
                f32::NAN,
                f32::NAN,
                f32::NAN,
                EuvTone::Warning,
            )],
            tok,
        )
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { tr }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let all_styles_and_bounds_finite: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            cov_visible_nodes(tree).into_iter().all(|nid: NodeId| {
                let bounds_ok: bool = tree.node_screen_bounds(nid).is_some_and(|r: Rect| {
                    r.get_x().is_finite()
                        && r.get_y().is_finite()
                        && r.get_width().is_finite()
                        && r.get_height().is_finite()
                });
                let width_ok: bool = tree.get_node(nid).is_some_and(|n: &SceneNode| {
                    match n.style_ref().get_layout().get_width() {
                        Length::Number(v) | Length::Percent(v) => v.is_finite(),
                        _ => true,
                    }
                });
                bounds_ok && width_ok
            })
        },
        false,
    );
    assert!(
        all_styles_and_bounds_finite,
        "EuvTrace NaN offset/width must not propagate NaN lengths into SceneNode styles"
    );
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_file_explorer_wheel_scroll_toggle_filter_empty_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let mut src_children: Vec<EuvFileTreeNode> =
        vec![EuvFileTreeNode::file("src/文档.md", "文档.md")];
    for i in 0..24usize {
        src_children.push(EuvFileTreeNode::file(
            format!("src/mod_{i:02}.rs"),
            format!("mod_{i:02}.rs"),
        ));
    }
    let tree_nodes: Vec<EuvFileTreeNode> = vec![
        EuvFileTreeNode::dir("src", "src", src_children),
        EuvFileTreeNode::file("Cargo.toml", "Cargo.toml"),
    ];
    let expanded: Signal<BTreeSet<String>> = Signal::new(BTreeSet::from(["src".to_string()]));
    let selected: Signal<String> = Signal::new(String::new());
    let query: Signal<String> = Signal::new(String::new());
    let picked: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let picked_c: Rc<RefCell<String>> = Rc::clone(&picked);
    let toggled: Rc<RefCell<Vec<(String, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let toggled_c: Rc<RefCell<Vec<(String, bool)>>> = Rc::clone(&toggled);
    let exp_root: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let exp_root_m: Rc<Cell<NodeId>> = Rc::clone(&exp_root);
    let mut app: App = cov_app(640, 600);
    let _: NodeId = app.mount(move || {
        let filled: NodeId = EuvFileExplorer::new(tree_nodes.clone(), tok)
            .title("WORKSPACE")
            .expanded_dirs(expanded)
            .selected_path(selected)
            .filter_query(query)
            .show_filter(true)
            .show_toolbar(true)
            .max_height(120.0)
            .on_select(move |p: &str| {
                *picked_c.borrow_mut() = p.to_string();
            })
            .on_toggle_dir(move |p: &str, open_now: bool| {
                toggled_c.borrow_mut().push((p.to_string(), open_now));
            })
            .mount();
        exp_root_m.set(filled);
        let empty_exp: NodeId = EuvFileExplorer::new(Vec::new(), tok)
            .title("EMPTY")
            .show_filter(false)
            .show_toolbar(false)
            .max_height(80.0)
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { filled }
                { empty_exp }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"0 folders · 0 files".to_string()));
    assert!(texts.contains(&"No matching files".to_string()));
    let scroll_vp: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                cov_visible_nodes(tree).into_iter().find(|&nid: &NodeId| {
                    tree.get_node(nid).is_some_and(|n: &SceneNode| {
                        n.style_ref().get_layout().get_overflow() == Overflow::Scroll
                            && !matches!(n.get_kind(), NodeKind::Input(_))
                            && tree
                                .node_screen_bounds(nid)
                                .is_some_and(|r: Rect| (r.get_height() - 120.0).abs() < 1.0)
                    })
                })
            },
            None,
        )
        .expect("explorer scroll viewport");
    let vp_pt: Point = cov_center(&app, scroll_vp);
    cov_scroll_at(&mut app, vp_pt, 0.0, 220.0);
    assert!(cov_scroll_offset(&app, scroll_vp).get_y() > 0.0);
    cov_scroll_at(&mut app, vp_pt, 0.0, -300.0);
    let doc_row: NodeId = cov_find_text(&app, "文档.md").unwrap();
    cov_click_node(&mut app, doc_row);
    assert_eq!(selected.get_untracked(), "src/文档.md");
    assert_eq!(picked.borrow().as_str(), "src/文档.md");
    cov_key(&mut app, KeyCode::ArrowDown);
    cov_key(&mut app, KeyCode::ArrowUp);
    let src_dir: NodeId = cov_find_text(&app, "src").unwrap();
    cov_click_node(&mut app, src_dir);
    assert!(!expanded.get_untracked().contains("src"));
    assert_eq!(toggled.borrow().as_slice(), &[("src".to_string(), false)]);
    let expand_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Expand All").unwrap();
    cov_click_node(&mut app, expand_btn);
    assert!(expanded.get_untracked().contains("src"));
    let collapse_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Collapse All").unwrap();
    cov_click_node(&mut app, collapse_btn);
    assert!(expanded.get_untracked().is_empty());
    let filter_inp: NodeId =
        cov_find_a11y(&app, Some(A11yRole::TextInput), "Filter files...").unwrap();
    cov_click_node(&mut app, filter_inp);
    cov_text(&mut app, "文档");
    assert!(cov_find_text(&app, "文档.md").is_some());
    assert!(cov_find_text(&app, "Cargo.toml").is_none());
    let light_root_bg: Option<Color> = cov_node_bg(&app, exp_root.get());
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_root_bg, cov_node_bg(&app, exp_root.get()));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}
