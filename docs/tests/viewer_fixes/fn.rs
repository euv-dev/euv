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
            .is_some_and(|s: &(String, String, bool, String, String)| {
                s.0 == "皖ICP备2026006804号" && s.1 == "https://beian.miit.gov.cn/" && s.2
            }),
        "ICP item must be strictly last: {segs:?}"
    );
    for non_icp in segs[..segs.len() - 1].iter() {
        assert_eq!(non_icp.1.as_str(), "https://github.com/euv-dev/euv");
        assert!(!non_icp.2);
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1200, 800).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let footer_root: NodeId = app.mount(move || mount_docs_footer(&site, tokens));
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
                    for i in 0..items.len() {
                        let is_pipe: bool = tree.get_node(items[i]).is_some_and(
                            |n: &SceneNode| matches!(n.get_kind(), NodeKind::Text(t) if t == "|"),
                        );
                        if is_pipe && i > 0 && i + 1 < items.len() {
                            let prev_r: Rect =
                                tree.node_screen_bounds(items[i - 1]).unwrap_or_default();
                            let sep_r: Rect = tree.node_screen_bounds(items[i]).unwrap_or_default();
                            let next_r: Rect =
                                tree.node_screen_bounds(items[i + 1]).unwrap_or_default();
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
        !texts.iter().any(|t: &String| t.contains('·')),
        "footer must never use middle-dot separators: {texts:?}"
    );
    let pipe_count: usize = texts.iter().filter(|t: &&String| t.as_str() == "|").count();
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
    assert_eq!(resolve_locale_switch_href("/", "/en/"), "./en/");
    assert_eq!(resolve_locale_switch_href("/en/", "/"), "../");
    assert_eq!(resolve_locale_switch_href("/en/", "/ja/"), "../ja/");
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
    let parsed: Vec<DocsCatalogArtifact> =
        parse_catalog_artifacts_json(&payload).expect("nested data envelope must parse");
    assert_eq!(parsed.len(), 4);
    assert_eq!(parsed[0].get_name(), "docs");
    assert_eq!(parsed[1].get_name(), "docs-pages/docs");
    assert_eq!(parsed[1].get_file_count(), 142);
    assert_eq!(parsed[2].get_name(), "euv");
    assert_eq!(parsed[3].get_name(), "euv-dev/euv");
    let err_payload: &str = r#"{"success": false, "data": {"count": 0, "artifacts": []}}"#;
    assert!(parse_catalog_artifacts_json(err_payload).is_err());
}

fn find_visible_a11y_point(app: &App, label: &str) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if !n.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if n.a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label().as_str() == label)
                {
                    let b: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                    if b.get_width() > 2.0 && b.get_height() > 2.0 {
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
}

fn click_point_headless(app: &mut App, pt: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(pt.get_x(), pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(pt.get_x(), pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(pt.get_x(), pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("click frame");
}

#[test]
fn docs_home_cards_have_zero_open_button_and_click_opens_new_tab() {
    reset_reactive_runtime();
    let home_md: &str = "---\nhome: true\ntitle: 首页\nheroText: vshengbro\nfeatures:\n  - title: euv Framework\n    details: Zero-WebView Rust UI\n    link: https://github.com/euv-dev/euv\n---\n";
    let home_page: DocPage = parse_markdown_page("/", "General", home_md);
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
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 800).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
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
        !all_texts.iter().any(|t: &String| t.trim() == "Open"),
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
    reset_reactive_runtime();
    let p_home: DocPage = parse_markdown_page(
        "/",
        "General",
        "---\ntitle: Home\n---\n# Home\n\nWelcome.\n",
    );
    let p_guide: DocPage = parse_markdown_page(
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
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1440, 900).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let st_mount: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame");
    let has_sidebar_input: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, n): (usize, &SceneNode)| {
                    if !n.get_alive() {
                        return false;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    tree.is_node_visible(nid) && matches!(n.get_kind(), NodeKind::Input(_))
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
    assert_eq!(state.get_last_locale_href().get_untracked(), "./en/");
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
    reset_reactive_runtime();
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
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
    let site: DocSite = load_doc_site(&tmp_dir).expect("load nested tree");
    let _: io::Result<()> = fs::remove_dir_all(&tmp_dir);
    let tree: Vec<DocCatalogNode> = site.catalog_tree();
    assert_eq!(tree[0].try_get_route().as_deref(), Some("/"));
    let euv_dir: &DocCatalogNode = tree
        .iter()
        .find(|n: &&DocCatalogNode| n.get_key() == "euv")
        .expect("euv dir");
    assert!(euv_dir.get_is_dir());
    assert!(euv_dir.get_has_own_content());
    assert_eq!(
        euv_dir
            .get_children()
            .last()
            .map(|c: &DocCatalogNode| c.get_title().as_str()),
        Some("开源许可证"),
        "order: 999 LICENSE.md must sort last"
    );
    let core_dir: &DocCatalogNode = euv_dir
        .get_children()
        .iter()
        .find(|n: &&DocCatalogNode| n.get_key() == "euv/core")
        .expect("euv/core dir");
    assert!(core_dir.get_index_disabled());
    assert_eq!(core_dir.get_children().len(), 1);
    assert_eq!(core_dir.get_children()[0].get_title(), "应用框架");
    let essay_dir: &DocCatalogNode = tree
        .iter()
        .find(|n: &&DocCatalogNode| n.get_key() == "essay")
        .expect("essay dir");
    assert!(!essay_dir.get_has_own_content());
    assert_eq!(
        essay_dir.try_get_first_child_route().as_deref(),
        Some("/essay/public/hello")
    );
    let private_dir: &DocCatalogNode = essay_dir
        .get_children()
        .iter()
        .find(|n: &&DocCatalogNode| n.get_key() == "essay/private")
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
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 800).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let st_mount: DocsViewerState = state.clone();
    let root_id: NodeId = app.mount(move || mount_docs_viewer_with_state(&st_mount));
    let _: FrameStats = app.step_frame().expect("frame");
    assert!(
        find_visible_a11y_point(&app, "架构").is_some(),
        "sticky right tree TOC must be visible at 1280px"
    );
    let essay_pt: Point = find_visible_a11y_point(&app, "随笔").expect("essay dir node");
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
            .any(|t: &String| t.contains("Secret diary content"))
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
            .any(|t: &String| t.contains("Secret diary content"))
    );
}
