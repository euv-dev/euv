use super::*;

fn fire_dynamic_click(app: &App, target: NodeId) -> bool {
    let event: Event = Event::new(target, EventKind::Click(Point::default()));
    let handler_opt: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(target)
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

fn find_clickable_by_text(tree: &SceneTree, root: NodeId, target_text: &str) -> Option<NodeId> {
    find_clickable_walk(tree, root, None, target_text)
}

fn find_clickable_walk(
    tree: &SceneTree,
    node_id: NodeId,
    nearest_clickable: Option<NodeId>,
    target_text: &str,
) -> Option<NodeId> {
    let node: &SceneNode = tree.get_node(node_id)?;
    let click_kind: EventKind = EventKind::Click(Point::default());
    let next_clickable: Option<NodeId> = if node.get_handlers().handler_for(&click_kind).is_some() {
        Some(node_id)
    } else {
        nearest_clickable
    };
    if let NodeKind::Text(ref content) = *node.get_kind()
        && content == target_text
    {
        return next_clickable;
    }
    for child in tree.children_vec(node_id) {
        if let Some(found) = find_clickable_walk(tree, child, next_clickable, target_text) {
            return Some(found);
        }
    }
    None
}

fn collect_all_texts(tree: &SceneTree, root: NodeId, out: &mut Vec<String>) {
    if let Some(node) = tree.get_node(root) {
        if let NodeKind::Text(ref content) = *node.get_kind() {
            out.push(content.clone());
        }
        for child in tree.children_vec(root) {
            collect_all_texts(tree, child, out);
        }
    }
}

#[test]
fn resilient_parser_strips_fences_repairs_trailing_commas_and_normalizes_aliases() {
    let raw: &str = r#"Here is the UI spec:
```json
{
  "title": "Alias Demo",
  "state": { "count": 2, "items": ["Alpha"], },
  "root": {
    "type": "vstack",
    "children": [
      { "kind": "hstack", "children": [
        { "type": "metric", "label": "Total", "value": "{{state.count}}", },
        { "type": "btn", "label": "Bump", "on_click": [
          { "op": "inc", "key": "count", "delta": 1, },
        ], },
      ], },
      { "type": "if", "when_expr": "count > 0", "then_nodes": [
        { "type": "list", "items_key": "items", "template": [
          { "type": "text", "text": "{{index}}: {{item}}", },
        ], },
      ], },
      { "type": "webview", "title": "Docs", "url": "https://example.com", },
    ],
  },
}
```
Done."#;
    let spec: AiDynamicSpec = parse_ai_dynamic_spec(raw).expect("resilient parse should succeed");
    assert_eq!(spec.get_title(), "Alias Demo");
    assert_eq!(spec.get_initial_state().get("count"), Some(&Value::from(2)));
    let AiDynamicNode::Column { children, .. } = spec.get_root() else {
        panic!("vstack should normalize to Column");
    };
    assert_eq!(children.len(), 3);
    assert!(matches!(children[0], AiDynamicNode::Row { .. }));
    assert!(matches!(children[1], AiDynamicNode::Conditional { .. }));
    assert!(matches!(children[2], AiDynamicNode::WebView { .. }));
    let bare_node_json: &str = r#"{ "type": "heading", "level": 1, "text": "Bare Root" }"#;
    let bare_spec: AiDynamicSpec =
        parse_ai_dynamic_spec(bare_node_json).expect("bare node should wrap into spec");
    assert!(matches!(
        bare_spec.get_root(),
        AiDynamicNode::Heading { .. }
    ));
    let wrapped_json: &str =
        r#"{ "spec": { "title": "Wrapped", "root": { "type": "spacer", "size": 8 } } }"#;
    let wrapped_spec: AiDynamicSpec =
        parse_ai_dynamic_spec(wrapped_json).expect("spec envelope should unwrap");
    assert_eq!(wrapped_spec.get_title(), "Wrapped");
}

#[test]
fn sandbox_budgets_reject_excessive_depth_node_count_handler_ops_and_bad_urls() {
    assert_eq!(
        parse_ai_dynamic_spec("   "),
        Err(AiDynamicParseError::EmptyInput)
    );
    let mut deep: String = String::from(r#"{"type":"text","text":"leaf"}"#);
    for _ in 0..=AI_DYNAMIC_MAX_DEPTH {
        deep = format!(r#"{{"type":"column","children":[{deep}]}}"#);
    }
    let deep_err: AiDynamicParseError =
        parse_ai_dynamic_spec(&deep).expect_err("depth > 16 must fail");
    assert!(matches!(deep_err, AiDynamicParseError::BudgetExceeded(_)));
    let mut wide_children: Vec<String> = Vec::with_capacity(AI_DYNAMIC_MAX_NODES + 2);
    for i in 0..=AI_DYNAMIC_MAX_NODES {
        wide_children.push(format!(r#"{{"type":"text","text":"n{i}"}}"#));
    }
    let wide_json: String = format!(
        r#"{{"root":{{"type":"column","children":[{}]}}}}"#,
        wide_children.join(",")
    );
    let wide_err: AiDynamicParseError =
        parse_ai_dynamic_spec(&wide_json).expect_err("node count > 512 must fail");
    assert!(matches!(wide_err, AiDynamicParseError::BudgetExceeded(_)));
    let mut ops_list: Vec<String> = Vec::with_capacity(AI_DYNAMIC_MAX_OPS_PER_HANDLER + 2);
    for _ in 0..=AI_DYNAMIC_MAX_OPS_PER_HANDLER {
        ops_list.push(r#"{"op":"increment","key":"x"}"#.to_string());
    }
    let ops_json: String = format!(
        r#"{{"root":{{"type":"button","label":"Spam","on_click":[{}]}}}}"#,
        ops_list.join(",")
    );
    let ops_err: AiDynamicParseError =
        parse_ai_dynamic_spec(&ops_json).expect_err("ops > 64 must fail");
    assert!(matches!(ops_err, AiDynamicParseError::BudgetExceeded(_)));
    let bad_url_json: &str =
        r#"{"root":{"type":"web_view","title":"Bad","url":"javascript:alert(1)"}}"#;
    let url_err: AiDynamicParseError =
        parse_ai_dynamic_spec(bad_url_json).expect_err("non-http(s) url must fail");
    assert!(matches!(url_err, AiDynamicParseError::InvalidSpec(_)));
}

#[test]
fn streaming_partial_json_parser_renders_progressively_mid_stream() {
    let full_json: &str = r#"```json
{
  "title": "Streaming Workspace",
  "initial_state": { "count": 3 },
  "root": {
    "type": "column",
    "children": [
      { "type": "heading", "level": 2, "text": "Header Ready" },
      { "type": "stat", "label": "Active", "value": "{{state.count}}", "delta": "+12%" },
      { "type": "badge", "label": "Live", "tone": "success" }
    ]
  }
}
```"#;
    let mid_cut: usize = full_json.find("delta").expect("delta marker");
    let partial_a: &str = &full_json[..mid_cut];
    let spec_a: AiDynamicSpec =
        parse_streaming_ai_dynamic_spec(partial_a).expect("mid-stream partial should parse");
    assert_eq!(spec_a.get_title(), "Streaming Workspace");
    let AiDynamicNode::Column { children, .. } = spec_a.get_root() else {
        panic!("expected Column root");
    };
    assert!(!children.is_empty());
    let late_cut: usize = full_json.find("success").expect("success marker");
    let partial_b: &str = &full_json[..late_cut];
    let spec_b: AiDynamicSpec =
        parse_streaming_ai_dynamic_spec(partial_b).expect("late partial should parse");
    let AiDynamicNode::Column {
        children: children_b,
        ..
    } = spec_b.get_root()
    else {
        panic!("expected Column root");
    };
    assert!(children_b.len() >= 2);
    let complete: AiDynamicSpec =
        parse_streaming_ai_dynamic_spec(full_json).expect("complete fenced json should parse");
    let AiDynamicNode::Column {
        children: children_full,
        ..
    } = complete.get_root()
    else {
        panic!("expected Column root");
    };
    assert_eq!(children_full.len(), 3);
}

#[test]
fn schema_and_prompt_contract_advertise_all_nodes_and_ops() {
    let schema: Value = AiDynamicSpec::json_schema();
    let node_enum: &Vec<Value> = schema["$defs"]["AiDynamicNode"]["properties"]["type"]["enum"]
        .as_array()
        .expect("node type enum array");
    let op_enum: &Vec<Value> = schema["$defs"]["AiDynamicOp"]["properties"]["op"]["enum"]
        .as_array()
        .expect("op enum array");
    assert_eq!(node_enum.len(), 50);
    assert_eq!(op_enum.len(), 32);
    let contract: &str = AiDynamicSpec::prompt_contract();
    assert!(contract.contains("AiDynamicSpec v1/v2"));
    assert!(contract.contains("canvas2d"));
    assert!(contract.contains("viewport3d"));
    assert!(contract.contains("run_script"));
    assert!(contract.contains("http_fetch"));
    assert!(contract.contains("conditional"));
    assert!(contract.contains("repeat"));
    assert!(contract.contains("append_item"));
}

#[test]
fn sandboxed_expression_evaluator_and_template_interpolation() {
    let mut state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = state.insert("price".to_string(), Value::from(12.5));
    let _: Option<Value> = state.insert("qty".to_string(), Value::from(4));
    let _: Option<Value> =
        state.insert("label".to_string(), Value::String("  euv ui  ".to_string()));
    let _: Option<Value> = state.insert(
        "tasks".to_string(),
        json!([
            { "title": "Build parser", "done": true },
            { "title": "Ship studio", "done": false },
        ]),
    );
    let scope: AiDynamicEvalScope = AiDynamicEvalScope::with_item(
        "item".to_string(),
        json!({ "title": "Build parser", "done": true }),
        "index".to_string(),
        0,
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("price * qty + 5", &state, &scope),
        Value::from(55)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("10 / 0", &state, &scope),
        Value::from(0)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("qty >= 4 && price > 10 ? 'bulk' : 'single'", &state, &scope),
        Value::String("bulk".to_string())
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("upper(trim(state.label))", &state, &scope),
        Value::String("EUV UI".to_string())
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("lower('EUV')", &state, &scope),
        Value::String("euv".to_string())
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("contains(label, 'euv')", &state, &scope),
        Value::Bool(true)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("len(tasks)", &state, &scope),
        Value::from(2)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("count_where(tasks, 'done', true)", &state, &scope),
        Value::from(1)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("round(min(3.76, max(1.2, 2.45)), 1)", &state, &scope),
        json!(2.5)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr(
            "{ \"title\": item.title, \"idx\": index + 1 }",
            &state,
            &scope
        ),
        json!({ "title": "Build parser", "idx": 1 })
    );
    let rendered: String = AiDynamicSpec::interpolate_template(
        "#{{index + 1}} {{item.title}} ({{count_where(tasks, 'done', true)}}/{{len(tasks)}})",
        &state,
        &scope,
    );
    assert_eq!(rendered, "#1 Build parser (1/2)");
}

#[test]
fn all_sixteen_deterministic_ops_execute_cleanly() {
    let mut initial: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = initial.insert("count".to_string(), Value::from(1));
    let _: Option<Value> = initial.insert("active".to_string(), Value::Bool(false));
    let _: Option<Value> = initial.insert("draft".to_string(), Value::String("Deploy".to_string()));
    let _: Option<Value> = initial.insert("tasks".to_string(), json!([]));
    let mut state: AiDynamicStateMap = initial.clone();
    let scope: AiDynamicEvalScope = AiDynamicEvalScope::default();
    let ops: Vec<AiDynamicOp> = vec![
        AiDynamicOp::SetState {
            key: "tag".to_string(),
            value: Value::String("v1".to_string()),
        },
        AiDynamicOp::ToggleState {
            key: "active".to_string(),
        },
        AiDynamicOp::Increment {
            key: "count".to_string(),
            delta: 4.0,
        },
        AiDynamicOp::EvalExpr {
            key: "double".to_string(),
            expr: "count * 2".to_string(),
        },
        AiDynamicOp::AppendItem {
            key: "tasks".to_string(),
            value_expr: r#"{ "title": state.draft, "done": false }"#.to_string(),
        },
        AiDynamicOp::AppendItem {
            key: "tasks".to_string(),
            value_expr: r#"{ "title": "Audit", "done": false }"#.to_string(),
        },
        AiDynamicOp::UpdateItemField {
            key: "tasks".to_string(),
            index_expr: "0".to_string(),
            field: "title".to_string(),
            value_expr: "'Deploy Now'".to_string(),
        },
        AiDynamicOp::ToggleItemField {
            key: "tasks".to_string(),
            index_expr: "0".to_string(),
            field: "done".to_string(),
        },
        AiDynamicOp::If {
            condition_expr: "double == 10".to_string(),
            then_ops: vec![AiDynamicOp::EmitAction {
                action: "sync".to_string(),
                payload_expr: r#"{ "total": len(tasks) }"#.to_string(),
            }],
            else_ops: vec![],
        },
        AiDynamicOp::CopyText {
            text_expr: "tag".to_string(),
        },
        AiDynamicOp::OpenWebView {
            url_expr: "'https://euv-dev.github.io/euv/'".to_string(),
            title_expr: "'EUV Docs'".to_string(),
        },
        AiDynamicOp::CloseWebView,
        AiDynamicOp::Toast {
            message_expr: "Done {{state.double}}".to_string(),
            tone: AiDynamicTone::Success,
        },
    ];
    let (toast, events): (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
        AiDynamicSpec::execute_ops(&ops, &mut state, &initial, &scope);
    assert_eq!(state.get("tag"), Some(&Value::String("v1".to_string())));
    assert_eq!(state.get("active"), Some(&Value::Bool(true)));
    assert_eq!(state.get("count"), Some(&Value::from(5)));
    assert_eq!(state.get("double"), Some(&Value::from(10)));
    assert_eq!(
        state.get("tasks"),
        Some(&json!([
            { "title": "Deploy Now", "done": true },
            { "title": "Audit", "done": false }
        ]))
    );
    assert_eq!(events.len(), 4);
    assert!(matches!(events[0], AiDynamicHostEvent::EmitAction { .. }));
    assert!(matches!(events[1], AiDynamicHostEvent::CopyText { .. }));
    assert!(matches!(events[2], AiDynamicHostEvent::OpenWebView { .. }));
    assert!(matches!(events[3], AiDynamicHostEvent::CloseWebView));
    assert_eq!(toast.expect("toast expected").get_message(), "Done 10");
    let filter_and_remove: Vec<AiDynamicOp> = vec![
        AiDynamicOp::FilterItems {
            key: "tasks".to_string(),
            predicate_expr: "!item.done".to_string(),
        },
        AiDynamicOp::RemoveItem {
            key: "tasks".to_string(),
            index_expr: "0".to_string(),
        },
    ];
    let _: (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
        AiDynamicSpec::execute_ops(&filter_and_remove, &mut state, &initial, &scope);
    assert_eq!(state.get("tasks"), Some(&json!([])));
    let _: (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
        AiDynamicSpec::execute_ops(&[AiDynamicOp::ResetState], &mut state, &initial, &scope);
    assert_eq!(state, initial);
}

#[test]
fn headless_interactive_mount_click_conditional_repeat_and_light_dark_render() {
    let spec_json: &str = r#"{
        "title": "Interactive Task App",
        "subtitle": "Live reactive controls",
        "initial_state": {
            "count": 0,
            "draft": "Ship AI Dynamic UI",
            "tasks": []
        },
        "root": {
            "type": "column",
            "children": [
                {
                    "type": "row",
                    "children": [
                        {
                            "type": "button",
                            "label": "Add Task",
                            "on_click": [
                                { "op": "append_item", "key": "tasks", "value_expr": "{ \"title\": state.draft, \"done\": false }" },
                                { "op": "increment", "key": "count", "delta": 1 },
                                { "op": "emit_action", "action": "task_added", "payload_expr": "count" }
                            ]
                        },
                        {
                            "type": "badge",
                            "label": "Tasks: {{state.count}}",
                            "tone": "primary"
                        }
                    ]
                },
                {
                    "type": "conditional",
                    "when_expr": "len(tasks) == 0",
                    "then_nodes": [
                        { "type": "text", "text": "Queue Empty", "style": "muted" }
                    ],
                    "else_nodes": [
                        { "type": "text", "text": "Queue Active", "style": "bold" }
                    ]
                },
                {
                    "type": "repeat",
                    "items_key": "tasks",
                    "template": [
                        { "type": "text", "text": "Row: {{item.title}}" }
                    ]
                },
                {
                    "type": "progress",
                    "label": "Completion",
                    "value_expr": "min(1, count / 2)"
                },
                {
                    "type": "web_view",
                    "title": "Preview",
                    "url": "https://euv-dev.github.io/euv/"
                }
            ]
        }
    }"#;
    let spec: AiDynamicSpec = parse_ai_dynamic_spec(spec_json).expect("valid interactive spec");
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        ReactiveRuntime::reset();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(960, 720).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).expect("headless app");
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let events_log: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::new(RefCell::new(Vec::new()));
        let events_cb: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::clone(&events_log);
        let spec_clone: AiDynamicSpec = spec.clone();
        let root_id: NodeId = app.mount(move || {
            EuvAiDynamicUi::from_spec(spec_clone, tokens)
                .on_host_event(move |ev: AiDynamicHostEvent| {
                    if let Ok(mut guard) = events_cb.try_borrow_mut() {
                        guard.push(ev);
                    }
                })
                .mount()
        });
        let _: FrameStats = app.step_frame().expect("initial frame");
        let initial_texts: Vec<String> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut buf: Vec<String> = Vec::new();
                collect_all_texts(tree, root_id, &mut buf);
                buf
            },
            Vec::new(),
        );
        assert!(initial_texts.iter().any(|t: &String| t == "Queue Empty"));
        assert!(!initial_texts.iter().any(|t: &String| t == "Queue Active"));
        let add_btn: NodeId = app
            .get_scene()
            .with_read(
                |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Add Task"),
                None,
            )
            .expect("Add Task button should exist");
        assert!(fire_dynamic_click(&app, add_btn));
        let _: FrameStats = app.step_frame().expect("post-click frame");
        let after_texts: Vec<String> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut buf: Vec<String> = Vec::new();
                collect_all_texts(tree, root_id, &mut buf);
                buf
            },
            Vec::new(),
        );
        assert!(after_texts.iter().any(|t: &String| t == "Queue Active"));
        assert!(
            after_texts
                .iter()
                .any(|t: &String| t == "Row: Ship AI Dynamic UI")
        );
        assert!(after_texts.iter().any(|t: &String| t == "Tasks: 1"));
        let layout_rect: Rect = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(root_id)
                    .map(|n: &SceneNode| n.get_layout_box().get_bounds())
                    .unwrap_or_default()
            },
            Rect::default(),
        );
        assert!(layout_rect.get_width().is_finite() && layout_rect.get_width() > 0.0);
        assert!(layout_rect.get_height().is_finite() && layout_rect.get_height() > 0.0);
        let captured: Vec<AiDynamicHostEvent> = events_log
            .try_borrow()
            .map(|g: Ref<'_, Vec<AiDynamicHostEvent>>| g.clone())
            .unwrap_or_default();
        assert_eq!(captured.len(), 1);
        assert_eq!(
            captured[0],
            AiDynamicHostEvent::EmitAction {
                action: "task_added".to_string(),
                payload: Value::from(1),
            }
        );
        ReactiveRuntime::reset();
    }
}

#[test]
fn headless_streaming_json_signal_upgrades_live_from_partial_to_complete() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let json_sig: Signal<String> = Signal::new(
        r#"{"title":"Stream Demo","root":{"type":"column","children":[{"type":"text","text":"First Token"}"#
            .to_string(),
    );
    let root_id: NodeId = app.mount(move || {
        EuvAiDynamicUi::from_json_signal(json_sig, tokens)
            .streaming_mode(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("partial stream frame");
    let texts_partial: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut buf: Vec<String> = Vec::new();
            collect_all_texts(tree, root_id, &mut buf);
            buf
        },
        Vec::new(),
    );
    assert!(texts_partial.iter().any(|t: &String| t == "Streaming Live"));
    assert!(texts_partial.iter().any(|t: &String| t == "First Token"));
    let _: bool = json_sig.set(
        r#"{"title":"Stream Demo","root":{"type":"column","children":[{"type":"text","text":"First Token"},{"type":"text","text":"Final Token"}]}}"#
            .to_string(),
    );
    let _: FrameStats = app.step_frame().expect("complete stream frame");
    let texts_done: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut buf: Vec<String> = Vec::new();
            collect_all_texts(tree, root_id, &mut buf);
            buf
        },
        Vec::new(),
    );
    assert!(!texts_done.iter().any(|t: &String| t == "Streaming Live"));
    assert!(texts_done.iter().any(|t: &String| t == "Final Token"));
    ReactiveRuntime::reset();
}

#[test]
fn ai_dynamic_mounts_every_node_variant_interactive_control_and_theme_switch() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let spec_json: &str = r####"{
        "version": 1,
        "title": "Full Kitchen Sink",
        "subtitle": "All 32 node variants + reactive controls",
        "initial_state": {
            "tab_idx": 0,
            "open_flag": true,
            "step_idx": 1,
            "progress_v": 0.65,
            "query_text": "hello",
            "secret_text": "pw",
            "toggle_on": false,
            "check_on": true,
            "slider_val": 42,
            "select_val": "Beta",
            "seg_val": "Pro",
            "show_branch": true,
            "btn_disabled": false,
            "selected_file": "src/main.rs",
            "rows_obj": [
                {"Name": "Alpha", "Score": 98},
                {"Name": "Beta", "Score": 84}
            ],
            "rows_arr": [
                ["One", "100"],
                ["Two", "200"]
            ],
            "items": [
                {"label": "Task A", "done": false},
                {"label": "Task B", "done": true}
            ],
            "empty_items": []
        },
        "root": {
            "type": "column",
            "gap": 8,
            "padding": 8,
            "align": "stretch",
            "children": [
                {"type": "heading", "level": 1, "text": "H1 {{title_var}}"},
                {"type": "heading", "level": 2, "text": "H2"},
                {"type": "heading", "level": 3, "text": "H3"},
                {"type": "heading", "level": 4, "text": "H4"},
                {
                    "type": "row",
                    "gap": 6,
                    "wrap": true,
                    "align": "center",
                    "children": [
                        {"type": "text", "text": "Body", "style": "body", "tone": "neutral"},
                        {"type": "text", "text": "Muted", "style": "muted", "tone": "primary"},
                        {"type": "text", "text": "Bold", "style": "bold", "tone": "success"},
                        {"type": "text", "text": "Mono", "style": "mono", "tone": "warning"},
                        {"type": "text", "text": "Code", "style": "code", "tone": "destructive"},
                        {"type": "divider", "vertical": true},
                        {"type": "spacer", "size": 10}
                    ]
                },
                {"type": "divider", "vertical": false},
                {
                    "type": "row",
                    "gap": 4,
                    "wrap": false,
                    "align": "start",
                    "children": [
                        {"type": "badge", "label": "N", "tone": "neutral"},
                        {"type": "badge", "label": "P", "tone": "primary"},
                        {"type": "badge", "label": "S", "tone": "success"},
                        {"type": "badge", "label": "W", "tone": "warning"},
                        {"type": "badge", "label": "D", "tone": "destructive"}
                    ]
                },
                {
                    "type": "row",
                    "gap": 4,
                    "wrap": true,
                    "align": "end",
                    "children": [
                        {"type": "alert", "title": "A1", "description": "Desc 1", "tone": "neutral"},
                        {"type": "alert", "title": "A2", "description": "Desc 2", "tone": "primary"},
                        {"type": "alert", "title": "A3", "description": "", "tone": "success"},
                        {"type": "alert", "title": "A4", "description": "Warn", "tone": "warning"},
                        {"type": "alert", "title": "A5", "description": "Err", "tone": "destructive"}
                    ]
                },
                {
                    "type": "grid",
                    "columns": 3,
                    "gap": 8,
                    "children": [
                        {"type": "stat", "label": "Latency", "value": "12ms", "delta": "-4ms", "tone": "success"},
                        {"type": "stat", "label": "Errors", "value": "0", "delta": "", "tone": "primary"},
                        {"type": "stat", "label": "Queue", "value": "3", "delta": "+1", "tone": "warning"},
                        {"type": "stat", "label": "Drops", "value": "1", "delta": "high", "tone": "destructive"},
                        {"type": "stat", "label": "Idle", "value": "0fps", "delta": "ok", "tone": "neutral"}
                    ]
                },
                {"type": "progress", "label": "Build Progress", "value_expr": "progress_v", "show_percent": true},
                {"type": "progress", "label": "", "value_expr": "0.25", "show_percent": false},
                {
                    "type": "key_value",
                    "items": [
                        {"key": "File", "value": "{{selected_file}}"},
                        {"key": "Slider", "value": "{{slider_val}}"}
                    ]
                },
                {"type": "steps", "labels": ["Plan", "Build", "Ship"], "active_expr": "step_idx"},
                {"type": "steps", "labels": ["Only"], "active_expr": ""},
                {
                    "type": "card",
                    "title": "Metrics Card",
                    "subtitle": "Live table & charts",
                    "children": [
                        {
                            "type": "table",
                            "columns": ["Name", "Score"],
                            "rows_key": "rows_obj",
                            "page_size": 5
                        },
                        {
                            "type": "table",
                            "columns": ["ColA", "ColB"],
                            "rows_key": "rows_arr",
                            "page_size": 5
                        },
                        {
                            "type": "table",
                            "columns": ["StaticA", "StaticB"],
                            "rows": [["x", "y"]],
                            "page_size": 4
                        },
                        {
                            "type": "chart",
                            "title": "Bar Chart",
                            "kind": "bar",
                            "height": 180,
                            "data": [
                                {"label": "Q1", "value": 10},
                                {"label": "Q2", "value": 20, "value_expr": "slider_val"}
                            ]
                        },
                        {
                            "type": "chart",
                            "title": "Line Chart",
                            "kind": "line",
                            "height": 160,
                            "data": [{"label": "A", "value": 5}, {"label": "B", "value": 15}]
                        },
                        {
                            "type": "chart",
                            "title": "Area Chart",
                            "kind": "area",
                            "height": 160,
                            "data": [{"label": "A", "value": 8}, {"label": "B", "value": 12}]
                        }
                    ]
                },
                {
                    "type": "card",
                    "title": "",
                    "subtitle": "",
                    "children": [
                        {"type": "empty", "title": "No Records", "description": "Try adding one"},
                        {"type": "markdown", "source": "### MD Heading\n\n- item **{{select_val}}**"},
                        {"type": "code_block", "code": "fn main() {}", "language": "rust", "filename": "main.rs"},
                        {"type": "code_block", "code": "echo ok", "language": "", "filename": ""},
                        {"type": "mermaid", "source": "graph LR\nA-->B"}
                    ]
                },
                {
                    "type": "tabs",
                    "state_key": "tab_idx",
                    "tabs": [
                        {"label": "Overview", "children": [{"type": "text", "text": "Tab One Body"}]},
                        {"label": "Details", "children": [{"type": "text", "text": "Tab Two Body"}]}
                    ]
                },
                {
                    "type": "tabs",
                    "state_key": "",
                    "tabs": [
                        {"label": "Unbound", "children": [{"type": "text", "text": "Local Tab"}]}
                    ]
                },
                {
                    "type": "collapsible",
                    "title": "Bound Collapsible",
                    "default_open": true,
                    "state_key": "open_flag",
                    "children": [{"type": "text", "text": "Bound Body"}]
                },
                {
                    "type": "collapsible",
                    "title": "Local Collapsible",
                    "default_open": false,
                    "state_key": "",
                    "children": [{"type": "text", "text": "Local Body"}]
                },
                {
                    "type": "scroll",
                    "max_height": 140,
                    "children": [{"type": "text", "text": "Scrollable Content"}]
                },
                {
                    "type": "file_explorer",
                    "title": "Repo Tree",
                    "height": 180,
                    "state_key": "selected_file",
                    "nodes": [
                        {
                            "path": "src",
                            "name": "src",
                            "is_dir": true,
                            "git_status": "modified",
                            "children": [
                                {"path": "src/main.rs", "name": "main.rs", "is_dir": false, "git_status": "added"},
                                {"path": "src/a.rs", "name": "a.rs", "is_dir": false, "git_status": "untracked"},
                                {"path": "src/b.rs", "name": "b.rs", "is_dir": false, "git_status": "deleted"},
                                {"path": "src/c.rs", "name": "c.rs", "is_dir": false, "git_status": "renamed"},
                                {"path": "src/d.rs", "name": "d.rs", "is_dir": false, "git_status": "ignored"},
                                {"path": "src/e.rs", "name": "e.rs", "is_dir": false, "git_status": "conflict"},
                                {"path": "src/f.rs", "name": "f.rs", "is_dir": false, "git_status": "staged"},
                                {"path": "src/g.rs", "name": "g.rs", "is_dir": false, "git_status": "unknown_tag"}
                            ]
                        }
                    ],
                    "on_select": [
                        {"op": "toast", "message_expr": "selected_file", "tone": "success"}
                    ]
                },
                {
                    "type": "web_view",
                    "title": "Docs Preview",
                    "url": "https:\u002f\u002fexample.com/docs",
                    "description": "Embedded preview card"
                },
                {
                    "type": "row",
                    "children": [
                        {
                            "type": "button",
                            "label": "Btn Primary",
                            "variant": "primary",
                            "full_width": true,
                            "disabled_expr": "btn_disabled",
                            "on_click": [
                                {"op": "toast", "message_expr": "'Saved!'", "tone": "success"},
                                {"op": "open_web_view", "url_expr": "'https:\u002f\u002fexample.com'", "title_expr": "'Live Sheet'"},
                                {"op": "copy_text", "text_expr": "query_text"}
                            ]
                        },
                        {
                            "type": "button",
                            "label": "Btn Secondary",
                            "variant": "secondary",
                            "on_click": [{"op": "close_web_view"}]
                        },
                        {
                            "type": "button",
                            "label": "Btn Outline",
                            "variant": "outline",
                            "on_click": [{"op": "toggle_state", "key": "show_branch"}]
                        },
                        {
                            "type": "button",
                            "label": "Btn Ghost",
                            "variant": "ghost",
                            "on_click": [{"op": "increment", "key": "step_idx", "delta": 1}]
                        },
                        {
                            "type": "button",
                            "label": "Btn Destructive",
                            "variant": "destructive",
                            "disabled_expr": "true",
                            "on_click": [{"op": "reset_state"}]
                        }
                    ]
                },
                {
                    "type": "input",
                    "state_key": "query_text",
                    "placeholder": "Type query...",
                    "password": false,
                    "on_change": [{"op": "toast", "message_expr": "query_text", "tone": "primary"}],
                    "on_submit": [{"op": "emit_action", "action": "submitted", "payload_expr": "query_text"}]
                },
                {
                    "type": "input",
                    "state_key": "secret_text",
                    "placeholder": "Password",
                    "password": true
                },
                {
                    "type": "switch",
                    "state_key": "toggle_on",
                    "label": "Enable Alerts",
                    "on_change": [{"op": "toast", "message_expr": "'Switched'", "tone": "warning"}]
                },
                {
                    "type": "checkbox",
                    "state_key": "check_on",
                    "label": "Bound Check",
                    "on_change": [{"op": "toast", "message_expr": "'Checked'", "tone": "neutral"}]
                },
                {
                    "type": "slider",
                    "state_key": "slider_val",
                    "label": "Threshold",
                    "min": 0,
                    "max": 100,
                    "step": 5,
                    "on_change": [{"op": "toast", "message_expr": "'Slid'", "tone": "primary"}]
                },
                {
                    "type": "select",
                    "state_key": "select_val",
                    "label": "Tier",
                    "options": ["Alpha", "Beta", "Gamma"],
                    "on_change": [{"op": "toast", "message_expr": "select_val", "tone": "destructive"}]
                },
                {
                    "type": "segmented",
                    "state_key": "seg_val",
                    "options": ["Free", "Pro", "Max"],
                    "on_change": [{"op": "toast", "message_expr": "seg_val", "tone": "primary"}]
                },
                {
                    "type": "conditional",
                    "when_expr": "show_branch",
                    "then_nodes": [{"type": "text", "text": "Branch True"}],
                    "else_nodes": [{"type": "text", "text": "Branch False"}]
                },
                {
                    "type": "repeat",
                    "items_key": "items",
                    "item_var": "item",
                    "index_var": "index",
                    "empty_text": "No tasks",
                    "template": [
                        {
                            "type": "checkbox",
                            "checked_expr": "item.done",
                            "label": "{{index}}: {{item.label}}",
                            "on_change": [{"op": "toggle_item_field", "key": "items", "index_expr": "index", "field": "done"}]
                        }
                    ]
                },
                {
                    "type": "repeat",
                    "items_key": "empty_items",
                    "empty_text": "Nothing Here",
                    "template": [{"type": "text", "text": "Unreachable"}]
                }
            ]
        }
    }"####;
    let spec: AiDynamicSpec = parse_ai_dynamic_spec(spec_json).expect("valid kitchen sink spec");
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1200, 960).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless kitchen sink app");
    let ext_state: Signal<AiDynamicStateMap> = Signal::new(spec.get_initial_state().clone());
    let host_events: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let host_cb: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::clone(&host_events);
    let theme_mount: UiThemeState = theme_state.clone();
    let spec_sig: Signal<Option<AiDynamicSpec>> = Signal::new(Some(spec));
    let root_id: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        EuvAiDynamicUi::from_spec_signal(spec_sig, tokens)
            .state(ext_state)
            .hide_header(false)
            .on_host_event(move |ev: AiDynamicHostEvent| {
                if let Ok(mut guard) = host_cb.try_borrow_mut() {
                    guard.push(ev);
                }
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("kitchen sink initial frame");
    let primary_btn: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Btn Primary"),
            None,
        )
        .expect("Btn Primary");
    assert!(fire_dynamic_click(&app, primary_btn));
    let _: FrameStats = app.step_frame().expect("post primary click frame");
    if let Some(close_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Close"),
        None,
    ) {
        let _: bool = fire_dynamic_click(&app, close_btn);
        let _: FrameStats = app.step_frame().expect("post close banner frame");
    }
    if let Some(dismiss_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Dismiss"),
        None,
    ) {
        let _: bool = fire_dynamic_click(&app, dismiss_btn);
        let _: FrameStats = app.step_frame().expect("post dismiss toast frame");
    }
    if let Some(outline_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Btn Outline"),
        None,
    ) {
        let _: bool = fire_dynamic_click(&app, outline_btn);
        let _: FrameStats = app.step_frame().expect("post outline click frame");
    }
    if let Some(wv_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Open WebView"),
        None,
    ) {
        let _: bool = fire_dynamic_click(&app, wv_btn);
        let _: FrameStats = app.step_frame().expect("post webview card open frame");
    }
    if let Some(sec_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Btn Secondary"),
        None,
    ) {
        let _: bool = fire_dynamic_click(&app, sec_btn);
        let _: FrameStats = app.step_frame().expect("post close webview op frame");
    }
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("dark theme switch frame");
    let _: bool = spec_sig.set(None);
    let _: FrameStats = app.step_frame().expect("none spec signal frame");
    let events_len: usize = host_events.borrow().len();
    assert!(events_len >= 2);
    let json_err_sig: Signal<String> = Signal::new("not valid {{{ json".to_string());
    let mut cfg2: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg2
        .get_mut_window()
        .set_size(640, 480)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg2.set_mode(AppMode::Headless);
    let mut app2: App = App::new(cfg2).expect("headless err json app");
    let err_root: NodeId = app2.mount(move || {
        EuvAiDynamicUi::from_json_signal(json_err_sig, tokens)
            .hide_header(true)
            .streaming_mode(false)
            .mount()
    });
    let _: FrameStats = app2.step_frame().expect("invalid json error card frame");
    let err_texts: Vec<String> = app2.get_scene().with_read(
        |tree: &SceneTree| {
            let mut buf: Vec<String> = Vec::new();
            collect_all_texts(tree, err_root, &mut buf);
            buf
        },
        Vec::new(),
    );
    assert!(!err_texts.is_empty());
    ReactiveRuntime::reset();
}

#[test]
fn ai_dynamic_expr_builtins_normalizer_aliases_and_error_paths_coverage() {
    ReactiveRuntime::reset();
    let def_spec: AiDynamicSpec = AiDynamicSpec::default();
    assert_eq!(def_spec.get_version(), AI_DYNAMIC_SCHEMA_VERSION);
    let def_src: AiDynamicSource = AiDynamicSource::default();
    assert!(matches!(def_src, AiDynamicSource::Spec(_)));
    let errs: [AiDynamicParseError; 4] = [
        AiDynamicParseError::EmptyInput,
        AiDynamicParseError::InvalidJson("bad".to_string()),
        AiDynamicParseError::BudgetExceeded("too deep".to_string()),
        AiDynamicParseError::InvalidSpec("bad url".to_string()),
    ];
    for err in errs.iter() {
        assert!(!err.to_string().is_empty());
    }
    assert_eq!(
        parse_ai_dynamic_spec("   "),
        Err(AiDynamicParseError::EmptyInput)
    );
    assert!(parse_streaming_ai_dynamic_spec("   ").is_none());
    assert!(parse_streaming_ai_dynamic_spec("plain text no braces").is_none());
    let partial_tabs: Option<AiDynamicSpec> = parse_streaming_ai_dynamic_spec(
        r#"{"title":"T","root":{"type":"tabs","tabs":[{"label":"A","children":[{"type":"text","text":"ok"},{"type":"button"}]},{"bad":1}]}}"#,
    );
    assert!(partial_tabs.is_some());
    let partial_ops: Option<AiDynamicSpec> = parse_streaming_ai_dynamic_spec(
        r#"{"root":{"type":"column","children":[{"type":"button","label":"Go","on_click":[{"action":"set","key":"x","value":1},{"op":"if","condition_expr":"true","then_ops":[{"op":"inc","key":"x"}],"else_ops":[{"op":"bad_incomplete"}]},{"missing_op":true}]}]}}"#,
    );
    assert!(partial_ops.is_some());
    let all_aliases_json: &str = r#"{
        "root": {
            "kind": "vstack",
            "children": [
                {"component": "hstack", "children": [
                    {"type": "btn", "label": "B", "on_click": [
                        {"action": "set", "key": "a", "value": 1},
                        {"op": "toggle", "key": "b"},
                        {"op": "add", "key": "a", "delta": 2},
                        {"op": "compute", "key": "c", "expr": "a + 1"},
                        {"op": "push", "key": "arr", "value_expr": "1"},
                        {"op": "delete_item", "key": "arr", "index_expr": "0"},
                        {"op": "update_item", "key": "arr", "index_expr": "0", "field": "x", "value_expr": "2"},
                        {"op": "toggle_item", "key": "arr", "index_expr": "0", "field": "f"},
                        {"op": "filter", "key": "arr", "predicate_expr": "true"},
                        {"op": "reset"},
                        {"op": "notify", "message_expr": "'hi'"},
                        {"op": "copy", "text_expr": "'hi'"},
                        {"op": "open_webview", "url_expr": "'https:\u002f\u002fexample.com'"},
                        {"op": "close_webview"},
                        {"op": "dispatch", "action": "act", "payload_expr": "a"}
                    ]},
                    {"type": "webview", "url": "https:\u002f\u002fexample.com"},
                    {"type": "for_each", "items_key": "arr", "template": [{"type": "text", "text": "x"}]},
                    {"type": "when", "when_expr": "true", "then_nodes": [{"type": "code", "code": "x"}]},
                    {"type": "file_tree", "nodes": []},
                    {"type": "kv", "items": [{"key": "k", "value": "v"}]},
                    {"type": "kpi", "label": "L", "value": "1"},
                    {"type": "callout", "title": "T"},
                    {"type": "hr"},
                    {"type": "toggle", "state_key": "b", "label": "T"},
                    {"type": "dropdown", "state_key": "s", "options": ["A"]},
                    {"type": "diagram", "source": "graph TD\nA-->B"},
                    {"type": "data_table", "columns": ["C"], "rows": [["1"]]}
                ]}
            ]
        }
    }"#;
    let alias_spec: AiDynamicSpec =
        parse_ai_dynamic_spec(all_aliases_json).expect("all aliases parse cleanly");
    assert_eq!(alias_spec.get_version(), AI_DYNAMIC_SCHEMA_VERSION);
    let mut state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = state.insert("n".to_string(), Value::from(10.5));
    let _: Option<Value> = state.insert("s".to_string(), Value::String("  AbC  ".to_string()));
    let _: Option<Value> = state.insert(
        "arr".to_string(),
        Value::Array(vec![
            Value::from(1),
            Value::from(2),
            Value::String("z".to_string()),
        ]),
    );
    let mut obj_map: Map<String, Value> = Map::new();
    let _: Option<Value> = obj_map.insert("flag".to_string(), Value::Bool(true));
    let _: Option<Value> = obj_map.insert("score".to_string(), Value::from(7));
    let _: Option<Value> = state.insert("obj".to_string(), Value::Object(obj_map.clone()));
    let _: Option<Value> = state.insert(
        "recs".to_string(),
        Value::Array(vec![Value::Object(obj_map)]),
    );
    let scope: AiDynamicEvalScope = AiDynamicEvalScope::with_item(
        "item".to_string(),
        Value::String("scoped".to_string()),
        "idx".to_string(),
        3,
    );
    assert_eq!(AiDynamicSpec::eval_expr("", &state, &scope), Value::Null);
    assert_eq!(
        AiDynamicSpec::eval_expr("{{n}}", &state, &scope),
        Value::from(10.5)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("len(arr) + len(s) + len(obj) + len(null)", &state, &scope),
        Value::from(12)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("round(4.56789, 2)", &state, &scope),
        Value::from(4.57)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("floor(3.9) + ceil(1.1) + abs(-4)", &state, &scope),
        Value::from(9)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr(
            "min() + max() + min(5, 2, 9) + max(1, 8, 3)",
            &state,
            &scope
        ),
        Value::from(10)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("upper(trim(s)) + ':' + lower('HI')", &state, &scope),
        Value::String("ABC:hi".to_string())
    );
    assert_eq!(
        AiDynamicSpec::eval_expr(
            "contains('hello', 'ell') && contains(arr, 2) && !contains(123, 1)",
            &state,
            &scope
        ),
        Value::Bool(true)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr(
            "count_where(recs, 'flag', true) + count_where(123, 'a', 1)",
            &state,
            &scope
        ),
        Value::from(1)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("str(obj.score)", &state, &scope),
        Value::String("7".to_string())
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("num('4.5') * 2 / 3 % 2", &state, &scope),
        Value::from(1)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("10 / 0 + 10 % 0", &state, &scope),
        Value::from(0)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("unknown_fn(1)", &state, &scope),
        Value::Null
    );
    assert_eq!(
        AiDynamicSpec::eval_expr(
            "(1 < 2 && 2 <= 2 && 3 > 2 && 3 >= 3 && 1 != 2) ? [1, 2][1] : 0",
            &state,
            &scope
        ),
        Value::from(2)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("false || ({'k': 9}.k == 9 && -(-3) == 3)", &state, &scope),
        Value::Bool(true)
    );
    assert_eq!(
        AiDynamicSpec::eval_expr("item + ':' + str(idx)", &state, &scope),
        Value::String("scoped:3".to_string())
    );
    let mut bad_url_ops_spec: String = concat!(
        "{\"root\":{\"type\":\"web_view\",\"url\":\"ftp:",
        "/",
        "/bad.example.com\"}}"
    )
    .to_string();
    assert!(parse_ai_dynamic_spec(&bad_url_ops_spec).is_err());
    bad_url_ops_spec = r#"{"root":{"type":"web_view","url":"   "}}"#.to_string();
    assert!(parse_ai_dynamic_spec(&bad_url_ops_spec).is_err());
    let tmpl_url_spec: AiDynamicSpec = parse_ai_dynamic_spec(concat!(
        "{\"root\":{\"type\":\"web_view\",\"url\":\"https:",
        "/",
        "/{{host}}\"}}"
    ))
    .expect("template url allowed");
    assert_eq!(tmpl_url_spec.get_version(), AI_DYNAMIC_SCHEMA_VERSION);
    ReactiveRuntime::reset();
}

#[test]
fn ai_dynamic_script_vm_supports_user_functions_rich_2d_3d_audio_host_and_fuel_cap() {
    let script_src: &str = concat!(
        "fn fib(n) {\n",
        "  if (n <= 1) { return n; }\n",
        "  return fib(n - 1) + fib(n - 2);\n",
        "}\n",
        "function scale_add(a, b) {\n",
        "  return (a ?? 0) * 2 + (b ?? 1);\n",
        "}\n",
        "let f6 = fib(6);\n",
        "let sc = scale_add(null, 5);\n",
        "let bits = ((1 << 4) | 3) & 19;\n",
        "let arr = [1, 2];\n",
        "arr.push(3);\n",
        "let upper_txt = \"  euv  \".trim().upper();\n",
        "let n2 = noise2d(1.25, 2.75);\n",
        "state.fib6 = f6;\n",
        "state.scaled = sc;\n",
        "state.bits = bits;\n",
        "state.arr_len = arr.len;\n",
        "state.upper_txt = upper_txt;\n",
        "state.noise_ok = n2 >= -2.0 && n2 <= 2.0;\n",
        "clear(\"#0f172a\");\n",
        "gradient_rect(0, 0, 320, 200, \"#0f172a\", \"#1e1b4b\", 6, 45);\n",
        "shadow(10, 10, 60, 30, 4, 8, \"#00000088\");\n",
        "rect(10, 10, 60, 30, \"#22c55e\", 4);\n",
        "rect_stroke(8, 8, 64, 34, \"#38bdf8\", 2, 4);\n",
        "circle(100, 50, 12, \"#f59e0b\");\n",
        "circle_stroke(100, 50, 15, \"#ffffff\", 1.5);\n",
        "ellipse(140, 50, 18, 10, \"#ec4899\");\n",
        "triangle(180, 40, 200, 70, 160, 70, \"#a855f7\");\n",
        "polygon([[210, 40], [240, 40], [250, 65], [200, 65]], \"#14b8a6\");\n",
        "polyline([[10, 100], [50, 120], [90, 100]], \"#f43f5e\", 2, false);\n",
        "line(10, 140, 200, 140, \"#e2e8f0\", 1.5);\n",
        "arc(260, 100, 18, 0, 3.14, \"#fbbf24\", 2);\n",
        "grid(0, 0, 320, 200, 32, \"#33415544\", 1);\n",
        "sprite_grid(20, 150, 3, [\".1.\", \"111\", \".1.\"], { \"1\": \"#fde047\" });\n",
        "clip_rect(0, 0, 320, 200);\n",
        "text(160, 16, upper_txt, 14, \"#ffffff\", \"center\", true, true);\n",
        "pop_clip();\n",
        "clip_rounded(4, 4, 312, 192, 8);\n",
        "pop_clip();\n",
        "scene3d_sky(\"#020617\", \"#1e1b4b\");\n",
        "scene3d_camera([0, 3, 7], [0, 0, 0], 50);\n",
        "scene3d_light(0.5, 0.9, 0.6, 0.3);\n",
        "scene3d_grid(8, 1.0, \"#334155\");\n",
        "scene3d_mesh(\"Hero\", \"sphere\", [0, 0, 0], [0, 0.5, 0], [1, 1, 1], \"#38bdf8\");\n",
        "scene3d_line([0, 0, 0], [2, 1, 0], \"#f59e0b\", 1.5);\n",
        "scene3d_text(\"HERO\", [0, 1.4, 0], \"#ffffff\");\n",
        "play_sound(\"success\", 0.6, 0.0, 1.0);\n",
        "play_tone(520, 45, 0.25, \"sine\");\n",
        "toast(\"vm-complete\");\n",
        "copy_text(\"copied-v2\");\n",
        "emit_action(\"score_up\", { points: f6 });\n",
        "open_webview(\"https://euv-dev.github.io/euv/\", \"Docs\");\n",
        "close_webview();\n",
        "send_prompt(\"/status\");\n",
        "return f6 + sc;\n",
    );
    let compiled: CompiledDynamicScript =
        AiDynamicScriptVm::compile(script_src).expect("compile v2 script");
    let state: AiDynamicStateMap = AiDynamicStateMap::new();
    let event: AiDynamicStateMap = AiDynamicStateMap::new();
    let res: AiScriptExecResult =
        AiDynamicScriptVm::execute_compiled(&compiled, &state, &event, (320.0, 200.0))
            .expect("execute compiled v2 script");
    let st: &BTreeMap<String, Value> = res.resolved_state(&state);
    assert_eq!(st.get("fib6"), Some(&Value::from(8)));
    assert_eq!(st.get("scaled"), Some(&Value::from(5)));
    assert_eq!(st.get("bits"), Some(&Value::from(19)));
    assert_eq!(st.get("arr_len"), Some(&Value::from(3)));
    assert_eq!(st.get("upper_txt"), Some(&Value::String("EUV".to_string())));
    assert_eq!(st.get("noise_ok"), Some(&Value::Bool(true)));
    assert_eq!(res.return_value, Some(Value::from(13)));
    assert_eq!(res.get_draw_commands().len(), 20);
    assert_eq!(res.get_scene3d_commands().len(), 7);
    assert_eq!(res.get_audio_commands().len(), 2);
    assert_eq!(res.get_host_commands().len(), 6);
    assert!(
        AiDynamicScriptVm::execute(
            "while (true) { let a = 1; }",
            &state,
            &event,
            (100.0, 100.0)
        )
        .is_err()
    );
    assert!(
        AiDynamicScriptVm::execute(
            "fn loop_rec(n) { return loop_rec(n + 1); } return loop_rec(0);",
            &state,
            &event,
            (100.0, 100.0)
        )
        .is_err()
    );
}

#[test]
fn openui_lang_and_stream_compiler_preserve_live_state_across_progressive_chunks() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let full_openui: &str = r##"
title = "Live Stream Arcade"
state = { score: 10, hp: 3 }
root = Column([hdr, badge_a, badge_b], 8)
hdr = Heading("Score: {{state.score}}", 2)
badge_a = Badge("HP: {{state.hp}}", "success")
badge_b = Badge("Ready", "primary")
"##;
    let mut compiler: AiDynamicStreamCompiler = AiDynamicStreamCompiler::default();
    let cut: usize = full_openui.find("badge_b").expect("cut marker");
    let changed_partial: bool = compiler.push_chunk(&full_openui[..cut]);
    assert!(changed_partial);
    assert!(compiler.latest_spec.is_some());
    let changed_full: bool = compiler.push_chunk(&full_openui[cut..]);
    assert!(changed_full);
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Complete);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    let stream_sig: Signal<String> = Signal::new(full_openui[..cut].to_string());
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(AiDynamicStateMap::new());
    let root_id: NodeId = app.mount(move || {
        EuvAiDynamicUi::from_stream_signal(stream_sig, tokens)
            .state(state_sig)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("partial openui frame");
    assert_eq!(
        state_sig.get_untracked().get("score"),
        Some(&Value::from(10))
    );
    let mut mutated: AiDynamicStateMap = state_sig.get_untracked();
    let _: Option<Value> = mutated.insert("score".to_string(), Value::from(999));
    let _: bool = state_sig.set(mutated);
    let _: bool = stream_sig.set(full_openui.to_string());
    let _: FrameStats = app.step_frame().expect("complete openui frame");
    assert_eq!(
        state_sig.get_untracked().get("score"),
        Some(&Value::from(999))
    );
    let texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut buf: Vec<String> = Vec::new();
            collect_all_texts(tree, root_id, &mut buf);
            buf
        },
        Vec::new(),
    );
    assert!(texts.iter().any(|t: &String| t == "Score: 999"));
    assert!(texts.iter().any(|t: &String| t == "Ready"));
    ReactiveRuntime::reset();
}

#[test]
fn headless_playable_2d_game_and_scriptable_3d_scene_mount_render_and_pick() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let openui_game_and_3d: &str = r##"
title = "Unified 2D + 3D + V2 Widgets"
state = { score: 0, picked: "None", bio: "hello", choice: "Alpha", modal_open: false }
on_mount = @Run("boot_game")
boot_game = Script("""
state.score = 42;
play_sound("click", 0.5);
""")
draw_2d = Script("""
gradient_rect(0, 0, 240, 140, "#0f172a", "#1e293b", 0, 0);
sprite_grid(12, 12, 3, [".1.", "111", ".1."], { "1": "#fde047" });
circle(120, 70, 14, "#38bdf8");
text(120, 118, "SCORE " + str(state.score), 12, "#ffffff", "center", true, true);
""")
draw_3d = Script("""
scene3d_sky("#020617", "#1e1b4b");
scene3d_light(0.5, 0.8, 0.6, 0.35);
scene3d_grid(6, 1.0, "#334155");
scene3d_mesh("Core", "sphere", [0, 0, 0], [0, 0.5, 0], [1.0, 1.0, 1.0], "#38bdf8");
scene3d_mesh("Ring", "torus", [0, 0, 0], [1.2, 0.3, 0], [1.4, 1.4, 0.3], "#f59e0b");
scene3d_line([0, 0, 0], [2, 1, 0], "#22c55e", 1.5);
scene3d_text("CORE", [0, 1.4, 0], "#ffffff");
""")
root = Column([card_box, game_2d, scene_3d, extras], 8)
card_box = Box([Stack([Avatar("EV", "primary"), Spinner("Running")])])
game_2d = GameCanvas("Mini Arcade", 240, 140, draw_2d, { fps: 60, controls: true, fullscreen: true })
scene_3d = Scene3d("Mini 3D", 260, 160, draw_3d, { fps: 60, fullscreen: true })
extras = Column([Textarea("bio", "Notes"), RadioGroup("choice", ["Alpha", "Beta"]), DiffViewer("a\nb", "a\nc"), JsonTree("{\"ok\":true}"), Modal("Info", "modal_open", [Text("Inside Modal")])], 6)
"##;
    let spec: AiDynamicSpec = parse_ai_dynamic_spec(openui_game_and_3d).expect("parse v2 showcase");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Dark);
    let events_seen: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let events_sink: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::clone(&events_seen);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(spec.get_initial_state().clone());
    let _: NodeId = app.mount(move || {
        EuvAiDynamicUi::from_spec(spec, tokens)
            .state(state_sig)
            .on_host_event(move |ev: AiDynamicHostEvent| {
                events_sink.borrow_mut().push(ev);
            })
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("render v2 2d+3d frame");
    assert_eq!(
        state_sig.get_untracked().get("score"),
        Some(&Value::from(42))
    );
    assert!(events_seen
        .borrow()
        .iter()
        .any(|ev: &AiDynamicHostEvent| matches!(ev, AiDynamicHostEvent::PlaySound { cue, .. } if cue == "click")));
    let all_shapes: [AiScene3dShape; 8] = [
        AiScene3dShape::Cube,
        AiScene3dShape::Sphere,
        AiScene3dShape::Cylinder,
        AiScene3dShape::Cone,
        AiScene3dShape::Pyramid,
        AiScene3dShape::Torus,
        AiScene3dShape::Octahedron,
        AiScene3dShape::Plane,
    ];
    for shape in all_shapes {
        let (verts, tris): (Vec<[f32; 3]>, Vec<[usize; 3]>) = build_ai_scene3d_mesh(shape);
        assert!(!verts.is_empty());
        assert!(!tris.is_empty());
        assert!(
            verts
                .iter()
                .all(|v: &[f32; 3]| v[0].is_finite() && v[1].is_finite() && v[2].is_finite())
        );
    }
    let scene_cmds: Vec<AiScene3dCmd> = vec![
        AiScene3dCmd::Sky {
            top_color: "#020617".to_string(),
            bottom_color: "#1e1b4b".to_string(),
        },
        AiScene3dCmd::Camera {
            eye: [0.0, 2.0, 5.0],
            target: [0.0, 0.0, 0.0],
            fov_deg: 50.0,
        },
        AiScene3dCmd::Light {
            dir: [0.5, 0.9, 0.7],
            color: "#ffffff".to_string(),
            intensity: 1.0,
        },
        AiScene3dCmd::Grid {
            size: 6.0,
            step: 1.0,
            y: 0.0,
            color: "#334155".to_string(),
        },
        AiScene3dCmd::Mesh {
            id: "Planet".to_string(),
            shape: AiScene3dShape::Sphere,
            pos: [0.0, 0.0, 0.0],
            rot: [0.0, 0.4, 0.0],
            scale: [1.2, 1.2, 1.2],
            color: "#38bdf8".to_string(),
            wireframe: false,
            metallic: 0.0,
            roughness: 0.45,
            emissive: 0.0,
        },
        AiScene3dCmd::Line3d {
            from: [0.0, 0.0, 0.0],
            to: [1.5, 1.0, 0.0],
            color: "#f59e0b".to_string(),
            width: 1.5,
        },
        AiScene3dCmd::BillboardText {
            pos: [0.0, 1.5, 0.0],
            text: "PLANET".to_string(),
            size: 12.0,
            color: "#ffffff".to_string(),
        },
    ];
    let mut dl: DisplayList = DisplayList::default();
    let mut hits: Vec<AiScene3dHitBox> = Vec::new();
    paint_ai_scene3d_commands(
        &mut dl,
        Rect::new(0.0, 0.0, 320.0, 240.0),
        &scene_cmds,
        (0.0, 0.0, 1.0),
        tokens.get_palette(),
        &mut hits,
    );
    assert!(!dl.is_empty());
    assert!(
        hits.iter()
            .any(|hb: &AiScene3dHitBox| hb.object_id == "Planet")
    );
    ReactiveRuntime::reset();
}

#[test]
fn ai_dynamic_scene_color_cue_key_canvas_paint_and_style_full_coverage() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Dark);
    let pal: ThemePalette = tokens.get_palette();
    assert!(parse_ai_dynamic_color("", pal).is_none());
    assert!(parse_ai_dynamic_color("#f0a", pal).is_some());
    assert!(parse_ai_dynamic_color("#112233", pal).is_some());
    assert!(parse_ai_dynamic_color("#11223380", pal).is_some());
    assert!(parse_ai_dynamic_color("#12", pal).is_none());
    assert!(parse_ai_dynamic_color("#zzz", pal).is_none());
    for tok in [
        "primary",
        "secondary",
        "muted",
        "muted_foreground",
        "card",
        "background",
        "foreground",
        "border",
        "success",
        "warning",
        "destructive",
        "transparent",
    ] {
        assert!(parse_ai_dynamic_color(tok, pal).is_some(), "{tok}");
    }
    assert!(parse_ai_dynamic_color("nonexistent_token", pal).is_none());
    for cue in [
        "laser",
        "shoot",
        "explosion",
        "hit",
        "pickup",
        "coin",
        "bounce",
        "dash",
        "jump",
        "gameover",
        "victory",
        "win",
        "combo",
        "checkpoint",
        "wave_clear",
        "splash",
        "click",
        "other",
    ] {
        let _: SoundCue = resolve_ai_sound_cue(cue);
    }
    for kc in [
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::Space,
        KeyCode::Enter,
        KeyCode::Escape,
        KeyCode::Backspace,
        KeyCode::Tab,
        KeyCode::Character('a'),
        KeyCode::Character('0'),
        KeyCode::Delete,
    ] {
        let _: Option<String> = key_code_to_ai_key_name(kc);
    }
    let script_all_2d: &str = r##"
clear("#0f172a");
gradient_rect(0, 0, 320, 200, "#0f172a", "#1e1b4b", 8, 90);
shadow(10, 10, 60, 30, 4, 8, "#00000088");
rect(10, 10, 60, 30, "#22c55e", 4);
rect_stroke(8, 8, 64, 34, "#38bdf8", 2, 4);
circle(100, 50, 12, "#f59e0b");
circle_stroke(100, 50, 15, "#ffffff", 1.5);
ellipse(140, 50, 18, 10, "#ec4899");
triangle(180, 40, 200, 70, 160, 70, "#a855f7");
polygon([[210, 40], [240, 40], [250, 65], [200, 65]], "#14b8a6");
polyline([[10, 100], [50, 120], [90, 100]], "#f43f5e", 2, true);
polyline([[10, 110], [50, 130], [90, 110]], "#f43f5e", 2, false);
line(10, 140, 200, 140, "#e2e8f0", 1.5);
arc(260, 100, 18, 0, 180, "#fbbf24", 2, false);
arc(260, 130, 14, 0, 120, "#38bdf8", 2, true);
grid(0, 0, 320, 200, 32, "#33415544", 1);
sprite_grid(20, 150, 3, [".1.", "111", ".1."], { "1": "#fde047" });
clip_rect(0, 0, 320, 200);
text(160, 16, "CENTER", 14, "#ffffff", "center", true, true);
text(300, 34, "RIGHT", 12, "#ffffff", "right", false, false);
text(12, 34, "LEFT", 12, "#ffffff", "left", false, true);
pop_clip();
clip_rounded(4, 4, 312, 192, 8);
pop_clip();
pop_clip();
"##;
    let empty: AiDynamicStateMap = AiDynamicStateMap::new();
    let res: AiScriptExecResult =
        AiDynamicScriptVm::execute(script_all_2d, &empty, &empty, (320.0, 200.0))
            .expect("run 2d draw script");
    let mut dl: DisplayList = DisplayList::default();
    paint_ai_canvas_commands(
        &mut dl,
        Rect::new(0.0, 0.0, 320.0, 200.0),
        res.get_draw_commands(),
        pal,
    );
    assert!(dl.len() > 20);
    let style_cases: [&str; 4] = [
        r##"{"width":"100%","height":"240px","min_width":"120","max_width":"fit","min_height":"auto","max_height":"600","padding":12,"padding_x":16,"padding_y":8,"margin":4,"gap":6,"flex_direction":"row","flex_wrap":true,"justify":"between","align":"center","flex_grow":1,"flex_shrink":0,"position":"relative","top":2,"right":2,"bottom":2,"left":2,"z_index":3,"background":"card","gradient_start":"#111","gradient_end":"#222","gradient_angle":45,"color":"foreground","border_width":1.5,"border_color":"border","radius":8,"opacity":0.95,"shadow_blur":10,"shadow_y":4,"shadow_color":"#00000044","overflow":"hidden","cursor":"pointer","font_size":14,"font_weight":"bold","text_align":"center","monospace":true}"##,
        r##"{"flex_direction":"column","flex_wrap":false,"justify":"start","align":"start","position":"absolute","border_color":"primary","overflow":"scroll","cursor":"grab","font_weight":"medium","text_align":"left"}"##,
        r##"{"justify":"end","align":"end","overflow":"visible","cursor":"default","font_weight":"semibold","text_align":"right"}"##,
        r##"{"justify":"around","align":"stretch","font_weight":"normal"}"##,
    ];
    for raw in style_cases {
        let parsed: AiDynamicStyle = from_str::<AiDynamicStyle>(raw).expect("parse style");
        let _: Style = compile_ai_dynamic_style(&parsed, tokens);
    }
    let evenly_st: AiDynamicStyle =
        from_str::<AiDynamicStyle>(r##"{"justify":"evenly","align":"center"}"##)
            .expect("parse evenly style");
    let _: Style = compile_ai_dynamic_style(&evenly_st, tokens);
}

#[test]
fn ai_dynamic_vm_full_language_stdlib_and_diagnostics_coverage() {
    let empty: AiDynamicStateMap = AiDynamicStateMap::new();
    let script: &str = concat!(
        "/* block comment */\n",
        "// line comment\n",
        "const base = 10;\n",
        "let x = base;\n",
        "x += 5; x -= 3; x *= 2; x /= 4; x %= 4;\n",
        "let s = \"a\\nb\\rc\\td\\\\\\\"\\'\";\n",
        "let sq = 'single\\'ok';\n",
        "let neg = -x;\n",
        "let inv = 0 - neg;\n",
        "let not_v = !false;\n",
        "let logic = (1 == 1) && (1 != 2) && (1 < 2) && (2 <= 2) && (3 > 2) && (3 >= 3) && (false || true);\n",
        "let sc_false = false && (1 / 0 == 0);\n",
        "let sc_true = true || (1 / 0 == 0);\n",
        "let bw = ((6 & 3) | (1 << 3) | (16 >> 2)) ^ 1;\n",
        "let tern = logic ? 100 : 200;\n",
        "let coal = null ?? tern;\n",
        "let acc = 0;\n",
        "let w = 0;\n",
        "while (w < 6) {\n",
        "  w += 1;\n",
        "  if (w == 2) { continue; }\n",
        "  if (w == 5) { break; }\n",
        "  acc += w;\n",
        "}\n",
        "for i in 0..5 {\n",
        "  if (i == 1) { continue; }\n",
        "  if (i == 4) { break; }\n",
        "  acc += i;\n",
        "}\n",
        "for item in [10, 20, 30] {\n",
        "  if (item == 20) { continue; }\n",
        "  acc += item;\n",
        "}\n",
        "let branch = 0;\n",
        "if (false) { branch = 1; } else if (false) { branch = 2; } else if (true) { branch = 3; } else { branch = 4; }\n",
        "let arr = [3, 1, 2];\n",
        "arr.sort();\n",
        "arr.reverse();\n",
        "arr.push(9);\n",
        "arr.pop();\n",
        "arr.remove(0);\n",
        "let c_arr = concat(arr, [7, 8]);\n",
        "let sl = slice(c_arr, 0, 2);\n",
        "let obj = { a: 1, b: 2 };\n",
        "let ks = keys(obj);\n",
        "let vs = values(obj);\n",
        "let has_a = has(obj, \"a\");\n",
        "let jp = json_parse(\"{\\\"k\\\":9}\");\n",
        "let js = json_stringify(jp);\n",
        "let txt = \"  Hello,World  \";\n",
        "let st_ops = txt.trim().lower().upper();\n",
        "let parts = split(\"a,b,c\", \",\");\n",
        "let joined = join(parts, \"-\");\n",
        "let rep = replace(joined, \"-\", \"_\");\n",
        "let s_flags = starts_with(rep, \"a\") && ends_with(rep, \"c\") && contains(rep, \"b\") && index_of(rep, \"b\") == 2;\n",
        "let m = abs(-4) + min(3, 5) + max(3, 5) + clamp(9, 0, 5) + floor(2.9) + ceil(2.1) + round(2.6) + sqrt(9) + pow(2, 3) + sin(0) + cos(0) + tan(0) + atan2(0, 1) + hypot(3, 4) + lerp(0, 10, 0.5) + sign(-2) + sign(0) + sign(2);\n",
        "let r1 = rand();\n",
        "let r2 = rand_int(1, 5);\n",
        "let t_str = type_of(obj) + type_of(arr) + type_of(true) + type_of(null) + type_of(1) + type_of(\"s\");\n",
        "state.nested.val = 1;\n",
        "state.arr_m = [10, 20];\n",
        "state.arr_m[1] += 5;\n",
        "state.summary = { acc: acc, bw: bw, coal: coal, branch: branch, s_flags: s_flags, m: m, has_a: has_a, js: js, st_ops: st_ops, sl_len: len(sl), ks_len: len(ks), vs_len: len(vs), r_ok: r1 >= 0 && r2 >= 1, neg: neg, inv: inv, not_v: not_v, sc: !sc_false && sc_true, t_str: t_str, s_len: len(s) + len(sq) };\n",
        "return acc;\n",
    );
    let res: AiScriptExecResult =
        AiDynamicScriptVm::execute(script, &empty, &empty, (320.0, 240.0))
            .expect("execute full stdlib vm script");
    assert_eq!(
        res.resolved_state(&empty).get("arr_m"),
        Some(&json!([10, 25]))
    );
    assert!(res.return_value.is_some());
    let big: String = "a".repeat(AI_SCRIPT_MAX_BYTES + 16);
    assert!(AiDynamicScriptVm::compile(&big).is_err());
    for safe_zero in [
        "let x = 1 / 0;",
        "let x = 1 % 0;",
        "let a = 1; a /= 0;",
        "let a = 1; a %= 0;",
    ] {
        assert!(
            AiDynamicScriptVm::execute(safe_zero, &empty, &empty, (100.0, 100.0)).is_ok(),
            "expected safe zero fallback for: {safe_zero}"
        );
    }
    for bad in [
        "let s = \"unterminated",
        "let x = @;",
        "state.arr[-1] = 2;",
        "if (true) { let a = 1",
        "fn f(123) {}",
        "let o = { 1: 2 };",
        "let o = { a: 1 b: 2 };",
        "let a = [1 2];",
        "let x = );",
        "let x = a.123;",
    ] {
        assert!(
            AiDynamicScriptVm::execute(bad, &empty, &empty, (100.0, 100.0)).is_err(),
            "expected error for: {bad}"
        );
    }
}

#[test]
fn ai_dynamic_openui_all_components_actions_and_stream_compiler_coverage() {
    let full_openui: &str = concat!(
        "// comment line\n",
        "# hash comment line\n",
        "title = \"All OpenUI\"\n",
        "subtitle = \"Full parity\"\n",
        "state = { count: 1, flag: true, name: \"euv\", bio: \"notes\", vol: 50, choice: \"A\", modal_open: false, items: [{ title: \"One\" }] }\n",
        "on_mount = @Run(\"init_fn\")\n",
        "init_fn = Script(\"\"\"\n",
        "state.count = state.count + 1;\n",
        "\"\"\")\n",
        "draw_2d = Script(\"\"\"\n",
        "clear(\"#111\");\n",
        "rect(2, 2, 20, 20, \"#38bdf8\", 4);\n",
        "\"\"\")\n",
        "draw_3d = Script(\"\"\"\n",
        "scene3d_sky(\"#020617\", \"#1e1b4b\");\n",
        "scene3d_mesh(\"Cube1\", \"cube\", [0, 0, 0], [0, 0.2, 0], [1, 1, 1], \"#22c55e\");\n",
        "\"\"\")\n",
        "root = Column([hdr, texts, badges, stats, al, pr, dv, sp, box_n, stack_n, grid_n, card1, card2, card3, modal_n, btns, ctrls, rich, c2d_a, c2d_b, s3d_a, s3d_b, cond_n, rep_n, av_n, sp_n], 8)\n",
        "hdr = Heading(\"Title\", 2)\n",
        "texts = Row([Text(\"Body\"), Text(\"Muted\", \"muted\"), Text(\"Bold\", \"bold\"), Text(\"Mono\", \"mono\"), Text(\"Code\", \"code\")], 6, true)\n",
        "badges = Row([Badge(\"P\", \"primary\"), Badge(\"S\", \"success\"), Badge(\"W\", \"warning\"), Badge(\"D\", \"danger\"), Badge(\"N\", \"neutral\")], 4)\n",
        "stats = Metric(\"FPS\", \"60\", \"+10\", \"success\")\n",
        "al = Alert(\"Notice\", \"All green\", \"primary\")\n",
        "pr = Progress(\"0.5\", \"Half\")\n",
        "dv = Divider()\n",
        "sp = Spacer(12)\n",
        "box_n = Box([Text(\"Boxed\")], { padding: 8, radius: 6, background: \"card\" }, @Set(\"flag\", false))\n",
        "stack_n = Stack([Text(\"Stacked\")], { padding: 4 })\n",
        "grid_n = Grid(2, [Text(\"G1\"), Text(\"G2\")], 8)\n",
        "card1 = Card(\"OnlyTitle\")\n",
        "card2 = Card(\"TitleAndKids\", [Text(\"Body\")])\n",
        "card3 = Card(\"FullCard\", \"Sub\", [Text(\"Body\")])\n",
        "modal_n = Modal(\"Dialog\", \"modal_open\", [Text(\"ModalBody\")])\n",
        "btns = Row([\n",
        "  Button(\"Set\", @Set(\"count\", 5), \"primary\"),\n",
        "  Button(\"Inc\", @Inc(\"count\", 2), \"secondary\"),\n",
        "  Button(\"Tog\", @Toggle(\"flag\"), \"outline\"),\n",
        "  Button(\"Eval\", @Eval(\"count\", \"count + 1\"), \"ghost\"),\n",
        "  Button(\"Run\", @Run(\"init_fn\"), \"destructive\"),\n",
        "  Button(\"InlineScript\", @Script(\"state.count = 9;\"), \"outline\"),\n",
        "  Button(\"Reset\", @Reset(), \"outline\"),\n",
        "  Button(\"Toast\", @Toast(\"Hi\"), \"outline\"),\n",
        "  Button(\"Copy\", @Copy(\"txt\"), \"outline\"),\n",
        "  Button(\"Web\", @OpenUrl(\"https://euv-dev.github.io/euv/\", \"Docs\"), \"outline\"),\n",
        "  Button(\"CloseWeb\", @CloseWebView(), \"outline\"),\n",
        "  Button(\"Prompt\", @ToAssistant(\"/help\"), \"outline\"),\n",
        "  Button(\"Sound\", @Sound(\"click\", 0.5), \"outline\"),\n",
        "  Button(\"Emit\", @Emit(\"act\", \"count\"), \"outline\")\n",
        "], 6)\n",
        "ctrls = Column([\n",
        "  Input(\"name\", \"Name\", @Toast(\"Submitted\")),\n",
        "  Textarea(\"bio\", \"Bio\", 80),\n",
        "  Switch(\"flag\", \"Enabled\"),\n",
        "  Toggle(\"flag\", \"Alias\"),\n",
        "  Slider(\"vol\", 0, 100, 5, \"Volume\"),\n",
        "  RadioGroup(\"choice\", [\"A\", \"B\"]),\n",
        "  DiffViewer(\"a\\nb\", \"a\\nc\"),\n",
        "  JsonTree(\"{\\\"x\\\":1}\")\n",
        "], 6)\n",
        "rich = Column([\n",
        "  Markdown(\"**bold**\"),\n",
        "  CodeBlock(\"fn f() {}\", \"rust\", \"f.rs\"),\n",
        "  Mermaid(\"graph TD; A-->B;\"),\n",
        "  WebView(\"Docs\", \"https://euv-dev.github.io/euv/\")\n",
        "], 6)\n",
        "c2d_a = GameCanvas(\"TitleFirst\", 240, 140, draw_2d, { bg: \"#000\", on_mount: init_fn, on_tick: init_fn, fps: 30, on_key: init_fn, on_pointer_down: init_fn, on_pointer_move: init_fn, on_pointer_up: init_fn, on_wheel: init_fn, controls: true, fullscreen: true })\n",
        "c2d_b = Canvas2d(200, 120, { background: \"#111\", draw: draw_2d, tick_ms: 33, controls: false, allow_fullscreen: false })\n",
        "s3d_a = Scene3d(\"TitleFirst3D\", 320, 200, draw_3d, { on_tick: init_fn, fps: 30, on_key: init_fn, on_pick: init_fn, fullscreen: true })\n",
        "s3d_b = Viewport3d(\"Declarative3D\", { shape: \"torus\", accent: \"#38bdf8\", auto_rotate: true, height: 180, draw: draw_3d, tick_ms: 50, allow_fullscreen: false })\n",
        "cond_n = Conditional(\"flag\", [Text(\"Yes\")], [Text(\"No\")])\n",
        "rep_n = Repeat(\"items\", [Text(\"{{item.title}}\")], \"Empty\")\n",
        "av_n = Avatar(\"EV\", 32)\n",
        "sp_n = Spinner(\"Loading\", 20)\n",
    );
    let spec: AiDynamicSpec =
        EuvOpenUiParser::compile(full_openui, false).expect("compile full openui");
    assert_eq!(spec.get_title(), "All OpenUI");
    assert_eq!(spec.get_subtitle(), "Full parity");
    assert!(!spec.get_on_mount().is_empty());
    let mut compiler: AiDynamicStreamCompiler = AiDynamicStreamCompiler::default();
    assert!(!compiler.push_chunk(""));
    assert!(!compiler.update_source("   "));
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Awaiting);
    let partial_json: &str = r##"{"title":"JS","root":{"type":"text","text":"Hi"##;
    assert!(compiler.update_source(partial_json));
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Streaming);
    assert!(compiler.update_source(r##"{"title":"JS","root":{"type":"text","text":"Hi"}}"##));
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Complete);
    assert!(compiler.update_source(""));
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Awaiting);
    assert!(EuvOpenUiParser::compile("   ", false).is_err());
    assert!(EuvOpenUiParser::compile("root = Text(\"unterminated", false).is_err());
    assert!(EuvOpenUiParser::compile("root = Script(\"\"\"unterminated", false).is_err());
    assert!(EuvOpenUiParser::compile("root = Button(\"x\", @)", false).is_err());
    assert!(EuvOpenUiParser::compile("root = Box([Text(\"x\")], { a: 1 b: 2 })", false).is_err());
}

#[test]
fn ai_dynamic_v2_ops_modal_spec_signal_and_error_display_coverage() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    assert!(!AiDynamicParseError::EmptyInput.to_string().is_empty());
    assert!(
        !AiDynamicParseError::InvalidJson("x".to_string())
            .to_string()
            .is_empty()
    );
    assert!(
        !AiDynamicParseError::BudgetExceeded("x".to_string())
            .to_string()
            .is_empty()
    );
    assert!(
        !AiDynamicParseError::InvalidSpec("x".to_string())
            .to_string()
            .is_empty()
    );
    let mut state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = state.insert("items".to_string(), json!([1, 2, 3]));
    let _: Option<Value> = state.insert("n".to_string(), json!(0));
    let initial: AiDynamicStateMap = state.clone();
    let mut handlers: BTreeMap<String, Vec<AiDynamicOp>> = BTreeMap::new();
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "sub".to_string(),
        vec![AiDynamicOp::Increment {
            key: "n".to_string(),
            delta: 5.0,
        }],
    );
    let mut call_args: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = call_args.insert("arg1".to_string(), "10".to_string());
    let ops: Vec<AiDynamicOp> = vec![
        AiDynamicOp::RunScript {
            code: r##"
toast("t1", "primary");
toast("t2", "success");
toast("t3", "warning");
toast("t4", "destructive");
toast("t5", "neutral");
copy_text("cp");
emit_action("em", { k: 1 });
open_webview("https://euv-dev.github.io/euv/", "EUV");
close_webview();
send_prompt("/ping");
play_sound("laser", 0.7, 0.0, 1.0);
play_tone(440, 50, 0.2, "square");
"##
            .to_string(),
        },
        AiDynamicOp::CallHandler {
            handler_id: "sub".to_string(),
            args: call_args,
        },
        AiDynamicOp::SetPath {
            path: "state.deep.arr.0".to_string(),
            value_expr: "42".to_string(),
        },
        AiDynamicOp::ForEach {
            items_expr: "items".to_string(),
            item_var: "it".to_string(),
            index_var: "idx".to_string(),
            ops: vec![AiDynamicOp::Increment {
                key: "n".to_string(),
                delta: 1.0,
            }],
        },
        AiDynamicOp::While {
            condition_expr: "n < 10".to_string(),
            max_iterations: 8,
            ops: vec![AiDynamicOp::Increment {
                key: "n".to_string(),
                delta: 1.0,
            }],
        },
        AiDynamicOp::MapItems {
            source_key: "items".to_string(),
            target_key: "doubled".to_string(),
            item_var: "it".to_string(),
            index_var: "idx".to_string(),
            value_expr: "it * 2".to_string(),
        },
        AiDynamicOp::PlaySound {
            cue: "victory".to_string(),
            volume: 0.8,
            pan: 0.0,
            pitch: 1.0,
        },
        AiDynamicOp::PlayTone {
            freq_hz: 660.0,
            duration_ms: 40,
            wave: "sine".to_string(),
            volume: 0.3,
        },
        AiDynamicOp::SendPrompt {
            prompt_expr: "'/next'".to_string(),
        },
    ];
    let (toast, events): (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
        execute_ai_dynamic_ops_with_context(
            &ops,
            &mut state,
            &initial,
            &handlers,
            &AiDynamicEvalScope::default(),
            &BTreeMap::new(),
            (320.0, 240.0),
        );
    assert!(toast.is_some());
    assert!(events.len() >= 9);
    assert_eq!(state.get("n"), Some(&json!(10)));
    assert_eq!(state.get("doubled"), Some(&json!([2, 4, 6])));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let spec_sig: Signal<Option<AiDynamicSpec>> = Signal::new(None);
    let root_id: NodeId =
        app.mount(move || EuvAiDynamicUi::from_spec_signal(spec_sig, tokens).mount());
    let _: FrameStats = app.step_frame().expect("empty spec signal frame");
    let modal_spec: AiDynamicSpec = parse_ai_dynamic_spec(
        r##"{
            "title": "Modal & Styled Box",
            "initial_state": { "open": true, "clicks": 0, "bg_tok": "card" },
            "root": {
                "type": "column",
                "children": [
                    {
                        "type": "box",
                        "style": { "padding": 8, "radius": 6 },
                        "style_expr": "{ \"background\": bg_tok }",
                        "on_click": [{ "op": "increment", "key": "clicks", "delta": 1 }],
                        "children": [{ "type": "text", "text": "ClickBox" }]
                    },
                    {
                        "type": "modal",
                        "title": "Confirm Dialog",
                        "state_key": "open",
                        "children": [{ "type": "text", "text": "ModalContent" }]
                    }
                ]
            }
        }"##,
    )
    .expect("parse modal spec");
    let _: bool = spec_sig.set(Some(modal_spec));
    let _: FrameStats = app.step_frame().expect("modal open frame");
    let texts: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut buf: Vec<String> = Vec::new();
            collect_all_texts(tree, root_id, &mut buf);
            buf
        },
        Vec::new(),
    );
    assert!(texts.iter().any(|t: &String| t == "ModalContent"));
    if let Some(box_btn) = app.get_scene().with_read(
        |tree: &SceneTree| find_clickable_by_text(tree, root_id, "ClickBox"),
        None,
    ) {
        let _: bool = fire_dynamic_click(&app, box_btn);
        let _: FrameStats = app.step_frame().expect("after box click");
    }
    ReactiveRuntime::reset();
}

fn collect_canvas_nodes(tree: &SceneTree, node_id: NodeId, out: &mut Vec<(NodeId, Rect)>) {
    if let Some(node) = tree.get_node(node_id) {
        if matches!(node.get_kind(), NodeKind::Canvas(_)) {
            out.push((node_id, node.get_layout_box().get_bounds()));
        }
        for child in tree.children_vec(node_id) {
            collect_canvas_nodes(tree, child, out);
        }
    }
}

fn fire_event_on_node(app: &App, target: NodeId, kind: EventKind) -> bool {
    let event: Event = Event::new(target, kind);
    let handler_opt: Option<EventHandler> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(target)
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

#[test]
fn ai_dynamic_canvas2d_and_viewport3d_interactive_events_controls_and_ticks_coverage() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let src: &str = r##"
title = "Interactive 2D & 3D Events"
state = { ticks: 0, keys: 0, pdown: 0, pmove: 0, pup: 0, wheel: 0, picked: "", mounted: false }
h_mount = Script("""state.mounted = true;""")
h_tick = Script("""state.ticks = state.ticks + 1;""")
h_key = Script("""state.keys = state.keys + 1;""")
h_pdown = Script("""state.pdown = state.pdown + 1;""")
h_pmove = Script("""state.pmove = state.pmove + 1;""")
h_pup = Script("""state.pup = state.pup + 1;""")
h_wheel = Script("""state.wheel = state.wheel + 1;""")
h_pick = Script("""state.picked = event.object_id ?? "hit";""")
draw_2d = Script("""
clear("#0f172a");
rect(10, 10, 40, 20, "#38bdf8", 4);
text(20, 40, "T:" + str(state.ticks), 12, "#ffffff");
""")
draw_3d = Script("""
scene3d_sky("#020617", "#1e1b4b");
scene3d_mesh("TargetSphere", "sphere", [0, 0, 0], [0, 0.2, 0], [1.8, 1.8, 1.8], "#38bdf8");
""")
root = Column([c2d, s3d_scripted, s3d_auto], 8)
c2d = GameCanvas("G2D", 260, 150, draw_2d, { background: "#0b1120", on_mount: h_mount, on_tick: h_tick, tick_ms: 16, on_key: h_key, on_pointer_down: h_pdown, on_pointer_move: h_pmove, on_pointer_up: h_pup, on_wheel: h_wheel, controls: true, fullscreen: true })
s3d_scripted = Scene3d("S3D", 260, 160, draw_3d, { on_tick: h_tick, tick_ms: 16, on_key: h_key, on_pick: h_pick, fullscreen: true })
s3d_auto = Viewport3d("Auto3D", { shape: "cube", accent: "#22c55e", auto_rotate: true, height: 140, tick_ms: 0, allow_fullscreen: false })
"##;
    let spec: AiDynamicSpec = parse_ai_dynamic_spec(src).expect("parse interactive 2d/3d spec");
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Dark);
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(spec.get_initial_state().clone());
    let root_id: NodeId = app.mount(move || {
        EuvAiDynamicUi::from_spec(spec, tokens)
            .state(state_sig)
            .mount()
    });
    let _: FrameStats = app.step_frame().expect("frame 1");
    let canvases: Vec<(NodeId, Rect)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(NodeId, Rect)> = Vec::new();
            collect_canvas_nodes(tree, root_id, &mut out);
            out
        },
        Vec::new(),
    );
    assert!(canvases.len() >= 3);
    for (cid, bounds) in canvases.iter() {
        let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
        let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
        let _: bool = fire_event_on_node(&app, *cid, EventKind::PointerDown(Point::new(cx, cy)));
        let _: bool = fire_event_on_node(&app, *cid, EventKind::PointerUp(Point::new(cx, cy)));
        let _: bool = fire_event_on_node(&app, *cid, EventKind::PointerDown(Point::new(cx, cy)));
        let _: bool = fire_event_on_node(
            &app,
            *cid,
            EventKind::PointerMove(Point::new(cx + 18.0, cy + 12.0)),
        );
        let _: bool = fire_event_on_node(
            &app,
            *cid,
            EventKind::PointerUp(Point::new(cx + 18.0, cy + 12.0)),
        );
        let _: bool = fire_event_on_node(&app, *cid, EventKind::Scroll(Point::new(0.0, -3.0)));
        let _: bool = fire_event_on_node(
            &app,
            *cid,
            EventKind::KeyDown(KeyCode::ArrowLeft, Modifiers::default()),
        );
        let _: bool = fire_event_on_node(
            &app,
            *cid,
            EventKind::KeyUp(KeyCode::ArrowLeft, Modifiers::default()),
        );
    }
    for btn_label in ["Pause", "Play", "<", "^", "v", ">"] {
        if let Some(btn_id) = app.get_scene().with_read(
            |tree: &SceneTree| find_clickable_by_text(tree, root_id, btn_label),
            None,
        ) {
            let _: bool = fire_dynamic_click(&app, btn_id);
        }
    }
    sleep(Duration::from_millis(35));
    let _: FrameStats = app.step_frame().expect("frame after tick and events");
    let st_after: AiDynamicStateMap = state_sig.get_untracked();
    assert_eq!(st_after.get("mounted"), Some(&Value::Bool(true)));
    assert!(st_after.get("pdown").and_then(Value::as_u64).unwrap_or(0) >= 1);
    assert!(st_after.get("pmove").and_then(Value::as_u64).unwrap_or(0) >= 1);
    assert!(st_after.get("pup").and_then(Value::as_u64).unwrap_or(0) >= 1);
    assert!(st_after.get("wheel").and_then(Value::as_u64).unwrap_or(0) >= 1);
    assert!(st_after.get("keys").and_then(Value::as_u64).unwrap_or(0) >= 1);
    assert_eq!(
        st_after.get("picked"),
        Some(&Value::String("TargetSphere".to_string()))
    );
    if let Some(reset_id) = app.get_scene().with_read(
        |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Reset"),
        None,
    ) {
        let _: bool = fire_dynamic_click(&app, reset_id);
        let _: FrameStats = app.step_frame().expect("frame after reset");
    }
    assert_eq!(
        state_sig.get_untracked().get("pdown"),
        Some(&Value::from(0))
    );
    ReactiveRuntime::reset();
}

#[test]
fn ai_dynamic_vm_openui_and_serde_defaults_full_branch_coverage() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let minimal_spec: AiDynamicSpec = parse_ai_dynamic_spec(
        r##"{
            "title": "Defaults Coverage",
            "initial_state": { "choice": "Beta", "items": ["a", "b"], "flag": true },
            "root": {
                "type": "column",
                "children": [
                    { "type": "canvas2d" },
                    { "type": "viewport3d", "title": "V3" },
                    { "type": "textarea", "state_key": "bio" },
                    { "type": "avatar", "initials": "AB" },
                    { "type": "spinner" },
                    {
                        "type": "radio_group",
                        "label": "Mode {{state.choice}}",
                        "state_key": "choice",
                        "options": ["Alpha", "Beta"]
                    },
                    {
                        "type": "diff_viewer",
                        "old_title": "Before",
                        "new_title": "After",
                        "old_text": "x",
                        "new_text": "y",
                        "side_by_side": true
                    },
                    { "type": "json_tree", "title": "Payload", "source": "{\"k\":1}" }
                ]
            },
            "handlers": {
                "ops_defaults": [
                    { "op": "while", "condition_expr": "false", "body": [] },
                    { "op": "play_sound", "cue": "tap" },
                    { "op": "play_tone", "freq_hz": 440.0 }
                ]
            }
        }"##,
    )
    .expect("parse minimal defaults spec");
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(900, 700).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless defaults app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::default(), ThemeMode::Light);
    let _: NodeId = app.mount(move || EuvAiDynamicUi::from_spec(minimal_spec, tokens).mount());
    let _: FrameStats = app.step_frame().expect("defaults render frame");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"rect","x":0,"y":0,"w":10,"h":10,"color":"primary"}"#)
            .expect("rect default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"box_shadow","x":0,"y":0,"w":10,"h":10,"color":"primary"}"#)
            .expect("shadow default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"circle","cx":5,"cy":5,"r":4,"color":"primary"}"#)
            .expect("circle default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"ellipse","cx":5,"cy":5,"rx":4,"ry":3,"color":"primary"}"#)
            .expect("ellipse default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"polygon","points":[[0,0],[1,0],[0,1]],"color":"primary"}"#)
            .expect("polygon default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"polyline","points":[[0,0],[1,1]],"color":"primary"}"#)
            .expect("polyline default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"line","x1":0,"y1":0,"x2":5,"y2":5,"color":"primary"}"#)
            .expect("line default");
    let _: AiCanvasDrawCmd = serde_json::from_str(
        r#"{"op":"arc","cx":5,"cy":5,"r":4,"start_deg":0,"end_deg":90,"color":"primary"}"#,
    )
    .expect("arc default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"text","x":0,"y":0,"text":"ok","color":"primary"}"#)
            .expect("text default");
    let _: AiCanvasDrawCmd =
        serde_json::from_str(r#"{"op":"grid","cell_w":16,"cell_h":16,"color":"primary"}"#)
            .expect("grid default");
    let _: AiScene3dCmd = serde_json::from_str(r#"{"op":"camera","eye":[0,2,5],"target":[0,0,0]}"#)
        .expect("cam default");
    let _: AiScene3dCmd = serde_json::from_str(r#"{"op":"light","dir":[0,1,0],"color":"primary"}"#)
        .expect("light default");
    let _: AiScene3dCmd =
        serde_json::from_str(r#"{"op":"grid","size":4,"step":1,"y":0,"color":"primary"}"#)
            .expect("s3d grid default");
    let _: AiScene3dCmd =
        serde_json::from_str(r#"{"op":"mesh","shape":"cube","pos":[0,0,0],"color":"primary"}"#)
            .expect("mesh default");
    let _: AiScene3dCmd =
        serde_json::from_str(r#"{"op":"line3d","from":[0,0,0],"to":[1,1,1],"color":"primary"}"#)
            .expect("line3d default");
    let _: AiScene3dCmd = serde_json::from_str(
        r#"{"op":"billboard_text","pos":[0,0,0],"text":"hi","color":"primary"}"#,
    )
    .expect("billboard default");
    let script_all: &str = concat!(
        "fn early_while(limit) {\n",
        "    let i = 0;\n",
        "    while (i < limit) {\n",
        "        i += 1;\n",
        "        if (i == 1) { continue; }\n",
        "        if (i == 2) { return i; }\n",
        "    }\n",
        "    return i;\n",
        "}\n",
        "fn early_range(n) {\n",
        "    let acc = 0;\n",
        "    for k in 0..n {\n",
        "        if (k == 0) { continue; }\n",
        "        if (k == 2) { return acc + k; }\n",
        "        acc += k;\n",
        "    }\n",
        "    return acc;\n",
        "}\n",
        "fn early_for_in(xs) {\n",
        "    let acc = 0;\n",
        "    for x in xs {\n",
        "        if (x == 1) { continue; }\n",
        "        if (x == 3) { return acc + x; }\n",
        "        acc += x;\n",
        "    }\n",
        "    return acc;\n",
        "}\n",
        "let w_ret = early_while(5);\n",
        "let r_ret = early_range(5);\n",
        "let f_ret = early_for_in([1, 2, 3, 4]);\n",
        "let l_obj = len({ a: 1, b: 2 });\n",
        "let l_str = len(\"hello\");\n",
        "let l_nil = len(null);\n",
        "let a0 = push(null, 1);\n",
        "let a1 = pop(null);\n",
        "let a2 = shift([10, 20, 30]);\n",
        "let a3 = shift(null);\n",
        "let a4 = unshift([2, 3], 1);\n",
        "let a5 = unshift(null, 9);\n",
        "let a6 = insert([1, 3], 1, 2);\n",
        "let a7 = insert(null, 0, 5);\n",
        "let a8 = remove([1, 2, 3], 1);\n",
        "let a9 = remove(null, 0);\n",
        "let s_arr = slice([1, 2, 3, 4], 1, 3);\n",
        "let s_str = slice(\"abcdef\", 1, 4);\n",
        "let s_nil = slice(null, 0, 1);\n",
        "let c_arr = concat(null, [7, 8]);\n",
        "let rev_nil = reverse(null);\n",
        "let srt_nil = sort(null, true);\n",
        "let rows = [{ n: 3 }, { n: 1 }, { n: 2 }];\n",
        "let sb_asc = sort_by(rows, \"n\", false);\n",
        "let sb_desc = sort_by(rows, \"n\", true);\n",
        "let sb_nil = sort_by(null, \"n\", false);\n",
        "let has_a = contains([1, 2, 3], 2);\n",
        "let has_s = contains(\"hello\", \"ell\");\n",
        "let has_o = contains({ k: 1 }, \"k\");\n",
        "let has_n = contains(null, \"k\");\n",
        "let idx_a = index_of([4, 5, 6], 5);\n",
        "let idx_s = index_of(\"abcdef\", \"cd\");\n",
        "let idx_n = index_of(null, \"x\");\n",
        "let rng_p = range(0, 4, 1);\n",
        "let rng_n = range(4, 0, -2);\n",
        "let rng_z = range(0, 2, 0);\n",
        "let fl = fill(3, \"x\");\n",
        "let r2 = round(3.14159, 2);\n",
        "let tr = trunc(-2.9);\n",
        "let ex = exp(0.0);\n",
        "let lg = log(1.0);\n",
        "let asv = asin(0.0);\n",
        "let acv = acos(1.0);\n",
        "let atv = atan(0.0);\n",
        "let at2 = atan2(1.0, 1.0);\n",
        "let hy = hypot(3.0, 4.0);\n",
        "let sg_p = sign(5);\n",
        "let sg_n = sign(-5);\n",
        "let sg_z = sign(0);\n",
        "let nv = num(\"12.5\") + num(true) + num(false) + num(null);\n",
        "let iv = int(7.9);\n",
        "let bv = bool(1) && !bool(null) && bool([1]) && bool({ a: 1 }) && bool(\"x\");\n",
        "let jn = join(null, \",\");\n",
        "let sub = substr(\"abcdef\", 2, 3);\n",
        "let kn = keys(null);\n",
        "let vn = values({ a: 1 });\n",
        "let vn2 = values(null);\n",
        "let hkn = has_key({ a: 1 }, \"a\") && !has_key(null, \"a\");\n",
        "let dk = delete_key({ a: 1, b: 2 }, \"a\");\n",
        "let dk2 = delete_key(null, \"a\");\n",
        "let mg = merge({ a: 1 }, { b: 2 });\n",
        "let mg2 = merge(null, { c: 3 });\n",
        "let cl = clone({ z: 9 });\n",
        "let empty_obj = {};\n",
        "let trailing = [1, 2,];\n",
        "let v_num = 10;\n",
        "v_num -= 2;\n",
        "v_num *= 3;\n",
        "v_num /= 4;\n",
        "v_num %= 5;\n",
        "play_tone(500, 30, \"\", 0.4);\n",
        "scene3d_camera(0, 3, 6, 0, 0, 0, 50);\n",
        "scene3d_grid(6, 1, 0, \"#334155\");\n",
        "scene3d_mesh(\"cylinder\", 0, 0, 0, 0, 0, 0, 1, 1, 1, \"#38bdf8\", true, \"cyl1\");\n",
        "scene3d_mesh(\"cone\", 1, 0, 0, 0, 0, 0, 1, 1, 1, \"#f59e0b\", false, \"cone1\");\n",
        "scene3d_mesh(\"pyramid\", -1, 0, 0, 0, 0, 0, 1, 1, 1, \"#22c55e\", false, \"pyr1\");\n",
        "scene3d_mesh(\"octahedron\", 0, 1, 0, 0, 0, 0, 1, 1, 1, \"#a855f7\", false, \"oct1\");\n",
        "scene3d_mesh(\"plane\", 0, -1, 0, 0, 0, 0, 2, 1, 2, \"#64748b\", false, \"pln1\");\n",
        "scene3d_line(0, 0, 0, 1, 1, 0, \"#ffffff\", 2);\n",
        "scene3d_text(0, 1, 0, \"FLAT\", 12, \"#ffffff\");\n",
        "state.done = w_ret + r_ret + f_ret + l_obj + l_str + l_nil + len(a0) + len(a1) + len(a2) + len(a3) + len(a4) + len(a5) + len(a6) + len(a7) + len(a8) + len(a9) + len(s_arr) + len(s_str) + len(s_nil) + len(c_arr) + len(rev_nil) + len(srt_nil) + len(sb_asc) + len(sb_desc) + len(sb_nil) + len(rng_p) + len(rng_n) + len(rng_z) + len(fl) + len(kn) + len(vn) + len(vn2) + len(dk) + len(dk2) + len(mg) + len(mg2) + len(cl) + len(empty_obj) + len(trailing);\n",
        "state.flags = has_a && has_s && has_o && !has_n && idx_a == 1 && idx_s == 2 && idx_n == -1 && bv && hkn && sub == \"cde\" && jn == \"\" && r2 > 3.1 && tr == -2 && ex == 1 && lg == 0 && asv == 0 && acv == 0 && atv == 0 && at2 > 0 && hy == 5 && sg_p == 1 && sg_n == -1 && sg_z == 0 && nv > 13 && iv == 7 && v_num == 1;\n",
    );
    let vm_res: AiScriptExecResult = AiDynamicScriptVm::execute(
        script_all,
        &AiDynamicStateMap::new(),
        &AiDynamicStateMap::new(),
        (320.0, 200.0),
    )
    .expect("execute comprehensive stdlib and flat 3d script");
    assert_eq!(
        vm_res
            .mutated_state()
            .and_then(|m: &BTreeMap<String, Value>| m.get("flags")),
        Some(&Value::Bool(true))
    );
    assert!(vm_res.get_scene3d_commands().len() >= 9);
    let idx_script: &str = concat!(
        "fresh_var = 7;\n",
        "let s_len = \"abc\".len;\n",
        "let n_len = (123).len;\n",
        "let arr = [10, 20];\n",
        "let a_neg = arr[-1];\n",
        "let a_pos = arr[0];\n",
        "let obj = { k: 42 };\n",
        "let o_val = obj[\"k\"];\n",
        "let c_neg = \"xyz\"[-1];\n",
        "let c_pos = \"xyz\"[1];\n",
        "let bad_idx = (123)[0];\n",
        "let dims = width + height + PI + TAU;\n",
        "let missing = totally_unknown_ident;\n",
        "state.idx_ok = fresh_var == 7 && s_len == 3 && n_len == null && a_neg == null && a_pos == 10 && o_val == 42 && c_neg == null && c_pos == \"y\" && bad_idx == null && dims > 0 && missing == null;\n",
    );
    let idx_res: AiScriptExecResult = AiDynamicScriptVm::execute(
        idx_script,
        &AiDynamicStateMap::new(),
        &AiDynamicStateMap::new(),
        (320.0, 200.0),
    )
    .expect("execute index and builtins script");
    assert_eq!(
        idx_res
            .mutated_state()
            .and_then(|m: &BTreeMap<String, Value>| m.get("idx_ok")),
        Some(&Value::Bool(true))
    );
    for bad_src in [
        "let = 1;",
        "let a = [1 2];",
        "let o = { a 1 };",
        "let o2 = { 1: 2 };",
        "let o3 = { a: 1",
        "fn () {}",
        "fn f(1) {}",
        "if (true) 1",
        "for x 1 {}",
        "let s = \"unterminated",
        "let x = (1 + 2;",
        "let y = @;",
    ] {
        assert!(AiDynamicScriptVm::compile(bad_src).is_err());
    }
    assert!(EuvOpenUiParser::looks_like_openui("root = Text(\"hi\")"));
    assert!(!EuvOpenUiParser::looks_like_openui("{\"root\":{}}"));
    let openui_extra: &str = r###"
title = "OpenUI Full Node Coverage"
state = { items: ["one", "two"], show: true, n: 0 }
draw_s = Script("""clear("#000000");""")
tick_s = Script("""state.show = true;""")
key_s = Script("""state.show = true;""")
draw_3 = Script("""scene3d_grid(4, 1, "#334155");""")
root = Column([g_pos, g_inline, s_pos, md, cb, mm, wv, cond, rep], 6)
g_pos = GameCanvas(220, 120, draw_s, tick_s, key_s, { bg: "#0f172a", draw: draw_s, fps: 30, controls: false, fullscreen: false })
g_inline = GameCanvas(180, 100, { on_tick: @Increment("n", 1), on_key: Script("""state.n = 2;"""), on_mount: "unknown_handler_ref" })
s_pos = Scene3d("Pos3D", "pyramid", 160, { shape: "cone", accent: "#f59e0b", auto_rotate: false, height: 150, draw: draw_3, fps: 20, fullscreen: false })
md = Markdown("## Hello **EUV**")
cb = CodeBlock("let x = 1;", "rust", "main.rs")
mm = Mermaid("graph TD; A-->B;")
wv = WebView("Docs", "https://euv-dev.github.io/euv/")
cond = If("state.show", [Text("Shown")], [Text("Hidden")])
rep = Repeat("items", [Text("{{item}}")], "Empty")
"###;
    let parsed_extra: AiDynamicSpec =
        parse_ai_dynamic_spec(openui_extra).expect("parse extra openui nodes");
    assert_eq!(parsed_extra.get_title(), "OpenUI Full Node Coverage");
    let mut stream_c: AiDynamicStreamCompiler = AiDynamicStreamCompiler::new();
    let _: bool = stream_c.push_chunk("title = \"Escaped \\\"Quote\\\"\"\ns = Script(\"\"\"\nlet a = 1;\n\"\"\")\nroot = Column([Text(\"A\"),");
    let _: bool = stream_c.push_chunk("\npart = Box([Text(\"B\")]:");
    let mut stream_d: AiDynamicStreamCompiler = AiDynamicStreamCompiler::default();
    let _: bool = stream_d.push_chunk("root = Column([Text(\"OnlyOne\")");
    assert!(stream_d.latest_spec.is_some());
    assert!(!stream_d.push_chunk(""));
    let mut stream_bad: AiDynamicStreamCompiler = AiDynamicStreamCompiler::new();
    let _: bool = stream_bad.push_chunk("not valid { [");
    let cap_script: &str = concat!(
        "for i in 0..2048 { clear(\"#000\"); }\n",
        "clear(\"#111\");\n",
        "rect(0, 0, 1, 1, \"#fff\", 0);\n",
        "rect_stroke(0, 0, 1, 1, \"#fff\", 1, 0);\n",
        "gradient_rect(0, 0, 1, 1, \"#fff\", \"#000\", 0, 0);\n",
        "shadow(0, 0, 1, 1, 1, 1, 0, 0, \"#000\");\n",
        "circle(0, 0, 1, \"#fff\");\n",
        "circle_stroke(0, 0, 1, \"#fff\", 1);\n",
        "ellipse(0, 0, 1, 1, \"#fff\");\n",
        "triangle(0, 0, 1, 0, 0, 1, \"#fff\");\n",
        "polygon([[0, 0]], \"#fff\");\n",
        "polyline([[0, 0]], \"#fff\", 1, false);\n",
        "line(0, 0, 1, 1, \"#fff\", 1);\n",
        "arc(0, 0, 1, 0, 1, \"#fff\", 1);\n",
        "text(0, 0, \"x\", 10, \"#fff\");\n",
        "grid(8, 8, \"#fff\", 1);\n",
        "sprite_grid(0, 0, 1, [\".\"], null);\n",
        "clip_rect(0, 0, 1, 1);\n",
        "clip_rounded(0, 0, 1, 1, 2);\n",
        "pop_clip();\n",
        "for i in 0..512 { scene3d_sky(\"#000\", \"#111\"); }\n",
        "scene3d_sky(\"#000\", \"#111\");\n",
        "scene3d_camera([0, 1, 2], [0, 0, 0], 50);\n",
        "scene3d_light(0, 1, 0, \"#fff\", 1);\n",
        "scene3d_grid(4, 1, \"#333\");\n",
        "scene3d_mesh(\"m\", \"cube\", [0, 0, 0], [0, 0, 0], [1, 1, 1], \"#fff\");\n",
        "scene3d_line([0, 0, 0], [1, 1, 1], \"#fff\", 1);\n",
        "scene3d_text(\"t\", [0, 0, 0], \"#fff\");\n",
        "for i in 0..16 { play_sound(\"tap\", 0.5); }\n",
        "play_sound(\"tap\", 0.5);\n",
        "play_tone(440, 20, \"sine\", 0.5);\n",
        "for i in 0..16 { toast(\"hi\"); }\n",
        "toast(\"x\");\n",
        "copy_text(\"x\");\n",
        "emit_action(\"a\", null);\n",
        "open_webview(\"https://example.com\", \"T\");\n",
        "close_webview();\n",
        "send_prompt(\"p\");\n",
        "let desc_s = sort([3, 1, 2], true);\n",
        "let rem_oob = remove([1, 2], 99);\n",
        "let cat_n = concat([1], null);\n",
        "let mrg_n = merge({ a: 1 }, null);\n",
        "let big_r = range(0, 3000, 1);\n",
        "let s_len2 = [1, 2].length;\n",
        "let t_len2 = \"ab\".length;\n",
        "let tern_f = false ? 1 : 2;\n",
        "state.cap_ok = len(desc_s) == 3 && len(rem_oob) == 2 && len(cat_n) == 1 && len(mrg_n) == 1 && len(big_r) == 2048 && s_len2 == 2 && t_len2 == 2 && tern_f == 2;\n",
    );
    let cap_res: AiScriptExecResult = AiDynamicScriptVm::execute(
        cap_script,
        &AiDynamicStateMap::new(),
        &AiDynamicStateMap::new(),
        (0.0, 0.0),
    )
    .expect("execute cap boundary script");
    assert_eq!(
        cap_res
            .mutated_state()
            .and_then(|m: &BTreeMap<String, Value>| m.get("cap_ok")),
        Some(&Value::Bool(true))
    );
    assert_eq!(cap_res.get_draw_commands().len(), AI_SCRIPT_MAX_DRAW_CMDS);
    assert_eq!(
        cap_res.get_scene3d_commands().len(),
        AI_SCRIPT_MAX_SCENE3D_CMDS
    );
    assert_eq!(cap_res.get_audio_commands().len(), AI_SCRIPT_MAX_AUDIO_CMDS);
    assert_eq!(cap_res.get_host_commands().len(), AI_SCRIPT_MAX_HOST_CMDS);
    for lim_call in [
        "let a = fill(2048, 0); push(a, 1);",
        "let a = fill(2048, 0); unshift(a, 1);",
        "let a = fill(2048, 0); insert(a, 0, 1);",
    ] {
        assert!(
            AiDynamicScriptVm::execute(
                lim_call,
                &AiDynamicStateMap::new(),
                &AiDynamicStateMap::new(),
                (100.0, 100.0),
            )
            .is_err()
        );
    }
    let openui_bare: &str = r##"
title = "Bare Nodes"
state = { n: 0 }
h1 = Script("""state.n = state.n + 1;""")
root = Column([g_bare, g_alias, s_bare, s_alias, b_bare])
g_bare = GameCanvas(200, 120)
g_alias = GameCanvas(200, 120, { draw_script: h1, on_mount_handler: h1, on_tick_handler: h1, on_key_handler: h1, on_pointer_down_handler: h1, on_pointer_move_handler: h1, on_pointer_up_handler: h1, on_wheel_handler: h1, interactive_controls: true, allow_fullscreen: true })
s_bare = Scene3d("Bare3D")
s_alias = Scene3d("Alias3D", { accent_hex: "#22c55e", draw_script: h1, on_tick_handler: h1, on_key_handler: h1, on_pick_handler: h1, allow_fullscreen: true })
b_bare = Button("Go", "nonexistent_handler")
"##;
    assert!(parse_ai_dynamic_spec(openui_bare).is_ok());
    let alias_json: &str = r##"{
        "title": "Alias Nodes & Ops",
        "initial_state": { "open": false, "choice": "A", "items": [1] },
        "root": {
            "type": "div",
            "children": [
                { "type": "zstack", "children": [{ "type": "text", "text": "Z" }] },
                { "type": "game_canvas" },
                { "type": "scene3d", "title": "S" },
                { "type": "dialog", "title": "D", "state_key": "open", "children": [] },
                { "type": "radio", "state_key": "choice", "options": ["A", "B"] },
                { "type": "diff", "old_text": "a", "new_text": "b" },
                { "type": "json", "source": "{}" }
            ]
        },
        "handlers": {
            "all_aliases": [
                { "op": "script", "code": "state.n = 1;" },
                { "op": "call", "handler_id": "other" },
                { "op": "each", "items_expr": "state.items", "ops": [] },
                { "op": "map", "source_key": "items", "target_key": "out", "value_expr": "item" },
                { "op": "sort", "key": "items" },
                { "op": "sound", "cue": "tap" },
                { "op": "tone", "freq_hz": 440.0 },
                { "op": "prompt", "prompt_expr": "'hi'" }
            ]
        }
    }"##;
    assert!(parse_ai_dynamic_spec(alias_json).is_ok());
    ReactiveRuntime::reset();
}

#[test]
fn ai_scene3d_cached_meshes_reuse_static_geometry_and_cull_offscreen_meshes() {
    for shape in [
        AiScene3dShape::Cube,
        AiScene3dShape::Plane,
        AiScene3dShape::Octahedron,
        AiScene3dShape::Pyramid,
        AiScene3dShape::Cone,
        AiScene3dShape::Cylinder,
        AiScene3dShape::Sphere,
        AiScene3dShape::Torus,
    ] {
        let first: &AiScene3dUnitMesh = cached_ai_scene3d_mesh(shape);
        let second: &AiScene3dUnitMesh = cached_ai_scene3d_mesh(shape);
        assert_eq!(
            first.verts.as_ptr() as usize,
            second.verts.as_ptr() as usize
        );
        assert!(!first.verts.is_empty());
        assert!(!first.tris.is_empty());
    }
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let cmds: Vec<AiScene3dCmd> = vec![
        AiScene3dCmd::Mesh {
            id: "visible_cube".to_string(),
            shape: AiScene3dShape::Cube,
            pos: [0.0, 0.0, 0.0],
            rot: [0.0, 0.2, 0.0],
            scale: [1.0, 1.0, 1.0],
            color: "#38bdf8".to_string(),
            wireframe: false,
            metallic: 0.0,
            roughness: 0.45,
            emissive: 0.0,
        },
        AiScene3dCmd::Mesh {
            id: "far_offscreen".to_string(),
            shape: AiScene3dShape::Torus,
            pos: [500.0, 500.0, 0.0],
            rot: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
            color: "#f43f5e".to_string(),
            wireframe: false,
            metallic: 0.0,
            roughness: 0.45,
            emissive: 0.0,
        },
        AiScene3dCmd::Mesh {
            id: "behind_camera".to_string(),
            shape: AiScene3dShape::Sphere,
            pos: [0.0, 0.0, 50.0],
            rot: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
            color: "#22c55e".to_string(),
            wireframe: false,
            metallic: 0.0,
            roughness: 0.45,
            emissive: 0.0,
        },
    ];
    let mut dl: DisplayList = DisplayList::default();
    let mut hits: Vec<AiScene3dHitBox> = Vec::new();
    paint_ai_scene3d_commands(
        &mut dl,
        Rect::new(0.0, 0.0, 320.0, 240.0),
        &cmds,
        (0.0, 0.0, 1.0),
        tokens.get_palette(),
        &mut hits,
    );
    assert!(
        hits.iter()
            .any(|h: &AiScene3dHitBox| h.object_id == "visible_cube")
    );
    assert!(
        !hits
            .iter()
            .any(|h: &AiScene3dHitBox| h.object_id == "far_offscreen")
    );
    assert!(
        !hits
            .iter()
            .any(|h: &AiScene3dHitBox| h.object_id == "behind_camera")
    );
}

#[test]
fn ai_dynamic_vm_cow_state_tracking_direct_lookups_and_game_math_builtins() {
    let mut state: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = state.insert("px".to_string(), Value::from(10.0));
    let _: Option<Value> = state.insert("py".to_string(), Value::from(20.0));
    let mut event: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = event.insert("dx".to_string(), Value::from(3.0));
    let _: Option<Value> = event.insert("dy".to_string(), Value::from(4.0));

    let readonly_script: &str = concat!(
        "let d = dist2d(state.px, state[\"py\"], state.px + event.dx, state.py + event[\"dy\"]);\n",
        "let hit_box = aabb_overlap(0, 0, 10, 10, 5, 5, 10, 10);\n",
        "let miss_box = aabb_overlap(0, 0, 10, 10, 10, 0, 10, 10);\n",
        "let empty_box = aabb_overlap(0, 0, 0, 10, 0, 0, 10, 10);\n",
        "let hit_circle = circle_overlap(0, 0, 5, 6, 0, 2);\n",
        "let miss_circle = circle_overlap(0, 0, 2, 10, 0, 2);\n",
        "let s_mid = smoothstep(0, 10, 5);\n",
        "let s_low = smoothstep(0, 10, -2);\n",
        "let s_deg_lo = smoothstep(5, 5, 2);\n",
        "let s_deg_hi = smoothstep(5, 5, 8);\n",
        "rect(state.px, state.py, 12, 12, \"#38bdf8\");\n",
        "scene3d_sky(\"#0f172a\");\n",
        "return [d, hit_box, miss_box, empty_box, hit_circle, miss_circle, s_mid, s_low, s_deg_lo, s_deg_hi];\n"
    );
    let compiled: CompiledDynamicScript =
        AiDynamicScriptVm::compile(readonly_script).expect("compile readonly script");
    let res: AiScriptExecResult =
        AiDynamicScriptVm::execute_compiled(&compiled, &state, &event, (320.0, 240.0))
            .expect("execute readonly script");
    assert!(!res.get_state_changed());
    assert!(res.mutated_state().is_none());
    assert_eq!(res.resolved_state(&state), &state);
    assert_eq!(res.get_draw_commands().len(), 1);
    assert_eq!(res.get_scene3d_commands().len(), 1);
    let ret: &Value = res.return_value().expect("return array");
    let arr: &[Value] = ret.as_array().expect("array value");
    assert!((arr[0].as_f64().unwrap_or(0.0) - 5.0).abs() < 1e-6);
    assert_eq!(arr[1], Value::Bool(true));
    assert_eq!(arr[2], Value::Bool(false));
    assert_eq!(arr[3], Value::Bool(false));
    assert_eq!(arr[4], Value::Bool(true));
    assert_eq!(arr[5], Value::Bool(false));
    assert!((arr[6].as_f64().unwrap_or(-1.0) - 0.5).abs() < 1e-6);
    assert!((arr[7].as_f64().unwrap_or(-1.0) - 0.0).abs() < 1e-6);
    assert!((arr[8].as_f64().unwrap_or(-1.0) - 0.0).abs() < 1e-6);
    assert!((arr[9].as_f64().unwrap_or(-1.0) - 1.0).abs() < 1e-6);

    let canvas_cmds: Vec<AiCanvasDrawCmd> =
        AiDynamicScriptVm::render_canvas_compiled(&compiled, &state, (320.0, 240.0))
            .expect("render canvas compiled");
    assert_eq!(canvas_cmds.len(), 1);
    let scene3d_cmds: Vec<AiScene3dCmd> =
        AiDynamicScriptVm::render_scene3d_compiled(&compiled, &state, (320.0, 240.0))
            .expect("render scene3d compiled");
    assert_eq!(scene3d_cmds.len(), 1);

    let shadow_script: &str = concat!(
        "let state = { px: 99 };\n",
        "let event = { dx: 7 };\n",
        "return [state.px, state[\"px\"], event.dx, event[\"dx\"]];\n"
    );
    let shadow_res: AiScriptExecResult =
        AiDynamicScriptVm::execute(shadow_script, &state, &event, (320.0, 240.0))
            .expect("execute shadowed script");
    assert!(!shadow_res.get_state_changed());
    assert_eq!(shadow_res.return_value(), Some(&json!([99, 99, 7, 7])));

    let mutate_res: AiScriptExecResult = AiDynamicScriptVm::execute(
        "state.px = state.px + event.dx; return state.px;",
        &state,
        &event,
        (320.0, 240.0),
    )
    .expect("execute mutating script");
    assert!(mutate_res.get_state_changed());
    assert_eq!(
        mutate_res
            .resolved_state(&state)
            .get("px")
            .and_then(|v: &Value| v.as_f64()),
        Some(13.0)
    );
}

#[test]
fn ai_dynamic_run_script_error_rolls_back_state_and_emits_destructive_toast() {
    let mut state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = state.insert("score".to_string(), json!(10));
    let initial: AiDynamicStateMap = state.clone();
    let ops: Vec<AiDynamicOp> = vec![
        AiDynamicOp::Increment {
            key: "score".to_string(),
            delta: 5.0,
        },
        AiDynamicOp::CopyText {
            text_expr: "should-rollback".to_string(),
        },
        AiDynamicOp::RunScript {
            code: "let broken = ;".to_string(),
        },
        AiDynamicOp::Increment {
            key: "score".to_string(),
            delta: 99.0,
        },
    ];
    let (toast, events): (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
        execute_ai_dynamic_ops_with_context(
            &ops,
            &mut state,
            &initial,
            &BTreeMap::new(),
            &AiDynamicEvalScope::default(),
            &BTreeMap::new(),
            (320.0, 240.0),
        );
    assert_eq!(state.get("score"), Some(&json!(10)));
    assert!(events.is_empty());
    assert!(toast.is_some_and(|t: AiDynamicToastState| t.get_tone() == AiDynamicTone::Destructive));
}

#[test]
fn incremental_openui_stream_compiler_scales_linearly_and_caches_committed_statements() {
    let mut src: String =
        String::from("title = \"Live Stream\"\nsubtitle = \"Incremental\"\nstate = { count: 1 }\n");
    let mut card_names: Vec<String> = Vec::new();
    for idx in 0..48usize {
        let name: String = format!("card_{idx}");
        src.push_str(&format!(
            "{name} = Card(\"Panel {idx}\", \"Sub {idx}\", [Text(\"Item {idx}\")])\n"
        ));
        card_names.push(name);
    }
    src.push_str(&format!("root = Column([{}])\n", card_names.join(", ")));
    let mut compiler: AiDynamicStreamCompiler = AiDynamicStreamCompiler::new();
    let bytes: &[u8] = src.as_bytes();
    let mut offset: usize = 0;
    while offset < bytes.len() {
        let end: usize = (offset + 47).min(bytes.len());
        let chunk: &str = &src[offset..end];
        let _: bool = compiler.push_chunk(chunk);
        offset = end;
    }
    assert_eq!(compiler.get_syntax_mode(), AiDynamicStreamSyntax::OpenUi);
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Complete);
    assert!(compiler.get_committed_statement_count() >= 50);
    assert!(
        compiler.get_reparse_bytes_total() < (src.len() as u64) * 3,
        "expected linear O(N) scan, scanned {} bytes for {} byte source",
        compiler.get_reparse_bytes_total(),
        src.len()
    );
    let expected: AiDynamicSpec = EuvOpenUiParser::compile(&src, false).unwrap();
    assert_eq!(compiler.latest_spec(), Some(&expected));
    assert!(!compiler.update_source(&src));
    let mut fenced: AiDynamicStreamCompiler = AiDynamicStreamCompiler::new();
    let fenced_src: String = format!("```euv-ui\n{src}```");
    assert!(fenced.update_source(&fenced_src[..180]));
    assert!(fenced.update_source(&fenced_src));
    assert_eq!(fenced.get_phase(), AiDynamicStreamPhase::Complete);
    assert_eq!(fenced.latest_spec(), Some(&expected));
    assert!(fenced.update_source("root = Text(\"Replaced\")"));
    assert_eq!(fenced.get_phase(), AiDynamicStreamPhase::Complete);
    assert!(fenced.update_source("   "));
    assert_eq!(fenced.get_phase(), AiDynamicStreamPhase::Awaiting);
    assert!(fenced.latest_spec().is_none());
}

#[test]
fn incremental_json_stream_compiler_avoids_double_parse_until_balanced() {
    let full_json: &str = r#"```json
{
  "version": 2,
  "title": "JSON Stream",
  "initial_state": { "x": 1 },
  "root": {
    "type": "column",
    "children": [
      { "type": "heading", "level": 2, "text": "Hello" },
      { "type": "text", "text": "World" }
    ]
  }
}
```"#;
    assert!(is_json_structurally_balanced(full_json));
    assert!(!is_json_structurally_balanced("{\"title\": \"half\""));
    assert!(!is_json_structurally_balanced("```json\n{\"a\": 1"));
    let mut compiler: AiDynamicStreamCompiler = AiDynamicStreamCompiler::new();
    let split_idx: usize = full_json.find("\"World\"").unwrap();
    let _: bool = compiler.push_chunk(&full_json[..split_idx]);
    assert_eq!(compiler.get_syntax_mode(), AiDynamicStreamSyntax::Json);
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Streaming);
    assert!(compiler.latest_spec().is_some());
    assert!(compiler.push_chunk(&full_json[split_idx..]));
    assert_eq!(compiler.get_phase(), AiDynamicStreamPhase::Complete);
    let expected: AiDynamicSpec = AiDynamicSpec::parse(full_json).unwrap();
    assert_eq!(compiler.latest_spec(), Some(&expected));
}

#[test]
fn expr_token_cache_eliminates_relexing_and_evicts_bounded_capacity() {
    AiDynamicSpec::clear_expr_cache();
    let mut state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = state.insert("count".to_string(), json!(21));
    let scope: AiDynamicEvalScope = AiDynamicEvalScope::default();
    for _ in 0..100usize {
        let val: Value = AiDynamicSpec::eval_expr("count * 2 + 1", &state, &scope);
        assert_eq!(val, json!(43));
    }
    let (hits, misses): (u64, u64) = AiDynamicSpec::expr_cache_stats();
    assert_eq!(hits, 99);
    assert_eq!(misses, 1);
    for idx in 0..(AI_DYNAMIC_EXPR_CACHE_CAPACITY + 24) {
        let expr: String = format!("count + {idx}");
        let val: Value = AiDynamicSpec::eval_expr(&expr, &state, &scope);
        assert_eq!(val, json!(21 + idx));
    }
    let (_, misses_after): (u64, u64) = AiDynamicSpec::expr_cache_stats();
    assert!(misses_after >= (AI_DYNAMIC_EXPR_CACHE_CAPACITY as u64) + 24);
}

#[test]
fn state_snapshot_capture_and_migration_preserves_user_edits_on_hot_update() {
    let mut live_state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = live_state.insert("username".to_string(), json!("Alice"));
    let _: Option<Value> = live_state.insert("count".to_string(), json!(42));
    let snap: AiDynamicStateSnapshot =
        AiDynamicSpec::capture_state_snapshot(AI_DYNAMIC_SCHEMA_VERSION, 7, &live_state);
    let encoded: String = serde_json::to_string(&snap).unwrap();
    let decoded: AiDynamicStateSnapshot = serde_json::from_str(&encoded).unwrap();
    assert_eq!(decoded, snap);
    let mut next_initial: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = next_initial.insert("username".to_string(), json!("DefaultUser"));
    let _: Option<Value> = next_initial.insert("count".to_string(), json!(0));
    let _: Option<Value> = next_initial.insert("theme_pref".to_string(), json!("dark"));
    let migrated: AiDynamicStateMap =
        AiDynamicSpec::migrate_state_snapshot(&decoded, &next_initial);
    assert_eq!(migrated.get("username"), Some(&json!("Alice")));
    assert_eq!(migrated.get("count"), Some(&json!(42)));
    assert_eq!(migrated.get("theme_pref"), Some(&json!("dark")));
}

#[test]
fn keyed_reconciliation_preserves_existing_node_ids_focus_and_scroll_across_streaming_updates() {
    ReactiveRuntime::reset();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    provide_theme(theme_state.clone());
    let tokens: ThemeTokens = theme_state.current_tokens();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let stream_sig: Signal<String> = Signal::new(String::new());
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(AiDynamicStateMap::new());
    let _: NodeId = app.mount(move || {
        EuvAiDynamicUi::new(AiDynamicSource::StreamSignal(stream_sig), tokens)
            .state(state_sig)
            .streaming_mode(true)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let chunk1: &str = "title = \"Workspace\"\nstate = { name: \"Ada\" }\nscroll_box = Scroll(180, [Text(\"Row 1\"), Text(\"Row 2\"), Text(\"Row 3\"), Text(\"Row 4\"), Text(\"Row 5\"), Text(\"Row 6\"), Text(\"Row 7\"), Text(\"Row 8\")])\nfield = Input(\"name\", \"Name\")\ncard_a = Card(\"Alpha\", \"First\", [Text(\"Stable\")])\nroot = Column([scroll_box, field, card_a,\n";
    let _: bool = stream_sig.set(chunk1.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let find_first_scroll_and_input: fn(&SceneTree) -> (Option<NodeId>, Option<NodeId>) =
        |tree: &SceneTree| -> (Option<NodeId>, Option<NodeId>) {
            let mut scroll_id: Option<NodeId> = None;
            let mut input_id: Option<NodeId> = None;
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if scroll_id.is_none()
                        && node.style_ref().get_layout().get_overflow() == Overflow::Scroll
                    {
                        scroll_id = Some(nid);
                    }
                    if input_id.is_none() && matches!(node.get_kind(), NodeKind::Input(_)) {
                        input_id = Some(nid);
                    }
                    for child in tree.children_iter(nid) {
                        stack.push(child);
                    }
                }
            }
            (scroll_id, input_id)
        };
    let (scroll_before, input_before): (Option<NodeId>, Option<NodeId>) = app
        .get_scene()
        .with_read(find_first_scroll_and_input, (None, None));
    let scroll_id_1: NodeId = scroll_before.expect("scroll container should mount");
    let input_id_1: NodeId = input_before.expect("input control should mount");
    app.get_scene().mutate(move |tree: &mut SceneTree| {
        tree.set_scroll_offset(scroll_id_1, Point::new(0.0, 24.0));
        tree.get_mut_focus().set_focused(Some(input_id_1));
    });
    let partial_append: &str = "title = \"Workspace\"\nstate = { name: \"Ada\" }\nscroll_box = Scroll(180, [Text(\"Row 1\"), Text(\"Row 2\"), Text(\"Row 3\"), Text(\"Row 4\"), Text(\"Row 5\"), Text(\"Row 6\"), Text(\"Row 7\"), Text(\"Row 8\")])\nfield = Input(\"name\", \"Name\")\ncard_a = Card(\"Alpha\", \"First\", [Text(\"Stable\")])\ncard_b = Card(\"Beta\", \"New\", [Row([Text(\"R1\"), Text(\"R2\")]), Grid(2, [Text(\"G1\"), Text(\"G2\")]), Box([Text(\"B1\")], { padding: 4 }), Stack([Text(\"S1\")], {})])\nroot = Column([scroll_box, field, card_a, card_b,\n";
    let complete_src: String = "title = \"Workspace\"\nstate = { name: \"Ada\" }\nscroll_box = Scroll([Text(\"Row 1\"), Text(\"Row 2\")], 180)\nfield = Input(\"name\", \"Name\")\ncard_a = Card(\"Alpha\", \"First\", [Text(\"Stable\")])\ncard_b = Card(\"Beta\", \"New\", [Row([Text(\"R1\"), Text(\"R2\")]), Grid(2, [Text(\"G1\"), Text(\"G2\")]), Box([Text(\"B1\")], { padding: 4 }), Stack([Text(\"S1\")], {})])\nroot = Column([scroll_box, field, card_a, card_b])\n".to_string();
    let _: bool = stream_sig.set(partial_append.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let (scroll_after, input_after): (Option<NodeId>, Option<NodeId>) = app
        .get_scene()
        .with_read(find_first_scroll_and_input, (None, None));
    assert_eq!(scroll_after, Some(scroll_id_1));
    assert_eq!(input_after, Some(input_id_1));
    let (kept_scroll_y, kept_focus): (f32, Option<NodeId>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let sy: f32 = tree
                .get_node(scroll_id_1)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                .unwrap_or(-1.0);
            (sy, tree.get_focus().focused_node())
        },
        (-1.0, None),
    );
    assert!((kept_scroll_y - 24.0).abs() < 0.01);
    assert_eq!(kept_focus, Some(input_id_1));
    let _: bool = stream_sig.set(complete_src);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = stream_sig.set(
        "title = \"Workspace\"\nroot = Column([Card(\"Alpha\", \"First\", [Text(\"Mutated\")])])\n"
            .to_string(),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = theme_state.get_mode().set(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = stream_sig.set("{invalid json".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = stream_sig.set(String::new());
    let _: FrameStats = app.step_frame().unwrap();
    clear_provided_theme();
}

#[test]
fn round1_incremental_compiler_and_reconciler_cover_all_edge_branches() {
    assert!(!is_json_structurally_balanced("```json"));
    assert!(!is_json_structurally_balanced("no braces here"));
    assert!(!is_json_structurally_balanced("} {"));
    assert!(is_json_structurally_balanced("{\"s\": \"a\\\"b\\\\c\"}"));
    let mut c: AiDynamicStreamCompiler = AiDynamicStreamCompiler::new();
    assert!(!c.push_chunk("```euv-ui"));
    assert!(!c.push_chunk("\n"));
    assert!(!c.push_chunk("handler = Script(\"\"\"\nlet x = 1;\n\"\"\")\n"));
    assert!(c.push_chunk("root = Column([Text(\"Ok\")])\n"));
    assert_eq!(c.get_phase(), AiDynamicStreamPhase::Streaming);
    assert!(c.push_chunk("```"));
    assert_eq!(c.get_phase(), AiDynamicStreamPhase::Complete);
    let mut c2: AiDynamicStreamCompiler = AiDynamicStreamCompiler::new();
    assert!(c2.update_source("root = Text(\"OneLine\")"));
    assert_eq!(c2.get_phase(), AiDynamicStreamPhase::Complete);
    assert!(!c2.update_source("bad_line = "));
    let all_nodes: Vec<AiDynamicNode> = vec![
        AiDynamicNode::Column {
            gap: -1.0,
            padding: -1.0,
            align: AiDynamicAlign::Start,
            children: Vec::new(),
        },
        AiDynamicNode::Row {
            gap: -1.0,
            wrap: false,
            align: AiDynamicAlign::End,
            dir: String::new(),
            children: Vec::new(),
        },
        AiDynamicNode::Grid {
            columns: 2,
            template: String::new(),
            gap: -1.0,
            dir: String::new(),
            children: Vec::new(),
        },
        AiDynamicNode::Card {
            title: "T".to_string(),
            subtitle: "S".to_string(),
            children: Vec::new(),
        },
        AiDynamicNode::Scroll {
            max_height: 10.0,
            children: Vec::new(),
        },
        AiDynamicNode::Box {
            style: AiDynamicStyle::default(),
            style_expr: "{ \"padding\": 4 }".to_string(),
            on_click: vec![AiDynamicOp::ToggleState {
                key: "flag".to_string(),
            }],
            children: Vec::new(),
        },
        AiDynamicNode::Stack {
            style: AiDynamicStyle::default(),
            children: Vec::new(),
        },
        AiDynamicNode::Input {
            state_key: "k1".to_string(),
            placeholder: String::new(),
            password: false,
            on_change: Vec::new(),
            on_submit: Vec::new(),
        },
        AiDynamicNode::Textarea {
            state_key: "k2".to_string(),
            placeholder: String::new(),
            height: 80.0,
            on_change: Vec::new(),
        },
        AiDynamicNode::Switch {
            state_key: "k3".to_string(),
            label: String::new(),
            on_change: Vec::new(),
        },
        AiDynamicNode::Checkbox {
            state_key: "k4".to_string(),
            label: String::new(),
            checked_expr: String::new(),
            on_change: Vec::new(),
        },
        AiDynamicNode::Slider {
            state_key: "k5".to_string(),
            label: String::new(),
            min: 0.0,
            max: 10.0,
            step: 1.0,
            on_change: Vec::new(),
        },
        AiDynamicNode::Select {
            state_key: "k6".to_string(),
            label: String::new(),
            options: vec!["A".to_string()],
            on_change: Vec::new(),
        },
        AiDynamicNode::Segmented {
            state_key: "k7".to_string(),
            options: vec!["A".to_string()],
            on_change: Vec::new(),
        },
        AiDynamicNode::RadioGroup {
            state_key: "k8".to_string(),
            label: String::new(),
            options: vec!["A".to_string()],
            on_change: Vec::new(),
        },
        AiDynamicNode::Tabs {
            state_key: "k9".to_string(),
            tabs: Vec::new(),
        },
        AiDynamicNode::Collapsible {
            title: "C".to_string(),
            default_open: false,
            state_key: "k10".to_string(),
            children: Vec::new(),
        },
        AiDynamicNode::Canvas2d {
            width: 100.0,
            height: 100.0,
            background: String::new(),
            commands: Vec::new(),
            draw_script: String::new(),
            on_mount_handler: String::new(),
            on_tick_handler: String::new(),
            tick_ms: 0,
            on_key_handler: String::new(),
            on_pointer_down_handler: String::new(),
            on_pointer_move_handler: String::new(),
            on_pointer_up_handler: String::new(),
            on_wheel_handler: String::new(),
            interactive_controls: false,
            allow_fullscreen: false,
        },
        AiDynamicNode::Viewport3d {
            title: "V".to_string(),
            shape: AiScene3dShape::Cube,
            accent_hex: String::new(),
            auto_rotate: false,
            height: 120.0,
            commands: Vec::new(),
            draw_script: String::new(),
            on_tick_handler: String::new(),
            tick_ms: 0,
            on_key_handler: String::new(),
            on_pick_handler: String::new(),
            allow_fullscreen: false,
        },
        AiDynamicNode::Modal {
            title: "M".to_string(),
            state_key: "k11".to_string(),
            open_expr: String::new(),
            children: Vec::new(),
        },
        AiDynamicNode::Spacer { size: 8.0 },
    ];
    for (idx, n) in all_nodes.iter().enumerate() {
        let key: String = ai_dynamic_node_stable_key(n, idx);
        assert!(!key.is_empty());
        assert_eq!(
            ai_dynamic_container_shell_eq(n, n),
            ai_dynamic_reconcilable_children(n).is_some()
        );
    }
    assert!(!ai_dynamic_container_shell_eq(&all_nodes[0], &all_nodes[1]));
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let spec_sig: Signal<Option<AiDynamicSpec>> = Signal::new(Some(AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Shell".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Column {
            gap: -1.0,
            padding: -1.0,
            align: AiDynamicAlign::Start,
            children: all_nodes[..7].to_vec(),
        },
    )));
    let _: NodeId = app
        .mount(move || EuvAiDynamicUi::new(AiDynamicSource::SpecSignal(spec_sig), tokens).render());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = spec_sig.set(Some(AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Shell".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Row {
            gap: 8.0,
            wrap: false,
            align: AiDynamicAlign::Center,
            dir: String::new(),
            children: vec![AiDynamicNode::Text {
                text: "Swapped Root".to_string(),
                style: AiDynamicTextStyle::Body,
                tone: AiDynamicTone::default(),
            }],
        },
    )));
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = spec_sig.set(None);
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn round2_zero_clone_readonly_dispatch_style_effects_and_new_widgets() {
    ReactiveRuntime::reset();
    AiDynamicSpec::reset_dispatch_perf_stats();
    let mut init_state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = init_state.insert("count".to_string(), Value::from(10_i64));
    let _: Option<Value> = init_state.insert("acc_idx".to_string(), Value::from(0_i64));
    let _: Option<Value> = init_state.insert("bc_idx".to_string(), Value::from(1_i64));
    let mut handlers: BTreeMap<String, Vec<AiDynamicOp>> = BTreeMap::new();
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "ro_handler".to_string(),
        vec![
            AiDynamicOp::Toast {
                message_expr: "Read {{count}}".to_string(),
                tone: AiDynamicTone::Primary,
            },
            AiDynamicOp::CopyText {
                text_expr: "{{count}}".to_string(),
            },
            AiDynamicOp::OpenWebView {
                url_expr: "https://example.com".to_string(),
                title_expr: "Docs".to_string(),
            },
            AiDynamicOp::OpenWebView {
                url_expr: "javascript:alert(1)".to_string(),
                title_expr: String::new(),
            },
            AiDynamicOp::CloseWebView,
            AiDynamicOp::EmitAction {
                action: "ping".to_string(),
                payload_expr: "count".to_string(),
            },
            AiDynamicOp::PlaySound {
                cue: "click".to_string(),
                volume: 0.5,
                pan: 0.0,
                pitch: 1.0,
            },
            AiDynamicOp::PlayTone {
                freq_hz: 440.0,
                duration_ms: 80,
                wave: "sine".to_string(),
                volume: 0.4,
            },
            AiDynamicOp::SendPrompt {
                prompt_expr: "Hello {{count}}".to_string(),
            },
        ],
    );
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "mut_handler".to_string(),
        vec![
            AiDynamicOp::Increment {
                key: "count".to_string(),
                delta: 2.0,
            },
            AiDynamicOp::Navigate {
                route: "/detail/{{count}}".to_string(),
            },
        ],
    );
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "script_handler".to_string(),
        vec![AiDynamicOp::RunScript {
            code: "state.count = state.count + 1;".to_string(),
        }],
    );
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(init_state.clone());
    let emitted: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let emitted_cb: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::clone(&emitted);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let runtime: AiDynamicRuntime = AiDynamicRuntime::create(
        state_sig,
        Rc::new(init_state),
        Rc::new(handlers),
        Rc::new(RefCell::new(AudioBus::default())),
        Some(Rc::new(RefCell::new(move |ev: AiDynamicHostEvent| {
            emitted_cb.borrow_mut().push(ev);
        }))),
        tokens,
    );
    let ro_ops: Vec<AiDynamicOp> = vec![AiDynamicOp::If {
        condition_expr: "count == 10".to_string(),
        then_ops: vec![AiDynamicOp::CallHandler {
            handler_id: "ro_handler".to_string(),
            args: BTreeMap::from([("arg".to_string(), "count".to_string())]),
        }],
        else_ops: Vec::new(),
    }];
    runtime.execute_ops(&ro_ops, &AiDynamicEvalScope::default());
    let (clones_after_ro, readonly_after_ro): (u64, u64) = AiDynamicSpec::dispatch_perf_stats();
    assert_eq!(clones_after_ro, 0);
    assert_eq!(readonly_after_ro, 1);
    assert!(emitted.borrow().len() >= 6);
    let mut_ops: Vec<AiDynamicOp> = vec![AiDynamicOp::CallHandler {
        handler_id: "mut_handler".to_string(),
        args: BTreeMap::new(),
    }];
    runtime.execute_ops(&mut_ops, &AiDynamicEvalScope::default());
    let (clones_after_mut, _): (u64, u64) = AiDynamicSpec::dispatch_perf_stats();
    assert_eq!(clones_after_mut, 1);
    let st_after: AiDynamicStateMap = state_sig.get_untracked();
    assert_eq!(st_after.get("count"), Some(&Value::from(12)));
    assert_eq!(
        st_after.get(AI_DYNAMIC_ROUTE_STATE_KEY),
        Some(&Value::String("/detail/12".to_string()))
    );
    let script_ops: Vec<AiDynamicOp> = vec![AiDynamicOp::CallHandler {
        handler_id: "script_handler".to_string(),
        args: BTreeMap::new(),
    }];
    runtime.execute_ops(&script_ops, &AiDynamicEvalScope::default());
    assert_eq!(
        state_sig.get_untracked().get("count"),
        Some(&Value::from(13))
    );
    let noop_set: Vec<AiDynamicOp> = vec![AiDynamicOp::SetState {
        key: "count".to_string(),
        value: Value::from(13),
    }];
    runtime.execute_ops(&noop_set, &AiDynamicEvalScope::default());
    let mut style_spec: AiDynamicStyle = AiDynamicStyle::default();
    let _: &mut AiDynamicStyle = style_spec
        .set_padding(Some(8.0))
        .set_padding_top(Some(12.0))
        .set_padding_right(Some(16.0))
        .set_padding_bottom(Some(10.0))
        .set_padding_left(Some(14.0))
        .set_radius(Some(6.0))
        .set_radius_tl(Some(12.0))
        .set_radius_tr(Some(10.0))
        .set_radius_br(Some(8.0))
        .set_radius_bl(Some(4.0))
        .set_backdrop_blur(Some(16.0))
        .set_translate_x(Some(4.0))
        .set_translate_y(Some(-2.0))
        .set_scale_x(Some(1.05))
        .set_scale_y(Some(1.05))
        .set_rotate_deg(Some(3.0))
        .set_transition_ms(Some(180))
        .set_pointer_events("none".to_string());
    let compiled_none: Style = compile_ai_dynamic_style(&style_spec, tokens);
    assert_eq!(
        compiled_none.get_paint().get_pointer_events(),
        PointerEvents::None
    );
    assert!((compiled_none.get_paint().get_transform().get_translate_x() - 4.0).abs() < 0.01);
    assert!((compiled_none.get_paint().get_radius().get_top_left() - 12.0).abs() < 0.01);
    let _: &mut AiDynamicStyle = style_spec.set_pointer_events("auto".to_string());
    let compiled_auto: Style = compile_ai_dynamic_style(&style_spec, tokens);
    assert_eq!(
        compiled_auto.get_paint().get_pointer_events(),
        PointerEvents::Auto
    );
    let openui_src: &str = r###"
title = "Round 2 Parity"
state = { "acc": 0, "bc": 1 }
root = Column([
  Accordion([{"title": "FAQ 1", "content": "Answer 1"}], "acc"),
  Timeline([{"title": "v0.77.4", "timestamp": "Now", "detail": "Shipped"}]),
  Breadcrumb(["Home", "Settings", "Updates"], "bc"),
  StreamingMarkdown("## Live Markdown\n\n- Ready", true)
])
"###;
    let parsed_spec: AiDynamicSpec = AiDynamicSpec::parse(openui_src).expect("parse round2 openui");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let glass_spec: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Glass".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Column {
            gap: 8.0,
            padding: 8.0,
            align: AiDynamicAlign::Stretch,
            children: vec![
                AiDynamicNode::Box {
                    style: style_spec.clone(),
                    style_expr: String::new(),
                    on_click: Vec::new(),
                    children: vec![parsed_spec.get_root().clone()],
                },
                AiDynamicNode::Stack {
                    style: style_spec,
                    children: vec![AiDynamicNode::Breadcrumb {
                        items: vec!["A".to_string(), "B".to_string()],
                        state_key: "bc_idx".to_string(),
                        on_select: vec![AiDynamicOp::Navigate {
                            route: "/crumb".to_string(),
                        }],
                    }],
                },
            ],
        },
    );
    let _: NodeId = app.mount(move || {
        EuvAiDynamicUi::new(AiDynamicSource::Spec(Box::new(glass_spec.clone())), tokens).render()
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() > 10);
}

#[test]
fn round2_branch_coverage_completeness() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut handlers: BTreeMap<String, Vec<AiDynamicOp>> = BTreeMap::new();
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "ro_child".to_string(),
        vec![AiDynamicOp::Toast {
            message_expr: "ro".to_string(),
            tone: AiDynamicTone::default(),
        }],
    );
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "mut_child".to_string(),
        vec![AiDynamicOp::SetState {
            key: "k".to_string(),
            value: json!(1),
        }],
    );
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "script_child".to_string(),
        vec![AiDynamicOp::RunScript {
            code: "state.k = 2;".to_string(),
        }],
    );
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "ro_loop".to_string(),
        vec![AiDynamicOp::CallHandler {
            handler_id: "ro_loop".to_string(),
            args: BTreeMap::new(),
        }],
    );
    assert!(ops_can_mutate_state(
        &[],
        &handlers,
        AI_DYNAMIC_OP_CLASSIFY_MAX_DEPTH
    ));
    assert!(ops_can_mutate_state(
        &[AiDynamicOp::If {
            condition_expr: "true".to_string(),
            then_ops: vec![AiDynamicOp::SetState {
                key: "a".to_string(),
                value: json!(1),
            }],
            else_ops: Vec::new(),
        }],
        &handlers,
        0,
    ));
    assert!(ops_can_mutate_state(
        &[AiDynamicOp::If {
            condition_expr: "true".to_string(),
            then_ops: Vec::new(),
            else_ops: vec![AiDynamicOp::SetState {
                key: "a".to_string(),
                value: json!(1),
            }],
        }],
        &handlers,
        0,
    ));
    assert!(!ops_can_mutate_state(
        &[AiDynamicOp::CallHandler {
            handler_id: "missing".to_string(),
            args: BTreeMap::new(),
        }],
        &handlers,
        0,
    ));
    assert!(!ops_can_mutate_state(
        &[AiDynamicOp::CallHandler {
            handler_id: "ro_child".to_string(),
            args: BTreeMap::new(),
        }],
        &handlers,
        0,
    ));
    assert!(ops_can_mutate_state(
        &[AiDynamicOp::CallHandler {
            handler_id: "mut_child".to_string(),
            args: BTreeMap::new(),
        }],
        &handlers,
        0,
    ));
    assert!(ops_need_rollback(
        &[],
        &handlers,
        AI_DYNAMIC_OP_CLASSIFY_MAX_DEPTH
    ));
    assert!(ops_need_rollback(
        &[AiDynamicOp::If {
            condition_expr: "true".to_string(),
            then_ops: vec![AiDynamicOp::RunScript {
                code: "state.a = 1;".to_string(),
            }],
            else_ops: Vec::new(),
        }],
        &handlers,
        0,
    ));
    assert!(ops_need_rollback(
        &[AiDynamicOp::If {
            condition_expr: "true".to_string(),
            then_ops: Vec::new(),
            else_ops: vec![AiDynamicOp::RunScript {
                code: "state.a = 1;".to_string(),
            }],
        }],
        &handlers,
        0,
    ));
    assert!(ops_need_rollback(
        &[AiDynamicOp::ForEach {
            items_expr: "arr".to_string(),
            item_var: "it".to_string(),
            index_var: "i".to_string(),
            ops: vec![AiDynamicOp::RunScript {
                code: "state.a = 1;".to_string(),
            }],
        }],
        &handlers,
        0,
    ));
    assert!(!ops_need_rollback(
        &[AiDynamicOp::While {
            condition_expr: "false".to_string(),
            max_iterations: 2,
            ops: vec![AiDynamicOp::ToggleState {
                key: "flag".to_string(),
            }],
        }],
        &handlers,
        0,
    ));
    assert!(!ops_need_rollback(
        &[AiDynamicOp::CallHandler {
            handler_id: "missing".to_string(),
            args: BTreeMap::new(),
        }],
        &handlers,
        0,
    ));
    assert!(!ops_need_rollback(
        &[AiDynamicOp::CallHandler {
            handler_id: "mut_child".to_string(),
            args: BTreeMap::new(),
        }],
        &handlers,
        0,
    ));
    assert!(ops_need_rollback(
        &[AiDynamicOp::CallHandler {
            handler_id: "script_child".to_string(),
            args: BTreeMap::new(),
        }],
        &handlers,
        0,
    ));
    let mut base_state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = base_state.insert("k".to_string(), json!(5));
    let _: Option<Value> = base_state.insert("scalar".to_string(), json!("not_array"));
    let _: Option<Value> =
        base_state.insert(AI_DYNAMIC_ROUTE_STATE_KEY.to_string(), json!("/home"));
    let scope: AiDynamicEvalScope = AiDynamicEvalScope::default();
    let ev: BTreeMap<String, Value> = BTreeMap::new();
    let mut ro_args: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = ro_args.insert("x".to_string(), "1 + 2".to_string());
    let ro_ops: Vec<AiDynamicOp> = vec![
        AiDynamicOp::If {
            condition_expr: "false".to_string(),
            then_ops: vec![AiDynamicOp::Toast {
                message_expr: "skip".to_string(),
                tone: AiDynamicTone::default(),
            }],
            else_ops: vec![AiDynamicOp::Toast {
                message_expr: String::new(),
                tone: AiDynamicTone::default(),
            }],
        },
        AiDynamicOp::CallHandler {
            handler_id: "missing".to_string(),
            args: BTreeMap::new(),
        },
        AiDynamicOp::CallHandler {
            handler_id: "ro_child".to_string(),
            args: ro_args,
        },
        AiDynamicOp::CopyText {
            text_expr: "hello".to_string(),
        },
        AiDynamicOp::OpenWebView {
            url_expr: "https://example.com".to_string(),
            title_expr: String::new(),
        },
        AiDynamicOp::OpenWebView {
            url_expr: "ftp://invalid".to_string(),
            title_expr: "Bad".to_string(),
        },
        AiDynamicOp::CloseWebView,
        AiDynamicOp::EmitAction {
            action: "ping".to_string(),
            payload_expr: String::new(),
        },
        AiDynamicOp::EmitAction {
            action: "pong".to_string(),
            payload_expr: "k + 1".to_string(),
        },
        AiDynamicOp::PlaySound {
            cue: "click".to_string(),
            volume: 0.5,
            pan: 0.0,
            pitch: 1.0,
        },
        AiDynamicOp::PlayTone {
            freq_hz: 440.0,
            duration_ms: 50,
            wave: "sine".to_string(),
            volume: 0.5,
        },
        AiDynamicOp::SendPrompt {
            prompt_expr: String::new(),
        },
        AiDynamicOp::SendPrompt {
            prompt_expr: "hi".to_string(),
        },
        AiDynamicOp::ResetState,
    ];
    let (ro_toast, ro_events): (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
        execute_ai_dynamic_readonly_ops(
            &ro_ops,
            &base_state,
            &handlers,
            &scope,
            &ev,
            (320.0, 200.0),
        );
    assert!(ro_toast.is_some());
    assert!(ro_events.len() >= 6);
    let (_, loop_ev): (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
        execute_ai_dynamic_readonly_ops(
            &[AiDynamicOp::CallHandler {
                handler_id: "ro_loop".to_string(),
                args: BTreeMap::new(),
            }],
            &base_state,
            &handlers,
            &scope,
            &ev,
            (320.0, 200.0),
        );
    assert!(loop_ev.is_empty());
    let mut noop_state: AiDynamicStateMap = base_state.clone();
    let noop_ops: Vec<AiDynamicOp> = vec![
        AiDynamicOp::SetState {
            key: "k".to_string(),
            value: json!(5),
        },
        AiDynamicOp::Increment {
            key: "k".to_string(),
            delta: 0.0,
        },
        AiDynamicOp::EvalExpr {
            key: "k".to_string(),
            expr: "k".to_string(),
        },
        AiDynamicOp::ResetState,
        AiDynamicOp::Navigate {
            route: "/home".to_string(),
        },
    ];
    let (mutated_noop, _, _, _): (
        bool,
        Option<AiDynamicToastState>,
        Vec<AiDynamicHostEvent>,
        Option<AiScriptDiagnostic>,
    ) = execute_ai_dynamic_ops_tracked(
        &noop_ops,
        &mut noop_state,
        &base_state,
        &handlers,
        &scope,
        &ev,
        (320.0, 200.0),
    );
    assert!(!mutated_noop);
    let (mutated_append, _, _, _): (
        bool,
        Option<AiDynamicToastState>,
        Vec<AiDynamicHostEvent>,
        Option<AiScriptDiagnostic>,
    ) = execute_ai_dynamic_ops_tracked(
        &[AiDynamicOp::AppendItem {
            key: "scalar".to_string(),
            value_expr: "1".to_string(),
        }],
        &mut noop_state,
        &base_state,
        &handlers,
        &scope,
        &ev,
        (320.0, 200.0),
    );
    assert!(mutated_append);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let mut edge_style_1: AiDynamicStyle = AiDynamicStyle::default();
    let _: &mut AiDynamicStyle = edge_style_1
        .set_backdrop_blur(Some(f32::NAN))
        .set_transition_ms(Some(0));
    let mut edge_style_2: AiDynamicStyle = AiDynamicStyle::default();
    let _: &mut AiDynamicStyle = edge_style_2
        .set_backdrop_blur(Some(0.0))
        .set_transition_ms(Some(120));
    let mut edge_style_3: AiDynamicStyle = AiDynamicStyle::default();
    let _: &mut AiDynamicStyle = edge_style_3
        .set_backdrop_blur(Some(10.0))
        .set_transition_ms(Some(120));
    let edge_spec: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Edge".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Column {
            gap: 6.0,
            padding: 6.0,
            align: AiDynamicAlign::Stretch,
            children: vec![
                AiDynamicNode::Box {
                    style: edge_style_1,
                    style_expr: String::new(),
                    on_click: Vec::new(),
                    children: vec![AiDynamicNode::Accordion {
                        items: vec![
                            AiDynamicAccordionItem::new("S1".to_string(), "Body1".to_string()),
                            AiDynamicAccordionItem::new("S2".to_string(), "Body2".to_string()),
                        ],
                        state_key: String::new(),
                    }],
                },
                AiDynamicNode::Box {
                    style: edge_style_2,
                    style_expr: String::new(),
                    on_click: Vec::new(),
                    children: vec![AiDynamicNode::Breadcrumb {
                        items: vec!["Root".to_string(), "Leaf".to_string()],
                        state_key: String::new(),
                        on_select: Vec::new(),
                    }],
                },
                AiDynamicNode::Box {
                    style: edge_style_3,
                    style_expr: String::new(),
                    on_click: Vec::new(),
                    children: vec![
                        AiDynamicNode::Accordion {
                            items: vec![
                                AiDynamicAccordionItem::new("A1".to_string(), "C1".to_string()),
                                AiDynamicAccordionItem::new("A2".to_string(), "C2".to_string()),
                            ],
                            state_key: "acc_open".to_string(),
                        },
                        AiDynamicNode::Breadcrumb {
                            items: vec!["One".to_string(), "Two".to_string()],
                            state_key: "bc_active".to_string(),
                            on_select: vec![AiDynamicOp::Navigate {
                                route: "/picked".to_string(),
                            }],
                        },
                    ],
                },
            ],
        },
    );
    set_reduced_motion(true);
    let spec_rm: AiDynamicSpec = edge_spec.clone();
    let _: NodeId = app.mount(move || {
        EuvAiDynamicUi::new(AiDynamicSource::Spec(Box::new(spec_rm.clone())), tokens).render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    set_reduced_motion(false);
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(AiDynamicStateMap::new());
    let root_mounted: NodeId = app.mount(move || {
        EuvAiDynamicUi::new(AiDynamicSource::Spec(Box::new(edge_spec.clone())), tokens)
            .state(state_sig)
            .render()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let click_nodes: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<NodeId> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root_mounted];
            while let Some(nid) = stack.pop() {
                out.push(nid);
                for child in tree.children_vec(nid) {
                    stack.push(child);
                }
            }
            out
        },
        Vec::new(),
    );
    for nid in click_nodes.iter() {
        let _: bool = fire_event_on_node(&app, *nid, EventKind::Click(Point::new(0.0, 0.0)));
        let _: FrameStats = app.step_frame().unwrap();
    }
}

#[test]
fn round3_script_vm_v2_ast_cache_hofs_event_bus_and_diagnostic_cards() {
    AiDynamicScriptVm::clear_ast_cache();
    AiDynamicScriptVm::clear_bus();
    assert_eq!(AiDynamicScriptVm::ast_cache_stats(), (0, 0));
    let empty: AiDynamicStateMap = AiDynamicStateMap::new();
    let hot_script: &str = "state.total = (state.total ?? 0) + 1; return state.total;";
    let mut cur_state: AiDynamicStateMap = AiDynamicStateMap::new();
    for step in 1..=5_u64 {
        let out: AiScriptExecResult =
            AiDynamicScriptVm::execute(hot_script, &cur_state, &empty, (320.0, 200.0))
                .expect("execute cached hot script");
        assert_eq!(out.return_value(), Some(&Value::from(step)));
        if let Some(next_st) = out.into_mutated_state() {
            cur_state = next_st;
        }
    }
    assert_eq!(AiDynamicScriptVm::ast_cache_stats(), (4, 1));
    let draw_src: &str = r##"clear("#111827"); rect(4, 4, 20, 20, "#38bdf8", 4);"##;
    let d1: Vec<AiCanvasDrawCmd> =
        AiDynamicScriptVm::render_canvas(draw_src, &empty, (120.0, 80.0)).expect("render 1");
    let d2: Vec<AiCanvasDrawCmd> =
        AiDynamicScriptVm::render_canvas(draw_src, &empty, (120.0, 80.0)).expect("render 2");
    assert_eq!(d1.len(), 2);
    assert_eq!(d2.len(), 2);
    assert_eq!(AiDynamicScriptVm::ast_cache_stats(), (5, 2));
    for idx in 0..260_u32 {
        let unique_code: String = format!("return {idx};");
        let _: Rc<CompiledDynamicScript> =
            AiDynamicScriptVm::compile_cached(&unique_code).expect("compile eviction probe");
    }
    let (_, misses_after_evict): (u64, u64) = AiDynamicScriptVm::ast_cache_stats();
    assert!(misses_after_evict >= 262);
    let lang_script: &str = r##"
fn double_val(v) {
    return v * 2;
}
fn risky(flag) {
    if (flag) {
        throw "nested_boom";
    }
    return 7;
}
let factor = 3;
let nums = [1, 2, 3, 4];
let scaled = nums.map(x => x * factor);
let doubled_fn = nums.map(double_val);
let doubled_str = nums.map("double_val");
let evens = nums.filter((n, idx) => n % 2 == 0 && idx >= 1);
let sum_init = nums.reduce((acc, n, i) => acc + n + i, 10);
let sum_no_init = nums.reduce((acc, n) => acc + n);
let empty_red = [].reduce((acc, n) => acc + n);
let found = nums.find(x => x > 2);
let missing = nums.find(x => x > 99);
let has_big = nums.some(x => x == 4);
let has_huge = nums.some(x => x == 99);
let all_pos = nums.every(x => x > 0);
let all_even = nums.every(x => x % 2 == 0);
let zero_fn = () => 42;
let add_fn = (a, b) => a + b;
let closure_sum = zero_fn() + add_fn(5, 8);
let caught_direct = "";
try {
    throw "direct_err";
} catch (err) {
    caught_direct = err;
}
let caught_no_var = false;
try {
    throw "ignored";
} catch {
    caught_no_var = true;
}
let caught_fn = "";
try {
    let ok_v = risky(false);
    let _ = risky(true);
    caught_fn = str(ok_v);
} catch (e) {
    caught_fn = e;
}
let dir = "w";
let matched = "";
match dir {
    "up" | "w" => {
        matched = "north";
    },
    "down" => matched = "south",
    _ => {
        matched = "other";
    }
}
let fallback_match = "";
match (99) {
    1 => fallback_match = "one",
    _ => fallback_match = "wild"
}
let loop_caught = "";
try {
    for i in 0..5 {
        if (i == 2) { throw "range_throw"; }
    }
} catch (e) {
    loop_caught = e;
}
let while_caught = "";
try {
    let k = 0;
    while (k < 4) {
        k += 1;
        if (k == 2) { throw "while_throw"; }
    }
} catch (e) {
    while_caught = e;
}
let for_in_caught = "";
try {
    for item in [10, 20] {
        if (item == 20) { throw "forin_throw"; }
    }
} catch (e) {
    for_in_caught = e;
}
let emitted = bus_emit("score", 123);
let empty_emit = bus_emit("", 1);
let same_bus = bus_last("score");
let topics_now = bus_topics();
state.scaled = scaled;
state.doubled_fn = doubled_fn;
state.doubled_str = doubled_str;
state.evens = evens;
state.sum_init = sum_init;
state.sum_no_init = sum_no_init;
state.empty_red = empty_red;
state.found = found;
state.missing = missing;
state.has_big = has_big;
state.has_huge = has_huge;
state.all_pos = all_pos;
state.all_even = all_even;
state.closure_sum = closure_sum;
state.caught_direct = caught_direct;
state.caught_no_var = caught_no_var;
state.caught_fn = caught_fn;
state.matched = matched;
state.fallback_match = fallback_match;
state.loop_caught = loop_caught;
state.while_caught = while_caught;
state.for_in_caught = for_in_caught;
state.emitted = emitted;
state.empty_emit = empty_emit;
state.same_bus = same_bus;
state.topics_now = topics_now;
"##;
    let exec: AiScriptExecResult =
        AiDynamicScriptVm::execute_diagnostic(lang_script, &empty, &empty, (320.0, 200.0))
            .expect("execute round3 language suite");
    let st: &BTreeMap<String, Value> = exec.resolved_state(&empty);
    assert_eq!(st.get("scaled"), Some(&json!([3, 6, 9, 12])));
    assert_eq!(st.get("doubled_fn"), Some(&json!([2, 4, 6, 8])));
    assert_eq!(st.get("doubled_str"), Some(&json!([2, 4, 6, 8])));
    assert_eq!(st.get("evens"), Some(&json!([2, 4])));
    assert_eq!(st.get("sum_init"), Some(&json!(26)));
    assert_eq!(st.get("sum_no_init"), Some(&json!(10)));
    assert_eq!(st.get("empty_red"), Some(&Value::Null));
    assert_eq!(st.get("found"), Some(&json!(3)));
    assert_eq!(st.get("missing"), Some(&Value::Null));
    assert_eq!(st.get("has_big"), Some(&json!(true)));
    assert_eq!(st.get("has_huge"), Some(&json!(false)));
    assert_eq!(st.get("all_pos"), Some(&json!(true)));
    assert_eq!(st.get("all_even"), Some(&json!(false)));
    assert_eq!(st.get("closure_sum"), Some(&json!(55)));
    assert_eq!(st.get("caught_direct"), Some(&json!("direct_err")));
    assert_eq!(st.get("caught_no_var"), Some(&json!(true)));
    assert_eq!(st.get("caught_fn"), Some(&json!("nested_boom")));
    assert_eq!(st.get("matched"), Some(&json!("north")));
    assert_eq!(st.get("fallback_match"), Some(&json!("wild")));
    assert_eq!(st.get("loop_caught"), Some(&json!("range_throw")));
    assert_eq!(st.get("while_caught"), Some(&json!("while_throw")));
    assert_eq!(st.get("for_in_caught"), Some(&json!("forin_throw")));
    assert_eq!(st.get("emitted"), Some(&json!(true)));
    assert_eq!(st.get("empty_emit"), Some(&json!(false)));
    assert_eq!(st.get("same_bus"), Some(&json!(123)));
    assert_eq!(st.get("topics_now"), Some(&json!(["score"])));
    assert_eq!(exec.get_bus_events().len(), 1);
    assert!(exec.get_bus_events()[0].get_seq() >= 1);
    assert_eq!(
        AiDynamicScriptVm::latest_bus_event("score"),
        Some(json!(123))
    );
    assert_eq!(AiDynamicScriptVm::latest_bus_event(""), None);
    assert_eq!(AiDynamicScriptVm::bus_topics(), vec!["score".to_string()]);
    assert_eq!(AiDynamicScriptVm::publish_bus_event("", json!(1)), 0);
    let atomic_err: AiScriptDiagnostic = AiDynamicScriptVm::execute_diagnostic(
        r##"bus_emit("aborted_topic", 999); throw "rollback_now";"##,
        &empty,
        &empty,
        (320.0, 200.0),
    )
    .expect_err("uncaught throw must fail");
    assert_eq!(atomic_err.get_code(), "E_SCRIPT_THROW");
    assert!(atomic_err.to_string().contains("rollback_now"));
    assert_eq!(AiDynamicScriptVm::latest_bus_event("aborted_topic"), None);
    let mut fuel_policy: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = fuel_policy
        .set_max_script_steps(2_000)
        .set_max_frame_budget_us(0);
    let fuel_err: AiScriptDiagnostic = AiDynamicScriptVm::execute_with_policy(
        "try { while (true) {} } catch (e) { state.escaped = true; }",
        &empty,
        &empty,
        (320.0, 200.0),
        fuel_policy,
    )
    .expect_err("fuel limit must bypass try/catch");
    assert_eq!(fuel_err.get_code(), "E_SCRIPT_FUEL");
    let non_call_err: AiScriptDiagnostic =
        AiDynamicScriptVm::execute_diagnostic("[1, 2].map(123);", &empty, &empty, (320.0, 200.0))
            .expect_err("non-callable HOF argument must fail");
    assert_eq!(non_call_err.get_code(), "E_SCRIPT_RUNTIME");
    let syntax_err: AiScriptDiagnostic =
        AiDynamicScriptVm::compile_diagnostic("let a = 1;\nlet b = @;")
            .expect_err("invalid char must produce syntax diagnostic");
    assert_eq!(syntax_err.get_code(), "E_SCRIPT_SYNTAX");
    assert_eq!(syntax_err.get_line(), 2);
    assert_eq!(syntax_err.get_column(), 9);
    assert!(syntax_err.get_snippet().contains('^'));
    assert!(syntax_err.to_string().contains("line 2:9"));
    let missing_catch: AiScriptDiagnostic =
        AiDynamicScriptVm::compile_diagnostic("try { let a = 1; }")
            .expect_err("missing catch must fail");
    assert_eq!(missing_catch.get_code(), "E_SCRIPT_SYNTAX");
    let bad_match: AiScriptDiagnostic =
        AiDynamicScriptVm::compile_diagnostic("match 1 { 1 { let a = 1; } }")
            .expect_err("missing match arrow must fail");
    assert_eq!(bad_match.get_code(), "E_SCRIPT_SYNTAX");
    let bad_str: AiScriptDiagnostic =
        AiDynamicScriptVm::compile_diagnostic("let x = 1;\nlet s = \"unterminated")
            .expect_err("unterminated string must fail");
    assert_eq!(bad_str.get_line(), 2);
    let tokens: ThemeTokens = ThemeTokens::default();
    let bus_spec_json: &str = r##"{
        "version": 2,
        "title": "Round 3 Diagnostics & Bus",
        "initial_state": { "x": 1 },
        "root": {
            "type": "column",
            "children": [
                {
                    "type": "button",
                    "label": "EmitBus",
                    "on_click": [
                        { "op": "bus", "topic": "nav", "payload_expr": "x + 9" }
                    ]
                },
                {
                    "type": "button",
                    "label": "FailScript",
                    "on_click": [
                        { "op": "run_script", "code": "let a = 1;\nlet bad = @;" }
                    ]
                },
                {
                    "type": "button",
                    "label": "GoodScript",
                    "on_click": [
                        { "op": "run_script", "code": "state.x = 42;" }
                    ]
                }
            ]
        }
    }"##;
    let parsed: AiDynamicSpec = AiDynamicSpec::parse(bus_spec_json).expect("parse round3 spec");
    AiDynamicSpec::reset_dispatch_perf_stats();
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(parsed.get_initial_state().clone());
    let runtime: AiDynamicRuntime = AiDynamicRuntime::create(
        state_sig,
        Rc::new(parsed.get_initial_state().clone()),
        Rc::new(parsed.get_handlers().clone()),
        Rc::new(RefCell::new(AudioBus::default())),
        None,
        tokens,
    );
    let bus_ops: Vec<AiDynamicOp> = vec![AiDynamicOp::EmitBus {
        topic: "nav".to_string(),
        payload_expr: "x + 9".to_string(),
    }];
    runtime.execute_ops(&bus_ops, &AiDynamicEvalScope::default());
    assert_eq!(AiDynamicSpec::dispatch_perf_stats(), (0, 1));
    assert_eq!(AiDynamicScriptVm::latest_bus_event("nav"), Some(json!(10)));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let rt_mount: AiDynamicRuntime = runtime.clone();
    let spec_mount: AiDynamicSpec = parsed.clone();
    let _: NodeId =
        app.mount(move || mount_ai_dynamic_spec_body(&spec_mount, rt_mount.clone(), false, false));
    let _: FrameStats = app.step_frame().unwrap();
    let fail_ops: Vec<AiDynamicOp> = vec![AiDynamicOp::RunScript {
        code: "let a = 1;\nlet bad = @;".to_string(),
    }];
    runtime.execute_ops(&fail_ops, &AiDynamicEvalScope::default());
    let diag_live: AiScriptDiagnostic = runtime
        .get_diagnostic()
        .get_untracked()
        .expect("runtime must record structured diagnostic");
    assert_eq!(diag_live.get_code(), "E_SCRIPT_SYNTAX");
    assert_eq!(diag_live.get_line(), 2);
    let fail_stats: FrameStats = app.step_frame().unwrap();
    assert!(fail_stats.get_layout_nodes() > 6);
    let good_ops: Vec<AiDynamicOp> = vec![AiDynamicOp::RunScript {
        code: "state.x = 42;".to_string(),
    }];
    runtime.execute_ops(&good_ops, &AiDynamicEvalScope::default());
    assert!(runtime.get_diagnostic().get_untracked().is_none());
    let json_sig: Signal<String> = Signal::new("{ invalid json".to_string());
    let _: NodeId = app
        .mount(move || EuvAiDynamicUi::new(AiDynamicSource::JsonSignal(json_sig), tokens).render());
    let err_card_stats: FrameStats = app.step_frame().unwrap();
    assert!(err_card_stats.get_layout_nodes() > 4);
}

#[test]
fn round4_dynamic_game_engine_pbr_240hz_scratch_physics_particles_and_audio() {
    let mut acc_default: AiGameLoopAccumulator = AiGameLoopAccumulator::default();
    assert!((acc_default.get_fixed_dt() - (1.0 / 60.0)).abs() < 1e-6);
    let (steps_zero, alpha_zero): (u32, f64) = acc_default.advance(0.0);
    assert_eq!(steps_zero, 0);
    assert_eq!(alpha_zero, 0.0);
    let mut acc_nan: AiGameLoopAccumulator = AiGameLoopAccumulator::for_hz(f64::NAN);
    assert!((acc_nan.get_fixed_dt() - (1.0 / 60.0)).abs() < 1e-6);
    let (steps_nan, _): (u32, f64) = acc_nan.advance(f64::NAN);
    assert_eq!(steps_nan, 0);
    let mut acc_240: AiGameLoopAccumulator = AiGameLoopAccumulator::for_hz(240.0);
    assert!((acc_240.get_fixed_dt() - (1.0 / 240.0)).abs() < 1e-6);
    let (s1, a1): (u32, f64) = acc_240.advance(0.006);
    assert_eq!(s1, 1);
    assert!(a1 > 0.0 && a1 < 1.0);
    let (s_cap, _): (u32, f64) = acc_240.advance(0.5);
    assert_eq!(s_cap, 4);
    assert!(acc_240.get_elapsed_secs() > 0.015);
    assert_eq!(acc_240.get_total_steps(), 5);
    acc_240.reset();
    assert_eq!(acc_240.get_total_steps(), 0);
    assert_eq!(acc_240.get_elapsed_secs(), 0.0);
    let phys_script: &str = r##"
        let rs_hit = ray_sphere_hit([0, 0, 5], [0, 0, -1], [0, 0, 0], 1.0);
        let rs_miss = ray_sphere_hit([0, 5, 5], [0, 0, -1], [0, 0, 0], 1.0);
        let rs_behind = ray_sphere_hit([0, 0, -5], [0, 0, -1], [0, 0, 0], 1.0);
        let rs_zero = ray_sphere_hit([0, 0, 5], [0, 0, 0], [0, 0, 0], 1.0);
        let rb_hit = ray_aabb_hit([0, 0, 5], [0, 0, -1], [-1, -1, -1], [1, 1, 1]);
        let rb_miss = ray_aabb_hit([5, 0, 5], [0, 0, -1], [-1, -1, -1], [1, 1, 1]);
        let rb_par = ray_aabb_hit([5, 0, 0], [0, 1, 0], [-1, -1, -1], [1, 1, 1]);
        let rb_behind = ray_aabb_hit([0, 0, -5], [0, 0, -1], [-1, -1, -1], [1, 1, 1]);
        let rb_zero = ray_aabb_hit([0, 0, 5], [0, 0, 0], [-1, -1, -1], [1, 1, 1]);
        let col_hit = resolve_circle_collision(0, 0, 10, 0, 10, 15, 0, -10, 0, 10, 1.0);
        let col_sep = resolve_circle_collision(0, 0, -10, 0, 10, 15, 0, 10, 0, 10, 1.0);
        let col_same = resolve_circle_collision(5, 5, 0, 0, 10, 5, 5, 0, 0, 10, 0.8);
        let col_miss = resolve_circle_collision(0, 0, 0, 0, 5, 50, 0, 0, 0, 5, 0.9);
        let burst = particle_burst(100, 100, 12, 80, 0.4, 4, "#f97316");
        let burst_def = particle_burst(50, 50, 4, 60, 0.05, 2, "");
        let stepped = step_particles(burst, 0.1, 120, 0.96);
        let expired = step_particles(burst_def, 0.25, 120, 0.96);
        draw_particles(stepped);
        draw_particles([{ "x": 10, "y": 10, "life": 0.5, "max_life": 1.0, "size": 3, "color": "primary" }]);
        scene3d_sky("#0b1220", "#1e293b");
        scene3d_camera([0, 2.2, 5.2], [0, 0, 0], 48);
        scene3d_light(0.4, 0.9, 0.5, "#fff7ed", 1.25);
        scene3d_point_light([1.8, 1.4, 1.6], "#38bdf8", 2.2, 7.5);
        scene3d_point_light(-2.0, 1.2, 1.5, "#f43f5e", 1.8, 7.0);
        scene3d_point_light([40.0, 40.0, 40.0], "#ffffff", 1.0, 2.0);
        scene3d_fog("#1e293b", 3.5, 14.0, 0.65);
        scene3d_shadow_plane(-1.0, 0.42, 1.15);
        scene3d_grid(6, 1, -1.0, "#334155");
        scene3d_pbr_mesh("hero_sphere", "sphere", [0, 0.2, 0], [0, 0.3, 0], [1.2, 1.2, 1.2], "#38bdf8", 0.85, 0.18, 0.15);
        scene3d_mesh("wire_cube", "cube", [2.0, 0.0, -1.0], [0, 0.4, 0], [0.8, 0.8, 0.8], "#22c55e", true, 0.1, 0.6, 0.0);
        scene3d_mesh("plane", 0, -1.0, 0, 0, 0, 0, 4, 1, 4, "#334155", false, "floor_pad", 0.0, 0.9, 0.0);
        state.rs_hit = rs_hit.hit;
        state.rs_t = rs_hit.t;
        state.rs_miss = rs_miss.hit;
        state.rs_behind = rs_behind.hit;
        state.rs_zero = rs_zero.hit;
        state.rb_hit = rb_hit.hit;
        state.rb_miss = rb_miss.hit;
        state.rb_par = rb_par.hit;
        state.rb_behind = rb_behind.hit;
        state.rb_zero = rb_zero.hit;
        state.col_hit = col_hit.hit;
        state.col_avx = col_hit.avx;
        state.col_sep = col_sep.hit;
        state.col_same = col_same.hit;
        state.col_miss = col_miss.hit;
        state.part_cnt = len(stepped);
        state.exp_cnt = len(expired);
    "##;
    let empty_state: BTreeMap<String, Value> = BTreeMap::new();
    let empty_ev: BTreeMap<String, Value> = BTreeMap::new();
    let res: AiScriptExecResult =
        AiDynamicScriptVm::execute(phys_script, &empty_state, &empty_ev, (400.0, 260.0))
            .expect("round4 physics/pbr script");
    let st: &BTreeMap<String, Value> = res.resolved_state(&empty_state);
    assert_eq!(st.get("rs_hit"), Some(&json!(true)));
    assert_eq!(st.get("rs_miss"), Some(&json!(false)));
    assert_eq!(st.get("rs_behind"), Some(&json!(false)));
    assert_eq!(st.get("rs_zero"), Some(&json!(false)));
    assert_eq!(st.get("rb_hit"), Some(&json!(true)));
    assert_eq!(st.get("rb_miss"), Some(&json!(false)));
    assert_eq!(st.get("rb_par"), Some(&json!(false)));
    assert_eq!(st.get("rb_behind"), Some(&json!(false)));
    assert_eq!(st.get("rb_zero"), Some(&json!(false)));
    assert_eq!(st.get("col_hit"), Some(&json!(true)));
    assert!(st.get("col_avx").and_then(Value::as_f64).unwrap_or(0.0) < 0.0);
    assert_eq!(st.get("col_sep"), Some(&json!(true)));
    assert_eq!(st.get("col_same"), Some(&json!(true)));
    assert_eq!(st.get("col_miss"), Some(&json!(false)));
    assert_eq!(st.get("part_cnt"), Some(&json!(12)));
    assert_eq!(st.get("exp_cnt"), Some(&json!(0)));
    assert!(res.get_draw_commands().len() >= 13);
    assert_eq!(res.get_scene3d_commands().len(), 12);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    AiDynamicSpec::reset_scene3d_scratch_stats();
    let mut dl1: DisplayList = DisplayList::default();
    let mut hits1: Vec<AiScene3dHitBox> = Vec::new();
    paint_ai_scene3d_commands(
        &mut dl1,
        Rect::new(0.0, 0.0, 420.0, 280.0),
        res.get_scene3d_commands(),
        (0.25, 0.15, 1.0),
        tokens.get_palette(),
        &mut hits1,
    );
    let (frames_1, peak_1): (u64, usize) = AiDynamicSpec::scene3d_scratch_stats();
    assert_eq!(frames_1, 1);
    assert!(peak_1 > 0);
    assert!(
        hits1
            .iter()
            .any(|h: &AiScene3dHitBox| h.object_id == "hero_sphere")
    );
    let mut dl2: DisplayList = DisplayList::default();
    paint_ai_scene3d_commands(
        &mut dl2,
        Rect::new(0.0, 0.0, 420.0, 280.0),
        res.get_scene3d_commands(),
        (0.35, 0.15, 1.0),
        tokens.get_palette(),
        &mut hits1,
    );
    let (frames_2, peak_2): (u64, usize) = AiDynamicSpec::scene3d_scratch_stats();
    assert_eq!(frames_2, 2);
    assert_eq!(peak_2, peak_1);
    assert!(dl2.get_commands().len() > 20);
    let audio_bus: Rc<RefCell<AudioBus>> = Rc::new(RefCell::new(AudioBus::default()));
    let state_sig: Signal<AiDynamicStateMap> = Signal::new(AiDynamicStateMap::new());
    let runtime: AiDynamicRuntime = AiDynamicRuntime::create(
        state_sig,
        Rc::new(AiDynamicStateMap::new()),
        Rc::new(BTreeMap::new()),
        Rc::clone(&audio_bus),
        None,
        tokens,
    );
    let tone_ops: Vec<AiDynamicOp> = vec![AiDynamicOp::PlayTone {
        freq_hz: 660.0,
        duration_ms: 80,
        wave: "triangle".to_string(),
        volume: 0.75,
    }];
    runtime.execute_ops(&tone_ops, &AiDynamicEvalScope::default());
    let queued_tones: Vec<ToneCommand> = audio_bus.borrow_mut().drain_tones();
    assert_eq!(queued_tones.len(), 1);
    assert_eq!(queued_tones[0].get_wave(), ToneWave::Triangle);
    let spec_240: AiDynamicSpec = AiDynamicSpec::parse(
        r##"{
            "version": 2,
            "title": "240Hz Arena",
            "initial_state": { "ticks": 0 },
            "handlers": {
                "step": [{ "op": "run_script", "code": "state.ticks = state.ticks + 1;" }]
            },
            "root": {
                "type": "column",
                "children": [
                    {
                        "type": "canvas2d",
                        "width": 320,
                        "height": 180,
                        "tick_ms": 4,
                        "on_tick_handler": "step",
                        "interactive_controls": true
                    },
                    {
                        "type": "viewport3d",
                        "title": "PBR Stage",
                        "height": 180,
                        "tick_ms": 4,
                        "on_tick_handler": "step"
                    }
                ]
            }
        }"##,
    )
    .expect("parse 240hz spec");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(640, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || EuvAiDynamicUi::from_spec(spec_240.clone(), tokens).render());
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() > 6);
}

#[test]
fn round5_sandbox_policy_heap_budget_telemetry_hud_and_fault_cards() {
    AiDynamicSpec::reset_telemetry();
    let empty_snap: AiDynamicTelemetrySnapshot = AiDynamicSpec::telemetry_snapshot();
    assert_eq!(empty_snap.get_total_executions(), 0);
    assert_eq!(empty_snap.get_total_faults(), 0);
    assert_eq!(empty_snap.get_policy_denials(), 0);
    let empty_state: BTreeMap<String, Value> = BTreeMap::new();
    let empty_ev: BTreeMap<String, Value> = BTreeMap::new();
    let strict_err: AiScriptDiagnostic = AiDynamicScriptVm::execute_with_policy(
        "state.x = 1;",
        &empty_state,
        &empty_ev,
        (320.0, 200.0),
        AiDynamicSandboxPolicy::strict(),
    )
    .expect_err("strict policy must deny script execution");
    assert_eq!(strict_err.get_code(), "E_SANDBOX_POLICY");
    let compiled_simple: CompiledDynamicScript =
        AiDynamicScriptVm::compile("state.x = 1;").expect("compile");
    assert!(
        AiDynamicScriptVm::execute_compiled_with_policy(
            &compiled_simple,
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            AiDynamicSandboxPolicy::strict(),
        )
        .is_err()
    );
    let mut no_audio: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = no_audio.set_allow_audio(false);
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "play_sound(\"click\");",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            no_audio,
        )
        .expect_err("audio denied")
        .get_code(),
        "E_SANDBOX_POLICY"
    );
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "play_tone(440, 80, \"sine\", 0.5);",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            no_audio,
        )
        .expect_err("tone denied")
        .get_code(),
        "E_SANDBOX_POLICY"
    );
    let mut no_wv: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = no_wv.set_allow_webview(false);
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "open_webview(\"https://example.com\", \"Ex\");",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            no_wv,
        )
        .expect_err("open webview denied")
        .get_code(),
        "E_SANDBOX_POLICY"
    );
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "close_webview();",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            no_wv,
        )
        .expect_err("close webview denied")
        .get_code(),
        "E_SANDBOX_POLICY"
    );
    let mut no_host: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = no_host.set_allow_host_actions(false);
    for host_code in [
        "copy_text(\"abc\");",
        "emit_action(\"run\", 1);",
        "send_prompt(\"hello\");",
    ] {
        assert_eq!(
            AiDynamicScriptVm::execute_with_policy(
                host_code,
                &empty_state,
                &empty_ev,
                (320.0, 200.0),
                no_host,
            )
            .expect_err("host action denied")
            .get_code(),
            "E_SANDBOX_POLICY"
        );
    }
    let mut no_bus: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = no_bus.set_allow_event_bus(false);
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "bus_emit(\"topic\", 1);",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            no_bus,
        )
        .expect_err("bus denied")
        .get_code(),
        "E_SANDBOX_POLICY"
    );
    let mut tiny_heap: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = tiny_heap.set_max_heap_bytes(96);
    let mem_err: AiScriptDiagnostic = AiDynamicScriptVm::execute_with_policy(
        "try { let arr = [1, 2, 3, 4, 5, 6]; let obj = { a: \"long_payload_value\", b: arr }; state.v = obj; } catch (e) { state.caught = true; }",
        &empty_state,
        &empty_ev,
        (320.0, 200.0),
        tiny_heap,
    )
    .expect_err("heap quota must not be catchable");
    assert_eq!(mem_err.get_code(), "E_SCRIPT_MEMORY");
    let mut tiny_budget: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = tiny_budget
        .set_max_frame_budget_us(1)
        .set_max_script_steps(200_000);
    let budget_err: AiScriptDiagnostic = AiDynamicScriptVm::execute_with_policy(
        "let s = 0; for i in 0..4000 { s = s + i; } state.s = s;",
        &empty_state,
        &empty_ev,
        (320.0, 200.0),
        tiny_budget,
    )
    .expect_err("frame budget watchdog must halt slow loop");
    assert_eq!(budget_err.get_code(), "E_SCRIPT_BUDGET");
    let mut tiny_steps: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = tiny_steps
        .set_max_script_steps(20)
        .set_max_frame_budget_us(0);
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "let x = 0; for i in 0..100 { x = x + 1; }",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            tiny_steps,
        )
        .expect_err("step cap")
        .get_code(),
        "E_SCRIPT_FUEL"
    );
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "let bad = @;",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            AiDynamicSandboxPolicy::default(),
        )
        .expect_err("syntax error")
        .get_code(),
        "E_SCRIPT_SYNTAX"
    );
    assert_eq!(
        AiDynamicScriptVm::execute_with_policy(
            "throw \"boom\";",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            AiDynamicSandboxPolicy::default(),
        )
        .expect_err("uncaught throw")
        .get_code(),
        "E_SCRIPT_THROW"
    );
    for idx in 0..70_u32 {
        let ok: AiScriptExecResult = AiDynamicScriptVm::execute_with_policy(
            "let a = [1, 2]; state.n = 1;",
            &empty_state,
            &empty_ev,
            (320.0, 200.0),
            AiDynamicSandboxPolicy::default(),
        )
        .expect("ok telemetry fill");
        assert!(ok.get_heap_bytes() > 0 || idx == 0);
    }
    let full_snap: AiDynamicTelemetrySnapshot = AiDynamicSpec::telemetry_snapshot();
    assert!(full_snap.get_total_executions() >= 70);
    assert!(full_snap.get_total_faults() >= 10);
    assert!(full_snap.get_policy_denials() >= 8);
    assert_eq!(full_snap.get_recent().len(), AI_DYNAMIC_TELEMETRY_CAPACITY);
    let mut handlers: BTreeMap<String, Vec<AiDynamicOp>> = BTreeMap::new();
    let _: Option<Vec<AiDynamicOp>> = handlers.insert(
        "bus_h".to_string(),
        vec![AiDynamicOp::EmitBus {
            topic: "t".to_string(),
            payload_expr: "1".to_string(),
        }],
    );
    assert!(
        find_ai_dynamic_policy_violation(
            &[AiDynamicOp::RunScript {
                code: "state.a = 1;".to_string(),
            }],
            &handlers,
            AiDynamicSandboxPolicy::strict(),
            AI_DYNAMIC_OP_CLASSIFY_MAX_DEPTH,
        )
        .is_none()
    );
    assert!(
        find_ai_dynamic_policy_violation(
            &[AiDynamicOp::PlaySound {
                cue: "click".to_string(),
                volume: 0.5,
                pan: 0.0,
                pitch: 1.0,
            }],
            &handlers,
            no_audio,
            0,
        )
        .is_some()
    );
    assert!(
        find_ai_dynamic_policy_violation(
            &[AiDynamicOp::OpenWebView {
                url_expr: "https://example.com".to_string(),
                title_expr: String::new(),
            }],
            &handlers,
            no_wv,
            0,
        )
        .is_some()
    );
    assert!(
        find_ai_dynamic_policy_violation(
            &[AiDynamicOp::CopyText {
                text_expr: "x".to_string(),
            }],
            &handlers,
            no_host,
            0,
        )
        .is_some()
    );
    assert!(
        find_ai_dynamic_policy_violation(
            &[AiDynamicOp::If {
                condition_expr: "true".to_string(),
                then_ops: vec![AiDynamicOp::EmitBus {
                    topic: "a".to_string(),
                    payload_expr: "1".to_string(),
                }],
                else_ops: Vec::new(),
            }],
            &handlers,
            no_bus,
            0,
        )
        .is_some()
    );
    assert!(
        find_ai_dynamic_policy_violation(
            &[AiDynamicOp::If {
                condition_expr: "false".to_string(),
                then_ops: Vec::new(),
                else_ops: vec![AiDynamicOp::CallHandler {
                    handler_id: "bus_h".to_string(),
                    args: BTreeMap::new(),
                }],
            }],
            &handlers,
            no_bus,
            0,
        )
        .is_some()
    );
    assert!(
        find_ai_dynamic_policy_violation(
            &[AiDynamicOp::While {
                condition_expr: "false".to_string(),
                max_iterations: 1,
                ops: vec![AiDynamicOp::EmitBus {
                    topic: "b".to_string(),
                    payload_expr: "1".to_string(),
                }],
            }],
            &handlers,
            no_bus,
            0,
        )
        .is_some()
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let spec_strict: AiDynamicSpec = AiDynamicSpec::parse(
        r##"{
            "version": 2,
            "title": "Strict HUD Demo",
            "initial_state": { "x": 0 },
            "on_mount": [{ "op": "run_script", "code": "state.x = 99;" }],
            "root": { "type": "text", "text": "x={{x}}" }
        }"##,
    )
    .expect("parse strict spec");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(720, 480).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let spec_clone: AiDynamicSpec = spec_strict.clone();
    let _: NodeId = app.mount(move || {
        EuvAiDynamicUi::from_spec(spec_clone.clone(), tokens)
            .sandbox_policy(AiDynamicSandboxPolicy::strict())
            .show_telemetry_hud(true)
            .render()
    });
    let strict_frame: FrameStats = app.step_frame().unwrap();
    assert!(strict_frame.get_layout_nodes() > 6);
    AiDynamicSpec::reset_telemetry();
    let spec_sig: Signal<Option<AiDynamicSpec>> = Signal::new(Some(spec_strict));
    let _: NodeId = app.mount(move || {
        EuvAiDynamicUi::from_spec_signal(spec_sig, tokens)
            .sandbox_policy(tiny_heap)
            .show_telemetry_hud(true)
            .render()
    });
    let hud_frame: FrameStats = app.step_frame().unwrap();
    assert!(hud_frame.get_layout_nodes() > 6);
    let quota_diag: AiScriptDiagnostic = AiScriptDiagnostic::new(
        "E_SCRIPT_MEMORY".to_string(),
        "quota reached".to_string(),
        0,
        0,
        String::new(),
    );
    let _: NodeId = app.mount(move || render_ai_dynamic_diagnostic_card(&quota_diag, tokens, None));
    let quota_frame: FrameStats = app.step_frame().unwrap();
    assert!(quota_frame.get_layout_nodes() >= 3);
}

#[test]
fn round6_dynamic_ui_grid_templates_spans_sticky_baseline_and_spring_presets() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let spec: AiDynamicSpec = AiDynamicSpec::parse(
        r##"{
            "version": 2,
            "title": "Editorial Layout v2",
            "root": {
                "type": "scroll",
                "max_height": 260,
                "children": [
                    {
                        "type": "box",
                        "style": {
                            "position": "sticky",
                            "top": 4,
                            "padding": 8,
                            "background": "surface",
                            "spring_preset": "snappy"
                        },
                        "children": [
                            {
                                "type": "row",
                                "align": "baseline",
                                "gap": 8,
                                "children": [
                                    { "type": "heading", "text": "Sticky Title", "level": 2 },
                                    { "type": "text", "text": "aligned caption", "style": "muted" }
                                ]
                            }
                        ]
                    },
                    {
                        "type": "grid",
                        "columns": 3,
                        "template": "180px 1fr 2fr",
                        "gap": 10,
                        "children": [
                            {
                                "type": "box",
                                "style": {
                                    "padding": 10,
                                    "spring_preset": "gentle",
                                    "align": "baseline"
                                },
                                "children": [{ "type": "text", "text": "Sidebar" }]
                            },
                            {
                                "type": "box",
                                "style": {
                                    "col_span": 2,
                                    "padding": 10,
                                    "spring_preset": "bouncy",
                                    "grid_template": "1fr 1fr"
                                },
                                "children": [
                                    { "type": "text", "text": "Primary A" },
                                    { "type": "text", "text": "Primary B" }
                                ]
                            }
                        ]
                    }
                ]
            }
        }"##,
    )
    .expect("parse round6 dynamic spec");
    assert_eq!(
        map_ai_dynamic_align(AiDynamicAlign::Baseline),
        AlignItems::Baseline
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1120, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let spec_mount: AiDynamicSpec = spec.clone();
    let _: NodeId =
        app.mount(move || EuvAiDynamicUi::from_spec(spec_mount.clone(), tokens).render());
    let expanded_frame: FrameStats = app.step_frame().unwrap();
    assert!(expanded_frame.get_layout_nodes() >= 10);
    let spec_sig: Signal<Option<AiDynamicSpec>> = Signal::new(Some(spec));
    let _: NodeId = app.mount(move || EuvAiDynamicUi::from_spec_signal(spec_sig, tokens).render());
    let sig_frame: FrameStats = app.step_frame().unwrap();
    assert!(sig_frame.get_layout_nodes() >= 10);
}

#[test]
fn round7_dynamic_canvas_radial_conic_and_dashed_line_builtins() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let spec: AiDynamicSpec = AiDynamicSpec::parse(
        r##"{
            "title": "Round 7 Canvas Parity",
            "root": {
                "type": "column",
                "gap": 8,
                "children": [
                    {
                        "type": "canvas2d",
                        "width": 320,
                        "height": 180,
                        "commands": [
                            {
                                "op": "radial_gradient_rect",
                                "x": 8,
                                "y": 8,
                                "w": 64,
                                "h": 64,
                                "inner_color": "#ffdd33",
                                "outer_color": "#2244dd"
                            },
                            {
                                "op": "conic_gradient_rect",
                                "x": 84,
                                "y": 8,
                                "w": 64,
                                "h": 64,
                                "color_start": "#ff3366",
                                "color_end": "#33ddaa"
                            },
                            {
                                "op": "dashed_line",
                                "x1": 8,
                                "y1": 88,
                                "x2": 180,
                                "y2": 88,
                                "color": "#ffffff"
                            }
                        ],
                        "draw_script": "radial_gradient(160, 8, 60, 60, '#ffffff', '#112233', 0.5, 0.5, 0.5, 8); conic_gradient(230, 8, 60, 60, '#ff8800', '#0088ff', 45, 0.5, 0.5, 8); dashed_line(8, 120, 280, 120, '#aabbcc', 2, 10, 5, 2);"
                    }
                ]
            }
        }"##,
    )
    .expect("parse round7 dynamic canvas spec");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 260).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || EuvAiDynamicUi::from_spec(spec.clone(), tokens).render());
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() >= 2);
    let cmds: &[DrawCommand] = app
        .render_guest_display_list(Size::new(400.0, 260.0), 1.0)
        .get_commands();
    let radial_cnt: usize = cmds
        .iter()
        .filter(|c: &&DrawCommand| matches!(c, DrawCommand::RadialGradientRect { .. }))
        .count();
    let conic_cnt: usize = cmds
        .iter()
        .filter(|c: &&DrawCommand| matches!(c, DrawCommand::ConicGradientRect { .. }))
        .count();
    let dashed_cnt: usize = cmds
        .iter()
        .filter(|c: &&DrawCommand| matches!(c, DrawCommand::DashedLine { .. }))
        .count();
    assert!(radial_cnt >= 2);
    assert!(conic_cnt >= 2);
    assert!(dashed_cnt >= 2);
}

#[test]
fn round8_permission_prompt_ui_and_dynamic_host_service_ops() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let perm_names: [(&str, SystemPermission); 15] = [
        ("camera", SystemPermission::Camera),
        ("microphone", SystemPermission::Microphone),
        ("location", SystemPermission::LocationWhenInUse),
        ("location_always", SystemPermission::LocationAlways),
        ("notifications", SystemPermission::Notifications),
        ("photos", SystemPermission::Photos),
        ("contacts", SystemPermission::Contacts),
        ("calendar", SystemPermission::Calendar),
        ("bluetooth", SystemPermission::Bluetooth),
        ("biometrics", SystemPermission::Biometrics),
        ("files", SystemPermission::FileStorage),
        ("clipboard", SystemPermission::ClipboardRead),
        ("motion", SystemPermission::MotionSensors),
        ("local_network", SystemPermission::LocalNetwork),
        ("unknown_perm", SystemPermission::Notifications),
    ];
    for (raw, expected) in perm_names {
        let parsed: SystemPermission = EuvPermissionPrompt::parse_permission(raw);
        assert_eq!(parsed, expected);
        assert!(!EuvPermissionPrompt::default_title(parsed).is_empty());
    }
    let status_names: [(&str, PermissionStatus); 6] = [
        ("granted", PermissionStatus::Granted),
        ("denied", PermissionStatus::Denied),
        ("restricted", PermissionStatus::Restricted),
        ("limited", PermissionStatus::Limited),
        ("unsupported", PermissionStatus::Unsupported),
        ("pending", PermissionStatus::NotDetermined),
    ];
    for (raw, expected) in status_names {
        let parsed: PermissionStatus = EuvPermissionPrompt::parse_status(raw);
        assert_eq!(parsed, expected);
        let (lbl, _tone): (&'static str, EuvTone) = EuvPermissionPrompt::status_badge_spec(parsed);
        assert!(!lbl.is_empty());
    }
    let spec: AiDynamicSpec = AiDynamicSpec::parse(
        r##"{
            "title": "Round 8 Permissions & Services",
            "state": { "perm_status": "pending", "approved": false },
            "root": {
                "type": "column",
                "gap": 10,
                "children": [
                    {
                        "type": "permission_prompt",
                        "permission": "camera",
                        "title": "Allow Camera",
                        "rationale": "Scan QR codes and capture photos",
                        "status_expr": "{{perm_status}}",
                        "allow_label": "Grant Camera",
                        "deny_label": "Skip",
                        "on_allow": [
                            { "op": "set_state", "key": "approved", "value": true },
                            { "op": "send_notification", "title_expr": "Camera Ready", "body_expr": "Scanner active" },
                            { "op": "haptic", "style": "success" },
                            { "op": "request_permission", "permission": "camera", "rationale": "QR scanning" }
                        ],
                        "on_deny": [
                            { "op": "send_notification", "title_expr": "Skipped", "body_expr": "Manual entry enabled" },
                            { "op": "haptic", "style": "selection" },
                            { "op": "request_permission", "permission": "notifications", "rationale": "Alerts" }
                        ]
                    }
                ]
            }
        }"##,
    )
    .expect("parse round8 permission prompt spec");
    let readonly_ops: Vec<AiDynamicOp> = vec![
        AiDynamicOp::SendNotification {
            title_expr: "Hello".to_string(),
            body_expr: "World".to_string(),
        },
        AiDynamicOp::Haptic {
            style: "light".to_string(),
        },
        AiDynamicOp::RequestPermission {
            permission: "microphone".to_string(),
            rationale: "Voice input".to_string(),
        },
    ];
    let mut ro_state: AiDynamicStateMap = AiDynamicStateMap::new();
    let initial_state: AiDynamicStateMap = AiDynamicStateMap::new();
    let handlers: BTreeMap<String, Vec<AiDynamicOp>> = BTreeMap::new();
    let scope: AiDynamicEvalScope = AiDynamicEvalScope::default();
    let event_map: BTreeMap<String, Value> = BTreeMap::new();
    let (_changed_ro, _ro_toast, ro_events, _ro_diag): AiDynamicTrackedExecOutcome =
        execute_ai_dynamic_ops_tracked_with_policy(
            &readonly_ops,
            &mut ro_state,
            &initial_state,
            &handlers,
            &scope,
            &event_map,
            ((800.0, 600.0), AiDynamicSandboxPolicy::default()),
        );
    assert_eq!(ro_events.len(), 3);
    assert!(matches!(
        &ro_events[0],
        AiDynamicHostEvent::SendNotification { title, .. } if title == "Hello"
    ));
    assert!(matches!(&ro_events[1], AiDynamicHostEvent::Haptic { style } if style == "light"));
    assert!(matches!(
        &ro_events[2],
        AiDynamicHostEvent::RequestPermission { permission, .. } if permission == "microphone"
    ));
    let mut strict_policy: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = strict_policy.set_allow_host_actions(false);
    let (_ch_s, strict_toast, strict_events, strict_diag): AiDynamicTrackedExecOutcome =
        execute_ai_dynamic_ops_tracked_with_policy(
            &readonly_ops,
            &mut ro_state,
            &initial_state,
            &handlers,
            &scope,
            &event_map,
            ((800.0, 600.0), strict_policy),
        );
    assert!(strict_events.is_empty());
    assert!(strict_toast.is_some());
    assert!(strict_diag.is_some());
    let host_events: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let host_events_cb: Rc<RefCell<Vec<AiDynamicHostEvent>>> = Rc::clone(&host_events);
    let direct_allow: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let direct_deny: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let direct_allow_cb: Rc<Cell<bool>> = Rc::clone(&direct_allow);
    let direct_deny_cb: Rc<Cell<bool>> = Rc::clone(&direct_deny);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 360).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(move || {
        let dyn_node: NodeId = EuvAiDynamicUi::from_spec(spec.clone(), tokens)
            .on_host_event(move |ev: AiDynamicHostEvent| {
                host_events_cb.borrow_mut().push(ev);
            })
            .render();
        let direct_node: NodeId = EuvPermissionPrompt::new(
            SystemPermission::Bluetooth,
            "Pair devices".to_string(),
            tokens,
        )
        .on_allow(move |_: &Event| direct_allow_cb.set(true))
        .on_deny(move |_: &Event| direct_deny_cb.set(true))
        .render();
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let col: NodeId = tree.create_view(Style::default());
                tree.append_child(col, dyn_node);
                tree.append_child(col, direct_node);
                col
            },
            NodeId::default(),
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
    let grant_btn: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Grant Camera"),
            None,
        )
        .unwrap();
    assert!(fire_dynamic_click(&app, grant_btn));
    let skip_btn: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Skip"),
            None,
        )
        .unwrap();
    assert!(fire_dynamic_click(&app, skip_btn));
    let allow_btn: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Allow"),
            None,
        )
        .unwrap();
    assert!(fire_dynamic_click(&app, allow_btn));
    let deny_btn: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| find_clickable_by_text(tree, root_id, "Not Now"),
            None,
        )
        .unwrap();
    assert!(fire_dynamic_click(&app, deny_btn));
    assert!(direct_allow.get());
    assert!(direct_deny.get());
    assert_eq!(host_events.borrow().len(), 6);
}

#[test]
fn round9_a11y_high_contrast_theme_and_dynamic_rtl_i18n_parity() {
    let base_dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let base_light: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let prefs: A11yPreferences = A11yPreferences::new(true, true, true, 1.5);
    let hc_dark: ThemeTokens = base_dark.with_a11y_preferences(&prefs);
    let hc_light: ThemeTokens = base_light.with_a11y_preferences(&prefs);
    assert!(hc_dark.get_geometry().get_border_width() >= 1.5);
    assert!(hc_dark.get_geometry().get_ring_width() >= 2.5);
    assert!(hc_dark.get_geometry().get_font_body() > base_dark.get_geometry().get_font_body());
    assert!(
        ThemeTokens::contrast_ratio(
            hc_dark.get_palette().get_foreground(),
            hc_dark.get_palette().get_background()
        ) >= CONTRAST_MIN_AAA
    );
    assert!(
        ThemeTokens::contrast_ratio(
            hc_light.get_palette().get_foreground(),
            hc_light.get_palette().get_background()
        ) >= CONTRAST_MIN_AAA
    );
    assert_eq!(parse_ai_dynamic_direction("rtl"), LayoutDirection::Rtl);
    assert_eq!(parse_ai_dynamic_direction("ltr"), LayoutDirection::Ltr);
    assert_eq!(parse_ai_dynamic_direction("ar-EG"), LayoutDirection::Rtl);
    assert_eq!(parse_ai_dynamic_direction("ja-JP"), LayoutDirection::Ltr);
    let spec: AiDynamicSpec = AiDynamicSpec::parse(
        r##"{
            "title": "Round 9 RTL & i18n",
            "state": { "out_rtl": false, "out_plural": "", "out_num": "", "out_cur": "" },
            "on_mount": [
                {
                    "op": "run_script",
                    "code": "state.out_rtl = is_rtl('ar-SA'); state.out_plural = plural_category('ar', 2) + ':' + plural_category('ru', 3) + ':' + plural_category('ar', 0) + ':' + plural_category('ar', 25) + ':' + plural_category('en', 1) + ':' + plural_category('zh', 5); state.out_num = format_number('de-DE', 1234.5, 2); state.out_cur = format_currency('en-US', 49.9, 'USD');"
                }
            ],
            "root": {
                "type": "column",
                "children": [
                    {
                        "type": "row",
                        "dir": "rtl",
                        "gap": 8,
                        "children": [
                            { "type": "text", "text": "FirstRTL" },
                            { "type": "text", "text": "SecondRTL" }
                        ]
                    },
                    {
                        "type": "grid",
                        "columns": 2,
                        "dir": "ar-SA",
                        "gap": 8,
                        "children": [
                            { "type": "text", "text": "GridFirst" },
                            { "type": "text", "text": "GridSecond" }
                        ]
                    }
                ]
            }
        }"##,
    )
    .expect("parse round9 rtl i18n spec");
    let mut state: AiDynamicStateMap = spec.get_initial_state().clone();
    let initial: AiDynamicStateMap = state.clone();
    let handlers: BTreeMap<String, Vec<AiDynamicOp>> = BTreeMap::new();
    let scope: AiDynamicEvalScope = AiDynamicEvalScope::default();
    let event_map: BTreeMap<String, Value> = BTreeMap::new();
    let (_mutated, _toast, _evs, diag): AiDynamicTrackedExecOutcome =
        execute_ai_dynamic_ops_tracked_with_policy(
            spec.get_on_mount(),
            &mut state,
            &initial,
            &handlers,
            &scope,
            &event_map,
            ((800.0, 600.0), AiDynamicSandboxPolicy::default()),
        );
    assert!(diag.is_none());
    assert_eq!(state.get("out_rtl"), Some(&Value::Bool(true)));
    assert_eq!(
        state.get("out_plural"),
        Some(&Value::String("two:few:zero:many:one:other".to_string()))
    );
    assert_eq!(
        state.get("out_num"),
        Some(&Value::String("1.234,50".to_string()))
    );
    assert_eq!(
        state.get("out_cur"),
        Some(&Value::String("$49.90".to_string()))
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(420, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || EuvAiDynamicUi::from_spec(spec.clone(), hc_dark).render());
    let stats: FrameStats = app.step_frame().unwrap();
    assert!(stats.get_layout_nodes() >= 5);
}

#[test]
fn ai_dynamic_canvas2d_and_viewport3d_fullscreen_escape_and_external_exit() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::clear();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let src: &str = r##"
title = "FullscreenScenes"
c2d = Canvas2d(240, 140, { background: "#111827", controls: true, allow_fullscreen: true })
s3d = Viewport3d("Scene3D", { shape: "cube", accent: "#38bdf8", height: 140, allow_fullscreen: true })
root = Column([c2d, s3d])
"##;
    let spec: AiDynamicSpec = AiDynamicSpec::parse(src).expect("parse fullscreen scenes spec");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(800, 600).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("scene fs app");
    let _: NodeId = app.mount(move || EuvAiDynamicUi::from_spec(spec.clone(), tokens).render());
    let _: FrameStats = app.step_frame().expect("scene init frame");

    fn find_btn_center_ord(app: &App, label: &str, ord: usize) -> Option<Point> {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut seen: usize = 0;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|p: &A11yProps| {
                        p.get_role() == A11yRole::Button && p.get_label().as_str() == label
                    }) {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        if let Some(bounds) = tree.node_screen_bounds(nid)
                            && bounds.get_width() > 2.0
                            && bounds.get_height() > 2.0
                        {
                            if seen == ord {
                                return Some(Point::new(
                                    bounds.get_x() + bounds.get_width() * 0.5,
                                    bounds.get_y() + bounds.get_height() * 0.5,
                                ));
                            }
                            seen += 1;
                        }
                    }
                }
                None
            },
            None,
        )
    }

    fn click_scene_pt(app: &mut App, pt: Point) {
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(pt.get_x(), pt.get_y()),
        ));
        let _: FrameStats = app.step_frame().expect("move frame");
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(pt.get_x(), pt.get_y()),
        ));
        let _: FrameStats = app.step_frame().expect("down frame");
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(pt.get_x(), pt.get_y()),
        ));
        let _: FrameStats = app.step_frame().expect("up frame");
    }

    let wid: WindowId = app.get_window_state().get_id();
    let canvases: Vec<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<NodeId> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if node.get_alive() && matches!(node.get_kind(), NodeKind::Canvas(_)) {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if let Some(r) = tree.node_screen_bounds(nid)
                        && r.get_width() >= 100.0
                    {
                        out.push(nid);
                    }
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(canvases.len() >= 2);
    let c2d_node: NodeId = canvases[0];
    let s3d_node: NodeId = canvases[1];

    let c2d_enter: Point =
        find_btn_center_ord(&app, FULLSCREEN_BTN_ENTER_LABEL, 0).expect("c2d enter");
    click_scene_pt(&mut app, c2d_enter);
    assert!(is_fullscreen_active());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("root esc frame");
    assert!(!is_fullscreen_active());

    click_scene_pt(&mut app, c2d_enter);
    assert!(is_fullscreen_active());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.update_focus(Some(c2d_node));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("canvas2d esc frame");
    assert!(!is_fullscreen_active());

    click_scene_pt(&mut app, c2d_enter);
    assert!(is_fullscreen_active());
    EuvFullscreenContext::exit();
    let _: FrameStats = app.step_frame().expect("c2d ext exit frame");
    assert!(!is_fullscreen_active());

    let s3d_enter: Point =
        find_btn_center_ord(&app, FULLSCREEN_BTN_ENTER_LABEL, 1).expect("s3d enter");
    click_scene_pt(&mut app, s3d_enter);
    assert!(is_fullscreen_active());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("s3d root esc frame");
    assert!(!is_fullscreen_active());

    click_scene_pt(&mut app, s3d_enter);
    assert!(is_fullscreen_active());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.update_focus(Some(s3d_node));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("s3d canvas esc frame");
    assert!(!is_fullscreen_active());

    click_scene_pt(&mut app, s3d_enter);
    assert!(is_fullscreen_active());
    EuvFullscreenContext::exit();
    let _: FrameStats = app.step_frame().expect("s3d ext exit frame");
    assert!(!is_fullscreen_active());

    reset_fullscreen_state();
    EuvOverlayStack::clear();
    ReactiveRuntime::reset();
}

#[test]
fn ai_dynamic_vm_readonly_execution_skips_state_clone() {
    let mut state: BTreeMap<String, Value> = BTreeMap::new();
    for i in 0..128_u32 {
        let _: Option<Value> = state.insert(format!("k_{i}"), Value::from(i));
    }
    let event: BTreeMap<String, Value> = BTreeMap::new();
    let ro_compiled: CompiledDynamicScript =
        AiDynamicScriptVm::compile("let total = state.k_1 + state.k_2; return total;")
            .expect("compile readonly");
    let ro_res: AiScriptExecResult =
        AiDynamicScriptVm::execute_compiled(&ro_compiled, &state, &event, (320.0, 200.0))
            .expect("execute readonly");
    assert!(!ro_res.get_state_changed());
    assert!(ro_res.mutated_state().is_none());
    assert_eq!(ro_res.resolved_state(&state), &state);
    assert_eq!(ro_res.return_value(), Some(&Value::from(3)));
    let mut_compiled: CompiledDynamicScript =
        AiDynamicScriptVm::compile("state.k_0 = 777; return state.k_0;").expect("compile mutating");
    let mut_res: AiScriptExecResult =
        AiDynamicScriptVm::execute_compiled(&mut_compiled, &state, &event, (320.0, 200.0))
            .expect("execute mutating");
    assert!(mut_res.get_state_changed());
    assert!(mut_res.mutated_state().is_some());
    assert_eq!(
        mut_res.resolved_state(&state).get("k_0"),
        Some(&Value::from(777))
    );
}

#[test]
fn ai_dynamic_http_fetch_op_supports_get_post_errors_and_sandbox_policy() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let server_handle: JoinHandle<()> = spawn(move || {
        for _ in 0..3 {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut req_buf: [u8; 4096] = [0u8; 4096];
                let n: usize = stream.read(&mut req_buf).unwrap_or(0);
                let req_str: String = String::from_utf8_lossy(&req_buf[..n]).into_owned();
                let resp: String = if req_str.starts_with("GET /json ") {
                    let body: &str = r#"{"ok":true,"count":42}"#;
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                } else if req_str.starts_with("POST /echo ") {
                    let body_part: &str = req_str.split("\r\n\r\n").nth(1).unwrap_or("");
                    let body: String = format!("echo:{body_part}");
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                } else {
                    let body: &str = "not found";
                    format!(
                        "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    )
                };
                let _: Result<(), io::Error> = stream.write_all(resp.as_bytes());
                let _: Result<(), io::Error> = stream.flush();
            }
        }
    });
    let json_url: String = format!("http://{addr}/json");
    let post_url: String = format!("http://{addr}/echo");
    let err_url: String = format!("http://{addr}/missing");
    let spec_json: String = format!(
        r##"{{
            "version": 2,
            "initial_state": {{
                "payload": null,
                "post_out": "",
                "err": "",
                "loading": false
            }},
            "on_mount": [
                {{
                    "op": "http_fetch",
                    "url_expr": "{json_url}",
                    "method": "GET",
                    "target_key": "payload",
                    "error_key": "err",
                    "loading_key": "loading"
                }},
                {{
                    "op": "http_fetch",
                    "url_expr": "{post_url}",
                    "method": "POST",
                    "body_expr": "'hello-euv'",
                    "target_key": "post_out",
                    "error_key": "err"
                }},
                {{
                    "op": "http_fetch",
                    "url_expr": "{err_url}",
                    "method": "GET",
                    "target_key": "unused",
                    "error_key": "missing_err"
                }}
            ],
            "root": {{ "type": "text", "text": "fetch-host" }}
        }}"##
    );
    let spec: AiDynamicSpec = parse_ai_dynamic_spec(&spec_json).expect("parse http_fetch spec");
    let mut strict_policy: AiDynamicSandboxPolicy = AiDynamicSandboxPolicy::default();
    let _: &mut AiDynamicSandboxPolicy = strict_policy.set_allow_host_actions(false);
    let mut blocked_state: AiDynamicStateMap = spec.get_initial_state().clone();
    let (_, _, blocked_evs, blocked_diag): AiDynamicTrackedExecOutcome =
        execute_ai_dynamic_ops_tracked_with_policy(
            spec.get_on_mount(),
            &mut blocked_state,
            spec.get_initial_state(),
            spec.get_handlers(),
            &AiDynamicEvalScope::default(),
            &BTreeMap::new(),
            ((800.0, 600.0), strict_policy),
        );
    assert!(blocked_evs.is_empty());
    assert!(blocked_diag.is_some());
    let bad_url_spec: AiDynamicSpec = parse_ai_dynamic_spec(
        r##"{
            "version": 2,
            "initial_state": { "bad_err": "" },
            "on_mount": [
                {
                    "op": "http_fetch",
                    "url_expr": "javascript:alert(1)",
                    "target_key": "x",
                    "error_key": "bad_err",
                    "loading_key": "loading"
                }
            ],
            "root": { "type": "text", "text": "bad" }
        }"##,
    )
    .expect("parse invalid url spec");
    let mut bad_state: AiDynamicStateMap = bad_url_spec.get_initial_state().clone();
    let (_, _, bad_evs, _): AiDynamicTrackedExecOutcome = execute_ai_dynamic_ops_tracked(
        bad_url_spec.get_on_mount(),
        &mut bad_state,
        bad_url_spec.get_initial_state(),
        bad_url_spec.get_handlers(),
        &AiDynamicEvalScope::default(),
        &BTreeMap::new(),
        (800.0, 600.0),
    );
    assert!(bad_evs.is_empty());
    assert!(
        !bad_state
            .get("bad_err")
            .and_then(Value::as_str)
            .unwrap_or("")
            .is_empty()
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    let shared_state: Signal<AiDynamicStateMap> = Signal::new(spec.get_initial_state().clone());
    let tokens: ThemeTokens = ThemeTokens::default();
    let _: NodeId = app.mount(move || {
        EuvAiDynamicUi::from_spec(spec.clone(), tokens)
            .state(shared_state)
            .render()
    });
    let deadline: Instant = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        let _: usize = app.get_context().drain_due_timeouts();
        let _: FrameStats = app.step_frame().expect("step frame");
        let cur: AiDynamicStateMap = shared_state.get_untracked();
        if cur.get("payload").is_some_and(Value::is_object)
            && cur
                .get("post_out")
                .and_then(Value::as_str)
                .is_some_and(|s: &str| !s.is_empty())
            && cur
                .get("missing_err")
                .and_then(Value::as_str)
                .is_some_and(|s: &str| s.contains("404"))
        {
            break;
        }
        sleep(Duration::from_millis(10));
    }
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let final_state: AiDynamicStateMap = shared_state.get_untracked();
    assert_eq!(
        final_state.get("payload"),
        Some(&json!({"ok": true, "count": 42}))
    );
    assert_eq!(
        final_state.get("post_out"),
        Some(&Value::String("echo:hello-euv".to_string()))
    );
    assert_eq!(
        final_state.get("missing_err"),
        Some(&Value::String("HTTP 404".to_string()))
    );
    assert_eq!(final_state.get("loading"), Some(&Value::Bool(false)));
}

#[test]
fn ai_dynamic_partitioned_tabs_and_collapsible_scale_beyond_single_partition_budget() {
    let make_texts: fn(usize, &str) -> Vec<AiDynamicNode> =
        |count: usize, prefix: &str| -> Vec<AiDynamicNode> {
            (0..count)
                .map(|i: usize| AiDynamicNode::Text {
                    text: format!("{prefix}-{i}"),
                    style: AiDynamicTextStyle::Body,
                    tone: AiDynamicTone::Neutral,
                })
                .collect()
        };
    let tabs_spec: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Multi-Tab".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Tabs {
            state_key: "tab".to_string(),
            tabs: vec![
                AiDynamicTabPane::new("Tab 0".to_string(), make_texts(200, "t0")),
                AiDynamicTabPane::new("Tab 1".to_string(), make_texts(200, "t1")),
                AiDynamicTabPane::new("Tab 2".to_string(), make_texts(200, "t2")),
                AiDynamicTabPane::new("Tab 3".to_string(), make_texts(200, "t3")),
            ],
        },
    );
    let tabs_raw: String = serde_json::to_string(&tabs_spec).expect("serialize tabs");
    let parsed_tabs: AiDynamicSpec =
        parse_ai_dynamic_spec(&tabs_raw).expect("4 tabs x 200 nodes should pass partitioned cap");
    assert!(matches!(parsed_tabs.get_root(), AiDynamicNode::Tabs { .. }));
    let oversized_single_tab: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Oversized Tab".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Tabs {
            state_key: String::new(),
            tabs: vec![AiDynamicTabPane::new(
                "Huge".to_string(),
                make_texts(AI_DYNAMIC_MAX_NODES + 2, "huge"),
            )],
        },
    );
    let oversized_tab_raw: String =
        serde_json::to_string(&oversized_single_tab).expect("serialize oversized tab");
    let single_tab_err: AiDynamicParseError =
        parse_ai_dynamic_spec(&oversized_tab_raw).expect_err("single tab > 512 must fail");
    assert!(matches!(
        single_tab_err,
        AiDynamicParseError::BudgetExceeded(_)
    ));
    let excessive_total_tabs: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Too Many Partitions".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Tabs {
            state_key: String::new(),
            tabs: (0..10_usize)
                .map(|t: usize| AiDynamicTabPane::new(format!("T{t}"), make_texts(450, "p")))
                .collect(),
        },
    );
    let excessive_total_raw: String =
        serde_json::to_string(&excessive_total_tabs).expect("serialize excessive total");
    let total_err: AiDynamicParseError =
        parse_ai_dynamic_spec(&excessive_total_raw).expect_err("total > 4096 must fail");
    assert!(matches!(total_err, AiDynamicParseError::BudgetExceeded(_)));
    let collapsible_spec: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        "Multi-Collapsible".to_string(),
        String::new(),
        AiDynamicStateMap::new(),
        AiDynamicNode::Column {
            gap: 8.0,
            padding: 0.0,
            align: AiDynamicAlign::Stretch,
            children: vec![
                AiDynamicNode::Collapsible {
                    title: "Sec A".to_string(),
                    default_open: false,
                    state_key: "sec_a".to_string(),
                    children: make_texts(200, "a"),
                },
                AiDynamicNode::Collapsible {
                    title: "Sec B".to_string(),
                    default_open: false,
                    state_key: "sec_b".to_string(),
                    children: make_texts(200, "b"),
                },
                AiDynamicNode::Collapsible {
                    title: "Sec C".to_string(),
                    default_open: false,
                    state_key: "sec_c".to_string(),
                    children: make_texts(200, "c"),
                },
            ],
        },
    );
    let col_raw: String = serde_json::to_string(&collapsible_spec).expect("serialize collapsibles");
    let parsed_col: AiDynamicSpec =
        parse_ai_dynamic_spec(&col_raw).expect("3 collapsibles x 200 nodes should pass");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 320).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    let tokens: ThemeTokens = ThemeTokens::default();
    let _: NodeId =
        app.mount(move || EuvAiDynamicUi::from_spec(parsed_col.clone(), tokens).render());
    let closed_stats: FrameStats = app.step_frame().expect("step closed frame");
    assert!(
        closed_stats.get_layout_nodes() < 120,
        "collapsed branches must mount lazily (got {} layout nodes)",
        closed_stats.get_layout_nodes()
    );
}

#[test]
fn ai_dynamic_vm_borrowed_chain_eval_covers_state_event_local_array_object_and_len_paths() {
    let mut initial_state: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = initial_state.insert(
        "nested".to_string(),
        json!({
            "items": [
                { "name": "alpha", "score": 12 },
                { "name": "beta", "score": 34 }
            ],
            "title": "hello",
            "meta": { "flag": true }
        }),
    );
    let mut event_map: AiDynamicStateMap = AiDynamicStateMap::new();
    let _: Option<Value> = event_map.insert(
        "payload".to_string(),
        json!({
            "tags": ["rust", "ui"],
            "label": "evt"
        }),
    );
    let script: &str = concat!(
        "let local_wrap = { arr: [{ label: \"ok\", n: 5 }], text: \"abcde\" };\n",
        "let s_item = state.nested.items[1].score;\n",
        "let s_dyn = state[\"nested\"].items[0][\"name\"];\n",
        "let s_arr_len = state.nested.items.len;\n",
        "let s_str_len = state.nested.title.length;\n",
        "let s_miss_root = state.missing_root.deep;\n",
        "let s_miss_field = state.nested.missing_field.sub;\n",
        "let s_neg_idx = state.nested.items[-1].name;\n",
        "let s_oob_idx = state.nested.items[9].name;\n",
        "let s_bad_field = state.nested.meta.flag.nope;\n",
        "let e_tag = event.payload.tags[0];\n",
        "let e_len = event.payload.tags.length;\n",
        "let e_str = event.payload.label.len;\n",
        "let e_miss = event.nope.x;\n",
        "let l_val = local_wrap.arr[0].n;\n",
        "let l_len = local_wrap.text.len;\n",
        "let u_chain = unknown_var.a.b;\n",
        "let sum = 0;\n",
        "for i in 0..3 {\n",
        "  let cur = state.nested.items[i % 2].score;\n",
        "  sum += cur;\n",
        "}\n",
        "state.out = {\n",
        "  s_item: s_item,\n",
        "  s_dyn: s_dyn,\n",
        "  s_arr_len: s_arr_len,\n",
        "  s_str_len: s_str_len,\n",
        "  s_miss_root: s_miss_root,\n",
        "  s_miss_field: s_miss_field,\n",
        "  s_neg_idx: s_neg_idx,\n",
        "  s_oob_idx: s_oob_idx,\n",
        "  s_bad_field: s_bad_field,\n",
        "  e_tag: e_tag,\n",
        "  e_len: e_len,\n",
        "  e_str: e_str,\n",
        "  e_miss: e_miss,\n",
        "  l_val: l_val,\n",
        "  l_len: l_len,\n",
        "  u_chain: u_chain,\n",
        "  sum: sum\n",
        "};\n",
    );
    let res: AiScriptExecResult =
        AiDynamicScriptVm::execute(script, &initial_state, &event_map, (320.0, 240.0))
            .expect("execute borrowed chain script");
    let out: &Value = res
        .resolved_state(&initial_state)
        .get("out")
        .expect("out summary");
    assert_eq!(out["s_item"], json!(34));
    assert_eq!(out["s_dyn"], json!("alpha"));
    assert_eq!(out["s_arr_len"], json!(2));
    assert_eq!(out["s_str_len"], json!(5));
    assert_eq!(out["s_miss_root"], Value::Null);
    assert_eq!(out["s_miss_field"], Value::Null);
    assert_eq!(out["s_neg_idx"], Value::Null);
    assert_eq!(out["s_oob_idx"], Value::Null);
    assert_eq!(out["s_bad_field"], Value::Null);
    assert_eq!(out["e_tag"], json!("rust"));
    assert_eq!(out["e_len"], json!(2));
    assert_eq!(out["e_str"], json!(3));
    assert_eq!(out["e_miss"], Value::Null);
    assert_eq!(out["l_val"], json!(5));
    assert_eq!(out["l_len"], json!(5));
    assert_eq!(out["u_chain"], Value::Null);
    assert_eq!(out["sum"], json!(58));
}
