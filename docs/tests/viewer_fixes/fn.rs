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
fn docs_footer_renders_icp_inline_directly_after_mit_license() {
    let mut site: DocSite = DocSite::new("vshengbro".to_string(), "docs".to_string(), Vec::new());
    site.set_footer("MIT 许可 | 基于 euv + euv-ui 构建".to_string());
    site.set_footer_link("https://github.com/euv-dev/euv".to_string());
    let icp: DocFooterItem = DocFooterItem::new(
        "皖ICP备2026006804号".to_string(),
        "https://beian.miit.gov.cn/".to_string(),
        String::new(),
        String::new(),
    );
    site.set_footer_items(vec![icp]);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1200, 800).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let footer_root: NodeId = app.mount(move || mount_docs_footer(&site, tokens));
    let _: FrameStats = app.step_frame().expect("frame");
    let (row_count, texts): (usize, Vec<String>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let root_kids: Vec<NodeId> = tree.children_vec(footer_root);
            let mut txts: Vec<String> = Vec::new();
            collect_texts_ordered(tree, footer_root, &mut txts);
            (root_kids.len(), txts)
        },
        (0, Vec::new()),
    );
    assert_eq!(row_count, 2);
    let mit_pos: usize = texts
        .iter()
        .position(|t: &String| t.contains("MIT 许可"))
        .expect("MIT license text present");
    let icp_pos: usize = texts
        .iter()
        .position(|t: &String| t.contains("皖ICP备2026006804号"))
        .expect("ICP filing text present");
    assert!(mit_pos < icp_pos);
    assert!(icp_pos - mit_pos <= 2);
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
