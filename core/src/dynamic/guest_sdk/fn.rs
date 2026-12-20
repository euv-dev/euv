#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
#[link(wasm_import_module = "euv_host")]
unsafe extern "C" {
    /// Returns host Unix epoch milliseconds.
    ///
    /// # Returns
    ///
    /// - `u64` - Wall-clock Unix epoch milliseconds.
    #[link_name = "now_unix_ms"]
    pub(crate) fn guest_host_now_unix_ms() -> u64;

    /// Returns host monotonic clock nanoseconds.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic nanoseconds.
    #[link_name = "now_monotonic_ns"]
    pub(crate) fn guest_host_now_monotonic_ns() -> u64;

    /// Fills guest linear memory with host-supplied random bytes.
    ///
    /// # Arguments
    ///
    /// - `u32` - Destination linear-memory pointer.
    /// - `u32` - Byte length to fill.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    #[link_name = "random_fill"]
    pub(crate) fn guest_host_random_fill(ptr: u32, len: u32) -> u32;

    /// Emits a structured log message to the host runtime.
    ///
    /// # Arguments
    ///
    /// - `u32` - Numeric severity level.
    /// - `u32` - UTF-8 message linear-memory pointer.
    /// - `u32` - UTF-8 message byte length.
    #[link_name = "log"]
    pub(crate) fn guest_host_log(level: u32, ptr: u32, len: u32);

    /// Measures UTF-8 text using the host font rasterizer metrics.
    ///
    /// # Arguments
    ///
    /// - `u32` - UTF-8 text linear-memory pointer.
    /// - `u32` - UTF-8 text byte length.
    /// - `u32` - Encoded `TextStyle` wire buffer pointer.
    /// - `u32` - Encoded `TextStyle` wire buffer length.
    /// - `f32` - Maximum line wrap width constraint.
    /// - `u32` - Out-parameter pointer receiving logical `f32` width.
    /// - `u32` - Out-parameter pointer receiving logical `f32` height.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    #[link_name = "measure_text"]
    pub(crate) fn guest_host_measure_text(
        text_ptr: u32,
        text_len: u32,
        style_ptr: u32,
        style_len: u32,
        max_w: f32,
        out_w: u32,
        out_h: u32,
    ) -> u32;

    /// Updates the host window pointer cursor icon code.
    ///
    /// # Arguments
    ///
    /// - `u32` - Numeric cursor icon discriminant.
    #[link_name = "set_cursor"]
    pub(crate) fn guest_host_set_cursor(cursor_code: u32);

    /// Updates the host IME candidate rectangle in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `f32` - Rectangle X origin.
    /// - `f32` - Rectangle Y origin.
    /// - `f32` - Rectangle width.
    /// - `f32` - Rectangle height.
    #[link_name = "set_ime_rect"]
    pub(crate) fn guest_host_set_ime_rect(x: f32, y: f32, w: f32, h: f32);

    /// Forwards a serialized host window command payload.
    ///
    /// # Arguments
    ///
    /// - `u32` - Serialized command buffer pointer.
    /// - `u32` - Serialized command byte length.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    #[link_name = "push_window_command"]
    pub(crate) fn guest_host_push_window_command(ptr: u32, len: u32) -> u32;

    /// Requests an immediate host frame wakeup.
    #[link_name = "request_frame_wakeup"]
    pub(crate) fn guest_host_request_frame_wakeup();

    /// Starts an asynchronous host HTTP request and returns a stream handle ID.
    ///
    /// # Arguments
    ///
    /// - `u32` - Encoded HTTP request buffer pointer.
    /// - `u32` - Encoded HTTP request byte length.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero stream handle on success, `0` on failure.
    #[link_name = "http_start"]
    pub(crate) fn guest_host_http_start(req_ptr: u32, req_len: u32) -> u64;

    /// Cancels an active asynchronous host HTTP request.
    ///
    /// # Arguments
    ///
    /// - `u64` - Active HTTP request handle ID.
    #[link_name = "http_cancel"]
    pub(crate) fn guest_host_http_cancel(req_id: u64);

    /// Enqueues a host persistent key-value storage operation.
    ///
    /// # Arguments
    ///
    /// - `u32` - Encoded storage operation buffer pointer.
    /// - `u32` - Encoded storage operation byte length.
    ///
    /// # Returns
    ///
    /// - `u64` - Storage operation handle ID.
    #[link_name = "storage_op"]
    pub(crate) fn guest_host_storage_op(op_ptr: u32, op_len: u32) -> u64;

    /// Enqueues a host sandboxed filesystem operation.
    ///
    /// # Arguments
    ///
    /// - `u32` - Encoded filesystem operation buffer pointer.
    /// - `u32` - Encoded filesystem operation byte length.
    ///
    /// # Returns
    ///
    /// - `u64` - Filesystem operation handle ID.
    #[link_name = "fs_op"]
    pub(crate) fn guest_host_fs_op(op_ptr: u32, op_len: u32) -> u64;

    /// Starts an asynchronous host subprocess and returns its handle ID.
    ///
    /// # Arguments
    ///
    /// - `u32` - Encoded command descriptor buffer pointer.
    /// - `u32` - Encoded command descriptor byte length.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero subprocess handle ID on success, `0` on failure.
    #[link_name = "exec_start"]
    pub(crate) fn guest_host_exec_start(cmd_ptr: u32, cmd_len: u32) -> u64;

    /// Cancels a running host subprocess.
    ///
    /// # Arguments
    ///
    /// - `u64` - Running subprocess handle ID.
    #[link_name = "exec_cancel"]
    pub(crate) fn guest_host_exec_cancel(proc_id: u64);

    /// Executes a host audio engine operation and returns an audio handle ID.
    ///
    /// # Arguments
    ///
    /// - `u32` - Encoded audio operation buffer pointer.
    /// - `u32` - Encoded audio operation byte length.
    ///
    /// # Returns
    ///
    /// - `u64` - Audio operation handle ID.
    #[link_name = "audio_op"]
    pub(crate) fn guest_host_audio_op(op_ptr: u32, op_len: u32) -> u64;

    /// Writes UTF-8 text to the host system clipboard.
    ///
    /// # Arguments
    ///
    /// - `u32` - UTF-8 text buffer pointer.
    /// - `u32` - UTF-8 text byte length.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    #[link_name = "clipboard_write"]
    pub(crate) fn guest_host_clipboard_write(ptr: u32, len: u32) -> u32;

    /// Initiates an asynchronous read from the host system clipboard.
    ///
    /// # Returns
    ///
    /// - `u64` - Clipboard read request handle ID.
    #[link_name = "clipboard_read"]
    pub(crate) fn guest_host_clipboard_read() -> u64;

    /// Opens an external HTTP/HTTPS URL via the host OS handler.
    ///
    /// # Arguments
    ///
    /// - `u32` - UTF-8 URL buffer pointer.
    /// - `u32` - UTF-8 URL byte length.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    #[link_name = "open_external_url"]
    pub(crate) fn guest_host_open_external_url(ptr: u32, len: u32) -> u32;

    /// Posts an OS-level user notification.
    ///
    /// # Arguments
    ///
    /// - `u32` - Serialized notification buffer pointer.
    /// - `u32` - Serialized notification byte length.
    ///
    /// # Returns
    ///
    /// - `u32` - `0` on success, non-zero on error.
    #[link_name = "notify"]
    pub(crate) fn guest_host_notify(ptr: u32, len: u32) -> u32;

    /// Triggers a tactile haptic pattern.
    ///
    /// # Arguments
    ///
    /// - `u32` - Haptic pattern discriminant code.
    #[link_name = "haptic"]
    pub(crate) fn guest_host_haptic(kind: u32);

    /// Registers an RGBA8 image texture in the host cache and returns its handle ID.
    ///
    /// # Arguments
    ///
    /// - `u32` - Image width in pixels.
    /// - `u32` - Image height in pixels.
    /// - `u32` - Tightly packed RGBA8 pixel buffer pointer.
    /// - `u32` - RGBA8 pixel buffer byte length.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero host image handle ID on success, `0` on failure.
    #[link_name = "register_image"]
    pub(crate) fn guest_host_register_image(w: u32, h: u32, ptr: u32, len: u32) -> u64;

    /// Releases a previously registered host image texture handle.
    ///
    /// # Arguments
    ///
    /// - `u64` - Registered host image handle ID.
    #[link_name = "release_image"]
    pub(crate) fn guest_host_release_image(image_id: u64);
}

/// Computes a deterministic 64-bit FNV-1a hash over `bytes` for guest-side cache keys.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice.
///
/// # Returns
///
/// - `u64` - Deterministic 64-bit FNV-1a digest.
pub(crate) fn guest_sdk_fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325u64;
    for &byte in bytes {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3u64);
    }
    hash
}
