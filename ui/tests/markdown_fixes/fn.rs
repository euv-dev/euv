use super::*;

fn collect_md_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path: PathBuf = entry.path();
        if path.is_dir() {
            collect_md_files(&path, out);
        } else if path
            .extension()
            .and_then(|e: &OsStr| e.to_str())
            .is_some_and(|ext: &str| ext.eq_ignore_ascii_case("md"))
        {
            out.push(path);
        }
    }
}

fn collect_scene_texts(tree: &SceneTree, id: NodeId, out: &mut Vec<String>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push(txt.clone());
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_scene_texts(tree, child, out);
    }
}

fn count_scene_images(tree: &SceneTree, id: NodeId) -> usize {
    let mut count: usize = 0;
    if let Some(node) = tree.get_node(id)
        && matches!(node.get_kind(), NodeKind::Image(_))
    {
        count += 1;
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        count += count_scene_images(tree, child);
    }
    count
}

#[test]
fn utf8_char_boundary_autolink_and_code_highlight_never_panic() {
    let exact_repro: &str = "示例说明：http://example.com，继续说明";
    let inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(exact_repro);
    assert!(inlines.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Link { url, .. } if url == "http://example.com")
    }));
    let cases: [&str; 8] = [
        "文档地址：https://devhub.vip/pages/docs/。",
        "中文：://not-http",
        "前缀：http://localhost:8080/test?a=1&b=2）",
        "🔥说明：https://github.com/euv-dev/euv，完成",
        "a：http://x.cn",
        "测试：`[euv-dev] mode=web url=http://127.0.0.1:8080`",
        "日本語：https://example.jp/パス（補足）",
        "한국어：https://example.kr/문서。",
    ];
    for sample in cases.iter() {
        let parsed: Vec<EuvMarkdownInline> = parse_markdown_inlines(sample);
        assert!(!parsed.is_empty());
    }
    let tricky_code: &str = "let s = \"\\中文\\🚀\";\nlet t = '：';";
    let blocks: Vec<EuvMarkdownBlock> =
        parse_markdown_blocks(&format!("```rust\n{tricky_code}\n```"));
    assert_eq!(blocks.len(), 1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(800, 600).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let _: NodeId = app.mount(move || {
        EuvCodeBlock::new(tricky_code.to_string(), tokens)
            .language("rust")
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame");
}

#[test]
fn inline_code_backticks_parse_cleanly_inside_bold_links_headings_tables_and_lists() {
    let user_line: &str =
        "- **`php webman build:bin` 编译失败**：要求 PHP 8.2 + `phar.readonly=0`。";
    let blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(user_line);
    assert_eq!(blocks.len(), 1);
    let EuvMarkdownBlock::List { items, .. } = &blocks[0] else {
        panic!("expected list block");
    };
    let item_inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(items[0].get_text().as_str());
    assert!(item_inlines.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Code(c) if c == "php webman build:bin")
    }));
    assert!(item_inlines.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Code(c) if c == "phar.readonly=0")
    }));
    assert!(item_inlines.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Bold(b) if b.contains("编译失败") && !b.contains('`'))
    }));
    for seg in item_inlines.iter() {
        match seg {
            EuvMarkdownInline::Text(s)
            | EuvMarkdownInline::Bold(s)
            | EuvMarkdownInline::Italic(s)
            | EuvMarkdownInline::BoldItalic(s)
            | EuvMarkdownInline::Strike(s)
            | EuvMarkdownInline::Highlight(s) => {
                assert!(!s.contains('`'), "leaked raw backtick in {seg:?}");
            }
            _ => {}
        }
    }
    let multi_tick: Vec<EuvMarkdownInline> = parse_markdown_inlines("Use ``foo ` bar`` cleanly");
    assert!(multi_tick.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Code(c) if c == "foo ` bar")
    }));
    let linked_badge: Vec<EuvMarkdownInline> = parse_markdown_inlines(
        "[![crates.io](https://flat.badgen.net/crates/v/euv)](https://crates.io/crates/euv)",
    );
    assert!(linked_badge.iter().any(|seg: &EuvMarkdownInline| {
        matches!(
            seg,
            EuvMarkdownInline::LinkedImage { alt, image_url, link_url }
                if alt == "crates.io"
                    && image_url == "https://flat.badgen.net/crates/v/euv"
                    && link_url == "https://crates.io/crates/euv"
        )
    }));
    let html_img_blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(
        "<p align=\"center\"><img src=\"https://devhub.vip/pages/docs/img/euv.png\" alt=\"euv logo\" height=\"160\"></p>",
    );
    assert!(html_img_blocks.iter().any(|blk: &EuvMarkdownBlock| {
        matches!(
            blk,
            EuvMarkdownBlock::Image { alt, url }
                if alt == "euv logo" && url == "https://devhub.vip/pages/docs/img/euv.png"
        )
    }));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(800, 600).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let doc_src: String = "## `Charset` Heading\n\nSee [`ctares`](https://example.com) and **`php webman build:bin` 编译失败**.".to_string();
    let root_id: NodeId = app.mount(move || EuvMarkdown::new(doc_src, tokens).mount());
    let _: FrameStats = app.step_frame().expect("frame");
    let mut texts: Vec<String> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_scene_texts(tree, root_id, &mut texts);
        },
        (),
    );
    assert!(texts.iter().any(|t: &String| t == "Charset"));
    assert!(texts.iter().any(|t: &String| t == "ctares"));
    assert!(texts.iter().any(|t: &String| t == "php webman build:bin"));
    assert!(
        !texts.iter().any(|t: &String| t.contains('`')),
        "rendered scene leaked raw backticks: {texts:?}"
    );
}

#[test]
fn full_docs_corpus_zero_panic_and_fast_linear_parse_sweep() {
    let corpus_dir: &Path = Path::new("/Users/vshengbro/code/docs/docs");
    if !corpus_dir.is_dir() {
        return;
    }
    let mut files: Vec<PathBuf> = Vec::new();
    collect_md_files(corpus_dir, &mut files);
    files.sort();
    assert!(!files.is_empty());
    let started: Instant = Instant::now();
    let mut total_blocks: usize = 0;
    let mut total_inlines: usize = 0;
    for file_path in files.iter() {
        let Ok(src) = fs::read_to_string(file_path) else {
            continue;
        };
        let blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(&src);
        assert_no_leaked_code_fences_in_paragraphs(&blocks);
        total_blocks += blocks.len();
        for blk in blocks.iter() {
            match blk {
                EuvMarkdownBlock::Heading { text, .. } => {
                    total_inlines += parse_markdown_inlines(text).len();
                }
                EuvMarkdownBlock::Paragraph(segs) => {
                    total_inlines += segs.len();
                }
                EuvMarkdownBlock::List { items, .. } => {
                    for it in items.iter() {
                        let parsed: Vec<EuvMarkdownInline> =
                            parse_markdown_inlines(it.get_text().as_str());
                        total_inlines += parsed.len();
                        if it.get_text().contains("php webman build:bin") {
                            assert!(parsed.iter().any(|seg: &EuvMarkdownInline| {
                                matches!(seg, EuvMarkdownInline::Code(c) if c == "php webman build:bin")
                            }));
                        }
                    }
                }
                EuvMarkdownBlock::Quote { lines, .. } => {
                    for line in lines.iter() {
                        total_inlines += parse_markdown_inlines(line).len();
                    }
                }
                EuvMarkdownBlock::Table { headers, rows, .. } => {
                    for h in headers.iter() {
                        total_inlines += parse_markdown_inlines(h).len();
                    }
                    for row in rows.iter() {
                        for cell in row.iter() {
                            total_inlines += parse_markdown_inlines(cell).len();
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let elapsed_ms: u128 = started.elapsed().as_millis();
    assert!(total_blocks > 0 && total_inlines > 0);
    assert!(
        elapsed_ms < 5000,
        "corpus sweep of {} files took too long: {}ms",
        files.len(),
        elapsed_ms
    );
}

#[test]
fn markdown_asset_url_resolution_and_native_image_node_rendering() {
    assert_eq!(
        resolve_markdown_asset_url("/img/wechatpay.webp", "./"),
        "./img/wechatpay.webp"
    );
    assert_eq!(
        resolve_markdown_asset_url("markdown-images/image.png", "./"),
        "./markdown-images/image.png"
    );
    assert_eq!(
        resolve_markdown_asset_url("/img/wechatpay.webp", "../"),
        "../img/wechatpay.webp"
    );
    assert_eq!(
        resolve_markdown_asset_url("markdown-images/image.png", "../"),
        "../markdown-images/image.png"
    );
    assert_eq!(
        resolve_markdown_asset_url("https://devhub.vip/pages/docs/img/euv.png", "../"),
        "https://devhub.vip/pages/docs/img/euv.png"
    );
    clear_network_image_cache();
    let sample_buf: ImageBuffer = ImageBuffer::new(64, 32, vec![200u8; 64 * 32 * 4]);
    cache_network_image("./img/demo.png", sample_buf);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(800, 600).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let root_id: NodeId = app.mount(move || {
        EuvMarkdown::new("![Demo Caption](/img/demo.png)".to_string(), tokens)
            .asset_base("./")
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame");
    let (img_count, texts): (usize, Vec<String>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_scene_texts(tree, root_id, &mut txts);
            (count_scene_images(tree, root_id), txts)
        },
        (0, Vec::new()),
    );
    assert_eq!(img_count, 1);
    assert!(
        !texts.iter().any(|t: &String| t.contains("/img/demo.png")),
        "raw URL must not be dumped as visible text: {texts:?}"
    );
    assert!(texts.iter().any(|t: &String| t == "Demo Caption"));
    clear_network_image_cache();
}

fn click_in_app(app: &mut App, pt: Point) {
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
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("click frame");
}

fn find_a11y_center_in_app(app: &App, role: A11yRole, label: &str) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if !n.get_alive() {
                    continue;
                }
                if let Some(a11y) = n.a11y_props_ref()
                    && a11y.get_role() == role
                    && a11y.get_label() == label
                {
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    if let Some(b) = tree.node_screen_bounds(nid)
                        && b.get_width() > 0.5
                        && b.get_height() > 0.5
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
}

fn find_active_lightbox_portal(app: &App) -> Option<NodeId> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if !n.get_alive() {
                    continue;
                }
                if matches!(n.get_kind(), NodeKind::Portal)
                    && n.a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == MD_LIGHTBOX_A11Y_PREVIEW)
                    && n.style_ref().get_layout().get_display() == Display::Flex
                {
                    return Some(NodeId::new(idx as u32, n.get_generation()));
                }
            }
            None
        },
        None,
    )
}

fn find_first_image_in_subtree(tree: &SceneTree, node_id: NodeId) -> Option<NodeId> {
    if let Some(n) = tree.get_node(node_id)
        && matches!(n.get_kind(), NodeKind::Image(_))
    {
        return Some(node_id);
    }
    for cid in tree.children_iter(node_id) {
        if let Some(found) = find_first_image_in_subtree(tree, cid) {
            return Some(found);
        }
    }
    None
}

#[test]
fn markdown_image_lightbox_math_clamps_zoom_fit_and_pan_cleanly() {
    assert_eq!(clamp_lightbox_zoom(0.1), MD_LIGHTBOX_MIN_ZOOM);
    assert_eq!(clamp_lightbox_zoom(1.0), 1.0);
    assert_eq!(clamp_lightbox_zoom(8.0), MD_LIGHTBOX_MAX_ZOOM);
    assert_eq!(clamp_lightbox_zoom(f32::NAN), 1.0);
    assert_eq!(format_lightbox_zoom_pct(0.5), "50%");
    assert_eq!(format_lightbox_zoom_pct(1.0), "100%");
    assert_eq!(format_lightbox_zoom_pct(2.0), "200%");
    assert_eq!(format_lightbox_zoom_pct(4.0), "400%");
    let vp: Size = Size::new(1440.0, 900.0);
    let safe: SafeAreaInsets = SafeAreaInsets::default();
    let (fw, fh): (f32, f32) = compute_lightbox_fit_size(2000, 1000, vp, safe);
    assert!(fw <= 1440.0 * 0.90 + 0.5);
    assert!(fh <= 900.0 * 0.82 + 0.5);
    assert!(((fw / fh) - 2.0).abs() < 0.01);
    let (sw, sh): (f32, f32) = compute_lightbox_fit_size(200, 100, vp, safe);
    assert!((sw - 200.0).abs() < 0.01);
    assert!((sh - 100.0).abs() < 0.01);
    assert_eq!(
        clamp_lightbox_pan(Point::new(120.0, -80.0), (fw, fh), 1.0, vp),
        Point::default()
    );
    let clamped: Point = clamp_lightbox_pan(Point::new(5000.0, -5000.0), (fw, fh), 2.0, vp);
    assert!(clamped.get_x() > 0.0 && clamped.get_x() < 1000.0);
    assert!(clamped.get_y() < 0.0 && clamped.get_y() > -1000.0);
}

#[test]
fn markdown_image_click_opens_centered_lightbox_with_zoom_pan_double_click_and_dismiss() {
    clear_network_image_cache();
    EuvOverlayStack::dismiss_all();
    let arch_buf: ImageBuffer = ImageBuffer::new(1600, 800, vec![180u8; 1600 * 800 * 4]);
    let icon_buf: ImageBuffer = ImageBuffer::new(120, 120, vec![120u8; 120 * 120 * 4]);
    cache_network_image("./img/arch.png", arch_buf);
    cache_network_image("./img/icon.png", icon_buf);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1000, 700).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let md_src: String =
        "![Architecture Diagram](/img/arch.png)\n\nInline ![Inline Icon](/img/icon.png) preview"
            .to_string();
    let _root_id: NodeId =
        app.mount(move || EuvMarkdown::new(md_src, tokens).asset_base("./").mount());
    let _: FrameStats = app.step_frame().expect("initial frame");
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert!(find_active_lightbox_portal(&app).is_none());
    let img_pt: Point = find_a11y_center_in_app(&app, A11yRole::Image, "Architecture Diagram")
        .expect("block image center");
    click_in_app(&mut app, img_pt);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("open anim");
    }
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let portal_id: NodeId =
        find_active_lightbox_portal(&app).expect("active lightbox portal after image click");
    let (portal_rect, preview_id, preview_rect, portal_texts): (Rect, NodeId, Rect, Vec<String>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let pr: Rect = tree.node_screen_bounds(portal_id).expect("portal rect");
                let pid: NodeId =
                    find_first_image_in_subtree(tree, portal_id).expect("preview image node");
                let ir: Rect = tree.node_screen_bounds(pid).expect("preview image rect");
                let mut txts: Vec<String> = Vec::new();
                collect_scene_texts(tree, portal_id, &mut txts);
                (pr, pid, ir, txts)
            },
            (
                Rect::default(),
                NodeId::default(),
                Rect::default(),
                Vec::new(),
            ),
        );
    assert!((portal_rect.get_width() - 1000.0).abs() < 1.0);
    assert!((portal_rect.get_height() - 700.0).abs() < 1.0);
    let cx: f32 = preview_rect.get_x() + preview_rect.get_width() * 0.5;
    let cy: f32 = preview_rect.get_y() + preview_rect.get_height() * 0.5;
    assert!(
        (cx - 500.0).abs() < 1.5,
        "not horizontally centered: cx={cx}"
    );
    assert!((cy - 350.0).abs() < 1.5, "not vertically centered: cy={cy}");
    assert!(preview_rect.get_width() <= 900.5);
    assert!(preview_rect.get_height() <= 574.5);
    assert!(portal_texts.iter().any(|t: &String| t == "100%"));
    assert!(
        portal_texts
            .iter()
            .any(|t: &String| t == "Architecture Diagram")
    );
    let zoom_in_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, MD_LIGHTBOX_A11Y_ZOOM_IN)
            .expect("zoom in btn");
    click_in_app(&mut app, zoom_in_pt);
    click_in_app(&mut app, zoom_in_pt);
    let zoomed_w: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_scene_texts(tree, portal_id, &mut txts);
            assert!(txts.iter().any(|t: &String| t == "150%"));
            tree.node_screen_bounds(preview_id)
                .expect("zoomed preview bounds")
                .get_width()
        },
        0.0,
    );
    assert!(zoomed_w > preview_rect.get_width() * 1.45);
    let zoom_out_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, MD_LIGHTBOX_A11Y_ZOOM_OUT)
            .expect("zoom out btn");
    click_in_app(&mut app, zoom_out_pt);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_scene_texts(tree, portal_id, &mut txts);
            assert!(txts.iter().any(|t: &String| t == "125%"));
        },
        (),
    );
    let reset_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, MD_LIGHTBOX_A11Y_RESET_ZOOM)
            .expect("reset zoom btn");
    click_in_app(&mut app, reset_pt);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_scene_texts(tree, portal_id, &mut txts);
            assert!(txts.iter().any(|t: &String| t == "100%"));
        },
        (),
    );
    let center_pt: Point = Point::new(500.0, 350.0);
    click_in_app(&mut app, center_pt);
    click_in_app(&mut app, center_pt);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut txts: Vec<String> = Vec::new();
            collect_scene_texts(tree, portal_id, &mut txts);
            assert!(txts.iter().any(|t: &String| t == "200%"));
        },
        (),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(500.0, 350.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(500.0, 350.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(580.0, 410.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(580.0, 410.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("drag pan frame");
    let pan_tr: Transform2D = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(preview_id)
                .expect("preview node")
                .style_ref()
                .get_paint()
                .get_transform()
        },
        Transform2D::default(),
    );
    assert!(pan_tr.get_translate_x() > 20.0);
    assert!(pan_tr.get_translate_y() > 10.0);
    let close_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, MD_LIGHTBOX_A11Y_CLOSE).expect("close btn");
    click_in_app(&mut app, close_pt);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("close anim");
    }
    assert_eq!(EuvOverlayStack::active_count(), 0);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let st: Style = tree.get_node(portal_id).expect("portal").get_style();
            assert_eq!(st.get_layout().get_display(), Display::None);
            assert_eq!(st.get_paint().get_pointer_events(), PointerEvents::None);
        },
        (),
    );
    click_in_app(&mut app, img_pt);
    for _ in 0..6 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("reopen anim");
    }
    assert_eq!(EuvOverlayStack::active_count(), 1);
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("escape anim");
    }
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert!(find_active_lightbox_portal(&app).is_none());
    click_in_app(&mut app, img_pt);
    for _ in 0..6 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("reopen 2");
    }
    assert_eq!(EuvOverlayStack::active_count(), 1);
    click_in_app(&mut app, Point::new(16.0, 16.0));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("scrim close anim");
    }
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert!(find_active_lightbox_portal(&app).is_none());
    let inline_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Image, "Inline Icon").expect("inline image center");
    click_in_app(&mut app, inline_pt);
    for _ in 0..6 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("inline open anim");
    }
    assert_eq!(EuvOverlayStack::active_count(), 1);
    assert!(find_active_lightbox_portal(&app).is_some());
    EuvOverlayStack::dismiss_all();
    clear_network_image_cache();
}

#[test]
fn markdown_html_entities_and_placeholder_urls_decode_cleanly() {
    let md_src: &str = "- 主服务：http://&lt;host&gt;:47272\n- 判题机（如已启用）：http://&lt;host&gt;:8787\n\nProse: A &lt; B &amp; &quot;C&quot; &#39;D&#x27; &nbsp;end\n\nCode preserves entities: `http://&lt;host&gt;:47272`";
    let blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(md_src);
    let mut found_main: bool = false;
    let mut found_judge: bool = false;
    for blk in blocks.iter() {
        if let EuvMarkdownBlock::List { items, .. } = blk {
            for it in items.iter() {
                let inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(it.get_text());
                let joined: String = inlines
                    .iter()
                    .map(|seg: &EuvMarkdownInline| match seg {
                        EuvMarkdownInline::Text(s) => s.as_str(),
                        EuvMarkdownInline::Link { label, .. } => label.as_str(),
                        _ => "",
                    })
                    .collect();
                assert!(!joined.contains("&lt;") && !joined.contains("&gt;"));
                if joined.contains("主服务：http://<host>:47272") {
                    found_main = true;
                    assert!(inlines.iter().all(|seg: &EuvMarkdownInline| !matches!(
                        seg,
                        EuvMarkdownInline::Link { .. }
                    )));
                }
                if joined.contains("判题机（如已启用）：http://<host>:8787") {
                    found_judge = true;
                    assert!(inlines.iter().all(|seg: &EuvMarkdownInline| !matches!(
                        seg,
                        EuvMarkdownInline::Link { .. }
                    )));
                }
            }
        }
    }
    assert!(found_main);
    assert!(found_judge);
    let prose_inlines: Vec<EuvMarkdownInline> =
        parse_markdown_inlines("A &lt; B &amp; &quot;C&quot; &#39;D&#x27; &nbsp;end");
    let prose_txt: String = prose_inlines
        .into_iter()
        .map(|s: EuvMarkdownInline| match s {
            EuvMarkdownInline::Text(t) => t,
            _ => String::new(),
        })
        .collect();
    assert_eq!(prose_txt, "A < B & \"C\" 'D'  end");
    let code_inlines: Vec<EuvMarkdownInline> =
        parse_markdown_inlines("Keep `http://&lt;host&gt;:47272` raw");
    assert!(code_inlines.iter().any(|s: &EuvMarkdownInline| {
        matches!(s, EuvMarkdownInline::Code(c) if c == "http://&lt;host&gt;:47272")
    }));
}

fn collect_code_blocks_recursive<'a>(
    blocks: &'a [EuvMarkdownBlock],
    out: &mut Vec<(&'a str, &'a str)>,
) {
    for blk in blocks.iter() {
        match blk {
            EuvMarkdownBlock::CodeBlock { language, code, .. } => {
                out.push((language.as_str(), code.as_str()));
            }
            EuvMarkdownBlock::Quote { children, .. }
            | EuvMarkdownBlock::Details { children, .. } => {
                collect_code_blocks_recursive(children, out);
            }
            EuvMarkdownBlock::List { items, .. } => {
                for it in items.iter() {
                    collect_code_blocks_recursive(it.get_children(), out);
                }
            }
            _ => {}
        }
    }
}

fn assert_no_leaked_code_fences_in_paragraphs(blocks: &[EuvMarkdownBlock]) {
    for blk in blocks.iter() {
        match blk {
            EuvMarkdownBlock::Paragraph(segs) => {
                for seg in segs.iter() {
                    if let EuvMarkdownInline::Text(t) = seg {
                        assert!(
                            !t.trim_start().starts_with("```"),
                            "leaked raw code fence inside paragraph: {t:?}"
                        );
                    }
                }
            }
            EuvMarkdownBlock::Quote { children, .. }
            | EuvMarkdownBlock::Details { children, .. } => {
                assert_no_leaked_code_fences_in_paragraphs(children);
            }
            EuvMarkdownBlock::List { items, .. } => {
                for it in items.iter() {
                    assert_no_leaked_code_fences_in_paragraphs(it.get_children());
                }
            }
            _ => {}
        }
    }
}

#[test]
fn markdown_recursive_block_nesting_renders_code_blocks_inside_callouts_alerts_details_and_lists() {
    let real_warning: &str = "::: warning 组件符号来自 `euv-ui`\n表中列出的 `Euv*` 结构体由 `euv-ui` 导出。\n\n```rust\nuse {euv::*, euv_ui::*};\n```\n\n`euv::*` 提供核心原语。\n:::\n\n> [!NOTE]\n> Alert with code, list and table:\n>\n> ```rust\n> let x: u32 = 42;\n> ```\n>\n> - item A\n> - item B\n>\n> | Col | Val |\n> | --- | --- |\n> | k | v |\n\n<details open>\n<summary>Expand snippet</summary>\n\n```bash\ncargo test -p euv-ui\n```\n\n</details>\n\n::: details Container Details\n```toml\neuv-ui = \"0.48.1\"\n```\n:::\n\n- Step 1: run command\n\n  ```rust\n  fn inside_list() -> u32 { 7 }\n  ```\n\n- Step 2: verify";
    let blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(real_warning);
    assert_no_leaked_code_fences_in_paragraphs(&blocks);
    let mut codes: Vec<(&str, &str)> = Vec::new();
    collect_code_blocks_recursive(&blocks, &mut codes);
    assert!(
        codes
            .iter()
            .any(|(l, c): &(&str, &str)| *l == "rust" && c.contains("use {euv::*, euv_ui::*};"))
    );
    assert!(
        codes
            .iter()
            .any(|(l, c): &(&str, &str)| *l == "rust" && c.contains("let x: u32 = 42;"))
    );
    assert!(
        codes
            .iter()
            .any(|(l, c): &(&str, &str)| *l == "bash" && c.contains("cargo test -p euv-ui"))
    );
    assert!(
        codes
            .iter()
            .any(|(l, c): &(&str, &str)| *l == "toml" && c.contains("euv-ui = \"0.48.1\""))
    );
    assert!(
        codes
            .iter()
            .any(|(l, c): &(&str, &str)| *l == "rust" && c.contains("fn inside_list()"))
    );
    let has_warning_title: bool = blocks.iter().any(|b: &EuvMarkdownBlock| {
        matches!(
            b,
            EuvMarkdownBlock::Quote {
                kind: EuvMarkdownAlertKind::Warning,
                title: Some(t),
                ..
            } if t.contains("euv-ui")
        )
    });
    assert!(has_warning_title);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(960, 800).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let src_owned: String = real_warning.to_string();
    let root_id: NodeId = app.mount(move || EuvMarkdown::new(src_owned, tokens).mount());
    let _: FrameStats = app.step_frame().expect("nested frame");
    let mut texts: Vec<String> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_scene_texts(tree, root_id, &mut texts);
        },
        (),
    );
    assert!(texts.iter().any(|t: &String| t.contains("euv_ui")));
    assert!(
        !texts
            .iter()
            .any(|t: &String| t.trim_start().starts_with("```")),
        "rendered nested markdown leaked raw code fence: {texts:?}"
    );
}
