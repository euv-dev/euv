use super::*;

fn make_headless_app(width: u32, height: u32) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).expect("headless app")
}

fn find_viewport_horizontal_overflows(app: &App, max_width: f32) -> Vec<(u32, f32, f32)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut bad: Vec<(u32, f32, f32)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(rect) = tree.node_screen_bounds(nid) {
                    let right_edge: f32 = rect.get_x() + rect.get_width();
                    if rect.get_width() > 0.5
                        && (rect.get_x() < -1.0 || right_edge > max_width + 1.5)
                    {
                        bad.push((idx as u32, rect.get_x(), right_edge));
                    }
                }
            }
            bad
        },
        Vec::new(),
    )
}

fn find_vertical_rail_divider(app: &App) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                let lay: LayoutStyle = node.style_ref().get_layout();
                if lay.get_position() == Position::Fixed
                    && lay.get_display() == Display::Flex
                    && lay.get_z_index() == Z_INDEX_CHROME
                    && matches!(lay.get_width(), Length::Number(w) if w > 0.5 && w <= 2.5)
                    && matches!(lay.get_height(), Length::Number(h) if h >= 600.0)
                {
                    return Some(node.get_layout_box().get_bounds());
                }
            }
            None
        },
        None,
    )
}

fn find_full_width_bottom_skirt_wrappers(app: &App, vp_w: f32, vp_h: f32) -> Vec<(u32, Rect)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut skirts: Vec<(u32, Rect)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                let lay: LayoutStyle = node.style_ref().get_layout();
                if lay.get_position() != Position::Fixed && lay.get_position() != Position::Absolute
                {
                    continue;
                }
                let has_opaque_bg: bool = node
                    .style_ref()
                    .get_paint()
                    .background_color()
                    .is_some_and(|col: Color| col.get_alpha() > 0);
                if !has_opaque_bg {
                    continue;
                }
                if let Some(rect) = tree.node_screen_bounds(nid)
                    && rect.get_y() >= vp_h - 120.0
                    && rect.get_height() <= 120.0
                    && rect.get_width() >= vp_w - 2.0
                {
                    skirts.push((idx as u32, rect));
                }
            }
            skirts
        },
        Vec::new(),
    )
}

fn node_display_and_opacity(app: &App, node_id: NodeId) -> (Display, f32) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .map(|node: &SceneNode| {
                    (
                        node.style_ref().get_layout().get_display(),
                        node.style_ref().get_paint().get_opacity(),
                    )
                })
                .unwrap_or((Display::None, 0.0))
        },
        (Display::None, 0.0),
    )
}

fn has_active_transition(app: &App, node_id: NodeId) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_transitions()
                .iter()
                .any(|tr: &NodeTransition| tr.get_node() == node_id)
        },
        false,
    )
}

fn tick_scene_transitions(app: &App, dt: f32) {
    let mut remaining: f32 = dt.max(0.0);
    while remaining > 1.0e-5 {
        let step: f32 = remaining.min(0.04);
        let _: bool = app
            .get_scene()
            .with_write(|tree: &mut SceneTree| tree.tick_transitions(step), false);
        remaining -= step;
    }
}

fn dispatch_mouse_click(app: &mut App, x: f32, y: f32, button: PointerButton) {
    let wid: WindowId = app.get_window_state().get_id();
    let ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        Point::new(x, y),
        button,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(x, y)));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
}

fn collect_visible_texts(app: &App) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut texts: Vec<String> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(ref content) = *node.get_kind() {
                    texts.push(content.clone());
                }
            }
            texts
        },
        Vec::new(),
    )
}

#[test]
fn all_themes_emit_zero_blur_elevation_shadows() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in schemes.into_iter() {
        for mode in modes.into_iter() {
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let geom: ThemeGeometry = tokens.get_geometry();
            let shadows: [(&str, Shadow); 4] = [
                ("xs", geom.get_shadow_xs()),
                ("sm", geom.get_shadow_sm()),
                ("md", geom.get_shadow_md()),
                ("lg", geom.get_shadow_lg()),
            ];
            for (tier, sh) in shadows.into_iter() {
                assert_eq!(
                    sh.get_blur_radius(),
                    0.0,
                    "{scheme:?} {mode:?} shadow_{tier} must have zero blur_radius"
                );
                assert_eq!(
                    sh.get_spread_radius(),
                    0.0,
                    "{scheme:?} {mode:?} shadow_{tier} must have zero spread_radius"
                );
                assert_eq!(
                    sh.get_offset_x(),
                    0.0,
                    "{scheme:?} {mode:?} shadow_{tier} must have zero offset_x"
                );
                assert_eq!(
                    sh.get_offset_y(),
                    0.0,
                    "{scheme:?} {mode:?} shadow_{tier} must have zero offset_y"
                );
                assert_eq!(
                    sh.get_color().get_alpha(),
                    0,
                    "{scheme:?} {mode:?} shadow_{tier} must be fully transparent"
                );
            }
        }
    }
}

#[test]
fn narrow_mobile_and_iphone_duo_layout_containment_and_floating_dock_contract() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    ThemeTokens::set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/home".to_string());
    let seg_sig: Signal<usize> = Signal::new(0);
    let casc_path: Signal<Vec<String>> = Signal::new(vec!["us".to_string(), "ca".to_string()]);
    let casc_open: Signal<bool> = Signal::new(true);
    let lead_val: Signal<String> = Signal::new("https://euv.rs/api".to_string());
    let search_val: Signal<String> = Signal::new("layout".to_string());
    let bnav_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bnav_cap: Rc<Cell<NodeId>> = Rc::clone(&bnav_cell);
    let input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_cap: Rc<Cell<NodeId>> = Rc::clone(&input_cell);
    let dynamic_json: &str = r#"{
        "title": "Dual Input Row",
        "subtitle": "Narrow shrink verification",
        "initial_state": { "first": "Alpha", "second": "Beta" },
        "root": {
            "type": "row",
            "children": [
                { "type": "input", "state_key": "first", "placeholder": "First value" },
                { "type": "input", "state_key": "second", "placeholder": "Second value" }
            ]
        }
    }"#;
    let dynamic_spec: AiDynamicSpec =
        parse_ai_dynamic_spec(dynamic_json).expect("valid dual-input dynamic spec");
    let mut app: App = make_headless_app(320, 640);
    let wid: WindowId = app.get_window_state().get_id();
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = safe_sig.set(SafeAreaInsets::new(24.0, 0.0, 16.0, 0.0));
    let _: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/home".to_string(), "Home".to_string()),
            EuvNavItem::new("/tools".to_string(), "Tools".to_string()),
            EuvNavItem::new("/settings".to_string(), "Settings".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();
        bnav_cap.set(bottom);
        let tb_left: NodeId = EuvButton::new("Back".to_string(), tokens)
            .size(EuvButtonSize::Small)
            .mount();
        let tb_center: NodeId = EuvTag::new(
            "CenterToolbarSlotNarrowShrinkCheck".to_string(),
            EuvTone::Primary,
            tokens,
        )
        .mount();
        let tb_right: NodeId = EuvButton::new("Run".to_string(), tokens)
            .size(EuvButtonSize::Small)
            .mount();
        let toolbar: NodeId = EuvToolbar::new(tokens)
            .left_item(tb_left)
            .center_item(tb_center)
            .right_item(tb_right)
            .mount();
        let cascader: NodeId = EuvCascader::new(
            vec![
                EuvCascaderOption::new("us".to_string(), "United States".to_string()).children(
                    vec![
                        EuvCascaderOption::new("ca".to_string(), "California".to_string()),
                        EuvCascaderOption::new("ny".to_string(), "New York".to_string()),
                    ],
                ),
                EuvCascaderOption::new("eu".to_string(), "European Union".to_string()).child(
                    EuvCascaderOption::new("de".to_string(), "Germany".to_string()),
                ),
            ],
            casc_path,
            casc_open,
            tokens,
        )
        .mount();
        let segmented: NodeId = EuvSegmented::new(
            vec![
                "Overview".to_string(),
                "Metrics".to_string(),
                "Traces".to_string(),
                "Alerts".to_string(),
            ],
            seg_sig,
            tokens,
        )
        .mount();
        let ai_dyn: NodeId = EuvAiDynamicUi::from_spec(dynamic_spec, tokens).mount();
        let lead_badge: NodeId = view! { text { "URL" } };
        let leading_input: NodeId = EuvInput::new(lead_val, "Endpoint".to_string(), tokens)
            .leading(lead_badge)
            .mount();
        input_cap.set(leading_input);
        let search_bar: NodeId = EuvSearchBar::new(search_val, tokens)
            .placeholder("Search components")
            .shortcut("⌘K")
            .mount();
        let card: NodeId = EuvCard::new(
            "Narrow Mobile Adaptive Card Header Wrapping Verification".to_string(),
            tokens,
        )
        .subtitle(
            "Verifies zero horizontal clipping across 320dp, 360dp, and iPhone Duo".to_string(),
        )
        .child(leading_input)
        .child(search_bar)
        .mount();
        let body_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
        };
        let body: NodeId = view! {
            column {
                style: body_st
                { toolbar }
                { segmented }
                { ai_dyn }
                { card }
                { cascader }
            }
        };
        EuvAppShell::new("Euv".to_string(), sidebar, body, tokens)
            .bottom_nav(bottom)
            .route_signal(Some(route_sig))
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("320dp frame 1");
    let _: FrameStats = app.step_frame().expect("320dp frame 2");
    let input_root_id: NodeId = input_cell.get();
    let (lead_bounds, inner_input_bounds, inner_pad_left): (Rect, Rect, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(input_root_id);
                let mut lead_b: Rect = Rect::default();
                let mut in_b: Rect = Rect::default();
                let mut pad_l: f32 = 0.0;
                for cid in kids.into_iter() {
                    if let Some(node) = tree.get_node(cid) {
                        let bounds: Rect = tree.node_screen_bounds(cid).unwrap_or_default();
                        if matches!(node.get_kind(), NodeKind::Input(_)) {
                            in_b = bounds;
                            pad_l = node.style_ref().get_layout().get_padding().get_left();
                        } else if lead_b.get_width() <= 0.0 {
                            lead_b = bounds;
                        }
                    }
                }
                (lead_b, in_b, pad_l)
            },
            (Rect::default(), Rect::default(), 0.0),
        );
    assert!(
        lead_bounds.get_width() > 0.0 && inner_input_bounds.get_width() > 0.0,
        "EuvInput leading slot and editable area must both have positive width"
    );
    assert!(
        lead_bounds.get_x() + lead_bounds.get_width() <= inner_input_bounds.get_x() + 0.5,
        "EuvInput leading slot must never overlap editable text area: lead={lead_bounds:?}, input={inner_input_bounds:?}"
    );
    let lead_cy: f32 = lead_bounds.get_y() + lead_bounds.get_height() * 0.5;
    let input_cy: f32 = inner_input_bounds.get_y() + inner_input_bounds.get_height() * 0.5;
    assert!(
        (lead_cy - input_cy).abs() <= 2.5,
        "EuvInput leading slot must sit on same horizontal centerline as editable area"
    );
    assert!(
        inner_pad_left >= SPACE_SM - 0.1,
        "EuvInput with leading slot must reserve at least SPACE_SM ({SPACE_SM}) left text gap, got {inner_pad_left}"
    );
    let bnav_id: NodeId = bnav_cell.get();
    for (vp_w, vp_h, safe_insets) in [
        (320_u32, 640_u32, SafeAreaInsets::new(24.0, 0.0, 16.0, 0.0)),
        (360_u32, 800_u32, SafeAreaInsets::new(28.0, 0.0, 20.0, 0.0)),
    ] {
        app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
        let _: bool = safe_sig.set(safe_insets);
        let _: FrameStats = app.step_frame().expect("mobile resize frame 1");
        let _: FrameStats = app.step_frame().expect("mobile resize frame 2");
        let overflows: Vec<(u32, f32, f32)> = find_viewport_horizontal_overflows(&app, vp_w as f32);
        assert!(
            overflows.is_empty(),
            "{vp_w}x{vp_h} mobile viewport must have zero horizontal overflows, found {overflows:?}"
        );
        let (dock_rect, dock_pos, dock_radius): (Rect, Position, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let host_id: NodeId = tree
                    .get_node(bnav_id)
                    .and_then(SceneNode::parent_id)
                    .expect("bottom_bar_host");
                let host_node: &SceneNode = tree.get_node(host_id).expect("host node");
                (
                    tree.node_screen_bounds(host_id).unwrap_or_default(),
                    host_node.style_ref().get_layout().get_position(),
                    host_node
                        .style_ref()
                        .get_paint()
                        .get_radius()
                        .get_top_left(),
                )
            },
            (Rect::default(), Position::Relative, 0.0),
        );
        assert_eq!(dock_pos, Position::Fixed);
        assert!(
            dock_radius > 0.0,
            "{vp_w}x{vp_h} mobile floating bottom nav must have rounded pill corners"
        );
        assert!(
            dock_rect.get_width() <= (vp_w as f32) - 2.0 * SHELL_BOTTOM_NAV_SIDE_MARGIN + 1.5,
            "{vp_w}x{vp_h} floating pill must stay narrower than viewport: {dock_rect:?}"
        );
        let left_margin: f32 = dock_rect.get_x();
        let right_margin: f32 = (vp_w as f32) - (dock_rect.get_x() + dock_rect.get_width());
        assert!(
            (left_margin - right_margin).abs() <= 2.0,
            "{vp_w}x{vp_h} floating pill bottom nav must be horizontally centered: left={left_margin}, right={right_margin}"
        );
        let skirts: Vec<(u32, Rect)> =
            find_full_width_bottom_skirt_wrappers(&app, vp_w as f32, vp_h as f32);
        assert!(
            skirts.is_empty(),
            "{vp_w}x{vp_h} mobile shell must not render an outer full-width bottom background wrapper, found {skirts:?}"
        );
        assert!(
            find_vertical_rail_divider(&app).is_none(),
            "{vp_w}x{vp_h} standard mobile must not show iPhone Duo vertical rail divider"
        );
    }
    app.dispatch_window_event(WindowEvent::Resized(wid, 466, 678, 1.0));
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().expect("duo frame 1");
    let _: FrameStats = app.step_frame().expect("duo frame 2");
    let duo_overflows: Vec<(u32, f32, f32)> = find_viewport_horizontal_overflows(&app, 466.0);
    assert!(
        duo_overflows.is_empty(),
        "iPhone Duo 466x678 must have zero horizontal overflows, found {duo_overflows:?}"
    );
    let duo_div: Rect = find_vertical_rail_divider(&app)
        .expect("iPhone Duo RightSafeRail must render crisp 1px vertical rail divider");
    assert!(
        (duo_div.get_x() - 382.0).abs() <= 1.5 && duo_div.get_width() <= 2.5,
        "iPhone Duo vertical divider must sit cleanly at x=382 with 1px width, got {duo_div:?}"
    );
    assert!(
        duo_div.get_height() >= 676.0,
        "iPhone Duo vertical divider must span full viewport height, got {duo_div:?}"
    );
    let (duo_dock_rect, duo_dock_border_w): (Rect, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let host_id: NodeId = tree
                .get_node(bnav_id)
                .and_then(SceneNode::parent_id)
                .expect("duo bottom_bar_host");
            let host_node: &SceneNode = tree.get_node(host_id).expect("duo host node");
            (
                tree.node_screen_bounds(host_id).unwrap_or_default(),
                host_node.style_ref().get_paint().get_border().get_width(),
            )
        },
        (Rect::default(), 99.0),
    );
    assert!(
        duo_dock_rect.get_x() >= 381.0 && duo_dock_border_w <= 0.01,
        "iPhone Duo rail dock must sit frameless inside right safe-area rail: rect={duo_dock_rect:?}, border_w={duo_dock_border_w}"
    );
    ThemeTokens::set_reduced_motion(false);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn symmetric_tooltip_accordion_collapsible_transitions_button_reentrancy_and_modal_click() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    ThemeTokens::set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let acc_open: Signal<Option<usize>> = Signal::new(None);
    let coll_open: Signal<bool> = Signal::new(false);
    let modal_open: Signal<bool> = Signal::new(true);
    let tip_wrap_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tip_wrap_cap: Rc<Cell<NodeId>> = Rc::clone(&tip_wrap_cell);
    let acc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let acc_cap: Rc<Cell<NodeId>> = Rc::clone(&acc_cell);
    let coll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let coll_cap: Rc<Cell<NodeId>> = Rc::clone(&coll_cell);
    let btn_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_a_cap: Rc<Cell<NodeId>> = Rc::clone(&btn_a_cell);
    let btn_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_b_cap: Rc<Cell<NodeId>> = Rc::clone(&btn_b_cell);
    let modal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_cap: Rc<Cell<NodeId>> = Rc::clone(&modal_cell);
    let click_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let click_count_cb: Rc<Cell<usize>> = Rc::clone(&click_count);
    let reentrant_target: Rc<RefCell<Option<EventHandler>>> = Rc::new(RefCell::new(None));
    let reentrant_target_cb: Rc<RefCell<Option<EventHandler>>> = Rc::clone(&reentrant_target);
    let shared_click_cb: EventHandler = Rc::new(RefCell::new(move |ev: &Event| {
        click_count_cb.set(click_count_cb.get() + 1);
        let nested_opt: Option<EventHandler> = reentrant_target_cb
            .try_borrow()
            .ok()
            .and_then(|slot: Ref<'_, Option<EventHandler>>| slot.clone());
        if let Some(nested_handler) = nested_opt
            && let Ok(mut guard) = nested_handler.try_borrow_mut()
        {
            guard(ev);
        }
    }));
    let shared_a: EventHandler = Rc::clone(&shared_click_cb);
    let shared_b: EventHandler = Rc::clone(&shared_click_cb);
    let mut app: App = make_headless_app(800, 600);
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let trig_st: Style = style! {
            Width::Size(Length::Number(180.0))
            Height::Size(Length::Number(40.0))
        };
        let trigger: NodeId = view! {
            view {
                style: trig_st
                text { "Hover trigger" }
            }
        };
        let tip_wrap: NodeId = EuvTooltip::new("Smooth tip".to_string(), trigger, tokens).mount();
        tip_wrap_cap.set(tip_wrap);
        let acc: NodeId = EuvAccordion::new(
            vec![EuvAccordionItem::new(
                "Section A".to_string(),
                "Animated reveal body".to_string(),
            )],
            acc_open,
            tokens,
        )
        .mount();
        acc_cap.set(acc);
        let coll_content: NodeId = view! { text { "Collapsible reveal body" } };
        let coll: NodeId =
            EuvCollapsible::new(coll_open, "More".to_string(), coll_content, tokens).mount();
        coll_cap.set(coll);
        let mut btn_a_desc: EuvButton = EuvButton::new("Primary".to_string(), tokens);
        let _: &mut EuvButton = btn_a_desc.set_on_click(Some(shared_a));
        let btn_a: NodeId = btn_a_desc.mount();
        btn_a_cap.set(btn_a);
        let mut btn_b_desc: EuvButton = EuvButton::new("Secondary".to_string(), tokens);
        let _: &mut EuvButton = btn_b_desc.set_on_click(Some(shared_b));
        let btn_b: NodeId = btn_b_desc.mount();
        btn_b_cap.set(btn_b);
        let inner_body: NodeId = view! { text { "Inside modal body" } };
        let modal: NodeId =
            EuvModal::new(modal_open, "Modal Title".to_string(), inner_body, tokens).mount();
        modal_cap.set(modal);
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(24.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: root_st
                { tip_wrap }
                { acc }
                { coll }
                { btn_a }
                { btn_b }
                { modal }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    tick_scene_transitions(&app, 0.40);
    let _: FrameStats = app.step_frame().expect("settled modal frame");
    let modal_backdrop: NodeId = modal_cell.get();
    let modal_dialog: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(modal_backdrop).unwrap_or_default(),
        NodeId::default(),
    );
    let dialog_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(modal_dialog).unwrap_or_default(),
        Rect::default(),
    );
    dispatch_mouse_click(
        &mut app,
        dialog_bounds.get_x() + dialog_bounds.get_width() * 0.5,
        dialog_bounds.get_y() + dialog_bounds.get_height() * 0.5,
        PointerButton::Primary,
    );
    let _: FrameStats = app.step_frame().expect("modal inner click frame");
    let (backdrop_disp, backdrop_op): (Display, f32) =
        node_display_and_opacity(&app, modal_backdrop);
    assert!(
        modal_open.get_untracked(),
        "clicking inside modal card must keep modal open"
    );
    assert_eq!(backdrop_disp, Display::Flex);
    assert!(
        (backdrop_op - 1.0).abs() < 0.01 && !has_active_transition(&app, modal_backdrop),
        "inner modal click must cause zero backdrop flicker: op={backdrop_op}"
    );
    dispatch_mouse_click(&mut app, 4.0, 4.0, PointerButton::Primary);
    let _: FrameStats = app.step_frame().expect("modal backdrop dismiss frame");
    assert!(
        !modal_open.get_untracked(),
        "clicking outer backdrop must dismiss modal"
    );
    tick_scene_transitions(&app, 0.40);
    let _: FrameStats = app.step_frame().expect("modal settled closed frame");
    let btn_a_id: NodeId = btn_a_cell.get();
    let btn_b_id: NodeId = btn_b_cell.get();
    let (btn_a_handler, btn_b_handler): (EventHandler, EventHandler) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ha: EventHandler = tree
                .get_node(btn_a_id)
                .expect("btn_a node")
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .expect("btn_a click handler");
            let hb: EventHandler = tree
                .get_node(btn_b_id)
                .expect("btn_b node")
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .expect("btn_b click handler");
            (ha, hb)
        },
        (
            Rc::new(RefCell::new(|_: &Event| {})),
            Rc::new(RefCell::new(|_: &Event| {})),
        ),
    );
    *reentrant_target.borrow_mut() = Some(btn_b_handler);
    let click_ev: Event = Event::new(btn_a_id, EventKind::Click(Point::default()));
    btn_a_handler.borrow_mut()(&click_ev);
    assert_eq!(
        click_count.get(),
        1,
        "re-entrant shared EuvButton callback must skip safely without BorrowMutError panic"
    );
    *reentrant_target.borrow_mut() = None;
    btn_a_handler.borrow_mut()(&click_ev);
    assert_eq!(
        click_count.get(),
        2,
        "subsequent non-reentrant EuvButton click must execute normally"
    );
    let tip_wrap_id: NodeId = tip_wrap_cell.get();
    let (tip_portal, tip_wrap_bounds): (NodeId, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let portal_id: NodeId = tree
                .children_iter(tip_wrap_id)
                .find(|cid: &NodeId| {
                    tree.get_node(*cid)
                        .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Portal))
                })
                .expect("tooltip portal");
            (
                portal_id,
                tree.node_screen_bounds(tip_wrap_id).unwrap_or_default(),
            )
        },
        (NodeId::default(), Rect::default()),
    );
    assert_eq!(node_display_and_opacity(&app, tip_portal).0, Display::None);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            tip_wrap_bounds.get_x() + 20.0,
            tip_wrap_bounds.get_y() + 16.0,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("tooltip enter frame");
    assert_eq!(node_display_and_opacity(&app, tip_portal).0, Display::Flex);
    assert!(
        has_active_transition(&app, tip_portal),
        "tooltip hover enter must start smooth transition rather than instant snap"
    );
    tick_scene_transitions(&app, 0.35);
    let _: FrameStats = app.step_frame().expect("tooltip enter settled frame");
    let (tip_open_disp, tip_open_op): (Display, f32) = node_display_and_opacity(&app, tip_portal);
    assert_eq!(tip_open_disp, Display::Flex);
    assert!((tip_open_op - 1.0).abs() < 0.02);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(tip_portal) {
                let _: &mut LayoutStyle = node
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::None);
                tree.mark_dirty(tip_portal, DIRTY_LAYOUT | DIRTY_PAINT);
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            tip_wrap_bounds.get_x() + 26.0,
            tip_wrap_bounds.get_y() + 18.0,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("tooltip cursor reopen frame");
    assert_eq!(node_display_and_opacity(&app, tip_portal).0, Display::Flex);
    tick_scene_transitions(&app, 0.35);
    let _: FrameStats = app
        .step_frame()
        .expect("tooltip cursor reopen settled frame");
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(2.0, 2.0)));
    let _: FrameStats = app.step_frame().expect("tooltip leave start frame");
    tick_scene_transitions(&app, 0.06);
    let (tip_mid_disp, tip_mid_op): (Display, f32) = node_display_and_opacity(&app, tip_portal);
    assert_eq!(
        tip_mid_disp,
        Display::Flex,
        "tooltip exit must remain visible during fade rather than snapping Display::None"
    );
    assert!(
        tip_mid_op > 0.01 && tip_mid_op < 0.99,
        "tooltip exit intermediate opacity must animate smoothly, got {tip_mid_op}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            tip_wrap_bounds.get_x() + 24.0,
            tip_wrap_bounds.get_y() + 16.0,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("tooltip mid-exit re-enter frame");
    tick_scene_transitions(&app, 0.35);
    let _: FrameStats = app.step_frame().expect("tooltip re-enter settled frame");
    let (tip_rev_disp, tip_rev_op): (Display, f32) = node_display_and_opacity(&app, tip_portal);
    assert_eq!(tip_rev_disp, Display::Flex);
    assert!((tip_rev_op - 1.0).abs() < 0.02);
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(2.0, 2.0)));
    let _: FrameStats = app.step_frame().expect("tooltip final leave frame");
    tick_scene_transitions(&app, 0.35);
    let _: FrameStats = app.step_frame().expect("tooltip final closed frame");
    assert_eq!(node_display_and_opacity(&app, tip_portal).0, Display::None);
    let acc_body: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let card: NodeId = tree.first_child(acc_cell.get()).expect("accordion card");
            tree.children_vec(card)[1]
        },
        NodeId::default(),
    );
    let coll_body: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(coll_cell.get())[2],
        NodeId::default(),
    );
    assert_eq!(node_display_and_opacity(&app, acc_body).0, Display::None);
    assert_eq!(node_display_and_opacity(&app, coll_body).0, Display::None);
    let _: bool = acc_open.set(Some(0));
    let _: bool = coll_open.set(true);
    let _: FrameStats = app.step_frame().expect("expand start frame");
    tick_scene_transitions(&app, 0.04);
    let (acc_mid_disp, acc_mid_op): (Display, f32) = node_display_and_opacity(&app, acc_body);
    let (coll_mid_disp, coll_mid_op): (Display, f32) = node_display_and_opacity(&app, coll_body);
    assert_eq!(acc_mid_disp, Display::Flex);
    assert_eq!(coll_mid_disp, Display::Flex);
    assert!(
        acc_mid_op > 0.01 && acc_mid_op < 0.99,
        "EuvAccordion expand must animate opacity smoothly, got {acc_mid_op}"
    );
    assert!(
        coll_mid_op > 0.01 && coll_mid_op < 0.99,
        "EuvCollapsible expand must animate opacity smoothly, got {coll_mid_op}"
    );
    tick_scene_transitions(&app, 0.35);
    let _: FrameStats = app.step_frame().expect("expand settled frame");
    assert!((node_display_and_opacity(&app, acc_body).1 - 1.0).abs() < 0.02);
    assert!((node_display_and_opacity(&app, coll_body).1 - 1.0).abs() < 0.02);
    let _: bool = acc_open.set(None);
    let _: bool = coll_open.set(false);
    let _: FrameStats = app.step_frame().expect("instant collapse frame");
    let (acc_col_disp, acc_col_h, coll_col_disp, coll_col_h): (Display, f32, Display, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let ad: Display = tree
                    .get_node(acc_body)
                    .map(|n: &SceneNode| n.style_ref().get_layout().get_display())
                    .unwrap_or(Display::Flex);
                let ah: f32 = tree
                    .get_node(acc_body)
                    .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height())
                    .unwrap_or(99.0);
                let cd: Display = tree
                    .get_node(coll_body)
                    .map(|n: &SceneNode| n.style_ref().get_layout().get_display())
                    .unwrap_or(Display::Flex);
                let ch: f32 = tree
                    .get_node(coll_body)
                    .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height())
                    .unwrap_or(99.0);
                (ad, ah, cd, ch)
            },
            (Display::Flex, 99.0, Display::Flex, 99.0),
        );
    assert_eq!(acc_col_disp, Display::None);
    assert_eq!(coll_col_disp, Display::None);
    assert!(acc_col_h <= 0.01 && coll_col_h <= 0.01);
    assert!(!has_active_transition(&app, acc_body));
    assert!(!has_active_transition(&app, coll_body));
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}

#[test]
fn cjk_kinsoku_line_breaking_forbids_leading_closing_punctuation() {
    let forbidden_starts: [char; 6] = ['、', '，', '。', '）', '】', '》'];
    let samples: [&str; 3] = [
        "界面排版规则要求中文顿号、逗号，句号。以及右括号）和右书名号》绝不能出现在折行后的行首位置。",
        "【状态通知】系统已完成渲染校验（含移动端窄屏适配），并将结果写入《测试报告》与【日志索引】。",
        "跨平台渲染引擎支持原生、网页与热更新，所有组件（如卡片）、标签【摘要】和标题《规范》均遵循避头尾规则。",
    ];
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(14.0).set_overflow(TextOverflow::Wrap);
    let widths: [f32; 10] = [
        84.0, 96.0, 108.0, 120.0, 134.0, 148.0, 162.0, 176.0, 192.0, 210.0,
    ];
    let mut spans: Vec<TextLineSpan> = Vec::new();
    for sample in samples.into_iter() {
        for width in widths.into_iter() {
            let _: f32 = DeterministicTextMeasurer.wrap_text_spans_into(
                sample,
                style,
                Some(width),
                &mut spans,
            );
            assert!(
                spans.len() >= 2,
                "sample must wrap across multiple lines at width={width}"
            );
            let mut rebuilt: String = String::new();
            for (line_idx, span) in spans.iter().enumerate() {
                let start: usize = span.get_byte_start() as usize;
                let end: usize = span.get_byte_end() as usize;
                let slice: &str = &sample[start..end];
                rebuilt.push_str(slice);
                if line_idx > 0
                    && let Some(first_ch) = slice.chars().find(|ch: &char| !ch.is_whitespace())
                {
                    assert!(
                        !forbidden_starts.contains(&first_ch),
                        "kinsoku violation at width={width}, line {line_idx}: '{slice}' starts with forbidden '{first_ch}'"
                    );
                }
            }
            assert_eq!(
                rebuilt, sample,
                "kinsoku line breaking must preserve all characters at width={width}"
            );
        }
    }
}

#[test]
fn input_context_menu_runtime_platform_shortcuts_match_macos_linux_and_windows() {
    let mac_expected: [&str; 4] = ["⌘X", "⌘C", "⌘V", "⌘A"];
    let pc_expected: [&str; 4] = ["Ctrl+X", "Ctrl+C", "Ctrl+V", "Ctrl+A"];
    let cases: [(PlatformKind, [&str; 4], [&str; 4]); 3] = [
        (PlatformKind::MacOs, mac_expected, pc_expected),
        (PlatformKind::Linux, pc_expected, mac_expected),
        (PlatformKind::Windows, pc_expected, mac_expected),
    ];
    for (platform, expected_shortcuts, forbidden_shortcuts) in cases.into_iter() {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        ThemeTokens::set_reduced_motion(true);
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(platform, 1.0, SafeAreaInsets::default());
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(420, 320).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let mut app: App = App::with_platform(cfg, Box::new(backend)).expect("platform app");
        let input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let input_cap: Rc<Cell<NodeId>> = Rc::clone(&input_cell);
        let _: NodeId = app.mount(move || {
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
            let value_sig: Signal<String> = Signal::new("selectable text".to_string());
            let inp: NodeId = EuvInput::new(value_sig, "Type here".to_string(), tokens).mount();
            input_cap.set(inp);
            let root_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(20.0))
            };
            view! {
                column {
                    style: root_st
                    { inp }
                }
            }
        });
        let _: FrameStats = app.step_frame().expect("platform init frame");
        let input_bounds: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.node_screen_bounds(input_cell.get())
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        dispatch_mouse_click(
            &mut app,
            input_bounds.get_x() + input_bounds.get_width() * 0.5,
            input_bounds.get_y() + input_bounds.get_height() * 0.5,
            PointerButton::Secondary,
        );
        let _: FrameStats = app.step_frame().expect("context menu open frame");
        let _: FrameStats = app.step_frame().expect("context menu settle frame");
        let visible_texts: Vec<String> = collect_visible_texts(&app);
        for expected in expected_shortcuts.into_iter() {
            assert!(
                visible_texts.iter().any(|txt: &String| txt == expected),
                "{platform:?} context menu must display shortcut '{expected}', found {visible_texts:?}"
            );
        }
        for forbidden in forbidden_shortcuts.into_iter() {
            assert!(
                !visible_texts.iter().any(|txt: &String| txt == forbidden),
                "{platform:?} context menu must not display foreign shortcut '{forbidden}'"
            );
        }
    }
    ThemeTokens::set_reduced_motion(false);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}

#[test]
fn app_shell_hidden_dock_resize_left_right_rail_divider_and_memory_icon_bundle() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    ThemeTokens::set_reduced_motion(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/home".to_string());
    let chrome_hidden_sig: Signal<bool> = Signal::new(false);
    let mut app: App = make_headless_app(390, 844);
    let wid: WindowId = app.get_window_state().get_id();
    let safe_sig: Signal<SafeAreaInsets> = app.safe_area_signal();
    let _: bool = safe_sig.set(SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0));
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/home".to_string(), "Home".to_string()),
            EuvNavItem::new("/explore".to_string(), "Explore".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        let tall_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(2400.0))
        };
        let body: NodeId = view! {
            column {
                style: tall_st
                text { "Scrollable Tall Body" }
            }
        };
        EuvAppShell::new("Demo".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .bottom_nav(bottom)
            .auto_hide_chrome_on_scroll(true)
            .chrome_hidden_signal(chrome_hidden_sig)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("shell mobile init");
    let _: FrameStats = app.step_frame().expect("shell mobile settle");
    assert!(!chrome_hidden_sig.get_untracked());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().expect("shell scroll down hide dock");
    assert!(chrome_hidden_sig.get_untracked());
    tick_scene_transitions(&app, 0.40);
    let _: FrameStats = app.step_frame().expect("shell dock hidden settled");
    let _: bool = safe_sig.set(SafeAreaInsets::new(47.0, 0.0, 32.0, 0.0));
    let _: FrameStats = app
        .step_frame()
        .expect("shell safe-area change while dock hidden");
    assert!(chrome_hidden_sig.get_untracked());
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().expect("shell desktop transition");
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 0.0, 34.0, 84.0));
    app.dispatch_window_event(WindowEvent::Resized(wid, 466, 678, 1.0));
    let _: FrameStats = app.step_frame().expect("shell left safe rail");
    let left_div: Rect = find_vertical_rail_divider(&app).expect("left safe rail divider");
    assert!((left_div.get_x() - 83.0).abs() <= 2.0);
    let _: bool = safe_sig.set(SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0));
    let _: FrameStats = app.step_frame().expect("shell right safe rail");
    let right_div: Rect = find_vertical_rail_divider(&app).expect("right safe rail divider");
    assert!((right_div.get_x() - 382.0).abs() <= 2.0);

    assert!(VscodeIconTheme::from_memory_bundle(&[]).is_none());
    let manifest: &str = r#"{
        "iconDefinitions": {
            "_folder": { "iconPath": "./icons/folder.svg" },
            "_folder_open": { "iconPath": "./icons/folder_open.svg" },
            "_file": { "iconPath": "./icons/file.svg" }
        },
        "folder": "_folder",
        "folderExpanded": "_folder_open",
        "file": "_file",
        "light": {
            "folder": "_folder",
            "file": "_file"
        }
    }"#;
    let langs: &str = r#"{
        "contributes": {
            "languages": [
                { "id": "rust", "extensions": [".rs"], "filenames": ["Cargo.toml"] }
            ]
        }
    }"#;
    let svg: Vec<u8> =
        b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 16 16'><rect width='16' height='16' fill='#3b82f6'/></svg>"
            .to_vec();
    let mut svgs: HashMap<String, Vec<u8>> = HashMap::new();
    let _: Option<Vec<u8>> = svgs.insert("icons/folder.svg".to_string(), svg.clone());
    let _: Option<Vec<u8>> = svgs.insert("icons/folder_open.svg".to_string(), svg.clone());
    let _: Option<Vec<u8>> = svgs.insert("icons/file.svg".to_string(), svg);
    let mut mem_theme: VscodeIconTheme =
        VscodeIconTheme::from_memory_parts("mem-test", manifest, Some(langs), svgs);
    mem_theme.register_inline_svg("", Vec::new());
    let folder_p: PathBuf = mem_theme
        .resolve_folder_icon_path("src", false, false, ThemeMode::Light)
        .cloned()
        .expect("light folder path");
    assert!(mem_theme.lookup_inline_svg(&folder_p).is_some());
    assert!(
        mem_theme
            .resolve_folder_icon_path("src", true, true, ThemeMode::Dark)
            .is_some()
    );
    assert!(
        mem_theme
            .resolve_folder_icon_path("src", false, true, ThemeMode::Dark)
            .is_some()
    );
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
}
