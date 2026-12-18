use super::*;

fn diag_app(width: u32, height: u32) -> App {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    App::headless(cfg).unwrap()
}

fn with_test_id(role: A11yRole, label: &str, test_id: &str) -> A11yProps {
    let mut props: A11yProps = A11yProps::new(role, label.to_string());
    let _: &mut A11yProps = props.set_hint(format!("test_id:{test_id}"));
    props
}

#[test]
fn inspect_diagnostics_exports_timing_damage_focus_caret_and_error_boundaries() {
    let mut app: App = diag_app(480, 320);
    let input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let input_mount: Rc<Cell<NodeId>> = Rc::clone(&input_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(480.0))
                .height(Length::Number(320.0))
                .padding(Edges::all(12.0))
                .background(COLOR_WHITE),
        );
        let mut init_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = init_state
            .set_value("hello world".to_string())
            .set_caret(5)
            .set_selection_anchor(Some(0))
            .set_preedit("ni".to_string());
        let inp_style: Style = Style::default()
            .width(Length::Number(240.0))
            .height(Length::Number(36.0))
            .padding(Edges::all(6.0))
            .focus_ring(Border::new(2.0, Color::rgb(37, 99, 235)));
        let inp: NodeId = ctx.input(init_state, inp_style);
        ctx.set_a11y(
            inp,
            with_test_id(A11yRole::TextInput, "Query", "diag.input"),
        );
        input_mount.set(inp);
        ctx.append(root, inp);
        let healthy_eb: NodeId = EuvErrorBoundary::new("eb-healthy".to_string(), tokens)
            .content(move || {
                let mut inner: Context = Context::current();
                inner.text("ok".to_string(), Style::default())
            })
            .mount();
        let tripped_cfg: SceneErrorBoundaryConfig =
            SceneErrorBoundaryConfig::named("eb-tripped").with_max_consecutive_faults(1);
        let tripped_eb: NodeId = ctx.mount_error_boundary(
            tripped_cfg,
            || -> NodeId {
                panic!("boom-diag");
            },
            |_rec: &FaultRecord, _tel: ErrorBoundaryTelemetry, _retry: ErrorBoundaryRetryHandle| {
                let mut inner: Context = Context::current();
                inner.text("fallback".to_string(), Style::default())
            },
        );
        ctx.append(root, healthy_eb);
        ctx.append(root, tripped_eb);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let inp_id: NodeId = input_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(inp_id));
            if let Some(node) = tree.get_node_mut(inp_id) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focused(true);
            }
            let _: &mut SceneTree = tree.set_caret_visible(true);
        },
        (),
    );
    let resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::InspectDiagnostics {
            include_layout_tree: true,
            hit_test_x: Some(24.0),
            hit_test_y: Some(24.0),
            max_events: 8,
        },
    );
    assert!(resp.get_ok());
    let diag: AiDebugDiagnostics =
        AiSchemaProtocol::inspect_diagnostics(&app, None, true, Some((24.0, 24.0)), 8);
    assert_eq!(diag.get_protocol_version(), AI_SCHEMA_V2_PROTOCOL_VERSION);
    assert!(diag.get_recent_events().len() <= 8);
    assert!(diag.get_frame_timing().get_cpu_rgba_upload_bytes() < usize::MAX);
    assert!(!diag.get_damage().get_rects().is_empty());
    let ring: &AiFocusRingSummary = diag.focus_ring_value().expect("focus ring present");
    assert!(ring.get_active());
    assert_eq!(ring.get_width(), 2.0);
    assert_eq!(diag.get_error_boundaries().len(), 2);
    assert!(
        diag.get_error_boundaries()
            .iter()
            .any(|eb: &AiErrorBoundarySummary| eb.get_name() == "eb-healthy"
                && eb.get_state() == "Healthy")
    );
    assert!(
        diag.get_error_boundaries()
            .iter()
            .any(|eb: &AiErrorBoundarySummary| eb.get_name() == "eb-tripped"
                && eb.get_state() == "Tripped"
                && eb.last_fault_value().is_some())
    );
    assert!(diag.hit_test_value().is_some());
    let tree: &AiLayoutNode = diag.layout_tree_value().expect("layout tree present");
    let found: Vec<AiLayoutNode> =
        tree.find_matches(&UiSelector::ByTestId("diag.input".to_string()));
    assert_eq!(found.len(), 1);
    let inp_node: &AiLayoutNode = &found[0];
    assert!(inp_node.get_paint_bounds().get_width() > inp_node.get_screen_bounds().get_width());
    assert!(inp_node.text_metrics_value().is_some());
    let caret: &AiCaretSelectionSummary = inp_node.caret_selection_value().expect("caret present");
    assert_eq!(caret.get_caret_char_index(), 5);
    assert!(caret.get_caret_visible());
    assert!(caret.caret_bounds_value().is_some());
    assert_eq!(caret.selection_char_range(), Some((0, 5)));
    assert_eq!(caret.get_selection_bounds().len(), 1);
    assert!(caret.get_preedit_active());
    assert_eq!(caret.preedit_text_value(), Some("ni"));
}

#[test]
fn explain_hit_test_reports_hit_occlusion_pointer_none_hidden_clipped_and_outside() {
    let mut app: App = diag_app(400, 300);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(400.0))
                .height(Length::Number(300.0))
                .background(COLOR_WHITE),
        );
        let mut back_s: Style = Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(60.0));
        let _: &mut LayoutStyle = back_s
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(20.0))
            .set_top(Some(20.0))
            .set_z_index(1);
        let back: NodeId = ctx.view(back_s);
        ctx.set_a11y(back, with_test_id(A11yRole::Button, "Back", "ht.back"));
        let mut front_s: Style = Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(60.0));
        let _: &mut LayoutStyle = front_s
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(20.0))
            .set_top(Some(20.0))
            .set_z_index(10);
        let front: NodeId = ctx.view(front_s);
        ctx.set_a11y(front, with_test_id(A11yRole::Button, "Front", "ht.front"));
        let mut pe_s: Style = Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(60.0));
        let _: &mut LayoutStyle = pe_s
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(20.0))
            .set_top(Some(20.0))
            .set_z_index(20);
        let _: &mut PaintStyle = pe_s.get_mut_paint().set_pointer_events(PointerEvents::None);
        let pe_none: NodeId = ctx.view(pe_s);
        ctx.set_a11y(pe_none, with_test_id(A11yRole::Group, "Pass", "ht.pe_none"));
        let mut hid_s: Style = Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(60.0));
        let _: &mut LayoutStyle = hid_s.get_mut_layout().set_display(Display::None);
        let hidden: NodeId = ctx.view(hid_s);
        ctx.set_a11y(hidden, with_test_id(A11yRole::Group, "Hidden", "ht.hidden"));
        let mut clip_box_s: Style = Style::default()
            .width(Length::Number(60.0))
            .height(Length::Number(40.0));
        let _: &mut LayoutStyle = clip_box_s
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(200.0))
            .set_top(Some(20.0))
            .set_overflow(Overflow::Hidden);
        let clip_box: NodeId = ctx.view(clip_box_s);
        let mut clipped_child_s: Style = Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(40.0));
        let _: &mut LayoutStyle = clipped_child_s
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(0.0))
            .set_top(Some(0.0));
        let clipped_child: NodeId = ctx.view(clipped_child_s);
        ctx.set_a11y(
            clipped_child,
            with_test_id(A11yRole::Group, "Clipped", "ht.clipped"),
        );
        ctx.append(clip_box, clipped_child);
        ctx.append(root, back);
        ctx.append(root, front);
        ctx.append(root, pe_none);
        ctx.append(root, hidden);
        ctx.append(root, clip_box);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let front_sel: UiSelector = UiSelector::ByTestId("ht.front".to_string());
    let hit_front: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, 40.0, 40.0, Some(&front_sel));
    assert!(hit_front.get_target_hit());
    assert!(hit_front.get_candidates().iter().any(
        |cand: &AiHitTestCandidate| cand.test_id_value() == Some("ht.front")
            && cand.get_outcome() == "hit"
    ));
    let back_sel: UiSelector = UiSelector::ByTestId("ht.back".to_string());
    let occ_back: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, 40.0, 40.0, Some(&back_sel));
    assert!(!occ_back.get_target_hit());
    assert!(
        occ_back
            .get_candidates()
            .iter()
            .any(
                |cand: &AiHitTestCandidate| cand.test_id_value() == Some("ht.back")
                    && cand.get_outcome() == "occluded"
            )
    );
    let pe_sel: UiSelector = UiSelector::ByTestId("ht.pe_none".to_string());
    let pe_exp: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, 40.0, 40.0, Some(&pe_sel));
    assert!(
        pe_exp
            .get_candidates()
            .iter()
            .any(
                |cand: &AiHitTestCandidate| cand.test_id_value() == Some("ht.pe_none")
                    && cand.get_outcome() == "pointer_events_none"
            )
    );
    let hid_sel: UiSelector = UiSelector::ByTestId("ht.hidden".to_string());
    let hid_exp: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, 40.0, 40.0, Some(&hid_sel));
    assert!(
        hid_exp
            .get_candidates()
            .iter()
            .any(
                |cand: &AiHitTestCandidate| cand.test_id_value() == Some("ht.hidden")
                    && cand.get_outcome() == "display_none"
            )
    );
    let clip_sel: UiSelector = UiSelector::ByTestId("ht.clipped".to_string());
    let clip_exp: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, 290.0, 35.0, Some(&clip_sel));
    assert!(!clip_exp.get_target_hit());
    assert!(
        clip_exp
            .get_candidates()
            .iter()
            .any(
                |cand: &AiHitTestCandidate| cand.test_id_value() == Some("ht.clipped")
                    && cand.get_outcome() == "clipped_out"
            )
    );
    let out_exp: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, 380.0, 280.0, Some(&front_sel));
    assert!(!out_exp.get_target_hit());
    assert!(
        out_exp
            .get_candidates()
            .iter()
            .any(
                |cand: &AiHitTestCandidate| cand.test_id_value() == Some("ht.front")
                    && cand.get_outcome() == "outside_bounds"
            )
    );
}

#[test]
fn automation_verbs_script_steps_and_ai_actions_execute_end_to_end() {
    let mut app: App = diag_app(360, 240);
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicks_cb: Rc<Cell<u32>> = Rc::clone(&clicks);
    let inp_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inp_mount: Rc<Cell<NodeId>> = Rc::clone(&inp_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0))
                .padding(Edges::all(8.0))
                .background(COLOR_WHITE),
        );
        let btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(30.0))
                .background(Color::rgb(220, 230, 245)),
        );
        ctx.set_a11y(btn, with_test_id(A11yRole::Button, "Tap", "verb.btn"));
        ctx.on_click(btn, move |_: &Event| {
            clicks_cb.set(clicks_cb.get().saturating_add(1));
        });
        let inp: NodeId = ctx.input(
            InputNodeState::default(),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(30.0)),
        );
        ctx.set_a11y(inp, with_test_id(A11yRole::TextInput, "Edit", "verb.input"));
        inp_mount.set(inp);
        let scroller: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .height(Length::Number(80.0)),
        );
        ctx.set_a11y(
            scroller,
            with_test_id(A11yRole::ScrollView, "List", "verb.scroll"),
        );
        for idx in 0..10usize {
            let row: NodeId = ctx.text(
                format!("Row {idx}"),
                Style::default().height(Length::Number(32.0)),
            );
            ctx.set_a11y(
                row,
                with_test_id(
                    A11yRole::ListItem,
                    &format!("Row {idx}"),
                    &format!("verb.row.{idx}"),
                ),
            );
            ctx.append(scroller, row);
        }
        ctx.append(root, btn);
        ctx.append(root, inp);
        ctx.append(root, scroller);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let btn_sel: UiSelector = UiSelector::ByTestId("verb.btn".to_string());
    let inp_sel: UiSelector = UiSelector::ByTestId("verb.input".to_string());
    let row8_sel: UiSelector = UiSelector::ByTestId("verb.row.8".to_string());
    {
        let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
        let btn_node: AiLayoutNode = auto.query(&btn_sel).unwrap();
        let center: Point = btn_node.get_screen_bounds().center();
        let _: FrameStats = auto.hover_at(center.get_x(), center.get_y()).unwrap();
        let _: FrameStats = auto
            .double_click_at(center.get_x(), center.get_y())
            .unwrap();
        assert_eq!(clicks.get(), 2);
        auto.assert_bounds(&btn_sel, btn_node.get_screen_bounds(), 0.5)
            .unwrap();
        assert!(
            auto.assert_bounds(&btn_sel, AiRect::new(999.0, 0.0, 1.0, 1.0), 0.5)
                .is_err()
        );
        assert!(
            auto.assert_bounds(&btn_sel, btn_node.get_screen_bounds(), f32::NAN)
                .is_err()
        );
        let _: FrameStats = auto.type_text(&inp_sel, "abcdef").unwrap();
        let inp_id: NodeId = inp_cell.get();
        auto.app_ref().get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(inp_id)
                    && let NodeKind::Input(state) = node.get_mut_kind()
                {
                    let _: &mut InputNodeState = state.set_caret(2);
                }
            },
            (),
        );
        let _: FrameStats = auto.replace_text(&inp_sel, "xyz").unwrap();
        auto.assert_text_equals(&inp_sel, "xyz").unwrap();
        let _: FrameStats = auto.press_chord("Shift+ArrowLeft").unwrap();
        let _: FrameStats = auto.press_chord("Cmd++").unwrap();
        assert!(auto.press_chord("").is_err());
        assert!(auto.press_chord("Ctrl+Shift").is_err());
        assert!(auto.press_chord("A+B").is_err());
        let _: FrameStats = auto.ime_preedit("ni", Some((0, 2))).unwrap();
        let _: FrameStats = auto.ime_commit("Z").unwrap();
        let _: FrameStats = auto.ime_disable().unwrap();
        let _: FrameStats = auto.wheel_at(40.0, 100.0, 0.0, -40.0).unwrap();
        let _: FrameStats = auto.scroll_to_node(&row8_sel).unwrap();
        let scrolled_node: AiLayoutNode = auto.query(&row8_sel).unwrap();
        assert!(scrolled_node.get_screen_bounds().get_y() < 200.0);
        assert_eq!(
            auto.wait_for_text(Some(&row8_sel), "Row 8", true, 3)
                .unwrap(),
            0
        );
        assert_eq!(auto.wait_for_text(None, "Row 8", false, 3).unwrap(), 0);
        assert!(auto.wait_for_text(None, "MissingText999", true, 1).is_err());
        let _: usize = auto.wait_for_idle(5).unwrap();
        let _: FrameStats = auto.set_dpr(2.0).unwrap();
        assert_eq!(auto.app_ref().get_window_state().get_scale_factor(), 2.0);
        let _: FrameStats = auto.set_dpr(f32::NAN).unwrap();
        assert_eq!(auto.app_ref().get_window_state().get_scale_factor(), 1.0);
        auto.assert_no_ghost_diff(1).unwrap();
        assert_eq!(auto.capture_failure_screenshot(false, None).unwrap(), None);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let tmp_path: PathBuf = temp_dir().join("euv-diag-fail-shot-test.ppm");
            let tmp_str: String = tmp_path.to_string_lossy().into_owned();
            let written: Option<String> = auto
                .capture_failure_screenshot(true, Some(&tmp_str))
                .unwrap();
            assert_eq!(written.as_deref(), Some(tmp_str.as_str()));
            assert!(tmp_path.exists());
            drop(fs::remove_file(&tmp_path));
        }
        let script: UiTestScript = UiTestScript::new(
            "verb-script".to_string(),
            vec![
                UiTestStep::HoverAt { x: 10.0, y: 10.0 },
                UiTestStep::DoubleClickAt {
                    x: center.get_x(),
                    y: center.get_y(),
                },
                UiTestStep::WheelAt {
                    x: 40.0,
                    y: 100.0,
                    dx: 0.0,
                    dy: 10.0,
                },
                UiTestStep::ScrollToNode {
                    selector: row8_sel.clone(),
                },
                UiTestStep::ReplaceText {
                    selector: inp_sel.clone(),
                    text: "done".to_string(),
                },
                UiTestStep::PressKeyChord {
                    chord: "Shift+ArrowLeft".to_string(),
                },
                UiTestStep::ImePreedit {
                    text: "a".to_string(),
                    cursor: None,
                },
                UiTestStep::ImeCommit {
                    text: "b".to_string(),
                },
                UiTestStep::ImeDisable,
                UiTestStep::WaitForSelector {
                    selector: btn_sel.clone(),
                    max_frames: 2,
                },
                UiTestStep::WaitForText {
                    selector: Some(row8_sel.clone()),
                    expected: "Row 8".to_string(),
                    exact: true,
                    max_frames: 2,
                },
                UiTestStep::WaitForIdle { max_frames: 4 },
                UiTestStep::SetDpr { scale: 1.5 },
                UiTestStep::AssertBounds {
                    selector: btn_sel.clone(),
                    expected: btn_node.get_screen_bounds(),
                    tolerance_px: 1.0,
                },
                UiTestStep::AssertNoGhostDiff {
                    channel_tolerance: 1,
                },
                UiTestStep::CaptureFailScreenshot {
                    failed: false,
                    path: None,
                },
            ],
        );
        let report: UiTestReport = auto.run_script(&script);
        assert!(report.get_passed(), "{report:?}");
    }
    let batch_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::ExecuteBatch {
            actions: vec![
                AiAction::SetDpr { scale: 1.0 },
                AiAction::WaitForIdle { max_frames: 3 },
                AiAction::AssertVisible {
                    selector: btn_sel.clone(),
                },
                AiAction::AssertNotVisible {
                    selector: UiSelector::ByTestId("verb.missing".to_string()),
                },
                AiAction::AssertText {
                    selector: row8_sel,
                    expected: "Row".to_string(),
                    exact: false,
                },
                AiAction::AssertNoAnomalies { strict: false },
                AiAction::AssertNoGhostDiff {
                    channel_tolerance: 1,
                },
                AiAction::CaptureFailScreenshot {
                    failed: false,
                    path: None,
                },
            ],
            step_after_each: false,
            include_snapshot: false,
        },
    );
    assert!(batch_resp.get_ok(), "{batch_resp:?}");
    assert_eq!(batch_resp.get_data()["ok"], true);
    let audit_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::AuditAnomalies {
            strict: false,
            include_ghost_diff: true,
            channel_tolerance: 1,
        },
    );
    assert!(audit_resp.get_ok());
    let shot_skip: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::CaptureScreenshot {
            only_on_failure: true,
            failed: false,
            path: None,
            strict_anomalies: false,
        },
    );
    assert!(shot_skip.get_ok());
    assert_eq!(shot_skip.get_data()["captured"], false);
    assert_eq!(shot_skip.get_data()["reason"], "skipped_no_failure");
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn dev_bridge_serves_diagnostics_hit_test_anomalies_and_gates_screenshot_in_read_only() {
    let mut app: App = diag_app(320, 200);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0))
                .background(COLOR_WHITE),
        )
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start_read_only("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    fn send_raw_http(
        addr: &str,
        bridge_ref: &mut DevAutomationBridge,
        app_ref: &mut App,
        raw_req: String,
    ) -> String {
        let addr_clone: String = addr.to_string();
        let handle: JoinHandle<String> = Builder::new()
            .name("diag-http-test".to_string())
            .spawn(move || {
                let mut stream: TcpStream = TcpStream::connect(&addr_clone).unwrap();
                stream.write_all(raw_req.as_bytes()).unwrap();
                stream.flush().unwrap();
                let mut buf: Vec<u8> = Vec::new();
                let _: usize = stream.read_to_end(&mut buf).unwrap();
                String::from_utf8_lossy(&buf).into_owned()
            })
            .unwrap();
        for _ in 0..80usize {
            let _: usize = bridge_ref.poll(app_ref);
            if handle.is_finished() {
                break;
            }
            sleep(Duration::from_millis(5));
        }
        handle.join().unwrap()
    }
    for path in [
        "/ai/diagnostics",
        "/ai/diagnostics?layout=true&x=10&y=10",
        "/ai/hit-test?x=10&y=10",
        "/ai/anomalies?strict=false&ghost=false",
    ] {
        let req: String =
            format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n");
        let resp: String = send_raw_http(&addr, &mut bridge, &mut app, req);
        assert!(resp.contains("200 OK"), "{path}: {resp}");
    }
    let ht_body: &str =
        "{\"x\":10.0,\"y\":10.0,\"selector\":{\"type\":\"ByKind\",\"value\":\"View\"}}";
    let ht_post: String = format!(
        "POST /ai/hit-test HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{ht_body}",
        ht_body.len()
    );
    let ht_resp: String = send_raw_http(&addr, &mut bridge, &mut app, ht_post);
    assert!(ht_resp.contains("200 OK"), "{ht_resp}");
    let body: &str = "{\"op\":\"CaptureScreenshot\",\"only_on_failure\":false,\"failed\":true}";
    let post_req: String = format!(
        "POST /ai/query HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let denied: String = send_raw_http(&addr, &mut bridge, &mut app, post_req);
    assert!(
        denied.contains("401 Unauthorized") || denied.contains("403 Forbidden"),
        "{denied}"
    );
    let _session: DevBridgeSession =
        bridge.issue_session("s1", "tok-secret-1", DevBridgeCapability::ReadOnly, 60_000);
    for path in ["/ai/diagnostics", "/ai/hit-test?x=1&y=1", "/ai/anomalies"] {
        let req: String = format!(
            "GET {path} HTTP/1.1\r\nHost: {addr}\r\n{DEV_BRIDGE_HEADER_SESSION_TOKEN}: bad-token\r\nConnection: close\r\n\r\n"
        );
        let resp: String = send_raw_http(&addr, &mut bridge, &mut app, req);
        assert!(
            resp.contains("401 Unauthorized") || resp.contains("403 Forbidden"),
            "{path}: {resp}"
        );
    }
}

#[test]
fn diagnostics_covers_accessors_labels_multiline_caret_portals_and_all_ai_actions() {
    let mut app: App = diag_app(480, 420);
    let text_sig: Signal<String> = Signal::new("Initial".to_string());
    let text_mount: Signal<String> = text_sig;
    let ml_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ml_mount: Rc<Cell<NodeId>> = Rc::clone(&ml_cell);
    let long_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let long_mount: Rc<Cell<NodeId>> = Rc::clone(&long_cell);
    let portal_inp_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let portal_inp_mount: Rc<Cell<NodeId>> = Rc::clone(&portal_inp_cell);
    let root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_mount: Rc<Cell<NodeId>> = Rc::clone(&root_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(480.0))
                .height(Length::Number(420.0))
                .background(COLOR_WHITE),
        );
        root_mount.set(root);
        let dyn_t: NodeId = ctx.reactive_text(Style::default(), move || text_mount.get());
        ctx.append(root, dyn_t);
        let scaled: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(20.0))
                .transform(Transform2D::new(2.0, 3.0, 1.5, 1.2, 0.0)),
        );
        ctx.append(root, scaled);
        let mut ml_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = ml_state
            .set_multiline(true)
            .set_value("alpha\nbeta\ngamma".to_string())
            .set_caret(6)
            .set_selection_anchor(Some(2));
        let ml_inp: NodeId = ctx.input(
            ml_state,
            Style::default()
                .width(Length::Number(140.0))
                .height(Length::Number(60.0))
                .focus_ring(Border::new(1.0, Color::rgb(10, 20, 30))),
        );
        ctx.set_a11y(ml_inp, with_test_id(A11yRole::TextInput, "", "cov.ml"));
        ml_mount.set(ml_inp);
        ctx.append(root, ml_inp);
        let mut ml2_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = ml2_state
            .set_multiline(true)
            .set_value("alpha\nbeta\ngamma".to_string())
            .set_caret(8)
            .set_selection_anchor(Some(2));
        let ml2_inp: NodeId = ctx.input(
            ml2_state,
            Style::default()
                .width(Length::Number(140.0))
                .height(Length::Number(60.0)),
        );
        ctx.set_a11y(ml2_inp, with_test_id(A11yRole::TextInput, "", "cov.ml2"));
        ctx.append(root, ml2_inp);
        let mut pwd_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = pwd_state
            .set_password(true)
            .set_value("topsecret".to_string())
            .set_preedit("pw".to_string());
        let pwd_inp: NodeId = ctx.input(
            pwd_state,
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(20.0)),
        );
        ctx.set_a11y(
            pwd_inp,
            with_test_id(A11yRole::TextInput, "", "cov.password"),
        );
        ctx.append(root, pwd_inp);
        let tiny_inp: NodeId = ctx.input(
            InputNodeState::default(),
            Style::default()
                .width(Length::Number(4.0))
                .height(Length::Number(2.0)),
        );
        ctx.append(root, tiny_inp);
        let mut long_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = long_state
            .set_value("abcdefghijklmnopqrstuvwxyz0123456789".to_string())
            .set_caret(36);
        let long_inp: NodeId = ctx.input(
            long_state,
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(20.0)),
        );
        ctx.set_a11y(long_inp, with_test_id(A11yRole::TextInput, "", "cov.long"));
        long_mount.set(long_inp);
        ctx.append(root, long_inp);
        let mut sec_t_style: Style = Style::default()
            .width(Length::Number(60.0))
            .height(Length::Number(16.0));
        let _: &mut LayoutStyle = sec_t_style
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(300.0))
            .set_top(Some(10.0));
        let sec_t: NodeId = ctx.text("token-value".to_string(), sec_t_style);
        ctx.set_a11y(sec_t, with_test_id(A11yRole::Group, "", "cov.secret_text"));
        ctx.append(root, sec_t);
        let cursors: [CursorIcon; 9] = [
            CursorIcon::Crosshair,
            CursorIcon::Move,
            CursorIcon::NotAllowed,
            CursorIcon::ColResize,
            CursorIcon::RowResize,
            CursorIcon::EResize,
            CursorIcon::WResize,
            CursorIcon::Grab,
            CursorIcon::Grabbing,
        ];
        for cur in cursors {
            let mut cs: Style = Style::default()
                .width(Length::Number(4.0))
                .height(Length::Number(4.0))
                .cursor(cur);
            let _: &mut LayoutStyle = cs.get_mut_layout().set_display(Display::Block);
            let _: &mut TextStyle = cs.get_mut_text().set_weight(FontWeight::Light);
            let cnode: NodeId = ctx.view(cs);
            ctx.append(root, cnode);
        }
        let roles: [A11yRole; 3] = [A11yRole::Navigation, A11yRole::Alert, A11yRole::ProgressBar];
        for role in roles {
            let rnode: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(4.0))
                    .height(Length::Number(4.0)),
            );
            ctx.set_a11y(rnode, A11yProps::new(role, "r".to_string()));
            ctx.append(root, rnode);
        }
        let mut p1_s: Style = Style::default()
            .width(Length::Number(50.0))
            .height(Length::Number(30.0));
        let _: &mut LayoutStyle = p1_s
            .get_mut_layout()
            .set_left(Some(10.0))
            .set_top(Some(250.0))
            .set_z_index(10);
        let p1: NodeId = ctx.portal(p1_s);
        let p_inp: NodeId = ctx.input(
            InputNodeState::default(),
            Style::default()
                .width(Length::Number(30.0))
                .height(Length::Number(20.0))
                .focus_ring(Border::new(1.0, Color::rgb(1, 2, 3))),
        );
        portal_inp_mount.set(p_inp);
        ctx.append(p1, p_inp);
        let mut p2_s: Style = Style::default()
            .width(Length::Number(50.0))
            .height(Length::Number(30.0));
        let _: &mut LayoutStyle = p2_s
            .get_mut_layout()
            .set_left(Some(10.0))
            .set_top(Some(250.0))
            .set_z_index(20);
        let p2: NodeId = ctx.portal(p2_s);
        ctx.append(root, p1);
        ctx.append(root, p2);
        let mut outer_clip_s: Style = Style::default()
            .width(Length::Number(60.0))
            .height(Length::Number(40.0));
        let _: &mut LayoutStyle = outer_clip_s
            .get_mut_layout()
            .set_position(Position::Absolute)
            .set_left(Some(350.0))
            .set_top(Some(100.0))
            .set_overflow(Overflow::Hidden);
        let outer_clip: NodeId = ctx.view(outer_clip_s);
        let mut inner_clip_s: Style = Style::default()
            .width(Length::Number(30.0))
            .height(Length::Number(20.0));
        let _: &mut LayoutStyle = inner_clip_s.get_mut_layout().set_overflow(Overflow::Hidden);
        let inner_clip: NodeId = ctx.view(inner_clip_s);
        ctx.append(outer_clip, inner_clip);
        ctx.append(root, outer_clip);
        let mut hid_p_s: Style = Style::default()
            .width(Length::Number(20.0))
            .height(Length::Number(20.0));
        let _: &mut LayoutStyle = hid_p_s.get_mut_layout().set_display(Display::None);
        let hid_p: NodeId = ctx.view(hid_p_s);
        let hid_c: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(10.0))
                .height(Length::Number(10.0)),
        );
        ctx.set_a11y(hid_c, with_test_id(A11yRole::Group, "hc", "cov.hid_child"));
        ctx.append(hid_p, hid_c);
        ctx.append(root, hid_p);
        let mut pe_p_s: Style = Style::default()
            .width(Length::Number(20.0))
            .height(Length::Number(20.0));
        let _: &mut PaintStyle = pe_p_s
            .get_mut_paint()
            .set_pointer_events(PointerEvents::None);
        let pe_p: NodeId = ctx.view(pe_p_s);
        let pe_c: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(10.0))
                .height(Length::Number(10.0)),
        );
        ctx.set_a11y(pe_c, with_test_id(A11yRole::Group, "pc", "cov.pe_child"));
        ctx.append(pe_p, pe_c);
        ctx.append(root, pe_p);
        let zero_op: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(20.0))
                .height(Length::Number(20.0))
                .opacity(0.0),
        );
        ctx.set_a11y(zero_op, with_test_id(A11yRole::Group, "zo", "cov.zero_op"));
        ctx.append(root, zero_op);
        let unmeas: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(0.0))
                .height(Length::Number(0.0)),
        );
        ctx.set_a11y(unmeas, with_test_id(A11yRole::Group, "um", "cov.unmeas"));
        ctx.append(root, unmeas);
        let mut hscroll_s: Style = Style::default()
            .width(Length::Number(40.0))
            .height(Length::Number(20.0));
        let _: &mut LayoutStyle = hscroll_s
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_overflow(Overflow::Scroll);
        let hscroll: NodeId = ctx.scroll_view(hscroll_s);
        let mut h_a_s: Style = Style::default()
            .width(Length::Number(80.0))
            .height(Length::Number(16.0));
        let _: &mut LayoutStyle = h_a_s.get_mut_layout().set_flex_shrink(0.0);
        let h_a: NodeId = ctx.text("Left".to_string(), h_a_s);
        let mut h_b_s: Style = Style::default()
            .width(Length::Number(80.0))
            .height(Length::Number(16.0));
        let _: &mut LayoutStyle = h_b_s.get_mut_layout().set_flex_shrink(0.0);
        let h_b: NodeId = ctx.text("RightTarget".to_string(), h_b_s);
        ctx.set_a11y(h_b, with_test_id(A11yRole::Group, "rt", "cov.hright"));
        ctx.append(hscroll, h_a);
        ctx.append(hscroll, h_b);
        ctx.append(root, hscroll);
        let deg_cfg: SceneErrorBoundaryConfig =
            SceneErrorBoundaryConfig::named("eb-deg").with_max_consecutive_faults(2);
        let deg_eb: NodeId = ctx.mount_error_boundary(
            deg_cfg,
            || -> NodeId {
                panic!("deg-once");
            },
            |_: &FaultRecord, _: ErrorBoundaryTelemetry, _: ErrorBoundaryRetryHandle| {
                let mut inner: Context = Context::current();
                inner.text("deg-fb".to_string(), Style::default())
            },
        );
        ctx.append(root, deg_eb);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = text_sig.set("Updated".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let ml_id: NodeId = ml_cell.get();
    let long_id: NodeId = long_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(ml_id, Point::new(f32::NAN, f32::NAN));
            let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(long_id));
            if let Some(node) = tree.get_node_mut(long_id) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focused(true);
            }
        },
        (),
    );
    let diag: AiDebugDiagnostics = AiSchemaProtocol::inspect_diagnostics(&app, None, true, None, 0);
    let _: Option<AiRect> = diag.get_damage().bounds_value();
    let tree: &AiLayoutNode = diag.layout_tree_value().unwrap();
    let ml_node: &AiLayoutNode = &tree.find_matches(&UiSelector::ByTestId("cov.ml".to_string()))[0];
    assert!(ml_node.focus_ring_value().is_some());
    assert_eq!(
        ml_node
            .caret_selection_value()
            .unwrap()
            .get_selection_bounds()
            .len(),
        1
    );
    let ml2_node: &AiLayoutNode =
        &tree.find_matches(&UiSelector::ByTestId("cov.ml2".to_string()))[0];
    assert_eq!(
        ml2_node
            .caret_selection_value()
            .unwrap()
            .get_selection_bounds()
            .len(),
        2
    );
    let pwd_node: &AiLayoutNode =
        &tree.find_matches(&UiSelector::ByTestId("cov.password".to_string()))[0];
    assert_eq!(
        pwd_node
            .caret_selection_value()
            .unwrap()
            .preedit_text_value(),
        Some(AI_SCHEMA_REDACTED_VALUE)
    );
    assert_eq!(
        pwd_node
            .caret_selection_value()
            .unwrap()
            .selection_char_range(),
        None
    );
    assert!(
        diag.get_error_boundaries()
            .iter()
            .any(|eb: &AiErrorBoundarySummary| eb.get_state() == "Degraded")
    );
    let p_inp_id: NodeId = portal_inp_cell.get();
    app.get_scene().with_write(
        |tree_ref: &mut SceneTree| {
            let _: &mut FocusManager = tree_ref.get_mut_focus().set_focused(Some(p_inp_id));
        },
        (),
    );
    assert!(
        AiSchemaProtocol::inspect_diagnostics(&app, None, false, None, 0)
            .focus_ring_value()
            .is_some()
    );
    for (tid, expected_out) in [
        ("cov.hid_child", "display_none"),
        ("cov.pe_child", "pointer_events_none"),
        ("cov.zero_op", "zero_opacity"),
        ("cov.unmeas", "unmeasured"),
    ] {
        let sel: UiSelector = UiSelector::ByTestId(tid.to_string());
        let exp: AiHitTestExplanation =
            AiSchemaProtocol::explain_hit_test_at(&app, 15.0, 260.0, Some(&sel));
        assert!(exp.target_selector_value().is_some());
        assert!(exp.target_node_index_value().is_some());
        let cand: &AiHitTestCandidate = exp
            .get_candidates()
            .iter()
            .find(|cand_ref: &&AiHitTestCandidate| cand_ref.test_id_value() == Some(tid))
            .unwrap();
        assert_eq!(cand.get_outcome(), expected_out);
        let _: Option<&str> = cand.label_value();
        let _: Option<AiRect> = cand.clip_bounds_value();
    }
    let nth_sel: UiSelector = UiSelector::Nth {
        inner: Box::new(UiSelector::ByKind("View".to_string())),
        index: 1,
    };
    assert!(AiSchemaProtocol::find_first_raw_node_id(&app, &nth_sel).is_some());
    let missing_sel: UiSelector = UiSelector::ByTestId("cov.does_not_exist".to_string());
    let _: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, 5.0, 5.0, Some(&missing_sel));
    let _: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, -50.0, -50.0, Some(&missing_sel));
    let _: AiHitTestExplanation = AiSchemaProtocol::explain_hit_test_at(&app, -50.0, -50.0, None);
    let _: AiHitTestResult = AiSchemaProtocol::hit_test_at(&app, 310.0, 15.0);
    let _: AiHitTestResult = AiSchemaProtocol::hit_test_at(&app, -50.0, -50.0);
    let _: AiHitTestExplanation = AiSchemaProtocol::explain_hit_test_at(&app, 310.0, 15.0, None);
    let pwd_pt: Point = pwd_node.get_screen_bounds().center();
    let _: AiHitTestResult = AiSchemaProtocol::hit_test_at(&app, pwd_pt.get_x(), pwd_pt.get_y());
    let _: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, pwd_pt.get_x(), pwd_pt.get_y(), None);
    let ml_pt: Point = ml_node.get_screen_bounds().center();
    let _: AiHitTestResult = AiSchemaProtocol::hit_test_at(&app, ml_pt.get_x(), ml_pt.get_y());
    let _: AiHitTestExplanation =
        AiSchemaProtocol::explain_hit_test_at(&app, ml_pt.get_x(), ml_pt.get_y(), None);
    let mut no_fb_rc: RenderConfig = RenderConfig::software();
    let _: &mut RenderConfig = no_fb_rc.set_direct_gpu_present(true);
    let mut no_fb_win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = no_fb_win.set_size(64, 64).set_render(no_fb_rc);
    let mut no_fb_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = no_fb_cfg.set_window(no_fb_win);
    let no_fb_app: App = App::headless(no_fb_cfg).unwrap();
    let no_fb_shot: AiScreenshotCaptureResult =
        AiSchemaProtocol::capture_screenshot_result(&no_fb_app, false, true, None, false);
    assert!(!no_fb_shot.get_captured());
    assert_eq!(no_fb_shot.path_value(), None);
    #[cfg(not(target_arch = "wasm32"))]
    assert_eq!(no_fb_shot.get_reason(), "no_framebuffer");
    #[cfg(not(target_arch = "wasm32"))]
    {
        let shot_path: PathBuf = temp_dir().join("euv-cov-shot.ppm");
        let shot_str: String = shot_path.to_string_lossy().into_owned();
        let ok_shot: AiScreenshotCaptureResult =
            AiSchemaProtocol::capture_screenshot_result(&app, false, true, Some(&shot_str), true);
        assert!(ok_shot.get_captured());
        assert_eq!(ok_shot.path_value(), Some(shot_str.as_str()));
        drop(fs::remove_file(&shot_path));
    }
    let _: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::CheckActionable {
            selector: missing_sel.clone(),
        },
    );
    let _: AiSchemaResponse =
        AiSchemaProtocol::handle(&mut app, AiSchemaRequest::HitTest { x: 5.0, y: 5.0 });
    let _: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::AuditAnomalies {
            strict: true,
            include_ghost_diff: false,
            channel_tolerance: 1,
        },
    );
    let _: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::RunTestScript {
            script: UiTestScript::new("empty".to_string(), Vec::new()),
        },
    );
    let _: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::RunE2eFlow {
            flow: Box::new(OrderWorkspaceFixture::happy_path_flow_with_load_timeout(1)),
            run_id: String::new(),
            app_build: String::new(),
        },
    );
    let _: AiSchemaResponse = AiSchemaProtocol::handle(&mut app, AiSchemaRequest::PanicForensics);
    let mut act_app: App = diag_app(320, 160);
    let _: NodeId = act_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(160.0))
                .padding(Edges::all(8.0))
                .background(COLOR_WHITE),
        );
        let btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(100.0))
                .height(Length::Number(40.0)),
        );
        let btn_lbl: NodeId = ctx.text("Run".to_string(), Style::default());
        ctx.append(btn, btn_lbl);
        ctx.set_a11y(btn, with_test_id(A11yRole::Button, "Run", "act.btn"));
        let inp: NodeId = ctx.input(
            InputNodeState::default(),
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(40.0)),
        );
        ctx.set_a11y(inp, with_test_id(A11yRole::TextInput, "Input", "act.inp"));
        ctx.append(root, btn);
        ctx.append(root, inp);
        root
    });
    let _: FrameStats = act_app.step_frame().unwrap();
    let b_sel: UiSelector = UiSelector::ByTestId("act.btn".to_string());
    let i_sel: UiSelector = UiSelector::ByTestId("act.inp".to_string());
    let batch_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut act_app,
        AiSchemaRequest::ExecuteBatch {
            actions: vec![
                AiAction::RightClick {
                    selector: b_sel.clone(),
                },
                AiAction::RightClickAt { x: 16.0, y: 16.0 },
                AiAction::DoubleClickAt { x: 16.0, y: 16.0 },
                AiAction::HoverAt { x: 16.0, y: 16.0 },
                AiAction::WheelAt {
                    x: 16.0,
                    y: 16.0,
                    dx: 0.0,
                    dy: 0.0,
                },
                AiAction::ScrollToNode {
                    selector: b_sel.clone(),
                },
                AiAction::ReplaceText {
                    selector: i_sel.clone(),
                    text: "hi".to_string(),
                },
                AiAction::WaitForSelector {
                    selector: b_sel.clone(),
                    max_frames: 1,
                },
                AiAction::WaitForText {
                    selector: Some(i_sel.clone()),
                    expected: "h".to_string(),
                    exact: false,
                    max_frames: 1,
                },
                AiAction::AssertText {
                    selector: i_sel.clone(),
                    expected: "hi".to_string(),
                    exact: true,
                },
                AiAction::AssertText {
                    selector: i_sel,
                    expected: "h".to_string(),
                    exact: false,
                },
                AiAction::AssertBounds {
                    selector: b_sel,
                    expected: AiRect::new(8.0, 8.0, 100.0, 40.0),
                    tolerance_px: 2.0,
                },
                AiAction::AssertNoAnomalies { strict: false },
                AiAction::PressKeyWithModifiers {
                    key: "a".to_string(),
                    shift: false,
                    ctrl: false,
                    alt: true,
                    meta: false,
                },
                AiAction::PressKeyChord {
                    chord: "+".to_string(),
                },
                AiAction::ImePreedit {
                    text: "x".to_string(),
                    cursor: None,
                },
                AiAction::ImeCommit {
                    text: "y".to_string(),
                },
                AiAction::ImeDisable,
                AiAction::SetDpr { scale: 1.5 },
            ],
            step_after_each: true,
            include_snapshot: false,
        },
    );
    assert!(batch_resp.get_ok());
    assert_eq!(
        batch_resp.get_data()["ok"],
        true,
        "{}",
        batch_resp.get_data()
    );
    let strict_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut act_app,
        AiSchemaRequest::ExecuteBatch {
            actions: vec![AiAction::AssertNoAnomalies { strict: true }],
            step_after_each: false,
            include_snapshot: false,
        },
    );
    assert!(strict_resp.get_ok());
    #[cfg(not(target_arch = "wasm32"))]
    {
        let act_shot_path: PathBuf = temp_dir().join("euv-cov-act-shot.ppm");
        let act_shot_str: String = act_shot_path.to_string_lossy().into_owned();
        let shot_batch: AiSchemaResponse = AiSchemaProtocol::handle(
            &mut act_app,
            AiSchemaRequest::ExecuteBatch {
                actions: vec![AiAction::CaptureFailScreenshot {
                    failed: true,
                    path: Some(act_shot_str),
                }],
                step_after_each: false,
                include_snapshot: false,
            },
        );
        assert!(shot_batch.get_ok());
        assert_eq!(
            shot_batch.get_data()["ok"],
            true,
            "{}",
            shot_batch.get_data()
        );
        assert!(act_shot_path.exists());
        drop(fs::remove_file(&act_shot_path));
    }
    let defer_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut act_app,
        AiSchemaRequest::ExecuteBatch {
            actions: vec![
                AiAction::SetDpr { scale: f32::NAN },
                AiAction::SetDpr { scale: 2.0 },
            ],
            step_after_each: false,
            include_snapshot: false,
        },
    );
    assert!(defer_resp.get_ok());
    assert_eq!(defer_resp.get_data()["ok"], true);
    let mut fresh_app: App = diag_app(160, 120);
    let _: NodeId = fresh_app.mount(|| {
        let mut ctx: Context = Context::current();
        ctx.view(
            Style::default()
                .width(Length::Number(160.0))
                .height(Length::Number(120.0))
                .background(COLOR_WHITE),
        )
    });
    let _: FrameStats = fresh_app.step_frame().unwrap();
    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut fresh_app);
    let _: FrameStats = auto.press_chord("+").unwrap();
    let _: FrameStats = auto.press_chord("Ctrl+ +Alt+a").unwrap();
    let _: FrameStats = auto.ime_preedit("en", None).unwrap();
    assert!(auto.scroll_to_node(&missing_sel).is_err());
    auto.assert_update_no_ghost_diff(1, |_: &mut App| {})
        .unwrap();
    let _: Result<(), AutomationError> = auto.assert_no_ui_anomalies_strict();
    let _: UiTestReport = auto.run_script(&UiTestScript::new(
        "strict".to_string(),
        vec![UiTestStep::AssertNoUiAnomaliesStrict],
    ));
    let _: FrameStats = auto.resize(160, 120, 1.0).unwrap();
    let _: FrameStats = auto.set_theme(ThemeMode::Dark).unwrap();
    let _: FrameStats = auto.step().unwrap();
    let _: FrameStats = auto.step().unwrap();
    let mut h_auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    let _: FrameStats = h_auto
        .scroll_to_node(&UiSelector::ByTestId("cov.hright".to_string()))
        .unwrap();
    let r_id: NodeId = root_cell.get();
    h_auto.app_ref().get_scene().with_write(
        |tree_ref: &mut SceneTree| {
            let _: bool = tree_ref.mutate_style(r_id, |st: &mut Style| {
                let _: &mut PaintStyle = st
                    .get_mut_paint()
                    .set_background(Some(Color::rgb(200, 10, 10)));
            });
        },
        (),
    );
    assert!(h_auto.assert_no_ghost_diff(1).is_err());
}
