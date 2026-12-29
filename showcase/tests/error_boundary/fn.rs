use super::*;

fn example_find_text_center(tree: &SceneTree, target: &str) -> Option<Point> {
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(text) = node.get_kind()
                && text == target
            {
                let b: Rect = node.get_layout_box().get_bounds();
                return Some(Point::new(
                    b.get_x() + b.get_width() * 0.5,
                    b.get_y() + b.get_height() * 0.5,
                ));
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    None
}

fn example_collect_texts(tree: &SceneTree) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(text) = node.get_kind() {
                out.push(text.clone());
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    out
}

fn example_click(app: &mut App, wid: WindowId, pt: Point) {
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
}

#[test]
fn showcase_error_boundary_page_isolates_all_crash_modes_and_preserves_siblings() {
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 1800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || mount_error_boundary_page(&state, tokens));
    let _: FrameStats = app.step_frame().unwrap();
    let ping_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Ping Sibling (+1)"),
            None,
        )
        .expect("Ping Sibling button should mount");
    example_click(&mut app, wid, ping_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_event_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Click"),
            None,
        )
        .expect("Crash Click button should mount");
    example_click(&mut app, wid, crash_event_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_canvas_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Canvas Paint"),
            None,
        )
        .expect("Crash Canvas Paint button should mount");
    example_click(&mut app, wid, crash_canvas_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_inner_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Inner Only"),
            None,
        )
        .expect("Crash Inner Only button should mount");
    example_click(&mut app, wid, crash_inner_pt);
    let _: FrameStats = app.step_frame().unwrap();
    example_click(&mut app, wid, ping_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let after_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        after_texts
            .iter()
            .any(|line: &String| line.contains("Sibling Pings: 2")),
        "sibling counter should remain responsive after 3 crashes: {after_texts:?}"
    );
    assert!(
        after_texts
            .iter()
            .any(|line: &String| line.contains("Intercepted Faults: 3")),
        "expected 3 intercepted faults in telemetry summary: {after_texts:?}"
    );
    assert!(
        after_texts
            .iter()
            .any(|line: &String| line.contains("Outer Boundary Pings:")),
        "outer nested boundary should remain healthy when inner crashes"
    );
    let reset_all_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Reset All Boundaries"),
            None,
        )
        .expect("Reset All Boundaries button should exist");
    example_click(&mut app, wid, reset_all_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let recovered_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        recovered_texts
            .iter()
            .any(|line: &String| line == "Crash Click"),
        "event boundary should recover after Reset All"
    );
    assert!(
        recovered_texts
            .iter()
            .any(|line: &String| line == "Crash Inner Only"),
        "inner nested boundary should recover after Reset All"
    );
    let crash_mount_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Mount"),
            None,
        )
        .expect("Crash Mount button should exist");
    example_click(&mut app, wid, crash_mount_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_effect_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Effect"),
            None,
        )
        .expect("Crash Effect button should exist");
    example_click(&mut app, wid, crash_effect_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_outer_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Outer"),
            None,
        )
        .expect("Crash Outer button should exist");
    example_click(&mut app, wid, crash_outer_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let more_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        more_texts
            .iter()
            .any(|line: &String| line.contains("Intercepted Faults: 6")),
        "expected 6 intercepted faults after mount, effect, and outer crashes: {more_texts:?}"
    );
    example_click(&mut app, wid, reset_all_pt);
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn showcase_settings_page_renders_release_updater_card_and_reacts_to_snapshot() {
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let st_mount: ShowcaseState = state.clone();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 1800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || mount_settings_page(&st_mount, tokens));
    let _: FrameStats = app.step_frame().unwrap();
    let init_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        init_texts
            .iter()
            .any(|t: &String| t == "App Updates & Hot Update")
    );
    assert!(init_texts.iter().any(|t: &String| t == "Check for Updates"));
    let mut dl_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    dl_snap.set_phase(ReleaseUpdatePhase::Downloading);
    dl_snap.set_asset_name("euv-0.74.0-dynamic.wasm".to_string());
    dl_snap.set_downloaded_bytes(50);
    dl_snap.set_total_bytes(100);
    let _: bool = state.get_release_update_snapshot().set(dl_snap);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(state.has_pending_async_work());
    let dl_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(dl_texts.iter().any(|t: &String| t == "Downloading 50%"));
    assert!(dl_texts.iter().any(|t: &String| t == "Cancel"));
    let mut ready_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    ready_snap.set_phase(ReleaseUpdatePhase::ReadyToInstall);
    ready_snap.set_local_path("/tmp/EuvShowcase.dmg".to_string());
    ready_snap.set_sha256_verified(true);
    let _: bool = state.get_release_update_snapshot().set(ready_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let ready_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(ready_texts.iter().any(|t: &String| t == "Install Now"));
    assert!(ready_texts.iter().any(|t: &String| t == "SHA-256 Verified"));
    let mut err_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    err_snap.set_phase(ReleaseUpdatePhase::Failed);
    err_snap.set_error("offline".to_string());
    let _: bool = state.get_release_update_snapshot().set(err_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let err_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(err_texts.iter().any(|t: &String| t == "Retry Check"));
    assert!(!state.poll_async_loads());
    state.cancel_release_download();
    state.restore_release_wasm();
}

fn example_find_a11y_node(tree: &SceneTree, role: A11yRole, label: &str) -> Option<NodeId> {
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if node
            .a11y_props_ref()
            .is_some_and(|props: &A11yProps| props.get_role() == role && props.get_label() == label)
        {
            return Some(nid);
        }
        for child in tree.children_iter(nid) {
            stack.push(child);
        }
    }
    None
}

fn example_collect_input_rects(tree: &SceneTree) -> Vec<(Rect, Rect)> {
    let mut out: Vec<(Rect, Rect)> = Vec::new();
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        let Some(node) = tree.get_node(nid) else {
            continue;
        };
        if matches!(node.get_kind(), NodeKind::Input(_)) {
            out.push((
                node.get_layout_box().get_bounds(),
                node.get_layout_box().get_content_bounds(),
            ));
        }
        for child in tree.children_iter(nid) {
            stack.push(child);
        }
    }
    out
}

fn assert_button_inline_right_of_input(tree: &SceneTree, label: &str) {
    let btn_id: NodeId = example_find_a11y_node(tree, A11yRole::Button, label)
        .unwrap_or_else(|| panic!("expected button '{label}' to be mounted"));
    let btn_b: Rect = tree.get_node(btn_id).unwrap().get_layout_box().get_bounds();
    assert!(btn_b.get_width() > 0.0 && btn_b.get_height() > 0.0);
    let btn_cy: f32 = btn_b.get_y() + btn_b.get_height() * 0.5;
    let inputs: Vec<(Rect, Rect)> = example_collect_input_rects(tree);
    let matched: bool = inputs.iter().any(|&(in_b, in_content): &(Rect, Rect)| {
        let in_cy: f32 = in_b.get_y() + in_b.get_height() * 0.5;
        (in_cy - btn_cy).abs() <= 4.0
            && in_b.right() <= btn_b.get_x() + 0.5
            && in_content.right() <= btn_b.get_x() + 0.5
    });
    assert!(
        matched,
        "button '{label}' at {btn_b:?} must sit inline right of an input without overlap; inputs={inputs:?}"
    );
}

#[test]
fn showcase_inline_trailing_inputs_and_updater_pill_have_zero_wrap_or_clip() {
    for &vw in &[360_u32, 1280_u32] {
        ReactiveRuntime::reset();
        let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
        let st_mount: ShowcaseState = state.clone();
        let tokens: ThemeTokens =
            ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
        let mut cfg: AppConfig = AppConfig::default();
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(vw, 2400).set_render(RenderConfig::software());
        let _: &mut AppConfig = cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let _: NodeId = app.mount(move || {
            let forms_card: NodeId = mount_forms_text_card(&st_mount, tokens);
            let reactive_card: NodeId = mount_reactive_local_card(tokens);
            let system_card: NodeId = mount_system_input_card(tokens);
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_SM))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: col_st
                    { forms_card }
                    { reactive_card }
                    { system_card }
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                assert_button_inline_right_of_input(tree, FORMS_BTN_RESET_HANDLE);
                assert_button_inline_right_of_input(tree, FORMS_BTN_FIX_EMAIL);
                assert_button_inline_right_of_input(tree, REACTIVE_BTN_LOCAL_INC);
                assert_button_inline_right_of_input(tree, REACTIVE_BTN_LOCAL_RESET);
                assert_button_inline_right_of_input(tree, SYSTEM_BTN_RESET_PAD);
            },
            (),
        );
        let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
        let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert_eq!(
            report.get_error_count(),
            0,
            "forms card had UI anomalies at vw={vw}: {:?}",
            report.get_findings()
        );
    }
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let mut dl_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    dl_snap.set_phase(ReleaseUpdatePhase::Downloading);
    dl_snap.set_downloaded_bytes(40);
    dl_snap.set_total_bytes(100);
    let _: bool = state.get_release_update_snapshot().set(dl_snap);
    let st_bar: ShowcaseState = state.clone();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let mut cfg: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 120).set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let menu_open: Signal<bool> = Signal::new(false);
        let (bar, _): (NodeId, NodeId) = mount_topbar_actions(&st_bar, menu_open, tokens, true);
        bar
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert!(
                example_find_a11y_node(tree, A11yRole::Button, BTN_UPDATE_PROGRESS_A11Y).is_none(),
                "topbar must never render an update progress pill"
            );
        },
        (),
    );
}

fn example_click_a11y_button(app: &mut App, wid: WindowId, label: &str) {
    let pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let bid: NodeId = example_find_a11y_node(tree, A11yRole::Button, label)?;
                let b: Rect = tree.node_screen_bounds(bid)?;
                Some(Point::new(
                    b.get_x() + b.get_width() * 0.5,
                    b.get_y() + b.get_height() * 0.5,
                ))
            },
            None,
        )
        .unwrap_or_else(|| panic!("expected clickable button '{label}'"));
    example_click(app, wid, pt);
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn showcase_updater_phases_actions_topbar_click_and_fallback_route() {
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    {
        let mut ctrl: RefMut<'_, ReleaseUpdateController> =
            state.get_release_updater().borrow_mut();
        *ctrl = ReleaseUpdateController::new("../invalid/repo".to_string(), "0.73.25".to_string());
        let _: bool = state.get_release_update_snapshot().set(ctrl.snapshot());
    }
    let st_mount: ShowcaseState = state.clone();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let mut cfg: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(1280, 4800)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || mount_settings_page(&st_mount, tokens));
    let _: FrameStats = app.step_frame().unwrap();
    let mut checking_snap: ReleaseUpdateSnapshot =
        state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = checking_snap.set_phase(ReleaseUpdatePhase::Checking);
    let _: bool = state.get_release_update_snapshot().set(checking_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let checking_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        checking_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_PHASE_CHECKING)
    );
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| {
            example_find_a11y_node(tree, A11yRole::Button, SETTINGS_UPD_PHASE_CHECKING)
                .and_then(|nid: NodeId| tree.get_node(nid))
                .and_then(|n: &SceneNode| n.a11y_props_ref())
                .is_some_and(|props: &A11yProps| props.get_disabled())
        },
        false,
    ));
    let mut utd_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = utd_snap
        .set_phase(ReleaseUpdatePhase::UpToDate)
        .set_latest_version("0.73.25".to_string())
        .set_wasm_version(73_025);
    let _: bool = state.get_release_update_snapshot().set(utd_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let utd_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        utd_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_PHASE_UP_TO_DATE)
    );
    assert!(utd_texts.iter().any(|t: &String| t == "v0.73.25"));
    assert!(!utd_texts.iter().any(|t: &String| t == "v73025"));
    let wasm_asset: ReleaseAsset = ReleaseAsset::new(
        "euv-0.74.0-dynamic.wasm".to_string(),
        "https://example.invalid/dynamic.wasm".to_string(),
        1024,
        "application/wasm".to_string(),
    );
    let inst_asset: ReleaseAsset = ReleaseAsset::new(
        "EuvShowcase.dmg".to_string(),
        "https://example.invalid/EuvShowcase.dmg".to_string(),
        2048,
        "application/octet-stream".to_string(),
    );
    let mut sel: ReleaseAssetSelection = ReleaseAssetSelection::default();
    let _: &mut ReleaseAssetSelection = sel
        .set_wasm(Some(wasm_asset))
        .set_installer(Some(inst_asset));
    let mut rel_info: ReleaseInfo = ReleaseInfo::default();
    let _: &mut ReleaseInfo = rel_info
        .set_tag_name("v0.74.0".to_string())
        .set_version("0.74.0".to_string())
        .set_html_url("https://example.invalid/releases/v0.74.0".to_string());
    let mut avail_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = avail_snap
        .set_phase(ReleaseUpdatePhase::Available)
        .set_latest_version("0.74.0".to_string())
        .set_wasm_version(3)
        .set_selection(sel)
        .set_release(Some(rel_info.clone()));
    let _: bool = state.get_release_update_snapshot().set(avail_snap.clone());
    let _: FrameStats = app.step_frame().unwrap();
    let inst_btn_label: String = format!("{SETTINGS_UPD_BTN_INSTALLER} (EuvShowcase.dmg)");
    let avail_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(!avail_texts.iter().any(|t: &String| t == "Update available"));
    assert!(
        avail_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_OPEN_RELEASE)
    );
    example_click_a11y_button(&mut app, wid, SETTINGS_UPD_BTN_CHECK);
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::Failed
    );
    let _: bool = state.get_release_update_snapshot().set(avail_snap.clone());
    let _: FrameStats = app.step_frame().unwrap();
    example_click_a11y_button(&mut app, wid, SETTINGS_UPD_BTN_WASM);
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::Failed
    );
    let _: bool = state.get_release_update_snapshot().set(avail_snap.clone());
    let _: FrameStats = app.step_frame().unwrap();
    example_click_a11y_button(&mut app, wid, &inst_btn_label);
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_phase(),
        ReleaseUpdatePhase::Failed
    );
    let _: bool = state.get_release_update_snapshot().set(avail_snap);
    let _: FrameStats = app.step_frame().unwrap();
    example_click_a11y_button(&mut app, wid, SETTINGS_UPD_BTN_RESTORE);
    assert_eq!(
        state
            .get_release_update_snapshot()
            .get_untracked()
            .get_wasm_version(),
        0
    );
    let mut dl_unknown: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = dl_unknown
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_asset_name("patch.wasm".to_string())
        .set_downloaded_bytes(128)
        .set_total_bytes(0);
    let _: bool = state.get_release_update_snapshot().set(dl_unknown);
    let _: FrameStats = app.step_frame().unwrap();
    let dl_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(dl_texts.iter().any(|t: &String| t.contains("128 B")));
    example_click_a11y_button(&mut app, wid, SETTINGS_UPD_BTN_CANCEL);
    let mut verify_snap: ReleaseUpdateSnapshot =
        state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = verify_snap.set_phase(ReleaseUpdatePhase::Verifying);
    let _: bool = state.get_release_update_snapshot().set(verify_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let verify_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        verify_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_PHASE_VERIFYING)
    );
    assert!(
        verify_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_NOTIFY_NOTE)
    );
    let mut applied_snap: ReleaseUpdateSnapshot =
        state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = applied_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_wasm_version(1);
    let _: bool = state.get_release_update_snapshot().set(applied_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let applied_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        applied_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_RESTORE)
    );
    assert!(!applied_texts.iter().any(|t: &String| t == "WASM updated"));
    let mut inst_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = inst_snap
        .set_phase(ReleaseUpdatePhase::Installing)
        .set_local_path("/tmp/nonexistent-euv.dmg".to_string());
    let _: bool = state.get_release_update_snapshot().set(inst_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let inst_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(!inst_texts.iter().any(|t: &String| t == "Installing"));
    example_click_a11y_button(&mut app, wid, SETTINGS_UPD_BTN_INSTALL_NOW);
    let mut failed_with_rel: ReleaseUpdateSnapshot =
        state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = failed_with_rel
        .set_phase(ReleaseUpdatePhase::Failed)
        .set_error("checksum mismatch".to_string())
        .set_release(Some(rel_info));
    let _: bool = state.get_release_update_snapshot().set(failed_with_rel);
    let _: FrameStats = app.step_frame().unwrap();
    let failed_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        failed_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_CHECK)
    );
    {
        let _busy_guard: RefMut<'_, ReleaseUpdateController> =
            state.get_release_updater().borrow_mut();
        state.start_release_update_check();
        state.start_release_download(ReleaseUpdateKind::WasmDynamic);
        state.cancel_release_download();
        state.install_ready_release();
        state.restore_release_wasm();
    }
    ReactiveRuntime::reset();
    let state_bar: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let mut v_snap: ReleaseUpdateSnapshot = state_bar.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = v_snap.set_phase(ReleaseUpdatePhase::Verifying);
    let _: bool = state_bar.get_release_update_snapshot().set(v_snap);
    let menu_open: Signal<bool> = Signal::new(true);
    let st_bar_mount: ShowcaseState = state_bar.clone();
    let bar_tokens: ThemeTokens =
        ReactiveRuntime::untracked(|| state_bar.get_theme().get_tokens().get());
    let mut bar_cfg: AppConfig = AppConfig::default();
    let mut bar_win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = bar_win
        .set_size(480, 900)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = bar_cfg.set_window(bar_win);
    let _: &mut AppConfig = bar_cfg.set_mode(AppMode::Headless);
    let mut bar_app: App = App::new(bar_cfg).unwrap();
    let bar_wid: WindowId = bar_app.get_window_state().get_id();
    let _: NodeId = bar_app.mount(move || {
        let (bar, _): (NodeId, NodeId) =
            mount_topbar_actions(&st_bar_mount, menu_open, bar_tokens, true);
        let forms_card: NodeId = mount_forms_text_card(&st_bar_mount, bar_tokens);
        let wrap_st: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: wrap_st
                { bar }
                { forms_card }
            }
        }
    });
    let _: FrameStats = bar_app.step_frame().unwrap();
    bar_app.get_scene().with_read(
        |tree: &SceneTree| {
            assert!(
                example_find_a11y_node(tree, A11yRole::Button, BTN_UPDATE_PROGRESS_A11Y).is_none(),
                "topbar must not render update progress during Verifying"
            );
        },
        (),
    );
    example_click_a11y_button(&mut bar_app, bar_wid, BTN_SETTINGS_A11Y);
    assert_eq!(state_bar.get_route().get_untracked(), ROUTE_SETTINGS);
    assert!(!menu_open.get_untracked());
    example_click_a11y_button(&mut bar_app, bar_wid, FORMS_BTN_RESET_HANDLE);
    ReactiveRuntime::reset();
    let (mut shell_app, shell_state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let _: FrameStats = shell_app.step_frame().unwrap();
    let _: bool = shell_state
        .get_route()
        .set_if_changed("/__unknown_route__".to_string());
    let _: FrameStats = shell_app.step_frame().unwrap();
    let shell_texts: Vec<String> = shell_app
        .get_scene()
        .with_read(example_collect_texts, Vec::new());
    assert!(!shell_texts.is_empty());
}

#[test]
fn showcase_updater_hides_downloads_when_up_to_date_and_reuses_ready_installer() {
    let expected_ver: &str = match option_env!("EUV_BUILD_VERSION") {
        Some(version) if !version.is_empty() => version,
        _ => env!("CARGO_PKG_VERSION"),
    };
    assert_eq!(SHOWCASE_RELEASE_VERSION, expected_ver);
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let st_mount: ShowcaseState = state.clone();
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(1280, 2400)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || mount_settings_hot_update_card(&st_mount, tokens));
    let _: FrameStats = app.step_frame().unwrap();
    let wasm_asset: ReleaseAsset = ReleaseAsset::new(
        "euv-dynamic.wasm".to_string(),
        "https://example.invalid/euv-dynamic.wasm".to_string(),
        1024,
        "application/wasm".to_string(),
    );
    let inst_asset: ReleaseAsset = ReleaseAsset::new(
        "EuvShowcase.dmg".to_string(),
        "https://example.invalid/EuvShowcase.dmg".to_string(),
        2048,
        "application/octet-stream".to_string(),
    );
    let mut sel: ReleaseAssetSelection = ReleaseAssetSelection::default();
    let _: &mut ReleaseAssetSelection = sel
        .set_wasm(Some(wasm_asset))
        .set_installer(Some(inst_asset));
    let inst_label: String = format!("{SETTINGS_UPD_BTN_INSTALLER} (EuvShowcase.dmg)");
    let mut utd_equal: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = utd_equal
        .set_phase(ReleaseUpdatePhase::UpToDate)
        .set_current_version("0.73.28".to_string())
        .set_latest_version("0.73.28".to_string())
        .set_selection(sel.clone());
    assert!(!utd_equal.has_update());
    let _: bool = state.get_release_update_snapshot().set(utd_equal);
    let _: FrameStats = app.step_frame().unwrap();
    let utd_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        utd_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_PHASE_UP_TO_DATE)
    );
    assert!(
        !utd_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_CHECK)
    );
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| {
            example_find_a11y_node(tree, A11yRole::Button, SETTINGS_UPD_PHASE_UP_TO_DATE)
                .and_then(|nid: NodeId| tree.get_node(nid))
                .and_then(|n: &SceneNode| n.a11y_props_ref())
                .is_some_and(|props: &A11yProps| !props.get_disabled())
        },
        false,
    ));
    assert!(
        !utd_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(!utd_texts.iter().any(|t: &String| t == &inst_label));
    assert!(
        !utd_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_INSTALL_NOW)
    );
    let mut utd_prefixed: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = utd_prefixed
        .set_phase(ReleaseUpdatePhase::UpToDate)
        .set_current_version("v0.73.28".to_string())
        .set_latest_version("v0.74.0".to_string())
        .set_selection(sel.clone());
    let _: bool = state.get_release_update_snapshot().set(utd_prefixed);
    let _: FrameStats = app.step_frame().unwrap();
    let pref_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(pref_texts.iter().any(|t: &String| t == "v0.73.28"));
    assert!(pref_texts.iter().any(|t: &String| t == "v0.74.0"));
    assert!(!pref_texts.iter().any(|t: &String| t.starts_with("vv")));
    assert!(
        !pref_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(!pref_texts.iter().any(|t: &String| t == &inst_label));
    let mut idle_newer: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = idle_newer
        .set_phase(ReleaseUpdatePhase::Idle)
        .set_current_version("0.73.28".to_string())
        .set_latest_version("0.74.0".to_string())
        .set_selection(sel.clone());
    let _: bool = state.get_release_update_snapshot().set(idle_newer);
    let _: FrameStats = app.step_frame().unwrap();
    let idle_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        !idle_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(!idle_texts.iter().any(|t: &String| t == &inst_label));
    let mut avail: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = avail
        .set_phase(ReleaseUpdatePhase::Available)
        .set_current_version("0.73.28".to_string())
        .set_latest_version("0.74.0".to_string())
        .set_selection(sel.clone());
    let _: bool = state.get_release_update_snapshot().set(avail);
    let _: FrameStats = app.step_frame().unwrap();
    let avail_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(!avail_texts.iter().any(|t: &String| t == "Update available"));
    assert!(
        avail_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(avail_texts.iter().any(|t: &String| t == &inst_label));
    for ready_phase in [
        ReleaseUpdatePhase::ReadyToInstall,
        ReleaseUpdatePhase::Installing,
    ] {
        let mut ready: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
        let _: &mut ReleaseUpdateSnapshot = ready
            .set_phase(ready_phase)
            .set_current_version("0.73.28".to_string())
            .set_latest_version("0.74.0".to_string())
            .set_detail("Cached installer".to_string())
            .set_local_path("/tmp/cached-EuvShowcase.dmg".to_string())
            .set_sha256_verified(true)
            .set_selection(sel.clone());
        let _: bool = state.get_release_update_snapshot().set(ready);
        let _: FrameStats = app.step_frame().unwrap();
        let ready_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
        let expected_inline: String = format!("Cached installer · {SETTINGS_UPD_SHA256_OK}");
        assert!(ready_texts.iter().any(|t: &String| t == &expected_inline));
        assert!(!ready_texts.iter().any(|t: &String| t == "Ready to install"));
        assert!(!ready_texts.iter().any(|t: &String| t == "Idle"));
        assert!(
            ready_texts
                .iter()
                .any(|t: &String| t == SETTINGS_UPD_BTN_INSTALL_NOW)
        );
        assert!(
            ready_texts
                .iter()
                .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
        );
        assert!(!ready_texts.iter().any(|t: &String| t == &inst_label));
    }
    let mut ready_no_path: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = ready_no_path
        .set_phase(ReleaseUpdatePhase::ReadyToInstall)
        .set_current_version("0.73.28".to_string())
        .set_latest_version("0.74.0".to_string())
        .set_selection(sel.clone());
    let _: bool = state.get_release_update_snapshot().set(ready_no_path);
    let _: FrameStats = app.step_frame().unwrap();
    let no_path_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        !no_path_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_INSTALL_NOW)
    );
    assert!(no_path_texts.iter().any(|t: &String| t == &inst_label));
    let mut failed_newer: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = failed_newer
        .set_phase(ReleaseUpdatePhase::Failed)
        .set_current_version("0.73.28".to_string())
        .set_latest_version("0.74.0".to_string())
        .set_error("network timeout".to_string())
        .set_selection(sel.clone());
    let _: bool = state.get_release_update_snapshot().set(failed_newer);
    let _: FrameStats = app.step_frame().unwrap();
    let fail_new_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        fail_new_texts
            .iter()
            .any(|t: &String| t == "network timeout")
    );
    assert!(
        fail_new_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(fail_new_texts.iter().any(|t: &String| t == &inst_label));
    let mut failed_check: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = failed_check
        .set_phase(ReleaseUpdatePhase::Failed)
        .set_current_version("0.73.28".to_string())
        .set_error("dns failed".to_string())
        .set_selection(sel.clone());
    let _: bool = state.get_release_update_snapshot().set(failed_check);
    let _: FrameStats = app.step_frame().unwrap();
    let fail_chk_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(fail_chk_texts.iter().any(|t: &String| t == "dns failed"));
    assert!(
        !fail_chk_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(!fail_chk_texts.iter().any(|t: &String| t == &inst_label));
    let mut applied_wasm: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = applied_wasm
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.73.28".to_string())
        .set_latest_version("0.74.0".to_string())
        .set_wasm_version(73_029)
        .set_selection(sel);
    assert!(applied_wasm.has_update());
    let _: bool = state.get_release_update_snapshot().set(applied_wasm);
    let _: FrameStats = app.step_frame().unwrap();
    let applied_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(applied_texts.iter().any(|t: &String| t == "v0.73.29"));
    assert!(!applied_texts.iter().any(|t: &String| t == "v73029"));
    assert!(
        applied_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_RESTORE)
    );
    assert!(
        !applied_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(!applied_texts.iter().any(|t: &String| t == &inst_label));
    let mut avail_no_asset: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = avail_no_asset
        .set_phase(ReleaseUpdatePhase::Available)
        .set_current_version("0.73.28".to_string())
        .set_latest_version("0.74.0".to_string());
    assert!(!avail_no_asset.has_update());
    let _: bool = state.get_release_update_snapshot().set(avail_no_asset);
    let _: FrameStats = app.step_frame().unwrap();
    let no_asset_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        !no_asset_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM)
    );
    assert!(!no_asset_texts.iter().any(|t: &String| t == &inst_label));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn showcase_wasm_hot_update_restores_persisted_module_and_routes_slot_interact() {
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let hot_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm(
        "Showcase Hot Update v0.99.1",
        99_001,
        0x2563EB,
    );
    let hot_scope: WasmDynamicScope = WasmDynamicScope::Partial {
        slot_id: RELEASE_HOT_UPDATE_SLOT.to_string(),
    };
    let widget_scope: WasmDynamicScope = WasmDynamicScope::Partial {
        slot_id: SLOT_WASM_WIDGET.to_string(),
    };
    let hot_ver: u64 = state
        .get_wasm_manager()
        .mount_verified_bytes(
            hot_scope,
            99_001,
            hot_wasm.clone(),
            "showcase-0.99.1-dynamic.wasm",
        )
        .expect("hot update slot should mount verified wasm bytes");
    assert_eq!(hot_ver, 99_001);
    let widget_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Playground Widget v2", 2, 0x16A34A);
    let widget_ver: u64 = state
        .get_wasm_manager()
        .mount_verified_bytes(widget_scope, 2, widget_wasm, "playground.wasm")
        .expect("playground slot should mount verified wasm bytes");
    assert_eq!(widget_ver, 2);
    state
        .get_dynamic_hub()
        .dispatch_action(DynamicActionEvent::new(
            RELEASE_HOT_UPDATE_SLOT.to_string(),
            "wasm_interact".to_string(),
            "wasm-partial-v99001".to_string(),
        ));
    let hot_status: String = ReactiveRuntime::untracked(|| state.get_wasm_fault_status().get());
    assert!(
        hot_status.contains("next_state=1"),
        "expected hot-update slot wasm_interact to advance state to 1, got: {hot_status}"
    );
    state
        .get_dynamic_hub()
        .dispatch_action(DynamicActionEvent::new(
            SLOT_WASM_WIDGET.to_string(),
            "wasm_interact".to_string(),
            "wasm-partial-v2".to_string(),
        ));
    let widget_status: String = ReactiveRuntime::untracked(|| state.get_wasm_fault_status().get());
    assert!(
        widget_status.contains("next_state=1"),
        "expected playground slot wasm_interact to advance its own state to 1, got: {widget_status}"
    );
    let temp_dir: PathBuf = env::temp_dir().join("euv-showcase-persist-restore-test");
    drop(fs::remove_dir_all(&temp_dir));
    let staged_dir: PathBuf = temp_dir.join("0.99.1").join("wasm");
    fs::create_dir_all(&staged_dir).unwrap();
    let staged_file: PathBuf = staged_dir.join("app.wasm");
    fs::write(&staged_file, &hot_wasm).unwrap();
    let sha: String = DynamicCrypto::sha256_hex(&hot_wasm);
    let manifest_json: String = format!(
        "{{\n  \"version\": \"0.99.1\",\n  \"ver_u64\": 99001,\n  \"asset_name\": \"euv-0.99.1-dynamic.wasm\",\n  \"wasm_path\": \"{}\",\n  \"sha256\": \"{sha}\",\n  \"sha256_verified\": true\n}}",
        staged_file.to_string_lossy().replace('\\', "\\\\")
    );
    fs::write(temp_dir.join("active_wasm.json"), manifest_json).unwrap();
    let cold_state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let restored: ReleaseUpdateSnapshot = {
        let mut ctrl: RefMut<'_, ReleaseUpdateController> =
            cold_state.get_release_updater().borrow_mut();
        ctrl.set_download_dir(temp_dir.clone());
        ctrl.restore_persisted_wasm(Some(cold_state.get_wasm_manager()), RELEASE_HOT_UPDATE_SLOT)
            .expect("showcase cold start should restore persisted dynamic wasm")
    };
    assert_eq!(restored.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert_eq!(restored.get_wasm_version(), 99_001);
    cold_state
        .get_dynamic_hub()
        .dispatch_action(DynamicActionEvent::new(
            RELEASE_HOT_UPDATE_SLOT.to_string(),
            "wasm_interact".to_string(),
            "wasm-partial-v99001".to_string(),
        ));
    let cold_status: String =
        ReactiveRuntime::untracked(|| cold_state.get_wasm_fault_status().get());
    assert!(
        cold_status.contains("next_state=1"),
        "expected restored cold-start slot to respond to wasm_interact, got: {cold_status}"
    );
    drop(fs::remove_dir_all(&temp_dir));
}

#[test]
fn showcase_hot_swap_state_v1_roundtrip_validation_and_state_restore() {
    ReactiveRuntime::reset();
    let state_a: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let _: bool = state_a.get_route().set(ROUTE_FORMS.to_string());
    let _: bool = state_a.get_locale().set("ja-JP".to_string());
    let _: bool = state_a.get_theme().get_scheme().set(DesignScheme::Material);
    state_a.set_theme_mode_preference(ThemeModePreference::Dark, true);
    let _: bool = state_a.get_counter().set(42);
    let _: bool = state_a.get_sibling_counter().set(17);
    let _: bool = state_a.get_username().set("hot-swap-user".to_string());
    let _: bool = state_a.get_bio().set("Seamless ABI v2 swap".to_string());
    let _: bool = state_a.get_stepper_value().set(99);
    let _: bool = state_a.get_list_scroll_y().set(1234.5);
    let _: bool = state_a.get_auto_hide_chrome().set(false);
    let _: bool = state_a.get_show_fps_hud().set(false);
    let _: bool = state_a.get_swipe_routing().set(false);
    let _: bool = state_a.get_reduced_motion().set(true);
    let _: bool = state_a.get_adaptive_auto_switch().set(true);
    let captured: ShowcaseHotSwapStateV1 = state_a.capture_hot_swap_state();
    let encoded: Vec<u8> = captured.encode_bytes();
    let decoded: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::decode_bytes(&encoded).unwrap();
    assert_eq!(decoded, captured);
    assert_eq!(decoded.get_route(), ROUTE_FORMS);
    assert_eq!(decoded.get_locale(), "ja-JP");
    assert_eq!(decoded.get_reactive_counter(), 42);
    assert_eq!(decoded.get_sibling_counter(), 17);
    assert_eq!(decoded.get_forms_username(), "hot-swap-user");
    assert_eq!(decoded.get_forms_bio(), "Seamless ABI v2 swap");
    assert_eq!(decoded.get_forms_stepper(), 99);
    assert!((decoded.get_list_scroll_y() - 1234.5).abs() < 0.01);
    assert!(!decoded.get_auto_hide_chrome());
    assert!(decoded.get_reduced_motion());
    assert!(decoded.get_adaptive_auto_switch());
    let envelope: GuestSwapEnvelope = state_a.snapshot_hot_swap_envelope();
    assert_eq!(envelope.get_schema_version(), SHOWCASE_HOT_SWAP_SCHEMA_V1);
    let state_b: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    state_b.restore_hot_swap_envelope(&envelope).unwrap();
    assert_eq!(state_b.get_route().get_untracked(), ROUTE_FORMS);
    assert_eq!(state_b.get_locale().get_untracked(), "ja-JP");
    assert_eq!(
        state_b.get_theme().get_scheme().get_untracked(),
        DesignScheme::Material
    );
    assert_eq!(
        state_b.get_theme().get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
    assert_eq!(state_b.get_counter().get_untracked(), 42);
    assert_eq!(state_b.get_sibling_counter().get_untracked(), 17);
    assert_eq!(state_b.get_username().get_untracked(), "hot-swap-user");
    assert_eq!(state_b.get_bio().get_untracked(), "Seamless ABI v2 swap");
    assert_eq!(state_b.get_stepper_value().get_untracked(), 99);
    assert!((state_b.get_list_scroll_y().get_untracked() - 1234.5).abs() < 0.01);
    assert!(!state_b.get_auto_hide_chrome().get_untracked());
    assert!(state_b.get_reduced_motion().get_untracked());
    assert!(state_b.get_adaptive_auto_switch().get_untracked());
    assert_eq!(
        ShowcaseHotSwapStateV1::decode_bytes(b"BAD!"),
        Err(GuestAbiError::InvalidMagic)
    );
    let mut bad_ver: Vec<u8> = encoded.clone();
    bad_ver[4..8].copy_from_slice(&99_u32.to_le_bytes());
    assert_eq!(
        ShowcaseHotSwapStateV1::decode_bytes(&bad_ver),
        Err(GuestAbiError::UnsupportedVersion(99))
    );
    let mut trailing: Vec<u8> = encoded.clone();
    trailing.push(0xAA);
    assert_eq!(
        ShowcaseHotSwapStateV1::decode_bytes(&trailing),
        Err(GuestAbiError::TrailingBytes(1))
    );
    assert_eq!(
        ShowcaseHotSwapStateV1::decode_bytes(&encoded[..10]),
        Err(GuestAbiError::UnexpectedEof)
    );
    let mut bad_scroll: Vec<u8> = encoded.clone();
    let scroll_off: usize = bad_scroll.len() - 5;
    bad_scroll[scroll_off..scroll_off + 4].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(matches!(
        ShowcaseHotSwapStateV1::decode_bytes(&bad_scroll),
        Err(GuestAbiError::NonFiniteFloat(_))
    ));
    let mut bad_env: GuestSwapEnvelope = envelope;
    let _: &mut GuestSwapEnvelope = bad_env.set_schema_version(9);
    assert_eq!(
        ShowcaseHotSwapStateV1::from_swap_envelope(&bad_env),
        Err(GuestAbiError::UnsupportedVersion(9))
    );
    assert!(ShowcaseHotSwapStateV1::u8_to_mode_pref(7).is_err());
    let mut nan_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = nan_snap.set_list_scroll_y(f32::INFINITY);
    let cleaned: ShowcaseHotSwapStateV1 =
        ShowcaseHotSwapStateV1::decode_bytes(&nan_snap.encode_bytes()).unwrap();
    assert!(cleaned.get_list_scroll_y().is_finite());
}

#[test]
fn example_guest_app_full_lifecycle_events_render_and_state_handoff() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(1280.0)
        .set_viewport_height(720.0)
        .set_scale_factor(2.0)
        .set_dark_mode(false)
        .set_platform_name("macos".to_string())
        .set_locale("en-US".to_string())
        .set_app_version("0.74.0".to_string());
    let mut guest_v1: ExampleGuestApp = ExampleGuestApp::init(init.clone());
    let tick_dirty: GuestTickOutcome = guest_v1.tick(0.016, 1000.0);
    assert!(tick_dirty.needs_render());
    let mut dl: DisplayList = DisplayList::default();
    assert!(guest_v1.render(1280.0, 720.0, 2.0, &mut dl));
    assert!(dl.get_commands().len() > 40);
    let has_v1_hero: bool = dl.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::TextRun { text, .. } if text.contains("Euv 0.74.0"))
    });
    assert!(has_v1_hero);
    let has_static_stub: bool = dl.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::TextRun { text, .. } if text == "Full-App Hot Update Active")
    });
    assert!(!has_static_stub);
    let themes_nav_rect: Rect = dl
        .get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == NAV_LABEL_THEMES => Some(*rect),
            _ => None,
        })
        .expect("real mounted guest sidebar must render Themes route item");
    let nav_x: f32 = themes_nav_rect.get_x() + themes_nav_rect.get_width() * 0.5;
    let nav_y: f32 = themes_nav_rect.get_y() + themes_nav_rect.get_height() * 0.5;
    guest_v1.handle_event(GuestHostEvent::Window(WindowEvent::PointerMove(
        WindowId::default(),
        PointerEvent::mouse(nav_x, nav_y),
    )));
    guest_v1.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        WindowId::default(),
        PointerEvent::mouse(nav_x, nav_y),
    )));
    guest_v1.handle_event(GuestHostEvent::Window(WindowEvent::PointerUp(
        WindowId::default(),
        PointerEvent::mouse(nav_x, nav_y),
    )));
    assert_eq!(guest_v1.get_state().get_route(), ROUTE_THEMES);
    guest_v1.handle_event(GuestHostEvent::Custom {
        channel: "increment_counter".to_string(),
        payload: Vec::new(),
    });
    guest_v1.handle_event(GuestHostEvent::Custom {
        channel: "toggle_theme".to_string(),
        payload: Vec::new(),
    });
    guest_v1.handle_event(GuestHostEvent::Custom {
        channel: "locale".to_string(),
        payload: b"zh-CN".to_vec(),
    });
    guest_v1.handle_event(GuestHostEvent::Custom {
        channel: "navigate".to_string(),
        payload: b"/settings".to_vec(),
    });
    guest_v1.handle_event(GuestHostEvent::Window(WindowEvent::Scroll(
        WindowId::default(),
        Point::new(0.0, 120.0),
    )));
    guest_v1.handle_event(GuestHostEvent::System(SystemEvent::ThemeChanged(
        ThemeMode::Dark,
    )));
    guest_v1.handle_event(GuestHostEvent::System(SystemEvent::LocaleChanged(
        "fr-FR".to_string(),
    )));
    guest_v1.handle_event(GuestHostEvent::Window(WindowEvent::Resized(
        WindowId::default(),
        420,
        840,
        1.5,
    )));
    guest_v1.handle_event(GuestHostEvent::System(SystemEvent::Resize {
        width: 900.0,
        height: 600.0,
        scale_factor: 1.0,
    }));
    guest_v1.handle_event(GuestHostEvent::Window(WindowEvent::RedrawRequested(
        WindowId::default(),
    )));
    assert!(guest_v1.render(420.0, 840.0, 1.5, &mut dl));
    assert!(guest_v1.get_frame_count() >= 2);
    assert!(guest_v1.get_event_count() >= 10);
    let snap: GuestSwapEnvelope = guest_v1.snapshot_state();
    assert_eq!(snap.get_app_version(), "0.74.0");
    let mut init_v2: GuestHostInit = init;
    let _: &mut GuestHostInit = init_v2.set_app_version("0.75.0".to_string());
    let mut guest_v2: ExampleGuestApp = ExampleGuestApp::init(init_v2);
    guest_v2.restore_state(snap).unwrap();
    assert_eq!(guest_v2.get_state().get_route(), "/settings");
    assert_eq!(guest_v2.get_state().get_locale(), "fr-FR");
    assert_eq!(guest_v2.get_state().get_reactive_counter(), 2);
    guest_v2.handle_event(GuestHostEvent::Custom {
        channel: "navigate".to_string(),
        payload: b"/".to_vec(),
    });
    assert!(guest_v2.render(1280.0, 720.0, 2.0, &mut dl));
    let has_v2_badge: bool = dl.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(cmd, DrawCommand::TextRun { text, .. } if text.contains("Euv 0.75.0"))
    });
    assert!(has_v2_badge);
}

#[test]
fn showcase_settings_full_app_hot_update_ui_and_app_wiring() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 4800, 1.0).unwrap();
    assert!(app.guest_hot_swap_manager().is_some());
    let _: bool = state.get_route().set(ROUTE_SETTINGS.to_string());
    let mut hot_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = hot_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.74.0".to_string())
        .set_latest_version("0.75.0".to_string())
        .set_wasm_version(ReleaseInfo::version_code("0.75.0"))
        .set_full_app_wasm_active(true)
        .set_sha256_verified(true);
    let _: bool = state.get_release_update_snapshot().set(hot_snap);
    let _: FrameStats = app.step_frame().unwrap();
    let texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(texts.iter().any(|t: &String| t == "v0.75.0"));
    assert!(!texts.iter().any(|t: &String| t == "v0.75.0 Hot"));
    assert!(
        texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_FULL_APP_ACTIVE)
    );
    assert!(
        texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_ROLLBACK_LKG)
    );
    assert!(texts.iter().any(|t: &String| t == SETTINGS_UPD_BTN_RESTORE));
    let wid: WindowId = app.get_window_state().get_id();
    example_click_a11y_button(&mut app, wid, SETTINGS_UPD_BTN_ROLLBACK_LKG);
    let mut hot_again: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = hot_again
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.74.0".to_string())
        .set_latest_version("0.75.0".to_string())
        .set_wasm_version(ReleaseInfo::version_code("0.75.0"))
        .set_full_app_wasm_active(true);
    let _: bool = state.get_release_update_snapshot().set(hot_again);
    let _: FrameStats = app.step_frame().unwrap();
    example_click_a11y_button(&mut app, wid, SETTINGS_UPD_BTN_RESTORE);
    let after_restore: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    assert!(!after_restore.get_full_app_wasm_active());
    assert_eq!(after_restore.get_wasm_version(), 0);
}

#[test]
fn showcase_hot_swap_state_codec_modes_errors_and_lazy_signal_branches() {
    ReactiveRuntime::reset();
    assert_eq!(
        ShowcaseHotSwapStateV1::mode_pref_to_u8(ThemeModePreference::Light),
        0
    );
    assert_eq!(
        ShowcaseHotSwapStateV1::mode_pref_to_u8(ThemeModePreference::Dark),
        1
    );
    assert_eq!(
        ShowcaseHotSwapStateV1::mode_pref_to_u8(ThemeModePreference::System),
        2
    );
    assert_eq!(
        ShowcaseHotSwapStateV1::u8_to_mode_pref(0),
        Ok(ThemeModePreference::Light)
    );
    assert_eq!(
        ShowcaseHotSwapStateV1::u8_to_mode_pref(1),
        Ok(ThemeModePreference::Dark)
    );
    assert_eq!(
        ShowcaseHotSwapStateV1::u8_to_mode_pref(2),
        Ok(ThemeModePreference::System)
    );
    assert!(matches!(
        ShowcaseHotSwapStateV1::u8_to_mode_pref(99),
        Err(GuestAbiError::InvalidTag { tag: 99, .. })
    ));
    for scheme in DesignScheme::all().into_iter() {
        let idx: usize = ShowcaseHotSwapStateV1::scheme_index(scheme);
        assert_eq!(ShowcaseHotSwapStateV1::scheme_from_index(idx), scheme);
    }
    assert_eq!(
        ShowcaseHotSwapStateV1::scheme_from_index(999),
        DesignScheme::default()
    );
    let mut light_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = light_snap.set_theme_mode_pref(0);
    assert_eq!(light_snap.resolve_tokens(true).get_mode(), ThemeMode::Light);
    let mut dark_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = dark_snap.set_theme_mode_pref(1);
    assert_eq!(dark_snap.resolve_tokens(false).get_mode(), ThemeMode::Dark);
    let mut sys_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = sys_snap.set_theme_mode_pref(2);
    assert_eq!(sys_snap.resolve_tokens(false).get_mode(), ThemeMode::Light);
    assert_eq!(sys_snap.resolve_tokens(true).get_mode(), ThemeMode::Dark);
    let encoded: Vec<u8> = sys_snap.encode_bytes();
    for cut in 0..encoded.len() {
        let err: GuestAbiError = ShowcaseHotSwapStateV1::decode_bytes(&encoded[..cut]).unwrap_err();
        assert_eq!(err, GuestAbiError::UnexpectedEof);
    }
    let mut oversized: Vec<u8> = encoded.clone();
    oversized[8..12].copy_from_slice(&65_537_u32.to_le_bytes());
    assert!(matches!(
        ShowcaseHotSwapStateV1::decode_bytes(&oversized),
        Err(GuestAbiError::LimitExceeded { .. })
    ));
    let mut bad_utf8: Vec<u8> = Vec::new();
    bad_utf8.extend_from_slice(&SHOWCASE_HOT_SWAP_MAGIC);
    bad_utf8.extend_from_slice(&SHOWCASE_HOT_SWAP_SCHEMA_V1.to_le_bytes());
    bad_utf8.extend_from_slice(&2_u32.to_le_bytes());
    bad_utf8.extend_from_slice(&[0xFF, 0xFE]);
    assert_eq!(
        ShowcaseHotSwapStateV1::decode_bytes(&bad_utf8),
        Err(GuestAbiError::InvalidUtf8)
    );
    let mut bad_mode_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = bad_mode_snap.set_theme_mode_pref(7);
    assert!(matches!(
        ShowcaseHotSwapStateV1::decode_bytes(&bad_mode_snap.encode_bytes()),
        Err(GuestAbiError::InvalidTag { tag: 7, .. })
    ));
    let cold_state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let cold_cap: ShowcaseHotSwapStateV1 = cold_state.capture_hot_swap_state();
    assert_eq!(cold_cap.get_route(), "/");
    let mut empty_ver_rel: ReleaseUpdateSnapshot =
        cold_state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = empty_ver_rel
        .set_current_version(String::new())
        .set_latest_version(String::new());
    let _: bool = cold_state.get_release_update_snapshot().set(empty_ver_rel);
    let env_fallback: GuestSwapEnvelope = cold_state.snapshot_hot_swap_envelope();
    assert!(!env_fallback.get_app_version().is_empty());
    let mut ver_rel: ReleaseUpdateSnapshot =
        cold_state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = ver_rel.set_current_version("0.75.0".to_string());
    let _: bool = cold_state.get_release_update_snapshot().set(ver_rel);
    let env_explicit: GuestSwapEnvelope = cold_state.snapshot_hot_swap_envelope();
    assert_eq!(env_explicit.get_app_version(), "0.75.0");
    assert!(cold_state.restore_hot_swap_envelope(&env_explicit).is_ok());
    let mut corrupt_env: GuestSwapEnvelope = env_explicit.clone();
    let _: &mut GuestSwapEnvelope = corrupt_env.set_state_bytes(b"NOPE".to_vec());
    assert!(cold_state.restore_hot_swap_envelope(&corrupt_env).is_err());
    let mut noop_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = noop_snap
        .set_route(String::new())
        .set_locale(String::new())
        .set_theme_mode_pref(99);
    cold_state.apply_hot_swap_state(&noop_snap);
    assert!(cold_state.get_reactive_signals().get().is_none());
    assert!(cold_state.get_dynamic_signals().get().is_none());
    assert!(cold_state.get_forms_signals().get().is_none());
    assert!(cold_state.get_data_signals().get().is_none());
    let state_bio: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let mut bio_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = bio_snap.set_forms_bio("Only bio changed".to_string());
    state_bio.apply_hot_swap_state(&bio_snap);
    assert_eq!(state_bio.get_bio().get_untracked(), "Only bio changed");
    let state_step: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let mut step_snap: ShowcaseHotSwapStateV1 = ShowcaseHotSwapStateV1::default();
    let _: &mut ShowcaseHotSwapStateV1 = step_snap.set_forms_stepper(42);
    state_step.apply_hot_swap_state(&step_snap);
    assert_eq!(state_step.get_stepper_value().get_untracked(), 42);
    let state_mat: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let _: i32 = state_mat.get_counter().get_untracked();
    let _: i32 = state_mat.get_sibling_counter().get_untracked();
    let _: String = state_mat.get_username().get_untracked();
    let _: f32 = state_mat.get_list_scroll_y().get_untracked();
    state_mat.apply_hot_swap_state(&ShowcaseHotSwapStateV1::default());
    state_mat.rollback_release_app_wasm();
    state_mat.restore_release_wasm();
}

#[test]
fn example_guest_app_edge_inputs_nav_misses_and_clean_resize_branches() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    for (name, expected) in [
        ("macos", PlatformKind::MacOs),
        ("windows", PlatformKind::Windows),
        ("linux", PlatformKind::Linux),
        ("ios", PlatformKind::Ios),
        ("ipados", PlatformKind::IpadOs),
        ("android", PlatformKind::Android),
        ("harmonyos", PlatformKind::HarmonyOs),
        ("web", PlatformKind::Web),
        ("miniapp", PlatformKind::MiniApp),
        ("quickapp", PlatformKind::QuickApp),
        ("wearable", PlatformKind::Wearable),
        ("unknown", PlatformKind::MacOs),
    ] {
        assert_eq!(resolve_guest_platform_kind(name), expected);
    }
    let mut fallback_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = fallback_init
        .set_viewport_width(10.0)
        .set_viewport_height(10.0)
        .set_scale_factor(f32::NAN)
        .set_dark_mode(true)
        .set_locale(String::new())
        .set_app_version(String::new());
    let mut guest: ExampleGuestApp = ExampleGuestApp::init(fallback_init);
    assert!((guest.get_viewport_width() - 320.0).abs() < 0.01);
    assert!((guest.get_viewport_height() - 240.0).abs() < 0.01);
    assert!((guest.get_scale_factor() - 1.0).abs() < 0.01);
    assert!(!guest.get_app_version().is_empty());
    let _: GuestTickOutcome = guest.tick(-1.0, f64::NAN);
    let _: GuestTickOutcome = guest.tick(f32::NAN, 50.0);
    let mut dl: DisplayList = DisplayList::default();
    assert!(guest.render(0.0, -5.0, f32::NAN, &mut dl));
    assert!(guest.render(1280.0, 240.0, 1.0, &mut dl));
    assert!(guest.render(1280.0, 720.0, 1.0, &mut dl));
    assert!(guest.render(1280.0, 720.0, 2.0, &mut dl));
    guest.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        WindowId::default(),
        PointerEvent::mouse(400.0, 120.0),
    )));
    guest.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        WindowId::default(),
        PointerEvent::mouse(48.0, 10.0),
    )));
    guest.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        WindowId::default(),
        PointerEvent::mouse(48.0, 9999.0),
    )));
    assert_eq!(guest.get_state().get_route(), "/");
    guest.handle_event(GuestHostEvent::Window(WindowEvent::Resized(
        WindowId::default(),
        400,
        700,
        0.0,
    )));
    assert!((guest.get_scale_factor() - 1.0).abs() < 0.01);
    guest.handle_event(GuestHostEvent::Window(WindowEvent::Focused(
        WindowId::default(),
        true,
    )));
    guest.handle_event(GuestHostEvent::System(SystemEvent::ThemeChanged(
        ThemeMode::Light,
    )));
    assert!(!guest.get_host_dark_mode());
    guest.handle_event(GuestHostEvent::System(SystemEvent::LocaleChanged(
        String::new(),
    )));
    guest.handle_event(GuestHostEvent::System(SystemEvent::Resize {
        width: 1280.0,
        height: 720.0,
        scale_factor: f32::NAN,
    }));
    assert!((guest.get_scale_factor() - 1.0).abs() < 0.01);
    guest.handle_event(GuestHostEvent::System(SystemEvent::Appear));
    guest.handle_event(GuestHostEvent::Custom {
        channel: "navigate".to_string(),
        payload: Vec::new(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: "navigate".to_string(),
        payload: vec![0xFF],
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: "navigate".to_string(),
        payload: b"/custom-unlisted".to_vec(),
    });
    assert_eq!(guest.get_state().get_route(), "/custom-unlisted");
    guest.handle_event(GuestHostEvent::Custom {
        channel: "locale".to_string(),
        payload: Vec::new(),
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: "locale".to_string(),
        payload: vec![0xFF],
    });
    guest.handle_event(GuestHostEvent::Custom {
        channel: "toggle_theme".to_string(),
        payload: Vec::new(),
    });
    let first_pref: u8 = guest.get_state().get_theme_mode_pref();
    guest.handle_event(GuestHostEvent::Custom {
        channel: "toggle_theme".to_string(),
        payload: Vec::new(),
    });
    assert_ne!(guest.get_state().get_theme_mode_pref(), first_pref);
    guest.handle_event(GuestHostEvent::Custom {
        channel: "unknown_channel".to_string(),
        payload: Vec::new(),
    });
    guest.handle_event(GuestHostEvent::HttpError {
        request_id: 1,
        message: "noop".to_string(),
    });
    assert!(guest.render(1280.0, 720.0, 1.0, &mut dl));
    let has_custom_route: bool = dl.get_commands().iter().any(|cmd: &DrawCommand| {
        if let DrawCommand::TextRun { text, .. } = cmd {
            text.contains("/custom-unlisted")
        } else {
            false
        }
    });
    assert!(has_custom_route);
}

#[test]
fn supercar_360_orbit_watertight_and_gpu_submaterial_parity() {
    let mut world: World3D = World3D::create_open_world_city();
    let mut renderer: Renderer3D = Renderer3D::default();
    let quality: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let car_idx: usize = world.vehicle_index().expect("hero supercar must exist");
    let car_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
    let car_chain: &MeshLodChain = &world.get_mesh_library()[car_mesh_id];
    let lod0: &Mesh3D = &car_chain.get_levels()[0];
    assert!(!lod0.get_sub_materials().is_empty());
    assert_eq!(lod0.get_tri_materials().len(), lod0.get_indices().len());
    let mid_lod: Mesh3D = lod0.build_mid_lod("mid_test");
    assert!(!mid_lod.get_indices().is_empty());
    assert!(mid_lod.get_indices().len() <= lod0.get_indices().len());
    assert_eq!(
        mid_lod.get_sub_materials().len(),
        lod0.get_sub_materials().len()
    );
    assert_eq!(
        mid_lod.get_tri_materials().len(),
        mid_lod.get_indices().len()
    );
    assert_eq!(mid_lod.get_is_closed(), lod0.get_is_closed());
    let tiny_verts: Vec<Vertex3D> = vec![
        Vertex3D::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        Vertex3D::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        Vertex3D::new(Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0)),
    ];
    let tiny_mesh: Mesh3D = Mesh3D::from_parts(
        "tiny".to_string(),
        tiny_verts,
        vec![[0, 1, 2]],
        PbrMaterial::default(),
    );
    let tiny_mid: Mesh3D = tiny_mesh.build_mid_lod("tiny_mid");
    assert_eq!(tiny_mid.get_indices().len(), 12);
    let styles: [(HeroVehicleStyle, bool); 2] = [
        (HeroVehicleStyle::AventadorV12, true),
        (HeroVehicleStyle::ShelbyCobra, false),
    ];
    let orbit_angles_deg: [f32; 8] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];
    for (style, expect_red) in styles.iter().copied() {
        let _: bool = world.set_hero_vehicle_style(style);
        let car_center: Vec3 = world.get_objects()[car_idx].get_world_bounds().center();
        let active_mesh_id: usize = world.get_objects()[car_idx].get_mesh_id();
        let active_lod0: &Mesh3D = &world.get_mesh_library()[active_mesh_id].get_levels()[0];
        let mut rear_painted_tris: usize = 0;
        let verts: &[Vertex3D] = active_lod0.get_vertices().as_slice();
        let tris: &[[u32; 3]] = active_lod0.get_indices().as_slice();
        let tmats: &[u16] = active_lod0.get_tri_materials().as_slice();
        for (ti, tri) in tris.iter().enumerate() {
            let z_avg: f32 = (verts[tri[0] as usize].get_position().get_z()
                + verts[tri[1] as usize].get_position().get_z()
                + verts[tri[2] as usize].get_position().get_z())
                / 3.0;
            if z_avg < -1.5 && tmats.get(ti).copied().unwrap_or(0) == 0 {
                rear_painted_tris = rear_painted_tris.saturating_add(1);
            }
        }
        assert!(rear_painted_tris > 0);
        for deg in orbit_angles_deg.iter().copied() {
            let rad: f32 = deg.to_radians();
            let radius: f32 = 5.4;
            let eye: Vec3 = Vec3::new(
                car_center.get_x() + rad.sin() * radius,
                car_center.get_y() + 1.55,
                car_center.get_z() + rad.cos() * radius,
            );
            world.get_mut_camera().set_position(eye);
            world.get_mut_camera().look_at(car_center);
            let rgba: &[u8] = renderer.render_world_rgba(&mut world, 160, 96, &quality);
            assert_eq!(rgba.len(), 160 * 96 * 4);
            let mut rich_body_pixels: usize = 0;
            let mut pure_white_center_pixels: usize = 0;
            for py in 24..72 {
                for px in 36..124 {
                    let off: usize = (py * 160 + px) * 4;
                    let r: u8 = rgba[off];
                    let g: u8 = rgba[off + 1];
                    let b: u8 = rgba[off + 2];
                    if expect_red {
                        if r > g.saturating_add(30) && r > b.saturating_add(30) && r >= 85 {
                            rich_body_pixels = rich_body_pixels.saturating_add(1);
                        }
                    } else if b > r.saturating_add(25) && b > g.saturating_add(8) && b >= 75 {
                        rich_body_pixels = rich_body_pixels.saturating_add(1);
                    }
                    if r >= 252 && g >= 252 && b >= 252 {
                        pure_white_center_pixels = pure_white_center_pixels.saturating_add(1);
                    }
                }
            }
            assert!(rich_body_pixels >= 25);
            assert!(pure_white_center_pixels < 600);
        }
    }
    let mut belt: GpuUploadBelt = GpuUploadBelt::default();
    let mut pbr_pass: GpuPbrScenePass = GpuPbrScenePass::default();
    let car_center: Vec3 = world.get_objects()[car_idx].get_world_bounds().center();
    world.get_mut_camera().set_position(Vec3::new(
        car_center.get_x() + 4.5,
        car_center.get_y() + 1.6,
        car_center.get_z() - 4.5,
    ));
    world.get_mut_camera().look_at(car_center);
    world.build_gpu_pbr_scene_pass_into((320, 180), &quality, &mut belt, &mut pbr_pass);
    let unique_mats: BTreeSet<u32> = pbr_pass
        .get_draw_batches()
        .iter()
        .map(|batch: &GpuPbrDrawBatch| batch.get_material_index())
        .collect();
    assert!(pbr_pass.get_draw_batches().len() > 4);
    assert!(unique_mats.len() >= 4);
    let mut clearcoat_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    let _: &mut PrincipledMaterial3D = clearcoat_mat
        .set_base_color_factor([0.82, 0.08, 0.06, 1.0])
        .set_metallic_factor(0.25)
        .set_roughness_factor(0.14)
        .set_clearcoat_factor(1.0)
        .set_clearcoat_roughness_factor(0.06);
    let cc_mat_id: u32 = world.get_mut_principled_materials().len() as u32;
    world.get_mut_principled_materials().push(clearcoat_mat);
    let cc_mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "cc_cube",
        1.6,
        1.0,
        2.2,
        true,
        PbrMaterial::pbr(Color::hex(0xDC1A14), 0.25, 0.14, 0.34),
    )));
    let cc_pos: Vec3 = Vec3::new(
        car_center.get_x() + 2.4,
        car_center.get_y() + 0.6,
        car_center.get_z() - 2.4,
    );
    let cc_obj_idx: usize = world.spawn_object(
        "clearcoat_probe",
        cc_mesh_id,
        Transform3D::new(cc_pos, 0.0, Vec3::new(1.0, 1.0, 1.0)),
        PbrMaterial::default(),
        false,
    );
    let _: &mut SceneObject3D =
        world.get_mut_objects()[cc_obj_idx].set_principled_material_id(Some(cc_mat_id));
    world.get_mut_camera().look_at(cc_pos);
    let cc_rgba: &[u8] = renderer.render_world_rgba(&mut world, 128, 72, &quality);
    assert_eq!(cc_rgba.len(), 128 * 72 * 4);
    assert!(cc_rgba.iter().any(|px: &u8| *px > 16));
}

#[test]
fn audio_output_platform_bridge_route_respects_external_headset() {
    PlatformAudioBridge::clear_hooks();
    let backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    assert_eq!(backend.active_route(), AudioRouteKind::SystemDefault);
    assert!(backend.respects_external_headset());
    assert_eq!(
        backend.set_output_route(AudioRouteKind::Bluetooth),
        AudioRouteKind::Bluetooth
    );
    assert!(backend.respects_external_headset());
    assert_eq!(
        backend.set_output_route(AudioRouteKind::BuiltInSpeaker),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        backend.metrics().get_active_route(),
        AudioRouteKind::Bluetooth
    );
    assert_eq!(
        backend.set_output_route_force(AudioRouteKind::BuiltInSpeaker),
        AudioRouteKind::BuiltInSpeaker
    );
    assert!(!backend.respects_external_headset());
    let session: GameAudioSession = GameAudioSession::with_headless(true);
    assert_eq!(
        session.set_output_route(AudioRouteKind::WiredHeadset),
        AudioRouteKind::WiredHeadset
    );
    assert_eq!(session.active_route(), AudioRouteKind::WiredHeadset);
    assert!(session.respects_external_headset());
    assert_eq!(
        session.metrics().get_active_route(),
        AudioRouteKind::WiredHeadset
    );
    PlatformAudioBridge::clear_hooks();
}

#[test]
fn unified_example_apis_compile_and_execute_without_platform_cfg() {
    let clock: MonotonicInstant = MonotonicInstant::now();
    assert!(clock.elapsed_ms() >= 0.0);
    let platform: PlatformKind = PlatformKind::current();
    assert!(!platform.storage_root_label().is_empty());
    let wide_budget: u64 = platform.default_gpu_pixel_budget(1280.0);
    let compact_budget: u64 = platform.default_gpu_pixel_budget(390.0);
    assert_eq!(wide_budget, compact_budget);
    assert_eq!(wide_budget, 8_294_400);
    let _is_mobile: bool = platform.is_mobile();
    let _is_desktop: bool = platform.is_desktop();
    let _is_web: bool = platform.is_web();
    let kv: KeyValueStore = KeyValueStore::platform_default("euv_showcase_v0741");
    assert_eq!(kv.namespace(), "euv_showcase_v0741");
    let loader: AssetLoader = AssetLoader::new();
    loader.register_embedded("supercar/meta.txt", b"watertight".to_vec());
    assert_eq!(loader.load_text("supercar/meta.txt").unwrap(), "watertight");
}

#[test]
fn overview_version_badge_is_dynamic_and_mobile_bottom_nav_is_floating_pill() {
    let expected_badge: String = format!("Euv {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(overview_hero_version_badge(), expected_badge);
    assert_ne!(overview_hero_version_badge(), "Euv 0.57");
    ReactiveRuntime::reset();
    let safe_bottom: f32 = 34.0;
    let (mut app, _state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform_with_viewport(
            PlatformKind::Ios,
            RenderMode::Software,
            390,
            844,
            2.0,
            SafeAreaInsets::new(47.0, 0.0, safe_bottom, 0.0),
        )
        .unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let has_dynamic_badge: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(node.get_kind(), NodeKind::Text(txt) if txt == &expected_badge)
            })
        },
        false,
    );
    assert!(has_dynamic_badge);
    let (pill_rect_opt, has_outer_wrapper): (Option<Rect>, bool) = app.get_scene().with_read(
        |tree: &SceneTree| -> (Option<Rect>, bool) {
            let mut pill_rect: Option<Rect> = None;
            let mut full_width_wrapper: bool = false;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let lay: LayoutStyle = node.style_ref().get_layout();
                if lay.get_display() == Display::None
                    || lay.get_position() != Position::Fixed
                    || lay.bottom_offset().is_none()
                {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                let bounds: Rect = tree
                    .node_screen_bounds(nid)
                    .unwrap_or_else(|| node.get_layout_box().get_bounds());
                if bounds.get_height() <= 1.0 {
                    continue;
                }
                if lay.get_z_index() == Z_INDEX_CHROME {
                    pill_rect = Some(bounds);
                } else if bounds.get_width() >= 388.0 && bounds.bottom() >= 843.0 {
                    full_width_wrapper = true;
                }
            }
            (pill_rect, full_width_wrapper)
        },
        (None, false),
    );
    let pill_rect: Rect =
        pill_rect_opt.expect("mobile viewport must render centered floating pill bottom nav");
    assert!(!has_outer_wrapper);
    assert!(pill_rect.get_x() > 4.0);
    assert!(pill_rect.get_width() < 382.0);
    assert!(pill_rect.bottom() < 844.0 - safe_bottom);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 768, 1024, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    let visible_on_desktop: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, node): (usize, &SceneNode)| {
                    if !node.get_alive() {
                        return false;
                    }
                    let lay: LayoutStyle = node.style_ref().get_layout();
                    if lay.get_display() == Display::None
                        || lay.get_position() != Position::Fixed
                        || lay.get_z_index() != Z_INDEX_CHROME
                        || lay.bottom_offset().is_none()
                    {
                        return false;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let bounds: Rect = tree
                        .node_screen_bounds(nid)
                        .unwrap_or_else(|| node.get_layout_box().get_bounds());
                    bounds.get_height() > 1.0
                })
        },
        false,
    );
    assert!(!visible_on_desktop);
}

#[test]
fn showcase_reactive_version_badge_device_vsync_and_scroll_auto_hide_bottom_release() {
    let auto_cfg: RenderConfig = default_showcase_render_config(RenderMode::Auto, true);
    assert_eq!(auto_cfg.get_present_mode(), PresentMode::VSync);
    assert_eq!(auto_cfg.get_max_fps(), 0);
    let hw_cfg: RenderConfig = default_showcase_render_config(RenderMode::Hardware, true);
    assert_eq!(hw_cfg.get_present_mode(), PresentMode::VSync);
    assert_eq!(
        overview_hero_version_badge_for(""),
        overview_hero_version_badge()
    );
    assert_eq!(overview_hero_version_badge_for("v0.76.0"), "Euv 0.76.0");
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform_with_viewport(
            PlatformKind::Ios,
            RenderMode::Software,
            390,
            844,
            2.0,
            SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
        )
        .unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let mut hot_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = hot_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.74.3".to_string())
        .set_latest_version("0.76.0".to_string())
        .set_full_app_wasm_active(true);
    let _: bool = state.get_release_update_snapshot().set(hot_snap);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(state.effective_release_version(), "0.76.0");
    let has_reactive_ver: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes().iter().any(|node: &SceneNode| {
                node.get_alive()
                    && matches!(node.get_kind(), NodeKind::Text(txt) if txt == "Euv 0.76.0")
            })
        },
        false,
    );
    assert!(has_reactive_ver);
    let pill_visible: fn(&App) -> bool = |target_app: &App| -> bool {
        target_app.get_scene().with_read(
            |tree: &SceneTree| -> bool {
                tree.get_nodes()
                    .iter()
                    .enumerate()
                    .any(|(idx, node): (usize, &SceneNode)| {
                        if !node.get_alive() {
                            return false;
                        }
                        let lay: LayoutStyle = node.style_ref().get_layout();
                        if lay.get_display() == Display::None
                            || lay.get_position() != Position::Fixed
                            || lay.get_z_index() != Z_INDEX_CHROME
                            || lay.bottom_offset().is_none()
                        {
                            return false;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        let bounds: Rect = tree
                            .node_screen_bounds(nid)
                            .unwrap_or_else(|| node.get_layout_box().get_bounds());
                        bounds.get_height() > 1.0
                            && node.style_ref().get_paint().get_opacity() > 0.05
                    })
            },
            false,
        )
    };
    assert!(pill_visible(&app));
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..6_usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 160.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = settle_showcase_e2e_frames(&mut app);
    assert!(!pill_visible(&app));
}

fn settle_showcase_e2e_frames(app: &mut App) -> FrameStats {
    let mut last: FrameStats = app.step_frame().unwrap();
    for _ in 0..28_usize {
        last = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    last
}

#[test]
fn headless_e2e_all_27_showcase_routes_mobile_desktop_light_dark_zero_anomalies() {
    assert_eq!(SHOWCASE_ROUTES.len(), 28);
    let expected_badge: String = format!("Euv {}", env!("CARGO_PKG_VERSION"));
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let matrix: [(&str, PlatformKind, u32, u32, SafeAreaInsets, ThemeMode); 4] = [
        (
            "mobile-light",
            PlatformKind::Android,
            360,
            800,
            SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0),
            ThemeMode::Light,
        ),
        (
            "mobile-dark",
            PlatformKind::Ios,
            360,
            800,
            SafeAreaInsets::new(40.0, 0.0, 24.0, 0.0),
            ThemeMode::Dark,
        ),
        (
            "desktop-light",
            PlatformKind::MacOs,
            1440,
            900,
            SafeAreaInsets::default(),
            ThemeMode::Light,
        ),
        (
            "desktop-dark",
            PlatformKind::MacOs,
            1440,
            900,
            SafeAreaInsets::default(),
            ThemeMode::Dark,
        ),
    ];
    for (posture, platform, width, height, safe_area, theme_mode) in matrix {
        ReactiveRuntime::reset();
        ThemeTokens::set_reduced_motion(true);
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                width,
                height,
                1.0,
                safe_area,
            )
            .unwrap();
        let pref: ThemeModePreference = if theme_mode == ThemeMode::Dark {
            ThemeModePreference::Dark
        } else {
            ThemeModePreference::Light
        };
        state
            .get_theme()
            .set_mode_preference(pref, theme_mode == ThemeMode::Dark);
        let _: FrameStats = settle_showcase_e2e_frames(&mut app);
        for spec in SHOWCASE_ROUTES.iter() {
            let route_path: &str = spec.get_path();
            let _: bool = state.get_route().set_if_changed(route_path.to_string());
            let frame: FrameStats = settle_showcase_e2e_frames(&mut app);
            assert_ne!(
                frame.get_frame_hash(),
                0,
                "{posture} route {route_path} produced blank frame"
            );
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            assert_eq!(
                report.get_error_count(),
                0,
                "{posture} route {route_path} anomalies: {:?}",
                report.get_findings()
            );
            let blurred_count: usize = app.get_scene().with_read(
                |tree: &SceneTree| -> usize {
                    tree.get_nodes()
                        .iter()
                        .filter(|node: &&SceneNode| {
                            node.get_alive()
                                && node
                                    .style_ref()
                                    .get_paint()
                                    .box_shadow()
                                    .is_some_and(|sh: Shadow| sh.get_blur_radius() > 0.0)
                        })
                        .count()
                },
                0,
            );
            assert_eq!(
                blurred_count, 0,
                "{posture} route {route_path} must have 0 blurry shadows"
            );
            if route_path == ROUTE_OVERVIEW {
                let has_badge: bool = app.get_scene().with_read(
                    |tree: &SceneTree| -> bool {
                        tree.get_nodes().iter().any(|node: &SceneNode| {
                            node.get_alive()
                                && matches!(node.get_kind(), NodeKind::Text(txt) if txt == &expected_badge)
                        })
                    },
                    false,
                );
                assert!(
                    has_badge,
                    "{posture} overview must display dynamic badge {expected_badge}"
                );
            }
        }
    }
    ReactiveRuntime::reset();
}

#[test]
fn headless_e2e_mobile_scroll_auto_hide_inertia_and_full_bottom_release() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let safe_bottom: f32 = 34.0;
    let (mut app, _state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform_with_viewport(
            PlatformKind::Ios,
            RenderMode::Software,
            390,
            844,
            2.0,
            SafeAreaInsets::new(47.0, 0.0, safe_bottom, 0.0),
        )
        .unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let inspect_dock: fn(&App) -> (bool, bool, f32) = |target_app: &App| -> (bool, bool, f32) {
        target_app.get_scene().with_read(
            |tree: &SceneTree| -> (bool, bool, f32) {
                let mut outer_wrapper_vis: bool = false;
                let mut nav_vis: bool = false;
                let mut max_scroll_pad_bottom: f32 = 0.0;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let lay: LayoutStyle = node.style_ref().get_layout();
                    let is_shown: bool = lay.get_display() != Display::None;
                    if is_shown
                        && lay.get_position() == Position::Fixed
                        && lay.bottom_offset().is_some()
                    {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        let b: Rect = tree
                            .node_screen_bounds(nid)
                            .unwrap_or_else(|| node.get_layout_box().get_bounds());
                        if b.get_height() > 1.0 && node.style_ref().get_paint().get_opacity() > 0.05
                        {
                            if lay.get_z_index() == Z_INDEX_CHROME {
                                nav_vis = true;
                            } else if b.get_width() >= 388.0 && b.bottom() >= 843.0 {
                                outer_wrapper_vis = true;
                            }
                        }
                    }
                    if is_shown && lay.get_overflow() == Overflow::Scroll {
                        let pad_b: f32 = lay.get_padding().get_bottom();
                        if pad_b > max_scroll_pad_bottom {
                            max_scroll_pad_bottom = pad_b;
                        }
                    }
                }
                (outer_wrapper_vis, nav_vis, max_scroll_pad_bottom)
            },
            (false, false, 0.0),
        )
    };
    let (init_wrapper, init_nav, init_pad_b): (bool, bool, f32) = inspect_dock(&app);
    assert!(!init_wrapper);
    assert!(init_nav);
    assert!(init_pad_b > safe_bottom + 50.0);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 195.0, 620.0),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for step_idx in 1..=8_usize {
        let next_y: f32 = 620.0 - (step_idx as f32) * 38.0;
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(1, 195.0, next_y),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 195.0, 316.0),
    ));
    let _: FrameStats = settle_showcase_e2e_frames(&mut app);
    let (hidden_wrapper, hidden_nav, hidden_pad_b): (bool, bool, f32) = inspect_dock(&app);
    assert!(!hidden_wrapper);
    assert!(!hidden_nav);
    assert!(
        (hidden_pad_b - init_pad_b).abs() <= 0.5,
        "scroll auto-hide must keep bottom scroll padding invariant without relayout jump (init={init_pad_b}, hidden={hidden_pad_b})"
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 420.0),
    ));
    for _ in 0..16_usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -240.0)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: FrameStats = settle_showcase_e2e_frames(&mut app);
    let (restored_wrapper, restored_nav, restored_pad_b): (bool, bool, f32) = inspect_dock(&app);
    assert!(!restored_wrapper);
    assert!(restored_nav);
    assert!(restored_pad_b > safe_bottom + 50.0);
    let report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::default());
    assert_eq!(report.get_error_count(), 0, "{:?}", report.get_findings());
    ReactiveRuntime::reset();
}

fn find_guest_text_rect(list: &DisplayList, label: &str) -> Option<Rect> {
    list.get_commands()
        .iter()
        .find_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::TextRun { rect, text, .. } if text == label => Some(*rect),
            _ => None,
        })
}

fn click_guest_label(guest: &mut ExampleGuestApp, list: &DisplayList, label: &str) {
    let rect: Rect = find_guest_text_rect(list, label)
        .unwrap_or_else(|| panic!("guest display list missing interactive label {label}"));
    let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
    let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
    guest.handle_event(GuestHostEvent::Window(WindowEvent::PointerMove(
        WindowId::default(),
        PointerEvent::mouse(cx, cy),
    )));
    guest.handle_event(GuestHostEvent::Window(WindowEvent::PointerDown(
        WindowId::default(),
        PointerEvent::mouse(cx, cy),
    )));
    guest.handle_event(GuestHostEvent::Window(WindowEvent::PointerUp(
        WindowId::default(),
        PointerEvent::mouse(cx, cy),
    )));
}

#[test]
fn headless_e2e_real_full_app_guest_hotswap_routes_theme_and_version_upgrade() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut init_v1: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init_v1
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(2.0)
        .set_dark_mode(false)
        .set_platform_name("macos".to_string())
        .set_locale("en-US".to_string())
        .set_app_version("0.75.0".to_string());
    let mut guest_v1: ExampleGuestApp = ExampleGuestApp::init(init_v1.clone());
    let mut dl: DisplayList = DisplayList::default();
    assert!(guest_v1.render(1280.0, 800.0, 2.0, &mut dl));
    assert!(find_guest_text_rect(&dl, "Euv 0.75.0").is_some());
    assert!(find_guest_text_rect(&dl, "Full-App Hot Update Active").is_none());
    click_guest_label(&mut guest_v1, &dl, NAV_LABEL_SETTINGS);
    assert_eq!(guest_v1.get_state().get_route(), ROUTE_SETTINGS);
    assert!(guest_v1.render(1280.0, 800.0, 2.0, &mut dl));
    click_guest_label(&mut guest_v1, &dl, NAV_LABEL_OVERVIEW);
    assert_eq!(guest_v1.get_state().get_route(), ROUTE_OVERVIEW);
    assert!(guest_v1.render(1280.0, 800.0, 2.0, &mut dl));
    click_guest_label(&mut guest_v1, &dl, BTN_OPEN_3D_RT);
    assert_eq!(guest_v1.get_state().get_route(), ROUTE_GAME_3D);
    assert!(guest_v1.render(1280.0, 800.0, 2.0, &mut dl));
    guest_v1.handle_event(GuestHostEvent::Custom {
        channel: "navigate".to_string(),
        payload: ROUTE_REACTIVE.as_bytes().to_vec(),
    });
    guest_v1.handle_event(GuestHostEvent::Custom {
        channel: "toggle_theme".to_string(),
        payload: Vec::new(),
    });
    guest_v1.handle_event(GuestHostEvent::Custom {
        channel: "increment_counter".to_string(),
        payload: Vec::new(),
    });
    let envelope: GuestSwapEnvelope = guest_v1.snapshot_state();
    assert_eq!(envelope.get_app_version(), "0.75.0");
    let mut init_v2: GuestHostInit = init_v1;
    let _: &mut GuestHostInit = init_v2.set_app_version("0.76.0".to_string());
    let mut guest_v2: ExampleGuestApp = ExampleGuestApp::init(init_v2);
    guest_v2.restore_state(envelope).unwrap();
    assert_eq!(guest_v2.get_state().get_route(), ROUTE_REACTIVE);
    assert_eq!(guest_v2.get_state().get_reactive_counter(), 2);
    assert!(guest_v2.render(1280.0, 800.0, 2.0, &mut dl));
    click_guest_label(&mut guest_v2, &dl, SHOWCASE_BRAND);
    assert_eq!(guest_v2.get_state().get_route(), ROUTE_OVERVIEW);
    assert!(guest_v2.render(1280.0, 800.0, 2.0, &mut dl));
    assert!(find_guest_text_rect(&dl, "Euv 0.76.0").is_some());
    assert!(find_guest_text_rect(&dl, "Full-App Hot Update Active").is_none());
    click_guest_label(&mut guest_v2, &dl, NAV_LABEL_THEMES);
    assert_eq!(guest_v2.get_state().get_route(), ROUTE_THEMES);
    ReactiveRuntime::reset();
}

#[test]
fn game_hud_pills_match_rounded_border_radius_and_contain_wrapped_text() {
    let mut dl: DisplayList = DisplayList::default();
    let bounds: Rect = Rect::new(0.0, 0.0, 320.0, 480.0);
    let mut ctx: GameRenderContext<'_> = GameRenderContext::new(bounds, &mut dl);
    let pill: Rect = Rect::new(10.0, 420.0, 300.0, 46.0);
    ctx.fill_rounded_rect(pill, Color::rgba(9, 13, 24, 212), 8.0);
    ctx.stroke_rounded_rect(pill, 1.0, Color::rgba(148, 163, 184, 72), 8.0);
    let inner_text: Rect = Rect::new(18.0, 425.5, 284.0, 37.0);
    ctx.draw_text_in_rect(
        inner_text,
        "120 km/h · AUTO · Chase · Day · Clear · 60 FPS · GPU PBR High · 1280x720 · 4.20ms · 48.2k tris · Exp 1.00".to_string(),
        10.5,
        Color::hex(0xE2E8F0),
        TextOverflow::Wrap,
    );
    let cmds: &[DrawCommand] = dl.get_commands();
    let fill_radii: Vec<(Rect, f32)> = cmds
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                border,
            } if color.get_alpha() > 0 && border.get_width() <= 0.01 => {
                Some((*rect, radius.get_top_left()))
            }
            _ => None,
        })
        .collect();
    let border_radii: Vec<(Rect, f32)> = cmds
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                border,
            } if color.get_alpha() == 0 && border.get_width() > 0.0 => {
                Some((*rect, radius.get_top_left()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(fill_radii.len(), 1);
    assert_eq!(border_radii.len(), 1);
    assert_eq!(fill_radii[0].0, border_radii[0].0);
    assert!((fill_radii[0].1 - 8.0).abs() <= 0.01);
    assert!((border_radii[0].1 - 8.0).abs() <= 0.01);
    let mut saw_clip: bool = false;
    let mut saw_pop: bool = false;
    let mut saw_text: bool = false;
    for cmd in cmds.iter() {
        match cmd {
            DrawCommand::PushClip(clip_rect) => {
                saw_clip = true;
                assert!(clip_rect.get_x() >= pill.get_x());
                assert!(clip_rect.get_y() >= pill.get_y());
                assert!(clip_rect.right() <= pill.right());
                assert!(clip_rect.bottom() <= pill.bottom());
            }
            DrawCommand::TextRun { rect, style, .. } => {
                saw_text = true;
                assert_eq!(style.get_overflow(), TextOverflow::Wrap);
                assert!(rect.get_x() >= pill.get_x());
                assert!(rect.get_y() >= pill.get_y());
                assert!(rect.right() <= pill.right());
                assert!(rect.bottom() <= pill.bottom());
            }
            DrawCommand::PopClip => {
                saw_pop = true;
            }
            _ => {}
        }
    }
    assert!(saw_clip && saw_text && saw_pop);
}

#[test]
fn showcase_racing_and_game_pages_upward_scroll_converges_without_layout_loop() {
    let postures: [(&str, PlatformKind, u32, u32, SafeAreaInsets); 3] = [
        (
            "ios-phone-390x844",
            PlatformKind::Ios,
            390,
            844,
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
        ),
        (
            "ios-compact-375x667",
            PlatformKind::Ios,
            375,
            667,
            SafeAreaInsets::new(20.0, 0.0, 0.0, 0.0),
        ),
        (
            "macos-desktop-1280x800",
            PlatformKind::MacOs,
            1280,
            800,
            SafeAreaInsets::default(),
        ),
    ];
    let routes: [&str; 5] = [
        ROUTE_GAME_3D,
        ROUTE_GAME,
        ROUTE_WATER,
        ROUTE_BLENDER,
        ROUTE_OVERVIEW,
    ];
    for (posture, platform, width, height, safe_area) in postures {
        ReactiveRuntime::reset();
        ThemeTokens::set_reduced_motion(false);
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                width,
                height,
                1.0,
                safe_area,
            )
            .unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = settle_showcase_e2e_frames(&mut app);

        for route in routes {
            let _: bool = state.get_route().set_if_changed(route.to_string());
            let _: FrameStats = settle_showcase_e2e_frames(&mut app);

            let scroll_id_opt: Option<NodeId> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.scroll_nodes()
                        .iter()
                        .copied()
                        .filter(|nid: &NodeId| tree.is_node_visible(*nid))
                        .max_by(|a: &NodeId, b: &NodeId| {
                            let ha: f32 = tree
                                .get_node(*a)
                                .map(|n: &SceneNode| n.layout_box_ref().get_bounds().get_height())
                                .unwrap_or(0.0);
                            let hb: f32 = tree
                                .get_node(*b)
                                .map(|n: &SceneNode| n.layout_box_ref().get_bounds().get_height())
                                .unwrap_or(0.0);
                            ha.total_cmp(&hb)
                        })
                },
                None,
            );
            let scroll_id: NodeId =
                scroll_id_opt.expect("active showcase route must expose a visible ScrollView");
            let (init_view_h, init_content_h): (f32, f32) = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id)
                        .map(|n: &SceneNode| {
                            (
                                n.layout_box_ref().get_content_bounds().get_height(),
                                n.layout_box_ref().get_content_size().get_height(),
                            )
                        })
                        .unwrap_or((0.0, 0.0))
                },
                (0.0, 0.0),
            );

            let drag_x: f32 = (width as f32) * 0.5;
            let drag_start_y: f32 = ((height as f32) - safe_area.get_bottom() - 96.0).max(200.0);
            let mut pointer_id: u64 = 100;
            let mut max_seen_y: f32 = 0.0;
            let mut reversals: u32 = 0;
            let mut prev_y: f32 = 0.0;
            for swipe_idx in 0..3u32 {
                pointer_id = pointer_id.saturating_add(1);
                let mut cur_touch_y: f32 = drag_start_y;
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    PointerEvent::new(
                        pointer_id,
                        PointerDevice::Touch,
                        Point::new(drag_x, cur_touch_y),
                        PointerButton::Primary,
                        1.0,
                        Modifiers::default(),
                    ),
                ));
                for _ in 0..8u32 {
                    cur_touch_y = (cur_touch_y - 22.0).max(120.0);
                    app.dispatch_window_event(WindowEvent::PointerMove(
                        wid,
                        PointerEvent::new(
                            pointer_id,
                            PointerDevice::Touch,
                            Point::new(drag_x, cur_touch_y),
                            PointerButton::Primary,
                            1.0,
                            Modifiers::default(),
                        ),
                    ));
                    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                    let (cur_y, cur_view_h, cur_content_h): (f32, f32, f32) =
                        app.get_scene().with_read(
                            |tree: &SceneTree| {
                                tree.get_node(scroll_id)
                                    .map(|n: &SceneNode| {
                                        (
                                            n.layout_box_ref().get_scroll_offset().get_y(),
                                            n.layout_box_ref().get_content_bounds().get_height(),
                                            n.layout_box_ref().get_content_size().get_height(),
                                        )
                                    })
                                    .unwrap_or((0.0, 0.0, 0.0))
                            },
                            (0.0, 0.0, 0.0),
                        );
                    if cur_y + 1.5 < prev_y {
                        reversals = reversals.saturating_add(1);
                    }
                    prev_y = cur_y;
                    if cur_y > max_seen_y {
                        max_seen_y = cur_y;
                    }
                    assert!(
                        (cur_view_h - init_view_h).abs() <= 1.0,
                        "{posture} {route} swipe {swipe_idx}: ScrollView height oscillated (init={init_view_h}, cur={cur_view_h})"
                    );
                    assert!(
                        (cur_content_h - init_content_h).abs() <= 24.0,
                        "{posture} {route} swipe {swipe_idx}: ScrollView content height collapsed/looped (init={init_content_h}, cur={cur_content_h})"
                    );
                }
                app.dispatch_window_event(WindowEvent::PointerUp(
                    wid,
                    PointerEvent::new(
                        pointer_id,
                        PointerDevice::Touch,
                        Point::new(drag_x, cur_touch_y),
                        PointerButton::Primary,
                        0.0,
                        Modifiers::default(),
                    ),
                ));
                for _ in 0..16u32 {
                    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                }
            }
            assert_eq!(
                reversals, 0,
                "{posture} {route}: upward touch drag triggered scroll/layout snap-back oscillation (reversals={reversals}, max_seen_y={max_seen_y})"
            );

            let settled_up_y: f32 = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id)
                        .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                        .unwrap_or(0.0)
                },
                0.0,
            );
            for _ in 0..12u32 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                let stable_y: f32 = app.get_scene().with_read(
                    |tree: &SceneTree| {
                        tree.get_node(scroll_id)
                            .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                            .unwrap_or(0.0)
                    },
                    0.0,
                );
                assert!(
                    (stable_y - settled_up_y).abs() <= 0.5,
                    "{posture} {route}: scroll_y oscillated after settling (settled={settled_up_y}, cur={stable_y})"
                );
            }

            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(drag_x, drag_start_y),
            ));
            for _ in 0..10u32 {
                app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            for _ in 0..12u32 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let back_top_y: f32 = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id)
                        .map(|n: &SceneNode| n.layout_box_ref().get_scroll_offset().get_y())
                        .unwrap_or(0.0)
                },
                0.0,
            );
            assert!(
                back_top_y <= 1.0,
                "{posture} {route}: downward scroll failed to return cleanly to top (y={back_top_y})"
            );
        }
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
    }
}

#[test]
fn showcase_all_27_routes_narrow_mobile_duo_and_desktop_ui_anomaly_and_flat_elevation_sweep() {
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let postures: [(&str, PlatformKind, u32, u32, SafeAreaInsets, ThemeMode); 4] = [
        (
            "narrow-320x640-light",
            PlatformKind::Ios,
            320,
            640,
            SafeAreaInsets::new(20.0, 0.0, 0.0, 0.0),
            ThemeMode::Light,
        ),
        (
            "iphone-390x844-dark",
            PlatformKind::Ios,
            390,
            844,
            SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
            ThemeMode::Dark,
        ),
        (
            "iphone-duo-466x678-light",
            PlatformKind::Ios,
            466,
            678,
            SafeAreaInsets::new(0.0, 84.0, 34.0, 0.0),
            ThemeMode::Light,
        ),
        (
            "desktop-1280x800-dark",
            PlatformKind::MacOs,
            1280,
            800,
            SafeAreaInsets::default(),
            ThemeMode::Dark,
        ),
    ];
    for (posture, platform, width, height, safe_area, theme_mode) in postures {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        ThemeTokens::set_reduced_motion(true);
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                width,
                height,
                1.0,
                safe_area,
            )
            .unwrap();
        let pref: ThemeModePreference = if theme_mode == ThemeMode::Dark {
            ThemeModePreference::Dark
        } else {
            ThemeModePreference::Light
        };
        state
            .get_theme()
            .set_mode_preference(pref, theme_mode == ThemeMode::Dark);
        let _: FrameStats = settle_showcase_e2e_frames(&mut app);

        if posture == "iphone-390x844-dark" {
            let has_outer_skirt: bool = app.get_scene().with_read(
                |tree: &SceneTree| -> bool {
                    tree.get_nodes()
                        .iter()
                        .enumerate()
                        .any(|(idx, node): (usize, &SceneNode)| {
                            if !node.get_alive() {
                                return false;
                            }
                            let lay: LayoutStyle = node.style_ref().get_layout();
                            if lay.get_display() == Display::None
                                || lay.get_position() != Position::Fixed
                                || lay.bottom_offset().is_none()
                                || lay.get_z_index() == Z_INDEX_CHROME
                            {
                                return false;
                            }
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            let b: Rect = tree
                                .node_screen_bounds(nid)
                                .unwrap_or_else(|| node.layout_box_ref().get_bounds());
                            b.get_width() >= (width as f32) - 2.0
                                && b.bottom() >= (height as f32) - 1.5
                                && node.style_ref().get_paint().get_opacity() > 0.05
                        })
                },
                false,
            );
            assert!(
                !has_outer_skirt,
                "{posture}: floating pill bottom nav must not mount a full-width outer skirt wrapper"
            );
        }

        if posture == "iphone-duo-466x678-light" {
            let duo_divider: Option<Rect> = app.get_scene().with_read(
                |tree: &SceneTree| -> Option<Rect> {
                    for node in tree.get_nodes().iter() {
                        if !node.get_alive() {
                            continue;
                        }
                        let lay: LayoutStyle = node.style_ref().get_layout();
                        if lay.get_position() == Position::Fixed
                            && lay.get_display() == Display::Flex
                            && lay.get_z_index() == Z_INDEX_CHROME
                            && matches!(lay.get_width(), Length::Number(w) if w > 0.5 && w <= 2.5)
                            && matches!(lay.get_height(), Length::Number(h) if h >= 676.0)
                        {
                            return Some(node.layout_box_ref().get_bounds());
                        }
                    }
                    None
                },
                None,
            );
            let div_rect: Rect = duo_divider
                .expect("iPhone Duo posture must render a crisp 1px vertical rail divider");
            assert!(
                (div_rect.get_x() - 382.0).abs() <= 1.5,
                "{posture}: vertical rail divider must align at x=382, got {:?}",
                div_rect
            );
        }

        for spec in SHOWCASE_ROUTES.iter() {
            let route_path: &str = spec.get_path();
            let _: bool = state.get_route().set_if_changed(route_path.to_string());
            let frame: FrameStats = settle_showcase_e2e_frames(&mut app);
            assert_ne!(
                frame.get_frame_hash(),
                0,
                "{posture} route {route_path} produced blank frame"
            );
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            assert_eq!(
                report.get_error_count(),
                0,
                "{posture} route {route_path} anomalies: {:?}",
                report.get_findings()
            );
            let blurry_shadows: usize = app.get_scene().with_read(
                |tree: &SceneTree| -> usize {
                    tree.get_nodes()
                        .iter()
                        .filter(|node: &&SceneNode| {
                            node.get_alive()
                                && node
                                    .style_ref()
                                    .get_paint()
                                    .box_shadow()
                                    .is_some_and(|sh: Shadow| sh.get_blur_radius() > 0.0)
                        })
                        .count()
                },
                0,
            );
            assert_eq!(
                blurry_shadows, 0,
                "{posture} route {route_path} must have 0 blurry shadows"
            );
            if route_path == ROUTE_RENDER {
                let (any_shadow_count, has_flat_label): (usize, bool) = app.get_scene().with_read(
                    |tree: &SceneTree| -> (usize, bool) {
                        let mut shadows: usize = 0;
                        let mut flat_text: bool = false;
                        for (idx, node) in tree.get_nodes().iter().enumerate() {
                            if !node.get_alive() {
                                continue;
                            }
                            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                            if !tree.is_node_visible(nid) {
                                continue;
                            }
                            if node.style_ref().get_paint().box_shadow().is_some() {
                                shadows += 1;
                            }
                            if matches!(node.get_kind(), NodeKind::Text(txt) if txt.contains("blur=0px"))
                            {
                                flat_text = true;
                            }
                        }
                        (shadows, flat_text)
                    },
                    (0, false),
                );
                assert_eq!(
                    any_shadow_count, 0,
                    "{posture} /render must use flat border/surface elevation with 0 Paint::Shadow nodes"
                );
                assert!(
                    has_flat_label,
                    "{posture} /render must display flat elevation blur=0px metadata"
                );
            }
        }
    }
    ThemeTokens::set_reduced_motion(false);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}

#[test]
fn showcase_topbar_scheme_dropdown_exit_animation_hot_update_pill_and_pc_hover_invariants() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    ThemeTokens::set_reduced_motion(false);

    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform_with_viewport(
            PlatformKind::MacOs,
            RenderMode::Software,
            1280,
            800,
            1.0,
            SafeAreaInsets::default(),
        )
        .unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = settle_showcase_e2e_frames(&mut app);

    let find_a11y_rect: fn(&App, &str) -> Option<Rect> = |target_app: &App, label: &str| {
        target_app.get_scene().with_read(
            |tree: &SceneTree| -> Option<Rect> {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_label() == label)
                    {
                        return tree.node_screen_bounds(nid);
                    }
                }
                None
            },
            None,
        )
    };
    let inspect_menu: fn(&App) -> Option<(Display, PointerEvents, f32)> = |target_app: &App| {
        target_app.get_scene().with_read(
            |tree: &SceneTree| -> Option<(Display, PointerEvents, f32)> {
                for node in tree.get_nodes().iter() {
                    if !node.get_alive() {
                        continue;
                    }
                    if node
                        .a11y_props_ref()
                        .is_some_and(|props: &A11yProps| props.get_role() == A11yRole::Menu)
                    {
                        return Some((
                            node.style_ref().get_layout().get_display(),
                            node.style_ref().get_paint().get_pointer_events(),
                            node.style_ref().get_paint().get_opacity(),
                        ));
                    }
                }
                None
            },
            None,
        )
    };

    let palette_rect: Rect =
        find_a11y_rect(&app, BTN_SCHEME_A11Y).expect("desktop topbar Palette button must exist");
    let palette_pt: Point = Point::new(
        palette_rect.get_x() + palette_rect.get_width() * 0.5,
        palette_rect.get_y() + palette_rect.get_height() * 0.5,
    );
    example_click(&mut app, wid, palette_pt);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    for _ in 0..24u32 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (open_disp, open_pe, open_op): (Display, PointerEvents, f32) =
        inspect_menu(&app).expect("scheme menu must be mounted");
    assert_eq!(open_disp, Display::Flex);
    assert_eq!(open_pe, PointerEvents::Auto);
    assert!(open_op >= 0.95);

    let material_rect: Rect =
        find_a11y_rect(&app, "Material").expect("Material scheme option must be visible");
    let material_pt: Point = Point::new(
        material_rect.get_x() + material_rect.get_width() * 0.5,
        material_rect.get_y() + material_rect.get_height() * 0.5,
    );
    example_click(&mut app, wid, material_pt);
    assert_eq!(
        state.get_theme().get_scheme().get_untracked(),
        DesignScheme::Material
    );
    for _ in 0..4u32 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (mid_disp, mid_pe, mid_op): (Display, PointerEvents, f32) =
        inspect_menu(&app).expect("scheme menu must remain mounted during exit");
    assert_eq!(
        mid_disp,
        Display::Flex,
        "scheme dropdown must animate out smoothly instead of snapping Display::None on frame 0"
    );
    assert_eq!(
        mid_pe,
        PointerEvents::None,
        "closing scheme dropdown must immediately disable pointer events"
    );
    assert!(
        mid_op > 0.01 && mid_op < 0.99,
        "scheme dropdown opacity must interpolate smoothly during exit, got {mid_op}"
    );
    for _ in 0..24u32 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (closed_disp, closed_pe, _): (Display, PointerEvents, f32) =
        inspect_menu(&app).expect("scheme menu node must exist after exit");
    assert_eq!(closed_disp, Display::None);
    assert_eq!(closed_pe, PointerEvents::None);

    let sample_bg_at: fn(&DisplayList, Point) -> Color = |list: &DisplayList, pt: Point| -> Color {
        let mut color: Color = COLOR_WHITE;
        for cmd in list.get_commands().iter() {
            match cmd {
                DrawCommand::Clear(c) => {
                    color = *c;
                }
                DrawCommand::FillRoundedRect { rect, color: c, .. }
                    if c.get_alpha() > 0
                        && pt.get_x() >= rect.get_x()
                        && pt.get_x() <= rect.right()
                        && pt.get_y() >= rect.get_y()
                        && pt.get_y() <= rect.bottom() =>
                {
                    color = *c;
                }
                _ => {}
            }
        }
        color
    };
    let vp: Size = Size::new(1280.0, 800.0);
    let mut dl: DisplayList = DisplayList::default();
    for label in [BTN_SEARCH_A11Y, BTN_MODE_A11Y, BTN_SETTINGS_A11Y] {
        let rect: Rect = find_a11y_rect(&app, label).expect("desktop topbar button must exist");
        let cx: f32 = rect.get_x() + rect.get_width() * 0.5;
        let cy: f32 = rect.get_y() + rect.get_height() * 0.5;
        let probe: Point = Point::new(rect.get_x() + 2.0, rect.get_y() + 2.0);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(10.0, 790.0),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        app.get_scene().with_read(
            |tree: &SceneTree| PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl),
            (),
        );
        let idle_bg: Color = sample_bg_at(&dl, probe);
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        app.get_scene().with_read(
            |tree: &SceneTree| PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl),
            (),
        );
        assert_eq!(
            sample_bg_at(&dl, probe),
            idle_bg,
            "PC topbar button {label} background must not change on hover"
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        app.get_scene().with_read(
            |tree: &SceneTree| PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl),
            (),
        );
        assert_eq!(
            sample_bg_at(&dl, probe),
            idle_bg,
            "PC topbar button {label} background must not change on pointer-down"
        );
        app.dispatch_window_event(WindowEvent::PointerCancel(wid, 0));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }

    let mut snap_dl: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = snap_dl
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_downloaded_bytes(50)
        .set_total_bytes(100);
    let _: bool = state.get_release_update_snapshot().set(snap_dl);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        find_a11y_rect(&app, BTN_UPDATE_PROGRESS_A11Y).is_none(),
        "topbar must not display download progress during Downloading"
    );

    let mut snap_ver: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = snap_ver.set_phase(ReleaseUpdatePhase::Verifying);
    let _: bool = state.get_release_update_snapshot().set(snap_ver);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(
        find_a11y_rect(&app, BTN_UPDATE_PROGRESS_A11Y).is_none(),
        "topbar must not display download progress during Verifying"
    );

    for done_phase in [
        ReleaseUpdatePhase::AppliedWasm,
        ReleaseUpdatePhase::UpToDate,
    ] {
        let mut snap_done: ReleaseUpdateSnapshot =
            state.get_release_update_snapshot().get_untracked();
        let _: &mut ReleaseUpdateSnapshot = snap_done
            .set_phase(done_phase)
            .set_current_version("0.75.3".to_string())
            .set_latest_version("0.75.3".to_string())
            .set_full_app_wasm_active(true);
        let _: bool = state.get_release_update_snapshot().set(snap_done);
        let _: FrameStats = app.step_frame().unwrap();
        assert!(
            find_a11y_rect(&app, BTN_UPDATE_PROGRESS_A11Y).is_none(),
            "topbar update pill must hide once hot update completes ({done_phase:?})"
        );
        let has_hot_label: bool = app.get_scene().with_read(
            |tree: &SceneTree| -> bool {
                tree.get_nodes()
                    .iter()
                    .enumerate()
                    .any(|(idx, node): (usize, &SceneNode)| {
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        node.get_alive()
                            && tree.is_node_visible(nid)
                            && matches!(node.get_kind(), NodeKind::Text(txt) if txt.contains("0.75.3 Hot"))
                    })
            },
            false,
        );
        assert!(
            !has_hot_label,
            "completed hot update must not display legacy Hot suffix in topbar"
        );
        let has_hero_ver: bool = app.get_scene().with_read(
            |tree: &SceneTree| -> bool {
                tree.get_nodes().iter().any(|node: &SceneNode| {
                    node.get_alive()
                        && matches!(node.get_kind(), NodeKind::Text(txt) if txt == "Euv 0.75.3")
                })
            },
            false,
        );
        assert!(
            has_hero_ver,
            "Overview Hero badge must show live effective version Euv 0.75.3"
        );
    }

    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    let _: FrameStats = settle_showcase_e2e_frames(&mut app);
    let settings_has_ver: bool = app.get_scene().with_read(
        |tree: &SceneTree| -> bool {
            tree.get_nodes()
                .iter()
                .enumerate()
                .any(|(idx, node): (usize, &SceneNode)| {
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    node.get_alive()
                        && tree.is_node_visible(nid)
                        && matches!(node.get_kind(), NodeKind::Text(txt) if txt.contains("0.75.3"))
                })
        },
        false,
    );
    assert!(
        settings_has_ver,
        "Settings page must reflect live effective version 0.75.3"
    );

    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}

#[test]
fn showcase_game2d_and_game3d_canvas_rounded_border_parity_and_hud_containment() {
    let cases: [(&str, PlatformKind, u32, u32, SafeAreaInsets); 2] = [
        (
            "narrow-320x640",
            PlatformKind::Ios,
            320,
            640,
            SafeAreaInsets::new(20.0, 0.0, 0.0, 0.0),
        ),
        (
            "desktop-1280x800",
            PlatformKind::MacOs,
            1280,
            800,
            SafeAreaInsets::default(),
        ),
    ];
    for (label, platform, width, height, safe_area) in cases {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        ThemeTokens::set_reduced_motion(true);
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                width,
                height,
                1.0,
                safe_area,
            )
            .unwrap();
        let vp: Size = Size::new(width as f32, height as f32);
        let _: FrameStats = settle_showcase_e2e_frames(&mut app);

        for (route, hud_bg) in [
            (ROUTE_GAME, Color::rgba(6, 11, 24, 216)),
            (ROUTE_GAME_3D, Color::rgba(9, 13, 24, 212)),
        ] {
            let _: bool = state.get_route().set_if_changed(route.to_string());
            for _ in 0..8u32 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let mut dl: DisplayList = DisplayList::default();
            let capture_vp: Size = Size::new(vp.get_width(), vp.get_height().max(1100.0));
            app.get_scene().with_read(
                |tree: &SceneTree| PaintPass::build(tree, capture_vp, 1.0, COLOR_WHITE, &mut dl),
                (),
            );
            let cmds: &[DrawCommand] = dl.get_commands();
            let rounded_fills: Vec<(Rect, f32)> = cmds
                .iter()
                .filter_map(|cmd: &DrawCommand| match cmd {
                    DrawCommand::FillRoundedRect {
                        rect,
                        color,
                        radius,
                        border,
                    } if color.get_alpha() > 0
                        && border.get_width() <= 0.01
                        && radius.get_top_left() >= 4.0 =>
                    {
                        Some((*rect, radius.get_top_left()))
                    }
                    _ => None,
                })
                .collect();
            let mut rounded_strokes: usize = 0;
            for cmd in cmds.iter() {
                if let DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    border,
                } = cmd
                    && color.get_alpha() == 0
                    && border.get_width() > 0.0
                {
                    if radius.get_top_left() >= 4.0 {
                        rounded_strokes += 1;
                    }
                    for &(fill_rect, fill_rad) in rounded_fills.iter() {
                        let same_rect: bool = (fill_rect.get_x() - rect.get_x()).abs() <= 1.0
                            && (fill_rect.get_y() - rect.get_y()).abs() <= 1.0
                            && (fill_rect.get_width() - rect.get_width()).abs() <= 1.0
                            && (fill_rect.get_height() - rect.get_height()).abs() <= 1.0;
                        if same_rect {
                            assert!(
                                (radius.get_top_left() - fill_rad).abs() <= 0.5,
                                "{label} {route}: rounded fill (r={fill_rad}) has mismatched stroke radius (r={}) at {:?}",
                                radius.get_top_left(),
                                rect
                            );
                        }
                    }
                }
            }
            assert!(
                rounded_strokes >= 1,
                "{label} {route}: expected rounded arena/HUD strokes in rendered display list"
            );

            let hud_pill_opt: Option<(usize, Rect)> =
                cmds.iter()
                    .enumerate()
                    .find_map(|(idx, cmd): (usize, &DrawCommand)| match cmd {
                        DrawCommand::FillRoundedRect {
                            rect,
                            color,
                            radius,
                            ..
                        } if color.get_red() == hud_bg.get_red()
                            && color.get_green() == hud_bg.get_green()
                            && color.get_blue() == hud_bg.get_blue()
                            && color.get_alpha() >= 180
                            && (radius.get_top_left() - 8.0).abs() <= 0.1 =>
                        {
                            Some((idx, *rect))
                        }
                        _ => None,
                    });
            let (hud_idx, hud_rect): (usize, Rect) = hud_pill_opt
                .unwrap_or_else(|| panic!("{label} {route}: missing rounded HUD pill fill"));
            let has_matching_hud_stroke: bool =
                cmds[hud_idx..].iter().take(6).any(|cmd: &DrawCommand| {
                    matches!(
                        cmd,
                        DrawCommand::FillRoundedRect {
                            rect,
                            color,
                            radius,
                            border,
                        } if color.get_alpha() == 0
                            && border.get_width() > 0.0
                            && (radius.get_top_left() - 8.0).abs() <= 0.1
                            && (rect.get_x() - hud_rect.get_x()).abs() <= 0.5
                            && (rect.get_y() - hud_rect.get_y()).abs() <= 0.5
                            && (rect.get_width() - hud_rect.get_width()).abs() <= 0.5
                            && (rect.get_height() - hud_rect.get_height()).abs() <= 0.5
                    )
                });
            assert!(
                has_matching_hud_stroke,
                "{label} {route}: HUD pill must emit matching 8px rounded stroke"
            );
            let hud_text_rect_opt: Option<Rect> =
                cmds[hud_idx..]
                    .iter()
                    .take(12)
                    .find_map(|cmd: &DrawCommand| match cmd {
                        DrawCommand::TextRun { rect, style, .. }
                            if style.get_overflow() == TextOverflow::Wrap =>
                        {
                            Some(*rect)
                        }
                        _ => None,
                    });
            let hud_text_rect: Rect = hud_text_rect_opt
                .unwrap_or_else(|| panic!("{label} {route}: missing wrapped HUD TextRun"));
            assert!(
                hud_text_rect.get_x() >= hud_rect.get_x() - 0.5
                    && hud_text_rect.get_y() >= hud_rect.get_y() - 0.5
                    && hud_text_rect.right() <= hud_rect.right() + 0.5
                    && hud_text_rect.bottom() <= hud_rect.bottom() + 0.5,
                "{label} {route}: HUD text {:?} spilled outside HUD pill {:?}",
                hud_text_rect,
                hud_rect
            );
        }
    }
    ThemeTokens::set_reduced_motion(false);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}

#[test]
fn showcase_a11y_page_exposes_landmarks_modal_trap_live_regions_and_automation_schema() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    ThemeTokens::set_reduced_motion(true);
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform_with_viewport(
            PlatformKind::MacOs,
            RenderMode::Software,
            1280,
            840,
            1.0,
            SafeAreaInsets::default(),
        )
        .unwrap();
    state.get_router().push(ROUTE_A11Y);
    let _: FrameStats = settle_showcase_e2e_frames(&mut app);
    let ai_nodes: Vec<AiA11yNode> = AiSchemaProtocol::accessibility_tree(&app);
    assert!(
        ai_nodes
            .iter()
            .any(|n: &AiA11yNode| n.get_role() == "Main" && n.get_label() == A11Y_PAGE_TITLE)
    );
    assert!(
        ai_nodes
            .iter()
            .any(|n: &AiA11yNode| n.get_role() == "Heading" && n.get_heading_level() == 1)
    );
    assert!(
        ai_nodes
            .iter()
            .any(|n: &AiA11yNode| n.get_role() == "Alert" && n.get_live_region() == "polite")
    );
    assert!(
        ai_nodes
            .iter()
            .any(|n: &AiA11yNode| n.get_role() == "Tab" && n.selected_state() == Some(true))
    );
    assert!(
        ai_nodes
            .iter()
            .any(|n: &AiA11yNode| n.get_role() == "ProgressBar")
    );
    for node in ai_nodes.iter() {
        let _: Option<bool> = node.checked_state();
        let _: Option<bool> = node.expanded_state();
        let _: Option<bool> = node.selected_state();
        let _: (Option<f32>, Option<f32>, Option<f32>) = node.value_range();
    }
    let mut auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_BTN_PRIMARY_FOCUS))
        .unwrap();
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_BTN_POLITE))
        .unwrap();
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_BTN_ASSERTIVE))
        .unwrap();
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_BTN_OPEN_MODAL))
        .unwrap();
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_MODAL_CONFIRM))
        .unwrap();
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_BTN_OPEN_MODAL))
        .unwrap();
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_MODAL_CLOSE))
        .unwrap();
    let _: FrameStats = auto
        .click(&UiSelector::a11y_label(A11Y_BTN_REFRESH_INSPECTOR))
        .unwrap();
    ThemeTokens::set_reduced_motion(false);
    ThemeTokens::set_high_contrast(false);
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}

#[test]
fn guest_hot_swap_preserves_hidpi_viewport_game_ticks_and_interaction() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    let mut init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = init
        .set_viewport_width(1280.0)
        .set_viewport_height(800.0)
        .set_scale_factor(2.0)
        .set_safe_area([0.0; 4])
        .set_dark_mode(false)
        .set_locale("en-US".to_string())
        .set_platform_name("macOS".to_string())
        .set_app_version("0.77.1".to_string())
        .set_unix_time_ms(1_798_087_000_000)
        .set_host_arch("aarch64".to_string());
    let mut guest: ExampleGuestApp = ExampleGuestApp::init(init);
    let mut dl: DisplayList = DisplayList::default();
    assert!(guest.render(1280.0, 800.0, 2.0, &mut dl));
    assert!((dl.get_viewport().get_width() - 1280.0).abs() <= 0.5);
    assert!((dl.get_viewport().get_height() - 800.0).abs() <= 0.5);
    assert!((dl.get_scale_factor() - 2.0).abs() <= 0.01);
    let (logical_w, logical_h, phys_w, phys_h): (f32, f32, u32, u32) = {
        let app_ref: &App = guest.app.as_deref().expect("mounted guest app");
        let ws: WindowState = app_ref.get_window_state();
        (
            ws.get_logical_width(),
            ws.get_logical_height(),
            ws.get_physical_width(),
            ws.get_physical_height(),
        )
    };
    assert!(
        (logical_w - 1280.0).abs() <= 0.5 && (logical_h - 800.0).abs() <= 0.5,
        "guest HiDPI logical viewport must not double-scale: got {logical_w}x{logical_h}"
    );
    assert_eq!(phys_w, 2560);
    assert_eq!(phys_h, 1600);
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: ROUTE_GAME_3D.as_bytes().to_vec(),
    });
    assert!(guest.render(1280.0, 800.0, 2.0, &mut dl));
    let tick_out: GuestTickOutcome = guest.tick(1.0 / 60.0, 1_798_087_000_016.0);
    assert!(
        tick_out.is_animating(),
        "active /game3d inside hot-swapped guest must report animating=true"
    );
    assert!(
        guest.render(1280.0, 800.0, 2.0, &mut dl),
        "active /game3d inside hot-swapped guest must render continuous stepped frames"
    );
    let mut dl_next: DisplayList = DisplayList::default();
    let _: GuestTickOutcome = guest.tick(1.0 / 60.0, 1_798_087_000_032.0);
    assert!(guest.render(1280.0, 800.0, 2.0, &mut dl_next));
    let has_rendered_frame_image: bool = dl_next.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(
            cmd,
            DrawCommand::SharedImage { .. } | DrawCommand::Image { .. }
        )
    });
    assert!(
        has_rendered_frame_image,
        "active /game3d inside hot-swapped guest must emit rendered game viewport frame"
    );
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_NAVIGATE.to_string(),
        payload: ROUTE_SETTINGS.as_bytes().to_vec(),
    });
    let mut synced_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = synced_snap
        .set_phase(ReleaseUpdatePhase::Downloading)
        .set_downloaded_bytes(3_000_000)
        .set_total_bytes(10_000_000)
        .set_full_app_wasm_active(true);
    let sync_state: GuestUpdaterSyncState =
        GuestUpdaterSyncState::new(synced_snap, HotUpdateLiveStatus::default());
    let sync_bytes: Vec<u8> = sync_state.encode_json().expect("encode updater sync");
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_UPDATER_SYNC.to_string(),
        payload: sync_bytes,
    });
    assert!(guest.render(1280.0, 800.0, 2.0, &mut dl));
    let guest_snap: ReleaseUpdateSnapshot = guest
        .showcase_state
        .as_ref()
        .expect("guest showcase state")
        .get_release_update_snapshot()
        .get_untracked();
    assert_eq!(guest_snap.get_phase(), ReleaseUpdatePhase::Downloading);
    assert_eq!(guest_snap.progress_percent(), Some(30));
    guest.handle_event(GuestHostEvent::Custom {
        channel: GUEST_CHANNEL_TOGGLE_THEME.to_string(),
        payload: Vec::new(),
    });
    assert!(guest.render(1280.0, 800.0, 2.0, &mut dl));
    let (stress_samples, stress_detail): (Vec<f64>, String) =
        run_headless_stress_app(AppConfig::default(), |app: App| {
            let kind_ok: bool = app.platform_kind() == PlatformKind::Headless;
            (vec![if kind_ok { 1.0 } else { 0.0 }], "ok".to_string())
        });
    assert_eq!(stress_samples, vec![1.0]);
    assert_eq!(stress_detail, "ok");
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn showcase_hot_update_deep_link_uses_abi_v2_and_guest_delegates_to_host() {
    ReactiveRuntime::reset();
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port: u16 = listener.local_addr().unwrap().port();
    let captured_req: Arc<OnceLock<String>> = Arc::new(OnceLock::new());
    let cap_clone: Arc<OnceLock<String>> = Arc::clone(&captured_req);
    let server_thread: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let _: Result<(), Error> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 2048] = [0u8; 2048];
            let n: usize = stream.read(&mut buf).unwrap_or(0);
            let req_text: String = String::from_utf8_lossy(&buf[..n]).into_owned();
            let _: Result<(), String> = cap_clone.set(req_text);
            let _: Result<(), Error> = stream.write_all(
                b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
            let _: Result<(), Error> = stream.flush();
        }
    });
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let open_flag: bool = apply_hot_update_deep_link(
        &hub,
        &format!("server=http://127.0.0.1:{port}&channel=dev&open=1"),
    );
    assert!(open_flag);
    let mut got_req: Option<String> = None;
    for _ in 0..80 {
        if let Some(req) = captured_req.get() {
            got_req = Some(req.clone());
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    hub.disconnect_hot_updates();
    let _: thread::Result<()> = server_thread.join();
    let req_line: String = got_req.expect("expected hot-update client HTTP request");
    assert!(
        req_line.contains("abi=2"),
        "apply_hot_update_deep_link must negotiate Full-App ABI v2 (abi=2), got: {req_line}"
    );
    let mut guest: ExampleGuestApp = ExampleGuestApp::init(GuestHostInit::default());
    guest.handle_event(GuestHostEvent::Window(WindowEvent::DeepLink(
        DeepLinkEvent::parse("euv://settings").unwrap(),
    )));
    assert_eq!(
        guest.get_state().get_route(),
        ROUTE_SETTINGS,
        "WindowEvent::DeepLink(euv://settings) must route active guest to /settings"
    );
    guest.handle_event(GuestHostEvent::Window(WindowEvent::DeepLink(
        DeepLinkEvent::parse(&format!(
            "euv://hot-update?server=http://127.0.0.1:{port}&proxy=http://127.0.0.1:7890&channel=canary&open=1"
        ))
        .unwrap(),
    )));
    assert_eq!(guest.get_state().get_route(), ROUTE_DYNAMIC);
    assert!(
        !guest
            .showcase_state
            .as_ref()
            .expect("guest showcase state")
            .get_dynamic_hub()
            .is_hot_updates_connected(),
        "active guest must delegate euv://hot-update to host via GuestUpdaterCommand instead of connecting guest hub directly"
    );
    let parsed_connect: Option<(GuestUpdaterCommand, bool)> =
        ExampleGuestApp::parse_deep_link_updater_command(
            "euv://hot-update?server=http%3A%2F%2F127.0.0.1%3A8787&proxy=http%3A%2F%2F127.0.0.1%3A7890&channel=canary&open=1",
        );
    assert_eq!(
        parsed_connect,
        Some((
            GuestUpdaterCommand::ConnectProxy {
                server_url: "http://127.0.0.1:8787".to_string(),
                proxy_url: "http://127.0.0.1:7890".to_string(),
                channel: "canary".to_string(),
            },
            true
        ))
    );
    let parsed_disconnect: Option<(GuestUpdaterCommand, bool)> =
        ExampleGuestApp::parse_deep_link_updater_command("euv://hot-update?server=");
    assert_eq!(
        parsed_disconnect,
        Some((GuestUpdaterCommand::DisconnectProxy, false))
    );
    let parsed_pull: Option<(GuestUpdaterCommand, bool)> =
        ExampleGuestApp::parse_deep_link_updater_command("euv://hot-update");
    assert_eq!(parsed_pull, Some((GuestUpdaterCommand::PullProxy, true)));
    assert!(ExampleGuestApp::parse_deep_link_updater_command("euv://settings").is_none());
    let state_sha: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    assert!(state_sha.active_guest_sha256().is_empty());
    let _: Option<(GuestUpdaterCommand, bool)> =
        ExampleGuestApp::parse_deep_link_updater_command("https://example.invalid/not-euv");
    let _: Option<(GuestUpdaterCommand, bool)> =
        ExampleGuestApp::parse_deep_link_updater_command("euv://hot-update?channel=beta");
    let mut guest_dl: ExampleGuestApp = ExampleGuestApp::init(GuestHostInit::default());
    guest_dl.handle_event(GuestHostEvent::System(SystemEvent::DeepLink(
        "euv://hot-update?server=http://127.0.0.1:8787&proxy=http://127.0.0.1:7890&channel=canary&open=true"
            .to_string(),
    )));
    assert_eq!(guest_dl.get_state().get_route(), ROUTE_DYNAMIC);
    guest_dl.handle_event(GuestHostEvent::System(SystemEvent::DeepLink(
        "euv://settings".to_string(),
    )));
    assert_eq!(guest_dl.get_state().get_route(), ROUTE_SETTINGS);
    guest_dl.handle_event(GuestHostEvent::System(SystemEvent::DeepLink(
        "euv://".to_string(),
    )));
    assert_eq!(guest_dl.get_state().get_route(), ROUTE_OVERVIEW);
    guest_dl.handle_event(GuestHostEvent::System(SystemEvent::DeepLink(
        "euv://nonexistent-route-xyz".to_string(),
    )));
    guest_dl.handle_event(GuestHostEvent::Window(WindowEvent::DeepLink(
        DeepLinkEvent::new(
            "euv://hot-update?server=&open=0".to_string(),
            "euv".to_string(),
            "hot-update".to_string(),
            String::new(),
            Default::default(),
        ),
    )));
    ReactiveRuntime::reset();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn showcase_real_compiled_guest_wasm_hotswap_v1_to_v2_when_env_provided() {
    let (Ok(v1_path), Ok(v2_path)) = (
        env::var("EUV_REAL_GUEST_WASM_V1"),
        env::var("EUV_REAL_GUEST_WASM_V2"),
    ) else {
        return;
    };
    let v1_bytes: Vec<u8> = fs::read(&v1_path).expect("read real compiled guest v1 wasm");
    let v2_bytes: Vec<u8> = fs::read(&v2_path).expect("read real compiled guest v2 wasm");
    assert!(v1_bytes.starts_with(b"\0asm"));
    assert!(v2_bytes.starts_with(b"\0asm"));
    assert_ne!(
        DynamicCrypto::sha256_hex(&v1_bytes),
        DynamicCrypto::sha256_hex(&v2_bytes)
    );
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app(true, RenderMode::Software).expect("create showcase app");
    let _: FrameStats = app.step_frame().expect("native initial frame");
    let _: bool = state.get_route().set(ROUTE_SETTINGS.to_string());
    let _: bool = state.get_counter().set(77);
    let _: FrameStats = app.step_frame().expect("native route update frame");
    {
        let mut mgr: RefMut<'_, GuestHotSwapManager> = state.get_guest_hot_swap().borrow_mut();
        mgr.stage_wasm_bytes_async_with_source(
            v1_bytes,
            "0.99.1".to_string(),
            None,
            None,
            "local".to_string(),
            v1_path,
        )
        .expect("stage real v1 guest wasm");
    }
    let mut activated_v1: bool = false;
    for _ in 0..400 {
        let _: FrameStats = app.step_frame().expect("step while staging v1");
        if app.is_guest_hot_swap_active() && !state.active_guest_sha256().is_empty() {
            activated_v1 = true;
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        activated_v1,
        "real compiled guest v1 must activate inside wasmi"
    );
    let v1_active_sha: String = state.active_guest_sha256();
    {
        let mut mgr: RefMut<'_, GuestHotSwapManager> = state.get_guest_hot_swap().borrow_mut();
        mgr.stage_wasm_bytes_async_with_source(
            v2_bytes,
            "0.99.2".to_string(),
            None,
            None,
            "local".to_string(),
            v2_path,
        )
        .expect("stage real v2 guest wasm");
    }
    let mut activated_v2: bool = false;
    for _ in 0..400 {
        let _: FrameStats = app.step_frame().expect("step while staging v2");
        let cur_sha: String = state.active_guest_sha256();
        if app.is_guest_hot_swap_active() && !cur_sha.is_empty() && cur_sha != v1_active_sha {
            activated_v2 = true;
            break;
        }
        thread::sleep(Duration::from_millis(10));
    }
    assert!(activated_v2, "real compiled guest v2 must hot-swap over v1");
    ReactiveRuntime::reset();
}
