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
    assert_eq!(node_enum.len(), 34);
    assert_eq!(op_enum.len(), 16);
    let contract: &str = AiDynamicSpec::prompt_contract();
    assert!(contract.contains("AiDynamicSpec v1"));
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
        let mut app: App = App::headless(cfg).expect("headless app");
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
    let mut app: App = App::headless(cfg).expect("headless app");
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
    let mut app: App = App::headless(cfg).expect("headless kitchen sink app");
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
    let mut app2: App = App::headless(cfg2).expect("headless err json app");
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
    assert_eq!(def_spec.get_version(), 1);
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
    assert_eq!(alias_spec.get_version(), 1);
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
    assert_eq!(tmpl_url_spec.get_version(), 1);
    ReactiveRuntime::reset();
}
