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
