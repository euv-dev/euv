use super::*;

fn mount_test_app() -> (App, Signal<i32>, Signal<String>) {
    ReactiveRuntime::reset();
    let count: Signal<i32> = Signal::new(0);
    let typed: Signal<String> = Signal::new(String::new());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let c_click: Signal<i32> = count;
    let c_text: Signal<i32> = count;
    let t_in: Signal<String> = typed;
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let node_id: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Space::Padding(Edges::symmetric(8.0, 14.0))
            Paint::Background(Color::hex(0x18181B))
            Paint::Radius(Length::Number(6.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let btn_lbl: NodeId = ctx.text(
            "Increment Counter".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(node_id, btn_lbl);
        ctx.set_a11y(
            node_id,
            A11yProps::new(A11yRole::Button, "Increment Action".to_string()),
        );
        ctx.on_click(node_id, move |_: &Event| {
            let _: bool = c_click.set(c_click.get_untracked() + 1);
        });
        let status: NodeId = ctx.text(
            "Count=0".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            scene_h.bind_text(status, move || format!("Count={}", c_text.get()))
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(status, scope);
            },
            (),
        );
        let target_node_id: NodeId = ctx.input(
            InputNodeState::new(
                String::new(),
                "Enter handle".to_string(),
                0,
                false,
                false,
                false,
            ),
            style! {
                Width::Size(Length::Number(260.0))
                Height::Size(Length::Number(36.0))
                Space::Padding(Edges::symmetric(6.0, 10.0))
                Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            },
        );
        ctx.on_change(target_node_id, move |ui_event: &Event| {
            if let EventKind::Change(val) = ui_event.get_kind() {
                let _: bool = t_in.set_if_changed(val.clone());
            }
        });
        ctx.append(root, node_id);
        ctx.append(root, status);
        ctx.append(root, target_node_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    (app, count, typed)
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
fn send_http_and_poll(
    addr: &str,
    request_bytes: Vec<u8>,
    bridge: &mut DevAutomationBridge,
    app: &mut App,
) -> String {
    let target: String = addr.to_string();
    let done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let done_bg: Arc<AtomicBool> = Arc::clone(&done);
    let client_handle: JoinHandle<String> = thread::spawn(move || {
        let mut client: TcpStream = TcpStream::connect(&target).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        client.write_all(&request_bytes).unwrap();
        let mut buf: String = String::new();
        let _: usize = client.read_to_string(&mut buf).unwrap();
        done_bg.store(true, Ordering::Release);
        buf
    });
    let deadline: Instant = Instant::now() + Duration::from_secs(3);
    while !done.load(Ordering::Acquire) && Instant::now() < deadline {
        let _: usize = bridge.poll_budgeted(app, 2_000);
        sleep(Duration::from_micros(200));
    }
    client_handle.join().unwrap()
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn dev_bridge_public_api_avoids_current_thread_runtime_panics() {
    let runtime: runtime::Runtime = runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    runtime.block_on(async {
        let (mut app, _, _): (App, Signal<i32>, Signal<String>) = mount_test_app();
        let mut bridge: DevAutomationBridge = DevAutomationBridge::start_read_only("127.0.0.1:0");
        let _: &mut DevAutomationBridge = bridge
            .set_read_only_default(true)
            .set_app_scope("current-thread");
        let session: DevBridgeSession = bridge.issue_session(
            "current-thread-session",
            "current-thread-token",
            DevBridgeCapability::ReadAndAct,
            0,
        );
        assert!(session.permits_action(u64::MAX));
        for expected_sequence in 1..=8u64 {
            let sequence: u64 = bridge.publish_observation(&app, false);
            assert_eq!(sequence, expected_sequence);
            assert_eq!(bridge.observation_seq(), expected_sequence);
            let _: usize = bridge.poll_budgeted(&mut app, 0);
        }
        assert_eq!(bridge.dropped_observations(), 7);
        let observation: Option<AiObservationFrame> = bridge.consume_observation();
        let frame: AiObservationFrame = observation.unwrap();
        assert_eq!(frame.get_observation_seq(), 8);
        assert_eq!(frame.get_dropped_since_last_read(), 7);
        assert!(frame.get_gap_detected());
        assert!(bridge.revoke_session("current-thread-token"));
    });
}

#[test]
fn ui_automator_queries_clicks_hovers_types_resizes_and_runs_scripts() {
    let (mut app, count, typed): (App, Signal<i32>, Signal<String>) = mount_test_app();
    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    assert!(auto.exists(&UiSelector::text("Increment Counter")));
    assert!(auto.exists(&UiSelector::placeholder("Enter handle")));
    let _: FrameStats = auto.hover(&UiSelector::text("Increment Counter")).unwrap();
    let _: FrameStats = auto.click(&UiSelector::text("Increment Counter")).unwrap();
    assert_eq!(count.get_untracked(), 1);
    assert!(auto.exists(&UiSelector::text("Count=1")));
    let _: FrameStats = auto
        .type_text(&UiSelector::placeholder("Enter handle"), "euv-ai")
        .unwrap();
    assert_eq!(typed.get_untracked(), "euv-ai");
    assert!(auto.assert_no_horizontal_overflow().is_ok());
    assert!(auto.assert_no_text_overlap().is_ok());
    let script: UiTestScript = UiTestScript::new(
        "e2e_script".to_string(),
        vec![
            UiTestStep::Click {
                selector: UiSelector::text("Increment Counter"),
            },
            UiTestStep::AssertVisible {
                selector: UiSelector::text("Count=2"),
            },
            UiTestStep::Resize {
                width: 390,
                height: 844,
                scale: 2.0,
            },
            UiTestStep::AssertNoHorizontalOverflow,
            UiTestStep::AssertNoTextOverlap,
        ],
    );
    let report: UiTestReport = auto.run_script(&script);
    assert!(report.get_passed());
    assert_eq!(report.get_passed_steps(), 5);
    assert_eq!(report.get_failed_steps(), 0);
}

#[test]
fn ai_schema_v1_protocol_describes_snapshots_queries_hit_tests_and_executes_actions() {
    let (mut app, count, _): (App, Signal<i32>, Signal<String>) = mount_test_app();
    let desc_raw: String = AiSchemaProtocol::handle_json(&mut app, r#"{"op":"DescribeSchema"}"#);
    let desc: AiSchemaResponse = from_str(&desc_raw).unwrap();
    assert!(desc.get_ok());
    assert_eq!(desc.get_protocol_version(), AI_SCHEMA_PROTOCOL_VERSION);
    let snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(&app, true);
    assert_eq!(snap.get_protocol_version(), AI_SCHEMA_PROTOCOL_VERSION);
    assert_eq!(snap.get_window().get_logical_width(), 640.0);
    assert!(snap.get_performance().get_live_node_count() >= 4);
    assert!(snap.root_layout_node().is_some());
    assert!(snap.get_anomalies().is_empty());
    let query_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::QueryNodes {
            selector: UiSelector::text("Increment Counter"),
        },
    );
    assert!(query_resp.get_ok());
    let matches: Vec<AiLayoutNode> = from_value(query_resp.get_data().clone()).unwrap();
    assert_eq!(matches.len(), 1);
    let center: Point = matches[0].get_screen_bounds().center();
    let hit: AiHitTestResult = AiSchemaProtocol::hit_test_at(&app, center.get_x(), center.get_y());
    assert!(hit.get_ancestor_indices().len() >= 2);
    let action_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::ExecuteAction {
            action: AiAction::Click {
                selector: UiSelector::text("Increment Counter"),
            },
        },
    );
    assert!(action_resp.get_ok());
    assert_eq!(count.get_untracked(), 1);
}

#[test]
fn dev_automation_bridge_serves_ai_schema_over_loopback_when_devtools_enabled() {
    assert_eq!(
        DevAutomationBridge::is_enabled(),
        cfg!(all(
            any(debug_assertions, feature = "devtools"),
            not(target_arch = "wasm32")
        ))
    );
    let (mut app, _, _): (App, Signal<i32>, Signal<String>) = mount_test_app();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    #[cfg(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    ))]
    {
        let addr: String = bridge.bound_address().unwrap().to_string();
        let buf: String = send_http_and_poll(
            &addr,
            b"GET /schema HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
            &mut bridge,
            &mut app,
        );
        assert!(buf.contains(AI_SCHEMA_PROTOCOL_VERSION));
        let opt_buf: String = send_http_and_poll(
            &addr,
            b"OPTIONS /ai/action HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
            &mut bridge,
            &mut app,
        );
        assert!(opt_buf.contains("204 No Content"));
        let health_buf: String = send_http_and_poll(
            &addr,
            b"GET /ai/health HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
            &mut bridge,
            &mut app,
        );
        assert!(health_buf.contains(AI_SCHEMA_V2_PROTOCOL_VERSION));
        let action_json: &str =
            r#"{"kind":"Click","selector":{"type":"ByA11yLabel","value":"Increment Action"}}"#;
        let post_req: String = format!(
            "POST /ai/action HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            action_json.len(),
            action_json
        );
        let act_buf: String =
            send_http_and_poll(&addr, post_req.into_bytes(), &mut bridge, &mut app);
        assert!(act_buf.contains(r#""ok":true"#));
        let a11y_buf: String = send_http_and_poll(
            &addr,
            b"GET /ai/a11y HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
            &mut bridge,
            &mut app,
        );
        assert!(a11y_buf.contains("Increment Action"));
        let v2_buf: String = send_http_and_poll(
            &addr,
            b"GET /ai/snapshot/v2 HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
            &mut bridge,
            &mut app,
        );
        assert!(v2_buf.contains(AI_SCHEMA_V2_PROTOCOL_VERSION));
        assert!(bridge.requests_served() >= 5);
    }
    #[cfg(not(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    )))]
    {
        assert!(bridge.bound_address().is_none());
        assert_eq!(bridge.poll(&mut app), 0);
    }
}

#[test]
fn dev_automation_bridge_non_blocking_latency_and_backpressure_work() {
    let (mut app, _, _): (App, Signal<i32>, Signal<String>) = mount_test_app();
    #[cfg(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    ))]
    {
        let mut bridge: DevAutomationBridge =
            DevAutomationBridge::start_with_capacity("127.0.0.1:0", 2);
        assert_eq!(bridge.queue_capacity(), 2);
        let addr: String = bridge.bound_address().unwrap().to_string();
        let mut latencies_us: Vec<u128> = Vec::with_capacity(200);
        for _ in 0..200usize {
            let started: Instant = Instant::now();
            let served: usize = bridge.poll_budgeted(&mut app, 500);
            let elapsed: u128 = started.elapsed().as_micros();
            assert_eq!(served, 0);
            latencies_us.push(elapsed);
        }
        latencies_us.sort();
        let p99_us: u128 = latencies_us[197];
        assert!(p99_us < 500, "expected UI poll p99 < 500us, got {p99_us}us");
        let mut handles: Vec<JoinHandle<String>> = Vec::with_capacity(8);
        for _ in 0..8usize {
            let target: String = addr.clone();
            handles.push(thread::spawn(move || {
                let mut stream: TcpStream = TcpStream::connect(&target).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                stream
                    .write_all(b"GET /schema HTTP/1.1\r\nHost: localhost\r\n\r\n")
                    .unwrap();
                let mut reply: String = String::new();
                let _: usize = stream.read_to_string(&mut reply).unwrap();
                reply
            }));
        }
        let sat_deadline: Instant = Instant::now() + Duration::from_secs(2);
        while bridge.backpressure_rejected() == 0 && Instant::now() < sat_deadline {
            sleep(Duration::from_millis(1));
        }
        assert!(bridge.backpressure_rejected() >= 1);
        let drain_deadline: Instant = Instant::now() + Duration::from_secs(3);
        while bridge.requests_served() + bridge.backpressure_rejected() < 8
            && Instant::now() < drain_deadline
        {
            let _: usize = bridge.poll_budgeted(&mut app, 2_000);
            sleep(Duration::from_micros(250));
        }
        let mut ok_count: usize = 0;
        let mut rejected_count: usize = 0;
        for handle in handles.into_iter() {
            let reply: String = handle.join().unwrap();
            if reply.contains("429 Too Many Requests")
                && reply.contains(DEV_BRIDGE_ERR_BACKPRESSURE)
            {
                rejected_count += 1;
            } else if reply.contains("200 OK") {
                ok_count += 1;
            }
        }
        assert!(rejected_count >= 1);
        assert!(ok_count >= 2);
        assert_eq!(ok_count + rejected_count, 8);
    }
    #[cfg(not(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    )))]
    {
        let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
        assert_eq!(bridge.poll_budgeted(&mut app, 500), 0);
    }
}

#[test]
fn ai_schema_v2_direct_query_parity_same_frame_layout_state_and_redaction() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let status_holder: Rc<RefCell<Option<NodeId>>> = Rc::new(RefCell::new(None));
    let status_holder_mount: Rc<RefCell<Option<NodeId>>> = Rc::clone(&status_holder);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(8.0))
        });
        let title: NodeId = ctx.text(
            "Account Settings".to_string(),
            style! {
                Text::Size(Length::Number(16.0))
            },
        );
        let mut title_a11y: A11yProps =
            A11yProps::new(A11yRole::Heading, "Settings Title".to_string());
        title_a11y.set_hint("test_id:settings.heading".to_string());
        ctx.set_a11y(title, title_a11y);
        let pwd: NodeId = ctx.input(
            InputNodeState::new(
                "SuperSecret99".to_string(),
                "Password".to_string(),
                13,
                true,
                false,
                false,
            ),
            style! {
                Width::Size(Length::Number(220.0))
                Height::Size(Length::Number(32.0))
            },
        );
        let token_text: NodeId = ctx.text("ghp_live_token_abc".to_string(), Style::default());
        let hidden_panel: NodeId = ctx.view(style! {
            Layout::Display(Display::None)
        });
        let hidden_text: NodeId = ctx.text("Hidden Detail".to_string(), Style::default());
        ctx.append(hidden_panel, hidden_text);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(pnode) = tree.get_node_mut(pwd) {
                    let _: &mut SceneNode = pnode.set_key(Some("login.password".to_string()));
                }
                if let Some(tnode) = tree.get_node_mut(token_text) {
                    let _: &mut SceneNode = tnode.set_key(Some("auth.api_token".to_string()));
                }
                if let Some(hnode) = tree.get_node_mut(hidden_panel) {
                    let _: &mut SceneNode = hnode.set_key(Some("panel.hidden".to_string()));
                }
            },
            (),
        );
        *status_holder_mount.borrow_mut() = Some(title);
        ctx.append(root, title);
        ctx.append(root, pwd);
        ctx.append(root, token_text);
        ctx.append(root, hidden_panel);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let capture: AiSameFrameCapture = AiSchemaProtocol::capture_same_frame(&app, true, true, None);
    assert!(capture.get_synced());
    assert!(capture.rgba_fnv1a_value().is_some());
    assert_eq!(
        capture.get_snapshot().get_schema_version(),
        AI_SCHEMA_V2_PROTOCOL_VERSION
    );
    assert_eq!(
        capture.get_frame_id(),
        capture.get_snapshot().get_frame_id()
    );
    assert_eq!(
        capture.get_frame_id(),
        capture.get_snapshot().get_performance().get_frame_index()
    );
    assert_eq!(
        capture.get_scene_revision(),
        capture.get_snapshot().get_scene_revision()
    );
    assert!(capture.get_snapshot().get_redacted_field_count() >= 2);
    let snap_json: String = to_string(capture.get_snapshot()).unwrap();
    assert!(!snap_json.contains("SuperSecret99"));
    assert!(!snap_json.contains("ghp_live_token_abc"));
    assert!(snap_json.contains(AI_SCHEMA_REDACTED_VALUE));
    let root_node: &AiLayoutNode = capture.get_snapshot().root_layout_node().unwrap();
    let mut stack: Vec<&AiLayoutNode> = vec![root_node];
    let mut hidden_matches: Vec<&AiLayoutNode> = Vec::new();
    while let Some(cur) = stack.pop() {
        if cur.test_id_value() == Some("panel.hidden") {
            hidden_matches.push(cur);
        }
        for child in cur.get_children().iter() {
            stack.push(child);
        }
    }
    assert_eq!(hidden_matches.len(), 1);
    assert_eq!(
        hidden_matches[0].get_layout_state(),
        AiLayoutState::Unmeasured
    );
    assert_eq!(hidden_matches[0].get_screen_bounds().get_width(), 0.0);
    let selectors: Vec<UiSelector> = vec![
        UiSelector::test_id("settings.heading"),
        UiSelector::stable_key("login.password"),
        UiSelector::test_id("auth.api_token"),
        UiSelector::placeholder("Password"),
        UiSelector::role("Heading"),
        UiSelector::Interactive,
        UiSelector::kind("Text").nth(0),
    ];
    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    for sel in selectors.iter() {
        let direct: Vec<AiLayoutNode> = auto.query_all(sel);
        let from_snap: Vec<AiLayoutNode> = root_node.find_matches(sel);
        assert_eq!(direct, from_snap);
    }
    let pwd_matches: Vec<AiLayoutNode> = auto.query_all(&UiSelector::test_id("login.password"));
    assert_eq!(pwd_matches.len(), 1);
    assert!(pwd_matches[0].get_redacted());
    assert_eq!(pwd_matches[0].input_value(), Some(AI_SCHEMA_REDACTED_VALUE));
    let _: FrameStats = auto
        .clear_input(&UiSelector::test_id("login.password"))
        .unwrap();
    let cleared: Vec<AiLayoutNode> = auto.query_all(&UiSelector::test_id("login.password"));
    assert_eq!(cleared[0].input_value(), Some(""));
    let title_id: NodeId = status_holder.borrow().unwrap();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_text(title_id, "Mutated Unrendered".to_string());
        },
        (),
    );
    let unsynced: AiSameFrameCapture =
        AiSchemaProtocol::capture_same_frame(&app, false, true, None);
    assert!(!unsynced.get_synced());
}

#[test]
fn ai_schema_hooks_gestures_clear_input_a11y_and_reactive_telemetry_work() {
    let (mut app, count, typed): (App, Signal<i32>, Signal<String>) = mount_test_app();
    let active_route: Signal<String> = Signal::new("/overview".to_string());
    let active_scheme: Signal<String> = Signal::new("Shadcn".to_string());
    let hooks: AiAppHooks = AiAppHooks::new()
        .on_route(move || active_route.get_untracked())
        .on_scheme(move || active_scheme.get_untracked())
        .on_game_stats(|| json!({"triangles": 4096, "fps_3d": 120.0}))
        .on_navigate(move |route: &str| {
            let _: bool = active_route.set(route.to_string());
            Ok(())
        })
        .on_set_theme(move |scheme: Option<&str>, _mode: Option<&str>| {
            if let Some(source_val) = scheme {
                let _: bool = active_scheme.set(source_val.to_string());
            }
            Ok(())
        })
        .on_game_control(|cmd: &str, payload: &Value| {
            Ok(json!({"executed": cmd, "payload": payload}))
        });
    let snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot_with_hooks(&app, true, Some(&hooks));
    assert_eq!(snap.get_window().active_route_value(), Some("/overview"));
    assert_eq!(snap.get_window().active_scheme_value(), Some("Shadcn"));
    assert!(snap.get_reactive().get_live_signals() >= 4);
    assert!(!snap.get_accessibility_tree().is_empty());
    assert!(snap.game_stats_value().is_some());
    let nav_resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
        &mut app,
        AiSchemaRequest::ExecuteAction {
            action: AiAction::Navigate {
                route: "/game3d".to_string(),
            },
        },
        Some(&hooks),
    );
    assert!(nav_resp.get_ok());
    assert_eq!(active_route.get_untracked(), "/game3d");
    let theme_resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
        &mut app,
        AiSchemaRequest::ExecuteAction {
            action: AiAction::SetTheme {
                scheme: Some("Cupertino".to_string()),
                mode: Some("Dark".to_string()),
            },
        },
        Some(&hooks),
    );
    assert!(theme_resp.get_ok());
    assert_eq!(active_scheme.get_untracked(), "Cupertino");
    let game_resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
        &mut app,
        AiSchemaRequest::ExecuteAction {
            action: AiAction::GameControl {
                command: "camera_mode".to_string(),
                payload: json!({"mode": "Orbit"}),
            },
        },
        Some(&hooks),
    );
    assert!(game_resp.get_ok());
    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label("Increment Action"))
        .unwrap();
    assert_eq!(count.get_untracked(), 1);
    let _: FrameStats = auto
        .type_text(&UiSelector::placeholder("Enter handle"), "hello")
        .unwrap();
    assert_eq!(typed.get_untracked(), "hello");
    assert!(
        auto.assert_text_equals(&UiSelector::placeholder("Enter handle"), "hello")
            .is_ok()
    );
    let _: FrameStats = auto
        .clear_input(&UiSelector::placeholder("Enter handle"))
        .unwrap();
    assert_eq!(typed.get_untracked(), "");
    let _: FrameStats = auto
        .gesture(AiGestureKind::Swipe, 200.0, 200.0, 80.0, 0.0, 1.0)
        .unwrap();
    let _: FrameStats = auto
        .gesture(AiGestureKind::Pinch, 200.0, 200.0, 0.0, 0.0, 1.5)
        .unwrap();
    let _: FrameStats = auto.set_fps_limit(Some(60)).unwrap();
    assert_eq!(auto.app_ref().fps_limit(), Some(60));
}

#[test]
fn ai_schema_v2_identity_unmeasured_pixel_redaction_subtree_projection_and_delta_work() {
    let (mut app_a, _): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig =
            item_val.set_secret_api_token(("sk_live_alpha_11111").to_string());
        item_val
    })
    .unwrap();
    let cap_a: AiSameFrameCapture = AiSchemaProtocol::capture_same_frame(&app_a, true, true, None);
    assert!(cap_a.get_synced());
    assert_eq!(
        cap_a.get_capture_source_kind(),
        AiCaptureSource::SoftwareBuffer
    );
    assert!(cap_a.get_asset_version() > 0);
    assert!(!cap_a.get_logical_tree().is_empty());
    assert!(!cap_a.get_paint_tree().is_empty());
    assert!(!cap_a.get_masked_regions().is_empty());
    assert_eq!(
        cap_a.get_masked_regions()[0].get_reason().as_str(),
        "password_input"
    );
    let (app_b, _): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig =
            item_val.set_secret_api_token(("sk_live_omega_99999").to_string());
        item_val
    })
    .unwrap();
    let cap_b: AiSameFrameCapture = AiSchemaProtocol::capture_same_frame(&app_b, true, true, None);
    assert_eq!(cap_a.rgba_fnv1a_value(), cap_b.rgba_fnv1a_value());
    let auto: UiAutomator<'_> = UiAutomator::new(&mut app_a);
    let by_comp: Vec<AiLayoutNode> = auto.query_all(&UiSelector::component_key("OrderRow"));
    assert!(by_comp.len() >= 6);
    let by_row: Vec<AiLayoutNode> = auto.query_all(&UiSelector::row_key("demo-001"));
    assert!(!by_row.is_empty());
    assert_eq!(by_row[0].row_key_value(), Some("demo-001"));
    assert_eq!(by_row[0].component_key_value(), Some("OrderRow"));
    assert!(by_row[0].source_location_value().is_some());
    assert!(
        auto.query_all(&UiSelector::test_id(ORDER_TEST_ID_ROW_UNMOUNTED))
            .is_empty()
    );
    let mut stack: Vec<&AiLayoutNode> = vec![cap_a.get_snapshot().root_layout_node().unwrap()];
    let mut unmounted: Vec<&AiLayoutNode> = Vec::new();
    while let Some(cur) = stack.pop() {
        if cur.test_id_value() == Some(ORDER_TEST_ID_ROW_UNMOUNTED) {
            unmounted.push(cur);
        }
        for child in cur.get_children().iter() {
            stack.push(child);
        }
    }
    assert_eq!(unmounted.len(), 1);
    assert_eq!(unmounted[0].get_layout_state(), AiLayoutState::Unmeasured);
    assert_eq!(unmounted[0].get_screen_bounds().get_width(), 0.0);
    assert_eq!(unmounted[0].row_key_value(), Some("demo-099"));
    let list_nodes: Vec<AiLayoutNode> = auto.query_all(&UiSelector::test_id(ORDER_TEST_ID_LIST));
    assert_eq!(list_nodes.len(), 1);
    assert!(list_nodes[0].virtual_list_value().is_some());
    assert!(
        list_nodes[0]
            .get_layout_constraints()
            .get_physical_bounds()
            .get_width()
            > 0.0
    );
    let sub_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app_a,
        AiSchemaRequest::QuerySubtree {
            root_selector: UiSelector::test_id(ORDER_TEST_ID_LIST),
            max_depth: Some(1),
            fields: vec!["test_id".to_string(), "row_key".to_string()],
        },
    );
    assert!(sub_resp.get_ok());
    let sub_val: Value = sub_resp.get_data().clone();
    assert_eq!(sub_val.get("truncated"), Some(&json!(true)));
    assert!(sub_val.get("root").is_some());
    let proj_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app_a,
        AiSchemaRequest::QueryNodesProjected {
            selector: UiSelector::component_key("OrderRow"),
            fields: vec!["test_id".to_string(), "row_key".to_string()],
            limit: 2,
            offset: 0,
        },
    );
    assert!(proj_resp.get_ok());
    let proj_items: &Vec<Value> = proj_resp.get_data().as_array().unwrap();
    assert_eq!(proj_items.len(), 2);
    assert!(proj_items[0].get("test_id").is_some());
    assert!(proj_items[0].get("paint_style").is_none());
    let mut tracker: AiDeltaTracker = AiDeltaTracker::default();
    let d0: AiRevisionDelta = tracker.diff(&app_a, 0, &[]);
    assert!(d0.get_requires_full_snapshot());
    let rev1: u64 = d0.get_to_revision();
    let d_noop: AiRevisionDelta = tracker.diff(&app_a, rev1, &[]);
    assert!(!d_noop.get_requires_full_snapshot());
    assert!(d_noop.get_added().is_empty());
    assert!(d_noop.get_updated().is_empty());
    assert!(d_noop.get_removed().is_empty());
    let mut auto_click: UiAutomator<'_> = UiAutomator::new(&mut app_a);
    let _: FrameStats = auto_click
        .click(&UiSelector::test_id(ORDER_TEST_ID_ROW_DEMO_001_OPEN))
        .unwrap();
    let d_after: AiRevisionDelta = tracker.diff(&app_a, rev1, &[]);
    assert!(!d_after.get_requires_full_snapshot());
    assert!(
        !d_after.get_added().is_empty()
            || !d_after.get_updated().is_empty()
            || !d_after.get_removed().is_empty()
    );
}

#[test]
fn dev_bridge_enforces_loopback_session_capabilities_and_coalesced_observations() {
    let (mut app, _, _): (App, Signal<i32>, Signal<String>) = mount_test_app();
    #[cfg(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    ))]
    {
        let rejected_non_loopback: DevAutomationBridge =
            DevAutomationBridge::start_read_only("0.0.0.0:0");
        assert!(rejected_non_loopback.bound_address().is_none());
        let clock: Arc<AtomicU64> = Arc::new(AtomicU64::new(1_000));
        let mut bridge: DevAutomationBridge = DevAutomationBridge::start_read_only("127.0.0.1:0");
        let _: &mut DevAutomationBridge = bridge.set_session_clock(Arc::clone(&clock));
        let addr: String = bridge.bound_address().unwrap().to_string();
        let ro_session: DevBridgeSession =
            bridge.issue_session("sess-ro", "tok-ro-1", DevBridgeCapability::ReadOnly, 60);
        let act_session: DevBridgeSession =
            bridge.issue_session("sess-act", "tok-act-1", DevBridgeCapability::ReadAndAct, 10);
        let action_json: &str =
            r#"{"kind":"Click","selector":{"type":"ByA11yLabel","value":"Increment Action"}}"#;
        let anon_req: String = format!(
            "POST /ai/action HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            action_json.len(),
            action_json
        );
        let anon_reply: String =
            send_http_and_poll(&addr, anon_req.into_bytes(), &mut bridge, &mut app);
        assert!(anon_reply.contains("401 Unauthorized"));
        assert!(anon_reply.contains(DEV_BRIDGE_ERR_UNAUTHORIZED));
        let ro_req: String = format!(
            "POST /ai/action HTTP/1.1\r\nHost: localhost\r\nX-Euv-Session-Token: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            ro_session.get_token(),
            action_json.len(),
            action_json
        );
        let ro_reply: String =
            send_http_and_poll(&addr, ro_req.into_bytes(), &mut bridge, &mut app);
        assert!(ro_reply.contains("403 Forbidden"));
        assert!(ro_reply.contains(DEV_BRIDGE_ERR_ACTION_FORBIDDEN));
        let act_req: String = format!(
            "POST /ai/action HTTP/1.1\r\nHost: localhost\r\nX-Euv-Session-Token: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            act_session.get_token(),
            action_json.len(),
            action_json
        );
        let act_reply: String =
            send_http_and_poll(&addr, act_req.into_bytes(), &mut bridge, &mut app);
        assert!(act_reply.contains("200 OK"));
        assert!(act_reply.contains(r#""ok":true"#));
        clock.store(1_020, Ordering::Release);
        let exp_req: String = format!(
            "POST /ai/action HTTP/1.1\r\nHost: localhost\r\nX-Euv-Session-Token: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            act_session.get_token(),
            action_json.len(),
            action_json
        );
        let exp_reply: String =
            send_http_and_poll(&addr, exp_req.into_bytes(), &mut bridge, &mut app);
        assert!(exp_reply.contains("401 Unauthorized"));
        assert!(exp_reply.contains(DEV_BRIDGE_ERR_SESSION_EXPIRED));
        let _: FrameStats = app.step_frame().unwrap();
        let _: u64 = bridge.publish_observation(&app, false);
        let _: FrameStats = app.step_frame().unwrap();
        let _: u64 = bridge.publish_observation(&app, false);
        let _: FrameStats = app.step_frame().unwrap();
        let _: u64 = bridge.publish_observation(&app, false);
        assert!(bridge.observation_seq() >= 3);
        let mut client: TcpStream = TcpStream::connect(&addr).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        client
            .write_all(b"GET /ai/observation HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .unwrap();
        let mut obs_reply: String = String::new();
        let _: usize = client.read_to_string(&mut obs_reply).unwrap();
        assert!(obs_reply.contains("200 OK"));
        assert!(obs_reply.contains(r#""gap_detected":true"#));
        assert!(obs_reply.contains(r#""dropped_since_last_read":2"#));
    }
    #[cfg(not(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    )))]
    {
        let mut bridge: DevAutomationBridge = DevAutomationBridge::start_read_only("127.0.0.1:0");
        assert_eq!(bridge.poll(&mut app), 0);
    }
}

#[test]
fn test_unified_config_batch_and_uri_protocol() {
    let (mut app, clicks, _): (App, Signal<i32>, Signal<String>) = mount_test_app();
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let mode_sig: Signal<String> = Signal::new("Light".to_string());
    let rtl_sig: Signal<bool> = Signal::new(false);
    let hooks: AiAppHooks = AiAppHooks::new()
        .on_route(move || route_sig.get_untracked())
        .on_navigate(move |text_value: &str| {
            let _: bool = route_sig.set_if_changed(text_value.to_string());
            Ok(())
        })
        .on_set_config(move |key: &str, value: &Value| match key {
            "route" => {
                let label_str: &str = value
                    .as_str()
                    .ok_or_else(|| "route expects string".to_string())?;
                let _: bool = route_sig.set_if_changed(label_str.to_string());
                Ok(Value::String(label_str.to_string()))
            }
            "theme.mode" => {
                let content_text: &str = value
                    .as_str()
                    .ok_or_else(|| "theme.mode expects string".to_string())?;
                let _: bool = mode_sig.set_if_changed(content_text.to_string());
                Ok(Value::String(content_text.to_string()))
            }
            "lab.rtl" => {
                let flag_value: bool = value
                    .as_bool()
                    .ok_or_else(|| "lab.rtl expects bool".to_string())?;
                let _: bool = rtl_sig.set_if_changed(flag_value);
                Ok(Value::Bool(flag_value))
            }
            other => Err(format!("Unknown config key: {other}")),
        })
        .on_get_config(move |_keys: &[String]| {
            json!({
                "route": route_sig.get_untracked(),
                "theme.mode": mode_sig.get_untracked(),
                "lab.rtl": rtl_sig.get_untracked(),
            })
        });
    let before_frame: u64 = app.get_renderer().get_last_stats().get_frame_index();
    let mut entries: BTreeMap<String, Value> = BTreeMap::new();
    let _: Option<Value> = entries.insert("route".to_string(), json!("/markdown"));
    let _: Option<Value> = entries.insert("theme.mode".to_string(), json!("Dark"));
    let _: Option<Value> = entries.insert("lab.rtl".to_string(), json!(true));
    let _: Option<Value> = entries.insert("fps_limit".to_string(), json!(60));
    let batch_resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
        &mut app,
        AiSchemaRequest::ExecuteBatch {
            actions: vec![
                AiAction::ApplyConfig { entries },
                AiAction::Click {
                    selector: UiSelector::ByText("Increment Counter".to_string()),
                },
            ],
            step_after_each: false,
            include_snapshot: false,
        },
        Some(&hooks),
    );
    assert!(batch_resp.get_ok());
    let report: AiBatchReport = from_value(batch_resp.get_data().clone()).unwrap();
    assert!(report.get_ok());
    assert_eq!(report.get_completed_steps(), 2);
    assert_eq!(report.get_total_steps(), 2);
    assert_eq!(route_sig.get_untracked(), "/markdown");
    assert_eq!(mode_sig.get_untracked(), "Dark");
    assert!(rtl_sig.get_untracked());
    assert_eq!(app.fps_limit(), Some(60));
    assert_eq!(clicks.get_untracked(), 1);
    assert!(app.get_renderer().get_last_stats().get_frame_index() >= before_frame + 2);
    let cfg_resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks(
        &mut app,
        AiSchemaRequest::GetConfig {
            keys: vec![
                "route".to_string(),
                "theme.mode".to_string(),
                "lab.rtl".to_string(),
                "fps_limit".to_string(),
            ],
        },
        Some(&hooks),
    );
    assert!(cfg_resp.get_ok());
    assert_eq!(cfg_resp.get_data()["route"], json!("/markdown"));
    assert_eq!(cfg_resp.get_data()["theme.mode"], json!("Dark"));
    assert_eq!(cfg_resp.get_data()["lab.rtl"], json!(true));
    assert_eq!(cfg_resp.get_data()["fps_limit"], json!(60));
    let uri_out: String = AiSchemaProtocol::handle_uri_with_hooks(
        &mut app,
        "euv://automation/config?route=%2Fcharts&theme.mode=Light&lab.rtl=false&fps_limit=120",
        Some(&hooks),
    )
    .expect("automation URI must parse");
    assert!(uri_out.contains("\"ok\":true"));
    assert_eq!(route_sig.get_untracked(), "/charts");
    assert_eq!(mode_sig.get_untracked(), "Light");
    assert!(!rtl_sig.get_untracked());
    assert_eq!(app.fps_limit(), Some(120));
}

#[test]
fn test_dev_bridge_config_and_batch_http_endpoints() {
    #[cfg(not(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    )))]
    drop(mount_test_app());
    #[cfg(all(
        any(debug_assertions, feature = "devtools"),
        not(target_arch = "wasm32")
    ))]
    {
        let (mut app, _, _): (App, Signal<i32>, Signal<String>) = mount_test_app();
        let route_sig: Signal<String> = Signal::new("/".to_string());
        let hooks: AiAppHooks = AiAppHooks::new()
            .on_route(move || route_sig.get_untracked())
            .on_set_config(move |key: &str, value: &Value| {
                if key == "route"
                    && let Some(red_val) = value.as_str()
                {
                    let _: bool = route_sig.set_if_changed(red_val.to_string());
                    return Ok(Value::String(red_val.to_string()));
                }
                Err(format!("Unknown key: {key}"))
            })
            .on_get_config(move |_keys: &[String]| json!({ "route": route_sig.get_untracked() }));
        let mut bridge: DevAutomationBridge = DevAutomationBridge::start_read_only("127.0.0.1:0");
        let _: &mut DevAutomationBridge = bridge.set_hooks(Some(hooks));
        let addr: String = bridge.bound_address().unwrap().to_string();
        let _: DevBridgeSession =
            bridge.issue_session("act-cfg", "tok-cfg-act", DevBridgeCapability::ReadAndAct, 0);
        let get_reply: String = send_http_and_poll(
            &addr,
            b"GET /ai/config HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
            &mut bridge,
            &mut app,
        );
        assert!(get_reply.contains("200 OK"));
        assert!(get_reply.contains(r#""route":"/""#));
        let post_body: &str = r#"{"route":"/forms","fps_limit":90}"#;
        let denied_req: String = format!(
            "POST /ai/config HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            post_body.len(),
            post_body
        );
        let denied_reply: String =
            send_http_and_poll(&addr, denied_req.into_bytes(), &mut bridge, &mut app);
        assert!(denied_reply.contains("401 Unauthorized"));
        let batch_body: &str = r#"{"actions":[{"kind":"ApplyConfig","entries":{"route":"/markdown","fps_limit":75}}],"step_after_each":false,"include_snapshot":false}"#;
        let batch_req: String = format!(
            "POST /ai/batch HTTP/1.1\r\nHost: localhost\r\nX-Euv-Session-Token: tok-cfg-act\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            batch_body.len(),
            batch_body
        );
        let batch_reply: String =
            send_http_and_poll(&addr, batch_req.into_bytes(), &mut bridge, &mut app);
        assert!(batch_reply.contains("200 OK"));
        assert!(batch_reply.contains(r#""completed_steps":1"#));
        assert_eq!(route_sig.get_untracked(), "/markdown");
        assert_eq!(app.fps_limit(), Some(75));
    }
}

#[test]
fn headless_ui_automator_full_events_assertions_and_script_coverage() {
    ReactiveRuntime::reset();
    let right_clicks: Signal<i32> = Signal::new(0);
    let typed: Signal<String> = Signal::new(String::new());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let rc_sig: Signal<i32> = right_clicks;
    let t_sig: Signal<String> = typed;
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let ctx_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Space::Padding(Edges::symmetric(8.0, 14.0))
            Paint::Background(Color::hex(0x18181B))
            Paint::Radius(Length::Number(6.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let btn_lbl: NodeId = ctx.text(
            "Context Target".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(ctx_btn, btn_lbl);
        let rc_handler = move |ev: &Event| {
            if matches!(ev.get_kind(), EventKind::ContextMenu(_)) {
                let _: bool = rc_sig.set(rc_sig.get_untracked() + 1);
            }
        };
        ctx.on_context_menu(ctx_btn, rc_handler);
        let input_node: NodeId = ctx.input(
            InputNodeState::new(
                String::new(),
                "Headless input".to_string(),
                0,
                false,
                false,
                false,
            ),
            style! {
                Width::Size(Length::Number(260.0))
                Height::Size(Length::Number(36.0))
                Space::Padding(Edges::symmetric(6.0, 10.0))
                Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            },
        );
        let input_change_handler = move |ui_event: &Event| {
            if let EventKind::Change(val) = ui_event.get_kind() {
                let _: bool = t_sig.set_if_changed(val.clone());
            }
        };
        ctx.on_change(input_node, input_change_handler);
        ctx.append(root, ctx_btn);
        ctx.append(root, input_node);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();

    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    assert!(auto.app_mut().get_running());
    let initial_hash: u64 = auto
        .capture_frame_hash()
        .expect("software framebuffer hash");
    let (fb_w, fb_h, fb_bytes): (u32, u32, Vec<u8>) = auto
        .capture_rgba_snapshot()
        .expect("software RGBA snapshot");
    assert_eq!(fb_w, 640);
    assert_eq!(fb_h, 480);
    assert_eq!(fb_bytes.len(), (640 * 480 * 4) as usize);

    let _: FrameStats = auto
        .right_click(&UiSelector::text("Context Target"))
        .unwrap();
    assert_eq!(right_clicks.get_untracked(), 1);
    let _: FrameStats = auto.pointer_leave().unwrap();
    let _: FrameStats = auto.pointer_cancel(1).unwrap();

    let input_sel: UiSelector = UiSelector::placeholder("Headless input");
    let _: FrameStats = auto.focus(&input_sel).unwrap();
    assert!(auto.focused_node().is_some());
    auto.assert_focused(&input_sel).unwrap();
    assert!(
        auto.assert_focused(&UiSelector::text("Context Target"))
            .is_err()
    );

    let _: FrameStats = auto.send_text_input("hello").unwrap();
    auto.assert_text_contains(&input_sel, "ell").unwrap();
    assert!(auto.assert_text_contains(&input_sel, "missing").is_err());
    auto.assert_node_count(&input_sel, 1).unwrap();
    assert!(auto.assert_node_count(&input_sel, 2).is_err());

    let _: FrameStats = auto.dispatch_ime(ImeEvent::Enabled).unwrap();
    let _: FrameStats = auto
        .dispatch_ime(ImeEvent::Preedit("wo".to_string(), Some((0, 2))))
        .unwrap();
    let _: FrameStats = auto
        .dispatch_ime(ImeEvent::Commit(" world".to_string()))
        .unwrap();
    let _: FrameStats = auto.dispatch_ime(ImeEvent::Disabled).unwrap();
    assert!(typed.get_untracked().contains("hello"));

    for key_name in [
        "Home",
        "End",
        "PageUp",
        "PageDown",
        "Back",
        "Delete",
        "Escape",
        "Tab",
        "ArrowLeft",
        "ArrowRight",
        "ArrowUp",
        "ArrowDown",
        "Space",
        "a",
        "",
    ] {
        let _: FrameStats = auto
            .press_key_name_with_modifiers(key_name, Modifiers::new(true, false, false, false))
            .unwrap();
    }

    let insets: SafeAreaInsets = SafeAreaInsets::new(44.0, 0.0, 34.0, 0.0);
    let _: FrameStats = auto.set_safe_area(insets).unwrap();
    assert_eq!(auto.app_ref().get_window_state().get_safe_area(), insets);
    let _: FrameStats = auto.set_theme(ThemeMode::Dark).unwrap();
    assert_eq!(
        auto.app_ref().get_window_state().get_system_theme(),
        ThemeMode::Dark
    );
    let _: FrameStats = auto.set_window_focused(false).unwrap();
    assert!(!auto.app_ref().get_window_state().get_focused());
    let _: FrameStats = auto.set_window_focused(true).unwrap();
    assert!(auto.app_ref().get_window_state().get_focused());
    let _: FrameStats = auto.dispatch_lifecycle(LifecycleEvent::Paused).unwrap();
    let _: FrameStats = auto.dispatch_lifecycle(LifecycleEvent::Resumed).unwrap();
    let dl: DeepLinkEvent = DeepLinkEvent::new(
        "euv://demo/open".to_string(),
        "euv".to_string(),
        "demo".to_string(),
        "/open".to_string(),
        HashMap::new(),
    );
    let _: FrameStats = auto.dispatch_deep_link(dl.clone()).unwrap();
    assert_eq!(auto.app_ref().get_deep_link().get_untracked(), Some(dl));
    let _: FrameStats = auto
        .dispatch_system_event(SystemEvent::LocaleChanged("en-US".to_string()))
        .unwrap();
    let wid: WindowId = auto.app_ref().get_window_state().get_id();
    let _: FrameStats = auto
        .dispatch_event(WindowEvent::RedrawRequested(wid))
        .unwrap();

    auto.assert_within_viewport(&UiSelector::text("Context Target"))
        .unwrap();
    auto.wait_until_not_visible(&UiSelector::text("Does Not Exist"), 2)
        .unwrap();
    assert!(
        auto.wait_until_not_visible(&UiSelector::text("Context Target"), 1)
            .is_err()
    );
    let _: usize = auto.settle_animations(16).unwrap();
    auto.assert_no_active_animations().unwrap();
    let after_hash: u64 = auto.capture_frame_hash().expect("updated framebuffer hash");
    assert_ne!(initial_hash, after_hash);

    let script: UiTestScript = UiTestScript::new(
        "headless_full_script".to_string(),
        vec![
            UiTestStep::RightClick {
                selector: UiSelector::text("Context Target"),
            },
            UiTestStep::RightClickAt { x: 12.0, y: 12.0 },
            UiTestStep::PointerLeave,
            UiTestStep::Focus {
                selector: input_sel.clone(),
            },
            UiTestStep::AssertFocused {
                selector: input_sel.clone(),
            },
            UiTestStep::SendTextInput {
                text: "!".to_string(),
            },
            UiTestStep::PressKeyWithModifiers {
                key: "ArrowLeft".to_string(),
                shift: true,
                ctrl: false,
                alt: false,
                meta: false,
            },
            UiTestStep::SetSafeArea {
                top: 0.0,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            },
            UiTestStep::SetTheme { dark: false },
            UiTestStep::SetWindowFocused { focused: true },
            UiTestStep::SettleAnimations { max_frames: 8 },
            UiTestStep::AssertTextContains {
                selector: input_sel.clone(),
                expected: "!".to_string(),
            },
            UiTestStep::AssertNodeCount {
                selector: input_sel.clone(),
                expected: 1,
            },
            UiTestStep::AssertNoActiveAnimations,
            UiTestStep::AssertWithinViewport {
                selector: UiSelector::text("Context Target"),
            },
            UiTestStep::AssertNoUiAnomalies,
        ],
    );
    let script_json: String = to_string(&script).unwrap();
    let decoded: UiTestScript = from_str(&script_json).unwrap();
    let report: UiTestReport = auto.run_script(&decoded);
    assert!(
        report.get_passed(),
        "expected full headless script to pass, results={:?}",
        report.get_results()
    );
    assert_eq!(report.get_passed_steps(), 16);
    assert_eq!(report.get_failed_steps(), 0);
    assert_eq!(right_clicks.get_untracked(), 2);

    let _: FrameStats = auto.request_close().unwrap();
    assert!(!auto.app_ref().get_running());
}

#[test]
fn test_click_realistic_empty_hold_drift_and_occluded_paths() {
    ReactiveRuntime::reset();
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg.get_mut_window().set_size(640, 400);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("realistic click app");
    let hide_on_down: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let hide_ref: Rc<Cell<bool>> = Rc::clone(&hide_on_down);
    let hidden_sig: Signal<bool> = Signal::new(false);
    let drift_btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let drift_btn_w: Rc<Cell<NodeId>> = Rc::clone(&drift_btn_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Layout::Position(Position::Relative)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        });
        let drift_btn: NodeId = ctx.view(style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(40.0), None, None, Some(40.0)))
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(40.0))
            Paint::Background(Color::rgb(37, 99, 235))
            Interact::PointerEvents(PointerEvents::Auto)
        });
        let occ_btn: NodeId = ctx.view(style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(40.0), None, None, Some(240.0)))
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(40.0))
            Paint::Background(Color::rgb(22, 163, 74))
            Interact::PointerEvents(PointerEvents::Auto)
        });
        let blocker: NodeId = ctx.view(style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(30.0), None, None, Some(230.0)))
            Width::Size(Length::Number(140.0))
            Height::Size(Length::Number(60.0))
            Paint::Background(Color::rgba(15, 23, 42, 200))
            Interact::PointerEvents(PointerEvents::Auto)
        });
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let (eff_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let hide_now: bool = hidden_sig.get();
                scene_h.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(drift_btn) {
                            let _: &mut LayoutStyle =
                                n.get_mut_style().get_mut_layout().set_display(if hide_now {
                                    Display::None
                                } else {
                                    Display::Flex
                                });
                            let _: &mut PaintStyle = n
                                .get_mut_style()
                                .get_mut_paint()
                                .set_pointer_events(if hide_now {
                                    PointerEvents::None
                                } else {
                                    PointerEvents::Auto
                                });
                            tree.mark_dirty(drift_btn, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        let down_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            if hide_ref.get() {
                let _: bool = hidden_sig.set(true);
            }
        }));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, eff_scope);
                if let Some(n) = tree.get_node_mut(drift_btn) {
                    let _: &mut SceneNode = n.set_a11y(Some(A11yProps::new(
                        A11yRole::Button,
                        "DriftButton".to_string(),
                    )));
                    let _: &mut EventHandlers =
                        n.get_mut_handlers().set_on_pointer_down(Some(down_handler));
                }
                if let Some(n) = tree.get_node_mut(occ_btn) {
                    let _: &mut SceneNode = n.set_a11y(Some(A11yProps::new(
                        A11yRole::Button,
                        "OccludedButton".to_string(),
                    )));
                }
            },
            (),
        );
        ctx.append(root, drift_btn);
        ctx.append(root, occ_btn);
        ctx.append(root, blocker);
        drift_btn_w.set(drift_btn);
        root
    });
    let _: FrameStats = app.step_frame().expect("init click frame");
    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    let empty_res: ClickAuditResult = auto
        .click_realistic(Point::new(-50.0, -50.0), 0)
        .expect("empty click");
    assert!(!empty_res.passed());
    assert_eq!(
        empty_res.get_actionability_code(),
        AI_ACTIONABILITY_NOT_FOUND
    );

    let occ_res: ClickAuditResult = auto
        .click_button_by_label_realistic("OccludedButton", 1)
        .expect("occluded click");
    assert!(!occ_res.passed());
    assert!(occ_res.get_occluded());

    let ok_zero_res: ClickAuditResult = auto
        .click_button_by_label_realistic("DriftButton", 0)
        .expect("ok hold=0 click");
    assert!(ok_zero_res.passed());

    hide_on_down.set(true);
    let drift_res: ClickAuditResult = auto
        .click_button_by_label_realistic("DriftButton", 1)
        .expect("drift hold=1 click");
    assert!(!drift_res.passed());
    assert!(!drift_res.get_stable_during_hold());
    assert!(drift_res.get_occluded());
    assert_eq!(drift_res.get_detail(), CLICK_AUDIT_DETAIL_HOLD_DRIFT);
    let _: NodeId = drift_btn_cell.get();
    ReactiveRuntime::reset();
}
