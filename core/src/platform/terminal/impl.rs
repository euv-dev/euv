use super::*;

/// Default cell metrics (`80x24`, `8x16` logical pixels per cell).
impl Default for TerminalCellMetrics {
    /// Creates standard 80x24 terminal cell metrics.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `TerminalCellMetrics`.
    fn default() -> Self {
        Self::new(
            TERMINAL_DEFAULT_COLS,
            TERMINAL_DEFAULT_ROWS,
            TERMINAL_DEFAULT_CELL_WIDTH,
            TERMINAL_DEFAULT_CELL_HEIGHT,
        )
    }
}

/// Logical geometry conversion helpers for `TerminalCellMetrics`.
impl TerminalCellMetrics {
    /// Computes equivalent logical viewport width in pixels (`cols * cell_width_px`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell metrics reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Logical viewport width in pixels (`>= 1`).
    #[must_use]
    pub fn logical_width(&self) -> u32 {
        let width_val: f32 = f32::from(self.get_cols().max(1)) * self.get_cell_width_px().max(1.0);
        width_val.round().max(1.0) as u32
    }

    /// Computes equivalent logical viewport height in pixels (`rows * cell_height_px`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cell metrics reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Logical viewport height in pixels (`>= 1`).
    #[must_use]
    pub fn logical_height(&self) -> u32 {
        let height_val: f32 =
            f32::from(self.get_rows().max(1)) * self.get_cell_height_px().max(1.0);
        height_val.round().max(1.0) as u32
    }
}

/// Host mode resolution helpers for `TerminalTtyProbe`.
impl TerminalTtyProbe {
    /// Resolves `TerminalHostMode::Auto` into a concrete `InteractiveTui` or `StaticCli` mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TTY probe reference.
    /// - `TerminalHostMode` - Requested operating mode.
    ///
    /// # Returns
    ///
    /// - `TerminalHostMode` - Concrete `InteractiveTui` or `StaticCli` mode.
    #[must_use]
    pub fn resolve_mode(&self, requested: TerminalHostMode) -> TerminalHostMode {
        match requested {
            TerminalHostMode::Auto => {
                if self.get_stdin_is_tty() && self.get_stdout_is_tty() {
                    TerminalHostMode::InteractiveTui
                } else {
                    TerminalHostMode::StaticCli
                }
            }
            explicit => explicit,
        }
    }

    /// Returns whether ANSI color escapes should be emitted in static/pipe CLI mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TTY probe reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` only when stdout is a TTY, `NO_COLOR` is unset, and color depth is non-none.
    #[must_use]
    pub fn allows_ansi(&self) -> bool {
        self.get_stdout_is_tty()
            && !self.get_no_color()
            && self.get_color() != TerminalColorCapability::None
    }
}

/// RAII terminal mode entry and idempotent restoration methods for `TerminalRawGuard`.
impl TerminalRawGuard {
    /// Enters live OS terminal raw mode (Unix termios / Windows VT console), installs `SIGWINCH`, and emits enter sequences.
    ///
    /// # Arguments
    ///
    /// - `bool` - Enter alternate screen buffer.
    /// - `bool` - Enable SGR 1006 mouse tracking.
    /// - `bool` - Enable bracketed paste mode.
    /// - `bool` - Hide terminal cursor.
    ///
    /// # Returns
    ///
    /// - `Self` - Active RAII guard restoring terminal state on drop.
    #[must_use]
    pub fn enter_live(
        alt_screen: bool,
        mouse_enabled: bool,
        paste_enabled: bool,
        cursor_hidden: bool,
    ) -> Self {
        terminal_install_sigwinch_handler();
        #[cfg(unix)]
        let saved_termios: Option<UnixTermios> = terminal_unix_enter_raw_mode();
        #[cfg(unix)]
        let os_raw_active: bool = saved_termios.is_some();
        #[cfg(target_os = "windows")]
        let saved_win_modes: Option<(u32, u32)> = terminal_win32_enter_vt_mode();
        #[cfg(target_os = "windows")]
        let os_raw_active: bool = saved_win_modes.is_some();
        #[cfg(not(any(unix, target_os = "windows")))]
        let os_raw_active: bool = false;
        let guard: Self = Self {
            os_raw_active,
            alt_screen,
            mouse_enabled,
            paste_enabled,
            cursor_hidden,
            restored: false,
            write_to_stdout: os_raw_active,
            #[cfg(unix)]
            saved_termios,
            #[cfg(target_os = "windows")]
            saved_win_modes,
            sink: None,
        };
        if os_raw_active {
            set_terminal_panic_restore_enabled(true);
        }
        guard.emit_enter_sequences();
        guard
    }

    /// Creates a deterministic captured RAII guard writing enter/restore sequences into `sink` without mutating host TTY state.
    ///
    /// # Arguments
    ///
    /// - `bool` - Emit alternate screen enter/leave sequences.
    /// - `bool` - Emit mouse enable/disable sequences.
    /// - `bool` - Emit bracketed paste enable/disable sequences.
    /// - `bool` - Emit cursor hide/show sequences.
    /// - `Option<Rc<RefCell<String>>>` - Optional capture sink recording emitted ANSI sequences.
    ///
    /// # Returns
    ///
    /// - `Self` - Captured RAII terminal guard.
    #[must_use]
    pub fn enter_captured(
        alt_screen: bool,
        mouse_enabled: bool,
        paste_enabled: bool,
        cursor_hidden: bool,
        sink: Option<Rc<RefCell<String>>>,
    ) -> Self {
        let guard: Self = Self {
            os_raw_active: false,
            alt_screen,
            mouse_enabled,
            paste_enabled,
            cursor_hidden,
            restored: false,
            write_to_stdout: false,
            #[cfg(unix)]
            saved_termios: None,
            #[cfg(target_os = "windows")]
            saved_win_modes: None,
            sink,
        };
        guard.emit_enter_sequences();
        guard
    }

    /// Writes `seq` to the configured capture sink and/or OS `stdout`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guard reference.
    /// - `&str` - ANSI escape sequence slice.
    fn write_seq(&self, seq: &str) {
        let Self { sink, .. } = self;
        if let Some(buf) = sink
            && let Ok(mut guard) = buf.try_borrow_mut()
        {
            guard.push_str(seq);
        }
        if self.get_write_to_stdout() {
            let _: Result<bool, PlatformError> =
                terminal_write_os_stream(TerminalStreamKind::Stdout, seq.as_bytes());
        }
    }

    /// Emits all enabled terminal initialization escape sequences.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guard reference.
    fn emit_enter_sequences(&self) {
        if self.get_alt_screen() {
            self.write_seq(TERMINAL_SEQ_ENTER_ALT_SCREEN);
        }
        if self.get_cursor_hidden() {
            self.write_seq(TERMINAL_SEQ_HIDE_CURSOR);
        }
        if self.get_mouse_enabled() {
            self.write_seq(TERMINAL_SEQ_ENABLE_MOUSE);
        }
        if self.get_paste_enabled() {
            self.write_seq(TERMINAL_SEQ_ENABLE_PASTE);
        }
    }

    /// Idempotently restores terminal raw mode, SGR attributes, mouse/paste tracking, cursor visibility, and primary screen.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard reference.
    pub fn restore(&mut self) {
        if self.get_restored() {
            return;
        }
        self.set_restored(true);
        self.write_seq(TERMINAL_SEQ_RESET_SGR);
        if self.get_paste_enabled() {
            self.write_seq(TERMINAL_SEQ_DISABLE_PASTE);
        }
        if self.get_mouse_enabled() {
            self.write_seq(TERMINAL_SEQ_DISABLE_MOUSE);
        }
        if self.get_cursor_hidden() {
            self.write_seq(TERMINAL_SEQ_SHOW_CURSOR);
        }
        if self.get_alt_screen() {
            self.write_seq(TERMINAL_SEQ_LEAVE_ALT_SCREEN);
        }
        #[cfg(unix)]
        {
            let Self { saved_termios, .. } = self;
            if let Some(orig) = saved_termios.take() {
                terminal_unix_restore_raw_mode(&orig);
            }
        }
        #[cfg(target_os = "windows")]
        {
            let Self {
                saved_win_modes, ..
            } = self;
            if let Some(orig) = saved_win_modes.take() {
                terminal_win32_restore_vt_mode(orig);
            }
        }
        self.set_os_raw_active(false);
        set_terminal_panic_restore_enabled(false);
    }
}

/// Guaranteed RAII terminal restoration on normal scope exit and panic unwind.
impl Drop for TerminalRawGuard {
    /// Restores terminal state unconditionally when `TerminalRawGuard` drops.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    fn drop(&mut self) {
        self.restore();
    }
}

/// Default `TerminalInputParser` using standard `8x16` cell metrics.
impl Default for TerminalInputParser {
    /// Creates an empty VT/xterm input parser.
    ///
    /// # Returns
    ///
    /// - `Self` - Default parser instance.
    fn default() -> Self {
        Self {
            pending: Vec::new(),
            in_paste: false,
            paste_buffer: String::new(),
            cell_width_px: TERMINAL_DEFAULT_CELL_WIDTH,
            cell_height_px: TERMINAL_DEFAULT_CELL_HEIGHT,
        }
    }
}

/// VT/xterm keyboard, mouse, and bracketed-paste stream decoding for `TerminalInputParser`.
impl TerminalInputParser {
    /// Parses incoming raw terminal bytes `bytes` into ordered EUV `WindowEvent`s, buffering incomplete sequences across chunks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable parser state.
    /// - `WindowId` - Target window identifier.
    /// - `&[u8]` - Newly received raw terminal input bytes.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Decoded keyboard, text, mouse, scroll, and terminate events.
    pub fn feed(&mut self, wid: WindowId, bytes: &[u8]) -> Vec<WindowEvent> {
        let mut events: Vec<WindowEvent> = Vec::new();
        let mut buf: Vec<u8> = take(self.get_mut_pending());
        buf.extend_from_slice(bytes);
        let mut idx: usize = 0;
        let len: usize = buf.len();
        while idx < len {
            if self.get_in_paste() {
                let slice: &[u8] = &buf[idx..];
                if let Some(end_off) = terminal_find_bytes(slice, PASTE_END_BYTES) {
                    if let Ok(chunk) = from_utf8(&slice[..end_off]) {
                        self.get_mut_paste_buffer().push_str(chunk);
                    }
                    let pasted: String = take(self.get_mut_paste_buffer());
                    self.set_in_paste(false);
                    if !pasted.is_empty() {
                        events.push(WindowEvent::TextInput(wid, pasted));
                    }
                    idx += end_off + PASTE_END_BYTES.len();
                    continue;
                }
                let keep_tail: usize = PASTE_END_BYTES.len().saturating_sub(1);
                if slice.len() > keep_tail {
                    let flush_len: usize = slice.len() - keep_tail;
                    if let Ok(chunk) = from_utf8(&slice[..flush_len]) {
                        self.get_mut_paste_buffer().push_str(chunk);
                        idx += flush_len;
                    }
                }
                self.set_pending(buf[idx..].to_vec());
                return events;
            }
            let blue_val: u8 = buf[idx];
            if blue_val == 0x1B {
                if idx + 1 >= len {
                    events.push(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
                    ));
                    idx += 1;
                    continue;
                }
                let next: u8 = buf[idx + 1];
                if next == VT_BYTE_LBRACKET {
                    if buf[idx..].starts_with(PASTE_START_BYTES) {
                        self.set_in_paste(true);
                        self.get_mut_paste_buffer().clear();
                        idx += PASTE_START_BYTES.len();
                        continue;
                    }
                    let mut end_idx: Option<usize> = None;
                    let mut scan: usize = idx + 2;
                    while scan < len {
                        let ch: u8 = buf[scan];
                        if (0x40..=0x7E).contains(&ch) {
                            end_idx = Some(scan);
                            break;
                        }
                        scan += 1;
                    }
                    let Some(fin) = end_idx else {
                        self.set_pending(buf[idx..].to_vec());
                        return events;
                    };
                    let body: &[u8] = &buf[(idx + 2)..fin];
                    let final_byte: u8 = buf[fin];
                    self.decode_csi(wid, body, final_byte, &mut events);
                    idx = fin + 1;
                    continue;
                }
                if next == VT_BYTE_SS3_O {
                    if idx + 2 >= len {
                        self.set_pending(buf[idx..].to_vec());
                        return events;
                    }
                    let ss3_code: KeyCode = match buf[idx + 2] {
                        VT_BYTE_UP => KeyCode::ArrowUp,
                        VT_BYTE_DOWN => KeyCode::ArrowDown,
                        VT_BYTE_RIGHT => KeyCode::ArrowRight,
                        VT_BYTE_LEFT => KeyCode::ArrowLeft,
                        VT_BYTE_HOME => KeyCode::Home,
                        VT_BYTE_END => KeyCode::End,
                        _ => KeyCode::Unknown,
                    };
                    if ss3_code != KeyCode::Unknown {
                        events.push(WindowEvent::KeyDown(
                            wid,
                            KeyEvent::new(ss3_code, Modifiers::default(), false),
                        ));
                    }
                    idx += 3;
                    continue;
                }
                if (0x20..=0x7E).contains(&next) {
                    let alt_mods: Modifiers = Modifiers::new(false, false, true, false);
                    events.push(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Character(next as char), alt_mods, false),
                    ));
                    idx += 2;
                    continue;
                }
                events.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
                ));
                idx += 1;
                continue;
            }
            if blue_val == 0x03 {
                let ctrl: Modifiers = Modifiers::new(false, true, false, false);
                events.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Character('c'), ctrl, false),
                ));
                events.push(WindowEvent::CloseRequested(wid));
                events.push(WindowEvent::System(SystemEvent::Terminate));
                idx += 1;
                continue;
            }
            if blue_val == 0x0D || blue_val == 0x0A {
                events.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Enter, Modifiers::default(), false),
                ));
                idx += 1;
                continue;
            }
            if blue_val == 0x09 {
                events.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Tab, Modifiers::default(), false),
                ));
                idx += 1;
                continue;
            }
            if blue_val == 0x7F || blue_val == 0x08 {
                events.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
                ));
                idx += 1;
                continue;
            }
            if (0x01..=0x1A).contains(&blue_val) {
                let ch: char = (blue_val + VT_BYTE_LOWER_A - 1) as char;
                let ctrl: Modifiers = Modifiers::new(false, true, false, false);
                events.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(KeyCode::Character(ch), ctrl, false),
                ));
                idx += 1;
                continue;
            }
            let seq_len: usize = if blue_val < 0x80 {
                1
            } else if (blue_val & 0xE0) == 0xC0 {
                2
            } else if (blue_val & 0xF0) == 0xE0 {
                3
            } else if (blue_val & 0xF8) == 0xF0 {
                4
            } else {
                idx += 1;
                continue;
            };
            if idx + seq_len > len {
                self.set_pending(buf[idx..].to_vec());
                return events;
            }
            if let Ok(text) = from_utf8(&buf[idx..(idx + seq_len)])
                && let Some(ch) = text.chars().next()
            {
                let code: KeyCode = if ch == ' ' {
                    KeyCode::Space
                } else {
                    KeyCode::Character(ch)
                };
                events.push(WindowEvent::KeyDown(
                    wid,
                    KeyEvent::new(code, Modifiers::default(), false),
                ));
                events.push(WindowEvent::TextInput(wid, text.to_string()));
            }
            idx += seq_len;
        }
        events
    }

    /// Decodes a complete CSI escape sequence (`ESC [` `body` `final_byte`) into `WindowEvent`s.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    /// - `WindowId` - Target window identifier.
    /// - `&[u8]` - CSI parameter bytes between `[` and the final byte.
    /// - `u8` - Final CSI command byte (`0x40..=0x7E`).
    /// - `&mut Vec<WindowEvent>` - Output event queue.
    fn decode_csi(&self, wid: WindowId, body: &[u8], final_byte: u8, out: &mut Vec<WindowEvent>) {
        if body.first() == Some(&VT_BYTE_SGR_PREFIX)
            && (final_byte == VT_BYTE_SGR_PRESS || final_byte == VT_BYTE_SGR_RELEASE)
        {
            if let Ok(params) = from_utf8(&body[1..])
                && let Some(mouse_ev) = terminal_parse_sgr_mouse(
                    wid,
                    params,
                    final_byte == VT_BYTE_SGR_PRESS,
                    self.get_cell_width_px(),
                    self.get_cell_height_px(),
                )
            {
                out.push(mouse_ev);
            }
            return;
        }
        let body_str: &str = from_utf8(body).unwrap_or("");
        let mut nums: StackBuf<u32, 4> = StackBuf::new();
        for seg in body_str.split(';') {
            if let Ok(val) = seg.parse::<u32>() {
                let _: Result<(), u32> = nums.try_push(val);
            }
        }
        let num_slice: &[u32] = nums.as_slice();
        let mods: Modifiers = if num_slice.len() >= 2 {
            terminal_decode_csi_modifiers(num_slice[1])
        } else {
            Modifiers::default()
        };
        let (code, final_mods): (KeyCode, Modifiers) = match final_byte {
            VT_BYTE_UP => (KeyCode::ArrowUp, mods),
            VT_BYTE_DOWN => (KeyCode::ArrowDown, mods),
            VT_BYTE_RIGHT => (KeyCode::ArrowRight, mods),
            VT_BYTE_LEFT => (KeyCode::ArrowLeft, mods),
            VT_BYTE_HOME => (KeyCode::Home, mods),
            VT_BYTE_END => (KeyCode::End, mods),
            VT_BYTE_BACKTAB => (
                KeyCode::Tab,
                Modifiers::new(true, mods.get_ctrl(), mods.get_alt(), mods.get_meta()),
            ),
            VT_BYTE_TILDE => match num_slice.first().copied().unwrap_or(0) {
                1 | 7 => (KeyCode::Home, mods),
                3 => (KeyCode::Delete, mods),
                4 | 8 => (KeyCode::End, mods),
                5 => (KeyCode::PageUp, mods),
                6 => (KeyCode::PageDown, mods),
                _ => (KeyCode::Unknown, mods),
            },
            _ => (KeyCode::Unknown, mods),
        };
        if code != KeyCode::Unknown {
            out.push(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(code, final_mods, false),
            ));
        }
    }
}

/// Default `TerminalPlatform` auto-probing the host process TTY state.
impl Default for TerminalPlatform {
    /// Creates a `TerminalPlatform` in `TerminalHostMode::Auto`.
    ///
    /// # Returns
    ///
    /// - `Self` - Auto-configured terminal host backend.
    fn default() -> Self {
        Self::with_mode(TerminalHostMode::Auto)
    }
}

/// Mode builders, PTY input injection, resize sync, and CLI stdout/stderr helpers for `TerminalPlatform`.
impl TerminalPlatform {
    /// Creates a `TerminalPlatform` configured for `mode` using a live host TTY probe.
    ///
    /// # Arguments
    ///
    /// - `TerminalHostMode` - Desired host operating mode (`Auto`, `InteractiveTui`, or `StaticCli`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized terminal platform backend.
    #[must_use]
    pub fn with_mode(mode: TerminalHostMode) -> Self {
        let probe: TerminalTtyProbe = terminal_probe_tty();
        Self::from_probe(mode, probe)
    }

    /// Creates a `TerminalPlatform` explicitly in interactive PTY TUI mode with custom `(cols, rows)`.
    ///
    /// # Arguments
    ///
    /// - `u16` - Terminal width in character columns.
    /// - `u16` - Terminal height in character rows.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive TUI platform backend.
    #[must_use]
    pub fn interactive(cols: u16, rows: u16) -> Self {
        let probe: TerminalTtyProbe = TerminalTtyProbe::new(
            true,
            true,
            true,
            TerminalColorCapability::TrueColor,
            false,
            cols.max(1),
            rows.max(1),
        );
        Self::from_probe(TerminalHostMode::InteractiveTui, probe)
    }

    /// Creates a `TerminalPlatform` explicitly in non-interactive static/pipe CLI mode.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether standard output is attached to a TTY (`false` when piped).
    /// - `bool` - Whether `NO_COLOR` override is active.
    ///
    /// # Returns
    ///
    /// - `Self` - Static/pipe CLI platform backend.
    #[must_use]
    pub fn static_cli(stdout_is_tty: bool, no_color: bool) -> Self {
        let color: TerminalColorCapability = if stdout_is_tty && !no_color {
            TerminalColorCapability::Ansi256
        } else {
            TerminalColorCapability::None
        };
        let probe: TerminalTtyProbe = TerminalTtyProbe::new(
            false,
            stdout_is_tty,
            false,
            color,
            no_color,
            TERMINAL_DEFAULT_COLS,
            TERMINAL_DEFAULT_ROWS,
        );
        Self::from_probe(TerminalHostMode::StaticCli, probe)
    }

    /// Constructs a `TerminalPlatform` deterministically from a precomputed `TerminalTtyProbe`.
    ///
    /// # Arguments
    ///
    /// - `TerminalHostMode` - Requested mode.
    /// - `TerminalTtyProbe` - Precomputed TTY and color capability probe.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured terminal backend.
    #[must_use]
    pub fn from_probe(mode: TerminalHostMode, probe: TerminalTtyProbe) -> Self {
        let resolved: TerminalHostMode = probe.resolve_mode(mode);
        let metrics: TerminalCellMetrics = TerminalCellMetrics::new(
            probe.get_cols().max(1),
            probe.get_rows().max(1),
            TERMINAL_DEFAULT_CELL_WIDTH,
            TERMINAL_DEFAULT_CELL_HEIGHT,
        );
        let mut renderer: TerminalRenderer = TerminalRenderer::default();
        renderer.set_sync_output_mode(
            resolved == TerminalHostMode::InteractiveTui && probe.allows_ansi(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        let refresh_rate_hz: f32 = env::var(ENV_REFRESH_RATE_HZ)
            .ok()
            .and_then(|value_str: String| value_str.trim().parse::<f32>().ok())
            .filter(|hz_val: &f32| hz_val.is_finite() && *hz_val >= MIN_REFRESH_RATE_HZ)
            .unwrap_or(HIGH_REFRESH_DEFAULT_HZ);
        #[cfg(target_arch = "wasm32")]
        let refresh_rate_hz: f32 = HIGH_REFRESH_DEFAULT_HZ;
        Self {
            requested_mode: mode,
            resolved_mode: resolved,
            probe,
            metrics,
            next_id: 1,
            primary_window: None,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            parser: TerminalInputParser::default(),
            raw_guard: None,
            stdout_log: Vec::new(),
            stderr_log: Vec::new(),
            emit_os_streams: false,
            exit_code: 0,
            broken_pipe: false,
            clipboard: None,
            storage: HashMap::new(),
            route_stack: vec![TERMINAL_DEFAULT_ROUTE.to_string()],
            #[cfg(not(target_arch = "wasm32"))]
            theme: detect_terminal_system_theme(ThemeMode::Dark),
            #[cfg(target_arch = "wasm32")]
            theme: ThemeMode::Dark,
            pump_paused: false,
            #[cfg(not(target_arch = "wasm32"))]
            last_input_at: None,
            cli_batch_limit_bytes: TERMINAL_CLI_DEFAULT_BATCH_LIMIT,
            renderer,
            capture_last_frame: false,
            wait_calls: 0,
            stdout_flush_calls: 0,
            last_telemetry: TerminalNonGpuTelemetry {
                mode: if resolved == TerminalHostMode::InteractiveTui {
                    TerminalRenderMode::InteractiveTui
                } else {
                    TerminalRenderMode::StaticPlainText
                },
                gpu_routing_opted_out: true,
                uses_screen_hz: false,
                input_to_output_ms: None,
                flush_latency_ms: 0.0,
                bytes_written: 0,
                total_bytes_written: 0,
                changed_cells: 0,
                unchanged_frame_skipped: false,
                backpressure_events: 0,
                batched_flush_count: 0,
            },
            refresh_rate_hz,
        }
    }

    /// Updates the terminal host display refresh rate without imposing any artificial upper ceiling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `f32` - Reported host hardware display refresh rate in Hertz.
    pub fn update_refresh_rate_hz(&mut self, hz: f32) {
        if !hz.is_finite() || hz < MIN_REFRESH_RATE_HZ {
            return;
        }
        self.set_refresh_rate_hz(hz);
        let rounded_hz: u32 = hz.round() as u32;
        for rec in self.get_mut_windows().values_mut() {
            rec.get_mut_state()
                .get_mut_display()
                .set_refresh_rate_hz(rounded_hz);
        }
    }

    /// Updates the active terminal appearance mode and enqueues `ThemeChanged` events when changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `bool` - `true` for dark terminal theme; `false` for light terminal theme.
    pub fn set_system_dark_mode(&mut self, is_dark: bool) {
        let next_mode: ThemeMode = if is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        if next_mode == self.get_theme() {
            return;
        }
        self.set_theme(next_mode);
        let window_ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for wid in &window_ids {
            if let Some(rec) = self.get_mut_windows().get_mut(wid) {
                rec.get_mut_state().set_system_theme(next_mode);
            }
            self.get_mut_pending_events()
                .push(WindowEvent::ThemeChanged(*wid, next_mode));
        }
        if window_ids.is_empty() {
            self.get_mut_pending_events()
                .push(WindowEvent::System(SystemEvent::ThemeChanged(next_mode)));
        }
    }

    /// Enters live interactive PTY raw mode and attaches the RAII restoration guard to this backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform backend.
    pub fn enter_live_tui_session(&mut self) {
        if self.get_resolved_mode() != TerminalHostMode::InteractiveTui {
            return;
        }
        let guard: TerminalRawGuard = TerminalRawGuard::enter_live(true, true, true, true);
        self.set_raw_guard(Some(guard));
    }

    /// Attaches a deterministic captured RAII guard for testing raw-mode entry and restore without touching real TTY handles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform backend.
    /// - `Rc<RefCell<String>>` - Sink capturing enter/exit ANSI sequences.
    pub fn enter_captured_tui_session(&mut self, sink: Rc<RefCell<String>>) {
        let guard: TerminalRawGuard =
            TerminalRawGuard::enter_captured(true, true, true, true, Some(sink));
        self.set_raw_guard(Some(guard));
    }

    /// Explicitly restores and releases the active RAII terminal raw-mode guard, if entered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform backend.
    pub fn leave_tui_session(&mut self) {
        let Self { raw_guard, .. } = self;
        if let Some(mut guard) = raw_guard.take() {
            guard.restore();
        }
    }

    /// Returns the primary terminal `WindowId` if one has been created.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Primary window handle.
    #[must_use]
    pub fn primary_window_id(&self) -> Option<WindowId> {
        let Self { primary_window, .. } = self;
        *primary_window
    }

    /// Feeds raw VT/xterm input bytes into the parser and enqueues all decoded `WindowEvent`s.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&[u8]` - Raw bytes read from PTY or injected by a test harness.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of `WindowEvent`s enqueued.
    pub fn push_raw_input(&mut self, bytes: &[u8]) -> usize {
        let wid: WindowId = self.primary_window_id().unwrap_or(WindowId::new(1));
        let decoded: Vec<WindowEvent> = self.get_mut_parser().feed(wid, bytes);
        let count: usize = decoded.len();
        #[cfg(not(target_arch = "wasm32"))]
        if count > 0 {
            let Self { last_input_at, .. } = self;
            *last_input_at = Some(Instant::now());
        }
        self.get_mut_pending_events().extend(decoded);
        count
    }

    /// Updates terminal `(cols, rows)` and emits matching `WindowEvent::Resized` and `SystemEvent::Resize` events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `u16` - New terminal column count.
    /// - `u16` - New terminal row count.
    pub fn handle_terminal_resize(&mut self, cols: u16, rows: u16) {
        let safe_cols: u16 = cols.max(1);
        let safe_rows: u16 = rows.max(1);
        let mut next_metrics: TerminalCellMetrics = self.get_metrics();
        next_metrics.set_cols(safe_cols).set_rows(safe_rows);
        self.set_metrics(next_metrics);
        let log_w: u32 = next_metrics.logical_width();
        let log_h: u32 = next_metrics.logical_height();
        let mut resized_ids: Vec<WindowId> = Vec::with_capacity(self.get_windows().len());
        for (&wid, rec) in self.get_mut_windows().iter_mut() {
            rec.set_metrics(next_metrics);
            rec.get_mut_config().set_width(log_w).set_height(log_h);
            rec.get_mut_state()
                .set_logical_width(log_w as f32)
                .set_logical_height(log_h as f32)
                .set_physical_width(log_w)
                .set_physical_height(log_h);
            resized_ids.push(wid);
        }
        for wid in resized_ids.into_iter() {
            self.get_mut_pending_events()
                .push(WindowEvent::Resized(wid, log_w, log_h, 1.0));
        }
        self.get_mut_pending_events()
            .push(WindowEvent::System(SystemEvent::Resize {
                width: log_w as f32,
                height: log_h as f32,
                scale_factor: 1.0,
            }));
    }

    /// Writes clean result text to the `stdout` channel, stripping or suppressing ANSI automatically when piped.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - UTF-8 output payload.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status (`Err` if pipe is broken).
    pub fn write_stdout(&mut self, text: &str) -> Result<(), PlatformError> {
        if self.get_broken_pipe() {
            return Err(PlatformError::SurfaceError(
                ERR_TERMINAL_BROKEN_PIPE.to_string(),
            ));
        }
        self.get_mut_stdout_log().extend_from_slice(text.as_bytes());
        if self.get_emit_os_streams() {
            let ok: bool = terminal_write_os_stream(TerminalStreamKind::Stdout, text.as_bytes())?;
            if !ok {
                self.set_broken_pipe(true);
                return Err(PlatformError::SurfaceError(
                    ERR_TERMINAL_BROKEN_PIPE.to_string(),
                ));
            }
        }
        Ok(())
    }

    /// Writes diagnostic or error text strictly to the `stderr` channel so `stdout` pipelines remain unpolluted.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - UTF-8 diagnostic payload.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status.
    pub fn write_stderr(&mut self, text: &str) -> Result<(), PlatformError> {
        self.get_mut_stderr_log().extend_from_slice(text.as_bytes());
        if self.get_emit_os_streams() {
            let _: bool = terminal_write_os_stream(TerminalStreamKind::Stderr, text.as_bytes())?;
        }
        Ok(())
    }

    /// Projects `tree` through the persistent double-buffered `TerminalRenderer` using DEC Mode 2026 differential cell-diffing and flushes changed bytes to `stdout` in a single buffered write (`0` bytes when unchanged).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `WindowId` - Target terminal window handle.
    /// - `&SceneTree` - Retained UI scene tree to present.
    ///
    /// # Returns
    ///
    /// - `Result<TerminalDiffStats, PlatformError>` - Cell-diff telemetry (`is_idle == true` and `output_bytes == 0` when unchanged).
    pub fn present_scene_tree(
        &mut self,
        id: WindowId,
        tree: &SceneTree,
    ) -> Result<TerminalDiffStats, PlatformError> {
        let mode: TerminalRenderMode = self.render_mode();
        if self.get_broken_pipe() {
            return Err(PlatformError::SurfaceError(
                ERR_TERMINAL_BROKEN_PIPE.to_string(),
            ));
        }
        let (cols, rows): (u16, u16) = self
            .get_windows()
            .get(&id)
            .map(|rec: &TerminalWindowRecord| {
                let metrics: TerminalCellMetrics = rec.get_metrics();
                (metrics.get_cols(), metrics.get_rows())
            })
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        #[cfg(not(target_arch = "wasm32"))]
        let flush_start: Instant = Instant::now();
        #[cfg(not(target_arch = "wasm32"))]
        let Self {
            windows,
            stdout_log,
            emit_os_streams,
            broken_pipe,
            last_input_at,
            renderer,
            stdout_flush_calls,
            last_telemetry,
            ..
        } = self;
        #[cfg(target_arch = "wasm32")]
        let Self {
            windows,
            stdout_log,
            emit_os_streams,
            broken_pipe,
            renderer,
            stdout_flush_calls,
            last_telemetry,
            ..
        } = self;
        let (payload, stats): (&str, TerminalDiffStats) =
            renderer.render_tree_borrowed(tree, cols, rows, mode);
        if stats.get_is_idle() || payload.is_empty() {
            let prev: TerminalNonGpuTelemetry = *last_telemetry;
            *last_telemetry = TerminalNonGpuTelemetry {
                mode,
                gpu_routing_opted_out: true,
                uses_screen_hz: false,
                input_to_output_ms: None,
                flush_latency_ms: 0.0,
                bytes_written: 0,
                total_bytes_written: prev.get_total_bytes_written(),
                changed_cells: 0,
                unchanged_frame_skipped: true,
                backpressure_events: prev.get_backpressure_events(),
                batched_flush_count: prev.get_batched_flush_count(),
            };
            return Ok(stats);
        }
        let payload_bytes: &[u8] = payload.as_bytes();
        let written_len: u64 = payload_bytes.len() as u64;
        let os_write_result: Result<bool, PlatformError> = if *emit_os_streams {
            terminal_write_os_stream(TerminalStreamKind::Stdout, payload_bytes)
        } else {
            Ok(true)
        };
        let payload_owned: Option<String> = if matches!(os_write_result, Ok(true)) {
            stdout_log.extend_from_slice(payload_bytes);
            Some(payload.to_string())
        } else {
            None
        };
        match os_write_result {
            Ok(true) => {}
            Ok(false) => {
                *broken_pipe = true;
                renderer.invalidate();
                let mut prev: TerminalNonGpuTelemetry = *last_telemetry;
                prev.set_mode(mode);
                prev.set_bytes_written(0);
                prev.set_backpressure_events(prev.get_backpressure_events().saturating_add(1));
                *last_telemetry = prev;
                return Err(PlatformError::SurfaceError(
                    ERR_TERMINAL_BROKEN_PIPE.to_string(),
                ));
            }
            Err(err) => {
                renderer.invalidate();
                let mut prev: TerminalNonGpuTelemetry = *last_telemetry;
                prev.set_mode(mode);
                prev.set_bytes_written(0);
                prev.set_backpressure_events(prev.get_backpressure_events().saturating_add(1));
                *last_telemetry = prev;
                return Err(err);
            }
        }
        if let Some(rec) = windows.get_mut(&id) {
            if let Some(out_text) = payload_owned {
                rec.set_last_output(out_text);
            }
            rec.set_present_count(rec.get_present_count().wrapping_add(1));
        }
        *stdout_flush_calls = stdout_flush_calls.saturating_add(1);
        #[cfg(not(target_arch = "wasm32"))]
        let flush_latency_ms: f64 = flush_start.elapsed().as_secs_f64() * 1000.0;
        #[cfg(target_arch = "wasm32")]
        let flush_latency_ms: f64 = 0.0;
        #[cfg(not(target_arch = "wasm32"))]
        let input_to_output_ms: Option<f64> = last_input_at
            .take()
            .map(|timestamp_val: Instant| timestamp_val.elapsed().as_secs_f64() * 1000.0);
        #[cfg(target_arch = "wasm32")]
        let input_to_output_ms: Option<f64> = None;
        let prev: TerminalNonGpuTelemetry = *last_telemetry;
        *last_telemetry = TerminalNonGpuTelemetry {
            mode,
            gpu_routing_opted_out: true,
            uses_screen_hz: false,
            input_to_output_ms,
            flush_latency_ms,
            bytes_written: written_len,
            total_bytes_written: prev.get_total_bytes_written().saturating_add(written_len),
            changed_cells: stats.get_changed_cells(),
            unchanged_frame_skipped: false,
            backpressure_events: prev.get_backpressure_events(),
            batched_flush_count: prev.get_batched_flush_count().saturating_add(1),
        };
        Ok(stats)
    }

    /// Records a terminal frame string (`TerminalRenderer` output) against `id` and writes it to `stdout`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `WindowId` - Target window handle.
    /// - `&str` - Rendered ANSI cell-diff or static plain-text output.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    pub fn present_terminal_output(
        &mut self,
        id: WindowId,
        output: &str,
    ) -> Result<(), PlatformError> {
        let rec: &mut TerminalWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        rec.set_last_output(output.to_string());
        rec.set_present_count(rec.get_present_count().wrapping_add(1));
        if !output.is_empty() {
            self.write_stdout(output)?;
        }
        Ok(())
    }

    /// Returns captured standard output decoded as UTF-8.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `String` - Captured `stdout` text.
    #[must_use]
    pub fn stdout_text(&self) -> String {
        String::from_utf8_lossy(self.get_stdout_log().as_slice()).into_owned()
    }

    /// Returns captured standard error diagnostics decoded as UTF-8.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `String` - Captured `stderr` text.
    #[must_use]
    pub fn stderr_text(&self) -> String {
        String::from_utf8_lossy(self.get_stderr_log().as_slice()).into_owned()
    }

    /// Marks the session as exiting with `code` and enqueues `SystemEvent::Terminate`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `i32` - Process exit code to propagate.
    pub fn request_exit_with_code(&mut self, code: i32) {
        self.set_exit_code(code);
        self.leave_tui_session();
        if let Some(wid) = self.primary_window_id() {
            self.get_mut_pending_events()
                .push(WindowEvent::CloseRequested(wid));
        }
        self.get_mut_pending_events()
            .push(WindowEvent::System(SystemEvent::Terminate));
    }

    /// Resolves the active `TerminalRenderMode` matching this host's resolved mode and TTY probe.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `TerminalRenderMode` - `InteractiveTui` for live PTY sessions, `StaticPlainText` for piped/static CLI.
    #[must_use]
    pub fn render_mode(&self) -> TerminalRenderMode {
        if self.get_resolved_mode() == TerminalHostMode::InteractiveTui {
            TerminalRenderMode::InteractiveTui
        } else {
            TerminalRenderMode::StaticPlainText
        }
    }
}

/// `WindowController` implementation for `TerminalPlatform`.
impl WindowController for TerminalPlatform {
    /// Applies a `WindowCommand` against the terminal window record.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut TerminalWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let rec: &mut TerminalWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let cw: f32 = rec.get_metrics().get_cell_width_px().max(1.0);
                let ch: f32 = rec.get_metrics().get_cell_height_px().max(1.0);
                let cols: u16 = ((width.max(1) as f32) / cw).round().clamp(1.0, 1000.0) as u16;
                let rows: u16 = ((height.max(1) as f32) / ch).round().clamp(1.0, 1000.0) as u16;
                self.handle_terminal_resize(cols, rows);
                Ok(())
            }
            WindowCommand::RequestRedraw(id) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.get_mut_pending_events()
                    .push(WindowEvent::RedrawRequested(id));
                Ok(())
            }
            WindowCommand::Close(id) => {
                if self.get_mut_windows().remove(&id).is_none() {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.leave_tui_session();
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetFullscreen(id, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetCursor(id, _)
            | WindowCommand::SetPointerLock(id, _)
            | WindowCommand::SetIme(id, _, _)
            | WindowCommand::SetStatusBarStyle(id, _)
            | WindowCommand::SetRenderMode(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for `TerminalPlatform`.
impl PlatformBackend for TerminalPlatform {
    /// Returns `PlatformKind::Terminal` in interactive TUI mode or `PlatformKind::TerminalCli` in static/pipe CLI mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - Concrete terminal platform kind.
    fn kind(&self) -> PlatformKind {
        if self.get_resolved_mode() == TerminalHostMode::InteractiveTui {
            PlatformKind::Terminal
        } else {
            PlatformKind::TerminalCli
        }
    }

    /// Returns normalized capabilities for this terminal mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Terminal capabilities.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(self.kind())
    }

    /// Allocates a terminal viewport window mapped to the current `(cols, rows)` cell metrics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&WindowConfig` - Declarative window configuration.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Created terminal window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let metrics: TerminalCellMetrics = self.get_metrics();
        let mut adjusted: WindowConfig = config.clone();
        adjusted.set_size(metrics.logical_width(), metrics.logical_height());
        let mut state: WindowState = WindowState::from_config(id, &adjusted, 1.0);
        state.set_system_theme(self.get_theme());
        state
            .get_mut_display()
            .set_refresh_rate_hz(self.get_refresh_rate_hz().round() as u32);
        let record: TerminalWindowRecord = TerminalWindowRecord {
            config: adjusted,
            state,
            metrics,
            present_count: 0,
            last_output: String::new(),
            last_frame: Framebuffer::allocate(1, 1),
        };
        self.get_mut_windows().insert(id, record);
        if self.primary_window_id().is_none() {
            self.set_primary_window(Some(id));
        }
        Ok(state)
    }

    /// Queries live `WindowState` for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Window state if alive.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(TerminalWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::TerminalPty` describing the attached PTY/console fd.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Terminal PTY raw handle.
    fn raw_window_handle(&self, _id: WindowId) -> RawWindowHandle {
        RawWindowHandle::TerminalPty {
            fd: UNIX_STDOUT_FD,
            is_tty: self.get_probe().get_stdout_is_tty(),
        }
    }

    /// Polls pending `SIGWINCH` resizes, non-blocking live PTY bytes (when active), and drains queued `WindowEvent`s.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        if self.get_resolved_mode() == TerminalHostMode::InteractiveTui {
            if terminal_take_sigwinch_resized() {
                let (cols, rows): (u16, u16) = terminal_query_pty_size();
                self.handle_terminal_resize(cols, rows);
            }
            let live_raw: bool = {
                let Self { raw_guard, .. } = self;
                raw_guard
                    .as_ref()
                    .is_some_and(TerminalRawGuard::get_os_raw_active)
            };
            if live_raw {
                let bytes: Vec<u8> = terminal_read_pty_bytes(0);
                if !bytes.is_empty() {
                    let _: usize = self.push_raw_input(&bytes);
                }
            }
        }
        drain_events_preserving_capacity(self.get_mut_pending_events())
    }

    /// Blocks in kernel `poll(stdin_fd, sigwinch_pipe)` at `0%` idle CPU until PTY input or `SIGWINCH` arrives, then drains events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered pending events upon wake.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        let next_calls: u64 = self.get_wait_calls().saturating_add(1);
        self.set_wait_calls(next_calls);
        if self.get_pending_events().is_empty()
            && self.get_resolved_mode() == TerminalHostMode::InteractiveTui
        {
            let live_raw: bool = {
                let Self { raw_guard, .. } = self;
                raw_guard
                    .as_ref()
                    .is_some_and(TerminalRawGuard::get_os_raw_active)
            };
            if live_raw && terminal_fd_is_tty(UNIX_STDIN_FD) {
                let _: bool = terminal_wait_pty_event(TERMINAL_POLL_INFINITE);
            }
        }
        self.poll_events()
    }

    /// Blocks in kernel `poll(stdin_fd, sigwinch_pipe)` until PTY input, `SIGWINCH`, or `timeout_ms` elapses, then drains events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `u32` - Maximum wait duration in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered pending events upon wake (empty on timeout).
    fn wait_for_events_timeout(&mut self, timeout_ms: u32) -> Vec<WindowEvent> {
        let next_calls: u64 = self.get_wait_calls().saturating_add(1);
        self.set_wait_calls(next_calls);
        if self.get_pending_events().is_empty()
            && self.get_resolved_mode() == TerminalHostMode::InteractiveTui
        {
            let live_raw: bool = {
                let Self { raw_guard, .. } = self;
                raw_guard
                    .as_ref()
                    .is_some_and(TerminalRawGuard::get_os_raw_active)
            };
            if live_raw && terminal_fd_is_tty(UNIX_STDIN_FD) {
                let clamped_ms: i32 = timeout_ms.min(i32::MAX as u32) as i32;
                let _: bool = terminal_wait_pty_event(clamped_ms);
            }
        }
        self.poll_events()
    }

    /// Updates frame pump pause state for suspend/background freeze.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `bool` - `true` to pause frame pumping.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the terminal frame pump is paused.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Pause status.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Records a graphical framebuffer presentation without cloning RGBA pixel buffers unless `capture_last_frame` is explicitly enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `WindowId` - Target window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    fn present_framebuffer(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
    ) -> Result<(), PlatformError> {
        let capture: bool = self.get_capture_last_frame();
        let rec: &mut TerminalWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if capture {
            rec.set_last_frame(framebuffer.clone());
        }
        rec.set_present_count(rec.get_present_count().wrapping_add(1));
        Ok(())
    }

    /// Reads the terminal clipboard cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Cached clipboard string.
    fn read_clipboard(&self) -> Option<String> {
        let Self { clipboard, .. } = self;
        clipboard.clone()
    }

    /// Stores `text` into the terminal clipboard buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - Clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Always succeeds.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard(Some(text.to_string()));
        Ok(())
    }

    /// Synchronizes the compiled accessibility tree JSON snapshot to the terminal assistive bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Terminal platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental accessibility diff.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, _diff: &A11yTreeDiff) {
        let payload: String = tree.to_bridge_json(PlatformKind::Terminal);
        let _: bool = dispatch_native_action(NATIVE_ACTION_A11Y_TREE, "", &payload);
    }

    /// Dispatches a terminal accessibility announcement.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Terminal platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_A11Y_ANNOUNCE,
            announcement.get_politeness().as_str(),
            announcement.get_message(),
        );
    }

    /// Returns the terminal theme hint.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active terminal theme mode.
    fn system_theme(&self) -> ThemeMode {
        self.get_theme()
    }

    /// Returns a persistent terminal preference storage handle (`disk_json` for live OS sessions, else in-memory sandbox mirror).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        #[cfg(not(target_arch = "wasm32"))]
        if self.get_emit_os_streams() || env::var(ENV_EUV_PREFS_PATH).is_ok() {
            return PlatformStorageHandle::disk_json();
        }
        PlatformStorageHandle::from_shared_map(Arc::new(RwLock::new(self.get_storage().clone())))
    }

    /// Reads a key from terminal session storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn read_persisted_value(&self, key: &str) -> Option<String> {
        self.storage_get(key)
    }

    /// Persists a key-value pair into terminal session storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn write_persisted_value(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.storage_set(key, value)
    }

    /// Removes a key from terminal session storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn remove_persisted_value(&mut self, key: &str) -> Result<(), PlatformError> {
        self.storage_remove(key)
    }

    /// Clears terminal session storage via `PlatformStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn clear_persisted_values(&mut self) -> Result<(), PlatformError> {
        self.storage_clear()
    }

    /// Returns the uncapped terminal host display refresh rate in Hertz while keeping `poll(-1)` zero-wakeup idle semantics.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active host display refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        self.get_refresh_rate_hz()
    }
}

/// `PlatformStorage` implementation for `TerminalPlatform`.
impl PlatformStorage for TerminalPlatform {
    /// Reads a key from in-memory terminal session storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value, if present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.get_storage().get(key).cloned()
    }

    /// Writes a key-value pair into terminal session storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - Storage key.
    /// - `&str` - Value to store.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Storage status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self
            .get_mut_storage()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    /// Removes `key` from terminal session storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Storage status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        let _: Option<String> = self.get_mut_storage().remove(key);
        Ok(())
    }

    /// Clears all keys from terminal session storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Storage status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.get_mut_storage().clear();
        Ok(())
    }
}

/// `PlatformNavigation` implementation for `TerminalPlatform`.
impl PlatformNavigation for TerminalPlatform {
    /// Pushes `route` onto the terminal session navigation stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `&str` - Logical route path.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_to(&mut self, route: &str) -> Result<(), PlatformError> {
        let _: bool = host_navigate_to(self.get_mut_route_stack(), route);
        Ok(())
    }

    /// Pops `delta` entries from the terminal navigation stack, keeping the root route.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    /// - `u32` - Number of routes to pop.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation status.
    fn navigate_back(&mut self, delta: u32) -> Result<(), PlatformError> {
        let _: u32 = host_navigate_back(self.get_mut_route_stack(), delta);
        Ok(())
    }

    /// Returns the currently active terminal route path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Current route path.
    fn current_route(&self) -> &str {
        host_current_route(self.get_route_stack().as_slice(), TERMINAL_DEFAULT_ROUTE)
    }
}

/// `PlatformLifecycleBridge` implementation for `TerminalPlatform`.
impl PlatformLifecycleBridge for TerminalPlatform {
    /// Pauses terminal frame pumping and emits `Disappear` + `Background`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized freeze lifecycle events.
    fn freeze_surface(&mut self) -> Vec<WindowEvent> {
        self.set_pump_paused(true);
        vec![
            WindowEvent::System(SystemEvent::Disappear),
            WindowEvent::System(SystemEvent::Background),
        ]
    }

    /// Resumes terminal frame pumping and emits `Appear` + `Foreground`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized resume lifecycle events.
    fn resume_surface(&mut self) -> Vec<WindowEvent> {
        self.set_pump_paused(false);
        vec![
            WindowEvent::System(SystemEvent::Appear),
            WindowEvent::System(SystemEvent::Foreground),
        ]
    }

    /// Restores raw terminal state cleanly and emits `Terminate`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable terminal platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized destroy lifecycle events.
    fn destroy_surface(&mut self) -> Vec<WindowEvent> {
        self.set_pump_paused(true);
        self.leave_tui_session();
        vec![WindowEvent::System(SystemEvent::Terminate)]
    }
}

/// `PlatformHostAdapter` implementation for `TerminalPlatform`.
impl PlatformHostAdapter for TerminalPlatform {
    /// Returns `DeviceFormFactor::Terminal`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - `DeviceFormFactor::Terminal`.
    fn device_form_factor(&self) -> DeviceFormFactor {
        DeviceFormFactor::Terminal
    }

    /// Returns `"terminal-tui"` for interactive PTY sessions or `"terminal-cli"` for static/pipe CLI sessions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Terminal platform reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical host vendor identifier.
    fn host_vendor_name(&self) -> &'static str {
        if self.get_resolved_mode() == TerminalHostMode::InteractiveTui {
            TERMINAL_VENDOR_TUI
        } else {
            TERMINAL_VENDOR_CLI
        }
    }
}

/// Explicit non-GPU routing contract and batched CLI output with backpressure telemetry for `TerminalPlatform`.
impl TerminalPlatform {
    /// Explicitly signals that TUI and CLI hosts opt out of graphical GPU routing and screen-Hz pacing.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `true`.
    #[must_use]
    pub fn opts_out_of_gpu_routing(&self) -> bool {
        true
    }

    /// Returns the most recent non-GPU, non-Hz terminal telemetry report (`input_to_output_ms`, `flush_latency_ms`, `bytes_written`).
    ///
    /// # Returns
    ///
    /// - `TerminalNonGpuTelemetry` - Latest terminal telemetry snapshot.
    #[must_use]
    pub fn telemetry_report(&self) -> TerminalNonGpuTelemetry {
        self.get_last_telemetry()
    }

    /// Writes `chunks` to `stdout` as bounded coalesced batches respecting `cli_batch_limit_bytes` and backpressure, updating non-Hz telemetry.
    ///
    /// # Arguments
    ///
    /// - `&[&str]` - Ordered UTF-8 CLI output chunks to coalesce and flush.
    ///
    /// # Returns
    ///
    /// - `Result<TerminalNonGpuTelemetry, PlatformError>` - Updated non-GPU telemetry on success, or `Err` on broken pipe.
    pub fn write_stdout_batched(
        &mut self,
        chunks: &[&str],
    ) -> Result<TerminalNonGpuTelemetry, PlatformError> {
        let mode: TerminalRenderMode = self.render_mode();
        if self.get_broken_pipe() {
            let mut prev: TerminalNonGpuTelemetry = self.get_last_telemetry();
            prev.set_mode(mode);
            prev.set_gpu_routing_opted_out(true);
            prev.set_uses_screen_hz(false);
            prev.set_bytes_written(0);
            prev.set_backpressure_events(prev.get_backpressure_events().saturating_add(1));
            self.set_last_telemetry(prev);
            return Err(PlatformError::SurfaceError(
                ERR_TERMINAL_BROKEN_PIPE.to_string(),
            ));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let flush_start: Instant = Instant::now();
        let batch_limit: usize = self.get_cli_batch_limit_bytes().max(1);
        let mut coalesced: String = String::new();
        let mut written_this_call: u64 = 0;
        let mut flush_count: u64 = 0;
        let mut bp_events: u64 = 0;
        for chunk in chunks.iter() {
            if chunk.is_empty() {
                continue;
            }
            if !coalesced.is_empty() && coalesced.len().saturating_add(chunk.len()) > batch_limit {
                let batch_len: u64 = coalesced.len() as u64;
                self.write_stdout(&coalesced)?;
                written_this_call = written_this_call.saturating_add(batch_len);
                flush_count = flush_count.saturating_add(1);
                bp_events = bp_events.saturating_add(1);
                coalesced.clear();
            }
            if chunk.len() > batch_limit {
                let mut start_idx: usize = 0;
                while start_idx < chunk.len() {
                    let mut end_idx: usize = (start_idx + batch_limit).min(chunk.len());
                    while end_idx > start_idx && !chunk.is_char_boundary(end_idx) {
                        end_idx -= 1;
                    }
                    if end_idx == start_idx {
                        end_idx = chunk.len();
                    }
                    let slice: &str = &chunk[start_idx..end_idx];
                    self.write_stdout(slice)?;
                    written_this_call = written_this_call.saturating_add(slice.len() as u64);
                    flush_count = flush_count.saturating_add(1);
                    if end_idx < chunk.len() {
                        bp_events = bp_events.saturating_add(1);
                    }
                    start_idx = end_idx;
                }
            } else {
                coalesced.push_str(chunk);
            }
        }
        if !coalesced.is_empty() {
            let batch_len: u64 = coalesced.len() as u64;
            self.write_stdout(&coalesced)?;
            written_this_call = written_this_call.saturating_add(batch_len);
            flush_count = flush_count.saturating_add(1);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let flush_latency_ms: f64 = flush_start.elapsed().as_secs_f64() * 1000.0;
        #[cfg(target_arch = "wasm32")]
        let flush_latency_ms: f64 = 0.0;
        #[cfg(not(target_arch = "wasm32"))]
        let input_to_output_ms: Option<f64> = {
            let Self { last_input_at, .. } = self;
            last_input_at
                .take()
                .map(|timestamp_val: Instant| timestamp_val.elapsed().as_secs_f64() * 1000.0)
        };
        #[cfg(target_arch = "wasm32")]
        let input_to_output_ms: Option<f64> = None;
        let prev: TerminalNonGpuTelemetry = self.get_last_telemetry();
        let telemetry: TerminalNonGpuTelemetry = TerminalNonGpuTelemetry {
            mode,
            gpu_routing_opted_out: true,
            uses_screen_hz: false,
            input_to_output_ms,
            flush_latency_ms,
            bytes_written: written_this_call,
            total_bytes_written: prev
                .get_total_bytes_written()
                .saturating_add(written_this_call),
            changed_cells: 0,
            unchanged_frame_skipped: written_this_call == 0,
            backpressure_events: prev.get_backpressure_events().saturating_add(bp_events),
            batched_flush_count: prev.get_batched_flush_count().saturating_add(flush_count),
        };
        self.set_last_telemetry(telemetry);
        Ok(telemetry)
    }
}

/// Extended static associated API wrappers on `TerminalPlatform`.
impl TerminalPlatform {
    /// Signals a `SIGWINCH` resize wakeup across both the atomic flag and the Unix self-pipe.
    pub fn signal_sigwinch_wakeup() {
        terminal_signal_sigwinch_wakeup()
    }
}
