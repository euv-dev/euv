use super::*;

fn collect_html_preview_texts(tree: &SceneTree, id: NodeId, out: &mut Vec<String>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push(txt.clone());
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_html_preview_texts(tree, child, out);
    }
}

fn collect_html_preview_text_rects(tree: &SceneTree, id: NodeId, out: &mut Vec<(String, Rect)>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        let bounds: Rect = node.get_layout_box().get_bounds();
        out.push((txt.clone(), bounds));
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_html_preview_text_rects(tree, child, out);
    }
}

fn collect_html_preview_styles(tree: &SceneTree, id: NodeId, out: &mut Vec<(String, Style)>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push((txt.clone(), node.get_style()));
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_html_preview_styles(tree, child, out);
    }
}

fn mount_and_step_html(html: &str, mode: ThemeMode, width: u32, height: u32) -> (App, NodeId) {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
    let owned_html: String = html.to_string();
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(width, height).clone());
    let mut app: App = App::headless(cfg).expect("headless app");
    let root: NodeId = app.mount(move || {
        let ctx: Context = current_context();
        crate::component::render_html_preview(&ctx, owned_html.as_str(), tokens)
    });
    let _: FrameStats = app.step_frame().expect("step frame");
    (app, root)
}

#[test]
fn html_preview_renders_headings_lists_tables_links_forms_and_images_without_overlap() {
    let sample_html: &str = concat!(
        "<!DOCTYPE html><html lang=\"en\">",
        "<head><title>Hidden Doc Title</title></head>",
        "<body>",
        "<h1>Euv Native Preview</h1>",
        "<h2>Mixed 中文 &amp; English Section</h2>",
        "<p>Supports <strong>bold</strong>, <em>italic</em>, <u>underline</u>, ",
        "<del>strike</del>, <code>let x = 1;</code>, and ",
        "<a href=\"https://euv.dev\">Official Docs</a>.<br/>Second line text.</p>",
        "<ul><li>Alpha item</li><li>Beta item</li></ul>",
        "<ol><li>Step one</li><li>Step two</li></ol>",
        "<blockquote><p>Zero WebView native rendering.</p></blockquote>",
        "<pre><code>fn main() {\n    println!(\"hi\");\n}</code></pre>",
        "<hr/>",
        "<table><thead><tr><th>Component</th><th>Status</th></tr></thead>",
        "<tbody><tr><td>Markdown</td><td>Ready</td></tr>",
        "<tr><td>HTML Preview</td><td>Native</td></tr></tbody></table>",
        "<div><button>Run Demo</button><input type=\"text\" placeholder=\"Search...\" />",
        "<input type=\"checkbox\" checked />",
        "<img src=\"/assets/hero.png\" alt=\"Hero Banner\" /></div>",
        "</body></html>"
    );
    let (app, root): (App, NodeId) = mount_and_step_html(sample_html, ThemeMode::Light, 840, 960);
    let mut texts: Vec<String> = Vec::new();
    let mut rects: Vec<(String, Rect)> = Vec::new();
    let mut styles: Vec<(String, Style)> = Vec::new();
    app.get_context().get_scene().with_read(
        |tree: &SceneTree| {
            collect_html_preview_texts(tree, root, &mut texts);
            collect_html_preview_text_rects(tree, root, &mut rects);
            collect_html_preview_styles(tree, root, &mut styles);
        },
        (),
    );
    let joined: String = texts.join("\n");
    assert!(joined.contains("Euv Native Preview"));
    assert!(joined.contains("Mixed 中文 & English Section"));
    assert!(joined.contains("bold"));
    assert!(joined.contains("italic"));
    assert!(joined.contains("underline"));
    assert!(joined.contains("strike"));
    assert!(joined.contains("let x = 1;"));
    assert!(joined.contains("Official Docs"));
    assert!(joined.contains("Second line text."));
    assert!(joined.contains("\u{2022}"));
    assert!(joined.contains("Alpha item"));
    assert!(joined.contains("1."));
    assert!(joined.contains("Step one"));
    assert!(joined.contains("Zero WebView native rendering."));
    assert!(joined.contains("println!(\"hi\");"));
    assert!(joined.contains("Component"));
    assert!(joined.contains("HTML Preview"));
    assert!(joined.contains("Run Demo"));
    assert!(joined.contains("Search..."));
    assert!(joined.contains("[x] Checkbox"));
    assert!(joined.contains("[IMG] Hero Banner"));
    assert!(!joined.contains("Hidden Doc Title"));
    assert!(styles.iter().any(|(txt, st): &(String, Style)| {
        txt.contains("Euv Native Preview") && st.get_text().get_font_size() >= 22.0
    }));
    assert!(styles.iter().any(|(txt, st): &(String, Style)| {
        txt == "bold" && st.get_text().get_weight() == FontWeight::Bold
    }));
    assert!(
        styles
            .iter()
            .any(|(txt, st): &(String, Style)| { txt == "italic" && st.get_text().get_italic() })
    );
    assert!(styles.iter().any(|(txt, st): &(String, Style)| {
        txt == "Official Docs" && st.get_text().get_underline()
    }));
    assert!(styles.iter().any(|(txt, st): &(String, Style)| {
        txt == "strike" && st.get_text().get_strikethrough()
    }));
    for idx_a in 0..rects.len() {
        for idx_b in (idx_a + 1)..rects.len() {
            let (txt_a, rect_a): &(String, Rect) = &rects[idx_a];
            let (txt_b, rect_b): &(String, Rect) = &rects[idx_b];
            let ix0: f32 = rect_a.get_x().max(rect_b.get_x());
            let iy0: f32 = rect_a.get_y().max(rect_b.get_y());
            let ix1: f32 =
                (rect_a.get_x() + rect_a.get_width()).min(rect_b.get_x() + rect_b.get_width());
            let iy1: f32 =
                (rect_a.get_y() + rect_a.get_height()).min(rect_b.get_y() + rect_b.get_height());
            let overlap_w: f32 = (ix1 - ix0).max(0.0);
            let overlap_h: f32 = (iy1 - iy0).max(0.0);
            assert!(
                overlap_w <= 1.0 || overlap_h <= 1.0,
                "html preview text overlap detected between `{txt_a}` ({rect_a:?}) and `{txt_b}` ({rect_b:?})"
            );
        }
    }
}

#[test]
fn html_preview_strips_scripts_styles_comments_and_applies_css_rules_and_inline_styles() {
    let styled_html: &str = concat!(
        "<!-- secret comment should not render -->",
        "<style>",
        "/* css comment */",
        ".hero { color: #e11d48; font-size: 22px; font-weight: bold; text-align: center; }",
        "#banner { background-color: rgb(15, 23, 42); padding: 12px 16px; border-radius: 10px; }",
        ".hidden-box { display: none; }",
        "</style>",
        "<script>window.alert('SHOULD_NOT_APPEAR'); const x = 1 < 2;</script>",
        "<noscript>NOSCRIPT_SHOULD_NOT_APPEAR</noscript>",
        "<div id=\"banner\" style=\"display: flex; gap: 12px;\">",
        "<h2 class=\"hero\">Styled Title</h2>",
        "<p style=\"color: #059669; font-weight: 600;\">Inline Styled Copy</p>",
        "<div class=\"hidden-box\">INVISIBLE_TEXT</div>",
        "</div>"
    );
    let (app, root): (App, NodeId) = mount_and_step_html(styled_html, ThemeMode::Dark, 720, 480);
    let (texts, styles): (Vec<String>, Vec<(String, Style)>) =
        app.get_context().get_scene().with_read(
            |tree: &SceneTree| -> (Vec<String>, Vec<(String, Style)>) {
                let mut t: Vec<String> = Vec::new();
                let mut s: Vec<(String, Style)> = Vec::new();
                collect_html_preview_texts(tree, root, &mut t);
                collect_html_preview_styles(tree, root, &mut s);
                (t, s)
            },
            (Vec::new(), Vec::new()),
        );
    let joined: String = texts.join("\n");
    assert!(joined.contains("Styled Title"));
    assert!(joined.contains("Inline Styled Copy"));
    assert!(!joined.contains("SHOULD_NOT_APPEAR"));
    assert!(!joined.contains("NOSCRIPT_SHOULD_NOT_APPEAR"));
    assert!(!joined.contains("secret comment"));
    assert!(!joined.contains("css comment"));
    assert!(!joined.contains("INVISIBLE_TEXT"));
    assert!(!joined.contains(".hero"));
    assert!(styles.iter().any(|(txt, st): &(String, Style)| {
        txt == "Styled Title"
            && st.get_text().get_color() == Color::rgb(0xE1, 0x1D, 0x48)
            && (st.get_text().get_font_size() - 22.0).abs() < 0.01
            && st.get_text().get_align() == TextAlign::Center
    }));
    assert!(styles.iter().any(|(txt, st): &(String, Style)| {
        txt == "Inline Styled Copy"
            && st.get_text().get_color() == Color::rgb(0x05, 0x96, 0x69)
            && st.get_text().get_weight() == FontWeight::SemiBold
    }));
}

#[test]
fn html_preview_decodes_entities_handles_malformed_and_deeply_nested_html_in_light_and_dark() {
    let mut deep_html: String = String::new();
    for _ in 0..160 {
        deep_html.push_str("<div>");
    }
    deep_html.push_str(
        "<p>Entities: &amp; &lt;tag&gt; &quot;quoted&quot; &#39;ok&#39; &nbsp; &#169; &#x1F680; &mdash; &rarr; &unknown; a < b",
    );
    deep_html
        .push_str("<span>unclosed span <b>unclosed bold</p></div></stray><!-- unclosed comment");
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let (app, root): (App, NodeId) = mount_and_step_html(deep_html.as_str(), mode, 640, 480);
        let texts: Vec<String> = app.get_context().get_scene().with_read(
            |tree: &SceneTree| -> Vec<String> {
                let mut out: Vec<String> = Vec::new();
                collect_html_preview_texts(tree, root, &mut out);
                out
            },
            Vec::new(),
        );
        let joined: String = texts.join(" ");
        assert!(joined.contains("Entities: & <tag> \"quoted\" 'ok'"));
        assert!(joined.contains("\u{00A9}"));
        assert!(joined.contains("\u{1F680}"));
        assert!(joined.contains("\u{2014}"));
        assert!(joined.contains("\u{2192}"));
        assert!(joined.contains("&unknown;"));
        assert!(joined.contains("a < b"));
        assert!(joined.contains("unclosed bold"));
        assert!(!joined.contains("unclosed comment"));
    }
}

#[test]
fn html_preview_covers_all_entities_css_colors_lengths_selectors_and_tokenizer_edges() {
    let named_colors: [&str; 34] = [
        "transparent",
        "white",
        "black",
        "gray",
        "grey",
        "silver",
        "slate",
        "red",
        "crimson",
        "tomato",
        "coral",
        "orange",
        "amber",
        "gold",
        "yellow",
        "lime",
        "green",
        "emerald",
        "olive",
        "teal",
        "cyan",
        "aqua",
        "sky",
        "blue",
        "steelblue",
        "navy",
        "indigo",
        "violet",
        "purple",
        "fuchsia",
        "magenta",
        "pink",
        "maroon",
        "notacolor",
    ];
    let mut swatch_html: String = String::from(
        "<?xml version=\"1.0\"?><head /><head><meta charset=utf-8><style>/* c1 */ } @media screen { .x { color: red; } } * { color: ; unknown: 1; } div.card { padding: 8px; } h3, h4 { text-align: left; } .c3 { color: #f0a; padding: 4px 8px 6px; } .c4 { color: #f0a8; padding: 2px 4px 6px 8px; } .c8 { color: #11223388; padding: 1px 2px 3px 4px 5px; } .badhex { color: #12; background: linear-gradient(90deg, #ff0, teal); } .badbg { background: url(img.png); color: rgb(1, 2); } .rgba1 { color: rgba(10, 20, 30, 0.5); border-radius: 50%; font-size: 1.2rem; } .rgba2 { color: rgba(10, 20, 30, 200); border-radius: 25%; font-size: 1.1em; gap: 0; } .neg { gap: -5px; text-align: justify; display: grid; flex-direction: bogus; font-weight: bogus; }</style></head><body style=\"background: #ffffff; padding: 6px; border-radius: 4px;\">",
    );
    swatch_html.push_str(
        "<div / class='card' data-id=42 disabled><h3 style=\"background: #f1f5f9; padding: 6px; border-radius: 4px; font-weight: normal;\">H3</h3><h4 style=\"font-weight: 500; text-align: right;\">H4</h4><h5 style=\"font-weight: 700;\">H5</h5><h6 style=\"text-align: end;\">H6</h6>",
    );
    swatch_html.push_str(
        "<p style=\"background: #e2e8f0; padding: 6px; border-radius: 6px; text-align: right;\">   <span style=\"background: #fef08a;\">Mark</span> <span style=\"display: none;\">SkipInline</span> &apos;&copy;&reg;&trade;&ndash;&hellip;&larr;&bull;&middot;&times;&deg;&plusmn;&laquo;&raquo; &#0; &#X27; &#999999999; &unclosed   </p>",
    );
    swatch_html.push_str(
        "<div style=\"display: flex; flex-direction: column; gap: 4px;\"><span style=\"display: block;\">BlockSpan</span><div style=\"display: inline;\">InlineDiv</div></div>",
    );
    swatch_html.push_str(
        "<div class=\"c3 c4 c8 badhex badbg rgba1 rgba2 neg\"><p>   </p><p>CssVariants</p></div>",
    );
    for col_name in named_colors.iter() {
        swatch_html.push_str(&format!(
            "<span style=\"color: {col_name};\">{col_name}</span> "
        ));
    }
    swatch_html.push_str("</div></body></ ><style>p { color: blue;");
    let (app, root): (App, NodeId) =
        mount_and_step_html(swatch_html.as_str(), ThemeMode::Light, 760, 640);
    let texts: Vec<String> = app.get_context().get_scene().with_read(
        |tree: &SceneTree| -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            collect_html_preview_texts(tree, root, &mut out);
            out
        },
        Vec::new(),
    );
    let joined: String = texts.join(" ");
    assert!(joined.contains("H3"));
    assert!(joined.contains("H4"));
    assert!(joined.contains("H5"));
    assert!(joined.contains("H6"));
    assert!(joined.contains("Mark"));
    assert!(!joined.contains("SkipInline"));
    assert!(joined.contains("BlockSpan"));
    assert!(joined.contains("InlineDiv"));
    assert!(joined.contains("CssVariants"));
    assert!(joined.contains("\u{00AE}"));
    assert!(joined.contains("\u{2122}"));
    assert!(joined.contains("\u{2013}"));
    assert!(joined.contains("\u{2026}"));
    assert!(joined.contains("\u{2190}"));
    assert!(joined.contains("\u{00D7}"));
    assert!(joined.contains("\u{00B0}"));
    assert!(joined.contains("\u{00B1}"));
    assert!(joined.contains("\u{00AB}"));
    assert!(joined.contains("\u{00BB}"));
    assert!(joined.contains("&#0;"));
    assert!(joined.contains("steelblue"));
}

#[test]
fn html_preview_covers_inputs_images_links_orphan_li_tables_pre_and_node_budget() {
    let edge_html: &str = concat!(
        "<li>Orphan list item</li>",
        "<p><a href=\"https://euv.dev/only-href\"></a><a>   </a>",
        "<img src=\"/static/banner.png\" /><img />",
        "<button></button><button style=\"background: #16a34a;\">CustomBtn</button>",
        "<input type=\"checkbox\" /><input type=\"radio\" checked /><input type=\"radio\" />",
        "<input type=\"submit\" value=\"Send\" /><input type=\"submit\" />",
        "<input type=\"button\" value=\"Act\" /><input type=\"text\" value=\"Filled\" />",
        "<input type=\"email\" /></p>",
        "<pre>First<br/>Second</pre><pre></pre>",
        "<table></table>",
        "<table><tr></tr><tr><th>K</th><th>V</th></tr><tfoot><tr><td>FooterKey</td><td>FooterVal</td></tr></tfoot></table>",
        "<!DOCTYPE"
    );
    let (app, root): (App, NodeId) = mount_and_step_html(edge_html, ThemeMode::Dark, 760, 640);
    let texts: Vec<String> = app.get_context().get_scene().with_read(
        |tree: &SceneTree| -> Vec<String> {
            let mut out: Vec<String> = Vec::new();
            collect_html_preview_texts(tree, root, &mut out);
            out
        },
        Vec::new(),
    );
    let joined: String = texts.join("\n");
    assert!(joined.contains("Orphan list item"));
    assert!(joined.contains("https://euv.dev/only-href"));
    assert!(joined.contains("[IMG] banner.png"));
    assert!(joined.contains("[IMG] Image"));
    assert!(joined.contains("Button"));
    assert!(joined.contains("CustomBtn"));
    assert!(joined.contains("[ ] Checkbox"));
    assert!(joined.contains("(*) Radio"));
    assert!(joined.contains("( ) Radio"));
    assert!(joined.contains("Send"));
    assert!(joined.contains("Submit"));
    assert!(joined.contains("Act"));
    assert!(joined.contains("Filled"));
    assert!(joined.contains("[email]"));
    assert!(joined.contains("First\nSecond"));
    assert!(joined.contains("FooterKey"));
    assert!(joined.contains("FooterVal"));
    let mut massive_html: String = String::with_capacity(40_000);
    for idx in 0..4200 {
        massive_html.push_str(&format!("<p>Row {idx}</p>"));
    }
    let (cap_app, cap_root): (App, NodeId) =
        mount_and_step_html(massive_html.as_str(), ThemeMode::Light, 640, 480);
    let cap_count: usize = cap_app.get_context().get_scene().with_read(
        |tree: &SceneTree| -> usize {
            let mut out: Vec<String> = Vec::new();
            collect_html_preview_texts(tree, cap_root, &mut out);
            out.len()
        },
        0,
    );
    assert!(cap_count > 100 && cap_count < 4200);
}

#[test]
fn html_preview_renders_semantic_html5_details_dl_figure_progress_kbd_mark_and_extended_css() {
    let rich_html: &str = concat!(
        "<style>",
        ".panel { border: 2px solid #2563eb; margin: 4px 8px; padding: 10px; opacity: 0.92; }",
        ".em-line { font-style: italic; text-decoration: underline; line-height: 1.6; }",
        "</style>",
        "<div class=\"panel\" style=\"display: flex; justify-content: space-between; align-items: center;\">",
        "<p class=\"em-line\">Press <kbd>Cmd</kbd>+<kbd>K</kbd> to <mark>highlight</mark> H<sub>2</sub>O and x<sup>2</sup>.</p>",
        "</div>",
        "<details open><summary>Release Notes</summary><p>Opened disclosure body.</p></details>",
        "<details><summary>Collapsed Section</summary><p>Hidden disclosure body.</p></details>",
        "<dl><dt>Renderer</dt><dd>Zero-WebView Native Rust</dd></dl>",
        "<figure><img src=\"/chart.png\" alt=\"Latency Chart\" /><figcaption>P99 frame time</figcaption></figure>",
        "<progress value=\"75\" max=\"100\"></progress>",
        "<meter value=\"0.6\" max=\"1\"></meter>"
    );
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let (app, root): (App, NodeId) = mount_and_step_html(rich_html, mode, 820, 960);
        let mut texts: Vec<String> = Vec::new();
        let mut rects: Vec<(String, Rect)> = Vec::new();
        let mut styles: Vec<(String, Style)> = Vec::new();
        app.get_context().get_scene().with_read(
            |tree: &SceneTree| {
                collect_html_preview_texts(tree, root, &mut texts);
                collect_html_preview_text_rects(tree, root, &mut rects);
                collect_html_preview_styles(tree, root, &mut styles);
            },
            (),
        );
        let joined: String = texts.join("\n");
        assert!(joined.contains("Cmd"));
        assert!(joined.contains("highlight"));
        assert!(joined.contains("Release Notes"));
        assert!(joined.contains("Opened disclosure body."));
        assert!(joined.contains("Collapsed Section"));
        assert!(!joined.contains("Hidden disclosure body."));
        assert!(joined.contains("Renderer"));
        assert!(joined.contains("Zero-WebView Native Rust"));
        assert!(joined.contains("[IMG] Latency Chart"));
        assert!(joined.contains("P99 frame time"));
        assert!(joined.contains("75%"));
        assert!(joined.contains("60%"));
        assert!(styles.iter().any(|(txt, st): &(String, Style)| {
            txt.contains("P99 frame time") && st.get_text().get_italic()
        }));
        for idx_a in 0..rects.len() {
            for idx_b in (idx_a + 1)..rects.len() {
                let (txt_a, rect_a): &(String, Rect) = &rects[idx_a];
                let (txt_b, rect_b): &(String, Rect) = &rects[idx_b];
                let ix0: f32 = rect_a.get_x().max(rect_b.get_x());
                let iy0: f32 = rect_a.get_y().max(rect_b.get_y());
                let ix1: f32 =
                    (rect_a.get_x() + rect_a.get_width()).min(rect_b.get_x() + rect_b.get_width());
                let iy1: f32 = (rect_a.get_y() + rect_a.get_height())
                    .min(rect_b.get_y() + rect_b.get_height());
                let overlap_w: f32 = (ix1 - ix0).max(0.0);
                let overlap_h: f32 = (iy1 - iy0).max(0.0);
                assert!(
                    overlap_w <= 1.0 || overlap_h <= 1.0,
                    "rich html preview overlap in {mode:?} between `{txt_a}` ({rect_a:?}) and `{txt_b}` ({rect_b:?})"
                );
            }
        }
    }
}
