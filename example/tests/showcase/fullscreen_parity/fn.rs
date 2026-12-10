use super::*;

fn step_parity_frames(app: &mut App, count: usize) -> FrameStats {
    let mut last: FrameStats = FrameStats::default();
    for _ in 0..count {
        last = app.step_game_frame(1.0 / 60.0).expect("parity frame");
    }
    last
}

fn count_text_nodes_in_subtree(tree: &SceneTree, root: NodeId) -> usize {
    let mut total: usize = 0;
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if matches!(node.get_kind(), NodeKind::Text(_)) {
                total += 1;
            }
            stack.extend(tree.children_iter(nid));
        }
    }
    total
}

fn count_canvas_children_direct(tree: &SceneTree, root: NodeId) -> usize {
    tree.children_iter(root)
        .filter(|&cid: &NodeId| {
            tree.get_node(cid)
                .is_some_and(|child: &SceneNode| matches!(child.get_kind(), NodeKind::Canvas(_)))
        })
        .count()
}

fn collect_visible_fullscreen_buttons(app: &App, label: &str) -> Vec<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found: Vec<NodeId> = Vec::new();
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
                    found.push(nid);
                }
            }
            found
        },
        Vec::new(),
    )
}

fn assert_unified_fullscreen_button_nodes(
    app: &App,
    nodes: &[NodeId],
    tokens: ThemeTokens,
    mode: EuvFullscreenButtonMode,
    route_desc: &str,
) {
    let geometry: ThemeGeometry = tokens.get_geometry();
    let surface: SurfaceColors =
        resolve_fullscreen_button_surface(tokens.get_palette(), mode, false, false);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for &nid in nodes.iter() {
                assert_eq!(
                    count_text_nodes_in_subtree(tree, nid),
                    0,
                    "{route_desc}: fullscreen button must have zero visible text children"
                );
                assert_eq!(
                    count_canvas_children_direct(tree, nid),
                    1,
                    "{route_desc}: fullscreen button must render exactly one icon canvas"
                );
                let node: &SceneNode = tree.get_node(nid).expect("fullscreen btn node");
                assert!(
                    node.get_interaction().get_focusable(),
                    "{route_desc}: fullscreen button must be focusable"
                );
                let st: &Style = node.style_ref();
                assert_eq!(
                    st.get_layout().get_width(),
                    Length::Number(geometry.get_control_sm()),
                    "{route_desc}: fullscreen button width mismatch"
                );
                assert_eq!(
                    st.get_layout().get_height(),
                    Length::Number(geometry.get_control_sm()),
                    "{route_desc}: fullscreen button height mismatch"
                );
                assert_eq!(
                    st.get_paint().get_radius(),
                    CornerRadius::all(geometry.get_radius_sm()),
                    "{route_desc}: fullscreen button radius mismatch"
                );
                assert_eq!(
                    st.get_paint().background_color(),
                    Some(surface.get_bg()),
                    "{route_desc}: fullscreen button background mismatch"
                );
                assert_eq!(
                    st.get_paint().get_border(),
                    Border::new(geometry.get_border_width(), surface.get_border()),
                    "{route_desc}: fullscreen button border mismatch"
                );
                let canvas_id: NodeId = tree.children_iter(nid).next().expect("icon canvas");
                let canvas_node: &SceneNode = tree.get_node(canvas_id).expect("canvas node");
                assert_eq!(
                    canvas_node.style_ref().get_layout().get_width(),
                    Length::Number(FULLSCREEN_BTN_ICON_SIZE),
                    "{route_desc}: icon canvas width mismatch"
                );
                assert_eq!(
                    canvas_node.style_ref().get_layout().get_height(),
                    Length::Number(FULLSCREEN_BTN_ICON_SIZE),
                    "{route_desc}: icon canvas height mismatch"
                );
            }
        },
        (),
    );
}

#[test]
fn all_showcase_fullscreen_pages_share_unified_icon_only_buttons_across_themes_and_viewports() {
    reset_reactive_runtime();
    reset_fullscreen_state();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("showcase app");
    let wid: WindowId = app.get_window_state().get_id();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let routes: [&str; 8] = [
        ROUTE_GAME,
        ROUTE_GAME_3D,
        ROUTE_WATER,
        ROUTE_CHARTS,
        ROUTE_MERMAID,
        ROUTE_MARKDOWN,
        ROUTE_DATA,
        ROUTE_BLENDER,
    ];
    let matrices: [(ThemeMode, u32, u32); 4] = [
        (ThemeMode::Light, 1280, 800),
        (ThemeMode::Dark, 1280, 800),
        (ThemeMode::Light, 390, 844),
        (ThemeMode::Dark, 390, 844),
    ];
    for &(theme_mode, vw, vh) in matrices.iter() {
        state.get_theme().select_scheme(DesignScheme::Shadcn);
        let _: bool = state.get_theme().get_mode().set_if_changed(theme_mode);
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, theme_mode);
        for &route in routes.iter() {
            let _: bool = state.get_route().set_if_changed(route.to_string());
            let _: FrameStats = step_parity_frames(&mut app, 24);
            let enter_btns: Vec<NodeId> =
                collect_visible_fullscreen_buttons(&app, FULLSCREEN_BTN_ENTER_LABEL);
            assert!(
                !enter_btns.is_empty(),
                "route {route} ({theme_mode:?} {vw}x{vh}) must expose unified icon-only Fullscreen button"
            );
            let ctx_label: String = format!("{route} ({theme_mode:?} {vw}x{vh})");
            assert_unified_fullscreen_button_nodes(
                &app,
                enter_btns.as_slice(),
                tokens,
                EuvFullscreenButtonMode::Enter,
                ctx_label.as_str(),
            );
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            let errors: Vec<String> = report
                .get_findings()
                .iter()
                .filter(|finding: &&UiAnomalyFinding| {
                    finding.get_severity() == UiAnomalySeverity::Error
                })
                .map(|finding: &UiAnomalyFinding| finding.get_message().to_string())
                .collect();
            assert!(
                errors.is_empty(),
                "{ctx_label} reported UI anomaly errors: {errors:?}"
            );
        }
    }
    state.get_theme().select_scheme(DesignScheme::Shadcn);
    let _: bool = state.get_theme().get_mode().set_if_changed(ThemeMode::Dark);
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let dark_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    for &game_route in [ROUTE_GAME, ROUTE_GAME_3D, ROUTE_WATER].iter() {
        let _: bool = state.get_route().set_if_changed(game_route.to_string());
        let _: FrameStats = step_parity_frames(&mut app, 24);
        let enter_pt: Point = find_a11y_center(&app, FULLSCREEN_BTN_ENTER_LABEL);
        let _: FrameStats = click_at(&mut app, enter_pt);
        let _: FrameStats = step_parity_frames(&mut app, 4);
        assert!(is_fullscreen_active());
        let exit_btns: Vec<NodeId> =
            collect_visible_fullscreen_buttons(&app, FULLSCREEN_BTN_EXIT_LABEL);
        assert_eq!(exit_btns.len(), 1);
        assert_unified_fullscreen_button_nodes(
            &app,
            exit_btns.as_slice(),
            dark_tokens,
            EuvFullscreenButtonMode::Exit,
            game_route,
        );
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        let _: FrameStats = step_parity_frames(&mut app, 4);
        assert!(!is_fullscreen_active());
    }
    reset_fullscreen_state();
}

#[test]
fn overview_home_page_exposes_clickable_github_repository_url_opening_browser() {
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("showcase app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_frame().expect("overview frame");
    let link_pt: Point = find_a11y_center(&app, OVERVIEW_GITHUB_LINK_A11Y);
    let _: FrameStats = click_at(&mut app, link_pt);
    assert_eq!(
        last_opened_external_url().as_deref(),
        Some(PROJECT_GITHUB_URL)
    );
    let btn_pt: Point = find_a11y_center(&app, BTN_OPEN_GITHUB);
    let _: FrameStats = click_at(&mut app, btn_pt);
    assert_eq!(
        last_opened_external_url().as_deref(),
        Some(PROJECT_GITHUB_URL)
    );
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    assert_eq!(report.get_error_count(), 0);
    reset_reactive_runtime();
}

#[test]
fn inline_game_routes_anchor_fullscreen_button_inside_viewport_and_clear_stale_input_focus() {
    reset_reactive_runtime();
    reset_fullscreen_state();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("showcase app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    let _: FrameStats = step_parity_frames(&mut app, 4);
    let first_input: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .find_map(|(idx, node): (usize, &SceneNode)| {
                    if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if tree.is_node_visible(nid) {
                            return Some(nid);
                        }
                    }
                    None
                })
        },
        None,
    );
    if let Some(inp_id) = first_input {
        let _: Vec<(EventHandler, Event)> = app.get_scene().with_write(
            |tree: &mut SceneTree| tree.update_focus(Some(inp_id)),
            Vec::new(),
        );
    }
    let game_routes: [&str; 3] = [ROUTE_GAME, ROUTE_GAME_3D, ROUTE_WATER];
    for &route in game_routes.iter() {
        let _: bool = state.get_route().set_if_changed(route.to_string());
        let _: FrameStats = step_parity_frames(&mut app, 8);
        let focused_is_input: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_focus()
                    .focused_node()
                    .and_then(|fid: NodeId| tree.get_node(fid))
                    .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Input(_)))
            },
            false,
        );
        assert!(
            !focused_is_input,
            "route {route} must clear stale input focus on activation"
        );
        let enter_btns: Vec<NodeId> =
            collect_visible_fullscreen_buttons(&app, FULLSCREEN_BTN_ENTER_LABEL);
        assert!(!enter_btns.is_empty());
        let all_abs_anchored: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                enter_btns.iter().all(|&btn_id: &NodeId| {
                    let is_abs: bool = tree.get_node(btn_id).is_some_and(|btn: &SceneNode| {
                        btn.style_ref().get_layout().get_position() == Position::Absolute
                    });
                    if !is_abs {
                        return true;
                    }
                    tree.get_node(btn_id)
                        .and_then(|btn: &SceneNode| btn.parent_id())
                        .and_then(|pid: NodeId| tree.get_node(pid))
                        .is_some_and(|p: &SceneNode| {
                            let pos: Position = p.style_ref().get_layout().get_position();
                            pos == Position::Relative
                                || pos == Position::Absolute
                                || pos == Position::Fixed
                        })
                })
            },
            false,
        );
        assert!(
            all_abs_anchored,
            "route {route} absolute fullscreen enter buttons must be anchored inside a positioned viewport frame"
        );
    }
    reset_reactive_runtime();
}
