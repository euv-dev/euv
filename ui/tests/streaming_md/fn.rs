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

fn fire_node_event(app: &App, event: UiEvent) -> bool {
    let handler_opt: Option<UiEventHandler> = app.get_scene().with_read(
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
        let ast: MathNode = parse_latex_math(expr);
        let metrics: MathBoxMetrics = measure_math_node(&ast, 16.0);
        assert!(metrics.get_width() > 0.0 && metrics.get_width().is_finite());
        assert!(metrics.get_ascent() > 0.0 && metrics.get_ascent().is_finite());
        assert!(metrics.get_descent() > 0.0 && metrics.get_descent().is_finite());
        let boxes: Vec<MathPaintBox> = layout_math_boxes(&ast, Point::new(10.0, 50.0), 16.0);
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
            paint_math_node(&ast, Point::new(10.0, 50.0), 16.0, COLOR_WHITE, &mut dl);
        assert!(!dl.is_empty());
    }
    let frac_ast: MathNode = parse_latex_math("\\frac{1}{2}");
    assert!(matches!(frac_ast, MathNode::Fraction { .. }));
    let mut frac_dl: DisplayList = DisplayList::default();
    let _: MathBoxMetrics = paint_math_node(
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
    let sqrt_ast: MathNode = parse_latex_math("\\sqrt{x}");
    assert!(matches!(sqrt_ast, MathNode::Sqrt { .. }));
    let sum_ast: MathNode = parse_latex_math("\\sum_{i=1}^{n}");
    assert!(matches!(
        sum_ast,
        MathNode::Operator {
            kind: MathOperatorKind::Sum,
            lower: Some(_),
            upper: Some(_)
        }
    ));
    let mat_ast: MathNode = parse_latex_math("\\begin{bmatrix} a & b \\\\ c & d \\end{bmatrix}");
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
    reset_reactive_runtime();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut config: AppConfig = AppConfig::default();
    config.set_window(WindowConfig::default().set_size(900, 700).clone());
    let mut app: App = App::headless(config).expect("headless app");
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
        UiEvent::new(cite_btn, UiEventKind::Click(Point::default())),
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
        UiEvent::new(scroll_id, UiEventKind::Scroll(Point::new(0.0, -40.0))),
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
    reset_reactive_runtime();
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
        let mut app: App = App::headless(config).expect("headless app");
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
                Width(Length::Percent(100.0))
                FlexDirection::Column
                Gap(SPACE_MD)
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
            UiEvent::new(
                input_node,
                UiEventKind::KeyDown(KeyCode::Enter, Modifiers::new(true, false, false, false)),
            ),
        );
        assert_eq!(draft_sig.get_untracked(), "Hello AI\n");
        let _: bool = fire_node_event(
            &app,
            UiEvent::new(
                input_node,
                UiEventKind::KeyDown(KeyCode::Enter, Modifiers::default()),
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
            UiEvent::new(stop_btn, UiEventKind::Click(Point::default())),
        );
        assert_eq!(stop_count.get(), 1);
    }
}

#[test]
fn diff_viewer_computes_word_diffs_passes_34_theme_wcag_and_mounts_modes() {
    let old_src: &str =
        "line 1\nline 2\nline 3\nline 4\nlet count = 10;\nline 6\nline 7\nline 8\nline 9\n";
    let new_src: &str = "line 1\nline 2\nline 3\nline 4\nlet count = 42;\nline 6\nline 7\nline 8\nline 9\nadded tail\n";
    let diff: Vec<DiffLine> = compute_line_diff(old_src, new_src);
    let summary: DiffSummary = summarize_diff(diff.as_slice());
    assert_eq!(summary.get_added(), 2);
    assert_eq!(summary.get_removed(), 1);
    assert_eq!(summary.get_unchanged(), 8);
    let (old_words, new_words): (Vec<DiffWordSpan>, Vec<DiffWordSpan>) =
        compute_word_diff("let count = 10;", "let count = 42;");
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
    let hunks: Vec<DiffHunk> = group_diff_hunks(diff.as_slice(), 1);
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
                    diff_line_colors(kind, pal);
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
    reset_reactive_runtime();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(960, 640).clone());
        let mut app: App = App::headless(config).expect("headless app");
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
            UiEvent::new(sbs_btn, UiEventKind::Click(Point::default())),
        );
        let _: FrameStats = app.step_frame().expect("diff frame 2");
    }
}

#[test]
fn json_tree_parses_filters_and_mounts_across_themes() {
    let raw: &str = r#"{"service":"euv-ai","version":56,"active":true,"empty":null,"models":["pro","flash"],"meta":{"latency_ms":12.5,"note":"hello\nworld\u0021"}}"#;
    let parsed: JsonNodeValue = parse_json_value(raw).expect("valid json");
    let collapsed: HashMap<String, bool> = HashMap::new();
    let rows_all: Vec<JsonFlatRow> = flatten_json_tree(&parsed, &collapsed, "", 3);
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
    let filtered: Vec<JsonFlatRow> = flatten_json_tree(&parsed, &collapsed, "latency", 3);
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
    assert!(parse_json_value("{invalid").is_err());
    assert_eq!(format_json_path("$", "a b", false), "$[\"a b\"]");
    reset_reactive_runtime();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Geist, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(900, 640).clone());
        let mut app: App = App::headless(config).expect("headless app");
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
            UiEvent::new(path_btn, UiEventKind::Click(Point::default())),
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
    let only_err: Vec<usize> =
        filter_log_entries(entries.as_slice(), [false, false, false, false, true], "");
    assert_eq!(only_err.len(), 2000);
    let search_hits: Vec<usize> =
        filter_log_entries(entries.as_slice(), [true; 5], "payload #9999");
    assert_eq!(search_hits, vec![9999]);
    let (win_s, win_e): (usize, usize) = compute_log_window(10_000, 0.0, 260.0, 26.0, 4);
    assert_eq!(win_s, 0);
    assert_eq!(win_e, 14);
    reset_reactive_runtime();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Supabase, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(960, 640).clone());
        let mut app: App = App::headless(config).expect("headless app");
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
            UiEvent::new(err_chip, UiEventKind::Click(Point::default())),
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
            UiEvent::new(clear_btn, UiEventKind::Click(Point::default())),
        );
        assert!(entries_sig.get_untracked().is_empty());
    }
}

#[test]
fn rich_text_toolbar_formats_markdown_and_keeps_hover_invariant_buttons_across_34_themes() {
    assert_eq!(
        apply_markdown_format("hi", RichFormatAction::Bold),
        "**hi**"
    );
    assert_eq!(
        apply_markdown_format("hi", RichFormatAction::Italic),
        "*hi*"
    );
    assert_eq!(
        apply_markdown_format("hi", RichFormatAction::Strike),
        "~~hi~~"
    );
    assert_eq!(apply_markdown_format("x", RichFormatAction::Code), "`x`");
    assert_eq!(
        apply_markdown_format("Title", RichFormatAction::Heading),
        "## Title"
    );
    assert_eq!(
        apply_markdown_format("Note", RichFormatAction::Quote),
        "> Note"
    );
    assert_eq!(
        apply_markdown_format("Item", RichFormatAction::List),
        "- Item"
    );
    assert!(apply_markdown_format("Docs", RichFormatAction::Link).starts_with("[Docs]("));
    assert!(apply_markdown_format("", RichFormatAction::Table).contains("| --- | --- |"));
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
    reset_reactive_runtime();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Radix, mode);
        let mut config: AppConfig = AppConfig::default();
        config.set_window(WindowConfig::default().set_size(900, 300).clone());
        let mut app: App = App::headless(config).expect("headless app");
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
            UiEvent::new(bold_btn, UiEventKind::Click(Point::default())),
        );
        assert_eq!(fired.borrow().as_slice(), &[RichFormatAction::Bold]);
    }
}
