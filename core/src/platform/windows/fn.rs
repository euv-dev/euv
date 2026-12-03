use super::*;

#[link(name = "kernel32")]
unsafe extern "system" {
    /// Retrieves a module handle for the specified loaded module.
    ///
    /// # Arguments
    ///
    /// - `*const u16` - Optional UTF-16 module name.
    ///
    /// # Returns
    ///
    /// - `isize` - Module `HMODULE` handle.
    fn GetModuleHandleW(module_name: *const u16) -> isize;
    /// Resolves an exported function pointer from a loaded DLL module.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Module `HMODULE` handle.
    /// - `*const u8` - Null-terminated ASCII export name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Function pointer or null.
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
    /// Queries Windows AC/battery power and Battery Saver status.
    ///
    /// # Arguments
    ///
    /// - `*mut Win32SystemPowerStatus` - Output power status struct.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn GetSystemPowerStatus(status: *mut Win32SystemPowerStatus) -> i32;
    /// Dynamically loads a Windows DLL by UTF-16 module name.
    ///
    /// # Arguments
    ///
    /// - `*const u16` - Null-terminated UTF-16 DLL path or name.
    ///
    /// # Returns
    ///
    /// - `isize` - Loaded `HMODULE` or `0`.
    fn LoadLibraryW(lib_file_name: *const u16) -> isize;
    /// Creates a high-resolution Windows 10+ waitable timer breaking the 15.625ms scheduler quantum cap.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Optional security attributes (`null`).
    /// - `*const u16` - Optional timer name (`null`).
    /// - `u32` - Creation flags (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`).
    /// - `u32` - Desired access mask (`TIMER_ALL_ACCESS`).
    ///
    /// # Returns
    ///
    /// - `isize` - Waitable timer `HANDLE` or `0`.
    fn CreateWaitableTimerExW(
        timer_attributes: *const c_void,
        timer_name: *const u16,
        flags: u32,
        desired_access: u32,
    ) -> isize;
    /// Arms a waitable timer with relative 100-nanosecond due time.
    ///
    /// # Arguments
    ///
    /// - `isize` - Waitable timer `HANDLE`.
    /// - `*const i64` - Negative relative due time in 100-nanosecond units.
    /// - `i32` - Repeat period in milliseconds (`0` for one-shot).
    /// - `*const c_void` - Optional completion routine (`null`).
    /// - `*mut c_void` - Optional routine argument (`null_mut`).
    /// - `i32` - Resume flag (`0`).
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn SetWaitableTimer(
        timer: isize,
        due_time: *const i64,
        period: i32,
        completion_routine: *const c_void,
        arg_to_completion_routine: *mut c_void,
        resume: i32,
    ) -> i32;
    /// Blocks until `handle` becomes signaled or `milliseconds` elapses.
    ///
    /// # Arguments
    ///
    /// - `isize` - Kernel waitable `HANDLE`.
    /// - `u32` - Timeout in milliseconds (`WIN32_WAIT_INFINITE`).
    ///
    /// # Returns
    ///
    /// - `u32` - Wait status code.
    fn WaitForSingleObject(handle: isize, milliseconds: u32) -> u32;
}

#[link(name = "winmm")]
unsafe extern "system" {
    /// Requests minimum system multimedia timer resolution in milliseconds (`1` ms for 240/360/480Hz+ pacing).
    ///
    /// # Arguments
    ///
    /// - `u32` - Requested timer resolution in milliseconds.
    ///
    /// # Returns
    ///
    /// - `u32` - `TIMERR_NOERROR` (`0`) on success.
    fn timeBeginPeriod(period: u32) -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    /// Registers a Win32 window class.
    ///
    /// # Arguments
    ///
    /// - `*const WndClassExW` - Window class descriptor.
    ///
    /// # Returns
    ///
    /// - `u16` - Class atom.
    fn RegisterClassExW(wc: *const WndClassExW) -> u16;
    /// Computes outer window dimensions required for a requested client rectangle.
    ///
    /// # Arguments
    ///
    /// - `*mut Win32Rect` - In-out client/window rectangle.
    /// - `u32` - Window style flags.
    /// - `i32` - Non-zero when window has a menu bar.
    /// - `u32` - Extended window style flags.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn AdjustWindowRectEx(rect: *mut Win32Rect, style: u32, menu: i32, ex_style: u32) -> i32;
    /// Retrieves a window's client-area bounding rectangle.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `*mut Win32Rect` - Output client rectangle.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn GetClientRect(hwnd: isize, rect: *mut Win32Rect) -> i32;
    /// Retrieves the style flags of a Win32 window.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `i32` - Index (`GWL_STYLE`).
    ///
    /// # Returns
    ///
    /// - `i32` - Style flags.
    fn GetWindowLongW(hwnd: isize, index: i32) -> i32;
    /// Replaces a 32-bit window style attribute (`GWL_STYLE`).
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `i32` - Index (`GWL_STYLE`).
    /// - `i32` - New style flags.
    ///
    /// # Returns
    ///
    /// - `i32` - Previous style flags.
    fn SetWindowLongW(hwnd: isize, index: i32, new_long: i32) -> i32;
    /// Captures restored windowed geometry before entering borderless fullscreen.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `*mut Win32WindowPlacement` - Output placement struct.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn GetWindowPlacement(hwnd: isize, lpwndpl: *mut Win32WindowPlacement) -> i32;
    /// Restores saved windowed geometry after exiting borderless fullscreen.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `*const Win32WindowPlacement` - Saved placement struct.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn SetWindowPlacement(hwnd: isize, lpwndpl: *const Win32WindowPlacement) -> i32;
    /// Resolves the `HMONITOR` hosting `hwnd` for per-monitor refresh rate and fullscreen bounds.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `u32` - Fallback flag (`MONITOR_DEFAULTTONEAREST`).
    ///
    /// # Returns
    ///
    /// - `isize` - `HMONITOR` handle or `0`.
    fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
    /// Queries per-monitor display bounds and GDI device name (`sz_device`).
    ///
    /// # Arguments
    ///
    /// - `isize` - Target `HMONITOR`.
    /// - `*mut Win32MonitorInfoExW` - In-out `MONITORINFOEXW` struct with `cb_size` populated.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn GetMonitorInfoW(h_monitor: isize, lpmi: *mut Win32MonitorInfoExW) -> i32;
    /// Queries active monitor display settings including exact vertical refresh rate (`dm_display_frequency`).
    ///
    /// # Arguments
    ///
    /// - `*const u16` - Null-terminated UTF-16 GDI display device name (or null for primary).
    /// - `u32` - Mode index (`ENUM_CURRENT_SETTINGS`).
    /// - `*mut Win32DevModeW` - In-out `DEVMODEW` struct with `dm_size` populated.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn EnumDisplaySettingsW(
        lpsz_device_name: *const u16,
        i_mode_num: u32,
        lp_dev_mode: *mut Win32DevModeW,
    ) -> i32;
    /// Marks a window's client rectangle valid after handling `WM_PAINT`.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `*const Win32Rect` - Optional rectangle or null for entire client area.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn ValidateRect(hwnd: isize, rect: *const Win32Rect) -> i32;
    /// Queries the instantaneous pressed state of a virtual key.
    ///
    /// # Arguments
    ///
    /// - `i32` - Win32 `VK_*` key code.
    ///
    /// # Returns
    ///
    /// - `i16` - Key state bitmask (high bit set when pressed).
    fn GetKeyState(virtual_key: i32) -> i16;
    /// Creates a native Win32 window.
    ///
    /// # Arguments
    ///
    /// - `u32` - Extended window style.
    /// - `*const u16` - Window class name.
    /// - `*const u16` - Window title.
    /// - `u32` - Window style.
    /// - `i32` - X position.
    /// - `i32` - Y position.
    /// - `i32` - Outer width.
    /// - `i32` - Outer height.
    /// - `isize` - Parent `HWND`.
    /// - `isize` - Menu `HMENU`.
    /// - `isize` - Module `HINSTANCE`.
    /// - `*mut c_void` - Optional creation parameter.
    ///
    /// # Returns
    ///
    /// - `isize` - Created `HWND` or `0`.
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        value_x: i32,
        value_y: i32,
        width: i32,
        height: i32,
        parent: isize,
        menu: isize,
        instance: isize,
        param: *mut c_void,
    ) -> isize;
    /// Default Win32 window procedure.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `u32` - Message ID.
    /// - `usize` - `WPARAM`.
    /// - `isize` - `LPARAM`.
    ///
    /// # Returns
    ///
    /// - `isize` - `LRESULT`.
    fn DefWindowProcW(hwnd: isize, msg: u32, w_param: usize, l_param: isize) -> isize;
    /// Shows or hides a Win32 window.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `i32` - Show command (`SW_SHOW` / `SW_HIDE`).
    ///
    /// # Returns
    ///
    /// - `i32` - Previous visibility state.
    fn ShowWindow(hwnd: isize, cmd_show: i32) -> i32;
    /// Updates a Win32 window title.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `*const u16` - Null-terminated UTF-16 title.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn SetWindowTextW(hwnd: isize, text: *const u16) -> i32;
    /// Updates Win32 window size, position, or z-order.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `isize` - Z-order target.
    /// - `i32` - X coordinate.
    /// - `i32` - Y coordinate.
    /// - `i32` - Outer width.
    /// - `i32` - Outer height.
    /// - `u32` - `SWP_*` flags.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn SetWindowPos(
        hwnd: isize,
        insert_after: isize,
        value_x: i32,
        value_y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    /// Destroys a Win32 window.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn DestroyWindow(hwnd: isize) -> i32;
    /// Acquires a GDI device context for a window client area.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    ///
    /// # Returns
    ///
    /// - `isize` - Device context `HDC`.
    fn GetDC(hwnd: isize) -> isize;
    /// Releases a window device context.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    /// - `isize` - Device context `HDC`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero if released.
    fn ReleaseDC(hwnd: isize, hdc: isize) -> i32;
    /// Queries per-window DPI on Windows 10+.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    ///
    /// # Returns
    ///
    /// - `u32` - Dots per inch (default `96`).
    fn GetDpiForWindow(hwnd: isize) -> u32;
    /// Non-blockingly inspects the thread message queue.
    ///
    /// # Arguments
    ///
    /// - `*mut Win32Msg` - Output message buffer.
    /// - `isize` - Optional target `HWND`.
    /// - `u32` - Minimum message ID.
    /// - `u32` - Maximum message ID.
    /// - `u32` - Removal flags (`PM_REMOVE`).
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero when a message was retrieved.
    fn PeekMessageW(
        msg: *mut Win32Msg,
        hwnd: isize,
        filter_min: u32,
        filter_max: u32,
        remove_msg: u32,
    ) -> i32;
    /// Translates virtual-key messages into character messages.
    ///
    /// # Arguments
    ///
    /// - `*const Win32Msg` - Retrieved message.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero if translated.
    fn TranslateMessage(msg: *const Win32Msg) -> i32;
    /// Dispatches a message to the window's `WndProc`.
    ///
    /// # Arguments
    ///
    /// - `*const Win32Msg` - Retrieved message.
    ///
    /// # Returns
    ///
    /// - `isize` - `LRESULT` from `WndProc`.
    fn DispatchMessageW(msg: *const Win32Msg) -> isize;
    /// Suspends the current thread with zero CPU usage until a new Win32 message enters the thread queue.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn WaitMessage() -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    /// Sets the bitmap stretching mode on a Win32 device context (e.g. `HALFTONE`).
    ///
    /// # Arguments
    ///
    /// - `isize` - Destination `HDC`.
    /// - `i32` - Stretch mode constant (`STRETCH_HALFTONE`).
    ///
    /// # Returns
    ///
    /// - `i32` - Previous stretch mode or zero on failure.
    fn SetStretchBltMode(hdc: isize, mode: i32) -> i32;
    /// Queries a device-specific capability such as vertical display refresh rate (`VREFRESH`).
    ///
    /// # Arguments
    ///
    /// - `isize` - Target device context `HDC`.
    /// - `i32` - Capability index constant.
    ///
    /// # Returns
    ///
    /// - `i32` - Queried capability value.
    fn GetDeviceCaps(hdc: isize, index: i32) -> i32;
    /// Copies exact 1:1 pixel rows from a top-down DIB directly to a Win32 device context with zero GDI resampling.
    ///
    /// # Arguments
    ///
    /// - `isize` - Destination `HDC`.
    /// - `i32` - Destination X coordinate.
    /// - `i32` - Destination Y coordinate.
    /// - `u32` - Exact width in physical pixels.
    /// - `u32` - Exact height in physical pixels.
    /// - `i32` - Source X coordinate.
    /// - `i32` - Source Y coordinate.
    /// - `u32` - Starting scanline index.
    /// - `u32` - Number of scanlines in `bits`.
    /// - `*const c_void` - Pixel data pointer.
    /// - `*const BitmapInfo` - DIB header descriptor.
    /// - `u32` - Color table usage (`DIB_RGB_COLORS`).
    ///
    /// # Returns
    ///
    /// - `i32` - Scanlines copied.
    fn SetDIBitsToDevice(
        hdc: isize,
        x_dest: i32,
        y_dest: i32,
        width: u32,
        height: u32,
        x_src: i32,
        y_src: i32,
        start_scan: u32,
        scan_lines: u32,
        bits: *const c_void,
        lpbmi: *const BitmapInfo,
        color_use: u32,
    ) -> i32;
    /// Copies pixel rows from a top-down DIB directly to a Win32 device context.
    ///
    /// # Arguments
    ///
    /// - `isize` - Destination `HDC`.
    /// - `i32` - Destination X.
    /// - `i32` - Destination Y.
    /// - `i32` - Destination width.
    /// - `i32` - Destination height.
    /// - `i32` - Source X.
    /// - `i32` - Source Y.
    /// - `i32` - Source width.
    /// - `i32` - Source height.
    /// - `*const c_void` - Pixel data pointer.
    /// - `*const BitmapInfo` - DIB header descriptor.
    /// - `u32` - Color table usage.
    /// - `u32` - Raster operation (`SRCCOPY`).
    ///
    /// # Returns
    ///
    /// - `i32` - Scanlines copied.
    fn StretchDIBits(
        hdc: isize,
        x_dest: i32,
        y_dest: i32,
        dest_width: i32,
        dest_height: i32,
        x_src: i32,
        y_src: i32,
        src_width: i32,
        src_height: i32,
        bits: *const c_void,
        lpbmi: *const BitmapInfo,
        usage: u32,
        rop: u32,
    ) -> i32;
}

/// Requests 1ms Windows multimedia timer resolution once per process so frame sleeps never stall at 15.625ms (64 FPS).
///
/// # Returns
///
/// - `bool` - `true` when `timeBeginPeriod(1)` succeeded.
pub fn win32_enable_high_res_timer() -> bool {
    *WIN32_HIGH_RES_TIMER_INIT.get_or_init(|| -> bool {
        // SAFETY: Standard Win32 multimedia timer resolution request.
        unsafe { timeBeginPeriod(1) == 0 }
    })
}

/// Sleeps for `duration_us` microseconds using a cached high-resolution `CreateWaitableTimerExW` handle (`CREATE_WAITABLE_TIMER_HIGH_RESOLUTION`).
///
/// # Arguments
///
/// - `u64` - Sleep duration in microseconds.
pub fn win32_sleep_precise_us(duration_us: u64) {
    if duration_us == 0 {
        return;
    }
    let _: bool = win32_enable_high_res_timer();
    let timer_handle: isize = WIN32_WAITABLE_TIMER
        .try_with(|slot: &Cell<isize>| -> isize {
            let existing: isize = slot.get();
            if existing != 0 {
                return existing;
            }
            // SAFETY: Allocates a thread-local high-resolution waitable timer with standard Win32 flags.
            let created: isize = unsafe {
                let hi: isize = CreateWaitableTimerExW(
                    null(),
                    null(),
                    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                    TIMER_ALL_ACCESS,
                );
                if hi != 0 {
                    hi
                } else {
                    CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS)
                }
            };
            slot.set(created);
            created
        })
        .unwrap_or(0);
    if timer_handle == 0 {
        return;
    }
    let due_time_100ns: i64 = -((duration_us.min(60_000_000) as i64).saturating_mul(10));
    // SAFETY: Arms and waits on the live thread-local waitable timer handle.
    unsafe {
        if SetWaitableTimer(timer_handle, &due_time_100ns, 0, null(), null_mut(), 0) != 0 {
            let _: u32 = WaitForSingleObject(timer_handle, WIN32_WAIT_INFINITE);
        }
    }
}

/// Probes `dxgi.dll` once per process for DXGI 1.6 waitable swapchain and `ALLOW_TEARING` capability.
///
/// # Returns
///
/// - `Win32DxgiSwapChainConfig` - Resolved waitable swapchain and VRR tearing flags.
#[must_use]
pub fn win32_probe_dxgi_swapchain_config() -> Win32DxgiSwapChainConfig {
    *WIN32_DXGI_SWAPCHAIN_CONFIG.get_or_init(|| -> Win32DxgiSwapChainConfig {
        let dxgi_wide: Vec<u16> = win32_wide(WIN32_DLL_DXGI);
        // SAFETY: Loads `dxgi.dll` once and checks for `CreateDXGIFactory1` export.
        let dxgi_ok: bool = unsafe {
            let mut module: isize = GetModuleHandleW(dxgi_wide.as_ptr());
            if module == 0 {
                module = LoadLibraryW(dxgi_wide.as_ptr());
            }
            if module == 0 {
                false
            } else {
                !GetProcAddress(
                    module as *mut c_void,
                    WIN32_SYM_CREATE_DXGI_FACTORY1.as_ptr(),
                )
                .is_null()
            }
        };
        if dxgi_ok {
            Win32DxgiSwapChainConfig {
                dxgi_available: true,
                allow_tearing: true,
                swap_chain_flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT
                    | DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING,
                present_flags: DXGI_PRESENT_ALLOW_TEARING,
            }
        } else {
            Win32DxgiSwapChainConfig::default()
        }
    })
}

/// Queries the native vertical display refresh rate of the specific monitor hosting `hwnd` via `MonitorFromWindow` + `EnumDisplaySettingsW(ENUM_CURRENT_SETTINGS)`, falling back to GDI `GetDeviceCaps`.
///
/// # Arguments
///
/// - `usize` - Target Win32 `HWND` (`0` queries the primary display settings).
///
/// # Returns
///
/// - `f32` - Active monitor refresh rate in Hertz (`60.0` fallback).
#[must_use]
pub(crate) fn win32_display_refresh_rate_hz(hwnd: usize) -> f32 {
    // SAFETY: Standard Win32 per-monitor `GetMonitorInfoW` + `EnumDisplaySettingsW` and GDI fallback.
    unsafe {
        let mut dev_mode: Win32DevModeW = MaybeUninit::<Win32DevModeW>::zeroed().assume_init();
        dev_mode.dm_size = size_of::<Win32DevModeW>() as u16;
        let mut queried_per_monitor: bool = false;
        if hwnd != 0 {
            let monitor: isize = MonitorFromWindow(hwnd as isize, MONITOR_DEFAULTTONEAREST);
            if monitor != 0 {
                let mut mon_info: Win32MonitorInfoExW =
                    MaybeUninit::<Win32MonitorInfoExW>::zeroed().assume_init();
                mon_info.cb_size = size_of::<Win32MonitorInfoExW>() as u32;
                if GetMonitorInfoW(monitor, &mut mon_info) != 0
                    && EnumDisplaySettingsW(
                        mon_info.sz_device.as_ptr(),
                        ENUM_CURRENT_SETTINGS,
                        &mut dev_mode,
                    ) != 0
                {
                    queried_per_monitor = true;
                }
            }
        }
        if !queried_per_monitor
            && EnumDisplaySettingsW(null(), ENUM_CURRENT_SETTINGS, &mut dev_mode) != 0
        {
            queried_per_monitor = true;
        }
        if queried_per_monitor && dev_mode.dm_display_frequency >= 24 {
            return (dev_mode.dm_display_frequency as f32)
                .clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ);
        }
        let hdc: isize = GetDC(hwnd as isize);
        if hdc == 0 {
            return FALLBACK_REFRESH_RATE_HZ;
        }
        let hz: i32 = GetDeviceCaps(hdc, GDI_VREFRESH);
        let _: i32 = ReleaseDC(hwnd as isize, hdc);
        if hz >= 24 {
            (hz as f32).clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ)
        } else {
            FALLBACK_REFRESH_RATE_HZ
        }
    }
}

/// Encodes a Rust `&str` as null-terminated UTF-16 for Win32 `*W` APIs.
///
/// # Arguments
///
/// - `&str` - UTF-8 string slice.
///
/// # Returns
///
/// - `Vec<u16>` - Null-terminated UTF-16 code units.
pub(crate) fn win32_wide(text: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    wide
}

/// Enables Per-Monitor-V2 DPI awareness dynamically on Windows 10+ when `SetProcessDpiAwarenessContext` is available.
fn win32_enable_dpi_awareness() {
    let user32_wide: Vec<u16> = win32_wide(WIN32_DLL_USER32);
    // SAFETY: Dynamically resolves optional Windows 10+ DPI API without failing on older runtimes.
    unsafe {
        let user32: isize = GetModuleHandleW(user32_wide.as_ptr());
        if user32 != 0 {
            let sym: *mut c_void =
                GetProcAddress(user32 as *mut c_void, WIN32_SYM_SET_DPI_CONTEXT.as_ptr());
            if !sym.is_null() {
                let func: unsafe extern "system" fn(isize) -> i32 = transmute(sym);
                let _: i32 = func(DPI_AWARENESS_CONTEXT_PER_MONITOR_V2);
            }
        }
    }
}

/// Queries live Win32 keyboard modifier flags using `GetKeyState`.
///
/// # Returns
///
/// - `Modifiers` - Active Shift/Ctrl/Alt/Meta flags.
#[must_use]
fn win32_modifiers() -> Modifiers {
    // SAFETY: Standard Win32 keyboard state query.
    unsafe {
        let shift: bool = GetKeyState(VK_SHIFT) < 0;
        let ctrl: bool = GetKeyState(VK_CONTROL) < 0;
        let alt: bool = GetKeyState(VK_MENU) < 0;
        let meta: bool = GetKeyState(VK_LWIN) < 0 || GetKeyState(VK_RWIN) < 0;
        Modifiers::new(shift, ctrl, alt, meta)
    }
}

/// Maps a Win32 `VK_*` virtual key code into a platform-neutral `KeyCode`.
///
/// # Arguments
///
/// - `u32` - Win32 virtual key code from `w_param`.
///
/// # Returns
///
/// - `KeyCode` - Normalized key code.
#[must_use]
fn win32_vk_to_keycode(vk: u32) -> KeyCode {
    match vk {
        0x08 => KeyCode::Backspace,
        0x09 => KeyCode::Tab,
        0x0D => KeyCode::Enter,
        0x1B => KeyCode::Escape,
        0x20 => KeyCode::Space,
        0x21 => KeyCode::PageUp,
        0x22 => KeyCode::PageDown,
        0x23 => KeyCode::End,
        0x24 => KeyCode::Home,
        0x25 => KeyCode::ArrowLeft,
        0x26 => KeyCode::ArrowUp,
        0x27 => KeyCode::ArrowRight,
        0x28 => KeyCode::ArrowDown,
        0x2E => KeyCode::Delete,
        0x30..=0x39 => KeyCode::Character((vk as u8) as char),
        0x41..=0x5A => KeyCode::Character(((vk as u8) + 32) as char),
        _ => KeyCode::Unknown,
    }
}

/// Pushes a translated Win32 window event into the thread-local queue.
///
/// # Arguments
///
/// - `isize` - Originating `HWND`.
/// - `Win32EventPayload` - Translated event payload.
fn win32_push_event(hwnd: isize, payload: Win32EventPayload) {
    let _: Result<(), _> =
        WIN32_EVENT_QUEUE.try_with(|query_val: &RefCell<Vec<Win32QueuedEvent>>| {
            if let Ok(mut guard) = query_val.try_borrow_mut() {
                guard.push(Win32QueuedEvent {
                    hwnd: hwnd as usize,
                    payload,
                });
            }
        });
}

/// Native Win32 window procedure translating OS messages into queued cross-platform events.
///
/// # Arguments
///
/// - `isize` - `HWND`.
/// - `u32` - Message ID.
/// - `usize` - `WPARAM`.
/// - `isize` - `LPARAM`.
///
/// # Returns
///
/// - `isize` - `LRESULT`.
pub(crate) unsafe extern "system" fn win32_wnd_proc(
    hwnd: isize,
    msg: u32,
    w_param: usize,
    l_param: isize,
) -> isize {
    match msg {
        WM_CLOSE => {
            win32_push_event(hwnd, Win32EventPayload::Close);
            return 0;
        }
        WM_DESTROY => {
            win32_push_event(hwnd, Win32EventPayload::Destroyed);
        }
        WM_ACTIVATEAPP => {
            win32_push_event(hwnd, Win32EventPayload::Activated(w_param != 0));
        }
        WM_SIZE => {
            if w_param == SIZE_MINIMIZED {
                win32_push_event(hwnd, Win32EventPayload::Minimized(true));
            } else {
                win32_push_event(hwnd, Win32EventPayload::Minimized(false));
                let phys_w: u32 = ((l_param & 0xFFFF) as u32).max(1);
                let phys_h: u32 = (((l_param >> 16) & 0xFFFF) as u32).max(1);
                // SAFETY: Valid `HWND` passed by Win32.
                let dpi: u32 = unsafe { GetDpiForWindow(hwnd) };
                let scale: f32 = if dpi > 0 {
                    (dpi as f32) / WIN32_DEFAULT_DPI
                } else {
                    1.0
                };
                win32_push_event(hwnd, Win32EventPayload::Resized(phys_w, phys_h, scale));
            }
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED => {
            win32_push_event(hwnd, Win32EventPayload::ThemeUpdated);
        }
        WM_CLIPBOARDUPDATE => {
            win32_push_event(hwnd, Win32EventPayload::ClipboardUpdated);
        }
        WM_POWERBROADCAST if w_param == PBT_POWERSTATUSCHANGE => {
            let mut node_style: Win32SystemPowerStatus = Win32SystemPowerStatus::default();
            // SAFETY: Stack-allocated `Win32SystemPowerStatus` passed to `GetSystemPowerStatus`.
            let ok: i32 = unsafe { GetSystemPowerStatus(&mut node_style) };
            if ok != 0 {
                let low_power: bool = (node_style.system_status_flag & 1) != 0;
                win32_push_event(hwnd, Win32EventPayload::PowerStatusChanged(low_power));
            }
        }
        WM_DPICHANGED => {
            let dpi: u32 = (w_param & 0xFFFF) as u32;
            let raw_scale: f32 = if dpi > 0 {
                (dpi as f32) / WIN32_DEFAULT_DPI
            } else {
                1.0
            };
            let scale: f32 = clamp_viewport_scale(raw_scale);
            if l_param != 0 {
                // SAFETY: Win32 guarantees `l_param` in `WM_DPICHANGED` points to a valid `RECT` containing OS-suggested bounds.
                let suggested: Win32Rect = unsafe { *(l_param as *const Win32Rect) };
                let sug_w: i32 = (suggested.right - suggested.left).max(1);
                let sug_h: i32 = (suggested.bottom - suggested.top).max(1);
                // SAFETY: Valid `HWND` and OS-suggested bounds applied via `SetWindowPos`.
                let _: i32 = unsafe {
                    SetWindowPos(
                        hwnd,
                        0,
                        suggested.left,
                        suggested.top,
                        sug_w,
                        sug_h,
                        SWP_NOZORDER_NOACTIVATE,
                    )
                };
            }
            let mut rect: Win32Rect = Win32Rect::default();
            // SAFETY: Valid `HWND` and stack `Win32Rect`.
            let _: i32 = unsafe { GetClientRect(hwnd, &mut rect) };
            let phys_w: u32 = (rect.right - rect.left).max(1) as u32;
            let phys_h: u32 = (rect.bottom - rect.top).max(1) as u32;
            win32_push_event(hwnd, Win32EventPayload::Resized(phys_w, phys_h, scale));
        }
        WM_DISPLAYCHANGE => {
            win32_push_event(hwnd, Win32EventPayload::DisplayChanged);
        }
        WM_PAINT => {
            // SAFETY: Validates client rect so Win32 stops re-sending WM_PAINT in a spin loop.
            let _: i32 = unsafe { ValidateRect(hwnd, null()) };
            win32_push_event(hwnd, Win32EventPayload::Redraw);
            return 0;
        }
        WM_SETFOCUS => {
            win32_push_event(hwnd, Win32EventPayload::Focused(true));
        }
        WM_KILLFOCUS => {
            win32_push_event(hwnd, Win32EventPayload::Focused(false));
        }
        WM_CANCELMODE | WM_CAPTURECHANGED => {
            win32_push_event(hwnd, Win32EventPayload::PointerCancel);
        }
        WM_MOUSEMOVE => {
            let pos_x: i32 = (l_param & 0xFFFF) as i16 as i32;
            let pos_y: i32 = ((l_param >> 16) & 0xFFFF) as i16 as i32;
            win32_push_event(
                hwnd,
                Win32EventPayload::PointerMove(pos_x, pos_y, win32_modifiers()),
            );
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN => {
            let coord_x: i32 = (l_param & 0xFFFF) as i16 as i32;
            let coord_y: i32 = ((l_param >> 16) & 0xFFFF) as i16 as i32;
            let point_coords: PointerButton = match msg {
                WM_RBUTTONDOWN => PointerButton::Secondary,
                WM_MBUTTONDOWN => PointerButton::Auxiliary,
                _ => PointerButton::Primary,
            };
            win32_push_event(
                hwnd,
                Win32EventPayload::PointerDown(coord_x, coord_y, point_coords, win32_modifiers()),
            );
        }
        WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP => {
            let sample_x: i32 = (l_param & 0xFFFF) as i16 as i32;
            let sample_y: i32 = ((l_param >> 16) & 0xFFFF) as i16 as i32;
            let cursor_point: PointerButton = match msg {
                WM_RBUTTONUP => PointerButton::Secondary,
                WM_MBUTTONUP => PointerButton::Auxiliary,
                _ => PointerButton::Primary,
            };
            win32_push_event(
                hwnd,
                Win32EventPayload::PointerUp(sample_x, sample_y, cursor_point, win32_modifiers()),
            );
        }
        WM_MOUSEWHEEL => {
            let wheel_delta: i16 = ((w_param >> 16) & 0xFFFF) as i16;
            let dy: f32 = -((wheel_delta as f32) / 120.0) * 40.0;
            win32_push_event(hwnd, Win32EventPayload::Scroll(dy));
        }
        WM_KEYDOWN => {
            let repeat: bool = (l_param & (1 << 30)) != 0;
            let code: KeyCode = win32_vk_to_keycode(w_param as u32);
            win32_push_event(
                hwnd,
                Win32EventPayload::KeyDown(code, win32_modifiers(), repeat),
            );
        }
        WM_KEYUP => {
            let code: KeyCode = win32_vk_to_keycode(w_param as u32);
            win32_push_event(hwnd, Win32EventPayload::KeyUp(code, win32_modifiers()));
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(w_param as u32)
                && !ch.is_control()
            {
                win32_push_event(hwnd, Win32EventPayload::Text(ch));
            }
        }
        _ => {}
    }
    // SAFETY: Direct delegation to standard Win32 default window procedure.
    unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
}

/// Creates a native Win32 window with exact client-area dimensions via `AdjustWindowRectEx` and returns `(hwnd, hinstance, scale_factor)`.
///
/// # Arguments
///
/// - `&WindowConfig` - Declarative window config.
/// - `&mut bool` - Tracks whether the class has already been registered.
///
/// # Returns
///
/// - `Result<(usize, usize, f32), PlatformError>` - Native handles and DPI scale factor.
pub(crate) fn win32_create_window(
    config: &WindowConfig,
    class_registered: &mut bool,
) -> Result<(usize, usize, f32), PlatformError> {
    let _: bool = win32_enable_high_res_timer();
    win32_enable_dpi_awareness();
    let class_wide: Vec<u16> = win32_wide(WIN32_CLASS_NAME);
    let title_wide: Vec<u16> = win32_wide(config.get_title());
    // SAFETY: All pointers reference live UTF-16 vectors for the duration of Win32 calls.
    unsafe {
        let hinstance: isize = GetModuleHandleW(null());
        if !*class_registered {
            let wc: WndClassExW = WndClassExW {
                cb_size: size_of::<WndClassExW>() as u32,
                style: 0,
                lpfn_wnd_proc: win32_wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinstance,
                h_icon: 0,
                h_cursor: 0,
                hbr_background: 0,
                lpsz_menu_name: null(),
                lpsz_class_name: class_wide.as_ptr(),
                h_icon_sm: 0,
            };
            let _: u16 = RegisterClassExW(&wc);
            *class_registered = true;
        }
        let style: u32 = if config.get_decorations() {
            WS_OVERLAPPEDWINDOW
        } else {
            WS_POPUP
        };
        let mut rect: Win32Rect = Win32Rect {
            left: 0,
            top: 0,
            right: config.get_width().max(1) as i32,
            bottom: config.get_height().max(1) as i32,
        };
        let _: i32 = AdjustWindowRectEx(&mut rect, style, 0, 0);
        let outer_w: i32 = (rect.right - rect.left).max(1);
        let outer_h: i32 = (rect.bottom - rect.top).max(1);
        let (pos_x, pos_y): (i32, i32) = config
            .position_value()
            .unwrap_or((CW_USEDEFAULT, CW_USEDEFAULT));
        let hwnd: isize = CreateWindowExW(
            0,
            class_wide.as_ptr(),
            title_wide.as_ptr(),
            style,
            pos_x,
            pos_y,
            outer_w,
            outer_h,
            0,
            0,
            hinstance,
            null_mut(),
        );
        if hwnd == 0 {
            return Err(PlatformError::InitializationFailed(
                ERR_WIN32_CREATE_WINDOW.to_string(),
            ));
        }
        if config.get_always_on_top() {
            let _: i32 = SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE_NOSIZE);
        }
        let dpi: u32 = GetDpiForWindow(hwnd);
        let scale: f32 = if dpi > 0 {
            (dpi as f32) / WIN32_DEFAULT_DPI
        } else {
            1.0
        };
        Ok((hwnd as usize, hinstance as usize, scale))
    }
}

/// Converts a sub-rectangle of an RGBA8 `Framebuffer` into tightly packed BGRA8 pixels for dirty-rect GDI fallback.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `u32` - Inclusive left pixel coordinate.
/// - `u32` - Inclusive top pixel coordinate.
/// - `u32` - Sub-rectangle width in pixels.
/// - `u32` - Sub-rectangle height in pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Tightly packed BGRA8 bytes (`width * height * 4`).
fn win32_pack_bgra_subrect(
    framebuffer: &Framebuffer,
    x0: u32,
    y0: u32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let fb_w: usize = framebuffer.get_width() as usize;
    let src: &[u8] = framebuffer.get_pixels().as_slice();
    let mut bgra: Vec<u8> = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for row in y0..(y0 + height) {
        let row_start: usize = ((row as usize) * fb_w + (x0 as usize)) * 4;
        let row_end: usize = row_start + (width as usize) * 4;
        if row_end <= src.len() {
            for px in src[row_start..row_end].chunks_exact(4) {
                bgra.push(px[2]);
                bgra.push(px[1]);
                bgra.push(px[0]);
                bgra.push(px[3]);
            }
        }
    }
    bgra
}

/// Blits an RGBA8 `Framebuffer` (or only `dirty_rect` on 1:1 surfaces) onto a Win32 `HWND` via GDI `StretchDIBits`.
///
/// # Arguments
///
/// - `usize` - Win32 `HWND`.
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `Option<Rect>` - Optional dirty pixel sub-rectangle avoiding full-frame BGRA conversion on partial updates.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Presentation status.
pub(crate) fn win32_present_dib(
    hwnd: usize,
    framebuffer: &Framebuffer,
    dirty_rect: Option<Rect>,
) -> Result<(), PlatformError> {
    if hwnd == 0 {
        return Ok(());
    }
    let fb_w: u32 = framebuffer.get_width();
    let fb_h: u32 = framebuffer.get_height();
    let src_w: i32 = fb_w as i32;
    let src_h: i32 = fb_h as i32;
    if src_w <= 0 || src_h <= 0 {
        return Ok(());
    }
    // SAFETY: `bgra` and `info` stay alive across the synchronous `StretchDIBits` call.
    unsafe {
        let mut client: Win32Rect = Win32Rect::default();
        let got_rect: i32 = GetClientRect(hwnd as isize, &mut client);
        let dst_w: i32 = if got_rect != 0 && (client.right - client.left) > 0 {
            client.right - client.left
        } else {
            src_w
        };
        let dst_h: i32 = if got_rect != 0 && (client.bottom - client.top) > 0 {
            client.bottom - client.top
        } else {
            src_h
        };
        let hdc: isize = GetDC(hwnd as isize);
        if hdc == 0 {
            return Ok(());
        }
        if dst_w == src_w
            && dst_h == src_h
            && let Some(red_val) = dirty_rect
        {
            let x0: u32 = (red_val.get_x().floor().max(0.0) as u32).min(fb_w);
            let y0: u32 = (red_val.get_y().floor().max(0.0) as u32).min(fb_h);
            let x1: u32 =
                ((red_val.get_x() + red_val.get_width()).ceil().max(0.0) as u32).min(fb_w);
            let y1: u32 =
                ((red_val.get_y() + red_val.get_height()).ceil().max(0.0) as u32).min(fb_h);
            if x1 > x0 && y1 > y0 {
                let rw: u32 = x1 - x0;
                let rh: u32 = y1 - y0;
                let bgra: Vec<u8> = win32_pack_bgra_subrect(framebuffer, x0, y0, rw, rh);
                let info: BitmapInfo = BitmapInfo {
                    header: BitmapInfoHeader {
                        bi_size: size_of::<BitmapInfoHeader>() as u32,
                        bi_width: rw as i32,
                        bi_height: -(rh as i32),
                        bi_planes: 1,
                        bi_bit_count: 32,
                        bi_compression: BI_RGB,
                        bi_size_image: bgra.len() as u32,
                        bi_x_pels_per_meter: 0,
                        bi_y_pels_per_meter: 0,
                        bi_clr_used: 0,
                        bi_clr_important: 0,
                    },
                    colors: [0],
                };
                let _: i32 = SetDIBitsToDevice(
                    hdc,
                    x0 as i32,
                    y0 as i32,
                    rw,
                    rh,
                    0,
                    0,
                    0,
                    rh,
                    bgra.as_ptr().cast::<c_void>(),
                    &info,
                    DIB_RGB_COLORS,
                );
                let _: i32 = ReleaseDC(hwnd as isize, hdc);
                return Ok(());
            }
        }
        let bgra: Vec<u8> = framebuffer.to_bgra_bytes();
        let info: BitmapInfo = BitmapInfo {
            header: BitmapInfoHeader {
                bi_size: size_of::<BitmapInfoHeader>() as u32,
                bi_width: src_w,
                bi_height: -src_h,
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: BI_RGB,
                bi_size_image: bgra.len() as u32,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            colors: [0],
        };
        if dst_w == src_w && dst_h == src_h {
            let _: i32 = SetDIBitsToDevice(
                hdc,
                0,
                0,
                fb_w,
                fb_h,
                0,
                0,
                0,
                fb_h,
                bgra.as_ptr().cast::<c_void>(),
                &info,
                DIB_RGB_COLORS,
            );
        } else {
            let _: i32 = SetStretchBltMode(hdc, STRETCH_HALFTONE);
            let _: i32 = StretchDIBits(
                hdc,
                0,
                0,
                dst_w,
                dst_h,
                0,
                0,
                src_w,
                src_h,
                bgra.as_ptr().cast::<c_void>(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
        let _: i32 = ReleaseDC(hwnd as isize, hdc);
    }
    Ok(())
}

/// Blocks the thread with zero CPU usage via Win32 `WaitMessage` until an OS message wakes the window.
pub(crate) fn win32_wait_for_message() {
    // SAFETY: Standard Win32 thread message queue blocking wait.
    unsafe {
        let _: i32 = WaitMessage();
    }
}

/// Pumps pending Win32 messages via `PeekMessageW` and drains events captured by `win32_wnd_proc`.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, WindowsWindowRecord>` - Active Win32 windows map.
/// - `&mut Vec<WindowEvent>` - Event sink receiving translated window events.
pub(crate) fn win32_pump_messages(
    windows: &mut HashMap<WindowId, WindowsWindowRecord>,
    events: &mut Vec<WindowEvent>,
) {
    let mut msg: Win32Msg = Win32Msg::default();
    // SAFETY: Standard non-blocking Win32 message pump.
    unsafe {
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 {
            let _: i32 = TranslateMessage(&msg);
            let _: isize = DispatchMessageW(&msg);
        }
    }
    let queued: Vec<Win32QueuedEvent> = WIN32_EVENT_QUEUE
        .try_with(|query_val: &RefCell<Vec<Win32QueuedEvent>>| {
            query_val
                .try_borrow_mut()
                .map(|mut green_val: RefMut<'_, Vec<Win32QueuedEvent>>| take(&mut *green_val))
                .unwrap_or_default()
        })
        .unwrap_or_default();
    for item in queued.into_iter() {
        let mut target: Option<(WindowId, f32)> = None;
        for (wid, rec) in windows.iter() {
            if rec.get_hwnd() == item.hwnd {
                target = Some((*wid, rec.get_state().get_scale_factor()));
                break;
            }
        }
        let Some((wid, scale)) = target else {
            continue;
        };
        match item.payload {
            Win32EventPayload::Close => {
                events.push(WindowEvent::CloseRequested(wid));
            }
            Win32EventPayload::Resized(phys_w, phys_h, new_scale) => {
                let source_val: f32 = clamp_viewport_scale(new_scale);
                let exact_lw: f32 = ((phys_w as f32) / source_val).max(1.0);
                let exact_lh: f32 = ((phys_h as f32) / source_val).max(1.0);
                let log_w: u32 = exact_lw.round().max(1.0) as u32;
                let log_h: u32 = exact_lh.round().max(1.0) as u32;
                if let Some(rec) = windows.get_mut(&wid) {
                    rec.get_mut_config().set_width(log_w);
                    rec.get_mut_config().set_height(log_h);
                    rec.get_mut_state().set_scale_factor(source_val);
                    rec.get_mut_state().set_logical_width(exact_lw);
                    rec.get_mut_state().set_logical_height(exact_lh);
                    rec.get_mut_state().set_physical_width(phys_w);
                    rec.get_mut_state().set_physical_height(phys_h);
                }
                events.push(WindowEvent::Resized(wid, log_w, log_h, source_val));
            }
            Win32EventPayload::Redraw => {
                events.push(WindowEvent::RedrawRequested(wid));
            }
            Win32EventPayload::Focused(focused) => {
                if let Some(rec) = windows.get_mut(&wid) {
                    rec.get_mut_state().set_focused(focused);
                }
                if !focused {
                    events.push(WindowEvent::PointerCancel(wid, 0));
                }
                events.push(WindowEvent::Focused(wid, focused));
            }
            Win32EventPayload::PointerCancel => {
                events.push(WindowEvent::PointerCancel(wid, 0));
            }
            Win32EventPayload::PointerMove(px, py, mods) => {
                let pos: Point = Point::new((px as f32) / scale, (py as f32) / scale);
                let point_coords: PointerEvent = PointerEvent::new(
                    1,
                    PointerDevice::Mouse,
                    pos,
                    PointerButton::Primary,
                    0.0,
                    mods,
                );
                events.push(WindowEvent::PointerMove(wid, point_coords));
            }
            Win32EventPayload::PointerDown(px, py, button_node, mods) => {
                let pos: Point = Point::new((px as f32) / scale, (py as f32) / scale);
                let cursor_point: PointerEvent =
                    PointerEvent::new(1, PointerDevice::Mouse, pos, button_node, 1.0, mods);
                events.push(WindowEvent::PointerDown(wid, cursor_point));
            }
            Win32EventPayload::PointerUp(px, py, button_element, mods) => {
                let pos: Point = Point::new((px as f32) / scale, (py as f32) / scale);
                let sample_point: PointerEvent =
                    PointerEvent::new(1, PointerDevice::Mouse, pos, button_element, 0.0, mods);
                events.push(WindowEvent::PointerUp(wid, sample_point));
            }
            Win32EventPayload::Scroll(dy) => {
                events.push(WindowEvent::Scroll(wid, Point::new(0.0, dy)));
            }
            Win32EventPayload::KeyDown(code, mods, repeat) => {
                events.push(WindowEvent::KeyDown(wid, KeyEvent::new(code, mods, repeat)));
            }
            Win32EventPayload::KeyUp(code, mods) => {
                events.push(WindowEvent::KeyUp(wid, KeyEvent::new(code, mods, false)));
            }
            Win32EventPayload::Text(ch) => {
                events.push(WindowEvent::TextInput(wid, ch.to_string()));
            }
            Win32EventPayload::Activated(active) => {
                if !active {
                    events.push(WindowEvent::PointerCancel(wid, 0));
                }
                let system_event: SystemEvent = if active {
                    SystemEvent::Foreground
                } else {
                    SystemEvent::Inactive
                };
                events.push(WindowEvent::System(system_event));
            }
            Win32EventPayload::Minimized(minimized) => {
                if minimized {
                    events.push(WindowEvent::PointerCancel(wid, 0));
                }
                let lifecycle_event: SystemEvent = if minimized {
                    SystemEvent::Background
                } else {
                    SystemEvent::Foreground
                };
                events.push(WindowEvent::System(lifecycle_event));
            }
            Win32EventPayload::ClipboardUpdated => {
                events.push(WindowEvent::System(SystemEvent::ClipboardChanged));
            }
            Win32EventPayload::ThemeUpdated => {
                events.push(WindowEvent::ThemeChanged(wid, ThemeMode::Light));
            }
            Win32EventPayload::PowerStatusChanged(low_power) => {
                events.push(WindowEvent::System(SystemEvent::LowPowerModeChanged(
                    low_power,
                )));
            }
            Win32EventPayload::DisplayChanged => {
                if let Some(rec) = windows.get_mut(&wid) {
                    let hz: f32 = win32_display_refresh_rate_hz(rec.get_hwnd());
                    rec.get_mut_state()
                        .get_mut_display()
                        .set_refresh_rate_hz(hz.round() as u32);
                }
            }
            Win32EventPayload::Destroyed => {
                events.push(WindowEvent::System(SystemEvent::Terminate));
            }
        }
    }
}

/// Updates a Win32 window title via `SetWindowTextW`.
///
/// # Arguments
///
/// - `usize` - `HWND`.
/// - `&str` - New UTF-8 title.
pub(crate) fn win32_set_title(hwnd: usize, title: &str) {
    if hwnd == 0 {
        return;
    }
    let wide: Vec<u16> = win32_wide(title);
    // SAFETY: `wide` is null-terminated UTF-16 valid for the call duration.
    unsafe {
        let _: i32 = SetWindowTextW(hwnd as isize, wide.as_ptr());
    }
}

/// Resizes a Win32 window via `AdjustWindowRectEx` + `SetWindowPos` so its client area matches `(width, height)`.
///
/// # Arguments
///
/// - `usize` - `HWND`.
/// - `u32` - Desired client width.
/// - `u32` - Desired client height.
pub(crate) fn win32_set_size(hwnd: usize, width: u32, height: u32) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Valid Win32 `GetWindowLongW`, `AdjustWindowRectEx`, and `SetWindowPos` calls.
    unsafe {
        let style: u32 = GetWindowLongW(hwnd as isize, -16) as u32;
        let mut rect: Win32Rect = Win32Rect {
            left: 0,
            top: 0,
            right: width.max(1) as i32,
            bottom: height.max(1) as i32,
        };
        let _: i32 = AdjustWindowRectEx(&mut rect, style, 0, 0);
        let _: i32 = SetWindowPos(
            hwnd as isize,
            0,
            0,
            0,
            (rect.right - rect.left).max(1),
            (rect.bottom - rect.top).max(1),
            SWP_NOMOVE_NOZORDER,
        );
    }
}

/// Toggles Win32 always-on-top z-order via `SetWindowPos`.
///
/// # Arguments
///
/// - `usize` - `HWND`.
/// - `bool` - Always-on-top flag.
pub(crate) fn win32_set_topmost(hwnd: usize, on_top: bool) {
    if hwnd == 0 {
        return;
    }
    let pos_z: isize = if on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
    // SAFETY: Valid Win32 `SetWindowPos` call.
    unsafe {
        let _: i32 = SetWindowPos(hwnd as isize, pos_z, 0, 0, 0, 0, SWP_NOMOVE_NOSIZE);
    }
}

/// Toggles Win32 borderless fullscreen while preserving and restoring windowed style and `WINDOWPLACEMENT`.
///
/// # Arguments
///
/// - `usize` - Win32 `HWND`.
/// - `bool` - `true` to enter borderless fullscreen; `false` to restore windowed bounds.
/// - `&mut i32` - Storage slot preserving pre-fullscreen `GWL_STYLE`.
/// - `&mut Win32WindowPlacement` - Storage slot preserving pre-fullscreen `WINDOWPLACEMENT`.
pub(crate) fn win32_set_fullscreen(
    hwnd: usize,
    fullscreen: bool,
    saved_style: &mut i32,
    saved_placement: &mut Win32WindowPlacement,
) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Standard Win32 borderless fullscreen transition using `MonitorFromWindow` + `SetWindowPos`.
    unsafe {
        let win: isize = hwnd as isize;
        if fullscreen {
            let current_style: i32 = GetWindowLongW(win, GWL_STYLE);
            *saved_style = current_style;
            saved_placement.length = size_of::<Win32WindowPlacement>() as u32;
            let _: i32 = GetWindowPlacement(win, saved_placement);
            let monitor: isize = MonitorFromWindow(win, MONITOR_DEFAULTTONEAREST);
            let mut mon_info: Win32MonitorInfoExW =
                MaybeUninit::<Win32MonitorInfoExW>::zeroed().assume_init();
            mon_info.cb_size = size_of::<Win32MonitorInfoExW>() as u32;
            if monitor != 0 && GetMonitorInfoW(monitor, &mut mon_info) != 0 {
                let borderless_style: i32 = ((current_style as u32) & !WS_OVERLAPPEDWINDOW) as i32;
                let _: i32 = SetWindowLongW(win, GWL_STYLE, borderless_style);
                let bounds: Win32Rect = mon_info.rc_monitor;
                let _: i32 = SetWindowPos(
                    win,
                    0,
                    bounds.left,
                    bounds.top,
                    (bounds.right - bounds.left).max(1),
                    (bounds.bottom - bounds.top).max(1),
                    SWP_FULLSCREEN_ENTER,
                );
            }
        } else {
            let restore_style: i32 = if *saved_style != 0 {
                *saved_style
            } else {
                WS_OVERLAPPEDWINDOW as i32
            };
            let _: i32 = SetWindowLongW(win, GWL_STYLE, restore_style);
            if saved_placement.length == size_of::<Win32WindowPlacement>() as u32 {
                let _: i32 = SetWindowPlacement(win, saved_placement);
            }
            let _: i32 = SetWindowPos(win, 0, 0, 0, 0, 0, SWP_FULLSCREEN_EXIT);
        }
    }
}

/// Shows or hides a Win32 window via `ShowWindow`.
///
/// # Arguments
///
/// - `usize` - `HWND`.
/// - `bool` - Visibility flag.
pub(crate) fn win32_set_visible(hwnd: usize, visible: bool) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Valid Win32 `ShowWindow` call.
    unsafe {
        let _: i32 = ShowWindow(hwnd as isize, if visible { SW_SHOW } else { SW_HIDE });
    }
}

/// Destroys a Win32 window via `DestroyWindow`.
///
/// # Arguments
///
/// - `usize` - `HWND`.
pub(crate) fn win32_destroy(hwnd: usize) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Valid Win32 `DestroyWindow` call.
    unsafe {
        let _: i32 = DestroyWindow(hwnd as isize);
    }
}
