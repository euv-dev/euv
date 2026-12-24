use super::*;

fn build_sample_tree() -> Vec<EuvFileTreeNode> {
    vec![
        EuvFileTreeNode::dir(
            "src",
            "src",
            vec![
                {
                    let mut item_val: EuvFileTreeNode =
                        EuvFileTreeNode::file("src/lib.rs", "lib.rs");
                    let _: &mut EuvFileTreeNode =
                        item_val.set_git_status(VscodeGitStatus::Modified);
                    item_val
                },
                EuvFileTreeNode::file("src/main.rs", "main.rs"),
                EuvFileTreeNode::dir(
                    "src/ui",
                    "ui",
                    vec![{
                        let mut item_val: EuvFileTreeNode =
                            EuvFileTreeNode::file("src/ui/explorer.rs", "explorer.rs");
                        let _: &mut EuvFileTreeNode =
                            item_val.set_git_status(VscodeGitStatus::Added);
                        item_val
                    }],
                ),
            ],
        ),
        EuvFileTreeNode::dir(
            "assets",
            "assets",
            vec![EuvFileTreeNode::file("assets/schema.sql", "schema.sql"), {
                let mut item_val: EuvFileTreeNode =
                    EuvFileTreeNode::file("assets/deploy.yml", "deploy.yml");
                let _: &mut EuvFileTreeNode = item_val.set_git_status(VscodeGitStatus::Untracked);
                item_val
            }],
        ),
        {
            let mut item_val: EuvFileTreeNode = EuvFileTreeNode::file("Cargo.toml", "Cargo.toml");
            let _: &mut EuvFileTreeNode = item_val.set_git_status(VscodeGitStatus::Modified);
            item_val
        },
        EuvFileTreeNode::file("Dockerfile", "Dockerfile"),
        EuvFileTreeNode::file("tsconfig.json", "tsconfig.json"),
        EuvFileTreeNode::file("README.md", "README.md"),
    ]
}

fn fire_explorer_click(app: &App, target: NodeId) -> bool {
    let event: Event = Event::new(target, EventKind::Click(Point::default()));
    let handler_opt: Option<EventHandler> = app.get_scene().with_read(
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
    let click_kind: EventKind = EventKind::Click(Point::default());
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
                VscodeIconTheme::embedded_file_raster_icon(name, mode, false);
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
            VscodeIconTheme::embedded_folder_raster_icon("src", true, false, mode, false)
                .expect("src open raster");
        let closed_raster: VscodeRasterIcon =
            VscodeIconTheme::embedded_folder_raster_icon("src", false, false, mode, false)
                .expect("src closed raster");
        assert_ne!(open_raster.get_pixels(), closed_raster.get_pixels());
    }
    let normal_rs: VscodeRasterIcon =
        VscodeIconTheme::embedded_file_raster_icon("main.rs", ThemeMode::Dark, false)
            .expect("normal main.rs icon");
    let dimmed_rs: VscodeRasterIcon =
        VscodeIconTheme::embedded_file_raster_icon("main.rs", ThemeMode::Dark, true)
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
        VscodeIconTheme::rasterize_svg_icon(&nonexistent_virtual, 32, false);
    assert!(fallback_raster.is_some());
    assert!(rasterize_vscode_svg_bytes(&[], 32, false).is_none());
    assert!(rasterize_vscode_svg_bytes(b"<svg></svg>", 0, false).is_none());
    let active: Arc<VscodeIconTheme> = VscodeIconTheme::active();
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
        ReactiveRuntime::reset();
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
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("headless app");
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
    ReactiveRuntime::reset();
    let porcelain: &str = "M  src/lib.rs\n M src/main.rs\nA  src/new.rs\nD  src/old.rs\nR  src/a.rs -> src/b.rs\nUU src/conflict.rs\n?? src/untracked.rs\n!! target/out\n";
    let status_map: BTreeMap<String, VscodeGitStatus> =
        VscodeIconTheme::parse_git_porcelain(porcelain);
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
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("minimal explorer app");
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

#[test]
fn vscode_explorer_hd_raster_px_and_hidpi_paint_scale_lock() {
    assert_eq!(VSCODE_EXPLORER_ICON_RASTER_PX, 64);
    assert_eq!(resolve_vscode_icon_raster_px(16.0, 1.0), 16);
    assert_eq!(resolve_vscode_icon_raster_px(16.0, 2.0), 32);
    assert_eq!(resolve_vscode_icon_raster_px(16.0, 2.625), 42);
    assert_eq!(resolve_vscode_icon_raster_px(16.0, 3.0), 48);
    assert_eq!(resolve_vscode_icon_raster_px(16.0, 4.0), 64);
    assert_eq!(resolve_vscode_icon_raster_px(16.0, 0.5), 16);
    assert_eq!(resolve_vscode_icon_raster_px(64.0, 4.0), 128);
    for (scale, expected_px) in [(1.0_f32, 16_u32), (2.0_f32, 32_u32), (3.0_f32, 48_u32)] {
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut WindowConfig = cfg
            .get_mut_window()
            .set_size(360, 240)
            .set_render(RenderConfig::software());
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("hidpi explorer app");
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let nodes: Vec<EuvFileTreeNode> = vec![
            EuvFileTreeNode::dir(
                "src",
                "src",
                vec![EuvFileTreeNode::file("src/lib.rs", "lib.rs")],
            ),
            EuvFileTreeNode::file("Cargo.toml", "Cargo.toml"),
        ];
        let _: NodeId = app.mount(move || {
            EuvFileExplorer::new(nodes, tokens)
                .show_filter(false)
                .show_toolbar(false)
                .max_height(200.0)
                .mount()
        });
        app.set_exact_physical_viewport(
            (360.0 * scale).round() as u32,
            (240.0 * scale).round() as u32,
            scale,
        );
        let _: FrameStats = app.step_frame().expect("hidpi explorer frame");
        let mut dl: DisplayList = DisplayList::default();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, Size::new(360.0, 240.0), scale, COLOR_WHITE, &mut dl);
            },
            (),
        );
        let icon_dims: Vec<(u32, u32)> = dl
            .get_commands()
            .iter()
            .filter_map(|cmd: &DrawCommand| match cmd {
                DrawCommand::SharedImage { width, height, .. } => Some((*width, *height)),
                _ => None,
            })
            .collect();
        assert!(
            icon_dims.len() >= 3,
            "expected >= 3 HD SharedImage icons at scale {scale}, got {}",
            icon_dims.len()
        );
        for dims in icon_dims {
            assert_eq!(dims, (expected_px, expected_px));
        }
    }
}

#[test]
fn vscode_explorer_light_and_dark_icons_align_with_vscode_icons_and_legibility() {
    let theme: Arc<VscodeIconTheme> = embedded_vscode_icon_theme();
    let light_dark_pairs: [(&str, &str, &str); 5] = [
        ("lib.rs", "file_type_rust.svg", "file_type_light_rust.svg"),
        (
            "config.toml",
            "file_type_toml.svg",
            "file_type_light_toml.svg",
        ),
        (
            "AGENTS.md",
            "file_type_agents.svg",
            "file_type_light_agents.svg",
        ),
        ("ci.yml", "file_type_yaml.svg", "file_type_light_yaml.svg"),
        ("config.ini", "file_type_ini.svg", "file_type_light_ini.svg"),
    ];
    for (fname, expected_dark, expected_light) in light_dark_pairs {
        let dark_path: &PathBuf = theme
            .resolve_file_icon_path(fname, ThemeMode::Dark)
            .expect("dark icon path");
        let light_path: &PathBuf = theme
            .resolve_file_icon_path(fname, ThemeMode::Light)
            .expect("light icon path");
        assert_eq!(
            dark_path.file_name().and_then(OsStr::to_str),
            Some(expected_dark),
            "dark icon mismatch for {fname}"
        );
        assert_eq!(
            light_path.file_name().and_then(OsStr::to_str),
            Some(expected_light),
            "light icon mismatch for {fname}"
        );
        let dark_icon: VscodeRasterIcon =
            VscodeIconTheme::embedded_file_raster_icon(fname, ThemeMode::Dark, false)
                .expect("dark raster icon");
        let light_icon: VscodeRasterIcon =
            VscodeIconTheme::embedded_file_raster_icon(fname, ThemeMode::Light, false)
                .expect("light raster icon");
        assert_eq!(dark_icon.get_width(), VSCODE_EXPLORER_ICON_RASTER_PX);
        assert_eq!(light_icon.get_width(), VSCODE_EXPLORER_ICON_RASTER_PX);
        assert_ne!(
            dark_icon.get_pixels(),
            light_icon.get_pixels(),
            "light and dark rasters must differ for {fname}"
        );
    }
    let special_files: [(&str, &str); 12] = [
        ("Cargo.toml", "file_type_cargo.svg"),
        ("Cargo.lock", "file_type_cargo.svg"),
        ("CMakeLists.txt", "file_type_cmake.svg"),
        (".env", "file_type_dotenv.svg"),
        (".env.local", "file_type_dotenv.svg"),
        ("shader.wgsl", "file_type_wgsl.svg"),
        ("schema.proto", "file_type_protobuf.svg"),
        ("main.tf", "file_type_terraform.svg"),
        ("flake.nix", "file_type_nix.svg"),
        ("schema.prisma", "file_type_prisma.svg"),
        ("patch.diff", "file_type_diff.svg"),
        ("Program.cs", "file_type_csharp.svg"),
    ];
    for (fname, expected_svg) in special_files {
        let resolved: &PathBuf = theme
            .resolve_file_icon_path(fname, ThemeMode::Dark)
            .expect("special file icon");
        assert_eq!(
            resolved.file_name().and_then(OsStr::to_str),
            Some(expected_svg),
            "special file mismatch for {fname}"
        );
    }
    let node_dark: &PathBuf = theme
        .resolve_folder_icon_path("node_modules", false, false, ThemeMode::Dark)
        .expect("node_modules dark");
    let node_light: &PathBuf = theme
        .resolve_folder_icon_path("node_modules", false, false, ThemeMode::Light)
        .expect("node_modules light");
    assert_ne!(node_dark, node_light);
    let default_dark: VscodeRasterIcon =
        VscodeIconTheme::embedded_file_raster_icon("unknown.xyz", ThemeMode::Dark, false)
            .expect("default dark file icon");
    let default_light: VscodeRasterIcon =
        VscodeIconTheme::embedded_file_raster_icon("unknown.xyz", ThemeMode::Light, false)
            .expect("default light file icon");
    assert_ne!(default_dark.get_pixels(), default_light.get_pixels());
    fn avg_luma(icon: &VscodeRasterIcon) -> f32 {
        let mut sum: f64 = 0.0;
        let mut cnt: usize = 0;
        for px in icon.get_pixels().as_chunks::<4>().0 {
            if px[3] > 200 {
                sum += 0.2126 * f64::from(px[0])
                    + 0.7152 * f64::from(px[1])
                    + 0.0722 * f64::from(px[2]);
                cnt += 1;
            }
        }
        if cnt == 0 {
            0.0
        } else {
            (sum / (cnt as f64)) as f32
        }
    }
    assert!(avg_luma(&default_dark) > 170.0);
    assert!(avg_luma(&default_light) < 140.0);
}

#[test]
fn vscode_explorer_reactive_theme_switch_refreshes_light_and_dark_icons() {
    ReactiveRuntime::reset();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Dark);
    provide_theme(theme_state.clone());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(360, 240)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("reactive theme explorer app");
    let init_tokens: ThemeTokens = theme_state.current_tokens();
    let nodes: Vec<EuvFileTreeNode> = vec![
        EuvFileTreeNode::file("lib.rs", "lib.rs"),
        EuvFileTreeNode::file("config.toml", "config.toml"),
        EuvFileTreeNode::file("unknown.xyz", "unknown.xyz"),
    ];
    let _: NodeId = app.mount(move || {
        EuvFileExplorer::new(nodes, init_tokens)
            .show_filter(false)
            .show_toolbar(false)
            .max_height(200.0)
            .mount()
    });
    app.set_exact_physical_viewport(720, 480, 2.0);
    let _: FrameStats = app.step_frame().expect("dark explorer frame");
    let mut dl_dark: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(360.0, 240.0),
                2.0,
                COLOR_BLACK,
                &mut dl_dark,
            );
        },
        (),
    );
    let dark_blobs: Vec<Vec<u8>> = dl_dark
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::SharedImage { pixels, .. } => Some((**pixels).clone()),
            _ => None,
        })
        .collect();
    assert_eq!(dark_blobs.len(), 3);
    let _: bool = theme_state.get_mode().set(ThemeMode::Light);
    let _: FrameStats = app.step_frame().expect("light explorer frame");
    let mut dl_light: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(360.0, 240.0),
                2.0,
                COLOR_WHITE,
                &mut dl_light,
            );
        },
        (),
    );
    let light_blobs: Vec<Vec<u8>> = dl_light
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::SharedImage { pixels, .. } => Some((**pixels).clone()),
            _ => None,
        })
        .collect();
    assert_eq!(light_blobs.len(), 3);
    for idx in 0..3 {
        assert_ne!(
            dark_blobs[idx], light_blobs[idx],
            "row {idx} icon did not refresh on Dark -> Light switch"
        );
    }
}
