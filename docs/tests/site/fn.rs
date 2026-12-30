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
    assert!(home_html.contains(EUV_BRAND_LOGO_DATA_URI));
    assert!(!home_html.contains("devhub.vip"));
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
    assert!(readme_html.contains("<img class=\"brand-logo\" src=\"data:image/png;base64,"));
    assert!(!readme_html.contains("devhub.vip"));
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
    assert!(html.contains(EUV_BRAND_LOGO_DATA_URI));
    assert!(!html.contains("devhub.vip"));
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
fn docs_strip_doc_ext_and_resolve_link_handle_cjk_schemes_and_relative_links() {
    let mut home: DocPage = DocPage::parse_markdown("/", "General", "# Home\n\nRoot.\n");
    home.set_source_meta("README.md".to_string(), true);
    let mut zh_page: DocPage = DocPage::parse_markdown("/中文", "General", "# 中文\n\nBody.\n");
    zh_page.set_source_meta("中文.md".to_string(), false);
    let mut quick_page: DocPage =
        DocPage::parse_markdown("/快速开始", "General", "# 快速开始\n\nBody.\n");
    quick_page.set_source_meta("快速开始.md".to_string(), false);
    let mut zh_a_page: DocPage = DocPage::parse_markdown("/中文a", "General", "# 中文a\n\nBody.\n");
    zh_a_page.set_source_meta("中文a.md".to_string(), false);
    let mut guide_intro: DocPage =
        DocPage::parse_markdown("/guide/intro", "Guide", "# Intro\n\nGuide.\n");
    guide_intro.set_source_meta("guide/intro.md".to_string(), false);
    let mut root_only: DocPage =
        DocPage::parse_markdown("/root-only", "General", "# Root Only\n\nRoot page.\n");
    root_only.set_source_meta("root-only.md".to_string(), false);
    let route_only_zh: DocPage =
        DocPage::parse_markdown("/纯路径中文", "General", "# 纯路径中文\n");
    let site: DocSite = DocSite::new(
        "Docs".to_string(),
        "Test".to_string(),
        vec![
            home,
            zh_page,
            quick_page,
            zh_a_page,
            guide_intro,
            root_only,
            route_only_zh,
        ],
    );
    assert_eq!(site.resolve_doc_link("/", "./未命中中文"), None);
    assert_eq!(site.resolve_doc_link("/", "./未a"), None);
    assert_eq!(
        site.resolve_doc_link("/", "./纯路径中文")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/纯路径中文")
    );
    assert_eq!(
        site.resolve_doc_link("/", "./中文")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/中文")
    );
    assert_eq!(
        site.resolve_doc_link("/", "./快速开始")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/快速开始")
    );
    assert_eq!(
        site.resolve_doc_link("/", "./中文a")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/中文a")
    );
    assert_eq!(
        site.resolve_doc_link("/", "/快速开始.html")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/快速开始")
    );
    assert_eq!(
        site.resolve_doc_link("/", "./中文a.HTML")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/中文a")
    );
    for external in [
        "//cdn.example.com/guide",
        "https://example.com/root-only",
        "http://example.com/guide",
        "mailto:team@example.com",
        "tel:+123456789",
        "data:text/plain,hello",
        "javascript:alert(1)",
    ] {
        assert_eq!(
            site.resolve_doc_link("/guide/intro", external),
            None,
            "external or scheme link must not resolve internally: {external}"
        );
    }
    assert_eq!(
        site.resolve_doc_link("/guide/intro", "./root-only.md"),
        None
    );
    assert_eq!(site.resolve_doc_link("/guide/intro", "./root-only"), None);
    assert_eq!(
        site.resolve_doc_link("/guide/intro", "../root-only.md")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/root-only")
    );
    assert_eq!(site.resolve_doc_link("/guide/intro", "../missing.md"), None);
}

#[test]
fn docs_search_and_command_palette_exclude_password_protected_pages() {
    let public_page: DocPage = DocPage::parse_markdown(
        "/public",
        "Guide",
        "---\ntitle: Public Guide\ntagline: Visible overview\n---\n\n## Public Section\n\nPublic searchable content.\n",
    );
    let locked_page: DocPage = DocPage::parse_markdown(
        "/secret",
        "Private",
        "---\ntitle: Secret Vault\ntagline: Confidential summary\npassword: vault-key\n---\n\n## Hidden Heading\n\nUltraConfidentialToken123 inside body.\n",
    );
    let site: DocSite = DocSite::new(
        "Docs".to_string(),
        "Test".to_string(),
        vec![public_page, locked_page],
    );
    assert_eq!(site.search("").len(), 1);
    assert_eq!(site.search("")[0].get_route(), "/public");
    assert!(site.search("UltraConfidentialToken123").is_empty());
    assert!(site.search("Secret Vault").is_empty());
    assert_eq!(site.search_hits("", 60).len(), 1);
    assert!(site.search_hits("UltraConfidentialToken123", 60).is_empty());
    assert!(site.search_hits("Confidential", 60).is_empty());
    let entries: Vec<SearchIndexEntry> = site.search_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].get_route(), "/public");
    let serialized: String = to_string(&entries).unwrap();
    assert!(!serialized.contains("UltraConfidentialToken123"));
    assert!(!serialized.contains("Secret Vault"));
    assert!(!serialized.contains("Hidden Heading"));
    let (items, routes, _, _): (Vec<String>, Vec<String>, usize, usize) =
        build_docs_command_entries(site.get_pages().as_slice());
    assert_eq!(routes, vec!["/public".to_string()]);
    assert!(
        !items
            .iter()
            .any(|item: &String| item.contains("Secret Vault"))
    );
}

#[test]
fn docs_frontmatter_splitting_fallback_flexible_serde_and_dir_link() {
    let four_dash: DocPage = DocPage::parse_markdown(
        "/four-dash",
        "Guide",
        "----\ntitle: Fake\n---\nActual body line.\n",
    );
    assert_ne!(four_dash.get_title(), "Fake");
    assert!(four_dash.markdown_source().starts_with("----\n"));
    let text_after_dash: DocPage = DocPage::parse_markdown(
        "/text-dash",
        "Guide",
        "---notfm\ntitle: Fake\n---\nActual body.\n",
    );
    assert_ne!(text_after_dash.get_title(), "Fake");
    assert!(text_after_dash.markdown_source().starts_with("---notfm\n"));
    let block_scalar: DocPage = DocPage::parse_markdown(
        "/scalar",
        "Guide",
        "---\ntitle: Scalar Page\ndescription: |\n  line one\n  ---\n  line two\nupdated: 2026\n...\n\nBody after ellipsis.\n",
    );
    assert_eq!(block_scalar.get_title(), "Scalar Page");
    assert!(block_scalar.get_summary().contains("line two"));
    assert_eq!(block_scalar.try_get_updated().as_deref(), Some("2026"));
    assert!(
        block_scalar
            .markdown_source()
            .contains("Body after ellipsis.")
    );
    let hr_doc: DocPage = DocPage::parse_markdown(
        "/hr",
        "Guide",
        "---\n\nThis paragraph sits between two horizontal rules.\n\n---\n\nTail paragraph.\n",
    );
    assert!(
        hr_doc
            .markdown_source()
            .contains("This paragraph sits between two horizontal rules.")
    );
    let hr_heading_doc: DocPage = DocPage::parse_markdown(
        "/hr-h",
        "Guide",
        "---\n\n# Real Heading\n\n---\n\nAfter rule.\n",
    );
    assert_eq!(hr_heading_doc.get_title(), "Real Heading");
    assert!(hr_heading_doc.markdown_source().contains("# Real Heading"));
    let flexible_md: &str = "---\nhome: true\ntitle: Flex Home\nhero_text: Alias Hero\ncategory: rust\npassword: 98765\ndate: 20260101\nupdated: 2026.5\nstats:\n  - icon: \"*\"\n    value: 42\n    label: Count\n  - icon: \"!\"\n    value: true\n    label: Ready\n---\n\nFlex body.\n";
    let flex_page: DocPage = DocPage::parse_markdown("/", "Home", flexible_md);
    assert_eq!(flex_page.try_get_hero_text().as_deref(), Some("Alias Hero"));
    assert_eq!(flex_page.get_categories(), &vec!["rust".to_string()]);
    assert_eq!(flex_page.try_get_password().as_deref(), Some("98765"));
    assert_eq!(flex_page.try_get_date().as_deref(), Some("20260101"));
    assert_eq!(flex_page.try_get_updated().as_deref(), Some("2026.5"));
    assert_eq!(flex_page.get_stats().len(), 2);
    assert_eq!(flex_page.get_stats()[0].get_value(), "42");
    assert_eq!(flex_page.get_stats()[1].get_value(), "true");
    let partial_bad_md: &str = "---\nhome: true\ntitle: Partial Recovery\norder: not-an-integer\nhero_text: Recovered Hero\ntagline: Recovered Tagline\ndescription: Recovered Desc\nsection: CustomSec\nupdated: 2026-12-01\ndate: 2026-11-01\ncategory: single-cat\nindex: false\nexpanded: false\npassword: 1234\nsidebar: false\nsidebar_order:\n  - alpha\n  - beta\nactions:\n  - text: Start\n    link: /start\n    type: primary\nstats:\n  - value: 99\n    label: Score\nfeatures:\n  - title: Fast\n    details: Very fast\n    link: /fast\ndir:\n  order: 5\n  text: Folder Name\n  link: false\n  collapsible: false\nsite:\n  title: Recovered Site\nlocales:\n  - prefix: /\n    dir: en\n    lang: en-US\n    label: English\nhead:\n  - - meta\n    - name: test\n---\n\nRecovered body.\n";
    let recovered: DocPage = DocPage::parse_markdown("/recovered", "General", partial_bad_md);
    assert_eq!(recovered.get_title(), "Partial Recovery");
    assert_eq!(
        recovered.try_get_hero_text().as_deref(),
        Some("Recovered Hero")
    );
    assert_eq!(recovered.get_actions().len(), 1);
    assert_eq!(recovered.get_stats().len(), 1);
    assert_eq!(recovered.get_stats()[0].get_value(), "99");
    assert_eq!(recovered.get_features().len(), 1);
    assert_eq!(recovered.get_categories(), &vec!["single-cat".to_string()]);
    assert_eq!(recovered.try_get_password().as_deref(), Some("1234"));
    assert!(recovered.get_hide_sidebar());
    assert!(recovered.get_index_disabled());
    assert_eq!(recovered.get_dir_expanded(), Some(false));
    assert_eq!(recovered.get_dir_order(), Some(5));
    assert_eq!(recovered.try_get_dir_text().as_deref(), Some("Folder Name"));
    assert_eq!(recovered.get_dir_collapsible(), Some(false));
    let dir_link_false: DocPage = DocPage::parse_markdown(
        "/folder",
        "Folder",
        "---\ntitle: Folder\ndir:\n  link: false\n---\n\nFolder prose.\n",
    );
    assert!(dir_link_false.get_index_disabled());
}

#[test]
fn docs_locale_loader_strictness_dot_exclusion_and_parent_config_guard() {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(0);
    let base: PathBuf = env::temp_dir().join(format!("euv_docs_locale_strict_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    let docs_dir: PathBuf = base.join("docs");
    let unrelated_dir: PathBuf = base.join("unrelated");
    fs::create_dir_all(docs_dir.join("guide")).unwrap();
    fs::create_dir_all(docs_dir.join("zh/guide")).unwrap();
    fs::create_dir_all(&unrelated_dir).unwrap();
    fs::write(
        base.join("README.md"),
        "---\nsite:\n  title: Parent Title\n  footer: Parent Footer\nlocales:\n  - prefix: /\n    dir: .\n    lang: en-US\n    label: English\n  - prefix: /zh/\n    dir: zh\n    lang: zh-CN\n    label: 中文\n---\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("README.md"),
        "---\nhome: true\ntitle: Root EN\nsite:\n  title: Local Docs Title\n---\n# Root EN\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("guide/intro.md"),
        "# EN Intro\n\nEnglish guide.\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("zh/README.md"),
        "---\nhome: true\ntitle: 中文首页\n---\n# 中文首页\n",
    )
    .unwrap();
    fs::write(
        docs_dir.join("zh/guide/intro.md"),
        "# 中文指南\n\nChinese guide.\n",
    )
    .unwrap();
    fs::write(
        unrelated_dir.join("README.md"),
        "---\nsite:\n  title: Unrelated Site\n---\n# Unrelated\n",
    )
    .unwrap();
    let unrelated_cfg: DocSiteConfig = load_site_config(&unrelated_dir).unwrap();
    assert!(unrelated_cfg.get_locales().is_empty());
    assert_eq!(
        unrelated_cfg.get_site().try_get_title().as_deref(),
        Some("Unrelated Site")
    );
    let docs_cfg: DocSiteConfig = load_site_config(&docs_dir).unwrap();
    assert_eq!(docs_cfg.get_locales().len(), 2);
    assert_eq!(
        docs_cfg.get_site().try_get_title().as_deref(),
        Some("Local Docs Title")
    );
    let en_site: DocSite =
        load_locale_site(&docs_dir, &docs_cfg, &docs_cfg.get_locales()[0], None).unwrap();
    let en_routes: Vec<&str> = en_site
        .get_pages()
        .iter()
        .map(|p: &DocPage| p.get_route().as_str())
        .collect();
    assert!(en_routes.contains(&"/guide/intro"));
    assert!(
        !en_routes.iter().any(|r: &&str| r.starts_with("/zh")),
        "dir='.' root locale must exclude sibling locale dirs: {en_routes:?}"
    );
    let zh_site: DocSite =
        load_locale_site(&docs_dir, &docs_cfg, &docs_cfg.get_locales()[1], None).unwrap();
    assert_eq!(zh_site.get_lang(), "zh-CN");
    assert!(zh_site.find_by_route("/guide/intro").is_some());
    for bad_dir in ["", "   ", "/tmp", "../unrelated", "zh/../../unrelated"] {
        let bad_loc: DocLocaleConfig = DocLocaleConfig {
            prefix: "/bad/".to_string(),
            dir: bad_dir.to_string(),
            lang: "en-US".to_string(),
            label: "Bad".to_string(),
            ..DocLocaleConfig::default()
        };
        let err: Error = load_locale_site(&docs_dir, &docs_cfg, &bad_loc, None).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidInput);
    }
    let missing_loc: DocLocaleConfig = DocLocaleConfig {
        prefix: "/ja/".to_string(),
        dir: "ja".to_string(),
        lang: "ja-JP".to_string(),
        label: "日本語".to_string(),
        ..DocLocaleConfig::default()
    };
    let missing_err: Error =
        load_locale_site(&docs_dir, &docs_cfg, &missing_loc, None).unwrap_err();
    assert_eq!(missing_err.kind(), ErrorKind::NotFound);
    let mut meta_site: DocSite = DocSite::new("T".to_string(), "D".to_string(), Vec::new());
    let unnorm_loc: DocLocaleConfig = DocLocaleConfig {
        prefix: "en".to_string(),
        dir: "en".to_string(),
        lang: "en-US".to_string(),
        label: "EN".to_string(),
        ..DocLocaleConfig::default()
    };
    meta_site.apply_locale_metadata(&docs_cfg, Some(&unnorm_loc));
    assert_eq!(meta_site.get_locale_prefix(), "/en/");
    let root_meta_cfg: DocSiteConfig = DocSiteConfig {
        site: DocSiteFrontmatter::default(),
        locales: vec![DocLocaleConfig {
            prefix: "/".to_string(),
            dir: ".".to_string(),
            lang: "zh-CN".to_string(),
            label: "中文".to_string(),
            toc_label: Some("本页目录".to_string()),
            ..DocLocaleConfig::default()
        }],
    };
    let mut fallback_site: DocSite = DocSite::new("T".to_string(), "D".to_string(), Vec::new());
    fallback_site.apply_locale_metadata(&root_meta_cfg, None);
    assert_eq!(fallback_site.get_lang(), "zh-CN");
    assert_eq!(fallback_site.resolved_toc_label(), "本页目录");
    assert_eq!(fallback_site.get_locale_prefix(), "/");
    let _: io::Result<()> = fs::remove_dir_all(&base);
}

#[test]
fn docs_slug_deduplication_and_h2_title_preservation() {
    let mut seen_a: BTreeMap<String, usize> = BTreeMap::new();
    let s1: String = deduplicate_slug("foo".to_string(), &mut seen_a);
    let s2: String = deduplicate_slug("foo-2".to_string(), &mut seen_a);
    let s3: String = deduplicate_slug("foo".to_string(), &mut seen_a);
    assert_eq!(vec![s1, s2, s3], vec!["foo", "foo-2", "foo-3"]);
    let mut seen_b: BTreeMap<String, usize> = BTreeMap::new();
    let t1: String = deduplicate_slug("foo".to_string(), &mut seen_b);
    let t2: String = deduplicate_slug("foo".to_string(), &mut seen_b);
    let t3: String = deduplicate_slug("foo-2".to_string(), &mut seen_b);
    assert_eq!(t1, "foo");
    assert_eq!(t2, "foo-2");
    assert_ne!(t3, "foo-2");
    let h2_same_as_fm: DocPage = DocPage::parse_markdown(
        "/overview",
        "Guide",
        "---\ntitle: Overview\n---\n\n## Overview\n\nIntro paragraph.\n\n## Details\n\nMore.\n",
    );
    let toc_titles: Vec<&str> = h2_same_as_fm
        .get_toc()
        .iter()
        .map(|item: &DocTocItem| item.get_title().as_str())
        .collect();
    assert_eq!(toc_titles, vec!["Overview", "Details"]);
    let h1_only_dup: DocPage = DocPage::parse_markdown(
        "/h1-only",
        "Guide",
        "---\ntitle: Intro\n---\n\n# Intro\n\n# Next Section\n",
    );
    let h1_toc_titles: Vec<&str> = h1_only_dup
        .get_toc()
        .iter()
        .map(|item: &DocTocItem| item.get_title().as_str())
        .collect();
    assert_eq!(h1_toc_titles, vec!["Next Section"]);
}

#[test]
fn docs_route_lookup_catalog_keys_click_target_and_section_routes() {
    let mut home: DocPage = DocPage::parse_markdown(
        "/",
        "General",
        "---\nhome: true\ntitle: Home\n---\nWelcome.\n",
    );
    home.set_source_meta("README.md".to_string(), true);
    let mut api_readme: DocPage = DocPage::parse_markdown(
        "/api-guide",
        "API Guide",
        "---\ntitle: API Guide\nindex: false\n---\nOverview body that is disabled as index.\n",
    );
    api_readme.set_source_meta("API_Guide/README.md".to_string(), true);
    let mut api_intro: DocPage = DocPage::parse_markdown(
        "/api-guide/intro",
        "API Guide",
        "---\ntitle: API Intro\norder: 1\n---\nIntro body.\n",
    );
    api_intro.set_source_meta("API_Guide/intro.md".to_string(), false);
    let mut api_auth: DocPage = DocPage::parse_markdown(
        "/api-guide/auth",
        "API Guide",
        "---\ntitle: API Auth\norder: 2\n---\nAuth body.\n",
    );
    api_auth.set_source_meta("API_Guide/auth.md".to_string(), false);
    let mut empty_disabled: DocPage = DocPage::parse_markdown(
        "/empty-dir",
        "Empty Dir",
        "---\ntitle: Empty Dir\nindex: false\n---\n",
    );
    empty_disabled.set_source_meta("empty-dir/README.md".to_string(), true);
    let mut empty_child: DocPage = DocPage::parse_markdown(
        "/empty-dir/first",
        "Empty Dir",
        "---\ntitle: First Child\n---\nChild body.\n",
    );
    empty_child.set_source_meta("empty-dir/first.md".to_string(), false);
    let mut solo_a: DocPage = DocPage::parse_markdown("/solo-a", "General", "# Solo A\n\nBody.\n");
    solo_a.set_source_meta("solo-a.md".to_string(), false);
    let mut solo_b: DocPage = DocPage::parse_markdown("/solo-b", "General", "# Solo B\n\nBody.\n");
    solo_b.set_source_meta("solo-b.md".to_string(), false);
    let site: DocSite = DocSite::new(
        "Docs".to_string(),
        "Test".to_string(),
        vec![
            home,
            api_readme,
            api_intro,
            api_auth,
            empty_disabled,
            empty_child,
            solo_a,
            solo_b,
        ],
    );
    assert_eq!(
        site.find_by_route("/index.html")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/")
    );
    assert_eq!(
        site.find_by_route("/INDEX.HTML")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/")
    );
    assert_eq!(
        site.find_by_route("/index")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/")
    );
    assert_eq!(
        site.find_by_route("/api-guide/index.html")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/api-guide")
    );
    assert_eq!(
        site.find_by_route("/API-Guide/Intro.HTML")
            .map(|p: &DocPage| p.get_route().as_str()),
        Some("/api-guide/intro")
    );
    assert_eq!(
        site.resolve_readable_route("/api-guide/index.html?lang=en#top")
            .as_deref(),
        Some("/api-guide/intro")
    );
    assert_eq!(
        site.resolve_readable_route("/api-guide.html#sec")
            .as_deref(),
        Some("/api-guide/intro")
    );
    assert_eq!(
        site.resolve_readable_route("/empty-dir").as_deref(),
        Some("/empty-dir/first")
    );
    let tree: Vec<DocCatalogNode> = site.catalog_tree();
    let api_node: &DocCatalogNode = tree
        .iter()
        .find_map(|n: &DocCatalogNode| n.find_by_route_or_key("/api-guide"))
        .expect("API_Guide node must match slugified /api-guide");
    assert_eq!(api_node.click_target_route(), Some("/api-guide/intro"));
    let empty_node: &DocCatalogNode = tree
        .iter()
        .find_map(|n: &DocCatalogNode| n.find_by_route_or_key("/empty-dir"))
        .expect("empty-dir node");
    assert_eq!(empty_node.click_target_route(), Some("/empty-dir/first"));
    let ordered: Vec<String> = site.catalog_ordered_routes();
    assert!(
        !ordered.contains(&"/api-guide".to_string()),
        "index: false folder with body must not appear in pagination: {ordered:?}"
    );
    assert_eq!(
        site.section_ordered_routes_from_tree(&tree, "/api-guide/intro"),
        vec![
            "/api-guide/intro".to_string(),
            "/api-guide/auth".to_string()
        ]
    );
    assert_eq!(
        site.section_ordered_routes_from_tree(&tree, "/does-not-exist"),
        Vec::<String>::new()
    );
    assert_eq!(
        site.section_ordered_routes_from_tree(&tree, "/solo-a"),
        vec!["/solo-a".to_string(), "/solo-b".to_string()]
    );
}

#[test]
fn docs_markdown_ast_options_math_deflist_ordering_breaks_ids_and_blockquotes() {
    let md: &str = "---\ntitle: AST Fidelity\ntagline: \"\"\ndescription: \"   \"\n---\n\nFirst \"straight\" 'quotes' with --flag and [[array]].\n\nInline $a + b$ math.\n\n$$\nE = mc^2\n$$\n\nTerm One\n: Definition One\n\n- List intro text\n\n  ```rust,no_run\n  let x = 1;\n  ```\n\n```ts{1,3}\nconst y = 2;\n```\n\nLine1<br/>Line2\n\nHard1  \nHard2\n\n## Custom Anchor {#api_v1.2-beta}\n\n> ## Quoted Heading\n>\n> Quoted body.\n";
    let page: DocPage = DocPage::parse_markdown("/ast", "Guide", md);
    assert!(
        page.get_summary().contains("\"straight\""),
        "empty tagline/description must fall back and smart punctuation must be disabled: {}",
        page.get_summary()
    );
    assert!(page.get_summary().contains("--flag"));
    assert!(page.get_summary().contains("[[array]]"));
    assert!(
        page.get_blocks()
            .iter()
            .any(|b: &DocBlock| { matches!(b, DocBlock::Paragraph(t) if t.contains("a + b")) })
    );
    assert!(
        page.get_blocks()
            .iter()
            .any(|b: &DocBlock| { matches!(b, DocBlock::Paragraph(t) if t.contains("E = mc^2")) })
    );
    assert!(
        page.get_blocks()
            .iter()
            .any(|b: &DocBlock| { matches!(b, DocBlock::Paragraph(t) if t == "Term One") })
    );
    assert!(page.get_blocks().iter().any(|b: &DocBlock| {
        matches!(b, DocBlock::Paragraph(t) | DocBlock::ListItem(t) if t == "Definition One")
    }));
    let list_pos: usize = page
        .get_blocks()
        .iter()
        .position(
            |b: &DocBlock| matches!(b, DocBlock::ListItem(t) if t.contains("List intro text")),
        )
        .expect("list item block");
    let rust_code_pos: usize = page
        .get_blocks()
        .iter()
        .position(|b: &DocBlock| matches!(b, DocBlock::Code { language, .. } if language == "rust"))
        .expect("rust code block with stripped info string");
    assert!(
        list_pos < rust_code_pos,
        "list item intro must precede nested code block"
    );
    assert!(
        page.get_blocks().iter().any(|b: &DocBlock| {
            matches!(b, DocBlock::Code { language, .. } if language == "ts")
        })
    );
    assert!(page.get_blocks().iter().any(|b: &DocBlock| {
        matches!(b, DocBlock::Paragraph(t) if t.contains("Line1") && t.contains("Line2") && !t.contains("Line1Line2"))
    }));
    assert!(
        page.get_blocks()
            .iter()
            .any(|b: &DocBlock| { matches!(b, DocBlock::Paragraph(t) if t == "Hard1\nHard2") })
    );
    assert!(
        page.get_toc()
            .iter()
            .any(|item: &DocTocItem| item.get_slug() == "api_v1.2-beta")
    );
    assert!(
        !page
            .get_toc()
            .iter()
            .any(|item: &DocTocItem| item.get_title().contains("Quoted Heading")),
        "headings inside blockquotes must not pollute top-level TOC: {:?}",
        page.get_toc()
    );
}

#[test]
fn docs_search_unicode_multiword_plaintext_cjk_wordcount_and_loader_edge_cases() {
    let unicode_page: DocPage = DocPage::parse_markdown(
        "/unicode",
        "Guide",
        "---\ntitle: Café Übersicht\ntagline: Reactive architecture\n---\n\nIstanbul İ and über performance with 480Hz pacing.\n",
    );
    let cjk_long: String = "中文文档内容测试".repeat(40);
    let mut unpacked_page: DocPage = DocPage::parse_markdown(
        "/unpacked",
        "Guide",
        &format!(
            "---\ntitle: Unpacked WASM\n---\n\n## Intro Heading\n\nRead **bold guide** at [Docs Link](https://example.com/secret-url) and {cjk_long}.\n"
        ),
    );
    unpacked_page.set_blocks(Vec::new());
    let cjk_blocks_only: DocPage = DocPage::new(
        "/cjk-blocks".to_string(),
        "中文".to_string(),
        1,
        "Guide".to_string(),
        String::new(),
        vec![DocBlock::Paragraph(
            "这是一个包含很多中文汉字的测试段落用于统计词数".to_string(),
        )],
        Vec::new(),
    );
    let site: DocSite = DocSite::new(
        "Docs".to_string(),
        "Test".to_string(),
        vec![unicode_page, unpacked_page, cjk_blocks_only],
    );
    assert_eq!(site.search("CAFÉ").len(), 1);
    assert_eq!(site.search("ÜBERSICHT").len(), 1);
    assert_eq!(site.search("reactive   pacing").len(), 1);
    let snippet_tr: Option<String> = site.get_pages()[0].search_snippet("über", 24);
    assert!(snippet_tr.is_some());
    let snippet_multi: Option<String> = site.get_pages()[0].search_snippet("reactive pacing", 32);
    assert!(snippet_multi.is_some());
    let unpacked_snippet: String = site.get_pages()[1]
        .search_snippet("bold guide", 80)
        .expect("plain text snippet from markdown_body");
    assert!(!unpacked_snippet.contains("**"));
    assert!(!unpacked_snippet.contains("https://example.com"));
    let entries: Vec<SearchIndexEntry> = site.search_entries();
    let unpacked_entry: &SearchIndexEntry = entries
        .iter()
        .find(|e: &&SearchIndexEntry| e.get_route() == "/unpacked")
        .expect("unpacked search entry");
    assert!(!unpacked_entry.get_excerpt().contains("##"));
    assert!(!unpacked_entry.get_excerpt().contains("**"));
    assert!(!unpacked_entry.get_excerpt().contains("https://example.com"));
    assert!(
        unpacked_entry.get_excerpt().chars().count() > 200,
        "CJK excerpt must count chars not bytes: {}",
        unpacked_entry.get_excerpt().chars().count()
    );
    assert!(site.get_pages()[2].word_count() >= 10);
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(0);
    let base: PathBuf = env::temp_dir().join(format!("euv_docs_edge_loader_{stamp}"));
    let _: io::Result<()> = fs::remove_dir_all(&base);
    let root: PathBuf = base.join("中文");
    fs::create_dir_all(root.join("build")).unwrap();
    fs::create_dir_all(root.join("guide/build")).unwrap();
    fs::create_dir_all(root.join("private")).unwrap();
    fs::write(
        root.join("README.md"),
        "---\nsite:\n  description: Root Desc\npassword: root-pw\n---\n# Root\n",
    )
    .unwrap();
    fs::write(
        root.join("index.md"),
        "---\nsite:\n  title: Clobber Title\n---\n# Duplicate Index\n",
    )
    .unwrap();
    fs::write(root.join("about.md"), "# About\n\nRoot sibling.\n").unwrap();
    fs::write(root.join(".hidden.md"), "# Hidden\n").unwrap();
    fs::write(root.join("build/skip.md"), "# Skip Build Root\n").unwrap();
    fs::write(root.join("guide/build/keep.md"), "# Keep Nested Build\n").unwrap();
    fs::write(
        root.join("guide/README.md"),
        "---\ntitle: Guide\nsidebar_order:\n  - second.md\n  - explicit-hundred.md\n  - first.md\n---\n# Guide\n",
    )
    .unwrap();
    fs::write(
        root.join("guide/first.md"),
        "---\ntitle: First\nsidebar_order:\n  - first\n  - second\n---\n# First\n",
    )
    .unwrap();
    fs::write(root.join("guide/second.md"), "# Second\n").unwrap();
    fs::write(
        root.join("guide/explicit-hundred.md"),
        "---\ntitle: Explicit Hundred\norder: 100\n---\n# Explicit Hundred\n",
    )
    .unwrap();
    fs::write(
        root.join("private/README.md"),
        "---\ntitle: Private\npassword: sub-pw\n---\n# Private\n",
    )
    .unwrap();
    fs::write(root.join("private/note.md"), "# Note\n").unwrap();
    fs::write(root.join("foo_bar.md"), "# Foo Underscore\n").unwrap();
    fs::write(root.join("foo-bar.md"), "# Foo Dash\n").unwrap();
    #[cfg(unix)]
    {
        let _: io::Result<ExitStatus> = Command::new("ln")
            .args([
                "-s",
                root.to_str().unwrap(),
                root.join("guide/loop").to_str().unwrap(),
            ])
            .status();
        let _: io::Result<ExitStatus> = Command::new("ln")
            .args([
                "-s",
                root.join("does-not-exist.md").to_str().unwrap(),
                root.join("broken.md").to_str().unwrap(),
            ])
            .status();
    }
    let loaded: DocSite = DocSite::load(&root).unwrap();
    assert_eq!(loaded.get_title(), DOCS_SITE_TITLE);
    assert!(loaded.find_by_route("/build/skip").is_none());
    assert!(loaded.find_by_route("/guide/build/keep").is_some());
    assert!(loaded.find_by_route("/.hidden").is_none());
    assert!(loaded.find_by_route("/hidden").is_none());
    assert_eq!(
        loaded
            .find_by_route("/about")
            .and_then(|p: &DocPage| p.try_get_password().as_deref()),
        Some("root-pw")
    );
    assert_eq!(
        loaded
            .find_by_route("/guide/first")
            .and_then(|p: &DocPage| p.try_get_password().as_deref()),
        Some("root-pw")
    );
    assert_eq!(
        loaded
            .find_by_route("/private/note")
            .and_then(|p: &DocPage| p.try_get_password().as_deref()),
        Some("sub-pw")
    );
    assert!(loaded.find_by_route("/foo-bar").is_some());
    assert!(loaded.find_by_route("/foo-bar-2").is_some());
    assert!(loaded.find_by_route("/foo-bar-foo-bar").is_none());
    assert_eq!(
        loaded
            .find_by_route("/guide/explicit-hundred")
            .map(DocPage::get_order),
        Some(100)
    );
    let guide_routes: Vec<&str> = loaded
        .get_pages()
        .iter()
        .map(|p: &DocPage| p.get_route().as_str())
        .collect();
    let pos_second: usize = guide_routes
        .iter()
        .position(|r: &&str| *r == "/guide/second")
        .unwrap();
    let pos_first: usize = guide_routes
        .iter()
        .position(|r: &&str| *r == "/guide/first")
        .unwrap();
    assert!(pos_second < pos_first);
    let _: io::Result<()> = fs::remove_dir_all(&base);
}
