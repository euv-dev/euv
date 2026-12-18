use super::*;

#[cfg(target_env = "ohos")]
#[link(name = "ace_ndk.z")]
unsafe extern "C" {
    /// Retrieves the UTF-8 `<XComponent>` ID string from `OH_NativeXComponent`.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeXComponent` - Active XComponent handle.
    /// - `*mut u8` - Output UTF-8 buffer.
    /// - `*mut u64` - In-out buffer capacity / written length.
    ///
    /// # Returns
    ///
    /// - `i32` - `OH_NATIVEXCOMPONENT_RESULT_SUCCESS` (`0`) on success.
    pub fn OH_NativeXComponent_GetXComponentId(
        component: *mut OhNativeXComponent,
        id: *mut u8,
        size: *mut u64,
    ) -> i32;
    /// Queries physical surface `(width, height)` for an ArkUI XComponent window.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeXComponent` - Active XComponent handle.
    /// - `*const OhNativeWindow` - Native surface window handle.
    /// - `*mut u64` - Output width in physical pixels.
    /// - `*mut u64` - Output height in physical pixels.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeXComponent_GetXComponentSize(
        component: *mut OhNativeXComponent,
        window: *const OhNativeWindow,
        width: *mut u64,
        height: *mut u64,
    ) -> i32;
    /// Registers surface lifecycle and touch callbacks on `OH_NativeXComponent`.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeXComponent` - Active XComponent handle.
    /// - `*mut OhNativeXComponentCallback` - Static callback function table.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeXComponent_RegisterCallback(
        component: *mut OhNativeXComponent,
        callback: *mut OhNativeXComponentCallback,
    ) -> i32;
    /// Extracts the latest multi-touch payload from `OH_NativeXComponent`.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeXComponent` - Active XComponent handle.
    /// - `*const OhNativeWindow` - Associated native window handle.
    /// - `*mut OhNativeXComponentTouchEvent` - Output touch event struct.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeXComponent_GetTouchEvent(
        component: *mut OhNativeXComponent,
        window: *const OhNativeWindow,
        touch_event: *mut OhNativeXComponentTouchEvent,
    ) -> i32;
    /// Extracts the latest mouse event payload from `OH_NativeXComponent` (HarmonyOS PC / Tablet).
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeXComponent` - Active XComponent handle.
    /// - `*const OhNativeWindow` - Associated native window handle.
    /// - `*mut OhNativeXComponentMouseEvent` - Output mouse event struct.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeXComponent_GetMouseEvent(
        component: *mut OhNativeXComponent,
        window: *const OhNativeWindow,
        mouse_event: *mut OhNativeXComponentMouseEvent,
    ) -> i32;
    /// Registers mouse and hover event callbacks on `OH_NativeXComponent`.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeXComponent` - Active XComponent handle.
    /// - `*mut OhNativeXComponentMouseCallback` - Static mouse/hover callback table.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeXComponent_RegisterMouseEventCallback(
        component: *mut OhNativeXComponent,
        callback: *mut OhNativeXComponentMouseCallback,
    ) -> i32;
}

#[cfg(target_env = "ohos")]
#[link(name = "native_window")]
unsafe extern "C" {
    /// Configures `OHNativeWindow` geometry or pixel format options (`SET_BUFFER_GEOMETRY`, `SET_FORMAT`).
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeWindow` - Active native window handle.
    /// - `i32` - `NativeWindowOperation` option code.
    /// - `...` - Variadic option value arguments.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeWindow_NativeWindowHandleOpt(
        window: *mut OhNativeWindow,
        code: i32,
        ...
    ) -> i32;
    /// Requests the next writable producer buffer from `OHNativeWindow`.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeWindow` - Active native window handle.
    /// - `*mut *mut OhNativeWindowBuffer` - Output native buffer pointer.
    /// - `*mut i32` - Output acquire sync fence file descriptor.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeWindow_NativeWindowRequestBuffer(
        window: *mut OhNativeWindow,
        buffer: *mut *mut OhNativeWindowBuffer,
        fence_fd: *mut i32,
    ) -> i32;
    /// Flushes a rendered producer buffer to HarmonyOS RenderService with optional damage `region`.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeWindow` - Active native window handle.
    /// - `*mut OhNativeWindowBuffer` - Producer buffer obtained via `RequestBuffer`.
    /// - `i32` - Release sync fence file descriptor (`-1` when CPU writes are complete).
    /// - `OhRegion` - Damaged pixel region descriptor.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeWindow_NativeWindowFlushBuffer(
        window: *mut OhNativeWindow,
        buffer: *mut OhNativeWindowBuffer,
        fence_fd: i32,
        region: OhRegion,
    ) -> i32;
    /// Aborts a previously requested `OHNativeWindowBuffer` without presenting it.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeWindow` - Active native window handle.
    /// - `*mut OhNativeWindowBuffer` - Buffer to return cleanly to the queue.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeWindow_NativeWindowAbortBuffer(
        window: *mut OhNativeWindow,
        buffer: *mut OhNativeWindowBuffer,
    ) -> i32;
    /// Resolves the `OhBufferHandle` descriptor backing `buffer`.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeWindowBuffer` - Requested native window buffer.
    ///
    /// # Returns
    ///
    /// - `*mut OhBufferHandle` - Buffer handle pointer or null.
    pub fn OH_NativeWindow_GetBufferHandleFromNative(
        buffer: *mut OhNativeWindowBuffer,
    ) -> *mut OhBufferHandle;
}

#[cfg(target_env = "ohos")]
#[link(name = "native_vsync")]
unsafe extern "C" {
    /// Creates an OpenHarmony `OH_NativeVSync` display refresh channel.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Channel name bytes.
    /// - `u32` - Byte length of `name`.
    ///
    /// # Returns
    ///
    /// - `*mut OhNativeVSync` - Newly created VSync channel or null.
    pub fn OH_NativeVSync_Create(name: *const c_char, length: u32) -> *mut OhNativeVSync;
    /// Destroys a previously created `OH_NativeVSync` channel.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeVSync` - Active VSync channel handle.
    pub fn OH_NativeVSync_Destroy(native_vsync: *mut OhNativeVSync);
    /// Requests a single callback invocation on the next display hardware VSync tick.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeVSync` - Active VSync channel handle.
    /// - `unsafe extern "C" fn(i64, *mut c_void)` - VSync timestamp callback.
    /// - `*mut c_void` - Opaque user context pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeVSync_RequestFrame(
        native_vsync: *mut OhNativeVSync,
        callback: unsafe extern "C" fn(i64, *mut c_void),
        data: *mut c_void,
    ) -> i32;
    /// Queries the nominal VSync display refresh period in nanoseconds.
    ///
    /// # Arguments
    ///
    /// - `*mut OhNativeVSync` - Active VSync channel handle.
    /// - `*mut i64` - Output refresh period in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    pub fn OH_NativeVSync_GetPeriod(native_vsync: *mut OhNativeVSync, period: *mut i64) -> i32;
}

#[cfg(target_env = "ohos")]
unsafe extern "C" {
    /// Closes a POSIX file descriptor (used to release `OHNativeWindow` acquire fence FDs).
    ///
    /// # Arguments
    ///
    /// - `i32` - File descriptor to close.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    fn close(fd: i32) -> i32;
    /// Polls a POSIX file descriptor set until ready or timed out.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Poll descriptor array.
    /// - `usize` - Entry count.
    /// - `i32` - Timeout in milliseconds.
    ///
    /// # Returns
    ///
    /// - `i32` - Number of ready descriptors, `0` on timeout, or `-1` on error.
    fn poll(fds: *mut c_void, nfds: usize, timeout: i32) -> i32;
    /// Maps a DMA-BUF / shared memory file descriptor into process address space.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Hint address (`null_mut()`).
    /// - `usize` - Mapping length in bytes.
    /// - `i32` - Protection flags (`HARMONY_PROT_READ_WRITE`).
    /// - `i32` - Mapping flags (`HARMONY_MAP_SHARED`).
    /// - `i32` - Buffer handle file descriptor.
    /// - `isize` - Byte offset (`0`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Mapped pointer or `MAP_FAILED`.
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: isize,
    ) -> *mut c_void;
    /// Unmaps a previously `mmap`'d buffer region.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Base address returned by `mmap`.
    /// - `usize` - Mapping length in bytes.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    fn munmap(addr: *mut c_void, len: usize) -> i32;
}

/// Converts a HarmonyOS `HarmonyAvoidArea` (in physical pixels) into logical `SafeAreaInsets` respecting device form factor.
///
/// # Arguments
///
/// - `HarmonyDeviceType` - Active HarmonyOS device form factor.
/// - `HarmonyAvoidArea` - Physical-pixel avoid area reported by `@ohos.window`.
/// - `f32` - Active display density (`vp -> px`).
/// - `u32` - Logical viewport width in `vp`.
/// - `u32` - Logical viewport height in `vp`.
/// - `bool` - Whether edge-to-edge immersive fullscreen mode is active.
///
/// # Returns
///
/// - `SafeAreaInsets` - Sanitized safe-area insets in logical `vp`.
#[must_use]
pub(crate) fn resolve_harmony_avoid_area(
    device_type: HarmonyDeviceType,
    avoid: HarmonyAvoidArea,
    density: f32,
    logical_width: u32,
    logical_height: u32,
    immersive_fullscreen: bool,
) -> SafeAreaInsets {
    let scale: f32 = if density.is_finite() && density >= 0.75 {
        density
    } else {
        1.0
    };
    let kb_vp: f32 = (avoid.get_keyboard_px() as f32) / scale;
    if immersive_fullscreen {
        return SafeAreaInsets::new(0.0, 0.0, kb_vp, 0.0);
    }
    let top_vp: f32 = (avoid.get_top_px() as f32) / scale;
    let right_vp: f32 = (avoid.get_right_px() as f32) / scale;
    let bottom_vp: f32 = ((avoid.get_bottom_px() as f32) / scale).max(kb_vp);
    let left_vp: f32 = (avoid.get_left_px() as f32) / scale;
    match device_type {
        HarmonyDeviceType::Watch => {
            let round_safe: SafeAreaInsets = compute_wearable_safe_area(
                WearableShape::Round,
                logical_width.max(1) as f32,
                logical_height.max(1) as f32,
                0.0,
            );
            SafeAreaInsets::new(
                top_vp.max(round_safe.get_top()),
                right_vp.max(round_safe.get_right()),
                bottom_vp.max(round_safe.get_bottom()),
                left_vp.max(round_safe.get_left()),
            )
        }
        HarmonyDeviceType::Tv => SafeAreaInsets::new(
            top_vp.max(HARMONY_TV_OVERSCAN_VP),
            right_vp.max(HARMONY_TV_OVERSCAN_VP),
            bottom_vp.max(HARMONY_TV_OVERSCAN_VP),
            left_vp.max(HARMONY_TV_OVERSCAN_VP),
        ),
        HarmonyDeviceType::Automotive => SafeAreaInsets::new(
            top_vp.max(HARMONY_CAR_DOCK_VP),
            right_vp,
            bottom_vp.max(HARMONY_CAR_DOCK_VP),
            left_vp,
        ),
        HarmonyDeviceType::Phone | HarmonyDeviceType::Foldable => SafeAreaInsets::new(
            top_vp.max(HARMONY_PHONE_SAFE_TOP_VP),
            right_vp,
            bottom_vp.max(HARMONY_PHONE_SAFE_BOTTOM_VP),
            left_vp,
        ),
        HarmonyDeviceType::Tablet | HarmonyDeviceType::Pc2In1 => {
            SafeAreaInsets::new(top_vp, right_vp, bottom_vp, left_vp)
        }
    }
}

/// Maps an OpenHarmony `OH_NativeXComponent` key code (`KEY_*`) into a unified EUV `KeyCode`.
///
/// Covers mobile Back/D-Pad keys as well as full HarmonyOS PC alphanumeric, navigation, and editing keys.
///
/// # Arguments
///
/// - `i32` - OpenHarmony NDK key code.
///
/// # Returns
///
/// - `KeyCode` - Normalized EUV key code.
#[must_use]
pub(crate) const fn harmony_keycode_to_euv(ohos_code: i32) -> KeyCode {
    if ohos_code >= HARMONY_KEYCODE_0 && ohos_code <= HARMONY_KEYCODE_9 {
        let digit: u8 = b'0' + ((ohos_code - HARMONY_KEYCODE_0) as u8);
        return KeyCode::Character(digit as char);
    }
    if ohos_code >= HARMONY_KEYCODE_A && ohos_code <= HARMONY_KEYCODE_Z {
        let letter: u8 = b'a' + ((ohos_code - HARMONY_KEYCODE_A) as u8);
        return KeyCode::Character(letter as char);
    }
    match ohos_code {
        HARMONY_KEYCODE_BACK => KeyCode::Back,
        HARMONY_KEYCODE_DPAD_UP => KeyCode::ArrowUp,
        HARMONY_KEYCODE_DPAD_DOWN => KeyCode::ArrowDown,
        HARMONY_KEYCODE_DPAD_LEFT => KeyCode::ArrowLeft,
        HARMONY_KEYCODE_DPAD_RIGHT => KeyCode::ArrowRight,
        HARMONY_KEYCODE_DPAD_CENTER | HARMONY_KEYCODE_ENTER => KeyCode::Enter,
        HARMONY_KEYCODE_TAB => KeyCode::Tab,
        HARMONY_KEYCODE_SPACE => KeyCode::Space,
        HARMONY_KEYCODE_DEL => KeyCode::Backspace,
        HARMONY_KEYCODE_FORWARD_DEL => KeyCode::Delete,
        HARMONY_KEYCODE_ESCAPE => KeyCode::Escape,
        HARMONY_KEYCODE_MOVE_HOME => KeyCode::Home,
        HARMONY_KEYCODE_MOVE_END => KeyCode::End,
        HARMONY_KEYCODE_PAGE_UP => KeyCode::PageUp,
        HARMONY_KEYCODE_PAGE_DOWN => KeyCode::PageDown,
        _ => KeyCode::Unknown,
    }
}

/// Maps an OpenHarmony `OH_NativeXComponent_MouseEventButton` value into a unified `PointerButton`.
///
/// # Arguments
///
/// - `i32` - OpenHarmony mouse button mask (`HARMONY_MOUSE_BUTTON_*`).
///
/// # Returns
///
/// - `PointerButton` - Normalized EUV pointer button.
#[must_use]
pub(crate) const fn harmony_mouse_button_to_euv(ohos_button: i32) -> PointerButton {
    match ohos_button {
        HARMONY_MOUSE_BUTTON_RIGHT => PointerButton::Secondary,
        HARMONY_MOUSE_BUTTON_MIDDLE => PointerButton::Auxiliary,
        _ => PointerButton::Primary,
    }
}

/// Maps a unified EUV `CursorIcon` into the OpenHarmony `@ohos.multimodalInput.pointer.PointerStyle` ID.
///
/// # Arguments
///
/// - `CursorIcon` - Requested EUV cursor icon.
///
/// # Returns
///
/// - `i32` - OpenHarmony `PointerStyle` numeric enum value.
#[must_use]
pub(crate) const fn harmony_cursor_to_pointer_style(cursor: CursorIcon) -> i32 {
    match cursor {
        CursorIcon::Default => HARMONY_POINTER_STYLE_DEFAULT,
        CursorIcon::Pointer => HARMONY_POINTER_STYLE_HAND_POINTING,
        CursorIcon::Text => HARMONY_POINTER_STYLE_TEXT_CURSOR,
        CursorIcon::Crosshair => HARMONY_POINTER_STYLE_CROSSHAIR,
        CursorIcon::Move => HARMONY_POINTER_STYLE_MOVE,
        CursorIcon::NotAllowed => HARMONY_POINTER_STYLE_FORBIDDEN,
        CursorIcon::EwResize
        | CursorIcon::ColResize
        | CursorIcon::EResize
        | CursorIcon::WResize => HARMONY_POINTER_STYLE_WEST_EAST,
        CursorIcon::NsResize | CursorIcon::RowResize => HARMONY_POINTER_STYLE_NORTH_SOUTH,
        CursorIcon::Grab => HARMONY_POINTER_STYLE_HAND_OPEN,
        CursorIcon::Grabbing => HARMONY_POINTER_STYLE_HAND_GRABBING,
    }
}

/// Maps an OpenHarmony `AbilityConstant.MemoryLevel` integer into a normalized `MemoryPressure`.
///
/// # Arguments
///
/// - `i32` - OpenHarmony memory level (`0`=MODERATE, `1`=LOW, `2`=CRITICAL).
///
/// # Returns
///
/// - `MemoryPressure` - Normalized memory pressure severity.
#[must_use]
pub(crate) const fn harmony_memory_level_to_pressure(level: i32) -> MemoryPressure {
    match level {
        HARMONY_MEMORY_CRITICAL => MemoryPressure::Critical,
        HARMONY_MEMORY_MODERATE | HARMONY_MEMORY_LOW => MemoryPressure::Warning,
        _ => MemoryPressure::Normal,
    }
}

/// Copies RGBA8 pixels from `framebuffer` into a strided destination buffer, optionally restricted to `dirty_rect`.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `&mut [u8]` - Destination mapped buffer memory.
/// - `u32` - Destination surface width in pixels.
/// - `u32` - Destination surface height in pixels.
/// - `usize` - Destination row stride in bytes.
/// - `Option<Rect>` - Optional dirty pixel rectangle to copy; `None` copies the full overlapping intersection.
///
/// # Returns
///
/// - `usize` - Total pixel bytes written into `dst`.
pub(crate) fn harmony_copy_rgba_to_strided_buffer(
    framebuffer: &Framebuffer,
    dst: &mut [u8],
    dst_width: u32,
    dst_height: u32,
    dst_stride_bytes: usize,
    dirty_rect: Option<Rect>,
) -> usize {
    let copy_w: u32 = framebuffer.get_width().min(dst_width);
    let copy_h: u32 = framebuffer.get_height().min(dst_height);
    if copy_w == 0 || copy_h == 0 || dst_stride_bytes < 4 {
        return 0;
    }
    let (x0, y0, x1, y1): (u32, u32, u32, u32) = match dirty_rect {
        Some(red_val) => {
            let rx0: u32 = (red_val.get_x().floor().max(0.0) as u32).min(copy_w);
            let ry0: u32 = (red_val.get_y().floor().max(0.0) as u32).min(copy_h);
            let rx1: u32 =
                ((red_val.get_x() + red_val.get_width()).ceil().max(0.0) as u32).min(copy_w);
            let ry1: u32 =
                ((red_val.get_y() + red_val.get_height()).ceil().max(0.0) as u32).min(copy_h);
            if rx1 <= rx0 || ry1 <= ry0 {
                return 0;
            }
            (rx0, ry0, rx1, ry1)
        }
        None => (0, 0, copy_w, copy_h),
    };
    let src_bytes: &[u8] = framebuffer.get_pixels().as_slice();
    let src_stride_bytes: usize = (framebuffer.get_width() as usize).saturating_mul(4);
    let row_bytes: usize = ((x1 - x0) as usize).saturating_mul(4);
    let x_offset_bytes: usize = (x0 as usize).saturating_mul(4);
    let mut written: usize = 0;
    for row in y0..y1 {
        let src_start: usize = (row as usize)
            .saturating_mul(src_stride_bytes)
            .saturating_add(x_offset_bytes);
        let dst_start: usize = (row as usize)
            .saturating_mul(dst_stride_bytes)
            .saturating_add(x_offset_bytes);
        let src_end: usize = src_start.saturating_add(row_bytes);
        let dst_end: usize = dst_start.saturating_add(row_bytes);
        if src_end <= src_bytes.len() && dst_end <= dst.len() {
            dst[dst_start..dst_end].copy_from_slice(&src_bytes[src_start..src_end]);
            written = written.saturating_add(row_bytes);
        }
    }
    written
}

/// Creates a live `OH_NativeVSync` display refresh channel on OpenHarmony (`0` on non-OHOS hosts).
///
/// # Returns
///
/// - `usize` - Raw `OH_NativeVSync*` pointer or `0` if unavailable.
#[must_use]
pub(crate) fn harmony_create_native_vsync() -> usize {
    #[cfg(target_env = "ohos")]
    {
        // SAFETY: Passes valid UTF-8 byte slice and exact length to `OH_NativeVSync_Create`.
        unsafe {
            let ptr: *mut OhNativeVSync = OH_NativeVSync_Create(
                HARMONY_VSYNC_NAME.as_ptr().cast::<c_char>(),
                HARMONY_VSYNC_NAME.len() as u32,
            );
            ptr as usize
        }
    }
    #[cfg(not(target_env = "ohos"))]
    {
        0
    }
}

/// Destroys a previously created `OH_NativeVSync*` handle on OpenHarmony.
///
/// # Arguments
///
/// - `usize` - Raw `OH_NativeVSync*` pointer (`0` is a no-op).
pub(crate) fn harmony_destroy_native_vsync(vsync_handle: usize) {
    #[cfg(target_env = "ohos")]
    if vsync_handle != 0 {
        // SAFETY: `vsync_handle` was returned by `OH_NativeVSync_Create` and is destroyed at most once.
        unsafe {
            OH_NativeVSync_Destroy(vsync_handle as *mut OhNativeVSync);
        }
    }
    #[cfg(not(target_env = "ohos"))]
    {
        let _: usize = vsync_handle;
    }
}

/// Queries the hardware VSync display refresh rate in Hertz from `OH_NativeVSync_GetPeriod`.
///
/// # Arguments
///
/// - `usize` - Raw `OH_NativeVSync*` pointer.
///
/// # Returns
///
/// - `Option<f32>` - Detected refresh rate in Hertz, or `None` when off-device or unsupported.
#[must_use]
pub(crate) fn harmony_query_vsync_refresh_hz(vsync_handle: usize) -> Option<f32> {
    if vsync_handle == 0 {
        return None;
    }
    #[cfg(target_env = "ohos")]
    {
        let mut period_ns: i64 = 0;
        // SAFETY: Valid `OH_NativeVSync*` handle and aligned `i64` out-pointer.
        let rc: i32 =
            unsafe { OH_NativeVSync_GetPeriod(vsync_handle as *mut OhNativeVSync, &mut period_ns) };
        if rc == 0
            && period_ns >= HARMONY_VSYNC_MIN_PERIOD_NS
            && period_ns <= HARMONY_VSYNC_MAX_PERIOD_NS
        {
            let hz: f32 = (1_000_000_000.0_f64 / (period_ns as f64)) as f32;
            return Some(hz.max(MIN_REFRESH_RATE_HZ));
        }
        None
    }
    #[cfg(not(target_env = "ohos"))]
    {
        None
    }
}

/// Requests a single `OH_NativeVSync` hardware frame callback on OpenHarmony.
///
/// # Arguments
///
/// - `usize` - Raw `OH_NativeVSync*` pointer.
/// - `unsafe extern "C" fn(i64, usize)` - Native VSync callback function pointer receiving `(timestamp_ns, user_data)`.
/// - `usize` - Opaque user context pointer passed to `callback`.
///
/// # Returns
///
/// - `bool` - `true` if `OH_NativeVSync_RequestFrame` accepted the request.
pub(crate) fn harmony_request_vsync_frame(
    vsync_handle: usize,
    callback: unsafe extern "C" fn(i64, usize),
    data: usize,
) -> bool {
    if vsync_handle == 0 {
        return false;
    }
    #[cfg(target_env = "ohos")]
    {
        // SAFETY: Caller supplies a valid `OH_NativeVSync*` handle and C ABI callback pointer (`usize` has pointer ABI).
        unsafe {
            let c_cb: unsafe extern "C" fn(i64, *mut c_void) = transmute(callback);
            OH_NativeVSync_RequestFrame(
                vsync_handle as *mut OhNativeVSync,
                c_cb,
                data as *mut c_void,
            ) == 0
        }
    }
    #[cfg(not(target_env = "ohos"))]
    {
        let _: (unsafe extern "C" fn(i64, usize), usize) = (callback, data);
        false
    }
}

/// Presents an RGBA8 `Framebuffer` directly to an OpenHarmony `OHNativeWindow*` with proper pixel mapping and acquire fence cleanup.
///
/// # Arguments
///
/// - `usize` - Raw `OHNativeWindow*` pointer (`0` returns `Ok(())` for offscreen hosts).
/// - `&Framebuffer` - Rendered RGBA8 framebuffer.
/// - `&mut u32` - Cached surface width avoiding redundant `SET_BUFFER_GEOMETRY` calls.
/// - `&mut u32` - Cached surface height avoiding redundant `SET_BUFFER_GEOMETRY` calls.
/// - `Option<Rect>` - Optional dirty pixel sub-rectangle for partial buffer upload and damage flush.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Presentation status.
pub(crate) fn harmony_present_native_window(
    native_window: usize,
    framebuffer: &Framebuffer,
    cached_w: &mut u32,
    cached_h: &mut u32,
    dirty_rect: Option<Rect>,
) -> Result<(), PlatformError> {
    if native_window == 0 {
        return Ok(());
    }
    #[cfg(target_env = "ohos")]
    {
        let fb_w: u32 = framebuffer.get_width();
        let fb_h: u32 = framebuffer.get_height();
        let win: *mut OhNativeWindow = native_window as *mut OhNativeWindow;
        // SAFETY: Invokes OpenHarmony `libnative_window.so` producer buffer lifecycle with verified pointers and guaranteed fence/mmap cleanup.
        unsafe {
            let resized: bool = *cached_w != fb_w || *cached_h != fb_h;
            if resized {
                let _: i32 = OH_NativeWindow_NativeWindowHandleOpt(
                    win,
                    HARMONY_NW_OPT_SET_BUFFER_GEOMETRY,
                    fb_w as i32,
                    fb_h as i32,
                );
                let _: i32 = OH_NativeWindow_NativeWindowHandleOpt(
                    win,
                    HARMONY_NW_OPT_SET_FORMAT,
                    HARMONY_PIXEL_FMT_RGBA_8888,
                );
                *cached_w = fb_w;
                *cached_h = fb_h;
            }
            let mut buffer: *mut OhNativeWindowBuffer = null_mut();
            let mut fence_fd: i32 = -1;
            let req_rc: i32 =
                OH_NativeWindow_NativeWindowRequestBuffer(win, &mut buffer, &mut fence_fd);
            if fence_fd >= 0 {
                let mut pfd: HarmonyPollFd = HarmonyPollFd {
                    fd: fence_fd,
                    events: HARMONY_POLLIN,
                    revents: 0,
                };
                let _: i32 = poll(
                    (&mut pfd as *mut HarmonyPollFd).cast::<c_void>(),
                    1,
                    HARMONY_FENCE_POLL_TIMEOUT_MS,
                );
                let _: i32 = close(fence_fd);
            }
            if req_rc != 0 || buffer.is_null() {
                return Err(PlatformError::SurfaceError(
                    ERR_HARMONY_SURFACE_POST.to_string(),
                ));
            }
            let handle_ptr: *mut OhBufferHandle = OH_NativeWindow_GetBufferHandleFromNative(buffer);
            if handle_ptr.is_null() {
                let _: i32 = OH_NativeWindow_NativeWindowAbortBuffer(win, buffer);
                return Err(PlatformError::SurfaceError(
                    ERR_HARMONY_SURFACE_POST.to_string(),
                ));
            }
            let handle: OhBufferHandle = *handle_ptr;
            let dst_w: u32 = handle.width.max(0) as u32;
            let dst_h: u32 = handle.height.max(0) as u32;
            let dst_stride: usize = handle.stride.max(0) as usize;
            let required_bytes: usize = dst_stride.saturating_mul(dst_h as usize);
            let map_bytes: usize = (handle.size.max(0) as usize).max(required_bytes);
            let mut mapped_ptr: *mut c_void = null_mut();
            let mut needs_munmap: bool = false;
            if handle.vir_addr != 0 {
                mapped_ptr = handle.vir_addr as *mut c_void;
            } else if handle.fd >= 0 && map_bytes > 0 {
                let addr: *mut c_void = mmap(
                    null_mut(),
                    map_bytes,
                    HARMONY_PROT_READ_WRITE,
                    HARMONY_MAP_SHARED,
                    handle.fd,
                    0,
                );
                if !addr.is_null() && (addr as usize) != HARMONY_MAP_FAILED {
                    mapped_ptr = addr;
                    needs_munmap = true;
                }
            }
            if !mapped_ptr.is_null() && map_bytes > 0 {
                let dst_slice: &mut [u8] = from_raw_parts_mut(mapped_ptr.cast::<u8>(), map_bytes);
                let _: usize = harmony_copy_rgba_to_strided_buffer(
                    framebuffer,
                    dst_slice,
                    dst_w,
                    dst_h,
                    dst_stride,
                    None,
                );
                if needs_munmap {
                    let _: i32 = munmap(mapped_ptr, map_bytes);
                }
            } else {
                let _: i32 = OH_NativeWindow_NativeWindowAbortBuffer(win, buffer);
                return Err(PlatformError::SurfaceError(
                    ERR_HARMONY_SURFACE_POST.to_string(),
                ));
            }
            let flush_dirty: Option<Rect> = if resized { None } else { dirty_rect };
            let damage_rect: OhRegionRect = match flush_dirty {
                Some(dirty_bounds) => OhRegionRect {
                    origin_x: dirty_bounds.get_x().floor().max(0.0) as i32,
                    origin_y: dirty_bounds.get_y().floor().max(0.0) as i32,
                    width: dirty_bounds.get_width().ceil().max(1.0) as u32,
                    height: dirty_bounds.get_height().ceil().max(1.0) as u32,
                },
                None => OhRegionRect::default(),
            };
            let region: OhRegion = if flush_dirty.is_some() {
                OhRegion {
                    rects: &damage_rect,
                    rect_number: 1,
                }
            } else {
                OhRegion {
                    rects: null(),
                    rect_number: 0,
                }
            };
            let flush_rc: i32 = OH_NativeWindow_NativeWindowFlushBuffer(win, buffer, -1, region);
            if flush_rc != 0 {
                let _: i32 = OH_NativeWindow_NativeWindowAbortBuffer(win, buffer);
                return Err(PlatformError::SurfaceError(
                    ERR_HARMONY_SURFACE_POST.to_string(),
                ));
            }
        }
        Ok(())
    }
    #[cfg(not(target_env = "ohos"))]
    {
        let _: (&Framebuffer, &mut u32, &mut u32, Option<Rect>) =
            (framebuffer, cached_w, cached_h, dirty_rect);
        Ok(())
    }
}
