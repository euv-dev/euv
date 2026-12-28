use super::*;

fn collect_utf8_test_texts(tree: &SceneTree, id: NodeId, out: &mut Vec<String>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push(txt.clone());
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_utf8_test_texts(tree, child, out);
    }
}

fn collect_text_styles(tree: &SceneTree, id: NodeId, out: &mut Vec<(String, Style)>) {
    if let Some(node) = tree.get_node(id)
        && let NodeKind::Text(txt) = node.get_kind()
    {
        out.push((txt.clone(), node.get_style()));
    }
    let kids: Vec<NodeId> = tree.children_vec(id);
    for child in kids.into_iter() {
        collect_text_styles(tree, child, out);
    }
}

#[test]
fn utf8_openui_escape_multibyte_does_not_panic() {
    let source: &str = "root = Text(\"\\今中文测试\")";
    let parsed: Result<AiDynamicSpec, AiDynamicParseError> = AiDynamicSpec::parse(source);
    assert!(parsed.is_ok(), "openui multibyte escape failed: {parsed:?}");
    let spec: AiDynamicSpec = parsed.unwrap();
    let rendered: String = format!("{spec:?}");
    assert!(
        rendered.contains("今中文测试"),
        "expected preserved UTF-8 text, got {rendered}"
    );
}

#[test]
fn utf8_vm_script_escape_multibyte_does_not_panic() {
    let code: &str = "let msg = \"\\今中文脚本\"; return msg;";
    let compiled: Result<CompiledDynamicScript, AiScriptDiagnostic> =
        AiDynamicScriptVm::compile_diagnostic(code);
    assert!(compiled.is_ok(), "vm multibyte escape failed: {compiled:?}");
    let script: CompiledDynamicScript = compiled.unwrap();
    let state: AiDynamicStateMap = AiDynamicStateMap::new();
    let event: BTreeMap<String, Value> = BTreeMap::new();
    let res: Result<AiScriptExecResult, String> =
        AiDynamicScriptVm::execute_compiled(&script, &state, &event, (320.0, 240.0));
    assert!(res.is_ok(), "vm exec failed: {res:?}");
    let exec: AiScriptExecResult = res.unwrap();
    assert_eq!(
        exec.return_value().and_then(Value::as_str),
        Some("今中文脚本")
    );
}

#[test]
fn utf8_hex_color_parsers_reject_multibyte_without_panicking() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let palette: ThemePalette = tokens.get_palette();
    let mermaid_src: &str = "graph TD\nA-->B\nstyle A fill:#今,stroke:#今天,color:#今今天天";
    let diagram: MermaidDiagram = parse_mermaid_diagram(mermaid_src);
    assert!(matches!(diagram, MermaidDiagram::Flowchart(_)));
    assert_eq!(parse_ai_dynamic_color("#今", palette), None);
    assert_eq!(parse_ai_dynamic_color("#今天", palette), None);
    assert_eq!(parse_ai_dynamic_color("#今今天天", palette), None);
    let vscode_json: &str = "{\"colors\":{\"sideBar.background\":\"#今\",\"sideBar.foreground\":\"#今天\",\"list.hoverBackground\":\"#今今天天\"}}";
    let vs_pal: VscodeExplorerPalette =
        VscodeExplorerPalette::from_vscode_theme_json(vscode_json, ThemeMode::Dark);
    let default_pal: VscodeExplorerPalette = VscodeExplorerPalette::eva_defaults(ThemeMode::Dark);
    assert_eq!(vs_pal.get_sidebar_bg(), default_pal.get_sidebar_bg());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(400, 300).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root: NodeId = app.mount(move || {
        let ctx: Context = Context::current();
        crate::component::render_html_preview(
            &ctx,
            "<div style=\"color:#今;background:#今天;border-color:#今今天天\">中文色彩安全</div>",
            tokens,
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mut texts: Vec<String> = Vec::new();
    app.get_scene().with_read(
        |tree: &SceneTree| collect_utf8_test_texts(tree, root, &mut texts),
        (),
    );
    assert!(
        texts
            .iter()
            .any(|item: &String| item.contains("中文色彩安全"))
    );
}

#[test]
fn utf8_json_trailing_comma_repair_preserves_chinese_without_mojibake() {
    let raw: &str =
        "{\"version\":1,\"root\":{\"type\":\"text\",\"text\":\"你好世界，今天天气真好\",},}";
    let parsed: Result<AiDynamicSpec, AiDynamicParseError> = AiDynamicSpec::parse(raw);
    assert!(
        parsed.is_ok(),
        "trailing comma JSON repair failed: {parsed:?}"
    );
    let spec: AiDynamicSpec = parsed.unwrap();
    let rendered: String = format!("{spec:?}");
    assert!(
        rendered.contains("你好世界，今天天气真好"),
        "expected intact Chinese UTF-8 after trailing-comma repair, got {rendered}"
    );
}

#[test]
fn error_boundary_long_chinese_message_wraps_without_clipping() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let long_msg: String = "组件渲染阶段发生严重中文异常错误：数据校验未通过且上下文状态不一致，请检查网络响应与本地缓存状态后重试操作以恢复界面正常显示".to_string();
    let expected_msg: String = long_msg.clone();
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(320, 260).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root: NodeId = app.mount(move || {
        let panic_msg: String = long_msg.clone();
        EuvErrorBoundary::new("utf8-wrap-eb".to_string(), tokens)
            .fallback_padding(Edges::all(20.0))
            .content(move || {
                panic!("{}", panic_msg);
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mut text_styles: Vec<(String, Style)> = Vec::new();
    let mut found_custom_padding: bool = false;
    let mut found_scroll_wrapper: bool = false;
    app.get_scene().with_read(
        |tree: &SceneTree| {
            collect_text_styles(tree, root, &mut text_styles);
            let mut stack: Vec<NodeId> = vec![root];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    let layout: LayoutStyle = node.get_style().get_layout();
                    if layout.get_padding() == Edges::all(20.0) {
                        found_custom_padding = true;
                    }
                    if layout.get_overflow() == Overflow::Scroll {
                        found_scroll_wrapper = true;
                    }
                    for child in tree.children_iter(nid) {
                        stack.push(child);
                    }
                }
            }
        },
        (),
    );
    assert!(found_custom_padding, "expected fallback_padding to apply");
    assert!(found_scroll_wrapper, "expected scrollable fallback wrapper");
    let msg_entry: Option<&(String, Style)> = text_styles
        .iter()
        .find(|(txt, _): &&(String, Style)| txt == &expected_msg);
    assert!(msg_entry.is_some(), "missing panic message text node");
    let (_, msg_style): &(String, Style) = msg_entry.unwrap();
    assert_eq!(msg_style.get_text().get_overflow(), TextOverflow::Wrap);
    assert_eq!(msg_style.get_layout().get_width(), Length::Percent(100.0));
    assert_eq!(msg_style.get_layout().get_min_width(), Length::Number(0.0));
}

#[test]
fn streaming_md_incremental_tail_matches_full_split_across_mixed_chunks() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let md_sig: Signal<String> = Signal::new(String::new());
    let streaming_sig: Signal<bool> = Signal::new(true);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(640, 480).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root: NodeId =
        app.mount(move || EuvStreamingMarkdown::new(md_sig, streaming_sig, tokens).mount());
    let chunks: [&str; 12] = [
        "**Lead** ",
        "hel",
        "lo ",
        "supercalifragilistic",
        " ",
        "   ",
        "你好",
        "世界，",
        "今天",
        "天气真好！",
        " short",
        "            end",
    ];
    let mut acc: String = String::new();
    for chunk in chunks.into_iter() {
        acc.push_str(chunk);
        let _: bool = md_sig.set(acc.clone());
        let _: FrameStats = app.step_frame().unwrap();
        let mut inc_texts: Vec<String> = Vec::new();
        app.get_scene().with_read(
            |tree: &SceneTree| collect_utf8_test_texts(tree, root, &mut inc_texts),
            (),
        );
        let mut ref_cfg: AppConfig = AppConfig::default();
        ref_cfg.set_window(WindowConfig::default().set_size(640, 480).clone());
        let _: &mut AppConfig = ref_cfg.set_mode(AppMode::Headless);
        let mut ref_app: App = App::new(ref_cfg).unwrap();
        let ref_md: Signal<String> = Signal::new(acc.clone());
        let ref_stream: Signal<bool> = Signal::new(true);
        let ref_root: NodeId =
            ref_app.mount(move || EuvStreamingMarkdown::new(ref_md, ref_stream, tokens).mount());
        let _: FrameStats = ref_app.step_frame().unwrap();
        let mut ref_texts: Vec<String> = Vec::new();
        ref_app.get_scene().with_read(
            |tree: &SceneTree| collect_utf8_test_texts(tree, ref_root, &mut ref_texts),
            (),
        );
        assert_eq!(inc_texts, ref_texts, "piece mismatch at chunk {chunk:?}");
    }
    let _: bool = streaming_sig.set(false);
    let _: FrameStats = app.step_frame().unwrap();
}
