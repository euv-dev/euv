use super::*;

fn headless_app(width_val: u32, height_val: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width_val, height_val)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).expect("headless app")
}

fn mouse_ev(point_coords: Point) -> PointerEvent {
    PointerEvent::new(
        1,
        PointerDevice::Mouse,
        point_coords,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    )
}

fn click_at(app: &mut App, point_coords: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    let cursor_point: PointerEvent = mouse_ev(point_coords);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, cursor_point));
    let _: FrameStats = app.step_frame().expect("step after click");
}

fn hover_at(app: &mut App, point_coords: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    let cursor_point: PointerEvent = mouse_ev(point_coords);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, cursor_point));
    let _: FrameStats = app.step_frame().expect("step after hover");
}

fn tick_anim(app: &mut App, total_secs: f32) {
    let mut rem: f32 = total_secs;
    while rem > 0.0 {
        let step: f32 = rem.min(0.05);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: bool = tree.tick_transitions(step);
            },
            (),
        );
        rem -= step;
    }
    let _: FrameStats = app.step_frame().expect("step after anim tick");
}

fn node_center(app: &App, nid: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let rect_bounds: Rect = tree
                .node_screen_bounds(nid)
                .unwrap_or_else(|| tree.get_node(nid).unwrap().get_layout_box().get_bounds());
            Point::new(
                rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    )
}

#[test]
fn uitc_3_all_34_themes_fresh_mount_radii_and_contrast() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            ReactiveRuntime::reset();
            clear_provided_theme();
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let geometry: ThemeGeometry = tokens.get_geometry();
            let expected_concentric: f32 =
                concentric_radius(geometry.get_radius_lg(), CONTROL_INSET);
            let route_sig: Signal<String> = Signal::new("/home".to_string());
            let tab_sig: Signal<usize> = Signal::new(0);
            let bc_sig: Signal<usize> = Signal::new(1);
            let page_sig: Signal<usize> = Signal::new(1);
            let step_sig: Signal<usize> = Signal::new(1);
            let acc_sig: Signal<Option<usize>> = Signal::new(Some(0));
            let toc_sig: Signal<usize> = Signal::new(0);
            let doc_slug: Signal<String> = Signal::new("intro".to_string());
            let mut app: App = headless_app(1280, 900);
            let sidebar_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let tabs_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let bnav_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let pag_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let steps_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let doctoc_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let docsec_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let s_c: Rc<Cell<NodeId>> = Rc::clone(&sidebar_ref);
            let t_c: Rc<Cell<NodeId>> = Rc::clone(&tabs_ref);
            let b_c: Rc<Cell<NodeId>> = Rc::clone(&bnav_ref);
            let pg_c: Rc<Cell<NodeId>> = Rc::clone(&pag_ref);
            let st_c: Rc<Cell<NodeId>> = Rc::clone(&steps_ref);
            let dt_c: Rc<Cell<NodeId>> = Rc::clone(&doctoc_ref);
            let ds_c: Rc<Cell<NodeId>> = Rc::clone(&docsec_ref);
            let _: NodeId = app.mount(move || {
                let nav_items: Vec<EuvNavItem> = vec![
                    EuvNavItem::new("/home".to_string(), "Home".to_string()).section("MAIN"),
                    EuvNavItem::new("/docs".to_string(), "Docs".to_string()).section("MAIN"),
                ];
                let sb: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
                let tb: NodeId =
                    EuvTabs::new(vec!["One".to_string(), "Two".to_string()], tab_sig, tokens)
                        .mount();
                let bn: NodeId = EuvBottomNav::new(nav_items.clone(), route_sig, tokens).mount();
                let bc: NodeId =
                    EuvBreadcrumb::new(vec!["Root".to_string(), "Guide".to_string()], tokens)
                        .active(bc_sig)
                        .mount();
                let pg: NodeId = EuvPagination::new(page_sig, 5, tokens).mount();
                let node_id: NodeId = EuvSteps::new(
                    vec![
                        "Draft".to_string(),
                        "Review".to_string(),
                        "Ship".to_string(),
                    ],
                    step_sig,
                    tokens,
                )
                .mount();
                let ac: NodeId = EuvAccordion::new(
                    vec![
                        EuvAccordionItem::new("First".to_string(), "Body one".to_string()),
                        EuvAccordionItem::new("Second".to_string(), "Body two".to_string()),
                    ],
                    acc_sig,
                    tokens,
                )
                .mount();
                let tc: NodeId = EuvToc::new(
                    vec!["Overview".to_string(), "API".to_string()],
                    toc_sig,
                    tokens,
                )
                .mount();
                let dt: NodeId = EuvDocToc::new(
                    vec![
                        EuvDocTocItem::new(2, "intro".to_string(), "Intro".to_string()),
                        EuvDocTocItem::new(3, "details".to_string(), "Details".to_string()),
                    ],
                    doc_slug,
                    tokens,
                )
                .mount();
                let dp: NodeId = EuvDocPager::new(
                    Some(EuvDocPagerLink::new(
                        "/home".to_string(),
                        "Home".to_string(),
                        "Guide".to_string(),
                    )),
                    Some(EuvDocPagerLink::new(
                        "/docs".to_string(),
                        "Docs".to_string(),
                        "Guide".to_string(),
                    )),
                    route_sig,
                    tokens,
                )
                .mount();
                let ds: NodeId = EuvDocSectionNav::new(
                    vec![EuvDocSectionGroup::new("Guide".to_string(), nav_items)],
                    route_sig,
                    tokens,
                )
                .mount();
                let dm: NodeId = EuvDocMetaBar::new("Guide".to_string(), 3, 420, tokens).mount();
                let div: NodeId = EuvDivider::horizontal(tokens).mount();
                s_c.set(sb);
                t_c.set(tb);
                b_c.set(bn);
                pg_c.set(pg);
                st_c.set(node_id);
                dt_c.set(dt);
                ds_c.set(ds);
                let row_secondary_style: Style = style! {
                    Width::Size(Length::Number(360.0))
                    Height::Size(Length::Number(SHELL_BOTTOM_NAV_HEIGHT))
                    Space::Padding(Edges::symmetric(CONTROL_INSET, CONTROL_INSET * 0.5))
                };
                let bnav_host: NodeId = view! {
                    row {
                        style: row_secondary_style
                        { bn }
                    }
                };
                EuvPage::new("Audit".to_string(), "All themes".to_string(), tokens)
                    .section(sb)
                    .section(tb)
                    .section(bnav_host)
                    .section(bc)
                    .section(pg)
                    .section(node_id)
                    .section(ac)
                    .section(tc)
                    .section(dt)
                    .section(dp)
                    .section(ds)
                    .section(dm)
                    .section(div)
                    .mount()
            });
            let _: FrameStats = app.step_frame().expect("step 34-theme frame");
            let (_, _, sb_active_fg): (Color, Color, Color) =
                EuvSidebarNav::item_colors(palette, true, false);
            let sb_active_bg: Color =
                blend_over(palette.get_primary().with_alpha(24), palette.get_card());
            assert!(contrast_ratio(sb_active_fg, sb_active_bg) >= CONTRAST_MIN_TEXT);
            let (sb_hov_bg, _, sb_hov_fg): (Color, Color, Color) =
                EuvSidebarNav::item_colors(palette, false, true);
            assert!(contrast_ratio(sb_hov_fg, sb_hov_bg) >= CONTRAST_MIN_TEXT);
            let (tab_bg, _, _, tab_fg): (Color, Color, Option<Shadow>, Color) =
                EuvTabs::tab_colors(tokens, true, false);
            assert!(contrast_ratio(tab_fg, tab_bg) >= CONTRAST_MIN_TEXT);
            let (tab_hov_bg, _, _, tab_hov_fg): (Color, Color, Option<Shadow>, Color) =
                EuvTabs::tab_colors(tokens, false, true);
            assert!(contrast_ratio(tab_hov_fg, tab_hov_bg) >= CONTRAST_MIN_TEXT);
            let (_, bn_active_fg): (Color, Color) = EuvBottomNav::tab_colors(palette, true, false);
            assert!(contrast_ratio(bn_active_fg, palette.get_primary()) >= CONTRAST_MIN_TEXT);
            let (bn_hov_bg, bn_hov_fg): (Color, Color) =
                EuvBottomNav::tab_colors(palette, false, true);
            assert!(contrast_ratio(bn_hov_fg, bn_hov_bg) >= CONTRAST_MIN_TEXT);
            let (done_bg, _, done_fg): (Color, Border, Color) = EuvSteps::step_colors(tokens, true);
            assert!(contrast_ratio(done_fg, done_bg) >= CONTRAST_MIN_TEXT);
            let (todo_bg, _, todo_fg): (Color, Border, Color) =
                EuvSteps::step_colors(tokens, false);
            assert!(contrast_ratio(todo_fg, todo_bg) >= CONTRAST_MIN_TEXT);
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let sb_rows: Vec<NodeId> = tree.children_vec(sidebar_ref.get());
                    let first_item_row: NodeId = sb_rows[1];
                    let sb_ind: NodeId = tree.first_child(first_item_row).unwrap();
                    assert_eq!(
                        tree.get_node(sb_ind)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius()
                            .get_top_left(),
                        RADIUS_PILL
                    );
                    let tab_root: NodeId = tabs_ref.get();
                    let tab_root_r: f32 = tree
                        .get_node(tab_root)
                        .unwrap()
                        .style_ref()
                        .get_paint()
                        .get_radius()
                        .get_top_left();
                    assert_eq!(tab_root_r, geometry.get_radius_lg());
                    let first_tab: NodeId = tree.first_child(tab_root).unwrap();
                    let first_tab_r: f32 = tree
                        .get_node(first_tab)
                        .unwrap()
                        .style_ref()
                        .get_paint()
                        .get_radius()
                        .get_top_left();
                    assert_eq!(first_tab_r, expected_concentric);
                    let step_items: Vec<NodeId> = tree.children_vec(steps_ref.get());
                    for step_row in step_items.into_iter() {
                        let circle: NodeId = tree.first_child(step_row).unwrap();
                        assert_eq!(
                            tree.get_node(circle)
                                .unwrap()
                                .style_ref()
                                .get_paint()
                                .get_radius()
                                .get_top_left(),
                            RADIUS_PILL
                        );
                    }
                    let pag_kids: Vec<NodeId> = tree.children_vec(pag_ref.get());
                    assert_eq!(pag_kids.len(), 3);
                    for kid in pag_kids.into_iter() {
                        let height_val: f32 = tree
                            .get_node(kid)
                            .unwrap()
                            .get_layout_box()
                            .get_bounds()
                            .get_height();
                        assert!((height_val - geometry.get_control_sm()).abs() <= 0.5);
                    }
                    let dt_kids: Vec<NodeId> = tree.children_vec(doctoc_ref.get());
                    let dt_bar: NodeId = tree.first_child(dt_kids[1]).unwrap();
                    assert_eq!(
                        tree.get_node(dt_bar)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius()
                            .get_top_left(),
                        RADIUS_PILL
                    );
                    let ds_group: NodeId = tree.first_child(docsec_ref.get()).unwrap();
                    let ds_parts: Vec<NodeId> = tree.children_vec(ds_group);
                    let ds_hdr_kids: Vec<NodeId> = tree.children_vec(ds_parts[0]);
                    let ds_badge: NodeId = ds_hdr_kids[1];
                    assert_eq!(
                        tree.get_node(ds_badge)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius()
                            .get_top_left(),
                        RADIUS_PILL
                    );
                    let ds_first_item: NodeId = tree.first_child(ds_parts[1]).unwrap();
                    let ds_ind: NodeId = tree.first_child(ds_first_item).unwrap();
                    assert_eq!(
                        tree.get_node(ds_ind)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius()
                            .get_top_left(),
                        RADIUS_PILL
                    );
                    let bn_kids: Vec<NodeId> = tree.children_vec(bnav_ref.get());
                    let track_kids: Vec<NodeId> = tree.children_vec(bn_kids[0]);
                    let ind_node: NodeId = tree.first_child(track_kids[1]).unwrap();
                    let pill_view: NodeId = tree.first_child(ind_node).unwrap();
                    assert_eq!(
                        tree.get_node(pill_view)
                            .unwrap()
                            .style_ref()
                            .get_paint()
                            .get_radius()
                            .get_top_left(),
                        expected_concentric
                    );
                },
                (),
            );
        }
    }
}

#[test]
fn uitc_3_bottom_nav_equal_inset_and_hover_gap_symmetry() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/home".to_string());
    let mut app: App = headless_app(390, 844);
    let bnav_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bn_c: Rc<Cell<NodeId>> = Rc::clone(&bnav_ref);
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/home".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
            EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            EuvNavItem::new("/stress".to_string(), "Stress".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route, tokens).mount();
        let bn: NodeId = EuvBottomNav::new(items, route, tokens).mount();
        bn_c.set(bn);
        let body: NodeId = view! { column { text { "Body" } } };
        EuvAppShell::new("Euv Studio".to_string(), sb, body, tokens)
            .route(route)
            .bottom_nav(bn)
            .show_fps(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("step bottom nav frame");
    let wid: WindowId = app.get_window_state().get_id();
    for (vp_w, vp_h) in [(390_u32, 844_u32), (500_u32, 844_u32), (768_u32, 1024_u32)].into_iter() {
        app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
        let _: FrameStats = app.step_frame().expect("step resized bottom nav");
        let (host_inner, pill_r, inner_pills, tab_cols): (Rect, Rect, Vec<Rect>, Vec<NodeId>) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let bn_id: NodeId = bnav_ref.get();
                    let host_id: NodeId = tree.get_node(bn_id).unwrap().parent_id().unwrap();
                    let host_n: &SceneNode = tree.get_node(host_id).unwrap();
                    let host_b: Rect = host_n.get_layout_box().get_bounds();
                    let border_width: f32 = host_n.style_ref().get_paint().get_border().get_width();
                    let inner_host: Rect = Rect::new(
                        host_b.get_x() + border_width,
                        host_b.get_y() + border_width,
                        host_b.get_width() - border_width * 2.0,
                        host_b.get_height() - border_width * 2.0,
                    );
                    let bn_kids: Vec<NodeId> = tree.children_vec(bn_id);
                    let track_kids: Vec<NodeId> = tree.children_vec(bn_kids[0]);
                    let ind_node: NodeId = tree.first_child(track_kids[1]).unwrap();
                    let pill_node: NodeId = tree.first_child(ind_node).unwrap();
                    let pill_rect: Rect = tree.node_screen_bounds(pill_node).unwrap();
                    let mut col_rects: Vec<Rect> = Vec::new();
                    let mut col_ids: Vec<NodeId> = Vec::new();
                    for &slot_id in bn_kids.iter().skip(1) {
                        let col_id: NodeId = tree.first_child(slot_id).unwrap();
                        col_ids.push(col_id);
                        col_rects.push(tree.node_screen_bounds(col_id).unwrap());
                    }
                    (inner_host, pill_rect, col_rects, col_ids)
                },
                (Rect::default(), Rect::default(), Vec::new(), Vec::new()),
            );
        assert_eq!(inner_pills.len(), 4);
        let top_gap: f32 = pill_r.get_y() - host_inner.get_y();
        let bot_gap: f32 = host_inner.bottom() - pill_r.bottom();
        let left_gap: f32 = inner_pills[0].get_x() - host_inner.get_x();
        let right_gap: f32 = host_inner.right() - inner_pills[3].right();
        let active_to_adj_gap: f32 = inner_pills[1].get_x() - pill_r.right();
        assert!((top_gap - CONTROL_INSET).abs() <= 0.5);
        assert!((bot_gap - CONTROL_INSET).abs() <= 0.5);
        assert!((left_gap - CONTROL_INSET).abs() <= 0.5);
        assert!((right_gap - CONTROL_INSET).abs() <= 0.5);
        assert!((active_to_adj_gap - CONTROL_INSET).abs() <= 0.5);
        assert!((pill_r.get_x() - inner_pills[0].get_x()).abs() <= 0.5);
        assert!((pill_r.get_width() - inner_pills[0].get_width()).abs() <= 0.5);
        assert!((pill_r.get_y() - inner_pills[0].get_y()).abs() <= 0.5);
        assert!((pill_r.get_height() - inner_pills[0].get_height()).abs() <= 0.5);
        let tab1_center: Point = node_center(&app, tab_cols[1]);
        hover_at(&mut app, tab1_center);
        let palette: ThemePalette = tokens.get_palette();
        let expected_idle: SurfaceColors =
            palette.interaction_colors(InteractionRole::NavItem, false, false, false);
        let expected_hov: SurfaceColors =
            palette.interaction_colors(InteractionRole::NavItem, false, true, false);
        assert_eq!(expected_hov.get_fg(), expected_idle.get_fg());
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let col1_bg: Option<Color> = tree
                    .get_node(tab_cols[1])
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color();
                assert_eq!(col1_bg, Some(expected_hov.get_bg()));
                let col1_kids: Vec<NodeId> = tree.children_vec(tab_cols[1]);
                let lbl1_fg: Color = tree
                    .get_node(col1_kids[1])
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color();
                assert_eq!(lbl1_fg, expected_idle.get_fg());
                assert!(contrast_ratio(lbl1_fg, expected_hov.get_bg()) >= CONTRAST_MIN_TEXT);
                let col0_bg: Option<Color> = tree
                    .get_node(tab_cols[0])
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color();
                assert_eq!(col0_bg, Some(COLOR_TRANSPARENT));
            },
            (),
        );
    }
}

#[test]
fn uitc_3_shell_topbar_uniform_32px_and_fluid_page_and_padding() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let geometry: ThemeGeometry = tokens.get_geometry();
    let palette: ThemePalette = tokens.get_palette();
    assert_eq!(SHELL_TOPBAR_CONTROL_HEIGHT, 32.0);
    let route: Signal<String> = Signal::new("/".to_string());
    let pad_sig: Signal<Edges> = Signal::new(Edges::default());
    let fluid_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let capped_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let f_c: Rc<Cell<NodeId>> = Rc::clone(&fluid_ref);
    let c_c: Rc<Cell<NodeId>> = Rc::clone(&capped_ref);
    let mut app: App = headless_app(1440, 900);
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![EuvNavItem::new("/".to_string(), "Home".to_string())];
        let sb: NodeId = EuvSidebarNav::new(items, route, tokens).mount();
        let fluid: NodeId =
            EuvPage::new("Fluid".to_string(), "Full width".to_string(), tokens).mount();
        let capped: NodeId = EuvPage::new("Capped".to_string(), "Opt-in".to_string(), tokens)
            .style(style! {
                Width::Max(Length::Number(720.0))
            })
            .mount();
        f_c.set(fluid);
        c_c.set(capped);
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let content: NodeId = view! {
            column {
                style: column_secondary_style
                { fluid }
                { capped }
            }
        };
        EuvAppShell::new("Euv Studio".to_string(), sb, content, tokens)
            .route(route)
            .page_padding(pad_sig)
            .show_fps(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("step wide shell");
    let wide_pad: Edges = pad_sig.get_untracked();
    assert!((wide_pad.get_left() - SPACE_MD).abs() <= 0.5);
    assert!((wide_pad.get_top() - SPACE_MD).abs() <= 0.5);
    let (fluid_w, capped_w): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let fw: f32 = tree
                .get_node(fluid_ref.get())
                .unwrap()
                .get_layout_box()
                .get_bounds()
                .get_width();
            let cw: f32 = tree
                .get_node(capped_ref.get())
                .unwrap()
                .get_layout_box()
                .get_bounds()
                .get_width();
            (fw, cw)
        },
        (0.0, 0.0),
    );
    assert!(fluid_w > 1040.0);
    assert!((719.0..=720.5).contains(&capped_w));
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().expect("step compact shell");
    let compact_pad: Edges = pad_sig.get_untracked();
    assert!((compact_pad.get_left() - SPACE_SM).abs() <= 0.5);
    assert!((compact_pad.get_top() - SPACE_SM).abs() <= 0.5);
    let checked_controls: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut count: usize = 0;
            for item_count in tree.get_nodes().iter() {
                if !item_count.get_alive() {
                    continue;
                }
                let label_text: Option<&str> = item_count
                    .a11y_props_ref()
                    .map(|alpha_val: &A11yProps| alpha_val.get_label().as_str());
                if matches!(label_text, Some("Live FPS" | "Menu" | "Euv Studio")) {
                    let lay: LayoutStyle = item_count.style_ref().get_layout();
                    let paint: PaintStyle = item_count.style_ref().get_paint();
                    assert_eq!(
                        lay.get_height(),
                        Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT)
                    );
                    assert_eq!(paint.get_radius().get_top_left(), geometry.get_radius_md());
                    assert_eq!(paint.background_color(), Some(palette.get_background()));
                    assert_eq!(paint.get_border().get_color(), palette.get_border());
                    count += 1;
                }
            }
            count
        },
        0,
    );
    assert!(checked_controls >= 4);
}

#[test]
fn uitc_3_shell_drawer_animated_close_and_reopen_mid_exit() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/".to_string());
    let mut app: App = headless_app(390, 844);
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items, route, tokens).mount();
        let content: NodeId = view! { column { text { "Main" } } };
        EuvAppShell::new("Acme".to_string(), sb, content, tokens)
            .route(route)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("step initial drawer shell");
    let (menu_btn, portal_id, grabber_id): (NodeId, NodeId, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut m_btn: NodeId = NodeId::default();
            let mut p_id: NodeId = NodeId::default();
            let mut g_id: NodeId = NodeId::default();
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if item_count
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == "Menu")
                {
                    m_btn = nid;
                }
                if matches!(item_count.get_kind(), NodeKind::Portal)
                    && item_count.style_ref().get_layout().get_z_index() == Z_INDEX_DRAWER
                {
                    p_id = nid;
                    let panel: NodeId = tree.first_child(nid).unwrap();
                    let panel_kids: Vec<NodeId> = tree.children_vec(panel);
                    g_id = panel_kids[1];
                }
            }
            (m_btn, p_id, g_id)
        },
        (NodeId::default(), NodeId::default(), NodeId::default()),
    );
    assert_ne!(menu_btn, NodeId::default());
    assert_ne!(portal_id, NodeId::default());
    let menu_pt: Point = node_center(&app, menu_btn);
    click_at(&mut app, menu_pt);
    tick_anim(&mut app, 0.40);
    let (open_disp, open_pe): (Display, PointerEvents) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let computed_style: Style = tree.get_node(portal_id).unwrap().get_style();
            (
                computed_style.get_layout().get_display(),
                computed_style.get_paint().get_pointer_events(),
            )
        },
        (Display::None, PointerEvents::None),
    );
    assert_eq!(open_disp, Display::Flex);
    assert_eq!(open_pe, PointerEvents::Auto);
    click_at(&mut app, Point::new(360.0, 420.0));
    let (closing_disp, closing_pe): (Display, PointerEvents) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let element_style: Style = tree.get_node(portal_id).unwrap().get_style();
            (
                element_style.get_layout().get_display(),
                element_style.get_paint().get_pointer_events(),
            )
        },
        (Display::None, PointerEvents::Auto),
    );
    assert_eq!(closing_disp, Display::Flex);
    assert_eq!(closing_pe, PointerEvents::None);
    tick_anim(&mut app, 0.40);
    let closed_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(portal_id)
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(closed_disp, Display::None);
    click_at(&mut app, menu_pt);
    tick_anim(&mut app, 0.40);
    click_at(&mut app, Point::new(360.0, 420.0));
    tick_anim(&mut app, 0.06);
    click_at(&mut app, menu_pt);
    tick_anim(&mut app, 0.40);
    let (reopen_disp, reopen_pe): (Display, PointerEvents) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let resolved_style: Style = tree.get_node(portal_id).unwrap().get_style();
            (
                resolved_style.get_layout().get_display(),
                resolved_style.get_paint().get_pointer_events(),
            )
        },
        (Display::None, PointerEvents::None),
    );
    assert_eq!(reopen_disp, Display::Flex);
    assert_eq!(reopen_pe, PointerEvents::Auto);
    let grab_pt: Point = node_center(&app, grabber_id);
    let wid: WindowId = app.get_window_state().get_id();
    let ev_down: PointerEvent = mouse_ev(grab_pt);
    let ev_move: PointerEvent = mouse_ev(Point::new(grab_pt.get_x() - 80.0, grab_pt.get_y()));
    let ev_up: PointerEvent = mouse_ev(Point::new(grab_pt.get_x() - 80.0, grab_pt.get_y()));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev_down));
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ev_move));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev_up));
    let _: FrameStats = app.step_frame().expect("step drag release");
    let (drag_disp, drag_pe): (Display, PointerEvents) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let node_style: Style = tree.get_node(portal_id).unwrap().get_style();
            (
                node_style.get_layout().get_display(),
                node_style.get_paint().get_pointer_events(),
            )
        },
        (Display::None, PointerEvents::Auto),
    );
    assert_eq!(drag_disp, Display::Flex);
    assert_eq!(drag_pe, PointerEvents::None);
    tick_anim(&mut app, 0.40);
    let final_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(portal_id)
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(final_disp, Display::None);
}

#[test]
fn uitc_3_live_theme_switch_then_interact_no_stale_colors() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme_state.clone());
    let init_tokens: ThemeTokens = theme_state.get_tokens().get();
    let route_sig: Signal<String> = Signal::new("/a".to_string());
    let tab_sig: Signal<usize> = Signal::new(0);
    let bc_sig: Signal<usize> = Signal::new(0);
    let step_sig: Signal<usize> = Signal::new(0);
    let acc_sig: Signal<Option<usize>> = Signal::new(None);
    let toc_sig: Signal<usize> = Signal::new(0);
    let doc_slug: Signal<String> = Signal::new("s1".to_string());
    let mut app: App = headless_app(1024, 900);
    let sb_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tb_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bc_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let st_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ac_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tc_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dt_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ds_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sb_c: Rc<Cell<NodeId>> = Rc::clone(&sb_ref);
    let tb_c: Rc<Cell<NodeId>> = Rc::clone(&tb_ref);
    let bn_c: Rc<Cell<NodeId>> = Rc::clone(&bn_ref);
    let bc_c: Rc<Cell<NodeId>> = Rc::clone(&bc_ref);
    let st_c: Rc<Cell<NodeId>> = Rc::clone(&st_ref);
    let ac_c: Rc<Cell<NodeId>> = Rc::clone(&ac_ref);
    let tc_c: Rc<Cell<NodeId>> = Rc::clone(&tc_ref);
    let dt_c: Rc<Cell<NodeId>> = Rc::clone(&dt_ref);
    let ds_c: Rc<Cell<NodeId>> = Rc::clone(&ds_ref);
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/a".to_string(), "Alpha".to_string()),
            EuvNavItem::new("/b".to_string(), "Beta".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, init_tokens).mount();
        let tb: NodeId = EuvTabs::new(
            vec!["T1".to_string(), "T2".to_string()],
            tab_sig,
            init_tokens,
        )
        .mount();
        let bn: NodeId = EuvBottomNav::new(items.clone(), route_sig, init_tokens).mount();
        let bc: NodeId = EuvBreadcrumb::new(
            vec!["Home".to_string(), "Settings".to_string()],
            init_tokens,
        )
        .active(bc_sig)
        .mount();
        let node_id: NodeId = EuvSteps::new(
            vec!["Step1".to_string(), "Step2".to_string()],
            step_sig,
            init_tokens,
        )
        .mount();
        let ac: NodeId = EuvAccordion::new(
            vec![
                EuvAccordionItem::new("Q1".to_string(), "Answer 1".to_string()),
                EuvAccordionItem::new("Q2".to_string(), "Answer 2".to_string()),
            ],
            acc_sig,
            init_tokens,
        )
        .mount();
        let tc: NodeId = EuvToc::new(
            vec!["Sec1".to_string(), "Sec2".to_string()],
            toc_sig,
            init_tokens,
        )
        .mount();
        let dt: NodeId = EuvDocToc::new(
            vec![
                EuvDocTocItem::new(2, "s1".to_string(), "S1".to_string()),
                EuvDocTocItem::new(2, "s2".to_string(), "S2".to_string()),
            ],
            doc_slug,
            init_tokens,
        )
        .mount();
        let ds: NodeId = EuvDocSectionNav::new(
            vec![EuvDocSectionGroup::new("Docs".to_string(), items)],
            route_sig,
            init_tokens,
        )
        .mount();
        sb_c.set(sb);
        tb_c.set(tb);
        bn_c.set(bn);
        bc_c.set(bc);
        st_c.set(node_id);
        ac_c.set(ac);
        tc_c.set(tc);
        dt_c.set(dt);
        ds_c.set(ds);
        let row_style: Style = style! {
            Width::Size(Length::Number(320.0))
            Height::Size(Length::Number(SHELL_BOTTOM_NAV_HEIGHT))
            Space::Padding(Edges::symmetric(CONTROL_INSET, CONTROL_INSET * 0.5))
        };
        let bn_host: NodeId = view! {
            row {
                style: row_style
                { bn }
            }
        };
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_style
                { sb }
                { tb }
                { bn_host }
                { bc }
                { node_id }
                { ac }
                { tc }
                { dt }
                { ds }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("step initial live theme");
    theme_state.select_scheme(DesignScheme::Cupertino);
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("step switched theme");
    let live_tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Cupertino, ThemeMode::Dark);
    let live_p: ThemePalette = live_tok.get_palette();
    let _: bool = route_sig.set_if_changed("/b".to_string());
    let _: bool = tab_sig.set_if_changed(1);
    let _: bool = bc_sig.set_if_changed(1);
    let _: bool = step_sig.set_if_changed(1);
    let _: bool = toc_sig.set_if_changed(1);
    let _: bool = doc_slug.set_if_changed("s2".to_string());
    let _: FrameStats = app.step_frame().expect("step after state mutations");
    let acc_cards: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(ac_ref.get()),
        Vec::new(),
    );
    let acc_hdr0: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(acc_cards[0]).unwrap(),
        NodeId::default(),
    );
    let acc_body0: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(acc_cards[0])[1],
        NodeId::default(),
    );
    let acc_hdr1: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(acc_cards[1]).unwrap(),
        NodeId::default(),
    );
    let acc_body1: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(acc_cards[1])[1],
        NodeId::default(),
    );
    let hdr0_pt: Point = node_center(&app, acc_hdr0);
    click_at(&mut app, hdr0_pt);
    assert_eq!(acc_sig.get_untracked(), Some(0));
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert_eq!(
                tree.get_node(acc_body0)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_display(),
                Display::Flex
            );
            assert_eq!(
                tree.get_node(acc_body1)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_display(),
                Display::None
            );
        },
        (),
    );
    let hdr1_pt: Point = node_center(&app, acc_hdr1);
    click_at(&mut app, hdr1_pt);
    assert_eq!(acc_sig.get_untracked(), Some(1));
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert_eq!(
                tree.get_node(acc_body0)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_display(),
                Display::None
            );
            assert_eq!(
                tree.get_node(acc_body1)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_display(),
                Display::Flex
            );
        },
        (),
    );
    let hdr1_pt2: Point = node_center(&app, acc_hdr1);
    click_at(&mut app, hdr1_pt2);
    assert_eq!(acc_sig.get_untracked(), None);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert_eq!(
                tree.get_node(acc_body1)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_display(),
                Display::None
            );
            let sb_row1: NodeId = tree.children_vec(sb_ref.get())[1];
            let sb_ind1: NodeId = tree.first_child(sb_row1).unwrap();
            assert_eq!(
                tree.get_node(sb_ind1)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(live_p.get_primary())
            );
            let tab1: NodeId = tree.children_vec(tb_ref.get())[1];
            let tab1_lbl: NodeId = tree.first_child(tab1).unwrap();
            let pill_surf: SurfaceColors =
                live_p.interaction_colors(InteractionRole::SegmentedPill, true, false, false);
            assert_eq!(
                tree.get_node(tab1)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(pill_surf.get_bg())
            );
            assert_eq!(
                tree.get_node(tab1_lbl)
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color(),
                pill_surf.get_fg()
            );
            let bn_kids: Vec<NodeId> = tree.children_vec(bn_ref.get());
            let pill_node: NodeId = tree
                .first_child(tree.first_child(tree.children_vec(bn_kids[0])[1]).unwrap())
                .unwrap();
            assert_eq!(
                tree.get_node(pill_node)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(live_p.get_primary())
            );
            let bc_kids: Vec<NodeId> = tree.children_vec(bc_ref.get());
            let bc_seg1_txt: NodeId = tree.first_child(bc_kids[2]).unwrap();
            assert_eq!(
                tree.get_node(bc_seg1_txt)
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color(),
                live_p.surface(SurfaceRole::Background).get_fg()
            );
            let step1_row: NodeId = tree.children_vec(st_ref.get())[1];
            let step1_circle: NodeId = tree.first_child(step1_row).unwrap();
            assert_eq!(
                tree.get_node(step1_circle)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(live_p.get_primary())
            );
            let toc_kids: Vec<NodeId> = tree.children_vec(tc_ref.get());
            let toc_row1: NodeId = toc_kids[2];
            let toc_lbl1: NodeId = tree.first_child(toc_row1).unwrap();
            let nav_active_surf: SurfaceColors =
                live_p.interaction_colors(InteractionRole::NavItem, true, false, false);
            assert_eq!(
                tree.get_node(toc_row1)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(nav_active_surf.get_bg())
            );
            assert_eq!(
                tree.get_node(toc_lbl1)
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color(),
                nav_active_surf.get_fg()
            );
            let dt_kids: Vec<NodeId> = tree.children_vec(dt_ref.get());
            let dt_bar1: NodeId = tree.first_child(dt_kids[2]).unwrap();
            assert_eq!(
                tree.get_node(dt_bar1)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(live_p.get_primary())
            );
            let ds_group: NodeId = tree.first_child(ds_ref.get()).unwrap();
            let ds_parts: Vec<NodeId> = tree.children_vec(ds_group);
            let ds_badge: NodeId = tree.children_vec(ds_parts[0])[1];
            let ds_badge_txt: NodeId = tree.first_child(ds_badge).unwrap();
            let expected_badge_fg: Color =
                live_p.readable_foreground_with(live_p.get_muted_foreground(), live_p.get_muted());
            assert_eq!(
                tree.get_node(ds_badge_txt)
                    .unwrap()
                    .style_ref()
                    .get_text()
                    .get_color(),
                expected_badge_fg
            );
            let ds_item1: NodeId = tree.children_vec(ds_parts[1])[1];
            let ds_ind1: NodeId = tree.first_child(ds_item1).unwrap();
            assert_eq!(
                tree.get_node(ds_ind1)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(live_p.get_primary())
            );
        },
        (),
    );
    clear_provided_theme();
}

#[test]
fn uitc_3_unified_motion_tokens_reduced_motion_and_wider_dock_utilization() {
    ReactiveRuntime::reset();
    assert!((MOTION_MICRO_SECS - 0.22).abs() <= 1e-6);
    assert!((MOTION_STANDARD_SECS - 0.30).abs() <= 1e-6);
    assert!((MOTION_EMPHASIZED_SECS - 0.36).abs() <= 1e-6);
    assert_eq!(MOTION_EASE_ENTER, Easing::EaseOutQuint);
    assert_eq!(MOTION_EASE_EXIT, Easing::EaseOutCubic);
    let reduced_sig: Signal<bool> = ThemeTokens::use_reduced_motion();
    set_reduced_motion(false);
    assert!(!is_reduced_motion());
    assert!((ThemeTokens::motion_duration(MOTION_MICRO_SECS) - MOTION_MICRO_SECS).abs() <= 1e-6);
    assert!(
        (ThemeTokens::motion_duration(MOTION_STANDARD_SECS) - MOTION_STANDARD_SECS).abs() <= 1e-6
    );
    assert!(
        (ThemeTokens::motion_duration(MOTION_EMPHASIZED_SECS) - MOTION_EMPHASIZED_SECS).abs()
            <= 1e-6
    );
    let _: bool = reduced_sig.set_if_changed(true);
    assert!(is_reduced_motion());
    assert!((ThemeTokens::motion_duration(MOTION_MICRO_SECS) - MOTION_REDUCED_SECS).abs() <= 1e-6);
    assert!(
        (ThemeTokens::motion_duration(MOTION_STANDARD_SECS) - MOTION_REDUCED_SECS).abs() <= 1e-6
    );
    assert!(
        (ThemeTokens::motion_duration(MOTION_EMPHASIZED_SECS) - MOTION_REDUCED_SECS).abs() <= 1e-6
    );
    set_reduced_motion(false);
    assert!(!reduced_sig.get_untracked());
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/home".to_string());
    let mut app: App = headless_app(844, 390);
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/home".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
            EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            EuvNavItem::new("/settings".to_string(), "Settings".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route, tokens).mount();
        let bn: NodeId = EuvBottomNav::new(items, route, tokens).mount();
        let body: NodeId = view! { column { text { "Body" } } };
        EuvAppShell::new("Euv Studio".to_string(), sb, body, tokens)
            .route(route)
            .bottom_nav(bn)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("step wide mobile dock");
    let wide_dock_w: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .find_map(|scene_node: &SceneNode| {
                    let lay: LayoutStyle = scene_node.style_ref().get_layout();
                    if scene_node.get_alive()
                        && lay.get_position() == Position::Fixed
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() != Display::None
                    {
                        Some(scene_node.get_layout_box().get_bounds().get_width())
                    } else {
                        None
                    }
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!((wide_dock_w - 540.0).abs() <= 1.0);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().expect("step desktop hides dock");
    let desktop_dock_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .find_map(|target_node: &SceneNode| {
                    let lay: LayoutStyle = target_node.style_ref().get_layout();
                    if target_node.get_alive()
                        && lay.get_position() == Position::Fixed
                        && lay.get_z_index() == Z_INDEX_CHROME
                    {
                        Some(lay.get_display())
                    } else {
                        None
                    }
                })
                .unwrap_or(Display::Flex)
        },
        Display::Flex,
    );
    assert_eq!(desktop_dock_disp, Display::None);
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().expect("step compact dock");
    let compact_dock_w: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .find_map(|node_entry: &SceneNode| {
                    let lay: LayoutStyle = node_entry.style_ref().get_layout();
                    if node_entry.get_alive()
                        && lay.get_position() == Position::Fixed
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && lay.bottom_offset().is_some()
                    {
                        Some(node_entry.get_layout_box().get_bounds().get_width())
                    } else {
                        None
                    }
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!((compact_dock_w - 370.0).abs() <= 1.0);
}
