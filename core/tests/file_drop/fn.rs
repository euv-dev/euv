use super::*;

#[test]
fn parse_file_uri_list_decodes_spaces_cjk_localhost_comments_and_ignores_non_file_schemes() {
    let raw: &str = "# drag payload\r\nfile://\nfile://localhost\nfile:///Users/alice/hello%20world.png\r\nfile://localhost/Users/alice/%E4%B8%AD%E6%96%87.txt\nhttps://example.com/ignored.png\r\nmailto:user@example.com\n/plain/not-a-uri.txt\nfile://remote.example/share/secret.bin\n\r\nFILE:///tmp/percent%2520%23hash%2fa%2Fb?query=1#frag\nfile:///C:/Users/alice/my%20doc.pdf\nfile:///D:%5Cwin%5Cdoc.txt\nfile:///tmp/bad%ZZ%2.txt\n";
    let parsed: Vec<String> = FileDropEvent::parse_file_uri_list(raw);
    assert_eq!(
        parsed,
        vec![
            "/Users/alice/hello world.png".to_string(),
            "/Users/alice/中文.txt".to_string(),
            "/tmp/percent%20#hash/a/b".to_string(),
            "C:/Users/alice/my doc.pdf".to_string(),
            "D:\\win\\doc.txt".to_string(),
            "/tmp/bad%ZZ%2.txt".to_string(),
        ]
    );
    let empty: Vec<String> = FileDropEvent::parse_file_uri_list("\r\n# only comments\r\n   \n");
    assert!(empty.is_empty());
}

#[test]
fn window_event_file_drop_dispatches_system_event_to_listeners() {
    SystemEventSubscription::reset_thread_hub();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(200.0)),
        )
    });
    let wid: WindowId = app.get_window_state().get_id();
    let seen_sys: Rc<RefCell<Vec<FileDropEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let seen_sys_clone: Rc<RefCell<Vec<FileDropEvent>>> = Rc::clone(&seen_sys);
    let sys_sub: SystemEventSubscription =
        SystemEventSubscription::on_system_event(move |ev: &SystemEvent| {
            if let SystemEvent::FileDrop(drop_evt) = ev {
                seen_sys_clone.borrow_mut().push(drop_evt.clone());
            }
        });
    let seen_typed: Rc<RefCell<Vec<FileDropEvent>>> = Rc::new(RefCell::new(Vec::new()));
    let seen_typed_clone: Rc<RefCell<Vec<FileDropEvent>>> = Rc::clone(&seen_typed);
    let typed_sub: SystemEventSubscription =
        SystemEventSubscription::on_file_drop(move |drop_evt: &FileDropEvent| {
            seen_typed_clone.borrow_mut().push(drop_evt.clone());
        });
    let hovered: FileDropEvent =
        FileDropEvent::Hovered(vec!["/tmp/a.png".to_string()], Point::new(42.0, 84.0));
    let dropped: FileDropEvent = FileDropEvent::Dropped(
        vec!["/tmp/a.png".to_string(), "/tmp/b.png".to_string()],
        Point::new(50.0, 90.0),
    );
    let cancelled: FileDropEvent = FileDropEvent::Cancelled;
    app.dispatch_window_event(WindowEvent::FileDrop(wid, hovered.clone()));
    app.dispatch_window_event(WindowEvent::FileDrop(wid, dropped.clone()));
    app.dispatch_window_event(WindowEvent::FileDrop(wid, cancelled.clone()));
    let expected: Vec<FileDropEvent> = vec![hovered, dropped, cancelled];
    assert_eq!(*seen_sys.borrow(), expected);
    assert_eq!(*seen_typed.borrow(), expected);
    sys_sub.unsubscribe();
    typed_sub.unsubscribe();
    SystemEventSubscription::reset_thread_hub();
}

#[test]
fn guest_abi_v2_round_trips_system_event_file_drop_variants() {
    let cases: [GuestHostEvent; 3] = [
        GuestHostEvent::System(SystemEvent::FileDrop(FileDropEvent::Hovered(
            vec!["/tmp/alpha.png".to_string()],
            Point::new(14.5, 28.25),
        ))),
        GuestHostEvent::System(SystemEvent::FileDrop(FileDropEvent::Dropped(
            vec!["/tmp/alpha.png".to_string(), "/tmp/beta.jpg".to_string()],
            Point::new(100.0, 200.0),
        ))),
        GuestHostEvent::System(SystemEvent::FileDrop(FileDropEvent::Cancelled)),
    ];
    let mut buf: Vec<u8> = Vec::new();
    for event in cases.iter() {
        GuestHostEventCodec::encode(event, &mut buf).unwrap();
        let decoded: GuestHostEvent = GuestHostEventCodec::decode(&buf).unwrap();
        assert_eq!(&decoded, event);
    }
    let mut bad_buf: Vec<u8> = Vec::new();
    GuestHostEventCodec::encode(
        &GuestHostEvent::System(SystemEvent::FileDrop(FileDropEvent::Cancelled)),
        &mut bad_buf,
    )
    .unwrap();
    let last_idx: usize = bad_buf.len() - 1;
    bad_buf[last_idx] = 99;
    let err: GuestAbiError = GuestHostEventCodec::decode(&bad_buf).unwrap_err();
    assert!(matches!(err, GuestAbiError::InvalidTag { tag: 99, .. }));
}

#[test]
fn window_event_file_drop_cancels_idle_badge_for_wakeup() {
    SystemEventSubscription::reset_thread_hub();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 160).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.set_idle_badge_paint_pending(true);
    assert!(app.get_idle_badge_paint_pending());
    app.dispatch_window_event(WindowEvent::FileDrop(
        wid,
        FileDropEvent::Hovered(vec!["/tmp/wake.png".to_string()], Point::new(8.0, 12.0)),
    ));
    assert!(!app.get_idle_badge_paint_pending());
    app.set_idle_badge_paint_pending(true);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::FileDrop(
        FileDropEvent::Cancelled,
    )));
    assert!(!app.get_idle_badge_paint_pending());
    SystemEventSubscription::reset_thread_hub();
}

#[cfg(target_os = "macos")]
#[test]
fn macos_file_drop_view_class_and_queue_drain_route_by_window() {
    let cls: *mut c_void = macos_ime_view_class();
    assert!(!cls.is_null());
    let wid1: WindowId = WindowId::new(101);
    let wid2: WindowId = WindowId::new(202);
    let cfg: WindowConfig = WindowConfig::default();
    fn make_rec(cfg: &WindowConfig, wid: WindowId, win_addr: usize) -> MacOsWindowRecord {
        MacOsWindowRecord {
            config: cfg.clone(),
            state: WindowState::from_config(wid, cfg, 2.0),
            ns_window: win_addr,
            ns_view: win_addr + 0x100,
            metal_layer: 0,
            ns_delegate: 0,
            revealed: true,
            pointer_inside: false,
            pointer_locked: false,
            last_screen_ptr: 0,
            saved_windowed_frame: None,
            saved_style_mask: 0,
            presentation_path: MacOsPresentationPath::GpuDirect,
            cpu_mirror_active: false,
            last_telemetry: MacOsPresentTelemetry::default(),
            metal_driver: None,
            cached_glyph_atlas: (0, 0, 0),
            cached_image_atlas: (0, 0, 0),
        }
    }
    let mut windows: HashMap<WindowId, MacOsWindowRecord> = HashMap::new();
    let _: Option<MacOsWindowRecord> = windows.insert(wid1, make_rec(&cfg, wid1, 0x5001));
    let _: Option<MacOsWindowRecord> = windows.insert(wid2, make_rec(&cfg, wid2, 0x5002));
    let mut pre_drain: Vec<WindowEvent> = Vec::new();
    macos_drain_pending_file_drops(&windows, &mut pre_drain);
    let hover: FileDropEvent =
        FileDropEvent::Hovered(vec!["/tmp/mac.png".to_string()], Point::new(10.0, 20.0));
    let drop_evt: FileDropEvent =
        FileDropEvent::Dropped(vec!["/tmp/mac.png".to_string()], Point::new(15.0, 25.0));
    assert!(macos_record_pending_file_drop(0x5002, hover.clone()));
    assert!(macos_record_pending_file_drop(0x5001, drop_evt.clone()));
    assert!(macos_record_pending_file_drop(
        0x5002,
        FileDropEvent::Cancelled
    ));
    let mut drained: Vec<WindowEvent> = Vec::new();
    macos_drain_pending_file_drops(&windows, &mut drained);
    assert_eq!(
        drained,
        vec![
            WindowEvent::FileDrop(wid2, hover),
            WindowEvent::FileDrop(wid1, drop_evt),
            WindowEvent::FileDrop(wid2, FileDropEvent::Cancelled),
        ]
    );
    let mut empty_drain: Vec<WindowEvent> = Vec::new();
    macos_drain_pending_file_drops(&windows, &mut empty_drain);
    assert!(empty_drain.is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn macos_dragging_destination_callbacks_and_pasteboard_extraction() {
    static TEST_DRAG_PB: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
    static TEST_LEGACY_ARRAY: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
    static TEST_DRAG_INFO_CLS: OnceLock<usize> = OnceLock::new();
    static TEST_LEGACY_PB_CLS: OnceLock<usize> = OnceLock::new();
    unsafe extern "C" fn mock_dragging_pb(_this: *mut c_void, _cmd: *mut c_void) -> *mut c_void {
        TEST_DRAG_PB.load(Ordering::Acquire)
    }
    unsafe extern "C" fn mock_dragging_loc(_this: *mut c_void, _cmd: *mut c_void) -> CgPoint {
        CgPoint { x: 80.0, y: 100.0 }
    }
    unsafe extern "C" fn mock_legacy_items(_this: *mut c_void, _cmd: *mut c_void) -> *mut c_void {
        null_mut()
    }
    unsafe extern "C" fn mock_legacy_plist(
        _this: *mut c_void,
        _cmd: *mut c_void,
        _pboard_type: *mut c_void,
    ) -> *mut c_void {
        TEST_LEGACY_ARRAY.load(Ordering::Acquire)
    }
    let drag_cls: *mut c_void = *TEST_DRAG_INFO_CLS.get_or_init(|| -> usize {
        let existing: *mut c_void = objc_class("EuvTestDragInfo\0");
        if !existing.is_null() {
            return existing as usize;
        }
        let super_cls: *mut c_void = objc_class(OBJC_CLS_NS_OBJECT);
        unsafe {
            let cls: *mut c_void =
                objc_allocateClassPair(super_cls, c"EuvTestDragInfo".as_ptr(), 0);
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_DRAGGING_PASTEBOARD),
                mock_dragging_pb as *const c_void,
                c"@@:".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_DRAGGING_LOCATION),
                mock_dragging_loc as *const c_void,
                c"{CGPoint=dd}@:".as_ptr(),
            );
            objc_registerClassPair(cls);
            cls as usize
        }
    }) as *mut c_void;
    let legacy_pb_cls: *mut c_void = *TEST_LEGACY_PB_CLS.get_or_init(|| -> usize {
        let existing: *mut c_void = objc_class("EuvTestLegacyPb\0");
        if !existing.is_null() {
            return existing as usize;
        }
        let super_cls: *mut c_void = objc_class(OBJC_CLS_NS_OBJECT);
        unsafe {
            let cls: *mut c_void =
                objc_allocateClassPair(super_cls, c"EuvTestLegacyPb".as_ptr(), 0);
            let _: i8 = class_addMethod(
                cls,
                objc_sel("pasteboardItems\0"),
                mock_legacy_items as *const c_void,
                c"@@:".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("propertyListForType:\0"),
                mock_legacy_plist as *const c_void,
                c"@@:@".as_ptr(),
            );
            objc_registerClassPair(cls);
            cls as usize
        }
    }) as *mut c_void;
    let view_cls: *mut c_void = macos_ime_view_class();
    let alloc_sel: *mut c_void = objc_sel(OBJC_SEL_ALLOC);
    let init_sel: *mut c_void = objc_sel(OBJC_SEL_INIT);
    let release_sel: *mut c_void = objc_sel(OBJC_SEL_RELEASE);
    let view: *mut c_void = objc_send_ptr0(objc_send_ptr0(view_cls, alloc_sel), init_sel);
    assert!(!view.is_null());
    objc_send_void_size(
        view,
        objc_sel(OBJC_SEL_SET_FRAME_SIZE),
        CgSize {
            width: 400.0,
            height: 300.0,
        },
    );
    macos_register_view_for_file_drop(null_mut());
    macos_register_view_for_file_drop(view);
    assert!(objc_send_ptr_usize(null_mut(), objc_sel("objectAtIndex:\0"), 0).is_null());
    assert!(!objc_send_bool2(
        null_mut(),
        objc_sel(OBJC_SEL_SET_STRING_FOR_TYPE),
        null_mut(),
        null_mut()
    ));
    assert!(macos_extract_drag_file_paths(null_mut()).is_empty());
    assert_eq!(
        macos_drag_logical_point(null_mut(), null_mut()),
        Point::default()
    );
    assert_eq!(macos_drag_logical_point(view, null_mut()), Point::default());
    let drag_info: *mut c_void = objc_send_ptr0(objc_send_ptr0(drag_cls, alloc_sel), init_sel);
    assert!(!drag_info.is_null());
    let sel_enter: *mut c_void = objc_sel(OBJC_SEL_DRAGGING_ENTERED);
    let sel_update: *mut c_void = objc_sel(OBJC_SEL_DRAGGING_UPDATED);
    let sel_exit: *mut c_void = objc_sel(OBJC_SEL_DRAGGING_EXITED);
    let sel_prepare: *mut c_void = objc_sel(OBJC_SEL_PREPARE_FOR_DRAG_OPERATION);
    let sel_drop: *mut c_void = objc_sel(OBJC_SEL_PERFORM_DRAG_OPERATION);
    let sel_periodic: *mut c_void = objc_sel(OBJC_SEL_WANTS_PERIODIC_DRAGGING_UPDATES);
    TEST_DRAG_PB.store(null_mut(), Ordering::Release);
    assert!(macos_extract_drag_file_paths(drag_info).is_empty());
    assert_eq!(
        unsafe { macos_view_dragging_entered(view, sel_enter, drag_info) },
        NS_DRAG_OPERATION_NONE
    );
    assert_eq!(
        unsafe { macos_view_dragging_updated(view, sel_update, drag_info) },
        NS_DRAG_OPERATION_NONE
    );
    assert_eq!(
        unsafe { macos_view_perform_drag_operation(view, sel_drop, drag_info) },
        0
    );
    assert_eq!(
        unsafe { macos_view_prepare_for_drag_operation(view, sel_prepare, drag_info) },
        1
    );
    assert_eq!(
        unsafe { macos_view_wants_periodic_dragging_updates(view, sel_periodic) },
        0
    );
    let flipped: Point = macos_drag_logical_point(view, drag_info);
    assert_eq!(flipped, Point::new(80.0, 200.0));
    let pb_cls: *mut c_void = objc_class(OBJC_CLS_NS_PASTEBOARD);
    let unique_sel: *mut c_void = objc_sel("pasteboardWithUniqueName\0");
    let release_globally_sel: *mut c_void = objc_sel("releaseGlobally\0");
    let clear_sel: *mut c_void = objc_sel(OBJC_SEL_CLEAR_CONTENTS);
    let set_str_sel: *mut c_void = objc_sel(OBJC_SEL_SET_STRING_FOR_TYPE);
    let file_url_type: *mut c_void = macos_ns_string(MACOS_PASTEBOARD_TYPE_FILE_URL);
    let pb_url: *mut c_void = objc_send_ptr0(pb_cls, unique_sel);
    let _: isize = objc_send_isize0(pb_url, clear_sel);
    assert!(objc_send_bool2(
        pb_url,
        set_str_sel,
        macos_ns_string("file:///tmp"),
        file_url_type
    ));
    TEST_DRAG_PB.store(pb_url, Ordering::Release);
    let resolved_paths: Vec<String> = macos_extract_drag_file_paths(drag_info);
    assert_eq!(resolved_paths.len(), 1);
    assert!(resolved_paths[0].ends_with("/tmp"));
    let pb_fallback: *mut c_void = objc_send_ptr0(pb_cls, unique_sel);
    let _: isize = objc_send_isize0(pb_fallback, clear_sel);
    assert!(objc_send_bool2(
        pb_fallback,
        set_str_sel,
        macos_ns_string(
            "file:///tmp/euv%20a.txt\nfile:///tmp/euv%20a.txt\nfile:///tmp/euv%20b.txt"
        ),
        file_url_type
    ));
    TEST_DRAG_PB.store(pb_fallback, Ordering::Release);
    let wid: WindowId = WindowId::new(303);
    let cfg: WindowConfig = WindowConfig::default();
    let rec: MacOsWindowRecord = MacOsWindowRecord {
        config: cfg.clone(),
        state: WindowState::from_config(wid, &cfg, 2.0),
        ns_window: 0x6001,
        ns_view: view as usize,
        metal_layer: 0,
        ns_delegate: 0,
        revealed: true,
        pointer_inside: false,
        pointer_locked: false,
        last_screen_ptr: 0,
        saved_windowed_frame: None,
        saved_style_mask: 0,
        presentation_path: MacOsPresentationPath::GpuDirect,
        cpu_mirror_active: false,
        last_telemetry: MacOsPresentTelemetry::default(),
        metal_driver: None,
        cached_glyph_atlas: (0, 0, 0),
        cached_image_atlas: (0, 0, 0),
    };
    let windows: HashMap<WindowId, MacOsWindowRecord> = HashMap::from([(wid, rec)]);
    let mut pre: Vec<WindowEvent> = Vec::new();
    macos_drain_pending_file_drops(&windows, &mut pre);
    assert_eq!(
        unsafe { macos_view_dragging_entered(view, sel_enter, drag_info) },
        NS_DRAG_OPERATION_COPY
    );
    assert_eq!(
        unsafe { macos_view_dragging_updated(view, sel_update, drag_info) },
        NS_DRAG_OPERATION_COPY
    );
    unsafe { macos_view_dragging_exited(view, sel_exit, drag_info) };
    assert_eq!(
        unsafe { macos_view_perform_drag_operation(view, sel_drop, drag_info) },
        1
    );
    let mut drained: Vec<WindowEvent> = Vec::new();
    macos_drain_pending_file_drops(&windows, &mut drained);
    let expected_files: Vec<String> =
        vec!["/tmp/euv a.txt".to_string(), "/tmp/euv b.txt".to_string()];
    assert_eq!(
        drained,
        vec![
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Hovered(expected_files.clone(), Point::new(80.0, 200.0))
            ),
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Hovered(expected_files.clone(), Point::new(80.0, 200.0))
            ),
            WindowEvent::FileDrop(wid, FileDropEvent::Cancelled),
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Dropped(expected_files, Point::new(80.0, 200.0))
            ),
        ]
    );
    let arr_cls: *mut c_void = objc_class(OBJC_CLS_NS_ARRAY);
    let legacy_arr: *mut c_void = objc_send_ptr1(
        arr_cls,
        objc_sel(OBJC_SEL_ARRAY_WITH_OBJECT),
        macos_ns_string("/tmp/legacy_mac_drop.png"),
    );
    let legacy_pb: *mut c_void = objc_send_ptr0(objc_send_ptr0(legacy_pb_cls, alloc_sel), init_sel);
    TEST_LEGACY_ARRAY.store(legacy_arr, Ordering::Release);
    TEST_DRAG_PB.store(legacy_pb, Ordering::Release);
    assert_eq!(
        macos_extract_drag_file_paths(drag_info),
        vec!["/tmp/legacy_mac_drop.png".to_string()]
    );
    TEST_LEGACY_ARRAY.store(null_mut(), Ordering::Release);
    assert!(macos_extract_drag_file_paths(drag_info).is_empty());
    let pb_text: *mut c_void = objc_send_ptr0(pb_cls, unique_sel);
    let _: isize = objc_send_isize0(pb_text, clear_sel);
    assert!(objc_send_bool2(
        pb_text,
        set_str_sel,
        macos_ns_string("plain text only"),
        macos_ns_string("public.utf8-plain-text")
    ));
    TEST_DRAG_PB.store(pb_text, Ordering::Release);
    assert!(macos_extract_drag_file_paths(drag_info).is_empty());
    TEST_DRAG_PB.store(null_mut(), Ordering::Release);
    let _: *mut c_void = objc_send_ptr0(pb_url, release_globally_sel);
    let _: *mut c_void = objc_send_ptr0(pb_fallback, release_globally_sel);
    let _: *mut c_void = objc_send_ptr0(pb_text, release_globally_sel);
    let _: *mut c_void = objc_send_ptr0(legacy_pb, release_sel);
    let _: *mut c_void = objc_send_ptr0(drag_info, release_sel);
    let _: *mut c_void = objc_send_ptr0(view, release_sel);
    let _: *mut c_void = macos_ns_string(MACOS_PASTEBOARD_TYPE_FILENAMES);
}

#[test]
fn xdnd_v5_protocol_state_machine_and_helpers_cover_all_branches() {
    struct MockXdndHost {
        type_list_hit: bool,
        allow_selection: bool,
        payload: Option<String>,
        sent_messages: Vec<(u64, u64, [u64; 5])>,
        selection_requests: Vec<(u64, u64)>,
        type_list_queries: usize,
    }
    impl XdndHost for MockXdndHost {
        fn type_list_contains(
            &mut self,
            _source_win: u64,
            _type_list_atom: u64,
            _target_atom: u64,
        ) -> bool {
            let Self {
                type_list_hit,
                type_list_queries,
                ..
            } = self;
            *type_list_queries += 1;
            *type_list_hit
        }
        fn translate_root_to_window(
            &mut self,
            _target_win: u64,
            root_x: i32,
            root_y: i32,
            scale: f32,
        ) -> Point {
            let safe: f32 = XdndState::sanitize_scale(scale);
            Point::new(
                ((root_x - 100) as f32) / safe,
                ((root_y - 200) as f32) / safe,
            )
        }
        fn send_client_message(&mut self, target_win: u64, message_type: u64, data: [u64; 5]) {
            let Self { sent_messages, .. } = self;
            sent_messages.push((target_win, message_type, data));
        }
        fn request_selection(
            &mut self,
            _atoms: XdndAtoms,
            target_win: u64,
            timestamp: u64,
        ) -> bool {
            let Self {
                allow_selection,
                selection_requests,
                ..
            } = self;
            if *allow_selection {
                selection_requests.push((target_win, timestamp));
                true
            } else {
                false
            }
        }
        fn read_selection_uri_list(&mut self, _requestor: u64, property: u64) -> Option<String> {
            let Self { payload, .. } = self;
            if property == 0 { None } else { payload.clone() }
        }
    }
    let atoms: XdndAtoms = XdndAtoms::intern_with(|name: &str| match name {
        ATOM_XDND_AWARE => 1,
        ATOM_XDND_ENTER => 2,
        ATOM_XDND_POSITION => 3,
        ATOM_XDND_STATUS => 4,
        ATOM_XDND_LEAVE => 5,
        ATOM_XDND_DROP => 6,
        ATOM_XDND_FINISHED => 7,
        ATOM_XDND_SELECTION => 8,
        ATOM_XDND_ACTION_COPY => 9,
        ATOM_XDND_TYPE_LIST => 10,
        ATOM_TEXT_URI_LIST => 11,
        ATOM_EUV_XDND_PROPERTY => 12,
        _ => 0,
    });
    assert_eq!(XDND_PROTOCOL_VERSION, 5);
    let mut state: XdndState = XdndState::from_atoms(atoms);
    assert!(state.is_aware());
    assert!(!XdndState::from_atoms(XdndAtoms::default()).is_aware());
    assert_eq!(XdndState::decode_enter_version(0), 0);
    assert_eq!(XdndState::decode_enter_version(3 << 24), 3);
    assert_eq!(XdndState::decode_enter_version((5 << 24) | 1), 5);
    assert_eq!(
        XdndState::decode_packed_coords((340u64 << 16) | 560u64),
        (340, 560)
    );
    let neg_packed: u64 = ((u64::from(-12i16 as u16)) << 16) | u64::from(-48i16 as u16);
    assert_eq!(XdndState::decode_packed_coords(neg_packed), (-12, -48));
    assert_eq!(XdndState::sanitize_scale(2.0), 2.0);
    assert_eq!(XdndState::sanitize_scale(0.0), 1.0);
    assert_eq!(XdndState::sanitize_scale(-1.5), 1.0);
    assert_eq!(XdndState::sanitize_scale(f32::NAN), 1.0);
    assert_eq!(XdndState::sanitize_scale(f32::INFINITY), 1.0);
    let mut atom_bytes: Vec<u8> = Vec::new();
    for atom_val in [90u64, 11u64, 92u64] {
        atom_bytes.extend_from_slice(&atom_val.to_ne_bytes());
    }
    assert!(XdndState::type_list_bytes_contains(&atom_bytes, 11));
    assert!(!XdndState::type_list_bytes_contains(&atom_bytes, 99));
    assert!(!XdndState::type_list_bytes_contains(&[1, 2, 3], 11));
    assert_eq!(
        XdndState::decode_uri_list_bytes(b"file:///tmp/a.txt\r\n"),
        "file:///tmp/a.txt\r\n"
    );
    let mut host: MockXdndHost = MockXdndHost {
        type_list_hit: true,
        allow_selection: true,
        payload: Some(
            "# drop\r\nfile:///home/user/hello%20world.png\r\nfile://localhost/tmp/%E4%B8%AD%E6%96%87.txt\r\n"
                .to_string(),
        ),
        sent_messages: Vec::new(),
        selection_requests: Vec::new(),
        type_list_queries: 0,
    };
    let wid: WindowId = WindowId::new(88);
    let win: u64 = 0x7777;
    let src: u64 = 0x8888;
    let packed: u64 = (340u64 << 16) | 560u64;
    let mut events: Vec<WindowEvent> = Vec::new();
    let expected_paths: Vec<String> = vec![
        "/home/user/hello world.png".to_string(),
        "/tmp/中文.txt".to_string(),
    ];
    let expected_pos: Point = Point::new(120.0, 180.0);
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: 999,
            data: [0; 5],
            scale: 2.0,
        },
        &mut events,
    );
    assert!(events.is_empty());
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, 5 << 24, 90, 11, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, 5 << 24, 90, 91, 11],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, 5 << 24, 11, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    assert_eq!(host.type_list_queries, 0);
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.position,
            data: [src, 0, packed, 42, 9],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.position,
            data: [src, 0, packed, 43, 9],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_selection_notify(
        &mut host,
        XdndSelectionNotice {
            wid,
            requestor: win,
            selection: 99,
            target: atoms.text_uri_list,
            property: atoms.drop_property,
        },
        &mut events,
    );
    state.handle_selection_notify(
        &mut host,
        XdndSelectionNotice {
            wid,
            requestor: win,
            selection: atoms.selection,
            target: 99,
            property: atoms.drop_property,
        },
        &mut events,
    );
    state.handle_selection_notify(
        &mut host,
        XdndSelectionNotice {
            wid,
            requestor: win,
            selection: atoms.selection,
            target: atoms.text_uri_list,
            property: 0,
        },
        &mut events,
    );
    state.handle_selection_notify(
        &mut host,
        XdndSelectionNotice {
            wid,
            requestor: win,
            selection: atoms.selection,
            target: atoms.text_uri_list,
            property: atoms.drop_property,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.position,
            data: [src, 0, packed, 44, 9],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.leave,
            data: [src, 0, 0, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.leave,
            data: [src, 0, 0, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    assert_eq!(
        events,
        vec![
            WindowEvent::FileDrop(wid, FileDropEvent::Hovered(Vec::new(), expected_pos)),
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Hovered(expected_paths.clone(), expected_pos)
            ),
            WindowEvent::FileDrop(
                wid,
                FileDropEvent::Hovered(expected_paths.clone(), expected_pos)
            ),
            WindowEvent::FileDrop(wid, FileDropEvent::Cancelled),
        ]
    );
    events.clear();
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [0, 5 << 24, 11, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.leave,
            data: [0, 0, 0, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    assert_eq!(
        events,
        vec![WindowEvent::FileDrop(wid, FileDropEvent::Cancelled)]
    );
    events.clear();
    host.type_list_hit = true;
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, (5 << 24) | 1, 90, 91, 92],
            scale: 2.0,
        },
        &mut events,
    );
    assert_eq!(host.type_list_queries, 1);
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.position,
            data: [src, 0, packed, 50, 9],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.drop,
            data: [src, 0, 51, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_selection_notify(
        &mut host,
        XdndSelectionNotice {
            wid,
            requestor: win,
            selection: atoms.selection,
            target: atoms.text_uri_list,
            property: atoms.drop_property,
        },
        &mut events,
    );
    assert_eq!(
        events,
        vec![WindowEvent::FileDrop(
            wid,
            FileDropEvent::Dropped(expected_paths.clone(), expected_pos)
        )]
    );
    assert_eq!(
        host.sent_messages.last().copied(),
        Some((src, atoms.finished, [win, 1, atoms.action_copy, 0, 0]))
    );
    events.clear();
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, 3 << 24, 11, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.drop,
            data: [src, 0, 55, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_selection_notify(
        &mut host,
        XdndSelectionNotice {
            wid,
            requestor: win,
            selection: atoms.selection,
            target: atoms.text_uri_list,
            property: atoms.drop_property,
        },
        &mut events,
    );
    assert_eq!(events.len(), 1);
    assert_eq!(
        host.sent_messages.last().copied(),
        Some((src, atoms.finished, [win, 0, 0, 0, 0]))
    );
    events.clear();
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, 5 << 24, 11, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.drop,
            data: [src, 0, 60, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_selection_notify(
        &mut host,
        XdndSelectionNotice {
            wid,
            requestor: win,
            selection: atoms.selection,
            target: atoms.text_uri_list,
            property: 0,
        },
        &mut events,
    );
    assert!(events.is_empty());
    assert_eq!(
        host.sent_messages.last().copied(),
        Some((src, atoms.finished, [win, 0, 0, 0, 0]))
    );
    host.type_list_hit = false;
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, (5 << 24) | 1, 90, 91, 92],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.position,
            data: [src, 0, packed, 70, 9],
            scale: 2.0,
        },
        &mut events,
    );
    assert_eq!(
        host.sent_messages.last().copied(),
        Some((src, atoms.status, [win, 0, 0, 0, 0]))
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.drop,
            data: [src, 0, 71, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    assert_eq!(
        host.sent_messages.last().copied(),
        Some((src, atoms.finished, [win, 0, 0, 0, 0]))
    );
    assert!(events.is_empty());
    host.allow_selection = false;
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, 5 << 24, 11, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.position,
            data: [src, 0, packed, 80, 9],
            scale: 2.0,
        },
        &mut events,
    );
    state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.drop,
            data: [src, 0, 81, 0, 0],
            scale: 2.0,
        },
        &mut events,
    );
    assert_eq!(
        events,
        vec![WindowEvent::FileDrop(
            wid,
            FileDropEvent::Hovered(Vec::new(), expected_pos)
        )]
    );
    assert_eq!(
        host.sent_messages.last().copied(),
        Some((src, atoms.finished, [win, 0, 0, 0, 0]))
    );
    let mut zero_state: XdndState = XdndState::from_atoms(XdndAtoms::default());
    events.clear();
    zero_state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: 0,
            data: [src, 5 << 24, 0, 0, 0],
            scale: 1.0,
        },
        &mut events,
    );
    assert!(events.is_empty());
    let mut no_uri_atoms: XdndAtoms = atoms;
    no_uri_atoms.text_uri_list = 0;
    let mut no_uri_state: XdndState = XdndState::from_atoms(no_uri_atoms);
    no_uri_state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.enter,
            data: [src, 5 << 24, 0, 0, 0],
            scale: 1.0,
        },
        &mut events,
    );
    no_uri_state.handle_client_message(
        &mut host,
        XdndClientMessage {
            wid,
            target_window: win,
            message_type: atoms.position,
            data: [src, 0, packed, 90, 9],
            scale: 1.0,
        },
        &mut events,
    );
    assert_eq!(
        host.sent_messages.last().copied(),
        Some((src, atoms.status, [win, 0, 0, 0, 0]))
    );
}

#[test]
fn input_paste_shortcut_honors_event_prevent_default_and_falls_back_to_clipboard_text() {
    let probe: Event = Event::new(NodeId::new(1, 0), EventKind::Focus);
    assert!(!probe.is_default_prevented());
    probe.prevent_default();
    assert!(probe.is_default_prevented());

    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 180).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let suppress_paste: Rc<Cell<bool>> = Rc::new(Cell::new(true));
    let seen_paste_calls: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let suppress_cb: Rc<Cell<bool>> = Rc::clone(&suppress_paste);
    let seen_cb: Rc<Cell<usize>> = Rc::clone(&seen_paste_calls);
    let input_holder: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let plain_holder: Rc<Cell<Option<NodeId>>> = Rc::new(Cell::new(None));
    let input_holder_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&input_holder);
    let plain_holder_mount: Rc<Cell<Option<NodeId>>> = Rc::clone(&plain_holder);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(320.0))
                .height(Length::Number(180.0)),
        );
        let handled_input: NodeId = ctx.input(
            InputNodeState::default(),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(32.0)),
        );
        ctx.on_key(handled_input, move |ev: &Event| {
            if let EventKind::KeyDown(KeyCode::Character('v' | 'V'), mods) = ev.get_kind()
                && (mods.get_meta() || mods.get_ctrl())
            {
                seen_cb.set(seen_cb.get() + 1);
                if suppress_cb.get() {
                    ev.prevent_default();
                }
            }
        });
        let plain_input: NodeId = ctx.input(
            InputNodeState::default(),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(32.0)),
        );
        ctx.append(root, handled_input);
        ctx.append(root, plain_input);
        input_holder_mount.set(Some(handled_input));
        plain_holder_mount.set(Some(plain_input));
        root
    });
    let handled_id: NodeId = input_holder.get().unwrap();
    let plain_id: NodeId = plain_holder.get().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let mut cmd_mods: Modifiers = Modifiers::default();
    let _: &mut Modifiers = cmd_mods.set_meta(true);
    let cmd_v: KeyEvent = KeyEvent::new(KeyCode::Character('v'), cmd_mods, false);

    app.write_clipboard("finder_video.mp4").unwrap();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(handled_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, cmd_v));
    assert_eq!(seen_paste_calls.get(), 1);
    let value_when_prevented: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(handled_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(state)) => state.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(value_when_prevented, "");

    suppress_paste.set(false);
    app.dispatch_window_event(WindowEvent::KeyDown(wid, cmd_v));
    assert_eq!(seen_paste_calls.get(), 2);
    let value_when_allowed: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(handled_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(state)) => state.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(value_when_allowed, "finder_video.mp4");

    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(plain_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, cmd_v));
    let plain_value: String = app.get_scene().with_read(
        |tree: &SceneTree| match tree.get_node(plain_id).map(SceneNode::get_kind) {
            Some(NodeKind::Input(state)) => state.get_value().clone(),
            _ => String::new(),
        },
        String::new(),
    );
    assert_eq!(plain_value, "finder_video.mp4");
}
