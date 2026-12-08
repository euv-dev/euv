use super::*;

fn build_sample_tree() -> Vec<EuvFileTreeNode> {
    vec![
        EuvFileTreeNode::dir(
            "src",
            "src",
            vec![
                EuvFileTreeNode::file("src/lib.rs", "lib.rs")
                    .with_git_status(VscodeGitStatus::Modified),
                EuvFileTreeNode::file("src/main.rs", "main.rs"),
                EuvFileTreeNode::dir(
                    "src/ui",
                    "ui",
                    vec![
                        EuvFileTreeNode::file("src/ui/explorer.rs", "explorer.rs")
                            .with_git_status(VscodeGitStatus::Added),
                    ],
                ),
            ],
        ),
        EuvFileTreeNode::dir(
            "assets",
            "assets",
            vec![
                EuvFileTreeNode::file("assets/schema.sql", "schema.sql"),
                EuvFileTreeNode::file("assets/deploy.yml", "deploy.yml")
                    .with_git_status(VscodeGitStatus::Untracked),
            ],
        ),
        EuvFileTreeNode::file("Cargo.toml", "Cargo.toml")
            .with_git_status(VscodeGitStatus::Modified),
        EuvFileTreeNode::file("Dockerfile", "Dockerfile"),
        EuvFileTreeNode::file("tsconfig.json", "tsconfig.json"),
        EuvFileTreeNode::file("README.md", "README.md"),
    ]
}

fn fire_explorer_click(app: &App, target: NodeId) -> bool {
    let event: UiEvent = UiEvent::new(target, UiEventKind::Click(Point::default()));
    let handler_opt: Option<UiEventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(target)
                .and_then(|node: &SceneNode| node.get_handlers().handler_for(event.get_kind()))
        },
        None,
    );
    if let Some(handler) = handler_opt
        && let Ok(mut guard) = handler.try_borrow_mut()
    {
        (guard)(&event);
        return true;
    }
    false
}

fn find_clickable_node_by_text(
    tree: &SceneTree,
    root: NodeId,
    target_text: &str,
) -> Option<NodeId> {
    find_clickable_in_subtree(tree, root, None, target_text)
}

fn find_clickable_in_subtree(
    tree: &SceneTree,
    node_id: NodeId,
    nearest_clickable: Option<NodeId>,
    target_text: &str,
) -> Option<NodeId> {
    let node: &SceneNode = tree.get_node(node_id)?;
    let click_kind: UiEventKind = UiEventKind::Click(Point::default());
    let next_clickable: Option<NodeId> = if node.get_handlers().handler_for(&click_kind).is_some() {
        Some(node_id)
    } else {
        nearest_clickable
    };
    if let NodeKind::Text(ref content) = *node.get_kind()
        && content == target_text
    {
        return next_clickable;
    }
    for child in tree.children_vec(node_id) {
        if let Some(found) = find_clickable_in_subtree(tree, child, next_clickable, target_text) {
            return Some(found);
        }
    }
    None
}

#[test]
fn embedded_vscode_icons_bundle_decodes_all_1664_icons_and_resolves_without_local_vscode() {
    let bundle: &EmbeddedVscodeIconsBundle = embedded_vscode_icons_bundle();
    assert_eq!(
        bundle.get_svg_by_name().len(),
        VSCODE_ICONS_EXPECTED_SVG_COUNT
    );
    assert!(!bundle.get_manifest_json().is_empty());
    let theme: Arc<VscodeIconTheme> = embedded_vscode_icon_theme();
    assert!(!theme.get_icon_definitions().is_empty());
    let sample_files: [&str; 12] = [
        "Cargo.toml",
        "main.rs",
        "lib.rs",
        "Dockerfile",
        "tsconfig.json",
        "package.json",
        "README.md",
        "styles.css",
        "index.html",
        "schema.sql",
        "deploy.yml",
        ".gitignore",
    ];
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        for name in sample_files {
            let path: Option<&PathBuf> = theme.resolve_file_icon_path(name, mode);
            assert!(path.is_some(), "missing icon path for {name} in {mode:?}");
            let icon: Option<VscodeRasterIcon> =
                embedded_vscode_file_raster_icon(name, mode, false);
            let raster: VscodeRasterIcon = icon.expect("embedded icon should rasterize");
            assert_eq!(raster.get_width(), VSCODE_EXPLORER_ICON_RASTER_PX);
            assert_eq!(raster.get_height(), VSCODE_EXPLORER_ICON_RASTER_PX);
            assert_eq!(
                raster.get_pixels().len(),
                (VSCODE_EXPLORER_ICON_RASTER_PX * VSCODE_EXPLORER_ICON_RASTER_PX * 4) as usize
            );
            let has_opaque_px: bool = raster
                .get_pixels()
                .as_chunks::<4>()
                .0
                .iter()
                .any(|px: &[u8; 4]| px[3] > 0);
            assert!(has_opaque_px, "blank raster icon for {name}");
        }
        let closed_src: &PathBuf = theme
            .resolve_folder_icon_path("src", false, false, mode)
            .expect("src collapsed icon");
        let open_src: &PathBuf = theme
            .resolve_folder_icon_path("src", true, false, mode)
            .expect("src expanded icon");
        assert_ne!(closed_src, open_src);
        let open_raster: VscodeRasterIcon =
            embedded_vscode_folder_raster_icon("src", true, false, mode, false)
                .expect("src open raster");
        let closed_raster: VscodeRasterIcon =
            embedded_vscode_folder_raster_icon("src", false, false, mode, false)
                .expect("src closed raster");
        assert_ne!(open_raster.get_pixels(), closed_raster.get_pixels());
    }
    let normal_rs: VscodeRasterIcon =
        embedded_vscode_file_raster_icon("main.rs", ThemeMode::Dark, false)
            .expect("normal main.rs icon");
    let dimmed_rs: VscodeRasterIcon =
        embedded_vscode_file_raster_icon("main.rs", ThemeMode::Dark, true)
            .expect("dimmed main.rs icon");
    let max_alpha_normal: u8 = normal_rs
        .get_pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|px: &[u8; 4]| px[3])
        .max()
        .unwrap_or(0);
    let max_alpha_dimmed: u8 = dimmed_rs
        .get_pixels()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|px: &[u8; 4]| px[3])
        .max()
        .unwrap_or(0);
    assert!(max_alpha_dimmed < max_alpha_normal);
    let nonexistent_virtual: PathBuf = PathBuf::from("/nonexistent/virtual/file_type_rust.svg");
    let fallback_raster: Option<VscodeRasterIcon> =
        rasterize_vscode_svg_icon(&nonexistent_virtual, 32, false);
    assert!(fallback_raster.is_some());
    assert!(rasterize_vscode_svg_bytes(&[], 32, false).is_none());
    assert!(rasterize_vscode_svg_bytes(b"<svg></svg>", 0, false).is_none());
    let active: Arc<VscodeIconTheme> = active_vscode_icon_theme();
    assert!(
        active
            .resolve_file_icon_path("Cargo.toml", ThemeMode::Light)
            .is_some()
    );
    assert!(
        active
            .resolve_file_icon_path("Dockerfile", ThemeMode::Dark)
            .is_some()
    );
}

#[test]
fn vscode_explorer_palette_from_theme_tokens_passes_wcag_across_all_34_themes() {
    let schemes: [DesignScheme; 17] = DesignScheme::all();
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    for scheme in schemes {
        for mode in modes {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let exp: VscodeExplorerPalette = VscodeExplorerPalette::from_theme_tokens(tok);
            assert!(
                contrast_ratio(exp.get_row_fg(), exp.get_sidebar_bg()) >= CONTRAST_MIN_TEXT,
                "row_fg vs sidebar_bg failed on {scheme:?} {mode:?}"
            );
            assert!(
                contrast_ratio(exp.get_row_fg(), exp.get_hover_bg()) >= CONTRAST_MIN_TEXT,
                "row_fg vs hover_bg failed on {scheme:?} {mode:?}"
            );
            assert!(
                contrast_ratio(exp.get_active_fg(), exp.get_active_bg()) >= CONTRAST_MIN_TEXT,
                "active_fg vs active_bg failed on {scheme:?} {mode:?}"
            );
        }
    }
}

#[test]
fn file_tree_flattening_handles_expand_collapse_filtering_and_git_propagation() {
    let tree: Vec<EuvFileTreeNode> = build_sample_tree();
    let (dirs, files): (usize, usize) = count_file_tree_entries(&tree);
    assert_eq!(dirs, 3);
    assert_eq!(files, 9);
    let all_dirs: BTreeSet<String> = collect_file_tree_dir_paths(&tree);
    assert_eq!(all_dirs.len(), 3);
    assert!(all_dirs.contains("src"));
    assert!(all_dirs.contains("src/ui"));
    assert!(all_dirs.contains("assets"));
    let empty_expanded: BTreeSet<String> = BTreeSet::new();
    let collapsed_rows: Vec<EuvVscodeExplorerRow> =
        flatten_file_tree_nodes(&tree, &empty_expanded, "");
    assert_eq!(collapsed_rows.len(), 6);
    assert_eq!(collapsed_rows[0].get_rel_path(), "src");
    assert_eq!(
        collapsed_rows[0].get_git_status(),
        VscodeGitStatus::Modified
    );
    assert_eq!(collapsed_rows[1].get_rel_path(), "assets");
    assert_eq!(
        collapsed_rows[1].get_git_status(),
        VscodeGitStatus::Untracked
    );
    let expanded_rows: Vec<EuvVscodeExplorerRow> = flatten_file_tree_nodes(&tree, &all_dirs, "");
    assert_eq!(expanded_rows.len(), 12);
    let ui_file_row: &EuvVscodeExplorerRow = expanded_rows
        .iter()
        .find(|row: &&EuvVscodeExplorerRow| row.get_rel_path() == "src/ui/explorer.rs")
        .expect("nested explorer.rs row");
    assert_eq!(ui_file_row.get_depth(), 2);
    assert_eq!(ui_file_row.get_git_status(), VscodeGitStatus::Added);
    let filtered_rs: Vec<EuvVscodeExplorerRow> =
        flatten_file_tree_nodes(&tree, &empty_expanded, "EXPLORER");
    assert_eq!(filtered_rs.len(), 1);
    assert_eq!(filtered_rs[0].get_rel_path(), "src/ui/explorer.rs");
    assert_eq!(filtered_rs[0].get_parent_dir(), "src/ui");
    let filtered_none: Vec<EuvVscodeExplorerRow> =
        flatten_file_tree_nodes(&tree, &all_dirs, "definitely_missing_xyz");
    assert!(filtered_none.is_empty());
}

#[test]
fn euv_file_explorer_mounts_headlessly_and_handles_click_expand_collapse_filter_and_themes() {
    for (mode, width, height) in [
        (ThemeMode::Light, 1280u32, 820u32),
        (ThemeMode::Dark, 320u32, 700u32),
    ] {
        reset_reactive_runtime();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let nodes: Vec<EuvFileTreeNode> = build_sample_tree();
        let mut init_expanded: BTreeSet<String> = BTreeSet::new();
        let _: bool = init_expanded.insert("src".to_string());
        let expanded_sig: Signal<BTreeSet<String>> = Signal::new(init_expanded);
        let selected_sig: Signal<String> = Signal::new("src/lib.rs".to_string());
        let filter_sig: Signal<String> = Signal::new(String::new());
        let selected_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let toggled_log: Rc<RefCell<Vec<(String, bool)>>> = Rc::new(RefCell::new(Vec::new()));
        let sel_log_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&selected_log);
        let tog_log_cb: Rc<RefCell<Vec<(String, bool)>>> = Rc::clone(&toggled_log);
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win
            .set_size(width, height)
            .set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let mut app: App = App::headless(cfg).expect("headless app");
        let root_id: NodeId = app.mount(move || {
            EuvFileExplorer::new(nodes.clone(), tokens)
                .title("WORKSPACE")
                .expanded_dirs(expanded_sig)
                .selected_path(selected_sig)
                .filter_query(filter_sig)
                .show_filter(true)
                .show_toolbar(true)
                .max_height(320.0)
                .on_select(move |path: &str| {
                    if let Ok(mut log) = sel_log_cb.try_borrow_mut() {
                        log.push(path.to_string());
                    }
                })
                .on_toggle_dir(move |path: &str, open: bool| {
                    if let Ok(mut log) = tog_log_cb.try_borrow_mut() {
                        log.push((path.to_string(), open));
                    }
                })
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("initial frame");
        let root_bounds: Rect = app.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(root_id).unwrap_or_default(),
            Rect::default(),
        );
        assert!(root_bounds.get_width() > 0.0);
        assert!(root_bounds.get_width() <= (width as f32) + 1.0);
        let src_row: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_clickable_node_by_text(tree, root_id, "src"),
                None,
            )
            .expect("src folder row");
        assert!(fire_explorer_click(&app, src_row));
        let _: FrameStats = app.step_frame().expect("post-collapse frame");
        assert!(!expanded_sig.get_untracked().contains("src"));
        assert_eq!(
            toggled_log.try_borrow().expect("log").last().cloned(),
            Some(("src".to_string(), false))
        );
        let dockerfile_row: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_clickable_node_by_text(tree, root_id, "Dockerfile"),
                None,
            )
            .expect("Dockerfile row");
        assert!(fire_explorer_click(&app, dockerfile_row));
        let _: FrameStats = app.step_frame().expect("post-select frame");
        assert_eq!(selected_sig.get_untracked(), "Dockerfile");
        assert_eq!(
            selected_log.try_borrow().expect("sel log").last().cloned(),
            Some("Dockerfile".to_string())
        );
        let expand_all_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| {
                    find_clickable_node_by_text(tree, root_id, VSCODE_EXPLORER_EXPAND_ALL_LABEL)
                },
                None,
            )
            .expect("Expand All button");
        assert!(fire_explorer_click(&app, expand_all_btn));
        let _: FrameStats = app.step_frame().expect("post-expand-all frame");
        assert_eq!(expanded_sig.get_untracked().len(), 3);
        let collapse_all_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| {
                    find_clickable_node_by_text(tree, root_id, VSCODE_EXPLORER_COLLAPSE_ALL_LABEL)
                },
                None,
            )
            .expect("Collapse All button");
        assert!(fire_explorer_click(&app, collapse_all_btn));
        let _: FrameStats = app.step_frame().expect("post-collapse-all frame");
        assert!(expanded_sig.get_untracked().is_empty());
        let _: bool = filter_sig.set("schema.sql".to_string());
        let _: FrameStats = app.step_frame().expect("filtered frame");
        let schema_found: bool = app.get_scene().with_read(
            |tree: &SceneTree| find_clickable_node_by_text(tree, root_id, "schema.sql").is_some(),
            false,
        );
        assert!(schema_found);
        let _: bool = filter_sig.set("no_match_zzz".to_string());
        let _: FrameStats = app.step_frame().expect("empty filter frame");
    }
}

#[test]
fn vscode_explorer_git_porcelain_theme_json_and_minimal_chrome_coverage() {
    reset_reactive_runtime();
    let porcelain: &str = "M  src/lib.rs\n M src/main.rs\nA  src/new.rs\nD  src/old.rs\nR  src/a.rs -> src/b.rs\nUU src/conflict.rs\n?? src/untracked.rs\n!! target/out\n";
    let status_map: BTreeMap<String, VscodeGitStatus> = parse_vscode_git_porcelain(porcelain);
    assert_eq!(
        status_map.get("src/lib.rs"),
        Some(&VscodeGitStatus::StagedModified)
    );
    assert_eq!(
        status_map.get("src/main.rs"),
        Some(&VscodeGitStatus::Modified)
    );
    assert_eq!(status_map.get("src/new.rs"), Some(&VscodeGitStatus::Added));
    assert_eq!(
        status_map.get("src/old.rs"),
        Some(&VscodeGitStatus::Deleted)
    );
    assert_eq!(status_map.get("src/b.rs"), Some(&VscodeGitStatus::Renamed));
    assert_eq!(
        status_map.get("src/conflict.rs"),
        Some(&VscodeGitStatus::Conflicting)
    );
    assert_eq!(
        status_map.get("src/untracked.rs"),
        Some(&VscodeGitStatus::Untracked)
    );
    assert_eq!(
        status_map.get("target/out"),
        Some(&VscodeGitStatus::Ignored)
    );
    for st in [
        VscodeGitStatus::Clean,
        VscodeGitStatus::Conflicting,
        VscodeGitStatus::Modified,
        VscodeGitStatus::Added,
        VscodeGitStatus::Untracked,
        VscodeGitStatus::Deleted,
        VscodeGitStatus::Renamed,
        VscodeGitStatus::StagedModified,
        VscodeGitStatus::Ignored,
    ] {
        let _: u8 = st.priority();
        let _: Option<&str> = st.badge_label();
        let _: bool = st.is_dimmed();
        let _: bool = st.has_folder_dot();
    }
    let theme_jsonc: String = format!(
        "{{\n{} comment line\n\"colors\": {{\n\"sideBar.background\": \"#1e1e1e\",\n\"sideBar.foreground\": \"#cccccc\",\n\"list.hoverBackground\": \"#2a2d2e80\",\n\"list.activeSelectionBackground\": \"#094771\",\n\"list.activeSelectionForeground\": \"#ffffff\",\n\"gitDecoration.modifiedResourceForeground\": \"#e2c08d\",\n\"gitDecoration.untrackedResourceForeground\": \"#73c991\",\n\"gitDecoration.deletedResourceForeground\": \"#c74e39\",\n\"gitDecoration.ignoredResourceForeground\": \"#8c8c8c\",\n\"gitDecoration.conflictingResourceForeground\": \"#e4676b\",\n\"gitDecoration.addedResourceForeground\": \"#81b88b\",\n\"gitDecoration.renamedResourceForeground\": \"#73c991\",\n\"gitDecoration.stageModifiedResourceForeground\": \"#e2c08d\"\n}},\n}}",
        concat!("/", "/")
    );
    let pal: VscodeExplorerPalette =
        VscodeExplorerPalette::from_vscode_theme_json(&theme_jsonc, ThemeMode::Dark);
    let pal_bg: VscodeExplorerPalette =
        pal.with_surface_bg(Color::rgb(24, 24, 27), ThemeMode::Dark);
    assert_ne!(
        pal_bg.color_for_git_status(VscodeGitStatus::Modified),
        COLOR_TRANSPARENT
    );
    let _eva_d: VscodeExplorerPalette = VscodeExplorerPalette::eva_defaults(ThemeMode::Dark);
    let _eva_l: VscodeExplorerPalette = VscodeExplorerPalette::eva_defaults(ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(640, 480)
        .set_render(RenderConfig::software());
    let mut app: App = App::headless(cfg).expect("minimal explorer app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let nodes: Vec<EuvFileTreeNode> = build_sample_tree();
    let _: NodeId = app.mount(move || {
        EuvFileExplorer::new(nodes, tokens)
            .title("Minimal")
            .filter_placeholder("Find...")
            .show_filter(false)
            .show_toolbar(false)
            .max_height(260.0)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("minimal explorer frame");
}
