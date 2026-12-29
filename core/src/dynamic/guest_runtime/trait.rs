use super::*;

/// Host platform capability bridge wired into the 23 `"euv_host"` WebAssembly guest imports.
pub trait GuestHostBridge: Send + 'static {
    /// Returns current Unix wall-clock timestamp in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Unix epoch milliseconds.
    fn now_unix_ms(&mut self) -> u64 {
        0
    }

    /// Returns monotonic clock timestamp in nanoseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic nanoseconds.
    fn now_monotonic_ns(&mut self) -> u64 {
        0
    }

    /// Fills `dest` with cryptographically strong or host-supplied random bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&mut [u8]` - Destination slice inside guest linear memory.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    fn random_fill(&mut self, dest: &mut [u8]) -> u32 {
        dest.fill(0);
        0
    }

    /// Records a structured log message emitted by the guest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Numeric severity level.
    /// - `&str` - UTF-8 log message text.
    fn log(&mut self, _level: u32, _message: &str) {}

    /// Measures text layout dimensions using the host font engine for deterministic guest layout.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&str` - UTF-8 text string to measure.
    /// - `&TextStyle` - Decoded typography style.
    /// - `f32` - Maximum line width constraint (`<= 0.0` or infinite means unconstrained).
    ///
    /// # Returns
    ///
    /// - `Size` - Measured `(width, height)` in logical pixels.
    fn measure_text(&mut self, text: &str, style: &TextStyle, max_width: f32) -> Size {
        let char_count: f32 = text.chars().count() as f32;
        let advance: f32 = style.get_font_size().max(1.0) * 0.6;
        let raw_w: f32 = char_count * advance;
        let line_h: f32 = style.get_font_size().max(1.0) * style.get_line_height().max(1.0);
        if max_width > 0.0 && max_width.is_finite() && raw_w > max_width {
            let lines: f32 = (raw_w / max_width).ceil().max(1.0);
            Size::new(max_width, lines * line_h)
        } else {
            Size::new(raw_w, line_h)
        }
    }

    /// Updates the host window pointer cursor icon code.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Numeric cursor icon discriminant.
    fn set_cursor(&mut self, _cursor_code: u32) {}

    /// Updates the host IME candidate composition rectangle in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `Rect` - Active text input caret/selection bounds.
    fn set_ime_rect(&mut self, _rect: Rect) {}

    /// Forwards a serialized host window command emitted by the guest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Serialized command bytes.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    fn push_window_command(&mut self, _payload: &[u8]) -> u32 {
        0
    }

    /// Wakes the host event loop so a new frame is scheduled immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    fn request_frame_wakeup(&mut self) {
        notify_frame_needed();
    }

    /// Starts an asynchronous host HTTP request and returns a stream handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded HTTP request descriptor bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero request handle on success, `0` on failure.
    fn http_start(&mut self, _req_bytes: &[u8]) -> u64 {
        0
    }

    /// Cancels an active asynchronous host HTTP request.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u64` - Request handle returned by `http_start`.
    fn http_cancel(&mut self, _req_id: u64) {}

    /// Enqueues a host persistent key-value storage operation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded storage operation bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Operation handle ID.
    fn storage_op(&mut self, _op_bytes: &[u8]) -> u64 {
        0
    }

    /// Enqueues a host sandboxed filesystem operation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded filesystem operation bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Operation handle ID.
    fn fs_op(&mut self, _op_bytes: &[u8]) -> u64 {
        0
    }

    /// Starts an asynchronous host subprocess and returns its handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded command descriptor bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero process handle on success, `0` on rejection/failure.
    fn exec_start(&mut self, _cmd_bytes: &[u8]) -> u64 {
        0
    }

    /// Terminates or cancels a running host subprocess.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u64` - Process handle returned by `exec_start`.
    fn exec_cancel(&mut self, _proc_id: u64) {}

    /// Executes a host audio engine operation and returns an audio handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded audio operation bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Audio handle or operation ID.
    fn audio_op(&mut self, _op_bytes: &[u8]) -> u64 {
        0
    }

    /// Writes UTF-8 text to the host system clipboard.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&str` - UTF-8 clipboard text.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    fn clipboard_write(&mut self, _text: &str) -> u32 {
        0
    }

    /// Initiates an asynchronous read from the host system clipboard.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Request handle delivered later via `GuestHostEvent::ClipboardData`.
    fn clipboard_read(&mut self) -> u64 {
        0
    }

    /// Opens an external HTTP/HTTPS URL using the host operating system handler.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&str` - Target URL string.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    fn open_external_url(&mut self, _url: &str) -> u32 {
        0
    }

    /// Displays an OS-level user notification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&[u8]` - Encoded notification descriptor bytes.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    fn notify(&mut self, _payload: &[u8]) -> u32 {
        0
    }

    /// Triggers a tactile haptic feedback pattern on supported devices.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Numeric haptic pattern code.
    fn haptic(&mut self, _kind: u32) {}

    /// Registers an RGBA8 image buffer in host memory and returns a stable handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Image width in pixels.
    /// - `u32` - Image height in pixels.
    /// - `Vec<u8>` - Packed RGBA8 pixel bytes (`width * height * 4`).
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero image handle ID on success, `0` on invalid dimensions.
    fn register_image(&mut self, _width: u32, _height: u32, _rgba: Vec<u8>) -> u64 {
        0
    }

    /// Releases a previously registered host image buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u64` - Image handle ID returned by `register_image`.
    fn release_image(&mut self, _image_id: u64) {}

    /// Resolves a host-registered image handle during `DisplayListWireCodec` decoding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared bridge reference.
    /// - `u64` - Image handle ID referenced by a guest draw command.
    ///
    /// # Returns
    ///
    /// - `Option<ImageBuffer>` - Cloned zero-copy `ImageBuffer` handle if registered.
    fn resolve_image(&self, _image_id: u64) -> Option<ImageBuffer> {
        None
    }

    /// Updates the active host display DPI scale factor used by `measure_text`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `f32` - Active host DPI scale factor.
    fn set_scale_factor(&mut self, _scale_factor: f32) {}

    /// Drains any completed asynchronous `GuestHostEvent` responses queued by host imports.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestHostEvent>` - FIFO list of completed host events ready for guest delivery.
    fn drain_pending_host_events(&mut self) -> Vec<GuestHostEvent> {
        Vec::new()
    }

    /// Drains any host `WindowCommand` entries emitted by guest cursor, IME, or window-command imports.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowCommand>` - FIFO list of host window commands ready for execution.
    fn drain_pending_window_commands(&mut self) -> Vec<WindowCommand> {
        Vec::new()
    }

    /// Drains any structured `GuestUpdaterCommand` requests emitted by guest updater UI controls.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestUpdaterCommand>` - FIFO list of host updater commands ready for execution.
    fn drain_pending_updater_commands(&mut self) -> Vec<GuestUpdaterCommand> {
        Vec::new()
    }

    /// Returns `true` when asynchronous host events are queued awaiting delivery to the guest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether at least one pending host event awaits delivery.
    fn has_pending_host_events(&self) -> bool {
        false
    }

    /// Returns the latest cached guest IME context `(text, sel_utf16_start, sel_utf16_len)`, if active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<(String, usize, usize)>` - Active guest UTF-16 IME context when a guest input is focused.
    fn active_ime_context(&self) -> Option<(String, usize, usize)> {
        None
    }

    /// Returns the latest cached guest IME cursor rectangle in logical coordinates, if active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Active guest IME cursor rectangle when a guest input is focused.
    fn active_ime_cursor_rect(&self) -> Option<Rect> {
        None
    }

    /// Drains the latest pending guest IME context update (`Some(Some(...))` to sync, `Some(None)` to clear).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<Option<(String, usize, usize)>>` - Pending IME context transition, or `None` when unchanged.
    fn drain_pending_ime_context(&mut self) -> Option<Option<(String, usize, usize)>> {
        None
    }
}
