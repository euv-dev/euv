use super::*;

fn collect_horizontal_overflows(app: &App, vp_w: u32) -> Vec<(f32, f32, String)> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(f32, f32, String)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !node.get_alive() || !tree.is_node_visible(nid) {
                    continue;
                }
                let mut clipped_by_scroll: bool = false;
                let mut anc: Option<NodeId> = node.parent_id();
                while let Some(pid) = anc {
                    if let Some(pnode) = tree.get_node(pid) {
                        let pb: Rect = pnode.get_layout_box().get_bounds();
                        let overflow_mode: Overflow = pnode.get_style().get_layout().get_overflow();
                        if (overflow_mode == Overflow::Scroll || overflow_mode == Overflow::Hidden)
                            && pb.get_width() > 0.0
                            && pb.right() <= (vp_w as f32) + 1.5
                        {
                            clipped_by_scroll = true;
                            break;
                        }
                        anc = pnode.parent_id();
                    } else {
                        break;
                    }
                }
                if clipped_by_scroll {
                    continue;
                }
                let rect_bounds: Rect = node.get_layout_box().get_bounds();
                if rect_bounds.get_width() > 0.0 && rect_bounds.right() > (vp_w as f32) + 1.5 {
                    out.push((
                        rect_bounds.get_x(),
                        rect_bounds.right(),
                        format!("{:?}", node.get_kind()),
                    ));
                }
            }
            out
        },
        Vec::new(),
    )
}

fn count_visible_large_canvases(app: &App, min_height: f32) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .filter(|(idx, item_count): &(usize, &SceneNode)| {
                    let nid: NodeId = NodeId::new(*idx as u32, item_count.get_generation());
                    item_count.get_alive()
                        && tree.is_node_visible(nid)
                        && matches!(item_count.get_kind(), NodeKind::Canvas(_))
                        && item_count.get_layout_box().get_bounds().get_height() >= min_height
                })
                .count()
        },
        0,
    )
}

fn count_selectable_text_nodes(app: &App) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .filter(|(idx, item_count): &(usize, &SceneNode)| {
                    let nid: NodeId = NodeId::new(*idx as u32, item_count.get_generation());
                    item_count.get_alive()
                        && tree.is_node_visible(nid)
                        && matches!(item_count.get_kind(), NodeKind::Text(_))
                        && tree.effective_text_select_mode(nid) != TextSelectMode::None
                })
                .count()
        },
        0,
    )
}

fn has_visible_text_containing(app: &App, needle: &str) -> bool {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, scene_node): (usize, &SceneNode)| {
                    let nid: NodeId = NodeId::new(idx as u32, scene_node.get_generation());
                    scene_node.get_alive()
                        && tree.is_node_visible(nid)
                        && matches!(scene_node.get_kind(), NodeKind::Text(blend_factor) if blend_factor.contains(needle))
                })
        },
        false,
    )
}

#[test]
fn content_routes_mount_without_horizontal_overflow_at_mobile_and_wide_viewports() {
    let routes: [&str; 4] = [ROUTE_MARKDOWN, ROUTE_MERMAID, ROUTE_CHARTS, ROUTE_MEDIA];
    for route in routes.into_iter() {
        reset_reactive_runtime();
        let (mut app, state): (App, ShowcaseState) =
            create_showcase_app(true, RenderMode::Software).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let _: bool = state.get_route().set_if_changed(route.to_string());
        for (vp_w, vp_h) in [(390_u32, 844_u32), (1920_u32, 1080_u32)].into_iter() {
            app.queue_window_command(WindowCommand::SetSize(wid, vp_w, vp_h));
            app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
            for _ in 0_u32..24 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let stats: FrameStats = app.step_frame().unwrap();
            assert_ne!(stats.get_frame_hash(), 0);
            let overflows: Vec<(f32, f32, String)> = collect_horizontal_overflows(&app, vp_w);
            assert!(
                overflows.is_empty(),
                "route {route} overflowed at {vp_w}x{vp_h}: {overflows:?}"
            );
        }
    }
}

#[test]
fn mermaid_studio_switches_all_eleven_supported_families_and_categories() {
    assert_eq!(MERMAID_FAMILY_SOURCES.len(), 11);
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[0]),
        MermaidDiagram::Flowchart(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[1]),
        MermaidDiagram::Sequence(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[2]),
        MermaidDiagram::State(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[3]),
        MermaidDiagram::Class(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[4]),
        MermaidDiagram::Er(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[5]),
        MermaidDiagram::Gantt(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[6]),
        MermaidDiagram::Pie(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[7]),
        MermaidDiagram::Timeline(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[8]),
        MermaidDiagram::Mindmap(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[9]),
        MermaidDiagram::XyChart(_)
    ));
    assert!(matches!(
        parse_mermaid_diagram(MERMAID_FAMILY_SOURCES[10]),
        MermaidDiagram::GitGraph(_)
    ));
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: bool = state.get_route().set_if_changed(ROUTE_MERMAID.to_string());
    for _ in 0_u32..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    for (idx, label) in MERMAID_FAMILY_LABELS.iter().enumerate() {
        let stats: FrameStats = click_label(&mut app, label);
        assert_ne!(stats.get_frame_hash(), 0);
        let canvases: usize = count_visible_large_canvases(&app, 120.0);
        assert!(
            canvases >= 1,
            "expected vector canvas for family {label}, found {canvases}"
        );
        let expected_tag: String = format!("{label} ({}/11)", idx + 1);
        assert!(
            has_visible_text_containing(&app, expected_tag.as_str()),
            "expected summary tag `{expected_tag}` after selecting `{label}`"
        );
    }
    let _: FrameStats = click_label(&mut app, MERMAID_CAT_MODEL);
    assert!(has_visible_text_containing(&app, "Category: Modeling"));
    let _: FrameStats = click_label(&mut app, MERMAID_CAT_ALL);
    assert!(find_text_center(&app, MERMAID_FAM_FLOWCHART).get_x() >= 0.0);
}

#[test]
fn markdown_studio_size_mode_selector_and_in_place_selectable_toggle_work() {
    reset_reactive_runtime();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_MARKDOWN.to_string());
    app.queue_window_command(WindowCommand::SetSize(wid, 1440, 900));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1440, 900, 1.0));
    for _ in 0_u32..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!MD_FULL_DOCUMENT.contains("```mermaid"));
    assert_eq!(count_visible_large_canvases(&app, 120.0), 0);
    let selectable_before: usize = count_selectable_text_nodes(&app);
    assert!(selectable_before > 10);
    let _: FrameStats = scroll_and_click_label(&mut app, MD_SELECTABLE_LABEL);
    assert!(!state.get_markdown_selectable().get_untracked());
    let selectable_off: usize = count_selectable_text_nodes(&app);
    assert_eq!(selectable_off, 0);
    let _: FrameStats = scroll_and_click_label(&mut app, MD_SELECTABLE_LABEL);
    assert!(state.get_markdown_selectable().get_untracked());
    let selectable_restored: usize = count_selectable_text_nodes(&app);
    assert_eq!(selectable_restored, selectable_before);
    let modes: [(&str, &str); 4] = [
        (MD_SIZE_MODE_AUTO_H, MD_SIZE_DESC_AUTO_H),
        (MD_SIZE_MODE_AUTO_W, MD_SIZE_DESC_AUTO_W),
        (MD_SIZE_MODE_FIXED, MD_SIZE_DESC_FIXED),
        (MD_SIZE_MODE_AUTO, MD_SIZE_DESC_AUTO),
    ];
    for (mode_btn, expected_desc) in modes.into_iter() {
        let stats: FrameStats = scroll_and_click_label(&mut app, mode_btn);
        assert_ne!(stats.get_frame_hash(), 0);
        assert!(
            has_visible_text_containing(&app, expected_desc),
            "expected size mode description `{expected_desc}` after clicking `{mode_btn}`"
        );
        let overflows: Vec<(f32, f32, String)> = collect_horizontal_overflows(&app, 1440);
        assert!(
            overflows.is_empty(),
            "overflow on /markdown in mode {mode_btn}: {overflows:?}"
        );
    }
}

#[test]
fn showcase_code_blocks_have_no_excessive_trailing_blank_space() {
    let routes: [&str; 4] = [
        ROUTE_MARKDOWN,
        ROUTE_WINDOW,
        ROUTE_AUTOMATION,
        ROUTE_MERMAID,
    ];
    for route in routes.into_iter() {
        reset_reactive_runtime();
        let (mut app, state): (App, ShowcaseState) =
            create_showcase_app(true, RenderMode::Software).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let _: bool = state.get_route().set_if_changed(route.to_string());
        for (vp_w, vp_h) in [(1440_u32, 900_u32), (390_u32, 844_u32)].into_iter() {
            app.queue_window_command(WindowCommand::SetSize(wid, vp_w, vp_h));
            app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
            for _ in 0_u32..16 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let _: FrameStats = app.step_frame().unwrap();
            let check_tree = move |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !node.get_alive() || !tree.is_node_visible(nid) {
                        continue;
                    }
                    let Some(bg) = node.get_style().get_paint().background_color() else {
                        continue;
                    };
                    let is_eva_bg: bool =
                        (bg.get_red() == 0xEB && bg.get_green() == 0xEE && bg.get_blue() == 0xF5)
                            || (bg.get_red() == 0x28
                                && bg.get_green() == 0x2C
                                && bg.get_blue() == 0x34);
                    if !is_eva_bg {
                        continue;
                    }
                    let cb_rect: Rect = node.get_layout_box().get_bounds();
                    if cb_rect.get_height() < 30.0 {
                        continue;
                    }
                    let mut has_canvas: bool = false;
                    let mut max_text_bottom: f32 = cb_rect.get_y();
                    let mut stack: Vec<NodeId> = tree.children_vec(nid);
                    while let Some(cid) = stack.pop() {
                        if let Some(cnode) = tree.get_node(cid)
                            && cnode.get_alive()
                            && tree.is_node_visible(cid)
                        {
                            if matches!(cnode.get_kind(), NodeKind::Canvas(_))
                                && cnode.get_layout_box().get_bounds().get_height() >= 48.0
                            {
                                has_canvas = true;
                            }
                            if matches!(cnode.get_kind(), NodeKind::Text(_)) {
                                let r: Rect = cnode.get_layout_box().get_bounds();
                                if r.bottom() > max_text_bottom {
                                    max_text_bottom = r.bottom();
                                }
                            }
                            stack.extend(tree.children_iter(cid));
                        }
                    }
                    if !has_canvas {
                        let inner_trail: f32 = cb_rect.bottom() - max_text_bottom;
                        assert!(
                            inner_trail <= 28.0,
                            "excessive trailing blank inside code block on {route} at {vp_w}x{vp_h}: {inner_trail:.1}px"
                        );
                    }
                    if let Some(pid) = node.parent_id() {
                        let kids: Vec<NodeId> = tree.children_vec(pid);
                        if let Some(pos) = kids.iter().position(|cid: &NodeId| *cid == nid)
                            && let Some(&next_id) = kids.get(pos + 1)
                            && let Some(next_node) = tree.get_node(next_id)
                            && next_node.get_alive()
                            && tree.is_node_visible(next_id)
                        {
                            let next_is_empty_box: bool =
                                matches!(next_node.get_kind(), NodeKind::View)
                                    && tree.children_vec(next_id).iter().all(|cid: &NodeId| {
                                        tree.get_node(*cid)
                                            .map(|cn: &SceneNode| {
                                                !tree.is_node_visible(*cid)
                                                    || (matches!(cn.get_kind(), NodeKind::View)
                                                        && tree.children_vec(*cid).is_empty())
                                            })
                                            .unwrap_or(true)
                                    });
                            let next_h: f32 = next_node.get_layout_box().get_bounds().get_height();
                            assert!(
                                !(next_is_empty_box && next_h >= 80.0),
                                "empty placeholder box ({next_h:.1}px) left visible after code block on {route} at {vp_w}x{vp_h}"
                            );
                        }
                    }
                }
            };
            app.get_scene().with_read(check_tree, ());
        }
    }
}

#[test]
fn showcase_defaults_to_system_theme_and_updates_dynamically_without_restart() {
    reset_reactive_runtime();
    let dark_storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let (mut dark_app, dark_state): (App, ShowcaseState) =
        create_showcase_app_with_storage(dark_storage, true, RenderMode::Software).unwrap();
    let _: FrameStats = dark_app.step_frame().unwrap();
    assert_eq!(
        dark_state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::System
    );
    assert_eq!(
        dark_state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(
        dark_state.get_theme().current_tokens().get_mode(),
        ThemeMode::Dark
    );
    let dark_hash: u64 = dark_app.step_frame().unwrap().get_frame_hash();
    let wid: WindowId = dark_app.get_window_state().get_id();
    dark_app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Light));
    let light_stats: FrameStats = dark_app.step_frame().unwrap();
    assert_eq!(
        dark_state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    assert_eq!(
        dark_state.get_theme().current_tokens().get_mode(),
        ThemeMode::Light
    );
    assert_ne!(
        light_stats.get_frame_hash(),
        dark_hash,
        "live system theme switch must repaint UI without restart"
    );
    dark_app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    let back_dark_stats: FrameStats = dark_app.step_frame().unwrap();
    assert_eq!(
        dark_state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_ne!(
        back_dark_stats.get_frame_hash(),
        light_stats.get_frame_hash()
    );
    dark_state.toggle_theme_mode();
    let _: FrameStats = dark_app.step_frame().unwrap();
    assert_eq!(
        dark_state.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Light
    );
    assert_eq!(
        dark_state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    dark_app.dispatch_window_event(WindowEvent::ThemeChanged(wid, ThemeMode::Dark));
    let _: FrameStats = dark_app.step_frame().unwrap();
    assert_eq!(
        dark_state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light,
        "manual Light preference must not be overridden by OS theme changes"
    );
    dark_state.set_theme_mode_preference(ThemeModePreference::System, true);
    let _: FrameStats = dark_app.step_frame().unwrap();
    assert_eq!(
        dark_state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    reset_reactive_runtime();
    let light_storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let (mut light_app, light_state): (App, ShowcaseState) =
        create_showcase_app_with_storage(light_storage, false, RenderMode::Software).unwrap();
    let _: FrameStats = light_app.step_frame().unwrap();
    assert_eq!(
        light_state
            .get_theme()
            .get_mode_preference()
            .get_untracked(),
        ThemeModePreference::System
    );
    assert_eq!(
        light_state.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
}
