use super::*;

fn responsive_site() -> DocSite {
    let home: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\nhome: true\ntitle: Home\n---\nWelcome to the responsive documentation hub.\n",
    );
    let previous: DocPage = DocPage::parse_markdown(
        "/guide/previous",
        "Guide",
        "---\ntitle: Previous Unique\norder: 1\n---\n## Overview\n\nPrevious article.\n",
    );
    let active: DocPage = DocPage::parse_markdown(
        "/guide/layout",
        "Guide",
        "---\ntitle: Responsive Article\norder: 2\n---\n## Overview\n\nResponsive article body with a long unbroken token ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.\n\n```rust\nlet very_long_identifier_that_must_scroll_inside_the_code_card = \"abcdefghijklmnopqrstuvwxyz\";\n```\n\n| Column | Value |\n| --- | --- |\n| Wide | ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 |\n\n## Details\n\nMore details.\n",
    );
    let next: DocPage = DocPage::parse_markdown(
        "/guide/next",
        "Guide",
        "---\ntitle: Next Unique\norder: 3\n---\n## Overview\n\nNext article.\n",
    );
    let sentinel: DocPage = DocPage::parse_markdown(
        "/guide/sentinel",
        "Guide",
        "---\ntitle: Sidebar Sentinel Unique\norder: 4\n---\n## Overview\n\nSidebar sentinel article.\n",
    );
    let cjk: DocPage = DocPage::parse_markdown(
        "/guide/cjk",
        "Guide",
        "---\ntitle: 文档\norder: 5\n---\n## Overview\n\nUnicode search article.\n",
    );
    let mut site: DocSite = DocSite::new(
        "Responsive Docs".to_string(),
        "Docs".to_string(),
        vec![home, previous, active, next, sentinel, cjk],
    );
    site.set_locales(vec![
        from_str::<DocLocaleConfig>("prefix: /\ndir: en\nlang: en-US\nlabel: English\n")
            .expect("english locale"),
        from_str::<DocLocaleConfig>("prefix: /zh/\ndir: zh\nlang: zh-CN\nlabel: 简体中文\n")
            .expect("chinese locale"),
    ]);
    site
}

fn mount_responsive_app(
    site: DocSite,
    route: &str,
    width: u32,
    height: u32,
) -> (App, DocsViewerState, NodeId) {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new(route.to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut config: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = config
        .get_mut_window()
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config)
        .unwrap_or_else(|_: PlatformError| panic!("responsive docs app must initialize"));
    let mount_state: DocsViewerState = state.clone();
    let root: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("responsive docs initial frame must render"));
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("responsive docs settled frame must render"));
    (app, state, root)
}

fn resize_app(app: &mut App, width: u32, height: u32) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(window_id, width, height));
    app.dispatch_window_event(WindowEvent::Resized(window_id, width, height, 1.0));
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("responsive docs resize frame must render"));
}

fn visible_a11y_rects(app: &App, label: &str, role: A11yRole) -> Vec<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut rects: Vec<Rect> = Vec::new();
            for (index, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let node_id: NodeId = NodeId::new(index as u32, node.get_generation());
                if !tree.is_node_visible(node_id) {
                    continue;
                }
                let matches: bool = node.a11y_props_ref().is_some_and(|a11y: &A11yProps| {
                    a11y.get_label() == label && a11y.get_role() == role
                });
                if matches && let Some(rect) = tree.node_screen_bounds(node_id) {
                    rects.push(rect);
                }
            }
            rects
        },
        Vec::new(),
    )
}

fn visible_text_rects(app: &App, text: &str) -> Vec<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut rects: Vec<Rect> = Vec::new();
            for (index, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let node_id: NodeId = NodeId::new(index as u32, node.get_generation());
                if !tree.is_node_visible(node_id) {
                    continue;
                }
                let matches: bool =
                    matches!(node.get_kind(), NodeKind::Text(value) if value == text);
                if matches && let Some(rect) = tree.node_screen_bounds(node_id) {
                    rects.push(rect);
                }
            }
            rects
        },
        Vec::new(),
    )
}

fn topbar_control_rects(app: &App) -> Vec<Rect> {
    let labels: [&str; 6] = [
        BTN_DIRECTORY_A11Y,
        BTN_SEARCH_A11Y,
        BTN_LOCALE_A11Y,
        BTN_SCHEME_A11Y,
        BTN_MODE_A11Y,
        "Menu",
    ];
    let mut rects: Vec<Rect> = Vec::new();
    for label in labels {
        rects.extend(visible_a11y_rects(app, label, A11yRole::Button));
    }
    rects.retain(|rect: &Rect| rect.get_width() > 2.0 && rect.get_height() > 2.0);
    rects
}

fn click_headless(app: &mut App, point: Point) {
    let window_id: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        window_id,
        PointerEvent::mouse(point.get_x(), point.get_y()),
    ));
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("responsive docs click frame must render"));
}

fn invoke_root_key(app: &App, root: NodeId, key: KeyCode) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            if let Some(handler) = tree.get_node(root).and_then(|node: &SceneNode| {
                node.get_handlers()
                    .handler_for(&EventKind::KeyDown(key, Modifiers::default()))
            }) && let Ok(mut callback) = handler.try_borrow_mut()
            {
                callback(&Event::new(
                    root,
                    EventKind::KeyDown(key, Modifiers::default()),
                ));
            }
        },
        (),
    );
}

fn dialog_rect(app: &App) -> Option<Rect> {
    visible_a11y_rects(app, CMD_MODAL_TITLE, A11yRole::Dialog)
        .into_iter()
        .next()
}

fn command_scroll_rect(app: &App) -> Option<Rect> {
    let dialog: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .find_map(|(index, node): (usize, &SceneNode)| {
                    if !node.get_alive() {
                        return None;
                    }
                    let node_id: NodeId = NodeId::new(index as u32, node.get_generation());
                    let matches: bool = node.a11y_props_ref().is_some_and(|a11y: &A11yProps| {
                        a11y.get_label() == CMD_MODAL_TITLE && a11y.get_role() == A11yRole::Dialog
                    });
                    matches.then_some(node_id)
                })
        },
        None,
    );
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = tree.children_vec(dialog.unwrap_or_default());
            while let Some(node_id) = stack.pop() {
                if tree
                    .get_node(node_id)
                    .is_some_and(|node: &SceneNode| matches!(node.get_kind(), NodeKind::ScrollView))
                {
                    return tree.node_screen_bounds(node_id);
                }
                stack.extend(tree.children_vec(node_id));
            }
            None
        },
        None,
    )
}

#[test]
fn docs_responsive_viewport_matrix_has_zero_overflow_overlap_and_clean_rails() {
    let site: DocSite = responsive_site();
    let (mut app, state, root) = mount_responsive_app(site, "/guide/layout", 1280, 800);
    let viewports: [(u32, u32); 12] = [
        (320, 568),
        (390, 844),
        (480, 800),
        (559, 800),
        (560, 800),
        (768, 1024),
        (959, 800),
        (960, 900),
        (1024, 768),
        (1180, 800),
        (1280, 800),
        (1920, 1080),
    ];
    for &(width, height) in viewports.iter() {
        resize_app(&mut app, width, height);
        state.sync_post_layout_positions(app.get_scene());
        let _: FrameStats = app.step_frame().unwrap_or_else(|_: PlatformError| {
            panic!("responsive docs matrix settle frame must render")
        });
        let root_rect: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root)
                    .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        assert!(
            root_rect.get_width() <= width as f32 + 1.0,
            "page overflow at {width}x{height}: {root_rect:?}"
        );
        let controls: Vec<Rect> = topbar_control_rects(&app);
        for rect in controls.iter() {
            assert!(
                rect.get_x() >= -1.0 && rect.get_x() + rect.get_width() <= width as f32 + 1.0,
                "topbar control escapes {width}x{height}: {rect:?}"
            );
            assert!(
                (rect.get_height() - SHELL_TOPBAR_CONTROL_HEIGHT).abs() <= 1.0,
                "topbar control height mismatch at {width}x{height}: {rect:?}"
            );
        }
        for (index, left) in controls.iter().enumerate() {
            for right in controls.iter().skip(index + 1) {
                let overlap_x: f32 = (left.get_x() + left.get_width())
                    .min(right.get_x() + right.get_width())
                    - left.get_x().max(right.get_x());
                let overlap_y: f32 = (left.get_y() + left.get_height())
                    .min(right.get_y() + right.get_height())
                    - left.get_y().max(right.get_y());
                assert!(
                    overlap_x <= 0.5 || overlap_y <= 0.5,
                    "topbar controls overlap at {width}x{height}: {left:?} vs {right:?}"
                );
            }
        }
        let search: Rect = visible_a11y_rects(&app, BTN_SEARCH_A11Y, A11yRole::Button)
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("search control missing at {width}x{height}"));
        if width < 560 {
            assert!(
                (search.get_width() - SHELL_TOPBAR_CONTROL_HEIGHT).abs() <= 1.0,
                "compact search must be icon-only at {width}x{height}: {search:?}"
            );
            assert!(visible_text_rects(&app, DOCS_SEARCH_SHORTCUT_HINT).is_empty());
        } else if width < 960 {
            assert!(
                search.get_width() > SHELL_TOPBAR_CONTROL_HEIGHT + 8.0,
                "mobile search must become a compact pill at {width}x{height}: {search:?}"
            );
            assert!(visible_text_rects(&app, DOCS_SEARCH_SHORTCUT_HINT).is_empty());
        } else {
            assert!(
                search.get_width() >= 100.0
                    && !visible_text_rects(&app, DOCS_SEARCH_SHORTCUT_HINT).is_empty(),
                "desktop search pill must retain its shortcut badge at {width}x{height}: {search:?}"
            );
        }
        let sidebar_visible: bool =
            !visible_a11y_rects(&app, "Sidebar Sentinel Unique", A11yRole::Link).is_empty();
        assert_eq!(
            sidebar_visible,
            width >= 960,
            "sidebar visibility mismatch at {width}x{height}"
        );
        let toc_label: String = state.get_site().resolved_toc_label().to_string();
        let toc_rects: Vec<Rect> =
            visible_a11y_rects(&app, toc_label.as_str(), A11yRole::Navigation);
        assert_eq!(
            toc_rects.len(),
            1,
            "exactly one TOC must be visible at {width}x{height}: {toc_rects:?}"
        );
        let right_toc_visible: bool = toc_rects
            .iter()
            .any(|rect: &Rect| (rect.get_width() - DOCS_RIGHT_TOC_WIDTH).abs() <= 2.0);
        assert_eq!(
            right_toc_visible,
            width >= 1180,
            "right TOC breakpoint mismatch at {width}x{height}: {toc_rects:?}"
        );
        if width >= 960 {
            let title_rect: Rect = visible_text_rects(&app, "Responsive Article")
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("article title missing at {width}x{height}"));
            let prose_width: f32 = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let title_id: NodeId = tree
                        .get_nodes()
                        .iter()
                        .enumerate()
                        .find_map(|(index, node): (usize, &SceneNode)| {
                            let node_id: NodeId = NodeId::new(index as u32, node.get_generation());
                            let matches: bool =
                                tree.node_screen_bounds(node_id).is_some_and(|rect: Rect| {
                                    (rect.get_x() - title_rect.get_x()).abs() <= 0.5
                                        && (rect.get_y() - title_rect.get_y()).abs() <= 0.5
                                });
                            matches.then_some(node_id)
                        })
                        .unwrap_or_default();
                    let mut cursor: Option<NodeId> =
                        tree.get_node(title_id).and_then(SceneNode::parent_id);
                    let mut best: f32 = f32::INFINITY;
                    while let Some(node_id) = cursor {
                        if let Some(node) = tree.get_node(node_id) {
                            let width: f32 = node.get_layout_box().get_bounds().get_width();
                            if width >= 200.0 {
                                best = best.min(width);
                            }
                            cursor = node.parent_id();
                        } else {
                            break;
                        }
                    }
                    best
                },
                f32::INFINITY,
            );
            assert!(
                prose_width <= DOCS_ARTICLE_PROSE_MAX_WIDTH + 2.0,
                "prose exceeds readable max at {width}x{height}: {prose_width}"
            );
        }
    }
    for &(width, height) in [(0_u32, 0_u32), (120_u32, 200_u32)].iter() {
        resize_app(&mut app, width, height);
        state.sync_post_layout_positions(app.get_scene());
        let _: FrameStats = app.step_frame().unwrap_or_else(|_: PlatformError| {
            panic!("extreme docs viewport must render without panic")
        });
        let root_rect: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root)
                    .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        assert!(
            root_rect.get_width() <= width as f32 + 1.0,
            "extreme page overflow at {width}x{height}: {root_rect:?}"
        );
        let controls: Vec<Rect> = topbar_control_rects(&app);
        if width > 0 {
            for rect in controls.iter() {
                assert!(
                    rect.get_x() >= -1.0 && rect.get_x() + rect.get_width() <= width as f32 + 1.0,
                    "extreme topbar control escapes {width}x{height}: {rect:?}"
                );
            }
        }
        for (index, left) in controls.iter().enumerate() {
            for right in controls.iter().skip(index + 1) {
                let overlap_x: f32 = (left.get_x() + left.get_width())
                    .min(right.get_x() + right.get_width())
                    - left.get_x().max(right.get_x());
                let overlap_y: f32 = (left.get_y() + left.get_height())
                    .min(right.get_y() + right.get_height())
                    - left.get_y().max(right.get_y());
                assert!(
                    overlap_x <= 0.5 || overlap_y <= 0.5,
                    "extreme topbar controls overlap at {width}x{height}: {left:?} vs {right:?}"
                );
            }
        }
    }
}

fn horizontal_overflow_scroll_count(app: &App, viewport_width: f32) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut count: usize = 0;
            for (index, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() || !matches!(node.get_kind(), NodeKind::ScrollView) {
                    continue;
                }
                let scroll_id: NodeId = NodeId::new(index as u32, node.get_generation());
                if !tree.is_node_visible(scroll_id) {
                    continue;
                }
                let Some(bounds) = tree.node_screen_bounds(scroll_id) else {
                    continue;
                };
                if bounds.get_width() <= 2.0
                    || bounds.get_height() <= 2.0
                    || bounds.get_x() < -1.0
                    || bounds.get_x() + bounds.get_width() > viewport_width + 1.0
                {
                    continue;
                }
                let mut stack: Vec<NodeId> = tree.children_vec(scroll_id);
                let mut overflowed: bool = false;
                while let Some(child_id) = stack.pop() {
                    if tree.get_node(child_id).is_some()
                        && let Some(rect) = tree.node_screen_bounds(child_id)
                        && rect.get_x() + rect.get_width()
                            > bounds.get_x() + bounds.get_width() + 2.0
                        && rect.get_y() < bounds.get_y() + bounds.get_height()
                        && rect.get_y() + rect.get_height() > bounds.get_y()
                    {
                        overflowed = true;
                        break;
                    }
                    stack.extend(tree.children_vec(child_id));
                }
                if overflowed {
                    count += 1;
                }
            }
            count
        },
        0,
    )
}

#[test]
fn docs_rich_content_horizontal_overflow_stays_inside_compact_cards() {
    let site: DocSite = responsive_site();
    let (mut app, state, _) = mount_responsive_app(site, "/guide/layout", 1280, 800);
    for width in [320_u32, 390] {
        resize_app(&mut app, width, 800);
        state.sync_post_layout_positions(app.get_scene());
        let _: FrameStats = app
            .step_frame()
            .unwrap_or_else(|_: PlatformError| panic!("rich content resize frame must render"));
        assert!(
            horizontal_overflow_scroll_count(&app, width as f32) >= 2,
            "code and table must scroll inside their cards at {width}px"
        );
    }
}

#[test]
fn docs_pager_stacks_below_six_hundred_and_splits_at_boundary() {
    let site: DocSite = responsive_site();
    let (mut app, state, _) = mount_responsive_app(site, "/guide/layout", 1280, 800);
    for width in [320_u32, 390, 480, 599, 600, 768, 1024] {
        resize_app(&mut app, width, 800);
        state.sync_post_layout_positions(app.get_scene());
        let _: FrameStats = app
            .step_frame()
            .unwrap_or_else(|_: PlatformError| panic!("pager resize frame must render"));
        let previous: Rect =
            visible_a11y_rects(&app, "Previous: Previous Unique", A11yRole::Button)
                .into_iter()
                .next()
                .unwrap_or_else(|| panic!("previous pager link missing at {width}"));
        let next: Rect = visible_a11y_rects(&app, "Next: Next Unique", A11yRole::Button)
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("next pager link missing at {width}"));
        if width < 600 {
            assert!(
                next.get_y() >= previous.get_y() + previous.get_height() - 1.0,
                "pager must stack at {width}px: {previous:?} vs {next:?}"
            );
        } else {
            assert!(
                (next.get_y() - previous.get_y()).abs() <= 2.0 && next.get_x() > previous.get_x(),
                "pager must split at {width}px: {previous:?} vs {next:?}"
            );
        }
    }
}

#[test]
fn docs_search_modal_adapts_to_keyboard_viewport_and_supports_keyboard_and_touch() {
    let site: DocSite = responsive_site();
    let (mut app, state, root) = mount_responsive_app(site, "/guide/layout", 320, 480);
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search modal open frame must render"));
    let modal: Rect = dialog_rect(&app).unwrap_or_else(|| panic!("search dialog missing"));
    assert!(
        modal.get_x() >= 0.0
            && modal.get_y() >= 0.0
            && modal.get_x() + modal.get_width() <= 321.0
            && modal.get_y() + modal.get_height() <= 481.0,
        "search dialog escapes keyboard viewport: {modal:?}"
    );
    let scroll: Rect =
        command_scroll_rect(&app).unwrap_or_else(|| panic!("command scroll missing"));
    assert!(
        scroll.get_height() > 0.0 && scroll.get_height() <= modal.get_height(),
        "command results must fit the dialog: {scroll:?} vs {modal:?}"
    );
    resize_app(&mut app, 390, 844);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search modal mobile resize frame must render"));
    let mobile_modal: Rect =
        dialog_rect(&app).unwrap_or_else(|| panic!("mobile search dialog missing"));
    assert!(
        mobile_modal.get_width() > modal.get_width(),
        "search modal must widen on larger mobile viewports: {modal:?} vs {mobile_modal:?}"
    );
    resize_app(&mut app, 1280, 800);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search modal desktop resize frame must render"));
    let desktop_modal: Rect =
        dialog_rect(&app).unwrap_or_else(|| panic!("desktop search dialog missing"));
    assert!(
        desktop_modal.get_width() <= 560.0 && desktop_modal.get_width() > mobile_modal.get_width(),
        "search modal must cap at its desktop maximum: {mobile_modal:?} vs {desktop_modal:?}"
    );
    resize_app(&mut app, 320, 480);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search modal compact resize frame must render"));
    invoke_root_key(&app, root, KeyCode::ArrowDown);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search arrow frame must render"));
    invoke_root_key(&app, root, KeyCode::Enter);
    for _ in 0..3_usize {
        let _: FrameStats = app
            .step_frame()
            .unwrap_or_else(|_: PlatformError| panic!("search enter frame must render"));
    }
    assert!(
        !state.get_cmd_open().get_untracked(),
        "Enter must close search"
    );
    assert_eq!(
        state.get_active_route().get_untracked(),
        "/",
        "Enter must activate the first command result"
    );
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search reopen frame must render"));
    invoke_root_key(&app, root, KeyCode::Escape);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search escape frame must render"));
    assert!(
        !state.get_cmd_open().get_untracked(),
        "Escape must close search"
    );
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search arrow-up reopen frame must render"));
    invoke_root_key(&app, root, KeyCode::ArrowUp);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search arrow-up frame must render"));
    invoke_root_key(&app, root, KeyCode::Enter);
    for _ in 0..3_usize {
        let _: FrameStats = app
            .step_frame()
            .unwrap_or_else(|_: PlatformError| panic!("search arrow-up enter frame must render"));
    }
    assert!(
        !state.get_cmd_open().get_untracked(),
        "ArrowUp plus Enter must activate the last command result"
    );
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("search touch reopen frame must render"));
    let target: Rect = visible_text_rects(&app, "Next Unique — Guide")
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("touch command result missing"));
    click_headless(
        &mut app,
        Point::new(
            target.get_x() + target.get_width() * 0.5,
            target.get_y() + target.get_height() * 0.5,
        ),
    );
    assert!(
        !state.get_cmd_open().get_untracked(),
        "touch tap must close search"
    );
    assert_eq!(
        state.get_active_route().get_untracked(),
        "/guide/next",
        "touch tap must activate the selected command result"
    );
    let _: bool = state.get_cmd_query().set_if_changed("文档".to_string());
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("unicode search frame must render"));
    assert!(
        !visible_text_rects(&app, "文档 — Guide").is_empty(),
        "unicode search must retain the CJK command result"
    );
    assert!(
        visible_text_rects(&app, "Next Unique — Guide").is_empty(),
        "unicode search must filter non-matching command results"
    );
}

#[test]
fn docs_mobile_drawer_dismisses_and_auto_closes_on_route_selection() {
    let site: DocSite = responsive_site();
    let (mut app, state, _) = mount_responsive_app(site, "/guide/layout", 320, 568);
    let _: bool = state.get_catalog_drawer_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("drawer open frame must render"));
    for _ in 0..12_usize {
        let _: FrameStats = app
            .step_game_frame(0.016)
            .unwrap_or_else(|_: PlatformError| panic!("drawer open settle frame must render"));
    }
    assert!(
        !visible_a11y_rects(&app, "Sidebar Sentinel Unique", A11yRole::Link).is_empty(),
        "drawer must reveal scoped sidebar links"
    );
    click_headless(&mut app, Point::new(310.0, 120.0));
    assert!(
        !state.get_catalog_drawer_open().get_untracked(),
        "backdrop tap must dismiss the drawer"
    );
    let _: bool = state.get_catalog_drawer_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("drawer reopen frame must render"));
    for _ in 0..12_usize {
        let _: FrameStats = app
            .step_game_frame(0.016)
            .unwrap_or_else(|_: PlatformError| panic!("drawer reopen settle frame must render"));
    }
    let sentinel: Rect = visible_a11y_rects(&app, "Sidebar Sentinel Unique", A11yRole::Link)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("drawer sentinel missing"));
    click_headless(
        &mut app,
        Point::new(
            sentinel.get_x() + sentinel.get_width() * 0.5,
            sentinel.get_y() + sentinel.get_height() * 0.5,
        ),
    );
    assert_eq!(
        state.get_active_route().get_untracked(),
        "/guide/sentinel",
        "drawer route selection must navigate"
    );
    assert!(
        !state.get_catalog_drawer_open().get_untracked(),
        "drawer must auto-close after route selection"
    );
    resize_app(&mut app, 1280, 800);
    let _: bool = state.get_catalog_drawer_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("desktop drawer guard frame must render"));
    assert!(
        !state.get_catalog_drawer_open().get_untracked(),
        "desktop viewport must force the drawer closed"
    );
}

fn descendant_scroll_count(app: &App, root: NodeId) -> usize {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = tree.children_vec(root);
            let mut count: usize = 0;
            while let Some(node_id) = stack.pop() {
                if tree
                    .get_node(node_id)
                    .is_some_and(|node: &SceneNode| matches!(node.get_kind(), NodeKind::ScrollView))
                {
                    count += 1;
                }
                stack.extend(tree.children_vec(node_id));
            }
            count
        },
        0,
    )
}

#[test]
fn docs_topbar_dropdowns_scroll_inside_short_viewports() {
    let mut site: DocSite = responsive_site();
    let mut locales: Vec<DocLocaleConfig> = site.get_locales().clone();
    for index in 0..6_usize {
        let prefix: String = format!("/l{index}/");
        let dir: String = format!("l{index}");
        let lang: String = format!("l{index}-US");
        let label: String = format!("Locale {index}");
        let yaml: String = format!("prefix: {prefix}\ndir: {dir}\nlang: {lang}\nlabel: {label}\n");
        locales.push(from_str::<DocLocaleConfig>(&yaml).expect("locale fixture"));
    }
    site.set_locales(locales);
    let (mut app, state, _) = mount_responsive_app(site, "/guide/layout", 320, 200);
    let _: bool = state.get_locale_menu_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("locale dropdown frame must render"));
    let locale_menu: Rect = visible_a11y_rects(&app, BTN_LOCALE_A11Y, A11yRole::Menu)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("locale menu missing"));
    assert!(
        locale_menu.get_x() >= 0.0
            && locale_menu.get_y() >= 0.0
            && locale_menu.get_x() + locale_menu.get_width() <= 321.0
            && locale_menu.get_y() + locale_menu.get_height() <= 201.0,
        "locale menu must fit the short viewport: {locale_menu:?}"
    );
    let locale_menu_id: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .find_map(|(index, node): (usize, &SceneNode)| {
                    let node_id: NodeId = NodeId::new(index as u32, node.get_generation());
                    let matches: bool = node.a11y_props_ref().is_some_and(|a11y: &A11yProps| {
                        a11y.get_role() == A11yRole::Menu && a11y.get_label() == BTN_LOCALE_A11Y
                    });
                    matches.then_some(node_id)
                })
        },
        None,
    );
    assert!(
        descendant_scroll_count(&app, locale_menu_id.unwrap_or_default()) >= 1,
        "locale menu must expose a scrollable result list"
    );
    let _: bool = state.get_locale_menu_open().set_if_changed(false);
    let _: bool = state.get_scheme_menu_open().set_if_changed(true);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("scheme dropdown frame must render"));
    let scheme_menu: Rect = visible_a11y_rects(&app, BTN_SCHEME_A11Y, A11yRole::Menu)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("scheme menu missing"));
    assert!(
        scheme_menu.get_x() >= 0.0
            && scheme_menu.get_y() >= 0.0
            && scheme_menu.get_x() + scheme_menu.get_width() <= 321.0
            && scheme_menu.get_y() + scheme_menu.get_height() <= 201.0,
        "scheme menu must fit the short viewport: {scheme_menu:?}"
    );
}

#[test]
fn docs_extreme_viewports_open_overlays_without_panics() {
    let site: DocSite = responsive_site();
    let (mut app, state, root) = mount_responsive_app(site, "/guide/layout", 1280, 800);
    for &(width, height) in [(0_u32, 0_u32), (120_u32, 200_u32)].iter() {
        resize_app(&mut app, width, height);
        let _: bool = state.get_cmd_open().set_if_changed(true);
        let _: FrameStats = app.step_frame().unwrap_or_else(|_: PlatformError| {
            panic!("search modal must survive {width}x{height}")
        });
        let _: bool = state.get_cmd_open().set_if_changed(false);
        let _: bool = state.get_catalog_drawer_open().set_if_changed(true);
        let _: FrameStats = app.step_frame().unwrap_or_else(|_: PlatformError| {
            panic!("catalog drawer must survive {width}x{height}")
        });
        let _: bool = state.get_catalog_drawer_open().set_if_changed(false);
        let _: bool = state.get_locale_menu_open().set_if_changed(true);
        let _: FrameStats = app.step_frame().unwrap_or_else(|_: PlatformError| {
            panic!("locale dropdown must survive {width}x{height}")
        });
        let _: bool = state.get_locale_menu_open().set_if_changed(false);
        let _: bool = state.get_scheme_menu_open().set_if_changed(true);
        let _: FrameStats = app.step_frame().unwrap_or_else(|_: PlatformError| {
            panic!("scheme dropdown must survive {width}x{height}")
        });
        let _: bool = state.get_scheme_menu_open().set_if_changed(false);
        let root_rect: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root)
                    .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        assert!(
            root_rect.get_width() <= width as f32 + 1.0,
            "overlay interaction caused page overflow at {width}x{height}: {root_rect:?}"
        );
    }
}

#[test]
fn docs_numeric_and_utf8_helpers_survive_extreme_inputs() {
    assert_eq!(SafeSync::clamp_f32(f32::NAN, 10.0, -10.0), -10.0);
    assert_eq!(SafeSync::clamp_f32(5.0, 10.0, -10.0), 5.0);
    assert_eq!(SafeSync::clamp_f64(f32::INFINITY as f64, 10.0, -10.0), 10.0);
    assert_eq!(SafeSync::utf8_prefix("文档🙂", 4), "文");
    assert_eq!(SafeSync::utf8_prefix("文档🙂", 7), "文档");
    assert_eq!(SafeSync::utf8_prefix("文档🙂", 0), "");
    assert_eq!(SafeSync::utf8_prefix("文档🙂", 32), "文档🙂");
}

#[test]
fn docs_static_html_responsive_media_rules_match_native_breakpoints() {
    let page: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\ntitle: Static Responsive\n---\n## Overview\n\nBody.\n",
    );
    let site: DocSite = DocSite::new(
        "Static Responsive".to_string(),
        "Docs".to_string(),
        vec![page.clone()],
    );
    let html: String = DocsBuildOptions::render_page_html(&site, &page, "2026-12-10T00:00:00Z");
    assert!(html.contains("grid-template-columns:256px minmax(0,1fr) 228px"));
    assert!(html.contains(".shell.no-toc{grid-template-columns:256px minmax(0,1fr)}"));
    assert!(html.contains(".shell.no-sidebar.has-toc{grid-template-columns:minmax(0,1fr) 228px}"));
    assert!(html.contains("max-width:820px;width:100%;margin:0 auto"));
    assert!(html.contains("@media(min-width:1180px)"));
    assert!(html.contains("@media(min-width:960px) and (max-width:1179px)"));
    assert!(html.contains("@media(max-width:959px)"));
    assert!(html.contains("transform:translateX(-100%)"));
    assert!(
        html.contains(
            ".sidebar.open{transform:translateX(0);visibility:visible;pointer-events:auto}"
        )
    );
    assert!(html.contains("@media(max-width:599px)"));
    assert!(html.contains("@media(max-width:559px)"));
    assert!(html.contains("padding-inline:8px"));
    assert!(html.contains("padding-inline:12px"));
    assert!(html.contains("padding-inline:16px"));
    assert!(html.contains("search-icon"));
    assert!(html.contains("search-kbd"));
    assert!(html.contains("btn-label"));
    assert!(!html.contains("max-width:840px"));
    assert!(!html.contains("232px"));
    assert!(!html.contains("@media(max-width:1100px)"));
    assert!(!html.contains("@media(max-width:780px)"));
    assert!(!html.contains("max-width:1160px"));
}

#[test]
fn docs_static_html_hover_rules_mutate_background_only() {
    let css: &str = HTML_STYLES_AND_HEAD_END;
    let hover_rules: Vec<&str> = css
        .split('}')
        .filter(|block: &&str| block.contains(":hover"))
        .collect();
    assert!(!hover_rules.is_empty(), "static hover rules must exist");
    for rule in hover_rules {
        assert!(
            !rule.contains("color:")
                && !rule.contains("font-weight:")
                && !rule.contains("text-decoration:"),
            "hover rule must not mutate foreground or typography: {rule}"
        );
        assert!(
            !rule.contains("opacity:") && !rule.contains("content:"),
            "hover rule must not mutate opacity or text content: {rule}"
        );
        assert!(
            rule.contains("background:"),
            "hover rule must provide background-only feedback: {rule}"
        );
    }
    assert!(!css.contains("\n.brand:hover{"));
    assert!(!css.contains("\n.btn:hover{"));
    assert!(
        css.contains("@media(max-width:959px){.brand:hover,.btn:hover{background:var(--muted)}}")
    );
    assert!(BUNDLE_WRAPPER_LIB_RS.contains("pub fn euv_docs_ime_preedit"));
    assert!(BUNDLE_WRAPPER_LIB_RS.contains("pub fn euv_docs_ime_rect"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("applyImeRect"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("preventScroll:true"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("window.__euvDocsIme="));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("setImePreedit("));
}

#[test]
fn docs_headingless_article_and_helper_fallbacks_cover_all_responsive_branches() {
    assert_eq!(docs_page_padding(f32::NAN), SPACE_LG);
    assert_eq!(docs_page_padding(360.0), SPACE_SM);
    assert_eq!(docs_page_padding(640.0), SPACE_MD);
    assert_eq!(docs_page_padding(1280.0), SPACE_LG);
    assert_eq!(docs_pager_columns(f32::NAN), 1);
    assert_eq!(docs_pager_columns(480.0), 1);
    assert_eq!(docs_pager_columns(720.0), 2);
    assert_eq!(docs_prose_max_width(f32::NAN), None);
    assert!(docs_prose_max_width(1200.0).is_some());
    assert!(!docs_show_right_toc(f32::NAN));
    assert!(!docs_show_right_toc(1024.0));
    assert!(docs_show_right_toc(1280.0));
    let nan_metrics: (f32, f32, f32, f32) =
        docs_search_modal_metrics(Size::new(f32::NAN, f32::NAN), SafeAreaInsets::default());
    assert_eq!(nan_metrics.0, 0.0);
    let mut empty_tree: SceneTree = SceneTree::default();
    let root_empty: NodeId = empty_tree.get_root();
    apply_docs_search_modal_metrics(
        &mut empty_tree,
        root_empty,
        Size::new(360.0, 480.0),
        SafeAreaInsets::default(),
    );
    apply_docs_search_modal_metrics(
        &mut empty_tree,
        NodeId::new(999, 999),
        Size::new(360.0, 480.0),
        SafeAreaInsets::default(),
    );
    if let Some(root_node) = empty_tree.get_node_mut(root_empty) {
        let mut dialog_a11y: A11yProps = A11yProps::default();
        let _: &mut A11yProps = dialog_a11y
            .set_role(A11yRole::Dialog)
            .set_label(CMD_MODAL_TITLE.to_string());
        root_node.set_a11y(Some(dialog_a11y));
    }
    apply_docs_search_modal_metrics(
        &mut empty_tree,
        root_empty,
        Size::new(640.0, 800.0),
        SafeAreaInsets::default(),
    );
    let cmd_items: Vec<String> = vec![
        String::from("Guide: Layout"),
        String::from("中文文档: 按钮组件"),
    ];
    assert_eq!(docs_command_result_indices(&cmd_items, "  "), vec![0, 1]);
    assert_eq!(docs_command_result_indices(&cmd_items, "按钮"), vec![1]);
    let mut site: DocSite = responsive_site();
    let plain_page: DocPage = DocPage::parse_markdown(
        "/guide/plain",
        "Guide",
        "---\ntitle: Plain Article\nsummary: Short summary\nupdated: 2026-12-10\norder: 6\n---\nBody paragraph without markdown subheadings.\n",
    );
    let mut pages: Vec<DocPage> = site.get_pages().clone();
    pages.push(plain_page);
    site.set_pages(pages);
    let (mut app, state, _): (App, DocsViewerState, NodeId) =
        mount_responsive_app(site, "/guide/plain", 390, 844);
    resize_app(&mut app, 1024, 768);
    resize_app(&mut app, 1280, 800);
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    resize_app(&mut app, 360, 480);
    let _: bool = state.get_cmd_query().set_if_changed(String::from("文档"));
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    state.toggle_theme_mode();
    let _: FrameStats = app.step_frame().unwrap();
    state.next_scheme();
    let _: FrameStats = app.step_frame().unwrap();
    resize_app(&mut app, 0, 0);
    resize_app(&mut app, 390, 844);
    let _: bool = state
        .get_active_route()
        .set_if_changed(String::from("/guide/layout"));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state
        .get_pending_scroll_restore()
        .set_if_changed(Some((24.0, Some(String::from("overview")))));
    let _: FrameStats = app.step_frame().unwrap();
    let sec_page: DocPage = DocPage::parse_markdown(
        "/guide/security",
        "Guide",
        "---\ntitle: Security\n---\n<div onclick=\"evil()\">blocked</div>\n<div online>allowed</div>\n\n```mermaid\nsequenceDiagram\n    participant A\n    participant B\n    Note over A,B: Sequence note\n    Note left of A: Left note\n    Note right of B: Right note\n    A->>B: Ping\n```\n",
    );
    let mut gen_site: DocSite = responsive_site();
    let mut gen_pages: Vec<DocPage> = gen_site.get_pages().clone();
    gen_pages.push(sec_page.clone());
    gen_site.set_pages(gen_pages);
    let html_sec: String =
        DocsBuildOptions::render_page_html(&gen_site, &sec_page, "2026-12-10T00:00:00Z");
    assert!(!html_sec.contains("onclick=\"evil()\""));
    assert!(html_sec.contains("Sequence note"));
}

#[test]
fn round2_native_inline_toc_disclosure_toggles_at_compact_widths() {
    for width in [390_u32, 768_u32] {
        let (mut app, state, _): (App, DocsViewerState, NodeId) =
            mount_responsive_app(responsive_site(), "/guide/layout", width, 800);
        let toc_label: String = state.get_site().resolved_toc_label().to_string();
        let nav_rects: Vec<Rect> =
            visible_a11y_rects(&app, toc_label.as_str(), A11yRole::Navigation);
        assert_eq!(
            nav_rects.len(),
            1,
            "inline TOC must be visible at {width}px"
        );
        assert!(
            (nav_rects[0].get_width() - DOCS_RIGHT_TOC_WIDTH).abs() > 2.0,
            "compact TOC must not use the fixed right rail at {width}px: {:?}",
            nav_rects[0]
        );
        assert!(visible_a11y_rects(&app, "Overview", A11yRole::Link).is_empty());
        assert!(visible_a11y_rects(&app, "Details", A11yRole::Link).is_empty());
        let toggle: Rect = visible_a11y_rects(&app, toc_label.as_str(), A11yRole::Button)
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("inline TOC toggle missing at {width}px"));
        click_headless(
            &mut app,
            Point::new(
                toggle.get_x() + toggle.get_width() * 0.5,
                toggle.get_y() + toggle.get_height() * 0.5,
            ),
        );
        assert!(!visible_a11y_rects(&app, "Overview", A11yRole::Link).is_empty());
        assert!(!visible_a11y_rects(&app, "Details", A11yRole::Link).is_empty());
        let expanded_toggle: Rect = visible_a11y_rects(&app, toc_label.as_str(), A11yRole::Button)
            .into_iter()
            .next()
            .unwrap_or_else(|| panic!("expanded inline TOC toggle missing at {width}px"));
        click_headless(
            &mut app,
            Point::new(
                expanded_toggle.get_x() + expanded_toggle.get_width() * 0.5,
                expanded_toggle.get_y() + expanded_toggle.get_height() * 0.5,
            ),
        );
        assert!(visible_a11y_rects(&app, "Overview", A11yRole::Link).is_empty());
        assert!(visible_a11y_rects(&app, "Details", A11yRole::Link).is_empty());
    }
}

#[test]
fn round5_right_toc_stays_within_viewport_before_sticky_and_scrolls_internally_on_overflow() {
    let mut long_md: String =
        String::from("---\ntitle: Long Guide\norder: 10\n---\nIntro paragraph.\n\n");
    for idx in 1..=36 {
        long_md.push_str(&format!(
            "## Section {idx}\n\nBody paragraph {idx} with detailed explanation.\n\n"
        ));
    }
    let page: DocPage = DocPage::parse_markdown("/guide/long", "Guide", &long_md);
    let mut site: DocSite = responsive_site();
    site.get_mut_pages().push(page);
    let (mut app, _state, _): (App, DocsViewerState, NodeId) =
        mount_responsive_app(site, "/guide/long", 1440, 620);
    let toc_scroll_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                tree.get_nodes().iter().enumerate().find_map(
                    |(index, node): (usize, &SceneNode)| {
                        if !node.get_alive() {
                            return None;
                        }
                        let b: Rect = node.get_layout_box().get_bounds();
                        if node.style_ref().get_layout().get_overflow() == Overflow::Scroll
                            && (b.get_width() - DOCS_RIGHT_TOC_WIDTH).abs() <= 24.0
                            && b.get_height() > 10.0
                        {
                            tree.node_screen_bounds(NodeId::new(
                                index as u32,
                                node.get_generation(),
                            ))
                        } else {
                            None
                        }
                    },
                )
            },
            None,
        )
        .expect("right TOC scroll container must be mounted at 1440px");
    assert!(
        toc_scroll_rect.get_y() + toc_scroll_rect.get_height() <= 622.0,
        "right TOC scroll viewport must stay within viewport height before sticky engages: {toc_scroll_rect:?}"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let toc_pt: Point = Point::new(
        toc_scroll_rect.get_x() + toc_scroll_rect.get_width() * 0.5,
        toc_scroll_rect.get_y() + toc_scroll_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(toc_pt.get_x(), toc_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 320.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let max_internal_scroll: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    node.style_ref().get_layout().get_overflow() == Overflow::Scroll
                        && (node.get_layout_box().get_bounds().get_width() - DOCS_RIGHT_TOC_WIDTH)
                            .abs()
                            <= 24.0
                })
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset().get_y())
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(
        max_internal_scroll > 0.0,
        "overflowing right TOC must scroll internally when wheeled over it"
    );
    let below_pin: f32 = compute_right_toc_avail_height(620.0, 84.0, Some(220.0), 0.0);
    let above_pin: f32 = compute_right_toc_avail_height(620.0, 84.0, Some(40.0), 0.0);
    let fallback_none: f32 = compute_right_toc_avail_height(620.0, 84.0, None, 0.0);
    let clamped_min: f32 = compute_right_toc_avail_height(240.0, 84.0, Some(200.0), 0.0);
    assert!(below_pin < above_pin);
    assert!((above_pin - fallback_none).abs() < 0.01);
    assert!((clamped_min - 160.0).abs() < 0.01);
}

fn srgb_channel_linear(c: u8) -> f64 {
    let v: f64 = f64::from(c) / 255.0;
    if v <= 0.03928 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(col: Color) -> f64 {
    0.2126 * srgb_channel_linear(col.get_red())
        + 0.7152 * srgb_channel_linear(col.get_green())
        + 0.0722 * srgb_channel_linear(col.get_blue())
}

fn contrast_ratio(fg: Color, bg: Color) -> f64 {
    let l1: f64 = relative_luminance(fg);
    let l2: f64 = relative_luminance(bg);
    let (hi, lo): (f64, f64) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

fn composite_over(fg: Color, bg: Color) -> Color {
    let a: f32 = f32::from(fg.get_alpha()) / 255.0;
    let inv: f32 = 1.0 - a;
    let r: u8 = (f32::from(fg.get_red()) * a + f32::from(bg.get_red()) * inv).round() as u8;
    let g: u8 = (f32::from(fg.get_green()) * a + f32::from(bg.get_green()) * inv).round() as u8;
    let b: u8 = (f32::from(fg.get_blue()) * a + f32::from(bg.get_blue()) * inv).round() as u8;
    Color::rgba(r, g, b, 255)
}

fn effective_bg_color(tree: &SceneTree, node_id: NodeId, fallback: Color) -> Color {
    let mut chain: Vec<Color> = Vec::new();
    let mut cur: Option<NodeId> = Some(node_id);
    while let Some(nid) = cur {
        let Some(node) = tree.get_node(nid) else {
            break;
        };
        if let Some(bg) = node.style_ref().get_paint().background_color()
            && bg.get_alpha() > 0
        {
            chain.push(bg);
            if bg.get_alpha() == 255 {
                break;
            }
        }
        cur = node.parent_id();
    }
    let mut resolved: Color = fallback;
    for col in chain.into_iter().rev() {
        resolved = composite_over(col, resolved);
    }
    resolved
}

fn audit_docs_scene_anomalies(
    app: &App,
    root: NodeId,
    vp_w: u32,
    vp_h: u32,
    fallback_bg: Color,
    route: &str,
) -> Vec<String> {
    let mut findings: Vec<String> = Vec::new();
    let controls: Vec<Rect> = topbar_control_rects(app);
    for rect in controls.iter() {
        if rect.get_x() < -1.0 || rect.get_x() + rect.get_width() > vp_w as f32 + 1.0 {
            findings.push(format!(
                "{route}@{vp_w}x{vp_h}: topbar control out of bounds {rect:?}"
            ));
        }
    }
    for (i, left) in controls.iter().enumerate() {
        for right in controls.iter().skip(i + 1) {
            let ox: f32 = (left.get_x() + left.get_width()).min(right.get_x() + right.get_width())
                - left.get_x().max(right.get_x());
            let oy: f32 = (left.get_y() + left.get_height())
                .min(right.get_y() + right.get_height())
                - left.get_y().max(right.get_y());
            if ox > 0.5 && oy > 0.5 {
                findings.push(format!(
                    "{route}@{vp_w}x{vp_h}: topbar overlap {left:?} vs {right:?}"
                ));
            }
        }
    }
    app.get_scene().with_read(
        |tree: &SceneTree| {
            if let Some(root_node) = tree.get_node(root) {
                let rb: Rect = root_node.get_layout_box().get_bounds();
                if !rb.get_width().is_finite()
                    || !rb.get_height().is_finite()
                    || rb.get_width() > vp_w as f32 + 1.5
                {
                    findings.push(format!("{route}@{vp_w}x{vp_h}: root overflow {rb:?}"));
                }
            }
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                let b: Rect = node.get_layout_box().get_bounds();
                if !b.get_x().is_finite()
                    || !b.get_y().is_finite()
                    || !b.get_width().is_finite()
                    || !b.get_height().is_finite()
                {
                    findings.push(format!("{route}@{vp_w}x{vp_h}: non-finite layout bounds {b:?}"));
                    continue;
                }
                if let Some(screen_r) = tree.node_screen_bounds(nid) {
                    let in_vp: bool = screen_r.get_y() + screen_r.get_height() > 0.0
                        && screen_r.get_y() < vp_h as f32
                        && screen_r.get_x() + screen_r.get_width() > 0.0
                        && screen_r.get_x() < vp_w as f32;
                    if in_vp
                        && let NodeKind::Text(txt) = node.get_kind()
                        && !txt.trim().is_empty()
                    {
                        if screen_r.get_width() < 0.5 || screen_r.get_height() < 0.5 {
                            findings.push(format!(
                                "{route}@{vp_w}x{vp_h}: collapsed visible text '{txt}' {screen_r:?}"
                            ));
                        }
                        let fg_raw: Color = node.style_ref().get_text().get_color();
                        let bg: Color = effective_bg_color(tree, nid, fallback_bg);
                        if CodeThemePalette::is_eva_editor_surface(bg) {
                            continue;
                        }
                        let fg: Color = composite_over(fg_raw, bg);
                        let ratio: f64 = contrast_ratio(fg, bg);
                        let min_ratio: f64 = 3.0;
                        if fg_raw.get_alpha() > 0 && ratio < min_ratio {
                            findings.push(format!(
                                "{route}@{vp_w}x{vp_h}: low contrast ({ratio:.2}) on '{txt}' fg={fg:?} bg={bg:?}"
                            ));
                        }
                    }
                }
            }
        },
        (),
    );
    findings
}

#[test]
fn docs_live_en_site_layout_anomaly_sweep_desktop_and_mobile() {
    let en_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/en");
    let mut site: DocSite = DocSite::load(&en_dir).expect("live docs/docs/en site must load");
    let mut gated_page: DocPage = DocPage::parse_markdown(
        "/guide/protected-audit",
        "Guide",
        "---\ntitle: Protected Audit\npassword: audit-pass\n---\nSecret content.\n",
    );
    gated_page.set_source_meta("guide/protected-audit.md".to_string(), false);
    site.get_mut_pages().push(gated_page);
    let routes: [&str; 5] = [
        "/",
        "/guide/getting-started",
        "/components/button",
        DOCS_DIRECTORY_ROUTE,
        "/guide/protected-audit",
    ];
    let (mut app, state, root): (App, DocsViewerState, NodeId) =
        mount_responsive_app(site, "/", 1280, 800);
    let fallback_bg: Color = state
        .get_theme()
        .get_tokens()
        .get()
        .get_palette()
        .get_background();
    for &(vp_w, vp_h) in [(1280_u32, 800_u32), (390_u32, 844_u32)].iter() {
        resize_app(&mut app, vp_w, vp_h);
        for &route in routes.iter() {
            let _: bool = state.get_active_route().set_if_changed(route.to_string());
            let _: FrameStats = app.step_frame().expect("sweep route frame 1");
            state.sync_post_layout_positions(app.get_scene());
            let _: FrameStats = app.step_frame().expect("sweep route frame 2");
            let findings: Vec<String> =
                audit_docs_scene_anomalies(&app, root, vp_w, vp_h, fallback_bg, route);
            assert!(
                findings.is_empty(),
                "layout/anomaly audit found {} issue(s) on {route}@{vp_w}x{vp_h}: {findings:#?}",
                findings.len()
            );
        }
    }
}
