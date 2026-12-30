use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn ur_push_leb_u32(out: &mut Vec<u8>, mut val: u32) {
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
fn ur_push_leb_i32(out: &mut Vec<u8>, mut val: i32) {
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
fn ur_push_wasm_str(out: &mut Vec<u8>, s: &str) {
    ur_push_leb_u32(out, s.len() as u32);
    out.extend_from_slice(s.as_bytes());
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_push_wasm_section(out: &mut Vec<u8>, id: u8, payload: &[u8]) {
    out.push(id);
    ur_push_leb_u32(out, payload.len() as u32);
    out.extend_from_slice(payload);
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_push_func_type(out: &mut Vec<u8>, params: &[u8], results: &[u8]) {
    out.push(0x60);
    ur_push_leb_u32(out, params.len() as u32);
    out.extend_from_slice(params);
    ur_push_leb_u32(out, results.len() as u32);
    out.extend_from_slice(results);
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_push_data_segment(out: &mut Vec<u8>, offset: i32, bytes: &[u8]) {
    out.push(0x00);
    out.push(0x41);
    ur_push_leb_i32(out, offset);
    out.push(0x0b);
    ur_push_leb_u32(out, bytes.len() as u32);
    out.extend_from_slice(bytes);
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_build_guest_wasm(
    trap_in_event: bool,
    trap_in_render: bool,
    panic_log_level: u32,
    panic_log_msg: Option<&str>,
    extra_padding: usize,
) -> Vec<u8> {
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(240.0, 160.0), 1.0);
    dl.push(DrawCommand::Clear(Color::rgb(12, 24, 36)));
    let mut render_wire: Vec<u8> = Vec::new();
    DisplayListWireCodec::encode(&dl, &mut render_wire).expect("encode dl");
    let snap_env: GuestSwapEnvelope =
        GuestSwapEnvelope::new(1, "0.78.0".to_string(), b"ok".to_vec(), Vec::new());
    let snap_wire: Vec<u8> = snap_env.encode_bytes().expect("encode snap");
    let log_bytes: &[u8] = panic_log_msg.map(str::as_bytes).unwrap_or(&[]);
    let need_log_import: bool = !log_bytes.is_empty();
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    ur_push_leb_u32(&mut type_sec, 6);
    ur_push_func_type(&mut type_sec, &[], &[0x7f]);
    ur_push_func_type(&mut type_sec, &[0x7f, 0x7f], &[0x7f]);
    ur_push_func_type(&mut type_sec, &[0x7f, 0x7f, 0x7f], &[]);
    ur_push_func_type(&mut type_sec, &[0x7e, 0x7e], &[0x7e]);
    ur_push_func_type(&mut type_sec, &[0x7d, 0x7d, 0x7d, 0x7f, 0x7f], &[0x7f]);
    ur_push_func_type(&mut type_sec, &[], &[]);
    ur_push_wasm_section(&mut module, 1, &type_sec);
    let base_fn_idx: u32 = if need_log_import {
        let mut imp_sec: Vec<u8> = Vec::new();
        ur_push_leb_u32(&mut imp_sec, 1);
        ur_push_wasm_str(&mut imp_sec, GUEST_HOST_IMPORT_MODULE);
        ur_push_wasm_str(&mut imp_sec, GUEST_IMPORT_LOG);
        imp_sec.push(0x00);
        ur_push_leb_u32(&mut imp_sec, 2);
        ur_push_wasm_section(&mut module, 2, &imp_sec);
        1
    } else {
        0
    };
    let func_types: [u32; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut fn_sec: Vec<u8> = Vec::new();
    ur_push_leb_u32(&mut fn_sec, func_types.len() as u32);
    for ty in func_types {
        ur_push_leb_u32(&mut fn_sec, ty);
    }
    ur_push_wasm_section(&mut module, 3, &fn_sec);
    let mem_sec: [u8; 3] = [0x01, 0x00, 0x02];
    ur_push_wasm_section(&mut module, 5, &mem_sec);
    let mut glob_sec: Vec<u8> = Vec::new();
    ur_push_leb_u32(&mut glob_sec, 1);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41]);
    ur_push_leb_i32(&mut glob_sec, 16_384);
    glob_sec.push(0x0b);
    ur_push_wasm_section(&mut module, 6, &glob_sec);
    let exports: [(&str, u8, u32); 11] = [
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, base_fn_idx),
        (GUEST_EXPORT_ALLOC, 0x00, base_fn_idx + 1),
        (GUEST_EXPORT_DEALLOC, 0x00, base_fn_idx + 2),
        (GUEST_EXPORT_INIT, 0x00, base_fn_idx + 3),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, base_fn_idx + 4),
        (GUEST_EXPORT_TICK, 0x00, base_fn_idx + 5),
        (GUEST_EXPORT_RENDER, 0x00, base_fn_idx + 6),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, base_fn_idx + 7),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, base_fn_idx + 8),
        (GUEST_EXPORT_SHUTDOWN, 0x00, base_fn_idx + 9),
    ];
    let mut exp_sec: Vec<u8> = Vec::new();
    ur_push_leb_u32(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in exports {
        ur_push_wasm_str(&mut exp_sec, name);
        exp_sec.push(kind);
        ur_push_leb_u32(&mut exp_sec, idx);
    }
    ur_push_wasm_section(&mut module, 7, &exp_sec);
    let mut bodies: Vec<Vec<u8>> = Vec::with_capacity(10);
    let mut b_abi: Vec<u8> = vec![0x00, 0x41];
    ur_push_leb_i32(&mut b_abi, GUEST_APP_ABI_VERSION as i32);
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
    let mut b_event: Vec<u8> = vec![0x00];
    if trap_in_event {
        if need_log_import {
            b_event.push(0x41);
            ur_push_leb_i32(&mut b_event, panic_log_level as i32);
            b_event.push(0x41);
            ur_push_leb_i32(&mut b_event, 0x2000);
            b_event.push(0x41);
            ur_push_leb_i32(&mut b_event, log_bytes.len() as i32);
            b_event.extend_from_slice(&[0x10, 0x00]);
        }
        b_event.push(0x00);
    } else {
        b_event.extend_from_slice(&[0x41, 0x01]);
    }
    b_event.push(0x0b);
    bodies.push(b_event);
    bodies.push(vec![0x00, 0x42, 0x00, 0x0b]);
    let mut b_render: Vec<u8> = vec![0x00];
    if trap_in_render {
        if need_log_import {
            b_render.push(0x41);
            ur_push_leb_i32(&mut b_render, panic_log_level as i32);
            b_render.push(0x41);
            ur_push_leb_i32(&mut b_render, 0x2000);
            b_render.push(0x41);
            ur_push_leb_i32(&mut b_render, log_bytes.len() as i32);
            b_render.extend_from_slice(&[0x10, 0x00]);
        }
        b_render.push(0x00);
    } else {
        b_render.extend_from_slice(&[0x20, 0x03, 0x41]);
        ur_push_leb_i32(&mut b_render, 0x0400);
        b_render.extend_from_slice(&[0x36, 0x02, 0x00]);
        b_render.extend_from_slice(&[0x20, 0x04, 0x41]);
        ur_push_leb_i32(&mut b_render, render_wire.len() as i32);
        b_render.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00]);
    }
    b_render.push(0x0b);
    bodies.push(b_render);
    let mut b_snap: Vec<u8> = vec![0x00, 0x20, 0x00, 0x41];
    ur_push_leb_i32(&mut b_snap, 0x1000);
    b_snap.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x01, 0x41]);
    ur_push_leb_i32(&mut b_snap, snap_wire.len() as i32);
    b_snap.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
    bodies.push(b_snap);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x01, 0x0b]);
    let mut code_sec: Vec<u8> = Vec::new();
    ur_push_leb_u32(&mut code_sec, bodies.len() as u32);
    for body in &bodies {
        ur_push_leb_u32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(body);
    }
    ur_push_wasm_section(&mut module, 10, &code_sec);
    let mut data_sec: Vec<u8> = Vec::new();
    let seg_count: u32 = if need_log_import { 3 } else { 2 };
    ur_push_leb_u32(&mut data_sec, seg_count);
    ur_push_data_segment(&mut data_sec, 0x0400, &render_wire);
    ur_push_data_segment(&mut data_sec, 0x1000, &snap_wire);
    if need_log_import {
        ur_push_data_segment(&mut data_sec, 0x2000, log_bytes);
    }
    ur_push_wasm_section(&mut module, 11, &data_sec);
    if extra_padding > 0 {
        let mut custom_sec: Vec<u8> = Vec::with_capacity(16 + extra_padding);
        ur_push_wasm_str(&mut custom_sec, "pad");
        custom_sec.resize(custom_sec.len() + extra_padding, 0xbb);
        ur_push_wasm_section(&mut module, 0, &custom_sec);
    }
    module
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_temp_dir(tag: &str) -> PathBuf {
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(1);
    let dir: PathBuf = env::temp_dir().join(format!("euv-ur-{tag}-{nanos}"));
    let _: io::Result<()> = fs::create_dir_all(&dir);
    dir
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_spawn_mock_release_server(
    version: String,
    wasm_bytes: Vec<u8>,
    gate_releases: Option<Arc<AtomicBool>>,
) -> (String, Arc<AtomicBool>, JoinHandle<()>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind mock server");
    let addr: SocketAddr = listener.local_addr().expect("mock addr");
    let _: io::Result<()> = listener.set_nonblocking(true);
    let base_url: String = format!("http://{addr}");
    let asset_name: String = format!("euv-{version}-guest.wasm");
    let sha: String = DynamicCrypto::sha256_hex(&wasm_bytes);
    let sums_body: String = format!("{sha}  {asset_name}\n");
    let releases_json: String = format!(
        r#"[{{"tag_name":"v{version}","name":"v{version}","body":"notes","html_url":"{base_url}/rel","published_at":"2026-12-30T00:00:00Z","draft":false,"prerelease":false,"assets":[{{"name":"{asset_name}","browser_download_url":"{base_url}/assets/{asset_name}","size":{},"content_type":"application/wasm"}},{{"name":"SHA256SUMS.txt","browser_download_url":"{base_url}/assets/SHA256SUMS.txt","size":{},"content_type":"text/plain"}}]}}]"#,
        wasm_bytes.len(),
        sums_body.len()
    );
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_worker: Arc<AtomicBool> = Arc::clone(&stop);
    let handle: JoinHandle<()> = spawn(move || {
        let deadline: Instant = Instant::now() + Duration::from_secs(15);
        while !stop_worker.load(Ordering::Acquire) && Instant::now() < deadline {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _: io::Result<()> = stream.set_nonblocking(false);
                    let _: io::Result<()> = stream.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut buf: [u8; 4096] = [0u8; 4096];
                    let n: usize = stream.read(&mut buf).unwrap_or(0);
                    let req: String = String::from_utf8_lossy(&buf[..n]).into_owned();
                    let first_line: &str = req.lines().next().unwrap_or("");
                    let path: &str = first_line.split_whitespace().nth(1).unwrap_or("/");
                    if path.contains("/releases") {
                        if let Some(gate) = gate_releases.as_ref() {
                            while !gate.load(Ordering::Acquire)
                                && !stop_worker.load(Ordering::Acquire)
                                && Instant::now() < deadline
                            {
                                sleep(Duration::from_millis(5));
                            }
                        }
                        let resp: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            releases_json.len(),
                            releases_json
                        );
                        let _: io::Result<()> = stream.write_all(resp.as_bytes());
                    } else if path.ends_with("SHA256SUMS.txt") {
                        let resp: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            sums_body.len(),
                            sums_body
                        );
                        let _: io::Result<()> = stream.write_all(resp.as_bytes());
                    } else if path.contains(&asset_name) {
                        let hdr: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: application/wasm\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            wasm_bytes.len()
                        );
                        let _: io::Result<()> = stream.write_all(hdr.as_bytes());
                        let _: io::Result<()> = stream.write_all(&wasm_bytes);
                    } else {
                        let _: io::Result<()> = stream.write_all(
                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        );
                    }
                    let _: io::Result<()> = stream.flush();
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    (base_url, stop, handle)
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_wait_staged(mgr_rc: &Rc<RefCell<GuestHotSwapManager>>) -> bool {
    for _ in 0..300 {
        if mgr_rc.borrow_mut().poll_staged().unwrap_or(false) {
            return true;
        }
        sleep(Duration::from_millis(2));
    }
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn ur_make_headless_app() -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(240, 160).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(240.0))
                .height(Length::Number(160.0))
                .background(Color::rgb(20, 30, 40)),
        )
    });
    app
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn trap_rollback_to_native_recovers_via_start_check_and_installs_v2() {
    let dir: PathBuf = ur_temp_dir("native_recovery");
    let wasm_v1_trap: Vec<u8> = ur_build_guest_wasm(false, true, 4, None, 1);
    let wasm_v2_ok: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 7);
    let gate: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let (base_url, stop, server_handle): (String, Arc<AtomicBool>, JoinHandle<()>) =
        ur_spawn_mock_release_server("0.79.0".to_string(), wasm_v2_ok, Some(Arc::clone(&gate)));
    let mut app: App = ur_make_headless_app();
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default())
            .with_persistence(GuestPersistenceStore::new(&dir)),
    ));
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_v1_trap,
            "0.78.1".to_string(),
            None,
            None,
            &app.build_guest_host_init("0.78.1"),
            Box::new(AppGuestHostBridge::new()),
        )
        .expect("load trapping v1");
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_api_base_url(base_url);
    ctrl.set_download_dir(dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
    let _: &mut ReleaseUpdateSnapshot = ctrl.snapshot.set_sha256_verified(true);
    let _: FrameStats = app.step_frame().expect("frame recovers to native");
    assert!(!app.is_guest_hot_swap_active());
    let failed_snap: ReleaseUpdateSnapshot = ctrl
        .poll(None, RELEASE_HOT_UPDATE_SLOT)
        .expect("poll surfaces native trap fallback");
    assert_eq!(failed_snap.get_phase(), ReleaseUpdatePhase::Failed);
    assert!(!failed_snap.get_error().is_empty());
    assert!(!failed_snap.get_sha256_verified());
    assert!(ctrl.start_check());
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Checking);
    assert!(!ctrl.snapshot().get_sha256_verified());
    for _ in 0..10 {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
        assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Checking);
    }
    gate.store(true, Ordering::Release);
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while ctrl.is_busy() && Instant::now() < deadline {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
        sleep(Duration::from_millis(5));
    }
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Available);
    assert_eq!(ctrl.snapshot().get_latest_version(), "0.79.0");
    assert!(!ctrl.snapshot().get_sha256_verified());
    for _ in 0..5 {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
        assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Available);
    }
    assert!(ctrl.start_download(ReleaseUpdateKind::WasmDynamic));
    while Instant::now() < deadline {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
        let _: FrameStats = app.step_frame().expect("step frame during v2 install");
        let snap: ReleaseUpdateSnapshot = ctrl.snapshot();
        if snap.get_phase() == ReleaseUpdatePhase::AppliedWasm
            && snap.effective_version() == "0.79.0"
        {
            break;
        }
        sleep(Duration::from_millis(5));
    }
    let final_snap: ReleaseUpdateSnapshot = ctrl.snapshot();
    assert_eq!(final_snap.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert_eq!(final_snap.effective_version(), "0.79.0");
    assert!(final_snap.get_sha256_verified());
    assert!(final_snap.get_error().is_empty());
    assert!(app.is_guest_hot_swap_active());
    stop.store(true, Ordering::Release);
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn trap_rollback_to_warm_lkg_stays_applied_and_allows_start_check() {
    let dir: PathBuf = ur_temp_dir("warm_lkg_recovery");
    let wasm_v1: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 2);
    let wasm_v2_trap: Vec<u8> = ur_build_guest_wasm(true, false, 4, None, 5);
    let wasm_v3_ok: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 9);
    let gate: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let (base_url, stop, server_handle): (String, Arc<AtomicBool>, JoinHandle<()>) =
        ur_spawn_mock_release_server("0.79.0".to_string(), wasm_v3_ok, Some(Arc::clone(&gate)));
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default())
            .with_persistence(GuestPersistenceStore::new(&dir)),
    ));
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_v1,
            "0.78.1".to_string(),
            None,
            None,
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("load v1");
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_v2_trap, "0.78.2".to_string(), None, None)
        .expect("stage v2 trap");
    assert!(ur_wait_staged(&mgr_rc));
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit v2");
    assert_eq!(mgr_rc.borrow().lkg_depth(), 1);
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_api_base_url(base_url);
    ctrl.set_download_dir(dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
    let _: &mut ReleaseUpdateSnapshot = ctrl.snapshot.set_sha256_verified(true);
    assert_eq!(ctrl.snapshot().get_latest_version(), "0.78.2");
    assert!(
        mgr_rc
            .borrow_mut()
            .handle_event(&GuestHostEvent::System(SystemEvent::Appear))
            .is_err()
    );
    assert_eq!(
        mgr_rc
            .borrow()
            .active_runtime()
            .map(GuestAppRuntime::get_version),
        Some("0.78.1")
    );
    let rb_snap: ReleaseUpdateSnapshot = ctrl
        .poll(None, RELEASE_HOT_UPDATE_SLOT)
        .expect("poll reflects warm lkg rollback");
    assert_eq!(rb_snap.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert!(rb_snap.get_full_app_wasm_active());
    assert_eq!(rb_snap.get_active_wasm_version(), "0.78.1");
    assert_eq!(rb_snap.get_latest_version(), "0.78.2");
    assert!(!rb_snap.get_sha256_verified());
    assert!(!rb_snap.get_detail().is_empty());
    assert!(ctrl.start_check());
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Checking);
    for _ in 0..10 {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
        assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Checking);
    }
    gate.store(true, Ordering::Release);
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while ctrl.is_busy() && Instant::now() < deadline {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
        sleep(Duration::from_millis(5));
    }
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Available);
    assert_eq!(ctrl.snapshot().get_latest_version(), "0.79.0");
    stop.store(true, Ordering::Release);
    let _: Result<(), Box<dyn Any + Send>> = server_handle.join();
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn quarantined_sha256_rejected_synchronously_with_sha256_verified_false() {
    let dir: PathBuf = ur_temp_dir("quarantine_sync");
    let wasm_v1: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 3);
    let wasm_bad: Vec<u8> = ur_build_guest_wasm(true, false, 4, None, 6);
    let sha_bad: String = DynamicCrypto::sha256_hex(&wasm_bad);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default())
            .with_persistence(GuestPersistenceStore::new(&dir)),
    ));
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_v1,
            "0.78.1".to_string(),
            None,
            None,
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("load v1");
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_bad.clone(), "0.78.2".to_string(), None, None)
        .expect("stage bad");
    assert!(ur_wait_staged(&mgr_rc));
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit bad");
    assert!(
        mgr_rc
            .borrow_mut()
            .handle_event(&GuestHostEvent::System(SystemEvent::Appear))
            .is_err()
    );
    assert!(mgr_rc.borrow().is_quarantined(&sha_bad));
    let sync_err: Result<(), GuestRuntimeError> =
        mgr_rc.borrow_mut().stage_wasm_bytes_async_with_source(
            wasm_bad.clone(),
            "0.78.2".to_string(),
            Some(sha_bad.clone()),
            None,
            GUEST_SOURCE_GITHUB.to_string(),
            "euv-dev/euv".to_string(),
        );
    assert!(
        mgr_rc.borrow().error_seq() >= 1,
        "expected error_seq to advance on trap"
    );
    let q_list: Vec<String> = mgr_rc.borrow().quarantined_sha256s();
    assert!(q_list.contains(&sha_bad));
    assert_eq!(
        sync_err,
        Err(GuestRuntimeError::QuarantinedHash(sha_bad.clone()))
    );
    assert!(!mgr_rc.borrow().is_staging());
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_download_dir(dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    assert!(ctrl.snapshot().get_quarantined_sha256s().contains(&sha_bad));
    let _: &mut ReleaseUpdateSnapshot = ctrl.snapshot.set_sha256_verified(true);
    let (tx, rx): (Sender<ReleaseUpdateEvent>, Receiver<ReleaseUpdateEvent>) = channel();
    ctrl.rx = Some(rx);
    tx.send(ReleaseUpdateEvent::WasmReady {
        version: "0.78.2".to_string(),
        asset_name: "euv-0.78.2-guest.wasm".to_string(),
        local_path: dir.join("bad.wasm").to_string_lossy().into_owned(),
        wasm_bytes: wasm_bad,
        sha256_verified: true,
    })
    .expect("send quarantined wasm ready");
    let snap: ReleaseUpdateSnapshot = ctrl
        .poll(None, RELEASE_HOT_UPDATE_SLOT)
        .expect("poll quarantined reject");
    assert_eq!(snap.get_phase(), ReleaseUpdatePhase::Failed);
    assert!(!snap.get_sha256_verified());
    assert!(!snap.get_error().is_empty());
    let seq_before_clear: u64 = mgr_rc.borrow().error_seq();
    mgr_rc.borrow_mut().clear_last_error();
    assert!(mgr_rc.borrow().last_error().is_none());
    assert_eq!(mgr_rc.borrow().error_seq(), seq_before_clear);
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn clear_app_wasm_from_failed_resets_to_idle_and_clears_sha256_verified() {
    let dir: PathBuf = ur_temp_dir("clear_failed");
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default())
            .with_persistence(GuestPersistenceStore::new(&dir)),
    ));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_download_dir(dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: &mut ReleaseUpdateSnapshot = ctrl
        .snapshot
        .set_phase(ReleaseUpdatePhase::Failed)
        .set_error("guest WASM trap in 'euv_app_render'".to_string())
        .set_sha256_verified(true);
    ctrl.clear_app_wasm();
    let snap: ReleaseUpdateSnapshot = ctrl.snapshot();
    assert_eq!(snap.get_phase(), ReleaseUpdatePhase::Idle);
    assert!(snap.get_error().is_empty());
    assert!(!snap.get_sha256_verified());
    assert!(!snap.get_full_app_wasm_active());
    assert_eq!(snap.get_wasm_version(), 0);
    assert!(ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT).is_none());
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn installer_verifying_while_guest_active_is_never_clobbered_to_applied_wasm() {
    let dir: PathBuf = ur_temp_dir("installer_verify_guard");
    let wasm_v1: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 4);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default())
            .with_persistence(GuestPersistenceStore::new(&dir)),
    ));
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_v1,
            "0.78.1".to_string(),
            None,
            None,
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("load v1");
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_download_dir(dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::AppliedWasm);
    let (tx, rx): (Sender<ReleaseUpdateEvent>, Receiver<ReleaseUpdateEvent>) = channel();
    ctrl.rx = Some(rx);
    tx.send(ReleaseUpdateEvent::Verifying {
        kind: ReleaseUpdateKind::Installer,
        asset_name: "EuvShowcase-0.79.0-macos-arm64.dmg".to_string(),
    })
    .expect("send installer verifying");
    let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
    assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Verifying);
    for _ in 0..10 {
        let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
        assert_eq!(ctrl.snapshot().get_phase(), ReleaseUpdatePhase::Verifying);
    }
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn guest_runtime_captures_panic_forensics_in_trap_error() {
    let forensics_line: String = format!(
        "{PANIC_FORENSICS_STDERR_PREFIX} {{\"timestamp_utc\":\"2026-12-30T00:00:00Z\",\"message\":\"division by zero in route\",\"location_file\":\"src/page.rs\",\"location_line\":42,\"location_col\":9,\"thread_name\":\"main\",\"backtrace_frames\":[],\"raw_backtrace\":\"\",\"runtime_context\":{{\"active_route\":\"/settings\",\"viewport_width\":1280.0,\"viewport_height\":720.0,\"scale_factor\":2.0,\"theme\":\"dark\",\"active_overlays\":[],\"frame_seq\":1,\"is_idle\":false,\"recent_breadcrumbs\":[]}}}}"
    );
    let wasm_panic: Vec<u8> = ur_build_guest_wasm(true, false, 4, Some(&forensics_line), 0);
    let staged: StagedGuestModule = StagedGuestModule::compile(
        wasm_panic,
        "0.78.2".to_string(),
        None,
        None,
        None,
        &HashSet::new(),
        &GuestRuntimeConfig::default(),
    )
    .expect("compile panic guest");
    let mut rt: GuestAppRuntime = GuestAppRuntime::instantiate(
        &staged,
        GuestRuntimeConfig::default(),
        Box::new(NoopGuestHostBridge::new()),
    )
    .expect("instantiate panic guest");
    rt.init(&GuestHostInit::default()).expect("init guest");
    let init_tel: GuestCallTelemetry = rt.telemetry();
    assert!(init_tel.get_last_fuel_used() > 0);
    assert_eq!(
        init_tel.get_last_fuel_budget(),
        GuestRuntimeConfig::default().get_init_fuel()
    );
    assert!(init_tel.get_peak_fuel_used() >= init_tel.get_last_fuel_used());
    assert!(init_tel.get_linear_memory_bytes() > 0);
    assert!(init_tel.get_peak_linear_memory_bytes() >= init_tel.get_linear_memory_bytes());
    assert_eq!(
        init_tel.get_memory_limit_bytes(),
        GUEST_DEFAULT_MEMORY_LIMIT_BYTES
    );
    let _: GuestTickOutcome = rt.tick(1_000, 16).expect("tick guest");
    assert!(rt.telemetry().get_last_fuel_used() > 0);
    let mut dl: DisplayList = DisplayList::default();
    let _: bool = rt
        .render_into(Size::new(240.0, 160.0), 1.0, &mut dl)
        .expect("render guest");
    assert!(rt.telemetry().get_last_fuel_used() > 0);
    let env_snap: GuestSwapEnvelope = rt.snapshot_state().expect("snapshot guest");
    assert!(rt.telemetry().get_last_fuel_used() > 0);
    rt.restore_state(&env_snap).expect("restore guest");
    assert!(rt.telemetry().get_last_fuel_used() > 0);
    rt.reset_peak_telemetry();
    assert_eq!(rt.telemetry().get_peak_fuel_used(), 0);
    assert_eq!(
        rt.telemetry().get_peak_linear_memory_bytes(),
        rt.telemetry().get_linear_memory_bytes()
    );
    let trap_err: GuestRuntimeError = rt
        .handle_event(&GuestHostEvent::System(SystemEvent::Appear))
        .expect_err("expected trap");
    match trap_err {
        GuestRuntimeError::Trap { function, message } => {
            assert_eq!(function, GUEST_EXPORT_HANDLE_EVENT);
            assert!(
                message.contains("division by zero in route"),
                "trap message missing panic reason: {message}"
            );
            assert!(
                message.contains("src/page.rs:42:9"),
                "trap message missing panic location: {message}"
            );
        }
        other => panic!("expected Trap, got {other:?}"),
    }
    assert!(rt.telemetry().get_peak_fuel_used() > 0);
    let plain_err_wasm: Vec<u8> = ur_build_guest_wasm(
        false,
        true,
        4,
        Some("plain guest panic detail at line 88"),
        3,
    );
    let mut mgr: GuestHotSwapManager = GuestHotSwapManager::new(GuestRuntimeConfig::default());
    assert!(mgr.active_telemetry().is_none());
    mgr.load_initial(
        plain_err_wasm,
        "0.78.3".to_string(),
        None,
        None,
        &GuestHostInit::default(),
        Box::new(NoopGuestHostBridge::new()),
    )
    .expect("load plain err guest");
    let mgr_tel: GuestCallTelemetry = mgr.active_telemetry().expect("active telemetry present");
    assert!(mgr_tel.get_last_fuel_used() > 0);
    assert!(mgr_tel.get_linear_memory_bytes() > 0);
    let render_trap: GuestRuntimeError = mgr
        .render_into(Size::new(240.0, 160.0), 1.0, &mut dl)
        .expect_err("render traps");
    match render_trap {
        GuestRuntimeError::Trap { function, message } => {
            assert_eq!(function, GUEST_EXPORT_RENDER);
            assert!(
                message.contains("plain guest panic detail at line 88"),
                "render trap missing plain error log: {message}"
            );
        }
        other => panic!("expected Trap, got {other:?}"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn dynamic_hub_does_not_mark_guest_release_applied_before_commit_succeeds() {
    let key: Vec<u8> = b"ur-hub-signing-key".to_vec();
    let bad_bytes: Vec<u8> = b"not-valid-wasm-payload".to_vec();
    let bad_sha: String = sha256_hex(&bad_bytes);
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "showcase".to_string(),
        "prod".to_string(),
        default_track_for(GUEST_APP_ABI_VERSION, DeliveryChannelMode::WasmComponent),
        5,
        DeliveryChannelMode::WasmComponent,
    );
    let _: &mut ReleaseManifest = manifest
        .set_min_host_abi(GUEST_APP_ABI_VERSION)
        .set_max_host_abi(GUEST_APP_ABI_VERSION);
    let mut art: BlobArtifact = BlobArtifact::new(
        "app".to_string(),
        "0.0.5".to_string(),
        bad_sha.clone(),
        bad_bytes.len() as u64,
        ArtifactKind::WasmComponent,
    );
    let _: &mut BlobArtifact = art.set_entrypoint(GUEST_EXPORT_ABI_VERSION.to_string());
    let _: Option<BlobArtifact> = manifest
        .get_mut_artifacts()
        .insert("app@0.0.5".to_string(), art);
    let _: Option<RouteManifest> = manifest.get_mut_routes().insert(
        "/".to_string(),
        RouteManifest::new("/".to_string(), "app@0.0.5".to_string()),
    );
    let _: &mut ReleaseManifest = manifest.sign(&key).expect("sign manifest");
    let manifest_sha: String = sha256_hex(to_string(&manifest).expect("json").as_bytes());
    let mut warmed: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    let _: Option<WarmedArtifact> = warmed.insert(
        "app@0.0.5".to_string(),
        WarmedArtifact::GuestApp(Arc::new(bad_bytes)),
    );
    let cand: PreparedReleaseCandidate = PreparedReleaseCandidate {
        manifest,
        manifest_sha256: manifest_sha,
        warmed_artifacts: warmed,
        affected_routes: vec!["/".to_string()],
        newly_fetched_hashes: vec![bad_sha],
        reused_cached_hashes: Vec::new(),
        migrated_ui_states: BTreeMap::new(),
        snapshot_business_revision: 0,
        snapshot_entity_revisions: BTreeMap::new(),
        prepared_on_thread: "test".to_string(),
    };
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default()).with_signature_key(key.clone()),
    ));
    hub.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    hub.inner.borrow_mut().deferred_hot_candidate = Some(cand);
    let _: Option<PreparedReleaseCandidate> = hub
        .poll_hot_updates_at_safe_boundary(&InteractionSafePoint::default())
        .expect("staging launches cleanly");
    assert_eq!(hub.hot_update_status().get_applied_count(), 0);
    assert_eq!(hub.hot_update_status().get_active_release_seq(), 0);
    for _ in 0..200 {
        if mgr_rc.borrow_mut().poll_staged().is_err() {
            break;
        }
        sleep(Duration::from_millis(2));
    }
    let _: Option<PreparedReleaseCandidate> = hub
        .poll_hot_updates_at_safe_boundary(&InteractionSafePoint::default())
        .expect("reconcile failed staging");
    assert_eq!(hub.hot_update_status().get_applied_count(), 0);
    assert_eq!(hub.hot_update_status().get_active_release_seq(), 0);
    assert!(!hub.hot_update_status().get_last_error().is_empty());
    let good_bytes: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 11);
    let good_sha: String = sha256_hex(&good_bytes);
    let mut ok_manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "showcase".to_string(),
        "prod".to_string(),
        default_track_for(GUEST_APP_ABI_VERSION, DeliveryChannelMode::WasmComponent),
        6,
        DeliveryChannelMode::WasmComponent,
    );
    let _: &mut ReleaseManifest = ok_manifest
        .set_min_host_abi(GUEST_APP_ABI_VERSION)
        .set_max_host_abi(GUEST_APP_ABI_VERSION);
    let mut ok_art: BlobArtifact = BlobArtifact::new(
        "app".to_string(),
        "0.0.6".to_string(),
        good_sha.clone(),
        good_bytes.len() as u64,
        ArtifactKind::WasmComponent,
    );
    let _: &mut BlobArtifact = ok_art.set_entrypoint(GUEST_EXPORT_ABI_VERSION.to_string());
    let _: Option<BlobArtifact> = ok_manifest
        .get_mut_artifacts()
        .insert("app@0.0.6".to_string(), ok_art);
    let _: Option<RouteManifest> = ok_manifest.get_mut_routes().insert(
        "/".to_string(),
        RouteManifest::new("/".to_string(), "app@0.0.6".to_string()),
    );
    let _: &mut ReleaseManifest = ok_manifest.sign(&key).expect("sign ok manifest");
    let ok_manifest_sha: String = sha256_hex(to_string(&ok_manifest).expect("json").as_bytes());
    let mut ok_warmed: BTreeMap<String, WarmedArtifact> = BTreeMap::new();
    let _: Option<WarmedArtifact> = ok_warmed.insert(
        "app@0.0.6".to_string(),
        WarmedArtifact::GuestApp(Arc::new(good_bytes)),
    );
    let ok_cand: PreparedReleaseCandidate = PreparedReleaseCandidate {
        manifest: ok_manifest,
        manifest_sha256: ok_manifest_sha,
        warmed_artifacts: ok_warmed,
        affected_routes: vec!["/".to_string()],
        newly_fetched_hashes: vec![good_sha],
        reused_cached_hashes: Vec::new(),
        migrated_ui_states: BTreeMap::new(),
        snapshot_business_revision: 0,
        snapshot_entity_revisions: BTreeMap::new(),
        prepared_on_thread: "test".to_string(),
    };
    hub.inner.borrow_mut().deferred_hot_candidate = Some(ok_cand);
    let _: Option<PreparedReleaseCandidate> = hub
        .poll_hot_updates_at_safe_boundary(&InteractionSafePoint::default())
        .expect("stage ok guest");
    assert_eq!(hub.hot_update_status().get_applied_count(), 0);
    assert!(ur_wait_staged(&mgr_rc));
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit ok guest");
    let _: Option<PreparedReleaseCandidate> = hub
        .poll_hot_updates_at_safe_boundary(&InteractionSafePoint::default())
        .expect("reconcile committed guest");
    assert_eq!(hub.hot_update_status().get_applied_count(), 1);
    assert_eq!(hub.hot_update_status().get_active_release_seq(), 6);
    assert!(hub.hot_update_status().get_last_error().is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn warm_lkg_rollback_after_render_frame_still_reports_lkg_not_failed() {
    let dir: PathBuf = ur_temp_dir("lkg_after_render");
    let wasm_v1: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 1);
    let wasm_v2: Vec<u8> = ur_build_guest_wasm(true, false, 4, None, 2);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(GuestRuntimeConfig::default())
            .with_persistence(GuestPersistenceStore::new(dir.clone())),
    ));
    mgr_rc
        .borrow_mut()
        .load_initial(
            wasm_v1,
            "0.78.1".to_string(),
            None,
            None,
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
        )
        .expect("load v1");
    mgr_rc
        .borrow_mut()
        .stage_wasm_bytes_async(wasm_v2, "0.78.2".to_string(), None, None)
        .expect("stage v2");
    assert!(ur_wait_staged(&mgr_rc));
    let _: DisplayList = mgr_rc
        .borrow_mut()
        .commit_staged_swap(
            &GuestHostInit::default(),
            Box::new(NoopGuestHostBridge::new()),
            Size::new(240.0, 160.0),
            1.0,
        )
        .expect("commit v2");
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_download_dir(dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: Option<ReleaseUpdateSnapshot> = ctrl.poll(None, RELEASE_HOT_UPDATE_SLOT);
    let _: &mut ReleaseUpdateSnapshot = ctrl.snapshot.set_sha256_verified(true);
    assert!(
        mgr_rc
            .borrow_mut()
            .handle_event(&GuestHostEvent::System(SystemEvent::Appear))
            .is_err()
    );
    let mut dl: DisplayList = DisplayList::default();
    mgr_rc
        .borrow_mut()
        .render_into(Size::new(240.0, 160.0), 1.0, &mut dl)
        .expect("lkg renders cleanly in same frame");
    assert!(matches!(
        mgr_rc.borrow().get_state(),
        GuestHotSwapState::Active { .. }
    ));
    assert!(mgr_rc.borrow().is_last_error_lkg_rollback());
    let rb_snap: ReleaseUpdateSnapshot = ctrl
        .poll(None, RELEASE_HOT_UPDATE_SLOT)
        .expect("poll reflects lkg rollback even after lkg render");
    assert_eq!(rb_snap.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert!(rb_snap.get_full_app_wasm_active());
    assert_eq!(rb_snap.get_active_wasm_version(), "0.78.1");
    assert!(!rb_snap.get_sha256_verified());
    assert!(rb_snap.get_detail().contains("Rolled back to LKG v0.78.1"));
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn cold_start_lkg_restore_clears_sha256_verified_badge() {
    let dir: PathBuf = ur_temp_dir("cold_lkg_badge");
    let store: GuestPersistenceStore = GuestPersistenceStore::new(dir.clone());
    let wasm_v1: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 13);
    let wasm_v2: Vec<u8> = ur_build_guest_wasm(false, false, 4, None, 14);
    let sha_v1: String = DynamicCrypto::sha256_hex(&wasm_v1);
    let sha_v2: String = DynamicCrypto::sha256_hex(&wasm_v2);
    let _: GuestPersistenceMetadata = store
        .record_active_with_source("0.78.1", &sha_v1, "", "github", "", &wasm_v1)
        .expect("save v1");
    store.confirm_healthy(&sha_v1).expect("confirm v1 healthy");
    let _: GuestPersistenceMetadata = store
        .record_active_with_source("0.78.2", &sha_v2, "", "github", "", &wasm_v2)
        .expect("save v2");
    for _ in 0..GUEST_MAX_BOOT_ATTEMPTS {
        let _: GuestBootDecision = store
            .prepare_cold_start_with_policy("0.78.0", None, true)
            .expect("prepare cold start");
    }
    let mut cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let _: &mut GuestRuntimeConfig = cfg.set_auto_rollback(true);
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(
        GuestHotSwapManager::new(cfg).with_persistence(GuestPersistenceStore::new(dir.clone())),
    ));
    let mut ctrl: ReleaseUpdateController =
        ReleaseUpdateController::new("euv-dev/euv".to_string(), "0.78.0".to_string());
    ctrl.set_download_dir(dir.clone());
    ctrl.bind_guest_hot_swap(Rc::clone(&mgr_rc));
    let restored: ReleaseUpdateSnapshot = ctrl
        .restore_persisted_app_wasm()
        .expect("restore lkg on cold start");
    assert_eq!(restored.get_phase(), ReleaseUpdatePhase::AppliedWasm);
    assert_eq!(restored.get_active_wasm_version(), "0.78.1");
    assert!(!restored.get_sha256_verified());
    assert!(restored.get_detail().contains("Restored LKG"));
    let _: io::Result<()> = fs::remove_dir_all(&dir);
}
