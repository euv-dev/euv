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
