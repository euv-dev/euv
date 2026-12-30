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
            .and_then(|event_ref: &OsStr| event_ref.to_str())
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
    let inlines: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(exact_repro);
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
        let parsed: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(sample);
        assert!(!parsed.is_empty());
    }
    let tricky_code: &str = "let s = \"\\中文\\🚀\";\nlet t = '：';";
    let blocks: Vec<EuvMarkdownBlock> =
        parse_markdown_blocks(&format!("```rust\n{tricky_code}\n```"));
    assert_eq!(blocks.len(), 1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(800, 600).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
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
    let item_inlines: Vec<EuvMarkdownInline> =
        EuvMarkdown::parse_inlines(items[0].get_text().as_str());
    assert!(item_inlines.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Code(char_item_secondary) if char_item_secondary == "php webman build:bin")
    }));
    assert!(item_inlines.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Code(char_item_next) if char_item_next == "phar.readonly=0")
    }));
    assert!(item_inlines.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Bold(byte_val) if byte_val.contains("编译失败") && !byte_val.contains('`'))
    }));
    for seg in item_inlines.iter() {
        match seg {
            EuvMarkdownInline::Text(source_val)
            | EuvMarkdownInline::Bold(source_val)
            | EuvMarkdownInline::Italic(source_val)
            | EuvMarkdownInline::BoldItalic(source_val)
            | EuvMarkdownInline::Strike(source_val)
            | EuvMarkdownInline::Highlight(source_val) => {
                assert!(!source_val.contains('`'), "leaked raw backtick in {seg:?}");
            }
            _ => {}
        }
    }
    let multi_tick: Vec<EuvMarkdownInline> =
        EuvMarkdown::parse_inlines("Use ``foo ` bar`` cleanly");
    assert!(multi_tick.iter().any(|seg: &EuvMarkdownInline| {
        matches!(seg, EuvMarkdownInline::Code(char_item_alt) if char_item_alt == "foo ` bar")
    }));
    let linked_badge: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(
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
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(800, 600).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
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
    assert!(
        texts
            .iter()
            .any(|label_str: &String| label_str == "Charset")
    );
    assert!(
        texts
            .iter()
            .any(|content_text: &String| content_text == "ctares")
    );
    assert!(
        texts
            .iter()
            .any(|time_step: &String| time_step == "php webman build:bin")
    );
    assert!(
        !texts
            .iter()
            .any(|token_val: &String| token_val.contains('`')),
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
                    total_inlines += EuvMarkdown::parse_inlines(text).len();
                }
                EuvMarkdownBlock::Paragraph(segs) => {
                    total_inlines += segs.len();
                }
                EuvMarkdownBlock::List { items, .. } => {
                    for it in items.iter() {
                        let parsed: Vec<EuvMarkdownInline> =
                            EuvMarkdown::parse_inlines(it.get_text().as_str());
                        total_inlines += parsed.len();
                        if it.get_text().contains("php webman build:bin") {
                            assert!(parsed.iter().any(|seg: &EuvMarkdownInline| {
                                matches!(seg, EuvMarkdownInline::Code(char_item_secondary) if char_item_secondary == "php webman build:bin")
                            }));
                        }
                    }
                }
                EuvMarkdownBlock::Quote { lines, .. } => {
                    for line in lines.iter() {
                        total_inlines += EuvMarkdown::parse_inlines(line).len();
                    }
                }
                EuvMarkdownBlock::Table { headers, rows, .. } => {
                    for height_val in headers.iter() {
                        total_inlines += EuvMarkdown::parse_inlines(height_val).len();
                    }
                    for row in rows.iter() {
                        for cell in row.iter() {
                            total_inlines += EuvMarkdown::parse_inlines(cell).len();
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let elapsed_ms: u128 = started.elapsed().as_millis();
    assert!(total_blocks > 0 && total_inlines > 0);
    let sweep_budget_ms: u128 = if var("LLVM_PROFILE_FILE").is_ok() {
        20_000
    } else {
        5_000
    };
    assert!(
        elapsed_ms < sweep_budget_ms,
        "corpus sweep of {} files took too long: {}ms (budget={}ms)",
        files.len(),
        elapsed_ms,
        sweep_budget_ms
    );
}

#[test]
fn markdown_asset_url_resolution_and_native_image_node_rendering() {
    assert_eq!(
        EuvMarkdown::resolve_asset_url("/img/wechatpay.webp", "./"),
        "./img/wechatpay.webp"
    );
    assert_eq!(
        EuvMarkdown::resolve_asset_url("markdown-images/image.png", "./"),
        "./markdown-images/image.png"
    );
    assert_eq!(
        EuvMarkdown::resolve_asset_url("/img/wechatpay.webp", "../"),
        "../img/wechatpay.webp"
    );
    assert_eq!(
        EuvMarkdown::resolve_asset_url("markdown-images/image.png", "../"),
        "../markdown-images/image.png"
    );
    assert_eq!(
        EuvMarkdown::resolve_asset_url("https://devhub.vip/pages/docs/img/euv.png", "../"),
        "https://devhub.vip/pages/docs/img/euv.png"
    );
    Context::clear_network_image_cache();
    let sample_buf: ImageBuffer = ImageBuffer::new(64, 32, vec![200u8; 64 * 32 * 4]);
    Context::cache_network_image("./img/demo.png", sample_buf);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(800, 600).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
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
        !texts
            .iter()
            .any(|label_str: &String| label_str.contains("/img/demo.png")),
        "raw URL must not be dumped as visible text: {texts:?}"
    );
    assert!(
        !texts
            .iter()
            .any(|content_text: &String| content_text == "Demo Caption"),
        "markdown image must omit visible caption text below image"
    );
    Context::clear_network_image_cache();
}

fn click_in_app(app: &mut App, point_coords: Point) {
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
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("click frame");
}

fn find_a11y_center_in_app(app: &App, role: A11yRole, label: &str) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                if let Some(a11y) = item_count.a11y_props_ref()
                    && a11y.get_role() == role
                    && a11y.get_label() == label
                {
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if let Some(blue_val) = tree.node_screen_bounds(nid)
                        && blue_val.get_width() > 0.5
                        && blue_val.get_height() > 0.5
                    {
                        return Some(Point::new(
                            blue_val.get_x() + blue_val.get_width() * 0.5,
                            blue_val.get_y() + blue_val.get_height() * 0.5,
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
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                if matches!(item_count.get_kind(), NodeKind::Portal)
                    && item_count
                        .a11y_props_ref()
                        .is_some_and(|alpha_val: &A11yProps| {
                            alpha_val.get_label() == MD_LIGHTBOX_A11Y_PREVIEW
                        })
                    && item_count.style_ref().get_layout().get_display() == Display::Flex
                {
                    return Some(NodeId::new(idx as u32, item_count.get_generation()));
                }
            }
            None
        },
        None,
    )
}

fn find_first_image_in_subtree(tree: &SceneTree, node_id: NodeId) -> Option<NodeId> {
    if let Some(item_count) = tree.get_node(node_id)
        && matches!(item_count.get_kind(), NodeKind::Image(_))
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
    let box_size: Size = Size::new(1440.0, 900.0);
    let safe: SafeAreaInsets = SafeAreaInsets::default();
    let (fw, fh): (f32, f32) = compute_lightbox_fit_size(2000, 1000, box_size, safe);
    assert!(fw <= 1440.0 * 0.90 + 0.5);
    assert!(fh <= 900.0 * 0.82 + 0.5);
    assert!(((fw / fh) - 2.0).abs() < 0.01);
    let (stroke_width, sh): (f32, f32) = compute_lightbox_fit_size(200, 100, box_size, safe);
    assert!((stroke_width - 200.0).abs() < 0.01);
    assert!((sh - 100.0).abs() < 0.01);
    assert_eq!(
        clamp_lightbox_pan(Point::new(120.0, -80.0), (fw, fh), 1.0, box_size),
        Point::default()
    );
    let clamped: Point = clamp_lightbox_pan(Point::new(5000.0, -5000.0), (fw, fh), 2.0, box_size);
    assert!(clamped.get_x() > 0.0 && clamped.get_x() < 1000.0);
    assert!(clamped.get_y() < 0.0 && clamped.get_y() > -1000.0);
}

#[test]
fn markdown_image_click_opens_centered_lightbox_with_zoom_pan_double_click_and_dismiss() {
    Context::clear_network_image_cache();
    EuvOverlayStack::dismiss_all();
    let arch_buf: ImageBuffer = ImageBuffer::new(1600, 800, vec![180u8; 1600 * 800 * 4]);
    let icon_buf: ImageBuffer = ImageBuffer::new(120, 120, vec![120u8; 120 * 120 * 4]);
    Context::cache_network_image("./img/arch.png", arch_buf);
    Context::cache_network_image("./img/icon.png", icon_buf);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1000, 700).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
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
    assert!(
        portal_texts
            .iter()
            .any(|label_str: &String| label_str == "100%")
    );
    assert!(
        !portal_texts
            .iter()
            .any(|content_text: &String| content_text == "Architecture Diagram"),
        "lightbox must show action controls only without bottom caption pill"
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
            assert!(txts.iter().any(|time_step: &String| time_step == "150%"));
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
            assert!(txts.iter().any(|token_val: &String| token_val == "125%"));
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
            assert!(txts.iter().any(|target_val: &String| target_val == "100%"));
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
            assert!(
                txts.iter()
                    .any(|text_value_primary: &String| text_value_primary == "200%")
            );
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
            let computed_style: Style = tree.get_node(portal_id).expect("portal").get_style();
            assert_eq!(computed_style.get_layout().get_display(), Display::None);
            assert_eq!(
                computed_style.get_paint().get_pointer_events(),
                PointerEvents::None
            );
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
    Context::clear_network_image_cache();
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
                let inlines: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(it.get_text());
                let joined: String = inlines
                    .iter()
                    .map(|seg: &EuvMarkdownInline| match seg {
                        EuvMarkdownInline::Text(source_val) => source_val.as_str(),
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
        EuvMarkdown::parse_inlines("A &lt; B &amp; &quot;C&quot; &#39;D&#x27; &nbsp;end");
    let prose_txt: String = prose_inlines
        .into_iter()
        .map(|scale_val: EuvMarkdownInline| match scale_val {
            EuvMarkdownInline::Text(blend_factor) => blend_factor,
            _ => String::new(),
        })
        .collect();
    assert_eq!(prose_txt, "A < B & \"C\" 'D'  end");
    let code_inlines: Vec<EuvMarkdownInline> =
        EuvMarkdown::parse_inlines("Keep `http://&lt;host&gt;:47272` raw");
    assert!(code_inlines.iter().any(|series_item: &EuvMarkdownInline| {
        matches!(series_item, EuvMarkdownInline::Code(char_item_secondary) if char_item_secondary == "http://&lt;host&gt;:47272")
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
                    if let EuvMarkdownInline::Text(blend_factor) = seg {
                        assert!(
                            !blend_factor.trim_start().starts_with("```"),
                            "leaked raw code fence inside paragraph: {blend_factor:?}"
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
            .any(|(line_item, char_item): &(&str, &str)| *line_item == "rust"
                && char_item.contains("use {euv::*, euv_ui::*};"))
    );
    assert!(
        codes
            .iter()
            .any(|(left_val, color_item): &(&str, &str)| *left_val == "rust"
                && color_item.contains("let x: u32 = 42;"))
    );
    assert!(codes.iter().any(
        |(length_val, cell_item): &(&str, &str)| *length_val == "bash"
            && cell_item.contains("cargo test -p euv-ui")
    ));
    assert!(codes.iter().any(
        |(light_dir, component_val): &(&str, &str)| *light_dir == "toml"
            && component_val.contains("euv-ui = \"0.48.1\"")
    ));
    assert!(
        codes.iter().any(
            |(line_item_primary, char_item_primary): &(&str, &str)| *line_item_primary == "rust"
                && char_item_primary.contains("fn inside_list()")
        )
    );
    let has_warning_title: bool = blocks.iter().any(|blue_val: &EuvMarkdownBlock| {
        matches!(
            blue_val,
            EuvMarkdownBlock::Quote {
                kind: EuvMarkdownAlertKind::Warning,
                title: Some(time_step),
                ..
            } if time_step.contains("euv-ui")
        )
    });
    assert!(has_warning_title);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(960, 800).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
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
    assert!(
        texts
            .iter()
            .any(|label_str: &String| label_str.contains("euv_ui"))
    );
    assert!(
        !texts
            .iter()
            .any(|content_text: &String| content_text.trim_start().starts_with("```")),
        "rendered nested markdown leaked raw code fence: {texts:?}"
    );
}

#[test]
fn code_block_fullscreen_fills_viewport_and_restores_chrome_without_dom_fullscreen() {
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(800, 600).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let code_sample: String =
        "fn main() {\n    println!(\"hello fullscreen world from euv-ui\");\n}\n".to_string();
    let _root: NodeId = app.mount(move || {
        let target_node_id: NodeId = EuvCodeBlock::new(code_sample, tokens)
            .language("rust")
            .line_numbers(true)
            .mount();
        let sidebar: NodeId = view! {
            column {
                text { { "Nav" } }
            }
        };
        EuvAppShell::new("Docs".to_string(), sidebar, target_node_id, tokens).mount()
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    assert!(!is_fullscreen_active());
    let fs_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_FULLSCREEN).expect("fs btn");
    click_in_app(&mut app, fs_pt);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fs open anim");
    }
    assert!(is_fullscreen_active());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    let (portal_id, portal_rect): (NodeId, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                if matches!(item_count.get_kind(), NodeKind::Portal)
                    && item_count.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                    && item_count.style_ref().get_layout().get_display() == Display::Flex
                {
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    assert_eq!(
                        item_count.style_ref().get_paint().get_pointer_events(),
                        PointerEvents::Auto
                    );
                    let rect_bounds: Rect = tree.node_screen_bounds(nid).expect("portal bounds");
                    return (nid, rect_bounds);
                }
            }
            (NodeId::default(), Rect::default())
        },
        (NodeId::default(), Rect::default()),
    );
    assert_ne!(portal_id, NodeId::default());
    assert!((portal_rect.get_width() - 800.0).abs() < 1.0);
    assert!((portal_rect.get_height() - 600.0).abs() < 1.0);
    app.set_exact_physical_viewport(1024, 768, 1.0);
    let _: FrameStats = app.step_frame().expect("resize in fs");
    let resized_rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(portal_id).expect("resized portal"),
        Rect::default(),
    );
    assert!((resized_rect.get_width() - 1024.0).abs() < 1.0);
    assert!((resized_rect.get_height() - 768.0).abs() < 1.0);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("esc close anim");
    }
    assert!(!is_fullscreen_active());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let (portal_hidden, chrome_visible): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let p_st: Style = tree.get_node(portal_id).expect("portal").get_style();
            let hidden: bool = p_st.get_layout().get_display() == Display::None
                && p_st.get_paint().get_pointer_events() == PointerEvents::None;
            let has_chrome: bool = tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && scene_node.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                    && scene_node.style_ref().get_layout().get_display() != Display::None
            });
            (hidden, has_chrome)
        },
        (false, false),
    );
    assert!(portal_hidden);
    assert!(chrome_visible);
    reset_fullscreen_state();
}

#[test]
fn code_block_fullscreen_scrolls_across_empty_rows_and_blank_area_without_stretching_inline() {
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(800, 600).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let wide_short_code: String = concat!(
        "pub fn long_fullscreen_scroll_probe(alpha_param: f32, beta_param: f32, gamma_param: f32, delta_param: f32, epsilon_param: f32, zeta_param: f32) -> f32 {\n",
        "\n",
        "    alpha_param + beta_param + gamma_param + delta_param + epsilon_param + zeta_param\n",
        "}"
    )
    .to_string();
    let cb_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cb_set: Rc<Cell<NodeId>> = Rc::clone(&cb_slot);
    let _root: NodeId = app.mount(move || {
        let target_node_id: NodeId = EuvCodeBlock::new(wide_short_code, tokens)
            .language("rust")
            .line_numbers(true)
            .mount();
        cb_set.set(target_node_id);
        target_node_id
    });
    let _: FrameStats = app.step_frame().expect("init frame");
    let inline_h: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(cb_slot.get())
                .expect("inline code block bounds")
                .get_height()
        },
        0.0,
    );
    assert!(
        inline_h > 40.0 && inline_h < 320.0,
        "inline code block must wrap content height rather than stretching to viewport: {inline_h}"
    );
    let fs_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_FULLSCREEN).expect("fs btn");
    click_in_app(&mut app, fs_pt);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fs open anim");
    }
    assert!(is_fullscreen_active());
    let (body_scroll, code_h_scroll, body_rect, h_rect): (NodeId, NodeId, Rect, Rect) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut portal_id: NodeId = NodeId::default();
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if item_count.get_alive()
                        && matches!(item_count.get_kind(), NodeKind::Portal)
                        && item_count.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                        && item_count.style_ref().get_layout().get_display() == Display::Flex
                    {
                        portal_id = NodeId::new(idx as u32, item_count.get_generation());
                        break;
                    }
                }
                let mut scroll_views: Vec<NodeId> = Vec::new();
                let mut stack: Vec<NodeId> = vec![portal_id];
                while let Some(cur) = stack.pop() {
                    if let Some(node_entry) = tree.get_node(cur) {
                        if matches!(node_entry.get_kind(), NodeKind::ScrollView) {
                            scroll_views.push(cur);
                        }
                        for ch in tree.children_iter(cur).rev() {
                            stack.push(ch);
                        }
                    }
                }
                let outer_sc: NodeId = scroll_views.first().copied().unwrap_or_default();
                let inner_sc: NodeId = scroll_views.get(1).copied().unwrap_or_default();
                let outer_r: Rect = tree.node_screen_bounds(outer_sc).unwrap_or_default();
                let inner_r: Rect = tree.node_screen_bounds(inner_sc).unwrap_or_default();
                (outer_sc, inner_sc, outer_r, inner_r)
            },
            (
                NodeId::default(),
                NodeId::default(),
                Rect::default(),
                Rect::default(),
            ),
        );
    assert_ne!(body_scroll, NodeId::default());
    assert_ne!(code_h_scroll, NodeId::default());
    assert!(
        h_rect.get_height() >= body_rect.get_height() - 16.0,
        "fullscreen code_h_scroll must fill fullscreen body height: h={} body={}",
        h_rect.get_height(),
        body_rect.get_height()
    );
    let wid: WindowId = app.get_window_state().get_id();
    let blank_below_pt: Point = Point::new(
        h_rect.get_x() + h_rect.get_width() * 0.5,
        h_rect.get_y() + h_rect.get_height() - 24.0,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(blank_below_pt.get_x(), blank_below_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(140.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("blank area h-scroll");
    let sx_after_blank: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(code_h_scroll)
                .expect("code_h_scroll")
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(
        sx_after_blank > 40.0,
        "scrolling in blank area below code lines must scroll fullscreen code block horizontally, got {sx_after_blank}"
    );
    let gutter_blank_pt: Point = Point::new(
        body_rect.get_x() + 10.0,
        body_rect.get_y() + body_rect.get_height() - 24.0,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(gutter_blank_pt.get_x(), gutter_blank_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(140.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("gutter blank h-scroll");
    let sx_after_gutter: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(code_h_scroll)
                .expect("code_h_scroll")
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(
        sx_after_gutter > sx_after_blank + 40.0,
        "scrolling over left gutter blank area must also fall back to horizontal code scroll: before={sx_after_blank}, after={sx_after_gutter}"
    );
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
}

#[test]
fn code_block_sticky_left_gutter_stays_fixed_during_horizontal_scroll_with_tight_symmetrical_padding()
 {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(390, 600).clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("headless app");
    let mut lines: Vec<String> = Vec::new();
    lines.push(
        "pub fn compute_wide_symmetrical_code_block_layout(alpha_param: f32, beta_param: f32, gamma_param: f32, delta_param: f32) -> f32 {"
            .to_string(),
    );
    for idx in 2..=12usize {
        lines.push(format!("    let step_{idx}: f32 = alpha_param + {idx}.0;"));
    }
    let wide_code: String = lines.join("\n");
    let cb_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cb_set: Rc<Cell<NodeId>> = Rc::clone(&cb_slot);
    let _root: NodeId = app.mount(move || {
        let target_node_id: NodeId = EuvCodeBlock::new(wide_code, tokens)
            .language("rust")
            .line_numbers(true)
            .mount();
        cb_set.set(target_node_id);
        target_node_id
    });
    let _: FrameStats = app.step_frame().expect("frame");
    let cb_id: NodeId = cb_slot.get();
    let (card_x, gutter_id, gutter_x0, code_h_scroll, code_text_id, code_x0, scroll_pt): (
        f32,
        NodeId,
        f32,
        NodeId,
        NodeId,
        f32,
        Point,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let card_r: Rect = tree.node_screen_bounds(cb_id).expect("card rect");
            let mut g_id: NodeId = NodeId::default();
            let mut h_sc: NodeId = NodeId::default();
            let mut c_txt: NodeId = NodeId::default();
            let mut stack: Vec<NodeId> = vec![cb_id];
            while let Some(cur) = stack.pop() {
                if let Some(item_count) = tree.get_node(cur) {
                    if matches!(item_count.get_kind(), NodeKind::Portal) {
                        continue;
                    }
                    if matches!(item_count.get_kind(), NodeKind::ScrollView) {
                        h_sc = cur;
                    }
                    if let NodeKind::Text(blend_factor) = item_count.get_kind() {
                        if blend_factor == "1" && g_id == NodeId::default() {
                            g_id = cur;
                        }
                        if blend_factor.contains("compute_wide_symmetrical_code_block_layout")
                            && c_txt == NodeId::default()
                        {
                            c_txt = cur;
                        }
                    }
                    for ch in tree.children_iter(cur).rev() {
                        stack.push(ch);
                    }
                }
            }
            let gr: Rect = tree.node_screen_bounds(g_id).expect("gutter 1 rect");
            let cr: Rect = tree.node_screen_bounds(c_txt).expect("code text rect");
            let sr: Rect = tree.node_screen_bounds(h_sc).expect("h scroll rect");
            let point_coords: Point =
                Point::new(sr.get_x() + sr.get_width() * 0.5, sr.get_y() + 24.0);
            (
                card_r.get_x(),
                g_id,
                gr.get_x(),
                h_sc,
                c_txt,
                cr.get_x(),
                point_coords,
            )
        },
        (
            0.0,
            NodeId::default(),
            0.0,
            NodeId::default(),
            NodeId::default(),
            0.0,
            Point::default(),
        ),
    );
    assert!(compute_code_gutter_width(12, CODE_FONT_SIZE) <= 36.0);
    const {
        assert!(CODE_GUTTER_PAD_LEFT <= 10.0);
    }
    assert!(
        gutter_x0 - card_x <= 24.0,
        "line number 1 too far from left edge: {}",
        gutter_x0 - card_x
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(scroll_pt.get_x(), scroll_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(160.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("h scroll frame");
    let (gutter_x1, code_x1, scroll_x1): (f32, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let gx: f32 = tree.node_screen_bounds(gutter_id).expect("g1").get_x();
            let cx: f32 = tree.node_screen_bounds(code_text_id).expect("c1").get_x();
            let sx: f32 = tree
                .get_node(code_h_scroll)
                .expect("h_sc")
                .get_layout_box()
                .get_scroll_offset()
                .get_x();
            (gx, cx, sx)
        },
        (0.0, 0.0, 0.0),
    );
    assert!(scroll_x1 > 60.0, "right code pane must scroll horizontally");
    assert!(
        (gutter_x1 - gutter_x0).abs() < 0.01,
        "left line-number gutter must stay fixed while code scrolls: before={gutter_x0}, after={gutter_x1}"
    );
    assert!(
        code_x1 < code_x0 - 50.0,
        "code text must shift left on horizontal scroll"
    );
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(5000.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("max right scroll");
    let (tail_gap_px, max_scroll_x): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let sc_r: Rect = tree.node_screen_bounds(code_h_scroll).expect("sc rect");
            let lb: LayoutBox = tree.get_node(code_h_scroll).expect("h_sc").get_layout_box();
            let max_sx: f32 =
                (lb.get_content_size().get_width() - lb.get_content_bounds().get_width()).max(0.0);
            let mut max_span_right: f32 = 0.0;
            let mut stack: Vec<NodeId> = vec![code_h_scroll];
            while let Some(cur) = stack.pop() {
                if let Some(node_entry) = tree.get_node(cur) {
                    if matches!(node_entry.get_kind(), NodeKind::Text(_))
                        && let Some(red_val) = tree.node_screen_bounds(cur)
                    {
                        max_span_right = max_span_right.max(red_val.right());
                    }
                    for ch in tree.children_iter(cur) {
                        stack.push(ch);
                    }
                }
            }
            ((sc_r.right() - max_span_right).max(0.0), max_sx)
        },
        (999.0, 0.0),
    );
    assert!(max_scroll_x > 100.0);
    assert!(
        tail_gap_px <= CODE_BODY_PAD_X + 6.0,
        "trailing right space must stay tightly symmetrical (~{CODE_BODY_PAD_X}px), got {tail_gap_px}px"
    );
}

#[test]
fn markdown_inline_badges_render_at_uniform_20px_height() {
    ReactiveRuntime::reset();
    Context::clear_network_image_cache();
    let badgen_url: &str = "https://flat.badgen.net/github/license/euv-dev/euv";
    let shields_url: &str = "https://img.shields.io/crates/v/euv.svg?style=for-the-badge";
    let fallback_url: &str = "https://example.com/custom-ci-badge.png";
    Context::cache_network_image(badgen_url, ImageBuffer::new(80, 20, vec![255; 80 * 20 * 4]));
    Context::cache_network_image(
        shields_url,
        ImageBuffer::new(180, 28, vec![255; 180 * 28 * 4]),
    );
    Context::cache_network_image(
        fallback_url,
        ImageBuffer::new(120, 24, vec![255; 120 * 24 * 4]),
    );
    let md: String = format!(
        "[![License]({badgen_url})](https://github.com/euv-dev/euv) [![Crates]({shields_url})](https://crates.io/crates/euv) [![CI]({fallback_url})](https://github.com/euv-dev/euv/actions)"
    );
    let mut wcfg: WindowConfig = WindowConfig::default();
    wcfg.set_size(960, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(wcfg);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let _: NodeId = app.mount(move || EuvMarkdown::new(md, tokens).mount());
    let _: FrameStats = app.step_frame().expect("frame 1");
    let _: FrameStats = app.step_frame().expect("frame 2");
    let badge_sizes: Vec<(String, f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(String, f32, f32)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(item_count) = tree.get_node(nid) {
                    if matches!(item_count.get_kind(), NodeKind::Image(_))
                        && let Some(red_val) = tree.node_screen_bounds(nid)
                    {
                        let text_value: String = item_count
                            .a11y_props_ref()
                            .map(|alpha_val: &A11yProps| alpha_val.get_label().clone())
                            .unwrap_or_default();
                        out.push((text_value, red_val.get_width(), red_val.get_height()));
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            out
        },
        Vec::new(),
    );
    Context::clear_network_image_cache();
    assert_eq!(
        badge_sizes.len(),
        3,
        "expected 3 badge images: {badge_sizes:?}"
    );
    for (label_text, width_val, height_val) in badge_sizes.iter() {
        assert!(
            (*height_val - 20.0).abs() <= 0.5,
            "badge '{label_text}' must lay out at uniform 20px height, got {width_val}x{height_val}"
        );
        assert!(
            *width_val >= 44.0 && *width_val <= 260.0,
            "badge '{label_text}' width must preserve aspect ratio cleanly, got {width_val}x{height_val}"
        );
    }
}

#[test]
fn theme_switch_preserves_code_block_eva_syntax_colors() {
    let mut wcfg: WindowConfig = WindowConfig::default();
    wcfg.set_size(960, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(wcfg);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("app");
    let light: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Dark);
    let code: &str = "fn render(count: i32) -> &str { \"hello\" }";
    let root_id: NodeId = app.mount(move || {
        EuvCodeBlock::new(code.to_string(), light)
            .language("rust")
            .line_numbers(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame light");
    app.get_scene().with_write(
        |tree: &mut SceneTree| remap_subtree_theme_in_place(tree, root_id, light, dark),
        (),
    );
    let _: FrameStats = app.step_frame().expect("frame dark");
    let dark_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Dark);
    let colors: Vec<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<Color> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::Text(_)) {
                        out.push(node.style_ref().get_text().get_color());
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(
        colors.contains(&dark_eva.get_keyword()),
        "dark theme switch must keep Eva Dark keyword color, got {colors:?}"
    );
    assert!(
        colors.contains(&dark_eva.get_function()),
        "dark theme switch must keep Eva Dark function color, got {colors:?}"
    );
    assert!(
        colors.contains(&dark_eva.get_string()),
        "dark theme switch must keep Eva Dark string color, got {colors:?}"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| remap_subtree_theme_in_place(tree, root_id, dark, light),
        (),
    );
    let _: FrameStats = app.step_frame().expect("frame light back");
    let light_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Light);
    let light_colors: Vec<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<Color> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::Text(_)) {
                        out.push(node.style_ref().get_text().get_color());
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(
        light_colors.contains(&light_eva.get_function()),
        "light theme switch must keep Eva Light function color, got {light_colors:?}"
    );
    assert!(
        light_colors.contains(&light_eva.get_keyword()),
        "light theme switch must keep Eva Light keyword color, got {light_colors:?}"
    );
}

#[test]
fn markdown_tip_quote_left_bar_is_inset_and_pill_rounded() {
    let mut wcfg: WindowConfig = WindowConfig::default();
    wcfg.set_size(800, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(wcfg);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let quote_root: NodeId = app.mount(move || {
        EuvMarkdownQuote::new(
            EuvMarkdownAlertKind::Tip,
            vec!["Tip body content".to_string()],
            tokens,
        )
        .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame");
    let bar_info: Option<(Edges, CornerRadius, CornerRadius)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let root_r: CornerRadius = tree
                .get_node(quote_root)?
                .style_ref()
                .get_paint()
                .get_radius();
            let first_child: NodeId = tree.children_iter(quote_root).next()?;
            let bar: &SceneNode = tree.get_node(first_child)?;
            Some((
                bar.style_ref().get_layout().get_margin(),
                bar.style_ref().get_paint().get_radius(),
                root_r,
            ))
        },
        None,
    );
    let (margin, bar_radius, root_radius): (Edges, CornerRadius, CornerRadius) =
        bar_info.expect("tip quote must mount a left accent bar");
    assert!(
        margin.get_left() >= SPACE_XS,
        "left accent bar must be inset horizontally from rounded outer border, got {margin:?}"
    );
    assert!(
        margin.get_top() >= (root_radius.get_top_left() - 1.0).max(SPACE_XS) - 0.1
            && margin.get_bottom() >= (root_radius.get_bottom_left() - 1.0).max(SPACE_XS) - 0.1,
        "left accent bar must clear outer rounded corners vertically, got margin={margin:?}, root_radius={root_radius:?}"
    );
    assert!(
        bar_radius.get_top_left() >= RADIUS_PILL - 0.1,
        "left accent bar must use pill corner radius, got {bar_radius:?}"
    );
}

#[test]
fn enter_fullscreen_for_portal_requires_visible_nonempty_portal() {
    reset_fullscreen_state();
    let mut wcfg: WindowConfig = WindowConfig::default();
    wcfg.set_size(800, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(wcfg);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).expect("app");
    let mut portal_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(Style::default());
                let mut pst: Style = Style::default();
                pst.get_mut_layout().set_display(Display::None);
                let target_node_id: NodeId = tree.create_portal(pst);
                tree.append_child(root, target_node_id);
                portal_id = target_node_id;
                root
            },
            NodeId::default(),
        )
    });
    let ctx: Context = app.get_context().clone();
    assert!(
        !EuvFullscreenContext::enter_for_portal(&ctx, portal_id),
        "hidden empty portal must not trigger system fullscreen"
    );
    assert!(!is_fullscreen_active());
    assert!(!ctx.immersive_fullscreen_signal().get_untracked());

    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            let child: NodeId = tree.create_view(Style::default());
            tree.replace_children(portal_id, vec![child]);
            if let Some(item_count) = tree.get_node_mut(portal_id) {
                item_count
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
                item_count.get_mut_style().get_mut_paint().set_opacity(0.0);
            }
        },
        (),
    );
    assert!(
        !EuvFullscreenContext::enter_for_portal(&ctx, portal_id),
        "zero-opacity portal must not trigger system fullscreen"
    );
    assert!(!is_fullscreen_active());

    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node_entry) = tree.get_node_mut(portal_id) {
                node_entry.get_mut_style().get_mut_paint().set_opacity(1.0);
            }
        },
        (),
    );
    assert!(
        EuvFullscreenContext::enter_for_portal(&ctx, portal_id),
        "visible non-empty portal must enter system fullscreen"
    );
    assert!(is_fullscreen_active());
    assert!(ctx.immersive_fullscreen_signal().get_untracked());
    exit_fullscreen();
    reset_fullscreen_state();
}

#[test]
fn markdown_inline_emoji_and_bold_spans_measure_cleanly() {
    let mut regular: TextStyle = TextStyle::default();
    regular.set_font_size(14.0);
    let mut bold: TextStyle = regular;
    bold.set_weight(FontWeight::Bold);
    assert!(
        GlyphKey::measure_char_advance('🚀', regular) >= 14.0,
        "emoji must measure as wide unicode"
    );
    assert!(
        GlyphKey::measure_char_advance('✨', regular) >= 14.0,
        "dingbat emoji must measure as wide unicode"
    );
    assert_eq!(
        GlyphKey::measure_char_advance('\u{FE0F}', regular),
        0.0,
        "variation selector must have zero advance"
    );
    assert!(
        GlyphKey::measure_char_advance('a', bold) > GlyphKey::measure_char_advance('a', regular),
        "bold proportional glyphs must reserve wider advance than regular"
    );
}

#[test]
fn button_and_toggle_hover_press_click_keep_constant_width_border_and_scale() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let clicked: Signal<usize> = Signal::new(0);
    let toggled: Signal<bool> = Signal::new(false);
    let btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tog_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_c: Rc<Cell<NodeId>> = Rc::clone(&btn_ref);
    let tog_c: Rc<Cell<NodeId>> = Rc::clone(&tog_ref);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let target_node_id: NodeId = EuvButton::new("Save Changes".to_string(), tokens)
            .on_click(move |_: &Event| {
                let _: bool = clicked.set(clicked.get_untracked() + 1);
            })
            .mount();
        let element_id: NodeId = EuvToggle::new(toggled, "Bold".to_string(), tokens).mount();
        btn_c.set(target_node_id);
        tog_c.set(element_id);
        let row_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(SPACE_MD))
            Flex::AlignItems(AlignItems::Center)
        };
        view! {
            row {
                style: row_secondary_style
                { target_node_id }
                { element_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let btn_id: NodeId = btn_ref.get();
    let tog_id: NodeId = tog_ref.get();
    let snapshot = move |app_ref: &App, nid: NodeId| -> (f32, f32, bool, Transform2D) {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let scene_node: &SceneNode = tree.get_node(nid).unwrap();
                let paint_style: PaintStyle = scene_node.style_ref().get_paint();
                (
                    scene_node.get_layout_box().get_bounds().get_width(),
                    paint_style.get_border().get_width(),
                    paint_style.focus_ring_border().is_some(),
                    paint_style.get_transform(),
                )
            },
            (0.0, 0.0, false, Transform2D::default()),
        )
    };
    let (btn_w0, btn_bw0, btn_ring0, btn_tf0): (f32, f32, bool, Transform2D) =
        snapshot(&app, btn_id);
    let (tog_w0, tog_bw0, tog_ring0, tog_tf0): (f32, f32, bool, Transform2D) =
        snapshot(&app, tog_id);
    assert!(!btn_ring0, "EuvButton must not set an outer focus ring");
    assert!(!tog_ring0, "EuvToggle must not set an outer focus ring");
    assert_eq!(btn_tf0, Transform2D::default());
    assert_eq!(tog_tf0, Transform2D::default());

    for target_id in [btn_id, tog_id] {
        let center: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                let rect_bounds: Rect = tree.node_screen_bounds(target_id).unwrap();
                Point::new(
                    rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                    rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                )
            },
            Point::default(),
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let (w_h, bw_h, ring_h, tf_h): (f32, f32, bool, Transform2D) = snapshot(&app, target_id);
        let (exp_w, exp_bw): (f32, f32) = if target_id == btn_id {
            (btn_w0, btn_bw0)
        } else {
            (tog_w0, tog_bw0)
        };
        assert!(
            (w_h - exp_w).abs() < 0.01,
            "hover must not change button width"
        );
        assert!(
            (bw_h - exp_bw).abs() < 0.01,
            "hover must not change border width"
        );
        assert!(!ring_h, "hover must not add focus ring");
        assert_eq!(tf_h, Transform2D::default(), "hover must not scale button");

        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let (w_p, bw_p, ring_p, tf_p): (f32, f32, bool, Transform2D) = snapshot(&app, target_id);
        assert!(
            (w_p - exp_w).abs() < 0.01,
            "press must not change button width"
        );
        assert!(
            (bw_p - exp_bw).abs() < 0.01,
            "press must not change border width"
        );
        assert!(!ring_p, "press must not add focus ring");
        assert_eq!(tf_p, Transform2D::default(), "press must not scale button");

        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let (w_c, bw_c, ring_c, tf_c): (f32, f32, bool, Transform2D) = snapshot(&app, target_id);
        assert!(
            (w_c - exp_w).abs() < 0.01,
            "click must not change button width"
        );
        assert!(
            (bw_c - exp_bw).abs() < 0.01,
            "click must not change border width"
        );
        assert!(!ring_c, "click must not add focus ring");
        assert_eq!(tf_c, Transform2D::default(), "click must not scale button");
    }
    assert_eq!(clicked.get_untracked(), 1);
    assert!(toggled.get_untracked());
}

#[test]
fn wheel_scroll_burst_keeps_mouse_hover_and_click_responsive() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let clicks: Signal<usize> = Signal::new(0);
    let btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_c: Rc<Cell<NodeId>> = Rc::clone(&btn_ref);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let mut rows: Vec<NodeId> = Vec::with_capacity(24);
        let target_node_id: NodeId = EuvButton::new("Scroll Target".to_string(), tokens)
            .on_click(move |_: &Event| {
                let _: bool = clicks.set(clicks.get_untracked() + 1);
            })
            .mount();
        btn_c.set(target_node_id);
        rows.push(target_node_id);
        for idx in 0..23_usize {
            rows.push({
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(44.0))
                    Flex::Shrink(FlexFactor::None)
                };
                view! {
                    row {
                        style: row_style
                        text { { format!("Item {idx}") } }
                    }
                }
            });
        }
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::Overflow(Overflow::Scroll)
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(8.0))
        };
        view! {
            scroll {
                style: scroll_style
                ..rows
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let btn_id: NodeId = btn_ref.get();
    let btn_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rect_bounds: Rect = tree.node_screen_bounds(btn_id).unwrap();
            Point::new(
                rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );

    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(btn_pt.get_x(), btn_pt.get_y() + 120.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 20.0)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -20.0)));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(btn_pt.get_x(), btn_pt.get_y()),
    ));
    let hovered: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(btn_id)
                .map(|scene_node: &SceneNode| scene_node.get_interaction().get_hovered())
                .unwrap_or(false)
        },
        false,
    );
    assert!(
        hovered,
        "mouse hover must stay active immediately during wheel scrolling"
    );

    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(btn_pt.get_x(), btn_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 4.0)));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(btn_pt.get_x(), btn_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        clicks.get_untracked(),
        1,
        "mouse click must not be cancelled by concurrent wheel scroll events"
    );
}

#[test]
fn desktop_app_shell_sidebar_nav_rail_scrolls_overflowing_items() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/item-0".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 520).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let mut nav_items: Vec<EuvNavItem> = Vec::with_capacity(28);
        for idx in 0..28_usize {
            nav_items.push(
                EuvNavItem::new(format!("/item-{idx}"), format!("Section {idx}"))
                    .section(if idx < 14 { "Core" } else { "Extra" }),
            );
        }
        let sidebar: NodeId = EuvSidebarNav::new(nav_items, route_sig, tokens).mount();
        let body: NodeId = view! { column { text { "Main Page" } } };
        EuvAppShell::new("Euv Studio".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 200.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let scrolled_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut max_off: f32 = 0.0;
            for node in tree.get_nodes() {
                if node.get_alive() && matches!(node.get_kind(), NodeKind::ScrollView) {
                    let rect_bounds: Rect = node.get_layout_box().get_bounds();
                    if rect_bounds.get_width() > 180.0 && rect_bounds.get_width() < 300.0 {
                        max_off = max_off.max(node.get_layout_box().get_scroll_offset().get_y());
                    }
                }
            }
            max_off
        },
        0.0,
    );
    assert!(
        scrolled_y > 50.0,
        "desktop sidebar nav_rail must scroll when items overflow (got {scrolled_y})"
    );
}

#[test]
fn markdown_inline_code_paragraph_has_no_double_gap_and_consistent_badge_padding() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(900, 400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let para_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let para_c: Rc<Cell<NodeId>> = Rc::clone(&para_ref);
    let badge_c: Rc<Cell<NodeId>> = Rc::clone(&badge_ref);
    let _: NodeId = app.mount(move || {
        let inlines: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(
            ":info: Every Markdown block below compiles directly to native `euv` scene nodes.",
        );
        let p_node: NodeId = EuvMarkdownParagraph::new(inlines, tokens).mount();
        let b_node: NodeId = EuvBadge::new("v1.0".to_string(), EuvTone::Primary, tokens).mount();
        para_c.set(p_node);
        badge_c.set(b_node);
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_secondary_style
                { p_node }
                { b_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let p_node: &SceneNode = tree.get_node(para_ref.get()).unwrap();
            assert_eq!(
                p_node.style_ref().get_layout().get_column_gap(),
                0.0,
                "rich inline paragraph must not add extra column_gap on top of text spaces"
            );
            let b_node: &SceneNode = tree.get_node(badge_ref.get()).unwrap();
            assert_eq!(
                b_node.style_ref().get_layout().get_padding(),
                Edges::symmetric(0.0, SPACE_SM),
                "EuvBadge padding must match SPACE_SM consistency token"
            );
        },
        (),
    );
}

#[test]
fn input_and_textarea_keep_semantic_focus_ring_and_stable_border_on_focus_click_hover() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let val_input: Signal<String> = Signal::new(String::new());
    let val_area: Signal<String> = Signal::new(String::new());
    let input_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let area_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_c: Rc<Cell<NodeId>> = Rc::clone(&input_ref);
    let area_c: Rc<Cell<NodeId>> = Rc::clone(&area_ref);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let target_node_id: NodeId = EuvInput::new(val_input, "Email".to_string(), tokens).mount();
        let area: NodeId = EuvTextarea::new(val_area, "Notes".to_string(), tokens).mount();
        input_c.set(target_node_id);
        area_c.set(area);
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: column_style
                { target_node_id }
                { area }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    for target_id in [input_ref.get(), area_ref.get()] {
        let (w0, bw0, ring0): (f32, f32, Option<Border>) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let scene_node: &SceneNode = tree.get_node(target_id).unwrap();
                let paint_style: PaintStyle = scene_node.style_ref().get_paint();
                (
                    scene_node.get_layout_box().get_bounds().get_width(),
                    paint_style.get_border().get_width(),
                    paint_style.focus_ring_border(),
                )
            },
            (0.0, 0.0, None),
        );
        let expected_ring: Border = Border::new(
            tokens.get_geometry().get_ring_width(),
            tokens.get_palette().get_ring(),
        );
        assert_eq!(
            ring0,
            Some(expected_ring),
            "input/textarea must keep the semantic focus ring"
        );
        let center: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                let rect_bounds: Rect = tree.node_screen_bounds(target_id).unwrap();
                Point::new(
                    rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                    rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                )
            },
            Point::default(),
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let (w1, bw1, ring1): (f32, f32, Option<Border>) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let target_node: &SceneNode = tree.get_node(target_id).unwrap();
                let node_paint_style: PaintStyle = target_node.style_ref().get_paint();
                (
                    target_node.get_layout_box().get_bounds().get_width(),
                    node_paint_style.get_border().get_width(),
                    node_paint_style.focus_ring_border(),
                )
            },
            (0.0, 0.0, None),
        );
        assert!(
            (w1 - w0).abs() < 0.01,
            "focus/click must not change input width"
        );
        assert!(
            (bw1 - bw0).abs() < 0.01,
            "focus/click must not change input border width"
        );
        assert_eq!(ring1, ring0, "focus/click must preserve the semantic ring");
    }
}

#[test]
fn code_block_single_border_radius_md_zero_corner_bleed_and_hover_padding_spec() {
    for (mode, clear_bg) in [
        (ThemeMode::Light, Color::rgb(255, 255, 255)),
        (ThemeMode::Dark, Color::rgb(9, 9, 11)),
    ] {
        ReactiveRuntime::reset();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let expected_radius: f32 = tokens.get_geometry().get_radius_md();
        for scale in [1.0_f32, 2.0_f32] {
            let mut win: WindowConfig = WindowConfig::default();
            win.set_size(420, 260).set_render(RenderConfig::software());
            let mut config_spec: AppConfig = AppConfig::default();
            config_spec.set_window(win);
            let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
            let mut app: App = App::new(config_spec).unwrap();
            let cb_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let cb_capture: Rc<Cell<NodeId>> = Rc::clone(&cb_ref);
            let _: NodeId = app.mount(move || {
                let pad_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(20.0))
                    Paint::Background(clear_bg)
                };
                let cb_node: NodeId = EuvCodeBlock::new(
                    "fn main() {\n    let count: usize = 42;\n    println!(\"{count}\");\n}"
                        .to_string(),
                    tokens,
                )
                .language("rust")
                .filename("src/main.rs")
                .line_numbers(true)
                .mount();
                cb_capture.set(cb_node);
                view! {
                    column {
                        style: pad_style
                        { cb_node }
                    }
                }
            });
            let _: FrameStats = app.step_frame().unwrap();
            let cb_id: NodeId = cb_ref.get();
            let (cb_bounds, cb_radius): (Rect, CornerRadius) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let node: &SceneNode = tree.get_node(cb_id).unwrap();
                    (
                        node.get_layout_box().get_bounds(),
                        node.style_ref().get_paint().get_radius(),
                    )
                },
                (Rect::default(), CornerRadius::default()),
            );
            assert!(
                (cb_radius.get_top_left() - expected_radius).abs() < 0.01,
                "EuvCodeBlock radius must align with ThemeGeometry::radius_md ({expected_radius}), got {cb_radius:?}"
            );
            let mut dl: DisplayList = DisplayList::default();
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, Size::new(420.0, 260.0), scale, clear_bg, &mut dl);
                },
                (),
            );
            let border_cmds: usize = dl
                .get_commands()
                .iter()
                .filter(|cmd: &&DrawCommand| {
                    matches!(
                        cmd,
                        DrawCommand::FillRoundedRect { rect, border, .. }
                            if (rect.get_x() - cb_bounds.get_x()).abs() < 0.6
                                && (rect.get_y() - cb_bounds.get_y()).abs() < 0.6
                                && (rect.get_width() - cb_bounds.get_width()).abs() < 0.6
                                && border.get_width() > 0.0
                    )
                })
                .count();
            assert_eq!(
                border_cmds, 1,
                "EuvCodeBlock must emit strictly one outer border command (mode={mode:?}, scale={scale})"
            );
            let phys_w: u32 = (420.0 * scale).round() as u32;
            let phys_h: u32 = (260.0 * scale).round() as u32;
            let mut renderer: SoftwareRenderer =
                SoftwareRenderer::with_config(phys_w, phys_h, RenderConfig::default());
            let _: (usize, usize) = renderer.render(&dl, DamageRegion::full());
            let fb: &Framebuffer = renderer.get_framebuffer();
            let px0: u32 = (cb_bounds.get_x() * scale).round() as u32;
            let py0: u32 = (cb_bounds.get_y() * scale).round() as u32;
            let px1: u32 = ((cb_bounds.right() * scale).round() as u32).saturating_sub(1);
            let py1: u32 = ((cb_bounds.bottom() * scale).round() as u32).saturating_sub(1);
            for (cx, cy) in [(px0, py0), (px1, py0), (px0, py1), (px1, py1)] {
                let sample: Color = fb.get_pixel(cx, cy).unwrap();
                assert_eq!(
                    sample, clear_bg,
                    "exterior corner pixel ({cx}, {cy}) outside rounded arc must equal parent clear_bg (mode={mode:?}, scale={scale}), got {sample:?}"
                );
            }
        }
    }
    ReactiveRuntime::reset();
    let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut hover_win: WindowConfig = WindowConfig::default();
    hover_win
        .set_size(640, 480)
        .set_render(RenderConfig::software());
    let mut hover_cfg: AppConfig = AppConfig::default();
    hover_cfg.set_window(hover_win);
    let _: &mut AppConfig = hover_cfg.set_mode(AppMode::Headless);
    let mut app_hover: App = App::new(hover_cfg).unwrap();
    let step_sig: Signal<usize> = Signal::new(0);
    let crumb_sig: Signal<usize> = Signal::new(0);
    let open_sig: Signal<bool> = Signal::new(true);
    let rate_sig: Signal<usize> = Signal::new(3);
    let ids_ref: Rc<RefCell<[NodeId; 4]>> = Rc::new(RefCell::new([NodeId::default(); 4]));
    let ids_capture: Rc<RefCell<[NodeId; 4]>> = Rc::clone(&ids_ref);
    let _: NodeId = app_hover.mount(move || {
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let body_txt: NodeId = view! {
            text {
                { "Body" }
            }
        };
        let steps_node: NodeId = view! {
            EuvSteps {
                labels: vec!["Build".to_string(), "Verify".to_string()]
                active: step_sig
                tokens: tok
            }
        };
        let crumb_node: NodeId = view! {
            EuvBreadcrumb {
                segments: vec!["Home".to_string(), "Components".to_string()]
                active: crumb_sig
                tokens: tok
            }
        };
        let coll_node: NodeId = view! {
            EuvCollapsible {
                open: open_sig
                title: "Details".to_string()
                content: body_txt
                tokens: tok
            }
        };
        let rate_node: NodeId = view! {
            EuvRating {
                value: rate_sig
                tokens: tok
            }
        };
        *ids_capture.borrow_mut() = [steps_node, crumb_node, coll_node, rate_node];
        view! {
            column {
                style: host_st
                { steps_node }
                { crumb_node }
                { coll_node }
                { rate_node }
            }
        }
    });
    let _: FrameStats = app_hover.step_frame().unwrap();
    let roots: [NodeId; 4] = *ids_ref.borrow();
    app_hover.get_scene().with_read(
        |tree: &SceneTree| {
            for root_check in roots {
                let mut found_padded_pointer: bool = false;
                for cid in tree.children_iter(root_check) {
                    if let Some(child_node) = tree.get_node(cid) {
                        let st: &Style = child_node.style_ref();
                        if st.get_paint().get_cursor() == CursorIcon::Pointer {
                            let pad: Edges = st.get_layout().get_padding();
                            let rad: f32 = st.get_paint().get_radius().max_radius();
                            assert!(
                                pad.horizontal() >= SPACE_XS * 2.0
                                    && pad.vertical() >= SPACE_XS * 2.0,
                                "interactive hover target under {root_check:?} must have >= 4px grid padding, got {pad:?}"
                            );
                            assert!(
                                rad >= tok.get_geometry().get_radius_sm() - 1.0,
                                "interactive hover target under {root_check:?} must carry UI spec corner radius, got {rad}"
                            );
                            found_padded_pointer = true;
                        }
                    }
                }
                assert!(found_padded_pointer);
            }
        },
        (),
    );
}

#[test]
fn inline_links_highlights_pills_and_standalone_components_hug_text_across_themes_dpr_and_viewports()
 {
    for mode in [ThemeMode::Light, ThemeMode::Dark].into_iter() {
        for (vw, scale) in
            [(390_u32, 3.0_f32), (1280_u32, 2.0_f32), (1920_u32, 1.0_f32)].into_iter()
        {
            ReactiveRuntime::reset();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
            let mut win: WindowConfig = WindowConfig::default();
            let _: &mut WindowConfig = win.set_size(vw, 900).set_render(RenderConfig::software());
            let mut cfg: AppConfig = AppConfig::default();
            let _: &mut AppConfig = cfg.set_window(win);
            let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
            let mut app: App = App::new(cfg).unwrap();
            let wid: WindowId = app.get_window_state().get_id();
            let ids_slot: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
            let ids_write: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids_slot);
            let para_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let para_write: Rc<Cell<NodeId>> = Rc::clone(&para_slot);
            let _: NodeId = app.mount(move || {
                let tag_n: NodeId = EuvTag::new("Rust UI".to_string(), EuvTone::Primary, tokens).mount();
                let badge_n: NodeId = EuvBadge::new("v0.52.0".to_string(), EuvTone::Success, tokens).mount();
                let kbd_n: NodeId = EuvKbd::new("Cmd+K".to_string(), tokens).mount();
                let marker_n: NodeId = EuvMarker::new("1".to_string(), "Marker".to_string(), EuvTone::Primary, tokens).mount();
                let ext_link_n: NodeId = EuvExternalLink::new(
                    "Open Docs".to_string(),
                    "https://euv-dev.github.io/euv/".to_string(),
                    tokens,
                )
                .mount();
                let link_btn_n: NodeId = EuvButton::new("Inline Link".to_string(), tokens)
                    .variant(EuvButtonVariant::Link)
                    .mount();
                let code_n: NodeId = EuvMarkdownInlineCode::new("style!".to_string(), tokens).mount();
                let inlines: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(
                    "See ==highlighted callouts==, ==中文高亮==, <https://euv-dev.github.io/euv/>, and [查看文档](https://euv-dev.github.io/euv/).",
                );
                let para_n: NodeId = EuvMarkdownParagraph::new(inlines, tokens).mount();
                *ids_write.borrow_mut() = vec![
                    tag_n, badge_n, kbd_n, marker_n, ext_link_n, link_btn_n, code_n,
                ];
                para_write.set(para_n);
                let host_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                view! {
                    column {
                        style: host_st
                        { tag_n }
                        { badge_n }
                        { kbd_n }
                        { marker_n }
                        { ext_link_n }
                        { link_btn_n }
                        { code_n }
                        { para_n }
                    }
                }
            });
            app.dispatch_window_event(WindowEvent::Resized(wid, vw, 900, scale));
            let _: FrameStats = app.step_frame().unwrap();
            let standalone_ids: Vec<NodeId> = ids_slot.borrow().clone();
            let para_id: NodeId = para_slot.get();
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let max_allowed_standalone: f32 = (vw as f32 - SPACE_MD * 2.0) * 0.72;
                    for nid in standalone_ids.iter().copied() {
                        let node: &SceneNode = tree.get_node(nid).unwrap();
                        let bounds: Rect = node.get_layout_box().get_bounds();
                        assert!(
                            bounds.get_width() > 12.0 && bounds.get_width() < max_allowed_standalone,
                            "standalone inline pill {nid:?} stretched unexpectedly at vw={vw} mode={mode:?}: w={}",
                            bounds.get_width()
                        );
                    }
                    for cid in tree.children_iter(para_id) {
                        let cnode: &SceneNode = tree.get_node(cid).unwrap();
                        if !matches!(cnode.get_kind(), NodeKind::View) {
                            continue;
                        }
                        let c_bounds: Rect = cnode.get_layout_box().get_bounds();
                        let c_pad: Edges = cnode.style_ref().get_layout().get_padding();
                        if let Some(txt_id) = tree.first_child(cid)
                            && let Some(tnode) = tree.get_node(txt_id)
                            && matches!(tnode.get_kind(), NodeKind::Text(_))
                        {
                            let t_bounds: Rect = tnode.get_layout_box().get_bounds();
                            let expected_w: f32 = t_bounds.get_width() + c_pad.horizontal();
                            assert!(
                                (c_bounds.get_width() - expected_w).abs() <= 2.5,
                                "inline wrapper {cid:?} has trailing whitespace at vw={vw} scale={scale}: box_w={} expected={expected_w}",
                                c_bounds.get_width()
                            );
                        }
                    }
                },
                (),
            );
        }
    }
}

#[test]
fn multi_word_and_cjk_hyperlink_hover_highlights_entire_link_uniformly_with_seamless_joins() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1200, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let para_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let para_write: Rc<Cell<NodeId>> = Rc::clone(&para_slot);
    let _: NodeId = app.mount(move || {
        let inlines: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(
            "Visit [Documentation Links](https://euv-dev.github.io/euv/) or [查看完整文档](https://euv-dev.github.io/euv/) now.",
        );
        let p_node: NodeId = EuvMarkdownParagraph::new(inlines, tokens).mount();
        para_write.set(p_node);
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: host_st
                { p_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let para_id: NodeId = para_slot.get();
    let (en_segs, zh_segs): (Vec<NodeId>, Vec<NodeId>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut en: Vec<NodeId> = Vec::new();
            let mut zh: Vec<NodeId> = Vec::new();
            for cid in tree.children_iter(para_id) {
                if let Some(node) = tree.get_node(cid)
                    && let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Link
                {
                    if a11y.get_label() == "Documentation Links" {
                        en.push(cid);
                    } else if a11y.get_label() == "查看完整文档" {
                        zh.push(cid);
                    }
                }
            }
            (en, zh)
        },
        (Vec::new(), Vec::new()),
    );
    assert_eq!(en_segs.len(), 3);
    assert!(zh_segs.len() >= 4);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for group in [&en_segs, &zh_segs].into_iter() {
                let first_pad: Edges = tree
                    .get_node(group[0])
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_padding();
                let last_pad: Edges = tree
                    .get_node(*group.last().unwrap())
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_padding();
                assert_eq!(first_pad.get_left(), SPACE_XS);
                assert_eq!(first_pad.get_right(), 0.0);
                assert_eq!(last_pad.get_left(), 0.0);
                assert_eq!(last_pad.get_right(), SPACE_XS);
                for pair in group.windows(2) {
                    let b0: Rect = tree.node_screen_bounds(pair[0]).unwrap();
                    let b1: Rect = tree.node_screen_bounds(pair[1]).unwrap();
                    assert!(
                        (b1.get_x() - b0.right()).abs() <= 0.5,
                        "same-line link segments must join seamlessly with 0px gap: b0={b0:?} b1={b1:?}"
                    );
                }
            }
            let mid_node: &SceneNode = tree.get_node(en_segs[1]).unwrap();
            let mid_pad: Edges = mid_node.style_ref().get_layout().get_padding();
            assert_eq!(mid_pad.get_left(), 0.0);
            assert_eq!(mid_pad.get_right(), 0.0);
            assert_eq!(
                mid_node.style_ref().get_paint().get_radius(),
                CornerRadius::all(0.0)
            );
            let mid_bounds: Rect = tree.node_screen_bounds(en_segs[1]).unwrap();
            assert!(
                mid_bounds.get_width() > 0.0,
                "split inter-word space link segment must preserve positive width: {mid_bounds:?}"
            );
            let mid_kids: Vec<NodeId> = tree.children_vec(en_segs[1]);
            assert_eq!(mid_kids.len(), 1);
            let mid_txt_node: &SceneNode = tree.get_node(mid_kids[0]).unwrap();
            assert!(matches!(mid_txt_node.get_kind(), NodeKind::Text(txt) if txt == " "));
            let mid_txt_style: TextStyle = mid_txt_node.style_ref().get_text();
            assert_eq!(mid_txt_style.get_overflow(), TextOverflow::Clip);
            assert!(mid_txt_style.get_underline());
        },
        (),
    );
    let inner_zh_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let b: Rect = tree.node_screen_bounds(zh_segs[2]).unwrap();
            Point::new(
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inner_zh_pt.get_x(), inner_zh_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let expected_bg: Option<Color> = tree
                .get_node(zh_segs[0])
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color();
            assert!(
                expected_bg.is_some(),
                "hovering one inner CJK character must apply background to the entire hyperlink"
            );
            for &seg_id in zh_segs.iter() {
                let seg_node: &SceneNode = tree.get_node(seg_id).unwrap();
                assert_eq!(
                    seg_node.style_ref().get_paint().background_color(),
                    expected_bg,
                    "every segment of the hovered CJK link must share identical background color"
                );
                assert_eq!(
                    seg_node.hover_paint().and_then(|p: PaintStyle| p.background_color()),
                    expected_bg,
                    "hovered segment hover_paint must match sibling background with zero double-tint"
                );
            }
            for &en_id in en_segs.iter() {
                assert!(
                    tree.get_node(en_id)
                        .unwrap()
                        .style_ref()
                        .get_paint()
                        .background_color()
                        .is_none(),
                    "unhovered sibling link must remain clear"
                );
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(1180.0, 580.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for &seg_id in zh_segs.iter() {
                assert!(
                    tree.get_node(seg_id)
                        .unwrap()
                        .style_ref()
                        .get_paint()
                        .background_color()
                        .is_none(),
                    "leaving hyperlink must clear hover background from all segments"
                );
            }
        },
        (),
    );
    let mid_en_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let b: Rect = tree.node_screen_bounds(en_segs[1]).unwrap();
            Point::new(
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(mid_en_pt.get_x(), mid_en_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let expected_en_bg: Option<Color> = tree
                .get_node(en_segs[0])
                .unwrap()
                .style_ref()
                .get_paint()
                .background_color();
            assert!(
                expected_en_bg.is_some(),
                "hovering split space segment must highlight the entire hyperlink"
            );
            for &seg_id in en_segs.iter() {
                let seg_node: &SceneNode = tree.get_node(seg_id).unwrap();
                assert_eq!(
                    seg_node.style_ref().get_paint().background_color(),
                    expected_en_bg,
                    "every segment of the hovered split English link must share identical background color"
                );
                assert_eq!(
                    seg_node
                        .hover_paint()
                        .and_then(|p: PaintStyle| p.background_color()),
                    expected_en_bg,
                    "hovered split English segment hover_paint must match sibling background"
                );
            }
            for &zh_id in zh_segs.iter() {
                assert!(
                    tree.get_node(zh_id)
                        .unwrap()
                        .style_ref()
                        .get_paint()
                        .background_color()
                        .is_none(),
                    "unhovered CJK sibling link must remain clear"
                );
            }
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(1180.0, 580.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for &seg_id in en_segs.iter() {
                assert!(
                    tree.get_node(seg_id)
                        .unwrap()
                        .style_ref()
                        .get_paint()
                        .background_color()
                        .is_none(),
                    "leaving split English hyperlink must clear hover background from all segments"
                );
            }
        },
        (),
    );
}

#[test]
fn adjacent_footnote_citations_have_token_separation_and_markdown_blocks_share_4px_grid_rhythm() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 1200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let md_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let md_write: Rc<Cell<NodeId>> = Rc::clone(&md_slot);
    let _: NodeId = app.mount(move || {
        let doc: &str = "# Top Heading\n\nParagraph with footnotes[^1][^2].\n\n> [!NOTE]\n> Callout body\n\n- Plain item A\n- Plain item B\n\n`Term`\n: Description\n\n---\n\n[^1]: First note.\n[^2]: Second note.\n";
        let md_n: NodeId = EuvMarkdown::new(doc.to_string(), tokens).mount();
        md_write.set(md_n);
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: host_st
                { md_n }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let md_id: NodeId = md_slot.get();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut ref_1: Option<(NodeId, Rect)> = None;
            let mut ref_2: Option<(NodeId, Rect)> = None;
            let mut stack: Vec<NodeId> = vec![md_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(txt) = node.get_kind()
                        && let Some(pid) = node.parent_id()
                        && let Some(pnode) = tree.get_node(pid)
                        && pnode.style_ref().get_layout().get_margin().get_bottom() > 0.0
                        && let Some(pb) = tree.node_screen_bounds(pid)
                    {
                        if txt == "[1]" {
                            ref_1 = Some((pid, pb));
                        } else if txt == "[2]" {
                            ref_2 = Some((pid, pb));
                        }
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            let (id_1, r1): (NodeId, Rect) = ref_1.expect("footnote [1] pill must mount");
            let (id_2, r2): (NodeId, Rect) = ref_2.expect("footnote [2] pill must mount");
            let sep_x: f32 = r2.get_x() - r1.right();
            assert!(
                sep_x >= SPACE_XS - 0.5,
                "adjacent footnote citations [1][2] must have >= SPACE_XS horizontal separation, got {sep_x}"
            );
            for fn_id in [id_1, id_2].into_iter() {
                let pad: Edges = tree
                    .get_node(fn_id)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_padding();
                assert!(
                    (pad.get_top() - pad.get_bottom()).abs() <= 0.1,
                    "footnote citation pill padding must be vertically symmetric, got {pad:?}"
                );
            }
            let md_children: Vec<NodeId> = tree.children_iter(md_id).collect();
            assert!(md_children.len() >= 6);
            let h1_pad: Edges = tree
                .get_node(md_children[0])
                .unwrap()
                .style_ref()
                .get_layout()
                .get_padding();
            assert_eq!(h1_pad.get_top(), 0.0);
        },
        (),
    );
}

#[test]
fn markdown_image_lightbox_mouse_sweep_has_zero_scrim_color_shift() {
    ReactiveRuntime::reset();
    Context::clear_network_image_cache();
    let svg_url: &str = "https://euv.local/flowchart-pipeline.svg";
    let mut svg_pixels: Vec<u8> = vec![0u8; 640 * 124 * 4];
    for py in 8..116usize {
        for px in 8..632usize {
            let off: usize = (py * 640 + px) * 4;
            svg_pixels[off] = 15;
            svg_pixels[off + 1] = 23;
            svg_pixels[off + 2] = 42;
            svg_pixels[off + 3] = 255;
        }
    }
    Context::cache_network_image(svg_url, ImageBuffer::new(640, 124, svg_pixels));
    let mut win: WindowConfig = WindowConfig::default();
    let mut rcfg: RenderConfig = RenderConfig::software();
    let _: &mut RenderConfig = rcfg.set_dirty_rect_optimization(true);
    let _: &mut WindowConfig = win.set_size(960, 640).set_render(rcfg);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let doc: String = format!(
        "## Cross-Platform Target Matrix\n\n![Euv Unified Retained Scene Pipeline]({svg_url})\n"
    );
    let _: NodeId = app.mount(move || {
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(Color::rgb(37, 99, 235))
            Space::Padding(Edges::all(24.0))
            Space::Gap(Length::Number(16.0))
        };
        let band_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(72.0))
            Paint::Background(Color::rgb(16, 185, 129))
        };
        let md_node: NodeId = EuvMarkdown::new(doc, tokens).mount();
        view! {
            column {
                style: root_st
                view {
                    style: band_st
                }
                { md_node }
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let img_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::Image(_))
                        && tree.is_node_visible(nid)
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                    {
                        return Point::new(
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        );
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    );
    assert!(img_center.get_x() > 0.0 && img_center.get_y() > 0.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(img_center.get_x(), img_center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(img_center.get_x(), img_center.get_y()),
    ));
    for _ in 0..45usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (lb_portal, preview_bounds, chrome_bounds, pill_bounds, zoom_in_bounds, chrome_child_count): (
        NodeId,
        Rect,
        Rect,
        Rect,
        Rect,
        usize,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut portal_id: NodeId = NodeId::default();
            for &pid in tree.portal_nodes() {
                if tree.is_node_visible(pid)
                    && tree.get_node(pid).is_some_and(|node: &SceneNode| {
                        node.a11y_props_ref()
                            .is_some_and(|a11y: &A11yProps| a11y.get_label() == "Image preview")
                    })
                {
                    portal_id = pid;
                    break;
                }
            }
            let kids: Vec<NodeId> = tree.children_vec(portal_id);
            let stage_id: NodeId = kids[0];
            let chrome_id: NodeId = kids[1];
            let preview_id: NodeId = tree.children_vec(stage_id)[0];
            let chrome_kids: Vec<NodeId> = tree.children_vec(chrome_id);
            let pill_id: NodeId = chrome_kids[0];
            let pill_kids: Vec<NodeId> = tree.children_vec(pill_id);
            let zoom_in_id: NodeId = pill_kids[2];
            (
                portal_id,
                tree.node_screen_bounds(preview_id).unwrap_or_default(),
                tree.node_screen_bounds(chrome_id).unwrap_or_default(),
                tree.node_screen_bounds(pill_id).unwrap_or_default(),
                tree.node_screen_bounds(zoom_in_id).unwrap_or_default(),
                chrome_kids.len(),
            )
        },
        (
            NodeId::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
            0,
        ),
    );
    assert!(lb_portal != NodeId::default());
    assert_eq!(
        chrome_child_count, 1,
        "lightbox bottom chrome must render only the action control pill without caption text"
    );
    assert!(preview_bounds.get_width() > 100.0);
    fn read_rgb(frame_buf: &Framebuffer, px: u32, py: u32) -> [u8; 3] {
        let stride: usize = (frame_buf.get_width() as usize) * 4;
        let off: usize = (py as usize) * stride + (px as usize) * 4;
        let data: &[u8] = frame_buf.get_pixels().as_slice();
        [data[off], data[off + 1], data[off + 2]]
    }
    let probes: [(&str, u32, u32); 7] = [
        ("scrim_tl", 30, 30),
        ("scrim_tr", 930, 30),
        ("scrim_mid_left", 24, 320),
        ("scrim_mid_right", 936, 320),
        (
            "chrome_left",
            40,
            (chrome_bounds.get_y() + chrome_bounds.get_height() * 0.5) as u32,
        ),
        (
            "chrome_right",
            920,
            (chrome_bounds.get_y() + chrome_bounds.get_height() * 0.5) as u32,
        ),
        (
            "img_margin_corner",
            (preview_bounds.get_x() + 2.0) as u32,
            (preview_bounds.get_y() + 2.0) as u32,
        ),
    ];
    let baseline: [[u8; 3]; 7] = {
        let fb: &Framebuffer = app.get_renderer().framebuffer().unwrap();
        let mut out: [[u8; 3]; 7] = [[0; 3]; 7];
        for (idx, &(_, px, py)) in probes.iter().enumerate() {
            out[idx] = read_rgb(fb, px, py);
        }
        out
    };
    let sweep: [(&str, f32, f32); 9] = [
        ("scrim_tl", 30.0, 30.0),
        (
            "preview_img",
            preview_bounds.get_x() + preview_bounds.get_width() * 0.5,
            preview_bounds.get_y() + preview_bounds.get_height() * 0.5,
        ),
        ("scrim_tr", 930.0, 30.0),
        (
            "chrome_left",
            40.0,
            chrome_bounds.get_y() + chrome_bounds.get_height() * 0.5,
        ),
        (
            "pill_left_pad",
            pill_bounds.get_x() + 4.0,
            pill_bounds.get_y() + pill_bounds.get_height() * 0.5,
        ),
        (
            "zoom_in_btn",
            zoom_in_bounds.get_x() + zoom_in_bounds.get_width() * 0.5,
            zoom_in_bounds.get_y() + zoom_in_bounds.get_height() * 0.5,
        ),
        (
            "pill_right_pad",
            pill_bounds.right() - 4.0,
            pill_bounds.get_y() + pill_bounds.get_height() * 0.5,
        ),
        ("scrim_mid_left", 24.0, 320.0),
        ("scrim_mid_right", 936.0, 320.0),
    ];
    let zoom_in_px: (u32, u32) = (
        (zoom_in_bounds.get_x() + 5.0) as u32,
        (zoom_in_bounds.get_y() + zoom_in_bounds.get_height() * 0.5) as u32,
    );
    let baseline_zoom_btn: [u8; 3] = read_rgb(
        app.get_renderer().framebuffer().unwrap(),
        zoom_in_px.0,
        zoom_in_px.1,
    );
    let mut max_drift: u8 = 0;
    let mut drift_log: Vec<String> = Vec::new();
    let mut saw_btn_highlight: bool = false;
    let mut passive_skips: usize = 0;
    for &(step_name, mx, my) in sweep.iter() {
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(mx, my)));
        let frame_stats: FrameStats = app.step_frame().unwrap();
        if step_name != "zoom_in_btn"
            && step_name != "pill_right_pad"
            && frame_stats.get_submit_outcome() == FrameSubmitOutcome::SkippedNoDamage
        {
            passive_skips += 1;
        }
        let fb: &Framebuffer = app.get_renderer().framebuffer().unwrap();
        if step_name == "zoom_in_btn" {
            let btn_cur: [u8; 3] = read_rgb(fb, zoom_in_px.0, zoom_in_px.1);
            if btn_cur != baseline_zoom_btn {
                saw_btn_highlight = true;
            }
        }
        for (idx, &(probe_name, px, py)) in probes.iter().enumerate() {
            let cur: [u8; 3] = read_rgb(fb, px, py);
            let base: [u8; 3] = baseline[idx];
            let channel_diff: u8 = cur[0]
                .abs_diff(base[0])
                .max(cur[1].abs_diff(base[1]))
                .max(cur[2].abs_diff(base[2]));
            if channel_diff > 0 {
                max_drift = max_drift.max(channel_diff);
                drift_log.push(format!(
                    "step={step_name} probe={probe_name} base={base:?} cur={cur:?} diff={channel_diff}"
                ));
            }
        }
    }
    assert!(saw_btn_highlight);
    assert!(passive_skips >= 5);
    let z_cx: f32 = zoom_in_bounds.get_x() + zoom_in_bounds.get_width() * 0.5;
    let z_cy: f32 = zoom_in_bounds.get_y() + zoom_in_bounds.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(z_cx, z_cy),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(z_cx, z_cy),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(z_cx, z_cy)));
    let _: FrameStats = app.step_frame().unwrap();
    let zoom_label_after_click: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut texts: Vec<String> = Vec::new();
            collect_scene_texts(tree, lb_portal, &mut texts);
            texts
                .into_iter()
                .find(|entry: &String| entry.ends_with('%'))
                .unwrap_or_default()
        },
        String::new(),
    );
    assert_eq!(zoom_label_after_click, "125%");
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(30.0, 30.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(30.0, 30.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(30.0, 30.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let dismissed: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| !tree.is_node_visible(lb_portal), false);
    assert!(dismissed);
    Context::clear_network_image_cache();
    assert_eq!(
        max_drift,
        0,
        "expected 0.00 pixel color drift on lightbox scrim/chrome/image-margin across pointer sweep, got max_drift={max_drift}:\n{}",
        drift_log.join("\n")
    );
}

#[test]
fn code_block_collapsed_by_default_toggles_cleanly_and_preserves_copy_and_fullscreen() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let sample_code: &str = "fn greet(name: &str) -> String {\n    let msg: String = format!(\"hello {name}\");\n    println!(\"{msg}\");\n    msg\n}";
    for (mode, vp_w) in [(ThemeMode::Light, 360u32), (ThemeMode::Dark, 800u32)] {
        ReactiveRuntime::reset();
        reset_fullscreen_state();
        EuvOverlayStack::dismiss_all();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(vp_w, 640).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("headless app");
        let cb_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let cb_set: Rc<Cell<NodeId>> = Rc::clone(&cb_slot);
        let copied_payload: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let copied_capture: Rc<RefCell<String>> = Rc::clone(&copied_payload);
        let code_owned: String = sample_code.to_string();
        let _: NodeId = app.mount(move || {
            let block_id: NodeId = EuvCodeBlock::new(code_owned, tokens)
                .language("rust")
                .filename("src/greet.rs")
                .line_numbers(true)
                .collapsed_by_default(true)
                .show_collapse_button(true)
                .on_copy(move |txt: &str| {
                    *copied_capture.borrow_mut() = txt.to_string();
                })
                .mount();
            cb_set.set(block_id);
            let wrap_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Padding(Edges::all(12.0))
            };
            view! {
                column {
                    style: wrap_st
                    { block_id }
                }
            }
        });
        let _: FrameStats = app.step_frame().expect("collapsed initial frame");
        let cb_id: NodeId = cb_slot.get();
        let (collapsed_h, cb_right, scroll_disp, texts): (f32, f32, Display, Vec<String>) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let bounds: Rect = tree.node_screen_bounds(cb_id).expect("cb bounds");
                    let kids: Vec<NodeId> = tree.children_vec(cb_id);
                    let sc_disp: Display = tree
                        .get_node(kids[2])
                        .expect("scroll body")
                        .style_ref()
                        .get_layout()
                        .get_display();
                    let div_disp: Display = tree
                        .get_node(kids[1])
                        .expect("divider")
                        .style_ref()
                        .get_layout()
                        .get_display();
                    assert_eq!(div_disp, Display::None);
                    let mut txts: Vec<String> = Vec::new();
                    collect_scene_texts(tree, kids[0], &mut txts);
                    (bounds.get_height(), bounds.right(), sc_disp, txts)
                },
                (0.0, 0.0, Display::Flex, Vec::new()),
            );
        assert_eq!(scroll_disp, Display::None);
        assert!(
            collapsed_h > 24.0 && collapsed_h < 64.0,
            "collapsed code block must be a single-line header with zero blank void, got {collapsed_h}"
        );
        assert!(!texts.iter().any(|t: &String| t == "src/greet.rs"));
        assert!(!texts.iter().any(|t: &String| t == "5 lines"));
        assert!(!texts.iter().any(|t: &String| t == CODE_BUTTON_EXPAND));
        assert!(!texts.iter().any(|t: &String| t == CODE_BUTTON_COLLAPSE));
        for btn_lbl in [CODE_BUTTON_EXPAND, CODE_BUTTON_COPY, CODE_BUTTON_FULLSCREEN] {
            let btn_pt: Point =
                find_a11y_center_in_app(&app, A11yRole::Button, btn_lbl).expect("header btn");
            assert!(
                btn_pt.get_x() > 0.0 && btn_pt.get_x() < cb_right,
                "header button {btn_lbl} clipped outside code block width at vp_w={vp_w}: x={}, cb_right={cb_right}",
                btn_pt.get_x()
            );
        }
        let copy_pt: Point =
            find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COPY).expect("copy btn");
        click_in_app(&mut app, copy_pt);
        assert_eq!(copied_payload.borrow().as_str(), sample_code);
        let fs_pt: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_FULLSCREEN)
            .expect("fs btn");
        click_in_app(&mut app, fs_pt);
        for _ in 0..8 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fs anim");
        }
        assert!(is_fullscreen_active());
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
        ));
        for _ in 0..24 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fs close");
        }
        assert!(!is_fullscreen_active());
        let expand_pt: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_EXPAND)
            .expect("expand btn");
        click_in_app(&mut app, expand_pt);
        let (expanded_h, expanded_disp): (f32, Display) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let bounds: Rect = tree.node_screen_bounds(cb_id).expect("expanded bounds");
                let kids: Vec<NodeId> = tree.children_vec(cb_id);
                let sc_disp: Display = tree
                    .get_node(kids[2])
                    .expect("scroll body")
                    .style_ref()
                    .get_layout()
                    .get_display();
                let div_disp: Display = tree
                    .get_node(kids[1])
                    .expect("divider")
                    .style_ref()
                    .get_layout()
                    .get_display();
                assert_eq!(div_disp, Display::Flex);
                (bounds.get_height(), sc_disp)
            },
            (0.0, Display::None),
        );
        assert_eq!(expanded_disp, Display::Flex);
        assert!(
            expanded_h > collapsed_h + 40.0,
            "expanded height ({expanded_h}) must exceed collapsed height ({collapsed_h})"
        );
        let collapse_pt: Point =
            find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COLLAPSE)
                .expect("collapse btn");
        click_in_app(&mut app, collapse_pt);
        let (recollapsed_h, recollapsed_disp): (f32, Display) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let bounds: Rect = tree.node_screen_bounds(cb_id).expect("recollapsed bounds");
                let kids: Vec<NodeId> = tree.children_vec(cb_id);
                let sc_disp: Display = tree
                    .get_node(kids[2])
                    .expect("scroll body")
                    .style_ref()
                    .get_layout()
                    .get_display();
                (bounds.get_height(), sc_disp)
            },
            (0.0, Display::Flex),
        );
        assert_eq!(recollapsed_disp, Display::None);
        assert!((recollapsed_h - collapsed_h).abs() < 1.0);
    }
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
}

#[test]
fn markdown_and_chat_message_forward_code_blocks_collapsed_by_default() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let md_src: String = "Intro paragraph.\n\n```rust\nfn alpha() -> i32 {\n    1 + 2\n}\n```\n\n> Nested quote:\n>\n> ```json\n> {\"ok\": true}\n> ```".to_string();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let md_for_static: String = md_src.clone();
    let _: NodeId = app.mount(move || {
        EuvMarkdown::new(md_for_static, tokens)
            .code_blocks_collapsed_by_default(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("md collapsed frame");
    let md_expand_count: usize = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes()
                .iter()
                .filter(|node: &&SceneNode| {
                    node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Button && a.get_label() == CODE_BUTTON_EXPAND
                        })
                })
                .count()
        },
        0,
    );
    assert_eq!(md_expand_count, 2);
    ReactiveRuntime::reset();
    let mut chat_win: WindowConfig = WindowConfig::default();
    chat_win
        .set_size(800, 720)
        .set_render(RenderConfig::software());
    let mut chat_cfg: AppConfig = AppConfig::default();
    chat_cfg.set_window(chat_win);
    let _: &mut AppConfig = chat_cfg.set_mode(AppMode::Headless);
    let mut chat_app: App = App::new(chat_cfg).expect("chat headless app");
    let chat_content: Signal<String> = Signal::new(
        "Here is a snippet:\n\n```rust\nfn main() {\n    let x: i32 = 42;\n    println!(\"{x}\");\n}\n```"
            .to_string(),
    );
    let chat_streaming: Signal<bool> = Signal::new(false);
    let _: NodeId = chat_app.mount(move || {
        EuvChatMessage::new(ChatRole::Assistant, chat_content, chat_streaming, tokens)
            .code_blocks_collapsed_by_default(true)
            .mount()
    });
    let _: FrameStats = chat_app.step_frame().expect("chat collapsed frame");
    let scroll_hidden_before: bool = chat_app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(node.get_kind(), NodeKind::ScrollView)
                    && node.style_ref().get_layout().get_display() == Display::None
            })
        },
        false,
    );
    assert!(scroll_hidden_before);
    let expand_pt: Point = find_a11y_center_in_app(&chat_app, A11yRole::Button, CODE_BUTTON_EXPAND)
        .expect("chat code expand btn");
    click_in_app(&mut chat_app, expand_pt);
    let collapse_btn_visible: bool =
        find_a11y_center_in_app(&chat_app, A11yRole::Button, CODE_BUTTON_COLLAPSE).is_some();
    assert!(collapse_btn_visible);
    let scroll_hidden_after: bool = chat_app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(node.get_kind(), NodeKind::ScrollView)
                    && node.style_ref().get_layout().get_display() == Display::None
            })
        },
        true,
    );
    assert!(!scroll_hidden_after);
}

#[test]
fn markdown_image_loading_state_renders_zero_buttons_or_button_chrome() {
    ReactiveRuntime::reset();
    Context::clear_network_image_cache();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(900, 700).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let md_src: String = "![](/unloaded/photo-1.jpg)\n![Scenic View](/unloaded/photo-2.jpg)\n\nInline ![](/unloaded/inline-1.jpg) and ![Inline Alt](/unloaded/inline-2.jpg) text.".to_string();
    let root_id: NodeId =
        app.mount(move || EuvMarkdown::new(md_src, tokens).asset_base("./").mount());
    let _: FrameStats = app.step_frame().expect("loading frame");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid)
                    && node.get_alive()
                {
                    if node.style_ref().get_layout().get_display() == Display::None {
                        continue;
                    }
                    if let Some(a11y) = node.a11y_props_ref() {
                        assert_ne!(
                            a11y.get_role(),
                            A11yRole::Button,
                            "image loading state must render zero A11yRole::Button nodes, found '{}'",
                            a11y.get_label()
                        );
                    }
                    assert!(
                        node.get_handlers()
                            .handler_for(&EventKind::Click(Point::default()))
                            .is_none(),
                        "image loading state must not attach clickable button handlers"
                    );
                    assert!(
                        !node.get_interaction().get_focusable(),
                        "image loading state must not expose focusable button nodes"
                    );
                    assert_ne!(
                        node.style_ref().get_paint().get_cursor(),
                        CursorIcon::Pointer,
                        "image loading state must not display pointer button cursor"
                    );
                    assert_eq!(
                        node.style_ref().get_paint().get_border().get_width(),
                        0.0,
                        "image loading state must not draw bordered button chrome"
                    );
                    if let NodeKind::Text(txt) = node.get_kind() {
                        assert_ne!(
                            txt.as_str(),
                            "Loading image...",
                            "image loading state must not render 'Loading image...' pill button text"
                        );
                    }
                }
                for kid in tree.children_vec(nid).into_iter() {
                    stack.push(kid);
                }
            }
        },
        (),
    );
    let loaded_buf: ImageBuffer = ImageBuffer::new(800, 600, vec![160u8; 800 * 600 * 4]);
    Context::cache_network_image("./unloaded/photo-2.jpg", loaded_buf);
    let mut loaded_cfg: AppConfig = AppConfig::default();
    loaded_cfg.set_window(WindowConfig::default().set_size(900, 700).clone());
    let _: &mut AppConfig = loaded_cfg.set_mode(AppMode::Headless);
    let mut loaded_app: App = App::new(loaded_cfg).expect("loaded headless app");
    let loaded_md: String = "![Scenic View](/unloaded/photo-2.jpg)".to_string();
    let _: NodeId =
        loaded_app.mount(move || EuvMarkdown::new(loaded_md, tokens).asset_base("./").mount());
    let _: FrameStats = loaded_app.step_frame().expect("after load frame");
    let img_pt: Point = find_a11y_center_in_app(&loaded_app, A11yRole::Image, "Scenic View")
        .expect("loaded block image center");
    click_in_app(&mut loaded_app, img_pt);
    for _ in 0..6_usize {
        let _: FrameStats = loaded_app.step_game_frame(1.0 / 60.0).expect("open anim");
    }
    assert!(
        find_active_lightbox_portal(&loaded_app).is_some(),
        "loaded image must still open interactive lightbox on click"
    );
    EuvOverlayStack::dismiss_all();
    Context::clear_network_image_cache();
}

#[test]
fn markdown_image_lightbox_mouse_wheel_zoom_is_snappy_symmetric_and_clamped() {
    ReactiveRuntime::reset();
    Context::clear_network_image_cache();
    let photo: ImageBuffer = ImageBuffer::new(1600, 1000, vec![140u8; 1600 * 1000 * 4]);
    Context::cache_network_image("./img/wheel-zoom.png", photo);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1000, 700).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let md_src: String = "![Wheel Photo](/img/wheel-zoom.png)".to_string();
    let _: NodeId = app.mount(move || EuvMarkdown::new(md_src, tokens).asset_base("./").mount());
    let _: FrameStats = app.step_frame().expect("initial frame");
    let img_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Image, "Wheel Photo").expect("wheel photo center");
    click_in_app(&mut app, img_pt);
    for _ in 0..8_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("open anim");
    }
    let portal_id: NodeId =
        find_active_lightbox_portal(&app).expect("active lightbox portal after click");
    let read_zoom_pct = move |app_ref: &App| -> u32 {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut txts: Vec<String> = Vec::new();
                collect_scene_texts(tree, portal_id, &mut txts);
                txts.iter()
                    .find_map(|s: &String| {
                        s.strip_suffix('%')
                            .and_then(|n: &str| n.parse::<u32>().ok())
                    })
                    .unwrap_or(0)
            },
            0,
        )
    };
    assert_eq!(read_zoom_pct(&app), 100);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(500.0, 350.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("wheel zoom in");
    let after_one_notch: u32 = read_zoom_pct(&app);
    assert!(
        after_one_notch >= 130,
        "single standard mouse-wheel notch (dy=-48) must zoom snappily to >=130%, got {after_one_notch}%"
    );
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 48.0)));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("wheel zoom out");
    let after_reverse_notch: u32 = read_zoom_pct(&app);
    assert!(
        (99..=101).contains(&after_reverse_notch),
        "equal opposite wheel notch must symmetrically return to ~100%, got {after_reverse_notch}%"
    );
    for _ in 0..12_usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -80.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("wheel clamp max");
    }
    assert_eq!(read_zoom_pct(&app), 400);
    for _ in 0..16_usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("wheel clamp min");
    }
    assert_eq!(read_zoom_pct(&app), 50);
    EuvOverlayStack::dismiss_all();
    Context::clear_network_image_cache();
}

#[test]
fn markdown_code_block_fill_height_collapse_expand_and_inline_badge_placeholder_coverage() {
    ReactiveRuntime::reset();
    Context::clear_network_image_cache();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("code block headless app");
    let md_badges: String = "Status ![](/img.shields.io/badge/ci-pass.svg) and ![CI](/img.shields.io/badge/build-ok.svg)".to_string();
    let theme_mount: UiThemeState = theme_state.clone();
    let root_id: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let cb_fill: NodeId = EuvCodeBlock::new(
            "fn alpha() -> u32 {\n    let very_long_identifier_line_for_horizontal_scrolling: u32 = 123456789;\n    very_long_identifier_line_for_horizontal_scrolling\n}".to_string(),
            tokens,
        )
        .language("rust")
        .fill_height(true)
        .collapsed_by_default(true)
        .show_collapse_button(true)
        .mount();
        let cb_single: NodeId = EuvCodeBlock::new("single_line_only".to_string(), tokens)
            .language("txt")
            .mount();
        let md_node: NodeId = EuvMarkdown::new(md_badges, tokens)
            .code_blocks_collapsed_by_default(true)
            .asset_base("./")
            .mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(500.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: host_st
                { cb_fill }
                { cb_single }
                { md_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("code block init");
    let expand_pt: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_EXPAND)
        .expect("fill_height expand btn");
    click_in_app(&mut app, expand_pt);
    let collapse_pt: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COLLAPSE)
        .expect("fill_height collapse btn");
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(collapse_pt.get_x(), collapse_pt.get_y() + 60.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(80.0, 0.0)));
    let _: FrameStats = app.step_frame().expect("code block hscroll");
    click_in_app(&mut app, collapse_pt);
    let expand_again: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_EXPAND)
        .expect("re-collapsed expand btn");
    assert!(expand_again.get_x() > 0.0);
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("code block dark theme");
    let cb_root: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(root_id)[0],
        NodeId::default(),
    );
    let header_left: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let hdr: NodeId = tree.children_vec(cb_root)[0];
            tree.children_vec(hdr).into_iter().next()
        },
        None,
    );
    if let Some(left_id) = header_left {
        let left_has_click: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(left_id)
                    .and_then(|n: &SceneNode| {
                        n.get_handlers()
                            .handler_for(&EventKind::Click(Point::default()))
                    })
                    .is_some()
            },
            true,
        );
        assert!(!left_has_click);
    }
    let expand_final: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_EXPAND)
        .expect("expand button remains active until right toggle clicked");
    click_in_app(&mut app, expand_final);
    assert!(find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COLLAPSE).is_some());
    Context::clear_network_image_cache();
}

#[test]
fn code_block_only_right_toggle_button_controls_collapse_not_left_header() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(900, 620)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless code block dedup app");
    let root_id: NodeId = app.mount(move || {
        let block: NodeId = EuvCodeBlock::new(
            "fn alpha() -> i32 { 1 }\nfn beta() -> i32 { 2 }\nfn gamma() -> i32 { 3 }".to_string(),
            tokens,
        )
        .language("rust")
        .show_collapse_button(true)
        .mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: host_st
                { block }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("initial code block dedup frame");
    let (left_id, left_bounds, left_cursor, left_has_click, left_canvas_count): (
        NodeId,
        Rect,
        CursorIcon,
        bool,
        usize,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let cb_root: NodeId = tree.children_vec(root_id)[0];
            let hdr_row: NodeId = tree.children_vec(cb_root)[0];
            let left_row: NodeId = tree.children_vec(hdr_row)[0];
            let left_node: &SceneNode = tree.get_node(left_row).expect("left_row exists");
            let cursor: CursorIcon = left_node.style_ref().paint_ref().get_cursor();
            let has_click: bool = left_node
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .is_some();
            let canvas_count: usize = tree
                .children_vec(left_row)
                .into_iter()
                .filter(|&cid: &NodeId| {
                    tree.get_node(cid)
                        .is_some_and(|n: &SceneNode| matches!(n.get_kind(), NodeKind::Canvas(_)))
                })
                .count();
            let bounds: Rect = tree.node_screen_bounds(left_row).unwrap_or_default();
            (left_row, bounds, cursor, has_click, canvas_count)
        },
        (
            NodeId::default(),
            Rect::default(),
            CursorIcon::Pointer,
            true,
            1,
        ),
    );
    assert_ne!(left_id, NodeId::default());
    assert_eq!(
        left_cursor,
        CursorIcon::Default,
        "left header must not show pointer hover cursor"
    );
    assert!(
        !left_has_click,
        "left header must not attach duplicate collapse click handler"
    );
    assert_eq!(
        left_canvas_count, 0,
        "left header must not mount duplicate collapse chevron canvas"
    );
    let left_center: Point = Point::new(
        left_bounds.get_x() + left_bounds.get_width() * 0.5,
        left_bounds.get_y() + left_bounds.get_height() * 0.5,
    );
    click_in_app(&mut app, left_center);
    assert!(
        find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COLLAPSE).is_some(),
        "clicking left header must keep code block expanded"
    );
    let collapse_pt: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COLLAPSE)
        .expect("right collapse button");
    click_in_app(&mut app, collapse_pt);
    let expand_pt: Point = find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_EXPAND)
        .expect("right toggle button must collapse code block");
    click_in_app(&mut app, left_center);
    assert!(
        find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_EXPAND).is_some(),
        "clicking left header while collapsed must not expand code block"
    );
    click_in_app(&mut app, expand_pt);
    assert!(
        find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COLLAPSE).is_some(),
        "right toggle button must expand code block again"
    );
}

#[test]
fn eva_light_dark_bold_normal_and_diff_align_strictly_with_vscode_extension() {
    ReactiveRuntime::reset();
    let light_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Light);
    let dark_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Dark);
    assert_eq!(light_eva.get_background(), Color::hex(0xEBEEF5));
    assert_eq!(light_eva.get_header_bg(), Color::hex(0xE1E4EB));
    assert_eq!(light_eva.get_border(), Color::hex(0xCED1D7));
    assert_eq!(light_eva.get_foreground(), Color::hex(0x5D5D5F));
    assert_eq!(light_eva.get_line_number(), Color::hex(0xB3B3B4));
    assert_eq!(light_eva.get_line_number_active(), Color::hex(0x5D5D5F));
    assert_eq!(light_eva.get_comment(), Color::hex(0xA9A9AA));
    assert_eq!(light_eva.get_keyword(), Color::hex(0x7C4DFF));
    assert_eq!(light_eva.get_control(), Color::hex(0xC838C6));
    assert_eq!(light_eva.get_self_keyword(), Color::hex(0xFA278E));
    assert_eq!(light_eva.get_operator(), Color::hex(0x00BEC4));
    assert_eq!(light_eva.get_ty(), Color::hex(0x00BEC4));
    assert_eq!(light_eva.get_primitive(), Color::hex(0xEF8ED8));
    assert_eq!(light_eva.get_string(), Color::hex(0x53A053));
    assert_eq!(light_eva.get_escape(), Color::hex(0x888888));
    assert_eq!(light_eva.get_number(), Color::hex(0xFF6D12));
    assert_eq!(light_eva.get_parameter(), Color::hex(0xF0AA0B));
    assert_eq!(light_eva.get_property(), Color::hex(0xCD6069));
    assert_eq!(
        light_eva.get_punctuation(),
        Color::hex(0xA0A1A7).with_alpha(0xF2)
    );
    assert_eq!(light_eva.get_punct_colon(), Color::hex(0x8E8E90));
    assert_eq!(light_eva.get_punct_semi(), Color::hex(0xA9A9AA));
    assert_eq!(
        light_eva.get_punct_dot(),
        Color::hex(0x5D5D5F).with_alpha(0xD8)
    );
    assert_eq!(light_eva.get_diff_add(), Color::hex(0x44C145));
    assert_eq!(light_eva.get_diff_gutter_add(), Color::hex(0x44C145));
    assert_eq!(light_eva.get_diff_del(), Color::hex(0xF14C4C));
    assert_eq!(light_eva.get_diff_header(), Color::hex(0x9277E6));
    assert_eq!(
        light_eva.get_diff_add_line(),
        Color::hex(0x44C145).with_alpha(0x33)
    );
    assert_eq!(
        light_eva.get_diff_add_text(),
        Color::hex(0x44C145).with_alpha(0x59)
    );
    assert_eq!(
        light_eva.get_diff_del_line(),
        Color::hex(0xF14C4C).with_alpha(0x21)
    );
    assert_eq!(
        light_eva.get_diff_del_text(),
        Color::hex(0xF14C4C).with_alpha(0x33)
    );
    assert_eq!(light_eva.get_diff_diagonal(), Color::hex(0xC4C7CD));
    assert_eq!(light_eva.get_diff_unchanged_bg(), Color::hex(0xE4E7EE));
    assert_eq!(light_eva.get_diff_unchanged_fg(), Color::hex(0x5D5D5F));
    assert_eq!(
        light_eva.bracket_color(0),
        Color::hex(0x5D5D5F).with_alpha(0xD8)
    );
    assert_eq!(light_eva.bracket_color(1), Color::hex(0xC838C6));
    assert_eq!(light_eva.bracket_color(2), Color::hex(0x7C4DFF));
    assert_eq!(light_eva.bracket_color(3), Color::hex(0xF183DA));
    assert_eq!(light_eva.bracket_color(4), Color::hex(0x00BEC4));
    assert_eq!(light_eva.bracket_color(5), Color::hex(0x3EC141));
    assert_eq!(dark_eva.get_background(), Color::hex(0x282C34));
    assert_eq!(dark_eva.get_header_bg(), Color::hex(0x21252B));
    assert_eq!(dark_eva.get_border(), Color::hex(0x181A1F));
    assert_eq!(dark_eva.get_foreground(), Color::hex(0x9DA5B3));
    assert_eq!(dark_eva.get_line_number(), Color::hex(0x535773));
    assert_eq!(dark_eva.get_line_number_active(), Color::hex(0x9DA5B3));
    assert_eq!(dark_eva.get_comment(), Color::hex(0x676E95));
    assert_eq!(dark_eva.get_keyword(), Color::hex(0xA78CFA));
    assert_eq!(dark_eva.get_control(), Color::hex(0xCF68E1));
    assert_eq!(dark_eva.get_self_keyword(), Color::hex(0xF02B77));
    assert_eq!(dark_eva.get_operator(), Color::hex(0x56B7C3));
    assert_eq!(dark_eva.get_primitive(), Color::hex(0xFF6AB3));
    assert_eq!(dark_eva.get_string(), Color::hex(0x98C379));
    assert_eq!(dark_eva.get_escape(), Color::hex(0x8A97C3));
    assert_eq!(dark_eva.get_number(), Color::hex(0xFF9070));
    assert_eq!(dark_eva.get_parameter(), Color::hex(0xE4BF7F));
    assert_eq!(dark_eva.get_property(), Color::hex(0xE06C75));
    assert_eq!(dark_eva.get_punctuation(), Color::hex(0x79859D));
    assert_eq!(dark_eva.get_punct_colon(), Color::hex(0x8E99B1));
    assert_eq!(dark_eva.get_punct_semi(), Color::hex(0x676E95));
    assert_eq!(dark_eva.get_punct_dot(), Color::hex(0x838FA7));
    assert_eq!(dark_eva.get_diff_add(), Color::hex(0x4EC150));
    assert_eq!(dark_eva.get_diff_gutter_add(), Color::hex(0x40AD41));
    assert_eq!(dark_eva.get_diff_del(), Color::hex(0xF14C4C));
    assert_eq!(dark_eva.get_diff_header(), Color::hex(0xA78CFA));
    assert_eq!(
        dark_eva.get_diff_add_line(),
        Color::hex(0x4EC150).with_alpha(0x19)
    );
    assert_eq!(
        dark_eva.get_diff_add_text(),
        Color::hex(0x4EC150).with_alpha(0x33)
    );
    assert_eq!(
        dark_eva.get_diff_del_line(),
        Color::hex(0xF14C4C).with_alpha(0x33)
    );
    assert_eq!(
        dark_eva.get_diff_del_text(),
        Color::hex(0xF14C4C).with_alpha(0x4C)
    );
    assert_eq!(dark_eva.get_diff_diagonal(), Color::hex(0x5F668B));
    assert_eq!(dark_eva.get_diff_unchanged_bg(), Color::hex(0x252931));
    assert_eq!(dark_eva.get_diff_unchanged_fg(), Color::hex(0xB0B7C3));
    assert_eq!(dark_eva.bracket_color(0), Color::hex(0x838FA7));
    assert_eq!(dark_eva.bracket_color(1), Color::hex(0xCF68E1));
    assert_eq!(dark_eva.bracket_color(2), Color::hex(0xA78CFA));
    assert_eq!(dark_eva.bracket_color(3), Color::hex(0xFF6AB3));
    assert_eq!(dark_eva.bracket_color(4), Color::hex(0x56B7C3));
    assert_eq!(dark_eva.bracket_color(5), Color::hex(0x3EC141));
    for eva in [light_eva, dark_eva] {
        assert_eq!(eva.token_style(CodeTokenKind::Keyword).1, FontWeight::Bold);
        assert_eq!(eva.token_style(CodeTokenKind::Control).1, FontWeight::Bold);
        assert_eq!(
            eva.token_style(CodeTokenKind::SelfKeyword).1,
            FontWeight::Bold
        );
        assert_eq!(eva.token_style(CodeTokenKind::Function).1, FontWeight::Bold);
        assert_eq!(eva.token_style(CodeTokenKind::Macro).1, FontWeight::Bold);
        assert_eq!(
            eva.token_style(CodeTokenKind::AccessorDot).1,
            FontWeight::Bold
        );
        assert_eq!(
            eva.token_style(CodeTokenKind::LifetimePunct).1,
            FontWeight::Normal
        );
        assert_eq!(
            eva.token_style(CodeTokenKind::Parameter).1,
            FontWeight::Normal
        );
        assert_eq!(eva.token_style(CodeTokenKind::Type).1, FontWeight::Normal);
        assert_eq!(
            eva.token_style(CodeTokenKind::PrimitiveType).1,
            FontWeight::Normal
        );
        assert_eq!(eva.token_style(CodeTokenKind::Escape).1, FontWeight::Normal);
        assert_eq!(
            eva.token_style(CodeTokenKind::Bracket(0)).1,
            FontWeight::Normal
        );
        assert!(CodeThemePalette::token_is_italic(CodeTokenKind::Comment));
        assert!(!CodeThemePalette::token_is_italic(CodeTokenKind::Keyword));
        assert!(CodeThemePalette::is_eva_editor_surface(
            eva.get_background()
        ));
        assert!(CodeThemePalette::is_eva_editor_surface(blend_over(
            eva.get_diff_add_line(),
            eva.get_background()
        )));
        assert!(CodeThemePalette::is_eva_editor_surface(blend_over(
            eva.get_diff_del_text(),
            eva.get_background()
        )));
    }
    let mut state: CodeTokenizerState = CodeTokenizerState::default();
    let line1: Vec<CodeSpan> = tokenize_code_line_stateful(
        "use std::fmt; fn run<'a>(count: usize) -> bool {",
        CodeLang::Rust,
        &mut state,
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "use" && s.get_kind() == CodeTokenKind::Keyword)
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "std" && s.get_kind() == CodeTokenKind::Property)
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "::" && s.get_kind() == CodeTokenKind::Operator)
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "'" && s.get_kind() == CodeTokenKind::LifetimePunct)
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "a" && s.get_kind() == CodeTokenKind::Macro)
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "count" && s.get_kind() == CodeTokenKind::Parameter)
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "->" && s.get_kind() == CodeTokenKind::Keyword)
    );
    assert!(
        line1
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "{" && s.get_kind() == CodeTokenKind::Bracket(0))
    );
    let line2: Vec<CodeSpan> = tokenize_code_line_stateful(
        "    if self.len() == MAX_ITEMS && !flag { println!(\"ok\\n\"); }",
        CodeLang::Rust,
        &mut state,
    );
    assert!(
        line2.iter().any(
            |s: &CodeSpan| s.get_text() == "self" && s.get_kind() == CodeTokenKind::SelfKeyword
        )
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "." && s.get_kind() == CodeTokenKind::AccessorDot)
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "==" && s.get_kind() == CodeTokenKind::Control)
    );
    assert!(
        line2.iter().any(
            |s: &CodeSpan| s.get_text() == "MAX_ITEMS" && s.get_kind() == CodeTokenKind::Number
        )
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "&&" && s.get_kind() == CodeTokenKind::Control)
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "!" && s.get_kind() == CodeTokenKind::Control)
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "{" && s.get_kind() == CodeTokenKind::Bracket(1))
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "(" && s.get_kind() == CodeTokenKind::Bracket(0))
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "\\n" && s.get_kind() == CodeTokenKind::Escape)
    );
    assert!(
        line2
            .iter()
            .any(|s: &CodeSpan| s.get_text() == ";" && s.get_kind() == CodeTokenKind::Terminator)
    );
    let line3: Vec<CodeSpan> =
        tokenize_code_line_stateful("    /* multi-line", CodeLang::Rust, &mut state);
    assert!(state.get_in_block_comment());
    assert!(
        line3
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "/* multi-line"
                && s.get_kind() == CodeTokenKind::Comment)
    );
    let line4: Vec<CodeSpan> = tokenize_code_line_stateful(
        "       comment end */ 1 => true",
        CodeLang::Rust,
        &mut state,
    );
    assert!(!state.get_in_block_comment());
    assert!(
        line4
            .iter()
            .any(|s: &CodeSpan| s.get_text() == "=>" && s.get_kind() == CodeTokenKind::Function)
    );
    let diff_hdr: Vec<CodeSpan> =
        EuvMarkdown::tokenize_code_line_with_lang("@@ -1,3 +1,4 @@", CodeLang::Diff);
    assert_eq!(diff_hdr[0].get_kind(), CodeTokenKind::DiffHeader);
    let js_assign: Vec<CodeSpan> =
        EuvMarkdown::tokenize_code_line_with_lang("const x = 1;", CodeLang::Generic);
    assert!(
        js_assign.iter().any(
            |s: &CodeSpan| s.get_text() == "=" && s.get_kind() == CodeTokenKind::AssignOperator
        )
    );
    let old_code: &str = "fn calc(val: u32) -> bool {\n    self.score == MAX_LIMIT\n}";
    let new_code: &str =
        "fn calc(val: u32) -> bool {\n    self.score == MAX_LIMIT && val > 0\n    // ok\n}";
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        ReactiveRuntime::reset();
        let eva: CodeThemePalette = CodeThemePalette::resolve(mode);
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let mut wcfg: WindowConfig = WindowConfig::default();
        wcfg.set_size(960, 640).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(wcfg);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("headless app");
        let root_id: NodeId = app.mount(move || {
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
            };
            view! {
                column {
                    style: col_st
                    EuvCodeBlock {
                        code: new_code.to_string()
                        tokens: tokens
                        language: "rust"
                        line_numbers: true
                    }
                    EuvDiffViewer {
                        old_text: old_code.to_string()
                        new_text: new_code.to_string()
                        old_title: "before.rs".to_string()
                        new_title: "after.rs".to_string()
                        mode: DiffViewMode::SideBySide
                        tokens: tokens
                    }
                }
            }
        });
        let _: FrameStats = app.step_frame().expect("eva frame");
        let (
            has_self,
            has_param,
            has_prim,
            has_normal_plus,
            has_line_num,
            has_solid_filler,
            diff_has_stripe_canvas,
        ): (bool, bool, bool, bool, bool, bool, bool) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut found_self: bool = false;
                let mut found_param: bool = false;
                let mut found_prim: bool = false;
                let mut found_plus: bool = false;
                let mut found_ln: bool = false;
                let mut found_filler: bool = false;
                let mut found_diff_canvas: bool = false;
                let mut stack: Vec<(NodeId, bool)> = vec![(root_id, false)];
                while let Some((nid, inside_diff)) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        let in_diff: bool = inside_diff
                            || node
                                .a11y_props_ref()
                                .is_some_and(|a: &A11yProps| a.get_label() == "Code diff viewer");
                        if in_diff {
                            if matches!(node.get_kind(), NodeKind::Canvas(_))
                                && node.get_layout_box().get_bounds().get_width() > 32.0
                            {
                                found_diff_canvas = true;
                            }
                            if matches!(node.get_kind(), NodeKind::View)
                                && node.style_ref().get_paint().background_color()
                                    == Some(eva.get_header_bg())
                                && (node.get_layout_box().get_bounds().get_height() - 22.0).abs()
                                    < 0.5
                            {
                                found_filler = true;
                            }
                        }
                        if let NodeKind::Text(txt) = node.get_kind() {
                            let ts: TextStyle = node.style_ref().get_text();
                            if txt == "self"
                                && ts.get_color() == eva.get_self_keyword()
                                && ts.get_weight() == FontWeight::Bold
                            {
                                found_self = true;
                            }
                            if txt == "val"
                                && ts.get_color() == eva.get_parameter()
                                && ts.get_weight() == FontWeight::Normal
                            {
                                found_param = true;
                            }
                            if txt == "u32"
                                && ts.get_color() == eva.get_primitive()
                                && ts.get_weight() == FontWeight::Normal
                            {
                                found_prim = true;
                            }
                            if txt == "+"
                                && ts.get_color() == eva.get_diff_add()
                                && ts.get_weight() == FontWeight::Normal
                            {
                                found_plus = true;
                            }
                            if txt == "1" && ts.get_color() == eva.get_line_number() {
                                found_ln = true;
                            }
                        }
                        for child in tree.children_iter(nid) {
                            stack.push((child, in_diff));
                        }
                    }
                }
                (
                    found_self,
                    found_param,
                    found_prim,
                    found_plus,
                    found_ln,
                    found_filler,
                    found_diff_canvas,
                )
            },
            (false, false, false, false, false, false, false),
        );
        assert!(has_self, "mode={mode:?} must render Eva bold self keyword");
        assert!(has_param, "mode={mode:?} must render Eva parameter color");
        assert!(has_prim, "mode={mode:?} must render Eva primitive color");
        assert!(
            has_normal_plus,
            "mode={mode:?} must render normal-weight Eva diff + sign"
        );
        assert!(
            has_line_num,
            "mode={mode:?} must render exact Eva line number color"
        );
        assert!(
            has_solid_filler,
            "mode={mode:?} side-by-side diff must render solid recessed filler on blank rows"
        );
        assert!(
            !diff_has_stripe_canvas,
            "mode={mode:?} side-by-side diff blank rows must not render striped diagonal hatch canvases"
        );
    }
}

#[test]
fn euv_code_language_enum_aliases_and_custom_passthrough_work_across_code_and_diff() {
    assert_eq!(EuvCodeLanguage::default(), EuvCodeLanguage::Auto);
    assert!(EuvCodeLanguage::Auto.is_auto());
    assert!(!EuvCodeLanguage::Auto.is_custom());
    assert_eq!(EuvCodeLanguage::from("   "), EuvCodeLanguage::Auto);
    assert_eq!(EuvCodeLanguage::from("rs"), EuvCodeLanguage::Rust);
    assert_eq!(EuvCodeLanguage::from("RUST"), EuvCodeLanguage::Rust);
    assert_eq!(EuvCodeLanguage::from("ts"), EuvCodeLanguage::TypeScript);
    assert_eq!(EuvCodeLanguage::from("c++"), EuvCodeLanguage::Cpp);
    assert_eq!(EuvCodeLanguage::from("cs"), EuvCodeLanguage::CSharp);
    assert_eq!(EuvCodeLanguage::from("yml"), EuvCodeLanguage::Yaml);
    assert_eq!(EuvCodeLanguage::from("md"), EuvCodeLanguage::Markdown);
    assert_eq!(EuvCodeLanguage::from("ps1"), EuvCodeLanguage::PowerShell);
    assert_eq!(EuvCodeLanguage::from("tf"), EuvCodeLanguage::Terraform);
    assert_eq!(EuvCodeLanguage::from("kt"), EuvCodeLanguage::Kotlin);
    assert_eq!(EuvCodeLanguage::from("py"), EuvCodeLanguage::Python);
    assert_eq!(EuvCodeLanguage::from("sh"), EuvCodeLanguage::Shell);
    assert_eq!(EuvCodeLanguage::from("plain"), EuvCodeLanguage::PlainText);
    assert_eq!(EuvCodeLanguage::Rust.as_str(), "rust");
    assert_eq!(EuvCodeLanguage::Rust.display_name(), "Rust");
    assert_eq!(format!("{}", EuvCodeLanguage::Cpp), "cpp");
    assert_eq!(EuvCodeLanguage::Cpp.display_name(), "C++");
    assert_eq!(EuvCodeLanguage::Rust.to_code_lang(), CodeLang::Rust);
    assert_eq!(EuvCodeLanguage::Json5.to_code_lang(), CodeLang::Json);
    assert_eq!(EuvCodeLanguage::Diff.to_code_lang(), CodeLang::Diff);
    assert_eq!(EuvCodeLanguage::Toml.to_code_lang(), CodeLang::Toml);
    assert_eq!(EuvCodeLanguage::Yaml.to_code_lang(), CodeLang::Yaml);
    assert_eq!(
        EuvCodeLanguage::TypeScript.to_code_lang(),
        CodeLang::Generic
    );
    assert_eq!(
        EuvCodeLanguage::from_filename("src/main.rs"),
        EuvCodeLanguage::Rust
    );
    assert_eq!(
        EuvCodeLanguage::from_filename("docker/Dockerfile"),
        EuvCodeLanguage::Dockerfile
    );
    assert_eq!(
        EuvCodeLanguage::from_filename("Makefile"),
        EuvCodeLanguage::Makefile
    );
    assert_eq!(
        EuvCodeLanguage::from_filename("CMakeLists.txt"),
        EuvCodeLanguage::CMake
    );
    assert_eq!(
        EuvCodeLanguage::from_filename("Jenkinsfile"),
        EuvCodeLanguage::Jenkinsfile
    );
    assert_eq!(
        EuvCodeLanguage::from_filename("unknown.unmapped_ext"),
        EuvCodeLanguage::Auto
    );
    let custom_from_str: EuvCodeLanguage = EuvCodeLanguage::from("  my-custom-dsl  ");
    assert_eq!(
        custom_from_str,
        EuvCodeLanguage::Custom("my-custom-dsl".to_string())
    );
    assert!(custom_from_str.is_custom());
    assert!(!custom_from_str.is_auto());
    assert_eq!(custom_from_str.as_str(), "my-custom-dsl");
    assert_eq!(custom_from_str.display_name(), "my-custom-dsl");
    assert_eq!(format!("{custom_from_str}"), "my-custom-dsl");
    assert_eq!(custom_from_str.to_code_lang(), CodeLang::Generic);
    let custom_from_string: EuvCodeLanguage = EuvCodeLanguage::from(String::from("shader-ir-v2"));
    assert_eq!(
        custom_from_string,
        EuvCodeLanguage::Custom("shader-ir-v2".to_string())
    );

    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut wcfg: WindowConfig = WindowConfig::default();
    wcfg.set_size(960, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(wcfg);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let ids: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let ids_mount: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&ids);
    let _: NodeId = app.mount(move || {
        let code_enum_root: NodeId = EuvCodeBlock::new("fn main() {}".to_string(), tokens)
            .language(EuvCodeLanguage::Rust)
            .mount();
        let code_custom_root: NodeId = EuvCodeBlock::new("rule match x => 1".to_string(), tokens)
            .language(EuvCodeLanguage::Custom("my-custom-dsl".to_string()))
            .mount();
        let code_str_custom_root: NodeId = EuvCodeBlock::new("signal a -> b".to_string(), tokens)
            .language("proprietary-hdl")
            .mount();
        let diff_custom_root: NodeId =
            EuvDiffViewer::new("node a = 1;".to_string(), "node a = 2;".to_string(), tokens)
                .language(EuvCodeLanguage::Custom("shader-ir".to_string()))
                .mount();
        let diff_enum_root: NodeId = EuvDiffViewer::new(
            "const x = 1;".to_string(),
            "const x = 2;".to_string(),
            tokens,
        )
        .language(EuvCodeLanguage::TypeScript)
        .mount();
        let md_custom_root: NodeId = EuvMarkdown::new(
            "```my-custom-dsl\nrule alpha -> beta\n```".to_string(),
            tokens,
        )
        .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        *ids_mount.borrow_mut() = vec![
            code_enum_root,
            code_custom_root,
            code_str_custom_root,
            diff_custom_root,
            diff_enum_root,
            md_custom_root,
        ];
        view! {
            column {
                style: col_st
                { code_enum_root }
                { code_custom_root }
                { code_str_custom_root }
                { diff_custom_root }
                { diff_enum_root }
                { md_custom_root }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("code language frame");
    let roots: Vec<NodeId> = ids.borrow().clone();
    let code_enum_root: NodeId = roots[0];
    let code_custom_root: NodeId = roots[1];
    let code_str_custom_root: NodeId = roots[2];
    let diff_custom_root: NodeId = roots[3];
    let diff_enum_root: NodeId = roots[4];
    let md_custom_root: NodeId = roots[5];
    let collect_texts: &dyn Fn(NodeId) -> Vec<String> = &|root: NodeId| -> Vec<String> {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<String> = Vec::new();
                let mut stack: Vec<NodeId> = vec![root];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if let NodeKind::Text(content) = node.get_kind() {
                            out.push(content.clone());
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                out
            },
            Vec::new(),
        )
    };
    assert!(
        !collect_texts(code_enum_root)
            .iter()
            .any(|t: &String| t == "RUST"),
        "EuvCodeBlock header must not display language badge button"
    );
    assert!(
        !collect_texts(code_custom_root)
            .iter()
            .any(|t: &String| t == "MY-CUSTOM-DSL"),
        "EuvCodeBlock header must not display custom language badge button"
    );
    assert!(
        !collect_texts(code_str_custom_root)
            .iter()
            .any(|t: &String| t == "PROPRIETARY-HDL"),
        "EuvCodeBlock header must not display string language badge button"
    );
    assert!(
        !collect_texts(diff_custom_root)
            .iter()
            .any(|t: &String| t == "SHADER-IR"),
        "EuvDiffViewer header must not display custom language badge button"
    );
    assert!(
        !collect_texts(diff_enum_root)
            .iter()
            .any(|t: &String| t == "TYPESCRIPT"),
        "EuvDiffViewer header must not display language badge button"
    );
    assert!(
        !collect_texts(md_custom_root)
            .iter()
            .any(|t: &String| t == "MY-CUSTOM-DSL"),
        "EuvMarkdown fenced code block header must not display language badge button"
    );
}

#[test]
fn diff_viewer_responsive_columns_and_single_scrollbar_per_pane() {
    assert_eq!(
        EuvDiffViewer::resolve_effective_diff_mode(DiffViewMode::Auto, 960.0),
        DiffViewMode::SideBySide
    );
    assert_eq!(
        EuvDiffViewer::resolve_effective_diff_mode(DiffViewMode::Auto, 760.0),
        DiffViewMode::SideBySide
    );
    assert_eq!(
        EuvDiffViewer::resolve_effective_diff_mode(DiffViewMode::Auto, 520.0),
        DiffViewMode::Unified
    );
    assert_eq!(
        EuvDiffViewer::resolve_effective_diff_mode(DiffViewMode::Unified, 1280.0),
        DiffViewMode::Unified
    );
    assert_eq!(
        EuvDiffViewer::resolve_effective_diff_mode(DiffViewMode::SideBySide, 390.0),
        DiffViewMode::SideBySide
    );
    let old_lines: String = (0..10)
        .map(|idx: usize| {
            format!(
                "let old_very_long_identifier_{idx}: &str = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\";"
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    let new_lines: String = (0..10)
        .map(|idx: usize| {
            format!(
                "let new_very_long_identifier_{idx}: &str = \"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\";"
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    fn count_scroll_views(app: &App, root: NodeId) -> usize {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut count: usize = 0;
                let mut stack: Vec<NodeId> = vec![root];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            let lay: LayoutStyle = node.style_ref().get_layout();
                            let b: Rect = node.get_layout_box().get_bounds();
                            let c: Size = node.get_layout_box().get_content_size();
                            assert_eq!(
                                lay.get_overflow(),
                                Overflow::Scroll,
                                "Diff pane ScrollView must have Overflow::Scroll for clipping and horizontal scrolling"
                            );
                            assert!(
                                b.get_width() > 0.0 && c.get_width() > b.get_width() + 4.0,
                                "Diff pane ScrollView must have horizontal overflow: bounds={b:?} content={c:?}"
                            );
                            count += 1;
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                count
            },
            0,
        )
    }
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut wcfg: WindowConfig = WindowConfig::default();
    wcfg.set_size(1024, 640)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(wcfg);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("wide headless app");
    let old_auto: String = old_lines.clone();
    let new_auto: String = new_lines.clone();
    let old_uni: String = old_lines.clone();
    let new_uni: String = new_lines.clone();
    let old_narrow_style: String = old_lines.clone();
    let new_narrow_style: String = new_lines.clone();
    let slots: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let slots_mount: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&slots);
    let _: NodeId = app.mount(move || {
        let auto_diff: NodeId = EuvDiffViewer::new(old_auto.clone(), new_auto.clone(), tokens)
            .old_title("before.rs")
            .new_title("after.rs")
            .mount();
        let unified_diff: NodeId = EuvDiffViewer::new(old_uni.clone(), new_uni.clone(), tokens)
            .old_title("before.rs")
            .new_title("after.rs")
            .mode(DiffViewMode::Unified)
            .mount();
        let narrow_st: Style = style! {
            Width::Size(Length::Number(460.0))
        };
        let narrow_auto_diff: NodeId =
            EuvDiffViewer::new(old_narrow_style.clone(), new_narrow_style.clone(), tokens)
                .old_title("before.rs")
                .new_title("after.rs")
                .style(narrow_st)
                .mount();
        *slots_mount.borrow_mut() = vec![auto_diff, unified_diff, narrow_auto_diff];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { auto_diff }
                { unified_diff }
                { narrow_auto_diff }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("wide diff frame");
    let mounted_ids: Vec<NodeId> = slots.borrow().clone();
    let auto_id: NodeId = mounted_ids[0];
    let unified_id: NodeId = mounted_ids[1];
    let narrow_style_id: NodeId = mounted_ids[2];
    assert_eq!(
        count_scroll_views(&app, unified_id),
        1,
        "Unified 10-line long diff must have exactly 1 shared horizontal ScrollView, never per-line scrollbars"
    );
    assert_eq!(
        count_scroll_views(&app, auto_id),
        2,
        "Default Auto diff at 1024px wide viewport must render 2-column Side-by-Side with exactly 1 ScrollView per pane"
    );
    assert_eq!(
        count_scroll_views(&app, narrow_style_id),
        1,
        "Auto diff constrained to 460px width must collapse to 1-column Unified with 1 ScrollView"
    );
    let _: bool = app
        .get_context()
        .get_viewport_size()
        .set(Size::new(480.0, 800.0));
    let _: FrameStats = app.step_frame().expect("narrow resize diff frame");
    assert_eq!(
        count_scroll_views(&app, auto_id),
        1,
        "Resizing viewport to 480px must collapse Auto diff live to 1-column Unified with 1 ScrollView"
    );
    let _: bool = app
        .get_context()
        .get_viewport_size()
        .set(Size::new(1024.0, 640.0));
    let _: FrameStats = app.step_frame().expect("wide restore diff frame");
    assert_eq!(
        count_scroll_views(&app, auto_id),
        2,
        "Resizing viewport back to 1024px must restore Auto diff live to 2-column Side-by-Side"
    );
}

#[test]
fn diff_viewer_max_height_fill_height_single_sided_and_identical_edges() {
    ReactiveRuntime::reset();
    let mut cfg: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1024, 640);
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let added_only: String = (0..12_usize)
        .map(|i: usize| format!("let added_line_{i}: usize = {i};"))
        .collect::<Vec<String>>()
        .join("\n");
    let slots: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let slots_m: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&slots);
    let _: NodeId = app.mount(move || -> NodeId {
        let identical: NodeId =
            EuvDiffViewer::new("same\n".to_string(), "same\n".to_string(), tokens)
                .collapse_unchanged(false)
                .max_height(-1.0)
                .mount();
        let capped: NodeId = EuvDiffViewer::new(String::new(), added_only.clone(), tokens)
            .max_height(140.0)
            .mount();
        let filled: NodeId = EuvDiffViewer::new("a\n".to_string(), "b\n".to_string(), tokens)
            .fill_height(true)
            .mount();
        let fill_box_st: Style = style! {
            Width::Size(Length::Number(500.0))
            Height::Size(Length::Number(240.0))
            Flex::Direction(FlexDirection::Column)
        };
        let fill_box: NodeId = view! {
            column {
                style: fill_box_st
                { filled }
            }
        };
        *slots_m.borrow_mut() = vec![identical, capped, filled];
        view! {
            column {
                { identical }
                { capped }
                { fill_box }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let ids: Vec<NodeId> = slots.borrow().clone();
    fn count_scroll_nodes(app: &App, root: NodeId) -> usize {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut count: usize = 0;
                let mut stack: Vec<NodeId> = vec![root];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            count += 1;
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                count
            },
            0,
        )
    }
    assert_eq!(count_scroll_nodes(&app, ids[0]), 0);
    assert_eq!(count_scroll_nodes(&app, ids[1]), 2);
    assert!(count_scroll_nodes(&app, ids[2]) >= 2);
}

#[test]
fn markdown_code_tokenizer_covers_comments_inner_attrs_nested_params_diff_header_and_auto_lang() {
    ReactiveRuntime::reset();
    assert_eq!(EuvCodeLanguage::Auto.as_str(), "");
    assert_eq!(EuvCodeLanguage::Auto.display_name(), "Auto");
    assert_eq!(
        EuvCodeLanguage::from_filename("archive.unknown_custom_ext"),
        EuvCodeLanguage::Auto
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let rust_code: String = concat!(
        "#![deny(missing_docs)]\n",
        "/* block start\n",
        "   middle block line\n",
        "   block end */\n",
        "extern \"C\" fn invoke(cb: &dyn Fn(i32)) {\n",
        "    let val: i32 = /* inline */ 42;\n",
        "    let msg: &str = \"hi\\nworld\";\n",
        "    cb(val);\n",
        "}\n"
    )
    .to_string();
    let diff_code: String = concat!(
        "--- a/src/main.rs\n",
        "+++ b/src/main.rs\n",
        "@@ -1,2 +1,2 @@\n",
        "-let old = 1;\n",
        "+let next = 2;\n"
    )
    .to_string();
    let mut wcfg: WindowConfig = WindowConfig::default();
    wcfg.set_size(900, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(wcfg);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let _: NodeId = app.mount(move || {
        let rust_block: NodeId = EuvCodeBlock::new(rust_code.clone(), tokens)
            .language(EuvCodeLanguage::Rust)
            .mount();
        let diff_block: NodeId = EuvCodeBlock::new(diff_code.clone(), tokens)
            .language(EuvCodeLanguage::Diff)
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { rust_block }
                { diff_block }
            }
        }
    });
    let stats: FrameStats = app.step_frame().expect("code block render frame");
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() > 0);
    let rendered_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(content) = node.get_kind() {
                        out.push(content.clone());
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            out
        },
        Vec::new(),
    );
    let joined: String = rendered_texts.join("");
    assert!(joined.contains("middle block line"));
    assert!(joined.contains("/* inline */"));
    assert!(joined.contains("extern"));
    assert!(joined.contains("dyn"));
    assert!(joined.contains("@@ -1,2 +1,2 @@"));
    ReactiveRuntime::reset();
}

#[test]
fn markdown_and_streaming_md_mixed_cjk_english_symbols_and_emoji_never_overlap() {
    ReactiveRuntime::reset();
    let probe: &str = "中英文(Mix)与符号：—…【测试】→ 🚀👨‍💻⚠️ 100%完成！";
    let pieces: Vec<String> = split_inline_wrap_pieces(probe);
    assert_eq!(pieces.concat(), probe);
    assert!(pieces.iter().any(|p: &String| p.contains("👨‍💻")));
    assert!(pieces.iter().any(|p: &String| p.contains("⚠️")));
    assert!(pieces.iter().any(|p: &String| p.contains("🚀")));
    let md_src: String = concat!(
        "# 中英文(Mix)标题 — `EuvMarkdown` 与 🚀 符号\n\n",
        "支持 **中英文加粗(Bold)**、*斜体Italic*、`inline_code()`、[中文链接 Mix—测试](https://euv.dev)、==高亮Highlight== 与符号：—…【测试】→ 🚀👨‍💻⚠️ 100%！\n\n",
        "- 第一项：**CJK+English** 与 `code` 符号（测试）→ 100%\n",
        "- [x] 第二项：完成 *Mixed* 渲染—无重叠\n\n",
        "| 列名(Column) | 说明(Description) | 状态 |\n",
        "| --- | --- | --- |\n",
        "| **中英混合** | 支持 `CJK` + English — 符号… | ✅ 100% |\n"
    )
    .to_string();
    let stream_src: String =
        "支持 **中英文(Mix)** 与符号：—…【测试】→ $E = mc^2$ 并附带引用[1]和 `inline_code` 🚀👨‍💻！"
            .to_string();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    for width in [390u32, 960u32] {
        let mut wcfg: WindowConfig = WindowConfig::default();
        wcfg.set_size(width, 900)
            .set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(wcfg);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("headless app");
        let md_clone: String = md_src.clone();
        let stream_clone: String = stream_src.clone();
        let _: NodeId = app.mount(move || {
            let md_node: NodeId = EuvMarkdown::new(md_clone.clone(), tokens).mount();
            let stream_sig: Signal<String> = Signal::new(stream_clone.clone());
            let done_sig: Signal<bool> = Signal::new(true);
            let stream_node: NodeId =
                EuvStreamingMarkdown::new(stream_sig, done_sig, tokens).mount();
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
                Space::Padding(Edges::all(SPACE_SM))
            };
            view! {
                column {
                    style: col_st
                    { md_node }
                    { stream_node }
                }
            }
        });
        let stats: FrameStats = app.step_frame().expect("mixed cjk frame");
        assert_ne!(stats.get_frame_hash(), 0);
        let overlaps: Vec<(String, Rect, String, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut text_boxes: Vec<(String, Rect)> = Vec::new();
                let mut stack: Vec<NodeId> = vec![tree.get_root()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive()
                            || node.style_ref().get_layout().get_display() == Display::None
                        {
                            continue;
                        }
                        if let NodeKind::Text(content) = node.get_kind()
                            && !content.trim().is_empty()
                        {
                            let b: Rect = node.get_layout_box().get_bounds();
                            if b.get_width() > 0.5 && b.get_height() > 0.5 {
                                text_boxes.push((content.clone(), b));
                            }
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                let mut found: Vec<(String, Rect, String, Rect)> = Vec::new();
                for i in 0..text_boxes.len() {
                    let (ref ta, ra): (String, Rect) = text_boxes[i];
                    for (tb, rb) in text_boxes.iter().skip(i + 1) {
                        let inter_w: f32 = ra.right().min(rb.right()) - ra.get_x().max(rb.get_x());
                        let inter_h: f32 =
                            ra.bottom().min(rb.bottom()) - ra.get_y().max(rb.get_y());
                        if inter_w > 1.0 && inter_h > 1.0 {
                            found.push((ta.clone(), ra, tb.clone(), *rb));
                        }
                    }
                }
                found
            },
            Vec::new(),
        );
        assert!(
            overlaps.is_empty(),
            "width={width}: detected {} overlapping text boxes: {overlaps:?}",
            overlaps.len()
        );
    }
    ReactiveRuntime::reset();
}

#[test]
fn code_block_preview_toggle_supports_markdown_html_recursion_guard_and_hides_for_other_langs() {
    fn collect_visible_texts(app: &App) -> Vec<String> {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<String> = Vec::new();
                let mut stack: Vec<NodeId> = vec![tree.get_root()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive()
                            || node.style_ref().get_layout().get_display() == Display::None
                        {
                            continue;
                        }
                        if let NodeKind::Text(content) = node.get_kind() {
                            out.push(content.clone());
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                out
            },
            Vec::new(),
        )
    }
    fn count_a11y_buttons(app: &App, label: &str) -> usize {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut count: usize = 0;
                for node in tree.get_nodes().iter() {
                    if !node.get_alive() {
                        continue;
                    }
                    if let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_role() == A11yRole::Button
                        && a11y.get_label() == label
                    {
                        count += 1;
                    }
                }
                count
            },
            0,
        )
    }
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg_rust: AppConfig = AppConfig::default();
    cfg_rust.set_window(WindowConfig::default().set_size(840, 640).clone());
    let _: &mut AppConfig = cfg_rust.set_mode(AppMode::Headless);
    let mut app_rust: App = App::new(cfg_rust).expect("rust app");
    let _: NodeId = app_rust.mount(move || {
        EuvCodeBlock::new("fn main() {}".to_string(), tokens)
            .language(EuvCodeLanguage::Rust)
            .mount()
    });
    let _: FrameStats = app_rust.step_frame().expect("rust frame");
    assert_eq!(count_a11y_buttons(&app_rust, "Preview"), 0);
    assert_eq!(count_a11y_buttons(&app_rust, "Code"), 0);
    let md_with_nested: String = concat!(
        "# Outer Preview Heading\n\n",
        "Live **Markdown** preview body.\n\n",
        "```markdown\n",
        "## Nested Fenced Markdown\n",
        "```\n"
    )
    .to_string();
    let mut cfg_md: AppConfig = AppConfig::default();
    cfg_md.set_window(WindowConfig::default().set_size(840, 720).clone());
    let _: &mut AppConfig = cfg_md.set_mode(AppMode::Headless);
    let mut app_md: App = App::new(cfg_md).expect("md app");
    let md_src_mount: String = md_with_nested.clone();
    let _: NodeId = app_md.mount(move || {
        EuvCodeBlock::new(md_src_mount.clone(), tokens)
            .language(EuvCodeLanguage::Markdown)
            .filename("README.md")
            .mount()
    });
    let _: FrameStats = app_md.step_frame().expect("md code frame");
    assert_eq!(count_a11y_buttons(&app_md, "Preview"), 1);
    let preview_pt: Point =
        find_a11y_center_in_app(&app_md, A11yRole::Button, "Preview").expect("Preview button");
    click_in_app(&mut app_md, preview_pt);
    let _: FrameStats = app_md.step_frame().expect("md preview frame");
    assert_eq!(count_a11y_buttons(&app_md, "Code"), 1);
    assert_eq!(
        count_a11y_buttons(&app_md, "Preview"),
        0,
        "Nested fenced markdown block inside Markdown preview must have preview disabled by recursion guard"
    );
    let md_preview_texts: String = collect_visible_texts(&app_md).join(" ");
    assert!(md_preview_texts.contains("Outer Preview Heading"));
    assert!(md_preview_texts.contains("Markdown"));
    let code_pt: Point =
        find_a11y_center_in_app(&app_md, A11yRole::Button, "Code").expect("Code button");
    click_in_app(&mut app_md, code_pt);
    let _: FrameStats = app_md.step_frame().expect("md back to code frame");
    assert_eq!(count_a11y_buttons(&app_md, "Preview"), 1);
    let html_src: String = concat!(
        "<!DOCTYPE html><html><head><style>.h{color:#2563eb;}</style>",
        "<script>alert('hidden')</script></head>",
        "<body><h1 class=\"h\">Native HTML Title</h1><p>Rendered safely.</p></body></html>"
    )
    .to_string();
    let mut cfg_html: AppConfig = AppConfig::default();
    cfg_html.set_window(WindowConfig::default().set_size(840, 720).clone());
    let _: &mut AppConfig = cfg_html.set_mode(AppMode::Headless);
    let mut app_html: App = App::new(cfg_html).expect("html app");
    let html_src_mount: String = html_src.clone();
    let _: NodeId = app_html.mount(move || {
        EuvCodeBlock::new(html_src_mount.clone(), tokens)
            .language(EuvCodeLanguage::Html)
            .default_preview(true)
            .mount()
    });
    let _: FrameStats = app_html.step_frame().expect("html default preview frame");
    assert_eq!(count_a11y_buttons(&app_html, "Code"), 1);
    let html_texts: String = collect_visible_texts(&app_html).join(" ");
    assert!(html_texts.contains("Native HTML Title"));
    assert!(html_texts.contains("Rendered safely."));
    assert!(!html_texts.contains("alert('hidden')"));
    let mut cfg_disabled: AppConfig = AppConfig::default();
    cfg_disabled.set_window(WindowConfig::default().set_size(840, 640).clone());
    let _: &mut AppConfig = cfg_disabled.set_mode(AppMode::Headless);
    let mut app_disabled: App = App::new(cfg_disabled).expect("disabled app");
    let _: NodeId = app_disabled.mount(move || {
        EuvCodeBlock::new(html_src.clone(), tokens)
            .language(EuvCodeLanguage::Html)
            .allow_preview(false)
            .mount()
    });
    let _: FrameStats = app_disabled.step_frame().expect("disabled frame");
    assert_eq!(count_a11y_buttons(&app_disabled, "Preview"), 0);
    assert_eq!(count_a11y_buttons(&app_disabled, "Code"), 0);
    ReactiveRuntime::reset();
}

#[test]
fn markdown_hyperlink_click_dispatches_url_and_code_selection_can_be_disabled_independently() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let clicked: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let clicked_mount: Rc<RefCell<Vec<String>>> = Rc::clone(&clicked);
    let doc: String = concat!(
        "# Runtime heading[^1]\n\n",
        "Read [Runtime docs](https://euv.dev/runtime) before `inline_code()`.\n\n",
        "```rust\n",
        "let code_value = 1;\n",
        "```\n\n",
        "[^1]: Runtime footnote.\n"
    )
    .to_string();
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(960, 720).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("markdown runtime app");
    let _: NodeId = app.mount(move || {
        EuvMarkdown::new(doc, tokens)
            .selectable(true)
            .code_selectable(false)
            .on_link(move |url: &str| {
                clicked_mount.borrow_mut().push(url.to_string());
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("markdown runtime frame");
    let link_point: Point =
        find_a11y_center_in_app(&app, A11yRole::Link, "Runtime docs").expect("runtime hyperlink");
    click_in_app(&mut app, link_point);
    assert_eq!(
        clicked.borrow().as_slice(),
        &["https://euv.dev/runtime".to_string()]
    );
    let (footnote_heading_style, code_modes, prose_mode): (
        Option<(Color, f32)>,
        Vec<TextSelectMode>,
        TextSelectMode,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut footnote_style: Option<(Color, f32)> = None;
            let mut modes: Vec<TextSelectMode> = Vec::new();
            let mut prose: TextSelectMode = TextSelectMode::None;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                if let NodeKind::Text(text) = node.get_kind() {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if text == "[1]" && footnote_style.is_none() {
                        footnote_style = Some((
                            node.style_ref().get_text().get_color(),
                            node.style_ref().get_text().get_font_size(),
                        ));
                    } else if text.contains("code_value") || text == "let" {
                        modes.push(tree.effective_text_select_mode(nid));
                    } else if text.contains("Read") {
                        prose = tree.effective_text_select_mode(nid);
                    }
                }
            }
            (footnote_style, modes, prose)
        },
        (None, Vec::new(), TextSelectMode::None),
    );
    let expected_footnote: Color = tokens.get_palette().readable_foreground_with(
        tokens.get_palette().get_primary(),
        tokens.get_palette().get_background(),
    );
    assert!(
        footnote_heading_style.is_some_and(|(color, size): (Color, f32)| {
            color == expected_footnote && (size - 15.6).abs() < 0.001
        })
    );
    assert!(!code_modes.is_empty());
    assert!(
        code_modes
            .iter()
            .all(|mode: &TextSelectMode| *mode == TextSelectMode::None)
    );
    assert_eq!(prose_mode, TextSelectMode::SelectAndCopy);
    ReactiveRuntime::reset();
}

#[test]
fn markdown_code_block_live_theme_switch_updates_inline_preview_and_fullscreen_chrome() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let theme_mount: UiThemeState = theme_state.clone();
    let code: String = "# Runtime preview\n\nLive **Markdown** preview body.".to_string();
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(960, 720).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("themed markdown code app");
    let root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_mount: Rc<Cell<NodeId>> = Rc::clone(&root_slot);
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let root: NodeId = EuvCodeBlock::new(code, tokens)
            .language(EuvCodeLanguage::Markdown)
            .default_preview(true)
            .show_collapse_button(true)
            .mount();
        root_mount.set(root);
        root
    });
    let _: FrameStats = app.step_frame().expect("light markdown code frame");
    let root: NodeId = root_slot.get();
    let fullscreen_point: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_FULLSCREEN)
            .expect("fullscreen button");
    click_in_app(&mut app, fullscreen_point);
    for _ in 0..8 {
        let _: FrameStats = app
            .step_game_frame(1.0 / 60.0)
            .expect("fullscreen enter frame");
    }
    assert!(is_fullscreen_active());
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("dark markdown code frame");
    let dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let dark_header: SurfaceColors =
        EuvFullscreenButton::resolve_toolbar_header_surface(dark.get_palette());
    let dark_action: SurfaceColors =
        resolve_toolbar_action_surface(dark.get_palette(), false, false);
    let dark_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Dark);
    let checks: (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let root_children: Vec<NodeId> = tree.children_vec(root);
            let header: NodeId = root_children[0];
            let divider: NodeId = root_children[1];
            let preview_host: NodeId = root_children[3];
            let header_children: Vec<NodeId> = tree.children_vec(header);
            let dots: Vec<NodeId> = tree.children_vec(header_children[0]);
            let actions: Vec<NodeId> = tree.children_vec(header_children[1]);
            let preview_button: NodeId = actions[0];
            let toggle_button: NodeId = actions[1];
            let preview_label: NodeId = tree.first_child(preview_button).unwrap_or_default();
            let toggle_icon: NodeId = tree.first_child(toggle_button).unwrap_or_default();
            let inline_ok: bool = tree.get_node(header).is_some_and(|node: &SceneNode| {
                node.style_ref().get_paint().background_color() == Some(dark_header.get_bg())
            }) && tree.get_node(divider).is_some_and(|node: &SceneNode| {
                node.style_ref().get_paint().background_color()
                    == Some(dark.get_palette().get_border())
            }) && dots.len() == 3
                && tree.get_node(dots[0]).is_some_and(|node: &SceneNode| {
                    node.style_ref().get_paint().background_color()
                        == Some(dark.get_palette().get_destructive())
                })
                && tree.get_node(dots[1]).is_some_and(|node: &SceneNode| {
                    node.style_ref().get_paint().background_color()
                        == Some(dark.get_palette().get_warning())
                })
                && tree.get_node(dots[2]).is_some_and(|node: &SceneNode| {
                    node.style_ref().get_paint().background_color()
                        == Some(dark.get_palette().get_success())
                })
                && tree
                    .get_node(preview_button)
                    .is_some_and(|node: &SceneNode| {
                        let paint: PaintStyle = node.style_ref().get_paint();
                        paint.background_color() == Some(dark_action.get_bg())
                            && paint.get_border().get_color() == dark_action.get_border()
                            && node.hover_paint().is_some()
                    })
                && tree
                    .get_node(toggle_button)
                    .is_some_and(|node: &SceneNode| {
                        let paint: PaintStyle = node.style_ref().get_paint();
                        paint.background_color() == Some(dark_action.get_bg())
                            && paint.get_border().get_color() == dark_action.get_border()
                    })
                && tree
                    .get_node(preview_label)
                    .is_some_and(|node: &SceneNode| {
                        node.style_ref().get_text().get_color() == dark_action.get_fg()
                    })
                && tree
                    .get_node(toggle_icon)
                    .is_some_and(|node: &SceneNode| !matches!(node.get_kind(), NodeKind::Text(_)))
                && tree.get_node(preview_host).is_some_and(|node: &SceneNode| {
                    node.style_ref().get_paint().background_color()
                        == Some(dark.get_palette().get_card())
                });
            let portal: NodeId = root_children[4];
            let modal: NodeId = tree.first_child(portal).unwrap_or_default();
            let modal_children: Vec<NodeId> = tree.children_vec(modal);
            let modal_header: NodeId = modal_children[0];
            let modal_divider: NodeId = modal_children[1];
            let modal_header_children: Vec<NodeId> = tree.children_vec(modal_header);
            let modal_dots: Vec<NodeId> = tree.children_vec(modal_header_children[0]);
            let modal_ok: bool = tree.get_node(modal).is_some_and(|node: &SceneNode| {
                node.style_ref().get_paint().background_color() == Some(dark_eva.get_background())
            }) && tree.get_node(modal_header).is_some_and(
                |node: &SceneNode| {
                    node.style_ref().get_paint().background_color() == Some(dark_header.get_bg())
                },
            ) && tree.get_node(modal_divider).is_some_and(
                |node: &SceneNode| {
                    node.style_ref().get_paint().background_color()
                        == Some(dark.get_palette().get_border())
                },
            ) && modal_dots.len() == 3
                && tree
                    .get_node(modal_dots[0])
                    .is_some_and(|node: &SceneNode| {
                        node.style_ref().get_paint().background_color()
                            == Some(dark.get_palette().get_destructive())
                    })
                && tree
                    .get_node(modal_dots[1])
                    .is_some_and(|node: &SceneNode| {
                        node.style_ref().get_paint().background_color()
                            == Some(dark.get_palette().get_warning())
                    })
                && tree
                    .get_node(modal_dots[2])
                    .is_some_and(|node: &SceneNode| {
                        node.style_ref().get_paint().background_color()
                            == Some(dark.get_palette().get_success())
                    });
            (inline_ok, modal_ok)
        },
        (false, false),
    );
    assert!(
        checks.0,
        "inline preview header and actions must adopt dark theme tokens"
    );
    assert!(
        checks.1,
        "fullscreen modal chrome must adopt dark theme tokens"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    for _ in 0..24 {
        let _: FrameStats = app
            .step_game_frame(1.0 / 60.0)
            .expect("fullscreen exit frame");
    }
    assert!(!is_fullscreen_active());
    clear_provided_theme();
    reset_fullscreen_state();
    ReactiveRuntime::reset();
}

#[test]
fn code_block_hides_collapse_button_by_default_and_uses_icon_when_enabled() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(420, 520)
        .set_render(RenderConfig::software());
    let mut app_default: App = App::new({
        let mut headless_cfg: AppConfig = cfg.clone();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .expect("default code block app");
    let default_root: NodeId = app_default.mount(move || {
        let block: NodeId = EuvCodeBlock::new("fn alpha() -> i32 {\n    42\n}".to_string(), tokens)
            .language("rust")
            .mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: host_st
                { block }
            }
        }
    });
    let _: FrameStats = app_default.step_frame().expect("default frame");
    assert!(
        find_a11y_center_in_app(&app_default, A11yRole::Button, CODE_BUTTON_COLLAPSE).is_none()
    );
    assert!(find_a11y_center_in_app(&app_default, A11yRole::Button, CODE_BUTTON_EXPAND).is_none());
    let default_header_texts: Vec<String> = app_default.get_scene().with_read(
        |tree: &SceneTree| {
            let cb_root: NodeId = tree.children_vec(default_root)[0];
            let hdr_row: NodeId = tree.children_vec(cb_root)[0];
            let mut out: Vec<String> = Vec::new();
            collect_scene_texts(tree, hdr_row, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        !default_header_texts
            .iter()
            .any(|t: &String| t == CODE_BUTTON_COLLAPSE)
    );
    assert!(
        !default_header_texts
            .iter()
            .any(|t: &String| t == CODE_BUTTON_EXPAND)
    );

    ReactiveRuntime::reset();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app_opt_in: App = App::new(cfg).expect("opt-in collapse code block app");
    let opt_in_root: NodeId = app_opt_in.mount(move || {
        let block: NodeId = EuvCodeBlock::new(
            "fn beta() -> i32 {\n    7\n}\nfn gamma() -> i32 {\n    9\n}".to_string(),
            tokens,
        )
        .language("rust")
        .show_collapse_button(true)
        .mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: host_st
                { block }
            }
        }
    });
    let _: FrameStats = app_opt_in.step_frame().expect("opt-in frame");
    let opt_in_header_texts: Vec<String> = app_opt_in.get_scene().with_read(
        |tree: &SceneTree| {
            let cb_root: NodeId = tree.children_vec(opt_in_root)[0];
            let hdr_row: NodeId = tree.children_vec(cb_root)[0];
            let mut out: Vec<String> = Vec::new();
            collect_scene_texts(tree, hdr_row, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        !opt_in_header_texts
            .iter()
            .any(|t: &String| t == CODE_BUTTON_COLLAPSE)
    );
    assert!(
        !opt_in_header_texts
            .iter()
            .any(|t: &String| t == CODE_BUTTON_EXPAND)
    );
    let collapse_pt: Point =
        find_a11y_center_in_app(&app_opt_in, A11yRole::Button, CODE_BUTTON_COLLAPSE)
            .expect("explicit icon collapse button");
    click_in_app(&mut app_opt_in, collapse_pt);
    let expand_pt: Point =
        find_a11y_center_in_app(&app_opt_in, A11yRole::Button, CODE_BUTTON_EXPAND)
            .expect("icon expand button after collapse");
    click_in_app(&mut app_opt_in, expand_pt);
    assert!(find_a11y_center_in_app(&app_opt_in, A11yRole::Button, CODE_BUTTON_COLLAPSE).is_some());
    ReactiveRuntime::reset();
}

#[test]
fn code_block_renders_custom_header_actions_list_and_fires_callbacks() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(480, 520)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("custom actions code block app");
    let diff_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let refresh_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let close_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let diff_cb: Rc<Cell<u32>> = Rc::clone(&diff_hits);
    let refresh_cb: Rc<Cell<u32>> = Rc::clone(&refresh_hits);
    let close_cb: Rc<Cell<u32>> = Rc::clone(&close_hits);
    let _: NodeId = app.mount(move || {
        let actions: Vec<EuvCodeBlockAction> = vec![
            EuvCodeBlockAction::text("Diff", move |_: &Event| {
                diff_cb.set(diff_cb.get() + 1);
            }),
            EuvCodeBlockAction::icon_text(EuvIconName::Refresh, "Reload", move |_: &Event| {
                refresh_cb.set(refresh_cb.get() + 1);
            }),
            EuvCodeBlockAction::icon(EuvIconName::Close, "Close Preview", move |_: &Event| {
                close_cb.set(close_cb.get() + 1);
            }),
        ];
        let block: NodeId =
            EuvCodeBlock::new("let x: i32 = 1;\nlet y: i32 = 2;".to_string(), tokens)
                .language("rust")
                .size_mode(EuvCodeBlockSizeMode::Fixed)
                .fill_height(true)
                .show_fullscreen_button(false)
                .header_actions(actions)
                .mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: host_st
                { block }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("custom actions frame");
    assert!(find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_FULLSCREEN).is_none());
    assert!(find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_COLLAPSE).is_none());
    let diff_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, "Diff").expect("custom Diff button");
    let reload_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, "Reload").expect("custom Reload button");
    let close_pt: Point = find_a11y_center_in_app(&app, A11yRole::Button, "Close Preview")
        .expect("custom Close button");
    assert!(diff_pt.get_x() < reload_pt.get_x());
    assert!(reload_pt.get_x() < close_pt.get_x());
    click_in_app(&mut app, diff_pt);
    click_in_app(&mut app, reload_pt);
    click_in_app(&mut app, close_pt);
    assert_eq!(diff_hits.get(), 1);
    assert_eq!(refresh_hits.get(), 1);
    assert_eq!(close_hits.get(), 1);
    ReactiveRuntime::reset();
}

#[test]
fn euv_input_right_click_context_menu_supports_select_all_copy_cut_and_paste() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    SystemCapabilities::clear_clipboard_cache();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(480, 320)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("input context menu app");
    let value_sig: Signal<String> = Signal::new("Hello Native Input".to_string());
    let input_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_set: Rc<Cell<NodeId>> = Rc::clone(&input_slot);
    let _: NodeId = app.mount(move || {
        let inp: NodeId = EuvInput::new(value_sig, String::new(), tokens).mount();
        input_set.set(inp);
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_LG))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: host_st
                { inp }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("initial input frame");
    let inp_id: NodeId = input_slot.get();
    let inp_rect: Rect = app
        .get_scene()
        .node_screen_bounds(inp_id)
        .expect("input bounds");
    let right_pt: Point = Point::new(
        inp_rect.get_x() + inp_rect.get_width() * 0.5,
        inp_rect.get_y() + inp_rect.get_height() * 0.5,
    );
    let wid: WindowId = app.get_window_state().get_id();
    let send_right_click = move |target_app: &mut App, pt: Point| {
        let ev: PointerEvent = PointerEvent::new(
            1,
            PointerDevice::Mouse,
            pt,
            PointerButton::Secondary,
            1.0,
            Modifiers::default(),
        );
        target_app.dispatch_window_event(WindowEvent::PointerDown(wid, ev));
        target_app.dispatch_window_event(WindowEvent::PointerUp(wid, ev));
        let _: FrameStats = target_app.step_frame().expect("context menu frame");
    };
    send_right_click(&mut app, right_pt);
    let select_all_pt: Point = find_a11y_center_in_app(&app, A11yRole::MenuItem, "Select All")
        .expect("Select All menu item");
    assert!(find_a11y_center_in_app(&app, A11yRole::MenuItem, "Copy").is_some());
    assert!(find_a11y_center_in_app(&app, A11yRole::MenuItem, "Cut").is_some());
    assert!(find_a11y_center_in_app(&app, A11yRole::MenuItem, "Paste").is_some());
    click_in_app(&mut app, select_all_pt);
    assert_eq!(
        app.get_scene().get_selected_text().as_deref(),
        Some("Hello Native Input")
    );
    send_right_click(&mut app, right_pt);
    let copy_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::MenuItem, "Copy").expect("Copy menu item");
    click_in_app(&mut app, copy_pt);
    assert_eq!(value_sig.get().as_str(), "Hello Native Input");
    send_right_click(&mut app, right_pt);
    let cut_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::MenuItem, "Cut").expect("Cut menu item");
    click_in_app(&mut app, cut_pt);
    assert_eq!(value_sig.get().as_str(), "");
    send_right_click(&mut app, right_pt);
    let paste_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::MenuItem, "Paste").expect("Paste menu item");
    click_in_app(&mut app, paste_pt);
    assert_eq!(value_sig.get().as_str(), "Hello Native Input");
    ReactiveRuntime::reset();
}

#[test]
fn markdown_image_preserves_aspect_ratio_on_narrow_viewport_and_omits_caption_text() {
    ReactiveRuntime::reset();
    EuvOverlayStack::dismiss_all();
    let img_url: &str = "https://example.test/aspect-logo-no-caption.png";
    let buf: ImageBuffer = ImageBuffer::new(800, 400, vec![120u8; 800 * 400 * 4]);
    Context::clear_network_image_cache();
    Context::cache_network_image(img_url, buf);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(320, 480)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("narrow markdown image app");
    let root_builder = move || -> NodeId {
        let fig: NodeId =
            EuvMarkdownImage::new("logo".to_string(), img_url.to_string(), tokens).mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Flex::Direction(FlexDirection::Column)
        };
        view! {
            column {
                style: host_st
                { fig }
            }
        }
    };
    let root_id: NodeId = app.mount(root_builder);
    let _: FrameStats = app.step_frame().expect("narrow image frame");
    let (img_rect, caption_texts): (Rect, Vec<String>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_rect: Rect = Rect::default();
            let mut texts: Vec<String> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(cur) = stack.pop() {
                if let Some(node) = tree.get_node(cur) {
                    match node.get_kind() {
                        NodeKind::Image(_) => {
                            if let Some(b) = tree.node_screen_bounds(cur) {
                                found_rect = b;
                            }
                        }
                        NodeKind::Text(t) => texts.push(t.clone()),
                        _ => {}
                    }
                    for ch in tree.children_iter(cur) {
                        stack.push(ch);
                    }
                }
            }
            (found_rect, texts)
        },
        (Rect::default(), Vec::new()),
    );
    assert!(
        caption_texts.is_empty(),
        "markdown image must not render visible alt/logo caption text beneath image, got {caption_texts:?}"
    );
    assert!(
        img_rect.get_width() <= 289.0 && img_rect.get_width() >= 280.0,
        "narrow viewport image must fit container width ~288px, got {img_rect:?}"
    );
    let actual_ratio: f32 = img_rect.get_width() / img_rect.get_height().max(1.0);
    assert!(
        (actual_ratio - 2.0).abs() <= 0.05,
        "image aspect ratio must remain 2.0 without compression, got {actual_ratio:.3} ({img_rect:?})"
    );
    let mut cfg_empty: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg_empty
        .get_mut_window()
        .set_size(420, 480)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg_empty.set_mode(AppMode::Headless);
    let mut app_empty: App = App::new(cfg_empty).expect("empty alt lightbox app");
    let mount_empty = move || -> NodeId {
        EuvMarkdownImage::new(String::new(), img_url.to_string(), tokens).mount()
    };
    let _: NodeId = app_empty.mount(mount_empty);
    let _: FrameStats = app_empty.step_frame().expect("empty alt frame 1");
    if let Some(pt) = find_a11y_center_in_app(&app_empty, A11yRole::Image, MD_LIGHTBOX_A11Y_PREVIEW)
        .or_else(|| Some(Point::new(120.0, 80.0)))
    {
        click_in_app(&mut app_empty, pt);
        let _: FrameStats = app_empty.step_frame().expect("empty alt lightbox open");
        click_in_app(&mut app_empty, Point::new(8.0, 8.0));
        let _: FrameStats = app_empty.step_frame().expect("empty alt lightbox scrim");
    }
    EuvOverlayStack::dismiss_all();
    ReactiveRuntime::reset();
}

#[test]
fn code_block_custom_header_actions_retheme_and_invoke_callbacks() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let theme_mount: UiThemeState = theme_state.clone();
    let hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let hits_icon: Rc<Cell<usize>> = Rc::clone(&hits);
    let hits_text: Rc<Cell<usize>> = Rc::clone(&hits);
    let hits_both: Rc<Cell<usize>> = Rc::clone(&hits);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(960, 640)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("custom header actions app");
    let mount_fn = move || -> NodeId {
        provide_theme(theme_mount);
        let on_icon = move |_: &Event| {
            hits_icon.set(hits_icon.get() + 1);
        };
        let on_text = move |_: &Event| {
            hits_text.set(hits_text.get() + 10);
        };
        let on_both = move |_: &Event| {
            hits_both.set(hits_both.get() + 100);
        };
        EuvCodeBlock::new("fn main() {}\n".to_string(), tokens)
            .language(EuvCodeLanguage::Rust)
            .header_action(EuvCodeBlockAction::icon(
                EuvIconName::Close,
                "Close Preview",
                on_icon,
            ))
            .header_action(EuvCodeBlockAction::text("Run", on_text))
            .header_action(EuvCodeBlockAction::icon_text(
                EuvIconName::Copy,
                "Export",
                on_both,
            ))
            .mount()
    };
    let _: NodeId = app.mount(mount_fn);
    let _: FrameStats = app.step_frame().expect("light actions frame");
    let close_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, "Close Preview").expect("close action");
    let run_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, "Run").expect("text action");
    let export_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, "Export").expect("icon text action");
    click_in_app(&mut app, close_pt);
    click_in_app(&mut app, run_pt);
    click_in_app(&mut app, export_pt);
    assert_eq!(hits.get(), 111);
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("dark actions frame");
    let dark_close_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, "Close Preview").expect("dark close");
    click_in_app(&mut app, dark_close_pt);
    assert_eq!(hits.get(), 112);
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    ReactiveRuntime::reset();
}

#[test]
fn markdown_image_apply_loaded_result_covers_loaded_failed_and_detached_paths() {
    ReactiveRuntime::reset();
    EuvOverlayStack::dismiss_all();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let detached: NodeId = NodeId::new(999_999, 1);
    let (root, portal): (NodeId, NodeId) = scene.with_write(
        |tree: &mut SceneTree| {
            let r: NodeId = tree.create_view(Style::default());
            let p: NodeId = tree.create_view(Style::default());
            tree.append_children(r, &[p]);
            (r, p)
        },
        (NodeId::default(), NodeId::default()),
    );
    let buf: ImageBuffer = ImageBuffer::new(4, 2, vec![255u8; 4 * 2 * 4]);
    let ctx_ok: Context = ctx.clone();
    let ctx_none: Context = ctx.clone();
    let ctx_miss_p: Context = ctx.clone();
    let ctx_miss_r: Context = ctx;
    let apply_all = move |tree: &mut SceneTree| {
        EuvMarkdownImage::apply_loaded_image_result(
            tree,
            ctx_ok,
            (root, portal),
            "hero",
            tokens,
            Some(buf),
        );
        let disp_ok: Display = tree
            .get_node(root)
            .expect("root exists")
            .style_ref()
            .get_layout()
            .get_display();
        assert_eq!(disp_ok, Display::Flex);
        assert_eq!(tree.children_vec(root).len(), 2);
        EuvMarkdownImage::apply_loaded_image_result(
            tree,
            ctx_none,
            (root, portal),
            "hero",
            tokens,
            None,
        );
        let disp_none: Display = tree
            .get_node(root)
            .expect("root exists")
            .style_ref()
            .get_layout()
            .get_display();
        assert_eq!(disp_none, Display::None);
        assert_eq!(tree.children_vec(root), vec![portal]);
        EuvMarkdownImage::apply_loaded_image_result(
            tree,
            ctx_miss_p,
            (root, detached),
            "hero",
            tokens,
            None,
        );
        EuvMarkdownImage::apply_loaded_image_result(
            tree,
            ctx_miss_r,
            (detached, portal),
            "hero",
            tokens,
            None,
        );
    };
    scene.with_write(apply_all, ());
    EuvOverlayStack::dismiss_all();
    ReactiveRuntime::reset();
}

#[test]
fn markdown_inline_code_symmetric_margins_and_eva_bold_tokens_align() {
    ReactiveRuntime::reset();
    let light_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Light);
    let dark_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Dark);
    for eva in [light_eva, dark_eva] {
        assert_eq!(
            eva.token_style(CodeTokenKind::Constant),
            (eva.get_number(), FontWeight::Normal)
        );
        assert_eq!(
            eva.token_style(CodeTokenKind::AssignOperator),
            (eva.get_operator(), FontWeight::Normal)
        );
    }
    let attr_spans: Vec<CodeSpan> = tokenize_code_line("#[derive(Debug)]", "rust");
    assert!(
        attr_spans.iter().any(|sp: &CodeSpan| {
            sp.get_text() == "derive" && sp.get_kind() == CodeTokenKind::Macro
        }),
        "Rust attribute macro identifier must resolve to Macro bold token: {attr_spans:?}"
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(640, 240)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("inline code spacing app");
    let root_id: NodeId = app.mount(move || {
        EuvMarkdown::new(
            "已加载 `rust-standards`、`euv` 与 `unit-testing-standards` 规范。".to_string(),
            tokens,
        )
        .mount()
    });
    let _: FrameStats = app.step_frame().expect("inline code frame");
    let pill_margins: Vec<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(f32, f32)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::View)
                        && node.style_ref().get_paint().get_border().get_width() > 0.0
                        && node.style_ref().get_layout().get_margin().get_left() > 0.0
                    {
                        let m: Edges = node.style_ref().get_layout().get_margin();
                        out.push((m.get_left(), m.get_right()));
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            out
        },
        Vec::new(),
    );
    assert_eq!(
        pill_margins.len(),
        3,
        "expected 3 inline code pills, got {pill_margins:?}"
    );
    for (left, right) in pill_margins {
        assert!((left - 3.0).abs() < 0.01 && (right - 3.0).abs() < 0.01);
    }
    ReactiveRuntime::reset();
}

#[test]
fn round4_markdown_heading_code_highlight_and_kbd_chips_use_symmetric_margins() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(640, 320)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("markdown chip spacing app");
    let root_id: NodeId = app.mount(move || {
        EuvMarkdown::new(
            "## Title `heading_code` End\n\nText ==marked== and <kbd>Cmd</kbd> end.".to_string(),
            tokens,
        )
        .mount()
    });
    let _: FrameStats = app.step_frame().expect("chip spacing frame");
    let chip_margins: Vec<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(f32, f32)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::View)
                        && node.style_ref().get_layout().get_margin().get_left() > 0.0
                        && node.style_ref().get_layout().get_margin().get_right() > 0.0
                    {
                        let m: Edges = node.style_ref().get_layout().get_margin();
                        out.push((m.get_left(), m.get_right()));
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(
        chip_margins.len() >= 3,
        "expected >=3 symmetric inline chips (heading code, highlight, kbd), got {chip_margins:?}"
    );
    for (left, right) in chip_margins {
        assert!((left - 3.0).abs() < 0.01 && (right - 3.0).abs() < 0.01);
    }
    ReactiveRuntime::reset();
}

#[test]
fn markdown_and_streaming_md_preserve_trailing_spaces_on_long_and_cjk_tokens() {
    ReactiveRuntime::reset();
    let samples: [&str; 4] = [
        "Switched permission posture to ",
        "YOLO (Auto-Approve All).",
        "切换权限 到 中文 Test ",
        "            longword            end",
    ];
    for sample in samples {
        let pieces: Vec<String> = split_inline_wrap_pieces(sample);
        assert_eq!(pieces.concat(), sample, "concat mismatch for {sample:?}");
        for piece in pieces.iter() {
            if piece.ends_with(' ') || piece.starts_with(' ') {
                assert_eq!(
                    inline_word_overflow(piece.as_str()),
                    TextOverflow::Clip,
                    "space-bearing piece {piece:?} from {sample:?} must use TextOverflow::Clip"
                );
            }
        }
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(960, 480)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("markdown trailing space app");
    let _: NodeId = app.mount(move || {
        let md_src: String =
            "Switched permission posture to **YOLO (Auto-Approve All)**.\n\n切换权限 到 **YOLO (Auto-Approve All)**。".to_string();
        let stream_sig: Signal<String> = Signal::new(
            "# Switched permission **YOLO (Auto-Approve All)**\n\nSwitched permission posture to **YOLO (Auto-Approve All)**.".to_string(),
        );
        let done_sig: Signal<bool> = Signal::new(true);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { EuvMarkdown::new(md_src, tokens).mount() }
                { EuvStreamingMarkdown::new(stream_sig, done_sig, tokens).mount() }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("markdown trailing space frame");
    let (bad_wrap_spaces, nodes): (Vec<String>, Vec<(String, Rect)>) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Vec<String>, Vec<(String, Rect)>) {
            let mut bad: Vec<String> = Vec::new();
            let mut collected: Vec<(String, Rect)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(txt) = node.get_kind() {
                        let ov: TextOverflow = node.style_ref().get_text().get_overflow();
                        if txt.ends_with(' ') && ov == TextOverflow::Wrap {
                            bad.push(txt.clone());
                        }
                        if let Some(rect) = tree.node_screen_bounds(nid) {
                            collected.push((txt.clone(), rect));
                        }
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            (bad, collected)
        },
        (Vec::new(), Vec::new()),
    );
    assert!(
        bad_wrap_spaces.is_empty(),
        "no wrapped inline text node may end with a space: {bad_wrap_spaces:?}"
    );
    let perm_rects: Vec<Rect> = nodes
        .iter()
        .filter(|(t, _): &&(String, Rect)| t == "permission")
        .map(|(_, r): &(String, Rect)| *r)
        .collect();
    let posture_rects: Vec<Rect> = nodes
        .iter()
        .filter(|(t, _): &&(String, Rect)| t.starts_with("posture"))
        .map(|(_, r): &(String, Rect)| *r)
        .collect();
    let auto_rects: Vec<Rect> = nodes
        .iter()
        .filter(|(t, _): &&(String, Rect)| t == "(Auto-Approve")
        .map(|(_, r): &(String, Rect)| *r)
        .collect();
    let all_rects: Vec<Rect> = nodes
        .iter()
        .filter(|(t, _): &&(String, Rect)| t.starts_with("All)"))
        .map(|(_, r): &(String, Rect)| *r)
        .collect();
    assert!(!perm_rects.is_empty() && !posture_rects.is_empty());
    assert!(!auto_rects.is_empty() && !all_rects.is_empty());
    for pr in posture_rects.iter() {
        let same_row_perm: Option<&Rect> = perm_rects
            .iter()
            .find(|r: &&Rect| (r.get_y() - pr.get_y()).abs() <= 4.0);
        let perm_r: &Rect = same_row_perm.expect("matching permission span on same row");
        assert!(
            pr.get_x() - perm_r.right() >= 1.5,
            "missing visual space between permission and posture: perm={perm_r:?} posture={pr:?}"
        );
    }
    for ar in all_rects.iter() {
        let same_row_auto: Option<&Rect> = auto_rects
            .iter()
            .find(|r: &&Rect| (r.get_y() - ar.get_y()).abs() <= 4.0);
        let auto_r: &Rect = same_row_auto.expect("matching (Auto-Approve span on same row");
        assert!(
            ar.get_x() - auto_r.right() >= 1.5,
            "missing visual space between (Auto-Approve and All): auto={auto_r:?} all={ar:?}"
        );
    }
    ReactiveRuntime::reset();
}

#[test]
fn virtualized_code_block_five_thousand_lines_checkpoint_parity_and_fast_mount() {
    ReactiveRuntime::reset();
    let mut big_code: String = String::with_capacity(220_000);
    for idx in 0..5_000_usize {
        if idx == 62 || idx == 126 || idx == 254 || idx == 4_094 {
            big_code.push_str("/* block comment start across 64-line checkpoint boundary\r\n");
        } else if idx == 66 || idx == 130 || idx == 258 || idx == 4_098 {
            big_code.push_str("\t// 中文注释 end of multi-line block comment */\r\n");
        } else if idx == 190 {
            big_code.push_str("let raw_s: &str = r#\"multi-line raw string\n");
        } else if idx == 194 {
            big_code.push_str("closing raw string\"#;\n");
        } else if idx == 10 {
            big_code.push_str("\tlet tabbed_val: usize = 42;\n");
        } else if idx == 11 {
            big_code.push('\n');
        } else {
            big_code.push_str("pub fn compute_step_");
            big_code.push_str(&idx.to_string());
            big_code.push_str("(acc: usize) -> usize { acc.wrapping_add(1) }\n");
        }
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let block: EuvCodeBlock = EuvCodeBlock::new(big_code.clone(), tokens)
        .language("rust")
        .size_mode(EuvCodeBlockSizeMode::Fixed)
        .max_height(360.0);
    let auto_block: EuvCodeBlock = EuvCodeBlock::new(big_code.clone(), tokens).fill_height(true);
    let auto_idx: CodeBlockVirtualIndex = auto_block.build_virtual_index();
    assert_eq!(auto_idx.line_count(), 5_000);
    assert!(auto_idx.max_cols() >= 40);
    assert_eq!(auto_idx.line_text(99_999), "");
    assert!(auto_idx.tokenize_window(10, 5).is_empty());
    assert_eq!(auto_idx.tokenize_window(0, 8).len(), 8);
    assert_eq!(auto_idx.visible_range(0.0, 360.0, 0.0), (0, 366));
    assert_eq!(auto_idx.visible_range(0.0, 0.0, 22.0), (0, 42));
    let scrolled_range: (usize, usize) = auto_idx.visible_range(12_000.0, 360.0, 22.0);
    assert!(scrolled_range.0 > 400 && scrolled_range.1 > scrolled_range.0);

    let index: CodeBlockVirtualIndex = block.build_virtual_index();
    assert_eq!(index.line_count(), 5_000);
    assert_eq!(index.checkpoint_count(), 1);

    let mut seq_state: CodeTokenizerState = CodeTokenizerState::default();
    let sample_lines: [usize; 14] = [
        0, 62, 63, 64, 65, 67, 127, 128, 129, 192, 195, 256, 4_096, 4_999,
    ];
    let mut expected_states: Vec<(usize, CodeTokenizerState)> = Vec::new();
    for row_i in 0..index.line_count() {
        if sample_lines.contains(&row_i) {
            expected_states.push((row_i, seq_state));
        }
        let raw_line: &str = index.line_text(row_i);
        let trimmed: &str = raw_line.trim_start_matches([' ', '\t']);
        if !trimmed.is_empty() && trimmed.len() <= 2_048 {
            let _: Vec<CodeSpan> =
                tokenize_code_line_stateful(trimmed, CodeLang::Rust, &mut seq_state);
        }
    }
    for (row_i, expected_st) in expected_states.into_iter() {
        let actual_st: CodeTokenizerState = index.state_at_line(row_i);
        assert_eq!(
            actual_st, expected_st,
            "checkpoint tokenizer state mismatch at line {row_i}"
        );
    }
    assert!(index.checkpoint_count() >= 64);

    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let block_root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let fill_root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let slot_c: Rc<Cell<NodeId>> = Rc::clone(&block_root_slot);
    let fill_c: Rc<Cell<NodeId>> = Rc::clone(&fill_root_slot);
    let no_gutter_index: Rc<CodeBlockVirtualIndex> = Rc::new(index.clone());
    let mount_t0: Instant = Instant::now();
    let _: NodeId = app.mount(move || {
        let mounted: NodeId = block.mount();
        let fill_mounted: NodeId = auto_block.mount();
        slot_c.set(mounted);
        fill_c.set(fill_mounted);
        let ctx: Context = Context::current();
        let eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Dark);
        let no_gutter_scroll: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let (eg, ec): (Vec<NodeId>, Vec<NodeId>) = build_code_virtual_window_in_tree(
                    tree,
                    &no_gutter_index,
                    eva,
                    (false, 13.0, 8, 4),
                );
                assert!(eg.is_empty() && ec.is_empty());
                let sv: NodeId = tree.create_scroll_view(Style::default());
                let (br, _, _): (NodeId, NodeId, NodeId) =
                    mount_code_virtual_body_with_find_in_tree(
                        tree,
                        &ctx,
                        sv,
                        Rc::clone(&no_gutter_index),
                        eva,
                        (0.0, false, TextSelectMode::None, true, 13.0, 320.0),
                        None,
                    );
                tree.append_child(sv, br);
                sv
            },
            NodeId::default(),
        );
        let col_st: Style = style! {
            Width::Size(Length::Number(920.0))
            Height::Size(Length::Number(600.0))
        };
        view! {
            column {
                style: col_st
                { mounted }
                { fill_mounted }
                { no_gutter_scroll }
            }
        }
    });
    let mount_elapsed_ms: u128 = mount_t0.elapsed().as_millis();
    let mount_budget_ms: u128 = if var("LLVM_PROFILE_FILE").is_ok() {
        2_000
    } else {
        500
    };
    assert!(
        mount_elapsed_ms < mount_budget_ms,
        "virtualized 5,000-line EuvCodeBlock mount took unexpectedly long: {mount_elapsed_ms}ms (budget={mount_budget_ms}ms)"
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (alive_count, scroll_handlers): (usize, Vec<(NodeId, EventHandler)>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut count: usize = 0;
                let mut handlers: Vec<(NodeId, EventHandler)> = Vec::new();
                let scroll_kind: EventKind = EventKind::Scroll(Point::new(0.0, 120.0));
                let mut stack: Vec<NodeId> = vec![block_root_slot.get()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid)
                        && node.get_alive()
                    {
                        count += 1;
                        if let Some(handler) = node.get_handlers().handler_for(&scroll_kind) {
                            handlers.push((nid, handler));
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                if let Some(fill_root) = tree.get_node(fill_root_slot.get())
                    && fill_root.get_alive()
                {
                    let mut fstack: Vec<NodeId> = vec![fill_root_slot.get()];
                    while let Some(nid) = fstack.pop() {
                        if let Some(node) = tree.get_node(nid)
                            && node.get_alive()
                        {
                            if let Some(handler) = node.get_handlers().handler_for(&scroll_kind) {
                                handlers.push((nid, handler));
                            }
                            fstack.extend(tree.children_iter(nid));
                        }
                    }
                }
                (count, handlers)
            },
            (0, Vec::new()),
        );
    assert!(
        alive_count > 10 && alive_count < 1_500,
        "virtualized 5,000-line EuvCodeBlock must bound mounted nodes to viewport window, got {alive_count}"
    );
    assert!(!scroll_handlers.is_empty());
    for (sv_id, handler) in scroll_handlers.into_iter() {
        let ev: Event = Event::new(sv_id, EventKind::Scroll(Point::new(0.0, 120.0)));
        if let Ok(mut guard) = handler.try_borrow_mut() {
            (guard)(&ev);
        }
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(sv_id, Point::new(0.0, 14_000.0));
            },
            (),
        );
        if let Ok(mut guard) = handler.try_borrow_mut() {
            (guard)(&ev);
        }
    }
    let _: FrameStats = app.step_frame().unwrap();
    ReactiveRuntime::reset();
}

#[test]
fn code_block_virtual_scroll_hysteresis_overlap_reuse_and_virtual_fullscreen_toggle_reuse() {
    reset_fullscreen_state();
    EuvOverlayStack::dismiss_all();
    let mut big_code: String = String::with_capacity(2_500 * 48);
    for idx in 0..2_500usize {
        big_code.push_str("pub fn perf_line_");
        big_code.push_str(idx.to_string().as_str());
        big_code.push_str("(v: f32) -> f32 { v * 2.0 + 1.0 }\n");
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 680).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_slot_c: Rc<Cell<NodeId>> = Rc::clone(&root_slot);
    let _: NodeId = app.mount(move || {
        let mounted: NodeId = EuvCodeBlock::new(big_code, tokens)
            .language("rust")
            .line_numbers(true)
            .size_mode(EuvCodeBlockSizeMode::Fixed)
            .max_height(360.0)
            .mount();
        root_slot_c.set(mounted);
        mounted
    });
    let _: FrameStats = app.step_frame().expect("init frame");

    let (scroll_sv, scroll_handler, win_host, initial_rows): (
        NodeId,
        EventHandler,
        NodeId,
        Vec<NodeId>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scroll_kind: EventKind = EventKind::Scroll(Point::new(0.0, 20.0));
            let mut stack: Vec<NodeId> = vec![root_slot.get()];
            let mut found_sv: NodeId = NodeId::default();
            let mut found_handler: Option<EventHandler> = None;
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid)
                    && node.get_alive()
                {
                    if found_handler.is_none()
                        && let Some(h) = node.get_handlers().handler_for(&scroll_kind)
                    {
                        found_sv = nid;
                        found_handler = Some(h);
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            let mut host_id: NodeId = NodeId::default();
            let mut rows: Vec<NodeId> = Vec::new();
            let mut hstack: Vec<NodeId> = vec![found_sv];
            while let Some(nid) = hstack.pop() {
                let kids: Vec<NodeId> = tree.children_iter(nid).collect();
                if kids.len() >= 20 {
                    host_id = nid;
                    rows = kids;
                    break;
                }
                hstack.extend(kids);
            }
            (
                found_sv,
                found_handler.expect("virtual scroll handler"),
                host_id,
                rows,
            )
        },
        (
            NodeId::default(),
            Rc::new(RefCell::new(|_: &Event| {})),
            NodeId::default(),
            Vec::new(),
        ),
    );
    assert_ne!(scroll_sv, NodeId::default());
    assert_ne!(win_host, NodeId::default());
    assert!(initial_rows.len() >= 20 && initial_rows.len() < 120);

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_sv, Point::new(0.0, 60.0));
        },
        (),
    );
    let ev_small: Event = Event::new(scroll_sv, EventKind::Scroll(Point::new(0.0, 60.0)));
    if let Ok(mut guard) = scroll_handler.try_borrow_mut() {
        (guard)(&ev_small);
    }
    let rows_after_small: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_iter(win_host).collect(),
        Vec::new(),
    );
    assert_eq!(
        rows_after_small, initial_rows,
        "intra-overscan scroll must preserve all mounted row NodeIds without rebuilding"
    );

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_sv, Point::new(0.0, 260.0));
        },
        (),
    );
    let ev_shift: Event = Event::new(scroll_sv, EventKind::Scroll(Point::new(0.0, 260.0)));
    if let Ok(mut guard) = scroll_handler.try_borrow_mut() {
        (guard)(&ev_shift);
    }
    let rows_after_shift: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_iter(win_host).collect(),
        Vec::new(),
    );
    let reused_count: usize = rows_after_shift
        .iter()
        .filter(|id: &&NodeId| initial_rows.contains(id))
        .count();
    assert!(
        reused_count >= 10 && rows_after_shift != initial_rows,
        "overlapping virtual scroll shift must recycle existing row NodeIds, reused={reused_count}"
    );

    let fs_pt: Point =
        find_a11y_center_in_app(&app, A11yRole::Button, CODE_BUTTON_FULLSCREEN).expect("fs btn");
    let open_t0: Instant = Instant::now();
    click_in_app(&mut app, fs_pt);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fs enter");
    }
    let open_ms: u128 = open_t0.elapsed().as_millis();
    assert!(is_fullscreen_active());
    let open_budget_ms: u128 = if var("LLVM_PROFILE_FILE").is_ok() {
        2_500
    } else {
        500
    };
    assert!(
        open_ms < open_budget_ms,
        "virtualized fullscreen enter for 2,500-line block took {open_ms}ms (budget={open_budget_ms}ms)"
    );

    let (portal_id, first_modal_card, portal_subtree_nodes): (NodeId, NodeId, usize) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut found_portal: NodeId = NodeId::default();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if node.get_alive()
                        && matches!(node.get_kind(), NodeKind::Portal)
                        && node.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                        && node.style_ref().get_layout().get_display() == Display::Flex
                    {
                        found_portal = NodeId::new(idx as u32, node.get_generation());
                        break;
                    }
                }
                let card: NodeId = tree.first_child(found_portal).unwrap_or_default();
                let mut count: usize = 0;
                let mut stack: Vec<NodeId> = vec![found_portal];
                while let Some(nid) = stack.pop() {
                    if let Some(n) = tree.get_node(nid)
                        && n.get_alive()
                    {
                        count += 1;
                        stack.extend(tree.children_iter(nid));
                    }
                }
                (found_portal, card, count)
            },
            (NodeId::default(), NodeId::default(), 0),
        );
    assert_ne!(portal_id, NodeId::default());
    assert_ne!(first_modal_card, NodeId::default());
    assert!(
        portal_subtree_nodes < 1_800,
        "fullscreen 2,500-line code block must stay virtualized, got {portal_subtree_nodes} nodes"
    );

    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fs exit");
    }
    assert!(!is_fullscreen_active());

    click_in_app(&mut app, fs_pt);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("fs reopen");
    }
    assert!(is_fullscreen_active());
    let second_modal_card: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(portal_id).unwrap_or_default(),
        NodeId::default(),
    );
    assert_eq!(
        second_modal_card, first_modal_card,
        "re-opening fullscreen under unchanged theme must reuse warm modal card NodeId"
    );
    reset_fullscreen_state();
    ReactiveRuntime::reset();
}

#[test]
fn code_block_default_non_fullscreen_2d_scroll_preview_and_virtualization() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut lines: Vec<String> = Vec::with_capacity(180);
    for idx in 0..180_usize {
        lines.push(format!(
            "pub fn compute_non_fullscreen_2d_scroll_row_{idx:03}(alpha_input: f32, beta_input: f32, gamma_input: f32, delta_input: f32) -> f32 {{ alpha_input + beta_input + gamma_input + delta_input + {idx}.0 }}"
        ));
    }
    let tall_wide_code: String = lines.join("\n");
    let short_code: String = "let answer: usize = 42;\nprintln!(\"{answer}\");".to_string();
    let mut html_preview_src: String = String::from("<html><body><table><tr>");
    for col in 0..8_usize {
        html_preview_src.push_str(&format!("<th>ColumnHeaderLong_{col:02}</th>"));
    }
    html_preview_src.push_str("</tr>");
    for row in 0..24_usize {
        html_preview_src.push_str("<tr>");
        for col in 0..8_usize {
            html_preview_src.push_str(&format!("<td>Row{row:02}_CellVal_{col:02}</td>"));
        }
        html_preview_src.push_str("</tr>");
    }
    html_preview_src.push_str("</table></body></html>");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(420, 760).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let def_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let short_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let custom_mh_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let preview_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let unbounded_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let def_c: Rc<Cell<NodeId>> = Rc::clone(&def_slot);
    let short_c: Rc<Cell<NodeId>> = Rc::clone(&short_slot);
    let custom_mh_c: Rc<Cell<NodeId>> = Rc::clone(&custom_mh_slot);
    let preview_c: Rc<Cell<NodeId>> = Rc::clone(&preview_slot);
    let unbounded_c: Rc<Cell<NodeId>> = Rc::clone(&unbounded_slot);
    let tall_clone: String = tall_wide_code.clone();
    let tall_unbounded: String = tall_wide_code.clone();
    let _: NodeId = app.mount(move || {
        let def_cb: NodeId = EuvCodeBlock::new(tall_wide_code, tokens)
            .language("rust")
            .line_numbers(true)
            .mount();
        let short_cb: NodeId = EuvCodeBlock::new(short_code, tokens)
            .language("rust")
            .line_numbers(true)
            .mount();
        let custom_mh_cb: NodeId = EuvCodeBlock::new(tall_clone, tokens)
            .language("rust")
            .line_numbers(true)
            .max_height(180.0)
            .mount();
        let preview_cb: NodeId = EuvCodeBlock::new(html_preview_src, tokens)
            .language("html")
            .default_preview(true)
            .max_height(200.0)
            .mount();
        let unbounded_cb: NodeId = EuvCodeBlock::new(tall_unbounded, tokens)
            .language("rust")
            .line_numbers(true)
            .size_mode(EuvCodeBlockSizeMode::AutoExpandHeight)
            .mount();
        def_c.set(def_cb);
        short_c.set(short_cb);
        custom_mh_c.set(custom_mh_cb);
        preview_c.set(preview_cb);
        unbounded_c.set(unbounded_cb);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(400.0))
            Height::Size(Length::Number(740.0))
            Space::Gap(Length::Number(12.0))
            Space::Padding(Edges::all(8.0))
        };
        view! {
            scroll {
                style: root_st
                { def_cb }
                { short_cb }
                { custom_mh_cb }
                { preview_cb }
                { unbounded_cb }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("initial frame");
    fn collect_visible_scrolls(host: &App, root_id: NodeId) -> (f32, usize, Vec<NodeId>) {
        host.get_scene().with_read(
            |tree: &SceneTree| {
                let root_h: f32 = tree
                    .get_node(root_id)
                    .expect("root")
                    .get_layout_box()
                    .get_bounds()
                    .get_height();
                let mut scrolls: Vec<NodeId> = Vec::new();
                let mut alive_nodes: usize = 0;
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive()
                            || matches!(node.get_kind(), NodeKind::Portal)
                            || node.style_ref().get_layout().get_display() == Display::None
                        {
                            continue;
                        }
                        alive_nodes += 1;
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            scrolls.push(nid);
                        }
                        for ch in tree.children_iter(nid).rev() {
                            stack.push(ch);
                        }
                    }
                }
                (root_h, alive_nodes, scrolls)
            },
            (0.0, 0, Vec::new()),
        )
    }
    fn measure_scroll_extents(host: &App, scrolls: &[NodeId]) -> (f32, f32, Point) {
        host.get_scene().with_read(
            |tree: &SceneTree| {
                let outer_sb: Rect = scrolls
                    .first()
                    .and_then(|sid: &NodeId| tree.node_screen_bounds(*sid))
                    .unwrap_or_default();
                let mut max_x: f32 = 0.0;
                let mut max_y: f32 = 0.0;
                let mut hit_pt: Point = Point::default();
                for &sid in scrolls.iter() {
                    let lb: LayoutBox = tree.get_node(sid).expect("scroll").get_layout_box();
                    let cur_mx: f32 = (lb.get_content_size().get_width()
                        - lb.get_content_bounds().get_width())
                    .max(0.0);
                    let cur_my: f32 = (lb.get_content_size().get_height()
                        - lb.get_content_bounds().get_height())
                    .max(0.0);
                    if cur_mx > max_x {
                        max_x = cur_mx;
                        if let Some(sb) = tree.node_screen_bounds(sid) {
                            let vis_r: f32 = sb.right().min(outer_sb.right() - 4.0).min(410.0);
                            let vis_b: f32 = sb.bottom().min(outer_sb.bottom() - 4.0).min(750.0);
                            hit_pt =
                                Point::new((sb.get_x() + vis_r) * 0.5, (sb.get_y() + vis_b) * 0.5);
                        }
                    }
                    max_y = max_y.max(cur_my);
                }
                if hit_pt == Point::default()
                    && let Some(&first_s) = scrolls.first()
                    && let Some(sb) = tree.node_screen_bounds(first_s)
                {
                    hit_pt = Point::new(
                        sb.get_x() + sb.get_width() * 0.5,
                        sb.get_y() + sb.get_height() * 0.5,
                    );
                }
                (max_x, max_y, hit_pt)
            },
            (0.0, 0.0, Point::default()),
        )
    }
    let (def_h, def_nodes, def_scrolls): (f32, usize, Vec<NodeId>) =
        collect_visible_scrolls(&app, def_slot.get());
    let (def_mx, def_my, def_pt): (f32, f32, Point) =
        measure_scroll_extents(&app, def_scrolls.as_slice());
    assert!(
        def_h <= 430.0,
        "default EuvCodeBlock must bound height to CODE_DEFAULT_MAX_HEIGHT + header, got {def_h}"
    );
    assert!(
        def_mx > 100.0 && def_my > 100.0,
        "default tall+wide EuvCodeBlock must support 2D scroll: max_x={def_mx}, max_y={def_my}"
    );
    assert!(
        def_nodes < 1_200,
        "default 180-line EuvCodeBlock must activate virtualization, got {def_nodes} nodes"
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(def_pt.get_x(), def_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(80.0, 0.0)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 90.0)));
    let _: FrameStats = app.step_frame().expect("scrolled frame");
    let (moved_x, moved_y): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut sx: f32 = 0.0;
            let mut sy: f32 = 0.0;
            for &sid in def_scrolls.iter() {
                let off: Point = tree
                    .get_node(sid)
                    .expect("sv")
                    .get_layout_box()
                    .get_scroll_offset();
                sx = sx.max(off.get_x());
                sy = sy.max(off.get_y());
            }
            (sx, sy)
        },
        (0.0, 0.0),
    );
    assert!(
        moved_x > 30.0 && moved_y > 30.0,
        "default EuvCodeBlock must move on both X and Y wheel scroll: moved_x={moved_x}, moved_y={moved_y}"
    );
    let (short_h, _, short_scrolls): (f32, usize, Vec<NodeId>) =
        collect_visible_scrolls(&app, short_slot.get());
    let (_, short_my, _): (f32, f32, Point) =
        measure_scroll_extents(&app, short_scrolls.as_slice());
    assert!(
        short_h < 140.0 && short_my <= 0.5,
        "short default EuvCodeBlock must shrink-wrap with zero excessive trailing space: h={short_h}, my={short_my}"
    );
    let (mh_h, _, mh_scrolls): (f32, usize, Vec<NodeId>) =
        collect_visible_scrolls(&app, custom_mh_slot.get());
    let (mh_mx, mh_my, _): (f32, f32, Point) = measure_scroll_extents(&app, mh_scrolls.as_slice());
    assert!(
        mh_h <= 250.0 && mh_mx > 100.0 && mh_my > 100.0,
        "EuvCodeBlock::max_height(180.0) without size_mode(Fixed) must constrain height: h={mh_h}, mx={mh_mx}, my={mh_my}"
    );
    let (prev_h, _, prev_scrolls): (f32, usize, Vec<NodeId>) =
        collect_visible_scrolls(&app, preview_slot.get());
    let (prev_mx, prev_my, _): (f32, f32, Point) =
        measure_scroll_extents(&app, prev_scrolls.as_slice());
    assert!(
        prev_h <= 280.0 && prev_mx > 40.0 && prev_my > 40.0,
        "EuvCodeBlock preview mode must support 2D scrolling: h={prev_h}, mx={prev_mx}, my={prev_my}"
    );
    let (unb_h, unb_nodes, unb_scrolls): (f32, usize, Vec<NodeId>) =
        collect_visible_scrolls(&app, unbounded_slot.get());
    let (_, unb_my, _): (f32, f32, Point) = measure_scroll_extents(&app, unb_scrolls.as_slice());
    assert!(
        unb_h > 1000.0 && unb_my <= 0.5,
        "AutoExpandHeight must remain unbounded vertically: h={unb_h}, my={unb_my}"
    );
    assert!(
        def_nodes * 3 < unb_nodes,
        "virtualized default EuvCodeBlock must mount far fewer nodes than unbounded block: def={def_nodes}, unb={unb_nodes}"
    );
    ReactiveRuntime::reset();
}

#[test]
fn markdown_table_and_math_non_fullscreen_2d_scroll() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let headers: Vec<String> = (1..=8_usize)
        .map(|col: usize| format!("HeaderColumn_{col:02}"))
        .collect();
    let rows: Vec<Vec<String>> = (1..=24_usize)
        .map(|row: usize| {
            (1..=8_usize)
                .map(|col: usize| format!("TableCell_{row:02}_{col:02}_LongValue"))
                .collect()
        })
        .collect();
    let math_expr: String = (1..=20_usize)
        .map(|idx: usize| {
            format!(
                "\\alpha_{idx} + \\beta_{idx} + \\gamma_{idx} + \\delta_{idx} + \\epsilon_{idx} + \\zeta_{idx} = \\sum_{{k=1}}^{{{idx}}} x_k^2 + y_k^2 + z_k^2"
            )
        })
        .collect::<Vec<String>>()
        .join("\n");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 860).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let tbl_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let math_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tbl_c: Rc<Cell<NodeId>> = Rc::clone(&tbl_slot);
    let math_c: Rc<Cell<NodeId>> = Rc::clone(&math_slot);
    let _: NodeId = app.mount(move || {
        let tbl: NodeId =
            EuvMarkdownTable::new(headers, vec![EuvMarkdownAlign::Left; 8], rows, tokens).mount();
        let math: NodeId = EuvMarkdownMath::new(math_expr, tokens).mount();
        tbl_c.set(tbl);
        math_c.set(math);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(380.0))
            Height::Size(Length::Number(840.0))
            Space::Gap(Length::Number(12.0))
            Space::Padding(Edges::all(8.0))
        };
        view! {
            scroll {
                style: root_st
                { tbl }
                { math }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame");
    let wid: WindowId = app.get_window_state().get_id();
    for (name, root_id) in [
        ("EuvMarkdownTable", tbl_slot.get()),
        ("EuvMarkdownMath", math_slot.get()),
    ] {
        let (sv_id, max_x, max_y, hit_pt): (NodeId, f32, f32, Point) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive() || matches!(node.get_kind(), NodeKind::Portal) {
                            continue;
                        }
                        if matches!(node.get_kind(), NodeKind::ScrollView) {
                            let lb: LayoutBox = node.get_layout_box();
                            let mx: f32 = (lb.get_content_size().get_width()
                                - lb.get_content_bounds().get_width())
                            .max(0.0);
                            let my: f32 = (lb.get_content_size().get_height()
                                - lb.get_content_bounds().get_height())
                            .max(0.0);
                            let sb: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                            return (
                                nid,
                                mx,
                                my,
                                Point::new(
                                    sb.get_x() + sb.get_width() * 0.5,
                                    sb.get_y() + sb.get_height() * 0.5,
                                ),
                            );
                        }
                        for ch in tree.children_iter(nid).rev() {
                            stack.push(ch);
                        }
                    }
                }
                (NodeId::default(), 0.0, 0.0, Point::default())
            },
            (NodeId::default(), 0.0, 0.0, Point::default()),
        );
        assert_ne!(sv_id, NodeId::default(), "{name} must contain a ScrollView");
        assert!(
            max_x > 40.0 && max_y > 40.0,
            "{name} must support non-fullscreen 2D scroll: max_x={max_x}, max_y={max_y}"
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(hit_pt.get_x(), hit_pt.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 60.0)));
        let _: FrameStats = app.step_frame().expect("scroll frame");
        let off: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(sv_id)
                    .expect("sv")
                    .get_layout_box()
                    .get_scroll_offset()
            },
            Point::default(),
        );
        assert!(
            off.get_x() > 20.0 && off.get_y() > 20.0,
            "{name} wheel scroll must move both X and Y: off={off:?}"
        );
    }
    ReactiveRuntime::reset();
}
