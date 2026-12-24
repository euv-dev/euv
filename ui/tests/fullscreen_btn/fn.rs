use super::*;

fn count_text_descendants(tree: &SceneTree, root: NodeId) -> usize {
    let mut count: usize = 0;
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if matches!(node.get_kind(), NodeKind::Text(_)) {
                count += 1;
            }
            stack.extend(tree.children_iter(nid));
        }
    }
    count
}

fn count_canvas_children(tree: &SceneTree, root: NodeId) -> usize {
    tree.children_iter(root)
        .filter(|&cid: &NodeId| {
            tree.get_node(cid)
                .is_some_and(|child: &SceneNode| matches!(child.get_kind(), NodeKind::Canvas(_)))
        })
        .count()
}

fn click_node_center(app: &mut App, node_id: NodeId) {
    let center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree
                .node_screen_bounds(node_id)
                .expect("fullscreen button bounds");
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    let ptr: PointerEvent = PointerEvent::mouse(center.get_x(), center.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
    let _: FrameStats = app.step_frame().expect("click frame");
}

fn find_visible_button_by_label(app: &App, label: &str, ordinal: usize) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut seen: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == A11yRole::Button && props.get_label().as_str() == label
                }) {
                    if seen == ordinal {
                        return Some(nid);
                    }
                    seen += 1;
                }
            }
            None
        },
        None,
    )
}

#[test]
fn fullscreen_button_is_icon_only_with_zero_text_children_and_matches_echart_icons() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let geometry: ThemeGeometry = tokens.get_geometry();
    let palette: ThemePalette = tokens.get_palette();
    let enter_surface: SurfaceColors =
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Enter, false, false);
    let exit_surface: SurfaceColors =
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Exit, false, false);
    let bounds: Rect = Rect::new(0.0, 0.0, FULLSCREEN_BTN_ICON_SIZE, FULLSCREEN_BTN_ICON_SIZE);
    let mut dl_enter: DisplayList = DisplayList::default();
    let mut dl_chart_enter: DisplayList = DisplayList::default();
    EuvFullscreenButton::draw_expand_icon(bounds, &mut dl_enter, enter_surface.get_fg());
    EuvEChart::draw_toolbox_icon(
        ChartToolboxIcon::Fullscreen,
        bounds,
        &mut dl_chart_enter,
        enter_surface.get_fg(),
    );
    assert_eq!(dl_enter.get_commands(), dl_chart_enter.get_commands());
    let mut dl_exit: DisplayList = DisplayList::default();
    let mut dl_chart_exit: DisplayList = DisplayList::default();
    EuvFullscreenButton::draw_collapse_icon(bounds, &mut dl_exit, exit_surface.get_fg());
    EuvEChart::draw_toolbox_icon(
        ChartToolboxIcon::ExitFullscreen,
        bounds,
        &mut dl_chart_exit,
        exit_surface.get_fg(),
    );
    assert_eq!(dl_exit.get_commands(), dl_chart_exit.get_commands());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
    let enter_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let exit_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let enter_ref: Rc<Cell<NodeId>> = Rc::clone(&enter_cell);
    let exit_ref: Rc<Cell<NodeId>> = Rc::clone(&exit_cell);
    let _: NodeId = app.mount(move || {
        let enter_btn: NodeId = EuvFullscreenButton::enter(tokens).mount();
        let exit_btn: NodeId = EuvFullscreenButton::exit(tokens).mount();
        enter_ref.set(enter_btn);
        exit_ref.set(exit_btn);
        let row_st: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            row {
                style: row_st
                { enter_btn }
                { exit_btn }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let cases: [(NodeId, &str, SurfaceColors); 2] = [
                (enter_cell.get(), FULLSCREEN_BTN_ENTER_LABEL, enter_surface),
                (exit_cell.get(), FULLSCREEN_BTN_EXIT_LABEL, exit_surface),
            ];
            for (nid, expected_label, expected_surface) in cases {
                assert_eq!(count_text_descendants(tree, nid), 0);
                assert_eq!(count_canvas_children(tree, nid), 1);
                let node: &SceneNode = tree.get_node(nid).expect("button node");
                let a11y: &A11yProps = node.a11y_props_ref().expect("a11y props");
                assert_eq!(a11y.get_role(), A11yRole::Button);
                assert_eq!(a11y.get_label().as_str(), expected_label);
                assert!(node.get_interaction().get_focusable());
                let st: &Style = node.style_ref();
                assert_eq!(
                    st.get_layout().get_width(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_layout().get_height(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_paint().get_radius(),
                    CornerRadius::all(geometry.get_radius_sm())
                );
                assert_eq!(
                    st.get_paint().background_color(),
                    Some(expected_surface.get_bg())
                );
                assert_eq!(
                    st.get_paint().get_border(),
                    Border::new(geometry.get_border_width(), expected_surface.get_border())
                );
                assert_eq!(st.get_paint().get_cursor(), CursorIcon::Pointer);
                assert!(st.get_paint().get_stop_event_propagation());
                let canvas_id: NodeId = tree.children_iter(nid).next().expect("icon canvas");
                let canvas_node: &SceneNode = tree.get_node(canvas_id).expect("canvas node");
                assert_eq!(
                    canvas_node.style_ref().get_layout().get_width(),
                    Length::Number(FULLSCREEN_BTN_ICON_SIZE)
                );
                assert_eq!(
                    canvas_node.style_ref().get_layout().get_height(),
                    Length::Number(FULLSCREEN_BTN_ICON_SIZE)
                );
            }
        },
        (),
    );
}

#[test]
fn fullscreen_button_colors_are_wcag_compliant_and_hover_invariant_across_all_34_themes() {
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let btn_modes: [EuvFullscreenButtonMode; 2] = [
        EuvFullscreenButtonMode::Enter,
        EuvFullscreenButtonMode::Exit,
    ];
    let mut checked: usize = 0;
    for scheme in DesignScheme::all() {
        for mode in modes {
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            for btn_mode in btn_modes {
                let idle: SurfaceColors =
                    resolve_fullscreen_button_surface(palette, btn_mode, false, false);
                let hover: SurfaceColors =
                    resolve_fullscreen_button_surface(palette, btn_mode, true, false);
                let pressed: SurfaceColors =
                    resolve_fullscreen_button_surface(palette, btn_mode, true, true);
                assert_eq!(
                    idle.get_bg().get_alpha(),
                    255,
                    "background must be opaque for {scheme:?} {mode:?} {btn_mode:?}"
                );
                assert_eq!(
                    hover.get_fg(),
                    idle.get_fg(),
                    "icon fg must be hover-invariant for {scheme:?} {mode:?} {btn_mode:?}"
                );
                assert_eq!(
                    pressed.get_fg(),
                    idle.get_fg(),
                    "icon fg must be press-invariant for {scheme:?} {mode:?} {btn_mode:?}"
                );
                assert_eq!(
                    hover.get_border(),
                    idle.get_border(),
                    "border must be hover-invariant for {scheme:?} {mode:?} {btn_mode:?}"
                );
                assert_eq!(
                    pressed.get_border(),
                    idle.get_border(),
                    "border must be press-invariant for {scheme:?} {mode:?} {btn_mode:?}"
                );
                for (state_name, surf) in [("idle", idle), ("hover", hover), ("pressed", pressed)] {
                    let ratio: f32 = contrast_ratio(surf.get_fg(), surf.get_bg());
                    assert!(
                        ratio >= CONTRAST_MIN_TEXT,
                        "WCAG contrast {ratio:.2} < {CONTRAST_MIN_TEXT} on {scheme:?} {mode:?} {btn_mode:?} ({state_name})"
                    );
                }
            }
            let enter_idle: SurfaceColors = resolve_fullscreen_button_surface(
                palette,
                EuvFullscreenButtonMode::Enter,
                false,
                false,
            );
            let exit_idle: SurfaceColors = resolve_fullscreen_button_surface(
                palette,
                EuvFullscreenButtonMode::Exit,
                false,
                false,
            );
            assert_eq!(
                enter_idle, exit_idle,
                "enter and exit fullscreen buttons must share identical OutlineSurface styling for {scheme:?} {mode:?}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 34);
}

#[test]
fn fullscreen_button_toggle_updates_mode_a11y_and_exits_on_escape_and_back() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let palette: ThemePalette = tokens.get_palette();
    let enter_bg: Color =
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Enter, false, false)
            .get_bg();
    let exit_bg: Color =
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Exit, false, false)
            .get_bg();
    let fs_sig: Signal<bool> = Signal::new(false);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
    let btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_ref: Rc<Cell<NodeId>> = Rc::clone(&btn_cell);
    let _: NodeId = app.mount(move || {
        let toggle_btn: NodeId = EuvFullscreenButton::toggle(fs_sig, tokens).mount();
        btn_ref.set(toggle_btn);
        let wrap_st: Style = style! {
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            row {
                style: wrap_st
                { toggle_btn }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let btn_id: NodeId = btn_cell.get();
    let wid: WindowId = app.get_window_state().get_id();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let node: &SceneNode = tree.get_node(btn_id).expect("toggle node");
            assert_eq!(count_text_descendants(tree, btn_id), 0);
            assert_eq!(
                node.a11y_props_ref().expect("a11y").get_label().as_str(),
                FULLSCREEN_BTN_ENTER_LABEL
            );
            assert_eq!(
                node.style_ref().get_paint().background_color(),
                Some(enter_bg)
            );
        },
        (),
    );
    let exit_hover_bg: Color =
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Exit, true, false)
            .get_bg();
    let exit_border: Border = Border::new(
        tokens.get_geometry().get_border_width(),
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Exit, false, false)
            .get_border(),
    );
    click_node_center(&mut app, btn_id);
    assert!(fs_sig.get_untracked());
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let node: &SceneNode = tree.get_node(btn_id).expect("toggle node");
            assert_eq!(count_text_descendants(tree, btn_id), 0);
            assert_eq!(
                node.a11y_props_ref().expect("a11y").get_label().as_str(),
                FULLSCREEN_BTN_EXIT_LABEL
            );
            assert_eq!(
                node.style_ref().get_paint().background_color(),
                Some(exit_hover_bg)
            );
            assert_eq!(node.style_ref().get_paint().get_border(), exit_border);
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(0.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("leave frame");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let node: &SceneNode = tree.get_node(btn_id).expect("toggle node");
            assert_eq!(
                node.style_ref().get_paint().background_color(),
                Some(exit_bg)
            );
            assert_eq!(node.style_ref().get_paint().get_border(), exit_border);
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("escape frame");
    assert!(!fs_sig.get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("enter key frame");
    assert!(fs_sig.get_untracked());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("back key frame");
    assert!(!fs_sig.get_untracked());
}

#[test]
fn all_ui_fullscreen_components_share_identical_icon_only_enter_and_exit_buttons() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Stripe, ThemeMode::Light);
    let geometry: ThemeGeometry = tokens.get_geometry();
    let palette: ThemePalette = tokens.get_palette();
    let enter_surf: SurfaceColors =
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Enter, false, false);
    let exit_surf: SurfaceColors =
        resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Exit, false, false);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 1200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
    let vp3d_cam: Signal<EuvViewport3DCameraState> =
        Signal::new(EuvViewport3DCameraState::default());
    let vp3d_fs: Signal<bool> = Signal::new(false);
    let frame_fs: Signal<bool> = Signal::new(false);
    let _: NodeId = app.mount(move || {
        let opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new("Parity Chart"))
            .toolbox(EuvChartToolbox::default())
            .x_axis(EuvChartAxis::category(vec![
                "Q1".to_string(),
                "Q2".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "Rev",
                EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![12.0, 24.0])),
            ));
        let chart_node: NodeId = EuvEChart::new(opt, tokens)
            .style(style! {
                Height::Size(Length::Number(140.0))
            })
            .mount();
        let mermaid_node: NodeId =
            EuvMermaid::new("flowchart LR\nA --> B".to_string(), tokens).mount();
        let code_node: NodeId = EuvCodeBlock::new("fn parity() {}".to_string(), tokens)
            .language("rust")
            .mount();
        let table_node: NodeId = EuvTable::new(
            vec!["Col".to_string()],
            vec![vec!["Val".to_string()]],
            tokens,
        )
        .mount();
        let md_table_node: NodeId =
            EuvMarkdown::new("| A | B |\n|---|---|\n| 1 | 2 |".to_string(), tokens).mount();
        let stage_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        let dummy_stage: NodeId = view! {
            view {
                style: stage_st
            }
        };
        let frame_node: NodeId = EuvGameViewportFrame::new(dummy_stage, tokens)
            .min_height(140.0)
            .fullscreen_sig(frame_fs)
            .mount();
        let vp3d_st: Style = style! {
            Height::Size(Length::Number(140.0))
        };
        let vp3d_node: NodeId = view! {
            EuvViewport3D {
                title: "Parity 3D".to_string()
                camera: vp3d_cam
                fullscreen: vp3d_fs
                tokens: tokens
                style: Some(vp3d_st)
            }
        };
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            scroll {
                style: col_st
                { chart_node }
                { mermaid_node }
                { code_node }
                { table_node }
                { md_table_node }
                { frame_node }
                { vp3d_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let enter_ids: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut ids: Vec<NodeId> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == A11yRole::Button
                        && props.get_label().as_str() == FULLSCREEN_BTN_ENTER_LABEL
                }) {
                    ids.push(nid);
                }
            }
            ids
        },
        Vec::new(),
    );
    assert_eq!(enter_ids.len(), 7);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for &nid in enter_ids.iter() {
                assert_eq!(count_text_descendants(tree, nid), 0);
                assert_eq!(count_canvas_children(tree, nid), 1);
                let st: &Style = tree.get_node(nid).expect("enter btn").style_ref();
                assert_eq!(
                    st.get_layout().get_width(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_layout().get_height(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_paint().get_radius(),
                    CornerRadius::all(geometry.get_radius_sm())
                );
                assert_eq!(st.get_paint().background_color(), Some(enter_surf.get_bg()));
                assert_eq!(
                    st.get_paint().get_border(),
                    Border::new(geometry.get_border_width(), enter_surf.get_border())
                );
            }
        },
        (),
    );
    for ord in 0..5usize {
        let enter_btn: NodeId = find_visible_button_by_label(&app, FULLSCREEN_BTN_ENTER_LABEL, ord)
            .expect("component enter fullscreen button");
        click_node_center(&mut app, enter_btn);
        assert!(is_fullscreen_active());
        let exit_btn: NodeId = find_visible_button_by_label(&app, "Close", 0)
            .or_else(|| find_visible_button_by_label(&app, FULLSCREEN_BTN_EXIT_LABEL, 0))
            .expect("component exit fullscreen button");
        app.get_scene().with_read(
            |tree: &SceneTree| {
                assert_eq!(count_text_descendants(tree, exit_btn), 0);
                assert_eq!(count_canvas_children(tree, exit_btn), 1);
                let st: &Style = tree.get_node(exit_btn).expect("exit btn").style_ref();
                assert_eq!(
                    st.get_layout().get_width(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_layout().get_height(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_paint().get_radius(),
                    CornerRadius::all(geometry.get_radius_sm())
                );
                assert_eq!(st.get_paint().background_color(), Some(exit_surf.get_bg()));
                assert_eq!(
                    st.get_paint().get_border(),
                    Border::new(geometry.get_border_width(), exit_surf.get_border())
                );
            },
            (),
        );
        click_node_center(&mut app, exit_btn);
        assert!(!is_fullscreen_active());
    }
    for sig in [frame_fs, vp3d_fs] {
        let _: bool = sig.set_if_changed(true);
        let _: FrameStats = app.step_frame().expect("open viewport fs");
        assert!(is_fullscreen_active());
        let exit_btn: NodeId = find_visible_button_by_label(&app, FULLSCREEN_BTN_EXIT_LABEL, 0)
            .expect("viewport exit fullscreen button");
        app.get_scene().with_read(
            |tree: &SceneTree| {
                assert_eq!(count_text_descendants(tree, exit_btn), 0);
                assert_eq!(count_canvas_children(tree, exit_btn), 1);
                let st: &Style = tree.get_node(exit_btn).expect("exit btn").style_ref();
                assert_eq!(
                    st.get_layout().get_width(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_layout().get_height(),
                    Length::Number(geometry.get_control_sm())
                );
                assert_eq!(
                    st.get_paint().get_radius(),
                    CornerRadius::all(geometry.get_radius_sm())
                );
                assert_eq!(st.get_paint().background_color(), Some(exit_surf.get_bg()));
                assert_eq!(
                    st.get_paint().get_border(),
                    Border::new(geometry.get_border_width(), exit_surf.get_border())
                );
            },
            (),
        );
        click_node_center(&mut app, exit_btn);
        assert!(!is_fullscreen_active());
    }
    reset_fullscreen_state();
}

#[test]
fn toolbar_surfaces_fullscreen_transitions_and_copy_auto_reset_work_uniformly() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    clear_provided_theme();
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let fs_idle: SurfaceColors = resolve_fullscreen_button_surface(
                palette,
                EuvFullscreenButtonMode::Enter,
                false,
                false,
            );
            let tb_idle: SurfaceColors = resolve_toolbar_action_surface(palette, false, false);
            let tb_hover: SurfaceColors = resolve_toolbar_action_surface(palette, true, false);
            let tb_press: SurfaceColors = resolve_toolbar_action_surface(palette, true, true);
            assert_eq!(fs_idle, tb_idle);
            assert_eq!(tb_hover.get_fg(), tb_idle.get_fg());
            assert_eq!(tb_press.get_fg(), tb_idle.get_fg());
            assert_eq!(tb_hover.get_border(), tb_idle.get_border());
            assert_eq!(tb_press.get_border(), tb_idle.get_border());
            assert!(contrast_ratio(tb_idle.get_fg(), tb_idle.get_bg()) >= CONTRAST_MIN_TEXT);
            let hdr: SurfaceColors = EuvFullscreenButton::resolve_toolbar_header_surface(palette);
            assert!(contrast_ratio(hdr.get_fg(), hdr.get_bg()) >= CONTRAST_MIN_TEXT);
        }
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(900, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
    let copied_code_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let copied_code_ref: Rc<Cell<u32>> = Rc::clone(&copied_code_count);
    let _: NodeId = app.mount(move || {
        let code_node: NodeId = EuvCodeBlock::new("fn reset_copy() {}".to_string(), tokens)
            .language("rust")
            .on_copy(move |_: &str| {
                copied_code_ref.set(copied_code_ref.get().saturating_add(1));
            })
            .mount();
        let mermaid_node: NodeId =
            EuvMermaid::new("flowchart LR\nA --> B".to_string(), tokens).mount();
        let col_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { code_node }
                { mermaid_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame 0");
    let copy_btn: NodeId = find_visible_button_by_label(&app, "Copy", 0).expect("code copy button");
    click_node_center(&mut app, copy_btn);
    assert_eq!(copied_code_count.get(), 1);
    assert!(find_visible_button_by_label(&app, "Copied", 0).is_some());
    assert!(app.get_context().next_timeout_delay_ms().is_some());
    for _ in 0..120usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("advance copy reset");
    }
    assert_eq!(app.get_context().next_timeout_delay_ms(), None);
    assert!(find_visible_button_by_label(&app, "Copied", 0).is_none());
    let mermaid_copy_btn: NodeId =
        find_visible_button_by_label(&app, "Copy", 1).expect("mermaid copy button");
    click_node_center(&mut app, mermaid_copy_btn);
    assert!(find_visible_button_by_label(&app, "Copied", 0).is_some());
    assert!(app.get_context().next_timeout_delay_ms().is_some());
    for _ in 0..120usize {
        let _: FrameStats = app
            .step_game_frame(0.016)
            .expect("advance mermaid copy reset");
    }
    assert_eq!(app.get_context().next_timeout_delay_ms(), None);
    assert!(find_visible_button_by_label(&app, "Copied", 0).is_none());
    let enter_btn: NodeId =
        find_visible_button_by_label(&app, FULLSCREEN_BTN_ENTER_LABEL, 0).expect("enter btn");
    click_node_center(&mut app, enter_btn);
    assert!(is_fullscreen_active());
    for _ in 0..16usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("enter anim");
    }
    let exit_btn: NodeId = find_visible_button_by_label(&app, FULLSCREEN_BTN_EXIT_LABEL, 0)
        .or_else(|| find_visible_button_by_label(&app, "Close", 0))
        .expect("exit btn");
    click_node_center(&mut app, exit_btn);
    assert!(!is_fullscreen_active());
    let portal_pointer_none: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && node.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                    && node.style_ref().get_paint().get_pointer_events() == PointerEvents::None
            })
        },
        false,
    );
    assert!(portal_pointer_none);
    for _ in 0..16usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("exit anim");
    }
    let any_fs_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && node.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                    && node.style_ref().get_layout().get_display() != Display::None
            })
        },
        true,
    );
    assert!(!any_fs_visible);
    reset_fullscreen_state();
}

#[test]
fn fullscreen_portal_reduced_motion_and_modal_copy_auto_reset_cover_all_paths() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let _: NodeId = app.mount(move || {
        let code_node: NodeId = EuvCodeBlock::new("let value: u32 = 42;".to_string(), tokens)
            .language("rust")
            .mount();
        let mermaid_node: NodeId =
            EuvMermaid::new("flowchart LR\nStart --> End".to_string(), tokens).mount();
        let col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: col_style
                { code_node }
                { mermaid_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("reduced motion initial");
    let find_fs_portal_button: fn(&App, &str) -> Option<NodeId> =
        |host: &App, label: &str| -> Option<NodeId> {
            host.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if !tree.is_node_visible(nid) {
                            continue;
                        }
                        if !node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                            props.get_role() == A11yRole::Button && props.get_label() == label
                        }) {
                            continue;
                        }
                        let mut cursor: Option<NodeId> = node.parent_id();
                        while let Some(parent_id) = cursor {
                            if let Some(parent_node) = tree.get_node(parent_id) {
                                if matches!(parent_node.get_kind(), NodeKind::Portal)
                                    && parent_node.style_ref().get_layout().get_z_index()
                                        == Z_INDEX_FULLSCREEN
                                {
                                    return Some(nid);
                                }
                                cursor = parent_node.parent_id();
                            } else {
                                break;
                            }
                        }
                    }
                    None
                },
                None,
            )
        };
    let code_enter: NodeId =
        find_visible_button_by_label(&app, FULLSCREEN_BTN_ENTER_LABEL, 0).expect("code enter");
    click_node_center(&mut app, code_enter);
    assert!(is_fullscreen_active());
    let modal_code_copy: NodeId = find_fs_portal_button(&app, "Copy").expect("modal code copy");
    click_node_center(&mut app, modal_code_copy);
    assert!(find_fs_portal_button(&app, "Copied").is_some());
    for _ in 0..120usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("code modal copy reset");
    }
    assert!(find_fs_portal_button(&app, "Copied").is_none());
    let code_close: NodeId = find_fs_portal_button(&app, "Close").expect("code close");
    click_node_center(&mut app, code_close);
    assert!(!is_fullscreen_active());
    let mermaid_enter: NodeId =
        find_visible_button_by_label(&app, FULLSCREEN_BTN_ENTER_LABEL, 1).expect("mermaid enter");
    click_node_center(&mut app, mermaid_enter);
    assert!(is_fullscreen_active());
    let modal_mermaid_copy: NodeId =
        find_fs_portal_button(&app, "Copy").expect("modal mermaid copy");
    click_node_center(&mut app, modal_mermaid_copy);
    assert!(find_fs_portal_button(&app, "Copied").is_some());
    for _ in 0..120usize {
        let _: FrameStats = app
            .step_game_frame(0.016)
            .expect("mermaid modal copy reset");
    }
    assert!(find_fs_portal_button(&app, "Copied").is_none());
    let mermaid_close: NodeId = find_fs_portal_button(&app, "Close").expect("mermaid close");
    click_node_center(&mut app, mermaid_close);
    assert!(!is_fullscreen_active());
    set_reduced_motion(false);
    reset_fullscreen_state();
}

#[test]
fn code_block_and_mermaid_top_right_buttons_share_radius_colors_icon_size_order_and_live_theme_sync()
 {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    set_reduced_motion(true);
    let init_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme_state.clone());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let code_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_root_write: Rc<Cell<NodeId>> = Rc::clone(&code_root_cell);
    let mermaid_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let mermaid_root_write: Rc<Cell<NodeId>> = Rc::clone(&mermaid_root_cell);
    let _: NodeId = app.mount(move || {
        let code_node: NodeId = EuvCodeBlock::new(
            "fn unify_buttons() -> usize {\n    42\n}".to_string(),
            init_tokens,
        )
        .language("rust")
        .filename("src/main.rs")
        .mount();
        let mermaid_node: NodeId = EuvMermaid::new(
            "flowchart LR\nA[Code] --> B[Buttons]".to_string(),
            init_tokens,
        )
        .mount();
        code_root_write.set(code_node);
        mermaid_root_write.set(mermaid_node);
        let col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_style
                { code_node }
                { mermaid_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let find_button_under: fn(&App, NodeId, &str) -> Option<NodeId> =
        |host: &App, root: NodeId, label: &str| -> Option<NodeId> {
            host.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut stack: Vec<NodeId> = vec![root];
                    while let Some(nid) = stack.pop() {
                        if let Some(node) = tree.get_node(nid) {
                            if !node.get_alive() || !tree.is_node_visible(nid) {
                                continue;
                            }
                            if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                                props.get_role() == A11yRole::Button
                                    && props.get_label().as_str() == label
                            }) {
                                return Some(nid);
                            }
                            stack.extend(tree.children_iter(nid));
                        }
                    }
                    None
                },
                None,
            )
        };
    let find_badge_by_text_under: fn(&App, NodeId, &str) -> Option<(NodeId, NodeId)> =
        |host: &App, root: NodeId, badge_text: &str| -> Option<(NodeId, NodeId)> {
            host.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut stack: Vec<NodeId> = vec![root];
                    while let Some(nid) = stack.pop() {
                        if let Some(node) = tree.get_node(nid) {
                            if !node.get_alive() || !tree.is_node_visible(nid) {
                                continue;
                            }
                            if let NodeKind::Text(txt) = node.get_kind()
                                && txt.as_str() == badge_text
                                && let Some(parent_id) = node.parent_id()
                            {
                                return Some((parent_id, nid));
                            }
                            stack.extend(tree.children_iter(nid));
                        }
                    }
                    None
                },
                None,
            )
        };
    let find_fs_portal_under: fn(&App, NodeId) -> NodeId = |host: &App, root: NodeId| -> NodeId {
        host.get_scene().with_read(
            |tree: &SceneTree| {
                for cid in tree.children_iter(root) {
                    if let Some(node) = tree.get_node(cid)
                        && matches!(node.get_kind(), NodeKind::Portal)
                    {
                        return cid;
                    }
                }
                NodeId::default()
            },
            NodeId::default(),
        )
    };
    let assert_toolbar_icon_btn_spec: fn(&App, NodeId, ThemeTokens) =
        |host: &App, btn_id: NodeId, expected_tok: ThemeTokens| {
            let pal: ThemePalette = expected_tok.get_palette();
            let geo: ThemeGeometry = expected_tok.get_geometry();
            let idle_surf: SurfaceColors = resolve_toolbar_action_surface(pal, false, false);
            let hover_paint: PaintStyle =
                toolbar_action_button_style(expected_tok, true, true, false).get_paint();
            host.get_scene().with_read(
                |tree: &SceneTree| {
                    let node: &SceneNode = tree.get_node(btn_id).expect("toolbar icon btn");
                    let st: &Style = node.style_ref();
                    assert_eq!(count_text_descendants(tree, btn_id), 0);
                    assert_eq!(count_canvas_children(tree, btn_id), 1);
                    assert!(node.get_interaction().get_focusable());
                    assert_eq!(
                        st.get_layout().get_width(),
                        Length::Number(geo.get_control_sm())
                    );
                    assert_eq!(
                        st.get_layout().get_height(),
                        Length::Number(geo.get_control_sm())
                    );
                    assert_eq!(
                        st.get_paint().get_radius(),
                        CornerRadius::all(geo.get_radius_sm())
                    );
                    assert_eq!(st.get_paint().background_color(), Some(idle_surf.get_bg()));
                    assert_eq!(
                        st.get_paint().get_border(),
                        Border::new(geo.get_border_width(), idle_surf.get_border())
                    );
                    assert_eq!(st.get_paint().box_shadow(), None);
                    assert_eq!(
                        node.hover_paint()
                            .and_then(|paint: PaintStyle| paint.background_color()),
                        hover_paint.background_color()
                    );
                    assert_eq!(
                        node.hover_paint()
                            .map(|paint: PaintStyle| paint.get_border()),
                        Some(hover_paint.get_border())
                    );
                    let canvas_id: NodeId = tree.children_iter(btn_id).next().expect("icon canvas");
                    let canvas_node: &SceneNode = tree.get_node(canvas_id).expect("canvas node");
                    assert_eq!(
                        canvas_node.style_ref().get_layout().get_width(),
                        Length::Number(FULLSCREEN_BTN_ICON_SIZE)
                    );
                    assert_eq!(
                        canvas_node.style_ref().get_layout().get_height(),
                        Length::Number(FULLSCREEN_BTN_ICON_SIZE)
                    );
                },
                (),
            );
        };
    let code_root: NodeId = code_root_cell.get();
    let mermaid_root: NodeId = mermaid_root_cell.get();
    assert!(find_badge_by_text_under(&app, code_root, "RUST").is_none());
    let code_copy_btn: NodeId =
        find_button_under(&app, code_root, "Copy").expect("inline code copy btn");
    let code_fs_btn: NodeId =
        find_button_under(&app, code_root, FULLSCREEN_BTN_ENTER_LABEL).expect("inline code fs btn");
    let mermaid_copy_btn: NodeId =
        find_button_under(&app, mermaid_root, "Copy").expect("inline mermaid copy btn");
    let mermaid_fs_btn: NodeId = find_button_under(&app, mermaid_root, FULLSCREEN_BTN_ENTER_LABEL)
        .expect("inline mermaid fs btn");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let copy_x: f32 = tree
                .node_screen_bounds(code_copy_btn)
                .expect("copy bounds")
                .get_x();
            let fs_x: f32 = tree
                .node_screen_bounds(code_fs_btn)
                .expect("fs bounds")
                .get_x();
            assert!(copy_x < fs_x);
            let m_copy_x: f32 = tree
                .node_screen_bounds(mermaid_copy_btn)
                .expect("mermaid copy bounds")
                .get_x();
            let m_fs_x: f32 = tree
                .node_screen_bounds(mermaid_fs_btn)
                .expect("mermaid fs bounds")
                .get_x();
            assert!(m_copy_x < m_fs_x);
        },
        (),
    );
    let themes: [(DesignScheme, ThemeMode); 4] = [
        (DesignScheme::Shadcn, ThemeMode::Light),
        (DesignScheme::Stripe, ThemeMode::Dark),
        (DesignScheme::Cupertino, ThemeMode::Light),
        (DesignScheme::Linear, ThemeMode::Dark),
    ];
    for (scheme, mode) in themes {
        theme_state.select_scheme(scheme);
        let _: bool = theme_state.get_mode().set_if_changed(mode);
        let _: FrameStats = app.step_frame().expect("theme switch frame");
        let expected_tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
        assert_toolbar_icon_btn_spec(&app, code_copy_btn, expected_tok);
        assert_toolbar_icon_btn_spec(&app, code_fs_btn, expected_tok);
        assert_toolbar_icon_btn_spec(&app, mermaid_copy_btn, expected_tok);
        assert_toolbar_icon_btn_spec(&app, mermaid_fs_btn, expected_tok);
    }
    let active_tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let active_pal: ThemePalette = active_tok.get_palette();
    let active_geo: ThemeGeometry = active_tok.get_geometry();
    let copy_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree
                .node_screen_bounds(code_copy_btn)
                .expect("code copy bounds");
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    let copy_ptr: PointerEvent = PointerEvent::mouse(copy_center.get_x(), copy_center.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, copy_ptr));
    let _: FrameStats = app.step_frame().expect("copy hover frame");
    let expected_hover_surf: SurfaceColors =
        resolve_toolbar_action_surface(active_pal, true, false);
    let expected_press_surf: SurfaceColors = resolve_toolbar_action_surface(active_pal, true, true);
    let expected_idle_surf: SurfaceColors =
        resolve_toolbar_action_surface(active_pal, false, false);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let st: &Style = tree.get_node(code_copy_btn).expect("copy node").style_ref();
            assert_eq!(
                st.get_paint().background_color(),
                Some(expected_hover_surf.get_bg())
            );
            assert_eq!(
                st.get_paint().get_border(),
                Border::new(
                    active_geo.get_border_width(),
                    expected_idle_surf.get_border()
                )
            );
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, copy_ptr));
    let _: FrameStats = app.step_frame().expect("copy press frame");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let st: &Style = tree.get_node(code_copy_btn).expect("copy node").style_ref();
            assert_eq!(
                st.get_paint().background_color(),
                Some(expected_press_surf.get_bg())
            );
            assert_eq!(
                st.get_paint().get_border(),
                Border::new(
                    active_geo.get_border_width(),
                    expected_idle_surf.get_border()
                )
            );
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerCancel(wid, copy_ptr.get_pointer_id()));
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(0.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("copy release frame");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let st: &Style = tree.get_node(code_copy_btn).expect("copy node").style_ref();
            assert_eq!(
                st.get_paint().background_color(),
                Some(expected_idle_surf.get_bg())
            );
        },
        (),
    );
    click_node_center(&mut app, code_fs_btn);
    assert!(is_fullscreen_active());
    let code_portal: NodeId = find_fs_portal_under(&app, code_root);
    let modal_copy_btn: NodeId =
        find_button_under(&app, code_portal, "Copy").expect("modal code copy btn");
    let modal_close_btn: NodeId =
        find_button_under(&app, code_portal, "Close").expect("modal code close btn");
    assert!(find_badge_by_text_under(&app, code_portal, "RUST").is_none());
    assert!(find_badge_by_text_under(&app, code_portal, "3 L").is_none());
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let copy_x: f32 = tree
                .node_screen_bounds(modal_copy_btn)
                .expect("modal copy bounds")
                .get_x();
            let close_x: f32 = tree
                .node_screen_bounds(modal_close_btn)
                .expect("modal close bounds")
                .get_x();
            assert!(copy_x < close_x);
        },
        (),
    );
    assert_toolbar_icon_btn_spec(&app, modal_copy_btn, active_tok);
    assert_toolbar_icon_btn_spec(&app, modal_close_btn, active_tok);
    let modal_next_tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    theme_state.select_scheme(DesignScheme::Shadcn);
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Light);
    let _: FrameStats = app.step_frame().expect("modal live theme switch");
    assert_toolbar_icon_btn_spec(&app, modal_copy_btn, modal_next_tok);
    assert_toolbar_icon_btn_spec(&app, modal_close_btn, modal_next_tok);
    click_node_center(&mut app, modal_close_btn);
    assert!(!is_fullscreen_active());
    click_node_center(&mut app, mermaid_fs_btn);
    assert!(is_fullscreen_active());
    let mermaid_portal: NodeId = find_fs_portal_under(&app, mermaid_root);
    let modal_m_copy: NodeId =
        find_button_under(&app, mermaid_portal, "Copy").expect("modal mermaid copy btn");
    let modal_m_close: NodeId =
        find_button_under(&app, mermaid_portal, "Close").expect("modal mermaid close btn");
    assert_toolbar_icon_btn_spec(&app, modal_m_copy, modal_next_tok);
    assert_toolbar_icon_btn_spec(&app, modal_m_close, modal_next_tok);
    let mermaid_dark_tok: ThemeTokens =
        ThemeTokens::resolve(DesignScheme::Supabase, ThemeMode::Dark);
    theme_state.select_scheme(DesignScheme::Supabase);
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("mermaid modal theme switch");
    assert_toolbar_icon_btn_spec(&app, modal_m_copy, mermaid_dark_tok);
    assert_toolbar_icon_btn_spec(&app, modal_m_close, mermaid_dark_tok);
    if let Some(zoom_reset_btn) = find_button_under(&app, mermaid_portal, "Reset Zoom") {
        let zoom_hover: PaintStyle =
            toolbar_action_button_style(mermaid_dark_tok, false, true, false).get_paint();
        let zoom_center: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                let node: &SceneNode = tree.get_node(zoom_reset_btn).expect("zoom reset btn");
                assert_eq!(
                    node.hover_paint()
                        .and_then(|paint: PaintStyle| paint.background_color()),
                    zoom_hover.background_color()
                );
                let bounds: Rect = tree
                    .node_screen_bounds(zoom_reset_btn)
                    .expect("zoom reset bounds");
                Point::new(
                    bounds.get_x() + bounds.get_width() * 0.5,
                    bounds.get_y() + bounds.get_height() * 0.5,
                )
            },
            Point::default(),
        );
        let zoom_ptr: PointerEvent = PointerEvent::mouse(zoom_center.get_x(), zoom_center.get_y());
        app.dispatch_window_event(WindowEvent::PointerMove(wid, zoom_ptr));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, zoom_ptr));
        app.dispatch_window_event(WindowEvent::PointerCancel(wid, zoom_ptr.get_pointer_id()));
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(0.0, 0.0)));
        let _: FrameStats = app.step_frame().expect("zoom reset cancel");
    }
    click_node_center(&mut app, modal_m_close);
    assert!(!is_fullscreen_active());
    set_reduced_motion(false);
    clear_provided_theme();
    reset_fullscreen_state();
}

#[test]
fn diff_viewer_json_tree_and_success_icon_align_with_code_block_toolbar_spec() {
    for scheme in DesignScheme::all() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tokens: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let palette: ThemePalette = tokens.get_palette();
            let success_icon_fg: Color =
                EuvFullscreenButton::resolve_toolbar_success_icon_color(palette);
            for (hovered, pressed) in [(false, false), (true, false), (true, true)] {
                let surface: SurfaceColors =
                    resolve_toolbar_action_surface(palette, hovered, pressed);
                let ratio: f32 = contrast_ratio(success_icon_fg, surface.get_bg());
                assert!(
                    ratio >= CONTRAST_MIN_TEXT,
                    "success icon contrast {ratio:.2} < {CONTRAST_MIN_TEXT} on {scheme:?} {mode:?} hovered={hovered} pressed={pressed}"
                );
            }
        }
    }
    let mut low_contrast_palette: ThemePalette =
        ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light).get_palette();
    let _: &mut ThemePalette = low_contrast_palette.set_success(low_contrast_palette.get_card());
    let fallback_fg: Color =
        EuvFullscreenButton::resolve_toolbar_success_icon_color(low_contrast_palette);
    let fallback_bg: Color =
        resolve_toolbar_action_surface(low_contrast_palette, true, true).get_bg();
    assert!(contrast_ratio(fallback_fg, fallback_bg) >= CONTRAST_MIN_TEXT);
    let mut empty_tree: SceneTree = SceneTree::default();
    EuvFullscreenButton::sync_toolbar_header_theme(
        &mut empty_tree,
        ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark),
        (NodeId::default(), NodeId::default(), NodeId::default()),
        &[(NodeId::default(), NodeId::default())],
    );
    ReactiveRuntime::reset();
    clear_provided_theme();
    let light_tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme_state.clone());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let diff_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let diff_write: Rc<Cell<NodeId>> = Rc::clone(&diff_cell);
    let json_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let json_write: Rc<Cell<NodeId>> = Rc::clone(&json_cell);
    let desc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let desc_write: Rc<Cell<NodeId>> = Rc::clone(&desc_cell);
    let _: NodeId = app.mount(move || {
        let diff_node: NodeId = EuvDiffViewer::new(
            "fn a() -> i32 { 1 }".to_string(),
            "fn a() -> i32 { 2 }".to_string(),
            light_tok,
        )
        .old_title("old.rs")
        .new_title("new.rs")
        .mount();
        let json_node: NodeId =
            EuvJsonTree::new("{\"ok\": true, \"count\": 3}".to_string(), light_tok).mount();
        let desc_node: NodeId = EuvDescriptions::new(
            vec![
                EuvDescriptionItem::new("Token".to_string(), "euv_live_key".to_string())
                    .copyable(true),
            ],
            light_tok,
        )
        .mount();
        diff_write.set(diff_node);
        json_write.set(json_node);
        desc_write.set(desc_node);
        let col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_style
                { diff_node }
                { json_node }
                { desc_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let find_text_parent: fn(&App, NodeId, &str) -> (NodeId, NodeId) =
        |host: &App, root: NodeId, target: &str| -> (NodeId, NodeId) {
            host.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut stack: Vec<NodeId> = vec![root];
                    while let Some(nid) = stack.pop() {
                        if let Some(node) = tree.get_node(nid) {
                            if let NodeKind::Text(txt) = node.get_kind()
                                && txt.as_str() == target
                                && let Some(parent_id) = node.parent_id()
                            {
                                return (parent_id, nid);
                            }
                            stack.extend(tree.children_iter(nid));
                        }
                    }
                    panic!("missing badge text {target}");
                },
                (NodeId::default(), NodeId::default()),
            )
        };
    for (scheme, mode) in [
        (DesignScheme::Shadcn, ThemeMode::Light),
        (DesignScheme::Stripe, ThemeMode::Dark),
    ] {
        theme_state.select_scheme(scheme);
        let _: bool = theme_state.get_mode().set_if_changed(mode);
        let _: FrameStats = app.step_frame().expect("theme step");
        let expected_tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
        let pal: ThemePalette = expected_tok.get_palette();
        let geo: ThemeGeometry = expected_tok.get_geometry();
        let hdr_surf: SurfaceColors = EuvFullscreenButton::resolve_toolbar_header_surface(pal);
        let act_surf: SurfaceColors = resolve_toolbar_action_surface(pal, false, false);
        let (diff_add_pill, diff_add_txt): (NodeId, NodeId) =
            find_text_parent(&app, diff_cell.get(), "+1");
        let (diff_del_pill, diff_del_txt): (NodeId, NodeId) =
            find_text_parent(&app, diff_cell.get(), "-1");
        let (json_lang_pill, json_lang_txt): (NodeId, NodeId) =
            find_text_parent(&app, json_cell.get(), "JSON");
        app.get_scene().with_read(
            |tree: &SceneTree| {
                for root_id in [diff_cell.get(), json_cell.get()] {
                    let root_node: &SceneNode = tree.get_node(root_id).expect("root node");
                    assert_eq!(
                        root_node.style_ref().get_paint().get_border(),
                        Border::new(geo.get_border_width().max(1.0), pal.get_border())
                    );
                    let header_id: NodeId = tree.first_child(root_id).expect("header child");
                    let header_node: &SceneNode = tree.get_node(header_id).expect("header node");
                    assert_eq!(
                        header_node.style_ref().get_paint().background_color(),
                        Some(hdr_surf.get_bg())
                    );
                }
                for (pill_id, txt_id, exact_action_fg) in [
                    (diff_add_pill, diff_add_txt, false),
                    (diff_del_pill, diff_del_txt, false),
                    (json_lang_pill, json_lang_txt, true),
                ] {
                    let pill_node: &SceneNode = tree.get_node(pill_id).expect("pill node");
                    let st: &Style = pill_node.style_ref();
                    assert_eq!(
                        st.get_layout().get_height(),
                        Length::Number(geo.get_control_sm())
                    );
                    assert_eq!(
                        st.get_paint().get_radius(),
                        CornerRadius::all(geo.get_radius_sm())
                    );
                    assert_eq!(st.get_paint().background_color(), Some(act_surf.get_bg()));
                    assert_eq!(
                        st.get_paint().get_border(),
                        Border::new(geo.get_border_width(), act_surf.get_border())
                    );
                    let fg: Color = tree
                        .get_node(txt_id)
                        .expect("pill text")
                        .style_ref()
                        .get_text()
                        .get_color();
                    if exact_action_fg {
                        assert_eq!(fg, act_surf.get_fg());
                    } else {
                        assert!(contrast_ratio(fg, act_surf.get_bg()) >= CONTRAST_MIN_TEXT);
                    }
                }
                let mut stack: Vec<NodeId> = vec![desc_cell.get()];
                let mut found_desc_copy: bool = false;
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                            props.get_role() == A11yRole::Button
                                && props.get_label() == "Copy value to clipboard"
                        }) {
                            let canvas_id: NodeId =
                                tree.children_iter(nid).next().expect("desc copy canvas");
                            let canvas_st: &Style =
                                tree.get_node(canvas_id).expect("canvas").style_ref();
                            assert_eq!(
                                canvas_st.get_layout().get_width(),
                                Length::Number(FULLSCREEN_BTN_ICON_SIZE)
                            );
                            assert_eq!(
                                canvas_st.get_layout().get_height(),
                                Length::Number(FULLSCREEN_BTN_ICON_SIZE)
                            );
                            found_desc_copy = true;
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                assert!(found_desc_copy);
            },
            (),
        );
    }
    clear_provided_theme();
}

#[test]
fn code_block_fullscreen_long_content_scrolls_vertically_with_gutter_in_sync() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    clear_provided_theme();
    set_reduced_motion(true);
    let init_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Dark);
    provide_theme(theme_state);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let wid: WindowId = app.get_window_state().get_id();
    let long_code: String = (1..=140)
        .map(|line_no: usize| {
            format!("let line_{line_no:03}: usize = {line_no} * 2; // long fullscreen scroll check")
        })
        .collect::<Vec<String>>()
        .join("\n");
    let code_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_root_write: Rc<Cell<NodeId>> = Rc::clone(&code_root_cell);
    let _: NodeId = app.mount(move || {
        let code_node: NodeId = EuvCodeBlock::new(long_code, init_tokens)
            .language("rust")
            .filename("src/long.rs")
            .mount();
        code_root_write.set(code_node);
        code_node
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    let fs_btn_center: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<Point> {
                let mut stack: Vec<NodeId> = vec![code_root_cell.get()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                            props.get_role() == A11yRole::Button
                                && props.get_label().as_str() == FULLSCREEN_BTN_ENTER_LABEL
                        }) && let Some(rect) = tree.node_screen_bounds(nid)
                        {
                            return Some(Point::new(
                                rect.get_x() + rect.get_width() * 0.5,
                                rect.get_y() + rect.get_height() * 0.5,
                            ));
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                None
            },
            None,
        )
        .expect("fullscreen expand button bounds");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(fs_btn_center.get_x(), fs_btn_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(fs_btn_center.get_x(), fs_btn_center.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("fullscreen opened");
    let (body_scroll_id, max_scroll_y, scroll_center): (NodeId, f32, Point) = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| -> Option<(NodeId, f32, Point)> {
                let fs_portal: NodeId =
                    tree.children_iter(code_root_cell.get())
                        .find(|cid: &NodeId| {
                            tree.get_node(*cid).is_some_and(|n: &SceneNode| {
                                matches!(n.get_kind(), NodeKind::Portal)
                            })
                        })?;
                let mut stack: Vec<NodeId> = vec![fs_portal];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if matches!(node.get_kind(), NodeKind::ScrollView)
                            && node.style_ref().paint_ref().get_stop_scroll_propagation()
                        {
                            let lb: &LayoutBox = node.layout_box_ref();
                            let max_y: f32 = (lb.get_content_size().get_height()
                                - lb.get_bounds().get_height())
                            .max(0.0);
                            let rect: Rect = tree.node_screen_bounds(nid)?;
                            return Some((
                                nid,
                                max_y,
                                Point::new(
                                    rect.get_x() + rect.get_width() * 0.5,
                                    rect.get_y() + rect.get_height() * 0.5,
                                ),
                            ));
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                None
            },
            None,
        )
        .expect("fullscreen code body scroll view");
    assert!(
        max_scroll_y > 1000.0,
        "140-line fullscreen code block must expose large vertical scroll range, got max_scroll_y={max_scroll_y}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(scroll_center.get_x(), scroll_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 600.0)));
    let _: FrameStats = app.step_frame().expect("after wheel scroll");
    let scrolled_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| -> f32 {
            tree.get_node(body_scroll_id)
                .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        scrolled_y >= 550.0,
        "vertical wheel scroll inside fullscreen code body must advance scroll_y (got {scrolled_y}, max={max_scroll_y})"
    );
    clear_provided_theme();
}

#[test]
fn mermaid_fullscreen_fills_viewport_width_and_preserves_aspect_ratio_without_toolbar_overlap() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(1200, 800)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("mermaid fullscreen app");
    let root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_set: Rc<Cell<NodeId>> = Rc::clone(&root_slot);
    let _: NodeId = app.mount(move || {
        let diag: NodeId = EuvMermaid::new(
            "graph LR\n  A[Agent] --> B[Tool]\n  B --> C[Result]".to_string(),
            tokens,
        )
        .mount();
        root_set.set(diag);
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: host_st
                { diag }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("mermaid init frame");
    let fs_btn: NodeId = find_visible_button_by_label(&app, FULLSCREEN_BTN_ENTER_LABEL, 0)
        .expect("mermaid fullscreen button");
    click_node_center(&mut app, fs_btn);
    assert!(is_fullscreen_active());
    let (canvas_rect, button_rects): (Rect, Vec<Rect>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut portal_opt: Option<NodeId> = None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive()
                    && matches!(node.get_kind(), NodeKind::Portal)
                    && node.style_ref().get_layout().get_display() == Display::Flex
                {
                    portal_opt = Some(NodeId::new(idx as u32, node.get_generation()));
                    break;
                }
            }
            let portal_id: NodeId = portal_opt.expect("active mermaid fullscreen portal");
            let mut cv_rect: Rect = Rect::default();
            let mut btns: Vec<Rect> = Vec::new();
            let mut stack: Vec<NodeId> = vec![portal_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::Canvas(_))
                        && let Some(r) = tree.node_screen_bounds(nid)
                        && r.get_width() > 200.0
                    {
                        cv_rect = r;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|p: &A11yProps| p.get_role() == A11yRole::Button)
                        && let Some(r) = tree.node_screen_bounds(nid)
                        && r.get_width() > 0.5
                    {
                        btns.push(r);
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            btns.sort_by(|a: &Rect, b: &Rect| {
                a.get_x().partial_cmp(&b.get_x()).unwrap_or(Ordering::Equal)
            });
            (cv_rect, btns)
        },
        (Rect::default(), Vec::new()),
    );
    assert!(
        canvas_rect.get_width() >= 1100.0,
        "fullscreen mermaid diagram must fill available width (~1168px on 1200px viewport), got {:?}",
        canvas_rect
    );
    assert!(
        canvas_rect.get_height() >= 160.0,
        "fullscreen mermaid diagram must preserve proportional height, got {:?}",
        canvas_rect
    );
    assert!(
        button_rects.len() >= 4,
        "expected fullscreen toolbar buttons"
    );
    for pair in button_rects.windows(2) {
        let gap: f32 = pair[1].get_x() - pair[0].right();
        assert!(
            gap >= SPACE_SM - 1.0,
            "fullscreen toolbar buttons must not overlap and keep >= SPACE_SM gap (got {gap}, left={:?}, right={:?})",
            pair[0],
            pair[1]
        );
    }
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    clear_provided_theme();
}
