use super::*;

#[test]
fn markdown_parser_extracts_frontmatter_toc_and_code_blocks() {
    let sample: &str = "---\ntitle: Architecture\norder: 2\ntagline: Native 7-platform runtime\n---\n\n## Core Engine\n\nUnified retained scene graph.\n\n```rust\nlet sig = Signal::new(42);\n```\n\n- Zero WebView\n  - Nested child item\n- Bit-identical rendering\n";
    let page: DocPage = DocPage::parse_markdown("/guide/architecture", "guide", sample);
    assert_eq!(page.get_title(), "Architecture");
    assert_eq!(page.get_order(), 2);
    assert_eq!(page.get_summary(), "Native 7-platform runtime");
    assert_eq!(page.get_toc().len(), 1);
    assert_eq!(page.get_toc()[0].get_slug(), "core-engine");
    assert!(page.get_blocks().len() >= 5);
    assert!(
        page.get_blocks()
            .iter()
            .any(|blue_val: &DocBlock| matches!(blue_val, DocBlock::ListItem(source_val) if source_val.contains("Zero WebView")))
    );
    assert!(
        page.get_blocks().iter().any(
            |byte_val: &DocBlock| matches!(byte_val, DocBlock::ListItem(scale_val) if scale_val.contains("Nested child item"))
        )
    );
}

#[test]
fn markdown_html_preserves_inline_rich_syntax_unicode_slugs_and_blocks_xss() {
    let base: PathBuf = env::temp_dir().join("euv_docs_rich_markdown_test");
    drop(fs::remove_dir_all(&base));
    let src: PathBuf = base.join("src");
    let out: PathBuf = src.join("custom-site-out");
    fs::create_dir_all(src.join("guide")).unwrap();
    fs::write(src.join("guide/diagram.svg"), "<svg></svg>").unwrap();
    fs::write(
        src.join("README.md"),
        "---\nsite:\n  title: Hyper Docs <Test>\n---\n\n# Hyper Docs <Test>\n\nFirst intro paragraph with **bold**, *italic*, ~~strike~~, `inline_code()`, [Guide](./guide/features.md), and [Web](https://example.com).\n",
    )
    .unwrap();
    fs::write(
        src.join("guide/features.md"),
        "# Features\n\n## 标题导航\n\n## Overview {#custom-id}\n\n## Overview\n\n1. Ordered one\n2. Ordered two\n\n- [x] Done item\n- [ ] Todo item\n\n| Col A | Col B | Col C |\n| :--- | :---: | ---: |\n| left | center | right |\n\n::: tip Pro Tip\nUse **clean URLs** and `euv docs`.\n:::\n\n::: details Expand Code\n```rust\nfn main() {}\n```\n:::\n\n![Arch](./diagram.svg)\n\n[Bad](javascript:alert(1))\n\n<script>alert('xss')</script>\n",
    )
    .unwrap();
    let mut opts: DocsBuildOptions = DocsBuildOptions::default();
    opts.set_base_url("/docs".to_string());
    let report: GeneratedSiteReport = build_docs_bundle(&src, &out, &opts).unwrap();
    assert_eq!(report.get_page_count(), 2);
    let home_html: String = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(home_html.contains("<strong>bold</strong>"));
    assert!(home_html.contains("<em>italic</em>"));
    assert!(home_html.contains("<del>strike</del>"));
    assert!(home_html.contains("<code>inline_code()</code>"));
    assert!(home_html.contains("href=\"/docs/guide/features/\""));
    assert!(home_html.contains("target=\"_blank\" rel=\"noopener noreferrer\""));
    assert!(home_html.contains("https://devhub.vip/pages/docs/img/euv.png"));
    assert!(home_html.contains("<span class=\"brand-mark\">H</span>"));
    assert!(!home_html.contains("<p class=\"lead\">"));
    let feat_html: String = fs::read_to_string(out.join("guide/features/index.html")).unwrap();
    assert!(feat_html.contains("id=\"标题导航\""));
    assert!(feat_html.contains("id=\"custom-id\""));
    assert!(feat_html.contains("id=\"overview\""));
    assert!(feat_html.contains("<ol>"));
    assert!(feat_html.contains("type=\"checkbox\" disabled checked"));
    assert!(feat_html.contains("style=\"text-align:center\""));
    assert!(feat_html.contains("style=\"text-align:right\""));
    assert!(feat_html.contains("class=\"callout callout-tip\""));
    assert!(feat_html.contains("<details class=\"callout callout-details\">"));
    assert!(feat_html.contains("src=\"/docs/guide/diagram.svg\""));
    assert!(out.join("guide/diagram.svg").exists());
    let readme_h2: DocPage = DocPage::parse_markdown(
        "/",
        "General",
        "<center>\n\n## euv\n\n</center>\n\n[Api Docs](https://docs.rs/euv)\n\n## Highlights\n\nFast native UI.\n",
    );
    assert_eq!(readme_h2.get_title(), "euv");
    assert_eq!(readme_h2.get_toc().len(), 1);
    assert_eq!(readme_h2.get_toc()[0].get_title(), "Highlights");
    let readme_site: DocSite = DocSite::new("euv".to_string(), "desc".to_string(), vec![readme_h2]);
    let readme_html: String =
        DocsBuildOptions::render_page_html(&readme_site, &readme_site.get_pages()[0], "now");
    assert!(!readme_html.contains("<h2 id=\"euv\">"));
    assert!(!readme_html.contains("<p class=\"lead\">"));
    assert!(readme_html.contains("<h2 id=\"highlights\">"));
    assert!(
        readme_html.contains(
            "<img class=\"brand-logo\" src=\"https://devhub.vip/pages/docs/img/euv.png\""
        )
    );
    assert!(!feat_html.contains("href=\"javascript:"));
    assert!(!feat_html.contains("<script>alert('xss')</script>"));
    assert!(feat_html.contains("&lt;script&gt;alert('xss')&lt;/script&gt;"));
    assert!(!feat_html.contains("res.innerHTML="));
    for entry_res in fs::read_dir(&out).unwrap() {
        let entry: DirEntry = entry_res.unwrap();
        let name: String = entry.file_name().to_string_lossy().into_owned();
        assert!(!name.ends_with(".js"));
    }
    drop(fs::remove_dir_all(&base));
}

#[test]
fn docs_loader_viewer_and_static_generator_work_end_to_end() {
    ReactiveRuntime::reset();
    let docs_root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/en");
    let site: DocSite = DocSite::load(&docs_root).unwrap();
    assert!(!site.get_pages().is_empty());
    let hits: Vec<&DocPage> = site.search("Getting Started");
    assert!(!hits.is_empty());
    let stats: FrameStats = DocsViewerState::render_smoke(&site, true).unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 4);
    let out_dir: PathBuf = env::temp_dir().join("euv_docs_test_bundle");
    drop(fs::remove_dir_all(&out_dir));
    let report: GeneratedSiteReport =
        build_docs_bundle(&docs_root, &out_dir, &DocsBuildOptions::default()).unwrap();
    assert_eq!(report.get_page_count(), site.get_pages().len());
    assert!(Path::new(report.get_index_path()).exists());
    assert!(out_dir.join("index.html").exists());
    assert!(out_dir.join("sitemap.xml").exists());
    let home_html: String = fs::read_to_string(out_dir.join("index.html")).unwrap();
    assert!(home_html.contains("euv-search"));
    assert!(home_html.contains("On this page"));
    let syntax_html: String =
        fs::read_to_string(out_dir.join("guide/markdown-syntax/index.html")).unwrap();
    assert!(syntax_html.contains("#EBEEF5"));
    assert!(syntax_html.contains("#282C34"));
    assert!(syntax_html.contains("#6D28D9"));
    assert!(syntax_html.contains("#A78CFA"));
    assert!(syntax_html.contains("tok-kw"));
    assert!(syntax_html.contains("tok-fn"));
    assert!(syntax_html.contains("tok-add"));
    assert!(syntax_html.contains("tok-del"));
    assert!(syntax_html.contains("callout-note"));
    assert!(syntax_html.contains("callout-tip"));
    assert!(syntax_html.contains("callout-important"));
    assert!(syntax_html.contains("callout-warning"));
    assert!(syntax_html.contains("callout-caution"));
    assert!(syntax_html.contains("<dl>"));
    assert!(syntax_html.contains("math-inline"));
    assert!(syntax_html.contains("math-display"));
    assert!(syntax_html.contains("<mark>extended highlights</mark>"));
    assert!(syntax_html.contains("<sup>16</sup>"));
    assert!(syntax_html.contains("<sub>2</sub>"));
    assert!(syntax_html.contains("🚀"));
    assert!(syntax_html.contains("mermaid-card"));
    assert!(syntax_html.contains("<svg "));
    assert!(syntax_html.contains("pipeline-diagram.svg"));
    assert!(out_dir.join("guide/pipeline-diagram.svg").exists());
    let sys_events_html: String =
        fs::read_to_string(out_dir.join("guide/system-events/index.html")).unwrap();
    assert!(sys_events_html.contains("#[component] lifecycle callbacks"));
    for entry_res in fs::read_dir(&out_dir).unwrap() {
        let entry: DirEntry = entry_res.unwrap();
        let name: String = entry.file_name().to_string_lossy().into_owned();
        assert!(!name.ends_with(".js"));
    }
    drop(fs::remove_dir_all(&out_dir));
}

#[test]
fn docs_showcase_viewer_supports_reactive_routes_search_toc_pager_and_theme() {
    ReactiveRuntime::reset();
    let home_md: &str = "---\nhome: true\ntitle: DevHub Docs\ntagline: Native Rust cross-platform documentation\nhero_text: DevHub\nactions:\n  - text: Get Started\n    link: /guide/start\n    primary: true\nstats:\n  - value: 13\n    label: Platform Targets\nfeatures:\n  - title: Zero WebView\n    details: Direct vector rendering.\n---\n\n# DevHub Docs\n\nWelcome to the native showcase documentation.\n";
    let start_md: &str = "---\ntitle: Getting Started\norder: 1\nupdated: 2026-11-28\n---\n\n# Getting Started\n\n## Install\n\nInstall `euv-docs`.\n\n## Run\n\nRun the live viewer.\n";
    let advanced_md: &str = "---\ntitle: Advanced Guide\norder: 2\n---\n\n# Advanced Guide\n\n## Tuning\n\nTune performance.\n";
    let api_md: &str = "---\ntitle: Signals API\norder: 1\n---\n\n# Signals API\n\n## Reactive Core\n\nFine-grained signals.\n";
    let mut site: DocSite = DocSite::new(
        "euv".to_string(),
        "Native UI Docs".to_string(),
        vec![
            DocPage::parse_markdown("/", "Home", home_md),
            DocPage::parse_markdown("/guide/start", "Guide", start_md),
            DocPage::parse_markdown("/guide/advanced", "Guide", advanced_md),
            DocPage::parse_markdown("/api/signals", "API", api_md),
        ],
    );
    site.lang = "en-US".to_string();
    site.footer_items = vec![DocFooterItem::new(
        "MIT Licensed".to_string(),
        String::new(),
        String::new(),
        String::new(),
    )];
    let active_route: Signal<String> = Signal::new("/".to_string());
    let search_query: Signal<String> = Signal::new(String::new());
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(site, active_route, search_query, tokens);
    let (all_count, all_groups): (usize, Vec<EuvDocSectionGroup>) =
        state.filtered_section_groups("");
    assert_eq!(all_count, 4);
    assert_eq!(all_groups.len(), 3);
    let (hit_count, _): (usize, Vec<EuvDocSectionGroup>) = state.filtered_section_groups("Signals");
    assert_eq!(hit_count, 1);
    let (miss_count, _): (usize, Vec<EuvDocSectionGroup>) =
        state.filtered_section_groups("zz_nonexistent_token_zz");
    assert_eq!(miss_count, 0);
    let (prev_home, next_home): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route("/");
    assert!(prev_home.is_none());
    assert!(next_home.is_none());
    let (prev_opt, next_opt): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route("/guide/start");
    assert!(prev_opt.is_none());
    assert_eq!(
        next_opt
            .as_ref()
            .map(|pixel_slice: &EuvDocPagerLink| pixel_slice.get_route().as_str()),
        Some("/guide/advanced")
    );
    let (prev_adv, next_adv): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route("/guide/advanced");
    assert_eq!(
        prev_adv
            .as_ref()
            .map(|palette_val: &EuvDocPagerLink| palette_val.get_route().as_str()),
        Some("/guide/start")
    );
    assert!(next_adv.is_none());
    let (prev_api, next_api): (Option<EuvDocPagerLink>, Option<EuvDocPagerLink>) =
        state.pager_links_for_route("/api/signals");
    assert!(prev_api.is_none());
    assert!(next_api.is_none());
    assert!(!state.bottom_nav_items().is_empty());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 820).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let frame_home: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_home.get_frame_hash(), 0);
    let _: bool = active_route.set_if_changed("/guide/start".to_string());
    let _: bool = state
        .get_active_toc_slug()
        .set_if_changed("run".to_string());
    let frame_article: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_article.get_frame_hash(), 0);
    assert_ne!(frame_home.get_frame_hash(), frame_article.get_frame_hash());
    let _: bool = search_query.set_if_changed("zz_no_match_zz".to_string());
    let frame_empty: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_empty.get_frame_hash(), 0);
    state.toggle_theme_mode();
    assert_eq!(
        state.get_theme().get_mode().get_untracked(),
        ThemeMode::Dark
    );
    let before_scheme: DesignScheme = state.get_theme().get_scheme().get_untracked();
    state.next_scheme();
    assert_ne!(
        state.get_theme().get_scheme().get_untracked(),
        before_scheme
    );
    let frame_dark: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_dark.get_frame_hash(), 0);
    let valid_json: &str = "{\"count\":1,\"items\":[{\"name\":\"org/euv-site\",\"fileCount\":12,\"totalBytes\":2097152,\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"updatedAt\":1735689600}]}";
    let items: Vec<DocsCatalogArtifact> =
        DocsViewerState::parse_catalog_artifacts_json(valid_json).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].get_name(), "org/euv-site");
    let bad_traversal: &str = "{\"items\":[{\"name\":\"../escape\",\"fileCount\":1,\"totalBytes\":10,\"sha256\":\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\",\"updatedAt\":1735689600}]}";
    assert!(DocsViewerState::parse_catalog_artifacts_json(bad_traversal).is_err());
    assert!(format_catalog_bytes(2_097_152).contains("2.00 MB"));
    assert!(format_catalog_bytes(2048).contains("2.0 KB"));
    assert_eq!(format_catalog_bytes(512), "512 B");
    assert_eq!(format_catalog_utc(1_735_689_600), "2025-01-01 00:00:00 UTC");
}

#[test]
fn docs_static_generator_renders_all_eleven_mermaid_svgs_echart_and_code_highlights() {
    let base: PathBuf = env::temp_dir().join("euv_docs_eleven_mermaid_test");
    drop(fs::remove_dir_all(&base));
    let src: PathBuf = base.join("src");
    let out: PathBuf = base.join("out");
    fs::create_dir_all(&src).unwrap();
    let doc_md: &str = "---\nsite:\n  title: euv\n---\n\n# Diagram & Syntax Matrix\n\n```rust title=\"main.rs\" {1,3}\nfn one() {}\nfn two() {}\nfn three() {}\n```\n\n```echart\ntype: bar\ntitle: FPS Comparison\nlabels: [Web, Native]\nseries: FPS = [120, 240]\n```\n\n```mermaid\nflowchart TD\nsubgraph sg1 [Core]\n  A[Start] --> B([Middle]) -.-> C{Check}\n  C ==> D[(Store)]\nend\nclassDef hot fill:#ff6d12,stroke:#7c4dff,color:#ffffff\nclass A hot\n```\n\n```mermaid\nsequenceDiagram\nautonumber\nactor U as User\nparticipant S as Server\nU->>+S: Req\nalt ok\n  S-->>-U: 200\nend\n```\n\n```mermaid\nstateDiagram-v2\n[*] --> Live\nstate Live {\n  [*] --> Active\n}\nLive --> [*]\n```\n\n```mermaid\nclassDiagram\nclass Engine {\n  <<interface>>\n  +tick()\n}\nEngine <|.. NativeEngine : impl\n```\n\n```mermaid\nerDiagram\nUSER ||--o{ ORDER : places\n```\n\n```mermaid\npie title Share\n\"Rust\" : 80\n\"WASM\" : 20\n```\n\n```mermaid\ngantt\ntitle Plan\nsection Build\nShip :milestone, m1, 2, 1d\n```\n\n```mermaid\ntimeline\ntitle History\n2026 : v0.46\n```\n\n```mermaid\nmindmap\n  root((euv))\n    UI\n    Docs\n```\n\n```mermaid\nxychart-beta\ntitle Latency\nx-axis [P50, P99]\ny-axis \"ms\" 0 --> 10\nbar [2, 6]\nline [1, 5]\n```\n\n```mermaid\ngitGraph\ncommit id: \"c1\"\nbranch dev\ncheckout dev\ncommit id: \"c2\" tag: \"rc1\"\ncheckout main\nmerge dev\n```\n";
    fs::write(src.join("README.md"), doc_md).unwrap();
    let report: GeneratedSiteReport =
        build_docs_bundle(&src, &out, &DocsBuildOptions::default()).unwrap();
    assert_eq!(report.get_page_count(), 1);
    let html: String = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(html.contains("devhub.vip/pages/docs/img/euv.png"));
    assert!(html.contains("brand-logo"));
    assert!(html.contains("main.rs"));
    assert!(html.contains("code-line hl"));
    assert!(html.contains("FPS Comparison"));
    assert!(html.contains("#ff6d12"));
    assert!(html.contains("Flowchart"));
    assert!(html.contains("Sequence"));
    assert!(html.contains("State"));
    assert!(html.contains("Class"));
    assert!(html.contains("ER"));
    assert!(html.contains("Pie"));
    assert!(html.contains("Gantt"));
    assert!(html.contains("Timeline"));
    assert!(html.contains("Mindmap"));
    assert!(html.contains("XYChart"));
    assert!(html.contains("GitGraph"));
    for entry_res in fs::read_dir(&out).unwrap() {
        let entry: DirEntry = entry_res.unwrap();
        let name: String = entry.file_name().to_string_lossy().into_owned();
        assert!(!name.ends_with(".js"));
    }
    drop(fs::remove_dir_all(&base));
}

#[test]
fn docs_multilocale_config_and_inline_glue_helpers_preserve_zero_js_contract() {
    let base: PathBuf = env::temp_dir().join("euv_docs_multilocale_test");
    drop(fs::remove_dir_all(&base));
    let docs_dir: PathBuf = base.join("docs");
    fs::create_dir_all(docs_dir.join("zh/guide")).unwrap();
    fs::create_dir_all(docs_dir.join("en")).unwrap();
    let root_readme: &str = "---\nsite:\n  title: DevHub\n  description: Unified Portal\n  footer_items:\n    - text: ICP-TEST-001\n      link: https://beian.miit.gov.cn/\nlocales:\n  - prefix: /\n    dir: zh\n    lang: zh-CN\n    label: 简体中文\n    title: 开发者中心\n    description: 中文门户\n  - prefix: /zh/\n    dir: zh\n    lang: zh-CN\n    label: 简体中文\n    title: 开发者中心\n    description: 中文门户\n  - prefix: /en/\n    dir: en\n    lang: en-US\n    label: English\n    title: DevHub\n    description: English Portal\n---\n";
    fs::write(base.join("README.md"), root_readme).unwrap();
    fs::write(
        docs_dir.join("zh/README.md"),
        "---\nhome: true\nsidebar: false\ntitle: 开发者中心\n---\n\n# 开发者中心\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("zh/guide/README.md"),
        "---\ntitle: Guide\nsidebar_order:\n  - second\n  - first\n---\n\n# Guide\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("zh/guide/first.md"),
        "# First Guide\n\nContent one.\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("zh/guide/second.md"),
        "# Second Guide\n\nContent two.\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("en/README.md"),
        "---\nhome: true\ntitle: DevHub\n---\n\n# DevHub\n",
    )
    .unwrap();
    let config_spec: DocSiteConfig = load_site_config(&docs_dir).unwrap();
    assert_eq!(config_spec.get_locales().len(), 3);
    let uniq: Vec<DocLocaleConfig> = unique_locales(config_spec.get_locales());
    assert_eq!(uniq.len(), 2);
    assert_eq!(uniq[0].get_dir(), "zh");
    assert_eq!(uniq[1].get_dir(), "en");
    let zh_site: DocSite = DocSite::load_locale(&docs_dir, &config_spec, &uniq[0], None).unwrap();
    assert_eq!(zh_site.get_lang(), "zh-CN");
    assert_eq!(zh_site.get_footer_items().len(), 1);
    assert_eq!(zh_site.get_footer_items()[0].get_text(), "ICP-TEST-001");
    let home_page: &DocPage = zh_site.find_by_route("/").unwrap();
    assert!(home_page.get_is_home());
    assert!(home_page.get_hide_sidebar());
    let routes: Vec<&str> = zh_site
        .get_pages()
        .iter()
        .map(|point_val: &DocPage| point_val.get_route().as_str())
        .collect();
    let pos_second: usize = routes
        .iter()
        .position(|red_val: &&str| *red_val == "/guide/second")
        .unwrap();
    let pos_first: usize = routes
        .iter()
        .position(|radius_val: &&str| *radius_val == "/guide/first")
        .unwrap();
    assert!(pos_second < pos_first);
    let sample_glue: &str = "export function boot() {}\nasync function __wbg_init(module_or_path) {\n    if (typeof module_or_path === 'undefined') {\n        module_or_path = new URL('euv_docs_zh_bg.wasm', import.meta.url);\n    }\n}\nexport { boot };\nexport default __wbg_init;\n";
    let inlined: String = transform_wasm_glue_inline(sample_glue, "euv_docs_zh_bg.wasm");
    assert!(!inlined.contains("export "));
    assert!(inlined.contains("'./pkg/euv_docs_zh_bg.wasm'"));
    let shell: String = render_wasm_locale_shell_html_with_size(
        "zh-CN",
        "开发者中心",
        "中文门户",
        &inlined,
        "euv_docs_zh_bg.wasm",
        6_543_210,
    );
    assert!(shell.contains("<html lang=\"zh-CN\">"));
    assert!(shell.contains("./pkg/euv_docs_zh_bg.wasm"));
    assert!(shell.contains("const __euvWasmBytes=6543210;"));
    assert!(shell.contains("content-encoding"));
    assert!(shell.contains("Math.max(expectedTotal,loaded)"));
    assert!(!shell.contains("/__euv_reload"));
    assert!(!shell.contains("data-docs-home-assets"));
    assert!(!shell.contains(".css\""));
    drop(fs::remove_dir_all(&base));
}

#[test]
fn docs_viewer_history_normalization_handles_root_locales_anchors_and_fallback() {
    let home_md: &str = "# Home\n\nWelcome.\n";
    let start_md: &str = "# Getting Started\n\n## Install\n\nSteps.\n";
    let api_md: &str = "# Signals API\n\n## Reactive Core\n\nDocs.\n";
    let mut site: DocSite = DocSite::new(
        "euv".to_string(),
        "Docs".to_string(),
        vec![
            DocPage::parse_markdown("/", "Home", home_md),
            DocPage::parse_markdown("/guide/start", "Guide", start_md),
            DocPage::parse_markdown("/api/signals", "API", api_md),
        ],
    );
    site.set_locale_prefix("/zh/".to_string());
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "", "/"),
        ("/".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "#", "/"),
        ("/".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "#/", "/"),
        ("/".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "#/guide/start", "/"),
        ("/guide/start".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "#/guide//start?lang=rust#install", "/"),
        ("/guide/start".to_string(), Some("install".to_string()))
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "#/zh/guide/start", "/zh/"),
        ("/guide/start".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "", "/en/guide/start.html"),
        ("/guide/start".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "", "/ja/"),
        ("/".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "", "/ko/api/signals"),
        ("/api/signals".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "#reactive-core", "/api/signals"),
        (
            "/api/signals".to_string(),
            Some("reactive-core".to_string())
        )
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "#/unknown/missing", "/"),
        ("/".to_string(), None)
    );
    assert_eq!(
        DocsViewerState::normalize_history_target(&site, "", "/unknown/missing"),
        ("/".to_string(), None)
    );
}

#[test]
fn docs_viewer_back_forward_sync_repaints_and_clears_overlays() {
    ReactiveRuntime::reset();
    let home_md: &str = "# Home\n\nWelcome.\n";
    let start_md: &str = "# Getting Started\n\n## Install\n\nRun install.\n";
    let api_md: &str = "# Signals API\n\n## Core\n\nReactive primitives.\n";
    let site: DocSite = DocSite::new(
        "euv".to_string(),
        "Docs".to_string(),
        vec![
            DocPage::parse_markdown("/", "Home", home_md),
            DocPage::parse_markdown("/guide/start", "Guide", start_md),
            DocPage::parse_markdown("/api/signals", "API", api_md),
        ],
    );
    let active_route: Signal<String> = Signal::new("/".to_string());
    let search_query: Signal<String> = Signal::new(String::new());
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state: DocsViewerState = DocsViewerState::new(site, active_route, search_query, tokens);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1200, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mount_state: DocsViewerState = state.clone();
    let _: NodeId = app.mount(move || mount_docs_viewer_with_state(&mount_state));
    let frame_home: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_home.get_frame_hash(), 0);
    let _: bool = active_route.set_if_changed("/guide/start".to_string());
    let frame_guide: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_guide.get_frame_hash(), frame_home.get_frame_hash());
    let _: bool = active_route.set_if_changed("/api/signals".to_string());
    let frame_api: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_api.get_frame_hash(), frame_guide.get_frame_hash());
    let _: bool = state.get_cmd_open().set_if_changed(true);
    EuvFullscreenContext::enter();
    app.set_immersive_fullscreen(true);
    let back_1: String =
        DocsViewerState::apply_history_navigation(&mut app, &state, "#/guide/start#install", "/");
    assert_eq!(back_1, "/guide/start");
    assert_eq!(state.get_active_route().get_untracked(), "/guide/start");
    assert_eq!(state.get_active_toc_slug().get_untracked(), "install");
    assert!(!state.get_cmd_open().get_untracked());
    assert!(!EuvFullscreenContext::is_active());
    assert!(!app.is_immersive_fullscreen());
    let frame_back_guide: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_back_guide.get_frame_hash(),
        frame_api.get_frame_hash()
    );
    let back_2: String = DocsViewerState::apply_history_navigation(&mut app, &state, "", "/");
    assert_eq!(back_2, "/");
    let frame_back_home: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_back_home.get_frame_hash(),
        frame_back_guide.get_frame_hash()
    );
    let fwd_1: String =
        DocsViewerState::apply_history_navigation(&mut app, &state, "#/api/signals", "/");
    assert_eq!(fwd_1, "/api/signals");
    let frame_fwd_api: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_fwd_api.get_frame_hash(),
        frame_back_home.get_frame_hash()
    );
    ReactiveRuntime::reset();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn docs_wasm_boot_shim_watches_dpr_and_guards_pinch_zoom() {
    assert!(BUNDLE_WRAPPER_LIB_RS.contains("pub fn euv_docs_resize_physical"));
    assert!(BUNDLE_WRAPPER_LIB_RS.contains("pub fn euv_docs_key_down_mods"));
    assert!(BUNDLE_WRAPPER_LIB_RS.contains("pub fn euv_docs_copy_selected"));
    assert!(BUNDLE_WRAPPER_LIB_RS.contains("pub fn euv_docs_idle_settle_delay_ms"));
    assert!(BUNDLE_WRAPPER_LIB_RS.contains("pub fn euv_docs_transition_to_idle_if_settled"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("euv_docs_resize_physical"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("euv_docs_key_down_mods"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("euv_docs_copy_selected"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("euv_docs_idle_settle_delay_ms"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("euv_docs_transition_to_idle_if_settled"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("scheduleIdleSettle"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("document.addEventListener('copy'"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("device-pixel-content-box"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("devicePixelContentBoxSize"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("__euvDocsRo"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("__euvDocsDprMql"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("vvScale<=1.01"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("Math.abs(curDpr-lastDpr)"));
    assert!(BUNDLE_HTML_STYLE_AND_BODY.contains("id=\"euv-wasm-loader\""));
    assert!(BUNDLE_HTML_STYLE_AND_BODY.contains("prefers-color-scheme:light"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("resp.body.getReader"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("WebAssembly.compileStreaming"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("__euvLoader.remove()"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("__euvBooting"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("__euvBooted"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("function safeDpr()"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("webglcontextlost"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("webglcontextrestored"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("finally{inFrame=false;}"));
    assert!(BUNDLE_HTML_BOOT_SUFFIX.contains("Number.isFinite"));
}

#[test]
fn docs_search_ranks_exact_and_prefix_titles_above_route_summary_and_body() {
    let body_hit: DocPage = DocPage::parse_markdown(
        "/guides/misc",
        "Guides",
        "---\ntitle: Miscellaneous\ntagline: General notes\n---\n\nMentions Button in body.\n",
    );
    let summary_hit: DocPage = DocPage::parse_markdown(
        "/guides/actions",
        "Guides",
        "---\ntitle: Actions\ntagline: Interactive Button triggers\n---\n\nDetails.\n",
    );
    let route_hit: DocPage = DocPage::parse_markdown(
        "/components/button-group",
        "Components",
        "---\ntitle: Action Bar\ntagline: Grouped controls\n---\n\nDetails.\n",
    );
    let contains_hit: DocPage = DocPage::parse_markdown(
        "/components/icon-button",
        "Components",
        "---\ntitle: Icon Button\ntagline: Compact trigger\n---\n\nDetails.\n",
    );
    let prefix_hit: DocPage = DocPage::parse_markdown(
        "/components/buttons",
        "Components",
        "---\ntitle: Button Variants\ntagline: Style matrix\n---\n\nDetails.\n",
    );
    let exact_hit: DocPage = DocPage::parse_markdown(
        "/components/button",
        "Components",
        "---\ntitle: Button\ntagline: Primary control\n---\n\nDetails.\n",
    );
    let unrelated: DocPage = DocPage::parse_markdown(
        "/components/slider",
        "Components",
        "---\ntitle: Slider\ntagline: Numeric range\n---\n\nDetails.\n",
    );
    let site: DocSite = DocSite::new(
        "Docs".to_string(),
        "Test".to_string(),
        vec![
            body_hit,
            summary_hit,
            route_hit,
            contains_hit,
            prefix_hit,
            exact_hit,
            unrelated,
        ],
    );
    assert_eq!(site.search("").len(), 7);
    let results: Vec<&DocPage> = site.search("button");
    let titles: Vec<&str> = results
        .iter()
        .map(|page: &&DocPage| page.get_title().as_str())
        .collect();
    assert_eq!(
        titles,
        vec![
            "Button",
            "Button Variants",
            "Icon Button",
            "Action Bar",
            "Actions",
            "Miscellaneous",
        ]
    );
    let long_para: String = format!(
        "{} reactive signal {} {}",
        "prefix ".repeat(14),
        "中文🚀",
        "suffix ".repeat(14)
    );
    let snippet_page: DocPage = DocPage::parse_markdown(
        "/guides/snippets",
        "Guides",
        &format!(
            "---\ntitle: Snippets\ntagline: Compact summary text\n---\n\n## Section Heading\n\n{long_para}\n\n```rust\nlet token_code = 42;\n```\n\n![Architecture diagram](./arch.png)\n\n| Metric | Value |\n| :--- | :--- |\n| latency_p95 | 0.42ms |\n\n---\n"
        ),
    );
    assert_eq!(snippet_page.search_snippet("   ", 40), None);
    assert_eq!(
        snippet_page.search_snippet("compact", 40).as_deref(),
        Some("Compact summary text")
    );
    let windowed: String = snippet_page
        .search_snippet("signal", 32)
        .expect("windowed paragraph snippet");
    assert!(windowed.starts_with('…') && windowed.ends_with('…'));
    assert!(windowed.contains("signal"));
    assert!(
        snippet_page
            .search_snippet("token_code", 40)
            .expect("code snippet")
            .contains("token_code")
    );
    assert!(
        snippet_page
            .search_snippet("diagram", 40)
            .expect("image alt snippet")
            .contains("Architecture diagram")
    );
    assert!(
        snippet_page
            .search_snippet("Metric", 40)
            .expect("table header snippet")
            .contains("Metric")
    );
    assert!(
        snippet_page
            .search_snippet("latency_p95", 40)
            .expect("table cell snippet")
            .contains("latency_p95")
    );
    assert_eq!(
        snippet_page.search_snippet("nonexistent_term_xyz", 40),
        None
    );
    let hit_site: DocSite =
        DocSite::new("Docs".to_string(), "Test".to_string(), vec![snippet_page]);
    let all_hits: Vec<(&DocPage, u8, Option<String>)> = hit_site.search_hits("", 40);
    assert_eq!(all_hits.len(), 1);
    assert_eq!(all_hits[0].1, 0);
    assert_eq!(all_hits[0].2.as_deref(), Some("Compact summary text"));
    let matched_hits: Vec<(&DocPage, u8, Option<String>)> = hit_site.search_hits("latency_p95", 40);
    assert_eq!(matched_hits.len(), 1);
    assert_eq!(matched_hits[0].1, 5);
    assert!(
        matched_hits[0]
            .2
            .as_deref()
            .expect("matched snippet")
            .contains("latency_p95")
    );
}

#[test]
fn mermaid_svg_generator_renders_custom_node_shapes() {
    let mut fc: MermaidFlowchart = MermaidFlowchart::default();
    let _: &mut MermaidFlowchart = fc
        .set_nodes(vec![
            MermaidFlowNode::new(
                "A".to_string(),
                "Double Custom".to_string(),
                MermaidNodeShape::Custom {
                    corner_radius_px: 10,
                    double_border: true,
                },
                None,
            ),
            MermaidFlowNode::new(
                "B".to_string(),
                "Single Custom".to_string(),
                MermaidNodeShape::Custom {
                    corner_radius_px: 4,
                    double_border: false,
                },
                None,
            ),
        ])
        .set_edges(vec![MermaidFlowEdge::new(
            "A".to_string(),
            "B".to_string(),
            "link".to_string(),
            MermaidEdgeStyle::Custom {
                stroke_width_tenths: 22,
                dashed: true,
                arrow_end: true,
                arrow_start: true,
            },
        )]);
    let mut svg: String = String::new();
    render_mermaid_flow_svg(&fc, &mut svg);
    assert!(svg.contains("Double Custom"));
    assert!(svg.contains("Single Custom"));
    assert!(svg.contains("stroke-width=\"1.2\""));
}
