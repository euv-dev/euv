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
        EuvFullscreenButton::resolve_surface(tokens.get_palette(), mode, false, false);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for &nid in nodes.iter() {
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
                match mode {
                    EuvFullscreenButtonMode::Enter => {
                        assert_eq!(
                            count_text_nodes_in_subtree(tree, nid),
                            0,
                            "{route_desc}: enter fullscreen button must have zero visible text children"
                        );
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
                            st.get_paint().get_border(),
                            Border::new(geometry.get_border_width(), surface.get_border()),
                            "{route_desc}: fullscreen button border mismatch"
                        );
                    }
                    EuvFullscreenButtonMode::Exit => {
                        let exit_h: f32 = geometry
                            .get_control_md()
                            .max(FULLSCREEN_EXIT_BTN_MIN_HEIGHT);
                        let border_w: f32 = geometry.get_border_width().max(1.5);
                        assert_eq!(
                            count_text_nodes_in_subtree(tree, nid),
                            1,
                            "{route_desc}: exit fullscreen pill must render one visible Exit text child"
                        );
                        assert_eq!(
                            st.get_layout().get_min_width(),
                            Length::Number(FULLSCREEN_EXIT_BTN_MIN_WIDTH),
                            "{route_desc}: exit fullscreen button min width mismatch"
                        );
                        assert_eq!(
                            st.get_layout().get_height(),
                            Length::Number(exit_h),
                            "{route_desc}: exit fullscreen button height mismatch"
                        );
                        assert_eq!(
                            st.get_paint().get_radius(),
                            CornerRadius::all(RADIUS_PILL),
                            "{route_desc}: exit fullscreen pill radius mismatch"
                        );
                        assert_eq!(
                            st.get_paint().get_border(),
                            Border::new(border_w, surface.get_border()),
                            "{route_desc}: exit fullscreen button border mismatch"
                        );
                    }
                }
                assert_eq!(
                    st.get_paint().background_color(),
                    Some(surface.get_bg()),
                    "{route_desc}: fullscreen button background mismatch"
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
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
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
        assert!(EuvFullscreenContext::is_active());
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
        assert!(!EuvFullscreenContext::is_active());
    }
    EuvFullscreenContext::reset();
}

fn primary_viewport_bounds(app: &App, state: &ShowcaseState, route: &str) -> Rect {
    let Some(viewport): Option<NodeId> = state.primary_game_viewport(route) else {
        panic!("primary viewport recorded for {route}");
    };
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(viewport).unwrap_or_else(|| {
                tree.get_node(viewport)
                    .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                    .unwrap_or_default()
            })
        },
        Rect::default(),
    )
}

fn visible_text_contains(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(text) = node.get_kind()
                    && text.contains(needle)
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                {
                    return true;
                }
            }
            false
        },
        false,
    )
}

fn assert_water_pointer_drag_updates_virtual_stick(
    app: &mut App,
    state: &ShowcaseState,
    point: Point,
) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(point.get_x() + 64.0, point.get_y() + 32.0),
    ));
    let axis: Point = state
        .get_water_host()
        .get_input()
        .borrow()
        .get_virtual_axis();
    assert!(axis.get_x() > 0.1 && axis.get_y() > 0.1);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(point.get_x() + 64.0, point.get_y() + 32.0),
    ));
}

#[test]
fn water_motion_permission_status_is_visible_and_updates_in_both_viewports() {
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("showcase app");
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_WATER.to_string());
    let _: FrameStats = step_parity_frames(&mut app, 8);
    let initial_status: String = state.get_water_sensor_perm_status().get_untracked();
    assert!(visible_text_contains(&app, initial_status.as_str()));
    let inline_bounds: Rect = primary_viewport_bounds(&app, &state, ROUTE_WATER);
    let inline_point: Point = Point::new(
        inline_bounds.get_x() + inline_bounds.get_width() * 0.5,
        inline_bounds.get_y() + inline_bounds.get_height() * 0.5,
    );
    let _: FrameStats = click_at(&mut app, inline_point);
    let _: FrameStats = step_parity_frames(&mut app, 2);
    let inline_status: String = state.get_water_sensor_perm_status().get_untracked();
    assert_ne!(inline_status, initial_status);
    assert!(
        inline_status.contains("enabled") || inline_status.contains("unavailable"),
        "unexpected inline motion permission status: {inline_status}"
    );
    assert!(visible_text_contains(&app, inline_status.as_str()));
    assert_water_pointer_drag_updates_virtual_stick(&mut app, &state, inline_point);
    let _: bool = state.get_water_fullscreen_open().set_if_changed(true);
    let _: FrameStats = step_parity_frames(&mut app, 8);
    assert!(state.get_water_fullscreen_open().get_untracked());
    assert!(visible_text_contains(&app, inline_status.as_str()));
    let pending_status: String = String::from("Waiting for motion permission retry");
    let _: bool = state
        .get_water_sensor_perm_status()
        .set_if_changed(pending_status.clone());
    let _: FrameStats = step_parity_frames(&mut app, 2);
    assert!(visible_text_contains(&app, pending_status.as_str()));
    let fullscreen_bounds: Rect = primary_viewport_bounds(&app, &state, ROUTE_WATER);
    let fullscreen_point: Point = Point::new(
        fullscreen_bounds.get_x() + fullscreen_bounds.get_width() * 0.5,
        fullscreen_bounds.get_y() + fullscreen_bounds.get_height() * 0.5,
    );
    let _: FrameStats = click_at(&mut app, fullscreen_point);
    let _: FrameStats = step_parity_frames(&mut app, 2);
    let fullscreen_status: String = state.get_water_sensor_perm_status().get_untracked();
    assert_ne!(fullscreen_status, pending_status);
    assert!(
        fullscreen_status.contains("enabled") || fullscreen_status.contains("unavailable"),
        "unexpected fullscreen motion permission status: {fullscreen_status}"
    );
    assert!(visible_text_contains(&app, fullscreen_status.as_str()));
    assert_water_pointer_drag_updates_virtual_stick(&mut app, &state, fullscreen_point);
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

fn scripted_motion_permission(attempts: &Cell<usize>) -> bool {
    let attempt: usize = attempts.get().saturating_add(1);
    attempts.set(attempt);
    attempt.is_multiple_of(2)
}

#[test]
fn water_motion_permission_retries_after_denial_in_both_viewports() {
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::default();
    let attempts: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let mount_state: ShowcaseState = state.clone();
    let inline_attempts: Rc<Cell<usize>> = Rc::clone(&attempts);
    let fullscreen_attempts: Rc<Cell<usize>> = Rc::clone(&attempts);
    let mut config_spec: AppConfig = AppConfig::default();
    let mut window: WindowConfig = WindowConfig::default();
    window
        .set_size(800, 600)
        .set_render(RenderConfig::software());
    config_spec.set_window(window);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("water permission app");
    let mut inline_viewport: NodeId = NodeId::default();
    let mut fullscreen_viewport: NodeId = NodeId::default();
    let _: NodeId = app.mount(move || {
        let viewport_style: Style = style! {
            Width::Size(Length::Number(320.0))
            Height::Size(Length::Number(240.0))
            Paint::Background(Color::hex(0x111827))
        };
        let inline_root: NodeId = view! {
            view {
                node_ref: inline_viewport
                style: viewport_style
            }
        };
        let fullscreen_root: NodeId = view! {
            view {
                node_ref: fullscreen_viewport
                style: viewport_style
            }
        };
        mount_water_motion_permission(&mount_state, inline_root, inline_viewport, move || {
            scripted_motion_permission(&inline_attempts)
        });
        mount_water_motion_permission(
            &mount_state,
            fullscreen_root,
            fullscreen_viewport,
            move || scripted_motion_permission(&fullscreen_attempts),
        );
        view! {
            row {
                { inline_root }
                { fullscreen_root }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let inline_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(inline_viewport).unwrap_or_default(),
        Rect::default(),
    );
    let fullscreen_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(fullscreen_viewport)
                .unwrap_or_default()
        },
        Rect::default(),
    );
    let inline_point: Point = Point::new(
        inline_bounds.get_x() + inline_bounds.get_width() * 0.5,
        inline_bounds.get_y() + inline_bounds.get_height() * 0.5,
    );
    let fullscreen_point: Point = Point::new(
        fullscreen_bounds.get_x() + fullscreen_bounds.get_width() * 0.5,
        fullscreen_bounds.get_y() + fullscreen_bounds.get_height() * 0.5,
    );
    let _: FrameStats = click_at(&mut app, inline_point);
    assert_eq!(attempts.get(), 1);
    assert!(
        state
            .get_water_sensor_perm_status()
            .get_untracked()
            .contains("unavailable")
    );
    let _: FrameStats = click_at(&mut app, fullscreen_point);
    assert_eq!(attempts.get(), 2);
    assert!(
        state
            .get_water_sensor_perm_status()
            .get_untracked()
            .contains("enabled")
    );
    let _: FrameStats = click_at(&mut app, inline_point);
    assert_eq!(attempts.get(), 3);
    assert!(
        state
            .get_water_sensor_perm_status()
            .get_untracked()
            .contains("unavailable")
    );
    let _: FrameStats = click_at(&mut app, fullscreen_point);
    assert_eq!(attempts.get(), 4);
    assert!(
        state
            .get_water_sensor_perm_status()
            .get_untracked()
            .contains("enabled")
    );
    ReactiveRuntime::reset();
}

#[test]
fn overview_home_page_exposes_clickable_github_repository_url_opening_browser() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).expect("showcase app");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let _: FrameStats = app.step_frame().expect("overview frame");
    let link_pt: Point = find_a11y_center(&app, OVERVIEW_GITHUB_LINK_A11Y);
    let _: FrameStats = click_at(&mut app, link_pt);
    assert_eq!(
        SystemCapabilities::last_opened_external_url().as_deref(),
        Some(PROJECT_GITHUB_URL)
    );
    let btn_pt: Point = find_a11y_center(&app, BTN_OPEN_GITHUB);
    let _: FrameStats = click_at(&mut app, btn_pt);
    assert_eq!(
        SystemCapabilities::last_opened_external_url().as_deref(),
        Some(PROJECT_GITHUB_URL)
    );
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
    assert_eq!(report.get_error_count(), 0);
    ReactiveRuntime::reset();
}

#[test]
fn inline_game_routes_anchor_fullscreen_button_inside_viewport_and_clear_stale_input_focus() {
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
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
    ReactiveRuntime::reset();
}

fn find_overview_grid_card_bounds(app: &App, needle: &str, by_a11y: bool) -> Rect {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                let matched: bool = if by_a11y {
                    node.a11y_props_ref()
                        .is_some_and(|p: &A11yProps| p.get_label() == needle)
                } else {
                    matches!(node.get_kind(), NodeKind::Text(t) if t.as_str() == needle)
                };
                if !matched {
                    continue;
                }
                let mut cur: NodeId = nid;
                let mut hops: usize = 0;
                while hops < 12 {
                    let parent_opt: Option<NodeId> =
                        tree.get_node(cur).and_then(|n: &SceneNode| n.parent_id());
                    let Some(cell_id) = parent_opt else {
                        break;
                    };
                    let row_opt: Option<NodeId> = tree
                        .get_node(cell_id)
                        .and_then(|n: &SceneNode| n.parent_id());
                    let grid_opt: Option<NodeId> = row_opt.and_then(|rid: NodeId| {
                        tree.get_node(rid).and_then(|n: &SceneNode| n.parent_id())
                    });
                    if grid_opt.is_some_and(|gid: NodeId| {
                        tree.get_node(gid).is_some_and(|gn: &SceneNode| {
                            gn.a11y_props_ref().is_some_and(|p: &A11yProps| {
                                p.get_label() == OVERVIEW_UNIFORM_GRID_A11Y
                            })
                        })
                    }) {
                        return tree.node_screen_bounds(cur).unwrap_or_default();
                    }
                    cur = cell_id;
                    hops += 1;
                }
            }
            Rect::default()
        },
        Rect::default(),
    )
}

fn assert_overview_card_rects_uniform(rects: &[Rect], label: &str) {
    assert!(!rects.is_empty(), "{label}: expected non-empty card rects");
    let ref_w: f32 = rects[0].get_width();
    assert!(ref_w > 80.0, "{label}: invalid card width {ref_w}");
    for (idx, rect) in rects.iter().enumerate() {
        assert!(
            (rect.get_width() - ref_w).abs() <= 1.0,
            "{label}: card #{idx} width {:.2} differs from reference {:.2}",
            rect.get_width(),
            ref_w
        );
        assert!(
            rect.get_height() > 24.0,
            "{label}: card #{idx} collapsed height {:.2}",
            rect.get_height()
        );
    }
    for (i, a) in rects.iter().enumerate() {
        for (j, b) in rects.iter().enumerate().skip(i + 1) {
            if (a.get_y() - b.get_y()).abs() <= 2.0 {
                assert!(
                    (a.get_height() - b.get_height()).abs() <= 1.0,
                    "{label}: same-row cards #{i} ({:.2}) and #{j} ({:.2}) height mismatch",
                    a.get_height(),
                    b.get_height()
                );
            }
            let overlap_x: bool = a.get_x() < b.get_x() + b.get_width() - 0.5
                && b.get_x() < a.get_x() + a.get_width() - 0.5;
            let overlap_y: bool = a.get_y() < b.get_y() + b.get_height() - 0.5
                && b.get_y() < a.get_y() + a.get_height() - 0.5;
            assert!(
                !(overlap_x && overlap_y),
                "{label}: cards #{i} ({a:?}) and #{j} ({b:?}) overlap"
            );
        }
    }
}

#[test]
fn overview_pc_home_card_grids_enforce_equal_widths_uniform_row_heights_and_zero_overlap() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 1.0)
            .expect("showcase app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
    let kpi_labels: [&str; 4] = [
        KPI_THEME_LABEL,
        KPI_RENDER_LABEL,
        KPI_MODULES_LABEL,
        KPI_TARGETS_LABEL,
    ];
    let tile_labels: Vec<String> = SHOWCASE_ROUTES
        .iter()
        .filter(|spec: &&ShowcaseRouteSpec| spec.get_path() != ROUTE_OVERVIEW)
        .map(|spec: &ShowcaseRouteSpec| format!("{} — {}", spec.get_label(), spec.get_summary()))
        .collect();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    for (vw, vh) in [(1280u32, 800u32), (1440u32, 900u32)] {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = step_parity_frames(&mut app, 4);
        let kpi_rects: Vec<Rect> = kpi_labels
            .iter()
            .map(|lbl: &&str| find_overview_grid_card_bounds(&app, lbl, false))
            .collect();
        assert_overview_card_rects_uniform(&kpi_rects, &format!("kpi-{vw}x{vh}"));
        for rect in kpi_rects.iter().skip(1) {
            assert!((rect.get_y() - kpi_rects[0].get_y()).abs() <= 1.0);
        }
        let tile_rects: Vec<Rect> = tile_labels
            .iter()
            .map(|lbl: &String| find_overview_grid_card_bounds(&app, lbl, true))
            .collect();
        assert_eq!(tile_rects.len(), 27);
        assert_overview_card_rects_uniform(&tile_rects, &format!("directory-{vw}x{vh}"));
        let highlight_rects: Vec<Rect> = HIGHLIGHT_TITLES
            .iter()
            .map(|lbl: &&str| find_overview_grid_card_bounds(&app, lbl, false))
            .collect();
        assert_overview_card_rects_uniform(&highlight_rects, &format!("highlights-{vw}x{vh}"));
        for rect in highlight_rects.iter().skip(1) {
            assert!((rect.get_y() - highlight_rects[0].get_y()).abs() <= 1.0);
        }
        let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert_eq!(
            report.get_error_count(),
            0,
            "overview {vw}x{vh} reported anomalies: {:?}",
            report.get_findings()
        );
    }
    for (vw, vh) in [(800u32, 600u32), (390u32, 844u32)] {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = step_parity_frames(&mut app, 4);
        let tile_rects: Vec<Rect> = tile_labels
            .iter()
            .map(|lbl: &String| find_overview_grid_card_bounds(&app, lbl, true))
            .collect();
        assert_overview_card_rects_uniform(&tile_rects, &format!("directory-{vw}x{vh}"));
    }
    ReactiveRuntime::reset();
}
