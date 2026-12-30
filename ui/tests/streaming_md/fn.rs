use super::*;

fn collect_all_scene_texts(tree: &SceneTree, id: NodeId, out: &mut Vec<String>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push(txt.clone());
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_all_scene_texts(tree, child, out);
    }
}

fn count_nodes_with_role(tree: &SceneTree, id: NodeId, role: A11yRole) -> usize {
    let mut count: usize = 0;
    if let Some(node) = tree.get_node(id)
        && let Some(a11y) = node.a11y_props_ref()
        && a11y.get_role() == role
    {
        count += 1;
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        count += count_nodes_with_role(tree, child, role);
    }
    count
}

fn find_button_by_label(tree: &SceneTree, id: NodeId, label: &str) -> Option<NodeId> {
    if let Some(node) = tree.get_node(id)
        && let Some(a11y) = node.a11y_props_ref()
        && a11y.get_role() == A11yRole::Button
        && a11y.get_label().as_str() == label
    {
        return Some(id);
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        if let Some(found) = find_button_by_label(tree, child, label) {
            return Some(found);
        }
    }
    None
}

fn find_node_by_role(tree: &SceneTree, id: NodeId, role: A11yRole) -> Option<NodeId> {
    if let Some(node) = tree.get_node(id)
        && let Some(a11y) = node.a11y_props_ref()
        && a11y.get_role() == role
    {
        return Some(id);
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        if let Some(found) = find_node_by_role(tree, child, role) {
            return Some(found);
        }
    }
    None
}

fn find_node_by_a11y_label(tree: &SceneTree, id: NodeId, label: &str) -> Option<NodeId> {
    if let Some(node) = tree.get_node(id)
        && node
            .a11y_props_ref()
            .is_some_and(|a11y: &A11yProps| a11y.get_label() == label)
    {
        return Some(id);
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        if let Some(found) = find_node_by_a11y_label(tree, child, label) {
            return Some(found);
        }
    }
    None
}

fn find_text_node_by_value(tree: &SceneTree, id: NodeId, value: &str) -> Option<NodeId> {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(text) = node.get_kind()
        && text == value
    {
        return Some(id);
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        if let Some(found) = find_text_node_by_value(tree, child, value) {
            return Some(found);
        }
    }
    None
}

fn fire_node_event(app: &App, event: Event) -> bool {
    let handler_opt: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(event.get_target())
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

fn rects_strictly_overlap(lhs: Rect, rhs: Rect) -> bool {
    let x_overlap: bool = lhs.get_x() + lhs.get_width() > rhs.get_x() + 0.01
        && rhs.get_x() + rhs.get_width() > lhs.get_x() + 0.01;
    let y_overlap: bool = lhs.get_y() + lhs.get_height() > rhs.get_y() + 0.01
        && rhs.get_y() + rhs.get_height() > lhs.get_y() + 0.01;
    x_overlap && y_overlap
}

fn build_complex_streaming_document() -> String {
    let lines: [&str; 36] = [
        "<think>",
        "Evaluating incremental markdown state boundaries and math geometry.",
        "</think>",
        "",
        "# Streaming Architecture",
        "",
        "Intro with **bold**, *italic*, ~~strike~~, `inline_code`, $x_i^2$, [Euv](https://example.com), citation [1], and footnote[^f1].",
        "",
        "> [!WARNING]",
        "> Streaming chunks may arrive mid-token or mid-UTF-8 emoji 🚀.",
        "",
        "> Plain blockquote line one.",
        "> Plain blockquote line two.",
        "",
        "| Feature | Complexity | Status |",
        "| :--- | :---: | ---: |",
        "| Prefix commit | O(Delta) | Ready |",
        "| Math layout | Vector | Ready |",
        "",
        "- [x] Frozen committed blocks",
        "- [ ] Live syntax healer",
        "  - Nested detail item",
        "",
        "1. First ordered step",
        "2. Second ordered step",
        "",
        "$$",
        "\\frac{a + b}{c + d} + \\sqrt[3]{x^2 + y^2}",
        "$$",
        "",
        "```rust",
        "fn delta_step(count: usize) -> usize { count + 1 }",
        "```",
        "",
        "```mermaid",
        "graph TD\nA[Chunk] --> B[Healer]\nB --> C[Scene]",
    ];
    let mut doc: String = lines.join("\n");
    doc.push_str("\n```\n\n```echart\n{\"type\":\"line\",\"labels\":[\"T1\",\"T2\"],\"data\":[10,24]}\n```\n\n---\n\n[^f1]: Zero O(N^2) reparsing invariant.\n");
    doc
}

#[test]
fn healer_handles_all_unclosed_streaming_constructs_and_utf8_boundaries() {
    let fence: HealedMarkdownTail = heal_streaming_markdown("```rust\nlet x: usize = 42;");
    assert!(fence.get_is_open_code_fence());
    assert_eq!(fence.get_open_fence_lang().as_str(), "rust");
    assert!(!fence.get_is_open_diagram_fence());
    assert!(fence.get_healed().ends_with("```"));
    let mermaid_open: HealedMarkdownTail = heal_streaming_markdown("```mermaid\ngraph TD\nA --> B");
    assert!(mermaid_open.get_is_open_code_fence());
    assert!(mermaid_open.get_is_open_diagram_fence());
    assert_eq!(mermaid_open.get_open_fence_lang().as_str(), "mermaid");
    let echart_open: HealedMarkdownTail = heal_streaming_markdown("~~~echart\n{\"type\":\"bar\"");
    assert!(echart_open.get_is_open_code_fence());
    assert!(echart_open.get_is_open_diagram_fence());
    assert!(echart_open.get_healed().ends_with("~~~"));
    let display_math: HealedMarkdownTail = heal_streaming_markdown("$$\n\\frac{1}{2}");
    assert!(display_math.get_is_open_display_math());
    assert!(display_math.get_healed().ends_with("$$"));
    let inline_math: HealedMarkdownTail = heal_streaming_markdown("Energy is $E = mc^2");
    assert!(inline_math.get_is_open_inline_math());
    assert!(inline_math.get_healed().ends_with('$'));
    let currency: HealedMarkdownTail = heal_streaming_markdown("Total price is $199.99");
    assert!(!currency.get_is_open_inline_math());
    let emph: HealedMarkdownTail = heal_streaming_markdown("Mix **bold and *italic and ~~strike");
    assert!(emph.get_healed_inline_emphasis());
    assert!(emph.get_healed().ends_with("~~***"));
    let code_span: HealedMarkdownTail = heal_streaming_markdown("Inline `fn **not_bold");
    assert!(code_span.get_healed_inline_emphasis());
    assert!(code_span.get_healed().ends_with('`'));
    assert!(!code_span.get_healed().ends_with("**"));
    let partial_link: HealedMarkdownTail =
        heal_streaming_markdown("Read [Euv Docs](https://example.com/gu");
    assert!(partial_link.get_healed_link_or_image());
    assert!(!partial_link.get_healed().contains("https://"));
    assert!(partial_link.get_healed().contains("Euv Docs"));
    let partial_img: HealedMarkdownTail =
        heal_streaming_markdown("Look ![Diagram](https://cdn.example.com/a");
    assert!(partial_img.get_healed_link_or_image());
    assert!(!partial_img.get_healed().contains("cdn.example.com"));
    assert!(partial_img.get_healed().contains("Diagram"));
    let partial_tbl_sep: HealedMarkdownTail =
        heal_streaming_markdown("| Name | Score | Grade |\n| --- | :");
    assert!(partial_tbl_sep.get_healed_table());
    assert!(partial_tbl_sep.get_healed().contains("| --- | --- | --- |"));
    let partial_tbl_row: HealedMarkdownTail =
        heal_streaming_markdown("| Name | Score | Grade |\n| --- | --- | --- |\n| Alice | 98");
    assert!(partial_tbl_row.get_healed_table());
    let healed_lines: Vec<&str> = partial_tbl_row.get_healed().lines().collect();
    assert_eq!(healed_lines.len(), 3);
    assert!(healed_lines[2].ends_with('|'));
    let think_open: HealedMarkdownTail = heal_streaming_markdown("<think>Step 1: analyze中文🚀");
    assert!(think_open.get_is_thinking_open());
    assert!(think_open.get_healed().contains("</think>"));
    let partial_tag: HealedMarkdownTail = heal_streaming_markdown("Hello world <thi");
    assert!(!partial_tag.get_healed().contains("<thi"));
    let utf8_doc: &str = "中文测试🚀 **粗体** `代码` [链接](https://ex.io/路径) $x+y$";
    let mut prefix_buf: String = String::new();
    for ch in utf8_doc.chars() {
        prefix_buf.push(ch);
        let healed_step: HealedMarkdownTail = heal_streaming_markdown(prefix_buf.as_str());
        assert!(
            healed_step
                .get_healed()
                .is_char_boundary(healed_step.get_healed().len())
        );
    }
}

#[test]
fn incremental_streaming_parser_matches_full_parse_and_freezes_committed_prefix() {
    let doc: String = build_complex_streaming_document();
    let full: StreamingMarkdownParser = StreamingMarkdownParser::parse_full(doc.as_str());
    assert!(full.get_is_finished());
    assert!(full.get_committed_blocks().len() >= 12);
    assert_eq!(full.get_footnotes().len(), 1);
    let mut char_stream: StreamingMarkdownParser = StreamingMarkdownParser::new();
    let mut frozen_snapshot: Vec<StreamingMdBlock> = Vec::new();
    let mut saw_open_mermaid_code_preview: bool = false;
    let mut saw_open_thinking: bool = false;
    let mut char_buf: [u8; 4] = [0; 4];
    for ch in doc.chars() {
        let piece: &str = ch.encode_utf8(&mut char_buf);
        let delta: StreamingParseDelta = char_stream.push_chunk(piece);
        if delta.get_thinking_open() {
            saw_open_thinking = true;
        }
        for blk in char_stream.get_healed_tail_blocks().iter() {
            if let StreamingMdBlockKind::CodeFence {
                language,
                is_streaming_open,
                ..
            } = blk.get_kind()
                && language == "mermaid"
                && *is_streaming_open
            {
                saw_open_mermaid_code_preview = true;
            }
        }
        let cur_committed: &[StreamingMdBlock] = char_stream.get_committed_blocks().as_slice();
        assert!(cur_committed.len() >= frozen_snapshot.len());
        for (idx, prev_blk) in frozen_snapshot.iter().enumerate() {
            assert_eq!(prev_blk, &cur_committed[idx]);
            assert_eq!(cur_committed[idx].get_block_id(), (idx as u64) + 1);
        }
        if cur_committed.len() > frozen_snapshot.len() {
            frozen_snapshot.extend_from_slice(&cur_committed[frozen_snapshot.len()..]);
        }
    }
    let finish_delta: StreamingParseDelta = char_stream.finish();
    assert!(finish_delta.get_finished());
    assert!(saw_open_thinking);
    assert!(saw_open_mermaid_code_preview);
    assert!(char_stream.get_healed_tail_blocks().is_empty());
    assert_eq!(
        char_stream.get_committed_blocks(),
        full.get_committed_blocks()
    );
    assert_eq!(char_stream.get_footnotes(), full.get_footnotes());
    assert!(
        char_stream
            .get_committed_blocks()
            .iter()
            .any(|blk: &StreamingMdBlock| {
                matches!(blk.get_kind(), StreamingMdBlockKind::Mermaid { .. })
            })
    );
    assert!(
        char_stream
            .get_committed_blocks()
            .iter()
            .any(|blk: &StreamingMdBlock| {
                matches!(blk.get_kind(), StreamingMdBlockKind::EChart { .. })
            })
    );
    let mut chunked: StreamingMarkdownParser = StreamingMarkdownParser::new();
    let chars_vec: Vec<char> = doc.chars().collect();
    let mut pos: usize = 0;
    let mut step_seed: usize = 3;
    while pos < chars_vec.len() {
        step_seed = (step_seed.wrapping_mul(7) + 5) % 17 + 1;
        let end: usize = (pos + step_seed).min(chars_vec.len());
        let chunk_str: String = chars_vec[pos..end].iter().collect();
        let _: StreamingParseDelta = chunked.push_chunk(chunk_str.as_str());
        pos = end;
    }
    let _: StreamingParseDelta = chunked.finish();
    assert_eq!(chunked.get_committed_blocks(), full.get_committed_blocks());
    assert_eq!(chunked.get_footnotes(), full.get_footnotes());
    let mut timer_parser: StreamingMarkdownParser = StreamingMarkdownParser::new();
    let d1: StreamingParseDelta = timer_parser.push_chunk("<think>Planning");
    assert!(d1.get_thinking_open());
    timer_parser.advance_thinking_ms(1250);
    let _: StreamingParseDelta = timer_parser.push_chunk(" done</think>\n");
    let _: StreamingParseDelta = timer_parser.finish();
    assert_eq!(format_thinking_header(true, 0), "Thinking...");
    assert_eq!(format_thinking_header(false, 1250), "Thought for 1.2s");
    assert!(matches!(
        timer_parser.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::Thinking {
            is_open: false,
            elapsed_ms: 1250,
            ..
        }
    ));
}

#[test]
fn structured_latex_math_layout_measures_and_paints_without_overlap() {
    let samples: [&str; 6] = [
        "\\frac{a + b}{c + d}",
        "\\sqrt[3]{x^2 + y^2}",
        "\\sum_{i=1}^{n} i^2",
        "\\int_{0}^{\\infty} e^{-x} dx",
        "\\begin{pmatrix} 1 & 2 \\\\ 3 & 4 \\end{pmatrix}",
        "x_{i}^{2} + \\alpha \\le \\beta",
    ];
    for expr in samples.into_iter() {
        let ast: MathNode = EuvMathCanvas::parse_latex(expr);
        let metrics: MathBoxMetrics = EuvMathCanvas::measure_node(&ast, 16.0);
        assert!(metrics.get_width() > 0.0 && metrics.get_width().is_finite());
        assert!(metrics.get_ascent() > 0.0 && metrics.get_ascent().is_finite());
        assert!(metrics.get_descent() > 0.0 && metrics.get_descent().is_finite());
        let boxes: Vec<MathPaintBox> =
            EuvMathCanvas::layout_boxes(&ast, Point::new(10.0, 50.0), 16.0);
        let text_boxes: Vec<Rect> = boxes
            .iter()
            .filter(|item: &&MathPaintBox| !item.get_is_rule())
            .map(|item: &MathPaintBox| item.get_rect())
            .collect();
        assert!(!text_boxes.is_empty());
        let mut idx_a: usize = 0;
        while idx_a < text_boxes.len() {
            let mut idx_b: usize = idx_a + 1;
            while idx_b < text_boxes.len() {
                assert!(
                    !rects_strictly_overlap(text_boxes[idx_a], text_boxes[idx_b]),
                    "overlapping math boxes in `{expr}`: {:?} vs {:?}",
                    text_boxes[idx_a],
                    text_boxes[idx_b]
                );
                idx_b += 1;
            }
            idx_a += 1;
        }
        let mut dl: DisplayList = DisplayList::default();
        let _: MathBoxMetrics =
            EuvMathCanvas::paint_node(&ast, Point::new(10.0, 50.0), 16.0, COLOR_WHITE, &mut dl);
        assert!(!dl.is_empty());
    }
    let frac_ast: MathNode = EuvMathCanvas::parse_latex("\\frac{1}{2}");
    assert!(matches!(frac_ast, MathNode::Fraction { .. }));
    let mut frac_dl: DisplayList = DisplayList::default();
    let _: MathBoxMetrics = EuvMathCanvas::paint_node(
        &frac_ast,
        Point::new(0.0, 30.0),
        16.0,
        COLOR_WHITE,
        &mut frac_dl,
    );
    assert!(
        frac_dl
            .get_commands()
            .iter()
            .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::Line { .. }))
    );
    assert!(
        frac_dl
            .get_commands()
            .iter()
            .any(|cmd: &DrawCommand| matches!(cmd, DrawCommand::TextRun { .. }))
    );
    let sqrt_ast: MathNode = EuvMathCanvas::parse_latex("\\sqrt{x}");
    assert!(matches!(sqrt_ast, MathNode::Sqrt { .. }));
    let sum_ast: MathNode = EuvMathCanvas::parse_latex("\\sum_{i=1}^{n}");
    assert!(matches!(
        sum_ast,
        MathNode::Operator {
            kind: MathOperatorKind::Sum,
            lower: Some(_),
            upper: Some(_)
        }
    ));
    let mat_ast: MathNode =
        EuvMathCanvas::parse_latex("\\begin{bmatrix} a & b \\\\ c & d \\end{bmatrix}");
    assert!(matches!(
        mat_ast,
        MathNode::Matrix {
            bracket: MathBracketKind::Bracket,
            ..
        }
    ));
}

#[test]
fn streaming_markdown_widget_mounts_incrementally_handles_citations_and_sticky_scroll() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 700).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let content_sig: Signal<String> =
        Signal::new("# Title\n\nFirst paragraph [1].\n\n".to_string());
    let streaming_sig: Signal<bool> = Signal::new(true);
    let citations_sig: Signal<Vec<CitationSource>> = Signal::new(vec![CitationSource::new(
        1,
        "Euv Streaming Spec".to_string(),
        "https://example.com/spec".to_string(),
        "Zero O(N^2) incremental commit architecture.".to_string(),
    )]);
    let clicked_citation: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let clicked_citation_cb: Rc<Cell<usize>> = Rc::clone(&clicked_citation);
    let root_id: NodeId = app.mount(move || {
        EuvStreamingMarkdown::new(content_sig, streaming_sig, tokens)
            .citations(citations_sig)
            .max_height(320.0)
            .on_citation_click(move |idx: usize, _: Option<&CitationSource>| {
                clicked_citation_cb.set(idx);
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame 1");
    let initial_committed_children: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scroll_id: NodeId = tree.children_vec(root_id)[0];
            let committed_host: NodeId = tree.children_vec(scroll_id)[0];
            tree.children_vec(committed_host)
        },
        Vec::new(),
    );
    assert_eq!(initial_committed_children.len(), 2);
    let mut next_doc: String = content_sig.get_untracked();
    next_doc.push_str("Second streaming paragraph with **bold");
    let _: bool = content_sig.set(next_doc.clone());
    let _: FrameStats = app.step_frame().expect("frame 2");
    let after_tail_children: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scroll_id: NodeId = tree.children_vec(root_id)[0];
            let committed_host: NodeId = tree.children_vec(scroll_id)[0];
            tree.children_vec(committed_host)
        },
        Vec::new(),
    );
    assert_eq!(after_tail_children, initial_committed_children);
    next_doc.push_str("** done.\n\n```mermaid\ngraph TD\nA --> B\n```\n");
    let _: bool = content_sig.set(next_doc);
    let _: bool = streaming_sig.set(false);
    let _: FrameStats = app.step_frame().expect("frame 3");
    let final_committed_children: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scroll_id: NodeId = tree.children_vec(root_id)[0];
            let committed_host: NodeId = tree.children_vec(scroll_id)[0];
            tree.children_vec(committed_host)
        },
        Vec::new(),
    );
    assert!(final_committed_children.len() >= 4);
    assert_eq!(final_committed_children[0], initial_committed_children[0]);
    assert_eq!(final_committed_children[1], initial_committed_children[1]);
    let cite_btn_opt: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| find_button_by_label(tree, root_id, "[1]"),
        None,
    );
    let cite_btn: NodeId = cite_btn_opt.expect("citation button");
    let _: bool = fire_node_event(
        &app,
        Event::new(cite_btn, EventKind::Click(Point::default())),
    );
    let _: FrameStats = app.step_frame().expect("frame 4");
    assert_eq!(clicked_citation.get(), 1);
    let texts_after_cite: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(
        texts_after_cite
            .iter()
            .any(|item: &String| item.contains("Euv Streaming Spec"))
    );
    let scroll_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(root_id)[0],
        NodeId::default(),
    );
    let _: bool = fire_node_event(
        &app,
        Event::new(scroll_id, EventKind::Scroll(Point::new(0.0, -40.0))),
    );
    let _: FrameStats = app.step_frame().expect("frame 5");
    let jump_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let jump_row: NodeId = tree.children_vec(root_id)[1];
            tree.get_node(jump_row).is_some_and(|node: &SceneNode| {
                node.style_ref().get_layout().get_display() == Display::Flex
            })
        },
        false,
    );
    assert!(jump_visible);
}

#[test]
fn ai_chat_thread_message_and_composer_mount_and_interact_cleanly() {
    ReactiveRuntime::reset();
    assert!(compute_composer_height("single") >= 52.0);
    assert!(compute_composer_height("a\nb\nc\nd\ne") > compute_composer_height("a"));
    assert_eq!(
        compute_composer_height("1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12"),
        180.0
    );
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(960, 720).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).expect("headless app");
        let messages_sig: Signal<Vec<ChatMessageData>> = Signal::new(vec![
            ChatMessageData::new(
                "m1".to_string(),
                ChatRole::User,
                "Alice".to_string(),
                "10:00".to_string(),
                "Explain O(Delta) streaming.".to_string(),
            ),
            {
                let mut assistant_msg: ChatMessageData = ChatMessageData::new(
                    "m2".to_string(),
                    ChatRole::Assistant,
                    "Antigravity".to_string(),
                    "10:01".to_string(),
                    "Committed blocks stay frozen [1].".to_string(),
                );
                let _: &mut ChatMessageData =
                    assistant_msg.set_tool_calls(vec![ChatToolCall::new(
                        "t1".to_string(),
                        "search_docs".to_string(),
                        "3 hits".to_string(),
                        ChatToolStatus::Succeeded,
                    )]);
                let _: &mut ChatMessageData =
                    assistant_msg.set_attachments(vec![ChatAttachment::new(
                        "spec.md".to_string(),
                        "text/markdown".to_string(),
                        "12 KB".to_string(),
                    )]);
                assistant_msg
            },
        ]);
        let draft_sig: Signal<String> = Signal::new("Hello AI".to_string());
        let streaming_sig: Signal<bool> = Signal::new(false);
        let sent_msgs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let sent_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&sent_msgs);
        let stop_count: Rc<Cell<usize>> = Rc::new(Cell::new(0));
        let stop_cb: Rc<Cell<usize>> = Rc::clone(&stop_count);
        let root_id: NodeId = app.mount(move || {
            let thread_node: NodeId = EuvChatThread::new(messages_sig, tokens)
                .max_height(360.0)
                .mount();
            let composer_node: NodeId = EuvChatComposer::new(draft_sig, streaming_sig, tokens)
                .models(vec!["Gemini Pro".to_string(), "Gemini Flash".to_string()])
                .on_send(move |text: &str| {
                    if let Ok(mut guard) = sent_cb.try_borrow_mut() {
                        guard.push(text.to_string());
                    }
                })
                .on_stop(move || {
                    stop_cb.set(stop_cb.get() + 1);
                })
                .mount();
            let wrap_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_MD))
            };
            view! {
                column {
                    style: wrap_st
                    { thread_node }
                    { composer_node }
                }
            }
        });
        let _: FrameStats = app.step_frame().expect("frame chat 1");
        let input_node: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_node_by_role(tree, root_id, A11yRole::TextInput),
                None,
            )
            .expect("composer input");
        let _: bool = fire_node_event(
            &app,
            Event::new(
                input_node,
                EventKind::KeyDown(KeyCode::Enter, Modifiers::new(true, false, false, false)),
            ),
        );
        assert_eq!(draft_sig.get_untracked(), "Hello AI\n");
        let _: bool = fire_node_event(
            &app,
            Event::new(
                input_node,
                EventKind::KeyDown(KeyCode::Enter, Modifiers::default()),
            ),
        );
        assert_eq!(sent_msgs.borrow().as_slice(), &["Hello AI".to_string()]);
        assert!(draft_sig.get_untracked().is_empty());
        let _: bool = streaming_sig.set(true);
        let _: FrameStats = app.step_frame().expect("frame chat 2");
        let stop_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_button_by_label(tree, root_id, "Stop"),
                None,
            )
            .expect("stop button");
        let _: bool = fire_node_event(
            &app,
            Event::new(stop_btn, EventKind::Click(Point::default())),
        );
        assert_eq!(stop_count.get(), 1);
    }
}

#[test]
fn ai_chat_composer_ime_preedit_commit_and_window_enter_clear_cleanly() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(960, 720).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let draft_sig: Signal<String> = Signal::new(String::new());
    let streaming_sig: Signal<bool> = Signal::new(false);
    let sent_msgs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let sent_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&sent_msgs);
    let root_id: NodeId = app.mount(move || {
        EuvChatComposer::new(draft_sig, streaming_sig, tokens)
            .on_send(move |text: &str| {
                if let Ok(mut guard) = sent_cb.try_borrow_mut() {
                    guard.push(text.to_string());
                }
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame ime 1");
    let input_node: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_node_by_role(tree, root_id, A11yRole::TextInput),
            None,
        )
        .expect("composer input");
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_node));
        },
        (),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("nihao".to_string(), Some((5, 5))),
    ));
    let _: FrameStats = app.step_frame().expect("frame ime preedit");
    let preedit_now: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(input_node)
                .and_then(|node: &SceneNode| match node.get_kind() {
                    NodeKind::Input(inp) => Some(inp.get_preedit().clone()),
                    _ => None,
                })
                .unwrap_or_default()
        },
        String::new(),
    );
    assert_eq!(preedit_now, "nihao");
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Commit("你好".to_string())));
    let _: FrameStats = app.step_frame().expect("frame ime commit");
    assert_eq!(draft_sig.get_untracked(), "你好");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Enter,
            Modifiers::new(true, false, false, false),
            false,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("frame shift enter");
    assert_eq!(draft_sig.get_untracked(), "你好\n");
    app.dispatch_window_event(WindowEvent::Ime(wid, ImeEvent::Commit("世界".to_string())));
    let _: FrameStats = app.step_frame().expect("frame second commit");
    assert_eq!(draft_sig.get_untracked(), "你好\n世界");
    app.dispatch_window_event(WindowEvent::TextInput(wid, "\u{F702}\u{F703}".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::ArrowLeft, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("frame arrow no garble");
    assert_eq!(draft_sig.get_untracked(), "你好\n世界");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('z'),
            Modifiers::new(false, false, false, true),
            false,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("frame undo");
    assert_eq!(draft_sig.get_untracked(), "你好\n");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(
            KeyCode::Character('z'),
            Modifiers::new(true, false, false, true),
            false,
        ),
    ));
    let _: FrameStats = app.step_frame().expect("frame redo");
    assert_eq!(draft_sig.get_untracked(), "你好\n世界");
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("frame enter send");
    assert_eq!(sent_msgs.borrow().as_slice(), &["你好\n世界".to_string()]);
    assert!(draft_sig.get_untracked().is_empty());
    let input_after: (String, String, usize) = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(input_node)
                .and_then(|node: &SceneNode| match node.get_kind() {
                    NodeKind::Input(inp) => Some((
                        inp.get_value().clone(),
                        inp.get_preedit().clone(),
                        inp.get_caret(),
                    )),
                    _ => None,
                })
                .unwrap_or_default()
        },
        (String::new(), String::new(), 0),
    );
    assert_eq!(input_after, (String::new(), String::new(), 0));
}

#[test]
fn diff_viewer_computes_word_diffs_passes_34_theme_wcag_and_mounts_modes() {
    let old_src: &str =
        "line 1\nline 2\nline 3\nline 4\nlet count = 10;\nline 6\nline 7\nline 8\nline 9\n";
    let new_src: &str = "line 1\nline 2\nline 3\nline 4\nlet count = 42;\nline 6\nline 7\nline 8\nline 9\nadded tail\n";
    let diff: Vec<DiffLine> = EuvDiffViewer::compute_line_diff(old_src, new_src);
    let summary: DiffSummary = EuvDiffViewer::summarize_diff(diff.as_slice());
    assert_eq!(summary.get_added(), 2);
    assert_eq!(summary.get_removed(), 1);
    assert_eq!(summary.get_unchanged(), 8);
    let (old_words, new_words): (Vec<DiffWordSpan>, Vec<DiffWordSpan>) =
        EuvDiffViewer::compute_word_diff("let count = 10;", "let count = 42;");
    assert!(
        old_words
            .iter()
            .any(|sp: &DiffWordSpan| sp.get_changed() && sp.get_text() == "10")
    );
    assert!(
        new_words
            .iter()
            .any(|sp: &DiffWordSpan| sp.get_changed() && sp.get_text() == "42")
    );
    let hunks: Vec<DiffHunk> = EuvDiffViewer::group_diff_hunks(diff.as_slice(), 1);
    assert!(
        hunks
            .iter()
            .any(|h: &DiffHunk| h.get_collapsed_unchanged() > 0)
    );
    for scheme in DesignScheme::all().into_iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let pal: ThemePalette = tok.get_palette();
            for kind in [
                DiffLineKind::Context,
                DiffLineKind::Added,
                DiffLineKind::Removed,
            ] {
                let (row_bg, word_bg, fg, sign_fg): (Color, Color, Color, Color) =
                    EuvDiffViewer::diff_line_colors(kind, pal);
                assert!(
                    contrast_ratio(fg, row_bg) >= CONTRAST_MIN_TEXT,
                    "{scheme:?} {mode:?} {kind:?} row contrast"
                );
                assert!(
                    contrast_ratio(fg, word_bg) >= CONTRAST_MIN_TEXT,
                    "{scheme:?} {mode:?} {kind:?} word contrast"
                );
                if kind != DiffLineKind::Context {
                    assert!(
                        contrast_ratio(sign_fg, row_bg) >= CONTRAST_MIN_TEXT,
                        "{scheme:?} {mode:?} {kind:?} sign contrast"
                    );
                }
            }
        }
    }
    ReactiveRuntime::reset();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(960, 640).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).expect("headless app");
        let root_id: NodeId = app.mount(move || {
            EuvDiffViewer::new(old_src.to_string(), new_src.to_string(), tokens)
                .old_title("old.rs")
                .new_title("new.rs")
                .mode(DiffViewMode::Unified)
                .context_lines(1)
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("diff frame 1");
        let sbs_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_button_by_label(tree, root_id, "Side-by-Side"),
                None,
            )
            .expect("side-by-side button");
        let _: bool = fire_node_event(
            &app,
            Event::new(sbs_btn, EventKind::Click(Point::default())),
        );
        let _: FrameStats = app.step_frame().expect("diff frame 2");
    }
}

#[test]
fn json_tree_parses_filters_and_mounts_across_themes() {
    let raw: &str = r#"{"service":"euv-ai","version":56,"active":true,"empty":null,"models":["pro","flash"],"meta":{"latency_ms":12.5,"note":"hello\nworld\u0021"}}"#;
    let parsed: JsonNodeValue = EuvJsonTree::parse_json_value(raw).expect("valid json");
    let collapsed: HashMap<String, bool> = HashMap::new();
    let rows_all: Vec<JsonFlatRow> = EuvJsonTree::flatten_json_tree(&parsed, &collapsed, "", 3);
    assert!(rows_all.len() >= 9);
    assert!(
        rows_all
            .iter()
            .any(|r: &JsonFlatRow| r.get_path() == "$.meta.latency_ms")
    );
    assert!(
        rows_all
            .iter()
            .any(|r: &JsonFlatRow| r.get_path() == "$.models[0]")
    );
    let filtered: Vec<JsonFlatRow> =
        EuvJsonTree::flatten_json_tree(&parsed, &collapsed, "latency", 3);
    assert!(
        filtered
            .iter()
            .any(|r: &JsonFlatRow| r.get_key_label() == "latency_ms")
    );
    assert!(
        !filtered
            .iter()
            .any(|r: &JsonFlatRow| r.get_key_label() == "active")
    );
    assert!(EuvJsonTree::parse_json_value("{invalid").is_err());
    assert_eq!(
        EuvJsonTree::format_json_path("$", "a b", false),
        "$[\"a b\"]"
    );
    ReactiveRuntime::reset();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Geist, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(900, 640).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).expect("headless app");
        let copied_val: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let copied_cb: Rc<RefCell<String>> = Rc::clone(&copied_val);
        let root_id: NodeId = app.mount(move || {
            EuvJsonTree::new(raw.to_string(), tokens)
                .title("Payload")
                .on_copy(move |val: &str| {
                    if let Ok(mut guard) = copied_cb.try_borrow_mut() {
                        *guard = val.to_string();
                    }
                })
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("json frame");
        let path_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_button_by_label(tree, root_id, "Path"),
                None,
            )
            .expect("path copy button");
        let _: bool = fire_node_event(
            &app,
            Event::new(path_btn, EventKind::Click(Point::default())),
        );
        assert_eq!(copied_val.borrow().as_str(), "$");
    }
}

#[test]
fn log_viewer_virtualizes_ten_thousand_entries_and_filters_levels() {
    let mut entries: Vec<LogEntry> = Vec::with_capacity(10_000);
    let levels: [LogLevel; 5] = [
        LogLevel::Trace,
        LogLevel::Debug,
        LogLevel::Info,
        LogLevel::Warn,
        LogLevel::Error,
    ];
    let mut idx: u64 = 0;
    while idx < 10_000 {
        let lvl: LogLevel = levels[(idx as usize) % 5];
        entries.push(LogEntry::new(
            idx + 1,
            format!("12:00:{:02}.{:03}", (idx / 1000) % 60, idx % 1000),
            lvl,
            "runtime".to_string(),
            format!("event payload #{idx}"),
        ));
        idx += 1;
    }
    let only_err: Vec<usize> = EuvLogViewer::filter_log_entries(
        entries.as_slice(),
        [false, false, false, false, true],
        "",
    );
    assert_eq!(only_err.len(), 2000);
    let search_hits: Vec<usize> =
        EuvLogViewer::filter_log_entries(entries.as_slice(), [true; 5], "payload #9999");
    assert_eq!(search_hits, vec![9999]);
    let (win_s, win_e): (usize, usize) =
        EuvLogViewer::compute_log_window(10_000, 0.0, 260.0, 26.0, 4);
    assert_eq!(win_s, 0);
    assert_eq!(win_e, 14);
    ReactiveRuntime::reset();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Supabase, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(960, 640).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).expect("headless app");
        let entries_sig: Signal<Vec<LogEntry>> = Signal::new(entries.clone());
        let root_id: NodeId = app.mount(move || {
            EuvLogViewer::new(entries_sig, tokens)
                .viewport_height(260.0)
                .row_height(26.0)
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("log frame 1");
        let rendered_rows: usize = app.get_scene().with_read(
            |tree: &SceneTree| count_nodes_with_role(tree, root_id, A11yRole::ListItem),
            0,
        );
        assert!(rendered_rows > 0 && rendered_rows <= 25);
        let err_chip: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_button_by_label(tree, root_id, "ERROR"),
                None,
            )
            .expect("error level chip");
        let _: bool = fire_node_event(
            &app,
            Event::new(err_chip, EventKind::Click(Point::default())),
        );
        let _: FrameStats = app.step_frame().expect("log frame 2");
        let clear_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_button_by_label(tree, root_id, "Clear"),
                None,
            )
            .expect("clear button");
        let _: bool = fire_node_event(
            &app,
            Event::new(clear_btn, EventKind::Click(Point::default())),
        );
        assert!(entries_sig.get_untracked().is_empty());
    }
}

#[test]
fn rich_text_toolbar_formats_markdown_and_keeps_hover_invariant_buttons_across_34_themes() {
    assert_eq!(
        EuvRichTextToolbar::apply_markdown_format("hi", RichFormatAction::Bold),
        "**hi**"
    );
    assert_eq!(
        EuvRichTextToolbar::apply_markdown_format("hi", RichFormatAction::Italic),
        "*hi*"
    );
    assert_eq!(
        EuvRichTextToolbar::apply_markdown_format("hi", RichFormatAction::Strike),
        "~~hi~~"
    );
    assert_eq!(
        EuvRichTextToolbar::apply_markdown_format("x", RichFormatAction::Code),
        "`x`"
    );
    assert_eq!(
        EuvRichTextToolbar::apply_markdown_format("Title", RichFormatAction::Heading),
        "## Title"
    );
    assert_eq!(
        EuvRichTextToolbar::apply_markdown_format("Note", RichFormatAction::Quote),
        "> Note"
    );
    assert_eq!(
        EuvRichTextToolbar::apply_markdown_format("Item", RichFormatAction::List),
        "- Item"
    );
    assert!(
        EuvRichTextToolbar::apply_markdown_format("Docs", RichFormatAction::Link)
            .starts_with("[Docs](")
    );
    assert!(
        EuvRichTextToolbar::apply_markdown_format("", RichFormatAction::Table)
            .contains("| --- | --- |")
    );
    for scheme in DesignScheme::all().into_iter() {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let tok: ThemeTokens = ThemeTokens::resolve(scheme, mode);
            let pal: ThemePalette = tok.get_palette();
            for variant in [
                EuvButtonVariant::Primary,
                EuvButtonVariant::Outline,
                EuvButtonVariant::Ghost,
                EuvButtonVariant::Destructive,
            ] {
                let (_, fg_idle, border_idle): (Option<Color>, Color, Option<Color>) =
                    EuvButton::state_colors(variant, pal, false, false);
                let (_, fg_hover, border_hover): (Option<Color>, Color, Option<Color>) =
                    EuvButton::state_colors(variant, pal, true, false);
                assert_eq!(
                    fg_idle, fg_hover,
                    "{scheme:?} {mode:?} {variant:?} fg invariant"
                );
                assert_eq!(
                    border_idle, border_hover,
                    "{scheme:?} {mode:?} {variant:?} border invariant"
                );
            }
        }
    }
    ReactiveRuntime::reset();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Radix, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(900, 300).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).expect("headless app");
        let active_sig: Signal<Vec<RichFormatAction>> = Signal::new(vec![RichFormatAction::Bold]);
        let undo_sig: Signal<bool> = Signal::new(true);
        let redo_sig: Signal<bool> = Signal::new(false);
        let fired: Rc<RefCell<Vec<RichFormatAction>>> = Rc::new(RefCell::new(Vec::new()));
        let fired_cb: Rc<RefCell<Vec<RichFormatAction>>> = Rc::clone(&fired);
        let root_id: NodeId = app.mount(move || {
            EuvRichTextToolbar::new(active_sig, tokens)
                .can_undo(undo_sig)
                .can_redo(redo_sig)
                .on_action(move |action: RichFormatAction| {
                    if let Ok(mut guard) = fired_cb.try_borrow_mut() {
                        guard.push(action);
                    }
                })
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("toolbar frame");
        let btn_count: usize = app.get_scene().with_read(
            |tree: &SceneTree| count_nodes_with_role(tree, root_id, A11yRole::Button),
            0,
        );
        assert_eq!(btn_count, 11);
        let bold_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_button_by_label(tree, root_id, "Toggle bold formatting"),
                None,
            )
            .expect("bold button");
        let _: bool = fire_node_event(
            &app,
            Event::new(bold_btn, EventKind::Click(Point::default())),
        );
        assert_eq!(fired.borrow().as_slice(), &[RichFormatAction::Bold]);
    }
}

#[test]
fn diff_viewer_uses_eva_code_theme_and_vscode_syntax_word_intersection() {
    let (badge, lang): (String, CodeLang) =
        resolve_diff_code_lang(&EuvCodeLanguage::Auto, "old.rs", "new.rs", "let x = 1;");
    assert_eq!(badge, "RUST");
    assert_eq!(lang, CodeLang::Rust);
    let (_, new_words): (Vec<DiffWordSpan>, Vec<DiffWordSpan>) =
        EuvDiffViewer::compute_word_diff("let count: u32 = 10;", "let count: u32 = 42;");
    let intersected: Vec<(String, CodeTokenKind, bool)> =
        EuvDiffViewer::intersect_diff_syntax_and_words(
            "let count: u32 = 42;",
            new_words.as_slice(),
            CodeLang::Rust,
        );
    let joined: String = intersected
        .iter()
        .map(|(txt, _, _): &(String, CodeTokenKind, bool)| txt.as_str())
        .collect();
    assert_eq!(joined, "let count: u32 = 42;");
    assert!(
        intersected
            .iter()
            .any(|(txt, kind, chg): &(String, CodeTokenKind, bool)| {
                txt == "42" && *kind == CodeTokenKind::Number && *chg
            })
    );
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let eva: CodeThemePalette = CodeThemePalette::resolve(mode);
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, mode);
        let pal: ThemePalette = tokens.get_palette();
        for kind in [DiffLineKind::Added, DiffLineKind::Removed] {
            let (row_bg, gutter_bg, word_bg, sign_fg, bar_col): (
                Color,
                Color,
                Color,
                Color,
                Color,
            ) = diff_vscode_line_colors(kind, eva, pal);
            assert_eq!(gutter_bg, row_bg);
            if kind == DiffLineKind::Added {
                assert_eq!(
                    row_bg,
                    blend_over(eva.get_diff_add_line(), eva.get_background())
                );
                assert_eq!(
                    word_bg,
                    blend_over(eva.get_diff_add_text(), eva.get_background())
                );
                assert_eq!(sign_fg, eva.get_diff_add());
                assert_eq!(bar_col, eva.get_diff_gutter_add());
            } else {
                assert_eq!(
                    row_bg,
                    blend_over(eva.get_diff_del_line(), eva.get_background())
                );
                assert_eq!(
                    word_bg,
                    blend_over(eva.get_diff_del_text(), eva.get_background())
                );
                assert_eq!(sign_fg, eva.get_diff_del());
                assert_eq!(bar_col, eva.get_diff_del());
            }
        }
        ReactiveRuntime::reset();
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(960, 640).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).expect("headless app");
        let root_id: NodeId = app.mount(move || {
            EuvDiffViewer::new("let a = 1;".to_string(), "let a = 2;".to_string(), tokens)
                .old_title("old.rs")
                .new_title("new.rs")
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("diff eva frame");
        let root_bg: Option<Color> = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root_id)
                    .and_then(|node: &SceneNode| node.style_ref().get_paint().background_color())
            },
            None,
        );
        assert_eq!(root_bg, Some(eva.get_background()));
    }
}

#[test]
fn tree_and_json_tree_vertically_center_disclosure_chevron_with_text_and_row() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 640).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let tree_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let json_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tree_ref: Rc<Cell<NodeId>> = Rc::clone(&tree_slot);
    let json_ref: Rc<Cell<NodeId>> = Rc::clone(&json_slot);
    let _: NodeId = app.mount(move || {
        let dir_tree: NodeId = EuvTree::new(
            vec![EuvTreeNode::new(
                "workspace".to_string(),
                vec![EuvTreeNode::new("main.rs".to_string(), Vec::new())],
            )],
            tokens,
        )
        .mount();
        let json_tree: NodeId = EuvJsonTree::new(
            r#"{"service":"euv","meta":{"fps":240}}"#.to_string(),
            tokens,
        )
        .mount();
        tree_ref.set(dir_tree);
        json_ref.set(json_tree);
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: col_st
                { dir_tree }
                { json_tree }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("tree layout frame");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let dir_rows: Vec<NodeId> = tree.children_vec(tree_slot.get());
            let branch_row: NodeId = dir_rows[0];
            let branch_children: Vec<NodeId> = tree.children_vec(branch_row);
            assert_eq!(branch_children.len(), 2);
            let row_bounds: Rect = tree
                .node_screen_bounds(branch_row)
                .expect("branch row rect");
            let chev_bounds: Rect = tree
                .node_screen_bounds(branch_children[0])
                .expect("branch chevron rect");
            let label_bounds: Rect = tree
                .node_screen_bounds(branch_children[1])
                .expect("branch label rect");
            let row_center: f32 = row_bounds.get_y() + row_bounds.get_height() * 0.5;
            let chev_center: f32 = chev_bounds.get_y() + chev_bounds.get_height() * 0.5;
            let label_center: f32 = label_bounds.get_y() + label_bounds.get_height() * 0.5;
            assert!(
                (chev_center - label_center).abs() <= 0.5,
                "EuvTree chevron center={chev_center} vs label center={label_center}"
            );
            assert!(
                (label_center - row_center).abs() <= 0.5,
                "EuvTree label center={label_center} vs row center={row_center}"
            );
            let mut stack: Vec<NodeId> = vec![json_slot.get()];
            let mut checked_json_rows: usize = 0;
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    let is_toggle: bool = node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                        props.get_role() == A11yRole::Button
                            && props.get_label().starts_with("Toggle node")
                    });
                    if is_toggle
                        && let Some(left_group) = node.parent_id()
                        && let Some(row_node) =
                            tree.get_node(left_group).and_then(SceneNode::parent_id)
                    {
                        let row_rect: Rect =
                            tree.node_screen_bounds(row_node).expect("json row rect");
                        let chev_rect: Rect =
                            tree.node_screen_bounds(nid).expect("json chevron rect");
                        let key_node: NodeId = tree
                            .children_iter(left_group)
                            .find(|&cid: &NodeId| {
                                tree.get_node(cid).is_some_and(|child_node: &SceneNode| {
                                    matches!(child_node.get_kind(), NodeKind::Text(_))
                                })
                            })
                            .expect("json key text node");
                        let key_rect: Rect =
                            tree.node_screen_bounds(key_node).expect("json key rect");
                        let row_mid: f32 = row_rect.get_y() + row_rect.get_height() * 0.5;
                        let chev_mid: f32 = chev_rect.get_y() + chev_rect.get_height() * 0.5;
                        let key_mid: f32 = key_rect.get_y() + key_rect.get_height() * 0.5;
                        assert!(
                            (chev_mid - key_mid).abs() <= 0.5,
                            "EuvJsonTree chevron mid={chev_mid} vs key mid={key_mid}"
                        );
                        assert!(
                            (key_mid - row_mid).abs() <= 0.5,
                            "EuvJsonTree key mid={key_mid} vs row mid={row_mid}"
                        );
                        checked_json_rows += 1;
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            assert!(checked_json_rows >= 2);
        },
        (),
    );
}

#[test]
fn log_viewer_smooth_subpixel_scroll_avoids_rebuilds_on_ten_thousand_rows() {
    ReactiveRuntime::reset();
    let mut entries: Vec<LogEntry> = Vec::with_capacity(10_000);
    for idx in 0u64..10_000u64 {
        entries.push(LogEntry::new(
            idx + 1,
            format!("12:00:{:02}.{:03}", (idx / 1000) % 60, idx % 1000),
            LogLevel::Info,
            "engine".to_string(),
            format!("frame #{idx}"),
        ));
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(960, 640).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let entries_sig: Signal<Vec<LogEntry>> = Signal::new(entries);
    let root_id: NodeId = app.mount(move || {
        EuvLogViewer::new(entries_sig, tokens)
            .viewport_height(260.0)
            .row_height(26.0)
            .follow_tail(false)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("log smooth frame 0");
    let (viewport_id, rows_before): (NodeId, Vec<NodeId>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![root_id];
            let mut viewport_found: NodeId = NodeId::default();
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_role() == A11yRole::List)
                    {
                        viewport_found = nid;
                        break;
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            let host: NodeId = tree
                .children_iter(viewport_found)
                .next()
                .expect("rows host");
            (viewport_found, tree.children_vec(host))
        },
        (NodeId::default(), Vec::new()),
    );
    assert_ne!(viewport_id, NodeId::default());
    assert!(!rows_before.is_empty());
    let _: bool = fire_node_event(
        &app,
        Event::new(viewport_id, EventKind::Scroll(Point::new(0.0, 11.5))),
    );
    let _: FrameStats = app.step_frame().expect("log smooth frame 1");
    let (offset_after_sub, rows_after_sub): (Point, Vec<NodeId>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let host: NodeId = tree.children_iter(viewport_id).next().expect("rows host");
            let scroll_pos: Point = tree
                .get_node(viewport_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset())
                .unwrap_or_default();
            (scroll_pos, tree.children_vec(host))
        },
        (Point::default(), Vec::new()),
    );
    assert!(
        (offset_after_sub.get_y() - 11.5).abs() < 0.05,
        "expected smooth sub-pixel scroll_offset.y=11.5, got {}",
        offset_after_sub.get_y()
    );
    assert_eq!(
        rows_after_sub, rows_before,
        "sub-row scroll must reuse 100% of mounted row nodes with zero rebuild churn"
    );
    let _: bool = fire_node_event(
        &app,
        Event::new(viewport_id, EventKind::Scroll(Point::new(0.0, 260.0))),
    );
    let _: FrameStats = app.step_frame().expect("log smooth frame 2");
    let (offset_mid, rows_mid): (Point, Vec<NodeId>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let host: NodeId = tree.children_iter(viewport_id).next().expect("rows host");
            let scroll_pos: Point = tree
                .get_node(viewport_id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset())
                .unwrap_or_default();
            (scroll_pos, tree.children_vec(host))
        },
        (Point::default(), Vec::new()),
    );
    assert!(rows_mid.len() <= 22);
    assert!(
        offset_mid.get_y() > 0.0,
        "mid-list scroll must keep non-zero sub-pixel local offset across overscan rows"
    );
}

#[test]
fn diff_viewer_preserves_leading_and_inline_whitespace_in_layout() {
    ReactiveRuntime::reset();
    let old_src: &str = "    pub fn compute(alpha: i32) -> i32 {\n\tlet sum: i32 = alpha + 1;\n}";
    let new_src: &str = "    pub fn compute(alpha: i64) -> i64 {\n\tlet sum: i64 = alpha + 2;\n}";
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(960, 640).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let root_id: NodeId = app.mount(move || {
        EuvDiffViewer::new(old_src.to_string(), new_src.to_string(), tokens)
            .old_title("Before (src/lib.rs)")
            .new_title("After (src/lib.rs)")
            .mode(DiffViewMode::Unified)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("diff whitespace frame");
    let (found_indent_w, found_space_w, found_tab_w, found_rust_badge): (
        Option<f32>,
        Option<f32>,
        Option<f32>,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut indent_w: Option<f32> = None;
            let mut space_w: Option<f32> = None;
            let mut tab_w: Option<f32> = None;
            let mut rust_badge: bool = false;
            let mut stack: Vec<NodeId> = vec![root_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(ref txt) = *node.get_kind() {
                        let rect: Rect = node.get_layout_box().get_bounds();
                        if txt.as_str() == "RUST" {
                            rust_badge = true;
                        }
                        if txt.as_str() == "    " && indent_w.is_none() {
                            assert_eq!(
                                node.style_ref().get_text().get_overflow(),
                                TextOverflow::Clip
                            );
                            indent_w = Some(rect.get_width());
                        }
                        if txt.as_str() == " "
                            && node.style_ref().get_text().get_family() == FontFamily::Monospace
                            && node.style_ref().get_text().get_overflow() == TextOverflow::Clip
                            && rect.get_width() > 0.0
                            && space_w.is_none()
                        {
                            space_w = Some(rect.get_width());
                        }
                        if txt.starts_with("    ") && txt.len() >= 4 && tab_w.is_none() {
                            tab_w = Some(rect.get_width());
                        }
                    }
                    for child in tree.children_iter(nid) {
                        stack.push(child);
                    }
                }
            }
            (indent_w, space_w, tab_w, rust_badge)
        },
        (None, None, None, false),
    );
    assert!(
        !found_rust_badge,
        "EuvDiffViewer header must not render language badge button on the right"
    );
    assert!(
        found_indent_w.unwrap_or(0.0) > 20.0,
        "4-space leading indentation must retain full monospace width, got {:?}",
        found_indent_w
    );
    assert!(
        found_space_w.unwrap_or(0.0) > 4.0,
        "inline space token must retain positive monospace width, got {:?}",
        found_space_w
    );
    assert!(
        found_tab_w.unwrap_or(0.0) > 20.0,
        "expanded tab indentation must retain positive monospace width, got {:?}",
        found_tab_w
    );
}

#[test]
fn vscode_explorer_parses_jsonc_colors_porcelain_and_resolves_icons_and_svg_pixels() {
    let jsonc: &str = "{\n  // comment\n  \"workbench.iconTheme\": \"vscode-icons\",\n  /* block */\n  \"workbench.colorTheme\": \"Eva Light Bold\",\n}\n";
    let stripped: String = strip_jsonc(jsonc);
    let parsed: Value = from_str(&stripped).expect("valid stripped json");
    assert_eq!(
        parsed.get("workbench.iconTheme").and_then(Value::as_str),
        Some("vscode-icons")
    );
    assert_eq!(
        parse_vscode_hex_color("#0065FF33"),
        Some(Color::rgba(0x00, 0x65, 0xFF, 0x33))
    );
    assert_eq!(
        parse_vscode_hex_color("#E1E4EB"),
        Some(Color::rgb(0xE1, 0xE4, 0xEB))
    );
    assert_eq!(
        parse_vscode_hex_color("#abc"),
        Some(Color::rgb(0xAA, 0xBB, 0xCC))
    );
    let porcelain: &str = "!! target/\n!! dist/\nM  scripts/test/e2e-all.sh\nA  scripts/test/test-githooks.py\n M ui/src/component/ai_dev/diff/impl.rs\n?? notes.txt\n";
    let statuses: BTreeMap<String, VscodeGitStatus> =
        VscodeIconTheme::parse_git_porcelain(porcelain);
    assert_eq!(statuses.get("target"), Some(&VscodeGitStatus::Ignored));
    assert_eq!(statuses.get("dist"), Some(&VscodeGitStatus::Ignored));
    assert_eq!(
        statuses.get("scripts/test/e2e-all.sh"),
        Some(&VscodeGitStatus::StagedModified)
    );
    assert_eq!(
        statuses.get("scripts/test/test-githooks.py"),
        Some(&VscodeGitStatus::Added)
    );
    assert_eq!(
        statuses.get("scripts/test"),
        Some(&VscodeGitStatus::StagedModified)
    );
    assert_eq!(
        statuses.get("scripts"),
        Some(&VscodeGitStatus::StagedModified)
    );
    assert_eq!(
        statuses.get("ui/src/component"),
        Some(&VscodeGitStatus::Modified)
    );
    assert_eq!(statuses.get("ui"), Some(&VscodeGitStatus::Modified));
    assert_eq!(statuses.get("notes.txt"), Some(&VscodeGitStatus::Untracked));
    let light_pal: VscodeExplorerPalette =
        VscodeIconTheme::active_explorer_palette(ThemeMode::Light);
    let dark_pal: VscodeExplorerPalette = VscodeIconTheme::active_explorer_palette(ThemeMode::Dark);
    assert_ne!(light_pal.get_sidebar_bg(), dark_pal.get_sidebar_bg());
    assert_eq!(
        light_pal.color_for_git_status(VscodeGitStatus::StagedModified),
        light_pal.get_git_stage_modified()
    );
    let icon_theme: Arc<VscodeIconTheme> = VscodeIconTheme::active();
    if !icon_theme.get_icon_definitions().is_empty() {
        let rust_light: &PathBuf = icon_theme
            .resolve_file_icon_path("impl.rs", ThemeMode::Light)
            .expect("rust light icon");
        let rust_dark: &PathBuf = icon_theme
            .resolve_file_icon_path("impl.rs", ThemeMode::Dark)
            .expect("rust dark icon");
        assert!(
            rust_light
                .file_name()
                .and_then(|s: &OsStr| s.to_str())
                .unwrap_or("")
                .contains("light_rust")
        );
        assert!(
            rust_dark
                .file_name()
                .and_then(|s: &OsStr| s.to_str())
                .unwrap_or("")
                .contains("rust")
        );
        for (file_name, expected_sub) in [
            ("coverage-gate.py", "python"),
            ("e2e-all.sh", "shell"),
            ("README.md", "markdown"),
            ("Cargo.toml", "cargo"),
            ("config.toml", "toml"),
        ] {
            let resolved: &PathBuf = icon_theme
                .resolve_file_icon_path(file_name, ThemeMode::Light)
                .unwrap_or_else(|| panic!("expected icon for {file_name}"));
            let fname: &str = resolved
                .file_name()
                .and_then(|s: &OsStr| s.to_str())
                .unwrap_or("");
            assert!(
                fname.contains(expected_sub),
                "expected {file_name} -> *{expected_sub}*, got {fname}"
            );
        }
        for (folder_name, expanded, expected_sub) in [
            (".github", false, "github"),
            ("cli", false, "cli"),
            ("dist", false, "dist"),
            ("docs", false, "docs"),
            ("scripts", false, "script"),
            ("test", true, "test_opened"),
            ("src", false, "src"),
            ("ui", false, "component"),
            ("assets", false, "asset"),
            ("target", false, "dist"),
            ("protocol", false, "default_folder.svg"),
            ("protocol", true, "default_folder_opened.svg"),
        ] {
            let resolved: &PathBuf = icon_theme
                .resolve_folder_icon_path(folder_name, expanded, false, ThemeMode::Light)
                .unwrap_or_else(|| panic!("expected folder icon for {folder_name}"));
            let fname: &str = resolved
                .file_name()
                .and_then(|s: &OsStr| s.to_str())
                .unwrap_or("");
            assert!(
                fname.contains(expected_sub),
                "expected folder {folder_name} (expanded={expanded}) -> *{expected_sub}*, got {fname}"
            );
        }
        let normal_px: VscodeRasterIcon =
            VscodeIconTheme::rasterize_svg_icon(rust_light, VSCODE_EXPLORER_ICON_RASTER_PX, false)
                .expect("rasterized rust svg");
        let dimmed_px: VscodeRasterIcon =
            VscodeIconTheme::rasterize_svg_icon(rust_light, VSCODE_EXPLORER_ICON_RASTER_PX, true)
                .expect("rasterized dimmed rust svg");
        assert_eq!(normal_px.get_width(), VSCODE_EXPLORER_ICON_RASTER_PX);
        assert_eq!(
            normal_px.get_pixels().len(),
            (VSCODE_EXPLORER_ICON_RASTER_PX * VSCODE_EXPLORER_ICON_RASTER_PX * 4) as usize
        );
        let max_alpha_norm: u8 = normal_px
            .get_pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c: &[u8; 4]| c[3])
            .max()
            .unwrap_or(0);
        let max_alpha_dim: u8 = dimmed_px
            .get_pixels()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c: &[u8; 4]| c[3])
            .max()
            .unwrap_or(0);
        assert!(max_alpha_norm >= 200);
        assert!(max_alpha_dim > 0 && max_alpha_dim < max_alpha_norm);
    }
}

#[test]
fn vscode_explorer_mounts_rows_and_dispatches_clicks_in_light_and_dark() {
    let icon_theme: Arc<VscodeIconTheme> = VscodeIconTheme::active();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        ReactiveRuntime::reset();
        let palette: VscodeExplorerPalette = VscodeIconTheme::active_explorer_palette(mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(320, 480).clone());
        let _: &mut AppConfig = config.set_mode(AppMode::Headless);
        let mut app: App = App::new(config).expect("headless app");
        let clicked: Rc<RefCell<Option<(String, bool)>>> = Rc::new(RefCell::new(None));
        let clicked_cb: Rc<RefCell<Option<(String, bool)>>> = Rc::clone(&clicked);
        let theme_for_mount: Arc<VscodeIconTheme> = Arc::clone(&icon_theme);
        let root_id: NodeId = app.mount(move || {
            let sample_rows: Vec<EuvVscodeExplorerRow> = vec![
                EuvVscodeExplorerRow::new(
                    "target".to_string(),
                    "target".to_string(),
                    String::new(),
                    0,
                    true,
                    false,
                    VscodeGitStatus::Ignored,
                ),
                EuvVscodeExplorerRow::new(
                    "scripts".to_string(),
                    "scripts".to_string(),
                    String::new(),
                    0,
                    true,
                    true,
                    VscodeGitStatus::StagedModified,
                ),
                EuvVscodeExplorerRow::new(
                    "scripts/e2e-all.sh".to_string(),
                    "e2e-all.sh".to_string(),
                    String::new(),
                    1,
                    false,
                    false,
                    VscodeGitStatus::StagedModified,
                ),
                EuvVscodeExplorerRow::new(
                    "ui/src/impl.rs".to_string(),
                    "impl.rs".to_string(),
                    String::new(),
                    2,
                    false,
                    false,
                    VscodeGitStatus::Clean,
                ),
            ];
            let mounted: Vec<NodeId> = VscodeIconTheme::mount_explorer_rows(
                &sample_rows,
                Some("scripts/e2e-all.sh"),
                mode,
                palette,
                &theme_for_mount,
                move |path: &str, is_dir: bool| {
                    *clicked_cb.borrow_mut() = Some((path.to_string(), is_dir));
                },
            );
            let col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Paint::Background(palette.get_sidebar_bg())
            };
            let container: NodeId = view! {
                column {
                    style: col_style
                }
            };
            let scene: SceneHandle = Context::current().get_scene().clone();
            scene.with_write(
                |tree: &mut SceneTree| {
                    for child in mounted {
                        tree.append_child(container, child);
                    }
                },
                (),
            );
            container
        });
        let _: FrameStats = app.step_frame().expect("vscode explorer frame");
        let child_rows: Vec<NodeId> = app
            .get_scene()
            .with_read(|tree: &SceneTree| tree.children_vec(root_id), Vec::new());
        assert_eq!(child_rows.len(), 4);
        let row_h: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.node_screen_bounds(child_rows[2])
                    .map(|r: Rect| r.get_height())
                    .unwrap_or(0.0)
            },
            0.0,
        );
        assert!((row_h - VSCODE_EXPLORER_ROW_HEIGHT).abs() <= 0.5);
        let _: bool = fire_node_event(
            &app,
            Event::new(child_rows[2], EventKind::Click(Point::default())),
        );
        assert_eq!(
            *clicked.borrow(),
            Some(("scripts/e2e-all.sh".to_string(), false))
        );
    }
}

#[test]
fn ai_chat_message_containers_auto_fit_text_width_height_and_streaming_growth() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 960).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let user_short_sig: Signal<String> = Signal::new("你好".to_string());
    let user_idle_sig: Signal<bool> = Signal::new(false);
    let asst_short_sig: Signal<String> = Signal::new("已收到".to_string());
    let asst_rich_sig: Signal<String> = Signal::new("**已收到**".to_string());
    let asst_long_sig: Signal<String> = Signal::new(
        "这是一段较长的中文与 Markdown 混合回答，用于验证对话气泡容器在面对多行自然换行段落、**强调语法** 以及代码块时能够平滑扩展至最大阅读宽度并自动增高，绝不发生文字裁切或溢出。\n\n```rust\nfn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}\n```"
            .to_string(),
    );
    let asst_idle_sig: Signal<bool> = Signal::new(false);
    let stream_content_sig: Signal<String> = Signal::new("Hi".to_string());
    let stream_active_sig: Signal<bool> = Signal::new(true);
    let lane_nodes_cell: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let lane_nodes_mount: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&lane_nodes_cell);
    let _root_id: NodeId = app.mount(move || {
        let user_short: NodeId =
            EuvChatMessage::new(ChatRole::User, user_short_sig, user_idle_sig, tokens)
                .author("You")
                .mount();
        let asst_short: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, asst_short_sig, asst_idle_sig, tokens)
                .author("Agent")
                .mount();
        let asst_rich: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, asst_rich_sig, asst_idle_sig, tokens)
                .author("Agent")
                .mount();
        let asst_long: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, asst_long_sig, asst_idle_sig, tokens)
                .author("Agent")
                .mount();
        let stream_msg: NodeId = EuvChatMessage::new(
            ChatRole::Assistant,
            stream_content_sig,
            stream_active_sig,
            tokens,
        )
        .author("Agent")
        .mount();
        *lane_nodes_mount.borrow_mut() =
            vec![user_short, asst_short, asst_rich, asst_long, stream_msg];
        let lane_st: Style = style! {
            Width::Size(Length::Number(900.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
            Space::Padding(Edges::all(SPACE_SM))
        };
        view! {
            column {
                style: lane_st
                { user_short }
                { asst_short }
                { asst_rich }
                { asst_long }
                { stream_msg }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame 1");
    let measure_bubble = move |app_ref: &App, msg_root: NodeId| -> Rect {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(msg_root);
                let bubble_id: NodeId = kids[1];
                tree.node_screen_bounds(bubble_id).unwrap_or_default()
            },
            Rect::default(),
        )
    };
    let nodes: Vec<NodeId> = lane_nodes_cell.borrow().clone();
    let user_short_b: Rect = measure_bubble(&app, nodes[0]);
    let asst_short_b: Rect = measure_bubble(&app, nodes[1]);
    let asst_rich_b: Rect = measure_bubble(&app, nodes[2]);
    let asst_long_b: Rect = measure_bubble(&app, nodes[3]);
    let stream_b_1: Rect = measure_bubble(&app, nodes[4]);
    let _: bool = stream_content_sig.set(
        "Streaming response expanding across multiple lines with **bold highlights** and CJK characters to verify live dynamic width and height growth inside the assistant bubble container.\n\n第二段继续补充更多说明内容，确保流式输出期间气泡高度持续平滑增长。"
            .to_string(),
    );
    let _: FrameStats = app.step_frame().expect("frame 2");
    let stream_b_2: Rect = measure_bubble(&app, nodes[4]);
    let _: bool = stream_active_sig.set(false);
    let _: FrameStats = app.step_frame().expect("frame 3");
    let stream_b_3: Rect = measure_bubble(&app, nodes[4]);
    let _: bool = user_short_sig.set(
        "现在用户消息突然变长了很多很多文字，用来验证 DIRTY_TEXT 失效后文本宽度与换行高度都会立即更新。"
            .to_string(),
    );
    let _: FrameStats = app.step_frame().expect("frame 4");
    let user_grown_b: Rect = measure_bubble(&app, nodes[0]);
    println!(
        "CHAT_AUTOFIT user_short=({:.1},{:.1}) asst_short=({:.1},{:.1}) asst_rich=({:.1},{:.1}) asst_long=({:.1},{:.1}) stream1=({:.1},{:.1}) stream2=({:.1},{:.1}) stream3=({:.1},{:.1}) user_grown=({:.1},{:.1})",
        user_short_b.get_width(),
        user_short_b.get_height(),
        asst_short_b.get_width(),
        asst_short_b.get_height(),
        asst_rich_b.get_width(),
        asst_rich_b.get_height(),
        asst_long_b.get_width(),
        asst_long_b.get_height(),
        stream_b_1.get_width(),
        stream_b_1.get_height(),
        stream_b_2.get_width(),
        stream_b_2.get_height(),
        stream_b_3.get_width(),
        stream_b_3.get_height(),
        user_grown_b.get_width(),
        user_grown_b.get_height(),
    );
    assert!(
        user_short_b.get_width() > 30.0 && user_short_b.get_width() < 220.0,
        "user_short={user_short_b:?} asst_short={asst_short_b:?} asst_rich={asst_rich_b:?} asst_long={asst_long_b:?} stream1={stream_b_1:?} stream2={stream_b_2:?} stream3={stream_b_3:?} user_grown={user_grown_b:?}"
    );
    assert!(
        user_short_b.get_height() >= 24.0 && user_short_b.get_height() <= 68.0,
        "user_short height out of range: {user_short_b:?}"
    );
    assert!(
        asst_short_b.get_width() > 30.0 && asst_short_b.get_width() < 240.0,
        "asst_short={asst_short_b:?} asst_rich={asst_rich_b:?} asst_long={asst_long_b:?} stream1={stream_b_1:?} stream2={stream_b_2:?} stream3={stream_b_3:?}"
    );
    assert!(
        asst_short_b.get_height() >= 24.0 && asst_short_b.get_height() <= 68.0,
        "asst_short height out of range: {asst_short_b:?}"
    );
    assert!(
        asst_rich_b.get_width() > 30.0 && asst_rich_b.get_width() < 240.0,
        "asst_rich width out of range: {asst_rich_b:?}"
    );
    assert!(
        asst_rich_b.get_height() >= 24.0 && asst_rich_b.get_height() <= 68.0,
        "asst_rich height out of range: {asst_rich_b:?}"
    );
    assert!(
        asst_long_b.get_width() > asst_short_b.get_width() * 2.0,
        "asst_long should expand wider than short bubble: long={asst_long_b:?} short={asst_short_b:?}"
    );
    assert!(
        asst_long_b.get_width() <= 900.0,
        "asst_long should never overflow viewport: {asst_long_b:?}"
    );
    assert!(
        asst_long_b.get_height() > asst_short_b.get_height() * 1.8,
        "asst_long should grow taller than short bubble: long={asst_long_b:?} short={asst_short_b:?}"
    );
    assert!(
        stream_b_1.get_width() > 24.0 && stream_b_1.get_width() < 220.0,
        "stream initial bubble should shrink-wrap: {stream_b_1:?}"
    );
    assert!(
        stream_b_2.get_width() > stream_b_1.get_width() * 1.8,
        "stream bubble should widen on chunk growth: before={stream_b_1:?} after={stream_b_2:?}"
    );
    assert!(
        stream_b_2.get_height() > stream_b_1.get_height() * 1.5,
        "stream bubble should grow taller on chunk growth: before={stream_b_1:?} after={stream_b_2:?}"
    );
    assert!(
        stream_b_3.get_height() <= stream_b_2.get_height(),
        "stream bubble should not gain phantom height after finishing: streaming={stream_b_2:?} finished={stream_b_3:?}"
    );
    assert!(
        user_grown_b.get_width() > user_short_b.get_width() * 2.0,
        "user bubble should grow when content_sig updates: before={user_short_b:?} after={user_grown_b:?}"
    );
}

#[test]
fn streaming_markdown_supports_rich_inline_html_highlight_details_live_html_fence_and_in_place_tail_reuse()
 {
    let hl_heal: HealedMarkdownTail = heal_streaming_markdown("Key ==streaming highlight");
    assert!(hl_heal.get_healed_inline_emphasis());
    assert!(hl_heal.get_healed().ends_with("=="));
    let partial_html_tag: HealedMarkdownTail = heal_streaming_markdown("Next block <detai");
    assert!(!partial_html_tag.get_healed().contains("<detai"));
    let math_lt: HealedMarkdownTail = heal_streaming_markdown("Check a < b");
    assert!(math_lt.get_healed().contains("a < b"));
    let html_fence_open: HealedMarkdownTail =
        heal_streaming_markdown("```html\n<div>Streaming HTML");
    assert!(html_fence_open.get_is_open_code_fence());
    assert!(html_fence_open.get_is_open_diagram_fence());
    assert_eq!(html_fence_open.get_open_fence_lang().as_str(), "html");
    let details_open: HealedMarkdownTail =
        heal_streaming_markdown("<details open><summary>Notes</summary>\nPending line");
    assert!(details_open.get_healed().contains("</details>"));
    let rich_doc: &str = concat!(
        "# Rich ==Heading== with `code`\n\n",
        "Use <kbd>Cmd</kbd>+<kbd>K</kbd>, ==highlighted==, <u>underlined</u>, <mark>marked</mark>, H<sub>2</sub>O, and 2<sup>10</sup>.\n\n",
        "<details open>\n<summary>Architecture FAQ</summary>\nZero-churn in-place tail updates.\n</details>\n\n",
        "```html\n<div style=\"padding: 8px; border: 1px solid #2563eb;\"><strong>Native Card</strong><progress value=\"80\" max=\"100\"></progress></div>\n```\n"
    );
    let parsed: StreamingMarkdownParser = StreamingMarkdownParser::parse_full(rich_doc);
    assert!(
        parsed
            .get_committed_blocks()
            .iter()
            .any(|blk: &StreamingMdBlock| {
                matches!(
                    blk.get_kind(),
                    StreamingMdBlockKind::Details { is_open: true, .. }
                )
            })
    );
    assert!(
        parsed
            .get_committed_blocks()
            .iter()
            .any(|blk: &StreamingMdBlock| {
                matches!(blk.get_kind(), StreamingMdBlockKind::Html { .. })
            })
    );
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 720).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let content_sig: Signal<String> = Signal::new("# Title\n\nHello".to_string());
    let streaming_sig: Signal<bool> = Signal::new(true);
    let root_id: NodeId =
        app.mount(move || EuvStreamingMarkdown::new(content_sig, streaming_sig, tokens).mount());
    let _: FrameStats = app.step_frame().expect("in-place frame 1");
    let first_tail_text_node: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let tail_host: NodeId = tree.children_vec(col_id)[1];
            tree.children_vec(tail_host)[0]
        },
        NodeId::default(),
    );
    let _: bool = content_sig.set("# Title\n\nHello streaming world".to_string());
    let _: FrameStats = app.step_frame().expect("in-place frame 2");
    let (second_tail_text_node, tail_text_val): (NodeId, String) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let tail_host: NodeId = tree.children_vec(col_id)[1];
            let tid: NodeId = tree.children_vec(tail_host)[0];
            let val: String = tree
                .get_node(tid)
                .and_then(|n: &SceneNode| match n.get_kind() {
                    NodeKind::Text(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            (tid, val)
        },
        (NodeId::default(), String::new()),
    );
    assert_eq!(
        second_tail_text_node, first_tail_text_node,
        "plain-text streaming tail must mutate NodeKind::Text in-place with zero node churn"
    );
    assert_eq!(tail_text_val, "Hello streaming world");
    let _: bool = content_sig.set(rich_doc.to_string());
    let _: bool = streaming_sig.set(false);
    let _: FrameStats = app.step_frame().expect("rich doc frame");
    let rendered_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    let joined: String = rendered_texts.join("\n");
    assert!(joined.contains("Heading"));
    assert!(joined.contains("Cmd"));
    assert!(joined.contains("highlighted"));
    assert!(joined.contains("Architecture FAQ"));
    assert!(joined.contains("Native Card"));
    assert!(joined.contains("80%"));
}

#[test]
fn streaming_inline_html_parses_nested_markup_and_anchor_attribute_forms() {
    let cases: Vec<(&str, Vec<StreamingMdInline>)> = vec![
        (
            "<b>Bold <em>nested</em></b>",
            vec![StreamingMdInline::Bold("Bold <em>nested</em>".to_string())],
        ),
        (
            "<em>Italic</em>",
            vec![StreamingMdInline::Italic("Italic".to_string())],
        ),
        (
            "<del>Deleted</del>",
            vec![StreamingMdInline::Strike("Deleted".to_string())],
        ),
        (
            "<code>let x = 1;</code>",
            vec![StreamingMdInline::Code("let x = 1;".to_string())],
        ),
        (
            "<a href=\"https://example.com/double\">Double</a>",
            vec![StreamingMdInline::Link {
                label: "Double".to_string(),
                url: "https://example.com/double".to_string(),
            }],
        ),
        (
            "<a href='https://example.com/single'>Single</a>",
            vec![StreamingMdInline::Link {
                label: "Single".to_string(),
                url: "https://example.com/single".to_string(),
            }],
        ),
        (
            "<a href=https://example.com/bare>Bare</a>",
            vec![StreamingMdInline::Link {
                label: "Bare".to_string(),
                url: "https://example.com/bare".to_string(),
            }],
        ),
        (
            "<a>No target</a>",
            vec![StreamingMdInline::Link {
                label: "No target".to_string(),
                url: String::new(),
            }],
        ),
        ("<br>", vec![StreamingMdInline::HardBreak]),
        (
            "<> <mark/> <custom>literal</custom>",
            vec![StreamingMdInline::Text(
                "<> <mark/> <custom>literal</custom>".to_string(),
            )],
        ),
    ];
    for (source, expected) in cases.into_iter() {
        assert_eq!(parse_streaming_inlines(source), expected, "{source}");
    }
}

#[test]
fn streaming_parser_preserves_text_around_closed_and_unclosed_reasoning_details() {
    let think_crlf: StreamingMarkdownParser =
        StreamingMarkdownParser::parse_full("<think>Done</think>  \r\nAfter think\n");
    assert_eq!(think_crlf.get_committed_blocks().len(), 2);
    match think_crlf.get_committed_blocks()[0].get_kind() {
        StreamingMdBlockKind::Thinking {
            content,
            is_open,
            elapsed_ms,
        } => {
            assert_eq!(content.as_str(), "Done");
            assert!(!is_open);
            assert_eq!(*elapsed_ms, 0);
        }
        other => panic!("expected thinking block, got {other:?}"),
    }
    match think_crlf.get_committed_blocks()[1].get_kind() {
        StreamingMdBlockKind::Paragraph(inlines) => assert_eq!(
            inlines,
            &vec![StreamingMdInline::Text("After think".to_string())]
        ),
        other => panic!("expected following paragraph, got {other:?}"),
    }
    let think_same_line: StreamingMarkdownParser =
        StreamingMarkdownParser::parse_full("<think>Done</think>rest\n");
    assert_eq!(think_same_line.get_committed_blocks().len(), 2);
    assert!(matches!(
        think_same_line.get_committed_blocks()[1].get_kind(),
        StreamingMdBlockKind::Paragraph(inlines)
            if inlines == &vec![StreamingMdInline::Text("rest".to_string())]
    ));
    let think_open: StreamingMarkdownParser =
        StreamingMarkdownParser::parse_full("<think>Open reasoning");
    assert_eq!(think_open.get_committed_blocks().len(), 1);
    assert!(matches!(
        think_open.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::Thinking {
            content,
            is_open: false,
            ..
        } if content == "Open reasoning"
    ));
    let details_summary: StreamingMarkdownParser = StreamingMarkdownParser::parse_full(
        "<details open>Before<summary>Summary</summary>After</details> \r\nAfter details\n",
    );
    assert_eq!(details_summary.get_committed_blocks().len(), 2);
    match details_summary.get_committed_blocks()[0].get_kind() {
        StreamingMdBlockKind::Details {
            summary,
            body,
            is_open,
        } => {
            assert_eq!(summary.as_str(), "Summary");
            assert_eq!(body.as_str(), "Before\nAfter");
            assert!(is_open);
        }
        other => panic!("expected details block, got {other:?}"),
    }
    let details_same_line: StreamingMarkdownParser =
        StreamingMarkdownParser::parse_full("<details>Body</details>rest\n");
    assert_eq!(details_same_line.get_committed_blocks().len(), 2);
    assert!(matches!(
        details_same_line.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::Details {
            summary,
            body,
            is_open: false,
        } if summary == "Details" && body == "Body"
    ));
    assert!(matches!(
        details_same_line.get_committed_blocks()[1].get_kind(),
        StreamingMdBlockKind::Paragraph(inlines)
            if inlines == &vec![StreamingMdInline::Text("rest".to_string())]
    ));
    let details_open: StreamingMarkdownParser =
        StreamingMarkdownParser::parse_full("<details open>Pending body");
    assert_eq!(details_open.get_committed_blocks().len(), 1);
    assert!(matches!(
        details_open.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::Details {
            summary,
            body,
            is_open: true,
        } if summary == "Details" && body == "Pending body"
    ));
    let paragraph_then_details: StreamingMarkdownParser =
        StreamingMarkdownParser::parse_full("Intro\n<details open>Body</details>\n");
    assert_eq!(paragraph_then_details.get_committed_blocks().len(), 2);
    assert!(matches!(
        paragraph_then_details.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::Paragraph(_)
    ));
    assert!(matches!(
        paragraph_then_details.get_committed_blocks()[1].get_kind(),
        StreamingMdBlockKind::Details { .. }
    ));
    let paragraph_then_literal_tag: StreamingMarkdownParser =
        StreamingMarkdownParser::parse_full("Intro\n<custom>literal</custom>\n");
    assert_eq!(paragraph_then_literal_tag.get_committed_blocks().len(), 1);
    assert!(matches!(
        paragraph_then_literal_tag.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::Paragraph(inlines)
            if inlines
                == &vec![StreamingMdInline::Text(
                    "Intro <custom>literal</custom>".to_string()
                )]
    ));
}

#[test]
fn streaming_parser_waits_for_details_newline_and_requires_matching_fence_length() {
    let mut details_parser: StreamingMarkdownParser = StreamingMarkdownParser::new();
    let before_newline: StreamingParseDelta = details_parser.push_chunk("<details>Body</details>");
    assert_eq!(before_newline.get_newly_committed_count(), 0);
    assert!(details_parser.get_committed_blocks().is_empty());
    assert_eq!(details_parser.get_healed_tail_blocks().len(), 1);
    let after_newline: StreamingParseDelta = details_parser.push_chunk("\n");
    assert_eq!(after_newline.get_newly_committed_count(), 1);
    assert!(matches!(
        details_parser.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::Details {
            summary,
            body,
            is_open: false,
        } if summary == "Details" && body == "Body"
    ));
    let mut fence_parser: StreamingMarkdownParser = StreamingMarkdownParser::new();
    let open_delta: StreamingParseDelta = fence_parser.push_chunk("````rust\nfn main() {");
    assert_eq!(open_delta.get_newly_committed_count(), 0);
    assert!(fence_parser.get_committed_blocks().is_empty());
    assert!(matches!(
        fence_parser.get_healed_tail_blocks()[0].get_kind(),
        StreamingMdBlockKind::CodeFence {
            language,
            code,
            is_streaming_open: true,
            ..
        } if language == "rust" && code == "fn main() {"
    ));
    let short_close_delta: StreamingParseDelta = fence_parser.push_chunk("\n```\n");
    assert_eq!(short_close_delta.get_newly_committed_count(), 0);
    assert!(fence_parser.get_committed_blocks().is_empty());
    let matching_close_delta: StreamingParseDelta = fence_parser.push_chunk("````\n");
    assert_eq!(matching_close_delta.get_newly_committed_count(), 1);
    assert!(matches!(
        fence_parser.get_committed_blocks()[0].get_kind(),
        StreamingMdBlockKind::CodeFence {
            language,
            code,
            is_streaming_open: false,
            ..
        } if language == "rust" && code == "fn main() {\n```"
    ));
}

#[test]
fn healer_closes_details_inside_fences_and_math_and_ignores_broken_tag_prefixes() {
    let closed_details: HealedMarkdownTail =
        heal_streaming_markdown("<details><summary>S</summary>Body</details>");
    assert_eq!(
        closed_details.get_healed(),
        "<details><summary>S</summary>Body</details>"
    );
    let fenced_details: HealedMarkdownTail =
        heal_streaming_markdown("<details open>\n```rust\nlet x: usize = 1;");
    assert!(fenced_details.get_is_open_code_fence());
    assert!(fenced_details.get_healed().ends_with("```\n</details>"));
    let math_details: HealedMarkdownTail = heal_streaming_markdown("<details open>\n$$\nx + y");
    assert!(math_details.get_is_open_display_math());
    assert!(math_details.get_healed().ends_with("$$\n</details>"));
    let balanced_highlight: HealedMarkdownTail = heal_streaming_markdown("Key ==highlight== done");
    assert!(!balanced_highlight.get_healed_inline_emphasis());
    assert_eq!(balanced_highlight.get_healed(), "Key ==highlight== done");
    let partial_closing_tag: HealedMarkdownTail = heal_streaming_markdown("Hello </thi");
    assert_eq!(partial_closing_tag.get_healed(), "Hello ");
    let invalid_closing_tag: HealedMarkdownTail = heal_streaming_markdown("Hello </1");
    assert_eq!(invalid_closing_tag.get_healed(), "Hello </1");
    let bare_less_than: HealedMarkdownTail = heal_streaming_markdown("<");
    assert_eq!(bare_less_than.get_healed(), "<");
    let comparison: HealedMarkdownTail = heal_streaming_markdown("Check a < b");
    assert_eq!(comparison.get_healed(), "Check a < b");
    let non_tag: HealedMarkdownTail = heal_streaming_markdown("Value <3 remains");
    assert_eq!(non_tag.get_healed(), "Value <3 remains");
}

#[test]
fn streaming_widget_renders_rich_headings_and_toggles_details_and_links() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let primary: Color = tokens.get_palette().get_primary();
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 720).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let content_sig: Signal<String> = Signal::new(
        concat!(
            "# *Italic* ***BoldItalic*** [Docs](https://example.com) Note[^f1] ![Alt](https://example.com/a.png)\n\n",
            "Visit [Guide](https://example.com/guide) and ==highlight==.\n\n",
            "<details>\n<summary>Collapsed</summary>\nHidden body\n</details>\n\n",
            "<details open>\n<summary></summary>\nNo summary body\n</details>\n"
        )
        .to_string(),
    );
    let streaming_sig: Signal<bool> = Signal::new(false);
    let clicked_link: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let clicked_link_cb: Rc<RefCell<Option<String>>> = Rc::clone(&clicked_link);
    let root_id: NodeId = app.mount(move || {
        EuvStreamingMarkdown::new(content_sig, streaming_sig, tokens)
            .on_link_click(move |url: &str| {
                if let Ok(mut guard) = clicked_link_cb.try_borrow_mut() {
                    *guard = Some(url.to_string());
                }
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("rich heading frame");
    let rendered_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    for expected in [
        "Italic",
        "BoldItalic",
        "Docs",
        "[^f1]",
        "Alt",
        "Guide",
        "highlight",
        "Collapsed",
        "Hidden body",
        "Details",
        "No summary body",
    ] {
        assert!(
            rendered_texts.iter().any(|text: &String| text == expected),
            "missing rendered text {expected:?}: {rendered_texts:?}"
        );
    }
    let heading_styles: (bool, bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let italic: bool =
                find_text_node_by_value(tree, root_id, "Italic").is_some_and(|id: NodeId| {
                    tree.get_node(id)
                        .is_some_and(|node: &SceneNode| node.style_ref().get_text().get_italic())
                });
            let bold_italic: bool = find_text_node_by_value(tree, root_id, "BoldItalic")
                .is_some_and(|id: NodeId| {
                    tree.get_node(id).is_some_and(|node: &SceneNode| {
                        node.style_ref().get_text().get_italic()
                            && node.style_ref().get_text().get_weight() == FontWeight::Bold
                    })
                });
            let link_primary: bool =
                find_text_node_by_value(tree, root_id, "Docs").is_some_and(|id: NodeId| {
                    tree.get_node(id).is_some_and(|node: &SceneNode| {
                        node.style_ref().get_text().get_color() == primary
                    })
                });
            (italic, bold_italic, link_primary)
        },
        (false, false, false),
    );
    assert_eq!(heading_styles, (true, true, true));
    let guide_button: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_button_by_label(tree, root_id, "Guide"),
            None,
        )
        .expect("guide link button");
    let _: bool = fire_node_event(
        &app,
        Event::new(guide_button, EventKind::Click(Point::default())),
    );
    assert_eq!(
        clicked_link.borrow().as_deref(),
        Some("https://example.com/guide")
    );
    let (details_id, body_id, show_button): (NodeId, NodeId, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let details: NodeId = find_node_by_a11y_label(tree, root_id, "Collapsible details")
                .expect("details card");
            let body_text: NodeId =
                find_text_node_by_value(tree, details, "Hidden body").expect("details body text");
            let body: NodeId = tree
                .get_node(body_text)
                .and_then(SceneNode::parent_id)
                .expect("details body container");
            let show: NodeId = find_button_by_label(tree, details, "Show").expect("show button");
            (details, body, show)
        },
        (NodeId::default(), NodeId::default(), NodeId::default()),
    );
    let initial_display: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(body_id)
                .map(|node: &SceneNode| node.style_ref().get_layout().get_display())
                .unwrap_or(Display::None)
        },
        Display::None,
    );
    assert_eq!(initial_display, Display::None);
    let _: bool = fire_node_event(
        &app,
        Event::new(show_button, EventKind::Click(Point::default())),
    );
    let _: FrameStats = app.step_frame().expect("details expanded frame");
    let expanded_state: (Display, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut texts: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, details_id, &mut texts);
            (
                tree.get_node(body_id)
                    .map(|node: &SceneNode| node.style_ref().get_layout().get_display())
                    .unwrap_or(Display::None),
                texts.iter().any(|text: &String| text == "Hide"),
            )
        },
        (Display::None, false),
    );
    assert_eq!(expanded_state, (Display::Flex, true));
    let _: bool = fire_node_event(
        &app,
        Event::new(show_button, EventKind::Click(Point::default())),
    );
    let _: FrameStats = app.step_frame().expect("details collapsed frame");
    let collapsed_state: (Display, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut texts: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, details_id, &mut texts);
            (
                tree.get_node(body_id)
                    .map(|node: &SceneNode| node.style_ref().get_layout().get_display())
                    .unwrap_or(Display::None),
                texts.iter().any(|text: &String| text == "Show"),
            )
        },
        (Display::None, false),
    );
    assert_eq!(collapsed_state, (Display::None, true));
}

#[test]
fn streaming_markdown_in_place_code_block_and_formatted_paragraph_avoid_teardown() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 720).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let content_sig: Signal<String> = Signal::new("# Intro\n\n**Bold** start".to_string());
    let streaming_sig: Signal<bool> = Signal::new(true);
    let copied_buf: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let copied_clone: Rc<RefCell<String>> = Rc::clone(&copied_buf);
    let root_id: NodeId = app.mount(move || {
        EuvStreamingMarkdown::new(content_sig, streaming_sig, tokens)
            .on_copy(move |txt: &str| {
                if let Ok(mut guard) = copied_clone.try_borrow_mut() {
                    guard.clear();
                    guard.push_str(txt);
                }
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("formatted tail frame 1");
    let (fmt_row_1, bold_node_1, last_word_1): (NodeId, NodeId, NodeId) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let col_id: NodeId = tree.children_vec(root_id)[0];
                let tail_host: NodeId = tree.children_vec(col_id)[1];
                let row_id: NodeId = tree.children_vec(tail_host)[0];
                let kids: Vec<NodeId> = tree.children_vec(row_id);
                (row_id, kids[0], *kids.last().expect("last word node"))
            },
            (NodeId::default(), NodeId::default(), NodeId::default()),
        );
    let _: bool = content_sig.set("# Intro\n\n**Bold** starting".to_string());
    let _: FrameStats = app.step_frame().expect("formatted tail frame 2");
    let (fmt_row_2, bold_node_2, last_word_2): (NodeId, NodeId, NodeId) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let col_id: NodeId = tree.children_vec(root_id)[0];
                let tail_host: NodeId = tree.children_vec(col_id)[1];
                let row_id: NodeId = tree.children_vec(tail_host)[0];
                let kids: Vec<NodeId> = tree.children_vec(row_id);
                (row_id, kids[0], *kids.last().expect("last word node"))
            },
            (NodeId::default(), NodeId::default(), NodeId::default()),
        );
    assert_eq!(fmt_row_2, fmt_row_1);
    assert_eq!(bold_node_2, bold_node_1);
    assert_eq!(last_word_2, last_word_1);
    let _: bool = content_sig.set("# Intro\n\n**Bold** starting fast tokens".to_string());
    let _: FrameStats = app.step_frame().expect("formatted tail frame 3");
    let (fmt_row_3, bold_node_3, joined_fmt): (NodeId, NodeId, String) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let tail_host: NodeId = tree.children_vec(col_id)[1];
            let row_id: NodeId = tree.children_vec(tail_host)[0];
            let kids: Vec<NodeId> = tree.children_vec(row_id);
            let mut texts: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, row_id, &mut texts);
            (row_id, kids[0], texts.join(""))
        },
        (NodeId::default(), NodeId::default(), String::new()),
    );
    assert_eq!(fmt_row_3, fmt_row_1);
    assert_eq!(bold_node_3, bold_node_1);
    assert!(joined_fmt.contains("starting fast tokens"));
    let mut code_doc: String =
        "# Intro\n\n**Bold** starting fast tokens\n\n```rust\nlet a = 1;".to_string();
    let _: bool = content_sig.set(code_doc.clone());
    let _: FrameStats = app.step_frame().expect("code tail frame 1");
    let (code_card_1, code_text_1): (NodeId, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let tail_host: NodeId = tree.children_vec(col_id)[1];
            let card_id: NodeId = tree.children_vec(tail_host)[0];
            let body_col: NodeId = tree.children_vec(card_id)[2];
            let text_id: NodeId = tree.children_vec(body_col)[0];
            (card_id, text_id)
        },
        (NodeId::default(), NodeId::default()),
    );
    code_doc.push_str("\nlet b = 2;");
    let _: bool = content_sig.set(code_doc.clone());
    let _: FrameStats = app.step_frame().expect("code tail frame 2");
    let (code_card_2, code_text_2, code_val_2, copy_btn): (NodeId, NodeId, String, Option<NodeId>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let col_id: NodeId = tree.children_vec(root_id)[0];
                let tail_host: NodeId = tree.children_vec(col_id)[1];
                let card_id: NodeId = tree.children_vec(tail_host)[0];
                let body_col: NodeId = tree.children_vec(card_id)[2];
                let text_id: NodeId = tree.children_vec(body_col)[0];
                let val: String = tree
                    .get_node(text_id)
                    .and_then(|n: &SceneNode| match n.get_kind() {
                        NodeKind::Text(s) => Some(s.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                let copy_id: Option<NodeId> = find_button_by_label(tree, card_id, "Copy");
                (card_id, text_id, val, copy_id)
            },
            (NodeId::default(), NodeId::default(), String::new(), None),
        );
    assert_eq!(code_card_2, code_card_1);
    assert_eq!(code_text_2, code_text_1);
    assert_eq!(code_val_2, "let a = 1;\nlet b = 2;");
    let copy_btn_id: NodeId = copy_btn.expect("streaming code copy button");
    let _: bool = fire_node_event(
        &app,
        Event::new(copy_btn_id, EventKind::Click(Point::default())),
    );
    assert_eq!(copied_buf.borrow().as_str(), "let a = 1;\nlet b = 2;");
    code_doc.push_str("\n```\n");
    let _: bool = content_sig.set(code_doc);
    let _: bool = streaming_sig.set(false);
    let _: FrameStats = app.step_frame().expect("code committed frame");
    let committed_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let committed_host: NodeId = tree.children_vec(col_id)[0];
            let mut out: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, committed_host, &mut out);
            out
        },
        Vec::new(),
    );
    let committed_joined: String = committed_texts.join(" ");
    assert!(committed_joined.contains("let"));
    assert!(committed_joined.contains("b"));
    ReactiveRuntime::reset();
}

#[test]
fn streaming_markdown_thinking_timer_ticks_only_mutate_header_leaf() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 720).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let content_sig: Signal<String> = Signal::new("<think>Analyzing step 1".to_string());
    let streaming_sig: Signal<bool> = Signal::new(true);
    let thinking_ms_sig: Signal<u64> = Signal::new(1000);
    let root_id: NodeId = app.mount(move || {
        EuvStreamingMarkdown::new(content_sig, streaming_sig, tokens)
            .thinking_elapsed_ms(thinking_ms_sig)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("thinking frame 1");
    let (card_1, header_1, body_1, header_txt_1): (NodeId, NodeId, NodeId, String) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let col_id: NodeId = tree.children_vec(root_id)[0];
                let tail_host: NodeId = tree.children_vec(col_id)[1];
                let card_id: NodeId = tree.children_vec(tail_host)[0];
                let head_row: NodeId = tree.children_vec(card_id)[0];
                let title_wrap: NodeId = tree.children_vec(head_row)[0];
                let header_node: NodeId = tree.children_vec(title_wrap)[1];
                let body_wrap: NodeId = tree.children_vec(card_id)[1];
                let body_node: NodeId = tree.children_vec(body_wrap)[0];
                let h_txt: String = tree
                    .get_node(header_node)
                    .and_then(|n: &SceneNode| match n.get_kind() {
                        NodeKind::Text(s) => Some(s.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                (card_id, header_node, body_node, h_txt)
            },
            (
                NodeId::default(),
                NodeId::default(),
                NodeId::default(),
                String::new(),
            ),
        );
    assert_eq!(header_txt_1, "Thinking... (1.0s)");
    let _: bool = thinking_ms_sig.set(2400);
    let _: FrameStats = app.step_frame().expect("thinking timer tick frame");
    let (card_2, header_2, body_2, header_txt_2): (NodeId, NodeId, NodeId, String) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let col_id: NodeId = tree.children_vec(root_id)[0];
                let tail_host: NodeId = tree.children_vec(col_id)[1];
                let card_id: NodeId = tree.children_vec(tail_host)[0];
                let head_row: NodeId = tree.children_vec(card_id)[0];
                let title_wrap: NodeId = tree.children_vec(head_row)[0];
                let header_node: NodeId = tree.children_vec(title_wrap)[1];
                let body_wrap: NodeId = tree.children_vec(card_id)[1];
                let body_node: NodeId = tree.children_vec(body_wrap)[0];
                let h_txt: String = tree
                    .get_node(header_node)
                    .and_then(|n: &SceneNode| match n.get_kind() {
                        NodeKind::Text(s) => Some(s.clone()),
                        _ => None,
                    })
                    .unwrap_or_default();
                (card_id, header_node, body_node, h_txt)
            },
            (
                NodeId::default(),
                NodeId::default(),
                NodeId::default(),
                String::new(),
            ),
        );
    assert_eq!(card_2, card_1);
    assert_eq!(header_2, header_1);
    assert_eq!(body_2, body_1);
    assert_eq!(header_txt_2, "Thinking... (2.4s)");
    let _: bool = content_sig.set("<think>Analyzing step 1 and step 2".to_string());
    let _: FrameStats = app.step_frame().expect("thinking body append frame");
    let (card_3, body_3, body_txt_3): (NodeId, NodeId, String) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let tail_host: NodeId = tree.children_vec(col_id)[1];
            let card_id: NodeId = tree.children_vec(tail_host)[0];
            let body_wrap: NodeId = tree.children_vec(card_id)[1];
            let body_node: NodeId = tree.children_vec(body_wrap)[0];
            let b_txt: String = tree
                .get_node(body_node)
                .and_then(|n: &SceneNode| match n.get_kind() {
                    NodeKind::Text(s) => Some(s.clone()),
                    _ => None,
                })
                .unwrap_or_default();
            (card_id, body_node, b_txt)
        },
        (NodeId::default(), NodeId::default(), String::new()),
    );
    assert_eq!(card_3, card_1);
    assert_eq!(body_3, body_1);
    assert_eq!(body_txt_3, "Analyzing step 1 and step 2");
    let _: bool = thinking_ms_sig.set(3100);
    let _: bool =
        content_sig.set("<think>Analyzing step 1 and step 2</think>\nFinal answer.".to_string());
    let _: bool = streaming_sig.set(false);
    let _: FrameStats = app.step_frame().expect("thinking closed frame");
    let _: bool = thinking_ms_sig.set(9900);
    let _: FrameStats = app.step_frame().expect("thinking post-close tick frame");
    let final_texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    let joined: String = final_texts.join("\n");
    assert!(joined.contains("Thought for 3.1s"));
    assert!(!joined.contains("9.9s"));
    assert!(joined.contains("Final answer."));
    ReactiveRuntime::reset();
}

#[test]
fn streaming_markdown_incremental_append_long_prefix_and_truncation_reset() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 720).clone());
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).expect("headless app");
    let long_prefix: String =
        "# Long Document\n\n".to_string() + &"Segment alpha beta gamma delta. ".repeat(14);
    let content_sig: Signal<String> = Signal::new(long_prefix.clone());
    let streaming_sig: Signal<bool> = Signal::new(true);
    let root_id: NodeId =
        app.mount(move || EuvStreamingMarkdown::new(content_sig, streaming_sig, tokens).mount());
    let _: FrameStats = app.step_frame().expect("long prefix frame 1");
    let committed_heading_1: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let committed_host: NodeId = tree.children_vec(col_id)[0];
            tree.children_vec(committed_host)[0]
        },
        NodeId::default(),
    );
    let mut appended_doc: String = long_prefix.clone();
    appended_doc.push_str("\n\nSecond streaming paragraph");
    let _: bool = content_sig.set(appended_doc);
    let _: FrameStats = app.step_frame().expect("long prefix append frame 2");
    let committed_heading_2: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_id: NodeId = tree.children_vec(root_id)[0];
            let committed_host: NodeId = tree.children_vec(col_id)[0];
            tree.children_vec(committed_host)[0]
        },
        NodeId::default(),
    );
    assert_eq!(committed_heading_2, committed_heading_1);
    let _: bool = content_sig.set("# Short Reset\n\nTruncated content".to_string());
    let _: FrameStats = app.step_frame().expect("truncated reset frame");
    let after_trunc: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, root_id, &mut out);
            out.join("\n")
        },
        String::new(),
    );
    assert!(after_trunc.contains("Short Reset"));
    assert!(after_trunc.contains("Truncated content"));
    assert!(!after_trunc.contains("Long Document"));
    let _: bool = content_sig.set(String::new());
    let _: bool = streaming_sig.set(false);
    let _: FrameStats = app.step_frame().expect("empty reset frame");
    let after_empty: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<String> = Vec::new();
            collect_all_scene_texts(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(after_empty.is_empty());
    ReactiveRuntime::reset();
}

#[test]
fn chat_message_expands_symmetrically_with_equal_margins_and_zero_text_truncation() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let vp_w: u32 = 360;
    let lane_pad: f32 = 12.0;
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(vp_w, 780)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("symmetric chat card app");
    let user_sig: Signal<String> = Signal::new(
        "请帮我检查这段非常长的中文和英文混合消息在移动端的对话气泡宽度，确保左右边距完全一致并且末尾所有文字都完整换行展示绝对不被截断 END_MARKER_USER."
            .to_string(),
    );
    let asst_sig: Signal<String> = Signal::new(
        "这是一段包含 **加粗关键说明文字内容** 和超长内联代码 `/Users/vshengbro/code/euv-agent/app/src/pages/explorer/fn.rs` 的长回复，验证卡片最大宽度撑满阅读区域且左右间距完全一致，末尾文字绝不截断 END_MARKER_ASST."
            .to_string(),
    );
    let idle_sig: Signal<bool> = Signal::new(false);
    let nodes_slot: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let nodes_set: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&nodes_slot);
    let _: NodeId = app.mount(move || {
        let user_msg: NodeId = EuvChatMessage::new(ChatRole::User, user_sig, idle_sig, tokens)
            .author("You")
            .mount();
        let asst_msg: NodeId = EuvChatMessage::new(ChatRole::Assistant, asst_sig, idle_sig, tokens)
            .author("Agent")
            .mount();
        let user_full: NodeId = EuvChatMessage::new(ChatRole::User, user_sig, idle_sig, tokens)
            .author("You")
            .full_width_bubble(true)
            .mount();
        let asst_full: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, asst_sig, idle_sig, tokens)
                .author("Agent")
                .full_width_bubble(true)
                .mount();
        *nodes_set.borrow_mut() = vec![user_msg, asst_msg, user_full, asst_full];
        let lane_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
            Space::Padding(Edges::new(lane_pad, lane_pad, lane_pad, lane_pad))
        };
        view! {
            column {
                style: lane_st
                { user_msg }
                { asst_msg }
                { user_full }
                { asst_full }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("symmetric chat card frame");
    let inner_lane_w: f32 = (vp_w as f32) - lane_pad * 2.0;
    let nodes: Vec<NodeId> = nodes_slot.borrow().clone();
    for (idx, msg_root) in nodes.into_iter().enumerate() {
        let (bubble_bounds, overflow_nodes): (Rect, Vec<(String, Rect)>) =
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    let bubble_id: NodeId = tree.children_vec(msg_root)[1];
                    let b_rect: Rect = tree.node_screen_bounds(bubble_id).unwrap_or_default();
                    let mut bad: Vec<(String, Rect)> = Vec::new();
                    let mut stack: Vec<NodeId> = tree.children_vec(bubble_id);
                    while let Some(nid) = stack.pop() {
                        stack.extend(tree.children_vec(nid));
                        if let Some(node) = tree.get_node(nid)
                            && let NodeKind::Text(txt) = node.get_kind()
                        {
                            let t_rect: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                            if t_rect.right() > b_rect.right() + 1.5
                                || t_rect.get_x() < b_rect.get_x() - 1.5
                            {
                                bad.push((txt.clone(), t_rect));
                            }
                        }
                    }
                    (b_rect, bad)
                },
                (Rect::default(), Vec::new()),
            );
        let left_margin: f32 = bubble_bounds.get_x();
        let right_margin: f32 = (vp_w as f32) - bubble_bounds.right();
        if idx >= 2 {
            assert!(
                (left_margin - lane_pad).abs() <= 1.0 && (right_margin - lane_pad).abs() <= 1.0,
                "full_width bubble[{idx}] must have exact equal left/right margins ({lane_pad}): left={left_margin:.1}, right={right_margin:.1}, bounds={bubble_bounds:?}"
            );
        } else {
            assert!(
                bubble_bounds.get_width() >= inner_lane_w * 0.93,
                "default bubble[{idx}] must expand past legacy 82%/92% caps toward full lane ({inner_lane_w:.1}): bounds={bubble_bounds:?}"
            );
            assert!(
                left_margin >= lane_pad - 1.0 && right_margin >= lane_pad - 1.0,
                "default bubble[{idx}] must stay within symmetric lane margins: left={left_margin:.1}, right={right_margin:.1}"
            );
        }
        assert!(
            overflow_nodes.is_empty(),
            "bubble[{idx}] text nodes overflowed or clipped bubble bounds {bubble_bounds:?}: {overflow_nodes:?}"
        );
    }
    ReactiveRuntime::reset();
}

#[test]
fn ai_chat_composer_allows_sending_via_enter_and_button_while_streaming() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(720, 480)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("composer stream send app");
    let draft_sig: Signal<String> = Signal::new("follow-up one".to_string());
    let streaming_sig: Signal<bool> = Signal::new(true);
    let sent: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let sent_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&sent);
    let stopped: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let stopped_cb: Rc<Cell<u32>> = Rc::clone(&stopped);
    let root_id: NodeId = app.mount(move || {
        EuvChatComposer::new(draft_sig, streaming_sig, tokens)
            .on_send(move |txt: &str| {
                sent_cb.borrow_mut().push(txt.to_string());
            })
            .on_stop(move || {
                stopped_cb.set(stopped_cb.get() + 1);
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame 1");
    let send_btn: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_node_by_a11y_label(tree, root_id, CHAT_BTN_SEND),
            None,
        )
        .expect("send button visible while streaming with non-empty draft");
    let _: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_node_by_a11y_label(tree, root_id, CHAT_BTN_STOP),
            None,
        )
        .expect("stop button stays visible while streaming");
    let _: bool = fire_node_event(
        &app,
        Event::new(send_btn, EventKind::Click(Point::default())),
    );
    assert_eq!(sent.borrow().as_slice(), &["follow-up one"]);
    assert_eq!(draft_sig.get_untracked(), "");
    let _: FrameStats = app.step_frame().expect("frame 2");
    let _: bool = draft_sig.set("follow-up two".to_string());
    let _: FrameStats = app.step_frame().expect("frame 3");
    let input_node: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_node_by_role(tree, root_id, A11yRole::TextInput),
            None,
        )
        .expect("composer input");
    let _: bool = fire_node_event(
        &app,
        Event::new(
            input_node,
            EventKind::KeyDown(KeyCode::Enter, Modifiers::default()),
        ),
    );
    assert_eq!(
        sent.borrow().as_slice(),
        &["follow-up one", "follow-up two"]
    );
    assert_eq!(draft_sig.get_untracked(), "");
    let _: FrameStats = app.step_frame().expect("frame 4");
    let stop_btn_live: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_node_by_a11y_label(tree, root_id, CHAT_BTN_STOP),
            None,
        )
        .expect("stop button stays live after send");
    let _: bool = fire_node_event(
        &app,
        Event::new(stop_btn_live, EventKind::Click(Point::default())),
    );
    assert_eq!(stopped.get(), 1);
    ReactiveRuntime::reset();
}

#[test]
fn chat_composer_height_accounts_for_soft_wrap_graphemes_and_preedit() {
    ReactiveRuntime::reset();
    let base_h: f32 = compute_composer_height_with_layout("hi", "", 2, 160.0);
    assert_eq!(base_h, CHAT_COMPOSER_MIN_HEIGHT);
    let long_ascii: String = "a".repeat(80);
    let narrow_h: f32 = compute_composer_height_with_layout(long_ascii.as_str(), "", 80, 160.0);
    let wide_h: f32 = compute_composer_height_with_layout(long_ascii.as_str(), "", 80, 800.0);
    assert!(narrow_h > base_h);
    assert!(narrow_h > wide_h);
    assert!(compute_composer_height(long_ascii.as_str()) > base_h);
    assert_eq!(
        compute_composer_height_with_layout(long_ascii.as_str(), "", 80, f32::NAN),
        compute_composer_height(long_ascii.as_str())
    );
    let two_families: &str = "👨\u{200D}👩\u{200D}👧\u{200D}👦👨\u{200D}👩\u{200D}👧\u{200D}👦";
    let three_families: &str = "👨\u{200D}👩\u{200D}👧\u{200D}👦👨\u{200D}👩\u{200D}👧\u{200D}👦👨\u{200D}👩\u{200D}👧\u{200D}👦";
    assert_eq!(
        compute_composer_height_with_layout(two_families, "", two_families.len(), 32.0),
        CHAT_COMPOSER_MIN_HEIGHT
    );
    assert!(
        compute_composer_height_with_layout(three_families, "", three_families.len(), 32.0)
            > CHAT_COMPOSER_MIN_HEIGHT
    );
    assert_eq!(
        compute_composer_height_with_layout("e\u{0301}e\u{0301}", "", 6, 16.0),
        CHAT_COMPOSER_MIN_HEIGHT
    );
    assert!(compute_composer_height_with_layout("你你你", "", 9, 32.0) > CHAT_COMPOSER_MIN_HEIGHT);
    let pe_h: f32 = compute_composer_height_with_layout("你", "世界你好", 1, 32.0);
    assert!(pe_h > CHAT_COMPOSER_MIN_HEIGHT);
    let huge_pe: String = "a\n".repeat(20);
    assert_eq!(
        compute_composer_height_with_layout("x", huge_pe.as_str(), 1, 400.0),
        CHAT_COMPOSER_MAX_HEIGHT
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("composer wrap app");
    let wid: WindowId = app.get_window_state().get_id();
    let draft_sig: Signal<String> = Signal::new(String::new());
    let streaming_sig: Signal<bool> = Signal::new(false);
    let root_id: NodeId =
        app.mount(move || EuvChatComposer::new(draft_sig, streaming_sig, tokens).mount());
    let _: FrameStats = app.step_frame().expect("composer init");
    let input_node: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_node_by_role(tree, root_id, A11yRole::TextInput),
            None,
        )
        .expect("composer input");
    fn read_input_h(a: &App, nid: NodeId) -> f32 {
        a.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(nid).unwrap().get_height(),
            0.0,
        )
    }
    let h0: f32 = read_input_h(&app, input_node);
    assert!((h0 - CHAT_COMPOSER_MIN_HEIGHT).abs() <= 0.5);
    let _: bool = draft_sig.set("word ".repeat(30));
    let _: FrameStats = app.step_frame().expect("composer wrapped");
    let h_wrap: f32 = read_input_h(&app, input_node);
    assert!(h_wrap > h0);
    assert!(h_wrap <= CHAT_COMPOSER_MAX_HEIGHT + 0.5);
    let _: bool = draft_sig.set(String::new());
    let _: FrameStats = app.step_frame().expect("composer cleared");
    assert!((read_input_h(&app, input_node) - CHAT_COMPOSER_MIN_HEIGHT).abs() <= 0.5);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_node));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit("l1\nl2\nl3\nl4\nl5\nl6".to_string(), None),
    ));
    let _: FrameStats = app.step_frame().expect("composer preedit");
    assert!(read_input_h(&app, input_node) > h0);
    app.dispatch_window_event(WindowEvent::Ime(
        wid,
        ImeEvent::Preedit(String::new(), None),
    ));
    let _: FrameStats = app.step_frame().expect("composer preedit cleared");
    assert!((read_input_h(&app, input_node) - CHAT_COMPOSER_MIN_HEIGHT).abs() <= 0.5);
    ReactiveRuntime::reset();
}

#[test]
fn chat_message_align_with_author_indents_both_sides_on_author_vertical_line() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("chat align app");
    let user_sig: Signal<String> = Signal::new("Aligned user prompt".to_string());
    let asst_sig: Signal<String> = Signal::new("Aligned assistant reply".to_string());
    let idle_sig: Signal<bool> = Signal::new(false);
    let mounted_slot: Rc<RefCell<(NodeId, NodeId)>> =
        Rc::new(RefCell::new((NodeId::default(), NodeId::default())));
    let mounted_set: Rc<RefCell<(NodeId, NodeId)>> = Rc::clone(&mounted_slot);
    let _: NodeId = app.mount(move || {
        let user_msg: NodeId = EuvChatMessage::new(ChatRole::User, user_sig, idle_sig, tokens)
            .author("You")
            .align_with_author(true)
            .mount();
        let asst_msg: NodeId = EuvChatMessage::new(ChatRole::Assistant, asst_sig, idle_sig, tokens)
            .author("Agent")
            .tool_calls(vec![ChatToolCall::new(
                "t1".to_string(),
                "search".to_string(),
                "ok".to_string(),
                ChatToolStatus::Succeeded,
            )])
            .attachments(vec![ChatAttachment::new(
                "notes.md".to_string(),
                "text/markdown".to_string(),
                "2 KB".to_string(),
            )])
            .align_with_author(true)
            .mount();
        *mounted_set.borrow_mut() = (user_msg, asst_msg);
        let lane_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_MD))
            Space::Padding(Edges::all(12.0))
        };
        view! {
            column {
                style: lane_st
                { user_msg }
                { asst_msg }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("aligned chat frame");
    let (user_msg, asst_msg): (NodeId, NodeId) = *mounted_slot.borrow();
    let find_text_rect: fn(&SceneTree, NodeId, &str) -> Option<Rect> =
        |tree: &SceneTree, root: NodeId, exact: &str| -> Option<Rect> {
            let mut stack: Vec<NodeId> = vec![root];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt.as_str() == exact
                    {
                        return tree.node_screen_bounds(nid);
                    }
                    for &child in tree.children_vec(nid).iter().rev() {
                        stack.push(child);
                    }
                }
            }
            None
        };
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let user_kids: Vec<NodeId> = tree.children_vec(user_msg);
            let user_bubble_id: NodeId = tree.children_vec(user_kids[1])[0];
            let user_bubble: Rect = tree
                .node_screen_bounds(user_bubble_id)
                .expect("user bubble");
            let user_author: Rect = find_text_rect(tree, user_msg, "You").expect("user author");
            assert!(
                (user_bubble.right() - user_author.right()).abs() <= 1.5,
                "user bubble right ({}) must align with user author right ({})",
                user_bubble.right(),
                user_author.right()
            );
            let asst_kids: Vec<NodeId> = tree.children_vec(asst_msg);
            let asst_bubble_id: NodeId = tree.children_vec(asst_kids[1])[0];
            let asst_bubble: Rect = tree
                .node_screen_bounds(asst_bubble_id)
                .expect("asst bubble");
            let asst_author: Rect = find_text_rect(tree, asst_msg, "Agent").expect("asst author");
            assert!(
                (asst_bubble.get_x() - asst_author.get_x()).abs() <= 1.5,
                "assistant bubble left ({}) must align with assistant author left ({})",
                asst_bubble.get_x(),
                asst_author.get_x()
            );
            let actions_pad: Edges = tree
                .get_node(asst_kids[2])
                .expect("actions row")
                .style_ref()
                .get_layout()
                .get_padding();
            assert!((actions_pad.get_left() - CHAT_AVATAR_GUTTER).abs() <= 0.1);
            assert!((actions_pad.get_right() - CHAT_AVATAR_GUTTER).abs() <= 0.1);
        },
        (),
    );
    ReactiveRuntime::reset();
}

#[test]
fn json_tree_virtualizes_large_payloads_and_exposes_tree_item_a11y() {
    ReactiveRuntime::reset();
    assert_eq!(
        EuvJsonTree::virtual_window(32, 0.0, 420.0),
        (0, 32, 0.0, 0.0)
    );
    let (s0, e0, top0, bot0): (usize, usize, f32, f32) = EuvJsonTree::virtual_window(500, 0.0, 0.0);
    assert_eq!(s0, 0);
    assert!(e0 < 40);
    assert_eq!(top0, 0.0);
    assert!(bot0 > 0.0);
    let (s1, e1, top1, bot1): (usize, usize, f32, f32) =
        EuvJsonTree::virtual_window(500, 2800.0, 280.0);
    assert!(s1 > 80 && e1 > s1 && e1 < 130);
    assert!(top1 > 0.0 && bot1 > 0.0);
    let mut entries: Vec<String> = Vec::with_capacity(240);
    for idx in 0..240usize {
        entries.push(format!("\"k_{idx:03}\": {idx}"));
    }
    let large_json: String = format!("{{{}}}", entries.join(", "));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("virtual json tree app");
    let root_id: NodeId = app.mount(move || {
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(360.0))
            Flex::Direction(FlexDirection::Column)
        };
        let tree_node: NodeId = EuvJsonTree::new(large_json.clone(), tokens)
            .default_expand_depth(2)
            .style(style! { Height::Size(Length::Number(360.0)) })
            .mount();
        view! {
            column {
                style: host_st
                { tree_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("virtual json initial frame");
    let (tree_host_id, initial_children, tree_item_count): (NodeId, usize, usize) =
        app.get_scene().with_read(
            |tree: &SceneTree| -> (NodeId, usize, usize) {
                let mut host_opt: Option<NodeId> = None;
                let mut item_count: usize = 0;
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if let Some(a11y) = node.a11y_props_ref() {
                            if a11y.get_role() == A11yRole::Tree {
                                host_opt = Some(nid);
                            } else if a11y.get_role() == A11yRole::TreeItem {
                                item_count += 1;
                            }
                        }
                        for &child in tree.children_vec(nid).iter().rev() {
                            stack.push(child);
                        }
                    }
                }
                let host: NodeId = host_opt.expect("EuvJsonTree must expose A11yRole::Tree");
                (host, tree.children_vec(host).len(), item_count)
            },
            (NodeId::default(), 0, 0),
        );
    assert!(
        initial_children < 60,
        "240-key JSON must virtualize rows instead of mounting all 241 nodes, got {initial_children}"
    );
    assert!(tree_item_count > 0 && tree_item_count < 60);
    let host_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(tree_host_id).unwrap_or_default(),
        Rect::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    let cx: f32 = host_bounds.get_x() + host_bounds.get_width() * 0.5;
    let cy: f32 = host_bounds.get_y() + host_bounds.get_height() * 0.5;
    app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 2800.0)));
    let _: FrameStats = app.step_frame().expect("virtual json scrolled frame");
    let has_deep_key: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            let mut stack: Vec<NodeId> = vec![tree_host_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt.contains("k_100")
                    {
                        return true;
                    }
                    for &child in tree.children_vec(nid).iter().rev() {
                        stack.push(child);
                    }
                }
            }
            false
        },
        false,
    );
    assert!(
        has_deep_key,
        "scrolling virtualized EuvJsonTree by 2800px must materialize row k_100"
    );
    ReactiveRuntime::reset();
}

#[test]
fn streaming_open_code_card_and_math_canvas_non_fullscreen_2d_scroll() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut open_doc: String = String::from("```rust\n");
    for idx in 0..36_usize {
        open_doc.push_str(&format!(
            "let streaming_long_identifier_{idx:02}: f32 = compute_value(alpha_parameter, beta_parameter, gamma_parameter, {idx}.0);\n"
        ));
    }
    let content_sig: Signal<String> = Signal::new(open_doc);
    let streaming_sig: Signal<bool> = Signal::new(true);
    let mut matrix_rows: Vec<String> = Vec::with_capacity(16);
    for r in 0..16_usize {
        let cols: String = (0..10_usize)
            .map(|c: usize| format!("a_{{{r},{c}}}"))
            .collect::<Vec<String>>()
            .join(" & ");
        matrix_rows.push(cols);
    }
    let big_matrix: String = format!(
        "\\begin{{bmatrix}} {} \\end{{bmatrix}}",
        matrix_rows.join(" \\\\ ")
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let smd_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let math_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let smd_c: Rc<Cell<NodeId>> = Rc::clone(&smd_slot);
    let math_c: Rc<Cell<NodeId>> = Rc::clone(&math_slot);
    let _: NodeId = app.mount(move || {
        let smd: NodeId = EuvStreamingMarkdown::new(content_sig, streaming_sig, tokens).mount();
        let math: NodeId = EuvMathCanvas::new(big_matrix, tokens)
            .display_mode(true)
            .mount();
        smd_c.set(smd);
        math_c.set(math);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(380.0))
            Height::Size(Length::Number(800.0))
            Space::Gap(Length::Number(12.0))
            Space::Padding(Edges::all(8.0))
        };
        view! {
            scroll {
                style: root_st
                { smd }
                { math }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("frame");
    let wid: WindowId = app.get_window_state().get_id();
    let (code_sv, code_mx, code_my, code_pt): (NodeId, f32, f32, Point) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut card_opt: Option<NodeId> = None;
                let mut stack: Vec<NodeId> = vec![smd_slot.get()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if node
                            .a11y_props_ref()
                            .is_some_and(|p: &A11yProps| p.get_label() == "Streaming code block")
                        {
                            card_opt = Some(nid);
                            break;
                        }
                        for ch in tree.children_iter(nid) {
                            stack.push(ch);
                        }
                    }
                }
                let card_id: NodeId = card_opt.expect("streaming open code card");
                let mut cstack: Vec<NodeId> = vec![card_id];
                while let Some(nid) = cstack.pop() {
                    if let Some(node) = tree.get_node(nid) {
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
                        for ch in tree.children_iter(nid) {
                            cstack.push(ch);
                        }
                    }
                }
                (NodeId::default(), 0.0, 0.0, Point::default())
            },
            (NodeId::default(), 0.0, 0.0, Point::default()),
        );
    assert_ne!(
        code_sv,
        NodeId::default(),
        "open streaming code card must contain ScrollView"
    );
    assert!(
        code_mx > 40.0 && code_my > 40.0,
        "open streaming code card must support 2D scroll: mx={code_mx}, my={code_my}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(code_pt.get_x(), code_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 60.0)));
    let _: FrameStats = app.step_frame().expect("scroll streaming code");
    let code_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(code_sv)
                .expect("sv")
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(
        code_off.get_x() > 20.0 && code_off.get_y() > 20.0,
        "open streaming code card wheel scroll must move both X and Y: {code_off:?}"
    );
    let (math_sv, math_mx, math_my, math_pt): (NodeId, f32, f32, Point) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![math_slot.get()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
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
                        for ch in tree.children_iter(nid) {
                            stack.push(ch);
                        }
                    }
                }
                (NodeId::default(), 0.0, 0.0, Point::default())
            },
            (NodeId::default(), 0.0, 0.0, Point::default()),
        );
    assert_ne!(
        math_sv,
        NodeId::default(),
        "EuvMathCanvas display_mode must mount a ScrollView"
    );
    assert!(
        math_mx > 40.0 && math_my > 40.0,
        "EuvMathCanvas tall+wide matrix must support 2D scroll: mx={math_mx}, my={math_my}"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(math_pt.get_x(), math_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 60.0)));
    let _: FrameStats = app.step_frame().expect("scroll math canvas");
    let math_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(math_sv)
                .expect("sv")
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(
        math_off.get_x() > 20.0 && math_off.get_y() > 20.0,
        "EuvMathCanvas wheel scroll must move both X and Y: {math_off:?}"
    );
    ReactiveRuntime::reset();
}
