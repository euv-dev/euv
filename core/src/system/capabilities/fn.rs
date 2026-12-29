use super::*;

/// Registers a platform-host native OS capability bridge (haptics, notifications, permissions, fullscreen, Dynamic Island).
///
/// # Arguments
///
/// - `fn(&str, &str, &str) -> bool` - Host callback handling `(kind, arg1, arg2)` and returning whether native OS execution succeeded.
pub(crate) fn register_native_action_bridge(bridge: fn(&str, &str, &str) -> bool) {
    EXTERNAL_NATIVE_ACTION_BRIDGE.store(bridge as *mut (), Ordering::Release);
}

/// Dispatches a native OS capability action `(kind, arg1, arg2)` to the registered host bridge, if any.
///
/// # Arguments
///
/// - `&str` - Action category (`"haptic"`, `"notify"`, `"island"`, `"permission"`, `"fullscreen"`, `"protocol"`).
/// - `&str` - Primary payload argument (e.g. title or permission key).
/// - `&str` - Secondary payload argument (e.g. body or rationale).
///
/// # Returns
///
/// - `bool` - `true` when handled by an active native OS host bridge.
pub(crate) fn dispatch_native_action(kind: &str, arg1: &str, arg2: &str) -> bool {
    let raw: *mut () = EXTERNAL_NATIVE_ACTION_BRIDGE.load(Ordering::Acquire);
    if raw.is_null() {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let encoded: Vec<u8> =
                AppGuestHostBridge::encode_native_action_command(kind, arg1, arg2);
            return GuestSdkHost::host_push_window_command(&encoded);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            return false;
        }
    }
    // SAFETY: `raw` is stored exclusively via `register_native_action_bridge` from a `fn(&str, &str, &str) -> bool` pointer.
    let func: fn(&str, &str, &str) -> bool =
        unsafe { transmute::<*mut (), fn(&str, &str, &str) -> bool>(raw) };
    func(kind, arg1, arg2)
}

/// Copies `text` to the active OS or browser clipboard via direct platform hooks and any registered native action bridge.
///
/// # Arguments
///
/// - `&str` - UTF-8 text string to place on the system clipboard.
///
/// # Returns
///
/// - `bool` - `true` when at least one native or host clipboard sink accepted `text`.
pub(crate) fn write_system_clipboard(text: &str) -> bool {
    if let Some(cache_guard) = safe_rwlock_write(&NATIVE_CLIPBOARD_CACHE) {
        let mut cache_guard: RwLockWriteGuard<'_, Option<String>> = cache_guard;
        *cache_guard = Some(text.to_string());
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        GuestSdkHost::host_clipboard_write(text)
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        let bridge_ok: bool =
            dispatch_native_action(NATIVE_ACTION_CLIPBOARD, CLIPBOARD_ACTION_WRITE, text);
        let mut accepted: bool = false;
        #[cfg(target_os = "macos")]
        {
            accepted |= macos_write_pasteboard_pooled(text);
        }
        #[cfg(target_os = "windows")]
        {
            accepted |= windows_write_clipboard(text);
        }
        #[cfg(target_os = "linux")]
        {
            accepted |= linux_write_clipboard(text);
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            accepted |= web_write_clipboard(text);
        }
        accepted |= bridge_ok;
        accepted
    }
}

/// Registers an optional host callback providing live OS clipboard reads on embedded or mobile runtimes.
///
/// # Arguments
///
/// - `fn() -> Option<String>` - Host callback returning current UTF-8 clipboard text.
pub(crate) fn register_clipboard_read_bridge(bridge: fn() -> Option<String>) {
    EXTERNAL_CLIPBOARD_READ_BRIDGE.store(bridge as *mut (), Ordering::Release);
}

/// Clears any registered host clipboard read callback.
pub(crate) fn clear_clipboard_read_bridge() {
    EXTERNAL_CLIPBOARD_READ_BRIDGE.store(null_mut(), Ordering::Release);
}

/// Registers an optional host callback providing live OS light/dark theme detection.
///
/// # Arguments
///
/// - `fn() -> ThemeMode` - Host callback returning the current system appearance mode.
pub(crate) fn register_theme_query_bridge(bridge: fn() -> ThemeMode) {
    EXTERNAL_THEME_QUERY_BRIDGE.store(bridge as *mut (), Ordering::Release);
}

/// Clears any registered host theme query callback.
pub(crate) fn clear_theme_query_bridge() {
    EXTERNAL_THEME_QUERY_BRIDGE.store(null_mut(), Ordering::Release);
}

/// Registers an optional host callback presenting native OS open/save file dialogs.
///
/// # Arguments
///
/// - `FileDialogBridgeFn` - Host callback handling `FileDialogOptions` and returning selected paths.
pub(crate) fn register_file_dialog_bridge(bridge: FileDialogBridgeFn) {
    EXTERNAL_FILE_DIALOG_BRIDGE.store(bridge as *mut (), Ordering::Release);
}

/// Clears any registered host file dialog bridge callback.
pub(crate) fn clear_file_dialog_bridge() {
    EXTERNAL_FILE_DIALOG_BRIDGE.store(null_mut(), Ordering::Release);
}

/// Invokes the registered native file dialog bridge when present.
///
/// # Arguments
///
/// - `&FileDialogOptions` - File picker request descriptor.
///
/// # Returns
///
/// - `Option<FileDialogResult>` - Bridge result when a native host callback is installed.
#[must_use]
pub(crate) fn dispatch_file_dialog_bridge(options: &FileDialogOptions) -> Option<FileDialogResult> {
    let raw: *mut () = EXTERNAL_FILE_DIALOG_BRIDGE.load(Ordering::Acquire);
    if raw.is_null() {
        return None;
    }
    // SAFETY: `raw` is stored exclusively via `register_file_dialog_bridge` from a `FileDialogBridgeFn`.
    let bridge_fn: FileDialogBridgeFn = unsafe { transmute(raw) };
    Some(bridge_fn(options))
}

/// Updates the process-local clipboard fallback cache without invoking OS or DOM clipboard commands.
///
/// # Arguments
///
/// - `&str` - UTF-8 text string to store in the in-process fallback cache.
pub(crate) fn cache_clipboard_text(text: &str) {
    if let Some(cache_guard) = safe_rwlock_write(&NATIVE_CLIPBOARD_CACHE) {
        let mut cache_guard: RwLockWriteGuard<'_, Option<String>> = cache_guard;
        *cache_guard = Some(text.to_string());
    }
}

/// Clears the process-local clipboard fallback cache for isolated tests.
pub(crate) fn clear_clipboard_cache() {
    if let Some(cache_guard) = safe_rwlock_write(&NATIVE_CLIPBOARD_CACHE) {
        let mut cache_guard: RwLockWriteGuard<'_, Option<String>> = cache_guard;
        *cache_guard = None;
    }
}

/// Reads UTF-8 plain text from the host OS system clipboard, preferring registered host bridges and native FFI with safe cache fallback.
///
/// # Returns
///
/// - `Option<String>` - Current clipboard UTF-8 string, if available.
#[must_use]
pub(crate) fn read_system_clipboard() -> Option<String> {
    let raw_bridge: *mut () = EXTERNAL_CLIPBOARD_READ_BRIDGE.load(Ordering::Acquire);
    if !raw_bridge.is_null() {
        // SAFETY: `raw_bridge` is stored exclusively via `register_clipboard_read_bridge` from a `fn() -> Option<String>` pointer.
        let bridge_fn: fn() -> Option<String> =
            unsafe { transmute::<*mut (), fn() -> Option<String>>(raw_bridge) };
        if let Some(bridged_text) = bridge_fn() {
            return Some(bridged_text);
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(native_text) = macos_read_pasteboard_pooled() {
            return Some(native_text);
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(native_text) = windows_read_clipboard() {
            return Some(native_text);
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(native_text) = linux_read_clipboard() {
            return Some(native_text);
        }
    }
    safe_rwlock_read(&NATIVE_CLIPBOARD_CACHE)
        .and_then(|guard: RwLockReadGuard<'_, Option<String>>| guard.clone())
}

/// Requests UTF-8 plain text from the host OS or browser clipboard asynchronously, invoking `on_ready` immediately on native targets, via `navigator.clipboard.readText()` on Web, and via `GuestSdkHost::host_clipboard_read()` on `guest-wasm`.
///
/// # Arguments
///
/// - `ClipboardReadCallback` - Callback receiving `Some(String)` when clipboard text is available, or `None` otherwise.
pub(crate) fn request_system_clipboard(on_ready: ClipboardReadCallback) {
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_read_clipboard_async(on_ready);
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let mut callback_slot: Option<ClipboardReadCallback> = Some(on_ready);
        let req_id: u64 = GuestSdkHost::host_clipboard_read();
        if req_id != 0 {
            let queued: bool = PENDING_GUEST_CLIPBOARD_CALLBACKS
                .try_with(|cell: &RefCell<Vec<(u64, ClipboardReadCallback)>>| {
                    if let Ok(mut pending) = cell.try_borrow_mut()
                        && let Some(cb) = callback_slot.take()
                    {
                        pending.push((req_id, cb));
                        true
                    } else {
                        false
                    }
                })
                .unwrap_or(false);
            if queued {
                return;
            }
        }
        if let Some(cb) = callback_slot.take() {
            cb(read_system_clipboard());
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        on_ready(read_system_clipboard());
    }
}

/// Completes any pending `guest-wasm` clipboard read callback for `request_id` and updates the local clipboard cache.
///
/// # Arguments
///
/// - `u64` - Async request handle returned by `GuestSdkHost::host_clipboard_read`.
/// - `&str` - UTF-8 clipboard payload delivered by `GuestHostEvent::ClipboardData`.
pub(crate) fn deliver_guest_clipboard_data(request_id: u64, text: &str) {
    cache_clipboard_text(text);
    let mut ready: Vec<ClipboardReadCallback> = Vec::new();
    let _: Result<(), _> = PENDING_GUEST_CLIPBOARD_CALLBACKS.try_with(
        |cell: &RefCell<Vec<(u64, ClipboardReadCallback)>>| {
            if let Ok(mut pending) = cell.try_borrow_mut() {
                let mut idx: usize = 0;
                while idx < pending.len() {
                    if pending[idx].0 == request_id || request_id == 0 {
                        let (_, cb): (u64, ClipboardReadCallback) = pending.remove(idx);
                        ready.push(cb);
                    } else {
                        idx += 1;
                    }
                }
            }
        },
    );
    for cb in ready {
        cb(Some(text.to_string()));
    }
}

/// Maps the Windows registry `AppsUseLightTheme` DWORD value into `ThemeMode`.
///
/// # Arguments
///
/// - `u32` - Registry DWORD value (`0` denotes Dark mode, non-zero denotes Light mode).
///
/// # Returns
///
/// - `ThemeMode` - Resolved `ThemeMode::Dark` or `ThemeMode::Light`.
#[must_use]
pub(crate) const fn parse_windows_apps_use_light_theme(dword_value: u32) -> ThemeMode {
    if dword_value == 0 {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// Parses a Linux desktop theme string (such as `GTK_THEME`, `gsettings color-scheme`, or `gtk-theme`) into a `ThemeMode`.
///
/// # Arguments
///
/// - `&str` - Raw theme hint string.
///
/// # Returns
///
/// - `Option<ThemeMode>` - Detected `Dark` or `Light` preference when recognized.
#[must_use]
pub(crate) fn parse_linux_theme_hint(raw_hint: &str) -> Option<ThemeMode> {
    let normalized: String = raw_hint
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
        .to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    if normalized.contains(THEME_HINT_DARK_MARKER) {
        return Some(ThemeMode::Dark);
    }
    if normalized.contains(THEME_HINT_LIGHT_MARKER) {
        return Some(ThemeMode::Light);
    }
    None
}

/// Parses a `COLORFGBG` (`"fg;bg"`) hint string into `ThemeMode` (`bg < 7` indicates dark background).
///
/// # Arguments
///
/// - `&str` - Raw `COLORFGBG` environment string.
///
/// # Returns
///
/// - `Option<ThemeMode>` - Detected appearance mode when the background ANSI index parses cleanly.
#[must_use]
pub(crate) fn parse_colorfgbg_theme_hint(raw_value: &str) -> Option<ThemeMode> {
    let bg_segment: &str = raw_value.trim().rsplit(';').next()?;
    let bg_index: u32 = bg_segment.trim().parse::<u32>().ok()?;
    if bg_index < 7 || bg_index == 8 {
        Some(ThemeMode::Dark)
    } else {
        Some(ThemeMode::Light)
    }
}

/// Queries the active host OS light/dark appearance mode via registered bridge or native platform FFI.
///
/// # Returns
///
/// - `ThemeMode` - Live OS light or dark appearance preference.
#[must_use]
pub(crate) fn query_system_theme_mode() -> ThemeMode {
    let raw_bridge: *mut () = EXTERNAL_THEME_QUERY_BRIDGE.load(Ordering::Acquire);
    if !raw_bridge.is_null() {
        // SAFETY: `raw_bridge` is stored exclusively via `register_theme_query_bridge` from a `fn() -> ThemeMode` pointer.
        let bridge_fn: fn() -> ThemeMode =
            unsafe { transmute::<*mut (), fn() -> ThemeMode>(raw_bridge) };
        return bridge_fn();
    }
    let mut resolved: Option<ThemeMode> = None;
    #[cfg(target_os = "macos")]
    {
        if resolved.is_none() {
            resolved = Some(macos_system_theme());
        }
    }
    #[cfg(target_os = "windows")]
    {
        if resolved.is_none() {
            resolved = Some(windows_query_system_theme());
        }
    }
    #[cfg(target_os = "linux")]
    {
        if resolved.is_none() {
            resolved = Some(linux_query_system_theme());
        }
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        if resolved.is_none() {
            resolved = Some(web_system_theme());
        }
    }
    *resolved.get_or_insert(ThemeMode::Light)
}

#[cfg(target_os = "macos")]
#[link(name = "objc")]
unsafe extern "C" {
    /// Pushes an Objective-C autorelease pool frame for temporary pasteboard strings.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Autorelease pool token passed to `objc_autoreleasePoolPop`.
    fn objc_autoreleasePoolPush() -> *mut c_void;
    /// Pops and drains an Objective-C autorelease pool frame.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Pool token returned by `objc_autoreleasePoolPush`.
    fn objc_autoreleasePoolPop(pool: *mut c_void);
    /// Raw Objective-C message dispatch entry point for multi-argument `UserNotifications` calls.
    fn objc_msgSend();
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    /// Dynamically loads a macOS framework binary such as `UserNotifications.framework`.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated framework path.
    /// - `i32` - `RTLD_*` resolution flags.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Loaded library handle or null on failure.
    fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
}

/// Writes `text` to macOS `NSPasteboard` inside a scoped Objective-C autorelease pool.
///
/// # Arguments
///
/// - `&str` - UTF-8 text to place on the general pasteboard.
///
/// # Returns
///
/// - `bool` - `true` when `NSPasteboard.setString:forType:` succeeded.
#[cfg(target_os = "macos")]
fn macos_write_pasteboard_pooled(text: &str) -> bool {
    // SAFETY: Balanced `objc_autoreleasePoolPush` / `objc_autoreleasePoolPop` pair on the calling thread.
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let written: bool = macos_write_pasteboard(text);
    // SAFETY: `pool` was returned by `objc_autoreleasePoolPush` above.
    unsafe { objc_autoreleasePoolPop(pool) };
    written
}

/// Reads UTF-8 plain text directly from the macOS general `NSPasteboard` via `stringForType:`.
///
/// # Returns
///
/// - `Option<String>` - Current macOS pasteboard text when available.
#[cfg(target_os = "macos")]
fn macos_read_pasteboard_pooled() -> Option<String> {
    // SAFETY: Balanced `objc_autoreleasePoolPush` / `objc_autoreleasePoolPop` pair on the calling thread.
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let mut result: Option<String> = None;
    let pb_cls: *mut c_void = objc_class(CAP_OBJC_CLS_NS_PASTEBOARD);
    let pb: *mut c_void = objc_send_ptr0(pb_cls, objc_sel(CAP_OBJC_SEL_GENERAL_PASTEBOARD));
    if !pb.is_null() {
        let str_for_type_sel: *mut c_void = objc_sel(CAP_OBJC_SEL_STRING_FOR_TYPE);
        let utf8_type_ns: *mut c_void = macos_ns_string(CAP_PASTEBOARD_TYPE_UTF8);
        let mut value_ns: *mut c_void = if utf8_type_ns.is_null() {
            null_mut()
        } else {
            objc_send_ptr1(pb, str_for_type_sel, utf8_type_ns)
        };
        if value_ns.is_null() {
            let legacy_type_ns: *mut c_void = macos_ns_string(CAP_PASTEBOARD_TYPE_LEGACY);
            if !legacy_type_ns.is_null() {
                value_ns = objc_send_ptr1(pb, str_for_type_sel, legacy_type_ns);
            }
        }
        if !value_ns.is_null() {
            let utf8_ptr: *const c_char =
                objc_send_ptr0(value_ns, objc_sel(CAP_OBJC_SEL_UTF8_STRING)).cast::<c_char>();
            if !utf8_ptr.is_null() {
                // SAFETY: `NSString.UTF8String` returns a valid null-terminated UTF-8 C string while `pool` is live.
                let extracted: String =
                    unsafe { CStr::from_ptr(utf8_ptr).to_string_lossy().into_owned() };
                result = Some(extracted);
            }
        }
    }
    // SAFETY: `pool` was returned by `objc_autoreleasePoolPush` above.
    unsafe { objc_autoreleasePoolPop(pool) };
    result
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
unsafe extern "system" {
    /// Opens the Win32 clipboard for the current process.
    ///
    /// # Arguments
    ///
    /// - `isize` - Optional owner window handle (`0` for current task).
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn OpenClipboard(h_wnd_new_owner: isize) -> i32;
    /// Closes the Win32 clipboard previously opened by `OpenClipboard`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn CloseClipboard() -> i32;
    /// Empties the Win32 clipboard and transfers ownership prior to `SetClipboardData`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn EmptyClipboard() -> i32;
    /// Checks whether the specified clipboard format is currently available.
    ///
    /// # Arguments
    ///
    /// - `u32` - Win32 clipboard format identifier (`CF_UNICODETEXT`).
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero when format is available.
    fn IsClipboardFormatAvailable(format: u32) -> i32;
    /// Retrieves a handle to Win32 clipboard data in `format`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Win32 clipboard format identifier.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Global memory handle or null.
    fn GetClipboardData(format: u32) -> *mut c_void;
    /// Places a global memory handle onto the Win32 clipboard in `format`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Win32 clipboard format identifier.
    /// - `*mut c_void` - Movable global memory handle allocated via `GlobalAlloc`.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Clipboard handle on success or null on failure.
    fn SetClipboardData(format: u32, h_mem: *mut c_void) -> *mut c_void;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Allocates movable global memory for Win32 clipboard ownership transfer.
    ///
    /// # Arguments
    ///
    /// - `u32` - Allocation flags (`GMEM_MOVEABLE`).
    /// - `usize` - Requested byte size.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Global memory handle or null.
    fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
    /// Locks a movable Win32 global memory handle and returns its writable base pointer.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Global memory handle.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Base pointer or null.
    fn GlobalLock(h_mem: *mut c_void) -> *mut c_void;
    /// Unlocks a previously locked Win32 global memory handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Global memory handle.
    ///
    /// # Returns
    ///
    /// - `i32` - Lock status.
    fn GlobalUnlock(h_mem: *mut c_void) -> i32;
    /// Frees an unowned Win32 global memory handle on error paths.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Global memory handle.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Null on success.
    fn GlobalFree(h_mem: *mut c_void) -> *mut c_void;
    /// Returns the allocated byte length of a Win32 global memory object.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Global memory handle.
    ///
    /// # Returns
    ///
    /// - `usize` - Allocated byte length.
    fn GlobalSize(h_mem: *mut c_void) -> usize;
}

#[cfg(target_os = "windows")]
#[link(name = "advapi32")]
unsafe extern "system" {
    /// Reads a typed registry value (`RRF_RT_REG_DWORD`) directly from a Windows registry key.
    ///
    /// # Arguments
    ///
    /// - `isize` - Root `HKEY` handle (`HKEY_CURRENT_USER`).
    /// - `*const u16` - Null-terminated UTF-16 subkey path.
    /// - `*const u16` - Null-terminated UTF-16 value name.
    /// - `u32` - Type filter flags (`RRF_RT_REG_DWORD`).
    /// - `*mut u32` - Optional output type pointer.
    /// - `*mut c_void` - Output value buffer pointer.
    /// - `*mut u32` - In-out buffer byte length pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - `ERROR_SUCCESS` (`0`) on success.
    fn RegGetValueW(
        hkey: isize,
        sub_key: *const u16,
        value: *const u16,
        flags: u32,
        pdw_type: *mut u32,
        pv_data: *mut c_void,
        pcb_data: *mut u32,
    ) -> i32;
}

/// Writes `text` as UTF-16LE `CF_UNICODETEXT` to the Win32 system clipboard.
///
/// # Arguments
///
/// - `&str` - UTF-8 text to place on the Windows clipboard.
///
/// # Returns
///
/// - `bool` - `true` when Win32 `SetClipboardData` succeeded.
#[cfg(target_os = "windows")]
fn windows_write_clipboard(text: &str) -> bool {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    let byte_len: usize = wide.len().saturating_mul(size_of::<u16>());
    // SAFETY: Standard Win32 `GlobalAlloc` for `CF_UNICODETEXT`.
    let h_mem: *mut c_void = unsafe { GlobalAlloc(WIN32_GMEM_MOVEABLE, byte_len) };
    if h_mem.is_null() {
        return false;
    }
    // SAFETY: `h_mem` is a valid newly allocated movable block of `byte_len` bytes.
    let dst_ptr: *mut c_void = unsafe { GlobalLock(h_mem) };
    if dst_ptr.is_null() {
        // SAFETY: Unlock not needed because lock failed; free unowned block.
        let _: *mut c_void = unsafe { GlobalFree(h_mem) };
        return false;
    }
    // SAFETY: `dst_ptr` has `wide.len()` writable `u16` elements.
    let dst_slice: &mut [u16] = unsafe { from_raw_parts_mut(dst_ptr.cast::<u16>(), wide.len()) };
    dst_slice.copy_from_slice(wide.as_slice());
    // SAFETY: Balanced unlock matching `GlobalLock` above.
    let _: i32 = unsafe { GlobalUnlock(h_mem) };
    // SAFETY: Open Win32 clipboard for current task.
    if unsafe { OpenClipboard(0) } == 0 {
        // SAFETY: Clipboard was not opened so `h_mem` remains process-owned.
        let _: *mut c_void = unsafe { GlobalFree(h_mem) };
        return false;
    }
    // SAFETY: Clipboard is open and owned by this thread.
    let _: i32 = unsafe { EmptyClipboard() };
    // SAFETY: Transfers ownership of `h_mem` to Windows on non-null return.
    let set_res: *mut c_void = unsafe { SetClipboardData(WIN32_CF_UNICODETEXT, h_mem) };
    // SAFETY: Always close clipboard after `OpenClipboard` succeeded.
    let _: i32 = unsafe { CloseClipboard() };
    if set_res.is_null() {
        // SAFETY: `SetClipboardData` failed, so we still own `h_mem` and must free it.
        let _: *mut c_void = unsafe { GlobalFree(h_mem) };
        false
    } else {
        true
    }
}

/// Reads UTF-16LE `CF_UNICODETEXT` directly from the Win32 system clipboard.
///
/// # Returns
///
/// - `Option<String>` - Decoded UTF-8 clipboard text when present.
#[cfg(target_os = "windows")]
fn windows_read_clipboard() -> Option<String> {
    // SAFETY: Queries whether `CF_UNICODETEXT` exists on the system clipboard.
    if unsafe { IsClipboardFormatAvailable(WIN32_CF_UNICODETEXT) } == 0 {
        return None;
    }
    // SAFETY: Opens Win32 clipboard for reading.
    if unsafe { OpenClipboard(0) } == 0 {
        return None;
    }
    let mut output: Option<String> = None;
    // SAFETY: Clipboard is open; handle belongs to the clipboard and must not be freed.
    let handle: *mut c_void = unsafe { GetClipboardData(WIN32_CF_UNICODETEXT) };
    if !handle.is_null() {
        // SAFETY: `handle` is a valid clipboard global memory handle.
        let total_bytes: usize = unsafe { GlobalSize(handle) };
        let max_units: usize = total_bytes / size_of::<u16>();
        // SAFETY: Lock clipboard handle while copying UTF-16 units.
        let src_ptr: *mut c_void = unsafe { GlobalLock(handle) };
        if !src_ptr.is_null() && max_units > 0 {
            // SAFETY: `src_ptr` points to `max_units` valid `u16` elements while locked.
            let units: &[u16] = unsafe { from_raw_parts(src_ptr.cast::<u16>(), max_units) };
            let nul_pos: usize = units
                .iter()
                .position(|unit: &u16| *unit == 0)
                .unwrap_or(units.len());
            output = Some(String::from_utf16_lossy(&units[..nul_pos]));
            // SAFETY: Balanced unlock matching `GlobalLock`.
            let _: i32 = unsafe { GlobalUnlock(handle) };
        }
    }
    // SAFETY: Balanced close matching `OpenClipboard`.
    let _: i32 = unsafe { CloseClipboard() };
    output
}

/// Queries the Windows `AppsUseLightTheme` registry DWORD via `RegGetValueW`.
///
/// # Returns
///
/// - `ThemeMode` - Detected Windows light or dark app theme preference.
#[cfg(target_os = "windows")]
fn windows_query_system_theme() -> ThemeMode {
    let mut subkey_wide: Vec<u16> = WIN32_REG_THEME_SUBKEY.encode_utf16().collect();
    subkey_wide.push(0);
    let mut value_wide: Vec<u16> = WIN32_REG_APPS_USE_LIGHT_THEME.encode_utf16().collect();
    value_wide.push(0);
    let mut dword_val: u32 = 1;
    let mut byte_len: u32 = size_of::<u32>() as u32;
    // SAFETY: Null-terminated UTF-16 strings and properly sized `u32` output buffer.
    let status: i32 = unsafe {
        RegGetValueW(
            WIN32_HKEY_CURRENT_USER,
            subkey_wide.as_ptr(),
            value_wide.as_ptr(),
            WIN32_RRF_RT_REG_DWORD,
            null_mut(),
            (&mut dword_val as *mut u32).cast::<c_void>(),
            &mut byte_len,
        )
    };
    if status == 0 {
        parse_windows_apps_use_light_theme(dword_val)
    } else {
        ThemeMode::Light
    }
}

/// Pipes `text` to a Linux clipboard helper command and reports whether it exited cleanly.
///
/// # Arguments
///
/// - `&str` - Executable name (`wl-copy`, `xclip`, or `xsel`).
/// - `&[&str]` - Command-line arguments.
/// - `&str` - UTF-8 payload written to standard input.
///
/// # Returns
///
/// - `bool` - `true` when the helper command exited with status 0.
#[cfg(target_os = "linux")]
fn linux_run_clipboard_writer(program: &str, args: &[&str], text: &str) -> bool {
    let Ok(mut child) = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    if let Some(mut stdin_pipe) = child.stdin.take()
        && stdin_pipe.write_all(text.as_bytes()).is_err()
    {
        return false;
    }
    let Ok(exit_status) = child.wait() else {
        return false;
    };
    exit_status.success()
}

/// Writes `text` to the active Linux Wayland (`wl-copy`) or X11 (`xclip` / `xsel`) clipboard.
///
/// # Arguments
///
/// - `&str` - UTF-8 text to place on the clipboard.
///
/// # Returns
///
/// - `bool` - `true` when a desktop clipboard utility accepted the payload.
#[cfg(target_os = "linux")]
fn linux_write_clipboard(text: &str) -> bool {
    if cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some() {
        return false;
    }
    if env::var_os(ENV_WAYLAND_DISPLAY).is_some()
        && linux_run_clipboard_writer(LINUX_CMD_WL_COPY, &[], text)
    {
        return true;
    }
    if env::var_os(ENV_X11_DISPLAY).is_some() {
        if linux_run_clipboard_writer(
            LINUX_CMD_XCLIP,
            &[LINUX_ARG_SELECTION, LINUX_ARG_CLIPBOARD],
            text,
        ) {
            return true;
        }
        return linux_run_clipboard_writer(
            LINUX_CMD_XSEL,
            &[LINUX_ARG_XSEL_CLIPBOARD, LINUX_ARG_XSEL_INPUT],
            text,
        );
    }
    false
}

/// Runs a Linux clipboard read helper and returns its UTF-8 stdout on zero exit status.
///
/// # Arguments
///
/// - `&str` - Executable name (`wl-paste`, `xclip`, or `xsel`).
/// - `&[&str]` - Command-line arguments.
///
/// # Returns
///
/// - `Option<String>` - Read clipboard string on success.
#[cfg(target_os = "linux")]
fn linux_run_clipboard_reader(program: &str, args: &[&str]) -> Option<String> {
    let Ok(output) = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return None;
    };
    if !output.status.success() {
        return None;
    }
    String::from_utf8(output.stdout).ok()
}

/// Reads UTF-8 plain text from the Linux Wayland (`wl-paste`) or X11 (`xclip` / `xsel`) clipboard.
///
/// # Returns
///
/// - `Option<String>` - Current desktop clipboard text when available.
#[cfg(target_os = "linux")]
fn linux_read_clipboard() -> Option<String> {
    if cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some() {
        return None;
    }
    if env::var_os(ENV_WAYLAND_DISPLAY).is_some()
        && let Some(text) = linux_run_clipboard_reader(LINUX_CMD_WL_PASTE, &[LINUX_ARG_NO_NEWLINE])
    {
        return Some(text);
    }
    if env::var_os(ENV_X11_DISPLAY).is_some() {
        if let Some(text) = linux_run_clipboard_reader(
            LINUX_CMD_XCLIP,
            &["-o", LINUX_ARG_SELECTION, LINUX_ARG_CLIPBOARD],
        ) {
            return Some(text);
        }
        return linux_run_clipboard_reader(
            LINUX_CMD_XSEL,
            &[LINUX_ARG_XSEL_CLIPBOARD, LINUX_ARG_XSEL_OUTPUT],
        );
    }
    None
}

/// Queries the Linux desktop appearance mode via `GTK_THEME`, `COLORFGBG`, and GNOME `gsettings`.
///
/// # Returns
///
/// - `ThemeMode` - Detected Linux light or dark theme preference.
#[cfg(target_os = "linux")]
fn linux_query_system_theme() -> ThemeMode {
    if let Ok(gtk_theme) = env::var(ENV_GTK_THEME)
        && let Some(mode) = parse_linux_theme_hint(&gtk_theme)
    {
        return mode;
    }
    if !cfg!(test) && env::var_os(ENV_EUV_HEADLESS).is_none() {
        if let Some(scheme) = linux_run_clipboard_reader(
            LINUX_CMD_GSETTINGS,
            &["get", LINUX_GSETTINGS_SCHEMA, LINUX_GSETTINGS_COLOR_SCHEME],
        ) && let Some(mode) = parse_linux_theme_hint(&scheme)
        {
            return mode;
        }
        if let Some(theme_name) = linux_run_clipboard_reader(
            LINUX_CMD_GSETTINGS,
            &["get", LINUX_GSETTINGS_SCHEMA, LINUX_GSETTINGS_GTK_THEME],
        ) && let Some(mode) = parse_linux_theme_hint(&theme_name)
        {
            return mode;
        }
    }
    if let Ok(colorfgbg) = env::var(ENV_COLORFGBG)
        && let Some(mode) = parse_colorfgbg_theme_hint(&colorfgbg)
    {
        return mode;
    }
    ThemeMode::Light
}

/// Validates that `url` is a safe external `http://` or `https://` URL without whitespace or control characters.
///
/// # Arguments
///
/// - `&str` - Candidate external URL string.
///
/// # Returns
///
/// - `bool` - `true` when `url` has a valid `http://` or `https://` prefix, a non-empty host authority, and no control or whitespace characters.
#[must_use]
pub(crate) fn is_valid_external_url(url: &str) -> bool {
    let trimmed: &str = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    let rest: &str = if let Some(after_https) = trimmed.strip_prefix(URL_SCHEME_HTTPS) {
        after_https
    } else if let Some(after_http) = trimmed.strip_prefix(URL_SCHEME_HTTP) {
        after_http
    } else {
        return false;
    };
    if rest.is_empty() || rest.starts_with('/') {
        return false;
    }
    !trimmed
        .chars()
        .any(|ch: char| ch.is_control() || ch.is_whitespace())
}

/// Spawns the host desktop OS browser launcher for a validated URL outside test and headless runs.
///
/// # Arguments
///
/// - `&str` - Validated external URL string.
///
/// # Returns
///
/// - `bool` - `true` when the desktop launcher process spawned successfully.
#[cfg(not(target_arch = "wasm32"))]
fn open_external_url_desktop(target: &str) -> bool {
    if cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some() {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new(OS_CMD_OPEN)
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok()
    }
    #[cfg(target_os = "linux")]
    {
        Command::new(OS_CMD_XDG_OPEN)
            .arg(target)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok()
    }
    #[cfg(target_os = "windows")]
    {
        Command::new(OS_CMD_WIN_SHELL)
            .args([OS_CMD_WIN_EXEC, OS_CMD_WIN_START, "", target])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _: &str = target;
        false
    }
}

/// Opens a validated `http://` or `https://` URL externally via the registered host bridge, browser `window.open`, or native desktop launcher.
///
/// # Arguments
///
/// - `&str` - External URL to open (`https://...` or `http://...`).
///
/// # Returns
///
/// - `bool` - `true` when the URL passed validation and was accepted by a host bridge or OS/browser launcher.
pub(crate) fn open_external_url(url: &str) -> bool {
    if !is_valid_external_url(url) {
        return false;
    }
    let target: &str = url.trim();
    if let Some(guard) = safe_rwlock_write(&LAST_EXTERNAL_URL) {
        let mut guard: RwLockWriteGuard<'_, Option<String>> = guard;
        *guard = Some(target.to_string());
    }
    let bridge_ok: bool = dispatch_native_action(NATIVE_ACTION_OPEN_URL, target, "");
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        bridge_ok || web_open_external_url(target)
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        bridge_ok || GuestSdkHost::host_open_external_url(target)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let desktop_ok: bool = open_external_url_desktop(target);
        let headless_recorded: bool = cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some();
        let host_ok: bool = bridge_ok || desktop_ok;
        host_ok || headless_recorded
    }
}

/// Returns whether two embedded WebView `(rect, alpha)` snapshots are equivalent within deduplication tolerances.
///
/// # Arguments
///
/// - `Rect` - Previously dispatched viewport rectangle.
/// - `f32` - Previously dispatched opacity.
/// - `f32` - Candidate left coordinate in logical pixels.
/// - `f32` - Candidate top coordinate in logical pixels.
/// - `f32` - Candidate width in logical pixels.
/// - `f32` - Candidate height in logical pixels.
/// - `f32` - Candidate opacity in `0.0..=1.0`.
///
/// # Returns
///
/// - `bool` - `true` when position, size, and opacity all fall within deduplication thresholds.
fn webview_frames_nearly_equal(
    prev_rect: Rect,
    prev_alpha: f32,
    left_px: f32,
    top_px: f32,
    width_px: f32,
    height_px: f32,
    alpha_val: f32,
) -> bool {
    let same_pos: bool = (prev_rect.get_x() - left_px).abs() <= WEBVIEW_FRAME_POS_EPSILON
        && (prev_rect.get_y() - top_px).abs() <= WEBVIEW_FRAME_POS_EPSILON;
    let same_size: bool = (prev_rect.get_width() - width_px).abs() <= WEBVIEW_FRAME_POS_EPSILON
        && (prev_rect.get_height() - height_px).abs() <= WEBVIEW_FRAME_POS_EPSILON;
    let same_alpha: bool = (prev_alpha - alpha_val).abs() <= WEBVIEW_FRAME_ALPHA_EPSILON;
    same_pos && same_size && same_alpha
}

/// Dispatches an immediate native host WebView open/navigate command across registered bridges and platform backends.
///
/// # Arguments
///
/// - `&str` - Trimmed, validated `http://` or `https://` target URL.
/// - `&str` - Sheet header title.
///
/// # Returns
///
/// - `bool` - `true` when any host bridge or platform backend accepted the open command.
fn dispatch_webview_native_open(target: &str, title: &str) -> bool {
    let bridge_ok: bool = dispatch_native_action(NATIVE_ACTION_WEBVIEW, target, title);
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_webview_open(target, title) || bridge_ok
    }
    #[cfg(target_os = "macos")]
    {
        if !bridge_ok && !cfg!(test) && env::var_os(ENV_EUV_HEADLESS).is_none() {
            macos_webview_open(target, title) || bridge_ok
        } else {
            bridge_ok
        }
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        bridge_ok
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
    {
        bridge_ok
    }
}

/// Dispatches an immediate native host WebView viewport frame update across registered bridges and platform backends.
///
/// # Arguments
///
/// - `f32` - Left coordinate in logical pixels.
/// - `f32` - Top coordinate in logical pixels.
/// - `f32` - Width in logical pixels.
/// - `f32` - Height in logical pixels.
/// - `f32` - Opacity in `0.0..=1.0`.
///
/// # Returns
///
/// - `bool` - `true` when any host bridge or platform backend accepted the frame update.
fn dispatch_webview_native_frame(
    left_px: f32,
    top_px: f32,
    width_px: f32,
    height_px: f32,
    alpha_val: f32,
) -> bool {
    let payload_csv: String =
        format!("{left_px:.2},{top_px:.2},{width_px:.2},{height_px:.2},{alpha_val:.3}");
    let bridge_ok: bool =
        dispatch_native_action(NATIVE_ACTION_WEBVIEW, WEBVIEW_ACTION_FRAME, &payload_csv);
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_webview_frame(left_px, top_px, width_px, height_px, alpha_val) || bridge_ok
    }
    #[cfg(target_os = "macos")]
    {
        if !bridge_ok && !cfg!(test) && env::var_os(ENV_EUV_HEADLESS).is_none() {
            macos_webview_frame(left_px, top_px, width_px, height_px, alpha_val) || bridge_ok
        } else {
            bridge_ok
        }
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        bridge_ok
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
    {
        bridge_ok
    }
}

/// Dispatches an immediate native host WebView reload command across registered bridges and platform backends.
///
/// # Arguments
///
/// - `&str` - Active URL fallback passed to host reload handlers.
///
/// # Returns
///
/// - `bool` - `true` when any host bridge or platform backend accepted the reload command.
fn dispatch_webview_native_reload(target_url: &str) -> bool {
    let bridge_ok: bool =
        dispatch_native_action(NATIVE_ACTION_WEBVIEW, WEBVIEW_ACTION_RELOAD, target_url);
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_webview_reload(target_url) || bridge_ok
    }
    #[cfg(target_os = "macos")]
    {
        if !bridge_ok && !cfg!(test) && env::var_os(ENV_EUV_HEADLESS).is_none() {
            macos_webview_reload(target_url) || bridge_ok
        } else {
            bridge_ok
        }
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        bridge_ok
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
    {
        bridge_ok
    }
}

/// Dispatches an immediate native host WebView close/hide command across registered bridges and platform backends.
///
/// # Returns
///
/// - `bool` - `true` when any host bridge or platform backend accepted the close command.
fn dispatch_webview_native_close() -> bool {
    let bridge_ok: bool = dispatch_native_action(NATIVE_ACTION_WEBVIEW, WEBVIEW_ACTION_CLOSE, "");
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_webview_close() || bridge_ok
    }
    #[cfg(target_os = "macos")]
    {
        if !bridge_ok && !cfg!(test) && env::var_os(ENV_EUV_HEADLESS).is_none() {
            macos_webview_close() || bridge_ok
        } else {
            bridge_ok
        }
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        bridge_ok
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
    {
        bridge_ok
    }
}

/// Dispatches an immediate embedded bottom-sheet WebView open/navigate request to any active native host bridge and records telemetry for simulator verification.
///
/// # Arguments
///
/// - `&str` - Validated `http://` or `https://` target URL.
/// - `&str` - Sheet header title.
///
/// # Returns
///
/// - `bool` - `true` when `url` passed validation and the WebView sheet state updated.
pub(crate) fn open_webview_sheet_bridge(url: &str, title: &str) -> bool {
    if !is_valid_external_url(url) {
        return false;
    }
    let target: &str = url.trim();
    LAST_WEBVIEW_SHEET.with(|cell: &RefCell<Option<(String, String)>>| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            *guard = Some((target.to_string(), title.to_string()));
        }
    });
    LAST_WEBVIEW_FRAME.with(|cell: &RefCell<Option<(Rect, f32)>>| {
        if let Ok(mut frame_guard) = cell.try_borrow_mut() {
            *frame_guard = None;
        }
    });
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        if let Ok(mut state_guard) = cell.try_borrow_mut() {
            let was_attached: bool = state_guard.get_native_attached();
            let _: &mut WebViewNativeLifecycle = state_guard
                .set_pending_open(None)
                .set_native_attached(true)
                .set_attached_target(Some((target.to_string(), title.to_string())));
            if !was_attached {
                let _: &mut WebViewNativeLifecycle = state_guard.set_last_native_frame(None);
            }
            let next_opens: u64 = state_guard.get_native_open_count().saturating_add(1);
            let _: &mut WebViewNativeLifecycle = state_guard.set_native_open_count(next_opens);
        }
    });
    let _: bool = dispatch_webview_native_open(target, title);
    true
}

/// Stages an embedded bottom-sheet WebView open request without blocking Frame 0, attaching the native host WebView once the half-sheet slide-up settles.
///
/// # Arguments
///
/// - `&str` - Validated `http://` or `https://` target URL.
/// - `&str` - Sheet header title.
///
/// # Returns
///
/// - `bool` - `true` when `url` passed validation and the deferred WebView open was staged.
pub(crate) fn open_webview_sheet_bridge_deferred(url: &str, title: &str) -> bool {
    if !is_valid_external_url(url) {
        return false;
    }
    let target: &str = url.trim();
    LAST_WEBVIEW_SHEET.with(|cell: &RefCell<Option<(String, String)>>| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            *guard = Some((target.to_string(), title.to_string()));
        }
    });
    LAST_WEBVIEW_FRAME.with(|cell: &RefCell<Option<(Rect, f32)>>| {
        if let Ok(mut frame_guard) = cell.try_borrow_mut() {
            *frame_guard = None;
        }
    });
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        if let Ok(mut state_guard) = cell.try_borrow_mut() {
            let already_matches: bool = state_guard.get_native_attached()
                && state_guard.try_get_attached_target().is_some_and(
                    |(cur_url, cur_title): &(String, String)| {
                        cur_url == target && cur_title == title
                    },
                );
            if already_matches {
                let _: &mut WebViewNativeLifecycle = state_guard.set_pending_open(None);
            } else {
                let _: &mut WebViewNativeLifecycle =
                    state_guard.set_pending_open(Some((target.to_string(), title.to_string())));
                if !state_guard.get_native_attached() {
                    let _: &mut WebViewNativeLifecycle = state_guard.set_last_native_frame(None);
                }
            }
        }
    });
    true
}

/// Cancels any pending deferred native WebView open when the half-sheet closes before settling.
pub(crate) fn cancel_pending_webview_sheet_open() {
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        if let Ok(mut state_guard) = cell.try_borrow_mut() {
            let _: &mut WebViewNativeLifecycle = state_guard.set_pending_open(None);
        }
    });
}

/// Synchronizes the screen-space logical viewport rectangle and opacity of the active embedded WebView sheet with the host overlay.
///
/// # Arguments
///
/// - `Rect` - Screen-space logical viewport rectangle covering the embedded WebView content container.
/// - `f32` - Effective composed opacity in `0.0..=1.0`.
///
/// # Returns
///
/// - `bool` - `true` when the geometry or opacity changed and was dispatched to the host overlay.
pub(crate) fn sync_webview_sheet_frame(bounds: Rect, opacity: f32) -> bool {
    let left_px: f32 = if bounds.get_x().is_finite() {
        bounds.get_x()
    } else {
        0.0
    };
    let top_px: f32 = if bounds.get_y().is_finite() {
        bounds.get_y()
    } else {
        0.0
    };
    let width_px: f32 = if bounds.get_width().is_finite() {
        bounds.get_width().max(0.0)
    } else {
        0.0
    };
    let height_px: f32 = if bounds.get_height().is_finite() {
        bounds.get_height().max(0.0)
    } else {
        0.0
    };
    let alpha_val: f32 = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let next_rect: Rect = Rect::new(left_px, top_px, width_px, height_px);
    let next_frame: (Rect, f32) = (next_rect, alpha_val);
    let logical_changed: bool = LAST_WEBVIEW_FRAME.with(|cell: &RefCell<Option<(Rect, f32)>>| {
        if let Ok(mut frame_guard) = cell.try_borrow_mut() {
            if let Some((prev_rect, prev_alpha)) = *frame_guard
                && webview_frames_nearly_equal(
                    prev_rect, prev_alpha, left_px, top_px, width_px, height_px, alpha_val,
                )
            {
                return false;
            }
            *frame_guard = Some(next_frame);
        }
        true
    });
    let is_settled_visible: bool =
        width_px >= 1.0 && height_px >= 1.0 && alpha_val >= WEBVIEW_ATTACH_ALPHA_THRESHOLD;
    let (promoted_open, should_dispatch_frame): (Option<(String, String)>, bool) =
        WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
            if let Ok(mut state_guard) = cell.try_borrow_mut() {
                let staged: Option<(String, String)> = if is_settled_visible {
                    if let Some((pending_url, pending_title)) =
                        state_guard.get_mut_pending_open().take()
                    {
                        let _: &mut WebViewNativeLifecycle = state_guard
                            .set_native_attached(true)
                            .set_attached_target(Some((pending_url.clone(), pending_title.clone())))
                            .set_last_native_frame(None);
                        let next_opens: u64 = state_guard.get_native_open_count().saturating_add(1);
                        let _: &mut WebViewNativeLifecycle =
                            state_guard.set_native_open_count(next_opens);
                        Some((pending_url, pending_title))
                    } else {
                        None
                    }
                } else {
                    None
                };
                let dispatch_frame: bool = if state_guard.get_native_attached() {
                    let same_native: bool = state_guard.try_get_last_native_frame().is_some_and(
                        |(prev_rect, prev_alpha): (Rect, f32)| {
                            webview_frames_nearly_equal(
                                prev_rect, prev_alpha, left_px, top_px, width_px, height_px,
                                alpha_val,
                            )
                        },
                    );
                    if same_native {
                        false
                    } else {
                        let _: &mut WebViewNativeLifecycle =
                            state_guard.set_last_native_frame(Some(next_frame));
                        let next_frames: u64 =
                            state_guard.get_native_frame_count().saturating_add(1);
                        let _: &mut WebViewNativeLifecycle =
                            state_guard.set_native_frame_count(next_frames);
                        true
                    }
                } else {
                    false
                };
                (staged, dispatch_frame)
            } else {
                (None, false)
            }
        });
    if let Some((pending_url, pending_title)) = promoted_open.as_ref() {
        let _: bool = dispatch_webview_native_open(pending_url, pending_title);
    }
    if should_dispatch_frame {
        let _: bool =
            dispatch_webview_native_frame(left_px, top_px, width_px, height_px, alpha_val);
    }
    logical_changed || promoted_open.is_some() || should_dispatch_frame
}

/// Reloads the active webpage inside any hosted native embedded bottom-sheet WebView.
///
/// # Returns
///
/// - `bool` - `true` when an active WebView target existed and a reload command was dispatched.
pub(crate) fn reload_webview_sheet_bridge() -> bool {
    let active_target: Option<(String, String)> =
        LAST_WEBVIEW_SHEET.with(|cell: &RefCell<Option<(String, String)>>| {
            cell.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<(String, String)>>| guard.clone())
        });
    let Some((active_url, active_title)) = active_target else {
        return false;
    };
    let cached_frame: Option<(Rect, f32)> =
        LAST_WEBVIEW_FRAME.with(|cell: &RefCell<Option<(Rect, f32)>>| {
            cell.try_borrow()
                .ok()
                .and_then(|guard: Ref<'_, Option<(Rect, f32)>>| *guard)
        });
    let mut promote_open: Option<(String, String)> = None;
    let mut sync_frame: Option<(Rect, f32)> = None;
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        if let Ok(mut state_guard) = cell.try_borrow_mut() {
            let pending_opt: Option<(String, String)> = state_guard.get_mut_pending_open().take();
            if !state_guard.get_native_attached() || pending_opt.is_some() {
                let (target_url, target_title): (String, String) =
                    pending_opt.unwrap_or_else(|| (active_url.clone(), active_title.clone()));
                let _: &mut WebViewNativeLifecycle = state_guard
                    .set_native_attached(true)
                    .set_attached_target(Some((target_url.clone(), target_title.clone())))
                    .set_last_native_frame(None);
                let next_opens: u64 = state_guard.get_native_open_count().saturating_add(1);
                let _: &mut WebViewNativeLifecycle = state_guard.set_native_open_count(next_opens);
                let frame_to_sync: Option<(Rect, f32)> =
                    cached_frame.filter(|(rect, _): &(Rect, f32)| {
                        rect.get_width() >= 1.0 && rect.get_height() >= 1.0
                    });
                if let Some(frame_pair) = frame_to_sync {
                    let _: &mut WebViewNativeLifecycle =
                        state_guard.set_last_native_frame(Some(frame_pair));
                    let next_frames: u64 = state_guard.get_native_frame_count().saturating_add(1);
                    let _: &mut WebViewNativeLifecycle =
                        state_guard.set_native_frame_count(next_frames);
                }
                promote_open = Some((target_url, target_title));
                sync_frame = frame_to_sync;
            }
        }
    });
    if let Some((target_url, target_title)) = promote_open {
        let _: bool = dispatch_webview_native_open(&target_url, &target_title);
        if let Some((rect, alpha)) = sync_frame {
            let _: bool = dispatch_webview_native_frame(
                rect.get_x(),
                rect.get_y(),
                rect.get_width(),
                rect.get_height(),
                alpha,
            );
        }
        return true;
    }
    let _: bool = dispatch_webview_native_reload(&active_url);
    true
}

/// Notifies any active native host bridge that the embedded bottom-sheet WebView was dismissed.
///
/// # Returns
///
/// - `bool` - `true` when handled by an active native host bridge.
pub(crate) fn close_webview_sheet_bridge() -> bool {
    LAST_WEBVIEW_SHEET.with(|cell: &RefCell<Option<(String, String)>>| {
        if let Ok(mut guard) = cell.try_borrow_mut() {
            *guard = None;
        }
    });
    LAST_WEBVIEW_FRAME.with(|cell: &RefCell<Option<(Rect, f32)>>| {
        if let Ok(mut frame_guard) = cell.try_borrow_mut() {
            *frame_guard = None;
        }
    });
    let was_attached: bool = WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        if let Ok(mut state_guard) = cell.try_borrow_mut() {
            let prev_attached: bool = state_guard.get_native_attached();
            let _: &mut WebViewNativeLifecycle = state_guard
                .set_pending_open(None)
                .set_attached_target(None)
                .set_last_native_frame(None)
                .set_native_attached(false);
            if prev_attached {
                let next_closes: u64 = state_guard.get_native_close_count().saturating_add(1);
                let _: &mut WebViewNativeLifecycle =
                    state_guard.set_native_close_count(next_closes);
            }
            prev_attached
        } else {
            false
        }
    });
    if was_attached {
        dispatch_webview_native_close()
    } else {
        false
    }
}

/// Returns whether the native OS WebView has been attached for the active sheet session.
///
/// # Returns
///
/// - `bool` - `true` once the native WebView has been opened/attached and not yet closed.
#[must_use]
pub(crate) fn is_webview_sheet_native_attached() -> bool {
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        cell.try_borrow()
            .map(|guard: Ref<'_, WebViewNativeLifecycle>| guard.get_native_attached())
            .unwrap_or(false)
    })
}

/// Returns whether a deferred native WebView open is currently staged awaiting slide-up settle.
///
/// # Returns
///
/// - `bool` - `true` while a deferred open is pending attachment.
#[must_use]
pub(crate) fn has_pending_webview_sheet_open() -> bool {
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        cell.try_borrow()
            .map(|guard: Ref<'_, WebViewNativeLifecycle>| guard.has_pending_open())
            .unwrap_or(false)
    })
}

/// Returns cumulative `(native_open_count, native_frame_count, native_close_count)` dispatches emitted on this UI thread since the last history reset.
///
/// # Returns
///
/// - `(u64, u64, u64)` - Tuple of `(open_dispatches, frame_dispatches, close_dispatches)`.
#[must_use]
pub(crate) fn webview_sheet_native_dispatch_counts() -> (u64, u64, u64) {
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        cell.try_borrow()
            .map(|guard: Ref<'_, WebViewNativeLifecycle>| {
                (
                    guard.get_native_open_count(),
                    guard.get_native_frame_count(),
                    guard.get_native_close_count(),
                )
            })
            .unwrap_or((0, 0, 0))
    })
}

/// Returns the most recently synchronized embedded WebView `(bounds, opacity)` frame, or `None` after close.
///
/// # Returns
///
/// - `Option<(Rect, f32)>` - Last dispatched embedded WebView viewport rectangle and opacity.
#[must_use]
pub(crate) fn last_webview_sheet_frame() -> Option<(Rect, f32)> {
    LAST_WEBVIEW_FRAME.with(|cell: &RefCell<Option<(Rect, f32)>>| {
        cell.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<(Rect, f32)>>| *guard)
    })
}

/// Returns the most recently validated URL passed to `open_external_url` in this process.
///
/// # Returns
///
/// - `Option<String>` - Last external browser URL, if any.
#[must_use]
pub(crate) fn last_opened_external_url() -> Option<String> {
    safe_rwlock_read(&LAST_EXTERNAL_URL)
        .and_then(|guard: RwLockReadGuard<'_, Option<String>>| guard.clone())
}

/// Returns the currently active `(url, title)` pair opened via `open_webview_sheet_bridge`, or `None` after close.
///
/// # Returns
///
/// - `Option<(String, String)>` - Active WebView sheet URL and title, if open.
#[must_use]
pub(crate) fn active_webview_sheet_target() -> Option<(String, String)> {
    LAST_WEBVIEW_SHEET.with(|cell: &RefCell<Option<(String, String)>>| {
        cell.try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<(String, String)>>| guard.clone())
    })
}

/// Clears recorded `open_external_url`, notification, installer, and `open_webview_sheet_bridge` telemetry for isolated test runs.
pub(crate) fn clear_link_action_history() {
    if let Some(mut ext_guard) = safe_rwlock_write(&LAST_EXTERNAL_URL) {
        *ext_guard = None;
    }
    if let Some(mut notif_guard) = safe_rwlock_write(&LAST_PROGRESS_NOTIFICATION) {
        *notif_guard = None;
    }
    if let Some(mut inst_guard) = safe_rwlock_write(&LAST_INSTALL_PACKAGE_PATH) {
        *inst_guard = None;
    }
    LAST_WEBVIEW_SHEET.with(|cell: &RefCell<Option<(String, String)>>| {
        if let Ok(mut wv_guard) = cell.try_borrow_mut() {
            *wv_guard = None;
        }
    });
    LAST_WEBVIEW_FRAME.with(|cell: &RefCell<Option<(Rect, f32)>>| {
        if let Ok(mut frame_guard) = cell.try_borrow_mut() {
            *frame_guard = None;
        }
    });
    WEBVIEW_NATIVE_STATE.with(|cell: &RefCell<WebViewNativeLifecycle>| {
        if let Ok(mut state_guard) = cell.try_borrow_mut() {
            *state_guard = WebViewNativeLifecycle::default();
        }
    });
}

/// Sanitizes a pipe-delimited native-action header field by stripping delimiters and control characters.
///
/// # Arguments
///
/// - `&str` - Raw field text.
///
/// # Returns
///
/// - `String` - Single-line text safe for `|`-delimited host bridge headers.
#[must_use]
pub(crate) fn sanitize_native_header_field(raw: &str) -> String {
    raw.chars()
        .map(|ch: char| {
            if ch == '|' || ch == '\r' || ch == '\n' || ch == '\0' {
                ' '
            } else {
                ch
            }
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Formats `arg1` for `"notify"` and `"island"` native actions, appending an optional newline-delimited deep-link target route.
///
/// # Arguments
///
/// - `&str` - Notification title.
/// - `&str` - Optional deep-link URI opened when the notification is tapped.
///
/// # Returns
///
/// - `String` - Plain title when `target_route` is empty, otherwise `"{title}\n{target_route}"`.
#[must_use]
pub(crate) fn format_titled_notification_arg1(title: &str, target_route: &str) -> String {
    let clean_route: String = sanitize_native_header_field(target_route);
    if clean_route.is_empty() {
        return title.to_string();
    }
    let clean_title: String = title.replace(['\r', '\n', '\0'], " ");
    format!("{clean_title}\n{clean_route}")
}

/// Formats the `arg1` header string consumed by Android/iOS/HarmonyOS `notify_progress` bridges.
///
/// # Arguments
///
/// - `&str` - Stable notification identifier.
/// - `&str` - Notification title.
/// - `Option<u8>` - Optional completion percentage (`0..=100`); `None` encodes `-1`.
/// - `&str` - Lifecycle token (`"active"`, `"done"`, or `"cancel"`).
/// - `&str` - Optional deep-link target route navigated when the user taps the progress notification.
///
/// # Returns
///
/// - `String` - Formatted `"{id}|{pct}|{state}|{title}"` or `"{id}|{pct}|{state}|{title}|{target_route}"` bridge payload.
#[must_use]
pub(crate) fn format_progress_notification_header(
    id: &str,
    title: &str,
    progress_percent: Option<u8>,
    state_token: &str,
    target_route: &str,
) -> String {
    let clean_id: String = sanitize_native_header_field(id);
    let safe_id: &str = if clean_id.is_empty() {
        NOTIFY_PROGRESS_DEFAULT_ID
    } else {
        clean_id.as_str()
    };
    let clean_title: String = sanitize_native_header_field(title);
    let clean_route: String = sanitize_native_header_field(target_route);
    let pct: i32 = progress_percent.map_or(-1, |val: u8| i32::from(val.min(100)));
    if clean_route.is_empty() {
        format!("{safe_id}|{pct}|{state_token}|{clean_title}")
    } else {
        format!("{safe_id}|{pct}|{state_token}|{clean_title}|{clean_route}")
    }
}

/// Escapes `input` for safe embedding inside a double-quoted AppleScript string literal.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 text.
///
/// # Returns
///
/// - `String` - Escaped single-line AppleScript literal content.
#[cfg(target_os = "macos")]
#[must_use]
pub(crate) fn escape_applescript_string(input: &str) -> String {
    let mut out: String = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\r' | '\n' | '\0' => out.push(' '),
            other => out.push(other),
        }
    }
    out
}

/// Escapes `input` for safe embedding inside XML text nodes or attributes.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 text.
///
/// # Returns
///
/// - `String` - XML-escaped string.
#[cfg(target_os = "windows")]
#[must_use]
pub(crate) fn escape_xml_text(input: &str) -> String {
    let mut out: String = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str(CAP_XML_AMP),
            '<' => out.push_str(CAP_XML_LT),
            '>' => out.push_str(CAP_XML_GT),
            '"' => out.push_str(CAP_XML_QUOT),
            '\'' => out.push_str(CAP_XML_APOS),
            '\0' => {}
            other => out.push(other),
        }
    }
    out
}

/// Validates whether `path` points to a supported local OS installer filename without control characters.
///
/// # Arguments
///
/// - `&str` - Candidate local filesystem path.
///
/// # Returns
///
/// - `bool` - `true` when `path` is non-empty, control-free, and ends with a supported installer extension.
#[must_use]
pub(crate) fn is_supported_installer_path(path: &str) -> bool {
    let trimmed: &str = path.trim();
    if trimmed.is_empty()
        || trimmed
            .chars()
            .any(|ch: char| ch == '\0' || ch == '\r' || ch == '\n')
    {
        return false;
    }
    let lower: String = trimmed.to_ascii_lowercase();
    INSTALLER_ALLOWED_EXTS
        .iter()
        .any(|ext: &&str| lower.ends_with(ext))
}

/// Enqueues a sanitized deep-link target route triggered by a desktop OS notification click and wakes the host event loop.
///
/// # Arguments
///
/// - `&str` - Raw deep-link URI or relative route from the clicked OS notification.
///
/// # Returns
///
/// - `bool` - `true` when a non-empty sanitized route was queued.
#[cfg(any(target_os = "macos", target_os = "linux", test))]
pub(crate) fn enqueue_notification_click_route(route: &str) -> bool {
    let clean: String = sanitize_native_header_field(route);
    if clean.is_empty() {
        return false;
    }
    let queued: bool = if let Some(mut guard) = safe_rwlock_write(&PENDING_NOTIFICATION_ROUTES) {
        while guard.len() >= NOTIFICATION_CLICK_ROUTE_QUEUE_CAP {
            let _: Option<String> = guard.pop_front();
        }
        guard.push_back(clean);
        PENDING_NOTIFICATION_ROUTES_NONEMPTY.store(true, Ordering::Release);
        true
    } else {
        false
    };
    if queued {
        notify_frame_needed();
        #[cfg(target_os = "macos")]
        if !cfg!(test) {
            macos_post_wakeup_event();
        }
        #[cfg(target_os = "linux")]
        {
            let _: bool = linux_wake_active_event_loop();
        }
    }
    queued
}

/// Drains all pending deep-link target routes queued by desktop OS notification clicks in FIFO order.
///
/// # Returns
///
/// - `Vec<String>` - Ordered pending click-to-jump target routes (empty fast path when none are queued).
pub(crate) fn drain_pending_notification_click_routes() -> Vec<String> {
    if !PENDING_NOTIFICATION_ROUTES_NONEMPTY.load(Ordering::Acquire) {
        return Vec::new();
    }
    if let Some(mut guard) = safe_rwlock_write(&PENDING_NOTIFICATION_ROUTES) {
        let routes: Vec<String> = guard.drain(..).collect();
        PENDING_NOTIFICATION_ROUTES_NONEMPTY.store(!guard.is_empty(), Ordering::Release);
        routes
    } else {
        Vec::new()
    }
}

/// Checks whether the running macOS process is packaged inside an app bundle with a non-empty `CFBundleIdentifier`.
///
/// # Returns
///
/// - `bool` - `true` when `NSBundle.mainBundle.bundleIdentifier` is a non-empty string (`false` in unbundled CLI/tests).
#[cfg(target_os = "macos")]
#[must_use]
pub(crate) fn macos_has_app_bundle_id() -> bool {
    // SAFETY: Balanced Objective-C autorelease pool frame wrapping read-only `NSBundle` inspection.
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let bundle_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_NS_BUNDLE);
    let main_bundle: *mut c_void = if bundle_cls.is_null() {
        null_mut()
    } else {
        objc_send_ptr0(bundle_cls, objc_sel(MACOS_UN_OBJC_SEL_MAIN_BUNDLE))
    };
    let bid_ns: *mut c_void = if main_bundle.is_null() {
        null_mut()
    } else {
        objc_send_ptr0(main_bundle, objc_sel(MACOS_UN_OBJC_SEL_BUNDLE_IDENTIFIER))
    };
    let has_id: bool = if bid_ns.is_null() {
        false
    } else {
        let utf8_ptr: *const c_char =
            objc_send_ptr0(bid_ns, objc_sel(CAP_OBJC_SEL_UTF8_STRING)).cast::<c_char>();
        if utf8_ptr.is_null() {
            false
        } else {
            // SAFETY: `NSString.UTF8String` returns a valid NUL-terminated UTF-8 string while `pool` is live.
            let bid_str: &str = unsafe { CStr::from_ptr(utf8_ptr).to_str().unwrap_or("") };
            !bid_str.trim().is_empty()
        }
    };
    // SAFETY: Pops the autorelease pool pushed above.
    unsafe { objc_autoreleasePoolPop(pool) };
    has_id
}

/// Objective-C delegate callback handling macOS `UNUserNotificationCenter` notification clicks.
///
/// # Arguments
///
/// - `*mut c_void` - Delegate instance pointer (`self`).
/// - `*mut c_void` - Selector pointer (`_cmd`).
/// - `*mut c_void` - `UNUserNotificationCenter*` sender.
/// - `*mut c_void` - `UNNotificationResponse*` payload.
/// - `*mut c_void` - Objective-C completion block (`void (^)(void)`).
#[cfg(target_os = "macos")]
pub(crate) unsafe extern "C" fn macos_un_did_receive_response(
    _this: *mut c_void,
    _cmd: *mut c_void,
    _center: *mut c_void,
    response: *mut c_void,
    completion_handler: *mut c_void,
) {
    let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
        if !response.is_null() {
            let notif: *mut c_void =
                objc_send_ptr0(response, objc_sel(MACOS_UN_OBJC_SEL_NOTIFICATION));
            let req: *mut c_void = if notif.is_null() {
                null_mut()
            } else {
                objc_send_ptr0(notif, objc_sel(MACOS_UN_OBJC_SEL_REQUEST))
            };
            let content: *mut c_void = if req.is_null() {
                null_mut()
            } else {
                objc_send_ptr0(req, objc_sel(MACOS_UN_OBJC_SEL_CONTENT))
            };
            let user_info: *mut c_void = if content.is_null() {
                null_mut()
            } else {
                objc_send_ptr0(content, objc_sel(MACOS_UN_OBJC_SEL_USER_INFO))
            };
            if !user_info.is_null() {
                let key_ns: *mut c_void = macos_ns_string(MACOS_UN_USER_INFO_ROUTE_KEY);
                let val_ns: *mut c_void = if key_ns.is_null() {
                    null_mut()
                } else {
                    objc_send_ptr1(
                        user_info,
                        objc_sel(MACOS_UN_OBJC_SEL_OBJECT_FOR_KEY),
                        key_ns,
                    )
                };
                if !val_ns.is_null() {
                    let utf8_ptr: *const c_char =
                        objc_send_ptr0(val_ns, objc_sel(CAP_OBJC_SEL_UTF8_STRING)).cast::<c_char>();
                    if !utf8_ptr.is_null() {
                        // SAFETY: `NSString.UTF8String` is a valid NUL-terminated UTF-8 string for the active callback frame.
                        let route: String =
                            unsafe { CStr::from_ptr(utf8_ptr).to_string_lossy().into_owned() };
                        if !route.trim().is_empty() {
                            let app_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_NS_APPLICATION);
                            let app: *mut c_void = if app_cls.is_null() {
                                null_mut()
                            } else {
                                objc_send_ptr0(app_cls, objc_sel(MACOS_UN_OBJC_SEL_SHARED_APP))
                            };
                            if !app.is_null() {
                                objc_send_void_bool(
                                    app,
                                    objc_sel(MACOS_UN_OBJC_SEL_ACTIVATE_IGNORING),
                                    true,
                                );
                            }
                            let _: bool = enqueue_notification_click_route(&route);
                        }
                    }
                }
            }
        }
        if !completion_handler.is_null() {
            // SAFETY: `completion_handler` conforms to Apple's Objective-C `void (^)(void)` block literal ABI.
            unsafe {
                let block_ref: &MacOsObjCBlockLiteral =
                    &*completion_handler.cast::<MacOsObjCBlockLiteral>();
                if !block_ref.invoke.is_null() {
                    let invoke_fn: unsafe extern "C" fn(*mut c_void) = transmute(block_ref.invoke);
                    invoke_fn(completion_handler);
                }
            }
        }
    }));
}

/// Objective-C delegate callback allowing foreground macOS `UNUserNotificationCenter` banners and sounds to present.
///
/// # Arguments
///
/// - `*mut c_void` - Delegate instance pointer (`self`).
/// - `*mut c_void` - Selector pointer (`_cmd`).
/// - `*mut c_void` - `UNUserNotificationCenter*` sender.
/// - `*mut c_void` - Incoming `UNNotification*`.
/// - `*mut c_void` - Objective-C completion block (`void (^)(UNNotificationPresentationOptions)`).
#[cfg(target_os = "macos")]
pub(crate) unsafe extern "C" fn macos_un_will_present(
    _this: *mut c_void,
    _cmd: *mut c_void,
    _center: *mut c_void,
    _notification: *mut c_void,
    completion_handler: *mut c_void,
) {
    let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
        if !completion_handler.is_null() {
            // SAFETY: `completion_handler` conforms to Apple's Objective-C `void (^)(NSUInteger)` block literal ABI.
            unsafe {
                let block_ref: &MacOsObjCBlockLiteral =
                    &*completion_handler.cast::<MacOsObjCBlockLiteral>();
                if !block_ref.invoke.is_null() {
                    let invoke_fn: unsafe extern "C" fn(*mut c_void, usize) =
                        transmute(block_ref.invoke);
                    invoke_fn(completion_handler, MACOS_UN_PRESENT_OPTIONS);
                }
            }
        }
    }));
}

/// Lazily registers and installs the process-wide `EuvUserNotificationDelegate` singleton on `center`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `UNUserNotificationCenter*` pointer.
///
/// # Returns
///
/// - `bool` - `true` when the singleton delegate was installed.
#[cfg(target_os = "macos")]
pub(crate) fn macos_ensure_un_delegate(center: *mut c_void) -> bool {
    if center.is_null() {
        return false;
    }
    let delegate_addr: usize = *MACOS_UN_DELEGATE_INSTANCE.get_or_init(|| -> usize {
        let mut cls: *mut c_void = objc_class(MACOS_UN_DELEGATE_CLASS);
        if cls.is_null() {
            let super_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_NS_OBJECT);
            if super_cls.is_null() {
                return 0;
            }
            // SAFETY: Allocates and registers a unique Objective-C subclass once via `OnceLock`.
            unsafe {
                cls = objc_allocateClassPair(
                    super_cls,
                    MACOS_UN_DELEGATE_CLASS.as_ptr().cast::<c_char>(),
                    0,
                );
                if cls.is_null() {
                    return 0;
                }
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel(MACOS_UN_OBJC_SEL_DID_RECEIVE_RESP),
                    macos_un_did_receive_response as *const c_void,
                    MACOS_UN_OBJC_TYPES_CALLBACK.as_ptr().cast::<c_char>(),
                );
                let _: i8 = class_addMethod(
                    cls,
                    objc_sel(MACOS_UN_OBJC_SEL_WILL_PRESENT),
                    macos_un_will_present as *const c_void,
                    MACOS_UN_OBJC_TYPES_CALLBACK.as_ptr().cast::<c_char>(),
                );
                objc_registerClassPair(cls);
            }
        }
        let allocated: *mut c_void = objc_send_ptr0(cls, objc_sel(MACOS_UN_OBJC_SEL_ALLOC));
        if allocated.is_null() {
            return 0;
        }
        objc_send_ptr0(allocated, objc_sel(MACOS_UN_OBJC_SEL_INIT)) as usize
    });
    if delegate_addr == 0 {
        return false;
    }
    objc_send_void_ptr1(
        center,
        objc_sel(MACOS_UN_OBJC_SEL_SET_DELEGATE),
        delegate_addr as *mut c_void,
    );
    true
}

/// Dispatches a click-to-jump macOS notification via `UNUserNotificationCenter` when running inside a bundled `.app`.
///
/// # Arguments
///
/// - `&str` - Stable notification identifier.
/// - `&str` - Notification title.
/// - `&str` - Notification body.
/// - `&str` - Optional deep-link target route delivered on user click.
///
/// # Returns
///
/// - `bool` - `true` when submitted to `UNUserNotificationCenter`, or `false` when unbundled/unavailable (caller falls back to `osascript`).
#[cfg(target_os = "macos")]
pub(crate) fn macos_dispatch_un_notification(
    id: &str,
    title: &str,
    body: &str,
    target_route: &str,
) -> bool {
    if !macos_has_app_bundle_id() {
        return false;
    }
    let fw_handle: usize = *MACOS_UN_FRAMEWORK_HANDLE.get_or_init(|| -> usize {
        // SAFETY: Opens system `UserNotifications.framework` once for process lifetime.
        unsafe {
            dlopen(
                MACOS_UN_FRAMEWORK_PATH.as_ptr().cast::<c_char>(),
                MACOS_UN_RTLD_LAZY,
            ) as usize
        }
    });
    if fw_handle == 0 {
        return false;
    }
    // SAFETY: Balanced autorelease pool frame wrapping temporary Foundation/UserNotifications objects.
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let center_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_UN_CENTER);
    let content_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_UN_CONTENT);
    let request_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_UN_REQUEST);
    let center: *mut c_void = if center_cls.is_null() {
        null_mut()
    } else {
        objc_send_ptr0(center_cls, objc_sel(MACOS_UN_OBJC_SEL_CURRENT_CENTER))
    };
    let mut submitted: bool = false;
    if !center.is_null() && !content_cls.is_null() && !request_cls.is_null() {
        let _: bool = macos_ensure_un_delegate(center);
        if !MACOS_UN_AUTH_REQUESTED.swap(true, Ordering::AcqRel) {
            // SAFETY: `-[UNUserNotificationCenter requestAuthorizationWithOptions:completionHandler:]` accepts `(NSUInteger, nil)`.
            unsafe {
                let req_auth_fn: unsafe extern "C" fn(
                    *mut c_void,
                    *mut c_void,
                    usize,
                    *mut c_void,
                ) = transmute(objc_msgSend as *const ());
                req_auth_fn(
                    center,
                    objc_sel(MACOS_UN_OBJC_SEL_REQ_AUTH),
                    MACOS_UN_AUTH_OPTIONS,
                    null_mut(),
                );
            }
        }
        let alloc_content: *mut c_void =
            objc_send_ptr0(content_cls, objc_sel(MACOS_UN_OBJC_SEL_ALLOC));
        let content: *mut c_void = if alloc_content.is_null() {
            null_mut()
        } else {
            objc_send_ptr0(alloc_content, objc_sel(MACOS_UN_OBJC_SEL_INIT))
        };
        if !content.is_null() {
            let safe_title: &str = if title.trim().is_empty() {
                MACOS_UN_DEFAULT_TITLE
            } else {
                title
            };
            let title_ns: *mut c_void = macos_ns_string(safe_title);
            if !title_ns.is_null() {
                objc_send_void_ptr1(content, objc_sel(MACOS_UN_OBJC_SEL_SET_TITLE), title_ns);
            }
            let body_ns: *mut c_void = macos_ns_string(body);
            if !body_ns.is_null() {
                objc_send_void_ptr1(content, objc_sel(MACOS_UN_OBJC_SEL_SET_BODY), body_ns);
            }
            let sound_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_UN_SOUND);
            if !sound_cls.is_null() {
                let default_sound: *mut c_void =
                    objc_send_ptr0(sound_cls, objc_sel(MACOS_UN_OBJC_SEL_DEFAULT_SOUND));
                if !default_sound.is_null() {
                    objc_send_void_ptr1(
                        content,
                        objc_sel(MACOS_UN_OBJC_SEL_SET_SOUND),
                        default_sound,
                    );
                }
            }
            let clean_route: String = sanitize_native_header_field(target_route);
            if !clean_route.is_empty() {
                let dict_cls: *mut c_void = objc_class(MACOS_UN_OBJC_CLS_NS_DICTIONARY);
                let route_ns: *mut c_void = macos_ns_string(&clean_route);
                let key_ns: *mut c_void = macos_ns_string(MACOS_UN_USER_INFO_ROUTE_KEY);
                if !dict_cls.is_null() && !route_ns.is_null() && !key_ns.is_null() {
                    // SAFETY: `+[NSDictionary dictionaryWithObject:forKey:]` takes two non-null Foundation object pointers.
                    let user_info: *mut c_void = unsafe {
                        let dict_fn: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                        ) -> *mut c_void = transmute(objc_msgSend as *const ());
                        dict_fn(
                            dict_cls,
                            objc_sel(MACOS_UN_OBJC_SEL_DICT_WITH_OBJ_KEY),
                            route_ns,
                            key_ns,
                        )
                    };
                    if !user_info.is_null() {
                        objc_send_void_ptr1(
                            content,
                            objc_sel(MACOS_UN_OBJC_SEL_SET_USER_INFO),
                            user_info,
                        );
                    }
                }
            }
            let clean_id: String = sanitize_native_header_field(id);
            let safe_id: &str = if clean_id.is_empty() {
                NOTIFY_PROGRESS_DEFAULT_ID
            } else {
                clean_id.as_str()
            };
            let id_ns: *mut c_void = macos_ns_string(safe_id);
            if !id_ns.is_null() {
                // SAFETY: `+[UNNotificationRequest requestWithIdentifier:content:trigger:]` accepts `(NSString*, UNNotificationContent*, nil)`.
                let req: *mut c_void = unsafe {
                    let req_fn: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                    ) -> *mut c_void = transmute(objc_msgSend as *const ());
                    req_fn(
                        request_cls,
                        objc_sel(MACOS_UN_OBJC_SEL_REQ_WITH_ID),
                        id_ns,
                        content,
                        null_mut(),
                    )
                };
                if !req.is_null() {
                    // SAFETY: `-[UNUserNotificationCenter addNotificationRequest:withCompletionHandler:]` submits non-blocking with `nil` handler.
                    unsafe {
                        let add_fn: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                        ) = transmute(objc_msgSend as *const ());
                        add_fn(
                            center,
                            objc_sel(MACOS_UN_OBJC_SEL_ADD_REQUEST),
                            req,
                            null_mut(),
                        );
                    }
                    submitted = true;
                }
            }
            let _: *mut c_void = objc_send_ptr0(content, objc_sel(MACOS_UN_OBJC_SEL_RELEASE));
        }
    }
    // SAFETY: Pops the autorelease pool pushed above.
    unsafe { objc_autoreleasePoolPop(pool) };
    submitted
}

/// Escapes `input` for safe embedding inside a GVariant single-quoted string passed to `gdbus`.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 text.
///
/// # Returns
///
/// - `String` - Escaped single-line string safe inside `'...'` GVariant literals.
#[cfg(any(target_os = "linux", test))]
#[must_use]
pub(crate) fn escape_gdbus_string(input: &str) -> String {
    let mut out: String = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\r' | '\n' | '\0' => out.push(' '),
            other => out.push(other),
        }
    }
    out
}

/// Builds the full `gdbus call` argument list for `org.freedesktop.Notifications.Notify`.
///
/// # Arguments
///
/// - `&str` - Application display name.
/// - `u32` - Existing freedesktop notification ID to replace (`0` creates a new notification).
/// - `&str` - Notification summary/title.
/// - `&str` - Notification body text.
/// - `Option<u8>` - Optional progress percentage (`0..=100`).
/// - `bool` - Whether to register the clickable `default` action for click-to-jump routing.
/// - `&str` - Sanitized synchronous replacement tag (`x-canonical-private-synchronous`).
///
/// # Returns
///
/// - `Vec<String>` - Argument vector passed directly to `Command::new("gdbus")`.
#[cfg(any(target_os = "linux", test))]
#[must_use]
pub(crate) fn build_gdbus_notify_args(
    app_name: &str,
    replaces_id: u32,
    title: &str,
    body: &str,
    progress_percent: Option<u8>,
    has_click_route: bool,
    sync_tag: &str,
) -> Vec<String> {
    let actions: String = if has_click_route {
        format!("['{LINUX_DBUS_ACTION_DEFAULT_KEY}', '{LINUX_DBUS_ACTION_OPEN_LABEL}']")
    } else {
        "[]".to_string()
    };
    let clean_sync: String = escape_gdbus_string(&sanitize_native_header_field(sync_tag));
    let mut hint_parts: Vec<String> = Vec::new();
    if !clean_sync.is_empty() {
        hint_parts.push(format!(
            "'x-canonical-private-synchronous': <'{clean_sync}'>"
        ));
    }
    if let Some(pct) = progress_percent {
        hint_parts.push(format!("'value': <int32 {}>", pct.min(100)));
    }
    let hints: String = format!("{{{}}}", hint_parts.join(", "));
    vec![
        LINUX_GDBUS_ARG_CALL.to_string(),
        LINUX_GDBUS_ARG_SESSION.to_string(),
        LINUX_GDBUS_ARG_DEST.to_string(),
        LINUX_DBUS_NOTIF_DEST.to_string(),
        LINUX_GDBUS_ARG_OBJECT_PATH.to_string(),
        LINUX_DBUS_NOTIF_PATH.to_string(),
        LINUX_GDBUS_ARG_METHOD.to_string(),
        LINUX_DBUS_NOTIF_METHOD_NOTIFY.to_string(),
        format!("'{}'", escape_gdbus_string(app_name)),
        replaces_id.to_string(),
        "''".to_string(),
        format!("'{}'", escape_gdbus_string(title)),
        format!("'{}'", escape_gdbus_string(body)),
        actions,
        hints,
        "-1".to_string(),
    ]
}

/// Parses a single GVariant unsigned 32-bit integer token (`"uint32 42"` or `"42"`).
///
/// # Arguments
///
/// - `&str` - Raw GVariant integer token.
///
/// # Returns
///
/// - `Option<u32>` - Parsed `u32` value when valid.
#[cfg(any(target_os = "linux", test))]
#[must_use]
fn parse_gdbus_u32_token(token: &str) -> Option<u32> {
    let trimmed: &str = token.trim();
    let num_str: &str = trimmed
        .strip_prefix(LINUX_GDBUS_UINT32_PREFIX)
        .unwrap_or(trimmed)
        .trim();
    num_str.parse::<u32>().ok()
}

/// Parses the assigned freedesktop notification ID from `gdbus call ... Notify` stdout (e.g. `"(uint32 42,)"`).
///
/// # Arguments
///
/// - `&str` - Standard output captured from `gdbus call`.
///
/// # Returns
///
/// - `Option<u32>` - Positive notification ID when parseable.
#[cfg(any(target_os = "linux", test))]
#[must_use]
pub(crate) fn parse_gdbus_notify_id(output: &str) -> Option<u32> {
    let trimmed: &str = output.trim();
    let inner: &str = trimmed.strip_prefix('(')?.strip_suffix(')')?;
    let first: &str = inner.split(',').next()?;
    parse_gdbus_u32_token(first).filter(|id: &u32| *id > 0)
}

/// Parses an `ActionInvoked (uint32 ID, 'action_key')` line emitted by `gdbus monitor`.
///
/// # Arguments
///
/// - `&str` - Single stdout line from `gdbus monitor`.
///
/// # Returns
///
/// - `Option<(u32, String)>` - Tuple `(notification_id, action_key)` when matched.
#[cfg(any(target_os = "linux", test))]
#[must_use]
pub(crate) fn parse_gdbus_action_invoked(line: &str) -> Option<(u32, String)> {
    let marker_idx: usize = line.find(LINUX_DBUS_NOTIF_ACTION_INVOKED)?;
    let tail: &str = &line[marker_idx + LINUX_DBUS_NOTIF_ACTION_INVOKED.len()..];
    let open_idx: usize = tail.find('(')?;
    let close_idx: usize = tail.rfind(')')?;
    if close_idx <= open_idx {
        return None;
    }
    let inner: &str = &tail[open_idx + 1..close_idx];
    let (id_part, action_part): (&str, &str) = inner.split_once(',')?;
    let nid: u32 = parse_gdbus_u32_token(id_part).filter(|id: &u32| *id > 0)?;
    let raw_action: &str = action_part.trim();
    let unquoted: &str = raw_action
        .strip_prefix('\'')
        .and_then(|s: &str| s.strip_suffix('\''))
        .or_else(|| {
            raw_action
                .strip_prefix('"')
                .and_then(|s: &str| s.strip_suffix('"'))
        })
        .unwrap_or(raw_action);
    let action: String = unquoted.replace("\\'", "'").replace("\\\\", "\\");
    if action.is_empty() {
        None
    } else {
        Some((nid, action))
    }
}

/// Parses a `NotificationClosed (uint32 ID, uint32 reason)` line emitted by `gdbus monitor`.
///
/// # Arguments
///
/// - `&str` - Single stdout line from `gdbus monitor`.
///
/// # Returns
///
/// - `Option<(u32, u32)>` - Tuple `(notification_id, close_reason)` when matched.
#[cfg(any(target_os = "linux", test))]
#[must_use]
pub(crate) fn parse_gdbus_notification_closed(line: &str) -> Option<(u32, u32)> {
    let marker_idx: usize = line.find(LINUX_DBUS_NOTIF_CLOSED)?;
    let tail: &str = &line[marker_idx + LINUX_DBUS_NOTIF_CLOSED.len()..];
    let open_idx: usize = tail.find('(')?;
    let close_idx: usize = tail.rfind(')')?;
    if close_idx <= open_idx {
        return None;
    }
    let inner: &str = &tail[open_idx + 1..close_idx];
    let (id_part, reason_part): (&str, &str) = inner.split_once(',')?;
    let nid: u32 = parse_gdbus_u32_token(id_part).filter(|id: &u32| *id > 0)?;
    let reason: u32 = parse_gdbus_u32_token(reason_part)?;
    Some((nid, reason))
}

/// Ensures the singleton background Linux `gdbus monitor` thread is running to capture `ActionInvoked` notification clicks.
#[cfg(target_os = "linux")]
fn linux_ensure_gdbus_monitor() {
    if LINUX_GDBUS_MONITOR_STARTED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let spawned: Result<JoinHandle<()>, io::Error> = Builder::new()
        .name(LINUX_DBUS_MONITOR_THREAD_NAME.to_string())
        .spawn(|| {
            let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
                let mut child: Child = match Command::new(LINUX_CMD_GDBUS)
                    .args([
                        LINUX_GDBUS_ARG_MONITOR,
                        LINUX_GDBUS_ARG_SESSION,
                        LINUX_GDBUS_ARG_DEST,
                        LINUX_DBUS_NOTIF_DEST,
                        LINUX_GDBUS_ARG_OBJECT_PATH,
                        LINUX_DBUS_NOTIF_PATH,
                    ])
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null())
                    .spawn()
                {
                    Ok(proc_child) => proc_child,
                    Err(_) => return,
                };
                if let Some(stdout_pipe) = child.stdout.take() {
                    let reader: BufReader<ChildStdout> = BufReader::new(stdout_pipe);
                    for line_res in reader.lines() {
                        let Ok(line) = line_res else {
                            break;
                        };
                        if let Some((nid, _action_key)) = parse_gdbus_action_invoked(&line) {
                            let route_map: &RwLock<HashMap<u32, String>> =
                                LINUX_NOTIFICATION_ROUTES
                                    .get_or_init(|| RwLock::new(HashMap::new()));
                            let route_opt: Option<String> = safe_rwlock_write(route_map).and_then(
                                |mut map: RwLockWriteGuard<'_, HashMap<u32, String>>| {
                                    map.remove(&nid)
                                },
                            );
                            if let Some(route) = route_opt {
                                let _: bool = enqueue_notification_click_route(&route);
                            }
                        } else if let Some((nid, _reason)) = parse_gdbus_notification_closed(&line)
                        {
                            let route_map: &RwLock<HashMap<u32, String>> =
                                LINUX_NOTIFICATION_ROUTES
                                    .get_or_init(|| RwLock::new(HashMap::new()));
                            if let Some(mut map) = safe_rwlock_write(route_map) {
                                let _: Option<String> = map.remove(&nid);
                            }
                        }
                    }
                }
                let _: Result<ExitStatus, io::Error> = child.wait();
            }));
            LINUX_GDBUS_MONITOR_STARTED.store(false, Ordering::Release);
        });
    if spawned.is_err() {
        LINUX_GDBUS_MONITOR_STARTED.store(false, Ordering::Release);
    }
}

/// Spawns a non-blocking desktop OS notification representing download/update progress or completion.
///
/// # Arguments
///
/// - `&str` - Stable notification identifier.
/// - `&str` - Notification title.
/// - `&str` - Notification body.
/// - `Option<u8>` - Optional completion percentage (`0..=100`).
/// - `bool` - Whether the operation is still ongoing.
/// - `&str` - Optional deep-link target route navigated when the notification is clicked.
///
/// # Returns
///
/// - `bool` - `true` when a desktop notification command or native request was dispatched.
#[cfg(not(target_arch = "wasm32"))]
fn send_desktop_progress_notification(
    id: &str,
    title: &str,
    body: &str,
    progress_percent: Option<u8>,
    ongoing: bool,
    target_route: &str,
) -> bool {
    if cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some() {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        let allow_banner: bool = !ongoing
            || matches!(
                progress_percent,
                None | Some(0) | Some(25) | Some(50) | Some(75) | Some(100)
            );
        if !allow_banner {
            return true;
        }
        if macos_dispatch_un_notification(id, title, body, target_route) {
            return true;
        }
        let script: String = format!(
            "display notification \"{}\" with title \"{}\"",
            escape_applescript_string(body),
            escape_applescript_string(title),
        );
        Command::new(OS_CMD_OSASCRIPT)
            .args([OS_CMD_OSASCRIPT_EVAL, script.as_str()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok()
    }
    #[cfg(target_os = "linux")]
    {
        let _: bool = ongoing;
        let clean_id: String = sanitize_native_header_field(id);
        let title_owned: String = title.to_string();
        let body_owned: String = body.to_string();
        let clean_route: String = sanitize_native_header_field(target_route);
        let has_route: bool = !clean_route.is_empty();
        Builder::new()
            .name(LINUX_DBUS_NOTIFY_THREAD_NAME.to_string())
            .spawn(move || {
                let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
                    if has_route {
                        linux_ensure_gdbus_monitor();
                    }
                    let replace_map: &RwLock<HashMap<String, u32>> =
                        LINUX_NOTIFICATION_REPLACE_IDS.get_or_init(|| RwLock::new(HashMap::new()));
                    let prev_id: u32 = if clean_id.is_empty() {
                        0
                    } else {
                        safe_rwlock_read(replace_map)
                            .and_then(|map: RwLockReadGuard<'_, HashMap<String, u32>>| {
                                map.get(&clean_id).copied()
                            })
                            .unwrap_or(0)
                    };
                    let args: Vec<String> = build_gdbus_notify_args(
                        OS_NOTIFY_APP_NAME,
                        prev_id,
                        &title_owned,
                        &body_owned,
                        progress_percent,
                        has_route,
                        &clean_id,
                    );
                    if let Ok(out) = Command::new(LINUX_CMD_GDBUS)
                        .args(&args)
                        .stdin(Stdio::null())
                        .stderr(Stdio::null())
                        .output()
                        && out.status.success()
                    {
                        let stdout_text: Cow<'_, str> = String::from_utf8_lossy(&out.stdout);
                        if let Some(nid) = parse_gdbus_notify_id(stdout_text.as_ref()) {
                            if !clean_id.is_empty()
                                && let Some(mut rmap) = safe_rwlock_write(replace_map)
                            {
                                if rmap.len() >= LINUX_NOTIF_ROUTE_MAP_CAP {
                                    rmap.clear();
                                }
                                let _: Option<u32> = rmap.insert(clean_id.clone(), nid);
                            }
                            if has_route {
                                let route_map: &RwLock<HashMap<u32, String>> =
                                    LINUX_NOTIFICATION_ROUTES
                                        .get_or_init(|| RwLock::new(HashMap::new()));
                                if let Some(mut map) = safe_rwlock_write(route_map) {
                                    if map.len() >= LINUX_NOTIF_ROUTE_MAP_CAP {
                                        map.clear();
                                    }
                                    let _: Option<String> = map.insert(nid, clean_route.clone());
                                }
                            }
                        }
                        return;
                    }
                    let sync_hint: String =
                        format!("string:x-canonical-private-synchronous:{clean_id}");
                    if has_route {
                        let mut wait_cmd: Command = Command::new(OS_CMD_NOTIFY_SEND);
                        let _: &mut Command = wait_cmd
                            .arg(LINUX_NOTIFY_SEND_ARG_WAIT)
                            .arg(LINUX_NOTIFY_SEND_ARG_ACTION)
                            .arg("-a")
                            .arg(OS_NOTIFY_APP_NAME)
                            .arg("-h")
                            .arg(&sync_hint);
                        if let Some(pct) = progress_percent {
                            let _: &mut Command = wait_cmd
                                .arg("-h")
                                .arg(format!("int:value:{}", pct.min(100)));
                        }
                        if let Ok(out) = wait_cmd
                            .arg(&title_owned)
                            .arg(&body_owned)
                            .stdin(Stdio::null())
                            .stderr(Stdio::null())
                            .output()
                            && out.status.success()
                        {
                            let clicked: String =
                                String::from_utf8_lossy(&out.stdout).trim().to_string();
                            if clicked == LINUX_DBUS_ACTION_DEFAULT_KEY {
                                let _: bool = enqueue_notification_click_route(&clean_route);
                            }
                            return;
                        }
                    }
                    let mut cmd: Command = Command::new(OS_CMD_NOTIFY_SEND);
                    let _: &mut Command = cmd
                        .arg("-a")
                        .arg(OS_NOTIFY_APP_NAME)
                        .arg("-h")
                        .arg(sync_hint);
                    if let Some(pct) = progress_percent {
                        let _: &mut Command =
                            cmd.arg("-h").arg(format!("int:value:{}", pct.min(100)));
                    }
                    let _: Result<Child, io::Error> = cmd
                        .arg(&title_owned)
                        .arg(&body_owned)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .spawn();
                }));
            })
            .is_ok()
    }
    #[cfg(target_os = "windows")]
    {
        let step_match: bool = progress_percent.is_none_or(|pct: u8| {
            let edge: bool = pct == 0 || pct == 100;
            edge || pct.is_multiple_of(10)
        });
        let allow_toast: bool = !ongoing || step_match;
        if !allow_toast {
            return true;
        }
        let val_str: String = progress_percent.map_or_else(
            || OS_WIN_TOAST_INDETERMINATE.to_string(),
            |pct: u8| format!("{:.2}", f64::from(pct.min(100)) / 100.0),
        );
        let tag: String = sanitize_native_header_field(id)
            .chars()
            .filter(|ch: &char| ch.is_ascii_alphanumeric())
            .take(16)
            .collect();
        let safe_tag: &str = if tag.is_empty() {
            OS_WIN_TOAST_DEFAULT_TAG
        } else {
            tag.as_str()
        };
        let clean_route: String = sanitize_native_header_field(target_route);
        let toast_open: String = if clean_route.is_empty() {
            "<toast>".to_string()
        } else {
            format!(
                "<toast activationType='protocol' launch='{}'>",
                escape_xml_text(&clean_route)
            )
        };
        let xml: String = format!(
            "{toast_open}<visual><binding template='ToastGeneric'><text>{}</text><text>{}</text><progress value='{}'/></binding></visual></toast>",
            escape_xml_text(title),
            escape_xml_text(body),
            val_str,
        );
        let ps: String = format!(
            "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; $doc = New-Object Windows.Data.Xml.Dom.XmlDocument; $doc.LoadXml(\"{}\"); $t = New-Object Windows.UI.Notifications.ToastNotification $doc; $t.Tag = '{safe_tag}'; $t.Group = 'euv'; [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Euv').Show($t);",
            xml.replace('"', "`\""),
        );
        Command::new(OS_CMD_POWERSHELL)
            .args([
                OS_PS_NO_PROFILE,
                OS_PS_NON_INTERACTIVE,
                OS_PS_WINDOW_STYLE,
                OS_PS_HIDDEN,
                OS_PS_COMMAND,
                ps.as_str(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .is_ok()
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _: (&str, &str, &str, Option<u8>, bool, &str) =
            (id, title, body, progress_percent, ongoing, target_route);
        false
    }
}

/// Dispatches a standard OS notification through Web or desktop fallbacks when no native bridge consumed `"notify"`.
///
/// # Arguments
///
/// - `&str` - Stable notification identifier.
/// - `&str` - Notification title.
/// - `&str` - Notification body text.
/// - `bool` - Whether alert sound is suppressed.
/// - `&str` - Optional deep-link target route navigated when clicked.
///
/// # Returns
///
/// - `bool` - `true` when delivered by a browser or desktop notification surface.
pub(crate) fn send_system_notification_fallback(
    id: &str,
    title: &str,
    body: &str,
    silent: bool,
    target_route: &str,
) -> bool {
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_send_notification(id, title, body, silent, target_route)
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: (&str, bool) = (id, silent);
        let payload: String = if target_route.trim().is_empty() {
            format!("{title}\0{body}")
        } else {
            format!(
                "{title}\0{body}\0{}",
                sanitize_native_header_field(target_route)
            )
        };
        GuestSdkHost::host_notify(payload.as_bytes())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _: bool = silent;
        send_desktop_progress_notification(id, title, body, None, false, target_route)
    }
}

/// Emits or updates a cross-platform OS notification-bar progress entry.
///
/// # Arguments
///
/// - `&str` - Stable notification identifier.
/// - `&str` - Notification heading.
/// - `&str` - Notification status body.
/// - `Option<u8>` - Optional completion percentage (`0..=100`); `None` denotes indeterminate.
/// - `bool` - `true` while downloading/verifying; `false` on completion or failure.
/// - `Option<&str>` - Optional deep-link URI navigated when the user taps the notification.
///
/// # Returns
///
/// - `bool` - `true` when dispatched to a host bridge, OS launcher, browser API, or recorded in headless/test mode.
pub(crate) fn send_progress_notification(
    id: &str,
    title: &str,
    body: &str,
    progress_percent: Option<u8>,
    ongoing: bool,
    target_route: Option<&str>,
) -> bool {
    let clamped: Option<u8> = progress_percent.map(|pct: u8| pct.min(100));
    let clean_route: String = target_route
        .map(sanitize_native_header_field)
        .unwrap_or_default();
    if let Some(mut guard) = safe_rwlock_write(&LAST_PROGRESS_NOTIFICATION) {
        *guard = Some((
            id.to_string(),
            title.to_string(),
            body.to_string(),
            clamped,
            ongoing,
            clean_route.clone(),
        ));
    }
    let state_token: &str = if ongoing {
        NOTIFY_PROGRESS_STATE_ACTIVE
    } else {
        NOTIFY_PROGRESS_STATE_DONE
    };
    let header: String =
        format_progress_notification_header(id, title, clamped, state_token, &clean_route);
    let bridge_ok: bool = dispatch_native_action(NATIVE_ACTION_NOTIFY_PROGRESS, &header, body);
    if bridge_ok {
        return true;
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_notify_progress(id, title, body, clamped, ongoing, &clean_route)
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let payload: String = if clean_route.is_empty() {
            format!("{title}\0{body}")
        } else {
            format!("{title}\0{body}\0{clean_route}")
        };
        GuestSdkHost::host_notify(payload.as_bytes())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let desktop_ok: bool =
            send_desktop_progress_notification(id, title, body, clamped, ongoing, &clean_route);
        desktop_ok || cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some()
    }
}

/// Cancels an active progress notification identified by `id`.
///
/// # Arguments
///
/// - `&str` - Stable notification identifier.
///
/// # Returns
///
/// - `bool` - `true` when a cancel action was dispatched or recorded.
pub(crate) fn cancel_progress_notification(id: &str) -> bool {
    if let Some(mut guard) = safe_rwlock_write(&LAST_PROGRESS_NOTIFICATION) {
        *guard = None;
    }
    let header: String =
        format_progress_notification_header(id, "", None, NOTIFY_PROGRESS_STATE_CANCEL, "");
    let bridge_ok: bool = dispatch_native_action(NATIVE_ACTION_NOTIFY_PROGRESS, &header, "");
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        web_cancel_progress_notification();
        let _: bool = bridge_ok;
        true
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: bool = bridge_ok;
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        bridge_ok || cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some()
    }
}

/// Launches the host OS installer or handler for a downloaded local package file.
///
/// # Arguments
///
/// - `&str` - Local filesystem path to a downloaded installer (`.dmg`, `.pkg`, `.exe`, `.msi`, `.deb`, `.apk`).
///
/// # Returns
///
/// - `bool` - `true` when the path passed validation and was accepted by the host bridge or OS launcher.
pub(crate) fn install_local_package(path: &str) -> bool {
    let trimmed: &str = path.trim();
    if !is_supported_installer_path(trimmed) {
        return false;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if !Path::new(trimmed).is_file() {
        return false;
    }
    if let Some(mut guard) = safe_rwlock_write(&LAST_INSTALL_PACKAGE_PATH) {
        *guard = Some(trimmed.to_string());
    }
    let bridge_ok: bool = dispatch_native_action(NATIVE_ACTION_INSTALL_PACKAGE, trimmed, "");
    #[cfg(target_arch = "wasm32")]
    {
        bridge_ok
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if bridge_ok {
            return true;
        }
        let desktop_ok: bool = open_external_url_desktop(trimmed);
        desktop_ok || cfg!(test) || env::var_os(ENV_EUV_HEADLESS).is_some()
    }
}
