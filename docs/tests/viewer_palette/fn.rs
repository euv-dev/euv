use super::*;

fn palette_site() -> DocSite {
    let home: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\nhome: true\ntitle: Home\n---\nWelcome to the command palette fixture.\n",
    );
    let start: DocPage = DocPage::parse_markdown(
        "/guide/start",
        "Guide",
        "---\ntitle: Start Unique\norder: 1\n---\n## Overview\n\nStarting article.\n",
    );
    let next: DocPage = DocPage::parse_markdown(
        "/guide/next",
        "Guide",
        "---\ntitle: Next Unique\norder: 2\n---\n## Overview\n\nNext article.\n",
    );
    DocSite::new(
        "Palette Docs".to_string(),
        "Docs".to_string(),
        vec![home, start, next],
    )
}

fn no_toc_site() -> DocSite {
    let home: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\nhome: true\ntitle: Home\n---\nWelcome to the no-TOC fixture.\n",
    );
    let plain: DocPage = DocPage::parse_markdown(
        "/guide/plain",
        "Guide",
        "---\ntitle: Plain Unique\norder: 1\n---\nPlain article body without headings.\n",
    );
    let other: DocPage = DocPage::parse_markdown(
        "/guide/other",
        "Guide",
        "---\ntitle: Other Unique\norder: 2\n---\n## Overview\n\nOther article.\n",
    );
    DocSite::new(
        "Centering Docs".to_string(),
        "Docs".to_string(),
        vec![home, plain, other],
    )
}

fn mount_palette_app(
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
        .unwrap_or_else(|_: PlatformError| panic!("palette docs app must initialize"));
    let mount_state: DocsViewerState = state.clone();
    let root: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("palette docs initial frame must render"));
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("palette docs settled frame must render"));
    (app, state, root)
}

fn resize_palette_app(app: &mut App, width: u32, height: u32) {
    app.set_exact_physical_viewport(width, height, 1.0);
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("palette docs resize frame must render"));
}

fn step_palette_app(app: &mut App) {
    let _: FrameStats = app
        .step_frame()
        .unwrap_or_else(|_: PlatformError| panic!("palette docs frame must render"));
}

fn invoke_palette_key(app: &App, root: NodeId, key: KeyCode) {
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

fn visible_text_rect(app: &App, text: &str) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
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
                    return Some(rect);
                }
            }
            None
        },
        None,
    )
}

fn visible_text_weight(app: &App, text: &str) -> Option<FontWeight> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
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
                if matches && tree.node_screen_bounds(node_id).is_some() {
                    return Some(node.style_ref().get_text().get_weight());
                }
            }
            None
        },
        None,
    )
}

fn click_palette_point(app: &mut App, point: Point) {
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
    step_palette_app(app);
}

fn command_labels(state: &DocsViewerState) -> Vec<String> {
    let mut labels: Vec<String> = state
        .get_site()
        .get_pages()
        .iter()
        .filter(|page: &&DocPage| page.has_readable_content())
        .map(|page: &DocPage| format!("{} — {}", page.get_title(), page.get_section()))
        .collect();
    labels.push(CMD_ACTION_TOGGLE_MODE.to_string());
    labels.push(CMD_ACTION_NEXT_SCHEME.to_string());
    labels
}

fn article_and_outlet_bounds(app: &App, state: &DocsViewerState, title: &str) -> (Rect, Rect) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let outlet_id: NodeId = state.get_outlet_root().get();
            let outlet: Rect = tree.node_screen_bounds(outlet_id).unwrap_or_default();
            for (index, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let node_id: NodeId = NodeId::new(index as u32, node.get_generation());
                if !tree.is_node_visible(node_id)
                    || !matches!(node.get_kind(), NodeKind::Text(value) if value == title)
                {
                    continue;
                }
                let mut inside_outlet: bool = false;
                let mut anc: Option<NodeId> = node.parent_id();
                while let Some(pid) = anc {
                    if pid == outlet_id {
                        inside_outlet = true;
                        break;
                    }
                    anc = tree.get_node(pid).and_then(SceneNode::parent_id);
                }
                if !inside_outlet {
                    continue;
                }
                let mut cursor: Option<NodeId> = node.parent_id();
                while let Some(article_id) = cursor {
                    let article: &SceneNode = match tree.get_node(article_id) {
                        Some(node) => node,
                        None => break,
                    };
                    if let Some(parent_id) = article.parent_id()
                        && tree.get_node(parent_id).is_some_and(|parent: &SceneNode| {
                            matches!(parent.get_kind(), NodeKind::ScrollView)
                        })
                    {
                        return (
                            tree.node_screen_bounds(article_id).unwrap_or_default(),
                            outlet,
                        );
                    }
                    cursor = article.parent_id();
                }
            }
            (Rect::default(), outlet)
        },
        (Rect::default(), Rect::default()),
    )
}

#[test]
fn docs_command_palette_arrows_move_highlight_without_navigation_and_wrap() {
    let site: DocSite = palette_site();
    let (mut app, state, root): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/start", 1280, 800);
    let labels: Vec<String> = command_labels(&state);
    let initial_route: String = state.get_active_route().get_untracked();
    let initial_router: String = state.get_router().get_current_path().get_untracked();
    let initial_history: usize = state.get_router().get_history_len().get_untracked();
    let initial_mode: ThemeMode = state.get_theme().get_mode().get_untracked();
    let initial_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    assert_eq!(
        visible_text_weight(&app, labels[0].as_str()),
        Some(FontWeight::SemiBold)
    );
    assert_eq!(
        visible_text_weight(&app, labels[1].as_str()),
        Some(FontWeight::Normal)
    );
    assert_eq!(state.get_active_route().get_untracked(), initial_route);
    assert_eq!(
        state.get_router().get_current_path().get_untracked(),
        initial_router
    );
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    assert_eq!(
        visible_text_weight(&app, labels[1].as_str()),
        Some(FontWeight::SemiBold)
    );
    assert_eq!(state.get_active_route().get_untracked(), initial_route);
    assert_eq!(
        state.get_router().get_current_path().get_untracked(),
        initial_router
    );
    invoke_palette_key(&app, root, KeyCode::ArrowUp);
    step_palette_app(&mut app);
    assert_eq!(
        visible_text_weight(&app, labels[0].as_str()),
        Some(FontWeight::SemiBold)
    );
    invoke_palette_key(&app, root, KeyCode::ArrowUp);
    step_palette_app(&mut app);
    assert_eq!(
        visible_text_weight(&app, labels[4].as_str()),
        Some(FontWeight::SemiBold)
    );
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        initial_scheme
    );
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    assert_eq!(
        visible_text_weight(&app, labels[0].as_str()),
        Some(FontWeight::SemiBold)
    );
    assert!(state.get_cmd_open().get_untracked());
    assert_eq!(state.get_active_route().get_untracked(), initial_route);
    assert_eq!(
        state.get_router().get_current_path().get_untracked(),
        initial_router
    );
    assert_eq!(
        state.get_router().get_history_len().get_untracked(),
        initial_history
    );
    assert_eq!(state.get_theme().get_mode().get_untracked(), initial_mode);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        initial_scheme
    );
}

#[test]
fn docs_command_palette_enter_activates_highlighted_or_first_route_once_and_closes() {
    let site: DocSite = palette_site();
    let (mut app, state, root): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/start", 1280, 800);
    let labels: Vec<String> = command_labels(&state);
    let initial_history: usize = state.get_router().get_history_len().get_untracked();
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    assert_eq!(state.get_active_route().get_untracked(), "/guide/start");
    invoke_palette_key(&app, root, KeyCode::Enter);
    for _ in 0..3_usize {
        step_palette_app(&mut app);
    }
    assert_eq!(state.get_active_route().get_untracked(), "/guide/next");
    assert_eq!(
        state.get_router().get_current_path().get_untracked(),
        "/guide/next"
    );
    assert_eq!(
        state.get_router().get_history_len().get_untracked(),
        initial_history + 1
    );
    assert!(!state.get_cmd_open().get_untracked());
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::Enter);
    for _ in 0..3_usize {
        step_palette_app(&mut app);
    }
    assert_eq!(state.get_active_route().get_untracked(), "/");
    assert_eq!(state.get_router().get_current_path().get_untracked(), "/");
    assert_eq!(
        state.get_router().get_history_len().get_untracked(),
        initial_history + 2
    );
    assert!(!state.get_cmd_open().get_untracked());
    assert_eq!(labels.len(), 5);
}

#[test]
fn docs_command_palette_theme_actions_require_enter_and_apply_once() {
    let site: DocSite = palette_site();
    let (mut app, state, root): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/start", 1280, 800);
    let labels: Vec<String> = command_labels(&state);
    let initial_route: String = state.get_active_route().get_untracked();
    let initial_mode: ThemeMode = state.get_theme().get_mode().get_untracked();
    let initial_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let scheme_position: usize = schemes
        .iter()
        .position(|scheme: &DesignScheme| *scheme == initial_scheme)
        .unwrap_or(0);
    let expected_scheme: DesignScheme = schemes[(scheme_position + 1) % schemes.len()];
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowUp);
    step_palette_app(&mut app);
    assert_eq!(
        visible_text_weight(&app, labels[4].as_str()),
        Some(FontWeight::SemiBold)
    );
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        initial_scheme
    );
    assert!(state.get_cmd_open().get_untracked());
    invoke_palette_key(&app, root, KeyCode::Enter);
    for _ in 0..3_usize {
        step_palette_app(&mut app);
    }
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        expected_scheme
    );
    assert_eq!(state.get_active_route().get_untracked(), initial_route);
    assert!(!state.get_cmd_open().get_untracked());
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowUp);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowUp);
    step_palette_app(&mut app);
    assert_eq!(
        visible_text_weight(&app, labels[3].as_str()),
        Some(FontWeight::SemiBold)
    );
    assert_eq!(state.get_theme().get_mode().get_untracked(), initial_mode);
    assert!(state.get_cmd_open().get_untracked());
    invoke_palette_key(&app, root, KeyCode::Enter);
    for _ in 0..3_usize {
        step_palette_app(&mut app);
    }
    assert_ne!(state.get_theme().get_mode().get_untracked(), initial_mode);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        expected_scheme
    );
    assert_eq!(state.get_active_route().get_untracked(), initial_route);
    assert!(!state.get_cmd_open().get_untracked());
}

#[test]
fn docs_command_palette_click_activates_highlighted_or_other_item_once_and_closes() {
    let site: DocSite = palette_site();
    let (mut app, state, root): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/start", 1280, 800);
    let labels: Vec<String> = command_labels(&state);
    let initial_history: usize = state.get_router().get_history_len().get_untracked();
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::ArrowDown);
    step_palette_app(&mut app);
    assert_eq!(state.get_active_route().get_untracked(), "/guide/start");
    let highlighted: Rect = visible_text_rect(&app, labels[2].as_str())
        .unwrap_or_else(|| panic!("highlighted command result must be visible"));
    click_palette_point(
        &mut app,
        Point::new(
            highlighted.get_x() + highlighted.get_width() * 0.5,
            highlighted.get_y() + highlighted.get_height() * 0.5,
        ),
    );
    assert_eq!(state.get_active_route().get_untracked(), "/guide/next");
    assert_eq!(
        state.get_router().get_current_path().get_untracked(),
        "/guide/next"
    );
    assert_eq!(
        state.get_router().get_history_len().get_untracked(),
        initial_history + 1
    );
    assert!(!state.get_cmd_open().get_untracked());
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    let first: Rect = visible_text_rect(&app, labels[0].as_str())
        .unwrap_or_else(|| panic!("first command result must be visible"));
    click_palette_point(
        &mut app,
        Point::new(
            first.get_x() + first.get_width() * 0.5,
            first.get_y() + first.get_height() * 0.5,
        ),
    );
    assert_eq!(state.get_active_route().get_untracked(), "/");
    assert_eq!(state.get_router().get_current_path().get_untracked(), "/");
    assert_eq!(
        state.get_router().get_history_len().get_untracked(),
        initial_history + 2
    );
    assert!(!state.get_cmd_open().get_untracked());
}

#[test]
fn docs_command_palette_filtered_click_activates_the_visible_result_once() {
    let site: DocSite = palette_site();
    let (mut app, state, _): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/start", 1280, 800);
    let labels: Vec<String> = command_labels(&state);
    let initial_history: usize = state.get_router().get_history_len().get_untracked();
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: bool = state.get_cmd_query().set_if_changed("Next".to_string());
    step_palette_app(&mut app);
    assert!(visible_text_rect(&app, labels[2].as_str()).is_some());
    assert!(visible_text_rect(&app, labels[0].as_str()).is_none());
    let target: Rect = visible_text_rect(&app, labels[2].as_str())
        .unwrap_or_else(|| panic!("filtered command result must be visible"));
    click_palette_point(
        &mut app,
        Point::new(
            target.get_x() + target.get_width() * 0.5,
            target.get_y() + target.get_height() * 0.5,
        ),
    );
    assert_eq!(state.get_active_route().get_untracked(), "/guide/next");
    assert_eq!(
        state.get_router().get_current_path().get_untracked(),
        "/guide/next"
    );
    assert_eq!(
        state.get_router().get_history_len().get_untracked(),
        initial_history + 1
    );
    assert!(!state.get_cmd_open().get_untracked());
}

#[test]
fn docs_no_toc_article_centers_in_available_viewport_across_sidebar_breakpoints() {
    let site: DocSite = no_toc_site();
    let (mut app, state, _): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/plain", 390, 800);
    for width in [390_u32, 1280, 960, 959] {
        resize_palette_app(&mut app, width, 800);
        state.sync_post_layout_positions(app.get_scene());
        step_palette_app(&mut app);
        let (article, outlet): (Rect, Rect) =
            article_and_outlet_bounds(&app, &state, "Plain Unique");
        assert!(article.get_width() > 0.0 && outlet.get_width() > 0.0);
        let article_center: f32 = article.get_x() + article.get_width() * 0.5;
        let outlet_center: f32 = outlet.get_x() + outlet.get_width() * 0.5;
        assert!(
            (article_center - outlet_center).abs() <= 1.0,
            "no-TOC article must center at {width}px: article={article:?}, outlet={outlet:?}"
        );
        if width >= 960 {
            assert!(
                outlet.get_x() >= 256.0,
                "desktop sidebar must remain present at {width}px"
            );
            assert!(
                article.get_width() <= DOCS_ARTICLE_PROSE_MAX_WIDTH + 2.0,
                "desktop no-TOC prose must retain its readable cap at {width}px: {article:?}"
            );
        } else {
            assert!(
                outlet.get_x() <= 1.0,
                "compact layout must hide the sidebar at {width}px"
            );
            assert!(
                article.get_width() <= width as f32 + 1.0,
                "compact no-TOC article must fit the viewport at {width}px: {article:?}"
            );
        }
    }
}

#[test]
fn docs_command_keyboard_nav_supports_home_end_tab_and_arrows() {
    assert_eq!(
        docs_command_next_selection(&[], None, KeyCode::ArrowDown),
        None
    );
    let indices: [usize; 3] = [2, 5, 9];
    assert_eq!(
        docs_command_next_selection(&indices, None, KeyCode::ArrowDown),
        Some(2)
    );
    assert_eq!(
        docs_command_next_selection(&indices, Some(2), KeyCode::Tab),
        Some(5)
    );
    assert_eq!(
        docs_command_next_selection(&indices, Some(9), KeyCode::Tab),
        Some(2)
    );
    assert_eq!(
        docs_command_next_selection(&indices, None, KeyCode::ArrowUp),
        Some(9)
    );
    assert_eq!(
        docs_command_next_selection(&indices, Some(2), KeyCode::ArrowUp),
        Some(9)
    );
    assert_eq!(
        docs_command_next_selection(&indices, Some(5), KeyCode::ArrowUp),
        Some(2)
    );
    assert_eq!(
        docs_command_next_selection(&indices, Some(5), KeyCode::Home),
        Some(2)
    );
    assert_eq!(
        docs_command_next_selection(&indices, Some(2), KeyCode::End),
        Some(9)
    );
    assert_eq!(
        docs_command_next_selection(&indices, Some(2), KeyCode::Space),
        None
    );
    assert_eq!(docs_command_resolve_enter(&indices, Some(5)), Some(5));
    assert_eq!(docs_command_resolve_enter(&indices, Some(99)), Some(2));
    assert_eq!(docs_command_resolve_enter(&[], Some(5)), None);

    let site: DocSite = palette_site();
    let (items, routes, toggle_idx, scheme_idx): (Vec<String>, Vec<String>, usize, usize) =
        build_docs_command_entries(site.get_pages().as_slice());
    assert_eq!(items.len(), routes.len() + 2);
    assert_eq!(toggle_idx, routes.len());
    assert_eq!(scheme_idx, routes.len() + 1);

    let (mut app, state, root): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/start", 1280, 800);
    let initial_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::End);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::Enter);
    step_palette_app(&mut app);
    assert_ne!(
        state.get_theme().get_scheme().get_untracked(),
        initial_scheme
    );
    assert!(!state.get_cmd_open().get_untracked());

    let _: bool = state.get_cmd_open().set_if_changed(true);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::Tab);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::Home);
    step_palette_app(&mut app);
    invoke_palette_key(&app, root, KeyCode::Enter);
    step_palette_app(&mut app);
    assert_eq!(state.get_active_route().get_untracked(), "/");
    assert!(!state.get_cmd_open().get_untracked());
}

#[test]
fn docs_viewer_empty_site_standalone_page_locales_fallback_and_dropdown_escape() {
    let empty_site: DocSite = DocSite::new("Empty".to_string(), "Empty".to_string(), Vec::new());
    let (mut empty_app, empty_state, _): (App, DocsViewerState, NodeId) =
        mount_palette_app(empty_site, "/__missing__", 1280, 800);
    assert!(visible_text_rect(&empty_app, EMPTY_PAGE_TITLE).is_some());
    let _: bool = empty_state
        .get_active_route()
        .set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
    step_palette_app(&mut empty_app);
    assert!(visible_text_rect(&empty_app, empty_state.directory_page_title()).is_some());
    let home: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Empty Home\n---\n");
    let guide: DocPage = DocPage::parse_markdown(
        "/guide/nested",
        "Guide",
        "---\ntitle: Nested Guide\norder: 1\n---\n## Parent Section\n\n### Child Section\n\nSee [Home](/).\n",
    );
    let mut multi_site: DocSite = DocSite::new(
        "Multi Docs".to_string(),
        "Docs".to_string(),
        vec![home, guide.clone()],
    );
    let loc_en: DocLocaleConfig = DocLocaleConfig {
        prefix: "/".to_string(),
        dir: "en".to_string(),
        lang: "en-US".to_string(),
        label: "English".to_string(),
        ..DocLocaleConfig::default()
    };
    let loc_fr: DocLocaleConfig = DocLocaleConfig {
        prefix: "/fr/".to_string(),
        dir: "fr".to_string(),
        lang: "fr-FR".to_string(),
        label: String::new(),
        ..DocLocaleConfig::default()
    };
    let _: &mut DocSite = multi_site.set_locales(vec![loc_en, loc_fr]);
    let (mut app, state, _): (App, DocsViewerState, NodeId) =
        mount_palette_app(multi_site, "/", 1280, 800);
    assert!(visible_text_rect(&app, "Empty Home").is_some());
    let _: bool = state.get_locale_menu_open().set_if_changed(true);
    step_palette_app(&mut app);
    assert!(visible_text_rect(&app, "FR").is_some());
    state.get_theme().toggle_mode();
    step_palette_app(&mut app);
    let visible_menus: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<NodeId> = Vec::new();
            for (index, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(index as u32, node.get_generation());
                if tree.is_node_visible(nid)
                    && node
                        .a11y_props_ref()
                        .is_some_and(|p: &A11yProps| p.get_role() == A11yRole::Menu)
                {
                    out.push(nid);
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(!visible_menus.is_empty());
    for menu_id in visible_menus {
        invoke_palette_key(&app, menu_id, KeyCode::Escape);
    }
    step_palette_app(&mut app);
    assert!(!state.get_locale_menu_open().get_untracked());
    let _: bool = state.get_scheme_menu_open().set_if_changed(true);
    step_palette_app(&mut app);
    state.get_theme().select_scheme(DesignScheme::Cupertino);
    step_palette_app(&mut app);
    let scheme_menus: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<NodeId> = Vec::new();
            for (index, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(index as u32, node.get_generation());
                if tree.is_node_visible(nid)
                    && node
                        .a11y_props_ref()
                        .is_some_and(|p: &A11yProps| p.get_role() == A11yRole::Menu)
                {
                    out.push(nid);
                }
            }
            out
        },
        Vec::new(),
    );
    for menu_id in scheme_menus {
        invoke_palette_key(&app, menu_id, KeyCode::Escape);
    }
    step_palette_app(&mut app);
    assert!(!state.get_scheme_menu_open().get_untracked());
    let _: bool = state
        .get_active_route()
        .set_if_changed("/__fallback_slug__".to_string());
    step_palette_app(&mut app);
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(960, 800)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut standalone: App = App::new(cfg).unwrap();
    let _: NodeId = standalone.mount(move || mount_doc_page(&guide, tokens));
    step_palette_app(&mut standalone);
    assert!(visible_text_rect(&standalone, "Nested Guide").is_some());
}

fn dispatch_palette_key_mods(app: &mut App, code: KeyCode, mods: Modifiers) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, false)));
    step_palette_app(app);
}

fn focused_node_is_input(app: &App) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_focus().focused_node().filter(|id: &NodeId| {
                tree.get_node(*id)
                    .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Input(_)))
            })
        },
        None,
    )
}

#[test]
fn docs_command_palette_real_keydown_cmd_k_slash_refocus_trim_and_search_query_link() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let site: DocSite = palette_site();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let shared_query: Signal<String> = Signal::new(String::new());
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/guide/start".to_string()),
        shared_query,
        tokens,
    );
    let mut config: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = config
        .get_mut_window()
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("palette real keydown app");
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    step_palette_app(&mut app);
    state.sync_post_layout_positions(app.get_scene());
    step_palette_app(&mut app);
    let labels: Vec<String> = command_labels(&state);
    assert!(!state.get_cmd_open().get_untracked());
    let cmd_mods: Modifiers = Modifiers::new(false, false, false, true);
    dispatch_palette_key_mods(&mut app, KeyCode::Character('k'), cmd_mods);
    assert!(
        state.get_cmd_open().get_untracked(),
        "real Cmd+K while unfocused must open Quick Search"
    );
    let first_input: NodeId =
        focused_node_is_input(&app).expect("opening Quick Search must focus its input node");
    dispatch_palette_key_mods(&mut app, KeyCode::Escape, Modifiers::default());
    assert!(
        !state.get_cmd_open().get_untracked(),
        "real Escape on focused palette input must close Quick Search"
    );
    let ctrl_mods: Modifiers = Modifiers::new(false, true, false, false);
    dispatch_palette_key_mods(&mut app, KeyCode::Character('k'), ctrl_mods);
    assert!(
        state.get_cmd_open().get_untracked(),
        "real Ctrl+K must reopen Quick Search"
    );
    assert_eq!(
        focused_node_is_input(&app),
        Some(first_input),
        "reopening Quick Search must re-focus its input node every time"
    );
    dispatch_palette_key_mods(&mut app, KeyCode::ArrowDown, Modifiers::default());
    assert_eq!(
        visible_text_weight(&app, labels[0].as_str()),
        Some(FontWeight::SemiBold)
    );
    assert_eq!(focused_node_is_input(&app), Some(first_input));
    dispatch_palette_key_mods(&mut app, KeyCode::Tab, Modifiers::default());
    assert_eq!(
        visible_text_weight(&app, labels[1].as_str()),
        Some(FontWeight::SemiBold),
        "real Tab must advance palette selection instead of blurring input"
    );
    assert_eq!(focused_node_is_input(&app), Some(first_input));
    dispatch_palette_key_mods(&mut app, KeyCode::End, Modifiers::default());
    assert_eq!(
        visible_text_weight(&app, labels[4].as_str()),
        Some(FontWeight::SemiBold)
    );
    dispatch_palette_key_mods(&mut app, KeyCode::Home, Modifiers::default());
    assert_eq!(
        visible_text_weight(&app, labels[0].as_str()),
        Some(FontWeight::SemiBold)
    );
    let _: bool = shared_query.set_if_changed("  Next  ".to_string());
    step_palette_app(&mut app);
    assert_eq!(
        state.get_cmd_query().get_untracked(),
        "  Next  ",
        "search_query passed into DocsViewerState must drive cmd_query directly"
    );
    let next_rect: Rect = visible_text_rect(&app, labels[2].as_str())
        .expect("trimmed query must show Next Unique in EuvCommand");
    assert!(visible_text_rect(&app, labels[0].as_str()).is_none());
    click_palette_point(
        &mut app,
        Point::new(
            next_rect.get_x() + next_rect.get_width() * 0.5,
            next_rect.get_y() + next_rect.get_height() * 0.5,
        ),
    );
    assert_eq!(state.get_active_route().get_untracked(), "/guide/next");
    assert!(!state.get_cmd_open().get_untracked());
    dispatch_palette_key_mods(&mut app, KeyCode::Character('/'), Modifiers::default());
    assert!(
        state.get_cmd_open().get_untracked(),
        "real slash key while unfocused must open Quick Search"
    );
    let _: bool = shared_query.set_if_changed("zzzz_no_match_zzz".to_string());
    step_palette_app(&mut app);
    let empty_rect: Rect = visible_text_rect(&app, "No results found.")
        .expect("non-matching query must display empty-state label");
    click_palette_point(
        &mut app,
        Point::new(
            empty_rect.get_x() + empty_rect.get_width() * 0.5,
            empty_rect.get_y() + empty_rect.get_height() * 0.5,
        ),
    );
    assert_eq!(
        state.get_active_route().get_untracked(),
        "/guide/next",
        "clicking No results found must never navigate"
    );
    assert!(
        state.get_cmd_open().get_untracked(),
        "clicking No results found must never close the palette"
    );
    let _: bool = shared_query.set_if_changed(String::new());
    step_palette_app(&mut app);
    dispatch_palette_key_mods(&mut app, KeyCode::ArrowDown, Modifiers::default());
    dispatch_palette_key_mods(&mut app, KeyCode::Enter, Modifiers::default());
    for _ in 0..3_usize {
        step_palette_app(&mut app);
    }
    assert_eq!(state.get_active_route().get_untracked(), "/");
    assert!(!state.get_cmd_open().get_untracked());
}

#[test]
fn docs_unlocked_no_toc_article_centers_on_desktop() {
    let home: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Home\n---\nWelcome.\n");
    let locked_plain: DocPage = DocPage::parse_markdown(
        "/guide/locked-plain",
        "Guide",
        "---\ntitle: Locked Plain Unique\npassword: \" secret \"\norder: 1\n---\nUnlocked body without headings.\n",
    );
    let site: DocSite = DocSite::new(
        "Locked Center Docs".to_string(),
        "Docs".to_string(),
        vec![home, locked_plain],
    );
    let (mut app, state, _): (App, DocsViewerState, NodeId) =
        mount_palette_app(site, "/guide/locked-plain", 1280, 800);
    assert!(state.try_unlock_password(" secret ", "  secret  "));
    assert!(state.is_password_unlocked("secret"));
    assert!(state.is_password_unlocked(" secret "));
    step_palette_app(&mut app);
    state.sync_post_layout_positions(app.get_scene());
    step_palette_app(&mut app);
    let (article, outlet): (Rect, Rect) =
        article_and_outlet_bounds(&app, &state, "Locked Plain Unique");
    assert!(article.get_width() > 0.0 && outlet.get_width() > 0.0);
    let article_center: f32 = article.get_x() + article.get_width() * 0.5;
    let outlet_center: f32 = outlet.get_x() + outlet.get_width() * 0.5;
    assert!(
        (article_center - outlet_center).abs() <= 1.5,
        "unlocked no-TOC article must center on desktop: article={article:?}, outlet={outlet:?}"
    );
}
