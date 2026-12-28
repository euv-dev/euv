use super::*;

impl Default for WasmGuestSpec {
    fn default() -> Self {
        let mut default_list: DisplayList = DisplayList::default();
        default_list.reset(Size::new(320.0, 240.0), 2.0);
        default_list.push(DrawCommand::Clear(Color::new(16, 24, 32, 255)));
        let mut render_wire: Vec<u8> = Vec::new();
        let _: Result<(), GuestAbiError> =
            DisplayListWireCodec::encode(&default_list, &mut render_wire);
        let default_snap: GuestSwapEnvelope = GuestSwapEnvelope::new(
            1,
            "1.0.0".to_string(),
            b"state-v1".to_vec(),
            vec![GuestStreamHandle::new(
                42,
                "http".to_string(),
                "cursor-1".to_string(),
            )],
        );
        let snapshot_wire: Vec<u8> = default_snap.encode_bytes().unwrap_or_default();
        Self {
            abi_version: GUEST_APP_ABI_VERSION,
            omit_render_export: false,
            init_code: 0,
            restore_code: 0,
            snapshot_code: 0,
            render_status: GUEST_RENDER_STATUS_OK,
            tick_outcome_packed: GuestTickOutcome::new(16, GUEST_TICK_FLAG_NEEDS_RENDER).pack_u64(),
            render_wire,
            snapshot_wire,
            trap_in_init: false,
            trap_in_event: false,
            trap_in_tick: false,
            trap_in_render: false,
            trap_in_restore: false,
            trap_in_snapshot: false,
            loop_in_tick: false,
            loop_in_render: false,
            exercise_host_imports: false,
            exercise_invalid_host_imports: false,
            render_out_oob: false,
            extra_padding: 0,
        }
    }
}

impl RecordingGuestHostBridge {
    pub(crate) fn new(log: Arc<Mutex<BridgeCallLog>>) -> Self {
        Self {
            log,
            images: HashMap::new(),
            next_id: 100,
        }
    }
}

impl GuestHostBridge for RecordingGuestHostBridge {
    fn now_unix_ms(&mut self) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.unix_ms_calls += 1;
        }
        1_735_000_000_000
    }

    fn now_monotonic_ns(&mut self) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.monotonic_ns_calls += 1;
        }
        9_876_543_210
    }

    fn random_fill(&mut self, dest: &mut [u8]) -> u32 {
        for (idx, slot) in dest.iter_mut().enumerate() {
            *slot = (idx as u8).wrapping_mul(7).wrapping_add(3);
        }
        if let Ok(mut guard) = self.log.lock() {
            guard.random_fill_len += dest.len();
        }
        0
    }

    fn log(&mut self, level: u32, message: &str) {
        if let Ok(mut guard) = self.log.lock() {
            guard.logs.push((level, message.to_string()));
        }
    }

    fn measure_text(&mut self, text: &str, style: &TextStyle, _max_width: f32) -> Size {
        if let Ok(mut guard) = self.log.lock() {
            guard.measured_texts.push(text.to_string());
        }
        Size::new(
            text.len() as f32 * style.get_font_size(),
            style.get_font_size() * 1.5,
        )
    }

    fn set_cursor(&mut self, cursor_code: u32) {
        if let Ok(mut guard) = self.log.lock() {
            guard.cursors.push(cursor_code);
        }
    }

    fn set_ime_rect(&mut self, rect: Rect) {
        if let Ok(mut guard) = self.log.lock() {
            guard.ime_rects.push(rect);
        }
    }

    fn push_window_command(&mut self, payload: &[u8]) -> u32 {
        if let Ok(mut guard) = self.log.lock() {
            guard.window_cmds.push(payload.to_vec());
        }
        0
    }

    fn request_frame_wakeup(&mut self) {
        if let Ok(mut guard) = self.log.lock() {
            guard.wakeups += 1;
        }
    }

    fn http_start(&mut self, req_bytes: &[u8]) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.http_starts.push(req_bytes.to_vec());
        }
        701
    }

    fn http_cancel(&mut self, req_id: u64) {
        if let Ok(mut guard) = self.log.lock() {
            guard.http_cancels.push(req_id);
        }
    }

    fn storage_op(&mut self, op_bytes: &[u8]) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.storage_ops.push(op_bytes.to_vec());
        }
        702
    }

    fn fs_op(&mut self, op_bytes: &[u8]) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.fs_ops.push(op_bytes.to_vec());
        }
        703
    }

    fn exec_start(&mut self, cmd_bytes: &[u8]) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.exec_starts.push(cmd_bytes.to_vec());
        }
        704
    }

    fn exec_cancel(&mut self, proc_id: u64) {
        if let Ok(mut guard) = self.log.lock() {
            guard.exec_cancels.push(proc_id);
        }
    }

    fn audio_op(&mut self, op_bytes: &[u8]) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.audio_ops.push(op_bytes.to_vec());
        }
        705
    }

    fn clipboard_write(&mut self, text: &str) -> u32 {
        if let Ok(mut guard) = self.log.lock() {
            guard.clipboard_writes.push(text.to_string());
        }
        0
    }

    fn clipboard_read(&mut self) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.clipboard_reads += 1;
        }
        706
    }

    fn open_external_url(&mut self, url: &str) -> u32 {
        if let Ok(mut guard) = self.log.lock() {
            guard.opened_urls.push(url.to_string());
        }
        0
    }

    fn notify(&mut self, payload: &[u8]) -> u32 {
        if let Ok(mut guard) = self.log.lock() {
            guard.notifications.push(payload.to_vec());
        }
        0
    }

    fn haptic(&mut self, kind: u32) {
        if let Ok(mut guard) = self.log.lock() {
            guard.haptics.push(kind);
        }
    }

    fn register_image(&mut self, width: u32, height: u32, rgba: Vec<u8>) -> u64 {
        if let Ok(mut guard) = self.log.lock() {
            guard.registered_images.push((width, height, rgba.len()));
        }
        let id: u64 = self.next_id;
        self.next_id += 1;
        self.images
            .insert(id, ImageBuffer::new(width, height, rgba));
        id
    }

    fn release_image(&mut self, image_id: u64) {
        if let Ok(mut guard) = self.log.lock() {
            guard.released_images.push(image_id);
        }
        self.images.remove(&image_id);
    }

    fn resolve_image(&self, image_id: u64) -> Option<ImageBuffer> {
        self.images.get(&image_id).cloned()
    }
}

impl GuestHostBridge for MinimalDefaultBridge {}

impl GuestApp for RealMountedAppGuest {
    fn init(init: GuestHostInit) -> Self {
        let vp_w: u32 = init.get_viewport_width().max(64.0).round() as u32;
        let vp_h: u32 = init.get_viewport_height().max(64.0).round() as u32;
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win
            .set_size(vp_w, vp_h)
            .set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win);
        let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let route: Rc<RefCell<String>> = Rc::new(RefCell::new("/overview".to_string()));
        let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
        let route_text_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let count_text_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let route_mount: Rc<RefCell<String>> = Rc::clone(&route);
        let clicks_mount: Rc<Cell<u32>> = Rc::clone(&clicks);
        let rt_cell_mount: Rc<Cell<NodeId>> = Rc::clone(&route_text_cell);
        let ct_cell_mount: Rc<Cell<NodeId>> = Rc::clone(&count_text_cell);
        let _: NodeId = app.mount(move || {
            let root_style: Style = Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .column()
                .padding(Edges::all(16.0))
                .gap(12.0)
                .background(Color::new(248, 250, 252, 255));
            let btn_style: Style = Style::default()
                .width(Length::Number(220.0))
                .height(Length::Number(48.0))
                .background(Color::new(24, 24, 27, 255))
                .radius(8.0);
            let txt_style: Style = Style::default()
                .font_size(16.0)
                .color(Color::new(15, 23, 42, 255));
            let btn_txt_style: Style = Style::default()
                .font_size(14.0)
                .color(Color::new(255, 255, 255, 255));
            let mut ctx: Context = Context::current();
            let root_id: NodeId = ctx.view(root_style);
            let route_text_id: NodeId = ctx.text("Route: /overview".to_string(), txt_style);
            let count_text_id: NodeId = ctx.text("Count: 0".to_string(), txt_style);
            let btn_id: NodeId = ctx.view(btn_style);
            let btn_lbl_id: NodeId = ctx.text("Increment".to_string(), btn_txt_style);
            ctx.append(btn_id, btn_lbl_id);
            ctx.append(root_id, route_text_id);
            ctx.append(root_id, count_text_id);
            ctx.append(root_id, btn_id);
            rt_cell_mount.set(route_text_id);
            ct_cell_mount.set(count_text_id);
            let scene_handle: SceneHandle = ctx.get_scene().clone();
            ctx.on_click(btn_id, move |_: &Event| {
                let next_clicks: u32 = clicks_mount.get().saturating_add(1);
                clicks_mount.set(next_clicks);
                if let Ok(mut guard) = route_mount.try_borrow_mut() {
                    *guard = "/dashboard".to_string();
                }
                scene_handle.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_text(route_text_id, "Route: /dashboard".to_string());
                        tree.set_text(count_text_id, format!("Count: {next_clicks}"));
                    },
                    (),
                );
            });
            root_id
        });
        let _: FrameStats = app.step_frame().unwrap();
        Self {
            app,
            wid,
            route,
            clicks,
            route_text_id: route_text_cell.get(),
            count_text_id: count_text_cell.get(),
            dirty: true,
        }
    }

    fn handle_event(&mut self, event: GuestHostEvent) {
        match event {
            GuestHostEvent::Window(win_ev) => {
                let mapped: WindowEvent = match win_ev {
                    WindowEvent::PointerMove(_, pe) => WindowEvent::PointerMove(self.wid, pe),
                    WindowEvent::PointerDown(_, pe) => WindowEvent::PointerDown(self.wid, pe),
                    WindowEvent::PointerUp(_, pe) => WindowEvent::PointerUp(self.wid, pe),
                    WindowEvent::Resized(_, w, h, s) => WindowEvent::Resized(self.wid, w, h, s),
                    other => other,
                };
                self.app.dispatch_window_event(mapped);
                self.dirty = true;
            }
            GuestHostEvent::System(sys_ev) => {
                self.app.dispatch_system_event(sys_ev);
                self.dirty = true;
            }
            _ => {}
        }
    }

    fn tick(&mut self, _dt_secs: f32, _now_ms: f64) -> GuestTickOutcome {
        let flags: u32 = if self.dirty {
            GUEST_TICK_FLAG_NEEDS_RENDER
        } else {
            0
        };
        GuestTickOutcome::new(0, flags)
    }

    fn render(
        &mut self,
        width: f32,
        height: f32,
        scale_factor: f32,
        out: &mut DisplayList,
    ) -> bool {
        if !self.dirty {
            return false;
        }
        let _: FrameStats = self.app.step_frame().unwrap();
        let produced: &DisplayList = self.app.get_renderer().get_display_list();
        out.reset(Size::new(width, height), scale_factor);
        out.extend_commands(produced.get_commands().as_slice());
        self.dirty = false;
        true
    }

    fn snapshot_state(&self) -> GuestSwapEnvelope {
        let route_val: String = self.route.borrow().clone();
        let payload: Vec<u8> = format!("{}|{}", route_val, self.clicks.get()).into_bytes();
        GuestSwapEnvelope::new(1, "0.75.0".to_string(), payload, Vec::new())
    }

    fn restore_state(&mut self, envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError> {
        let raw: &str =
            from_utf8(envelope.get_state_bytes()).map_err(|_| GuestAbiError::InvalidUtf8)?;
        let Some((route_str, clicks_str)) = raw.split_once('|') else {
            return Err(GuestAbiError::InvalidJson("missing delimiter".to_string()));
        };
        let parsed_clicks: u32 = clicks_str
            .parse::<u32>()
            .map_err(|_| GuestAbiError::InvalidJson("invalid clicks".to_string()))?;
        *self.route.borrow_mut() = route_str.to_string();
        self.clicks.set(parsed_clicks);
        let rt_id: NodeId = self.route_text_id;
        let ct_id: NodeId = self.count_text_id;
        self.app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_text(rt_id, format!("Route: {route_str}"));
                tree.set_text(ct_id, format!("Count: {parsed_clicks}"));
            },
            (),
        );
        self.dirty = true;
        Ok(())
    }
}

impl GuestApp for ReentrantMeasureGuest {
    fn init(_init: GuestHostInit) -> Self {
        let style: TextStyle = TextStyle::default();
        let _: Size = GuestSdkHost::host_measure_text("init-probe", &style, 0.0);
        Self { measured_calls: 1 }
    }

    fn handle_event(&mut self, _event: GuestHostEvent) {
        let style: TextStyle = TextStyle::default();
        let _: Size = GuestSdkHost::host_measure_text("event-probe", &style, 0.0);
        let ptr: i32 = GuestSdkHost::alloc(16, 4);
        GuestSdkHost::dealloc(ptr, 16, 4);
        self.measured_calls = self.measured_calls.saturating_add(1);
    }

    fn tick(&mut self, _dt_secs: f32, _now_ms: f64) -> GuestTickOutcome {
        let style: TextStyle = TextStyle::default();
        let _: Size = GuestSdkHost::host_measure_text("tick-probe", &style, 0.0);
        self.measured_calls = self.measured_calls.saturating_add(1);
        GuestTickOutcome::new(1, 0)
    }

    fn render(&mut self, width: f32, height: f32, _scale: f32, out: &mut DisplayList) -> bool {
        let style: TextStyle = TextStyle::default();
        let sz: Size = GuestSdkHost::host_measure_text("render-probe", &style, width);
        let ptr: i32 = GuestSdkHost::alloc(32, 8);
        GuestSdkHost::dealloc(ptr, 32, 8);
        self.measured_calls = self.measured_calls.saturating_add(1);
        out.push(DrawCommand::Clear(Color::new(255, 255, 255, 255)));
        out.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                0.0,
                0.0,
                sz.get_width().min(width),
                sz.get_height().min(height),
            ),
            color: Color::new(16, 24, 40, 255),
            radius: CornerRadius::default(),
            border: Border::default(),
        });
        true
    }

    fn snapshot_state(&self) -> GuestSwapEnvelope {
        let style: TextStyle = TextStyle::default();
        let _: Size = GuestSdkHost::host_measure_text("snap-probe", &style, 0.0);
        GuestSwapEnvelope::new(
            1,
            "0.75.3".to_string(),
            self.measured_calls.to_le_bytes().to_vec(),
            Vec::new(),
        )
    }

    fn restore_state(&mut self, envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError> {
        let style: TextStyle = TextStyle::default();
        let _: Size = GuestSdkHost::host_measure_text("restore-probe", &style, 0.0);
        let bytes: &[u8] = envelope.get_state_bytes();
        if bytes.len() >= 4 {
            self.measured_calls = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        Ok(())
    }
}
