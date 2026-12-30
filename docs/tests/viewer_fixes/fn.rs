use super::*;

fn collect_texts_ordered(tree: &SceneTree, id: NodeId, out: &mut Vec<String>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push(txt.clone());
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_texts_ordered(tree, child, out);
    }
}

#[test]
fn docs_bottom_nav_contains_only_home_and_catalog_localized() {
    let cases: [(&str, &str, &str); 4] = [
        ("zh-CN", DOCS_BNAV_HOME_ZH, DOCS_BNAV_CATALOG_ZH),
        ("en-US", DOCS_BNAV_HOME_EN, DOCS_BNAV_CATALOG_EN),
        ("ja-JP", DOCS_BNAV_HOME_JA, DOCS_BNAV_CATALOG_JA),
        ("ko-KR", DOCS_BNAV_HOME_KO, DOCS_BNAV_CATALOG_KO),
    ];
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    for &(lang, expected_home, expected_catalog) in cases.iter() {
        let mut site: DocSite = DocSite::new(
            "vshengbro".to_string(),
            "docs".to_string(),
            vec![
                DocPage::new(
                    "/".to_string(),
                    "Home".to_string(),
                    0,
                    "Intro".to_string(),
                    "Guide".to_string(),
                    Vec::new(),
                    Vec::new(),
                ),
                DocPage::new(
                    "/api".to_string(),
                    "API".to_string(),
                    1,
                    "Ref".to_string(),
                    "Reference".to_string(),
                    Vec::new(),
                    Vec::new(),
                ),
                DocPage::new(
                    "/cli".to_string(),
                    "CLI".to_string(),
                    2,
                    "Cli".to_string(),
                    "Tools".to_string(),
                    Vec::new(),
                    Vec::new(),
                ),
            ],
        );
        site.set_lang(lang.to_string());
        let state: DocsViewerState = DocsViewerState::new(
            site,
            Signal::new("/".to_string()),
            Signal::new(String::new()),
            tokens,
        );
        let items: Vec<EuvNavItem> = state.bottom_nav_items();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].get_label().as_str(), expected_home);
        assert_eq!(items[0].get_path().as_str(), "/");
        assert_eq!(items[1].get_label().as_str(), expected_catalog);
        assert_eq!(items[1].get_path().as_str(), DOCS_BNAV_CATALOG_ROUTE);
    }
}

#[test]
fn docs_footer_renders_icp_last_repo_links_and_symmetrical_pipe_separators() {
    let mut site: DocSite = DocSite::new("vshengbro".to_string(), "docs".to_string(), Vec::new());
    site.set_footer("MIT 许可 | 基于 euv + euv-ui 构建".to_string());
    let icp: DocFooterItem = DocFooterItem::new(
        "皖ICP备2026006804号".to_string(),
        "https://beian.miit.gov.cn/".to_string(),
        String::new(),
        String::new(),
    );
    site.set_footer_items(vec![icp]);
    let segs: Vec<(String, String, bool, String, String)> = build_docs_footer_segments(&site);
    assert!(segs.len() >= 3);
    assert!(
        segs.last()
            .is_some_and(|label_str: &(String, String, bool, String, String)| {
                label_str.0 == "皖ICP备2026006804号"
                    && label_str.1 == "https://beian.miit.gov.cn/"
                    && label_str.2
            }),
        "ICP item must be strictly last: {segs:?}"
    );
    for non_icp in segs[..segs.len() - 1].iter() {
        assert_eq!(non_icp.1.as_str(), "https://github.com/euv-dev/euv");
        assert!(!non_icp.2);
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1200, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let footer_root: NodeId = app.mount(move || DocsViewerState::mount_footer(&site, tokens));
    let _: FrameStats = app.step_frame().expect("frame");
    let (row_count, texts, pipe_gaps): (usize, Vec<String>, Vec<(f32, f32)>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let root_kids: Vec<NodeId> = tree.children_vec(footer_root);
                let mut txts: Vec<String> = Vec::new();
                collect_texts_ordered(tree, footer_root, &mut txts);
                let mut gaps: Vec<(f32, f32)> = Vec::new();
                if let Some(&row_id) = root_kids.get(1) {
                    let items: Vec<NodeId> = tree.children_vec(row_id);
                    for item_index in 0..items.len() {
                        let is_pipe: bool = tree.get_node(items[item_index]).is_some_and(
                            |scene_node: &SceneNode| matches!(scene_node.get_kind(), NodeKind::Text(blend_factor) if blend_factor == "|"),
                        );
                        if is_pipe && item_index > 0 && item_index + 1 < items.len() {
                            let prev_r: Rect =
                                tree.node_screen_bounds(items[item_index - 1]).unwrap_or_default();
                            let sep_r: Rect = tree.node_screen_bounds(items[item_index]).unwrap_or_default();
                            let next_r: Rect =
                                tree.node_screen_bounds(items[item_index + 1]).unwrap_or_default();
                            let left_gap: f32 =
                                sep_r.get_x() - (prev_r.get_x() + prev_r.get_width());
                            let right_gap: f32 =
                                next_r.get_x() - (sep_r.get_x() + sep_r.get_width());
                            gaps.push((left_gap, right_gap));
                        }
                    }
                }
                (root_kids.len(), txts, gaps)
            },
            (0, Vec::new(), Vec::new()),
        );
    assert_eq!(row_count, 2);
    assert!(
        !texts
            .iter()
            .any(|content_text: &String| content_text.contains('·')),
        "footer must never use middle-dot separators: {texts:?}"
    );
    let pipe_count: usize = texts
        .iter()
        .filter(|text_value: &&String| text_value.as_str() == "|")
        .count();
    assert_eq!(pipe_count, segs.len().saturating_sub(1));
    assert_ne!(texts.first().map(String::as_str), Some("|"));
    assert_ne!(texts.last().map(String::as_str), Some("|"));
    assert_eq!(
        texts.last().map(String::as_str),
        Some("皖ICP备2026006804号")
    );
    assert_eq!(pipe_gaps.len(), pipe_count);
    for &(lg, rg) in pipe_gaps.iter() {
        assert!(
            lg >= 6.0 && rg >= 6.0,
            "expected visible spacing around |: ({lg}, {rg})"
        );
        assert!(
            (lg - rg).abs() <= 0.6,
            "asymmetric spacing around | separator: left={lg:.2}, right={rg:.2}"
        );
    }
}

#[test]
fn docs_asset_base_and_portable_locale_switch_hrefs_work_on_root_and_subpath() {
    assert_eq!(asset_base_for_locale_prefix("/"), "./");
    assert_eq!(asset_base_for_locale_prefix(""), "./");
    assert_eq!(asset_base_for_locale_prefix("/en/"), "../");
    assert_eq!(asset_base_for_locale_prefix("/ja/"), "../");
    assert_eq!(asset_base_for_locale_prefix("/zh/v2/"), "../../");
    assert_eq!(
        DocsViewerState::resolve_locale_switch_href("/", "/en/"),
        "./en/"
    );
    assert_eq!(
        DocsViewerState::resolve_locale_switch_href("/en/", "/"),
        "../"
    );
    assert_eq!(
        DocsViewerState::resolve_locale_switch_href("/en/", "/ja/"),
        "../ja/"
    );
}

#[test]
fn docs_parse_catalog_artifacts_supports_nested_success_data_envelope() {
    let sha: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let payload: String = format!(
        r#"{{
            "success": true,
            "data": {{
                "count": 4,
                "artifacts": [
                    {{ "name": "docs", "org": "", "repo": "", "fileCount": 142, "totalBytes": 73504196, "sha256": "{sha}", "updatedAt": 1795342005 }},
                    {{ "name": "docs-pages/docs", "org": "docs-pages", "repo": "docs", "file_count": 142, "total_bytes": 73504196, "sha256": "{sha}", "updated_at": 1795342005 }},
                    {{ "name": "euv", "org": "", "repo": "", "fileCount": 24, "totalBytes": 1245184, "sha256": "{sha}", "updatedAt": 1795342100 }},
                    {{ "name": "euv-dev/euv", "org": "euv-dev", "repo": "euv", "fileCount": 24, "totalBytes": 1245184, "sha256": "{sha}", "updatedAt": 1795342100 }}
                ]
            }}
        }}"#
    );
    let parsed: Vec<DocsCatalogArtifact> = DocsViewerState::parse_catalog_artifacts_json(&payload)
        .expect("nested data envelope must parse");
    assert_eq!(parsed.len(), 4);
    assert_eq!(parsed[0].get_name(), "docs");
    assert_eq!(parsed[1].get_name(), "docs-pages/docs");
    assert_eq!(parsed[1].get_file_count(), 142);
    assert_eq!(parsed[2].get_name(), "euv");
    assert_eq!(parsed[3].get_name(), "euv-dev/euv");
    let err_payload: &str = r#"{"success": false, "data": {"count": 0, "artifacts": []}}"#;
    assert!(DocsViewerState::parse_catalog_artifacts_json(err_payload).is_err());
}

fn find_visible_a11y_point(app: &App, label: &str) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if item_count
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label().as_str() == label)
                {
                    let rect_bounds: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                    if rect_bounds.get_width() > 2.0 && rect_bounds.get_height() > 2.0 {
                        return Some(Point::new(
                            rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                            rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                        ));
                    }
                }
            }
            None
        },
        None,
    )
}

fn click_point_headless(app: &mut App, point_coords: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("click frame");
}

#[test]
fn docs_home_cards_have_zero_open_button_and_click_opens_new_tab() {
    ReactiveRuntime::reset();
    let home_md: &str = "---\nhome: true\ntitle: 首页\nheroText: vshengbro\nfeatures:\n  - title: euv Framework\n    details: Zero-WebView Rust UI\n    link: https://github.com/euv-dev/euv\n---\n";
    let home_page: DocPage = DocPage::parse_markdown("/", "General", home_md);
    let site: DocSite = DocSite::new("vshengbro".to_string(), "docs".to_string(), vec![home_page]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let sha: String = "a".repeat(64);
    let _: bool = state
        .get_catalog_items()
        .set_if_changed(vec![DocsCatalogArtifact::new(
            "euv".to_string(),
            24,
            102400,
            sha,
            1795342100,
        )]);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1280, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame");
    let all_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut txts);
            txts
        },
        Vec::new(),
    );
    assert!(
        !all_texts
            .iter()
            .any(|label_str: &String| label_str.trim() == "Open"),
        "Home cards must not render any Open button: {all_texts:?}"
    );
    let feat_pt: Point =
        find_visible_a11y_point(&app, "euv Framework").expect("clickable feature card");
    click_point_headless(&mut app, feat_pt);
    assert_eq!(
        state.get_last_opened_url().get_untracked(),
        "https://github.com/euv-dev/euv"
    );
    let art_pt: Point = find_visible_a11y_point(&app, "euv").expect("clickable catalog card");
    click_point_headless(&mut app, art_pt);
    assert_eq!(state.get_last_opened_url().get_untracked(), "/pages/euv/");
}

#[test]
fn docs_topbar_locale_dropdown_palette_dropdown_brand_home_and_no_sidebar_search() {
    ReactiveRuntime::reset();
    let p_home: DocPage = DocPage::parse_markdown(
        "/",
        "General",
        "---\ntitle: Home\n---\n# Home\n\nWelcome.\n",
    );
    let p_guide: DocPage = DocPage::parse_markdown(
        "/guide/intro",
        "Guide",
        "---\ntitle: Intro\n---\n## Overview\n\n### Details\n\nBody text.\n",
    );
    let mut site: DocSite = DocSite::new(
        "vshengbro".to_string(),
        "docs".to_string(),
        vec![p_home, p_guide],
    );
    site.set_lang("zh-CN".to_string());
    site.set_locale_prefix("/".to_string());
    site.set_locales(vec![
        from_str::<DocLocaleConfig>("prefix: /\ndir: zh\nlang: zh-CN\nlabel: 简体中文\n")
            .expect("zh locale"),
        from_str::<DocLocaleConfig>("prefix: /en/\ndir: en\nlang: en-US\nlabel: English\n")
            .expect("en locale"),
        from_str::<DocLocaleConfig>("prefix: /ja/\ndir: ja\nlang: ja-JP\nlabel: 日本語\n")
            .expect("ja locale"),
    ]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let active_route: Signal<String> = Signal::new("/guide/intro".to_string());
    let state: DocsViewerState =
        DocsViewerState::new(site, active_route, Signal::new(String::new()), tokens);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1440, 900).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame");
    let has_sidebar_input: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, scene_node): (usize, &SceneNode)| {
                    if !scene_node.get_alive() {
                        return false;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, scene_node.get_generation());
                    tree.is_node_visible(nid) && matches!(scene_node.get_kind(), NodeKind::Input(_))
                })
        },
        false,
    );
    assert!(
        !has_sidebar_input,
        "left sidebar must not contain a search TextInput"
    );
    assert!(
        find_visible_a11y_point(&app, "ZH").is_none()
            && find_visible_a11y_point(&app, "EN").is_none(),
        "inline locale buttons must be consolidated into one Globe icon"
    );
    let globe_pt: Point =
        find_visible_a11y_point(&app, BTN_LOCALE_A11Y).expect("Globe icon button visible");
    click_point_headless(&mut app, globe_pt);
    assert!(state.get_locale_menu_open().get_untracked());
    let en_pt: Point = find_visible_a11y_point(&app, "English").expect("English locale menu item");
    click_point_headless(&mut app, en_pt);
    assert!(!state.get_locale_menu_open().get_untracked());
    assert_eq!(
        state.get_last_locale_href().get_untracked(),
        "./en/#/guide/intro#overview"
    );
    let palette_pt: Point =
        find_visible_a11y_point(&app, BTN_SCHEME_A11Y).expect("Palette icon button visible");
    click_point_headless(&mut app, palette_pt);
    assert!(state.get_scheme_menu_open().get_untracked());
    let cup_pt: Point =
        find_visible_a11y_point(&app, "Cupertino").expect("Cupertino scheme option");
    click_point_headless(&mut app, cup_pt);
    assert!(!state.get_scheme_menu_open().get_untracked());
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::Cupertino
    );
    let brand_pt: Point =
        find_visible_a11y_point(&app, "vshengbro").expect("clickable desktop brand");
    click_point_headless(&mut app, brand_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/");
    let _: bool = state
        .get_active_route()
        .set_if_changed("/guide/intro".to_string());
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().expect("mobile frame");
    let mob_brand_pt: Point =
        find_visible_a11y_point(&app, "vshengbro").expect("clickable mobile brand");
    click_point_headless(&mut app, mob_brand_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/");
}

#[test]
fn docs_filesystem_catalog_tree_frontmatter_password_and_right_tree_toc() {
    ReactiveRuntime::reset();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|delta_val: Duration| delta_val.as_nanos())
        .unwrap_or(0);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-docs-tree-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(tmp_dir.join("euv/core"));
    let _: io::Result<()> = fs::create_dir_all(tmp_dir.join("essay/public"));
    let _: io::Result<()> = fs::create_dir_all(tmp_dir.join("essay/private/2025"));
    let _: io::Result<()> = fs::write(
        tmp_dir.join("README.md"),
        "---\nhome: true\ntitle: 首页\n---\nWelcome home.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("euv/README.md"),
        "---\ntitle: euv框架\norder: 1\n---\n## 概述\n\n### 架构\n\n#### 渲染\n\nBody.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("euv/LICENSE.md"),
        "---\ntitle: 开源许可证\norder: 999\n---\nMIT License.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("euv/core/README.md"),
        "---\ntitle: 框架内核\nindex: false\n---\nCore crate overview.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("euv/core/app.md"),
        "---\ntitle: 应用框架\norder: 1\n---\n## App Loop\n\nDetails.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/README.md"),
        "---\ntitle: 随笔\norder: 2\n---\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/public/README.md"),
        "---\ntitle: 公开随笔\norder: 1\n---\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/public/hello.md"),
        "---\ntitle: 第一篇随笔\norder: 1\n---\nHello essay.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/private/README.md"),
        "---\ntitle: 私有随笔\nexpanded: false\ndir:\n  order: 2\npassword: essay\n---\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/private/2025/11-23.md"),
        "---\ntitle: 2025-11-23\ndate: 2025-11-23\ncategory:\n  - diary\n---\nSecret diary content.\n",
    );
    let site: DocSite = DocSite::load(&tmp_dir).expect("load nested tree");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let tree: Vec<DocCatalogNode> = site.catalog_tree();
    assert_eq!(tree[0].try_get_route().as_deref(), Some("/"));
    let euv_dir: &DocCatalogNode = tree
        .iter()
        .find(|item_count: &&DocCatalogNode| item_count.get_key() == "euv")
        .expect("euv dir");
    assert!(euv_dir.get_is_dir());
    assert!(euv_dir.get_has_own_content());
    assert_eq!(
        euv_dir
            .get_children()
            .last()
            .map(|char_item: &DocCatalogNode| char_item.get_title().as_str()),
        Some("开源许可证"),
        "order: 999 LICENSE.md must sort last"
    );
    let core_dir: &DocCatalogNode = euv_dir
        .get_children()
        .iter()
        .find(|node_entry: &&DocCatalogNode| node_entry.get_key() == "euv/core")
        .expect("euv/core dir");
    assert!(core_dir.get_index_disabled());
    assert_eq!(core_dir.get_children().len(), 1);
    assert_eq!(core_dir.get_children()[0].get_title(), "应用框架");
    let essay_dir: &DocCatalogNode = tree
        .iter()
        .find(|normal_vec: &&DocCatalogNode| normal_vec.get_key() == "essay")
        .expect("essay dir");
    assert!(!essay_dir.get_has_own_content());
    assert_eq!(
        essay_dir.try_get_first_child_route().as_deref(),
        Some("/essay/public/hello")
    );
    let private_dir: &DocCatalogNode = essay_dir
        .get_children()
        .iter()
        .find(|total_len: &&DocCatalogNode| total_len.get_key() == "essay/private")
        .expect("essay/private dir");
    assert_eq!(private_dir.get_expanded_pref(), Some(false));
    assert_eq!(private_dir.get_order(), 2);
    assert!(private_dir.get_locked());
    let secret_page: &DocPage = site
        .find_by_route("/essay/private/2025/11-23")
        .expect("secret page");
    assert_eq!(secret_page.try_get_password().as_deref(), Some("essay"));
    let euv_page: &DocPage = site.find_by_route("/euv").expect("euv page");
    let toc_tree: Vec<DocTocTreeNode> = DocTocTreeNode::from_flat(euv_page.get_toc());
    assert_eq!(toc_tree.len(), 1);
    assert_eq!(toc_tree[0].get_item().get_title(), "概述");
    assert_eq!(toc_tree[0].get_children().len(), 1);
    assert_eq!(toc_tree[0].get_children()[0].get_item().get_title(), "架构");
    assert_eq!(
        toc_tree[0].get_children()[0].get_children()[0]
            .get_item()
            .get_title(),
        "渲染"
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/euv".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1280, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame");
    assert!(
        find_visible_a11y_point(&app, "架构").is_some(),
        "sticky right tree TOC must be visible at 1280px"
    );
    assert!(
        find_visible_a11y_point(&app, "随笔").is_none(),
        "project-scoped sidebar on /euv must hide sibling project 随笔"
    );
    let dir_pt: Point =
        find_visible_a11y_point(&app, BTN_DIRECTORY_A11Y).expect("topbar directory button");
    click_point_headless(&mut app, dir_pt);
    for _ in 0..24_usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("settle directory route");
    }
    assert_eq!(
        state.get_active_route().get_untracked(),
        DOCS_DIRECTORY_ROUTE
    );
    let essay_pt: Point =
        find_visible_a11y_point(&app, "随笔").expect("essay link on directory page");
    click_point_headless(&mut app, essay_pt);
    assert_eq!(
        state.get_active_route().get_untracked(),
        "/essay/public/hello"
    );
    let _: bool = state
        .get_active_route()
        .set_if_changed("/essay/private/2025/11-23".to_string());
    let _: FrameStats = app.step_frame().expect("locked frame");
    let locked_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut txts);
            txts
        },
        Vec::new(),
    );
    assert!(
        !locked_texts
            .iter()
            .any(|label_str: &String| label_str.contains("Secret diary content"))
    );
    assert!(!state.try_unlock_password("essay", "wrong"));
    assert!(state.try_unlock_password("essay", "essay"));
    let _: FrameStats = app.step_frame().expect("unlocked frame");
    let unlocked_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut txts);
            txts
        },
        Vec::new(),
    );
    assert!(
        unlocked_texts
            .iter()
            .any(|content_text: &String| content_text.contains("Secret diary content"))
    );
}

#[test]
fn docs_cohesion_non_bold_sticky_toc_scrollspy_sidebar_scroll_autohide_and_logo() {
    ReactiveRuntime::reset();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|delta_val: Duration| delta_val.as_nanos())
        .unwrap_or(0);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-docs-cohesion-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(tmp_dir.join("essay/public"));
    let _: io::Result<()> = fs::create_dir_all(tmp_dir.join("z-last/deep"));
    let _: io::Result<()> = fs::write(
        tmp_dir.join("README.md"),
        "---\nhome: true\ntitle: 首页\nsite:\n  title: vshengbro\n  footer: MIT 许可 | 基于 euv 构建\n  footer_items:\n    - text: 皖ICP备2026006804号\n      link: https://beian.miit.gov.cn/\n---\nWelcome.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/README.md"),
        "---\ntitle: 随笔\norder: 1\n---\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/public/hello.md"),
        "---\ntitle: 第一篇\norder: 1\n---\n## Intro\n\nBody.\n",
    );
    for idx in 1..=32_usize {
        let fname: String = format!("z-last/doc-{idx:02}.md");
        let _: io::Result<()> = fs::write(
            tmp_dir.join(fname),
            format!(
                "---\ntitle: 文档 {idx:02}\norder: {}\n---\n## Section {idx}\n\nParagraph.\n",
                idx + 1
            ),
        );
    }
    let long_para: String = "Detailed cross-platform native Rust rendering architecture paragraph explaining layout, paint, GPU submission, and deterministic testing. ".repeat(14);
    let deep_md: String = format!(
        "---\ntitle: 深层目标页\norder: 99\n---\n## Alpha Section\n\n{long_para}\n\n{long_para}\n\n## Beta Section\n\n{long_para}\n\n{long_para}\n\n## Gamma Section\n\n{long_para}\n\n{long_para}\n\n## Delta Section\n\n{long_para}\n\n{long_para}\n"
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("z-last/README.md"),
        "---\ntitle: 末尾目录\norder: 99\n---\n",
    );
    let _: io::Result<()> = fs::write(tmp_dir.join("z-last/deep/target.md"), deep_md);
    let site: DocSite = DocSite::load(&tmp_dir).expect("load cohesion site");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let (essay_resolved, _): (String, Option<String>) =
        DocsViewerState::normalize_history_target(&site, "#/essay/", "/");
    assert_eq!(essay_resolved, "/essay/public/hello");
    let (anchor_route, anchor_slug): (String, Option<String>) =
        DocsViewerState::normalize_history_target(&site, "#/z-last/deep/target#gamma-section", "/");
    assert_eq!(anchor_route, "/z-last/deep/target");
    assert_eq!(anchor_slug.as_deref(), Some("gamma-section"));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/z-last/deep/target".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    assert_eq!(
        state.get_active_route().get_untracked(),
        "/z-last/deep/target"
    );
    assert_eq!(state.get_active_toc_slug().get_untracked(), "alpha-section");
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless cohesion app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("frame 2");
    let (
        sidebar_scroll_y,
        target_in_sidebar_view,
        left_gap,
        right_gap,
        has_brand_img,
        bad_bold_count,
        footer_styles_match,
    ): (f32, bool, f32, f32, bool, usize, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let target_row: NodeId = state
                .get_catalog_row_nodes()
                .borrow()
                .get("/z-last/deep/target")
                .copied()
                .unwrap_or_default();
            let mut scroll_id: NodeId = NodeId::default();
            let mut cur: Option<NodeId> = tree.get_node(target_row).and_then(SceneNode::parent_id);
            while let Some(pid) = cur {
                if let Some(pn) = tree.get_node(pid) {
                    if matches!(pn.get_kind(), NodeKind::ScrollView) {
                        scroll_id = pid;
                        break;
                    }
                    cur = pn.parent_id();
                } else {
                    break;
                }
            }
            let sy: f32 = tree
                .get_node(scroll_id)
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(0.0);
            let sb: Rect = tree.node_screen_bounds(scroll_id).unwrap_or_default();
            let tb: Rect = tree.node_screen_bounds(target_row).unwrap_or_default();
            let in_view: bool = tb.get_height() > 1.0
                && tb.get_y() >= sb.get_y() - 1.0
                && tb.get_y() + tb.get_height() <= sb.get_y() + sb.get_height() + 1.0;
            let top_row: NodeId = state
                .get_catalog_row_nodes()
                .borrow()
                .get("/z-last")
                .copied()
                .unwrap_or_default();
            let top_b: Rect = tree.node_screen_bounds(top_row).unwrap_or_default();
            let lg: f32 = top_b.get_x() - sb.get_x();
            let rg: f32 = (sb.get_x() + sb.get_width()) - (top_b.get_x() + top_b.get_width());
            let mut found_logo: bool = false;
            let mut bold_violations: usize = 0;
            let mut mit_style: Option<(FontWeight, Color)> = None;
            let mut icp_style: Option<(FontWeight, Color)> = None;
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if let NodeKind::Image(buf) = node.get_kind()
                    && buf.get_width() == EUV_BRAND_LOGO_SIZE
                    && buf.get_height() == EUV_BRAND_LOGO_SIZE
                {
                    found_logo = true;
                }
                if let NodeKind::Text(txt) = node.get_kind() {
                    let text_style: TextStyle = node.style_ref().get_text();
                    if (txt.contains("文档 01") || txt.contains("Alpha Section"))
                        && text_style.get_font_size() <= 14.0
                        && (text_style.get_weight() == FontWeight::Bold
                            || text_style.get_weight() == FontWeight::SemiBold)
                    {
                        bold_violations += 1;
                    }
                    if txt.contains("MIT 许可") {
                        mit_style = Some((text_style.get_weight(), text_style.get_color()));
                    }
                    if txt.contains("皖ICP备2026006804号") {
                        icp_style = Some((text_style.get_weight(), text_style.get_color()));
                    }
                }
                for child in tree.children_vec(nid).into_iter() {
                    stack.push(child);
                }
            }
            let footer_ok: bool = mit_style.is_some() && mit_style == icp_style;
            (sy, in_view, lg, rg, found_logo, bold_violations, footer_ok)
        },
        (0.0, false, 0.0, 0.0, false, 99, false),
    );
    assert!(
        sidebar_scroll_y > 0.0,
        "deep active catalog item must auto-scroll sidebar"
    );
    assert!(
        target_in_sidebar_view,
        "deep active catalog item must be inside sidebar viewport"
    );
    assert!(
        (left_gap - right_gap).abs() <= 1.0,
        "sidebar pill left ({left_gap:.1}) and right ({right_gap:.1}) insets must match symmetrically"
    );
    assert!(
        has_brand_img,
        "docs viewer must render canonical 96x96 euv_brand_logo_image"
    );
    assert_eq!(
        bad_bold_count, 0,
        "catalog and right TOC rows must not use Bold or SemiBold"
    );
    assert!(
        footer_styles_match,
        "ICP footer text must match other footer text weight and color"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(700.0, 400.0),
    ));
    for _ in 0..14 {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
        let _: FrameStats = app.step_frame().expect("scroll down frame");
    }
    let slug_after_scroll: String = state.get_active_toc_slug().get_untracked();
    assert_ne!(
        slug_after_scroll, "alpha-section",
        "ScrollSpy must advance active TOC heading when scrolling through article"
    );
    let toc_pinned_ok: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_pinned: bool = false;
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                let ty: f32 = node
                    .style_ref()
                    .get_paint()
                    .get_transform()
                    .get_translate_y();
                let width_val: f32 = node.get_layout_box().get_bounds().get_width();
                if (width_val - DOCS_RIGHT_TOC_WIDTH).abs() <= 2.0
                    && ty > 50.0
                    && let Some(sb) = tree.node_screen_bounds(nid)
                {
                    found_pinned = sb.get_y() >= 0.0 && sb.get_y() + sb.get_height() <= 802.0;
                }
                for child in tree.children_vec(nid).into_iter() {
                    stack.push(child);
                }
            }
            found_pinned
        },
        false,
    );
    assert!(
        toc_pinned_ok,
        "right TOC must stick inside viewport bounds during article scroll"
    );
    let html: String = DocsBuildOptions::render_wasm_locale_shell_html(
        "zh-CN",
        "vshengbro",
        "Docs",
        "function __wbg_init(){}",
        "euv_docs_zh_bg.wasm",
    );
    assert!(html.contains(EUV_BRAND_LOGO_DATA_URI));
    assert!(html.contains("<img src=\"data:image/png;base64,"));
    assert!(!html.contains("<svg"));
}

#[test]
fn docs_locale_switch_preserves_active_route_and_anchor() {
    assert_eq!(
        build_locale_switch_url(
            "/pages/docs/",
            "/en/",
            "/euv/ui/component/button",
            Some("props")
        ),
        "/pages/docs/en/#/euv/ui/component/button#props"
    );
    assert_eq!(
        build_locale_switch_url("/pages/docs/", "/en/", "/euv/ui/component/button", None),
        "/pages/docs/en/#/euv/ui/component/button"
    );
    assert_eq!(
        build_locale_switch_url("./", "/en/", "/euv/ui/component/button", Some("props")),
        "./en/#/euv/ui/component/button#props"
    );
    assert_eq!(
        build_locale_switch_url("../", "/", "/euv/ui/component/button", None),
        "../#/euv/ui/component/button"
    );
    assert_eq!(
        build_locale_switch_url("/pages/docs/", "/en/", "/", None),
        "/pages/docs/en/"
    );
    assert_eq!(
        DocsViewerState::resolve_site_root_from_pathname("/pages/docs/en", "/en/"),
        "/pages/docs/"
    );
    assert_eq!(
        DocsViewerState::resolve_site_root_from_pathname("/pages/docs/en/index.html", "/en/"),
        "/pages/docs/"
    );
    assert_eq!(
        DocsViewerState::resolve_site_root_from_pathname("/pages/docs", "/"),
        "/pages/docs/"
    );
    let snap_raw: String = format_docs_scroll_snapshot("/euv/ui/component/button", 312.5, "props");
    assert_eq!(
        parse_docs_scroll_snapshot(&snap_raw, "/euv/ui/component/button"),
        Some((312.5, Some("props".to_string())))
    );
    assert_eq!(parse_docs_scroll_snapshot(&snap_raw, "/other"), None);
    let mut site: DocSite = DocSite::new(
        "Docs".to_string(),
        "Tag".to_string(),
        vec![
            DocPage::new(
                "/".to_string(),
                "Home".to_string(),
                0,
                "Home".to_string(),
                "Home".to_string(),
                Vec::new(),
                Vec::new(),
            ),
            DocPage::new(
                "/euv/ui/component/button".to_string(),
                "Button".to_string(),
                1,
                "Button".to_string(),
                "Components".to_string(),
                Vec::new(),
                Vec::new(),
            ),
        ],
    );
    site.set_locale_prefix("/en/".to_string());
    let (route, anchor): (String, Option<String>) = DocsViewerState::normalize_history_target(
        &site,
        "#/euv/ui/component/button#props",
        "/pages/docs/en/",
    );
    assert_eq!(route, "/euv/ui/component/button");
    assert_eq!(anchor.as_deref(), Some("props"));
    let (fallback_route, fallback_anchor): (String, Option<String>) =
        DocsViewerState::normalize_history_target(&site, "#/missing/page#sec", "/pages/docs/en/");
    assert_eq!(fallback_route, "/");
    assert_eq!(fallback_anchor, None);
}

#[test]
fn docs_right_toc_click_matches_active_and_refresh_restores_and_sidebar_centers_text() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut md: String = String::from("# Architecture\n\n");
    let filler: &str = "Paragraph explaining deterministic layout, ScrollSpy coordinate framing, and reactive state persistence.\n\n";
    md.push_str("## Intro Section\n\n");
    for _ in 0..8 {
        md.push_str(filler);
    }
    md.push_str("## `EuvButton` Props\n\n");
    for _ in 0..8 {
        md.push_str(filler);
    }
    md.push_str("## Bottom Second Last\n\n");
    md.push_str("Short section near bottom.\n\n");
    md.push_str("## Final Tail Section\n\n");
    md.push_str("Tail closing notes.\n");
    let toc: Vec<DocTocItem> = vec![
        DocTocItem::new(2, "intro-section".to_string(), "Intro Section".to_string()),
        DocTocItem::new(
            2,
            "euvbutton-props".to_string(),
            "EuvButton Props".to_string(),
        ),
        DocTocItem::new(
            2,
            "bottom-second-last".to_string(),
            "Bottom Second Last".to_string(),
        ),
        DocTocItem::new(
            2,
            "final-tail-section".to_string(),
            "Final Tail Section".to_string(),
        ),
    ];
    let mut page_arch: DocPage = DocPage::new(
        "/guide/arch".to_string(),
        "Architecture".to_string(),
        0,
        "Architecture".to_string(),
        "Guide".to_string(),
        Vec::new(),
        toc,
    );
    page_arch.set_markdown_body(md);
    let page_home: DocPage = DocPage::new(
        "/".to_string(),
        "Home".to_string(),
        0,
        "Home".to_string(),
        "Home".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let page_intro: DocPage = DocPage::new(
        "/guide/intro".to_string(),
        "Intro".to_string(),
        1,
        "Intro".to_string(),
        "Guide".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let site: DocSite = DocSite::new(
        "Euv Docs".to_string(),
        "Docs".to_string(),
        vec![page_home, page_intro, page_arch],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site.clone(),
        Signal::new("/guide/arch".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = config_spec.clone();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .expect("headless docs toc app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("frame 2");
    let active_row_id: NodeId = state
        .get_catalog_row_nodes()
        .borrow()
        .get("/guide/arch")
        .copied()
        .expect("active catalog row");
    let (active_row_b, active_txt_b): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rb: Rect = tree.node_screen_bounds(active_row_id).unwrap_or_default();
            let tb: Rect = tree
                .children_iter(active_row_id)
                .find_map(|cid: NodeId| {
                    let scene_node: &SceneNode = tree.get_node(cid)?;
                    matches!(scene_node.get_kind(), NodeKind::Text(_))
                        .then(|| tree.node_screen_bounds(cid))
                        .flatten()
                })
                .unwrap_or_default();
            (rb, tb)
        },
        (Rect::default(), Rect::default()),
    );
    let row_cy: f32 = active_row_b.get_y() + active_row_b.get_height() * 0.5;
    let txt_cy: f32 = active_txt_b.get_y() + active_txt_b.get_height() * 0.5;
    assert!(
        (row_cy - txt_cy).abs() <= 0.75,
        "active docs left catalog text cy ({txt_cy}) must vertically center inside row cy ({row_cy}), row={active_row_b:?}, txt={active_txt_b:?}"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let home_row_id: NodeId = state
        .get_catalog_row_nodes()
        .borrow()
        .get("/guide/intro")
        .copied()
        .expect("sibling catalog row");
    let home_row_b: Rect = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(home_row_id).unwrap_or_default(),
        Rect::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            home_row_b.get_x() + home_row_b.get_width() * 0.5,
            home_row_b.get_y() + home_row_b.get_height() * 0.5,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("hover frame");
    let (hov_row_b, hov_txt_b): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rb: Rect = tree.node_screen_bounds(home_row_id).unwrap_or_default();
            let tb: Rect = tree
                .children_iter(home_row_id)
                .find_map(|cid: NodeId| {
                    let target_node: &SceneNode = tree.get_node(cid)?;
                    matches!(target_node.get_kind(), NodeKind::Text(_))
                        .then(|| tree.node_screen_bounds(cid))
                        .flatten()
                })
                .unwrap_or_default();
            (rb, tb)
        },
        (Rect::default(), Rect::default()),
    );
    let hov_row_cy: f32 = hov_row_b.get_y() + hov_row_b.get_height() * 0.5;
    let hov_txt_cy: f32 = hov_txt_b.get_y() + hov_txt_b.get_height() * 0.5;
    assert!(
        (hov_row_cy - hov_txt_cy).abs() <= 0.75,
        "hovered docs left catalog text cy ({hov_txt_cy}) must vertically center inside row cy ({hov_row_cy})"
    );
    for (toc_label, expected_slug) in [
        ("EuvButton Props", "euvbutton-props"),
        ("Bottom Second Last", "bottom-second-last"),
        ("Final Tail Section", "final-tail-section"),
    ] {
        let toc_btn_pt: Point = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| {
                    let mut stack: Vec<NodeId> = vec![root_id];
                    while let Some(nid) = stack.pop() {
                        if let Some(node) = tree.get_node(nid) {
                            if node.style_ref().get_layout().get_display() == Display::None {
                                continue;
                            }
                            if let Some(a11y) = node.a11y_props_ref()
                                && a11y.get_role() == A11yRole::Link
                                && a11y.get_label() == toc_label
                                && let Some(blue_val) = tree.node_screen_bounds(nid)
                                && blue_val.get_x() > 900.0
                            {
                                return Some(Point::new(
                                    blue_val.get_x() + blue_val.get_width() * 0.5,
                                    blue_val.get_y() + blue_val.get_height() * 0.5,
                                ));
                            }
                            stack.extend(tree.children_iter(nid));
                        }
                    }
                    None
                },
                None,
            )
            .expect("right TOC link point");
        let point_coords: PointerEvent =
            PointerEvent::mouse(toc_btn_pt.get_x(), toc_btn_pt.get_y());
        app.dispatch_window_event(WindowEvent::PointerMove(wid, point_coords));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
        let _: FrameStats = app.step_frame().expect("toc click frame");
        assert_eq!(
            state.get_active_toc_slug().get_untracked(),
            expected_slug,
            "clicking right TOC '{toc_label}' must keep '{expected_slug}' active even near page bottom"
        );
    }
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let state_reload: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/guide/arch".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let _: bool = state_reload
        .get_active_toc_slug()
        .set_if_changed("bottom-second-last".to_string());
    let _: bool = state_reload
        .get_pending_anchor_scroll()
        .set_if_changed(Some("bottom-second-last".to_string()));
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app_reload: App = App::new(config_spec).expect("headless reload app");
    let st_reload_m: DocsViewerState = state_reload.clone();
    let _: NodeId = app_reload.mount(move || mount_docs_viewer_with_state(&st_reload_m));
    let _: FrameStats = app_reload.step_frame().expect("reload frame 1");
    state_reload.sync_post_layout_positions(app_reload.get_scene());
    let _: FrameStats = app_reload.step_frame().expect("reload frame 2");
    assert_eq!(
        state_reload.get_active_toc_slug().get_untracked(),
        "bottom-second-last",
        "post-layout refresh restore must preserve exact clicked TOC anchor"
    );
    let restored_scroll_y: f32 = app_reload.get_scene().with_read(
        |tree: &SceneTree| {
            let outlet: NodeId = state_reload.get_outlet_root().get();
            tree.children_iter(outlet)
                .filter_map(|cid: NodeId| {
                    let node_entry: &SceneNode = tree.get_node(cid)?;
                    matches!(node_entry.get_kind(), NodeKind::ScrollView)
                        .then(|| node_entry.get_layout_box().get_scroll_offset().get_y())
                })
                .fold(0.0f32, f32::max)
        },
        0.0,
    );
    assert!(
        restored_scroll_y > 50.0,
        "post-layout refresh restore must scroll page down to target heading, got {restored_scroll_y}"
    );
}

#[test]
fn docs_sidebar_last_item_bottom_gap_matches_compact_spacer() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|delta_val: Duration| delta_val.as_nanos())
        .unwrap_or(0);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-docs-sidebar-gap-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(&tmp_dir);
    let _: io::Result<()> = fs::write(
        tmp_dir.join("README.md"),
        "---\nhome: true\ntitle: Home\n---\nWelcome.\n",
    );
    for page_idx in 1..=30_usize {
        let file_name: String = format!("page-{page_idx:02}.md");
        let _: io::Result<()> = fs::write(
            tmp_dir.join(file_name),
            format!(
                "---\ntitle: Guide {page_idx:02}\norder: {page_idx}\n---\n## Topic {page_idx}\n"
            ),
        );
    }
    let site: DocSite = DocSite::load(&tmp_dir).expect("load sidebar gap site");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/page-01".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1440, 600).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless docs app");
    let state_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&state_mount));
    let _: FrameStats = app.step_frame().expect("frame 1");
    let scroll_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let last_row: NodeId = state
                .get_catalog_row_nodes()
                .borrow()
                .get("/page-30")
                .copied()
                .unwrap_or_default();
            let mut cursor: Option<NodeId> = tree.get_node(last_row).and_then(SceneNode::parent_id);
            while let Some(parent_id) = cursor {
                if let Some(parent_node) = tree.get_node(parent_id) {
                    if matches!(parent_node.get_kind(), NodeKind::ScrollView) {
                        return parent_id;
                    }
                    cursor = parent_node.parent_id();
                } else {
                    break;
                }
            }
            NodeId::default()
        },
        NodeId::default(),
    );
    assert_ne!(scroll_id, NodeId::default());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_id, Point::new(0.0, 10_000.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("frame 2");
    let bottom_gap: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let last_row: NodeId = state
                .get_catalog_row_nodes()
                .borrow()
                .get("/page-30")
                .copied()
                .unwrap_or_default();
            let row_bottom: f32 = tree
                .node_screen_bounds(last_row)
                .map(|rect_val: Rect| rect_val.bottom())
                .unwrap_or(0.0);
            600.0 - row_bottom
        },
        0.0,
    );
    assert!(
        (bottom_gap - SIDEBAR_BOTTOM_SPACER_PX).abs() <= 1.0,
        "docs desktop sidebar bottom gap {bottom_gap:.1}px must match SIDEBAR_BOTTOM_SPACER_PX ({SIDEBAR_BOTTOM_SPACER_PX:.1}px)"
    );
}

#[test]
fn docs_pc_persistent_navbar_sticky_toc_and_ultrawide_centered_layout() {
    let long_para: String = "Uncapped GPU layout verification paragraph covering persistent desktop top navigation, sticky right table of contents clearance, and balanced ultrawide centering. ".repeat(14);
    let article_md: String = format!(
        "---\ntitle: Ultrawide Layout Spec\norder: 1\n---\n## Overview\n\n{long_para}\n\n{long_para}\n\n## Architecture\n\n{long_para}\n\n{long_para}\n\n## Rendering\n\n{long_para}\n\n{long_para}\n\n## Verification\n\n{long_para}\n\n{long_para}\n"
    );
    let home_page: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Home\n---\nWelcome.\n");
    let article_page: DocPage = DocPage::parse_markdown("/guide/layout", "Guide", &article_md);
    let site: DocSite = DocSite::new(
        "Euv Docs".to_string(),
        "Docs".to_string(),
        vec![home_page, article_page],
    );
    let viewports: [(u32, u32); 4] = [(1440, 800), (1920, 1080), (2560, 1440), (3840, 2160)];
    for &(vp_w, vp_h) in viewports.iter() {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        UiThemeState::clear_provided();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let state: DocsViewerState = DocsViewerState::new(
            site.clone(),
            Signal::new("/guide/layout".to_string()),
            Signal::new(String::new()),
            tokens,
        );
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(WindowConfig::default().set_size(vp_w, vp_h).clone());
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).expect("headless pc layout app");
        let state_mount: DocsViewerState = state.clone();
        let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&state_mount));
        let _: FrameStats = app.step_frame().expect("frame 1");
        state.sync_post_layout_positions(app.get_scene());
        let _: FrameStats = app.step_frame().expect("frame 2");
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(vp_w as f32 * 0.5, vp_h as f32 * 0.5),
        ));
        for _ in 0..16 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
            let _: FrameStats = app.step_frame().expect("scroll frame");
        }
        let (
            search_btn_bounds,
            toc_bounds_opt,
            wide_row_bounds_opt,
            prose_bounds_opt,
            outlet_bounds,
        ): (Option<Rect>, Option<Rect>, Option<Rect>, Option<Rect>, Rect) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut search_rect: Option<Rect> = None;
                    let mut toc_rect: Option<Rect> = None;
                    let mut wide_row_rect: Option<Rect> = None;
                    let mut prose_rect: Option<Rect> = None;
                    let outlet_rect: Rect = tree
                        .node_screen_bounds(state.get_outlet_root().get())
                        .unwrap_or_default();
                    let mut stack: Vec<NodeId> = vec![root_id];
                    while let Some(nid) = stack.pop() {
                        let Some(node) = tree.get_node(nid) else {
                            continue;
                        };
                        if let Some(a11y) = node.a11y_props_ref()
                            && a11y.get_label() == BTN_SEARCH_A11Y
                            && tree.is_node_visible(nid)
                            && let Some(btn_r) = tree.node_screen_bounds(nid)
                            && btn_r.get_width() > 8.0
                        {
                            search_rect = Some(btn_r);
                        }
                        let ty: f32 = node
                            .style_ref()
                            .get_paint()
                            .get_transform()
                            .get_translate_y();
                        let w_val: f32 = node.get_layout_box().get_bounds().get_width();
                        if (w_val - DOCS_RIGHT_TOC_WIDTH).abs() <= 2.0
                            && ty > 50.0
                            && let Some(sb) = tree.node_screen_bounds(nid)
                        {
                            toc_rect = Some(sb);
                            if let Some(parent_id) = node.parent_id()
                                && let Some(parent_sb) = tree.node_screen_bounds(parent_id)
                            {
                                wide_row_rect = Some(parent_sb);
                                if let Some(article_id) = tree.children_iter(parent_id).next() {
                                    prose_rect = tree.node_screen_bounds(article_id);
                                }
                            }
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                    (
                        search_rect,
                        toc_rect,
                        wide_row_rect,
                        prose_rect,
                        outlet_rect,
                    )
                },
                (None, None, None, None, Rect::default()),
            );
        let nav_btn: Rect =
            search_btn_bounds.expect("desktop topbar search trigger must remain visible");
        assert!(
            nav_btn.get_y() >= 0.0 && nav_btn.bottom() <= SHELL_DESKTOP_HEADER_HEIGHT + 2.0,
            "PC navbar at {vp_w}x{vp_h} must stay persistently pinned at top after scroll, search button={nav_btn:?}"
        );
        let toc_rect: Rect = toc_bounds_opt.expect("sticky right TOC must be pinned during scroll");
        let min_toc_top: f32 = SHELL_DESKTOP_HEADER_HEIGHT + DOCS_STICKY_TOC_TOP_GAP - 2.0;
        assert!(
            toc_rect.get_y() >= min_toc_top && toc_rect.bottom() <= vp_h as f32 + 2.0,
            "PC sticky TOC at {vp_w}x{vp_h} must stay below navbar (>= {min_toc_top:.1}) and inside viewport, got {toc_rect:?}"
        );
        if vp_w >= 1920 {
            let wide_row: Rect = wide_row_bounds_opt.expect("wide article row bounds");
            let prose_col: Rect = prose_bounds_opt.expect("article prose column bounds");
            assert!(
                wide_row.get_width() <= DOCS_WIDE_CONTENT_MAX_WIDTH + 2.0,
                "wide/ultrawide article+TOC row width ({:.1}) at {vp_w}x{vp_h} must cap at DOCS_WIDE_CONTENT_MAX_WIDTH ({DOCS_WIDE_CONTENT_MAX_WIDTH:.1})",
                wide_row.get_width()
            );
            assert!(
                prose_col.get_width() <= DOCS_ARTICLE_PROSE_MAX_WIDTH + 2.0,
                "wide/ultrawide prose column width ({:.1}) at {vp_w}x{vp_h} must cap at DOCS_ARTICLE_PROSE_MAX_WIDTH ({DOCS_ARTICLE_PROSE_MAX_WIDTH:.1})",
                prose_col.get_width()
            );
            let left_gutter: f32 = wide_row.get_x() - outlet_bounds.get_x();
            let right_gutter: f32 = (outlet_bounds.get_x() + outlet_bounds.get_width())
                - (wide_row.get_x() + wide_row.get_width());
            assert!(
                left_gutter > 100.0
                    && right_gutter > 100.0
                    && (left_gutter - right_gutter).abs() <= 4.0,
                "wide/ultrawide content at {vp_w}x{vp_h} must center symmetrically in outlet: left={left_gutter:.1}, right={right_gutter:.1}, row={wide_row:?}, outlet={outlet_bounds:?}"
            );
        }
    }
}

#[test]
fn docs_static_html_generator_pc_layout_sticky_toc_logo_and_unified_link_hover() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|delta_val: Duration| delta_val.as_nanos())
        .unwrap_or(0);
    let src_dir: PathBuf = env::temp_dir().join(format!("euv-docs-static-pc-src-{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv-docs-static-pc-out-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(&src_dir);
    let _: io::Result<()> = fs::write(
        src_dir.join("README.md"),
        "---\ntitle: Static PC Layout\n---\n## Unified Links\n\nRead [完整超链接统一高亮测试](https://example.com/unified) and ==连续高亮标记== today.\n\n## Sticky TOC\n\nSection body.\n",
    );
    let _: GeneratedSiteReport =
        build_docs_bundle(&src_dir, &out_dir, &DocsBuildOptions::default())
            .expect("build static docs");
    let html: String = fs::read_to_string(out_dir.join("index.html")).expect("read index html");
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    assert!(html.contains(".topbar{position:sticky;top:0;"));
    assert!(html.contains(".brand{display:inline-flex;align-items:center;justify-content:center;gap:10px;min-height:40px;padding:6px 10px;"));
    assert!(!html.contains("\n.brand:hover{"));
    assert!(!html.contains("\n.btn:hover{"));
    assert!(
        html.contains("@media(max-width:959px){.brand:hover,.btn:hover{background:var(--muted)}}")
    );
    assert!(html.contains(".brand:active{background:"));
    assert!(html.contains("function revealChrome()"));
    assert!(html.contains("window.addEventListener('hashchange'"));
    assert!(html.contains("window.addEventListener('popstate'"));
    assert!(html.contains("window.addEventListener('pageshow'"));
    assert!(html.contains("@media(max-width:899px),(max-height:539px){html,body,*{scrollbar-width:none;-ms-overflow-style:none}"));
    assert!(html.contains(".shell{max-width:1440px;margin:0 auto;display:grid;"));
    assert!(html.contains(
        ".content{min-width:0;padding:28px 36px 56px;max-width:820px;width:100%;margin:0 auto;"
    ));
    assert!(html.contains(".toc{align-self:start;position:sticky;top:72px;max-height:calc(100vh - 88px);overflow-y:auto;"));
    assert!(html.contains(".content a:not(.anchor):not(.pager-card):hover{background:color-mix(in srgb,var(--link) 12%,transparent)}"));
    assert!(html.contains("<a href=\"https://example.com/unified\" target=\"_blank\" rel=\"noopener noreferrer\">完整超链接统一高亮测试</a>"));
    assert!(html.contains("<mark>连续高亮标记</mark>"));
}

#[test]
fn docs_footer_hyperlink_hover_highlights_whole_link_uniformly() {
    ReactiveRuntime::reset();
    let mut site: DocSite = DocSite::new("vshengbro".to_string(), "docs".to_string(), Vec::new());
    site.set_footer("MIT 许可".to_string());
    let icp: DocFooterItem = DocFooterItem::new(
        "皖ICP备2026006804号".to_string(),
        "https://beian.miit.gov.cn/".to_string(),
        String::new(),
        String::new(),
    );
    site.set_footer_items(vec![icp]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1200, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless footer hover app");
    let footer_root: NodeId = app.mount(move || DocsViewerState::mount_footer(&site, tokens));
    let _: FrameStats = app.step_frame().expect("initial footer frame");
    let (link_node, link_bounds): (NodeId, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![footer_root];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_role() == A11yRole::Link
                        && a11y.get_label().contains("皖ICP备2026006804号")
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                    {
                        return (nid, bounds);
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            (NodeId::default(), Rect::default())
        },
        (NodeId::default(), Rect::default()),
    );
    assert_ne!(link_node, NodeId::default());
    assert!(link_bounds.get_width() > 60.0);
    let wid: WindowId = app.get_window_state().get_id();
    let rest_alpha: u8 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(link_node)
                .and_then(|node_entry: &SceneNode| {
                    node_entry.style_ref().get_paint().background_color()
                })
                .map(|color_val: Color| color_val.get_alpha())
                .unwrap_or(0)
        },
        255,
    );
    assert_eq!(
        rest_alpha, 0,
        "footer link must have transparent background at rest"
    );
    for frac in [0.22_f32, 0.78_f32] {
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(
                link_bounds.get_x() + link_bounds.get_width() * frac,
                link_bounds.get_y() + link_bounds.get_height() * 0.5,
            ),
        ));
        let _: FrameStats = app.step_frame().expect("hover footer frame");
        let (hov_alpha, hov_bounds): (u8, Rect) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let alpha_val: u8 = tree
                    .get_node(link_node)
                    .and_then(|node_entry: &SceneNode| {
                        node_entry.style_ref().get_paint().background_color()
                    })
                    .map(|color_val: Color| color_val.get_alpha())
                    .unwrap_or(0);
                let rect_val: Rect = tree.node_screen_bounds(link_node).unwrap_or_default();
                (alpha_val, rect_val)
            },
            (0, Rect::default()),
        );
        assert!(
            hov_alpha > 0,
            "hovering footer link at frac={frac} must highlight the whole link container uniformly"
        );
        assert!(
            (hov_bounds.get_width() - link_bounds.get_width()).abs() <= 0.5,
            "hovering footer link must apply background across entire link width without layout shift"
        );
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(10.0, 10.0),
    ));
    let _: FrameStats = app.step_frame().expect("leave footer frame");
    let leave_alpha: u8 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(link_node)
                .and_then(|node_entry: &SceneNode| {
                    node_entry.style_ref().get_paint().background_color()
                })
                .map(|color_val: Color| color_val.get_alpha())
                .unwrap_or(0)
        },
        255,
    );
    assert_eq!(
        leave_alpha, 0,
        "moving pointer off footer link must clear hover background"
    );
}

#[test]
fn wasm_docs_route_switch_always_reveals_hidden_top_and_bottom_nav_chrome() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|delta_val: Duration| delta_val.as_nanos())
        .unwrap_or(0);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-docs-route-reveal-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(&tmp_dir);
    let long_para: String = "Detailed cross-platform native Rust rendering architecture paragraph explaining layout, paint, GPU submission, and mobile scroll chrome behavior. ".repeat(6);
    let mut long_md: String = String::from("---\ntitle: Guide\norder: 1\n---\n# Guide\n\n");
    for idx in 0..16usize {
        long_md.push_str(&format!("## Section {idx}\n\n{long_para}\n\n"));
    }
    let _: io::Result<()> = fs::write(
        tmp_dir.join("README.md"),
        "---\nhome: true\ntitle: Home\nsite:\n  title: Euv Docs\n---\nWelcome to Euv Docs.\n",
    );
    let _: io::Result<()> = fs::write(tmp_dir.join("guide.md"), &long_md);
    let _: io::Result<()> = fs::write(
        tmp_dir.join("api.md"),
        long_md.replacen("title: Guide", "title: API", 1),
    );
    let site: DocSite = DocSite::load(&tmp_dir).expect("load docs route reveal site");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut app: App = App::with_platform(
        cfg,
        Box::new(HeadlessPlatform::emulating(
            PlatformKind::Web,
            1.0,
            SafeAreaInsets::default(),
        )),
    )
    .expect("headless docs mobile app");
    let wid: WindowId = app.get_window_state().get_id();
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame 1");
    let _: FrameStats = app.step_frame().expect("frame 2");
    fn inspect_docs_chrome(app_ref: &App) -> (bool, bool) {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut top_vis: bool = false;
                let mut bot_vis: bool = false;
                for (idx, n) in tree.get_nodes().iter().enumerate() {
                    if !n.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    let lay: LayoutStyle = n.style_ref().get_layout();
                    let paint: PaintStyle = n.style_ref().get_paint();
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() == Display::Flex
                        && paint.get_pointer_events() == PointerEvents::Auto
                        && paint.get_opacity() > 0.5
                        && tree.is_node_visible(nid)
                        && tree.node_screen_bounds(nid).is_some_and(|b: Rect| {
                            b.get_y() <= 1.0
                                && b.get_height() >= MOBILE_HEADER_HEIGHT - 1.0
                                && b.get_height() <= 120.0
                        })
                    {
                        top_vis = true;
                    }
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_position() == Position::Fixed
                        && lay.get_display() == Display::Flex
                        && paint.get_pointer_events() == PointerEvents::Auto
                        && paint.get_opacity() > 0.5
                        && tree.is_node_visible(nid)
                        && tree
                            .node_screen_bounds(nid)
                            .is_some_and(|b: Rect| b.get_y() > 500.0 && b.get_height() >= 48.0)
                    {
                        bot_vis = true;
                    }
                }
                (top_vis, bot_vis)
            },
            (false, false),
        )
    }
    assert_eq!(inspect_docs_chrome(&app), (true, false));
    let _: bool = state
        .get_active_route()
        .set_if_changed("/guide".to_string());
    let _: FrameStats = app.step_frame().expect("guide 1");
    let _: FrameStats = app.step_frame().expect("guide 2");
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..5usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
        let _: FrameStats = app.step_frame().expect("scroll down");
    }
    assert_eq!(
        inspect_docs_chrome(&app),
        (false, false),
        "scrolling down long docs guide page must auto-hide mobile top chrome with no bottom nav"
    );
    let _: bool = state.get_active_route().set_if_changed("/".to_string());
    let _: FrameStats = app.step_frame().expect("return home 1");
    let _: FrameStats = app.step_frame().expect("return home 2");
    assert_eq!(
        inspect_docs_chrome(&app),
        (true, false),
        "switching back to Docs Home must reveal top navbar with zero mobile bottom nav"
    );
    let _: bool = state.get_active_route().set_if_changed("/api".to_string());
    let _: FrameStats = app.step_frame().expect("api 1");
    let _: FrameStats = app.step_frame().expect("api 2");
    for _ in 0..5usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
        let _: FrameStats = app.step_frame().expect("scroll down api");
    }
    assert_eq!(inspect_docs_chrome(&app), (false, false));
    let _: String = DocsViewerState::apply_history_navigation(&mut app, &state, "#/", "/");
    let _: FrameStats = app.step_frame().expect("history nav 1");
    let _: FrameStats = app.step_frame().expect("history nav 2");
    assert_eq!(
        inspect_docs_chrome(&app),
        (true, false),
        "browser history/hashchange navigation in Docs must reveal top navbar with zero mobile bottom nav"
    );
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn docs_hover_invariance_css_and_toc_scroll_chain_consistency() {
    assert!(
        !HTML_STYLES_AND_HEAD_END
            .contains(".nav-link:hover{background:var(--muted);color:var(--fg)")
    );
    assert!(!HTML_STYLES_AND_HEAD_END.contains(".pager-card:hover{border-color:"));
    assert!(!HTML_STYLES_AND_HEAD_END.contains(".toc a:hover{color:var(--fg)"));
    assert!(HTML_STYLES_AND_HEAD_END.contains(".nav-link:hover{background:var(--muted);"));
    assert!(HTML_STYLES_AND_HEAD_END.contains(".pager-card:hover{background:var(--muted);"));
    assert!(HTML_STYLES_AND_HEAD_END.contains(".toc a:hover{background:var(--muted);"));
    assert!(HTML_STYLES_AND_HEAD_END.contains("--radius-sm:4px;--radius-md:6px;"));
    assert!(HTML_STYLES_AND_HEAD_END.contains("--toolbar-hover:"));
    assert!(HTML_STYLES_AND_HEAD_END.contains(
        ".code-head{display:flex;justify-content:space-between;align-items:center;gap:8px;padding:8px 12px;background:var(--muted);border-bottom:1px solid var(--border);font-size:12px;font-weight:600;color:var(--fg)}"
    ));
    assert!(HTML_STYLES_AND_HEAD_END.contains(
        ".copy-btn{display:inline-flex;align-items:center;justify-content:center;height:30px;padding:0 8px;border:1px solid var(--border);background:var(--card);color:var(--fg);border-radius:var(--radius-sm);font-size:11px;font-weight:600;box-shadow:var(--shadow);cursor:pointer}"
    ));
    assert!(HTML_STYLES_AND_HEAD_END.contains(".copy-btn:hover{background:var(--toolbar-hover)}"));
    ReactiveRuntime::reset();
    let tmp_dir: PathBuf = env::temp_dir().join("euv_docs_hover_toc_consistency_test");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let _: io::Result<()> = fs::create_dir_all(&tmp_dir);
    let _: io::Result<()> = fs::write(
        tmp_dir.join("index.md"),
        "---\ntitle: Guide\nsite:\n  title: Euv Docs\n---\n\n## Overview\n\nBody paragraph.\n\n## Very Long Heading Title That Wraps Across Two Lines Inside Narrow Right TOC\n\nMore details.\n",
    );
    let site: DocSite = DocSite::load(&tmp_dir).expect("load docs consistency site");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("docs viewer app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame 1");
    let _: FrameStats = app.step_frame().expect("frame 2");
    let toc_scroll_traps: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut trapped: bool = false;
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if node.style_ref().get_layout().get_overflow() == Overflow::Scroll
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                        && bounds.get_x() > 900.0
                        && node.style_ref().paint_ref().get_stop_scroll_propagation()
                    {
                        trapped = true;
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            trapped
        },
        true,
    );
    assert!(!toc_scroll_traps);
    ReactiveRuntime::reset();
}

#[test]
fn docs_home_hides_sidebar_projects_scope_sidebar_and_topbar_directory_page_shows_full_tree() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|delta_val: Duration| delta_val.as_nanos())
        .unwrap_or(0);
    let src_dir: PathBuf = env::temp_dir().join(format!("euv-docs-proj-scope-src-{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv-docs-proj-scope-out-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("alpha"));
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("beta"));
    let _: io::Result<()> = fs::write(
        src_dir.join("README.md"),
        "---\nhome: true\ntitle: Hub Home\nsite:\n  title: Euv Hub\n---\nWelcome to Hub.\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("alpha/README.md"),
        "---\ntitle: Alpha Project\norder: 1\n---\n# Alpha Overview\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("alpha/guide.md"),
        "---\ntitle: Alpha Guide\norder: 2\n---\n# Alpha Guide\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("beta/README.md"),
        "---\ntitle: Beta Project\norder: 1\n---\n# Beta Overview\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("beta/api.md"),
        "---\ntitle: Beta API\norder: 2\n---\n# Beta API\n",
    );
    let site: DocSite = DocSite::load(&src_dir).expect("load multi-project site");
    let _: GeneratedSiteReport =
        build_docs_bundle(&src_dir, &out_dir, &DocsBuildOptions::default())
            .expect("build static multi-project docs");
    let home_html: String = fs::read_to_string(out_dir.join("index.html")).expect("home html");
    let dir_html: String = fs::read_to_string(out_dir.join("directory.html")).expect("dir html");
    let alpha_html: String =
        fs::read_to_string(out_dir.join("alpha/guide.html")).expect("alpha guide html");
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    assert!(home_html.contains("class=\"shell no-sidebar\""));
    assert!(!home_html.contains("<aside id=\"euv-sidebar\""));
    assert!(home_html.contains("aria-label=\"Open full documentation directory\""));
    assert!(home_html.contains("},1800);"));
    assert!(dir_html.contains("Alpha Project"));
    assert!(dir_html.contains("Beta Project"));
    assert!(dir_html.contains("Alpha Guide"));
    assert!(dir_html.contains("Beta API"));
    assert!(alpha_html.contains("<aside id=\"euv-sidebar\""));
    assert!(alpha_html.contains("Alpha Guide"));
    assert!(!alpha_html.contains(">Beta API</a>"));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    assert!(state.is_sidebar_hidden_route("/"));
    assert!(state.is_sidebar_hidden_route(DOCS_DIRECTORY_ROUTE));
    assert!(!state.is_sidebar_hidden_route("/alpha/guide"));
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 900).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless docs app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("home frame");
    assert!(state.get_catalog_row_nodes().borrow().is_empty());
    let dir_btn: Point =
        find_visible_a11y_point(&app, BTN_DIRECTORY_A11Y).expect("topbar directory button");
    click_point_headless(&mut app, dir_btn);
    for _ in 0..24usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("settle directory route");
    }
    assert_eq!(
        state.get_active_route().get_untracked(),
        DOCS_DIRECTORY_ROUTE
    );
    assert!(state.get_catalog_row_nodes().borrow().is_empty());
    assert!(find_visible_a11y_point(&app, "Alpha Guide").is_some());
    let beta_api_pt: Point =
        find_visible_a11y_point(&app, "Beta API").expect("beta api link on directory page");
    assert!(beta_api_pt.get_x() > 0.0);
    click_point_headless(&mut app, beta_api_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/beta/api");
    let _: FrameStats = app.step_frame().expect("beta frame");
    assert!(
        state
            .get_catalog_row_nodes()
            .borrow()
            .contains_key("/beta/api")
    );
    assert!(
        !state
            .get_catalog_row_nodes()
            .borrow()
            .contains_key("/alpha/guide")
    );
    let _: bool = state
        .get_active_route()
        .set_if_changed("/alpha/guide".to_string());
    let _: FrameStats = app.step_frame().expect("alpha frame");
    assert!(
        state
            .get_catalog_row_nodes()
            .borrow()
            .contains_key("/alpha/guide")
    );
    assert!(
        !state
            .get_catalog_row_nodes()
            .borrow()
            .contains_key("/beta/api")
    );
    let (norm_dir, _): (String, Option<String>) =
        DocsViewerState::normalize_history_target(state.get_site(), "#/directory", "/");
    assert_eq!(norm_dir, DOCS_DIRECTORY_ROUTE);
}

#[test]
fn docs_catalog_sha_copy_auto_resets_and_topbar_controls_share_outline_surface() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let outline_idle: SurfaceColors = tokens.get_palette().interaction_colors(
        InteractionRole::OutlineSurface,
        false,
        false,
        false,
    );
    let home_page: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Home\n---\nHi\n");
    let site: DocSite = DocSite::new("Euv".to_string(), "Docs".to_string(), vec![home_page]);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let _: bool = state
        .get_catalog_items()
        .set_if_changed(vec![DocsCatalogArtifact::new(
            "euv-demo".to_string(),
            4,
            2048,
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_string(),
            1_735_689_600,
        )]);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 900).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("catalog app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame 0");
    let topbar_surfaces_ok: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut matched: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && [
                        BTN_DIRECTORY_A11Y,
                        BTN_SEARCH_A11Y,
                        BTN_SCHEME_A11Y,
                        BTN_MODE_A11Y,
                    ]
                    .contains(&a11y.get_label().as_str())
                {
                    let bg_ok: bool = node.style_ref().get_paint().background_color()
                        == Some(outline_idle.get_bg());
                    let border_ok: bool = node.style_ref().get_paint().get_border().get_color()
                        == outline_idle.get_border();
                    if bg_ok && border_ok {
                        matched += 1;
                    }
                }
            }
            matched >= 4
        },
        false,
    );
    assert!(topbar_surfaces_ok);
    let sha_toggle_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if let NodeKind::Text(txt) = node.get_kind()
                            && txt.as_str() == "SHA-256"
                            && let Some(bounds) = tree.node_screen_bounds(nid)
                        {
                            return Some(Point::new(
                                bounds.get_x() + bounds.get_width() * 0.5,
                                bounds.get_y() + bounds.get_height() * 0.5,
                            ));
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                None
            },
            None,
        )
        .expect("sha collapsible trigger");
    click_point_headless(&mut app, sha_toggle_pt);
    let copy_pt: Point =
        find_visible_a11y_point(&app, DOCS_CATALOG_SHA_COPY).expect("copy sha button");
    click_point_headless(&mut app, copy_pt);
    let texts_copied: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        texts_copied
            .iter()
            .any(|label: &String| label.as_str() == DOCS_CATALOG_SHA_COPIED)
    );
    for _ in 0..120usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("advance sha reset");
    }
    let texts_restored: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        texts_restored
            .iter()
            .any(|label: &String| label.as_str() == DOCS_CATALOG_SHA_COPY)
    );
    assert!(
        !texts_restored
            .iter()
            .any(|label: &String| label.as_str() == DOCS_CATALOG_SHA_COPIED)
    );
}

#[test]
fn docs_directory_locales_clean_urls_and_initial_route_cover_all_branches() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed: Duration| elapsed.as_nanos())
        .unwrap_or(0);
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_clean_dir_src_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_clean_dir_out_{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("gamma/sub"));
    let _: io::Result<()> = fs::write(
        src_dir.join("README.md"),
        "---\ntitle: Clean Home\n---\n# Home\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("standalone.md"),
        "---\ntitle: Standalone Doc\n---\n# Standalone\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("gamma/sub/topic.md"),
        "---\ntitle: Gamma Topic\n---\n# Gamma Topic\n",
    );
    let base_site: DocSite = DocSite::load(&src_dir).expect("load clean url site");
    let mut build_opts: DocsBuildOptions = DocsBuildOptions::default();
    let _: &mut DocsBuildOptions = build_opts.set_clean_urls(true);
    let _: GeneratedSiteReport =
        build_docs_bundle(&src_dir, &out_dir, &build_opts).expect("build clean url docs");
    let clean_dir_html: String =
        fs::read_to_string(out_dir.join("directory/index.html")).expect("clean directory html");
    let clean_home_html: String =
        fs::read_to_string(out_dir.join("index.html")).expect("clean home html");
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    assert!(clean_dir_html.contains("Gamma Topic"));
    assert!(clean_dir_html.contains("Standalone Doc"));
    assert!(clean_home_html.contains("href=\"/directory/\""));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    for (lang_code, expected_btn, expected_title) in [
        ("zh-CN", DOCS_DIR_BTN_ZH, DOCS_DIR_TITLE_ZH),
        ("en-US", DOCS_DIR_BTN_EN, DOCS_DIR_TITLE_EN),
        ("ja-JP", DOCS_DIR_BTN_JA, DOCS_DIR_TITLE_JA),
        ("ko-KR", DOCS_DIR_BTN_KO, DOCS_DIR_TITLE_KO),
    ] {
        let mut site: DocSite = base_site.clone();
        site.set_lang(lang_code.to_string());
        let viewer_state: DocsViewerState = DocsViewerState::new(
            site,
            Signal::new(DOCS_DIRECTORY_ROUTE.to_string()),
            Signal::new(String::new()),
            tokens,
        );
        assert_eq!(viewer_state.directory_button_label(), expected_btn);
        assert_eq!(viewer_state.directory_page_title(), expected_title);
        assert!(!viewer_state.directory_page_subtitle().is_empty());
        assert!(!viewer_state.directory_search_placeholder().is_empty());
        let meta_labels: [&'static str; 4] = viewer_state.directory_meta_labels();
        assert!(meta_labels.iter().all(|item: &&str| !item.is_empty()));
        assert_eq!(
            viewer_state.breadcrumb_for_route(DOCS_DIRECTORY_ROUTE),
            expected_title
        );
        assert!(viewer_state.project_scoped_catalog_nodes("/").is_empty());
        assert_eq!(
            viewer_state.get_active_route().get_untracked(),
            DOCS_DIRECTORY_ROUTE
        );
    }
}

#[test]
fn docs_no_toc_caps_content_and_blocks_auto_expand_vertically_with_horizontal_scroll() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let long_code_line: String = "pub const HYPERLANE_SERVER_CONFIG_ENDPOINT_DEFAULT: &str = \"https://docs.devhub.vip/hyperlane/configuration/server-runtime-tuning-and-http2-keepalive-pipeline?enable_tls=true&max_concurrent_streams=4096&keepalive_timeout_ms=60000&compression=zstd_brotli_gzip&zero_copy_sendfile=true\";".to_string();
    let mut table_rows: String = String::from(
        "| Option Key | Runtime Subsystem | Default Value | Minimum | Maximum | Hot Reload | Persistence | Notes |\n| :--- | :--- | :--- | ---: | ---: | :--- | :--- | :--- |\n",
    );
    for idx in 1..=14_usize {
        table_rows.push_str(&format!(
            "| hyperlane.runtime.worker_pool_lane_{idx:02} | AsyncExecutorPipeline | {idx}000ms | 10ms | 60000ms | Enabled | ConfigYaml | Dedicated high-throughput keepalive pipeline setting for lane {idx:02} |\n"
        ));
    }
    let no_toc_md: String = format!(
        "---\ntitle: Hyperlane Runtime Configuration\n---\n\n```rust\n{long_code_line}\nlet workers: usize = 16;\nlet backlog: usize = 4096;\nlet timeout_ms: u64 = 30000;\n```\n\n{table_rows}\n```mermaid\ngraph LR\n    A[Client Ingress Gateway] --> B[TLS Termination Proxy]\n    B --> C[HTTP2 Multiplexer]\n    C --> D[Hyperlane Router Core]\n    D --> E[Middleware Auth Filter]\n    E --> F[Async Worker Pool]\n    F --> G[Upstream Database Pool]\n    G --> H[Observability Metrics Sink]\n```\n\n$$\n\\sum_{{k=1}}^{{N}} \\frac{{\\alpha_k \\cdot \\beta_k + \\gamma_k \\cdot \\delta_k}}{{\\sqrt{{\\lambda_k^2 + \\mu_k^2 + \\nu_k^2 + \\omega_k^2}}}} = \\int_{{0}}^{{\\infty}} e^{{-s t}} \\cdot \\left( \\mathcal{{F}}(t) + \\mathcal{{G}}(t) + \\mathcal{{H}}(t) \\right) dt\n$$\n"
    );
    let no_toc_page: DocPage =
        DocPage::parse_markdown("/hyperlane/config", "Hyperlane", &no_toc_md);
    assert!(no_toc_page.get_toc().is_empty());
    let site: DocSite = DocSite::new(
        "Docs Hub".to_string(),
        "docs".to_string(),
        vec![no_toc_page],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/hyperlane/config".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless no-toc docs app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("initial frame");
    let _: FrameStats = app.step_frame().expect("settled frame");
    let (outlet_bounds, h_scroll_list): (Rect, Vec<(NodeId, Rect, f32, f32)>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let outlet_id: NodeId = state.get_outlet_root().get();
                let outlet_r: Rect = tree.node_screen_bounds(outlet_id).unwrap_or_default();
                let mut found: Vec<(NodeId, Rect, f32, f32)> = Vec::new();
                let mut stack: Vec<NodeId> = vec![outlet_id];
                while let Some(nid) = stack.pop() {
                    let Some(node) = tree.get_node(nid) else {
                        continue;
                    };
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if matches!(node.get_kind(), NodeKind::ScrollView) {
                        let lb: LayoutBox = node.get_layout_box();
                        let max_x: f32 = (lb.get_content_size().get_width()
                            - lb.get_content_bounds().get_width())
                        .max(0.0);
                        let max_y: f32 = (lb.get_content_size().get_height()
                            - lb.get_content_bounds().get_height())
                        .max(0.0);
                        if max_x > 24.0
                            && let Some(sb) = tree.node_screen_bounds(nid)
                            && sb.get_width() > 200.0
                        {
                            found.push((nid, sb, max_x, max_y));
                        }
                    }
                    stack.extend(tree.children_iter(nid));
                }
                (outlet_r, found)
            },
            (Rect::default(), Vec::new()),
        );
    assert!(
        h_scroll_list.len() >= 3,
        "code block, table, and diagram/math must expose horizontal overflow scroll views (found={})",
        h_scroll_list.len()
    );
    let widest_block_w: f32 = h_scroll_list
        .iter()
        .map(|(_, rect, _, _): &(NodeId, Rect, f32, f32)| rect.get_width())
        .fold(0.0_f32, f32::max);
    assert!(
        widest_block_w <= DOCS_ARTICLE_PROSE_MAX_WIDTH + 2.0,
        "page without right TOC must keep blocks inside the {DOCS_ARTICLE_PROSE_MAX_WIDTH:.1}px prose cap (got {widest_block_w:.1}px, outlet={outlet_bounds:?})"
    );
    let mut two_d_scroll_target: Option<(NodeId, Rect)> = None;
    for (nid, rect, max_x, max_y) in h_scroll_list.iter() {
        if *max_x > 24.0 && *max_y > 24.0 && two_d_scroll_target.is_none() {
            two_d_scroll_target = Some((*nid, *rect));
        }
        let right_margin: f32 = outlet_bounds.right() - rect.right();
        let left_margin: f32 = rect.get_x() - outlet_bounds.get_x();
        assert!(
            right_margin >= SPACE_MD - 1.0 && left_margin >= SPACE_MD - 1.0,
            "capped 2D no-TOC block must preserve consistent left/right padding (left={left_margin:.1}, right={right_margin:.1})"
        );
    }
    let (two_d_scroll_id, two_d_rect): (NodeId, Rect) = two_d_scroll_target.unwrap_or_else(|| {
        panic!("tall and wide docs table block must expose simultaneous vertical and horizontal scrolling (list={h_scroll_list:?})")
    });
    let (code_scroll_id, code_rect, _, _): (NodeId, Rect, f32, f32) = h_scroll_list
        .iter()
        .copied()
        .min_by(
            |a: &(NodeId, Rect, f32, f32), b: &(NodeId, Rect, f32, f32)| {
                a.1.get_y().total_cmp(&b.1.get_y())
            },
        )
        .expect("topmost horizontal scroll block");
    let hover_pt: Point = Point::new(
        code_rect.get_x() + code_rect.get_width() * 0.5,
        code_rect.get_y() + (code_rect.get_height() * 0.5).min(36.0),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(hover_pt.get_x(), hover_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(96.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("horizontal scroll frame");
    let scrolled_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(code_scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_x())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        scrolled_x > 30.0,
        "horizontal wheel over docs code block must scroll horizontally (got {scrolled_x:.1})"
    );
    let table_probe_y: f32 = (two_d_rect.get_y() + 40.0).min(780.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            two_d_rect.get_x() + two_d_rect.get_width() * 0.5,
            table_probe_y,
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(96.0, 0.0)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 96.0)));
    let _: FrameStats = app.step_frame().expect("table 2d scroll frame");
    let (table_scrolled_x, table_scrolled_y): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(two_d_scroll_id)
                .map(|n: &SceneNode| {
                    let off: Point = n.get_layout_box().get_scroll_offset();
                    (off.get_x(), off.get_y())
                })
                .unwrap_or((0.0, 0.0))
        },
        (0.0, 0.0),
    );
    assert!(
        table_scrolled_x > 30.0 && table_scrolled_y > 30.0,
        "wheel over tall wide docs table must scroll both horizontally and vertically (got x={table_scrolled_x:.1}, y={table_scrolled_y:.1})"
    );
    let thumb_y: f32 = code_rect.bottom() - 5.0;
    let thumb_start_x: f32 = code_rect.get_x() + 28.0;
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(code_scroll_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("reset scroll frame");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(thumb_start_x, thumb_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(thumb_start_x + 140.0, thumb_y),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(thumb_start_x + 140.0, thumb_y),
    ));
    let _: FrameStats = app.step_frame().expect("thumb drag frame");
    let dragged_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(code_scroll_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_x())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        dragged_x > 25.0,
        "dragging horizontal code scrollbar thumb must scroll code block (got {dragged_x:.1})"
    );
}

#[test]
fn docs_multi_route_sticky_toc_viewport_clamp_section_pagination_home_directory_and_lazy_search() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed: Duration| elapsed.as_nanos())
        .unwrap_or(0);
    let src_dir: PathBuf = env::temp_dir().join(format!("euv_docs_full_ux_src_{stamp}"));
    let out_dir: PathBuf = env::temp_dir().join(format!("euv_docs_full_ux_out_{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("alpha"));
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("beta"));
    let _: io::Result<()> = fs::create_dir_all(src_dir.join("gamma"));
    let _: io::Result<()> = fs::write(
        src_dir.join("README.md"),
        "---\nhome: true\ntitle: Docs Hub\nheroText: Euv Multi-Project Docs\ntagline: Native Rust Documentation Runtime\nactions:\n  - text: Explore Alpha\n    link: /alpha\n    theme: primary\nstats:\n  - label: Crates\n    value: \"9\"\n    icon: \"*\"\nfeatures:\n  - title: Fast ScrollSpy\n    details: Cached O(log H) heading tracking\n    link: /alpha/guide-a\n  - title: GitHub Repository\n    details: Open source monorepo\n    link: https://github.com/euv-dev/euv\n---\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("standalone-note.md"),
        "---\ntitle: Standalone Note\n---\n## Note\n\nStandalone doc.\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("alpha/README.md"),
        "---\ntitle: Alpha Project\norder: 1\n---\n## Alpha Overview\n\nWelcome to Alpha.\n",
    );
    let mut long_body_a: String = String::from("---\ntitle: Alpha Guide A\norder: 2\n---\n");
    let mut long_body_b: String = String::from("---\ntitle: Alpha Guide B\norder: 3\n---\n");
    for sec in 1..=10_usize {
        long_body_a.push_str(&format!(
            "\n## Alpha Section {sec}\n\nParagraph content A{sec} line one.\n\nParagraph content A{sec} line two.\n\nParagraph content A{sec} line three.\n"
        ));
        long_body_b.push_str(&format!(
            "\n## Beta Topic {sec}\n\nParagraph content B{sec} line one.\n\nParagraph content B{sec} line two.\n\nParagraph content B{sec} line three.\n"
        ));
    }
    let _: io::Result<()> = fs::write(src_dir.join("alpha/guide-a.md"), &long_body_a);
    let _: io::Result<()> = fs::write(src_dir.join("alpha/guide-b.md"), &long_body_b);
    let _: io::Result<()> = fs::write(
        src_dir.join("beta/README.md"),
        "---\ntitle: Beta Solo\norder: 2\nindex: false\n---\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("beta/only-page.md"),
        "---\ntitle: Beta Only Page\norder: 1\n---\n## Single Section\n\nOnly page in beta.\n",
    );
    let _: io::Result<()> = fs::write(
        src_dir.join("gamma/README.md"),
        "---\ntitle: Gamma Docs\norder: 3\nindex: false\n---\n",
    );
    for idx in 1..=24_usize {
        let _: io::Result<()> = fs::write(
            src_dir.join(format!("gamma/page-{idx:02}.md")),
            format!(
                "---\ntitle: Gamma Page {idx:02}\norder: {idx}\n---\n## Gamma Heading {idx}\n\nContent {idx}.\n"
            ),
        );
    }
    let site: DocSite = DocSite::load(&src_dir).expect("load multi-project docs site");
    assert_eq!(site.section_ordered_routes("/"), Vec::<String>::new());
    assert_eq!(
        site.section_ordered_routes(DOCS_DIRECTORY_ROUTE),
        Vec::<String>::new()
    );
    assert_eq!(
        site.section_ordered_routes("/alpha"),
        vec![
            "/alpha".to_string(),
            "/alpha/guide-a".to_string(),
            "/alpha/guide-b".to_string(),
        ]
    );
    assert_eq!(
        site.section_ordered_routes("/beta/only-page"),
        vec!["/beta/only-page".to_string()]
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site.clone(),
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    assert_eq!(state.pager_links_for_route("/"), (None, None));
    assert_eq!(
        state.pager_links_for_route(DOCS_DIRECTORY_ROUTE),
        (None, None)
    );
    assert_eq!(state.pager_links_for_route("/beta/only-page"), (None, None));
    let (alpha_first_prev, alpha_first_next): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route("/alpha");
    assert!(alpha_first_prev.is_none());
    assert_eq!(
        alpha_first_next
            .as_ref()
            .map(|p: &EuvDocPagerLink| p.get_route().as_str()),
        Some("/alpha/guide-a")
    );
    let (alpha_last_prev, alpha_last_next): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route("/alpha/guide-b");
    assert_eq!(
        alpha_last_prev
            .as_ref()
            .map(|p: &EuvDocPagerLink| p.get_route().as_str()),
        Some("/alpha/guide-a")
    );
    assert!(alpha_last_next.is_none());
    let swipe_barriers: Vec<String> = state.swipe_routes_with_section_barriers();
    assert!(swipe_barriers.iter().any(|s: &String| s.is_empty()));
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1280, 760).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless multi-route app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("home frame 1");
    let home_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        home_texts
            .iter()
            .any(|t: &String| t.contains("Euv Multi-Project Docs"))
    );
    assert!(
        home_texts
            .iter()
            .any(|t: &String| t.contains("Alpha Project"))
    );
    assert!(
        !home_texts
            .iter()
            .any(|t: &String| t.contains("euv-docs-catalog-card"))
    );
    let home_alpha_pt: Point =
        find_visible_a11y_point(&app, "Alpha Project").expect("homepage alpha project hub card");
    let home_wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        home_wid,
        PointerEvent::mouse(home_alpha_pt.get_x(), home_alpha_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("hover home project card");
    app.dispatch_window_event(WindowEvent::PointerMove(
        home_wid,
        PointerEvent::mouse(2.0, 2.0),
    ));
    let _: FrameStats = app.step_frame().expect("leave home project card");
    click_point_headless(&mut app, home_alpha_pt);
    let alpha_leaf_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Link && a.get_label() == "Alpha Project"
                    }) && let Some(rect) = tree.node_screen_bounds(nid)
                        && rect.get_width() > 2.0
                        && rect.get_height() > 2.0
                    {
                        return Some(Point::new(
                            rect.get_x() + rect.get_width() * 0.5,
                            rect.get_y() + rect.get_height() * 0.5,
                        ));
                    }
                }
                None
            },
            None,
        )
        .expect("expanded alpha project overview leaf");
    click_point_headless(&mut app, alpha_leaf_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/alpha");
    for _ in 0..16_usize {
        let _: FrameStats = app.step_game_frame(0.025).expect("settle alpha index");
    }
    let child_guide_pt: Point =
        find_visible_a11y_point(&app, "Alpha Guide A").expect("section index child card");
    app.dispatch_window_event(WindowEvent::PointerMove(
        home_wid,
        PointerEvent::mouse(child_guide_pt.get_x(), child_guide_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("hover child card");
    app.dispatch_window_event(WindowEvent::PointerMove(
        home_wid,
        PointerEvent::mouse(2.0, 2.0),
    ));
    let _: FrameStats = app.step_frame().expect("leave child card");
    click_point_headless(&mut app, child_guide_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/alpha/guide-a");
    if let Ok(mut lock_slot) = state.get_toc_click_lock().try_borrow_mut() {
        *lock_slot = Some((
            "/alpha/guide-a".to_string(),
            "alpha-section-1".to_string(),
            0.0,
        ));
    }
    navigate_doc_href_in_state("", &state);
    navigate_doc_href_in_state("#alpha-section-5", &state);
    let _: FrameStats = app.step_frame().expect("anchor scroll frame");
    sync_docs_post_layout_positions(&state, app.get_scene());
    navigate_doc_href_in_state("/alpha/guide-b#beta-topic-4", &state);
    let _: FrameStats = app.step_frame().expect("cross-route anchor frame");
    navigate_doc_href_in_state("/alpha/guide-b#beta-topic-7", &state);
    let _: FrameStats = app.step_frame().expect("same-route anchor frame");
    let sidebar_dir_label: String = format!("← {}", state.directory_page_title());
    if let Some(sb_dir_pt) = find_visible_a11y_point(&app, &sidebar_dir_label) {
        app.dispatch_window_event(WindowEvent::PointerMove(
            home_wid,
            PointerEvent::mouse(sb_dir_pt.get_x(), sb_dir_pt.get_y()),
        ));
        let _: FrameStats = app.step_frame().expect("hover sidebar directory link");
        app.dispatch_window_event(WindowEvent::PointerMove(
            home_wid,
            PointerEvent::mouse(2.0, 2.0),
        ));
        let _: FrameStats = app.step_frame().expect("leave sidebar directory link");
        click_point_headless(&mut app, sb_dir_pt);
        assert_eq!(
            state.get_active_route().get_untracked(),
            DOCS_DIRECTORY_ROUTE
        );
        for _ in 0..16_usize {
            let _: FrameStats = app.step_game_frame(0.025).expect("settle directory page");
        }
        if let Some(dir_alpha_pt) = find_visible_a11y_point(&app, "Alpha Project") {
            app.dispatch_window_event(WindowEvent::PointerMove(
                home_wid,
                PointerEvent::mouse(dir_alpha_pt.get_x(), dir_alpha_pt.get_y()),
            ));
            let _: FrameStats = app.step_frame().expect("hover directory project head");
            app.dispatch_window_event(WindowEvent::PointerMove(
                home_wid,
                PointerEvent::mouse(2.0, 2.0),
            ));
            let _: FrameStats = app.step_frame().expect("leave directory project head");
        }
    }
    for route_target in ["/alpha/guide-a", "/alpha/guide-b", "/alpha/guide-a"] {
        let _: bool = state
            .get_active_route()
            .set_if_changed(route_target.to_string());
        for _ in 0..16_usize {
            let _: FrameStats = app.step_game_frame(0.025).expect("settle route frame");
        }
        let page_scroll_id: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| {
                let outlet_id: NodeId = state.get_outlet_root().get();
                let mut best: Option<(NodeId, f32)> = None;
                let mut stack: Vec<NodeId> = vec![outlet_id];
                while let Some(nid) = stack.pop() {
                    let Some(node) = tree.get_node(nid) else {
                        continue;
                    };
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if matches!(node.get_kind(), NodeKind::ScrollView) {
                        let lb: LayoutBox = node.get_layout_box();
                        let max_y: f32 = (lb.get_content_size().get_height()
                            - lb.get_content_bounds().get_height())
                        .max(0.0);
                        if max_y > 100.0 && best.is_none_or(|(_, bm): (NodeId, f32)| max_y > bm) {
                            best = Some((nid, max_y));
                        }
                    }
                    stack.extend(tree.children_iter(nid));
                }
                best.map(|(nid, _): (NodeId, f32)| nid).unwrap_or_default()
            },
            NodeId::default(),
        );
        assert_ne!(page_scroll_id, NodeId::default());
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(page_scroll_id, Point::new(0.0, 560.0));
            },
            (),
        );
        let _: FrameStats = app.step_frame().expect("scrolled route frame");
        sync_docs_post_layout_positions(&state, app.get_scene());
        let _: FrameStats = app.step_frame().expect("sticky synced frame");
        let toc_rect_opt: Option<Rect> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let outlet_id: NodeId = state.get_outlet_root().get();
                let mut stack: Vec<NodeId> = vec![outlet_id];
                while let Some(nid) = stack.pop() {
                    let Some(node) = tree.get_node(nid) else {
                        continue;
                    };
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    let ty: f32 = node
                        .style_ref()
                        .get_paint()
                        .get_transform()
                        .get_translate_y();
                    let w_val: f32 = node.get_layout_box().get_bounds().get_width();
                    if (w_val - DOCS_RIGHT_TOC_WIDTH).abs() <= 2.0 && ty > 50.0 {
                        return tree.node_screen_bounds(nid);
                    }
                    stack.extend(tree.children_iter(nid));
                }
                None
            },
            None,
        );
        let toc_rect: Rect =
            toc_rect_opt.expect("sticky right TOC must remain sticky after route switch");
        assert!(
            toc_rect.get_y() >= SHELL_DESKTOP_HEADER_HEIGHT - 1.0 && toc_rect.bottom() <= 762.0,
            "sticky right TOC on {route_target} must stay within viewport, got {toc_rect:?}"
        );
    }
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 320, 1.0));
    let _: FrameStats = app.step_frame().expect("short viewport frame");
    sync_docs_post_layout_positions(&state, app.get_scene());
    let _: FrameStats = app.step_frame().expect("short viewport synced frame");
    let short_toc_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let outlet_id: NodeId = state.get_outlet_root().get();
                let mut stack: Vec<NodeId> = vec![outlet_id];
                while let Some(nid) = stack.pop() {
                    let Some(node) = tree.get_node(nid) else {
                        continue;
                    };
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    let w_val: f32 = node.get_layout_box().get_bounds().get_width();
                    if (w_val - DOCS_RIGHT_TOC_WIDTH).abs() <= 2.0
                        && node
                            .style_ref()
                            .get_paint()
                            .get_transform()
                            .get_translate_y()
                            > 50.0
                    {
                        return tree.node_screen_bounds(nid);
                    }
                    stack.extend(tree.children_iter(nid));
                }
                None
            },
            None,
        )
        .expect("short viewport sticky TOC");
    assert!(
        short_toc_rect.get_y() >= SHELL_DESKTOP_HEADER_HEIGHT - 1.0
            && short_toc_rect.bottom() <= 322.0,
        "right TOC must stay clamped inside short 320px viewport, got {short_toc_rect:?}"
    );
    let _: bool = state
        .get_active_route()
        .set_if_changed("/alpha".to_string());
    for _ in 0..16_usize {
        let _: FrameStats = app.step_game_frame(0.025).expect("section index frame");
    }
    let section_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        section_texts
            .iter()
            .any(|t: &String| t.contains("Alpha Guide A"))
    );
    let report: GeneratedSiteReport = DocsBuildOptions::generate_static_docs(&site, &out_dir)
        .expect("generate static site with 28 pages");
    assert!(report.get_page_count() >= 25);
    let search_idx_json: String =
        fs::read_to_string(out_dir.join("search-index.json")).expect("lazy search-index.json");
    assert!(search_idx_json.contains("/alpha/guide-a"));
    let alpha_last_html: String =
        fs::read_to_string(out_dir.join("alpha/guide-b.html")).expect("alpha last static html");
    let beta_only_html: String =
        fs::read_to_string(out_dir.join("beta/only-page.html")).expect("beta solo static html");
    let dir_html: String =
        fs::read_to_string(out_dir.join("directory.html")).expect("directory static html");
    let _: io::Result<()> = fs::remove_dir_all(&src_dir);
    let _: io::Result<()> = fs::remove_dir_all(&out_dir);
    assert!(alpha_last_html.contains(".shell.no-toc .content"));
    assert!(alpha_last_html.contains("100dvh"));
    assert!(alpha_last_html.contains("justify-content:safe center"));
    let pager_start: usize = alpha_last_html
        .find("<nav class=\"pager\"")
        .expect("alpha last pager nav");
    let pager_slice: &str = &alpha_last_html[pager_start..];
    assert!(pager_slice.contains("href=\"/alpha/guide-a/\""));
    assert!(!pager_slice.contains("only-page"));
    assert!(!pager_slice.contains("class=\"pager-next\""));
    assert!(!beta_only_html.contains("class=\"pager\""));
    assert!(dir_html.contains("id=\"euv-dir-filter\""));
}

#[test]
fn docs_no_toc_long_code_block_page_scrolls_vertically() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed: Duration| elapsed.as_nanos())
        .unwrap_or(0);
    let tmp_dir: PathBuf = env::temp_dir().join(format!("euv-docs-no-toc-scroll-{stamp}"));
    let _: io::Result<()> = fs::create_dir_all(tmp_dir.join("essay/public/2026"));
    let _: io::Result<()> = fs::write(
        tmp_dir.join("README.md"),
        "---\nhome: true\ntitle: Home\nsite:\n  title: vshengbro\n---\nWelcome.\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/README.md"),
        "---\ntitle: Essay\norder: 1\n---\n",
    );
    let _: io::Result<()> = fs::write(
        tmp_dir.join("essay/public/README.md"),
        "---\ntitle: Public\norder: 1\n---\n",
    );
    let mut yaml_body: String = String::from(
        "---\ntitle: Hermes Configuration\norder: 6\n---\n\n> The YAML below is a long configuration snapshot.\n\n```yaml\n",
    );
    for idx in 1..=820_usize {
        if idx == 700 {
            yaml_body.push_str("  PATH: \"/usr/local/bin:/opt/homebrew/bin:/very/long/path/segment/one:/very/long/path/segment/two:/very/long/path/segment/three:/very/long/path/segment/four:/very/long/path/segment/five\"\n");
        } else {
            yaml_body.push_str(&format!("  key_{idx:04}: value_{idx:04}\n"));
        }
    }
    yaml_body.push_str("```\n");
    let _: io::Result<()> = fs::write(tmp_dir.join("essay/public/2026/07-12.md"), &yaml_body);
    let site: DocSite = DocSite::load(&tmp_dir).expect("load no-toc code block site");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/essay/public/2026/07-12".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("frame 2");
    let before_views: Vec<(NodeId, Rect, Size, Point)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(NodeId, Rect, Size, Point)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::ScrollView) {
                    let lb: LayoutBox = node.get_layout_box();
                    out.push((
                        nid,
                        tree.node_screen_bounds(nid).unwrap_or_default(),
                        lb.get_content_size(),
                        lb.get_scroll_offset(),
                    ));
                }
            }
            out
        },
        Vec::new(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(720.0, 400.0),
    ));
    for _ in 0..8_usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
        let _: FrameStats = app.step_frame().expect("scroll frame");
    }
    let after_views: Vec<(NodeId, Rect, Size, Point)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(NodeId, Rect, Size, Point)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::ScrollView) {
                    let lb: LayoutBox = node.get_layout_box();
                    out.push((
                        nid,
                        tree.node_screen_bounds(nid).unwrap_or_default(),
                        lb.get_content_size(),
                        lb.get_scroll_offset(),
                    ));
                }
            }
            out
        },
        Vec::new(),
    );
    let max_scrolled_y: f32 = after_views
        .iter()
        .map(|entry: &(NodeId, Rect, Size, Point)| entry.3.get_y())
        .fold(0.0_f32, f32::max);
    assert!(
        max_scrolled_y > 100.0,
        "expected vertical scroll > 100.0 on no-TOC long code block page, got {max_scrolled_y:.2}; before={before_views:?}; after={after_views:?}"
    );
}

#[test]
fn docs_no_toc_long_code_block_scrolls_inside_capped_prose_and_mobile() {
    fn collect_visible_scroll_views(app: &App) -> Vec<(NodeId, Rect, Size, Point)> {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<(NodeId, Rect, Size, Point)> = Vec::new();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::ScrollView)
                    {
                        let lb: LayoutBox = node.get_layout_box();
                        out.push((
                            nid,
                            tree.node_screen_bounds(nid).unwrap_or_default(),
                            lb.get_content_size(),
                            lb.get_scroll_offset(),
                        ));
                    }
                }
                out
            },
            Vec::new(),
        )
    }
    fn max_scroll_y(views: &[(NodeId, Rect, Size, Point)]) -> f32 {
        views
            .iter()
            .map(|entry: &(NodeId, Rect, Size, Point)| entry.3.get_y())
            .fold(0.0_f32, f32::max)
    }
    fn max_scroll_x(views: &[(NodeId, Rect, Size, Point)]) -> f32 {
        views
            .iter()
            .map(|entry: &(NodeId, Rect, Size, Point)| entry.3.get_x())
            .fold(0.0_f32, f32::max)
    }
    fn build_no_toc_site(tag: &str) -> DocSite {
        let tmp_dir: PathBuf = env::temp_dir().join(format!("euv_docs_no_toc_{tag}"));
        let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
        let _: io::Result<()> = fs::create_dir_all(tmp_dir.join("essay/public/2026"));
        let _: io::Result<()> = fs::write(
            tmp_dir.join("README.md"),
            "---\nhome: true\ntitle: Home\nsite:\n  title: vshengbro\n---\nWelcome.\n",
        );
        let _: io::Result<()> = fs::write(
            tmp_dir.join("essay/README.md"),
            "---\ntitle: Essay\norder: 1\n---\n",
        );
        let _: io::Result<()> = fs::write(
            tmp_dir.join("essay/public/README.md"),
            "---\ntitle: Public\norder: 1\n---\n",
        );
        let mut yaml_body: String = String::from(
            "---\ntitle: Hermes Configuration\norder: 6\n---\n\n> Long YAML snapshot without headings.\n\n```yaml\n",
        );
        for idx in 1..=820_usize {
            if idx % 20 == 5 {
                yaml_body.push_str("  PATH: \"/usr/local/bin:/opt/homebrew/bin:/very/long/path/segment/one:/very/long/path/segment/two:/very/long/path/segment/three:/very/long/path/segment/four:/very/long/path/segment/five\"\n");
            } else {
                yaml_body.push_str(&format!("  key_{idx:04}: value_{idx:04}\n"));
            }
        }
        yaml_body.push_str("```\n\n");
        for para_idx in 1..=36_usize {
            yaml_body.push_str(&format!(
                "Follow-up prose paragraph {para_idx:02} providing outer page vertical extent so left and right margin wheel scrolling stays verifiable alongside 2D code block scrolling.\n\n"
            ));
        }
        let _: io::Result<()> = fs::write(tmp_dir.join("essay/public/2026/07-12.md"), &yaml_body);
        let site: DocSite = DocSite::load(&tmp_dir).expect("load no-toc site");
        let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
        site
    }
    ReactiveRuntime::reset();
    let desktop_site: DocSite = build_no_toc_site("desktop_margins_code");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let desktop_state: DocsViewerState = DocsViewerState::new(
        desktop_site,
        Signal::new("/essay/public/2026/07-12".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut desktop_cfg: AppConfig = AppConfig::default();
    desktop_cfg.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = desktop_cfg.set_mode(AppMode::Headless);
    let mut desktop_app: App = App::new(desktop_cfg).expect("headless desktop app");
    let desktop_mount_state: DocsViewerState = desktop_state.clone();
    let _: NodeId = desktop_app.mount(move || mount_docs_viewer_with_state(&desktop_mount_state));
    let _: FrameStats = desktop_app.step_frame().expect("desktop frame 1");
    desktop_state.sync_post_layout_positions(desktop_app.get_scene());
    let _: FrameStats = desktop_app.step_frame().expect("desktop frame 2");
    let desktop_before: Vec<(NodeId, Rect, Size, Point)> =
        collect_visible_scroll_views(&desktop_app);
    let page_scroll_id: NodeId = desktop_before
        .iter()
        .find(|entry: &&(NodeId, Rect, Size, Point)| {
            entry.1.get_width() > 1000.0
                && entry.1.get_height() < 800.0
                && entry.2.get_height() > 1400.0
        })
        .map(|entry: &(NodeId, Rect, Size, Point)| entry.0)
        .unwrap_or_else(|| {
            panic!("desktop outer page ScrollView must report >1400px content height, got {desktop_before:?}")
        });
    let code_scroll_entry: (NodeId, Rect, Size, Point) = desktop_before
        .iter()
        .copied()
        .find(|entry: &(NodeId, Rect, Size, Point)| {
            entry.2.get_height() > 15_000.0
                && entry.1.get_width() <= DOCS_ARTICLE_PROSE_MAX_WIDTH + 2.0
                && entry.1.get_width() > 700.0
                && entry.1.get_height() < 600.0
        })
        .unwrap_or_else(|| {
            panic!("no-TOC code block must expose capped vertical scroll inside desktop prose width, got {desktop_before:?}")
        });
    let has_code_horiz_scroll: bool =
        desktop_before
            .iter()
            .any(|entry: &(NodeId, Rect, Size, Point)| {
                entry.2.get_width() > 1200.0
                    && entry.1.get_width() <= DOCS_ARTICLE_PROSE_MAX_WIDTH + 2.0
                    && entry.1.get_width() > 650.0
            });
    assert!(
        has_code_horiz_scroll,
        "no-TOC code block must also expose horizontal overflow inside capped desktop prose width, got {desktop_before:?}"
    );
    let code_scroll_id: NodeId = code_scroll_entry.0;
    let code_probe_pt: Point = Point::new(
        code_scroll_entry.1.get_x() + code_scroll_entry.1.get_width() * 0.5,
        code_scroll_entry.1.get_y() + code_scroll_entry.1.get_height() * 0.5,
    );
    let scroll_y_for: fn(&App, NodeId) -> f32 = |app_ref: &App, target_id: NodeId| -> f32 {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(target_id)
                    .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                    .unwrap_or(0.0)
            },
            0.0,
        )
    };
    let desktop_wid: WindowId = desktop_app.get_window_state().get_id();
    desktop_app.dispatch_window_event(WindowEvent::PointerMove(
        desktop_wid,
        PointerEvent::mouse(code_probe_pt.get_x(), code_probe_pt.get_y()),
    ));
    for _ in 0..4_usize {
        desktop_app.dispatch_window_event(WindowEvent::Scroll(desktop_wid, Point::new(0.0, 180.0)));
        let _: FrameStats = desktop_app.step_frame().expect("desktop code wheel");
    }
    let after_code_y: f32 = scroll_y_for(&desktop_app, code_scroll_id);
    assert!(
        after_code_y > 300.0,
        "desktop wheel over code block must scroll code block vertically, got {after_code_y:.2}"
    );
    desktop_app.dispatch_window_event(WindowEvent::PointerMove(
        desktop_wid,
        PointerEvent::mouse(290.0, 420.0),
    ));
    for _ in 0..4_usize {
        desktop_app.dispatch_window_event(WindowEvent::Scroll(desktop_wid, Point::new(0.0, 180.0)));
        let _: FrameStats = desktop_app.step_frame().expect("desktop left margin wheel");
    }
    let after_left_margin_y: f32 = scroll_y_for(&desktop_app, page_scroll_id);
    assert!(
        after_left_margin_y > 300.0,
        "desktop wheel over left margin must scroll outer page vertically, got {after_left_margin_y:.2}"
    );
    desktop_app.dispatch_window_event(WindowEvent::PointerMove(
        desktop_wid,
        PointerEvent::mouse(1380.0, 420.0),
    ));
    for _ in 0..4_usize {
        desktop_app.dispatch_window_event(WindowEvent::Scroll(desktop_wid, Point::new(0.0, 180.0)));
        let _: FrameStats = desktop_app
            .step_frame()
            .expect("desktop right margin wheel");
    }
    let after_right_margin_y: f32 = scroll_y_for(&desktop_app, page_scroll_id);
    assert!(
        after_right_margin_y > after_left_margin_y + 300.0,
        "desktop wheel over right margin must keep scrolling outer page vertically: before={after_left_margin_y:.2}, after={after_right_margin_y:.2}"
    );
    desktop_app.dispatch_window_event(WindowEvent::Scroll(desktop_wid, Point::new(0.0, -360.0)));
    let _: FrameStats = desktop_app.step_frame().expect("desktop margin wheel up");
    let after_up_y: f32 = scroll_y_for(&desktop_app, page_scroll_id);
    assert!(
        after_up_y < after_right_margin_y - 100.0,
        "desktop upward wheel over margin must scroll outer page back up: before={after_right_margin_y:.2}, after={after_up_y:.2}"
    );
    desktop_app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_scroll_id, Point::default());
        },
        (),
    );
    let _: FrameStats = desktop_app.step_frame().expect("reset outer scroll");
    desktop_app.dispatch_window_event(WindowEvent::PointerMove(
        desktop_wid,
        PointerEvent::mouse(code_probe_pt.get_x(), code_probe_pt.get_y()),
    ));
    for _ in 0..3_usize {
        desktop_app.dispatch_window_event(WindowEvent::Scroll(desktop_wid, Point::new(160.0, 0.0)));
        let _: FrameStats = desktop_app.step_frame().expect("desktop code horiz wheel");
    }
    let after_horiz_x: f32 = max_scroll_x(&collect_visible_scroll_views(&desktop_app));
    assert!(
        after_horiz_x > 100.0,
        "desktop horizontal wheel over long YAML code block must scroll horizontally, got {after_horiz_x:.2}"
    );
    desktop_app.dispatch_window_event(WindowEvent::Scroll(desktop_wid, Point::new(0.0, -360.0)));
    let _: FrameStats = desktop_app.step_frame().expect("desktop code wheel up");
    let after_code_up_y: f32 = scroll_y_for(&desktop_app, code_scroll_id);
    assert!(
        after_code_up_y < after_code_y - 100.0,
        "desktop upward wheel over code block must scroll back up: before={after_code_y:.2}, after={after_code_up_y:.2}"
    );
    ReactiveRuntime::reset();
    let mobile_site: DocSite = build_no_toc_site("mobile_touch_wheel");
    let mobile_state: DocsViewerState = DocsViewerState::new(
        mobile_site,
        Signal::new("/essay/public/2026/07-12".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut mobile_cfg: AppConfig = AppConfig::default();
    mobile_cfg.set_window(WindowConfig::default().set_size(390, 844).clone());
    let _: &mut AppConfig = mobile_cfg.set_mode(AppMode::Headless);
    let mut mobile_app: App = App::new(mobile_cfg).expect("headless mobile app");
    let mobile_mount_state: DocsViewerState = mobile_state.clone();
    let _: NodeId = mobile_app.mount(move || mount_docs_viewer_with_state(&mobile_mount_state));
    let _: FrameStats = mobile_app.step_frame().expect("mobile frame 1");
    mobile_state.sync_post_layout_positions(mobile_app.get_scene());
    let _: FrameStats = mobile_app.step_frame().expect("mobile frame 2");
    let mobile_before: Vec<(NodeId, Rect, Size, Point)> = collect_visible_scroll_views(&mobile_app);
    let mobile_has_tall_page_scroll: bool =
        mobile_before
            .iter()
            .any(|entry: &(NodeId, Rect, Size, Point)| {
                entry.1.get_height() < 850.0 && entry.2.get_height() > 15_000.0
            });
    assert!(
        mobile_has_tall_page_scroll,
        "mobile outer page ScrollView must report >15000px content height, got {mobile_before:?}"
    );
    let mobile_wid: WindowId = mobile_app.get_window_state().get_id();
    mobile_app.dispatch_window_event(WindowEvent::PointerMove(
        mobile_wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..4_usize {
        mobile_app.dispatch_window_event(WindowEvent::Scroll(mobile_wid, Point::new(0.0, 160.0)));
        let _: FrameStats = mobile_app.step_frame().expect("mobile wheel");
    }
    let mobile_after_wheel_y: f32 = max_scroll_y(&collect_visible_scroll_views(&mobile_app));
    assert!(
        mobile_after_wheel_y > 250.0,
        "mobile wheel over code block must scroll vertically, got {mobile_after_wheel_y:.2}"
    );
    mobile_app.dispatch_window_event(WindowEvent::PointerDown(
        mobile_wid,
        PointerEvent::new(
            7,
            PointerDevice::Touch,
            Point::new(195.0, 560.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    for step in 1..=8_u32 {
        let next_y: f32 = 560.0 - (step as f32) * 35.0;
        mobile_app.dispatch_window_event(WindowEvent::PointerMove(
            mobile_wid,
            PointerEvent::new(
                7,
                PointerDevice::Touch,
                Point::new(195.0, next_y),
                PointerButton::Primary,
                1.0,
                Modifiers::default(),
            ),
        ));
        let _: FrameStats = mobile_app.step_frame().expect("mobile touch drag");
    }
    mobile_app.dispatch_window_event(WindowEvent::PointerUp(
        mobile_wid,
        PointerEvent::new(
            7,
            PointerDevice::Touch,
            Point::new(195.0, 280.0),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let _: FrameStats = mobile_app.step_frame().expect("mobile touch up");
    let mobile_after_touch_y: f32 = max_scroll_y(&collect_visible_scroll_views(&mobile_app));
    assert!(
        mobile_after_touch_y > mobile_after_wheel_y + 100.0,
        "mobile vertical touch drag over code block must scroll vertically: before={mobile_after_wheel_y:.2}, after={mobile_after_touch_y:.2}"
    );
}

#[test]
fn docs_right_toc_row_text_is_vertically_centered_in_idle_hover_and_active_states() {
    ReactiveRuntime::reset();
    let md_body: String = "---\ntitle: 韩国旅行\norder: 3\n---\n\n## 2026.02.16 - 2026.02.19\n\n### 首尔\n\n首尔行程记录。\n\n## 2026.02.19 - 2026.02.22\n\n### 济州岛\n\n济州岛行程记录。\n\n## 2026.04.29 - 2026.05.01\n\n### 釜山\n\n釜山行程记录。\n".to_string();
    let parsed: DocPage = DocPage::parse_markdown("/essay/public/2026/06-09", "essay", &md_body);
    let site: DocSite = DocSite::new("docs".to_string(), "essay".to_string(), vec![parsed]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/essay/public/2026/06-09".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let mount_state: DocsViewerState = state.clone();
    let mount_root: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let _: FrameStats = app.step_frame().expect("frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("frame 2");
    let toc_rows: Vec<(NodeId, Rect, String)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut nav_id: Option<NodeId> = None;
            let mut find_stack: Vec<NodeId> = vec![mount_root];
            while let Some(nid) = find_stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if !node.get_alive() {
                    continue;
                }
                let is_toc_nav: bool = node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Navigation);
                if is_toc_nav
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_x() > 900.0
                    && bounds.get_width() > 100.0
                    && bounds.get_height() > 60.0
                {
                    nav_id = Some(nid);
                    break;
                }
                for kid in tree.children_vec(nid).into_iter() {
                    find_stack.push(kid);
                }
            }
            let Some(toc_root) = nav_id else {
                return Vec::new();
            };
            let mut stack: Vec<NodeId> = vec![toc_root];
            let mut out: Vec<(NodeId, Rect, String)> = Vec::new();
            while let Some(cur) = stack.pop() {
                if let Some(node) = tree.get_node(cur)
                    && node.get_alive()
                    && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Link && !a.get_label().is_empty()
                    })
                    && let Some(r) = tree.node_screen_bounds(cur)
                    && r.get_height() >= 20.0
                {
                    let label: String = node
                        .a11y_props_ref()
                        .map(|a: &A11yProps| a.get_label().to_string())
                        .unwrap_or_default();
                    out.push((cur, r, label));
                }
                let kids: Vec<NodeId> = tree.children_vec(cur);
                for k in kids.into_iter().rev() {
                    stack.push(k);
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(
        toc_rows.len() >= 6,
        "expected >=6 right TOC rows, got {}",
        toc_rows.len()
    );
    let check_row_centered = move |app_ref: &App, row_id: NodeId, phase: &str, label: &str| {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let row_rect: Rect = tree.node_screen_bounds(row_id).expect("toc row bounds");
                let row_cy: f32 = row_rect.get_y() + row_rect.get_height() * 0.5;
                let kids: Vec<NodeId> = tree.children_vec(row_id);
                let text_id: NodeId = kids
                    .into_iter()
                    .find(|&cid: &NodeId| {
                        tree.get_node(cid).is_some_and(|n: &SceneNode| {
                            matches!(n.get_kind(), NodeKind::Text(_))
                        })
                    })
                    .expect("toc row text child");
                let text_rect: Rect = tree.node_screen_bounds(text_id).expect("toc text bounds");
                let text_style: TextStyle = tree
                    .get_node(text_id)
                    .expect("toc text node")
                    .style_ref()
                    .get_text();
                let line_h: f32 = (text_style.get_font_size() * text_style.get_line_height()).max(1.0);
                let box_cy: f32 = text_rect.get_y() + text_rect.get_height() * 0.5;
                let rendered_line_cy: f32 = text_rect.get_y() + line_h * 0.5;
                assert!(
                    (box_cy - row_cy).abs() <= 0.5,
                    "[{phase}] TOC row '{label}' box center mismatch: text_box_cy={box_cy:.2}, row_cy={row_cy:.2}, text_rect={text_rect:?}, row_rect={row_rect:?}"
                );
                assert!(
                    (rendered_line_cy - row_cy).abs() <= 0.5,
                    "[{phase}] TOC row '{label}' rendered text line center mismatch: line_cy={rendered_line_cy:.2}, row_cy={row_cy:.2}, line_h={line_h:.2}, text_rect={text_rect:?}, row_rect={row_rect:?}"
                );
            },
            (),
        );
    };
    for &(row_id, _, ref label) in toc_rows.iter() {
        check_row_centered(&app, row_id, "idle/initial", label);
    }
    let wid: WindowId = app.get_window_state().get_id();
    let (hover_row_id, hover_rect, ref hover_label): (NodeId, Rect, String) = toc_rows[2];
    let hover_pt: Point = Point::new(
        hover_rect.get_x() + hover_rect.get_width() * 0.5,
        hover_rect.get_y() + hover_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(hover_pt.get_x(), hover_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("hover frame");
    check_row_centered(&app, hover_row_id, "hover", hover_label);
    let expected_hover_bg: Color = tokens
        .get_palette()
        .interaction_colors(InteractionRole::GhostSurface, false, true, false)
        .get_bg();
    let actual_hover_bg: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(hover_row_id)
                .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
        },
        None,
    );
    assert_eq!(
        actual_hover_bg,
        Some(expected_hover_bg),
        "hovered TOC row must use canonical GhostSurface hover background"
    );
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(hover_pt.get_x(), hover_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(hover_pt.get_x(), hover_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("active frame");
    check_row_centered(&app, hover_row_id, "active", hover_label);
}

#[test]
fn docs_multi_image_article_scroll_preserves_all_fourteen_images_without_flicker_or_loading_buttons()
 {
    ReactiveRuntime::reset();
    Context::clear_network_image_cache();
    let mut md_lines: Vec<String> = Vec::new();
    let sections: [(&str, &str, usize); 5] = [
        ("2026.02.16 - 2026.02.19", "首尔", 2),
        ("2026.02.19 - 2026.02.22", "济州岛", 2),
        ("2026.04.29 - 2026.05.01", "釜山", 3),
        ("2026.05.01 - 2026.05.03", "首尔二访", 2),
        ("2026.06.24 - 2026.06.27", "济州岛二访", 5),
    ];
    let mut img_urls: Vec<String> = Vec::with_capacity(14);
    let mut img_idx: usize = 0;
    for &(date_h, city_h, count) in sections.iter() {
        md_lines.push(format!("## {date_h}"));
        md_lines.push(String::new());
        md_lines.push(format!("### {city_h}"));
        md_lines.push(String::new());
        md_lines.push(format!(
            "{city_h}旅行记录段落，测试长文档与多图片混合滚动稳定性。"
        ));
        md_lines.push(String::new());
        for _ in 0..count {
            img_idx += 1;
            let rel: String = format!("/essay/06-09/test_img_{img_idx:02}.jpg");
            img_urls.push(format!("./essay/06-09/test_img_{img_idx:02}.jpg"));
            md_lines.push(format!("![]({rel})"));
        }
        md_lines.push(String::new());
    }
    let md_body: String = format!(
        "---\ntitle: 韩国旅行\norder: 3\n---\n\n{}",
        md_lines.join("\n")
    );
    let parsed: DocPage = DocPage::parse_markdown("/essay/public/2026/06-09", "essay", &md_body);
    let site: DocSite = DocSite::new("docs".to_string(), "essay".to_string(), vec![parsed]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/essay/public/2026/06-09".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let _: FrameStats = app.step_frame().expect("loading frame");
    let loading_text_count: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|n: &&SceneNode| {
                    n.get_alive()
                        && matches!(n.get_kind(), NodeKind::Text(t) if t == "Loading image...")
                })
                .count()
        },
        usize::MAX,
    );
    assert_eq!(
        loading_text_count, 0,
        "image loading state must not render 'Loading image...' button pills"
    );
    for (idx, url) in img_urls.iter().enumerate() {
        let mut rgba: Vec<u8> = vec![0u8; 640 * 480 * 4];
        let r_ch: u8 = ((idx * 17 + 40) % 240) as u8;
        let g_ch: u8 = ((idx * 29 + 60) % 240) as u8;
        let b_ch: u8 = ((idx * 43 + 80) % 240) as u8;
        for px in rgba.as_chunks_mut::<4>().0 {
            px[0] = r_ch;
            px[1] = g_ch;
            px[2] = b_ch;
            px[3] = 255;
        }
        Context::cache_network_image(url, ImageBuffer::new(640, 480, rgba));
    }
    let mut cfg_loaded: AppConfig = AppConfig::default();
    cfg_loaded.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = cfg_loaded.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg_loaded).expect("headless loaded app");
    let loaded_state: DocsViewerState = state.clone();
    let mount_root: NodeId = app.mount(move || mount_docs_viewer_with_state(&loaded_state));
    let _: FrameStats = app.step_frame().expect("loaded frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("loaded frame 2");
    let collect_article_image_ids = move |app_ref: &App| -> Vec<NodeId> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<NodeId> = Vec::new();
                let mut stack: Vec<NodeId> = vec![mount_root];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid)
                        && node.get_alive()
                        && let NodeKind::Image(buf) = node.get_kind()
                        && buf.get_width() == 640
                        && buf.get_height() == 480
                    {
                        out.push(nid);
                    }
                    for kid in tree.children_vec(nid).into_iter().rev() {
                        stack.push(kid);
                    }
                }
                out
            },
            Vec::new(),
        )
    };
    let initial_img_ids: Vec<NodeId> = collect_article_image_ids(&app);
    assert_eq!(
        initial_img_ids.len(),
        14,
        "all 14 essay photos must mount as live NodeKind::Image nodes"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(540.0, 400.0),
    ));
    let mut seen_any_visible_image_steps: usize = 0;
    for step in 0..32_usize {
        let dy: f32 = if step < 16 { 380.0 } else { -380.0 };
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
        let _: FrameStats = app.step_frame().expect("scroll step frame");
        let current_ids: Vec<NodeId> = collect_article_image_ids(&app);
        assert_eq!(
            current_ids, initial_img_ids,
            "scrolling step {step} must never drop or rebuild any mounted image node"
        );
        let (expected_vis, painted_imgs): (usize, usize) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let vp: Rect = tree
                    .scroll_nodes()
                    .iter()
                    .copied()
                    .filter(|&sid: &NodeId| tree.is_node_visible(sid))
                    .filter_map(|sid: NodeId| tree.node_screen_bounds(sid))
                    .max_by(|a: &Rect, b: &Rect| {
                        (a.get_width() * a.get_height())
                            .total_cmp(&(b.get_width() * b.get_height()))
                    })
                    .unwrap_or_else(|| Rect::new(0.0, 56.0, 1440.0, 744.0));
                let mut vis_count: usize = 0;
                for &img_id in initial_img_ids.iter() {
                    if let Some(b) = tree.node_screen_bounds(img_id)
                        && b.get_width() > 10.0
                        && b.get_height() > 10.0
                        && b.intersect(vp).is_some()
                    {
                        vis_count += 1;
                    }
                }
                let mut dl: DisplayList = DisplayList::default();
                PaintPass::build(tree, Size::new(1440.0, 800.0), 1.0, COLOR_WHITE, &mut dl);
                let mut draw_count: usize = 0;
                for cmd in dl.get_commands().iter() {
                    if let DrawCommand::Image { buffer, rect, .. } = cmd
                        && buffer.get_width() == 640
                        && buffer.get_height() == 480
                        && rect.get_width() > 10.0
                        && rect.get_height() > 10.0
                    {
                        draw_count += 1;
                    }
                }
                (vis_count, draw_count)
            },
            (0, 0),
        );
        if expected_vis > 0 {
            seen_any_visible_image_steps += 1;
            assert!(
                painted_imgs >= expected_vis,
                "scroll step {step}: {expected_vis} images intersect viewport but only {painted_imgs} Image draw commands were emitted"
            );
        }
    }
    assert!(
        seen_any_visible_image_steps >= 10,
        "scroll sweep must traverse through visible images across the article, saw {seen_any_visible_image_steps}"
    );
    Context::clear_network_image_cache();
}

#[test]
fn docs_home_tiles_have_uniform_fixed_height_and_exact_card_hover_bounds() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let home_md: String = "---\nhome: true\ntitle: Hub\nheroText: Hub\ntagline: Docs Hub\nfeatures:\n  - title: Short Card\n    details: One short line.\n    link: /short-tool\n  - title: Medium Card\n    details: Medium summary spanning two lines for realistic card comparison across the grid row.\n    link: /medium-tool\n  - title: Tall Card\n    details: Very long feature description spanning multiple lines with extra context about workspace pipelines, automated verification, deterministic builds, and cross-platform rendering across desktop and mobile viewports.\n    link: /tall-tool\n---\n".to_string();
    let mut home_page: DocPage = DocPage::parse_markdown("/", "home", &home_md);
    home_page.set_source_meta("README.md".to_string(), true);
    let mut p1: DocPage = DocPage::parse_markdown(
        "/alpha",
        "alpha",
        "---\ntitle: Alpha\ndescription: Short.\n---\n# Alpha\n",
    );
    p1.set_source_meta("alpha/README.md".to_string(), true);
    let mut p2: DocPage = DocPage::parse_markdown(
        "/beta",
        "beta",
        "---\ntitle: Beta\ndescription: Very long project summary covering multi-platform rendering, reactive signals, layout caching, and deterministic verification protocols across every supported target.\n---\n# Beta\n",
    );
    p2.set_source_meta("beta/README.md".to_string(), true);
    let mut p3: DocPage = DocPage::parse_markdown(
        "/gamma",
        "gamma",
        "---\ntitle: Gamma\ndescription: Mid summary.\n---\n# Gamma\n",
    );
    p3.set_source_meta("gamma/README.md".to_string(), true);
    let site: DocSite = DocSite::new(
        "Hub".to_string(),
        "Docs Hub".to_string(),
        vec![home_page, p1, p2, p3],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless home app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("home initial frame");
    fn card_info(app_ref: &App, label: &str) -> (NodeId, Rect, Color, Border, CornerRadius) {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut found: Option<(NodeId, Rect, Color, Border, CornerRadius)> = None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Link && a.get_label() == label
                    }) && let Some(rect) = tree.node_screen_bounds(nid)
                    {
                        let paint: PaintStyle = node.style_ref().get_paint();
                        let bg: Color = paint.background_color().unwrap_or(COLOR_TRANSPARENT);
                        found = Some((nid, rect, bg, paint.get_border(), paint.get_radius()));
                        tree.for_each_child(nid, |child_id: NodeId| {
                            let Some(child) = tree.get_node(child_id) else {
                                return;
                            };
                            let NodeKind::Text(text) = child.get_kind() else {
                                return;
                            };
                            if text.contains("Very long feature description") {
                                let text_style: TextStyle = child.style_ref().get_text();
                                let text_rect: Rect = tree
                                    .node_screen_bounds(child_id)
                                    .expect("long feature text bounds");
                                let minimum_three_line_height: f32 =
                                    text_style.get_font_size() * text_style.get_line_height() * 3.0;
                                assert!(
                                    text_rect.get_height() + 0.5 >= minimum_three_line_height,
                                    "long feature text must keep at least three unclipped lines: height={}, minimum={}",
                                    text_rect.get_height(),
                                    minimum_three_line_height
                                );
                            }
                        });
                        break;
                    }
                }
                found.expect("home card by a11y label")
            },
            (
                NodeId::default(),
                Rect::default(),
                COLOR_TRANSPARENT,
                Border::default(),
                CornerRadius::default(),
            ),
        )
    }
    let (short_id, short_rect, short_idle_bg, short_idle_border, short_idle_radius): (
        NodeId,
        Rect,
        Color,
        Border,
        CornerRadius,
    ) = card_info(&app, "Short Card");
    let (_, med_rect, _, _, _): (NodeId, Rect, Color, Border, CornerRadius) =
        card_info(&app, "Medium Card");
    let (_, tall_rect, _, _, _): (NodeId, Rect, Color, Border, CornerRadius) =
        card_info(&app, "Tall Card");
    assert!(
        (short_rect.get_height() - med_rect.get_height()).abs() <= 0.5
            && (short_rect.get_height() - tall_rect.get_height()).abs() <= 0.5,
        "home feature tiles must share a uniform fixed height: short={:.2}, med={:.2}, tall={:.2}",
        short_rect.get_height(),
        med_rect.get_height(),
        tall_rect.get_height()
    );
    assert!(
        short_idle_border.get_width() > 0.0 && short_idle_bg.get_alpha() > 0,
        "clickable feature card must be the card surface itself (no transparent padded outer hover wrapper): bg={short_idle_bg:?}, border={short_idle_border:?}"
    );
    let (_, alpha_rect, _, _, _): (NodeId, Rect, Color, Border, CornerRadius) =
        card_info(&app, "Alpha");
    let (_, beta_rect, _, _, _): (NodeId, Rect, Color, Border, CornerRadius) =
        card_info(&app, "Beta");
    let (_, gamma_rect, _, _, _): (NodeId, Rect, Color, Border, CornerRadius) =
        card_info(&app, "Gamma");
    assert!(
        (alpha_rect.get_height() - beta_rect.get_height()).abs() <= 0.5
            && (alpha_rect.get_height() - gamma_rect.get_height()).abs() <= 0.5,
        "home directory tree rows must share a uniform fixed height: alpha={:.2}, beta={:.2}, gamma={:.2}",
        alpha_rect.get_height(),
        beta_rect.get_height(),
        gamma_rect.get_height()
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(
            short_rect.get_x() + short_rect.get_width() * 0.5,
            short_rect.get_y() + short_rect.get_height() * 0.5,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("hover short feature card");
    let (hov_id, hov_rect, hov_bg, hov_border, hov_radius): (
        NodeId,
        Rect,
        Color,
        Border,
        CornerRadius,
    ) = card_info(&app, "Short Card");
    let expected_card_hover_bg: Color = tokens
        .get_palette()
        .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
        .get_bg();
    assert_eq!(hov_id, short_id);
    assert_eq!(hov_rect, short_rect);
    assert_eq!(hov_bg, expected_card_hover_bg);
    assert_eq!(hov_border, short_idle_border);
    assert_eq!(hov_radius, short_idle_radius);
}

#[test]
fn docs_home_directory_uses_euv_tree_collapsed_to_level_one_by_default() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut home_page: DocPage = DocPage::parse_markdown(
        "/",
        "home",
        "---\nhome: true\ntitle: Tree Hub\n---\nWelcome.\n",
    );
    home_page.set_source_meta("README.md".to_string(), true);
    let mut alpha_idx: DocPage = DocPage::parse_markdown(
        "/alpha",
        "alpha",
        "---\ntitle: Alpha Project\norder: 1\n---\n# Alpha\n",
    );
    alpha_idx.set_source_meta("alpha/README.md".to_string(), true);
    let mut alpha_guide: DocPage = DocPage::parse_markdown(
        "/alpha/guide",
        "alpha",
        "---\ntitle: Alpha Guide\norder: 2\n---\n# Guide\n",
    );
    alpha_guide.set_source_meta("alpha/guide.md".to_string(), false);
    let mut beta_idx: DocPage = DocPage::parse_markdown(
        "/beta",
        "beta",
        "---\ntitle: Beta Project\norder: 1\n---\n# Beta\n",
    );
    beta_idx.set_source_meta("beta/README.md".to_string(), true);
    let mut beta_api: DocPage = DocPage::parse_markdown(
        "/beta/api",
        "beta",
        "---\ntitle: Beta API\norder: 2\n---\n# API\n",
    );
    beta_api.set_source_meta("beta/api.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "Tree Hub".to_string(),
        "Tree Docs".to_string(),
        vec![home_page, alpha_idx, alpha_guide, beta_idx, beta_api],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 900).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless home tree app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("home tree frame");
    let alpha_pt: Point = find_visible_a11y_point(&app, "Alpha Project")
        .expect("level-1 directory Alpha Project must be visible by default");
    assert!(
        find_visible_a11y_point(&app, "Beta Project").is_some(),
        "level-1 directory Beta Project must be visible by default"
    );
    assert!(
        find_visible_a11y_point(&app, "Alpha Guide").is_none(),
        "level-2 child Alpha Guide must be collapsed by default on home page"
    );
    assert!(
        find_visible_a11y_point(&app, "Beta API").is_none(),
        "level-2 child Beta API must be collapsed by default on home page"
    );
    click_point_headless(&mut app, alpha_pt);
    let _: FrameStats = app.step_frame().expect("expand alpha tree");
    let guide_pt: Point = find_visible_a11y_point(&app, "Alpha Guide")
        .expect("level-2 child Alpha Guide must appear after clicking level-1 Alpha Project");
    assert!(
        find_visible_a11y_point(&app, "Beta API").is_none(),
        "unrelated sibling directory Beta Project must remain collapsed"
    );
    click_point_headless(&mut app, guide_pt);
    for _ in 0..6_usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("navigate from home tree");
    }
    assert_eq!(state.get_active_route().get_untracked(), "/alpha/guide");
}

#[test]
fn docs_directory_large_hub_collapses_cleanly_filters_live_and_avoids_stretched_cards() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut pages: Vec<DocPage> = Vec::new();
    let mut home_page: DocPage = DocPage::parse_markdown(
        "/",
        "home",
        "---\nhome: true\ntitle: Large Hub\n---\nWelcome\n",
    );
    home_page.set_source_meta("README.md".to_string(), true);
    pages.push(home_page);
    let mut euv_idx: DocPage = DocPage::parse_markdown(
        "/euv",
        "euv",
        "---\ntitle: Euv Core\ndescription: Native Rust UI framework.\n---\n# Euv Core\n",
    );
    euv_idx.set_source_meta("euv/README.md".to_string(), true);
    pages.push(euv_idx);
    for idx in 0..60_usize {
        let route: String = format!("/euv/guides/topic-{idx:02}");
        let body: String =
            format!("---\ntitle: Euv Topic {idx:02}\norder: {idx}\n---\n# Euv Topic {idx:02}\n");
        let mut page: DocPage = DocPage::parse_markdown(&route, "euv", &body);
        page.set_source_meta(format!("euv/guides/topic-{idx:02}.md"), false);
        pages.push(page);
    }
    for proj_idx in 0..11_usize {
        let key: String = format!("proj-{proj_idx:02}");
        let idx_route: String = format!("/{key}");
        let idx_body: String =
            format!("---\ntitle: Project {proj_idx:02}\n---\n# Project {proj_idx:02}\n");
        let mut p_idx: DocPage = DocPage::parse_markdown(&idx_route, &key, &idx_body);
        p_idx.set_source_meta(format!("{key}/README.md"), true);
        pages.push(p_idx);
        for sub_idx in 0..3_usize {
            let route: String = format!("/{key}/doc-{sub_idx}");
            let title: String = if proj_idx == 7 && sub_idx == 2 {
                "Needle Deep Target".to_string()
            } else {
                format!("Project {proj_idx:02} Doc {sub_idx}")
            };
            let body: String = format!("---\ntitle: {title}\norder: {sub_idx}\n---\n# {title}\n");
            let mut sub_p: DocPage = DocPage::parse_markdown(&route, &key, &body);
            sub_p.set_source_meta(format!("{key}/doc-{sub_idx}.md"), false);
            pages.push(sub_p);
        }
    }
    let site: DocSite = DocSite::new("Large Hub".to_string(), "Hub".to_string(), pages);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new(DOCS_DIRECTORY_ROUTE.to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless directory app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("directory initial frame");
    assert!(
        find_visible_a11y_point(&app, "Euv Core").is_some(),
        "large hub directory must show top-level project headers"
    );
    assert!(
        find_visible_a11y_point(&app, "Euv Topic 00").is_none(),
        "large hub (>6 projects / >40 pages) must start collapsed so all projects are scannable without 7800px card voids"
    );
    let max_card_h: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut max_h: f32 = 0.0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Link && a.get_label().starts_with("Project ")
                }) && let Some(r) = tree.node_screen_bounds(nid)
                {
                    max_h = max_h.max(r.get_height());
                }
            }
            max_h
        },
        0.0,
    );
    assert!(
        max_card_h > 24.0 && max_card_h <= 120.0,
        "collapsed project headers must stay compact without sibling row stretching, got max_h={max_card_h:.2}"
    );
    let toggle_euv_pt: Point =
        find_visible_a11y_point(&app, "Toggle Euv Core").expect("euv accordion toggle button");
    click_point_headless(&mut app, toggle_euv_pt);
    let _: FrameStats = app.step_frame().expect("after expand euv");
    assert!(
        find_visible_a11y_point(&app, "Euv Topic 00").is_some(),
        "clicking project toggle must expand its nested documents"
    );
    click_point_headless(&mut app, toggle_euv_pt);
    let _: FrameStats = app.step_frame().expect("after collapse euv");
    assert!(
        find_visible_a11y_point(&app, "Euv Topic 00").is_none(),
        "clicking project toggle again must collapse its nested documents"
    );
    let input_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if matches!(node.get_kind(), NodeKind::Input(_))
                        && let Some(r) = tree.node_screen_bounds(nid)
                    {
                        return Some(Point::new(
                            r.get_x() + r.get_width() * 0.5,
                            r.get_y() + r.get_height() * 0.5,
                        ));
                    }
                }
                None
            },
            None,
        )
        .expect("directory filter input");
    click_point_headless(&mut app, input_pt);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, "Needle Deep".to_string()));
    let _: FrameStats = app.step_frame().expect("after live search");
    let target_pt: Point = find_visible_a11y_point(&app, "Needle Deep Target")
        .expect("live search must auto-expand matching project and reveal matching page");
    assert!(
        find_visible_a11y_point(&app, "Euv Core").is_none(),
        "live search must hide non-matching projects"
    );
    click_point_headless(&mut app, target_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/proj-07/doc-2");
}

#[test]
fn docs_portable_absolute_path_and_site_origin_navigation_work_without_hardcoded_domains() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let home_md: String = "---\nhome: true\ntitle: Portal\nheroText: Portal\nactions:\n  - text: Start Guide\n    link: /guide/intro\n    type: primary\n  - text: Host Tool\n    link: /once-drop\n    type: secondary\nfeatures:\n  - title: Portable Path\n    details: Opens host absolute path cleanly.\n    link: /templates\n  - title: Same Origin Normalized\n    details: Normalizes configured site url to portable absolute path.\n    link: https://example.invalid/chat\n  - title: In-App Docs Route\n    details: Navigates inside SPA when matching a doc route.\n    link: https://example.invalid/guide/intro\n---\n".to_string();
    let mut home_page: DocPage = DocPage::parse_markdown("/", "home", &home_md);
    home_page.set_source_meta("README.md".to_string(), true);
    let mut guide_page: DocPage =
        DocPage::parse_markdown("/guide/intro", "guide", "---\ntitle: Intro\n---\n# Intro\n");
    guide_page.set_source_meta("guide/intro.md".to_string(), false);
    let mut site: DocSite = DocSite::new(
        "Portal".to_string(),
        "Portal".to_string(),
        vec![home_page, guide_page],
    );
    site.set_url("https://example.invalid".to_string());
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless portal app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("portal frame");
    let portable_pt: Point =
        find_visible_a11y_point(&app, "Portable Path").expect("portable feature card");
    click_point_headless(&mut app, portable_pt);
    assert_eq!(state.get_last_opened_url().get_untracked(), "/templates");
    assert_eq!(state.get_active_route().get_untracked(), "/");
    let origin_pt: Point =
        find_visible_a11y_point(&app, "Same Origin Normalized").expect("origin feature card");
    click_point_headless(&mut app, origin_pt);
    assert_eq!(state.get_last_opened_url().get_untracked(), "/chat");
    let in_app_pt: Point =
        find_visible_a11y_point(&app, "In-App Docs Route").expect("in-app doc feature card");
    click_point_headless(&mut app, in_app_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/guide/intro");
}

#[test]
fn docs_hover_styles_are_consistent_across_home_directory_sidebar_and_toc() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let home_md: String = "---\nhome: true\ntitle: Hub\nheroText: Hub\nfeatures:\n  - title: Feature Alpha\n    details: Fast native rendering.\n    link: /alpha/guide\n---\n".to_string();
    let mut home_page: DocPage = DocPage::parse_markdown("/", "home", &home_md);
    home_page.set_source_meta("README.md".to_string(), true);
    let mut alpha_idx: DocPage = DocPage::parse_markdown(
        "/alpha",
        "alpha",
        "---\ntitle: Alpha Project\n---\n# Alpha Project\n",
    );
    alpha_idx.set_source_meta("alpha/README.md".to_string(), true);
    let mut alpha_guide: DocPage = DocPage::parse_markdown(
        "/alpha/guide",
        "alpha",
        "---\ntitle: Alpha Guide\norder: 1\n---\n# Alpha Guide\n\n## Overview\n\nBody.\n\n## Details\n\nMore.\n",
    );
    alpha_guide.set_source_meta("alpha/guide.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "Hub".to_string(),
        "Hub".to_string(),
        vec![home_page, alpha_idx, alpha_guide],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 1100).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless consistency app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("home dark frame");
    let wid: WindowId = app.get_window_state().get_id();
    let expected_card_hover: Color = tokens
        .get_palette()
        .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
        .get_bg();
    let expected_row_hover: Color = tokens
        .get_palette()
        .interaction_colors(InteractionRole::GhostSurface, false, true, false)
        .get_bg();
    let inspect_hover_invariance = move |app_ref: &mut App, label: &str, expected_bg: Color| {
        let (nid, rect, idle_border, idle_radius): (NodeId, Rect, Border, CornerRadius) = app_ref
            .get_scene()
            .with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let candidate: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if !tree.is_node_visible(candidate) {
                            continue;
                        }
                        if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            (a.get_role() == A11yRole::Link || a.get_role() == A11yRole::Button)
                                && a.get_label() == label
                        }) && let Some(r) = tree.node_screen_bounds(candidate)
                        {
                            let p: PaintStyle = node.style_ref().get_paint();
                            return Some((candidate, r, p.get_border(), p.get_radius()));
                        }
                    }
                    None
                },
                None,
            )
            .expect("interactive link node");
        app_ref.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(
                rect.get_x() + rect.get_width() * 0.5,
                rect.get_y() + rect.get_height() * 0.5,
            ),
        ));
        let _: FrameStats = app_ref.step_frame().expect("hover frame");
        let (hov_bg, hov_border, hov_radius): (Color, Border, CornerRadius) =
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    let node_ref: &SceneNode = tree.get_node(nid).expect("hovered node alive");
                    let p: PaintStyle = node_ref
                        .hover_paint()
                        .unwrap_or_else(|| node_ref.style_ref().get_paint());
                    (
                        p.background_color().unwrap_or(COLOR_TRANSPARENT),
                        p.get_border(),
                        p.get_radius(),
                    )
                },
                (
                    COLOR_TRANSPARENT,
                    Border::default(),
                    CornerRadius::default(),
                ),
            );
        assert_eq!(hov_bg, expected_bg, "hover bg mismatch for '{label}'");
        assert_eq!(
            hov_border, idle_border,
            "hover border must stay invariant for '{label}'"
        );
        assert_eq!(
            hov_radius, idle_radius,
            "hover radius must stay invariant for '{label}'"
        );
        app_ref.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(2.0, 2.0)));
        let _: FrameStats = app_ref.step_frame().expect("leave frame");
    };
    inspect_hover_invariance(&mut app, "Feature Alpha", expected_card_hover);
    inspect_hover_invariance(&mut app, "Alpha Project", expected_row_hover);
    let _: bool = state
        .get_active_route()
        .set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
    for _ in 0..24_usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("settle dir");
    }
    inspect_hover_invariance(&mut app, "Alpha Project", expected_row_hover);
    inspect_hover_invariance(&mut app, "Alpha Guide", expected_row_hover);
    let _: bool = state
        .get_active_route()
        .set_if_changed("/alpha/guide".to_string());
    for _ in 0..24_usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("settle article");
    }
    inspect_hover_invariance(&mut app, "Details", expected_row_hover);
}

#[test]
fn docs_portable_href_navigation_and_directory_quick_chips_clear_and_toggle_all() {
    ReactiveRuntime::reset();
    assert_eq!(
        normalize_docs_portable_href("   ", "https://example.org"),
        ""
    );
    assert_eq!(normalize_docs_portable_href("/guide", ""), "/guide");
    assert_eq!(
        normalize_docs_portable_href("https://example.org/guide", "ftp://example.org"),
        "https://example.org/guide"
    );
    assert_eq!(
        normalize_docs_portable_href("http://example.org", "http://example.org/docs"),
        "/"
    );
    assert_eq!(
        normalize_docs_portable_href("https://example.org?tab=1", "https://example.org/"),
        "/?tab=1"
    );
    assert_eq!(
        normalize_docs_portable_href("https://example.org#sec", "https://example.org"),
        "/#sec"
    );
    assert_eq!(
        normalize_docs_portable_href("https://other.org/a", "https://example.org"),
        "https://other.org/a"
    );
    let mut pages: Vec<DocPage> = vec![
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Home\n---\nWelcome\n"),
        DocPage::parse_markdown("/solo", "Solo", "---\ntitle: Solo Page\n---\nStandalone\n"),
    ];
    for p_idx in 1..=5_usize {
        let proj: String = format!("proj{p_idx}");
        let idx_route: String = format!("/{proj}");
        pages.push(DocPage::parse_markdown(
            &idx_route,
            &proj,
            &format!("---\ntitle: Project {p_idx}\n---\nSummary {p_idx}\n"),
        ));
        if p_idx < 5 {
            for sub in 1..=2_usize {
                let r: String = format!("/{proj}/doc{sub}");
                pages.push(DocPage::parse_markdown(
                    &r,
                    &proj,
                    &format!("---\ntitle: Doc {p_idx}-{sub}\n---\nBody\n"),
                ));
            }
        }
    }
    let mut site: DocSite = DocSite::new("docs".to_string(), "hub".to_string(), pages);
    site.set_url("https://example.org".to_string());
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new(DOCS_DIRECTORY_ROUTE.to_string()),
        Signal::new(String::new()),
        tokens,
    );
    navigate_doc_href_in_state("", &state);
    navigate_doc_href_in_state("#intro", &state);
    assert_eq!(state.get_active_toc_slug().get_untracked(), "intro");
    navigate_doc_href_in_state("mailto:test@example.org", &state);
    assert_eq!(
        state.get_last_opened_url().get_untracked(),
        "mailto:test@example.org"
    );
    navigate_doc_href_in_state("/proj1/doc1.md", &state);
    assert_eq!(state.get_active_route().get_untracked(), "/proj1/doc1");
    navigate_doc_href_in_state("/directory/", &state);
    assert_eq!(
        state.get_active_route().get_untracked(),
        DOCS_DIRECTORY_ROUTE
    );
    navigate_doc_href_in_state("/unknown-page.html", &state);
    let _: bool = state
        .get_active_route()
        .set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("dir hub app");
    let mount_state: DocsViewerState = state.clone();
    let theme_mount: UiThemeState = theme_state.clone();
    let mount_root: NodeId = app.mount(move || {
        UiThemeState::provide(theme_mount);
        mount_docs_viewer_with_state(&mount_state)
    });
    let _: FrameStats = app.step_frame().expect("dir frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("dir frame 2");
    let find_btn_by_prefix = move |app_ref: &App, prefix: &str| -> Option<NodeId> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![mount_root];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid)
                        && node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Button && a.get_label().starts_with(prefix)
                        })
                    {
                        return Some(nid);
                    }
                    for kid in tree.children_vec(nid).into_iter().rev() {
                        stack.push(kid);
                    }
                }
                None
            },
            None,
        )
    };
    let hover_and_click = move |app_ref: &mut App, target_id: NodeId| {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                if let Some(h) = tree.get_node(target_id).and_then(|n: &SceneNode| {
                    n.get_handlers().handler_for(&EventKind::PointerEnter)
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(target_id, EventKind::PointerEnter));
                }
                if let Some(h) = tree.get_node(target_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(target_id, EventKind::Click(Point::default())));
                }
                if let Some(h) = tree.get_node(target_id).and_then(|n: &SceneNode| {
                    n.get_handlers().handler_for(&EventKind::PointerLeave)
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(target_id, EventKind::PointerLeave));
                }
            },
            (),
        );
        let _: FrameStats = app_ref.step_frame().expect("dir action frame");
    };
    if let Some(chip_id) = find_btn_by_prefix(&app, DOCS_DIR_FILTER_PREFIX) {
        hover_and_click(&mut app, chip_id);
        hover_and_click(&mut app, chip_id);
        hover_and_click(&mut app, chip_id);
    }
    if let Some(all_id) = find_btn_by_prefix(&app, DOCS_DIR_ALL_EN) {
        hover_and_click(&mut app, all_id);
    }
    if let Some(chip_id) = find_btn_by_prefix(&app, DOCS_DIR_FILTER_PREFIX) {
        hover_and_click(&mut app, chip_id);
    }
    if let Some(clear_id) = find_btn_by_prefix(&app, DOCS_DIR_CLEAR_EN) {
        hover_and_click(&mut app, clear_id);
    }
    if let Some(toggle_id) = find_btn_by_prefix(&app, DOCS_DIR_COLLAPSE_ALL_EN)
        .or_else(|| find_btn_by_prefix(&app, DOCS_DIR_EXPAND_ALL_EN))
    {
        hover_and_click(&mut app, toggle_id);
        hover_and_click(&mut app, toggle_id);
    }
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("dir dark theme frame");
}

#[test]
fn docs_viewer_persists_theme_scheme_and_follows_system_color_scheme_across_restart() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let page_home: DocPage = DocPage::new(
        "/".to_string(),
        "Home".to_string(),
        0,
        "Home".to_string(),
        "Home".to_string(),
        Vec::new(),
        Vec::new(),
    );
    let site: DocSite = DocSite::new("Euv Docs".to_string(), "Docs".to_string(), vec![page_home]);
    let shared_storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let mut cfg1: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg1
        .get_mut_window()
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let platform1: HeadlessPlatform = {
        let mut item_val: HeadlessPlatform = HeadlessPlatform::default();
        let _: &mut HeadlessPlatform = item_val.set_storage(shared_storage.clone());
        item_val
    }
    .with_system_dark_mode(false);
    let mut app1: App = App::with_platform(cfg1, Box::new(platform1)).expect("docs app1");
    let tokens1: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state1: DocsViewerState = DocsViewerState::new(
        site.clone(),
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens1,
    );
    let st1_mount: DocsViewerState = state1.clone();
    let _: NodeId = app1.mount(move || mount_docs_viewer_with_state(&st1_mount));
    let _: FrameStats = app1.step_frame().expect("docs app1 initial");
    state1.set_theme_mode_preference(ThemeModePreference::System, false);
    let _: FrameStats = app1.step_frame().expect("docs app1 system mode");
    assert_eq!(
        state1.get_theme().get_mode().get_untracked(),
        ThemeMode::Light
    );
    let wid1: WindowId = app1.get_window_state().get_id();
    app1.dispatch_window_event(WindowEvent::ThemeChanged(wid1, ThemeMode::Dark));
    let _: FrameStats = app1.step_frame().expect("docs app1 system dark");
    assert_eq!(
        state1.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    state1.cycle_theme_mode_preference(true);
    assert_eq!(
        state1.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Light
    );
    state1.toggle_theme_mode();
    assert_eq!(
        state1.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let _: bool = state1.get_scheme_menu_open().set_if_changed(true);
    let _: FrameStats = app1.step_frame().expect("docs app1 open scheme menu");
    if let Some(sys_pt) = find_visible_a11y_point(&app1, "System") {
        click_point_headless(&mut app1, sys_pt);
    }
    if let Some(dark_pt) = find_visible_a11y_point(&app1, "Dark") {
        click_point_headless(&mut app1, dark_pt);
    }
    let _: bool = state1
        .get_theme()
        .get_scheme()
        .set_if_changed(DesignScheme::Linear);
    state1.set_theme_mode_preference(ThemeModePreference::Dark, false);
    let _: FrameStats = app1.step_frame().expect("docs app1 persist linear dark");
    drop(app1);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut cfg2: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg2
        .get_mut_window()
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let platform2: HeadlessPlatform = {
        let mut item_val: HeadlessPlatform = HeadlessPlatform::default();
        let _: &mut HeadlessPlatform = item_val.set_storage(shared_storage);
        item_val
    }
    .with_system_dark_mode(false);
    let mut app2: App = App::with_platform(cfg2, Box::new(platform2)).expect("docs app2");
    let tokens2: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state2: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens2,
    );
    let st2_mount: DocsViewerState = state2.clone();
    let _: NodeId = app2.mount(move || mount_docs_viewer_with_state(&st2_mount));
    let _: FrameStats = app2.step_frame().expect("docs app2 restored frame");
    assert_eq!(
        state2.get_theme().get_scheme().get_untracked(),
        DesignScheme::Linear
    );
    assert_eq!(
        state2.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    assert_eq!(
        state2.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
}

#[test]
fn docs_viewer_resizes_across_legacy_viewports_without_root_overflow() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let page_home: DocPage = DocPage::new(
        "/".to_string(),
        "Home".to_string(),
        0,
        "Home".to_string(),
        "# Getting Started\n\nResponsive layout verification across canonical breakpoints."
            .to_string(),
        Vec::new(),
        Vec::new(),
    );
    let site: DocSite = DocSite::new("Euv Docs".to_string(), "Docs".to_string(), vec![page_home]);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let mut app: App =
        App::with_platform(cfg, Box::new(HeadlessPlatform::default())).expect("docs app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let st_mount: DocsViewerState = state.clone();
    let root_node: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let wid: WindowId = app.get_window_state().get_id();
    let viewports: [(u32, u32); 7] = [
        (320, 568),
        (360, 780),
        (390, 844),
        (768, 1024),
        (1024, 768),
        (1280, 800),
        (1440, 900),
    ];
    for &(vw, vh) in viewports.iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().expect("docs resize frame");
        let root_bounds: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root_node)
                    .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        assert!(
            (root_bounds.get_width() - (vw as f32)).abs() <= 1.0,
            "docs viewer root width mismatch at {vw}x{vh}: {root_bounds:?}"
        );
    }
}

#[test]
fn docs_wide_native_mobile_and_web_chrome_auto_hide_contract() {
    let mut page_home: DocPage = DocPage::new(
        "/".to_string(),
        "Home".to_string(),
        0,
        "Home".to_string(),
        "Home".to_string(),
        Vec::new(),
        Vec::new(),
    );
    page_home
        .set_markdown_body("# Home\n\nWide native mobile chrome regression coverage.".repeat(40));
    let site: DocSite = DocSite::new("Euv Docs".to_string(), "Docs".to_string(), vec![page_home]);
    for platform in [
        PlatformKind::Ios,
        PlatformKind::IpadOs,
        PlatformKind::Android,
        PlatformKind::MacOs,
        PlatformKind::Web,
        PlatformKind::MiniApp,
        PlatformKind::Headless,
    ] {
        ReactiveRuntime::reset();
        ThemeTokens::set_reduced_motion(true);
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let state: DocsViewerState = DocsViewerState::new(
            site.clone(),
            Signal::new("/".to_string()),
            Signal::new(String::new()),
            tokens,
        );
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut WindowConfig = cfg
            .get_mut_window()
            .set_size(1280, 800)
            .set_render(RenderConfig::software());
        let mut app: App = App::with_platform(
            cfg,
            Box::new(HeadlessPlatform::emulating(
                platform,
                1.0,
                SafeAreaInsets::default(),
            )),
        )
        .unwrap();
        let mount_state: DocsViewerState = state.clone();
        let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
        let _: FrameStats = app.step_frame().unwrap();
        let top_chrome_visible: fn(&App) -> bool = |app_ref: &App| -> bool {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_nodes()
                        .iter()
                        .enumerate()
                        .any(|(idx, node): (usize, &SceneNode)| {
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            let lay: LayoutStyle = node.style_ref().get_layout();
                            let paint: PaintStyle = node.style_ref().get_paint();
                            node.get_alive()
                                && lay.get_z_index() == Z_INDEX_CHROME
                                && lay.get_display() == Display::Flex
                                && paint.get_pointer_events() == PointerEvents::Auto
                                && paint.get_opacity() > 0.5
                                && tree.is_node_visible(nid)
                                && tree.node_screen_bounds(nid).is_some_and(|bounds: Rect| {
                                    bounds.get_y() <= 1.0
                                        && bounds.get_height() >= 40.0
                                        && bounds.get_height() <= 120.0
                                })
                        })
                },
                false,
            )
        };
        assert!(
            top_chrome_visible(&app),
            "{platform:?} initial wide docs chrome"
        );
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(195.0, 420.0),
        ));
        app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        assert!(
            top_chrome_visible(&app),
            "{platform:?} resize must reveal narrow docs chrome"
        );
        for _ in 0..5_usize {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
            let _: FrameStats = app.step_frame().unwrap();
        }
        assert_eq!(
            top_chrome_visible(&app),
            matches!(platform, PlatformKind::MacOs | PlatformKind::Headless),
            "{platform:?} narrow docs chrome auto-hide"
        );
        app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        for _ in 0..5_usize {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
            let _: FrameStats = app.step_frame().unwrap();
        }
        assert!(
            top_chrome_visible(&app),
            "{platform:?} reactive wide docs chrome must remain visible"
        );
    }
}

#[test]
fn round2_history_sync_helper_pushes_only_for_route_changes() {
    assert!(!docs_history_should_push_state("", "/guide/layout"));
    assert!(!docs_history_should_push_state("#", "/"));
    assert!(!docs_history_should_push_state(
        "#/guide/layout",
        "/guide/layout"
    ));
    assert!(!docs_history_should_push_state(
        "#/guide/layout#details",
        "/guide/layout"
    ));
    assert!(!docs_history_should_push_state(
        "#/guide/layout/",
        "/guide/layout"
    ));
    assert!(docs_history_should_push_state(
        "#/guide/layout",
        "/api/button"
    ));
    assert!(docs_history_should_push_state(
        "#/guide/layout#details",
        "/directory"
    ));
}

#[test]
fn mobile_web_docs_top_bar_sits_flush_without_top_obstruction_and_respects_side_and_top_cutouts() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    let mut page_home: DocPage = DocPage::new(
        "/".to_string(),
        "Home".to_string(),
        0,
        "Home".to_string(),
        "Home".to_string(),
        Vec::new(),
        Vec::new(),
    );
    page_home.set_markdown_body("# Home\n\nMobile web docs flush top bar check.".repeat(25));
    let site: DocSite = DocSite::new(
        "EuvDocsWeb".to_string(),
        "Docs".to_string(),
        vec![page_home],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let land_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(844, 390)
        .set_render(RenderConfig::software());
    let mut app: App = App::with_platform(
        cfg,
        Box::new(HeadlessPlatform::emulating(
            PlatformKind::Web,
            3.0,
            land_safe,
        )),
    )
    .unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, land_safe));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let inspect_top_bar: fn(&App) -> Option<(Rect, Edges)> =
        |app_ref: &App| -> Option<(Rect, Edges)> {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        let lay: LayoutStyle = node.style_ref().get_layout();
                        if lay.get_z_index() == Z_INDEX_CHROME
                            && lay.get_display() == Display::Flex
                            && tree.is_node_visible(nid)
                            && let Some(top_bar_id) = tree.children_iter(nid).next()
                            && let Some(top_bar_node) = tree.get_node(top_bar_id)
                            && let Some(top_bar_rect) = tree.node_screen_bounds(top_bar_id)
                            && top_bar_rect.get_width() >= 300.0
                            && top_bar_rect.get_height() >= 36.0
                            && top_bar_rect.get_height() <= 160.0
                        {
                            return Some((
                                top_bar_rect,
                                top_bar_node.style_ref().get_layout().get_padding(),
                            ));
                        }
                    }
                    None
                },
                None,
            )
        };
    let (bar_rect, bar_pad): (Rect, Edges) =
        inspect_top_bar(&app).expect("docs mobile web top bar must be visible");
    assert!(
        bar_rect.get_y().abs() < 0.01 && bar_pad.get_top().abs() < 0.01,
        "docs mobile web top bar with safe.top==0 must sit flush with 0 top padding, got rect={bar_rect:?} pad={bar_pad:?}"
    );
    assert!(
        (bar_rect.get_height() - MOBILE_HEADER_HEIGHT).abs() < 0.01,
        "docs mobile web top bar must keep MOBILE_HEADER_HEIGHT (44dp), got {}",
        bar_rect.get_height()
    );
    assert!(
        bar_pad.get_left() >= 59.0 && bar_pad.get_right() >= 59.0,
        "docs mobile web top bar must keep landscape side cutout clearance, got {bar_pad:?}"
    );
    let notch_safe: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 3.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, notch_safe));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (_, notch_pad): (Rect, Edges) =
        inspect_top_bar(&app).expect("docs notched web top bar must exist");
    assert!(
        notch_pad.get_top() >= 47.0,
        "docs real top safe area must still push controls below obstruction, got {notch_pad:?}"
    );
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn docs_relative_markdown_links_resolve_readme_sibling_parent_underscore_and_anchors() {
    ReactiveRuntime::reset();
    let mut euv_home: DocPage = DocPage::parse_markdown(
        "/euv",
        "Euv",
        "# Euv\n\n## 文档地图\n\n- [Core runtime](./core/README.md)\n- [UI API reference](./ui/api.md)\n- [Workspace conventions](./utils/README.md)\n",
    );
    euv_home.set_source_meta("euv/README.md".to_string(), true);
    let mut core_readme: DocPage = DocPage::parse_markdown("/euv/core", "Euv", "# Core\n");
    core_readme.set_source_meta("euv/core/README.md".to_string(), true);
    let mut macros_readme: DocPage = DocPage::parse_markdown("/euv/macros", "Euv", "# Macros\n");
    macros_readme.set_source_meta("euv/macros/README.md".to_string(), true);
    let mut ui_readme: DocPage = DocPage::parse_markdown("/euv/ui", "Euv", "# UI\n");
    ui_readme.set_source_meta("euv/ui/README.md".to_string(), true);
    let mut ui_api: DocPage = DocPage::parse_markdown("/euv/ui/api", "Euv", "# UI API\n");
    ui_api.set_source_meta("euv/ui/api.md".to_string(), false);
    let mut cli_readme: DocPage = DocPage::parse_markdown("/euv/cli", "Euv", "# CLI\n");
    cli_readme.set_source_meta("euv/cli/README.md".to_string(), true);
    let mut cli_update: DocPage = DocPage::parse_markdown("/euv/cli/update", "Euv", "# Updates\n");
    cli_update.set_source_meta("euv/cli/update.md".to_string(), false);
    let mut utils_readme: DocPage = DocPage::parse_markdown("/euv/utils", "Euv", "# Conventions\n");
    utils_readme.set_source_meta("euv/utils/README.md".to_string(), true);
    let mut panic_page: DocPage =
        DocPage::parse_markdown("/euv/core/panic-forensics", "Euv", "# Panic Forensics\n");
    panic_page.set_source_meta("euv/core/panic_forensics.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "EUV Docs".to_string(),
        "Docs".to_string(),
        vec![
            euv_home,
            core_readme,
            macros_readme,
            ui_readme,
            ui_api,
            cli_readme,
            cli_update,
            utils_readme,
            panic_page,
        ],
    );
    let cases: [(&str, &str, &str); 12] = [
        ("/euv", "./core/README.md", "/euv/core"),
        ("/euv", "./macros/README.md", "/euv/macros"),
        ("/euv", "./ui/README.md", "/euv/ui"),
        ("/euv", "./ui/api.md", "/euv/ui/api"),
        ("/euv", "./cli/README.md", "/euv/cli"),
        ("/euv", "./cli/update.md", "/euv/cli/update"),
        ("/euv", "./utils/README.md", "/euv/utils"),
        (
            "/euv",
            "./core/panic_forensics.md",
            "/euv/core/panic-forensics",
        ),
        ("/euv/ui/api", "../cli/update.md", "/euv/cli/update"),
        ("/euv/ui/api", "../core/", "/euv/core"),
        (
            "/euv/core/panic-forensics",
            "./README.md#overview",
            "/euv/core",
        ),
        ("/euv/core/panic-forensics", "../README.md#map", "/euv"),
    ];
    for (from_route, href, expected_route) in cases {
        let resolved: Option<&DocPage> = site.resolve_doc_link(from_route, href);
        assert_eq!(
            resolved.map(|p: &DocPage| p.get_route().as_str()),
            Some(expected_route),
            "link `{href}` from `{from_route}` must resolve to `{expected_route}`"
        );
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/euv".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    navigate_doc_href_in_state("./utils/README.md", &state);
    assert_eq!(state.get_active_route().get_untracked(), "/euv/utils");
    assert!(state.get_last_opened_url().get_untracked().is_empty());
    navigate_doc_href_in_state("../ui/api.md#props", &state);
    assert_eq!(state.get_active_route().get_untracked(), "/euv/ui/api");
    assert_eq!(
        state.get_pending_anchor_scroll().get_untracked().as_deref(),
        Some("props")
    );
    navigate_doc_href_in_state("./README.md#%E5%AE%B9%E9%87%8F", &state);
    assert_eq!(state.get_active_route().get_untracked(), "/euv/ui");
    assert_eq!(
        state.get_pending_anchor_scroll().get_untracked().as_deref(),
        Some("容量")
    );
    ReactiveRuntime::reset();
}

#[test]
fn docs_toc_vertical_centering_and_clickable_topbar_and_article_breadcrumbs() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut home: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Docs Hub\n---\n");
    home.set_source_meta("README.md".to_string(), true);
    let mut euv_root: DocPage = DocPage::parse_markdown("/euv", "Euv", "# Euv\n\n## Overview\n");
    euv_root.set_source_meta("euv/README.md".to_string(), true);
    let mut core_root: DocPage =
        DocPage::parse_markdown("/euv/core", "Euv", "# Core\n\n## Runtime\n");
    core_root.set_source_meta("euv/core/README.md".to_string(), true);
    let mut reactive: DocPage = DocPage::parse_markdown(
        "/euv/core/reactive",
        "Euv",
        "# Reactive\n\n## Signals\n\n### Derived Memos\n\n## Effects\n",
    );
    reactive.set_source_meta("euv/core/reactive.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "Docs Hub".to_string(),
        "Unified docs".to_string(),
        vec![home, euv_root, core_root, reactive],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/euv/core/reactive".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let trail: Vec<(String, String)> = state.breadcrumb_trail_for_route("/euv/core/reactive");
    assert_eq!(
        trail,
        vec![
            ("Euv".to_string(), "/euv".to_string()),
            ("Core".to_string(), "/euv/core".to_string()),
            ("Reactive".to_string(), "/euv/core/reactive".to_string()),
        ]
    );
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(1440, 900)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("docs desktop app");
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let _: FrameStats = app.step_frame().expect("desktop initial frame");
    let _: FrameStats = app.step_frame().expect("desktop settle frame");
    let toc_metrics: Vec<(String, f32, f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(String, f32, f32, f32)> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Link
                    && matches!(
                        a11y.get_label().as_str(),
                        "Signals" | "Derived Memos" | "Effects"
                    )
                {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let Some(row_b) = tree.node_screen_bounds(nid) else {
                        continue;
                    };
                    if row_b.get_width() < 20.0 || row_b.get_height() < 10.0 {
                        continue;
                    }
                    let txt_b: Rect = tree
                        .children_iter(nid)
                        .find_map(|cid: NodeId| {
                            let ch: &SceneNode = tree.get_node(cid)?;
                            matches!(ch.get_kind(), NodeKind::Text(_))
                                .then(|| tree.node_screen_bounds(cid))
                                .flatten()
                        })
                        .unwrap_or_default();
                    let bar_b: Rect = tree
                        .children_iter(nid)
                        .find_map(|cid: NodeId| {
                            let ch: &SceneNode = tree.get_node(cid)?;
                            matches!(ch.get_kind(), NodeKind::View)
                                .then(|| tree.node_screen_bounds(cid))
                                .flatten()
                        })
                        .unwrap_or_default();
                    let row_cy: f32 = row_b.get_y() + row_b.get_height() * 0.5;
                    let txt_cy: f32 = txt_b.get_y() + txt_b.get_height() * 0.5;
                    let bar_cy: f32 = bar_b.get_y() + bar_b.get_height() * 0.5;
                    out.push((
                        a11y.get_label().clone(),
                        (row_cy - txt_cy).abs(),
                        (row_cy - bar_cy).abs(),
                        row_b.get_height(),
                    ));
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(
        toc_metrics.len() >= 3,
        "expected >= 3 right TOC rows, got {toc_metrics:?}"
    );
    for (lbl, txt_err, bar_err, row_h) in toc_metrics.iter() {
        assert!(
            *txt_err <= 0.75,
            "TOC item '{lbl}' text must be vertically centered within 0.75px, got err={txt_err:.2} (row_h={row_h:.1})"
        );
        assert!(
            *bar_err <= 0.75,
            "TOC item '{lbl}' indicator bar must be vertically centered within 0.75px, got err={bar_err:.2}"
        );
    }
    let find_topbar_link = move |app_ref: &App, label: &str| -> Option<Point> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_role() == A11yRole::Link
                        && a11y.get_label() == label
                    {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if let Some(b) = tree.node_screen_bounds(nid)
                            && b.get_y() < SHELL_DESKTOP_HEADER_HEIGHT
                            && b.get_width() > 4.0
                            && b.get_height() > 4.0
                        {
                            return Some(Point::new(
                                b.get_x() + b.get_width() * 0.5,
                                b.get_y() + b.get_height() * 0.5,
                            ));
                        }
                    }
                }
                None
            },
            None,
        )
    };
    let core_topbar_pt: Point =
        find_topbar_link(&app, "Core").expect("clickable 'Core' segment in top navbar");
    let wid: WindowId = app.get_window_state().get_id();
    let click_pt = move |target_app: &mut App, pt: Point| {
        let ev: PointerEvent = PointerEvent::mouse(pt.get_x(), pt.get_y());
        target_app.dispatch_window_event(WindowEvent::PointerMove(wid, ev));
        target_app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        target_app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
        let _: FrameStats = target_app.step_frame().expect("click frame");
        let _: FrameStats = target_app.step_frame().expect("post click frame");
    };
    click_pt(&mut app, core_topbar_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/euv/core");
    let euv_topbar_pt: Point =
        find_topbar_link(&app, "Euv").expect("clickable 'Euv' segment in top navbar");
    click_pt(&mut app, euv_topbar_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/euv");
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn docs_mobile_directory_button_opens_scoped_sidebar_drawer_and_omits_bottom_nav() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut home: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Docs Hub\n---\n");
    home.set_source_meta("README.md".to_string(), true);
    let mut euv_root: DocPage = DocPage::parse_markdown("/euv", "Euv", "# Euv\n");
    euv_root.set_source_meta("euv/README.md".to_string(), true);
    let mut euv_core: DocPage = DocPage::parse_markdown("/euv/core", "Euv", "# Core\n");
    euv_core.set_source_meta("euv/core/README.md".to_string(), true);
    let mut other_proj: DocPage = DocPage::parse_markdown("/other", "Other", "# Other\n");
    other_proj.set_source_meta("other/README.md".to_string(), true);
    let site: DocSite = DocSite::new(
        "Docs Hub".to_string(),
        "Docs".to_string(),
        vec![home, euv_root, euv_core, other_proj],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/euv/core".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(390, 844)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("docs mobile drawer app");
    let mount_state: DocsViewerState = state.clone();
    let mount_fn = move || -> NodeId { mount_docs_viewer_with_state(&mount_state) };
    let _: NodeId = app.mount(mount_fn);
    let _: FrameStats = app.step_frame().expect("mobile frame 1");
    let _: FrameStats = app.step_frame().expect("mobile frame 2");
    assert!(!state.get_catalog_drawer_open().get_untracked());
    let dir_btn_pt: Point =
        find_visible_a11y_point(&app, BTN_DIRECTORY_A11Y).expect("mobile topbar directory button");
    click_point_headless(&mut app, dir_btn_pt);
    let _: FrameStats = app.step_frame().expect("mobile drawer frame");
    assert!(
        state.get_catalog_drawer_open().get_untracked(),
        "mobile directory button inside project directory must open scoped sidebar drawer"
    );
    assert_eq!(
        state.get_active_route().get_untracked(),
        "/euv/core",
        "mobile directory button inside project directory must not jump to /directory"
    );
    assert!(
        state
            .get_catalog_row_nodes()
            .borrow()
            .contains_key("/euv/core")
    );
    assert!(
        !state
            .get_catalog_row_nodes()
            .borrow()
            .contains_key("/other")
    );
    let close_dir_pt: Point =
        find_visible_a11y_point(&app, BTN_DIRECTORY_A11Y).expect("mobile topbar dir close");
    click_point_headless(&mut app, close_dir_pt);
    let _: FrameStats = app.step_frame().expect("mobile drawer close frame");
    assert!(!state.get_catalog_drawer_open().get_untracked());
    let mut home_extra: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Docs Hub\n---\n");
    home_extra.set_source_meta("README.md".to_string(), true);
    let mut guide_leaf: DocPage = DocPage::parse_markdown("/guide", "Guide", "# Guide\n");
    guide_leaf.set_source_meta("guide.md".to_string(), false);
    let mut section_dir: DocPage = DocPage::parse_markdown("/sec", "Section", "# Section\n");
    section_dir.set_source_meta("sec/README.md".to_string(), true);
    let mut section_child: DocPage = DocPage::parse_markdown("/sec/sub", "Sub", "# Sub\n");
    section_child.set_source_meta("sec/sub.md".to_string(), false);
    let mut disabled_dir: DocPage = DocPage::parse_markdown("/empty", "Empty", "# Empty\n");
    disabled_dir.set_source_meta("empty/README.md".to_string(), true);
    let site_extra: DocSite = DocSite::new(
        "Docs Hub".to_string(),
        "Docs".to_string(),
        vec![
            home_extra,
            guide_leaf,
            section_dir,
            section_child,
            disabled_dir,
        ],
    );
    let _: Vec<String> = site_extra
        .get_pages()
        .iter()
        .map(|p: &DocPage| p.get_route().clone())
        .collect();
    let state_home: DocsViewerState = DocsViewerState::new(
        site_extra,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg_home: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg_home
        .get_mut_window()
        .set_size(1280, 820)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg_home.set_mode(AppMode::Headless);
    let mut app_home: App = App::new(cfg_home).expect("docs home tree app");
    let mount_home_state: DocsViewerState = state_home.clone();
    let mount_home_fn = move || -> NodeId { mount_docs_viewer_with_state(&mount_home_state) };
    let _: NodeId = app_home.mount(mount_home_fn);
    let _: FrameStats = app_home.step_frame().expect("home tree frame");
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn docs_home_balanced_card_rows_equal_widths_tree_directory_and_no_post_contact_search() {
    assert_eq!(DocSite::balanced_row_sizes(0, 4), Vec::<usize>::new());
    assert_eq!(DocSite::balanced_row_sizes(1, 4), vec![1]);
    assert_eq!(DocSite::balanced_row_sizes(2, 4), vec![2]);
    assert_eq!(DocSite::balanced_row_sizes(3, 4), vec![3]);
    assert_eq!(DocSite::balanced_row_sizes(4, 4), vec![4]);
    assert_eq!(DocSite::balanced_row_sizes(4, 3), vec![2, 2]);
    assert_eq!(DocSite::balanced_row_sizes(4, 2), vec![2, 2]);
    assert_eq!(DocSite::balanced_row_sizes(5, 4), vec![3, 2]);
    assert_eq!(DocSite::balanced_row_sizes(5, 3), vec![3, 2]);
    assert_eq!(DocSite::balanced_row_sizes(6, 4), vec![3, 3]);
    assert_eq!(DocSite::balanced_row_sizes(6, 3), vec![3, 3]);
    assert_eq!(DocSite::balanced_row_sizes(7, 4), vec![4, 3]);
    assert_eq!(DocSite::balanced_row_sizes(8, 4), vec![4, 4]);
    assert_eq!(DocSite::balanced_row_sizes(9, 4), vec![3, 3, 3]);
    assert_eq!(DocSite::balanced_row_sizes(10, 4), vec![2, 2, 2, 2, 2]);
    assert_eq!(DocSite::balanced_row_sizes(11, 4), vec![4, 4, 3]);
    assert_eq!(DocSite::balanced_row_sizes(12, 4), vec![4, 4, 4]);
    assert_eq!(DocSite::balanced_row_sizes(4, 1), vec![1, 1, 1, 1]);
    fn group_rects_into_rows(rects: &[Rect]) -> Vec<Vec<Rect>> {
        let mut sorted: Vec<Rect> = rects.to_vec();
        sorted.sort_by(|a: &Rect, b: &Rect| {
            a.get_y()
                .total_cmp(&b.get_y())
                .then_with(|| a.get_x().total_cmp(&b.get_x()))
        });
        let mut rows: Vec<Vec<Rect>> = Vec::new();
        for rect in sorted.into_iter() {
            if let Some(last_row) = rows.last_mut()
                && (last_row[0].get_y() - rect.get_y()).abs() <= 2.0
            {
                last_row.push(rect);
            } else {
                rows.push(vec![rect]);
            }
        }
        rows
    }
    fn find_link_rect(app_ref: &App, label: &str) -> Rect {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                        a.get_role() == A11yRole::Link && a.get_label() == label
                    }) && let Some(rect) = tree.node_screen_bounds(nid)
                    {
                        return rect;
                    }
                }
                panic!("missing visible link card for {label}");
            },
            Rect::default(),
        )
    }
    for feature_count in [2_usize, 3, 4, 5, 6] {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        UiThemeState::clear_provided();
        let mut md: String = String::from(
            "---\nhome: true\ntitle: 首页\nheroText: vshengbro\ntagline: Docs Hub\nactions:\n  - text: 快速开始\n    link: /alpha/guide\n    type: primary\n  - text: 联系我们\n    link: https://example.invalid/contact\n    type: secondary\nstats:\n  - value: WASM\n    label: Engine\n  - value: 100%\n    label: Rust\n  - value: Zero\n    label: JS\n  - value: 38\n    label: Projects\nfeatures:\n",
        );
        let mut labels: Vec<String> = Vec::with_capacity(feature_count);
        for idx in 0..feature_count {
            let title: String = format!("Feature Card {idx}");
            let detail: &str = if idx % 2 == 0 {
                "Short."
            } else {
                "Longer descriptive copy verifying strictly equal flex-basis zero widths across every sibling card in the row."
            };
            md.push_str(&format!(
                "  - title: \"{title}\"\n    details: \"{detail}\"\n    link: \"/alpha/guide\"\n"
            ));
            labels.push(title);
        }
        md.push_str("---\nWelcome.\n");
        let mut home_page: DocPage = DocPage::parse_markdown("/", "home", &md);
        home_page.set_source_meta("README.md".to_string(), true);
        let mut alpha_idx: DocPage =
            DocPage::parse_markdown("/alpha", "alpha", "---\ntitle: Alpha Dir\n---\n# Alpha\n");
        alpha_idx.set_source_meta("alpha/README.md".to_string(), true);
        let mut alpha_child: DocPage = DocPage::parse_markdown(
            "/alpha/guide",
            "alpha",
            "---\ntitle: Alpha Nested Guide\n---\n# Guide\n",
        );
        alpha_child.set_source_meta("alpha/guide.md".to_string(), false);
        let mut site: DocSite = DocSite::new(
            "vshengbro".to_string(),
            "Docs Hub".to_string(),
            vec![home_page, alpha_idx, alpha_child],
        );
        site.lang = "zh-CN".to_string();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let state: DocsViewerState = DocsViewerState::new(
            site,
            Signal::new("/".to_string()),
            Signal::new(String::new()),
            tokens,
        );
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(WindowConfig::default().set_size(1280, 1400).clone());
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("balanced home app");
        let st_mount: DocsViewerState = state.clone();
        let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
        let _: FrameStats = app.step_frame().expect("desktop home frame");
        let all_texts: Vec<String> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut txts: Vec<String> = Vec::new();
                collect_texts_ordered(tree, root_id, &mut txts);
                txts
            },
            Vec::new(),
        );
        assert!(
            all_texts.iter().any(|t: &String| t == "联系我们"),
            "contact action button should remain visible"
        );
        assert!(
            !all_texts
                .iter()
                .any(|t: &String| t == "搜索 ⌘K" || t == "Search ⌘K"),
            "redundant post-contact hero search button must be removed: {all_texts:?}"
        );
        assert!(
            find_visible_a11y_point(&app, BTN_SEARCH_A11Y).is_some(),
            "topbar search control must remain present"
        );
        assert!(
            find_visible_a11y_point(&app, "Alpha Dir").is_some(),
            "level-1 home directory tree entry must be visible"
        );
        assert!(
            find_visible_a11y_point(&app, "Alpha Nested Guide").is_none(),
            "level-2 home directory tree entry must be collapsed by default"
        );
        let viewports: [(u32, u32, usize); 3] = [(1280, 1400, 4), (768, 1600, 2), (360, 2200, 1)];
        let wid: WindowId = app.get_window_state().get_id();
        for (vp_w, vp_h, max_cols) in viewports {
            app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
            let _: FrameStats = app.step_frame().expect("viewport frame 1");
            let _: FrameStats = app.step_frame().expect("viewport frame 2");
            let rects: Vec<Rect> = labels
                .iter()
                .map(|lbl: &String| find_link_rect(&app, lbl))
                .collect();
            let rows: Vec<Vec<Rect>> = group_rects_into_rows(&rects);
            let actual_counts: Vec<usize> = rows.iter().map(Vec::len).collect();
            let expected_counts: Vec<usize> = DocSite::balanced_row_sizes(feature_count, max_cols);
            assert_eq!(
                actual_counts, expected_counts,
                "feature_count={feature_count} at {vp_w}x{vp_h} expected balanced rows {expected_counts:?}, got {actual_counts:?}"
            );
            let first_row_right: f32 = rows[0]
                .last()
                .map(|r: &Rect| r.get_x() + r.get_width())
                .unwrap_or(0.0);
            for row in rows.iter() {
                let w0: f32 = row[0].get_width();
                let h0: f32 = row[0].get_height();
                let row_right: f32 = row
                    .last()
                    .map(|r: &Rect| r.get_x() + r.get_width())
                    .unwrap_or(0.0);
                assert!(
                    (row_right - first_row_right).abs() <= 1.5,
                    "row right edge must align across rows at {vp_w}x{vp_h}: {row_right} vs {first_row_right}"
                );
                for (i, rect) in row.iter().enumerate() {
                    assert!(
                        (rect.get_width() - w0).abs() <= 1.0,
                        "sibling cards must share equal width at {vp_w}x{vp_h}: {w0} vs {}",
                        rect.get_width()
                    );
                    assert!(
                        (rect.get_height() - h0).abs() <= 1.0,
                        "sibling cards must share equal height at {vp_w}x{vp_h}: {h0} vs {}",
                        rect.get_height()
                    );
                    if i > 0 {
                        let prev: Rect = row[i - 1];
                        assert!(
                            prev.get_x() + prev.get_width() <= rect.get_x() + 0.5,
                            "cards in same row must never overlap at {vp_w}x{vp_h}: {prev:?} vs {rect:?}"
                        );
                    }
                }
            }
        }
        if feature_count == 4 {
            app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 1400, 1.0));
            let _: FrameStats = app.step_frame().expect("restore desktop");
            let sha: String = "b".repeat(64);
            let mut arts: Vec<DocsCatalogArtifact> = Vec::new();
            for idx in 0..4_usize {
                arts.push(DocsCatalogArtifact::new(
                    format!("art-{idx}"),
                    (idx + 1) as u64,
                    4096,
                    sha.clone(),
                    1_735_689_600,
                ));
            }
            let _: bool = state.get_catalog_items().set_if_changed(arts);
            let _: FrameStats = app.step_frame().expect("catalog balanced frame");
            let art_rects: Vec<Rect> = (0..4_usize)
                .map(|idx: usize| find_link_rect(&app, &format!("art-{idx}")))
                .collect();
            let art_rows: Vec<Vec<Rect>> = group_rects_into_rows(&art_rects);
            let art_counts: Vec<usize> = art_rows.iter().map(Vec::len).collect();
            assert_eq!(art_counts, vec![2, 2]);
            for row in art_rows.iter() {
                assert!((row[0].get_width() - row[1].get_width()).abs() <= 1.0);
            }
        }
    }
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn docs_password_gate_enter_unlock_ja_ko_masking_and_reactive_lock_dot() {
    for (lang, expected_btn) in [("ja-JP", "ロック解除"), ("ko-KR", "잠금 해제")] {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        UiThemeState::clear_provided();
        let locked_page: DocPage = DocPage::parse_markdown(
            "/secret/doc",
            "Secret",
            "---\ntitle: Secret Entry\npassword: mypass\nsummary: TopSecretSummaryText\n---\nHidden body.\n",
        );
        let mut site: DocSite =
            DocSite::new("Docs".to_string(), "Docs".to_string(), vec![locked_page]);
        site.set_lang(lang.to_string());
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let state: DocsViewerState = DocsViewerState::new(
            site,
            Signal::new("/secret/doc".to_string()),
            Signal::new(String::new()),
            tokens,
        );
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(WindowConfig::default().set_size(1280, 800).clone());
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("localized gate app");
        let st_mount: DocsViewerState = state.clone();
        let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
        let _: FrameStats = app.step_frame().expect("gate frame");
        let texts: Vec<String> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<String> = Vec::new();
                collect_texts_ordered(tree, root_id, &mut out);
                out
            },
            Vec::new(),
        );
        assert!(
            texts.iter().any(|t: &String| t == expected_btn),
            "password gate for {lang} must render localized button {expected_btn}, got {texts:?}"
        );
    }
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut home: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Home\n---\nHi.\n");
    home.set_source_meta("README.md".to_string(), true);
    let mut vault_idx: DocPage = DocPage::parse_markdown(
        "/vault",
        "Vault",
        "---\ntitle: Vault Index\npassword: open-sesame\nsummary: ConfidentialVaultIndexSummary\n---\nVault overview.\n",
    );
    vault_idx.set_source_meta("vault/README.md".to_string(), true);
    let mut vault_child: DocPage = DocPage::parse_markdown(
        "/vault/secret",
        "Vault",
        "---\ntitle: Vault Secret\npassword: open-sesame\nsummary: ConfidentialChildSummary\n---\nSecretBodyRevealed.\n",
    );
    vault_child.set_source_meta("vault/secret.md".to_string(), false);
    let mut pub_idx: DocPage = DocPage::parse_markdown(
        "/public",
        "Public",
        "---\ntitle: Public Section\n---\nPublic intro.\n",
    );
    pub_idx.set_source_meta("public/README.md".to_string(), true);
    let mut pub_locked_child: DocPage = DocPage::parse_markdown(
        "/public/locked-item",
        "Public",
        "---\ntitle: Locked Item\npassword: open-sesame\nsummary: ConfidentialSectionChildSummary\n---\nUnlockedItemBody.\n",
    );
    pub_locked_child.set_source_meta("public/locked-item.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "Vault Docs".to_string(),
        "Docs".to_string(),
        vec![home, vault_idx, vault_child, pub_idx, pub_locked_child],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/public".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("vault app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("public section frame");
    let section_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        !section_texts
            .iter()
            .any(|t: &String| t.contains("ConfidentialSectionChildSummary")),
        "locked child summary must be masked in section index grid"
    );
    fn count_visible_warning_dots(app_ref: &App, subtree: NodeId) -> usize {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![subtree];
                let mut dots: usize = 0;
                while let Some(nid) = stack.pop() {
                    let Some(node) = tree.get_node(nid) else {
                        continue;
                    };
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    let b: Rect = node.get_layout_box().get_bounds();
                    if (b.get_width() - 6.0).abs() <= 0.5 && (b.get_height() - 6.0).abs() <= 0.5 {
                        dots += 1;
                    }
                    stack.extend(tree.children_iter(nid));
                }
                dots
            },
            0,
        )
    }
    let sidebar_root: NodeId = state.get_sidebar_root().get();
    assert!(
        count_visible_warning_dots(&app, sidebar_root) >= 1,
        "sidebar must show lock dot for locked item before unlock"
    );
    let _: bool = state
        .get_active_route()
        .set_if_changed(DOCS_DIRECTORY_ROUTE.to_string());
    let _: FrameStats = app.step_frame().expect("directory locked frame");
    let dir_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        !dir_texts
            .iter()
            .any(|t: &String| t.contains("ConfidentialVaultIndexSummary")),
        "locked project summary must be masked on /directory"
    );
    assert!(
        count_visible_warning_dots(&app, state.get_outlet_root().get()) >= 1,
        "/directory must display lock indicators for locked pages"
    );
    let _: bool = state
        .get_active_route()
        .set_if_changed("/vault/secret".to_string());
    let _: FrameStats = app.step_frame().expect("vault secret locked frame");
    let pw_input: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::Input(_)) {
                        return Some(nid);
                    }
                }
                None
            },
            None,
        )
        .expect("password input must be visible");
    let pw_rect: Rect = app
        .get_scene()
        .node_screen_bounds(pw_input)
        .expect("password input bounds");
    click_point_headless(
        &mut app,
        Point::new(
            pw_rect.get_x() + pw_rect.get_width() * 0.5,
            pw_rect.get_y() + pw_rect.get_height() * 0.5,
        ),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, "open-sesame".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("enter unlock frame");
    assert!(
        state.is_password_unlocked("open-sesame"),
        "pressing Enter inside password gate input must unlock the page"
    );
    let unlocked_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        unlocked_texts
            .iter()
            .any(|t: &String| t.contains("SecretBodyRevealed")),
        "unlocked body must render after Enter submission"
    );
    let _: bool = state
        .get_active_route()
        .set_if_changed("/public".to_string());
    let _: FrameStats = app.step_frame().expect("public unlocked sidebar frame");
    assert_eq!(
        count_visible_warning_dots(&app, state.get_sidebar_root().get()),
        0,
        "sidebar lock dot must disappear immediately upon unlocking"
    );
}

#[test]
fn docs_cjk_percent_decoded_history_and_subpath_routing() {
    let home: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Home\n---\nHome.\n");
    let start: DocPage = DocPage::parse_markdown(
        "/guide/getting-started",
        "Guide",
        "---\ntitle: Getting Started\n---\n## Overview\n\nBody.\n",
    );
    let cjk: DocPage = DocPage::parse_markdown(
        "/指南/快速开始",
        "指南",
        "---\ntitle: 快速开始\n---\n## 概述\n\n内容。\n",
    );
    let mut site: DocSite = DocSite::new(
        "Subpath Docs".to_string(),
        "Docs".to_string(),
        vec![home, start, cjk],
    );
    site.set_locale_prefix("/en/".to_string());
    let (sub_route, sub_anchor): (String, Option<String>) =
        DocsViewerState::normalize_history_target(&site, "", "/euv/guide/getting-started");
    assert_eq!(sub_route, "/guide/getting-started");
    assert_eq!(sub_anchor, None);
    let (loc_sub_route, _): (String, Option<String>) = DocsViewerState::normalize_history_target(
        &site,
        "",
        "/pages/docs/en/guide/getting-started",
    );
    assert_eq!(loc_sub_route, "/guide/getting-started");
    let (loc_dir_route, _): (String, Option<String>) =
        DocsViewerState::normalize_history_target(&site, "", "/pages/docs/en/directory.html");
    assert_eq!(loc_dir_route, DOCS_DIRECTORY_ROUTE);
    let (cjk_route, cjk_anchor): (String, Option<String>) =
        DocsViewerState::normalize_history_target(
            &site,
            "#%E6%A6%82%E8%BF%B0",
            "/euv/%E6%8C%87%E5%8D%97/%E5%BF%AB%E9%80%9F%E5%BC%80%E5%A7%8B",
        );
    assert_eq!(cjk_route, "/指南/快速开始");
    assert_eq!(cjk_anchor.as_deref(), Some("概述"));
    let (hash_cjk_route, hash_cjk_anchor): (String, Option<String>) =
        DocsViewerState::normalize_history_target(
            &site,
            "#/%E6%8C%87%E5%8D%97/%E5%BF%AB%E9%80%9F%E5%BC%80%E5%A7%8B#%E6%A6%82%E8%BF%B0",
            "/pages/docs/en/",
        );
    assert_eq!(hash_cjk_route, "/指南/快速开始");
    assert_eq!(hash_cjk_anchor.as_deref(), Some("概述"));
    assert_eq!(
        DocsViewerState::resolve_site_root_from_pathname(
            "/pages/docs/en/guide/getting-started",
            "/en/"
        ),
        "/pages/docs/"
    );
    assert_eq!(
        DocsViewerState::resolve_site_root_from_pathname(
            "/pages/docs/en/guide/getting-started.html",
            "/en/"
        ),
        "/pages/docs/"
    );
}

#[test]
fn docs_pending_scroll_restore_works_on_no_toc_and_clears_on_route_change() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let long_body: String = "Long no-TOC documentation paragraph for vertical scroll restoration testing across home and article pages. ".repeat(60);
    let home: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        &format!("---\nhome: true\ntitle: Home\n---\n{long_body}\n\n{long_body}\n"),
    );
    let other: DocPage = DocPage::parse_markdown(
        "/guide/other",
        "Guide",
        &format!("---\ntitle: Other\n---\n## Top\n\n{long_body}\n\n## Bottom\n\n{long_body}\n"),
    );
    let site: DocSite = DocSite::new(
        "Restore Docs".to_string(),
        "Docs".to_string(),
        vec![home, other],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let _: bool = state
        .get_pending_scroll_restore()
        .set_if_changed(Some((180.0, None)));
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 500).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("restore app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("restore frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("restore frame 2");
    let home_scroll_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_vec(state.get_outlet_root().get())
                .into_iter()
                .filter(|nid: &NodeId| tree.is_node_visible(*nid))
                .filter_map(|nid: NodeId| tree.get_node(nid))
                .filter(|n: &&SceneNode| matches!(n.get_kind(), NodeKind::ScrollView))
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(
        home_scroll_y >= 100.0,
        "no-TOC Home page must restore pending_scroll_restore, got scroll_y={home_scroll_y}"
    );
    assert_eq!(state.get_pending_scroll_restore().get_untracked(), None);
    let _: bool = state
        .get_pending_scroll_restore()
        .set_if_changed(Some((240.0, Some("bottom".to_string()))));
    let _: bool = state
        .get_active_route()
        .set_if_changed("/guide/other".to_string());
    let _: FrameStats = app.step_frame().expect("route change frame");
    assert_eq!(
        state.get_pending_scroll_restore().get_untracked(),
        None,
        "in-app route change must clear pending_scroll_restore so it never bleeds"
    );
}

#[test]
fn docs_toc_emoji_shortcode_and_mobile_overlay_header_scroll_alignment() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let filler: String = "Detailed paragraph text pushing headings far down the mobile reading viewport for TOC scroll alignment testing. ".repeat(24);
    let md: String = format!(
        "---\ntitle: Emoji Guide\n---\n## :rocket: Launchpad\n\n{filler}\n\n## :sparkles: Second Target\n\n{filler}\n\n## Final Section\n\n{filler}\n"
    );
    let page: DocPage = DocPage::parse_markdown("/guide/emoji", "Guide", &md);
    let site: DocSite = DocSite::new("Emoji Docs".to_string(), "Docs".to_string(), vec![page]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/guide/emoji".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(390, 844).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::with_platform(
        cfg,
        Box::new(HeadlessPlatform::emulating(
            PlatformKind::Web,
            1.0,
            SafeAreaInsets::default(),
        )),
    )
    .expect("emoji toc app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("emoji frame 1");
    state.sync_post_layout_positions(app.get_scene());
    let _: FrameStats = app.step_frame().expect("emoji frame 2");
    let toc_label: String = state.get_site().resolved_toc_label().to_string();
    let toc_btn: Point =
        find_visible_a11y_point(&app, toc_label.as_str()).expect("inline TOC toggle");
    click_point_headless(&mut app, toc_btn);
    let second_pt: Point =
        find_visible_a11y_point(&app, ":sparkles: Second Target").expect("emoji TOC item");
    click_point_headless(&mut app, second_pt);
    let _: FrameStats = app.step_frame().expect("emoji scroll settle");
    let (heading_y, scroll_content_top, scroll_y): (f32, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut h_y: f32 = -1.0;
            let mut sc_top: f32 = 0.0;
            let mut sc_off: f32 = 0.0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                    a.get_role() == A11yRole::Heading && a.get_label().contains("Second Target")
                }) && let Some(b) = tree.node_screen_bounds(nid)
                {
                    h_y = b.get_y();
                }
            }
            for kid in tree.children_vec(state.get_outlet_root().get()) {
                if tree.is_node_visible(kid)
                    && let Some(sn) = tree.get_node(kid)
                    && matches!(sn.get_kind(), NodeKind::ScrollView)
                    && let Some(sb) = tree.node_screen_bounds(kid)
                {
                    let lb: LayoutBox = sn.get_layout_box();
                    let top_pad: f32 =
                        (lb.get_content_bounds().get_y() - lb.get_bounds().get_y()).max(0.0);
                    sc_top = sb.get_y() + top_pad;
                    sc_off = lb.get_scroll_offset().get_y();
                }
            }
            (h_y, sc_top, sc_off)
        },
        (-1.0, 0.0, 0.0),
    );
    assert!(
        scroll_y > 50.0,
        "clicking emoji shortcode TOC item must match rendered heading and scroll, got scroll_y={scroll_y}"
    );
    assert!(
        scroll_content_top >= MOBILE_HEADER_HEIGHT,
        "mobile Web overlay header must offset scroll_content_top >= {MOBILE_HEADER_HEIGHT}, got {scroll_content_top:.1}"
    );
    assert!(
        heading_y >= scroll_content_top - 1.0,
        "mobile TOC jump must land heading below overlay topbar (heading_y={heading_y:.1} < scroll_content_top={scroll_content_top:.1})"
    );
}

#[test]
fn docs_mobile_drawer_active_route_closes_and_dir_icon_matches_active_contrast() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut p0: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\nhome: true\ntitle: Mobile Home\n---\nWelcome.\n",
    );
    p0.set_source_meta("index.md".to_string(), true);
    let mut p1: DocPage = DocPage::parse_markdown(
        "/guide/start",
        "Guide",
        "---\ntitle: Active Route Item\norder: 1\n---\n## Overview\n\nBody.\n",
    );
    p1.set_source_meta("guide/start.md".to_string(), false);
    let mut p2: DocPage = DocPage::parse_markdown(
        "/guide/next",
        "Guide",
        "---\ntitle: Next Route Item\norder: 2\n---\n## Overview\n\nBody.\n",
    );
    p2.set_source_meta("guide/next.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "Mobile Docs".to_string(),
        "Docs".to_string(),
        vec![p0, p1, p2],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/guide/start".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(390, 844).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("mobile drawer app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("mobile frame");
    let _: bool = state.get_catalog_drawer_open().set_if_changed(true);
    for _ in 0..12_usize {
        let _: FrameStats = app.step_game_frame(0.016).expect("drawer settle");
    }
    let expected_active_fg: Color = tokens
        .get_palette()
        .interaction_colors(InteractionRole::OutlineSurface, true, false, false)
        .get_fg();
    let dir_icon_color: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == BTN_DIRECTORY_A11Y)
                {
                    for child_id in tree.children_vec(nid) {
                        if let Some(child_node) = tree.get_node(child_id)
                            && let Some(painter) = child_node.canvas_callback()
                        {
                            let mut dl: DisplayList = DisplayList::default();
                            (painter.borrow_mut())(Rect::new(0.0, 0.0, 17.0, 17.0), &mut dl);
                            for cmd in dl.get_commands() {
                                match cmd {
                                    DrawCommand::Line { color, .. }
                                    | DrawCommand::FillRoundedRect { color, .. }
                                    | DrawCommand::Circle { color, .. } => {
                                        return Some(*color);
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            }
            None
        },
        None,
    );
    assert_eq!(
        dir_icon_color,
        Some(expected_active_fg),
        "mobile topbar directory icon must use active foreground contrast when drawer is open"
    );
    let active_row_id: NodeId = state
        .get_catalog_row_nodes()
        .try_borrow()
        .ok()
        .and_then(|map: Ref<'_, HashMap<String, NodeId>>| map.get("/guide/start").copied())
        .expect("active catalog row id registered for /guide/start");
    let active_row_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                tree.node_screen_bounds(active_row_id).map(|r: Rect| {
                    Point::new(
                        r.get_x() + r.get_width() * 0.5,
                        r.get_y() + r.get_height() * 0.5,
                    )
                })
            },
            None,
        )
        .expect("active row screen bounds inside mobile drawer");
    click_point_headless(&mut app, active_row_pt);
    assert!(
        !state.get_catalog_drawer_open().get_untracked(),
        "tapping already-active route in mobile drawer must close drawer"
    );
}

#[test]
fn docs_directory_filtering_repacks_grid_preserves_standalone_counts_pages_and_updates_a11y() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut home: DocPage =
        DocPage::parse_markdown("/", "Home", "---\nhome: true\ntitle: Home\n---\nHome.\n");
    home.set_source_meta("README.md".to_string(), true);
    let mut standalone: DocPage = DocPage::parse_markdown(
        "/about",
        "General",
        "---\ntitle: Standalone About\n---\nAbout.\n",
    );
    standalone.set_source_meta("about.md".to_string(), false);
    let mut p_idx: DocPage = DocPage::parse_markdown(
        "/alpha",
        "Alpha",
        "---\ntitle: Alpha Project\n---\nIntro.\n",
    );
    p_idx.set_source_meta("alpha/README.md".to_string(), true);
    let mut sub_idx: DocPage = DocPage::parse_markdown(
        "/alpha/sub",
        "Alpha",
        "---\ntitle: Sub Folder\nindex: false\n---\n",
    );
    sub_idx.set_source_meta("alpha/sub/README.md".to_string(), true);
    let mut d1: DocPage = DocPage::parse_markdown(
        "/alpha/a-skip",
        "Alpha",
        "---\ntitle: Skip One\norder: 1\n---\nBody.\n",
    );
    d1.set_source_meta("alpha/a-skip.md".to_string(), false);
    let mut d2: DocPage = DocPage::parse_markdown(
        "/alpha/b-match",
        "Alpha",
        "---\ntitle: Match Zeta One\norder: 2\n---\nBody.\n",
    );
    d2.set_source_meta("alpha/b-match.md".to_string(), false);
    let mut d3: DocPage = DocPage::parse_markdown(
        "/alpha/c-skip",
        "Alpha",
        "---\ntitle: Skip Two\norder: 3\n---\nBody.\n",
    );
    d3.set_source_meta("alpha/c-skip.md".to_string(), false);
    let mut d4: DocPage = DocPage::parse_markdown(
        "/alpha/sub/d-match",
        "Alpha",
        "---\ntitle: Match Zeta Two\norder: 4\n---\nBody.\n",
    );
    d4.set_source_meta("alpha/sub/d-match.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "Dir Fix Docs".to_string(),
        "Docs".to_string(),
        vec![home, standalone, p_idx, sub_idx, d1, d2, d3, d4],
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new(DOCS_DIRECTORY_ROUTE.to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 900).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("dir fix app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("dir frame");
    let collapse_pt: Point = find_visible_a11y_point(&app, DOCS_DIR_COLLAPSE_ALL_EN)
        .expect("initially expanded toggle_all button must expose Collapse all a11y label");
    click_point_headless(&mut app, collapse_pt);
    assert!(
        find_visible_a11y_point(&app, DOCS_DIR_EXPAND_ALL_EN).is_some(),
        "after collapsing all, toggle_all a11y_label must update to Expand all"
    );
    assert!(
        find_visible_a11y_point(&app, "Standalone About").is_some(),
        "Collapse all must never hide standalone pages that lack a toggle header"
    );
    let filter_input: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(nid) && matches!(node.get_kind(), NodeKind::Input(_)) {
                        return Some(nid);
                    }
                }
                None
            },
            None,
        )
        .expect("directory filter input must be visible");
    let filter_rect: Rect = app
        .get_scene()
        .node_screen_bounds(filter_input)
        .expect("filter bounds");
    click_point_headless(
        &mut app,
        Point::new(
            filter_rect.get_x() + filter_rect.get_width() * 0.5,
            filter_rect.get_y() + filter_rect.get_height() * 0.5,
        ),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::TextInput(wid, "Match Zeta".to_string()));
    let _: FrameStats = app.step_frame().expect("filtered dir frame");
    fn find_rect(app_ref: &App, label: &str) -> Rect {
        app_ref
            .get_scene()
            .with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if tree.is_node_visible(nid)
                            && node
                                .a11y_props_ref()
                                .is_some_and(|a: &A11yProps| a.get_label() == label)
                        {
                            return tree.node_screen_bounds(nid);
                        }
                    }
                    None
                },
                None,
            )
            .unwrap_or_else(|| panic!("missing visible directory row {label}"))
    }
    let r1: Rect = find_rect(&app, "Match Zeta One");
    let r2: Rect = find_rect(&app, "Match Zeta Two");
    assert!(
        (r1.get_y() - r2.get_y()).abs() <= 2.0,
        "filtered directory items must repack into the same 2-column row without checkerboard holes: r1={r1:?}, r2={r2:?}"
    );
    assert!(
        (r1.get_width() - r2.get_width()).abs() <= 1.5,
        "repacked filtered row items must share equal width: r1={r1:?}, r2={r2:?}"
    );
    let dir_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_texts_ordered(tree, state.get_outlet_root().get(), &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        dir_texts
            .iter()
            .any(|t: &String| t == &format!("2 {DOCS_DIR_PAGES_EN}")),
        "filtered page pill must count strictly 2 matching leaf pages (excluding dir headers), got {dir_texts:?}"
    );
}

#[test]
fn docs_navbar_scrollbar_clearance_home_card_min_height_and_no_page_pad_race() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let long_detail: String = "This is a deliberately long feature card description spanning multiple wrapped lines so that min_height allows the card to grow naturally without ever clipping text vertically inside a fixed 152px container. ".repeat(3);
    let home_md: String = format!(
        "---\nhome: true\ntitle: Home\nfeatures:\n  - title: Tall Feature\n    details: \"{long_detail}\"\n    link: /guide/start\n  - title: Short Feature\n    details: \"Short.\"\n    link: /guide/start\n---\nWelcome.\n"
    );
    let home: DocPage = DocPage::parse_markdown("/", "Home", &home_md);
    let guide: DocPage = DocPage::parse_markdown(
        "/guide/start",
        "Guide",
        "---\ntitle: Start\n---\n## Section A\n\nBody.\n\n## Section B\n\nBody.\n",
    );
    let mut site: DocSite = DocSite::new(
        "Nav Docs".to_string(),
        "Docs".to_string(),
        vec![home, guide],
    );
    site.set_navbar(vec![DocNavbarItem::new(
        "Guide Nav".to_string(),
        "/guide/start".to_string(),
    )]);
    site.set_locales(vec![
        from_str::<DocLocaleConfig>("prefix: /\ndir: en\nlang: en-US\nlabel: English\n")
            .expect("en"),
        from_str::<DocLocaleConfig>("prefix: /zh/\ndir: zh\nlang: zh-CN\nlabel: 中文\n")
            .expect("zh"),
    ]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::with_platform(
        cfg,
        Box::new(HeadlessPlatform::emulating(
            PlatformKind::Web,
            1.0,
            SafeAreaInsets::default(),
        )),
    )
    .expect("polish app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("home frame");
    let (tall_h, short_h): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut th: f32 = 0.0;
            let mut sh: f32 = 0.0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(a) = node.a11y_props_ref()
                    && let Some(b) = tree.node_screen_bounds(nid)
                {
                    if a.get_label() == "Tall Feature" {
                        th = b.get_height();
                    } else if a.get_label() == "Short Feature" {
                        sh = b.get_height();
                    }
                }
            }
            (th, sh)
        },
        (0.0, 0.0),
    );
    assert!(
        tall_h > DOCS_HOME_FEATURE_CARD_HEIGHT + 4.0,
        "tall Home feature card must grow past fixed 152px min_height without clipping, got {tall_h}"
    );
    assert!(
        (tall_h - short_h).abs() <= 1.5,
        "sibling feature cards in same row must stretch to match tallest height: tall={tall_h}, short={short_h}"
    );
    let nav_pt: Point =
        find_visible_a11y_point(&app, "Guide Nav").expect("configured navbar link must render");
    click_point_headless(&mut app, nav_pt);
    assert_eq!(state.get_active_route().get_untracked(), "/guide/start");
    let _: bool = state.get_locale_menu_open().set_if_changed(true);
    let _: bool = state.get_cmd_open().set_if_changed(true);
    let _: FrameStats = app.step_frame().expect("overlays frame");
    let (toc_pad_r, dropdown_pad_r, cmd_pad_r): (f32, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut toc_r: f32 = 0.0;
            let mut drop_r: f32 = 0.0;
            let mut cmd_r: f32 = 0.0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() || !matches!(node.get_kind(), NodeKind::ScrollView) {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let pad_r: f32 = node.style_ref().get_layout().get_padding().get_right();
                let parent_a11y: Option<(A11yRole, String)> = node
                    .parent_id()
                    .and_then(|pid: NodeId| tree.get_node(pid))
                    .and_then(|pn: &SceneNode| {
                        pn.a11y_props_ref()
                            .map(|a: &A11yProps| (a.get_role(), a.get_label().clone()))
                    });
                if let Some((A11yRole::Menu, _)) = parent_a11y {
                    drop_r = drop_r.max(pad_r);
                } else if (node.get_layout_box().get_bounds().get_width() - DOCS_RIGHT_TOC_WIDTH)
                    .abs()
                    <= 4.0
                {
                    toc_r = toc_r.max(pad_r);
                } else if let Some(pid) = node.parent_id()
                    && tree.children_vec(pid).into_iter().any(|sib: NodeId| {
                        tree.get_node(sib)
                            .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Input(_)))
                    })
                {
                    let mut anc: Option<NodeId> = Some(pid);
                    let mut in_dialog: bool = false;
                    while let Some(aid) = anc {
                        if tree.get_node(aid).is_some_and(|n: &SceneNode| {
                            n.a11y_props_ref()
                                .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Dialog)
                        }) {
                            in_dialog = true;
                            break;
                        }
                        anc = tree.get_node(aid).and_then(SceneNode::parent_id);
                    }
                    if in_dialog {
                        cmd_r = cmd_r.max(pad_r);
                    }
                }
                let _: NodeId = nid;
            }
            (toc_r, drop_r, cmd_r)
        },
        (0.0, 0.0, 0.0),
    );
    assert!(
        toc_pad_r >= 8.0,
        "right TOC scroll needs >= 8px right padding, got {toc_pad_r}"
    );
    assert!(
        dropdown_pad_r >= 8.0,
        "dropdown scroll needs >= 8px right padding, got {dropdown_pad_r}"
    );
    assert!(
        cmd_pad_r >= 8.0,
        "EuvCommand scroll needs >= 8px right padding, got {cmd_pad_r}"
    );
    let _: bool = state.get_locale_menu_open().set_if_changed(false);
    let _: bool = state.get_cmd_open().set_if_changed(false);
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().expect("mobile resize frame 1");
    let _: FrameStats = app.step_frame().expect("mobile resize frame 2");
    let mobile_scroll_top_pad: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_vec(state.get_outlet_root().get())
                .into_iter()
                .filter(|nid: &NodeId| tree.is_node_visible(*nid))
                .filter_map(|nid: NodeId| tree.get_node(nid))
                .filter(|n: &&SceneNode| matches!(n.get_kind(), NodeKind::ScrollView))
                .map(|n: &SceneNode| n.style_ref().get_layout().get_padding().get_top())
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(
        mobile_scroll_top_pad >= MOBILE_HEADER_HEIGHT,
        "EuvAppShell mobile overlay top padding must not be clobbered by page_pad_effect, got {mobile_scroll_top_pad}"
    );
}

thread_local! {
    static TEST_OPENED_EXTERNAL_URLS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn record_test_external_url_bridge(action: &str, payload: &str, _extra: &str) -> bool {
    if action == NATIVE_ACTION_OPEN_URL {
        TEST_OPENED_EXTERNAL_URLS.with(|slot: &RefCell<Vec<String>>| {
            if let Ok(mut list) = slot.try_borrow_mut() {
                list.push(payload.to_string());
            }
        });
        true
    } else {
        false
    }
}

#[test]
fn docs_native_post_frame_hook_drains_cross_page_anchor_and_external_links_dispatch() {
    let mut long_body: String = String::from("# Target Guide\n\n## Intro\n\n");
    for idx in 0..40 {
        long_body.push_str(&format!(
            "Paragraph {idx} providing vertical height for post-frame anchor scroll testing.\n\n"
        ));
    }
    long_body.push_str("## Deep Target\n\nLanded cleanly via post-frame sync.\n");
    let mut home_page: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\ntitle: Home\nhome: true\nfeatures:\n  - title: External Repo\n    details: Opens project repo.\n    link: https://example.com/repo\n---\nWelcome.\n",
    );
    home_page.set_source_meta("README.md".to_string(), true);
    let mut target_page: DocPage = DocPage::parse_markdown("/guide/target", "Guide", &long_body);
    target_page.set_source_meta("guide/target.md".to_string(), false);
    let mut site: DocSite = DocSite::new(
        "Native Hook Site".to_string(),
        "Post frame".to_string(),
        vec![home_page, target_page],
    );
    let _: &mut DocSite = site.set_footer("MIT | [Docs](https://example.com/footer)".to_string());
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(
        site,
        Signal::new("/".to_string()),
        Signal::new(String::new()),
        tokens,
    );
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("native hook app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("native hook initial frame");
    SystemCapabilities::register_native_action_bridge(record_test_external_url_bridge);
    TEST_OPENED_EXTERNAL_URLS.with(|slot: &RefCell<Vec<String>>| {
        if let Ok(mut list) = slot.try_borrow_mut() {
            list.clear();
        }
    });
    let feat_pt: Point =
        find_visible_a11y_point(&app, "External Repo").expect("home feature card point");
    click_point_headless(&mut app, feat_pt);
    navigate_doc_href_in_state("https://example.com/direct", &state);
    let recorded_urls: Vec<String> =
        TEST_OPENED_EXTERNAL_URLS.with(|slot: &RefCell<Vec<String>>| {
            slot.try_borrow()
                .map(|list: Ref<'_, Vec<String>>| list.clone())
                .unwrap_or_default()
        });
    assert!(
        recorded_urls
            .iter()
            .any(|u: &String| u == "https://example.com/repo"),
        "home feature external card must invoke native open_docs_external_url, got {recorded_urls:?}"
    );
    assert!(
        recorded_urls
            .iter()
            .any(|u: &String| u == "https://example.com/direct"),
        "navigate_doc_href_in_state must invoke native open_docs_external_url, got {recorded_urls:?}"
    );
    navigate_doc_href_in_state("/guide/target#deep-target", &state);
    assert!(
        state.get_pending_post_layout_sync().get(),
        "cross-page anchor click must queue pending_post_layout_sync"
    );
    let post_state: DocsViewerState = state.clone();
    let _: FrameStats = app
        .run_frames_with_post_frame(Some(2), move |scene: &SceneHandle| {
            drain_docs_post_layout_sync(&post_state, scene);
        })
        .expect("run_frames_with_post_frame must succeed");
    assert!(
        !state.get_pending_post_layout_sync().get(),
        "post-frame callback must drain pending_post_layout_sync"
    );
    assert_eq!(
        state.get_active_toc_slug().get_untracked(),
        "deep-target",
        "cross-page anchor must activate target heading slug in native loop"
    );
    let target_scroll_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_vec(state.get_outlet_root().get())
                .into_iter()
                .filter(|nid: &NodeId| tree.is_node_visible(*nid))
                .filter_map(|nid: NodeId| tree.get_node(nid))
                .filter(|n: &&SceneNode| matches!(n.get_kind(), NodeKind::ScrollView))
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .fold(0.0_f32, f32::max)
        },
        0.0,
    );
    assert!(
        target_scroll_y > 100.0,
        "native run_frames_with_post_frame must scroll cross-page anchor into view, got {target_scroll_y}"
    );
}

#[test]
fn docs_catalog_probe_classification_subpath_root_and_pager_breakpoint() {
    assert_eq!(
        classify_catalog_response(404, Some("text/html"), "<html>404</html>"),
        DocsCatalogProbeOutcome::NotHosted
    );
    assert_eq!(
        classify_catalog_response(
            200,
            Some("text/html; charset=utf-8"),
            "<!doctype html><html></html>"
        ),
        DocsCatalogProbeOutcome::NotHosted
    );
    assert_eq!(
        classify_catalog_response(405, Some("application/json"), "{\"error\":\"method\"}"),
        DocsCatalogProbeOutcome::NotHosted
    );
    assert!(matches!(
        classify_catalog_response(200, Some("application/json"), "{\"success\":false}"),
        DocsCatalogProbeOutcome::Error(_)
    ));
    let valid_sha: String = "a".repeat(64);
    let valid_json: String = format!(
        r#"{{"success":true,"items":[{{"name":"euv","fileCount":12,"totalBytes":4096,"sha256":"{valid_sha}","updatedAt":1735689600}}]}}"#
    );
    match classify_catalog_response(200, Some("application/json"), &valid_json) {
        DocsCatalogProbeOutcome::Available(items) => {
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].get_name(), "euv");
        }
        other => panic!("expected Available catalog outcome, got {other:?}"),
    }
    let mut home: DocPage = DocPage::parse_markdown("/", "Home", "# Home\n");
    home.set_source_meta("README.md".to_string(), true);
    let mut guide: DocPage = DocPage::parse_markdown("/guide/start", "Guide", "# Start\n");
    guide.set_source_meta("guide/start.md".to_string(), false);
    let root_site: DocSite = DocSite::new(
        "Subpath Root".to_string(),
        String::new(),
        vec![home.clone(), guide.clone()],
    );
    assert_eq!(
        resolve_site_root_for_site(&root_site, "/euv/guide/start"),
        "/euv/"
    );
    assert_eq!(
        resolve_site_root_for_site(&root_site, "/pages/docs/guide/start"),
        "/pages/docs/"
    );
    assert_eq!(resolve_site_root_for_site(&root_site, "/guide/start"), "/");
    let mut loc_site: DocSite = DocSite::new(
        "Locale Subpath".to_string(),
        String::new(),
        vec![home, guide],
    );
    let _: &mut DocSite = loc_site.set_locale_prefix("/en/".to_string());
    assert_eq!(
        resolve_site_root_for_site(&loc_site, "/pages/docs/en/guide/start"),
        "/pages/docs/"
    );
    let mut win_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win_cfg.set_size(599, 700);
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win_cfg).set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("headless pager app");
    let route_sig: Signal<String> = Signal::new("/guide/mid".to_string());
    let pager_id_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let pager_slot_mount: Rc<Cell<NodeId>> = Rc::clone(&pager_id_slot);
    let _: NodeId = app.mount(move || {
        let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
        let pager: NodeId = EuvDocPager::new(
            Some(EuvDocPagerLink::new(
                "/guide/prev".to_string(),
                "Prev Page".to_string(),
                "Guide".to_string(),
            )),
            Some(EuvDocPagerLink::new(
                "/guide/next".to_string(),
                "Next Page".to_string(),
                "Guide".to_string(),
            )),
            route_sig,
            tok,
        )
        .stack_breakpoint(DOCS_PAGER_STACK_BREAKPOINT)
        .mount();
        pager_slot_mount.set(pager);
        pager
    });
    let _: FrameStats = app.step_frame().expect("pager 599px frame");
    let cols_599: u16 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pager_id_slot.get())
                .map(|n: &SceneNode| n.style_ref().get_layout().get_grid_columns())
                .unwrap_or(0)
        },
        0,
    );
    assert_eq!(cols_599, 1, "EuvDocPager must stack to 1 column at 599px");
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 600, 700));
    app.dispatch_window_event(WindowEvent::Resized(wid, 600, 700, 1.0));
    let _: FrameStats = app.step_frame().expect("pager 600px frame");
    let cols_600: u16 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(pager_id_slot.get())
                .map(|n: &SceneNode| n.style_ref().get_layout().get_grid_columns())
                .unwrap_or(0)
        },
        0,
    );
    assert_eq!(cols_600, 2, "EuvDocPager must split to 2 columns at 600px");
}

#[test]
fn docs_viewer_covers_password_locales_enter_reject_toc_shortcodes_and_history_edges() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    assert!(matches!(
        classify_catalog_response(500, Some("application/json"), "{\"error\":\"fail\"}"),
        DocsCatalogProbeOutcome::Error(_)
    ));
    assert_eq!(
        classify_catalog_response(500, Some("text/plain"), "server error"),
        DocsCatalogProbeOutcome::NotHosted
    );
    open_docs_external_url("javascript:alert(1)", false);
    open_docs_external_url("", true);
    let mut home: DocPage = DocPage::parse_markdown(
        "/",
        "Home",
        "---\ntitle: Home\n---\n# Home\n\n## :rocket: Launch: Overview\n\nText A.\n\n## Alpha: Beta!\n\nText B.\n\n## Exact Match\n\nText C.\n",
    );
    home.set_source_meta("README.md".to_string(), true);
    let mut locked: DocPage = DocPage::parse_markdown(
        "/vault",
        "Vault",
        "---\ntitle: Vault\npassword: s3cr3t\n---\n# Vault\n\nVault unlocked body.\n",
    );
    locked.set_source_meta("vault.md".to_string(), false);
    let mut site: DocSite = DocSite::new(
        "Viewer Cov".to_string(),
        "Desc".to_string(),
        vec![home, locked],
    );
    site.set_locales(vec![DocLocaleConfig {
        prefix: "/custom-loc/".to_string(),
        dir: "customdir".to_string(),
        lang: "zh-CN".to_string(),
        label: "Custom".to_string(),
        ..DocLocaleConfig::default()
    }]);
    assert_eq!(
        resolve_site_root_for_site(&site, "/sub/index.html"),
        "/sub/"
    );
    assert_eq!(
        resolve_site_root_for_site(&site, "/sub/vault.html"),
        "/sub/"
    );
    assert_eq!(
        resolve_site_root_for_site(&site, "/only-unknown/segment"),
        "/only-unknown/segment/"
    );
    let (h_rel, h_anchor): (String, Option<String>) =
        normalize_docs_history_target(&site, "#customdir/vault#sec-1", "/");
    assert_eq!(h_rel, "/vault");
    assert_eq!(h_anchor.as_deref(), Some("sec-1"));
    let (h_miss, h_miss_a): (String, Option<String>) =
        normalize_docs_history_target(&site, "#missing/route#sec", "/");
    assert_eq!(h_miss, "/");
    assert!(h_miss_a.is_none());
    let (h_loc_pref, _): (String, Option<String>) =
        normalize_docs_history_target(&site, "#/custom-loc/vault", "/");
    assert_eq!(h_loc_pref, "/vault");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    for lang_code in ["zh-CN", "ja-JP", "ko-KR"] {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        UiThemeState::clear_provided();
        let mut loc_site: DocSite = site.clone();
        loc_site.set_lang(lang_code.to_string());
        let state: DocsViewerState = DocsViewerState::new(
            loc_site,
            Signal::new("/vault".to_string()),
            Signal::new(String::new()),
            tokens,
        );
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(WindowConfig::default().set_size(1280, 800).clone());
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("locked locale viewer");
        let wid: WindowId = app.get_window_state().get_id();
        let st_m: DocsViewerState = state.clone();
        let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_m));
        let _: FrameStats = app.step_frame().expect("locked frame 1");
        let pw_input_opt: Option<NodeId> = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive() && matches!(node.get_kind(), NodeKind::Input(_)) {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if tree.is_node_visible(nid) {
                            return Some(nid);
                        }
                    }
                }
                None
            },
            None,
        );
        let pw_input: NodeId = pw_input_opt.expect("visible password input");
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(pw_input));
            },
            (),
        );
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
        ));
        let _: FrameStats = app.step_frame().expect("wrong password enter");
        assert!(!state.is_password_unlocked("s3cr3t"));
        if lang_code == "zh-CN" {
            let _: bool = state.get_active_route().set_if_changed("/".to_string());
            let _: FrameStats = app.step_frame().expect("home toc frame 1");
            state.sync_post_layout_positions(app.get_scene());
            let _: FrameStats = app.step_frame().expect("home toc frame 2");
        }
    }
    ReactiveRuntime::reset();
}
