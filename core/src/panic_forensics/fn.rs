use super::*;

/// Copies UTF-8 `text` into fixed `dest`, truncating safely on a valid UTF-8 character boundary.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 slice.
/// - `&mut [u8]` - Destination fixed-size byte buffer.
///
/// # Returns
///
/// - `usize` - Number of valid UTF-8 bytes written into `dest`.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[must_use]
pub(crate) fn copy_utf8_truncated(text: &str, dest: &mut [u8]) -> usize {
    let bytes: &[u8] = text.as_bytes();
    let max_len: usize = bytes.len().min(dest.len());
    let mut valid_len: usize = max_len;
    while valid_len > 0 && !text.is_char_boundary(valid_len) {
        valid_len -= 1;
    }
    dest[..valid_len].copy_from_slice(&bytes[..valid_len]);
    valid_len
}

/// Returns the lazily initialized global runtime context RwLock.
///
/// # Returns
///
/// - `&'static RwLock<InlineRuntimeContextState>` - Global runtime context RwLock.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[must_use]
fn runtime_context_lock() -> &'static RwLock<InlineRuntimeContextState> {
    PANIC_RUNTIME_CONTEXT.get_or_init(|| RwLock::new(InlineRuntimeContextState::new_default()))
}

/// Acquires the runtime context for reading without blocking inside a Tokio runtime or panic hook.
///
/// # Returns
///
/// - `Option<RwLockReadGuard<'static, InlineRuntimeContextState>>` - Acquired read guard, or `None` under contention.
#[cfg(any(debug_assertions, feature = "devtools"))]
fn read_runtime_context() -> Option<RwLockReadGuard<'static, InlineRuntimeContextState>> {
    try_safe_rwlock_read(runtime_context_lock())
        .or_else(|| safe_rwlock_read(runtime_context_lock()))
}

/// Acquires the runtime context for writing without blocking inside a Tokio runtime or panic hook.
///
/// # Returns
///
/// - `Option<RwLockWriteGuard<'static, InlineRuntimeContextState>>` - Acquired write guard, or `None` under contention.
#[cfg(any(debug_assertions, feature = "devtools"))]
fn write_runtime_context() -> Option<RwLockWriteGuard<'static, InlineRuntimeContextState>> {
    try_safe_rwlock_write(runtime_context_lock())
        .or_else(|| safe_rwlock_write(runtime_context_lock()))
}

/// Returns the lazily initialized global panic forensics ring RwLock.
///
/// # Returns
///
/// - `&'static RwLock<VecDeque<PanicForensicsRecord>>` - Global panic forensics ring RwLock.
#[must_use]
fn panic_ring_lock() -> &'static RwLock<VecDeque<PanicForensicsRecord>> {
    &PANIC_FORENSICS_RING
}

/// Acquires the panic ring for reading without ever invoking `blocking_read` inside a runtime or panic hook.
///
/// # Returns
///
/// - `Option<RwLockReadGuard<'static, VecDeque<PanicForensicsRecord>>>` - Acquired read guard, or `None` under contention.
fn read_panic_ring() -> Option<RwLockReadGuard<'static, VecDeque<PanicForensicsRecord>>> {
    try_safe_rwlock_read(panic_ring_lock()).or_else(|| safe_rwlock_read(panic_ring_lock()))
}

/// Acquires the panic ring for writing without ever invoking `blocking_write` inside a runtime or panic hook.
///
/// # Returns
///
/// - `Option<RwLockWriteGuard<'static, VecDeque<PanicForensicsRecord>>>` - Acquired write guard, or `None` under contention.
fn write_panic_ring() -> Option<RwLockWriteGuard<'static, VecDeque<PanicForensicsRecord>>> {
    try_safe_rwlock_write(panic_ring_lock()).or_else(|| safe_rwlock_write(panic_ring_lock()))
}

/// Formats the current system wall-clock time as an RFC3339 UTC timestamp string without external crates.
///
/// # Returns
///
/// - `String` - UTC timestamp string (`YYYY-MM-DDTHH:MM:SSZ` on native, `"wasm32-runtime"` on wasm32).
#[must_use]
pub(crate) fn format_utc_timestamp_now() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        PANIC_WASM_TIMESTAMP.to_string()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let secs_total: u64 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|delta: Duration| delta.as_secs())
            .unwrap_or(0);
        format_unix_secs_utc(secs_total)
    }
}

/// Converts Unix epoch seconds to an ISO-8601 / RFC3339 UTC timestamp string using Howard Hinnant's civil-from-days formula.
///
/// # Arguments
///
/// - `u64` - Seconds since `1970-01-01T00:00:00Z`.
///
/// # Returns
///
/// - `String` - Formatted RFC3339 UTC timestamp.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn format_unix_secs_utc(secs_total: u64) -> String {
    let days_since_epoch: i64 = (secs_total / 86_400) as i64;
    let secs_of_day: u64 = secs_total % 86_400;
    let hour: u64 = secs_of_day / 3_600;
    let minute: u64 = (secs_of_day % 3_600) / 60;
    let second: u64 = secs_of_day % 60;
    let shifted: i64 = days_since_epoch + 719_468;
    let era: i64 = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era: u64 = (shifted - era * 146_097) as u64;
    let year_of_era: u64 =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year_base: i64 = (year_of_era as i64) + era * 400;
    let day_of_year: u64 = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime: u64 = (5 * day_of_year + 2) / 153;
    let day: u64 = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month: u64 = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year: i64 = if month <= 2 { year_base + 1 } else { year_base };
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Captures a forced stack backtrace unconditionally (ignoring `RUST_BACKTRACE` on native, using JS `Error().stack` on wasm32).
///
/// # Arguments
///
/// - `&str` - Panic message string (passed to JS `Error` constructor on wasm32).
///
/// # Returns
///
/// - `(String, Vec<String>)` - Tuple of `(raw_backtrace, parsed_non_empty_frames)`.
#[must_use]
fn capture_forced_backtrace(message: &str) -> (String, Vec<String>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _: &str = message;
        let raw_backtrace: String = Backtrace::force_capture().to_string();
        let frames: Vec<String> = raw_backtrace
            .lines()
            .map(str::trim)
            .filter(|line: &&str| !line.is_empty())
            .map(str::to_string)
            .collect();
        (raw_backtrace, frames)
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: &str = message;
        (String::new(), Vec::new())
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        let js_error: JsValue = js_sys::Error::new(message).into();
        let raw_backtrace: String = Reflect::get(&js_error, &JsValue::from_str(PANIC_JS_STACK_KEY))
            .ok()
            .and_then(|val: JsValue| val.as_string())
            .unwrap_or_default();
        let frames: Vec<String> = raw_backtrace
            .lines()
            .map(str::trim)
            .filter(|line: &&str| !line.is_empty())
            .map(str::to_string)
            .collect();
        (raw_backtrace, frames)
    }
}

/// Extracts the exact human-readable payload string from `PanicHookInfo`.
///
/// # Arguments
///
/// - `&PanicHookInfo<'_>` - Rust panic hook descriptor.
///
/// # Returns
///
/// - `String` - Extracted panic payload text.
#[must_use]
fn extract_hook_message(info: &PanicHookInfo<'_>) -> String {
    if let Some(static_msg) = info.payload().downcast_ref::<&str>() {
        return (*static_msg).to_string();
    }
    if let Some(owned_msg) = info.payload().downcast_ref::<String>() {
        return owned_msg.clone();
    }
    PANIC_FALLBACK_PAYLOAD.to_string()
}

/// Records one event breadcrumb into the zero-allocation global runtime ring buffer when `devtools` is enabled (zero-cost no-op in default production builds).
///
/// # Arguments
///
/// - `&str` - Normalized event kind (`"ui_event"`, `"route"`, `"overlay"`, `"idle"`, etc.).
/// - `&str` - Concise event detail summary.
#[cfg(any(debug_assertions, feature = "devtools"))]
pub(crate) fn record_runtime_breadcrumb(kind: &str, detail: &str) {
    if let Some(mut guard) = write_runtime_context() {
        guard.push_breadcrumb(kind, detail);
    }
}

/// Updates viewport, scale factor, active route, theme, overlays, and frame sequence when `devtools` is enabled (zero-cost no-op in default production builds).
///
/// # Arguments
///
/// - `Option<&str>` - Optional new active route path.
/// - `Option<(f32, f32, f32)>` - Optional `(viewport_width, viewport_height, scale_factor)`.
/// - `Option<&str>` - Optional active theme descriptor.
/// - `Option<&str>` - Optional comma-separated active overlay list.
/// - `Option<u64>` - Optional latest rendered frame index.
/// - `Option<bool>` - Optional idle state flag.
pub(crate) fn update_runtime_context(
    active_route: Option<&str>,
    viewport_scale: Option<(f32, f32, f32)>,
    theme: Option<&str>,
    active_overlays_csv: Option<&str>,
    frame_seq: Option<u64>,
    is_idle: Option<bool>,
) {
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        let Some(mut guard) = write_runtime_context() else {
            return;
        };
        if let Some(route_val) = active_route {
            guard.route_len = copy_utf8_truncated(route_val, &mut guard.route_buf);
            guard.push_breadcrumb(PANIC_BREADCRUMB_KIND_ROUTE, route_val);
        }
        if let Some((width_val, height_val, scale_val)) = viewport_scale {
            guard.viewport_width = width_val;
            guard.viewport_height = height_val;
            guard.scale_factor = scale_val;
        }
        if let Some(theme_val) = theme {
            guard.theme_len = copy_utf8_truncated(theme_val, &mut guard.theme_buf);
        }
        if let Some(overlays_val) = active_overlays_csv {
            guard.overlays_len = copy_utf8_truncated(overlays_val, &mut guard.overlays_buf);
            if !overlays_val.is_empty() {
                guard.push_breadcrumb(PANIC_BREADCRUMB_KIND_OVERLAY, overlays_val);
            }
        }
        if let Some(seq_val) = frame_seq {
            guard.frame_seq = seq_val;
        }
        if let Some(idle_val) = is_idle {
            let prev_idle: bool = guard.is_idle;
            guard.is_idle = idle_val;
            if prev_idle != idle_val {
                let detail: &str = if idle_val {
                    PANIC_IDLE_ENTERED_DETAIL
                } else {
                    PANIC_IDLE_RESUMED_DETAIL
                };
                guard.push_breadcrumb(PANIC_BREADCRUMB_KIND_IDLE, detail);
            }
        }
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        let _: Option<&str> = active_route;
        let _: Option<(f32, f32, f32)> = viewport_scale;
        let _: Option<&str> = theme;
        let _: Option<&str> = active_overlays_csv;
        let _: Option<u64> = frame_seq;
        let _: Option<bool> = is_idle;
    }
}

/// Maps a `WindowEvent` variant to a static zero-allocation breadcrumb label when `devtools` is enabled (zero-cost no-op in default production builds).
///
/// # Arguments
///
/// - `&WindowEvent` - Incoming window event reference.
pub(crate) fn record_window_event_breadcrumb(event: &WindowEvent) {
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        let detail: &str = match event {
            WindowEvent::Resized(..) => PANIC_EVENT_RESIZE,
            WindowEvent::SafeAreaChanged(..) => PANIC_EVENT_SAFE_AREA,
            WindowEvent::ThemeChanged(..) => PANIC_EVENT_THEME_CHANGE,
            WindowEvent::Focused(..) => PANIC_EVENT_FOCUSED,
            WindowEvent::CloseRequested(_) => PANIC_EVENT_CLOSE_REQUEST,
            WindowEvent::Lifecycle(_) => PANIC_EVENT_LIFECYCLE,
            WindowEvent::DeepLink(_) => PANIC_EVENT_DEEP_LINK,
            WindowEvent::FileDrop(..) => PANIC_EVENT_FILE_DROP,
            WindowEvent::Gamepad(..) => PANIC_EVENT_GAMEPAD,
            WindowEvent::System(_) => PANIC_EVENT_SYSTEM_EVT,
            WindowEvent::PointerMove(..) => PANIC_EVENT_POINTER_MOVE,
            WindowEvent::PointerDown(..) => PANIC_EVENT_POINTER_DOWN,
            WindowEvent::PointerUp(..) => PANIC_EVENT_POINTER_UP,
            WindowEvent::PointerLeave(_) => PANIC_EVENT_POINTER_LEAVE,
            WindowEvent::PointerCancel(..) => PANIC_EVENT_POINTER_CANCEL,
            WindowEvent::PointerLockChanged(..) => PANIC_EVENT_POINTER_LOCK,
            WindowEvent::Scroll(..) => PANIC_EVENT_SCROLL,
            WindowEvent::KeyDown(..) => PANIC_EVENT_KEY_DOWN,
            WindowEvent::KeyUp(..) => PANIC_EVENT_KEY_UP,
            WindowEvent::TextInput(..) => PANIC_EVENT_TEXT_INPUT,
            WindowEvent::Ime(..) => PANIC_EVENT_IME_EVENT,
            WindowEvent::RedrawRequested(_) => PANIC_EVENT_REDRAW_REQUEST,
        };
        record_runtime_breadcrumb(PANIC_BREADCRUMB_KIND_EVENT, detail);
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        let _: &WindowEvent = event;
    }
}

/// Returns an owned snapshot of the current live runtime context and recent chronological breadcrumbs.
///
/// # Returns
///
/// - `PanicRuntimeContext` - Current runtime context snapshot.
#[must_use]
pub(crate) fn snapshot_runtime_context() -> PanicRuntimeContext {
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        read_runtime_context()
            .map(
                |guard: RwLockReadGuard<'static, InlineRuntimeContextState>| {
                    guard.to_owned_context()
                },
            )
            .unwrap_or_default()
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        PanicRuntimeContext::default()
    }
}

/// Returns an owned chronological list of recent runtime event breadcrumbs.
///
/// # Returns
///
/// - `Vec<RuntimeEventBreadcrumb>` - Recent chronological event breadcrumbs.
#[must_use]
pub(crate) fn snapshot_runtime_breadcrumbs() -> Vec<RuntimeEventBreadcrumb> {
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        read_runtime_context()
            .map(
                |guard: RwLockReadGuard<'static, InlineRuntimeContextState>| {
                    guard.snapshot_breadcrumbs()
                },
            )
            .unwrap_or_default()
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        Vec::new()
    }
}

/// Clears all stored runtime breadcrumbs and resets context fields to defaults (primarily for deterministic tests).
pub(crate) fn reset_runtime_breadcrumbs() {
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        if let Some(mut guard) = write_runtime_context() {
            *guard = InlineRuntimeContextState::new_default();
        }
    }
}

/// Sets whether the panic forensics hook should emit terminal restore escape sequences before stderr JSON output.
///
/// # Arguments
///
/// - `bool` - `true` while an interactive TUI session holds alternate-screen or raw terminal state.
pub(crate) fn set_terminal_panic_restore_enabled(enabled: bool) {
    PANIC_TERMINAL_RESTORE_ACTIVE.store(enabled, Ordering::Release);
}

/// Returns whether interactive TUI panic terminal restoration is currently armed.
///
/// # Returns
///
/// - `bool` - `true` when TUI panic restore is enabled.
#[must_use]
pub(crate) fn is_terminal_panic_restore_enabled() -> bool {
    PANIC_TERMINAL_RESTORE_ACTIVE.load(Ordering::Acquire)
}

/// Pushes a captured `PanicForensicsRecord` into the bounded global ring and emits structured stderr / optional file output.
///
/// # Arguments
///
/// - `PanicForensicsRecord` - Newly captured panic forensics record.
fn store_and_emit_panic_record(record: PanicForensicsRecord) {
    let serialized_line: Option<String> = to_string(&record).ok();
    #[cfg(not(target_arch = "wasm32"))]
    {
        if PANIC_TERMINAL_RESTORE_ACTIVE.swap(false, Ordering::AcqRel) {
            let mut out_stream: io::Stdout = stdout();
            let _: io::Result<()> = out_stream.write_all(PANIC_TERMINAL_RESTORE_SEQ.as_bytes());
            let _: io::Result<()> = out_stream.flush();
        }
        if let Some(json_line) = serialized_line.as_deref() {
            let mut err_stream: io::Stderr = stderr();
            let _: io::Result<()> =
                writeln!(err_stream, "{PANIC_FORENSICS_STDERR_PREFIX} {json_line}");
        }
        if let Ok(report_path) = env::var(ENV_EUV_PANIC_REPORT_PATH) {
            let trimmed: &str = report_path.trim();
            if !trimmed.is_empty()
                && let Ok(pretty_json) = to_string_pretty(&record)
            {
                let _: io::Result<()> = fs::write(trimmed, pretty_json);
            }
        }
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        if let Some(json_line) = serialized_line.as_deref() {
            let line_msg: String = format!("{PANIC_FORENSICS_STDERR_PREFIX} {json_line}");
            GuestSdkHost::host_log(PANIC_GUEST_LOG_LEVEL_ERROR, &line_msg);
        } else {
            let fallback_msg: String = format!(
                "{PANIC_FORENSICS_STDERR_PREFIX} panic at {}:{}:{}: {}",
                record.get_location_file(),
                record.get_location_line(),
                record.get_location_col(),
                record.get_message(),
            );
            GuestSdkHost::host_log(PANIC_GUEST_LOG_LEVEL_ERROR, &fallback_msg);
        }
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        if let Some(json_line) = serialized_line.as_deref() {
            if let Some(browser_window) = window() {
                let _: Result<bool, JsValue> = Reflect::set(
                    browser_window.as_ref(),
                    &JsValue::from_str(PANIC_WASM_WINDOW_PROP),
                    &JsValue::from_str(json_line),
                );
            }
            let line_msg: String = format!("{PANIC_FORENSICS_STDERR_PREFIX} {json_line}");
            web_sys::console::error_1(&JsValue::from_str(&line_msg));
        }
    }
    if let Some(mut ring) = write_panic_ring() {
        while ring.len() >= PANIC_FORENSICS_RING_CAPACITY {
            let _: Option<PanicForensicsRecord> = ring.pop_front();
        }
        ring.push_back(record);
    }
}

/// Captures a `PanicForensicsRecord` from a live `PanicHookInfo` with unconditional forced backtrace and runtime breadcrumbs.
///
/// # Arguments
///
/// - `&PanicHookInfo<'_>` - Active Rust panic hook descriptor.
///
/// # Returns
///
/// - `PanicForensicsRecord` - Structured panic forensics record.
#[must_use]
fn capture_panic_forensics_from_hook(info: &PanicHookInfo<'_>) -> PanicForensicsRecord {
    let timestamp_utc: String = format_utc_timestamp_now();
    let message: String = extract_hook_message(info);
    let (location_file, location_line, location_col): (String, u32, u32) = match info.location() {
        Some(loc) => (loc.file().to_string(), loc.line(), loc.column()),
        None => (PANIC_UNKNOWN_FILE.to_string(), 0, 0),
    };
    #[cfg(not(target_arch = "wasm32"))]
    let thread_name: String = current().name().unwrap_or(PANIC_UNNAMED_THREAD).to_string();
    #[cfg(target_arch = "wasm32")]
    let thread_name: String = PANIC_WASM_THREAD_NAME.to_string();
    let (raw_backtrace, backtrace_frames): (String, Vec<String>) =
        capture_forced_backtrace(&message);
    let runtime_context: PanicRuntimeContext = snapshot_runtime_context();
    PanicForensicsRecord {
        timestamp_utc,
        message,
        location_file,
        location_line,
        location_col,
        thread_name,
        backtrace_frames,
        raw_backtrace,
        runtime_context,
    }
}

/// Idempotently installs the global `euv` panic forensics hook chaining any previous hook cleanly.
///
/// Guarantees every panic captures an unconditional forced backtrace, exact payload message,
/// source `file:line:col`, thread name, and live runtime scene/event breadcrumbs.
pub(crate) fn install_panic_forensics_hook() {
    if PANIC_FORENSICS_INSTALLED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        let _: &RwLock<InlineRuntimeContextState> = runtime_context_lock();
    }
    let _: &RwLock<VecDeque<PanicForensicsRecord>> = panic_ring_lock();
    let previous_hook: Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send + 'static> = take_hook();
    set_hook(Box::new(move |info: &PanicHookInfo<'_>| {
        let record: PanicForensicsRecord = capture_panic_forensics_from_hook(info);
        store_and_emit_panic_record(record);
        previous_hook(info);
    }));
}

/// Returns whether the global `euv` panic forensics hook has been installed.
///
/// # Returns
///
/// - `bool` - `true` once `install_panic_forensics_hook` has run.
#[must_use]
pub(crate) fn is_panic_forensics_installed() -> bool {
    PANIC_FORENSICS_INSTALLED.load(Ordering::Acquire)
}

/// Returns the most recently captured `PanicForensicsRecord`, if any.
///
/// # Returns
///
/// - `Option<PanicForensicsRecord>` - Most recent panic forensics record.
#[must_use]
pub(crate) fn latest_panic_forensics() -> Option<PanicForensicsRecord> {
    read_panic_ring().and_then(
        |ring: RwLockReadGuard<'static, VecDeque<PanicForensicsRecord>>| ring.back().cloned(),
    )
}

/// Returns a cloned snapshot of all retained `PanicForensicsRecord` entries in chronological order.
///
/// # Returns
///
/// - `Vec<PanicForensicsRecord>` - All retained panic forensics records.
#[must_use]
pub(crate) fn all_panic_forensics() -> Vec<PanicForensicsRecord> {
    read_panic_ring()
        .map(
            |ring: RwLockReadGuard<'static, VecDeque<PanicForensicsRecord>>| {
                ring.iter().cloned().collect()
            },
        )
        .unwrap_or_default()
}

/// Drains and returns all retained `PanicForensicsRecord` entries in chronological order.
///
/// # Returns
///
/// - `Vec<PanicForensicsRecord>` - Drained panic forensics records.
#[must_use]
pub(crate) fn drain_panic_forensics() -> Vec<PanicForensicsRecord> {
    write_panic_ring()
        .map(
            |mut ring: RwLockWriteGuard<'static, VecDeque<PanicForensicsRecord>>| {
                ring.drain(..).collect()
            },
        )
        .unwrap_or_default()
}

/// Returns the current number of retained `PanicForensicsRecord` entries.
///
/// # Returns
///
/// - `usize` - Number of retained panic records.
#[must_use]
pub(crate) fn panic_forensics_count() -> usize {
    read_panic_ring()
        .map(|ring: RwLockReadGuard<'static, VecDeque<PanicForensicsRecord>>| ring.len())
        .unwrap_or(0)
}
