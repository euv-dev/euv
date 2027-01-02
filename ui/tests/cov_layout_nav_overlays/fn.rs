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
fn cov_divider_action_row_action_bar_and_toolbar_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let clicks_c: Rc<Cell<usize>> = Rc::clone(&clicks);
    let mut app: App = cov_app(960, 480);
    let _: NodeId = app.mount(move || {
        let div_h: NodeId = EuvDivider::horizontal(light_tok).mount();
        let div_v: NodeId = EuvDivider::vertical(light_tok).mount();
        let v_box_st: Style = style! {
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(32.0))
        };
        let v_wrap: NodeId = view! {
            row {
                style: v_box_st
                { div_v }
            }
        };
        let b1: NodeId = EuvButton::new("Save".to_string(), light_tok)
            .on_click(move |_: &Event| {
                clicks_c.set(clicks_c.get() + 1);
            })
            .mount();
        let b2: NodeId = EuvButton::new("Export".to_string(), light_tok)
            .outline()
            .mount();
        let b3: NodeId = EuvButton::new("Share".to_string(), light_tok)
            .outline()
            .mount();
        let action_row: NodeId = EuvActionRow::new().child(b1).child(b2).child(b3).mount();
        let ab_lead: NodeId = view! { text { "3 items" } };
        let ab_trail: NodeId = EuvButton::new("Apply".to_string(), light_tok)
            .small()
            .mount();
        let action_bar: NodeId = EuvActionBar::new(light_tok)
            .leading_item(ab_lead)
            .trailing_item(ab_trail)
            .surface(true)
            .mount();
        let tb_l: NodeId = view! { text { "Left Tool" } };
        let tb_c: NodeId = view! { text { "Center Tool" } };
        let tb_r: NodeId = view! { text { "Right Tool" } };
        let mut tb: EuvToolbar = EuvToolbar::new(light_tok)
            .left_item(tb_l)
            .center_item(tb_c)
            .right_item(tb_r)
            .surface(true)
            .gap(SPACE_SM);
        let _: &mut EuvToolbar = tb.set_sticky(true);
        let toolbar: NodeId = tb.mount();
        *ids_m.borrow_mut() = vec![div_h, div_v, action_bar, toolbar];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { toolbar }
                { div_h }
                { v_wrap }
                { action_row }
                { action_bar }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    assert!(cov_bounds(&app, mounted[0]).get_width() > 200.0);
    assert!(cov_bounds(&app, mounted[0]).get_height() <= 2.0);
    assert!(cov_bounds(&app, mounted[1]).get_width() <= 2.0);
    assert!(cov_bounds(&app, mounted[1]).get_height() >= 30.0);
    let save_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Save").unwrap();
    cov_click_node(&mut app, save_btn);
    assert_eq!(clicks.get(), 1);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 360, 480, 1.0));
    let _: FrameStats = app.step_frame().expect("compact resize frame");
    let light_div_bg: Option<Color> = cov_node_bg(&app, mounted[0]);
    let light_ab_bg: Option<Color> = cov_node_bg(&app, mounted[2]);
    let light_tb_bg: Option<Color> = cov_node_bg(&app, mounted[3]);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("reactive dark frame");
    assert_ne!(light_ab_bg, cov_node_bg(&app, mounted[2]));
    assert_ne!(light_tb_bg, cov_node_bg(&app, mounted[3]));
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_div_bg, cov_node_bg(&app, mounted[0]));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_affix_and_back_to_top_real_scroll_pin_unpin_and_reset() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let scroll_y: Signal<f32> = Signal::new(0.0);
    let pinned_sig: Signal<bool> = Signal::new(false);
    let scroll_node_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroll_node_m: Rc<Cell<NodeId>> = Rc::clone(&scroll_node_cell);
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let mut scroll_id: NodeId = NodeId::default();
        let mut tall_rows: Vec<NodeId> = Vec::new();
        for i in 0..24usize {
            let row_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(40.0))
                Flex::Shrink(FlexFactor::None)
            };
            let label_s: String = format!("Scroll row {i}");
            tall_rows.push(view! {
                row {
                    style: row_st
                    text { { label_s } }
                }
            });
        }
        let sc_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(220.0))
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Scroll)
        };
        let sc_node: NodeId = view! {
            scroll {
                node_ref: scroll_id
                style: sc_st
                ..tall_rows
            }
        };
        let weak_scene: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_scroll(scroll_id, move |_: &Event| {
            let y_now: f32 = weak_scene.with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id)
                        .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                        .unwrap_or(0.0)
                },
                0.0,
            );
            let _: bool = scroll_y.set_if_changed(y_now);
        });
        scroll_node_m.set(scroll_id);
        let banner: NodeId = view! { text { "Sticky Filter Bar" } };
        let mut af: EuvAffix = EuvAffix::new(banner, tok)
            .scroll_offset(scroll_y)
            .pinned(pinned_sig);
        let _: &mut EuvAffix = af.set_offset_top(60.0);
        let affix_node: NodeId = af.mount();
        let btt_node: NodeId = EuvBackToTop::new(scroll_y, tok)
            .target_scroll_node(scroll_id)
            .threshold_px(100.0)
            .mount();
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: root_st
                { affix_node }
                { sc_node }
                { btt_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(!pinned_sig.get_untracked());
    assert!(cov_find_a11y(&app, Some(A11yRole::Button), "Back to top").is_none());
    let sc_id: NodeId = scroll_node_cell.get();
    let sc_pt: Point = cov_center(&app, sc_id);
    cov_scroll_at(&mut app, sc_pt, 0.0, 180.0);
    assert!(scroll_y.get_untracked() >= 100.0);
    assert!(pinned_sig.get_untracked());
    let btt_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Back to top").unwrap();
    cov_click_node(&mut app, btt_btn);
    assert_eq!(scroll_y.get_untracked(), 0.0);
    assert_eq!(cov_scroll_offset(&app, sc_id).get_y(), 0.0);
    assert!(!pinned_sig.get_untracked());
    assert!(cov_find_a11y(&app, Some(A11yRole::Button), "Back to top").is_none());
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_anchor_nav_click_callback_cjk_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let active_id: Signal<String> = Signal::new("intro".to_string());
    let jumped: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let jumped_c: Rc<RefCell<String>> = Rc::clone(&jumped);
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let nav: NodeId = EuvAnchorNav::new(
            vec![
                EuvAnchorItem::new("intro".to_string(), "Introduction".to_string()),
                EuvAnchorItem::new("arch".to_string(), "系统架构".to_string()).depth(1),
                EuvAnchorItem::new("api".to_string(), "API Reference".to_string()).depth(2),
            ],
            active_id,
            tok,
        )
        .on_select(move |slug: &str| {
            *jumped_c.borrow_mut() = slug.to_string();
        })
        .mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_st
                { nav }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let arch_link: NodeId = cov_find_a11y(&app, Some(A11yRole::Link), "系统架构").unwrap();
    cov_click_node(&mut app, arch_link);
    assert_eq!(active_id.get_untracked(), "arch");
    assert_eq!(jumped.borrow().as_str(), "arch");
    let nav_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Navigation), "On This Page").unwrap();
    let light_bg: Option<Color> = cov_node_bg(&app, nav_node);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_bg, cov_node_bg(&app, nav_node));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_game_viewport_frame_fullscreen_enter_and_escape_exit() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let fs_sig: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(840, 560);
    let _: NodeId = app.mount(move || {
        let stage_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        let stage: NodeId = view! {
            column {
                style: stage_st
                text { "3D Stage Content" }
            }
        };
        let tb: NodeId = view! { text { "Viewport Controls" } };
        let tel: NodeId = view! { text { "60 FPS | 16.6 ms" } };
        let mut frame: EuvGameViewportFrame = EuvGameViewportFrame::new(stage, tok)
            .toolbar(tb)
            .telemetry_bar(tel)
            .fullscreen_sig(fs_sig);
        let _: &mut EuvGameViewportFrame = frame.set_title("WebGPU Arena".to_string());
        let frame_node: NodeId = frame.mount();
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: wrap_st
                { frame_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(!fs_sig.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert!(cov_visible_texts(&app).contains(&"60 FPS | 16.6 ms".to_string()));
    assert!(
        EuvGameViewportFrame::resolved_inline_height(Size::new(1024.0, 768.0), 320.0, 16.0 / 9.0)
            >= 320.0
    );
    let enter_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Fullscreen").unwrap();
    cov_click_node(&mut app, enter_btn);
    assert!(fs_sig.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let has_visible_portal: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            cov_visible_nodes(tree).into_iter().any(|nid: NodeId| {
                tree.get_node(nid)
                    .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Portal))
            })
        },
        false,
    );
    assert!(has_visible_portal);
    cov_key(&mut app, KeyCode::Escape);
    assert!(!fs_sig.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let enter_btn_2: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Fullscreen").unwrap();
    cov_click_node(&mut app, enter_btn_2);
    assert!(fs_sig.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let exit_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Exit Fullscreen").unwrap();
    cov_click_node(&mut app, exit_btn);
    assert!(!fs_sig.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_page_scaffold_setting_row_watermark_and_surfaces_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let toggle_sig: Signal<bool> = Signal::new(false);
    let nav_clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let nav_clicks_c: Rc<Cell<usize>> = Rc::clone(&nav_clicks);
    let under_wm_clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let under_wm_c: Rc<Cell<usize>> = Rc::clone(&under_wm_clicks);
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(960, 900);
    let _: NodeId = app.mount(move || {
        let nav_act: NodeId = EuvButton::new("Sign Out".to_string(), light_tok)
            .small()
            .on_click(move |_: &Event| {
                nav_clicks_c.set(nav_clicks_c.get() + 1);
            })
            .mount();
        let navbar: NodeId = EuvNavbar::new("EUV Studio 控制台".to_string(), light_tok)
            .action(nav_act)
            .mount();
        let ctrl_sw: NodeId =
            EuvSwitch::new(toggle_sig, "Enable Sync".to_string(), light_tok).mount();
        let mut srow: EuvSettingRow =
            EuvSettingRow::new("云端同步".to_string(), ctrl_sw, light_tok).divider(true);
        let _: &mut EuvSettingRow = srow.set_description("自动保存工作区配置".to_string());
        let srow_node: NodeId = srow.mount();
        let p_child: NodeId = view! { text { "Panel Content" } };
        let panel: NodeId = EuvPanel::new("Inspector Panel".to_string(), light_tok)
            .child(p_child)
            .mount();
        let g1: NodeId = view! { text { "Grid A" } };
        let g2: NodeId = view! { text { "Grid B" } };
        let grid_node: NodeId = EuvGrid::new().child(g1).child(g2).mount();
        let sp_r_a: NodeId = view! { text { "RowA" } };
        let sp_r_b: NodeId = view! { text { "RowB" } };
        let space_row: NodeId = EuvSpace::row(12.0).child(sp_r_a).child(sp_r_b).mount();
        let sp_c_a: NodeId = view! { text { "ColA" } };
        let sp_c_b: NodeId = view! { text { "ColB" } };
        let space_col: NodeId = EuvSpace::column(8.0).child(sp_c_a).child(sp_c_b).mount();
        let under_btn: NodeId = EuvButton::new("Under Watermark".to_string(), light_tok)
            .on_click(move |_: &Event| {
                under_wm_c.set(under_wm_c.get() + 1);
            })
            .mount();
        let wm_node: NodeId = EuvWatermark::new("机密文档".to_string(), light_tok)
            .angle_deg(-28.0)
            .opacity(0.18)
            .spacing_x(140.0)
            .spacing_y(90.0)
            .font_size(14.0)
            .mount();
        let wm_host_st: Style = style! {
            Layout::Position(Position::Relative)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(80.0))
        };
        let wm_host: NodeId = view! {
            column {
                style: wm_host_st
                { under_btn }
                { wm_node }
            }
        };
        let mut scaffold: EuvPageScaffold = EuvPageScaffold::new("系统设置".to_string(), light_tok)
            .max_width(880.0)
            .gap(SPACE_SM)
            .child(srow_node)
            .child(panel)
            .child(grid_node)
            .child(space_row)
            .child(space_col)
            .child(wm_host);
        let _: &mut EuvPageScaffold = scaffold
            .set_eyebrow("WORKSPACE".to_string())
            .set_badge("v1.0".to_string())
            .set_subtitle("配置主题与偏好".to_string());
        let page_container: NodeId = EuvPageContainer::new(light_tok)
            .child(scaffold.mount())
            .mount();
        let footer: NodeId = EuvFooter::new("版权所有 © 2026 EUV".to_string(), light_tok).mount();
        *ids_m.borrow_mut() = vec![
            navbar, panel, footer, wm_node, sp_r_a, sp_r_b, sp_c_a, sp_c_b,
        ];
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
        };
        view! {
            column {
                style: root_st
                { navbar }
                { page_container }
                { footer }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    assert!(cov_bounds(&app, mounted[5]).get_x() > cov_bounds(&app, mounted[4]).get_x());
    assert!(cov_bounds(&app, mounted[7]).get_y() > cov_bounds(&app, mounted[6]).get_y());
    let sign_out: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Sign Out").unwrap();
    cov_click_node(&mut app, sign_out);
    assert_eq!(nav_clicks.get(), 1);
    let sw_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Switch), "Enable Sync").unwrap();
    cov_click_node(&mut app, sw_node);
    assert!(toggle_sig.get_untracked());
    let under_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Under Watermark").unwrap();
    cov_click_node(&mut app, under_btn);
    assert_eq!(under_wm_clicks.get(), 1);
    let wm_text_runs: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            let Some(cb) = tree
                .get_node(mounted[3])
                .and_then(SceneNode::canvas_callback)
            else {
                return 0;
            };
            let mut dl: DisplayList = DisplayList::default();
            (cb.borrow_mut())(Rect::new(0.0, 0.0, 400.0, 200.0), &mut dl);
            dl.get_commands()
                .iter()
                .filter(|cmd: &&DrawCommand| matches!(cmd, DrawCommand::TextRun { .. }))
                .count()
        },
        0,
    );
    assert!(wm_text_runs > 0);
    assert!(
        EuvWatermark::resolved_alpha(0.2, ThemeMode::Light)
            > EuvWatermark::resolved_alpha(0.2, ThemeMode::Dark)
    );
    assert!(EuvWatermark::resolved_alpha(f32::NAN, ThemeMode::Light) > 0);
    let light_footer_bg: Option<Color> = cov_node_bg(&app, mounted[2]);
    let light_nav_bg: Option<Color> = cov_node_bg(&app, mounted[0]);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("reactive footer dark frame");
    assert_ne!(light_footer_bg, cov_node_bg(&app, mounted[2]));
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_nav_bg, cov_node_bg(&app, mounted[0]));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_splitter_split_pane_and_scroll_area_interactions() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let pane_ratio: Signal<f32> = Signal::new(0.5);
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(720, 680);
    let _: NodeId = app.mount(move || {
        let s0_p: NodeId = view! { text { "S0 Left" } };
        let s0_s: NodeId = view! { text { "S0 Right" } };
        let split_zero: NodeId = EuvSplitter::new(0.0, s0_p, s0_s, tok).mount();
        let s100_p: NodeId = view! { text { "S100 Left" } };
        let s100_s: NodeId = view! { text { "S100 Right" } };
        let split_full: NodeId = EuvSplitter::new(100.0, s100_p, s100_s, tok).mount();
        let sp_first: NodeId = view! { text { "Pane A" } };
        let sp_second: NodeId = view! { text { "Pane B" } };
        let split_pane: NodeId = EuvSplitPane::new(pane_ratio, sp_first, sp_second, tok)
            .min_ratio(0.2)
            .max_ratio(0.8)
            .default_ratio(0.5)
            .mount();
        let mut sa: EuvScrollArea = EuvScrollArea::new(tok);
        for i in 0..16usize {
            let item_st: Style = style! {
                Width::Size(Length::Number(900.0))
                Height::Size(Length::Number(36.0))
                Flex::Shrink(FlexFactor::None)
            };
            let lbl: String = format!("Wide Scroll Line {i}");
            let item_node: NodeId = view! {
                row {
                    style: item_st
                    text { { lbl } }
                }
            };
            sa = sa.child(item_node);
        }
        let scroll_area: NodeId = sa.mount();
        *ids_m.borrow_mut() = vec![split_zero, split_full, scroll_area];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { split_zero }
                { split_full }
                { split_pane }
                { scroll_area }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let (w0, w100): (Length, Length) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let c0: NodeId = tree.children_vec(mounted[0])[0];
            let c1: NodeId = tree.children_vec(mounted[1])[0];
            (
                tree.get_node(c0)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_width(),
                tree.get_node(c1)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_width(),
            )
        },
        (Length::Auto, Length::Auto),
    );
    assert_eq!(w0, Length::Percent(15.0));
    assert_eq!(w100, Length::Percent(85.0));
    assert!((EuvSplitPane::clamp_ratio(f32::NAN, 0.2, 0.8) - 0.5).abs() < 0.01);
    assert!((EuvSplitPane::clamp_ratio(0.99, 0.8, 0.2) - 0.8).abs() < 0.01);
    let gutter: NodeId = cov_find_a11y(
        &app,
        Some(A11yRole::Slider),
        "Resize split panes or double click to reset",
    )
    .unwrap();
    let g_pt: Point = cov_center(&app, gutter);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(g_pt.get_x(), g_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(g_pt.get_x(), g_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(g_pt.get_x() + 140.0, g_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(g_pt.get_x() + 140.0, g_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("gutter drag frame");
    assert!(pane_ratio.get_untracked() > 0.6);
    cov_key(&mut app, KeyCode::ArrowLeft);
    assert!(pane_ratio.get_untracked() < 0.78);
    cov_key(&mut app, KeyCode::Home);
    assert!((pane_ratio.get_untracked() - 0.5).abs() < 0.01);
    let sa_pt: Point = cov_center(&app, mounted[2]);
    cov_scroll_at(&mut app, sa_pt, 90.0, 140.0);
    let sa_off: Point = cov_scroll_offset(&app, mounted[2]);
    assert!(sa_off.get_y() > 0.0);
    assert!(sa_off.get_x().abs() < 0.1);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_splitter_nan_ratio_clamps_to_finite_percent() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let split_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let split_m: Rc<Cell<NodeId>> = Rc::clone(&split_cell);
    let mut app: App = cov_app(640, 240);
    let _: NodeId = app.mount(move || {
        let p: NodeId = view! { text { "Left" } };
        let s: NodeId = view! { text { "Right" } };
        let sp: NodeId = EuvSplitter::new(f32::NAN, p, s, tok).mount();
        split_m.set(sp);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: col_st
                { sp }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let primary_width_finite: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let c0: NodeId = tree.children_vec(split_cell.get())[0];
            match tree
                .get_node(c0)
                .unwrap()
                .style_ref()
                .get_layout()
                .get_width()
            {
                Length::Percent(v) => v.is_finite() && (15.0..=85.0).contains(&v),
                _ => false,
            }
        },
        false,
    );
    assert!(
        primary_width_finite,
        "EuvSplitter(NaN) must clamp to a finite percentage in 15..=85"
    );
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_link_navigates_router_and_updates_outlet() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let router: EuvRouter = EuvRouter::new("/home")
        .route("/home", "Home", |_: &EuvRouteMatch| {
            view! { text { "Home Page Body" } }
        })
        .route("/settings", "Settings", |_: &EuvRouteMatch| {
            view! { text { "Settings Page Body" } }
        });
    let router_m: EuvRouter = router.clone();
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let r_link: EuvRouter = router_m.clone();
        let link: NodeId = view! {
            EuvLink {
                to: "/settings"
                label: "Open Settings"
                router: r_link
                tokens: tok
            }
        };
        let outlet: NodeId = router_m
            .outlet(|_: &EuvRouteMatch| view! { text { "Not Found" } })
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { link }
                { outlet }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert_eq!(router.get_current_path().get_untracked(), "/home");
    assert!(cov_visible_texts(&app).contains(&"Home Page Body".to_string()));
    let link_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Open Settings").unwrap();
    cov_click_node(&mut app, link_btn);
    assert_eq!(router.get_current_path().get_untracked(), "/settings");
    assert!(cov_visible_texts(&app).contains(&"Settings Page Body".to_string()));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_tabs_pointer_ten_tab_narrow_wrap_and_live_theme() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let active: Signal<usize> = Signal::new(0);
    let labels: Vec<String> = (1..=10usize).map(|i: usize| format!("Tab {i}")).collect();
    let tabs_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tabs_m: Rc<Cell<NodeId>> = Rc::clone(&tabs_cell);
    let mut app: App = cov_app(280, 320);
    let _: NodeId = app.mount(move || {
        let tabs: NodeId = EuvTabs::new(labels.clone(), active, tok).mount();
        tabs_m.set(tabs);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { tabs }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let bar_bounds: Rect = cov_bounds(&app, tabs_cell.get());
    let t1: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "Tab 1").unwrap();
    let t10: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "Tab 10").unwrap();
    let b1: Rect = cov_bounds(&app, t1);
    let b10: Rect = cov_bounds(&app, t10);
    assert!(
        b10.get_y() > b1.get_y(),
        "10 tabs in 280px must wrap onto multiple rows"
    );
    assert!(b10.right() <= bar_bounds.right() + 0.5);
    cov_click_node(&mut app, t10);
    assert_eq!(active.get_untracked(), 9);
    let light_bar_bg: Option<Color> = cov_node_bg(&app, tabs_cell.get());
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_bar_bg, cov_node_bg(&app, tabs_cell.get()));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_tabs_arrow_keys_switch_active_tab() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let active: Signal<usize> = Signal::new(0);
    let mut app: App = cov_app(640, 240);
    let _: NodeId = app.mount(move || {
        let tabs: NodeId = EuvTabs::new(
            vec!["One".to_string(), "Two".to_string(), "Three".to_string()],
            active,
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
                { tabs }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let tab_one: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "One").unwrap();
    cov_click_node(&mut app, tab_one);
    cov_key(&mut app, KeyCode::ArrowRight);
    assert_eq!(active.get_untracked(), 1);
    cov_key(&mut app, KeyCode::ArrowLeft);
    assert_eq!(active.get_untracked(), 0);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_accordion_breadcrumb_pagination_steps_toc_carousel_collapsible() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let acc_open: Signal<Option<usize>> = Signal::new(None);
    let bc_active: Signal<usize> = Signal::new(2);
    let pg_zero: Signal<usize> = Signal::new(1);
    let pg_one: Signal<usize> = Signal::new(1);
    let pg_big: Signal<usize> = Signal::new(1);
    let steps_oob: Signal<usize> = Signal::new(99);
    let toc_active: Signal<usize> = Signal::new(0);
    let car_zero: Signal<usize> = Signal::new(0);
    let car_one: Signal<usize> = Signal::new(0);
    let car_three: Signal<usize> = Signal::new(0);
    let coll_open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(760, 1200);
    let _: NodeId = app.mount(move || {
        let acc: NodeId = EuvAccordion::new(
            vec![
                EuvAccordionItem::new("FAQ One".to_string(), "Answer Alpha".to_string()),
                EuvAccordionItem::new("常见问题".to_string(), "中文回答内容".to_string()),
            ],
            acc_open,
            tok,
        )
        .mount();
        let bc: NodeId = EuvBreadcrumb::new(
            vec!["首页".to_string(), "组件库".to_string(), "导航".to_string()],
            tok,
        )
        .active(bc_active)
        .mount();
        let p0: NodeId = EuvPagination::new(pg_zero, 0, tok).mount();
        let p1: NodeId = EuvPagination::new(pg_one, 1, tok).mount();
        let p1000: NodeId = EuvPagination::new(pg_big, 1000, tok).mount();
        let steps: NodeId = EuvSteps::new(
            vec![
                "Draft".to_string(),
                "Review".to_string(),
                "Publish".to_string(),
            ],
            steps_oob,
            tok,
        )
        .mount();
        let toc: NodeId = EuvToc::new(
            vec!["Overview".to_string(), "Benchmarks".to_string()],
            toc_active,
            tok,
        )
        .mount();
        let c0: NodeId = EuvCarousel::new(Vec::new(), car_zero, tok).mount();
        let c1: NodeId = EuvCarousel::new(vec!["Only Slide".to_string()], car_one, tok).mount();
        let c3: NodeId = EuvCarousel::new(
            vec![
                "Slide A".to_string(),
                "Slide B".to_string(),
                "Slide C".to_string(),
            ],
            car_three,
            tok,
        )
        .mount();
        let coll_body: NodeId = view! { text { "Hidden Collapsible Details" } };
        let coll: NodeId =
            EuvCollapsible::new(coll_open, "Advanced Options".to_string(), coll_body, tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
        };
        view! {
            column {
                style: col_st
                { acc }
                { bc }
                { p0 }
                { p1 }
                { p1000 }
                { steps }
                { toc }
                { c0 }
                { c1 }
                { c3 }
                { coll }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(cov_find_text(&app, "Answer Alpha").is_none());
    let faq_hdr: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "FAQ One").unwrap();
    cov_click_node(&mut app, faq_hdr);
    assert_eq!(acc_open.get_untracked(), Some(0));
    assert!(cov_find_text(&app, "Answer Alpha").is_some());
    cov_key(&mut app, KeyCode::Space);
    assert_eq!(acc_open.get_untracked(), None);
    cov_key(&mut app, KeyCode::Enter);
    assert_eq!(acc_open.get_untracked(), Some(0));
    let bc_home: NodeId = cov_find_a11y(&app, Some(A11yRole::Link), "首页").unwrap();
    cov_click_node(&mut app, bc_home);
    assert_eq!(bc_active.get_untracked(), 0);
    let p0_next: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Next", 0).unwrap();
    cov_click_node(&mut app, p0_next);
    assert_eq!(pg_zero.get_untracked(), 1);
    let p1_prev: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Prev", 1).unwrap();
    cov_click_node(&mut app, p1_prev);
    assert_eq!(pg_one.get_untracked(), 1);
    let p1000_next: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Next", 2).unwrap();
    cov_click_node(&mut app, p1000_next);
    assert_eq!(pg_big.get_untracked(), 2);
    let p1000_prev: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Prev", 2).unwrap();
    cov_click_node(&mut app, p1000_prev);
    assert_eq!(pg_big.get_untracked(), 1);
    let step_review: NodeId = cov_find_text(&app, "Review").unwrap();
    cov_click_node(&mut app, step_review);
    assert_eq!(steps_oob.get_untracked(), 1);
    let toc_bench: NodeId = cov_find_text(&app, "Benchmarks").unwrap();
    cov_click_node(&mut app, toc_bench);
    assert_eq!(toc_active.get_untracked(), 1);
    assert!(cov_visible_texts(&app).contains(&"No slides".to_string()));
    assert!(cov_visible_texts(&app).contains(&"0 / 0".to_string()));
    let c0_next: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Next", 3).unwrap();
    cov_click_node(&mut app, c0_next);
    assert_eq!(car_zero.get_untracked(), 0);
    let c1_next: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Next", 4).unwrap();
    cov_click_node(&mut app, c1_next);
    assert_eq!(car_one.get_untracked(), 0);
    let c3_prev: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Prev", 5).unwrap();
    cov_click_node(&mut app, c3_prev);
    assert_eq!(car_three.get_untracked(), 2);
    let c3_next: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Next", 5).unwrap();
    cov_click_node(&mut app, c3_next);
    assert_eq!(car_three.get_untracked(), 0);
    assert!(cov_find_text(&app, "Hidden Collapsible Details").is_none());
    let coll_hdr: NodeId = cov_find_text(&app, "Advanced Options").unwrap();
    cov_click_node(&mut app, coll_hdr);
    assert!(coll_open.get_untracked());
    assert!(cov_find_text(&app, "Hidden Collapsible Details").is_some());
    cov_click_node(&mut app, coll_hdr);
    assert!(!coll_open.get_untracked());
    assert!(cov_find_text(&app, "Hidden Collapsible Details").is_none());
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_menubar_nav_menu_aspect_ratio_direction_and_separator() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let light_tok: ThemeTokens = theme.current_tokens();
    let mb_active: Signal<Option<usize>> = Signal::new(None);
    let nm_active: Signal<Option<usize>> = Signal::new(None);
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let mut app: App = cov_app(640, 720);
    let _: NodeId = app.mount(move || {
        let mb: NodeId = EuvMenubar::new(
            vec!["File".to_string(), "Edit".to_string(), "View".to_string()],
            mb_active,
            light_tok,
        )
        .mount();
        let nm: NodeId = EuvNavigationMenu::new(
            vec![
                ("Docs".to_string(), "Documentation guides".to_string()),
                ("API".to_string(), "Public Rust symbols".to_string()),
            ],
            nm_active,
            light_tok,
        )
        .mount();
        let ar_zero_c: NodeId = view! { text { "Zero" } };
        let ar_zero: NodeId = EuvAspectRatio::new(0.0, ar_zero_c, light_tok).mount();
        let ar_nan_c: NodeId = view! { text { "NaN" } };
        let ar_nan: NodeId = EuvAspectRatio::new(f32::NAN, ar_nan_c, light_tok).mount();
        let ltr_child: NodeId = view! { text { "LTR" } };
        let rtl_child: NodeId = view! { text { "RTL" } };
        let dir_ltr: NodeId =
            EuvDirection::new(EuvTextDirection::Ltr, ltr_child, light_tok).mount();
        let dir_rtl: NodeId =
            EuvDirection::new(EuvTextDirection::Rtl, rtl_child, light_tok).mount();
        let sep_plain: NodeId = EuvSeparator::new(String::new(), light_tok).mount();
        let sep_lbl: NodeId = EuvSeparator::new("分割线".to_string(), light_tok).mount();
        *ids_m.borrow_mut() = vec![ar_zero, ar_nan, ltr_child, rtl_child, sep_plain];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { mb }
                { nm }
                { dir_ltr }
                { dir_rtl }
                { sep_plain }
                { sep_lbl }
                { ar_zero }
                { ar_nan }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mounted: Vec<NodeId> = ids.borrow().clone();
    let mb_file: NodeId = cov_find_a11y(&app, Some(A11yRole::MenuItem), "File").unwrap();
    let mb_edit: NodeId = cov_find_a11y(&app, Some(A11yRole::MenuItem), "Edit").unwrap();
    cov_click_node(&mut app, mb_file);
    assert_eq!(mb_active.get_untracked(), Some(0));
    cov_click_node(&mut app, mb_edit);
    assert_eq!(mb_active.get_untracked(), Some(1));
    cov_click_node(&mut app, mb_edit);
    assert_eq!(mb_active.get_untracked(), None);
    let nm_docs: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "Docs").unwrap();
    cov_click_node(&mut app, nm_docs);
    assert_eq!(nm_active.get_untracked(), Some(0));
    assert!(cov_visible_texts(&app).contains(&"Documentation guides".to_string()));
    cov_click_node(&mut app, nm_docs);
    assert_eq!(nm_active.get_untracked(), None);
    let ar0_b: Rect = cov_bounds(&app, mounted[0]);
    let ar_nan_b: Rect = cov_bounds(&app, mounted[1]);
    assert!(ar0_b.get_width().is_finite() && ar0_b.get_height() > 10.0);
    assert!(ar_nan_b.get_width().is_finite() && ar_nan_b.get_height() > 10.0);
    assert!(cov_bounds(&app, mounted[3]).get_x() > cov_bounds(&app, mounted[2]).get_x());
    assert!(cov_visible_texts(&app).contains(&"分割线".to_string()));
    let light_sep_bg: Option<Color> = cov_node_bg(&app, mounted[4]);
    theme.toggle_mode();
    let dark_tok: ThemeTokens = theme.current_tokens();
    cov_remap_root_theme(&mut app, light_tok, dark_tok);
    assert_ne!(light_sep_bg, cov_node_bg(&app, mounted[4]));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_menubar_escape_closes_active_menu() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mb_active: Signal<Option<usize>> = Signal::new(None);
    let mut app: App = cov_app(640, 240);
    let _: NodeId = app.mount(move || {
        let mb: NodeId =
            EuvMenubar::new(vec!["File".to_string(), "Edit".to_string()], mb_active, tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { mb }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let mb_file: NodeId = cov_find_a11y(&app, Some(A11yRole::MenuItem), "File").unwrap();
    cov_click_node(&mut app, mb_file);
    assert_eq!(mb_active.get_untracked(), Some(0));
    cov_key(&mut app, KeyCode::Escape);
    assert_eq!(mb_active.get_untracked(), None);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_navigation_menu_escape_closes_open_panel() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let nm_active: Signal<Option<usize>> = Signal::new(None);
    let mut app: App = cov_app(640, 320);
    let _: NodeId = app.mount(move || {
        let nm: NodeId = EuvNavigationMenu::new(
            vec![
                ("Docs".to_string(), "Documentation guides".to_string()),
                ("API".to_string(), "Reference manual".to_string()),
            ],
            nm_active,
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
                { nm }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let nm_docs: NodeId = cov_find_a11y(&app, Some(A11yRole::Tab), "Docs").unwrap();
    cov_click_node(&mut app, nm_docs);
    assert_eq!(nm_active.get_untracked(), Some(0));
    cov_key(&mut app, KeyCode::Escape);
    assert_eq!(nm_active.get_untracked(), None);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_doc_kit_toc_pager_section_nav_and_meta_bar_callbacks() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let slug_sig: Signal<String> = Signal::new("intro".to_string());
    let route_sig: Signal<String> = Signal::new("/docs/intro".to_string());
    let toc_cb_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let toc_cb_c: Rc<RefCell<String>> = Rc::clone(&toc_cb_val);
    let pager_cb_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let pager_cb_c: Rc<RefCell<String>> = Rc::clone(&pager_cb_val);
    let nav_cb_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let nav_cb_c: Rc<RefCell<String>> = Rc::clone(&nav_cb_val);
    let mut app: App = cov_app(920, 780);
    let _: NodeId = app.mount(move || {
        let doc_toc: NodeId = EuvDocToc::new(
            vec![
                EuvDocTocItem::new(2, "intro".to_string(), "Overview".to_string()),
                EuvDocTocItem::new(3, "signals".to_string(), "信号系统".to_string()),
            ],
            slug_sig,
            tok,
        )
        .on_select(move |s: &str| {
            *toc_cb_c.borrow_mut() = s.to_string();
        })
        .mount();
        let doc_pager: NodeId = EuvDocPager::new(
            Some(EuvDocPagerLink::new(
                "/docs/install".to_string(),
                "Installation".to_string(),
                "Start".to_string(),
            )),
            Some(EuvDocPagerLink::new(
                "/docs/themes".to_string(),
                "Themes".to_string(),
                "Styling".to_string(),
            )),
            route_sig,
            tok,
        )
        .on_navigate(move |r: &str| {
            *pager_cb_c.borrow_mut() = r.to_string();
        })
        .mount();
        let doc_pager_empty: NodeId = EuvDocPager::new(None, None, route_sig, tok).mount();
        let doc_nav: NodeId = EuvDocSectionNav::new(
            vec![EuvDocSectionGroup::new(
                "Guides".to_string(),
                vec![
                    EuvNavItem::new("/docs/intro".to_string(), "Intro".to_string()),
                    EuvNavItem::new("/docs/layout".to_string(), "Layout Guide".to_string()),
                ],
            )],
            route_sig,
            tok,
        )
        .on_select(move |r: &str| {
            *nav_cb_c.borrow_mut() = r.to_string();
        })
        .mount();
        let doc_meta: NodeId = EuvDocMetaBar::new("核心文档".to_string(), 0, 420, tok)
            .updated("2026-12-30")
            .source_path("docs/intro.md")
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { doc_meta }
                { doc_toc }
                { doc_nav }
                { doc_pager }
                { doc_pager_empty }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let texts: Vec<String> = cov_visible_texts(&app);
    assert!(texts.contains(&"核心文档".to_string()));
    assert!(texts.contains(&"1 min read".to_string()));
    assert!(texts.contains(&"420 words".to_string()));
    let toc_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "信号系统").unwrap();
    cov_click_node(&mut app, toc_btn);
    assert_eq!(slug_sig.get_untracked(), "signals");
    assert_eq!(toc_cb_val.borrow().as_str(), "signals");
    let nav_item: NodeId = cov_find_text(&app, "Layout Guide").unwrap();
    cov_click_node(&mut app, nav_item);
    assert_eq!(route_sig.get_untracked(), "/docs/layout");
    assert_eq!(nav_cb_val.borrow().as_str(), "/docs/layout");
    let pager_next: NodeId = cov_find_text(&app, "Themes").unwrap();
    cov_click_node(&mut app, pager_next);
    assert_eq!(route_sig.get_untracked(), "/docs/themes");
    assert_eq!(pager_cb_val.borrow().as_str(), "/docs/themes");
    let pager_prev: NodeId = cov_find_text(&app, "Installation").unwrap();
    cov_click_node(&mut app, pager_prev);
    assert_eq!(route_sig.get_untracked(), "/docs/install");
    assert_eq!(pager_cb_val.borrow().as_str(), "/docs/install");
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_toast_notification_popover_and_loading_scrim_block() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let toast_vis: Signal<bool> = Signal::new(false);
    let notif_vis: Signal<bool> = Signal::new(false);
    let pop_open: Signal<bool> = Signal::new(false);
    let load_active: Signal<bool> = Signal::new(true);
    let toast_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let toast_c: Rc<Cell<usize>> = Rc::clone(&toast_hits);
    let notif_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let notif_c: Rc<Cell<usize>> = Rc::clone(&notif_hits);
    let behind_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let behind_c: Rc<Cell<usize>> = Rc::clone(&behind_hits);
    let mut app: App = cov_app(720, 480);
    let _: NodeId = app.mount(move || {
        let behind_btn: NodeId = EuvButton::new("Behind Scrim".to_string(), tok)
            .on_click(move |_: &Event| {
                behind_c.set(behind_c.get() + 1);
            })
            .mount();
        let pop_trig_st: Style = style! {
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            Paint::Background(tok.get_palette().get_secondary())
            Paint::Radius(Length::Number(tok.get_geometry().get_radius_md()))
        };
        let pop_trig: NodeId = view! {
            view {
                style: pop_trig_st
                role: A11yRole::Button
                a11y_label: "Open Popover".to_string()
                text { "Open Popover" }
            }
        };
        let pop_body: NodeId = view! { text { "Popover Details" } };
        let popover: NodeId = EuvPopover::new(pop_open, pop_trig, pop_body, tok).mount();
        let toast: NodeId = EuvToast::new(toast_vis, "保存成功".to_string(), EuvTone::Primary, tok)
            .on_click(move |_: &Event| {
                toast_c.set(toast_c.get() + 1);
            })
            .mount();
        let notif: NodeId = EuvNotification::new(
            notif_vis,
            "任务完成".to_string(),
            "所有检查通过".to_string(),
            tok,
        )
        .tone(EuvTone::Success)
        .on_click(move |_: &Event| {
            notif_c.set(notif_c.get() + 1);
        })
        .mount();
        let loading: NodeId =
            EuvLoading::new(load_active, "Loading assets...".to_string(), tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Start)
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { behind_btn }
                { popover }
                { toast }
                { notif }
                { loading }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let behind_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Behind Scrim").unwrap();
    let behind_pt: Point = cov_center(&app, behind_btn);
    cov_click_point(&mut app, behind_pt);
    assert_eq!(
        behind_hits.get(),
        0,
        "EuvLoading scrim must block click-through"
    );
    assert!(!load_active.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let _: FrameStats = app.step_frame().expect("post dismiss frame");
    cov_click_point(&mut app, behind_pt);
    assert_eq!(behind_hits.get(), 1);
    let pop_trig: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Open Popover").unwrap();
    cov_click_node(&mut app, pop_trig);
    assert!(pop_open.get_untracked());
    assert!(cov_find_text(&app, "Popover Details").is_some());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    cov_key(&mut app, KeyCode::Escape);
    assert!(!pop_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    cov_click_node(&mut app, pop_trig);
    assert!(pop_open.get_untracked());
    cov_click_point(&mut app, Point::new(700.0, 460.0));
    assert!(!pop_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let _: bool = toast_vis.set(true);
    let _: bool = notif_vis.set(true);
    let _: FrameStats = app.step_frame().expect("toast notif open frame");
    let toast_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Alert), "保存成功").unwrap();
    let notif_node: NodeId = cov_find_a11y(&app, Some(A11yRole::Alert), "任务完成").unwrap();
    let light_toast_bg: Option<Color> = cov_node_bg(&app, toast_node);
    let light_notif_bg: Option<Color> = cov_node_bg(&app, notif_node);
    cov_click_node(&mut app, toast_node);
    cov_click_node(&mut app, notif_node);
    assert_eq!(toast_hits.get(), 1);
    assert_eq!(notif_hits.get(), 1);
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    assert_ne!(light_toast_bg, cov_node_bg(&app, toast_node));
    assert_ne!(light_notif_bg, cov_node_bg(&app, notif_node));
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_popover_with_euv_button_trigger_opens_on_click() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let pop_open: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(640, 360);
    let _: NodeId = app.mount(move || {
        let pop_trig: NodeId = EuvButton::new("Open Popover".to_string(), tok).mount();
        let pop_body: NodeId = view! { text { "Popover Details" } };
        let popover: NodeId = EuvPopover::new(pop_open, pop_trig, pop_body, tok).mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Start)
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { popover }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let pop_trig: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Open Popover").unwrap();
    cov_click_node(&mut app, pop_trig);
    assert!(
        pop_open.get_untracked(),
        "EuvPopover with EuvButton trigger must open on real pointer click"
    );
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_alert_dialog_cancel_confirm_backdrop_and_overlay_stack() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open: Signal<bool> = Signal::new(true);
    let confirmed: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(720, 480);
    let _: NodeId = app.mount(move || {
        let dlg: NodeId = EuvAlertDialog::new(open, "Delete Workspace".to_string(), confirmed, tok)
            .description("This cannot be undone.")
            .labels("Cancel", "Confirm Delete")
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: col_st
                { dlg }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let cancel_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Cancel").unwrap();
    cov_click_node(&mut app, cancel_btn);
    assert!(!open.get_untracked());
    assert!(!confirmed.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let _: bool = open.set(true);
    let _: FrameStats = app.step_frame().expect("reopen confirm frame");
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let confirm_btn: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Confirm Delete").unwrap();
    cov_click_node(&mut app, confirm_btn);
    assert!(!open.get_untracked());
    assert!(confirmed.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let _: bool = open.set(true);
    let _: FrameStats = app.step_frame().expect("reopen backdrop frame");
    cov_click_point(&mut app, Point::new(8.0, 8.0));
    assert!(!open.get_untracked());
    assert!(!confirmed.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_alert_dialog_escape_closes_modal() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open: Signal<bool> = Signal::new(true);
    let confirmed: Signal<bool> = Signal::new(false);
    let mut app: App = cov_app(720, 480);
    let _: NodeId = app.mount(move || {
        let dlg: NodeId = EuvAlertDialog::new(open, "Confirm Action".to_string(), confirmed, tok)
            .description("Press Escape to cancel.")
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: col_st
                { dlg }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let dialog_node: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Dialog), "Confirm Action").unwrap();
    cov_click_node(&mut app, dialog_node);
    cov_key(&mut app, KeyCode::Escape);
    assert!(
        !open.get_untracked(),
        "EuvAlertDialog should close on Escape"
    );
    assert_eq!(EuvOverlayStack::active_count(), 0);
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cov_hover_card_context_menu_command_sonner_and_permission_prompt() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let tok: ThemeTokens = theme.current_tokens();
    let hc_open: Signal<bool> = Signal::new(false);
    let cm_open: Signal<bool> = Signal::new(false);
    let cm_sel: Signal<Option<usize>> = Signal::new(None);
    let cmd_query: Signal<String> = Signal::new(String::new());
    let cmd_sel: Signal<Option<usize>> = Signal::new(None);
    let sonner_msgs: Signal<Vec<(String, String)>> = Signal::new(vec![
        ("部署成功".to_string(), "版本 2.4 已发布".to_string()),
        ("Cache Cleared".to_string(), "All shards warm".to_string()),
    ]);
    let sonner_picked: Rc<RefCell<(usize, String)>> = Rc::new(RefCell::new((99, String::new())));
    let sonner_picked_c: Rc<RefCell<(usize, String)>> = Rc::clone(&sonner_picked);
    let allow_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let allow_c: Rc<Cell<usize>> = Rc::clone(&allow_hits);
    let deny_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let deny_c: Rc<Cell<usize>> = Rc::clone(&deny_hits);
    let granted_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let granted_c: Rc<Cell<usize>> = Rc::clone(&granted_hits);
    let mut app: App = cov_app(760, 1080);
    let _: NodeId = app.mount(move || {
        let hc: NodeId = EuvHoverCard::new(
            "@antigravity".to_string(),
            "Profile Preview".to_string(),
            tok,
        )
        .open(hc_open)
        .description("Cross-platform UI toolkit")
        .mount();
        let cm: NodeId = EuvContextMenu::new(
            "Canvas Area".to_string(),
            vec![
                "Copy".to_string(),
                "Duplicate".to_string(),
                "Delete".to_string(),
            ],
            tok,
        )
        .open(cm_open)
        .selected(cm_sel)
        .mount();
        let cmd: NodeId = EuvCommand::new(
            vec![
                "Open File".to_string(),
                "导出配置".to_string(),
                "Toggle Theme".to_string(),
            ],
            cmd_sel,
            tok,
        )
        .query(cmd_query)
        .placeholder("Search actions...")
        .mount();
        let sonner: NodeId = EuvSonner::new(sonner_msgs, tok)
            .on_select(move |idx: usize, title: &str, _: &str| {
                *sonner_picked_c.borrow_mut() = (idx, title.to_string());
            })
            .mount();
        let mut perm_req: EuvPermissionPrompt = EuvPermissionPrompt::new(
            SystemPermission::Camera,
            "Capture QR codes for sign-in.".to_string(),
            tok,
        )
        .on_allow(move |_: &Event| {
            allow_c.set(allow_c.get() + 1);
        })
        .on_deny(move |_: &Event| {
            deny_c.set(deny_c.get() + 1);
        });
        let _: &mut EuvPermissionPrompt = perm_req.set_status(PermissionStatus::NotDetermined);
        let mut perm_granted: EuvPermissionPrompt = EuvPermissionPrompt::new(
            SystemPermission::Microphone,
            "Already enabled.".to_string(),
            tok,
        )
        .on_allow(move |_: &Event| {
            granted_c.set(granted_c.get() + 1);
        });
        let _: &mut EuvPermissionPrompt = perm_granted
            .set_status(PermissionStatus::Granted)
            .set_allow_label("Already Allowed".to_string());
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { hc }
                { cm }
                { cmd }
                { sonner }
                { perm_req.mount() }
                { perm_granted.mount() }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let hc_trig: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "@antigravity").unwrap();
    cov_hover_node(&mut app, hc_trig);
    assert!(hc_open.get_untracked());
    assert!(cov_find_text(&app, "Profile Preview").is_some());
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(750.0, 1060.0),
    ));
    let _: FrameStats = app.step_frame().expect("hover leave frame");
    assert!(!hc_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    cov_click_node(&mut app, hc_trig);
    assert!(hc_open.get_untracked());
    cov_key(&mut app, KeyCode::Escape);
    assert!(!hc_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let cm_trig: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Canvas Area").unwrap();
    cov_click_node(&mut app, cm_trig);
    assert!(cm_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let cm_dup: NodeId = cov_find_a11y(&app, Some(A11yRole::MenuItem), "Duplicate").unwrap();
    cov_click_node(&mut app, cm_dup);
    assert_eq!(cm_sel.get_untracked(), Some(1));
    assert!(!cm_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    cov_click_node(&mut app, cm_trig);
    assert!(cm_open.get_untracked());
    cov_key(&mut app, KeyCode::Escape);
    assert!(!cm_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    cov_click_node(&mut app, cm_trig);
    assert!(cm_open.get_untracked());
    cov_click_point(&mut app, Point::new(750.0, 1060.0));
    assert!(!cm_open.get_untracked());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let cmd_inp: NodeId =
        cov_find_a11y(&app, Some(A11yRole::TextInput), "Search actions...").unwrap();
    cov_click_node(&mut app, cmd_inp);
    cov_text(&mut app, "导出");
    assert!(cov_find_text(&app, "导出配置").is_some());
    assert!(cov_find_text(&app, "Open File").is_none());
    let export_item: NodeId = cov_find_text(&app, "导出配置").unwrap();
    cov_click_node(&mut app, export_item);
    assert_eq!(cmd_sel.get_untracked(), Some(1));
    cov_click_node(&mut app, cmd_inp);
    cov_text(&mut app, "不存在的命令");
    assert!(cov_visible_texts(&app).contains(&"No results found.".to_string()));
    let sonner_item: NodeId = cov_find_text(&app, "版本 2.4 已发布").unwrap();
    cov_click_node(&mut app, sonner_item);
    assert_eq!(sonner_picked.borrow().0, 0);
    assert_eq!(sonner_picked.borrow().1, "部署成功");
    let dismiss_0: NodeId = cov_find_a11y_nth(&app, Some(A11yRole::Button), "Dismiss", 0).unwrap();
    cov_click_node(&mut app, dismiss_0);
    assert_eq!(sonner_msgs.get_untracked().len(), 1);
    let dismiss_1: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Dismiss").unwrap();
    cov_click_node(&mut app, dismiss_1);
    assert!(sonner_msgs.get_untracked().is_empty());
    let allow_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Allow").unwrap();
    let deny_btn: NodeId = cov_find_a11y(&app, Some(A11yRole::Button), "Not Now").unwrap();
    let granted_btn: NodeId =
        cov_find_a11y(&app, Some(A11yRole::Button), "Already Allowed").unwrap();
    cov_click_node(&mut app, allow_btn);
    cov_click_node(&mut app, deny_btn);
    cov_click_node(&mut app, granted_btn);
    assert_eq!(allow_hits.get(), 1);
    assert_eq!(deny_hits.get(), 1);
    assert_eq!(granted_hits.get(), 0);
    assert_eq!(
        EuvPermissionPrompt::parse_permission("camera"),
        SystemPermission::Camera
    );
    assert_eq!(
        EuvPermissionPrompt::parse_status("granted"),
        PermissionStatus::Granted
    );
    theme.toggle_mode();
    let _: FrameStats = app.step_frame().expect("dark theme frame");
    clear_provided_theme();
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}
