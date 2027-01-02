use super::*;

fn diag_app(width: u32, height: u32) -> App {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).unwrap()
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
        let mut tripped_cfg: SceneErrorBoundaryConfig =
            SceneErrorBoundaryConfig::named("eb-tripped");
        let _: &mut SceneErrorBoundaryConfig = tripped_cfg.set_max_consecutive_faults(1);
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
        for _ in 0..500usize {
            let _: usize = bridge_ref.poll(app_ref);
            if handle.is_finished() {
                break;
            }
            sleep(Duration::from_millis(10));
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
        let mut deg_cfg: SceneErrorBoundaryConfig = SceneErrorBoundaryConfig::named("eb-deg");
        let _: &mut SceneErrorBoundaryConfig = deg_cfg.set_max_consecutive_faults(2);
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
    let _: &mut AppConfig = no_fb_cfg.set_mode(AppMode::Headless);
    let no_fb_app: App = App::new(no_fb_cfg).unwrap();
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

#[test]
fn compact_snapshot_preserves_stable_refs_emits_semantic_diffs_and_truncates() {
    let mut app: App = diag_app(480, 320);
    let long_initial: String = format!("Prefix\t{}", "x".repeat(130));
    let text_sig: Signal<String> = Signal::new(long_initial);
    let text_mount: Signal<String> = text_sig;
    let root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_mount: Rc<Cell<NodeId>> = Rc::clone(&root_cell);
    let save_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let save_mount: Rc<Cell<NodeId>> = Rc::clone(&save_cell);
    let rem_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let rem_mount: Rc<Cell<NodeId>> = Rc::clone(&rem_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(480.0))
                .height(Length::Number(320.0))
                .background(COLOR_WHITE),
        );
        root_mount.set(root);
        let wrapper: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(460.0))
                .height(Length::Number(220.0)),
        );
        let mut hid_style: Style = Style::default();
        let _: &mut LayoutStyle = hid_style.get_mut_layout().set_display(Display::None);
        let hidden: NodeId = ctx.text("HiddenNode".to_string(), hid_style);
        let save_btn: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(80.0))
                .height(Length::Number(24.0)),
        );
        ctx.set_a11y(
            save_btn,
            with_test_id(A11yRole::Button, "Save \"Now\"\n\\fast", "cmp.save"),
        );
        save_mount.set(save_btn);
        let dyn_txt: NodeId = ctx.reactive_text(Style::default(), move || text_mount.get());
        ctx.set_a11y(dyn_txt, with_test_id(A11yRole::Group, "   ", "cmp.dyn"));
        let mut inp_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = inp_state
            .set_value("abc".to_string())
            .set_placeholder("Type here".to_string())
            .set_disabled(true);
        let inp: NodeId = ctx.input(
            inp_state,
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(24.0)),
        );
        ctx.set_a11y(inp, with_test_id(A11yRole::TextInput, "Field", "cmp.inp"));
        let mut pwd_state: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = pwd_state
            .set_password(true)
            .set_value("secret-123".to_string());
        let pwd: NodeId = ctx.input(
            pwd_state,
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(24.0)),
        );
        ctx.set_a11y(pwd, with_test_id(A11yRole::TextInput, "Pass", "cmp.pwd"));
        let rem: NodeId = ctx.text("RemoveMe".to_string(), Style::default());
        ctx.set_a11y(rem, with_test_id(A11yRole::Group, "RemoveMe", "cmp.rem"));
        rem_mount.set(rem);
        let mut sc_style: Style = Style::default()
            .column()
            .width(Length::Number(120.0))
            .height(Length::Number(40.0));
        let _: &mut LayoutStyle = sc_style.get_mut_layout().set_overflow(Overflow::Scroll);
        let sc: NodeId = ctx.scroll_view(sc_style);
        let sc_child: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(200.0))
                .flex_shrink(0.0),
        );
        let sc_txt: NodeId = ctx.text("InsideScroll".to_string(), Style::default());
        ctx.append(sc_child, sc_txt);
        ctx.append(sc, sc_child);
        ctx.append(wrapper, hidden);
        ctx.append(wrapper, save_btn);
        ctx.append(wrapper, dyn_txt);
        ctx.append(wrapper, inp);
        ctx.append(wrapper, pwd);
        ctx.append(wrapper, rem);
        ctx.append(wrapper, sc);
        ctx.append(root, wrapper);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let save_id: NodeId = save_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: &mut FocusManager = tree
                .get_mut_focus()
                .set_focused(Some(save_id))
                .set_hovered(Some(save_id))
                .set_pressed(Some(save_id));
            if let Some(node) = tree.get_node_mut(save_id) {
                let _: &mut InteractionState = node
                    .get_mut_interaction()
                    .set_focused(true)
                    .set_hovered(true)
                    .set_pressed(true);
            }
        },
        (),
    );
    let mut tracker: AiCompactTracker = AiCompactTracker::default();
    let full_snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot_with_hooks(&app, true, None);
    let full_json: String = to_string(&full_snap).unwrap();
    let c1: AiCompactSnapshot =
        AiSchemaProtocol::compact_snapshot(&app, None, &mut tracker, None, 0, true);
    let rev1: u64 = c1.get_seq();
    assert!(!c1.get_is_diff());
    assert!(!c1.get_requires_full_snapshot());
    assert_eq!(c1.get_base_seq(), 0);
    assert!(!c1.get_truncated());
    assert_eq!(c1.get_remaining_count(), 0);
    assert_eq!(c1.get_total_nodes(), c1.get_nodes().len());
    assert!(c1.get_text().len() * 4 < full_json.len());
    assert!(!c1.get_text().contains("HiddenNode"));
    assert!(!c1.get_text().contains("secret-123"));
    assert!(!c1.get_text().contains('\t'));
    assert!(c1.get_text().contains(AI_SCHEMA_REDACTED_VALUE));
    assert!(c1.get_text().contains("redacted"));
    assert!(c1.get_text().contains("disabled"));
    assert!(c1.get_text().contains("focused"));
    assert!(c1.get_text().contains("hovered"));
    assert!(c1.get_text().contains("pressed"));
    assert!(c1.get_text().contains("scroll=0,0"));
    assert!(c1.get_text().contains("val=\"abc\""));
    assert!(c1.get_text().contains("ph=\"Type here\""));
    assert!(c1.get_text().contains("#cmp.save"));
    assert!(c1.get_text().contains("Save \\\"Now\\\" \\\\fast"));
    assert!(c1.get_text().contains("..."));
    assert!(c1.get_text().contains("  e"));
    let save_node: &AiCompactNode = c1
        .get_nodes()
        .iter()
        .find(|item: &&AiCompactNode| item.get_line().contains("#cmp.save"))
        .unwrap();
    let save_ref: String = save_node.get_ref_id().clone();
    assert_eq!(save_node.get_depth(), 0);
    assert_eq!(
        tracker.resolve_ref(&save_ref),
        Some((save_node.get_node_index(), save_node.get_generation()))
    );
    assert_eq!(tracker.resolve_ref("e99999"), None);
    let rem_ref: String = c1
        .get_nodes()
        .iter()
        .find(|item: &&AiCompactNode| item.get_line().contains("#cmp.rem"))
        .unwrap()
        .get_ref_id()
        .clone();
    let trunc: AiCompactSnapshot =
        AiSchemaProtocol::compact_snapshot(&app, None, &mut tracker, None, 2, false);
    assert!(trunc.get_truncated());
    assert_eq!(trunc.get_remaining_count(), c1.get_total_nodes() - 2);
    assert_eq!(trunc.get_text().lines().count(), 2);
    assert!(trunc.get_nodes().is_empty());
    let same: AiCompactSnapshot =
        AiSchemaProtocol::compact_snapshot(&app, None, &mut tracker, Some(rev1), 0, false);
    assert!(same.get_is_diff());
    assert!(!same.get_requires_full_snapshot());
    assert_eq!(same.get_added_count(), 0);
    assert_eq!(same.get_changed_count(), 0);
    assert_eq!(same.get_removed_count(), 0);
    assert!(same.get_text().is_empty());
    for bad_base in [0u64, 999_999u64] {
        let miss: AiCompactSnapshot =
            AiSchemaProtocol::compact_snapshot(&app, None, &mut tracker, Some(bad_base), 0, false);
        assert!(!miss.get_is_diff());
        assert!(miss.get_requires_full_snapshot());
        assert_eq!(miss.get_base_seq(), bad_base);
        assert!(miss.get_text().contains("#cmp.save"));
    }
    let _: bool = text_sig.set("Updated label".to_string());
    let root_id: NodeId = root_cell.get();
    let rem_id: NodeId = rem_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: bool = tree.mutate_style(rem_id, |st: &mut Style| {
                let _: &mut LayoutStyle = st.get_mut_layout().set_display(Display::None);
            });
            let added: NodeId = tree.create_text("BrandNew".to_string(), Style::default());
            tree.append_child(root_id, added);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let diff: AiCompactSnapshot =
        AiSchemaProtocol::compact_snapshot(&app, None, &mut tracker, Some(rev1), 0, true);
    assert!(diff.get_is_diff());
    assert!(!diff.get_requires_full_snapshot());
    assert!(diff.get_added_count() >= 1);
    assert!(diff.get_changed_count() >= 1);
    assert!(diff.get_removed_count() >= 1);
    assert!(diff.get_text().contains("+ "));
    assert!(diff.get_text().contains("~ "));
    assert!(diff.get_text().contains("- "));
    assert!(diff.get_text().contains("BrandNew"));
    assert!(diff.get_text().contains("Updated label"));
    assert_eq!(
        tracker.resolve_ref(&save_ref),
        Some((save_node.get_node_index(), save_node.get_generation()))
    );
    assert_eq!(tracker.resolve_ref(&rem_ref), None);
    let diff_trunc: AiCompactSnapshot =
        AiSchemaProtocol::compact_snapshot(&app, None, &mut tracker, Some(rev1), 1, false);
    assert!(diff_trunc.get_truncated());
    assert_eq!(diff_trunc.get_text().lines().count(), 1);
    let total_changes: usize =
        diff.get_added_count() + diff.get_changed_count() + diff.get_removed_count();
    assert_eq!(diff_trunc.get_remaining_count(), total_changes - 1);
    let mut ring: AiCompactTracker = AiCompactTracker::default();
    for seq in 1..=18u64 {
        ring.record_snapshot(&full_snap, seq);
    }
    let evicted: AiCompactSnapshot = ring.render_recorded(&full_snap, 18, (Some(1), 0, false));
    assert!(evicted.get_requires_full_snapshot());
    let retained: AiCompactSnapshot = ring.render_recorded(&full_snap, 18, (Some(17), 0, false));
    assert!(retained.get_is_diff());
    assert!(!retained.get_requires_full_snapshot());
    let stateless_resp: AiSchemaResponse = AiSchemaProtocol::handle(
        &mut app,
        AiSchemaRequest::CompactSnapshot {
            diff_since_seq: Some(1),
            max_nodes: 0,
            include_refs: false,
        },
    );
    assert!(stateless_resp.get_ok());
    assert_eq!(stateless_resp.get_data()["requires_full_snapshot"], true);
    let mut delta: AiDeltaTracker = AiDeltaTracker::default();
    let d1: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks_and_delta(
        &mut app,
        AiSchemaRequest::CompactSnapshot {
            diff_since_seq: None,
            max_nodes: 0,
            include_refs: false,
        },
        None,
        Some(&mut delta),
    );
    assert!(d1.get_ok());
    let d1_seq: u64 = d1.get_data()["seq"].as_u64().unwrap();
    let d2: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks_and_delta(
        &mut app,
        AiSchemaRequest::CompactSnapshot {
            diff_since_seq: Some(d1_seq),
            max_nodes: 0,
            include_refs: false,
        },
        None,
        Some(&mut delta),
    );
    assert!(d2.get_ok());
    assert_eq!(d2.get_data()["is_diff"], true);
    assert_eq!(d2.get_data()["requires_full_snapshot"], false);
    let no_tree: AiRuntimeSnapshot = AiSchemaProtocol::snapshot_with_hooks(&app, false, None);
    let empty_c: AiCompactSnapshot = ring.capture(&no_tree, 50, None, 0, false);
    assert_eq!(empty_c.get_total_nodes(), 0);
    assert!(empty_c.get_text().is_empty());
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn dev_bridge_serves_compact_and_diff_observation_and_snapshot_routes() {
    let mut app: App = diag_app(320, 200);
    let label_sig: Signal<String> = Signal::new("StateOne".to_string());
    let label_mount: Signal<String> = label_sig;
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0))
                .background(COLOR_WHITE),
        );
        let txt: NodeId = ctx.reactive_text(Style::default(), move || label_mount.get());
        ctx.append(root, txt);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start_read_only("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    fn send_http(
        addr: &str,
        bridge_ref: &mut DevAutomationBridge,
        app_ref: &mut App,
        raw_req: String,
    ) -> String {
        let addr_clone: String = addr.to_string();
        let handle: JoinHandle<String> = Builder::new()
            .name("compact-http-test".to_string())
            .spawn(move || {
                let mut stream: TcpStream = TcpStream::connect(&addr_clone).unwrap();
                stream.write_all(raw_req.as_bytes()).unwrap();
                stream.flush().unwrap();
                let mut buf: Vec<u8> = Vec::new();
                let _: usize = stream.read_to_end(&mut buf).unwrap();
                String::from_utf8_lossy(&buf).into_owned()
            })
            .unwrap();
        for _ in 0..500usize {
            let _: usize = bridge_ref.poll(app_ref);
            if handle.is_finished() {
                break;
            }
            sleep(Duration::from_millis(10));
        }
        handle.join().unwrap()
    }
    assert!(bridge.consume_compact_observation(None, 0, false).is_none());
    let empty_obs: String = send_http(
        &addr,
        &mut bridge,
        &mut app,
        format!(
            "GET /ai/observation?compact=true HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    let (_, empty_body): (&str, &str) = empty_obs.split_once("\r\n\r\n").unwrap();
    assert_eq!(from_str::<Value>(empty_body).unwrap()["ok"], false);
    let seq1: u64 = bridge.publish_observation(&app, true);
    let local_c1: AiCompactSnapshot = bridge.consume_compact_observation(None, 0, true).unwrap();
    assert_eq!(local_c1.get_seq(), seq1);
    assert!(!local_c1.get_is_diff());
    assert_eq!(local_c1.get_dropped_since_last_read(), 0);
    assert!(!local_c1.get_gap_detected());
    let _: bool = label_sig.set("StateTwo".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: u64 = bridge.publish_observation(&app, true);
    let _: bool = label_sig.set("StateThree".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let seq3: u64 = bridge.publish_observation(&app, true);
    let diff_resp: String = send_http(
        &addr,
        &mut bridge,
        &mut app,
        format!(
            "GET /ai/observation?diff_since_seq={seq1}&max_nodes=10&include_refs=false HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert!(diff_resp.contains("200 OK"), "{diff_resp}");
    let (_, diff_body): (&str, &str) = diff_resp.split_once("\r\n\r\n").unwrap();
    let diff_json: Value = from_str(diff_body).unwrap();
    assert_eq!(diff_json["ok"], true);
    assert_eq!(diff_json["data"]["seq"], seq3);
    assert_eq!(diff_json["data"]["base_seq"], seq1);
    assert_eq!(diff_json["data"]["is_diff"], true);
    assert_eq!(diff_json["data"]["dropped_since_last_read"], 1);
    assert_eq!(diff_json["data"]["gap_detected"], true);
    assert!(diff_json["data"]["text"].as_str().unwrap().contains("~ "));
    assert!(
        diff_json["data"]["text"]
            .as_str()
            .unwrap()
            .contains("StateThree")
    );
    let legacy_obs: String = send_http(
        &addr,
        &mut bridge,
        &mut app,
        format!("GET /ai/observation HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
    );
    let (_, legacy_body): (&str, &str) = legacy_obs.split_once("\r\n\r\n").unwrap();
    let legacy_json: Value = from_str(legacy_body).unwrap();
    assert_eq!(legacy_json["data"]["observation_seq"], seq3);
    assert!(legacy_json["data"].get("is_diff").is_none());
    let snap_c: String = send_http(
        &addr,
        &mut bridge,
        &mut app,
        format!(
            "GET /ai/snapshot?compact=true&include_refs=true HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert!(snap_c.contains("200 OK"), "{snap_c}");
    let (_, snap_c_body): (&str, &str) = snap_c.split_once("\r\n\r\n").unwrap();
    let snap_c_json: Value = from_str(snap_c_body).unwrap();
    let snap_rev: u64 = snap_c_json["data"]["seq"].as_u64().unwrap();
    assert_eq!(snap_c_json["data"]["is_diff"], false);
    assert!(!snap_c_json["data"]["nodes"].as_array().unwrap().is_empty());
    let snap_v2_c: String = send_http(
        &addr,
        &mut bridge,
        &mut app,
        format!(
            "GET /ai/snapshot/v2?compact=true&diff_since_seq={snap_rev} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
        ),
    );
    assert!(snap_v2_c.contains("200 OK"), "{snap_v2_c}");
    let (_, snap_v2_body): (&str, &str) = snap_v2_c.split_once("\r\n\r\n").unwrap();
    let snap_v2_json: Value = from_str(snap_v2_body).unwrap();
    assert_eq!(snap_v2_json["data"]["is_diff"], true);
    assert_eq!(snap_v2_json["data"]["requires_full_snapshot"], false);
    for legacy_path in ["/ai/snapshot", "/ai/snapshot/v2"] {
        let resp: String = send_http(
            &addr,
            &mut bridge,
            &mut app,
            format!("GET {legacy_path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"),
        );
        assert!(resp.contains("200 OK"), "{legacy_path}: {resp}");
        let (_, body): (&str, &str) = resp.split_once("\r\n\r\n").unwrap();
        assert!(
            from_str::<Value>(body).unwrap()["data"]
                .get("is_diff")
                .is_none()
        );
    }
    let query_body: &str = "{\"op\":\"CompactSnapshot\",\"max_nodes\":3}";
    let query_resp: String = send_http(
        &addr,
        &mut bridge,
        &mut app,
        format!(
            "POST /ai/query HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{query_body}",
            query_body.len()
        ),
    );
    assert!(query_resp.contains("200 OK"), "{query_resp}");
    let (_, q_body): (&str, &str) = query_resp.split_once("\r\n\r\n").unwrap();
    assert_eq!(from_str::<Value>(q_body).unwrap()["ok"], true);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn vscode_icon_theme_in_memory_bundle_and_parts_mount_without_disk() {
    ReactiveRuntime::reset();
    assert!(VscodeIconTheme::from_memory_bundle(&[]).is_none());
    assert!(VscodeIconTheme::from_memory_bundle(b"NOPE0000").is_none());
    let mem_bundle: VscodeIconTheme =
        VscodeIconTheme::from_memory_bundle(VSCODE_ICONS_BUNDLE_BYTES).unwrap();
    let rust_path: &PathBuf = mem_bundle
        .resolve_file_icon_path("lib.rs", ThemeMode::Dark)
        .unwrap();
    assert!(mem_bundle.lookup_inline_svg(rust_path).is_some());
    let rust_icon: VscodeRasterIcon = mem_bundle
        .rasterize_theme_svg_icon_for_mode(rust_path, 32, false, ThemeMode::Dark)
        .unwrap();
    assert_eq!(rust_icon.get_width(), 32);
    assert_eq!(rust_icon.get_height(), 32);
    let manifest_json: &str = r#"{"iconDefinitions":{"custom_xyz":{"iconPath":"../../icons/custom_xyz.svg"},"default_f":{"iconPath":"../../icons/default_file.svg"}},"file":"default_f","fileExtensions":{"xyz":"custom_xyz"}}"#;
    let custom_svg: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\"><rect width=\"16\" height=\"16\" fill=\"#38bdf8\"/></svg>";
    let default_svg: &[u8] = b"<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 16 16\"><rect width=\"16\" height=\"16\" fill=\"#c5c5c5\"/></svg>";
    let mut svgs: HashMap<String, Vec<u8>> = HashMap::new();
    let _: Option<Vec<u8>> = svgs.insert("icons/custom_xyz.svg".to_string(), custom_svg.to_vec());
    let _: Option<Vec<u8>> = svgs.insert("default_file.svg".to_string(), default_svg.to_vec());
    let mut custom_theme: VscodeIconTheme =
        VscodeIconTheme::from_memory_parts("mem-test", manifest_json, Some("{}"), svgs);
    custom_theme.register_inline_svg("", Vec::new());
    let xyz_path: &PathBuf = custom_theme
        .resolve_file_icon_path("demo.xyz", ThemeMode::Dark)
        .unwrap();
    assert!(custom_theme.lookup_inline_svg(xyz_path).is_some());
    let xyz_icon: VscodeRasterIcon = custom_theme
        .rasterize_theme_svg_icon_for_mode(xyz_path, 32, false, ThemeMode::Dark)
        .unwrap();
    assert!(xyz_icon.get_pixels().iter().any(|&px: &u8| px > 0));
    let def_path: &PathBuf = custom_theme
        .resolve_file_icon_path("plain.unknown", ThemeMode::Light)
        .unwrap();
    let def_icon: VscodeRasterIcon = custom_theme
        .rasterize_theme_svg_icon_for_mode(def_path, 24, true, ThemeMode::Light)
        .unwrap();
    assert_eq!(def_icon.get_width(), 24);
    assert!(
        custom_theme
            .rasterize_theme_svg_icon_for_mode(xyz_path, 0, false, ThemeMode::Dark)
            .is_none()
    );
    let mut app: App = diag_app(360, 240);
    let theme_for_mount: VscodeIconTheme = custom_theme.clone();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let rows: Vec<EuvVscodeExplorerRow> = vec![
            EuvVscodeExplorerRow::new(
                "src".to_string(),
                "src".to_string(),
                String::new(),
                0,
                true,
                true,
                VscodeGitStatus::Clean,
            ),
            EuvVscodeExplorerRow::new(
                "src/demo.xyz".to_string(),
                "demo.xyz".to_string(),
                String::new(),
                1,
                false,
                false,
                VscodeGitStatus::Modified,
            ),
        ];
        let palette: VscodeExplorerPalette = VscodeExplorerPalette::eva_defaults(ThemeMode::Dark);
        let mounted_rows: Vec<NodeId> = VscodeIconTheme::mount_explorer_rows(
            &rows,
            Some("src/demo.xyz"),
            ThemeMode::Dark,
            palette,
            &theme_for_mount,
            |_: &str, _: bool| {},
        );
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(360.0))
                .height(Length::Number(240.0)),
        );
        ctx.append_many(root, &mounted_rows);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let fb: &Framebuffer = app.get_renderer().framebuffer().unwrap();
    assert!(fb.get_pixels().iter().any(|&px: &u8| px != 255));
    ReactiveRuntime::reset();
}

#[test]
fn form_context_menu_uses_runtime_platform_shortcuts_and_segmented_min_width_zero() {
    for (platform, expected_cut) in [(PlatformKind::MacOs, "⌘X"), (PlatformKind::Linux, "Ctrl+X")]
    {
        ReactiveRuntime::reset();
        let backend: HeadlessPlatform =
            HeadlessPlatform::emulating(platform, 1.0, SafeAreaInsets::default());
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win).set_clear_color(COLOR_WHITE);
        let mut app: App = App::with_platform(cfg, Box::new(backend)).unwrap();
        let seg_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let seg_mount: Rc<Cell<NodeId>> = Rc::clone(&seg_cell);
        let input_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let input_mount: Rc<Cell<NodeId>> = Rc::clone(&input_cell);
        let _: NodeId = app.mount(move || {
            let mut ctx: Context = Context::current();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
            let input_sig: Signal<String> = Signal::new("hello".to_string());
            let input_node: NodeId = EuvInput::new(input_sig, "Type".to_string(), tokens).mount();
            input_mount.set(input_node);
            let seg_sig: Signal<usize> = Signal::new(0);
            let seg_node: NodeId =
                EuvSegmented::new(vec!["One".to_string(), "Two".to_string()], seg_sig, tokens)
                    .render();
            seg_mount.set(seg_node);
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Number(320.0))
                    .height(Length::Number(240.0)),
            );
            ctx.append_many(root, &[input_node, seg_node]);
            root
        });
        let _: FrameStats = app.step_frame().unwrap();
        let seg_id: NodeId = seg_cell.get();
        let input_id: NodeId = input_cell.get();
        let seg_min_w: Option<Length> = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(seg_id)
                    .map(|node: &SceneNode| node.style_ref().layout_ref().get_min_width())
            },
            None,
        );
        assert_eq!(seg_min_w, Some(Length::Number(0.0)));
        let input_bounds: Rect = app.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(input_id).unwrap_or_default(),
            Rect::default(),
        );
        let click_x: f32 = input_bounds.get_x() + input_bounds.get_width() * 0.5;
        let click_y: f32 = input_bounds.get_y() + input_bounds.get_height() * 0.5;
        let mut driver: UiAutomator<'_> = UiAutomator::new(&mut app);
        let _: FrameStats = driver.right_click_at(click_x, click_y).unwrap();
        let _: FrameStats = driver.step().unwrap();
        let snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(&app, true);
        let snap_json: String = to_string(&snap).unwrap();
        assert!(snap_json.contains(expected_cut));
    }
    ReactiveRuntime::reset();
}
