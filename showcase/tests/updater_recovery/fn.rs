use super::*;

fn sc_ur_collect_texts(tree: &SceneTree) -> Vec<String> {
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

fn sc_ur_find_a11y_node(tree: &SceneTree, role: A11yRole, label: &str) -> Option<NodeId> {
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

fn sc_ur_click_a11y_button(app: &mut App, wid: WindowId, label: &str) {
    let pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let bid: NodeId = sc_ur_find_a11y_node(tree, A11yRole::Button, label)?;
                let b: Rect = tree.node_screen_bounds(bid)?;
                Some(Point::new(
                    b.get_x() + b.get_width() * 0.5,
                    b.get_y() + b.get_height() * 0.5,
                ))
            },
            None,
        )
        .unwrap_or_else(|| panic!("expected clickable button '{label}'"));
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
    let _: FrameStats = app.step_frame().expect("step frame after click");
}

#[cfg(not(target_arch = "wasm32"))]
fn sc_ur_push_leb_u32(out: &mut Vec<u8>, mut val: u32) {
    loop {
        let mut byte: u8 = (val & 0x7f) as u8;
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if val == 0 {
            break;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sc_ur_push_leb_i32(out: &mut Vec<u8>, mut val: i32) {
    loop {
        let byte: u8 = (val & 0x7f) as u8;
        val >>= 7;
        let done: bool = (val == 0 && (byte & 0x40) == 0) || (val == -1 && (byte & 0x40) != 0);
        out.push(if done { byte } else { byte | 0x80 });
        if done {
            break;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sc_ur_push_wasm_str(out: &mut Vec<u8>, s: &str) {
    sc_ur_push_leb_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

#[cfg(not(target_arch = "wasm32"))]
fn sc_ur_push_wasm_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    sc_ur_push_leb_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

#[cfg(not(target_arch = "wasm32"))]
fn sc_ur_push_func_type(out: &mut Vec<u8>, params: &[u8], results: &[u8]) {
    out.push(0x60);
    sc_ur_push_leb_u32(out, params.len() as u32);
    out.extend_from_slice(params);
    sc_ur_push_leb_u32(out, results.len() as u32);
    out.extend_from_slice(results);
}

#[cfg(not(target_arch = "wasm32"))]
fn sc_ur_push_data_segment(out: &mut Vec<u8>, offset: i32, bytes: &[u8]) {
    out.push(0x00);
    out.push(0x41);
    sc_ur_push_leb_i32(out, offset);
    out.push(0x0b);
    sc_ur_push_leb_u32(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}

#[cfg(not(target_arch = "wasm32"))]
fn sc_ur_build_guest_wasm(trap_in_render: bool) -> Vec<u8> {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(240.0, 160.0), 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(16, 24, 32)));
    let mut render_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&dl, &mut render_wire).expect("encode dl");
    let snap_env: GuestSwapEnvelope =
        GuestSwapEnvelope::new(1, "0.78.0".to_string(), b"ok".to_vec(), Vec::new());
    let snap_wire: Vec<u8> = snap_env.encode_bytes().expect("encode snap");
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    sc_ur_push_leb_u32(&mut type_sec, 6);
    sc_ur_push_func_type(&mut type_sec, &[], &[0x7f]);
    sc_ur_push_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    sc_ur_push_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    sc_ur_push_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    sc_ur_push_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    sc_ur_push_func_type(&mut type_sec, &[], &[]);
    sc_ur_push_wasm_section(&mut module, 1, &type_sec);
    let func_types: [u32; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut fn_sec: Vec<u8> = Vec::new();
    sc_ur_push_leb_u32(&mut fn_sec, func_types.len() as u32);
    for ty in func_types {
        sc_ur_push_leb_u32(&mut fn_sec, ty);
    }
    sc_ur_push_wasm_section(&mut module, 3, &fn_sec);
    sc_ur_push_wasm_section(&mut module, 5, &[0x01, 0x00, 0x02]);
    let mut glob_sec: Vec<u8> = Vec::new();
    sc_ur_push_leb_u32(&mut glob_sec, 1);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41]);
    sc_ur_push_leb_i32(&mut glob_sec, 16_384);
    glob_sec.push(0x0b);
    sc_ur_push_wasm_section(&mut module, 6, &glob_sec);
    let exports: [(&str, u8, u32); 11] = [
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, 0),
        (GUEST_EXPORT_ALLOC, 0x00, 1),
        (GUEST_EXPORT_DEALLOC, 0x00, 2),
        (GUEST_EXPORT_INIT, 0x00, 3),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, 4),
        (GUEST_EXPORT_TICK, 0x00, 5),
        (GUEST_EXPORT_RENDER, 0x00, 6),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, 8),
        (GUEST_EXPORT_SHUTDOWN, 0x00, 9),
    ];
    let mut exp_sec: Vec<u8> = Vec::new();
    sc_ur_push_leb_u32(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in exports {
        sc_ur_push_wasm_str(&mut exp_sec, name);
        exp_sec.push(kind);
        sc_ur_push_leb_u32(&mut exp_sec, idx);
    }
    sc_ur_push_wasm_section(&mut module, 7, &exp_sec);
    let mut bodies: Vec<Vec<u8>> = Vec::with_capacity(10);
    let mut b_abi: Vec<u8> = vec![0x00, 0x41];
    sc_ur_push_leb_i32(&mut b_abi, GUEST_APP_ABI_VERSION as i32);
    b_abi.push(0x0b);
    bodies.push(b_abi);
    let mut b_alloc: Vec<u8> = vec![0x01, 0x01, 0x7f];
    b_alloc.extend_from_slice(&[
        0x23, 0x00, 0x22, 0x02, 0x20, 0x00, 0x41, 0x07, 0x6a, 0x41, 0x78, 0x71, 0x6a, 0x24, 0x00,
        0x20, 0x02, 0x0b,
    ]);
    bodies.push(b_alloc);
    bodies.push(vec![0x00, 0x01, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x01, 0x0b]);
    bodies.push(vec![0x00, 0x42, 0x00, 0x0b]);
    let mut b_render: Vec<u8> = vec![0x00];
    if trap_in_render {
        b_render.push(0x00);
    } else {
        b_render.extend_from_slice(&[0x20, 0x03, 0x41]);
        sc_ur_push_leb_i32(&mut b_render, 0x0400);
        b_render.extend_from_slice(&[0x36, 0x02, 0x00]);
        b_render.extend_from_slice(&[0x20, 0x04, 0x41]);
        sc_ur_push_leb_i32(&mut b_render, render_wire.len() as i32);
        b_render.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00]);
    }
    b_render.push(0x0b);
    bodies.push(b_render);
    let mut b_snap: Vec<u8> = vec![0x00, 0x20, 0x00, 0x41];
    sc_ur_push_leb_i32(&mut b_snap, 0x1000);
    b_snap.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x01, 0x41]);
    sc_ur_push_leb_i32(&mut b_snap, snap_wire.len() as i32);
    b_snap.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
    bodies.push(b_snap);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x01, 0x0b]);
    let mut code_sec: Vec<u8> = Vec::new();
    sc_ur_push_leb_u32(&mut code_sec, bodies.len() as u32);
    for body in &bodies {
        sc_ur_push_leb_u32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(body);
    }
    sc_ur_push_wasm_section(&mut module, 10, &code_sec);
    let mut data_sec: Vec<u8> = Vec::new();
    sc_ur_push_leb_u32(&mut data_sec, 2);
    sc_ur_push_data_segment(&mut data_sec, 0x0400, &render_wire);
    sc_ur_push_data_segment(&mut data_sec, 0x1000, &snap_wire);
    sc_ur_push_wasm_section(&mut module, 11, &data_sec);
    module
}

#[test]
fn settings_hides_sha256_verified_on_error_and_rollback_and_shows_quarantine_badge() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 4800, 1.0)
            .expect("create showcase app");
    let _: bool = state.get_route().set(ROUTE_SETTINGS.to_string());
    let mut failed_snap: ReleaseUpdateSnapshot =
        state.get_release_update_snapshot().get_untracked();
    let _: &mut ReleaseUpdateSnapshot = failed_snap
        .set_phase(ReleaseUpdatePhase::Failed)
        .set_current_version("0.78.0".to_string())
        .set_sha256_verified(true)
        .set_error("guest WASM trap in 'euv_app_render'".to_string());
    let _: bool = state.get_release_update_snapshot().set(failed_snap);
    let _: FrameStats = app.step_frame().expect("render failed settings");
    let failed_texts: Vec<String> = app.get_scene().with_read(sc_ur_collect_texts, Vec::new());
    assert!(
        !failed_texts
            .iter()
            .any(|t: &String| t.contains(SETTINGS_UPD_SHA256_OK)),
        "must never show SHA-256 Verified on Failed state: {failed_texts:?}"
    );
    let sha_active: String =
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string();
    let sha_bad: String =
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_string();
    let entry_active: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
        "0.78.1".to_string(),
        sha_active.clone(),
        GUEST_SOURCE_GITHUB.to_string(),
        "euv-dev/euv".to_string(),
        1024,
        1_700_000_000_000,
        true,
    );
    let entry_quarantined: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
        "0.78.2".to_string(),
        sha_bad.clone(),
        GUEST_SOURCE_GITHUB.to_string(),
        "euv-dev/euv".to_string(),
        2048,
        1_700_000_010_000,
        false,
    );
    let mut rb_snap: ReleaseUpdateSnapshot = ReleaseUpdateSnapshot::default();
    let _: &mut ReleaseUpdateSnapshot = rb_snap
        .set_phase(ReleaseUpdatePhase::AppliedWasm)
        .set_current_version("0.78.0".to_string())
        .set_latest_version("0.78.2".to_string())
        .set_active_wasm_version("0.78.1".to_string())
        .set_wasm_version(ReleaseInfo::version_code("0.78.1"))
        .set_full_app_wasm_active(true)
        .set_active_sha256(sha_active)
        .set_sha256_verified(true)
        .set_has_lkg_target(false)
        .set_version_history(vec![entry_active, entry_quarantined])
        .set_quarantined_sha256s(vec![sha_bad])
        .set_detail("Rolled back to LKG v0.78.1: trap in render".to_string())
        .set_error("trap in render".to_string());
    let _: bool = state.get_release_update_snapshot().set(rb_snap);
    let _: FrameStats = app.step_frame().expect("render lkg rollback settings");
    let rb_texts: Vec<String> = app.get_scene().with_read(sc_ur_collect_texts, Vec::new());
    assert!(
        !rb_texts
            .iter()
            .any(|t: &String| t.contains(SETTINGS_UPD_SHA256_OK)),
        "must never show SHA-256 Verified on LKG rollback warning: {rb_texts:?}"
    );
    assert!(
        rb_texts
            .iter()
            .any(|t: &String| t == UPDATER_BADGE_LKG_FALLBACK),
        "expected LKG fallback badge: {rb_texts:?}"
    );
    assert!(
        rb_texts
            .iter()
            .any(|t: &String| t == UPDATER_BADGE_QUARANTINED),
        "expected quarantined badge on history row: {rb_texts:?}"
    );
    assert!(
        !rb_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_ROLLBACK_LKG),
        "must hide Rollback to LKG when no unquarantined rollback target exists: {rb_texts:?}"
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn settings_retry_check_post_trap_recovers_via_local_mock_http_server() {
    ReactiveRuntime::reset();
    let dir: PathBuf = env::temp_dir().join("euv-showcase-ur-post-trap");
    let _: Result<(), Error> = fs::remove_dir_all(&dir);
    let _: Result<(), Error> = fs::create_dir_all(&dir);
    let wasm_v2_ok: Vec<u8> = sc_ur_build_guest_wasm(false);
    let sha_v2: String = DynamicCrypto::sha256_hex(&wasm_v2_ok);
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind mock http");
    let addr: SocketAddr = listener.local_addr().expect("mock addr");
    let base_url: String = format!("http://{addr}");
    let asset_name: String = "euv-99.0.0-guest.wasm".to_string();
    let sums_body: String = format!("{sha_v2}  {asset_name}\n");
    let releases_json: String = format!(
        r#"[{{"tag_name":"v99.0.0","name":"v99.0.0","body":"recovery","html_url":"{base_url}/rel","published_at":"2026-12-30T00:00:00Z","draft":false,"prerelease":false,"assets":[{{"name":"{asset_name}","browser_download_url":"{base_url}/assets/{asset_name}","size":{},"content_type":"application/wasm"}},{{"name":"SHA256SUMS.txt","browser_download_url":"{base_url}/assets/SHA256SUMS.txt","size":{},"content_type":"text/plain"}}]}}]"#,
        wasm_v2_ok.len(),
        sums_body.len()
    );
    let server: JoinHandle<()> = spawn(move || {
        if let Ok((mut stream, _)) = listener.accept() {
            let mut buf: [u8; 4096] = [0u8; 4096];
            let _: usize = stream.read(&mut buf).unwrap_or(0);
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                releases_json.len(),
                releases_json
            );
            let _: Result<(), Error> = stream.write_all(resp.as_bytes());
            let _: Result<(), Error> = stream.flush();
        }
    });
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 4800, 1.0)
            .expect("create showcase app");
    let _: bool = state.get_route().set(ROUTE_SETTINGS.to_string());
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = app
        .guest_hot_swap_manager()
        .cloned()
        .expect("guest manager wired");
    {
        *mgr_rc.borrow_mut() = GuestHotSwapManager::new(GuestRuntimeConfig::default())
            .with_persistence(GuestPersistenceStore::new(&dir));
        let mut ctrl: RefMut<'_, ReleaseUpdateController> =
            state.get_release_updater().borrow_mut();
        ctrl.set_api_base_url(base_url);
        ctrl.set_download_dir(dir.clone());
        ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
        ctrl.clear_app_wasm();
    }
    let wasm_trap: Vec<u8> = sc_ur_build_guest_wasm(true);
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_trap,
            "98.0.0".to_string(),
            None,
            None,
            &app.build_guest_host_init("98.0.0"),
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load trapping guest");
    let _: FrameStats = app.step_frame().expect("trap falls back to native");
    assert!(!app.is_guest_hot_swap_active());
    let _: bool = state.poll_async_loads();
    let _: FrameStats = app.step_frame().expect("render post-trap error");
    let post_trap_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    assert_eq!(post_trap_snap.get_phase(), ReleaseUpdatePhase::Failed);
    assert!(!post_trap_snap.get_sha256_verified());
    let post_trap_texts: Vec<String> = app.get_scene().with_read(sc_ur_collect_texts, Vec::new());
    assert!(
        !post_trap_texts
            .iter()
            .any(|t: &String| t.contains(SETTINGS_UPD_SHA256_OK))
    );
    let check_btn_label: &str = if post_trap_texts
        .iter()
        .any(|t: &String| t == SETTINGS_UPD_BTN_RETRY)
    {
        SETTINGS_UPD_BTN_RETRY
    } else {
        SETTINGS_UPD_BTN_CHECK
    };
    let wid: WindowId = app.get_window_state().get_id();
    sc_ur_click_a11y_button(&mut app, wid, check_btn_label);
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        let _: bool = state.poll_async_loads();
        let _: FrameStats = app.step_frame().expect("step recovery poll");
        let snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
        if snap.get_phase() == ReleaseUpdatePhase::Available {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let recovered_snap: ReleaseUpdateSnapshot = state.get_release_update_snapshot().get_untracked();
    assert_eq!(recovered_snap.get_phase(), ReleaseUpdatePhase::Available);
    assert_eq!(recovered_snap.get_latest_version(), "99.0.0");
    assert!(recovered_snap.get_error().is_empty());
    let recovered_texts: Vec<String> = app.get_scene().with_read(sc_ur_collect_texts, Vec::new());
    assert!(
        recovered_texts
            .iter()
            .any(|t: &String| t == SETTINGS_UPD_BTN_WASM),
        "expected WASM download CTA after post-trap check recovery: {recovered_texts:?}"
    );
    assert!(server.join().is_ok());
    let _: Result<(), Error> = fs::remove_dir_all(&dir);
}

#[test]
fn dynamic_proxy_card_surfaces_last_error_even_when_active_release_seq_nonzero() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 4800, 1.0)
            .expect("create showcase app");
    let _: bool = state.get_route().set(ROUTE_DYNAMIC.to_string());
    let mut live_status: HotUpdateLiveStatus = HotUpdateLiveStatus::default();
    let _: &mut HotUpdateLiveStatus = live_status
        .set_connected(true)
        .set_sse_live(true)
        .set_active_release_seq(4)
        .set_active_manifest_sha256("deadbeef12345678".to_string())
        .set_applied_count(2)
        .set_last_error("guest WASM compile failed on release v5".to_string());
    state
        .get_dynamic_hub()
        .update_hot_update_status(live_status);
    let _: FrameStats = app.step_frame().expect("render dynamic proxy error");
    let texts: Vec<String> = app.get_scene().with_read(sc_ur_collect_texts, Vec::new());
    assert!(
        texts
            .iter()
            .any(|t: &String| t.contains("guest WASM compile failed on release v5")),
        "proxy error must not be masked by active_release_seq > 0: {texts:?}"
    );
}
