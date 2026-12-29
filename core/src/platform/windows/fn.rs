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
    /// Dynamically loads a Windows DLL by null-terminated ASCII module name.
    ///
    /// # Arguments
    ///
    /// - `*const u8` - Null-terminated ASCII DLL name (e.g. `"dxgi.dll\0"`, `"d3d11.dll\0"`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Loaded `HMODULE` or null.
    fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
    /// Creates an auto-reset or manual-reset Win32 kernel event object for waking `MsgWaitForMultipleObjects`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Optional security attributes (`null`).
    /// - `i32` - Non-zero for manual-reset; `0` for auto-reset.
    /// - `i32` - Non-zero for initially signaled.
    /// - `*const u16` - Optional event name (`null`).
    ///
    /// # Returns
    ///
    /// - `isize` - Kernel `HANDLE` or `0`.
    fn CreateEventW(
        event_attributes: *const c_void,
        manual_reset: i32,
        initial_state: i32,
        name: *const u16,
    ) -> isize;
    /// Signals a Win32 kernel event handle to wake a thread blocked in `MsgWaitForMultipleObjects`.
    ///
    /// # Arguments
    ///
    /// - `isize` - Event `HANDLE`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn SetEvent(handle: isize) -> i32;
    /// Closes an open Win32 kernel handle (`HANDLE`).
    ///
    /// # Arguments
    ///
    /// - `isize` - Kernel `HANDLE`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn CloseHandle(handle: isize) -> i32;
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

#[link(name = "advapi32")]
unsafe extern "system" {
    /// Reads a typed registry value (`RegGetValueW`) from Windows Registry.
    ///
    /// # Arguments
    ///
    /// - `isize` - Root registry key handle (`HKEY_CURRENT_USER`).
    /// - `*const u16` - Null-terminated UTF-16 subkey path.
    /// - `*const u16` - Null-terminated UTF-16 value name.
    /// - `u32` - Allowed type bitmask (`RRF_RT_REG_DWORD`).
    /// - `*mut u32` - Optional output registry value type.
    /// - `*mut c_void` - Output data buffer pointer.
    /// - `*mut u32` - Input/output buffer size in bytes.
    ///
    /// # Returns
    ///
    /// - `i32` - `ERROR_SUCCESS` (`0`) on success.
    fn RegGetValueW(
        hkey: isize,
        sub_key: *const u16,
        value: *const u16,
        flags: u32,
        reg_type: *mut u32,
        data: *mut c_void,
        data_len: *mut u32,
    ) -> i32;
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
    /// Loads a predefined Win32 cursor handle when `h_instance` is `0`.
    ///
    /// # Arguments
    ///
    /// - `isize` - Module handle (`0` for predefined system cursors).
    /// - `*const u16` - Integer resource identifier cast to pointer.
    ///
    /// # Returns
    ///
    /// - `isize` - Loaded `HCURSOR` handle or `0`.
    fn LoadCursorW(h_instance: isize, cursor_name: *const u16) -> isize;
    /// Queries a system-wide Windows accessibility or UI animation parameter.
    ///
    /// # Arguments
    ///
    /// - `u32` - `SPI_*` action code.
    /// - `u32` - Parameter argument.
    /// - `*mut c_void` - Output parameter pointer.
    /// - `u32` - Update flags (`0` for read-only).
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn SystemParametersInfoW(
        ui_action: u32,
        ui_param: u32,
        pv_param: *mut c_void,
        f_win_ini: u32,
    ) -> i32;
    /// Signals a Win32 UIA/MSAA accessibility event (`EVENT_OBJECT_FOCUS` or `EVENT_OBJECT_LIVEREGIONCHANGED`).
    ///
    /// # Arguments
    ///
    /// - `u32` - Accessibility event identifier.
    /// - `isize` - Target window `HWND`.
    /// - `i32` - Object identifier (`OBJID_CLIENT`).
    /// - `i32` - Child element identifier (`0` for self).
    fn NotifyWinEvent(event: u32, hwnd: isize, id_object: i32, id_child: i32);
    /// Sets the active Win32 cursor shape.
    ///
    /// # Arguments
    ///
    /// - `isize` - Target `HCURSOR` handle.
    ///
    /// # Returns
    ///
    /// - `isize` - Previous `HCURSOR` handle or `0`.
    fn SetCursor(h_cursor: isize) -> isize;
    /// Shows or hides the Win32 cursor by incrementing or decrementing the internal display counter.
    ///
    /// # Arguments
    ///
    /// - `i32` - Non-zero to increment (show), `0` to decrement (hide).
    ///
    /// # Returns
    ///
    /// - `i32` - Updated display counter (`>= 0` visible, `< 0` hidden).
    fn ShowCursor(b_show: i32) -> i32;
    /// Confines the Win32 cursor to a screen-coordinate rectangle or releases confinement when `rect` is null.
    ///
    /// # Arguments
    ///
    /// - `*const Win32Rect` - Confinement screen rectangle or null to release.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn ClipCursor(rect: *const Win32Rect) -> i32;
    /// Converts a client-area point on `hwnd` into virtual-screen coordinates.
    ///
    /// # Arguments
    ///
    /// - `isize` - Source window `HWND`.
    /// - `*mut Win32Point` - Point converted in place.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn ClientToScreen(hwnd: isize, point: *mut Win32Point) -> i32;
    /// Registers one or more raw HID input devices to deliver `WM_INPUT` messages.
    ///
    /// # Arguments
    ///
    /// - `*const Win32RawInputDevice` - Array of raw input device descriptors.
    /// - `u32` - Number of descriptors in the array.
    /// - `u32` - Byte size of `Win32RawInputDevice`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn RegisterRawInputDevices(
        p_raw_input_devices: *const Win32RawInputDevice,
        ui_num_devices: u32,
        cb_size: u32,
    ) -> i32;
    /// Retrieves raw HID input payload bytes from a `WM_INPUT` `HRAWINPUT` handle.
    ///
    /// # Arguments
    ///
    /// - `isize` - `HRAWINPUT` handle (`lParam` of `WM_INPUT`).
    /// - `u32` - Command selector (`RID_INPUT`).
    /// - `*mut c_void` - Output buffer pointer or null to query byte size.
    /// - `*mut u32` - In-out buffer byte size.
    /// - `u32` - Byte size of `Win32RawInputHeader`.
    ///
    /// # Returns
    ///
    /// - `u32` - Bytes copied or `u32::MAX` on error.
    fn GetRawInputData(
        h_raw_input: isize,
        ui_command: u32,
        p_data: *mut c_void,
        pcb_size: *mut u32,
        cb_size_header: u32,
    ) -> u32;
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
    /// Returns non-zero when a Win32 window is currently maximized.
    ///
    /// # Arguments
    ///
    /// - `isize` - Window `HWND`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero if maximized.
    fn IsZoomed(hwnd: isize) -> i32;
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
    /// Blocks the calling thread with zero CPU usage until either one of `p_handles` signals or a Win32 message matching `dw_wake_mask` enters the thread queue.
    ///
    /// # Arguments
    ///
    /// - `u32` - Number of kernel handles in `p_handles`.
    /// - `*const isize` - Optional array of waitable kernel `HANDLE`s (DXGI waitable object, wakeup event).
    /// - `i32` - Non-zero to wait for all handles; `0` to wake on any single handle or message.
    /// - `u32` - Wait timeout in milliseconds (`WIN32_WAIT_INFINITE`).
    /// - `u32` - Win32 input wake mask (`WIN32_QS_ALLINPUT`).
    ///
    /// # Returns
    ///
    /// - `u32` - Win32 wait status code.
    fn MsgWaitForMultipleObjects(
        n_count: u32,
        p_handles: *const isize,
        f_wait_all: i32,
        dw_milliseconds: u32,
        dw_wake_mask: u32,
    ) -> u32;
    /// Fills a client rectangle on a Win32 device context using a solid GDI `HBRUSH`.
    ///
    /// # Arguments
    ///
    /// - `isize` - Destination `HDC`.
    /// - `*const Win32Rect` - Rectangle to fill in client coordinates.
    /// - `isize` - Solid GDI brush handle (`HBRUSH`).
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn FillRect(hdc: isize, lprc: *const Win32Rect, hbr: isize) -> i32;
}

#[link(name = "shell32")]
unsafe extern "system" {
    /// Registers or unregisters a Win32 window to receive `WM_DROPFILES` shell drag-and-drop messages.
    ///
    /// # Arguments
    ///
    /// - `isize` - Target Win32 `HWND`.
    /// - `i32` - Non-zero (`1`) to accept dropped files, `0` to reject them.
    fn DragAcceptFiles(h_wnd: isize, f_accept: i32);
    /// Queries either the count or UTF-16 path of files in a Win32 `HDROP` payload.
    ///
    /// # Arguments
    ///
    /// - `usize` - `HDROP` handle carried in `WM_DROPFILES` `w_param`.
    /// - `u32` - File index or `WIN32_DRAG_QUERY_FILE_COUNT` (`0xFFFF_FFFF`) for total count.
    /// - `*mut u16` - Optional UTF-16 destination buffer (`null_mut()` to query required length).
    /// - `u32` - Capacity of `lpsz_file` in UTF-16 code units.
    ///
    /// # Returns
    ///
    /// - `u32` - File count, required UTF-16 length (excluding NUL), or copied UTF-16 length.
    fn DragQueryFileW(h_drop: usize, i_file: u32, lpsz_file: *mut u16, cch: u32) -> u32;
    /// Retrieves the physical client-area cursor coordinates where files were dropped.
    ///
    /// # Arguments
    ///
    /// - `usize` - `HDROP` handle carried in `WM_DROPFILES` `w_param`.
    /// - `*mut Win32Point` - Out-pointer receiving physical client-area `(x, y)`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero when the drop occurred inside the client area.
    fn DragQueryPoint(h_drop: usize, ppt: *mut Win32Point) -> i32;
    /// Releases shell memory associated with a Win32 `HDROP` handle after reading dropped files.
    ///
    /// # Arguments
    ///
    /// - `usize` - `HDROP` handle to release.
    fn DragFinish(h_drop: usize);
}

#[link(name = "gdi32")]
unsafe extern "system" {
    /// Allocates a solid-color GDI `HBRUSH` from a Win32 `COLORREF` (`0x00BBGGRR`).
    ///
    /// # Arguments
    ///
    /// - `u32` - Win32 `COLORREF` (`0x00BBGGRR`).
    ///
    /// # Returns
    ///
    /// - `isize` - Allocated `HBRUSH` handle or `0` on failure.
    fn CreateSolidBrush(color: u32) -> isize;
    /// Releases an owned GDI object handle (`HBRUSH`, `HPEN`, `HFONT`, `HBITMAP`).
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - GDI object handle (`HGDIOBJ`).
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn DeleteObject(ho: *mut c_void) -> i32;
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
pub(crate) fn win32_enable_high_res_timer() -> bool {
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
pub(crate) fn win32_sleep_precise_us(duration_us: u64) {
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
pub(crate) fn win32_probe_dxgi_swapchain_config() -> Win32DxgiSwapChainConfig {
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
            return (dev_mode.dm_display_frequency as f32).max(MIN_REFRESH_RATE_HZ);
        }
        let hdc: isize = GetDC(hwnd as isize);
        if hdc == 0 {
            return FALLBACK_REFRESH_RATE_HZ;
        }
        let hz: i32 = GetDeviceCaps(hdc, GDI_VREFRESH);
        let _: i32 = ReleaseDC(hwnd as isize, hdc);
        if hz >= 24 {
            (hz as f32).max(MIN_REFRESH_RATE_HZ)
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

/// Enables Per-Monitor-V2 DPI awareness dynamically on Windows 10 1703+, falling back to `shcore.dll!SetProcessDpiAwareness` (Windows 8.1+) and `user32.dll!SetProcessDPIAware` (Windows Vista/7/8).
fn win32_enable_dpi_awareness() {
    let user32_wide: Vec<u16> = win32_wide(WIN32_DLL_USER32);
    // SAFETY: Dynamically resolves optional Windows DPI APIs without adding static IAT dependencies that break pre-Win10 runtimes.
    unsafe {
        let user32: isize = GetModuleHandleW(user32_wide.as_ptr());
        if user32 != 0 {
            let sym: *mut c_void =
                GetProcAddress(user32 as *mut c_void, WIN32_SYM_SET_DPI_CONTEXT.as_ptr());
            if !sym.is_null() {
                let func: Win32SetProcessDpiAwarenessContextEntryPointFn = transmute(sym);
                if func(DPI_AWARENESS_CONTEXT_PER_MONITOR_V2) != 0 {
                    return;
                }
            }
        }
        let shcore_mod: *mut c_void = LoadLibraryA(WIN32_DLL_SHCORE_ASCII.as_ptr());
        if !shcore_mod.is_null() {
            let sym: *mut c_void =
                GetProcAddress(shcore_mod, WIN32_SYM_SET_PROCESS_DPI_AWARENESS.as_ptr());
            if !sym.is_null() {
                let func: Win32ShcoreSetProcessDpiAwarenessEntryPointFn = transmute(sym);
                if func(WIN32_PROCESS_PER_MONITOR_DPI_AWARE) >= 0 {
                    return;
                }
            }
        }
        if user32 != 0 {
            let sym: *mut c_void = GetProcAddress(
                user32 as *mut c_void,
                WIN32_SYM_SET_PROCESS_DPI_AWARE.as_ptr(),
            );
            if !sym.is_null() {
                let func: Win32User32SetProcessDpiAwareLegacyEntryPointFn = transmute(sym);
                let _: i32 = func();
            }
        }
    }
}

/// Queries per-window DPI dynamically via `user32.dll!GetDpiForWindow` (Win10 1607+), falling back to `shcore.dll!GetDpiForMonitor` (Win8.1+) and GDI `GetDeviceCaps(LOGPIXELSX)` (Win7+).
///
/// # Arguments
///
/// - `isize` - Target window `HWND` (`0` queries desktop primary DPI).
///
/// # Returns
///
/// - `u32` - Effective horizontal DPI (default `96`).
#[must_use]
pub(crate) fn win32_dpi_for_window(hwnd: isize) -> u32 {
    let get_dpi_addr: usize = *WIN32_GET_DPI_FOR_WINDOW_FN.get_or_init(|| -> usize {
        let user32_wide: Vec<u16> = win32_wide(WIN32_DLL_USER32);
        // SAFETY: Queries optional Win10 1607+ symbol from already-loaded `user32.dll`.
        unsafe {
            let user32: isize = GetModuleHandleW(user32_wide.as_ptr());
            if user32 != 0 {
                GetProcAddress(user32 as *mut c_void, WIN32_SYM_GET_DPI_FOR_WINDOW.as_ptr())
                    as usize
            } else {
                0
            }
        }
    });
    if get_dpi_addr != 0 && hwnd != 0 {
        // SAFETY: Resolved `user32.dll!GetDpiForWindow` matches `extern "system" fn(isize) -> u32`.
        let dpi: u32 = unsafe {
            let func: Win32User32GetDpiForWindowDynamicEntryPointFn =
                transmute(get_dpi_addr as *const c_void);
            func(hwnd)
        };
        if dpi > 0 {
            return dpi;
        }
    }
    let mon_dpi_addr: usize = *WIN32_GET_DPI_FOR_MONITOR_FN.get_or_init(|| -> usize {
        // SAFETY: Loads optional Win8.1+ `shcore.dll` and resolves `GetDpiForMonitor`.
        unsafe {
            let shcore_mod: *mut c_void = LoadLibraryA(WIN32_DLL_SHCORE_ASCII.as_ptr());
            if !shcore_mod.is_null() {
                GetProcAddress(shcore_mod, WIN32_SYM_GET_DPI_FOR_MONITOR.as_ptr()) as usize
            } else {
                0
            }
        }
    });
    if mon_dpi_addr != 0 && hwnd != 0 {
        // SAFETY: Resolved `shcore.dll!GetDpiForMonitor` writes `u32` effective DPI values for a valid `HMONITOR`.
        unsafe {
            let monitor: isize = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if monitor != 0 {
                let func: Win32GetDpiForMonitorEntryPointFn =
                    transmute(mon_dpi_addr as *const c_void);
                let mut dpi_x: u32 = 0;
                let mut dpi_y: u32 = 0;
                if func(monitor, WIN32_MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) >= 0 && dpi_x > 0
                {
                    return dpi_x;
                }
            }
        }
    }
    // SAFETY: Standard GDI device-context DPI query valid across every Windows release.
    unsafe {
        let hdc: isize = GetDC(hwnd);
        if hdc != 0 {
            let dpi: i32 = GetDeviceCaps(hdc, GDI_LOGPIXELSX);
            let _: i32 = ReleaseDC(hwnd, hdc);
            if dpi > 0 {
                return dpi as u32;
            }
        }
    }
    WIN32_DEFAULT_DPI as u32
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

/// Maps a [`CursorIcon`] to its Win32 predefined `IDC_*` cursor resource identifier.
///
/// # Arguments
///
/// - `CursorIcon` - Requested EUV cursor icon.
///
/// # Returns
///
/// - `usize` - Predefined Win32 `IDC_*` integer identifier.
#[must_use]
pub(crate) const fn win32_cursor_resource_id(cursor: CursorIcon) -> usize {
    match cursor {
        CursorIcon::Pointer | CursorIcon::Grab | CursorIcon::Grabbing => WIN32_IDC_HAND,
        CursorIcon::Text => WIN32_IDC_IBEAM,
        CursorIcon::Crosshair => WIN32_IDC_CROSS,
        CursorIcon::Move => WIN32_IDC_SIZEALL,
        CursorIcon::NotAllowed => WIN32_IDC_NO,
        CursorIcon::EwResize
        | CursorIcon::ColResize
        | CursorIcon::EResize
        | CursorIcon::WResize => WIN32_IDC_SIZEWE,
        CursorIcon::NsResize | CursorIcon::RowResize => WIN32_IDC_SIZENS,
        CursorIcon::Default => WIN32_IDC_ARROW,
    }
}

/// Loads and applies a predefined Win32 cursor resource identifier via `LoadCursorW` + `SetCursor`.
///
/// # Arguments
///
/// - `usize` - Predefined Win32 `IDC_*` resource identifier.
fn win32_set_cursor_by_id(resource_id: usize) {
    // SAFETY: `LoadCursorW(0, MAKEINTRESOURCEW(id))` and `SetCursor` use predefined shared OS cursor handles.
    unsafe {
        let hcursor: isize = LoadCursorW(0, resource_id as *const u16);
        if hcursor != 0 {
            let _: isize = SetCursor(hcursor);
        }
    }
}

/// Records and immediately activates the Win32 cursor matching `cursor`.
///
/// # Arguments
///
/// - `CursorIcon` - Target EUV cursor icon.
pub(crate) fn win32_apply_cursor(cursor: CursorIcon) {
    let resource_id: usize = win32_cursor_resource_id(cursor);
    WIN32_ACTIVE_CURSOR_ID.with(|cell: &Cell<usize>| cell.set(resource_id));
    win32_set_cursor_by_id(resource_id);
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
    let mut def_l_param: isize = l_param;
    match msg {
        WM_CLOSE => {
            win32_push_event(hwnd, Win32EventPayload::Close);
            return 0;
        }
        WM_DESTROY => {
            win32_release_window_background_brush(hwnd);
            win32_push_event(hwnd, Win32EventPayload::Destroyed);
        }
        WM_ACTIVATEAPP => {
            win32_push_event(hwnd, Win32EventPayload::Activated(w_param != 0));
        }
        WM_ERASEBKGND => {
            let hdc: isize = w_param as isize;
            if hdc != 0 {
                let brush: isize = WIN32_WINDOW_BG_BRUSHES.with(
                    |cell: &RefCell<HashMap<isize, (u32, isize)>>| -> isize {
                        cell.try_borrow()
                            .ok()
                            .and_then(|map: Ref<'_, HashMap<isize, (u32, isize)>>| {
                                map.get(&hwnd).map(|entry: &(u32, isize)| entry.1)
                            })
                            .unwrap_or(0)
                    },
                );
                if brush != 0 {
                    let mut client: Win32Rect = Win32Rect::default();
                    // SAFETY: `hdc` is the valid device context in `WM_ERASEBKGND` `wParam` and `brush` is a live owned GDI solid brush.
                    unsafe {
                        if GetClientRect(hwnd, &mut client) != 0 {
                            let _: i32 = FillRect(hdc, &client, brush);
                        }
                    }
                }
            }
            return 1;
        }
        WM_SETCURSOR => {
            if ((l_param as u32) & 0xFFFF) == WIN32_HTCLIENT {
                let resource_id: usize =
                    WIN32_ACTIVE_CURSOR_ID.with(|cell: &Cell<usize>| cell.get());
                win32_set_cursor_by_id(resource_id);
                return 1;
            }
        }
        WM_ENTERSIZEMOVE => {
            let _: bool = notify_native_live_resize(NativeLiveResizeAction::Begin {
                native_window: hwnd as usize,
            });
        }
        WM_EXITSIZEMOVE => {
            let _: bool = notify_native_live_resize(NativeLiveResizeAction::End {
                native_window: hwnd as usize,
            });
        }
        WM_SIZE => {
            let raw_w: u32 = (l_param & 0xFFFF) as u32;
            let raw_h: u32 = ((l_param >> 16) & 0xFFFF) as u32;
            if w_param == SIZE_MINIMIZED || raw_w == 0 || raw_h == 0 {
                win32_push_event(hwnd, Win32EventPayload::Minimized(true));
            } else {
                win32_push_event(hwnd, Win32EventPayload::Minimized(false));
                let phys_w: u32 = raw_w;
                let phys_h: u32 = raw_h;
                let dpi: u32 = win32_dpi_for_window(hwnd);
                let scale: f32 = clamp_viewport_scale(if dpi > 0 {
                    (dpi as f32) / WIN32_DEFAULT_DPI
                } else {
                    1.0
                });
                let log_w: u32 = ((phys_w as f32) / scale).round().max(1.0) as u32;
                let log_h: u32 = ((phys_h as f32) / scale).round().max(1.0) as u32;
                let handled: bool = notify_native_live_resize(NativeLiveResizeAction::Resize {
                    native_window: hwnd as usize,
                    logical_width: log_w,
                    logical_height: log_h,
                    physical_width: phys_w,
                    physical_height: phys_h,
                    scale_factor: scale,
                });
                if !handled {
                    win32_push_event(hwnd, Win32EventPayload::Resized(phys_w, phys_h, scale));
                }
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
            let log_w: u32 = ((phys_w as f32) / scale).round().max(1.0) as u32;
            let log_h: u32 = ((phys_h as f32) / scale).round().max(1.0) as u32;
            let handled: bool = notify_native_live_resize(NativeLiveResizeAction::Resize {
                native_window: hwnd as usize,
                logical_width: log_w,
                logical_height: log_h,
                physical_width: phys_w,
                physical_height: phys_h,
                scale_factor: scale,
            });
            if !handled {
                win32_push_event(hwnd, Win32EventPayload::Resized(phys_w, phys_h, scale));
            }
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
        WM_INPUT => {
            let mut packet: Win32RawInputMousePacket = Win32RawInputMousePacket::default();
            let mut pkt_size: u32 = size_of::<Win32RawInputMousePacket>() as u32;
            // SAFETY: `packet` is sized for `RAWINPUTHEADER + RAWMOUSE` and `l_param` is a live `HRAWINPUT` handle.
            let copied: u32 = unsafe {
                GetRawInputData(
                    l_param,
                    RID_INPUT,
                    (&mut packet as *mut Win32RawInputMousePacket).cast::<c_void>(),
                    &mut pkt_size,
                    size_of::<Win32RawInputHeader>() as u32,
                )
            };
            if copied != u32::MAX
                && packet.header.dw_type == RIM_TYPEMOUSE
                && (packet.mouse.us_flags & MOUSE_MOVE_ABSOLUTE) == 0
                && (packet.mouse.l_last_x != 0 || packet.mouse.l_last_y != 0)
            {
                win32_push_event(
                    hwnd,
                    Win32EventPayload::RawPointerDelta(
                        packet.mouse.l_last_x,
                        packet.mouse.l_last_y,
                        win32_modifiers(),
                    ),
                );
            }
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
            let step_per_detent: f32 = 52.0;
            let max_event_delta: f32 = 156.0;
            let dy: f32 = (-((wheel_delta as f32) / 120.0) * step_per_detent)
                .clamp(-max_event_delta, max_event_delta);
            win32_push_event(hwnd, Win32EventPayload::Scroll(dy));
        }
        WM_KEYDOWN => {
            let repeat: bool = (l_param & (1 << 30)) != 0;
            let vk_code: u32 = w_param as u32;
            let code: KeyCode = win32_vk_to_keycode(vk_code);
            let mut mods: Modifiers = win32_modifiers();
            if vk_code == 0x10 || vk_code == 0xA0 || vk_code == 0xA1 {
                mods.set_shift(true);
            }
            win32_push_event(hwnd, Win32EventPayload::KeyDown(code, mods, repeat));
        }
        WM_KEYUP => {
            let vk_code: u32 = w_param as u32;
            let code: KeyCode = win32_vk_to_keycode(vk_code);
            let mut mods: Modifiers = win32_modifiers();
            if vk_code == 0x10 || vk_code == 0xA0 || vk_code == 0xA1 {
                mods.set_shift(false);
            }
            win32_push_event(hwnd, Win32EventPayload::KeyUp(code, mods));
        }
        WM_CHAR => {
            let decoded: Option<char> =
                WIN32_PENDING_HIGH_SURROGATE.with(|cell: &Cell<Option<u16>>| {
                    let mut pending: Option<u16> = cell.get();
                    let out: Option<char> = decode_utf16_wm_char(&mut pending, w_param as u16);
                    cell.set(pending);
                    out
                });
            if let Some(ch) = decoded {
                win32_push_event(hwnd, Win32EventPayload::Text(ch));
            }
        }
        WM_IME_STARTCOMPOSITION => {
            WIN32_PENDING_HIGH_SURROGATE.with(|cell: &Cell<Option<u16>>| cell.set(None));
            win32_push_event(hwnd, Win32EventPayload::ImeEnabled);
        }
        WM_IME_COMPOSITION => {
            def_l_param = win32_handle_ime_composition(hwnd, l_param);
        }
        WM_IME_ENDCOMPOSITION => {
            win32_push_event(hwnd, Win32EventPayload::ImePreedit(String::new(), None));
        }
        WM_DROPFILES => {
            let h_drop: usize = w_param;
            if h_drop != 0 {
                let mut drop_pt: Win32Point = Win32Point { x: 0, y: 0 };
                // SAFETY: `h_drop` is a live `HDROP` handle delivered by `WM_DROPFILES` and released via `DragFinish`.
                let paths: Vec<String> = unsafe {
                    let _: i32 = DragQueryPoint(h_drop, &mut drop_pt);
                    let file_count: u32 =
                        DragQueryFileW(h_drop, WIN32_DRAG_QUERY_FILE_COUNT, null_mut(), 0);
                    let mut out_paths: Vec<String> = Vec::with_capacity(file_count as usize);
                    for idx in 0..file_count {
                        let needed: u32 = DragQueryFileW(h_drop, idx, null_mut(), 0);
                        if needed > 0 {
                            let mut buf: Vec<u16> = vec![0u16; (needed as usize).saturating_add(1)];
                            let copied: u32 =
                                DragQueryFileW(h_drop, idx, buf.as_mut_ptr(), buf.len() as u32);
                            if copied > 0 {
                                let path_str: String =
                                    String::from_utf16_lossy(&buf[..(copied as usize)]);
                                if !path_str.is_empty() {
                                    out_paths.push(path_str);
                                }
                            }
                        }
                    }
                    DragFinish(h_drop);
                    out_paths
                };
                if !paths.is_empty() {
                    win32_push_event(
                        hwnd,
                        Win32EventPayload::FileDropped(paths, drop_pt.x, drop_pt.y),
                    );
                }
            }
            return 0;
        }
        _ => {}
    }
    // SAFETY: Direct delegation to standard Win32 default window procedure.
    unsafe { DefWindowProcW(hwnd, msg, w_param, def_l_param) }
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
        DragAcceptFiles(hwnd, 1);
        let init_bg: Color = win32_initial_window_bg_color(config, win32_system_theme());
        win32_apply_window_background_color(hwnd, init_bg);
        if config.get_always_on_top() {
            let _: i32 = SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE_NOSIZE);
        }
        let raw_mouse: Win32RawInputDevice = Win32RawInputDevice {
            us_usage_page: HID_USAGE_PAGE_GENERIC,
            us_usage: HID_USAGE_GENERIC_MOUSE,
            dw_flags: 0,
            hwnd_target: hwnd,
        };
        let _: i32 =
            RegisterRawInputDevices(&raw_mouse, 1, size_of::<Win32RawInputDevice>() as u32);
        let dpi: u32 = win32_dpi_for_window(hwnd);
        let scale: f32 = if dpi > 0 {
            (dpi as f32) / WIN32_DEFAULT_DPI
        } else {
            1.0
        };
        Ok((hwnd as usize, hinstance as usize, scale))
    }
}

/// Confines or releases the Win32 mouse cursor inside `hwnd`'s client area and toggles cursor visibility for pointer lock.
///
/// # Arguments
///
/// - `usize` - Target Win32 `HWND`.
/// - `bool` - `true` to confine and hide the cursor; `false` to release confinement and show the cursor.
pub(crate) fn win32_set_pointer_lock(hwnd: usize, locked: bool) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Standard Win32 cursor confinement and visibility APIs invoked with a valid `HWND`.
    unsafe {
        if locked {
            let mut client: Win32Rect = Win32Rect::default();
            if GetClientRect(hwnd as isize, &mut client) != 0 {
                let mut tl: Win32Point = Win32Point {
                    x: client.left,
                    y: client.top,
                };
                let mut br: Win32Point = Win32Point {
                    x: client.right,
                    y: client.bottom,
                };
                if ClientToScreen(hwnd as isize, &mut tl) != 0
                    && ClientToScreen(hwnd as isize, &mut br) != 0
                {
                    let screen_rect: Win32Rect = Win32Rect {
                        left: tl.x,
                        top: tl.y,
                        right: br.x,
                        bottom: br.y,
                    };
                    let _: i32 = ClipCursor(&screen_rect);
                }
            }
            for _ in 0..8 {
                if ShowCursor(0) < 0 {
                    break;
                }
            }
        } else {
            let _: i32 = ClipCursor(null());
            for _ in 0..8 {
                if ShowCursor(1) >= 0 {
                    break;
                }
            }
        }
    }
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
                let bgra: Vec<u8> = pack_bgra_subrect(framebuffer, x0, y0, rw, rh);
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

/// Creates an auto-reset kernel wakeup event handle for waking `MsgWaitForMultipleObjects` from any thread.
///
/// # Returns
///
/// - `isize` - Kernel `HANDLE` or `0` on failure.
pub(crate) fn win32_create_wake_event() -> isize {
    // SAFETY: Standard Win32 auto-reset unnamed event creation.
    unsafe { CreateEventW(null(), 0, 0, null()) }
}

/// Signals `handle` so a thread blocked inside `MsgWaitForMultipleObjects` wakes immediately.
///
/// # Arguments
///
/// - `isize` - Event `HANDLE` created by `win32_create_wake_event`.
///
/// # Returns
///
/// - `bool` - `true` when `SetEvent` succeeded.
pub(crate) fn win32_signal_wake_event(handle: isize) -> bool {
    if handle == 0 {
        return false;
    }
    // SAFETY: `handle` is a valid kernel event handle owned by `WindowsPlatform`.
    unsafe { SetEvent(handle) != 0 }
}

/// Closes a Win32 kernel handle cleanly when non-zero.
///
/// # Arguments
///
/// - `isize` - Kernel `HANDLE` to close.
pub(crate) fn win32_close_handle(handle: isize) {
    if handle == 0 {
        return;
    }
    // SAFETY: `handle` is an owned Win32 kernel handle.
    unsafe {
        let _: i32 = CloseHandle(handle);
    }
}

/// Blocks the thread with zero CPU usage via Win32 `MsgWaitForMultipleObjects` until either a Win32 window message or one of `wait_handles` signals.
///
/// # Arguments
///
/// - `&[isize]` - Active waitable kernel handles (wakeup event and DXGI waitable swapchain handles).
/// - `u32` - Timeout in milliseconds (`WIN32_WAIT_INFINITE` for unbounded idle sleep).
///
/// # Returns
///
/// - `u32` - Win32 wait status code returned by `MsgWaitForMultipleObjects`.
pub(crate) fn win32_wait_for_events(wait_handles: &[isize], timeout_ms: u32) -> u32 {
    let count: u32 = wait_handles.len().min(63) as u32;
    let ptr: *const isize = if count == 0 {
        null()
    } else {
        wait_handles.as_ptr()
    };
    // SAFETY: `ptr` points to `count` valid kernel handles for the synchronous blocking wait.
    unsafe { MsgWaitForMultipleObjects(count, ptr, 0, timeout_ms, WIN32_QS_ALLINPUT) }
}

/// Dynamically loads `dxgi.dll`, `d3d11.dll`, and `d3dcompiler_47.dll` via `LoadLibraryA` and resolves GPU entry points once per process.
///
/// # Returns
///
/// - `&'static Win32D3d11Syms` - Cached dynamic D3D11/DXGI procedure table.
pub(crate) fn win32_d3d11_syms() -> &'static Win32D3d11Syms {
    WIN32_D3D11_SYMS.get_or_init(|| -> Win32D3d11Syms {
        // SAFETY: Loads system graphics DLLs via static null-terminated ASCII names and resolves exported symbols.
        unsafe {
            let dxgi_mod: *mut c_void = LoadLibraryA(WIN32_DLL_DXGI_ASCII.as_ptr());
            let d3d11_mod: *mut c_void = LoadLibraryA(WIN32_DLL_D3D11_ASCII.as_ptr());
            let compiler_mod_47: *mut c_void = LoadLibraryA(WIN32_DLL_D3DCOMPILER_ASCII.as_ptr());
            let compiler_mod: *mut c_void = if !compiler_mod_47.is_null() {
                compiler_mod_47
            } else {
                LoadLibraryA(WIN32_DLL_D3DCOMPILER_43_ASCII.as_ptr())
            };
            let create_dxgi_factory1: usize = if !dxgi_mod.is_null() {
                GetProcAddress(dxgi_mod, WIN32_SYM_CREATE_DXGI_FACTORY1.as_ptr()) as usize
            } else {
                0
            };
            let d3d11_create_device: usize = if !d3d11_mod.is_null() {
                GetProcAddress(d3d11_mod, WIN32_SYM_D3D11_CREATE_DEVICE.as_ptr()) as usize
            } else {
                0
            };
            let d3d_compile: usize = if !compiler_mod.is_null() {
                GetProcAddress(compiler_mod, WIN32_SYM_D3D_COMPILE.as_ptr()) as usize
            } else {
                0
            };
            Win32D3d11Syms {
                create_dxgi_factory1,
                d3d11_create_device,
                d3d_compile,
            }
        }
    })
}

/// Dynamically loads `imm32.dll` via `LoadLibraryA` and resolves IME entry points once per process.
///
/// # Returns
///
/// - `&'static Win32Imm32Syms` - Cached dynamic IMM32 procedure table.
pub(crate) fn win32_imm32_syms() -> &'static Win32Imm32Syms {
    WIN32_IMM32_SYMS.get_or_init(|| -> Win32Imm32Syms {
        // SAFETY: Loads system `imm32.dll` via static null-terminated ASCII name and resolves exported symbols.
        unsafe {
            let imm_mod: *mut c_void = LoadLibraryA(WIN32_DLL_IMM32_ASCII.as_ptr());
            if imm_mod.is_null() {
                return Win32Imm32Syms::default();
            }
            Win32Imm32Syms {
                imm_get_context: GetProcAddress(imm_mod, WIN32_SYM_IMM_GET_CONTEXT.as_ptr())
                    as usize,
                imm_release_context: GetProcAddress(imm_mod, WIN32_SYM_IMM_RELEASE_CONTEXT.as_ptr())
                    as usize,
                imm_set_composition_window: GetProcAddress(
                    imm_mod,
                    WIN32_SYM_IMM_SET_COMPOSITION_WINDOW.as_ptr(),
                ) as usize,
                imm_set_candidate_window: GetProcAddress(
                    imm_mod,
                    WIN32_SYM_IMM_SET_CANDIDATE_WINDOW.as_ptr(),
                ) as usize,
                imm_set_composition_font_w: GetProcAddress(
                    imm_mod,
                    WIN32_SYM_IMM_SET_COMPOSITION_FONT_W.as_ptr(),
                ) as usize,
                imm_get_composition_string_w: GetProcAddress(
                    imm_mod,
                    WIN32_SYM_IMM_GET_COMPOSITION_STRING_W.as_ptr(),
                ) as usize,
                imm_notify_ime: GetProcAddress(imm_mod, WIN32_SYM_IMM_NOTIFY_IME.as_ptr()) as usize,
            }
        }
    })
}

/// Applies or cancels the Win32 IMM32 composition window, candidate exclusion rect, and composition font for `hwnd`.
///
/// # Arguments
///
/// - `usize` - Target Win32 `HWND` (`0` is a no-op).
/// - `bool` - Whether IME input is enabled on the focused control.
/// - `Rect` - Logical-pixel caret/anchor rectangle inside the client area.
/// - `f32` - Fallback DPI scale factor when `GetDpiForWindow` returns `0`.
pub(crate) fn win32_set_ime(hwnd: usize, enabled: bool, rect: Rect, scale_factor: f32) {
    if hwnd == 0 {
        return;
    }
    let syms: &'static Win32Imm32Syms = win32_imm32_syms();
    let get_addr: usize = syms.get_imm_get_context();
    let rel_addr: usize = syms.get_imm_release_context();
    if get_addr == 0 || rel_addr == 0 {
        return;
    }
    let hwnd_raw: isize = hwnd as isize;
    // SAFETY: Function pointers originate from `imm32.dll` and match Win32 `<imm.h>` ABI signatures.
    unsafe {
        let get_ctx: Win32Imm32GetContextEntryPointFn = transmute(get_addr);
        let rel_ctx: Win32Imm32ReleaseContextEntryPointFn = transmute(rel_addr);
        let himc: isize = get_ctx(hwnd_raw);
        if himc == 0 {
            return;
        }
        if !enabled {
            let notify_addr: usize = syms.get_imm_notify_ime();
            if notify_addr != 0 {
                let notify_fn: Win32Imm32NotifyImeEntryPointFn = transmute(notify_addr);
                let _: i32 = notify_fn(himc, NI_COMPOSITIONSTR, CPS_CANCEL, 0);
            }
            let _: i32 = rel_ctx(hwnd_raw, himc);
            return;
        }
        let dpi: u32 = win32_dpi_for_window(hwnd_raw);
        let scale: f32 = clamp_viewport_scale(if dpi > 0 {
            (dpi as f32) / WIN32_DEFAULT_DPI
        } else {
            scale_factor
        });
        let px: i32 = (rect.get_x() * scale).round() as i32;
        let py: i32 = (rect.get_y() * scale).round() as i32;
        let pw: i32 = (rect.get_width().max(1.0) * scale).round().max(1.0) as i32;
        let ph: i32 = (rect.get_height().max(12.0) * scale).round().max(1.0) as i32;
        let area: Win32Rect = Win32Rect {
            left: px,
            top: py,
            right: px.saturating_add(pw),
            bottom: py.saturating_add(ph),
        };
        let comp_addr: usize = syms.get_imm_set_composition_window();
        if comp_addr != 0 {
            let set_comp: Win32ImmSetCompositionWindowFn = transmute(comp_addr);
            let comp_form: Win32CompositionForm = Win32CompositionForm {
                dw_style: CFS_POINT | CFS_FORCE_POSITION,
                pt_current_pos: Win32Point { x: px, y: py },
                rc_area: area,
            };
            let _: i32 = set_comp(himc, &comp_form);
        }
        let cand_addr: usize = syms.get_imm_set_candidate_window();
        if cand_addr != 0 {
            let set_cand: Win32ImmSetCandidateWindowFn = transmute(cand_addr);
            for idx in 0_u32..4_u32 {
                let cand_form: Win32CandidateForm = Win32CandidateForm {
                    dw_index: idx,
                    dw_style: CFS_EXCLUDE,
                    pt_current_pos: Win32Point { x: px, y: py },
                    rc_area: area,
                };
                let _: i32 = set_cand(himc, &cand_form);
            }
        }
        let font_addr: usize = syms.get_imm_set_composition_font_w();
        if font_addr != 0 {
            let set_font: Win32ImmSetCompositionFontWFn = transmute(font_addr);
            let mut log_font: Win32LogFontW = Win32LogFontW {
                lf_height: -ph.max(8),
                lf_weight: 400,
                lf_char_set: 1,
                ..Win32LogFontW::default()
            };
            for (slot, unit) in log_font
                .lf_face_name
                .iter_mut()
                .take(WIN32_LF_FACESIZE - 1)
                .zip(WIN32_IME_FONT_FACE.encode_utf16())
            {
                *slot = unit;
            }
            let _: i32 = set_font(himc, &log_font);
        }
        let _: i32 = rel_ctx(hwnd_raw, himc);
    }
}

/// Reads a UTF-16 composition or result string from an active Win32 `HIMC` via `ImmGetCompositionStringW`.
///
/// # Arguments
///
/// - `isize` - Active Win32 `HIMC` handle.
/// - `u32` - IMM32 retrieval flag (`GCS_COMPSTR` or `GCS_RESULTSTR`).
/// - `Win32ImmGetCompositionStringWFn` - Resolved `ImmGetCompositionStringW` procedure pointer.
///
/// # Returns
///
/// - `Option<String>` - Decoded UTF-8 string, or `None` when IMM32 reports no data or an error.
fn win32_read_imm_string(
    himc: isize,
    index: u32,
    get_str: Win32ImmGetCompositionStringWFn,
) -> Option<String> {
    // SAFETY: Queries required byte count with null buffer, then writes into a freshly sized `Vec<u16>`.
    let byte_len: i32 = unsafe { get_str(himc, index, null_mut(), 0) };
    if byte_len < 0 {
        return None;
    }
    if byte_len == 0 {
        return Some(String::new());
    }
    let u16_len: usize = (byte_len as usize).saturating_add(1) / 2;
    let mut buf: Vec<u16> = vec![0_u16; u16_len];
    let buf_bytes: u32 = u16_len.saturating_mul(2) as u32;
    // SAFETY: `buf` holds at least `buf_bytes` writable bytes.
    let written: i32 =
        unsafe { get_str(himc, index, buf.as_mut_ptr().cast::<c_void>(), buf_bytes) };
    if written < 0 {
        return None;
    }
    let actual_u16: usize = ((written as usize) / 2).min(u16_len);
    Some(String::from_utf16_lossy(&buf[..actual_u16]))
}

/// Handles `WM_IME_COMPOSITION`, queuing `ImeCommit` / `ImePreedit` and stripping `GCS_RESULTSTR` from `l_param` to avoid duplicate `WM_CHAR` messages.
///
/// # Arguments
///
/// - `isize` - Originating Win32 `HWND`.
/// - `isize` - Incoming `WM_IME_COMPOSITION` `LPARAM` bitmask.
///
/// # Returns
///
/// - `isize` - Updated `LPARAM` forwarded to `DefWindowProcW`.
fn win32_handle_ime_composition(hwnd: isize, l_param: isize) -> isize {
    if l_param == 0 {
        win32_push_event(hwnd, Win32EventPayload::ImePreedit(String::new(), None));
        return 0;
    }
    let syms: &'static Win32Imm32Syms = win32_imm32_syms();
    let get_addr: usize = syms.get_imm_get_context();
    let rel_addr: usize = syms.get_imm_release_context();
    let str_addr: usize = syms.get_imm_get_composition_string_w();
    if get_addr == 0 || rel_addr == 0 || str_addr == 0 {
        return l_param;
    }
    let flags: u32 = l_param as u32;
    let mut next_l_param: isize = l_param;
    // SAFETY: Function pointers originate from `imm32.dll` and `hwnd` is a live Win32 window.
    unsafe {
        let get_ctx: Win32Imm32GetContextEntryPointFn = transmute(get_addr);
        let rel_ctx: Win32Imm32ReleaseContextEntryPointFn = transmute(rel_addr);
        let get_str: Win32ImmGetCompositionStringWFn = transmute(str_addr);
        let himc: isize = get_ctx(hwnd);
        if himc == 0 {
            return l_param;
        }
        if (flags & GCS_RESULTSTR) != 0
            && let Some(committed) = win32_read_imm_string(himc, GCS_RESULTSTR, get_str)
            && !committed.is_empty()
        {
            win32_push_event(hwnd, Win32EventPayload::ImeCommit(committed));
            next_l_param &= !(GCS_RESULTSTR as isize);
        }
        if (flags & GCS_COMPSTR) != 0
            && let Some(comp) = win32_read_imm_string(himc, GCS_COMPSTR, get_str)
        {
            let cursor_opt: Option<(usize, usize)> = if (flags & GCS_CURSORPOS) != 0 {
                let raw_pos: i32 = get_str(himc, GCS_CURSORPOS, null_mut(), 0);
                if raw_pos >= 0 {
                    let utf16_pos: usize = (raw_pos as usize) & 0xFFFF;
                    let byte_pos: usize = utf16_offset_to_utf8_byte(&comp, utf16_pos);
                    Some((byte_pos, byte_pos))
                } else {
                    None
                }
            } else {
                None
            };
            win32_push_event(hwnd, Win32EventPayload::ImePreedit(comp, cursor_opt));
        }
        let _: i32 = rel_ctx(hwnd, himc);
    }
    next_l_param
}

/// Reads the COM vtable entry at `slot` from an active COM interface pointer.
///
/// # Arguments
///
/// - `*mut c_void` - Non-null COM interface pointer.
/// - `usize` - Zero-based vtable slot index.
///
/// # Returns
///
/// - `*const c_void` - Function pointer stored in the COM vtable slot.
unsafe fn win32_com_vtable_slot(obj: *mut c_void, slot: usize) -> *const c_void {
    // SAFETY: Caller guarantees `obj` is a valid COM interface pointer whose first word is its vtable pointer.
    let vtable: *const *const c_void = unsafe { *obj.cast::<*const *const c_void>() };
    // SAFETY: Caller guarantees `slot` is within the interface's COM vtable bounds.
    unsafe { *vtable.add(slot) }
}

/// Invokes `IUnknown::Release` on a COM object pointer stored as `usize`.
///
/// # Arguments
///
/// - `usize` - COM interface pointer (`0` is a no-op).
pub(crate) fn win32_com_release(obj_addr: usize) {
    if obj_addr == 0 {
        return;
    }
    let obj: *mut c_void = obj_addr as *mut c_void;
    // SAFETY: `obj` is a live COM interface implementing `IUnknown::Release` at vtable slot 2.
    unsafe {
        let release_fn: Win32ComUnknownReleaseVtableFn = transmute(win32_com_vtable_slot(obj, 2));
        let _: u32 = release_fn(obj);
    }
}

/// Invokes `IUnknown::QueryInterface` on `obj` for `iid` and returns the queried COM pointer on success.
///
/// # Arguments
///
/// - `*mut c_void` - Source COM interface pointer.
/// - `&[u8; 16]` - Target COM interface GUID bytes.
///
/// # Returns
///
/// - `Option<*mut c_void>` - Queried interface pointer when `S_OK`.
unsafe fn win32_com_query_interface(obj: *mut c_void, iid: &[u8; 16]) -> Option<*mut c_void> {
    if obj.is_null() {
        return None;
    }
    let mut out: *mut c_void = null_mut();
    // SAFETY: `IUnknown::QueryInterface` occupies vtable slot 0 on every COM interface.
    let hr: i32 = unsafe {
        let qi_fn: Win32ComQueryInterfaceVtableFn = transmute(win32_com_vtable_slot(obj, 0));
        qi_fn(obj, iid, &mut out)
    };
    if hr >= 0 && !out.is_null() {
        Some(out)
    } else {
        None
    }
}

/// Compiles an arbitrary HLSL SM 5.0 shader `source` (`entry` and `target`) via `d3dcompiler_47.dll!D3DCompile`.
///
/// # Arguments
///
/// - `usize` - Resolved `D3DCompile` function pointer.
/// - `&str` - HLSL source text to compile.
/// - `&str` - Null-terminated HLSL entry-point symbol.
/// - `&str` - Null-terminated shader profile (`vs_5_0\0` or `ps_5_0\0`).
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Compiled DXBC shader bytecode on success.
unsafe fn win32_compile_hlsl_source(
    d3d_compile: usize,
    source: &str,
    entry: &str,
    target: &str,
) -> Option<Vec<u8>> {
    if d3d_compile == 0 || source.is_empty() {
        return None;
    }
    let mut code_blob: *mut c_void = null_mut();
    let mut err_blob: *mut c_void = null_mut();
    // SAFETY: Invokes standard `D3DCompile` ABI from `d3dcompiler_47.dll`.
    let hr: i32 = unsafe {
        let compile_fn: Win32D3dCompileEntryPointFn = transmute(d3d_compile as *const c_void);
        compile_fn(
            source.as_ptr().cast::<c_void>(),
            source.len(),
            null(),
            null(),
            null(),
            entry.as_ptr(),
            target.as_ptr(),
            0,
            0,
            &mut code_blob,
            &mut err_blob,
        )
    };
    win32_com_release(err_blob as usize);
    if hr < 0 || code_blob.is_null() {
        win32_com_release(code_blob as usize);
        return None;
    }
    // SAFETY: `ID3DBlob::GetBufferPointer` is vtable slot 3 and `GetBufferSize` is slot 4.
    let bytecode: Vec<u8> = unsafe {
        let ptr_fn: Win32D3dBlobGetBufferPointerVtableFn =
            transmute(win32_com_vtable_slot(code_blob, 3));
        let len_fn: Win32D3dBlobGetBufferSizeVtableFn =
            transmute(win32_com_vtable_slot(code_blob, 4));
        let ptr: *const u8 = ptr_fn(code_blob).cast::<u8>();
        let len: usize = len_fn(code_blob);
        if ptr.is_null() || len == 0 {
            Vec::new()
        } else {
            from_raw_parts(ptr, len).to_vec()
        }
    };
    win32_com_release(code_blob as usize);
    if bytecode.is_empty() {
        None
    } else {
        Some(bytecode)
    }
}

/// Compiles `HLSL_UI_SHADER` (`entry` and `target`) via `d3dcompiler_47.dll!D3DCompile`.
///
/// # Arguments
///
/// - `usize` - Resolved `D3DCompile` function pointer.
/// - `&str` - Null-terminated HLSL entry-point symbol (`VSMain\0` or `PSMain\0`).
/// - `&str` - Null-terminated shader profile (`vs_5_0\0` or `ps_5_0\0`).
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Compiled DXBC shader bytecode on success.
unsafe fn win32_compile_hlsl(d3d_compile: usize, entry: &str, target: &str) -> Option<Vec<u8>> {
    // SAFETY: Delegates to `win32_compile_hlsl_source` with static `HLSL_UI_SHADER`.
    unsafe { win32_compile_hlsl_source(d3d_compile, HLSL_UI_SHADER, entry, target) }
}

/// Creates a 2D D3D11 texture and matching `ID3D11ShaderResourceView` populated with initial `pixels`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `u32` - Texture width in texels.
/// - `u32` - Texture height in texels.
/// - `u32` - DXGI format (`DXGI_FORMAT_R8_UNORM` or `DXGI_FORMAT_R8G8B8A8_UNORM`).
/// - `&[u8]` - Tightly packed initial texel payload.
/// - `u32` - Row pitch in bytes.
///
/// # Returns
///
/// - `Option<(usize, usize)>` - `(texture, srv)` COM pointers stored as `usize`.
unsafe fn win32_d3d11_create_texture_with_srv(
    device: *mut c_void,
    width: u32,
    height: u32,
    format: u32,
    pixels: &[u8],
    row_pitch: u32,
) -> Option<(usize, usize)> {
    let invalid_dim: bool = width == 0 || height == 0;
    if device.is_null() || invalid_dim {
        return None;
    }
    let oversized_dim: bool =
        width > WIN32_D3D11_MAX_TEXTURE_DIM || height > WIN32_D3D11_MAX_TEXTURE_DIM;
    if oversized_dim || row_pitch == 0 {
        return None;
    }
    let required_bytes: usize = (row_pitch as usize).saturating_mul(height as usize);
    if pixels.len() < required_bytes {
        return None;
    }
    let tex_desc: D3d11Texture2dDesc = D3d11Texture2dDesc {
        width,
        height,
        mip_levels: 1,
        array_size: 1,
        format,
        sample_desc: DxgiSampleDesc {
            count: 1,
            quality: 0,
        },
        usage: D3D11_USAGE_DEFAULT,
        bind_flags: D3D11_BIND_SHADER_RESOURCE,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    let init_data: D3d11SubresourceData = D3d11SubresourceData {
        sys_mem: pixels.as_ptr().cast::<c_void>(),
        sys_mem_pitch: row_pitch,
        sys_mem_slice_pitch: 0,
    };
    let mut tex: *mut c_void = null_mut();
    // SAFETY: `ID3D11Device::CreateTexture2D` occupies vtable slot 5.
    let tex_hr: i32 = unsafe {
        let create_tex: Win32D3d11CreateTexture2dVtableFn =
            transmute(win32_com_vtable_slot(device, 5));
        create_tex(device, &tex_desc, &init_data, &mut tex)
    };
    if tex_hr < 0 || tex.is_null() {
        return None;
    }
    let srv_desc: D3d11SrvDesc = D3d11SrvDesc {
        format,
        view_dimension: D3D11_SRV_DIMENSION_TEXTURE2D,
        union_first: 0,
        union_second: 1,
        union_pad: [0; 2],
    };
    let mut srv: *mut c_void = null_mut();
    // SAFETY: `ID3D11Device::CreateShaderResourceView` occupies vtable slot 7.
    let srv_hr: i32 = unsafe {
        let create_srv: Win32D3d11CreateSrvVtableFn = transmute(win32_com_vtable_slot(device, 7));
        create_srv(device, tex, &srv_desc, &mut srv)
    };
    if srv_hr < 0 || srv.is_null() {
        win32_com_release(tex as usize);
        return None;
    }
    Some((tex as usize, srv as usize))
}

/// Creates a render target view over swapchain backbuffer 0.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `*mut c_void` - Live `IDXGISwapChain1*`.
///
/// # Returns
///
/// - `Option<usize>` - `ID3D11RenderTargetView*` stored as `usize`.
unsafe fn win32_d3d11_create_backbuffer_rtv(
    device: *mut c_void,
    swap_chain: *mut c_void,
) -> Option<usize> {
    let mut backbuffer: *mut c_void = null_mut();
    // SAFETY: `IDXGISwapChain::GetBuffer` occupies vtable slot 9.
    let buf_hr: i32 = unsafe {
        let get_buf: Win32DxgiGetBufferVtableFn = transmute(win32_com_vtable_slot(swap_chain, 9));
        get_buf(swap_chain, 0, &IID_ID3D11_TEXTURE2D, &mut backbuffer)
    };
    if buf_hr < 0 || backbuffer.is_null() {
        return None;
    }
    let mut rtv: *mut c_void = null_mut();
    // SAFETY: `ID3D11Device::CreateRenderTargetView` occupies vtable slot 9.
    let rtv_hr: i32 = unsafe {
        let create_rtv: Win32D3d11CreateRtvVtableFn = transmute(win32_com_vtable_slot(device, 9));
        create_rtv(device, backbuffer, null(), &mut rtv)
    };
    win32_com_release(backbuffer as usize);
    if rtv_hr < 0 || rtv.is_null() {
        None
    } else {
        Some(rtv as usize)
    }
}

/// Dynamically initializes a native D3D11 + DXGI 1.6 waitable swapchain and compiles the `HLSL_UI_SHADER` instanced uber-shader pipeline for `hwnd`.
///
/// # Arguments
///
/// - `usize` - Live Win32 `HWND`.
/// - `u32` - Initial physical backbuffer width in pixels.
/// - `u32` - Initial physical backbuffer height in pixels.
/// - `Win32DxgiSwapChainConfig` - Probed DXGI waitable/tearing capability descriptor.
///
/// # Returns
///
/// - `Option<Win32D3d11SwapChain>` - Initialized native D3D11 presenter, or `None` when headless/unavailable.
pub(crate) fn win32_d3d11_create_swapchain(
    hwnd: usize,
    width: u32,
    height: u32,
    dxgi_cfg: Win32DxgiSwapChainConfig,
) -> Option<Win32D3d11SwapChain> {
    if cfg!(target_arch = "x86") || hwnd == 0 || !dxgi_cfg.get_dxgi_available() {
        return None;
    }
    let syms: &Win32D3d11Syms = win32_d3d11_syms();
    if syms.get_create_dxgi_factory1() == 0
        || syms.get_d3d11_create_device() == 0
        || syms.get_d3d_compile() == 0
    {
        return None;
    }
    if width == 0 || height == 0 {
        return None;
    }
    let w: u32 = width.clamp(1, WIN32_D3D11_MAX_TEXTURE_DIM);
    let h: u32 = height.clamp(1, WIN32_D3D11_MAX_TEXTURE_DIM);
    // SAFETY: All COM calls validate HRESULT and null pointers; intermediate handles are owned by `Win32D3d11SwapChain` whose `Drop` releases every acquired COM object.
    unsafe {
        let feature_levels: [u32; 3] = [
            D3D_FEATURE_LEVEL_11_0,
            D3D_FEATURE_LEVEL_10_1,
            D3D_FEATURE_LEVEL_10_0,
        ];
        let mut device: *mut c_void = null_mut();
        let mut context: *mut c_void = null_mut();
        let mut chosen_level: u32 = 0;
        let create_dev: Win32D3d11CreateDeviceEntryPointFn =
            transmute(syms.get_d3d11_create_device() as *const c_void);
        let dev_hr: i32 = create_dev(
            null_mut(),
            D3D_DRIVER_TYPE_HARDWARE,
            0,
            0,
            feature_levels.as_ptr(),
            feature_levels.len() as u32,
            D3D11_SDK_VERSION,
            &mut device,
            &mut chosen_level,
            &mut context,
        );
        if dev_hr < 0 || device.is_null() || context.is_null() {
            win32_com_release(context as usize);
            win32_com_release(device as usize);
            return None;
        }
        let mut swapchain_state: Win32D3d11SwapChain = Win32D3d11SwapChain::default();
        swapchain_state.set_device(device as usize);
        swapchain_state.set_context(context as usize);
        swapchain_state.set_width(w);
        swapchain_state.set_height(h);
        swapchain_state.set_swap_chain_flags(dxgi_cfg.get_swap_chain_flags());
        swapchain_state.set_present_flags(dxgi_cfg.get_present_flags());
        let mut factory2: *mut c_void = null_mut();
        let create_factory: Win32CreateDxgiFactory1EntryPointFn =
            transmute(syms.get_create_dxgi_factory1() as *const c_void);
        let fac_hr: i32 = create_factory(&IID_IDXGI_FACTORY2, &mut factory2);
        if fac_hr < 0 || factory2.is_null() {
            return None;
        }
        let mut tearing_supported: bool =
            (dxgi_cfg.get_swap_chain_flags() & DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING) != 0;
        if let Some(factory5) = win32_com_query_interface(factory2, &IID_IDXGI_FACTORY5) {
            let mut allow_tearing: u32 = 0;
            let check_feat: Win32DxgiFactory5CheckFeatureSupportVtableFn =
                transmute(win32_com_vtable_slot(factory5, 28));
            if check_feat(
                factory5,
                DXGI_FEATURE_PRESENT_ALLOW_TEARING,
                (&mut allow_tearing as *mut u32).cast::<c_void>(),
                size_of::<u32>() as u32,
            ) >= 0
            {
                tearing_supported = allow_tearing != 0;
            }
            win32_com_release(factory5 as usize);
        }
        let mut sc_flags: u32 = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT
            | if tearing_supported {
                DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING
            } else {
                0
            };
        let mut present_flags: u32 = if tearing_supported {
            DXGI_PRESENT_ALLOW_TEARING
        } else {
            0
        };
        let mut desc: DxgiSwapChainDesc1 = DxgiSwapChainDesc1 {
            width: w,
            height: h,
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            stereo: 0,
            sample_desc: DxgiSampleDesc {
                count: 1,
                quality: 0,
            },
            buffer_usage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            buffer_count: 3,
            scaling: DXGI_SCALING_NONE,
            swap_effect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            alpha_mode: DXGI_ALPHA_MODE_IGNORE,
            flags: sc_flags,
        };
        let create_sc_for_hwnd: Win32DxgiCreateSwapChainForHwndVtableFn =
            transmute(win32_com_vtable_slot(factory2, 15));
        let mut swap_chain: *mut c_void = null_mut();
        let mut sc_hr: i32 = create_sc_for_hwnd(
            factory2,
            device,
            hwnd as isize,
            &desc,
            null(),
            null_mut(),
            &mut swap_chain,
        );
        if sc_hr < 0 {
            sc_flags = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;
            present_flags = 0;
            desc.flags = sc_flags;
            sc_hr = create_sc_for_hwnd(
                factory2,
                device,
                hwnd as isize,
                &desc,
                null(),
                null_mut(),
                &mut swap_chain,
            );
        }
        if sc_hr < 0 {
            sc_flags = 0;
            present_flags = 0;
            desc.swap_effect = DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL;
            desc.flags = 0;
            sc_hr = create_sc_for_hwnd(
                factory2,
                device,
                hwnd as isize,
                &desc,
                null(),
                null_mut(),
                &mut swap_chain,
            );
        }
        win32_com_release(factory2 as usize);
        if sc_hr < 0 || swap_chain.is_null() {
            return None;
        }
        swapchain_state.set_swap_chain(swap_chain as usize);
        swapchain_state.set_swap_chain_flags(sc_flags);
        swapchain_state.set_present_flags(present_flags);
        if let Some(sc2) = win32_com_query_interface(swap_chain, &IID_IDXGI_SWAP_CHAIN2) {
            swapchain_state.set_swap_chain2(sc2 as usize);
            let set_lat: Win32DxgiSetMaximumFrameLatencyVtableFn =
                transmute(win32_com_vtable_slot(sc2, 31));
            let _: i32 = set_lat(sc2, 3);
            let get_waitable: Win32DxgiGetFrameLatencyWaitableVtableFn =
                transmute(win32_com_vtable_slot(sc2, 33));
            swapchain_state.set_waitable_handle(get_waitable(sc2));
        }
        let rtv: usize = win32_d3d11_create_backbuffer_rtv(device, swap_chain)?;
        swapchain_state.set_rtv(rtv);
        let vs_bytes: Vec<u8> = win32_compile_hlsl(
            syms.get_d3d_compile(),
            WIN32_HLSL_ENTRY_VS,
            WIN32_HLSL_TARGET_VS,
        )?;
        let ps_bytes: Vec<u8> = win32_compile_hlsl(
            syms.get_d3d_compile(),
            WIN32_HLSL_ENTRY_PS,
            WIN32_HLSL_TARGET_PS,
        )?;
        let mut vs: *mut c_void = null_mut();
        let create_vs: Win32D3d11CreateShaderVtableFn =
            transmute(win32_com_vtable_slot(device, 12));
        if create_vs(
            device,
            vs_bytes.as_ptr().cast::<c_void>(),
            vs_bytes.len(),
            null_mut(),
            &mut vs,
        ) < 0
            || vs.is_null()
        {
            return None;
        }
        swapchain_state.set_vertex_shader(vs as usize);
        let mut ps: *mut c_void = null_mut();
        let create_ps: Win32D3d11CreateShaderVtableFn =
            transmute(win32_com_vtable_slot(device, 15));
        if create_ps(
            device,
            ps_bytes.as_ptr().cast::<c_void>(),
            ps_bytes.len(),
            null_mut(),
            &mut ps,
        ) < 0
            || ps.is_null()
        {
            return None;
        }
        swapchain_state.set_pixel_shader(ps as usize);
        let cb_desc: D3d11BufferDesc = D3d11BufferDesc {
            byte_width: size_of::<D3d11LayerUniforms>() as u32,
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_CONSTANT_BUFFER,
            cpu_access_flags: 0,
            misc_flags: 0,
            structure_byte_stride: 0,
        };
        let mut cb: *mut c_void = null_mut();
        let create_buf: Win32D3d11CreateBufferVtableFn =
            transmute(win32_com_vtable_slot(device, 3));
        if create_buf(device, &cb_desc, null(), &mut cb) < 0 || cb.is_null() {
            return None;
        }
        swapchain_state.set_constant_buffer(cb as usize);
        let mut blend_desc: D3d11BlendDesc = D3d11BlendDesc::default();
        blend_desc.render_target[0] = D3d11RenderTargetBlendDesc {
            blend_enable: 1,
            src_blend: D3D11_BLEND_SRC_ALPHA,
            dest_blend: D3D11_BLEND_INV_SRC_ALPHA,
            blend_op: D3D11_BLEND_OP_ADD,
            src_blend_alpha: D3D11_BLEND_ONE,
            dest_blend_alpha: D3D11_BLEND_INV_SRC_ALPHA,
            blend_op_alpha: D3D11_BLEND_OP_ADD,
            render_target_write_mask: D3D11_COLOR_WRITE_ENABLE_ALL,
        };
        let mut blend_state: *mut c_void = null_mut();
        let create_blend: Win32D3d11CreateBlendStateVtableFn =
            transmute(win32_com_vtable_slot(device, 20));
        if create_blend(device, &blend_desc, &mut blend_state) < 0 || blend_state.is_null() {
            return None;
        }
        swapchain_state.set_blend_state(blend_state as usize);
        let mut opaque_desc: D3d11BlendDesc = D3d11BlendDesc::default();
        opaque_desc.render_target[0] = D3d11RenderTargetBlendDesc {
            blend_enable: 0,
            src_blend: D3D11_BLEND_ONE,
            dest_blend: D3D11_BLEND_ONE,
            blend_op: D3D11_BLEND_OP_ADD,
            src_blend_alpha: D3D11_BLEND_ONE,
            dest_blend_alpha: D3D11_BLEND_ONE,
            blend_op_alpha: D3D11_BLEND_OP_ADD,
            render_target_write_mask: D3D11_COLOR_WRITE_ENABLE_ALL,
        };
        let mut opaque_blend_state: *mut c_void = null_mut();
        if create_blend(device, &opaque_desc, &mut opaque_blend_state) < 0
            || opaque_blend_state.is_null()
        {
            return None;
        }
        swapchain_state.set_opaque_blend_state(opaque_blend_state as usize);
        let raster_desc: D3d11RasterizerDesc = D3d11RasterizerDesc {
            fill_mode: D3D11_FILL_SOLID,
            cull_mode: D3D11_CULL_NONE,
            front_counter_clockwise: 1,
            depth_bias: 0,
            depth_bias_clamp: 0.0,
            slope_scaled_depth_bias: 0.0,
            depth_clip_enable: 1,
            scissor_enable: 1,
            multisample_enable: 0,
            antialiased_line_enable: 0,
        };
        let mut raster_state: *mut c_void = null_mut();
        let create_raster: Win32D3d11CreateRasterizerStateVtableFn =
            transmute(win32_com_vtable_slot(device, 22));
        if create_raster(device, &raster_desc, &mut raster_state) < 0 || raster_state.is_null() {
            return None;
        }
        swapchain_state.set_rasterizer_state(raster_state as usize);
        let sampler_desc: D3d11SamplerDesc = D3d11SamplerDesc {
            filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            address_u: D3D11_TEXTURE_ADDRESS_CLAMP,
            address_v: D3D11_TEXTURE_ADDRESS_CLAMP,
            address_w: D3D11_TEXTURE_ADDRESS_CLAMP,
            mip_lod_bias: 0.0,
            max_anisotropy: 1,
            comparison_func: D3D11_COMPARISON_NEVER,
            border_color: [0.0; 4],
            min_lod: 0.0,
            max_lod: 0.0,
        };
        let mut sampler_state: *mut c_void = null_mut();
        let create_sampler: Win32D3d11CreateSamplerStateVtableFn =
            transmute(win32_com_vtable_slot(device, 23));
        if create_sampler(device, &sampler_desc, &mut sampler_state) < 0 || sampler_state.is_null()
        {
            return None;
        }
        swapchain_state.set_sampler_state(sampler_state as usize);
        let one_r8: [u8; 1] = [255];
        let one_rgba: [u8; 4] = [255, 255, 255, 255];
        let (gr8_t, gr8_s): (usize, usize) =
            win32_d3d11_create_texture_with_srv(device, 1, 1, DXGI_FORMAT_R8_UNORM, &one_r8, 1)?;
        swapchain_state.set_glyph_r8_tex(gr8_t);
        swapchain_state.set_glyph_r8_srv(gr8_s);
        swapchain_state.set_glyph_r8_w(1);
        swapchain_state.set_glyph_r8_h(1);
        let (grgba_t, grgba_s): (usize, usize) = win32_d3d11_create_texture_with_srv(
            device,
            1,
            1,
            DXGI_FORMAT_R8G8B8A8_UNORM,
            &one_rgba,
            4,
        )?;
        swapchain_state.set_glyph_rgba8_tex(grgba_t);
        swapchain_state.set_glyph_rgba8_srv(grgba_s);
        let (img_t, img_s): (usize, usize) = win32_d3d11_create_texture_with_srv(
            device,
            1,
            1,
            DXGI_FORMAT_R8G8B8A8_UNORM,
            &one_rgba,
            4,
        )?;
        swapchain_state.set_image_tex(img_t);
        swapchain_state.set_image_srv(img_s);
        swapchain_state.set_image_w(1);
        swapchain_state.set_image_h(1);
        let (ext_t, ext_s): (usize, usize) = win32_d3d11_create_texture_with_srv(
            device,
            1,
            1,
            DXGI_FORMAT_R8G8B8A8_UNORM,
            &one_rgba,
            4,
        )?;
        swapchain_state.set_external_tex(ext_t);
        swapchain_state.set_external_srv(ext_s);
        Some(swapchain_state)
    }
}

/// Ensures `swapchain`'s structured instance buffer holds at least `needed` 64-byte `GpuPrimitiveInstance` elements.
///
/// # Arguments
///
/// - `&mut Win32D3d11SwapChain` - Active D3D11 swapchain presenter.
/// - `usize` - Minimum required `GpuPrimitiveInstance` count.
///
/// # Returns
///
/// - `bool` - `true` when the structured buffer and SRV are ready.
unsafe fn win32_d3d11_ensure_instance_buffer(
    swapchain: &mut Win32D3d11SwapChain,
    needed: usize,
) -> bool {
    if needed <= swapchain.get_instance_capacity()
        && swapchain.get_instance_buffer() != 0
        && swapchain.get_instance_srv() != 0
    {
        return true;
    }
    let cap: usize = needed.max(256).next_power_of_two();
    let device: *mut c_void = swapchain.get_device() as *mut c_void;
    let desc: D3d11BufferDesc = D3d11BufferDesc {
        byte_width: (cap.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES)) as u32,
        usage: D3D11_USAGE_DYNAMIC,
        bind_flags: D3D11_BIND_SHADER_RESOURCE,
        cpu_access_flags: D3D11_CPU_ACCESS_WRITE,
        misc_flags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED,
        structure_byte_stride: GPU_PRIMITIVE_INSTANCE_BYTES as u32,
    };
    let mut buf: *mut c_void = null_mut();
    // SAFETY: `ID3D11Device::CreateBuffer` occupies vtable slot 3.
    let buf_hr: i32 = unsafe {
        let create_buf: Win32D3d11CreateBufferVtableFn =
            transmute(win32_com_vtable_slot(device, 3));
        create_buf(device, &desc, null(), &mut buf)
    };
    if buf_hr < 0 || buf.is_null() {
        return false;
    }
    let srv_desc: D3d11SrvDesc = D3d11SrvDesc {
        format: DXGI_FORMAT_UNKNOWN,
        view_dimension: D3D11_SRV_DIMENSION_BUFFER,
        union_first: 0,
        union_second: cap as u32,
        union_pad: [0; 2],
    };
    let mut srv: *mut c_void = null_mut();
    // SAFETY: `ID3D11Device::CreateShaderResourceView` occupies vtable slot 7.
    let srv_hr: i32 = unsafe {
        let create_srv: Win32D3d11CreateSrvVtableFn = transmute(win32_com_vtable_slot(device, 7));
        create_srv(device, buf, &srv_desc, &mut srv)
    };
    if srv_hr < 0 || srv.is_null() {
        win32_com_release(buf as usize);
        return false;
    }
    win32_com_release(swapchain.get_instance_srv());
    win32_com_release(swapchain.get_instance_buffer());
    swapchain.set_instance_buffer(buf as usize);
    swapchain.set_instance_srv(srv as usize);
    swapchain.set_instance_capacity(cap);
    true
}

/// Uploads and renders a `DirectGpuFrameBatch` directly on D3D11 via `DrawInstanced(6, count, 0, base)` and presents via DXGI 1.6.
///
/// # Arguments
///
/// - `&mut Win32D3d11SwapChain` - Active D3D11 + DXGI 1.6 swapchain presenter.
/// - `&DirectGpuFrameBatch` - Compiled 64-byte `GpuPrimitiveInstance` batch and optional atlas updates.
///
/// # Returns
///
/// - `Result<(u64, u32), PlatformError>` - `(sync_qpc_time, present_count)` from `IDXGISwapChain::GetFrameStatistics`.
pub(crate) fn win32_d3d11_present_batch(
    swapchain: &mut Win32D3d11SwapChain,
    batch: &DirectGpuFrameBatch,
) -> Result<(u64, u32), PlatformError> {
    let device: *mut c_void = swapchain.get_device() as *mut c_void;
    let context: *mut c_void = swapchain.get_context() as *mut c_void;
    let sc: *mut c_void = swapchain.get_swap_chain() as *mut c_void;
    if device.is_null() || context.is_null() || sc.is_null() {
        return Err(PlatformError::SurfaceError(
            ERR_WIN32_D3D11_PRESENT.to_string(),
        ));
    }
    if batch.get_viewport_width() == 0 || batch.get_viewport_height() == 0 {
        return Ok((0, 0));
    }
    let vw: u32 = batch
        .get_viewport_width()
        .clamp(1, WIN32_D3D11_MAX_TEXTURE_DIM);
    let vh: u32 = batch
        .get_viewport_height()
        .clamp(1, WIN32_D3D11_MAX_TEXTURE_DIM);
    // SAFETY: All COM vtable slots follow the canonical D3D11 / DXGI 1.6 Windows SDK ABI.
    unsafe {
        if vw != swapchain.get_width() || vh != swapchain.get_height() {
            let null_rtv: [*mut c_void; 1] = [null_mut()];
            let om_set_rt: Win32D3d11OmSetRenderTargetsVtableFn =
                transmute(win32_com_vtable_slot(context, 33));
            om_set_rt(context, 1, null_rtv.as_ptr(), null_mut());
            win32_com_release(swapchain.get_rtv());
            swapchain.set_rtv(0);
            let resize_fn: Win32DxgiResizeBuffersVtableFn =
                transmute(win32_com_vtable_slot(sc, 13));
            let rz_hr: i32 = resize_fn(
                sc,
                0,
                vw,
                vh,
                DXGI_FORMAT_R8G8B8A8_UNORM,
                swapchain.get_swap_chain_flags(),
            );
            if rz_hr < 0 {
                return Err(win32_d3d11_hr_error(rz_hr));
            }
            let new_rtv: usize = win32_d3d11_create_backbuffer_rtv(device, sc)
                .ok_or_else(|| PlatformError::SurfaceError(ERR_WIN32_D3D11_PRESENT.to_string()))?;
            swapchain.set_rtv(new_rtv);
            swapchain.set_width(vw);
            swapchain.set_height(vh);
        }
        let update_subresource: Win32D3d11UpdateSubresourceVtableFn =
            transmute(win32_com_vtable_slot(context, 48));
        if let Some(glyph_atlas) = batch.glyph_r8_atlas_ref()
            && glyph_atlas.get_width() > 0
            && glyph_atlas.get_height() > 0
            && glyph_atlas.get_revision() != swapchain.get_glyph_r8_rev()
        {
            let gw: u32 = glyph_atlas.get_width();
            let gh: u32 = glyph_atlas.get_height();
            if gw == swapchain.get_glyph_r8_w() && gh == swapchain.get_glyph_r8_h() {
                update_subresource(
                    context,
                    swapchain.get_glyph_r8_tex() as *mut c_void,
                    0,
                    null(),
                    glyph_atlas.get_pixels().as_ptr().cast::<c_void>(),
                    gw,
                    0,
                );
                swapchain.set_glyph_r8_rev(glyph_atlas.get_revision());
            } else if let Some((tex, srv)) = win32_d3d11_create_texture_with_srv(
                device,
                gw,
                gh,
                DXGI_FORMAT_R8_UNORM,
                &glyph_atlas.get_pixels()[..],
                gw,
            ) {
                win32_com_release(swapchain.get_glyph_r8_srv());
                win32_com_release(swapchain.get_glyph_r8_tex());
                swapchain.set_glyph_r8_tex(tex);
                swapchain.set_glyph_r8_srv(srv);
                swapchain.set_glyph_r8_w(gw);
                swapchain.set_glyph_r8_h(gh);
                swapchain.set_glyph_r8_rev(glyph_atlas.get_revision());
            }
        }
        if let Some(img_atlas) = batch.image_rgba8_atlas_ref()
            && img_atlas.get_width() > 0
            && img_atlas.get_height() > 0
            && img_atlas.get_revision() != swapchain.get_image_rev()
        {
            let iw: u32 = img_atlas.get_width();
            let ih: u32 = img_atlas.get_height();
            let pitch: u32 = iw.saturating_mul(4);
            if iw == swapchain.get_image_w() && ih == swapchain.get_image_h() {
                update_subresource(
                    context,
                    swapchain.get_image_tex() as *mut c_void,
                    0,
                    null(),
                    img_atlas.get_pixels().as_ptr().cast::<c_void>(),
                    pitch,
                    0,
                );
                swapchain.set_image_rev(img_atlas.get_revision());
            } else if let Some((tex, srv)) = win32_d3d11_create_texture_with_srv(
                device,
                iw,
                ih,
                DXGI_FORMAT_R8G8B8A8_UNORM,
                &img_atlas.get_pixels()[..],
                pitch,
            ) {
                win32_com_release(swapchain.get_image_srv());
                win32_com_release(swapchain.get_image_tex());
                swapchain.set_image_tex(tex);
                swapchain.set_image_srv(srv);
                swapchain.set_image_w(iw);
                swapchain.set_image_h(ih);
                swapchain.set_image_rev(img_atlas.get_revision());
            }
        }
        let prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
        let prim_count: usize = prims.len();
        if prim_count > 0 && win32_d3d11_ensure_instance_buffer(swapchain, prim_count) {
            let mut mapped: D3d11MappedSubresource = D3d11MappedSubresource {
                data: null_mut(),
                row_pitch: 0,
                depth_pitch: 0,
            };
            let map_fn: Win32D3d11ContextMapVtableFn =
                transmute(win32_com_vtable_slot(context, 14));
            if map_fn(
                context,
                swapchain.get_instance_buffer() as *mut c_void,
                0,
                D3D11_MAP_WRITE_DISCARD,
                0,
                &mut mapped,
            ) >= 0
                && !mapped.data.is_null()
            {
                let byte_len: usize = prim_count.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
                let src_bytes: &[u8] = from_raw_parts(prims.as_ptr().cast::<u8>(), byte_len);
                let dst_bytes: &mut [u8] = from_raw_parts_mut(mapped.data.cast::<u8>(), byte_len);
                dst_bytes.copy_from_slice(src_bytes);
                let unmap_fn: Win32D3d11ContextUnmapResourceVtableFn =
                    transmute(win32_com_vtable_slot(context, 15));
                unmap_fn(context, swapchain.get_instance_buffer() as *mut c_void, 0);
            }
        }
        let frame_has_blur: bool = prims.iter().any(|prim_item: &GpuPrimitiveInstance| {
            prim_item.prim_kind() == PrimKind::BackdropBlur
        });
        let d3d_compile: usize = win32_d3d11_syms().get_d3d_compile();
        let use_blur_rt: bool = if frame_has_blur {
            let Win32D3d11SwapChain { blur, .. } = swapchain;
            win32_d3d11_ensure_blur_pipeline(device, d3d_compile, blur, vw, vh)
        } else {
            false
        };
        let backbuffer_rtv: *mut c_void = swapchain.get_rtv() as *mut c_void;
        let active_rtv: *mut c_void = if use_blur_rt {
            let Win32D3d11SwapChain { blur, .. } = swapchain;
            blur.as_ref()
                .map_or(backbuffer_rtv, |pipe: &Win32D3d11BlurPipeline| {
                    pipe.get_scene_rtv() as *mut c_void
                })
        } else {
            backbuffer_rtv
        };
        let rtvs: [*mut c_void; 1] = [active_rtv];
        let om_set_rt: Win32D3d11OmSetRenderTargetsVtableFn =
            transmute(win32_com_vtable_slot(context, 33));
        om_set_rt(context, 1, rtvs.as_ptr(), null_mut());
        let clear_color: [f32; 4] = batch.get_clear_rgba();
        let clear_rtv: Win32D3d11ClearRenderTargetViewVtableFn =
            transmute(win32_com_vtable_slot(context, 50));
        clear_rtv(context, active_rtv, &clear_color);
        if prim_count > 0 && swapchain.get_instance_srv() != 0 {
            let vp: D3d11Viewport = D3d11Viewport {
                top_left_x: 0.0,
                top_left_y: 0.0,
                width: vw as f32,
                height: vh as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let rs_set_vp: Win32D3d11RsSetViewportsVtableFn =
                transmute(win32_com_vtable_slot(context, 44));
            let rs_set_state: Win32D3d11RsSetRasterizerStateVtableFn =
                transmute(win32_com_vtable_slot(context, 43));
            let blend_factor: [f32; 4] = [0.0; 4];
            let om_set_blend: Win32D3d11OmSetBlendStateVtableFn =
                transmute(win32_com_vtable_slot(context, 35));
            let ia_set_topo: Win32D3d11IaSetPrimitiveTopologyVtableFn =
                transmute(win32_com_vtable_slot(context, 24));
            let vs_set_shader: Win32D3d11SetStageShaderVtableFn =
                transmute(win32_com_vtable_slot(context, 11));
            let ps_set_shader: Win32D3d11SetStageShaderVtableFn =
                transmute(win32_com_vtable_slot(context, 9));
            let vs_set_cb: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 7));
            let vs_set_srvs: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 25));
            let ps_set_srvs: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 8));
            let ps_set_samplers: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 10));
            let rs_set_scissor: Win32D3d11RsSetScissorRectsVtableFn =
                transmute(win32_com_vtable_slot(context, 45));
            let draw_instanced: Win32D3d11ContextDrawInstancedVtableFn =
                transmute(win32_com_vtable_slot(context, 21));
            let ui_vs: *mut c_void = swapchain.get_vertex_shader() as *mut c_void;
            let ui_ps: *mut c_void = swapchain.get_pixel_shader() as *mut c_void;
            let cb_ptr: *mut c_void = swapchain.get_constant_buffer() as *mut c_void;
            let inst_srv: *mut c_void = swapchain.get_instance_srv() as *mut c_void;
            let alpha_blend: *mut c_void = swapchain.get_blend_state() as *mut c_void;
            let opaque_blend: *mut c_void = swapchain.get_opaque_blend_state() as *mut c_void;
            let raster_state: *mut c_void = swapchain.get_rasterizer_state() as *mut c_void;
            let sampler_state: *mut c_void = swapchain.get_sampler_state() as *mut c_void;
            let glyph_r8_srv: *mut c_void = swapchain.get_glyph_r8_srv() as *mut c_void;
            let glyph_rgba8_srv: *mut c_void = swapchain.get_glyph_rgba8_srv() as *mut c_void;
            let image_srv: *mut c_void = swapchain.get_image_srv() as *mut c_void;
            let external_srv: *mut c_void = swapchain.get_external_srv() as *mut c_void;
            let cbs: [*mut c_void; 1] = [cb_ptr];
            let vs_srvs: [*mut c_void; 1] = [inst_srv];
            let samplers: [*mut c_void; 1] = [sampler_state];
            let ps_srvs: [*mut c_void; 4] =
                [glyph_r8_srv, glyph_rgba8_srv, image_srv, external_srv];
            rs_set_vp(context, 1, &vp);
            rs_set_state(context, raster_state);
            om_set_blend(context, alpha_blend, &blend_factor, u32::MAX);
            ia_set_topo(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            vs_set_shader(context, ui_vs, null(), 0);
            ps_set_shader(context, ui_ps, null(), 0);
            vs_set_cb(context, 0, 1, cbs.as_ptr());
            vs_set_srvs(context, 0, 1, vs_srvs.as_ptr());
            ps_set_srvs(context, 1, 4, ps_srvs.as_ptr());
            ps_set_samplers(context, 0, 1, samplers.as_ptr());
            let Win32D3d11SwapChain { blur, .. } = swapchain;
            for range in batch.get_draw_ranges().iter() {
                let base: u32 = range.get_base_instance();
                let count: u32 = range.get_instance_count();
                if count == 0 || (base as usize) >= prim_count {
                    continue;
                }
                let sx: i32 = range.get_scissor_x().min(vw) as i32;
                let sy: i32 = range.get_scissor_y().min(vh) as i32;
                let sr: i32 = range
                    .get_scissor_x()
                    .saturating_add(range.get_scissor_w())
                    .min(vw) as i32;
                let sb: i32 = range
                    .get_scissor_y()
                    .saturating_add(range.get_scissor_h())
                    .min(vh) as i32;
                if sr <= sx || sb <= sy {
                    continue;
                }
                let draw_count: u32 = count.min((prim_count as u32).saturating_sub(base));
                let range_start: usize = base as usize;
                let range_end: usize = range_start.saturating_add(draw_count as usize);
                let blur_prim_opt: Option<&GpuPrimitiveInstance> = if use_blur_rt {
                    batch.get_primitives().get(range_start..range_end).and_then(
                        |slice: &[GpuPrimitiveInstance]| {
                            slice.iter().find(|prim_item: &&GpuPrimitiveInstance| {
                                prim_item.prim_kind() == PrimKind::BackdropBlur
                            })
                        },
                    )
                } else {
                    None
                };
                let mut did_blur: bool = false;
                if let (Some(blur_prim), Some(blur_pipe)) = (blur_prim_opt, blur.as_ref()) {
                    win32_d3d11_run_blur_pass(
                        context,
                        blur_pipe,
                        blur_prim,
                        (opaque_blend, raster_state, sampler_state),
                        (vw, vh),
                    );
                    om_set_rt(context, 1, rtvs.as_ptr(), null_mut());
                    rs_set_vp(context, 1, &vp);
                    rs_set_state(context, raster_state);
                    om_set_blend(context, alpha_blend, &blend_factor, u32::MAX);
                    ia_set_topo(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                    vs_set_shader(context, ui_vs, null(), 0);
                    ps_set_shader(context, ui_ps, null(), 0);
                    vs_set_cb(context, 0, 1, cbs.as_ptr());
                    vs_set_srvs(context, 0, 1, vs_srvs.as_ptr());
                    let blur_ps_srvs: [*mut c_void; 4] = [
                        glyph_r8_srv,
                        glyph_rgba8_srv,
                        image_srv,
                        blur_pipe.get_full_srv() as *mut c_void,
                    ];
                    ps_set_srvs(context, 1, 4, blur_ps_srvs.as_ptr());
                    ps_set_samplers(context, 0, 1, samplers.as_ptr());
                    did_blur = true;
                }
                let uniforms: D3d11LayerUniforms = D3d11LayerUniforms {
                    viewport_size: [vw as f32, vh as f32],
                    scroll_offset: [range.get_scroll_x(), range.get_scroll_y()],
                };
                update_subresource(
                    context,
                    cb_ptr,
                    0,
                    null(),
                    (&uniforms as *const D3d11LayerUniforms).cast::<c_void>(),
                    0,
                    0,
                );
                let scissor: Win32Rect = Win32Rect {
                    left: sx,
                    top: sy,
                    right: sr,
                    bottom: sb,
                };
                rs_set_scissor(context, 1, &scissor);
                draw_instanced(context, 6, draw_count, 0, base);
                if did_blur {
                    let ext_srv_arr: [*mut c_void; 1] = [external_srv];
                    ps_set_srvs(context, 4, 1, ext_srv_arr.as_ptr());
                }
            }
            let null_t4: [*mut c_void; 1] = [null_mut()];
            ps_set_srvs(context, 4, 1, null_t4.as_ptr());
        }
        if use_blur_rt {
            let opaque_blend: *mut c_void = swapchain.get_opaque_blend_state() as *mut c_void;
            let raster_state: *mut c_void = swapchain.get_rasterizer_state() as *mut c_void;
            let sampler_state: *mut c_void = swapchain.get_sampler_state() as *mut c_void;
            let Win32D3d11SwapChain { blur, .. } = swapchain;
            if let Some(blur_pipe) = blur.as_ref() {
                win32_d3d11_copy_blur_scene_to_backbuffer(
                    context,
                    blur_pipe,
                    backbuffer_rtv,
                    (opaque_blend, raster_state, sampler_state),
                    (vw, vh),
                );
            }
        }
        let present_fn: Win32DxgiSwapChainPresentVtableFn = transmute(win32_com_vtable_slot(sc, 8));
        let pres_hr: i32 = match swapchain.get_present_mode() {
            PresentMode::VSync => present_fn(sc, 1, 0),
            PresentMode::Mailbox => {
                let first: i32 = present_fn(sc, 0, 0);
                if first < 0 {
                    present_fn(sc, 1, 0)
                } else {
                    first
                }
            }
            PresentMode::Immediate => {
                let pflags: u32 = swapchain.get_present_flags();
                let mut hr: i32 = present_fn(sc, 0, pflags);
                if hr < 0 && pflags != 0 {
                    hr = present_fn(sc, 0, 0);
                }
                if hr < 0 {
                    hr = present_fn(sc, 1, 0);
                }
                hr
            }
        };
        if pres_hr < 0 {
            return Err(win32_d3d11_hr_error(pres_hr));
        }
        if swapchain.get_present_mode() == PresentMode::Immediate {
            return Ok((0, 0));
        }
        let mut stats: DxgiFrameStatistics = DxgiFrameStatistics::default();
        let get_stats: Win32DxgiGetFrameStatisticsVtableFn =
            transmute(win32_com_vtable_slot(sc, 16));
        if get_stats(sc, &mut stats) >= 0 {
            Ok((stats.sync_qpc_time.max(0) as u64, stats.present_count))
        } else {
            Ok((0, 0))
        }
    }
}

/// Returns `true` when a DXGI `HRESULT` indicates device removal or reset requiring full D3D11 swapchain recreation.
///
/// # Arguments
///
/// - `i32` - DXGI `HRESULT` returned by `ResizeBuffers` or `Present`.
///
/// # Returns
///
/// - `bool` - `true` for `DXGI_ERROR_DEVICE_REMOVED` or `DXGI_ERROR_DEVICE_RESET`.
pub(crate) fn win32_dxgi_hr_is_device_lost(hr: i32) -> bool {
    matches!(hr, DXGI_ERROR_DEVICE_REMOVED | DXGI_ERROR_DEVICE_RESET)
}

/// Translates a failed DXGI `HRESULT` into a `PlatformError::SurfaceError`, tagging device-lost failures explicitly.
///
/// # Arguments
///
/// - `i32` - Negative DXGI `HRESULT`.
///
/// # Returns
///
/// - `PlatformError` - Tagged `SurfaceError` distinguishing recoverable device loss from generic presentation failure.
pub(crate) fn win32_d3d11_hr_error(hr: i32) -> PlatformError {
    if win32_dxgi_hr_is_device_lost(hr) {
        PlatformError::SurfaceError(ERR_WIN32_D3D11_DEVICE_LOST.to_string())
    } else {
        PlatformError::SurfaceError(ERR_WIN32_D3D11_PRESENT.to_string())
    }
}

/// Releases every D3D11 COM interface held by `blur` in reverse dependency order.
///
/// # Arguments
///
/// - `&Win32D3d11BlurPipeline` - Blur pipeline to release.
pub(crate) fn win32_d3d11_release_blur_pipeline(blur: &Win32D3d11BlurPipeline) {
    win32_com_release(blur.get_full_srv());
    win32_com_release(blur.get_full_rtv());
    win32_com_release(blur.get_full_tex());
    win32_com_release(blur.get_half_srv());
    win32_com_release(blur.get_half_rtv());
    win32_com_release(blur.get_half_tex());
    win32_com_release(blur.get_scene_srv());
    win32_com_release(blur.get_scene_rtv());
    win32_com_release(blur.get_scene_tex());
    win32_com_release(blur.get_blur_cb());
    win32_com_release(blur.get_blur_up_ps());
    win32_com_release(blur.get_blur_down_ps());
    win32_com_release(blur.get_blur_vs());
}

/// Creates a D3D11 RGBA8 render-target + shader-resource 2D texture along with its RTV and SRV.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `u32` - Texture width in physical pixels.
/// - `u32` - Texture height in physical pixels.
///
/// # Returns
///
/// - `Option<(usize, usize, usize)>` - `(tex, rtv, srv)` COM pointers stored as `usize`.
unsafe fn win32_d3d11_create_rtv_srv_texture(
    device: *mut c_void,
    width: u32,
    height: u32,
) -> Option<(usize, usize, usize)> {
    // SAFETY: Standard D3D11 RTV/SRV 2D texture allocation on a validated `ID3D11Device*`.
    unsafe {
        let create_tex: Win32D3d11CreateTexture2dVtableFn =
            transmute(win32_com_vtable_slot(device, 5));
        let create_srv: Win32D3d11CreateSrvVtableFn = transmute(win32_com_vtable_slot(device, 7));
        let create_rtv: Win32D3d11CreateRtvVtableFn = transmute(win32_com_vtable_slot(device, 9));
        let desc: D3d11Texture2dDesc = D3d11Texture2dDesc {
            width: width.max(1),
            height: height.max(1),
            mip_levels: 1,
            array_size: 1,
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            sample_desc: DxgiSampleDesc {
                count: 1,
                quality: 0,
            },
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE,
            cpu_access_flags: 0,
            misc_flags: 0,
        };
        let mut tex: *mut c_void = null_mut();
        if create_tex(device, &desc, null(), &mut tex) < 0 || tex.is_null() {
            return None;
        }
        let mut rtv: *mut c_void = null_mut();
        if create_rtv(device, tex, null(), &mut rtv) < 0 || rtv.is_null() {
            win32_com_release(tex as usize);
            return None;
        }
        let srv_desc: D3d11SrvDesc = D3d11SrvDesc {
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            view_dimension: D3D11_SRV_DIMENSION_TEXTURE2D,
            union_first: 0,
            union_second: 1,
            union_pad: [0; 2],
        };
        let mut srv: *mut c_void = null_mut();
        if create_srv(device, tex, &srv_desc, &mut srv) < 0 || srv.is_null() {
            win32_com_release(rtv as usize);
            win32_com_release(tex as usize);
            return None;
        }
        Some((tex as usize, rtv as usize, srv as usize))
    }
}

/// Ensures the Windows D3D11 Dual-Kawase `BackdropBlur` shaders, constant buffer, and offscreen RTV/SRV targets are ready for `(width, height)`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `usize` - Resolved `D3DCompile` function pointer.
/// - `&mut Option<Win32D3d11BlurPipeline>` - Swapchain-owned blur pipeline slot.
/// - `u32` - Active viewport physical width in pixels.
/// - `u32` - Active viewport physical height in pixels.
///
/// # Returns
///
/// - `bool` - `true` when shaders and all three offscreen RTV/SRV targets are ready.
unsafe fn win32_d3d11_ensure_blur_pipeline(
    device: *mut c_void,
    d3d_compile: usize,
    slot: &mut Option<Win32D3d11BlurPipeline>,
    width: u32,
    height: u32,
) -> bool {
    let req_w: u32 = width.max(1);
    let req_h: u32 = height.max(1);
    // SAFETY: Compiles/loads DXBC shaders and allocates owned D3D11 RTV/SRV textures on `device`.
    unsafe {
        if slot.is_none() {
            if d3d_compile == 0 {
                return false;
            }
            let Some(vs_bc) = win32_compile_hlsl_source_cached(
                d3d_compile,
                HLSL_BACKDROP_BLUR_SHADER,
                GPU_HLSL_ENTRY_BLUR_VS,
                WIN32_HLSL_TARGET_VS,
            ) else {
                return false;
            };
            let Some(down_bc) = win32_compile_hlsl_source_cached(
                d3d_compile,
                HLSL_BACKDROP_BLUR_SHADER,
                GPU_HLSL_ENTRY_BLUR_DOWN_PS,
                WIN32_HLSL_TARGET_PS,
            ) else {
                return false;
            };
            let Some(up_bc) = win32_compile_hlsl_source_cached(
                d3d_compile,
                HLSL_BACKDROP_BLUR_SHADER,
                GPU_HLSL_ENTRY_BLUR_UP_PS,
                WIN32_HLSL_TARGET_PS,
            ) else {
                return false;
            };
            let create_vs: Win32D3d11CreateShaderVtableFn =
                transmute(win32_com_vtable_slot(device, 12));
            let create_ps: Win32D3d11CreateShaderVtableFn =
                transmute(win32_com_vtable_slot(device, 15));
            let create_buf: Win32D3d11CreateBufferVtableFn =
                transmute(win32_com_vtable_slot(device, 3));
            let mut pipe: Win32D3d11BlurPipeline = Win32D3d11BlurPipeline::default();
            let mut obj: *mut c_void = null_mut();
            if create_vs(
                device,
                vs_bc.as_ptr().cast::<c_void>(),
                vs_bc.len(),
                null_mut(),
                &mut obj,
            ) < 0
                || obj.is_null()
            {
                win32_d3d11_release_blur_pipeline(&pipe);
                return false;
            }
            pipe.set_blur_vs(obj as usize);
            obj = null_mut();
            if create_ps(
                device,
                down_bc.as_ptr().cast::<c_void>(),
                down_bc.len(),
                null_mut(),
                &mut obj,
            ) < 0
                || obj.is_null()
            {
                win32_d3d11_release_blur_pipeline(&pipe);
                return false;
            }
            pipe.set_blur_down_ps(obj as usize);
            obj = null_mut();
            if create_ps(
                device,
                up_bc.as_ptr().cast::<c_void>(),
                up_bc.len(),
                null_mut(),
                &mut obj,
            ) < 0
                || obj.is_null()
            {
                win32_d3d11_release_blur_pipeline(&pipe);
                return false;
            }
            pipe.set_blur_up_ps(obj as usize);
            let cb_desc: D3d11BufferDesc = D3d11BufferDesc {
                byte_width: GPU_BLUR_UNIFORMS_BYTES as u32,
                usage: D3D11_USAGE_DEFAULT,
                bind_flags: D3D11_BIND_CONSTANT_BUFFER,
                cpu_access_flags: 0,
                misc_flags: 0,
                structure_byte_stride: 0,
            };
            obj = null_mut();
            if create_buf(device, &cb_desc, null(), &mut obj) < 0 || obj.is_null() {
                win32_d3d11_release_blur_pipeline(&pipe);
                return false;
            }
            pipe.set_blur_cb(obj as usize);
            *slot = Some(pipe);
        }
        let Some(blur) = slot.as_mut() else {
            return false;
        };
        if blur.get_width() != req_w
            || blur.get_height() != req_h
            || blur.get_scene_rtv() == 0
            || blur.get_half_rtv() == 0
            || blur.get_full_rtv() == 0
        {
            let half_w: u32 = (req_w / 2).max(1);
            let half_h: u32 = (req_h / 2).max(1);
            let Some((stex, srtv, ssrv)) = win32_d3d11_create_rtv_srv_texture(device, req_w, req_h)
            else {
                return false;
            };
            let Some((htex, hrtv, hsrv)) =
                win32_d3d11_create_rtv_srv_texture(device, half_w, half_h)
            else {
                win32_com_release(ssrv);
                win32_com_release(srtv);
                win32_com_release(stex);
                return false;
            };
            let Some((ftex, frtv, fsrv)) = win32_d3d11_create_rtv_srv_texture(device, req_w, req_h)
            else {
                win32_com_release(hsrv);
                win32_com_release(hrtv);
                win32_com_release(htex);
                win32_com_release(ssrv);
                win32_com_release(srtv);
                win32_com_release(stex);
                return false;
            };
            win32_com_release(blur.get_full_srv());
            win32_com_release(blur.get_full_rtv());
            win32_com_release(blur.get_full_tex());
            win32_com_release(blur.get_half_srv());
            win32_com_release(blur.get_half_rtv());
            win32_com_release(blur.get_half_tex());
            win32_com_release(blur.get_scene_srv());
            win32_com_release(blur.get_scene_rtv());
            win32_com_release(blur.get_scene_tex());
            blur.set_scene_tex(stex);
            blur.set_scene_rtv(srtv);
            blur.set_scene_srv(ssrv);
            blur.set_half_tex(htex);
            blur.set_half_rtv(hrtv);
            blur.set_half_srv(hsrv);
            blur.set_full_tex(ftex);
            blur.set_full_rtv(frtv);
            blur.set_full_srv(fsrv);
            blur.set_width(req_w);
            blur.set_height(req_h);
        }
        true
    }
}

/// Runs the in-order Dual-Kawase downsample + upsample blur passes on D3D11 from `blur.scene_srv` into `blur.full_rtv`, strictly clamped to `blur_prim.clip_rect`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11DeviceContext*`.
/// - `&Win32D3d11BlurPipeline` - Active D3D11 blur pipeline.
/// - `&GpuPrimitiveInstance` - Target `BackdropBlur` primitive supplying physical radius and clip bounds.
/// - `(*mut c_void, *mut c_void, *mut c_void)` - `(opaque_blend, raster_state, sampler_state)` COM pointers.
/// - `(u32, u32)` - Active viewport `(width, height)` in physical pixels.
unsafe fn win32_d3d11_run_blur_pass(
    context: *mut c_void,
    blur: &Win32D3d11BlurPipeline,
    blur_prim: &GpuPrimitiveInstance,
    state_handles: (*mut c_void, *mut c_void, *mut c_void),
    dims: (u32, u32),
) {
    let (opaque_blend, raster_state, sampler_state): (*mut c_void, *mut c_void, *mut c_void) =
        state_handles;
    let (vw, vh): (u32, u32) = dims;
    let half_w: u32 = (vw / 2).max(1);
    let half_h: u32 = (vh / 2).max(1);
    let blur_offset: f32 = blur_prim.backdrop_blur_offset();
    let clip_uv: [f32; 4] =
        blur_prim.backdrop_blur_clip_uv((vw as f32, vh as f32), [0.0, 0.0], false);
    // SAFETY: Executes validated D3D11 fullscreen passes with explicit SRV/RTV unbinding to avoid hazards.
    unsafe {
        let om_set_rt: Win32D3d11OmSetRenderTargetsVtableFn =
            transmute(win32_com_vtable_slot(context, 33));
        let om_set_blend: Win32D3d11OmSetBlendStateVtableFn =
            transmute(win32_com_vtable_slot(context, 35));
        let rs_set_state: Win32D3d11RsSetRasterizerStateVtableFn =
            transmute(win32_com_vtable_slot(context, 43));
        let rs_set_vp: Win32D3d11RsSetViewportsVtableFn =
            transmute(win32_com_vtable_slot(context, 44));
        let rs_set_scissor: Win32D3d11RsSetScissorRectsVtableFn =
            transmute(win32_com_vtable_slot(context, 45));
        let update_subresource: Win32D3d11UpdateSubresourceVtableFn =
            transmute(win32_com_vtable_slot(context, 48));
        let ia_set_topo: Win32D3d11IaSetPrimitiveTopologyVtableFn =
            transmute(win32_com_vtable_slot(context, 24));
        let vs_set_shader: Win32D3d11SetStageShaderVtableFn =
            transmute(win32_com_vtable_slot(context, 11));
        let ps_set_shader: Win32D3d11SetStageShaderVtableFn =
            transmute(win32_com_vtable_slot(context, 9));
        let ps_set_cb: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 16));
        let ps_set_srvs: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 8));
        let ps_set_samplers: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 10));
        let draw_fn: Win32D3d11ContextDrawVtableFn = transmute(win32_com_vtable_slot(context, 13));
        let null_srvs: [*mut c_void; 5] = [null_mut(); 5];
        ps_set_srvs(context, 0, 5, null_srvs.as_ptr());
        let blend_factor: [f32; 4] = [0.0; 4];
        om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
        rs_set_state(context, raster_state);
        ia_set_topo(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        vs_set_shader(context, blur.get_blur_vs() as *mut c_void, null(), 0);
        let cb_arr: [*mut c_void; 1] = [blur.get_blur_cb() as *mut c_void];
        ps_set_cb(context, 0, 1, cb_arr.as_ptr());
        let samplers: [*mut c_void; 1] = [sampler_state];
        ps_set_samplers(context, 0, 1, samplers.as_ptr());
        let half_rtvs: [*mut c_void; 1] = [blur.get_half_rtv() as *mut c_void];
        om_set_rt(context, 1, half_rtvs.as_ptr(), null_mut());
        let half_vp: D3d11Viewport = D3d11Viewport {
            top_left_x: 0.0,
            top_left_y: 0.0,
            width: half_w as f32,
            height: half_h as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        let half_sc: Win32Rect = Win32Rect {
            left: 0,
            top: 0,
            right: half_w as i32,
            bottom: half_h as i32,
        };
        rs_set_vp(context, 1, &half_vp);
        rs_set_scissor(context, 1, &half_sc);
        ps_set_shader(context, blur.get_blur_down_ps() as *mut c_void, null(), 0);
        let down_uni: GpuBlurUniforms = GpuBlurUniforms {
            texel_size: [1.0 / (vw.max(1) as f32), 1.0 / (vh.max(1) as f32)],
            blur_offset,
            pass_mode: GPU_BLUR_PASS_MODE_DOWN,
            clip_uv,
        };
        update_subresource(
            context,
            blur.get_blur_cb() as *mut c_void,
            0,
            null(),
            (&down_uni as *const GpuBlurUniforms).cast::<c_void>(),
            0,
            0,
        );
        let scene_srvs: [*mut c_void; 1] = [blur.get_scene_srv() as *mut c_void];
        ps_set_srvs(context, 0, 1, scene_srvs.as_ptr());
        draw_fn(context, 3, 0);
        let null_one: [*mut c_void; 1] = [null_mut()];
        ps_set_srvs(context, 0, 1, null_one.as_ptr());
        let full_rtvs: [*mut c_void; 1] = [blur.get_full_rtv() as *mut c_void];
        om_set_rt(context, 1, full_rtvs.as_ptr(), null_mut());
        let full_vp: D3d11Viewport = D3d11Viewport {
            top_left_x: 0.0,
            top_left_y: 0.0,
            width: vw as f32,
            height: vh as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        let full_sc: Win32Rect = Win32Rect {
            left: 0,
            top: 0,
            right: vw as i32,
            bottom: vh as i32,
        };
        rs_set_vp(context, 1, &full_vp);
        rs_set_scissor(context, 1, &full_sc);
        ps_set_shader(context, blur.get_blur_up_ps() as *mut c_void, null(), 0);
        let up_uni: GpuBlurUniforms = GpuBlurUniforms {
            texel_size: [1.0 / (half_w as f32), 1.0 / (half_h as f32)],
            blur_offset,
            pass_mode: GPU_BLUR_PASS_MODE_UP,
            clip_uv,
        };
        update_subresource(
            context,
            blur.get_blur_cb() as *mut c_void,
            0,
            null(),
            (&up_uni as *const GpuBlurUniforms).cast::<c_void>(),
            0,
            0,
        );
        let half_srvs: [*mut c_void; 1] = [blur.get_half_srv() as *mut c_void];
        ps_set_srvs(context, 0, 1, half_srvs.as_ptr());
        draw_fn(context, 3, 0);
        ps_set_srvs(context, 0, 1, null_one.as_ptr());
    }
}

/// Copies the composited offscreen `blur.scene_srv` onto the swapchain `backbuffer_rtv` via opaque 1:1 fullscreen blit.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11DeviceContext*`.
/// - `&Win32D3d11BlurPipeline` - Active D3D11 blur pipeline owning `scene_srv`.
/// - `*mut c_void` - Swapchain backbuffer `ID3D11RenderTargetView*`.
/// - `(*mut c_void, *mut c_void, *mut c_void)` - `(opaque_blend, raster_state, sampler_state)` COM pointers.
/// - `(u32, u32)` - Active viewport `(width, height)` in physical pixels.
unsafe fn win32_d3d11_copy_blur_scene_to_backbuffer(
    context: *mut c_void,
    blur: &Win32D3d11BlurPipeline,
    backbuffer_rtv: *mut c_void,
    state_handles: (*mut c_void, *mut c_void, *mut c_void),
    dims: (u32, u32),
) {
    let (opaque_blend, raster_state, sampler_state): (*mut c_void, *mut c_void, *mut c_void) =
        state_handles;
    let (vw, vh): (u32, u32) = dims;
    // SAFETY: Blits `blur.scene_srv` into `backbuffer_rtv` with opaque blend and full-frame scissor.
    unsafe {
        let om_set_rt: Win32D3d11OmSetRenderTargetsVtableFn =
            transmute(win32_com_vtable_slot(context, 33));
        let om_set_blend: Win32D3d11OmSetBlendStateVtableFn =
            transmute(win32_com_vtable_slot(context, 35));
        let rs_set_state: Win32D3d11RsSetRasterizerStateVtableFn =
            transmute(win32_com_vtable_slot(context, 43));
        let rs_set_vp: Win32D3d11RsSetViewportsVtableFn =
            transmute(win32_com_vtable_slot(context, 44));
        let rs_set_scissor: Win32D3d11RsSetScissorRectsVtableFn =
            transmute(win32_com_vtable_slot(context, 45));
        let update_subresource: Win32D3d11UpdateSubresourceVtableFn =
            transmute(win32_com_vtable_slot(context, 48));
        let ia_set_topo: Win32D3d11IaSetPrimitiveTopologyVtableFn =
            transmute(win32_com_vtable_slot(context, 24));
        let vs_set_shader: Win32D3d11SetStageShaderVtableFn =
            transmute(win32_com_vtable_slot(context, 11));
        let ps_set_shader: Win32D3d11SetStageShaderVtableFn =
            transmute(win32_com_vtable_slot(context, 9));
        let ps_set_cb: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 16));
        let ps_set_srvs: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 8));
        let ps_set_samplers: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 10));
        let draw_fn: Win32D3d11ContextDrawVtableFn = transmute(win32_com_vtable_slot(context, 13));
        let null_srvs: [*mut c_void; 5] = [null_mut(); 5];
        ps_set_srvs(context, 0, 5, null_srvs.as_ptr());
        let rtvs: [*mut c_void; 1] = [backbuffer_rtv];
        om_set_rt(context, 1, rtvs.as_ptr(), null_mut());
        let blend_factor: [f32; 4] = [0.0; 4];
        om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
        rs_set_state(context, raster_state);
        ia_set_topo(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        let full_vp: D3d11Viewport = D3d11Viewport {
            top_left_x: 0.0,
            top_left_y: 0.0,
            width: vw as f32,
            height: vh as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        let full_sc: Win32Rect = Win32Rect {
            left: 0,
            top: 0,
            right: vw as i32,
            bottom: vh as i32,
        };
        rs_set_vp(context, 1, &full_vp);
        rs_set_scissor(context, 1, &full_sc);
        vs_set_shader(context, blur.get_blur_vs() as *mut c_void, null(), 0);
        ps_set_shader(context, blur.get_blur_up_ps() as *mut c_void, null(), 0);
        let copy_uni: GpuBlurUniforms = GpuBlurUniforms {
            texel_size: [1.0 / (vw.max(1) as f32), 1.0 / (vh.max(1) as f32)],
            blur_offset: 0.0,
            pass_mode: GPU_BLUR_PASS_MODE_COPY,
            clip_uv: [0.0; 4],
        };
        update_subresource(
            context,
            blur.get_blur_cb() as *mut c_void,
            0,
            null(),
            (&copy_uni as *const GpuBlurUniforms).cast::<c_void>(),
            0,
            0,
        );
        let cb_arr: [*mut c_void; 1] = [blur.get_blur_cb() as *mut c_void];
        ps_set_cb(context, 0, 1, cb_arr.as_ptr());
        let samplers: [*mut c_void; 1] = [sampler_state];
        ps_set_samplers(context, 0, 1, samplers.as_ptr());
        let scene_srvs: [*mut c_void; 1] = [blur.get_scene_srv() as *mut c_void];
        ps_set_srvs(context, 0, 1, scene_srvs.as_ptr());
        draw_fn(context, 3, 0);
        let null_one: [*mut c_void; 1] = [null_mut()];
        ps_set_srvs(context, 0, 1, null_one.as_ptr());
    }
}

/// Releases every D3D11 COM interface held by `scene` in reverse dependency order.
///
/// # Arguments
///
/// - `&Win32D3d11ScenePipeline` - Scene pipeline to release.
pub(crate) fn win32_d3d11_release_scene_pipeline(scene: &Win32D3d11ScenePipeline) {
    if let Some(pbr_res) = scene.pbr.as_ref() {
        win32_d3d11_release_pbr_resources(pbr_res);
    }
    win32_com_release(scene.get_mesh3d_inst_srv());
    win32_com_release(scene.get_mesh3d_inst_buf());
    win32_com_release(scene.get_mesh3d_vert_srv());
    win32_com_release(scene.get_mesh3d_vert_buf());
    win32_com_release(scene.get_boat_srv());
    win32_com_release(scene.get_boat_buf());
    win32_com_release(scene.get_wake_srv());
    win32_com_release(scene.get_wake_tex());
    win32_com_release(scene.get_scene_depth_dsv());
    win32_com_release(scene.get_scene_depth_tex());
    win32_com_release(scene.get_scene_color_srv());
    win32_com_release(scene.get_scene_color_rtv());
    win32_com_release(scene.get_scene_color_tex());
    win32_com_release(scene.get_depth_off_state());
    win32_com_release(scene.get_depth_ro_state());
    win32_com_release(scene.get_depth_on_state());
    win32_com_release(scene.get_world3d_cb());
    win32_com_release(scene.get_ocean_cb());
    win32_com_release(scene.get_mesh3d_ps());
    win32_com_release(scene.get_mesh3d_vs());
    win32_com_release(scene.get_sky3d_ps());
    win32_com_release(scene.get_boat_ps());
    win32_com_release(scene.get_boat_vs());
    win32_com_release(scene.get_ocean_ps());
    win32_com_release(scene.get_fs_vs());
}

/// Releases every D3D11 COM interface held by `pbr_res`.
///
/// # Arguments
///
/// - `&Win32D3d11PbrResources` - Resident PBR resource bundle to release.
fn win32_d3d11_release_pbr_resources(pbr_res: &Win32D3d11PbrResources) {
    for tex in pbr_res.textures.values() {
        win32_com_release(tex.srv);
        win32_com_release(tex.tex);
    }
    win32_com_release(pbr_res.light_srv);
    win32_com_release(pbr_res.light_buf);
    win32_com_release(pbr_res.morph_w_srv);
    win32_com_release(pbr_res.morph_w_buf);
    win32_com_release(pbr_res.bone_srv);
    win32_com_release(pbr_res.bone_buf);
    win32_com_release(pbr_res.mat_srv);
    win32_com_release(pbr_res.mat_buf);
    win32_com_release(pbr_res.inst_srv);
    win32_com_release(pbr_res.inst_buf);
    win32_com_release(pbr_res.morph_delta_srv);
    win32_com_release(pbr_res.morph_delta_buf);
    win32_com_release(pbr_res.skin_srv);
    win32_com_release(pbr_res.skin_buf);
    win32_com_release(pbr_res.idx_srv);
    win32_com_release(pbr_res.idx_buf);
    win32_com_release(pbr_res.vert_srv);
    win32_com_release(pbr_res.vert_buf);
    win32_com_release(pbr_res.dummy_srv);
    win32_com_release(pbr_res.dummy_tex);
    win32_com_release(pbr_res.pbr_sampler);
    win32_com_release(pbr_res.depth_ro_state);
    win32_com_release(pbr_res.pbr_cb);
    win32_com_release(pbr_res.scene_ps);
    win32_com_release(pbr_res.scene_vs);
    win32_com_release(pbr_res.sky_ps);
    win32_com_release(pbr_res.sky_vs);
}

/// Compiles HLSL SM 5.0 bytecode with persistent DXBC disk caching keyed by FNV-1a-64 hash of `(source, entry, target)`.
///
/// # Arguments
///
/// - `usize` - Resolved `D3DCompile` function pointer.
/// - `&str` - HLSL source text.
/// - `&str` - Null-terminated entry-point name.
/// - `&str` - Null-terminated shader profile (`vs_5_0` or `ps_5_0`).
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Validated DXBC bytecode loaded from disk cache or freshly compiled.
unsafe fn win32_compile_hlsl_source_cached(
    d3d_compile: usize,
    source: &str,
    entry: &str,
    target: &str,
) -> Option<Vec<u8>> {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325u64;
    for chunk in [source.as_bytes(), entry.as_bytes(), target.as_bytes()] {
        for &byte in chunk {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3u64);
        }
    }
    let cache_path: PathBuf = env::temp_dir().join(format!(
        "{WIN32_DXBC_CACHE_PREFIX}{hash:016x}{WIN32_DXBC_CACHE_SUFFIX}"
    ));
    if let Ok(cached) = fs::read(&cache_path)
        && cached.len() >= 16
        && cached[0..4] == WIN32_DXBC_MAGIC
    {
        return Some(cached);
    }
    // SAFETY: Delegates to `D3DCompile` with validated entry/target strings.
    let compiled: Vec<u8> =
        unsafe { win32_compile_hlsl_source(d3d_compile, source, entry, target) }?;
    if compiled.len() >= 16 && compiled[0..4] == WIN32_DXBC_MAGIC {
        let _: io::Result<()> = fs::write(&cache_path, &compiled);
    }
    Some(compiled)
}

/// Ensures a dynamic D3D11 `StructuredBuffer` + SRV holds at least `needed` elements of `stride` bytes and uploads `raw_bytes`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `*mut c_void` - Live `ID3D11DeviceContext*`.
/// - `(&mut usize, &mut usize, &mut usize)` - Mutable `(buf, srv, cap)` slots.
/// - `(usize, usize, *const u8)` - Tuple `(element_count, stride_bytes, data_ptr)`.
///
/// # Returns
///
/// - `bool` - `true` when the structured buffer SRV is valid and updated.
unsafe fn win32_d3d11_sync_structured_buffer(
    device: *mut c_void,
    context: *mut c_void,
    slots: (&mut usize, &mut usize, &mut usize),
    payload: (usize, usize, *const u8),
) -> bool {
    let (buf_slot, srv_slot, cap_slot): (&mut usize, &mut usize, &mut usize) = slots;
    let (count, stride, ptr): (usize, usize, *const u8) = payload;
    if count == 0 || stride == 0 || ptr.is_null() {
        return false;
    }
    // SAFETY: Creates or updates dynamic D3D11 structured buffer through validated COM device/context pointers.
    unsafe {
        if count > *cap_slot || *buf_slot == 0 || *srv_slot == 0 {
            let cap: usize = count.max(16).next_power_of_two();
            let Some((buf, srv)) = win32_d3d11_create_structured_buffer(device, cap, stride) else {
                return false;
            };
            win32_com_release(*srv_slot);
            win32_com_release(*buf_slot);
            *buf_slot = buf;
            *srv_slot = srv;
            *cap_slot = cap;
        }
        let byte_len: usize = count.saturating_mul(stride);
        win32_d3d11_upload_dynamic_bytes(context, *buf_slot, ptr, byte_len)
    }
}

/// Lazily initializes Windows D3D11 HLSL SM 5.0 PBR shaders (DXBC disk-cached), constant buffer, sampler, read-only depth state, and fallback 1x1 white texture.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `usize` - Resolved `D3DCompile` function pointer.
/// - `&mut Option<Win32D3d11PbrResources>` - Lazy PBR resource slot on `Win32D3d11ScenePipeline`.
///
/// # Returns
///
/// - `bool` - `true` when PBR D3D11 resources are ready for drawing.
unsafe fn win32_d3d11_ensure_pbr_resources(
    device: *mut c_void,
    d3d_compile: usize,
    slot: &mut Option<Win32D3d11PbrResources>,
) -> bool {
    if slot.is_some() {
        return true;
    }
    // SAFETY: Compiles/loads DXBC shaders and initializes D3D11 COM state objects on the live device.
    unsafe {
        let mut res: Win32D3d11PbrResources = Win32D3d11PbrResources::default();
        let create_vs: Win32D3d11CreateShaderVtableFn =
            transmute(win32_com_vtable_slot(device, 12));
        let create_ps: Win32D3d11CreateShaderVtableFn =
            transmute(win32_com_vtable_slot(device, 15));
        let create_buf: Win32D3d11CreateBufferVtableFn =
            transmute(win32_com_vtable_slot(device, 3));
        let create_tex: Win32D3d11CreateTexture2dVtableFn =
            transmute(win32_com_vtable_slot(device, 5));
        let create_srv: Win32D3d11CreateSrvVtableFn = transmute(win32_com_vtable_slot(device, 7));
        let create_ds: Win32D3d11CreateDepthStencilStateVtableFn =
            transmute(win32_com_vtable_slot(device, 21));
        let create_sampler: Win32D3d11CreateSamplerStateVtableFn =
            transmute(win32_com_vtable_slot(device, 23));
        let Some(sky_vs_bc) = win32_compile_hlsl_source_cached(
            d3d_compile,
            HLSL_PBR_SCENE_SHADER,
            WIN32_HLSL_ENTRY_PBR_SKY_VS,
            WIN32_HLSL_TARGET_VS,
        ) else {
            return false;
        };
        let Some(sky_ps_bc) = win32_compile_hlsl_source_cached(
            d3d_compile,
            HLSL_PBR_SCENE_SHADER,
            WIN32_HLSL_ENTRY_PBR_SKY_PS,
            WIN32_HLSL_TARGET_PS,
        ) else {
            return false;
        };
        let Some(scene_vs_bc) = win32_compile_hlsl_source_cached(
            d3d_compile,
            HLSL_PBR_SCENE_SHADER,
            WIN32_HLSL_ENTRY_PBR_SCENE_VS,
            WIN32_HLSL_TARGET_VS,
        ) else {
            return false;
        };
        let Some(scene_ps_bc) = win32_compile_hlsl_source_cached(
            d3d_compile,
            HLSL_PBR_SCENE_SHADER,
            WIN32_HLSL_ENTRY_PBR_SCENE_PS,
            WIN32_HLSL_TARGET_PS,
        ) else {
            return false;
        };
        let mut obj: *mut c_void = null_mut();
        if create_vs(
            device,
            sky_vs_bc.as_ptr().cast::<c_void>(),
            sky_vs_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_pbr_resources(&res);
            return false;
        }
        res.sky_vs = obj as usize;
        obj = null_mut();
        if create_ps(
            device,
            sky_ps_bc.as_ptr().cast::<c_void>(),
            sky_ps_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_pbr_resources(&res);
            return false;
        }
        res.sky_ps = obj as usize;
        obj = null_mut();
        if create_vs(
            device,
            scene_vs_bc.as_ptr().cast::<c_void>(),
            scene_vs_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_pbr_resources(&res);
            return false;
        }
        res.scene_vs = obj as usize;
        obj = null_mut();
        if create_ps(
            device,
            scene_ps_bc.as_ptr().cast::<c_void>(),
            scene_ps_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_pbr_resources(&res);
            return false;
        }
        res.scene_ps = obj as usize;
        let cb_desc: D3d11BufferDesc = D3d11BufferDesc {
            byte_width: size_of::<PbrSceneUniformBlock>() as u32,
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_CONSTANT_BUFFER,
            cpu_access_flags: 0,
            misc_flags: 0,
            structure_byte_stride: 0,
        };
        obj = null_mut();
        if create_buf(device, &cb_desc, null(), &mut obj) < 0 || obj.is_null() {
            win32_d3d11_release_pbr_resources(&res);
            return false;
        }
        res.pbr_cb = obj as usize;
        let op: D3d11DepthStencilOpDesc = D3d11DepthStencilOpDesc {
            stencil_fail_op: 1,
            stencil_depth_fail_op: 1,
            stencil_pass_op: 1,
            stencil_func: D3D11_COMPARISON_ALWAYS,
        };
        let ds_ro_desc: D3d11DepthStencilDesc = D3d11DepthStencilDesc {
            depth_enable: 1,
            depth_write_mask: D3D11_DEPTH_WRITE_MASK_ZERO,
            depth_func: D3D11_COMPARISON_LESS,
            stencil_enable: 0,
            stencil_read_mask: 0xFF,
            stencil_write_mask: 0xFF,
            front_face: op,
            back_face: op,
        };
        obj = null_mut();
        if create_ds(device, &ds_ro_desc, &mut obj) == 0 && !obj.is_null() {
            res.depth_ro_state = obj as usize;
        }
        let samp_desc: D3d11SamplerDesc = D3d11SamplerDesc {
            filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            address_u: D3D11_TEXTURE_ADDRESS_WRAP,
            address_v: D3D11_TEXTURE_ADDRESS_WRAP,
            address_w: D3D11_TEXTURE_ADDRESS_WRAP,
            mip_lod_bias: 0.0,
            max_anisotropy: 1,
            comparison_func: D3D11_COMPARISON_NEVER,
            border_color: [0.0; 4],
            min_lod: 0.0,
            max_lod: f32::MAX,
        };
        obj = null_mut();
        if create_sampler(device, &samp_desc, &mut obj) == 0 && !obj.is_null() {
            res.pbr_sampler = obj as usize;
        }
        let white_px: [u8; 4] = [255, 255, 255, 255];
        let tex_desc: D3d11Texture2dDesc = D3d11Texture2dDesc {
            width: 1,
            height: 1,
            mip_levels: 1,
            array_size: 1,
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            sample_desc: DxgiSampleDesc {
                count: 1,
                quality: 0,
            },
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_SHADER_RESOURCE,
            cpu_access_flags: 0,
            misc_flags: 0,
        };
        let init_data: D3d11SubresourceData = D3d11SubresourceData {
            sys_mem: white_px.as_ptr().cast::<c_void>(),
            sys_mem_pitch: 4,
            sys_mem_slice_pitch: 4,
        };
        obj = null_mut();
        if create_tex(device, &tex_desc, &init_data, &mut obj) == 0 && !obj.is_null() {
            res.dummy_tex = obj as usize;
            let srv_desc: D3d11SrvDesc = D3d11SrvDesc {
                format: DXGI_FORMAT_R8G8B8A8_UNORM,
                view_dimension: D3D11_SRV_DIMENSION_TEXTURE2D,
                union_first: 0,
                union_second: 1,
                union_pad: [0, 0],
            };
            let mut srv_ptr: *mut c_void = null_mut();
            if create_srv(device, obj, &srv_desc, &mut srv_ptr) == 0 && !srv_ptr.is_null() {
                res.dummy_srv = srv_ptr as usize;
            }
        }
        *slot = Some(res);
        true
    }
}

/// Applies incremental `GpuTextureMipUpload` records to the Windows D3D11 mipmapped texture pool via `UpdateSubresource` and `MostDetailedMip` `min_lod_clamp` SRVs.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `*mut c_void` - Live `ID3D11DeviceContext*`.
/// - `&mut Win32D3d11PbrResources` - Resident PBR texture pool.
/// - `&[GpuTextureMipUpload]` - Budget-capped incremental mipmap uploads.
unsafe fn win32_d3d11_apply_pbr_mip_uploads(
    device: *mut c_void,
    context: *mut c_void,
    res: &mut Win32D3d11PbrResources,
    uploads: &[GpuTextureMipUpload],
) {
    if uploads.is_empty() {
        return;
    }
    // SAFETY: Creates mipmapped D3D11 Texture2D/SRV resources and updates single mip subresources on live COM device/context.
    unsafe {
        let create_tex: Win32D3d11CreateTexture2dVtableFn =
            transmute(win32_com_vtable_slot(device, 5));
        let create_srv: Win32D3d11CreateSrvVtableFn = transmute(win32_com_vtable_slot(device, 7));
        let update_subresource: Win32D3d11UpdateSubresourceVtableFn =
            transmute(win32_com_vtable_slot(context, 48));
        for up in uploads.iter() {
            let mip: u8 = up.get_mip_level();
            let shift: u32 = u32::from(mip.min(13));
            let base_w: u32 = up
                .get_width()
                .max(1)
                .checked_shl(shift)
                .unwrap_or(4096)
                .clamp(1, 4096);
            let base_h: u32 = up
                .get_height()
                .max(1)
                .checked_shl(shift)
                .unwrap_or(4096)
                .clamp(1, 4096);
            let slot: u32 = up.get_texture_slot();
            let needs_alloc: bool = match res.textures.get(&slot) {
                Some(ex) => ex.tex == 0 || ex.base_width != base_w || ex.base_height != base_h,
                None => true,
            };
            if needs_alloc {
                if let Some(old) = res.textures.remove(&slot) {
                    win32_com_release(old.srv);
                    win32_com_release(old.tex);
                }
                let max_dim: u32 = base_w.max(base_h);
                let total_mips: u8 =
                    (32u32.saturating_sub(max_dim.leading_zeros())).clamp(1, 13) as u8;
                let desc: D3d11Texture2dDesc = D3d11Texture2dDesc {
                    width: base_w,
                    height: base_h,
                    mip_levels: u32::from(total_mips),
                    array_size: 1,
                    format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    sample_desc: DxgiSampleDesc {
                        count: 1,
                        quality: 0,
                    },
                    usage: D3D11_USAGE_DEFAULT,
                    bind_flags: D3D11_BIND_SHADER_RESOURCE,
                    cpu_access_flags: 0,
                    misc_flags: 0,
                };
                let mut tex_ptr: *mut c_void = null_mut();
                if create_tex(device, &desc, null(), &mut tex_ptr) < 0 || tex_ptr.is_null() {
                    continue;
                }
                let _: Option<Win32D3d11ResidentMipTexture> = res.textures.insert(
                    slot,
                    Win32D3d11ResidentMipTexture {
                        tex: tex_ptr as usize,
                        srv: 0,
                        base_width: base_w,
                        base_height: base_h,
                        total_mips,
                        min_lod_clamp: total_mips.saturating_sub(1),
                    },
                );
            }
            let Some(entry) = res.textures.get_mut(&slot) else {
                continue;
            };
            if mip >= entry.total_mips {
                continue;
            }
            let mip_w: u32 = (entry.base_width >> shift).max(1);
            let mip_h: u32 = (entry.base_height >> shift).max(1);
            let row_pitch: u32 = mip_w.saturating_mul(4);
            let need_bytes: usize = (row_pitch as usize).saturating_mul(mip_h as usize);
            let rgba8: &[u8] = up.get_rgba8().as_slice();
            if rgba8.len() < need_bytes {
                continue;
            }
            update_subresource(
                context,
                entry.tex as *mut c_void,
                u32::from(mip),
                null(),
                rgba8.as_ptr().cast::<c_void>(),
                row_pitch,
                0,
            );
            let next_clamp: u8 = up
                .get_min_lod_clamp()
                .min(mip)
                .min(entry.total_mips.saturating_sub(1));
            if entry.srv == 0 || entry.min_lod_clamp != next_clamp {
                let srv_desc: D3d11SrvDesc = D3d11SrvDesc {
                    format: DXGI_FORMAT_R8G8B8A8_UNORM,
                    view_dimension: D3D11_SRV_DIMENSION_TEXTURE2D,
                    union_first: u32::from(next_clamp),
                    union_second: u32::from(entry.total_mips.saturating_sub(next_clamp)).max(1),
                    union_pad: [0, 0],
                };
                let mut srv_ptr: *mut c_void = null_mut();
                if create_srv(device, entry.tex as *mut c_void, &srv_desc, &mut srv_ptr) == 0
                    && !srv_ptr.is_null()
                {
                    win32_com_release(entry.srv);
                    entry.srv = srv_ptr as usize;
                    entry.min_lod_clamp = next_clamp;
                }
            }
        }
    }
}

/// Creates a dynamic `StructuredBuffer` and matching SRV of `cap` elements each `stride` bytes wide.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `usize` - Element count capacity.
/// - `usize` - Element byte stride.
///
/// # Returns
///
/// - `Option<(usize, usize)>` - `(buffer, srv)` COM pointers stored as `usize`.
unsafe fn win32_d3d11_create_structured_buffer(
    device: *mut c_void,
    cap: usize,
    stride: usize,
) -> Option<(usize, usize)> {
    let desc: D3d11BufferDesc = D3d11BufferDesc {
        byte_width: (cap.saturating_mul(stride)) as u32,
        usage: D3D11_USAGE_DYNAMIC,
        bind_flags: D3D11_BIND_SHADER_RESOURCE,
        cpu_access_flags: D3D11_CPU_ACCESS_WRITE,
        misc_flags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED,
        structure_byte_stride: stride as u32,
    };
    let mut buf: *mut c_void = null_mut();
    // SAFETY: `ID3D11Device::CreateBuffer` occupies vtable slot 3.
    let buf_hr: i32 = unsafe {
        let create_buf: Win32D3d11CreateBufferVtableFn =
            transmute(win32_com_vtable_slot(device, 3));
        create_buf(device, &desc, null(), &mut buf)
    };
    if buf_hr < 0 || buf.is_null() {
        return None;
    }
    let srv_desc: D3d11SrvDesc = D3d11SrvDesc {
        format: DXGI_FORMAT_UNKNOWN,
        view_dimension: D3D11_SRV_DIMENSION_BUFFER,
        union_first: 0,
        union_second: cap as u32,
        union_pad: [0; 2],
    };
    let mut srv: *mut c_void = null_mut();
    // SAFETY: `ID3D11Device::CreateShaderResourceView` occupies vtable slot 7.
    let srv_hr: i32 = unsafe {
        let create_srv: Win32D3d11CreateSrvVtableFn = transmute(win32_com_vtable_slot(device, 7));
        create_srv(device, buf, &srv_desc, &mut srv)
    };
    if srv_hr < 0 || srv.is_null() {
        win32_com_release(buf as usize);
        return None;
    }
    Some((buf as usize, srv as usize))
}

/// Uploads raw bytes into a dynamic D3D11 structured buffer via `Map(WRITE_DISCARD)` + `Unmap`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11DeviceContext*`.
/// - `usize` - Dynamic `ID3D11Buffer*` handle.
/// - `*const u8` - Source byte pointer.
/// - `usize` - Exact byte length to upload.
///
/// # Returns
///
/// - `bool` - `true` when the upload succeeded.
unsafe fn win32_d3d11_upload_dynamic_bytes(
    context: *mut c_void,
    buffer: usize,
    src_ptr: *const u8,
    byte_len: usize,
) -> bool {
    if buffer == 0 || src_ptr.is_null() || byte_len == 0 {
        return false;
    }
    let mut mapped: D3d11MappedSubresource = D3d11MappedSubresource {
        data: null_mut(),
        row_pitch: 0,
        depth_pitch: 0,
    };
    // SAFETY: `ID3D11DeviceContext::Map` is vtable slot 14 and `Unmap` is slot 15.
    unsafe {
        let map_fn: Win32D3d11ContextMapVtableFn = transmute(win32_com_vtable_slot(context, 14));
        if map_fn(
            context,
            buffer as *mut c_void,
            0,
            D3D11_MAP_WRITE_DISCARD,
            0,
            &mut mapped,
        ) < 0
            || mapped.data.is_null()
        {
            return false;
        }
        let src_bytes: &[u8] = from_raw_parts(src_ptr, byte_len);
        let dst_bytes: &mut [u8] = from_raw_parts_mut(mapped.data.cast::<u8>(), byte_len);
        dst_bytes.copy_from_slice(src_bytes);
        let unmap_fn: Win32D3d11ContextUnmapResourceVtableFn =
            transmute(win32_com_vtable_slot(context, 15));
        unmap_fn(context, buffer as *mut c_void, 0);
        true
    }
}

/// Lazily compiles HLSL SM 5.0 scene shaders and allocates constant buffers and depth states for `Win32D3d11ScenePipeline`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `usize` - Resolved `D3DCompile` function pointer.
///
/// # Returns
///
/// - `Option<Win32D3d11ScenePipeline>` - Ready D3D11 offscreen scene pipeline on success.
unsafe fn win32_d3d11_init_scene_pipeline(
    device: *mut c_void,
    d3d_compile: usize,
) -> Option<Win32D3d11ScenePipeline> {
    // SAFETY: Compiles HLSL SM 5.0 shaders and initializes D3D11 COM objects, releasing on partial failure.
    unsafe {
        let mut pipe: Win32D3d11ScenePipeline = Win32D3d11ScenePipeline::default();
        let create_vs: Win32D3d11CreateShaderVtableFn =
            transmute(win32_com_vtable_slot(device, 12));
        let create_ps: Win32D3d11CreateShaderVtableFn =
            transmute(win32_com_vtable_slot(device, 15));
        let create_buf: Win32D3d11CreateBufferVtableFn =
            transmute(win32_com_vtable_slot(device, 3));
        let create_ds: Win32D3d11CreateDepthStencilStateVtableFn =
            transmute(win32_com_vtable_slot(device, 21));
        let fs_vs_bc: Vec<u8> = win32_compile_hlsl_source(
            d3d_compile,
            HLSL_SCENE_OCEAN_SHADER,
            WIN32_HLSL_ENTRY_SCENE_FS_VS,
            WIN32_HLSL_TARGET_VS,
        )?;
        let ocean_ps_bc: Vec<u8> = win32_compile_hlsl_source(
            d3d_compile,
            HLSL_SCENE_OCEAN_SHADER,
            WIN32_HLSL_ENTRY_OCEAN_PS,
            WIN32_HLSL_TARGET_PS,
        )?;
        let boat_vs_bc: Vec<u8> = win32_compile_hlsl_source(
            d3d_compile,
            HLSL_SCENE_BOAT_SHADER,
            WIN32_HLSL_ENTRY_BOAT_VS,
            WIN32_HLSL_TARGET_VS,
        )?;
        let boat_ps_bc: Vec<u8> = win32_compile_hlsl_source(
            d3d_compile,
            HLSL_SCENE_BOAT_SHADER,
            WIN32_HLSL_ENTRY_BOAT_PS,
            WIN32_HLSL_TARGET_PS,
        )?;
        let sky3d_ps_bc: Vec<u8> = win32_compile_hlsl_source(
            d3d_compile,
            HLSL_SCENE_3D_SHADER,
            WIN32_HLSL_ENTRY_SKY3D_PS,
            WIN32_HLSL_TARGET_PS,
        )?;
        let mesh3d_vs_bc: Vec<u8> = win32_compile_hlsl_source(
            d3d_compile,
            HLSL_SCENE_3D_SHADER,
            WIN32_HLSL_ENTRY_MESH3D_VS,
            WIN32_HLSL_TARGET_VS,
        )?;
        let mesh3d_ps_bc: Vec<u8> = win32_compile_hlsl_source(
            d3d_compile,
            HLSL_SCENE_3D_SHADER,
            WIN32_HLSL_ENTRY_MESH3D_PS,
            WIN32_HLSL_TARGET_PS,
        )?;
        let mut obj: *mut c_void = null_mut();
        if create_vs(
            device,
            fs_vs_bc.as_ptr().cast::<c_void>(),
            fs_vs_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_fs_vs(obj as usize);
        obj = null_mut();
        if create_ps(
            device,
            ocean_ps_bc.as_ptr().cast::<c_void>(),
            ocean_ps_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_ocean_ps(obj as usize);
        obj = null_mut();
        if create_vs(
            device,
            boat_vs_bc.as_ptr().cast::<c_void>(),
            boat_vs_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_boat_vs(obj as usize);
        obj = null_mut();
        if create_ps(
            device,
            boat_ps_bc.as_ptr().cast::<c_void>(),
            boat_ps_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_boat_ps(obj as usize);
        obj = null_mut();
        if create_ps(
            device,
            sky3d_ps_bc.as_ptr().cast::<c_void>(),
            sky3d_ps_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_sky3d_ps(obj as usize);
        obj = null_mut();
        if create_vs(
            device,
            mesh3d_vs_bc.as_ptr().cast::<c_void>(),
            mesh3d_vs_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_mesh3d_vs(obj as usize);
        obj = null_mut();
        if create_ps(
            device,
            mesh3d_ps_bc.as_ptr().cast::<c_void>(),
            mesh3d_ps_bc.len(),
            null_mut(),
            &mut obj,
        ) < 0
            || obj.is_null()
        {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_mesh3d_ps(obj as usize);
        let ocean_cb_desc: D3d11BufferDesc = D3d11BufferDesc {
            byte_width: size_of::<D3d11OceanUniforms>() as u32,
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_CONSTANT_BUFFER,
            cpu_access_flags: 0,
            misc_flags: 0,
            structure_byte_stride: 0,
        };
        obj = null_mut();
        if create_buf(device, &ocean_cb_desc, null(), &mut obj) < 0 || obj.is_null() {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_ocean_cb(obj as usize);
        let world_cb_desc: D3d11BufferDesc = D3d11BufferDesc {
            byte_width: size_of::<D3d11World3dUniforms>() as u32,
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_CONSTANT_BUFFER,
            cpu_access_flags: 0,
            misc_flags: 0,
            structure_byte_stride: 0,
        };
        obj = null_mut();
        if create_buf(device, &world_cb_desc, null(), &mut obj) < 0 || obj.is_null() {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_world3d_cb(obj as usize);
        let stencil_keep: D3d11DepthStencilOpDesc = D3d11DepthStencilOpDesc {
            stencil_fail_op: D3D11_STENCIL_OP_KEEP,
            stencil_depth_fail_op: D3D11_STENCIL_OP_KEEP,
            stencil_pass_op: D3D11_STENCIL_OP_KEEP,
            stencil_func: D3D11_COMPARISON_ALWAYS,
        };
        let ds_on_desc: D3d11DepthStencilDesc = D3d11DepthStencilDesc {
            depth_enable: 1,
            depth_write_mask: D3D11_DEPTH_WRITE_MASK_ALL,
            depth_func: D3D11_COMPARISON_LESS,
            stencil_enable: 0,
            stencil_read_mask: 0xFF,
            stencil_write_mask: 0xFF,
            front_face: stencil_keep,
            back_face: stencil_keep,
        };
        obj = null_mut();
        if create_ds(device, &ds_on_desc, &mut obj) < 0 || obj.is_null() {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_depth_on_state(obj as usize);
        let ds_ro_desc: D3d11DepthStencilDesc = D3d11DepthStencilDesc {
            depth_enable: 1,
            depth_write_mask: D3D11_DEPTH_WRITE_MASK_ZERO,
            depth_func: D3D11_COMPARISON_LESS_EQUAL,
            stencil_enable: 0,
            stencil_read_mask: 0xFF,
            stencil_write_mask: 0xFF,
            front_face: stencil_keep,
            back_face: stencil_keep,
        };
        obj = null_mut();
        if create_ds(device, &ds_ro_desc, &mut obj) < 0 || obj.is_null() {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_depth_ro_state(obj as usize);
        let ds_off_desc: D3d11DepthStencilDesc = D3d11DepthStencilDesc {
            depth_enable: 0,
            depth_write_mask: D3D11_DEPTH_WRITE_MASK_ZERO,
            depth_func: D3D11_COMPARISON_ALWAYS,
            stencil_enable: 0,
            stencil_read_mask: 0xFF,
            stencil_write_mask: 0xFF,
            front_face: stencil_keep,
            back_face: stencil_keep,
        };
        obj = null_mut();
        if create_ds(device, &ds_off_desc, &mut obj) < 0 || obj.is_null() {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        pipe.set_depth_off_state(obj as usize);
        let one_wake: [u8; 4] = [128, 128, 0, 255];
        if let Some((wt, ws)) = win32_d3d11_create_texture_with_srv(
            device,
            1,
            1,
            DXGI_FORMAT_R8G8B8A8_UNORM,
            &one_wake,
            4,
        ) {
            pipe.set_wake_tex(wt);
            pipe.set_wake_srv(ws);
            pipe.set_wake_w(1);
            pipe.set_wake_h(1);
        } else {
            win32_d3d11_release_scene_pipeline(&pipe);
            return None;
        }
        Some(pipe)
    }
}

/// Allocates or resizes the offscreen RGBA8 color target (RTV + SRV) and D24S8 depth buffer (DSV) for `pipe`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11Device*`.
/// - `&mut Win32D3d11ScenePipeline` - Active D3D11 scene pipeline.
/// - `u32` - Required offscreen target width in pixels.
/// - `u32` - Required offscreen target height in pixels.
///
/// # Returns
///
/// - `bool` - `true` when offscreen color and depth targets are ready.
unsafe fn win32_d3d11_ensure_scene_targets(
    device: *mut c_void,
    pipe: &mut Win32D3d11ScenePipeline,
    req_w: u32,
    req_h: u32,
) -> bool {
    if pipe.get_scene_w() == req_w
        && pipe.get_scene_h() == req_h
        && pipe.get_scene_color_rtv() != 0
        && pipe.get_scene_color_srv() != 0
        && pipe.get_scene_depth_dsv() != 0
    {
        return true;
    }
    // SAFETY: Standard D3D11 texture/view creation on validated `ID3D11Device*`.
    unsafe {
        let create_tex: Win32D3d11CreateTexture2dVtableFn =
            transmute(win32_com_vtable_slot(device, 5));
        let create_srv: Win32D3d11CreateSrvVtableFn = transmute(win32_com_vtable_slot(device, 7));
        let create_rtv: Win32D3d11CreateRtvVtableFn = transmute(win32_com_vtable_slot(device, 9));
        let create_dsv: Win32D3d11CreateDsvVtableFn = transmute(win32_com_vtable_slot(device, 10));
        let color_desc: D3d11Texture2dDesc = D3d11Texture2dDesc {
            width: req_w,
            height: req_h,
            mip_levels: 1,
            array_size: 1,
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            sample_desc: DxgiSampleDesc {
                count: 1,
                quality: 0,
            },
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE,
            cpu_access_flags: 0,
            misc_flags: 0,
        };
        let mut color_tex: *mut c_void = null_mut();
        if create_tex(device, &color_desc, null(), &mut color_tex) < 0 || color_tex.is_null() {
            return false;
        }
        let mut color_rtv: *mut c_void = null_mut();
        if create_rtv(device, color_tex, null(), &mut color_rtv) < 0 || color_rtv.is_null() {
            win32_com_release(color_tex as usize);
            return false;
        }
        let srv_desc: D3d11SrvDesc = D3d11SrvDesc {
            format: DXGI_FORMAT_R8G8B8A8_UNORM,
            view_dimension: D3D11_SRV_DIMENSION_TEXTURE2D,
            union_first: 0,
            union_second: 1,
            union_pad: [0; 2],
        };
        let mut color_srv: *mut c_void = null_mut();
        if create_srv(device, color_tex, &srv_desc, &mut color_srv) < 0 || color_srv.is_null() {
            win32_com_release(color_rtv as usize);
            win32_com_release(color_tex as usize);
            return false;
        }
        let depth_desc: D3d11Texture2dDesc = D3d11Texture2dDesc {
            width: req_w,
            height: req_h,
            mip_levels: 1,
            array_size: 1,
            format: DXGI_FORMAT_D24_UNORM_S8_UINT,
            sample_desc: DxgiSampleDesc {
                count: 1,
                quality: 0,
            },
            usage: D3D11_USAGE_DEFAULT,
            bind_flags: D3D11_BIND_DEPTH_STENCIL,
            cpu_access_flags: 0,
            misc_flags: 0,
        };
        let mut depth_tex: *mut c_void = null_mut();
        if create_tex(device, &depth_desc, null(), &mut depth_tex) < 0 || depth_tex.is_null() {
            win32_com_release(color_srv as usize);
            win32_com_release(color_rtv as usize);
            win32_com_release(color_tex as usize);
            return false;
        }
        let mut depth_dsv: *mut c_void = null_mut();
        if create_dsv(device, depth_tex, null(), &mut depth_dsv) < 0 || depth_dsv.is_null() {
            win32_com_release(depth_tex as usize);
            win32_com_release(color_srv as usize);
            win32_com_release(color_rtv as usize);
            win32_com_release(color_tex as usize);
            return false;
        }
        win32_com_release(pipe.get_scene_depth_dsv());
        win32_com_release(pipe.get_scene_depth_tex());
        win32_com_release(pipe.get_scene_color_srv());
        win32_com_release(pipe.get_scene_color_rtv());
        win32_com_release(pipe.get_scene_color_tex());
        pipe.set_scene_color_tex(color_tex as usize);
        pipe.set_scene_color_rtv(color_rtv as usize);
        pipe.set_scene_color_srv(color_srv as usize);
        pipe.set_scene_depth_tex(depth_tex as usize);
        pipe.set_scene_depth_dsv(depth_dsv as usize);
        pipe.set_scene_w(req_w);
        pipe.set_scene_h(req_h);
        true
    }
}

/// Executes a hardware HLSL SM 5.0 `DirectGpuScenePass` (`OceanFluid` or `World3d`) into `swapchain`'s offscreen RTV, returning the SRV to bind to `t4`.
///
/// # Arguments
///
/// - `&mut Win32D3d11SwapChain` - Active D3D11 swapchain presenter.
/// - `&DirectGpuScenePass` - Hardware ocean or 3D scene pass payload.
///
/// # Returns
///
/// - `usize` - `ID3D11ShaderResourceView*` stored as `usize` for UI pixel shader slot `t4`.
unsafe fn win32_d3d11_execute_scene_pass(
    swapchain: &mut Win32D3d11SwapChain,
    pass: &DirectGpuScenePass,
) -> usize {
    let fallback_srv: usize = swapchain.get_external_srv();
    let device: *mut c_void = swapchain.get_device() as *mut c_void;
    let context: *mut c_void = swapchain.get_context() as *mut c_void;
    let alpha_blend: *mut c_void = swapchain.get_blend_state() as *mut c_void;
    let opaque_blend: *mut c_void = swapchain.get_opaque_blend_state() as *mut c_void;
    let raster_state: *mut c_void = swapchain.get_rasterizer_state() as *mut c_void;
    let sampler_state: *mut c_void = swapchain.get_sampler_state() as *mut c_void;
    let d3d_compile: usize = win32_d3d11_syms().get_d3d_compile();
    let Win32D3d11SwapChain { scene, .. } = swapchain;
    // SAFETY: Executes compiled HLSL SM 5.0 shaders into owned offscreen RTV/DSV with clean SRV/RTV unbinding.
    unsafe {
        if scene.is_none() {
            *scene = win32_d3d11_init_scene_pipeline(device, d3d_compile);
        }
        let Some(pipe) = scene.as_mut() else {
            return fallback_srv;
        };
        let (req_w, req_h): (u32, u32) = match pass {
            DirectGpuScenePass::OceanFluid(ocean) => (
                ocean.get_target_width().clamp(64, 4096),
                ocean.get_target_height().clamp(64, 4096),
            ),
            DirectGpuScenePass::World3d(world) => (
                world.get_target_width().clamp(64, 4096),
                world.get_target_height().clamp(64, 4096),
            ),
            DirectGpuScenePass::PbrScene(pbr) => (
                pbr.get_target_width().clamp(64, 4096),
                pbr.get_target_height().clamp(64, 4096),
            ),
        };
        let ps_set_srvs: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 8));
        let null_t4: [*mut c_void; 1] = [null_mut()];
        ps_set_srvs(context, 4, 1, null_t4.as_ptr());
        if !win32_d3d11_ensure_scene_targets(device, pipe, req_w, req_h) {
            return fallback_srv;
        }
        let om_set_rt: Win32D3d11OmSetRenderTargetsVtableFn =
            transmute(win32_com_vtable_slot(context, 33));
        let om_set_blend: Win32D3d11OmSetBlendStateVtableFn =
            transmute(win32_com_vtable_slot(context, 35));
        let om_set_ds: Win32D3d11OmSetDepthStencilStateVtableFn =
            transmute(win32_com_vtable_slot(context, 36));
        let rs_set_state: Win32D3d11RsSetRasterizerStateVtableFn =
            transmute(win32_com_vtable_slot(context, 43));
        let rs_set_vp: Win32D3d11RsSetViewportsVtableFn =
            transmute(win32_com_vtable_slot(context, 44));
        let rs_set_scissor: Win32D3d11RsSetScissorRectsVtableFn =
            transmute(win32_com_vtable_slot(context, 45));
        let update_subresource: Win32D3d11UpdateSubresourceVtableFn =
            transmute(win32_com_vtable_slot(context, 48));
        let clear_rtv: Win32D3d11ClearRenderTargetViewVtableFn =
            transmute(win32_com_vtable_slot(context, 50));
        let clear_dsv: Win32D3d11ClearDepthStencilViewVtableFn =
            transmute(win32_com_vtable_slot(context, 53));
        let ia_set_topo: Win32D3d11IaSetPrimitiveTopologyVtableFn =
            transmute(win32_com_vtable_slot(context, 24));
        let vs_set_shader: Win32D3d11SetStageShaderVtableFn =
            transmute(win32_com_vtable_slot(context, 11));
        let ps_set_shader: Win32D3d11SetStageShaderVtableFn =
            transmute(win32_com_vtable_slot(context, 9));
        let vs_set_cb: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 7));
        let ps_set_cb: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 16));
        let vs_set_srvs: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 25));
        let ps_set_samplers: Win32D3d11SetStageBindingsVtableFn =
            transmute(win32_com_vtable_slot(context, 10));
        let draw_fn: Win32D3d11ContextDrawVtableFn = transmute(win32_com_vtable_slot(context, 13));
        let draw_instanced: Win32D3d11ContextDrawInstancedVtableFn =
            transmute(win32_com_vtable_slot(context, 21));
        let rtv_ptr: *mut c_void = pipe.get_scene_color_rtv() as *mut c_void;
        let dsv_ptr: *mut c_void = pipe.get_scene_depth_dsv() as *mut c_void;
        let rtvs: [*mut c_void; 1] = [rtv_ptr];
        let vp: D3d11Viewport = D3d11Viewport {
            top_left_x: 0.0,
            top_left_y: 0.0,
            width: req_w as f32,
            height: req_h as f32,
            min_depth: 0.0,
            max_depth: 1.0,
        };
        let full_scissor: Win32Rect = Win32Rect {
            left: 0,
            top: 0,
            right: req_w as i32,
            bottom: req_h as i32,
        };
        let blend_factor: [f32; 4] = [0.0; 4];
        rs_set_state(context, raster_state);
        rs_set_vp(context, 1, &vp);
        rs_set_scissor(context, 1, &full_scissor);
        ia_set_topo(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        match pass {
            DirectGpuScenePass::OceanFluid(ocean) => {
                let wake_w: u32 = ocean.get_wake_width().max(1);
                let wake_h: u32 = ocean.get_wake_height().max(1);
                let wake_bytes: &[u8] = ocean.get_wake_rgba8().as_slice();
                let req_wake: usize = (wake_w as usize)
                    .saturating_mul(wake_h as usize)
                    .saturating_mul(4);
                if wake_bytes.len() >= req_wake
                    && (pipe.get_wake_w() != wake_w
                        || pipe.get_wake_h() != wake_h
                        || ocean.get_has_active_wake())
                {
                    let pitch: u32 = wake_w.saturating_mul(4);
                    if pipe.get_wake_w() == wake_w && pipe.get_wake_h() == wake_h {
                        update_subresource(
                            context,
                            pipe.get_wake_tex() as *mut c_void,
                            0,
                            null(),
                            wake_bytes.as_ptr().cast::<c_void>(),
                            pitch,
                            0,
                        );
                    } else if let Some((wt, ws)) = win32_d3d11_create_texture_with_srv(
                        device,
                        wake_w,
                        wake_h,
                        DXGI_FORMAT_R8G8B8A8_UNORM,
                        wake_bytes,
                        pitch,
                    ) {
                        win32_com_release(pipe.get_wake_srv());
                        win32_com_release(pipe.get_wake_tex());
                        pipe.set_wake_tex(wt);
                        pipe.set_wake_srv(ws);
                        pipe.set_wake_w(wake_w);
                        pipe.set_wake_h(wake_h);
                    }
                }
                om_set_rt(context, 1, rtvs.as_ptr(), null_mut());
                om_set_ds(context, pipe.get_depth_off_state() as *mut c_void, 0);
                om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
                let boat_uv: [f32; 2] = ocean.get_boat_uv();
                let sun: [f32; 3] = ocean.get_sun_dir();
                let wf: f32 = req_w as f32;
                let hf: f32 = req_h as f32;
                let uniforms: D3d11OceanUniforms = D3d11OceanUniforms {
                    time_agit_hor_aspect: [
                        ocean.get_sim_time(),
                        ocean.get_agitation(),
                        ocean.get_horizon_v(),
                        ocean.get_aspect(),
                    ],
                    roll_boat_uv: [
                        ocean.get_roll_cos(),
                        ocean.get_roll_sin(),
                        boat_uv[0],
                        boat_uv[1],
                    ],
                    sun_dir_wake: [
                        sun[0],
                        sun[1],
                        sun[2],
                        if ocean.get_has_active_wake() {
                            1.0
                        } else {
                            0.0
                        },
                    ],
                    pad0: [wf, hf, 1.0 / wf.max(1.0), 1.0 / hf.max(1.0)],
                };
                update_subresource(
                    context,
                    pipe.get_ocean_cb() as *mut c_void,
                    0,
                    null(),
                    (&uniforms as *const D3d11OceanUniforms).cast::<c_void>(),
                    0,
                    0,
                );
                let cbs: [*mut c_void; 1] = [pipe.get_ocean_cb() as *mut c_void];
                ps_set_cb(context, 0, 1, cbs.as_ptr());
                let wake_srvs: [*mut c_void; 1] = [pipe.get_wake_srv() as *mut c_void];
                ps_set_srvs(context, 0, 1, wake_srvs.as_ptr());
                let samplers: [*mut c_void; 1] = [sampler_state];
                ps_set_samplers(context, 0, 1, samplers.as_ptr());
                vs_set_shader(context, pipe.get_fs_vs() as *mut c_void, null(), 0);
                ps_set_shader(context, pipe.get_ocean_ps() as *mut c_void, null(), 0);
                draw_fn(context, 3, 0);
                let boat_verts: &[GpuOceanBoatVertex] = ocean.get_boat_vertices().as_slice();
                if !boat_verts.is_empty() {
                    let needed: usize = boat_verts.len();
                    if needed > pipe.get_boat_cap() || pipe.get_boat_buf() == 0 {
                        let cap: usize = needed.max(64).next_power_of_two();
                        if let Some((buf, srv)) = win32_d3d11_create_structured_buffer(
                            device,
                            cap,
                            size_of::<GpuOceanBoatVertex>(),
                        ) {
                            win32_com_release(pipe.get_boat_srv());
                            win32_com_release(pipe.get_boat_buf());
                            pipe.set_boat_buf(buf);
                            pipe.set_boat_srv(srv);
                            pipe.set_boat_cap(cap);
                        }
                    }
                    let byte_len: usize = needed.saturating_mul(size_of::<GpuOceanBoatVertex>());
                    if pipe.get_boat_srv() != 0
                        && win32_d3d11_upload_dynamic_bytes(
                            context,
                            pipe.get_boat_buf(),
                            boat_verts.as_ptr().cast::<u8>(),
                            byte_len,
                        )
                    {
                        om_set_rt(context, 1, rtvs.as_ptr(), dsv_ptr);
                        clear_dsv(context, dsv_ptr, D3D11_CLEAR_DEPTH, 1.0, 0);
                        om_set_ds(context, pipe.get_depth_on_state() as *mut c_void, 0);
                        om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
                        let boat_srvs: [*mut c_void; 1] = [pipe.get_boat_srv() as *mut c_void];
                        vs_set_srvs(context, 0, 1, boat_srvs.as_ptr());
                        vs_set_shader(context, pipe.get_boat_vs() as *mut c_void, null(), 0);
                        ps_set_shader(context, pipe.get_boat_ps() as *mut c_void, null(), 0);
                        draw_fn(context, needed as u32, 0);
                        om_set_ds(context, pipe.get_depth_off_state() as *mut c_void, 0);
                    }
                }
            }
            DirectGpuScenePass::World3d(world) => {
                om_set_rt(context, 1, rtvs.as_ptr(), dsv_ptr);
                let clear_col: [f32; 4] = [0.04, 0.05, 0.09, 1.0];
                clear_rtv(context, rtv_ptr, &clear_col);
                clear_dsv(context, dsv_ptr, D3D11_CLEAR_DEPTH, 1.0, 0);
                let vp_mat: [f32; 16] = world.get_view_proj();
                let mut uniforms: D3d11World3dUniforms = D3d11World3dUniforms {
                    vp_c0: [vp_mat[0], vp_mat[1], vp_mat[2], vp_mat[3]],
                    vp_c1: [vp_mat[4], vp_mat[5], vp_mat[6], vp_mat[7]],
                    vp_c2: [vp_mat[8], vp_mat[9], vp_mat[10], vp_mat[11]],
                    vp_c3: [vp_mat[12], vp_mat[13], vp_mat[14], vp_mat[15]],
                    camera_pos: world.get_camera_pos(),
                    sun_dir_fog: world.get_sun_dir_fog(),
                    sun_color_ambient: world.get_sun_color_ambient(),
                    sky_horizon_tod: world.get_sky_horizon_tod(),
                    sky_zenith_aspect: world.get_sky_zenith_aspect(),
                    draw_offsets: [0, 0, 0, 0],
                };
                update_subresource(
                    context,
                    pipe.get_world3d_cb() as *mut c_void,
                    0,
                    null(),
                    (&uniforms as *const D3d11World3dUniforms).cast::<c_void>(),
                    0,
                    0,
                );
                let cbs: [*mut c_void; 1] = [pipe.get_world3d_cb() as *mut c_void];
                vs_set_cb(context, 0, 1, cbs.as_ptr());
                ps_set_cb(context, 0, 1, cbs.as_ptr());
                om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
                let verts: &[GpuWorld3dVertex] = world.get_mesh_buffer().get_vertices().as_slice();
                let insts: &[GpuWorld3dInstance] = world.get_instances().as_slice();
                let mut uploaded_meshes: bool = false;
                if !verts.is_empty() && !insts.is_empty() {
                    let mesh_rev: u64 = world.get_mesh_buffer().get_revision();
                    if pipe.get_mesh3d_vert_rev() != mesh_rev || pipe.get_mesh3d_vert_buf() == 0 {
                        let vneed: usize = verts.len();
                        if vneed > pipe.get_mesh3d_vert_cap() || pipe.get_mesh3d_vert_buf() == 0 {
                            let cap: usize = vneed.max(256).next_power_of_two();
                            if let Some((buf, srv)) = win32_d3d11_create_structured_buffer(
                                device,
                                cap,
                                size_of::<GpuWorld3dVertex>(),
                            ) {
                                win32_com_release(pipe.get_mesh3d_vert_srv());
                                win32_com_release(pipe.get_mesh3d_vert_buf());
                                pipe.set_mesh3d_vert_buf(buf);
                                pipe.set_mesh3d_vert_srv(srv);
                                pipe.set_mesh3d_vert_cap(cap);
                            }
                        }
                        let vbytes: usize = vneed.saturating_mul(size_of::<GpuWorld3dVertex>());
                        if win32_d3d11_upload_dynamic_bytes(
                            context,
                            pipe.get_mesh3d_vert_buf(),
                            verts.as_ptr().cast::<u8>(),
                            vbytes,
                        ) {
                            pipe.set_mesh3d_vert_rev(mesh_rev);
                        }
                    }
                    let ineed: usize = insts.len();
                    if ineed > pipe.get_mesh3d_inst_cap() || pipe.get_mesh3d_inst_buf() == 0 {
                        let cap: usize = ineed.max(64).next_power_of_two();
                        if let Some((buf, srv)) = win32_d3d11_create_structured_buffer(
                            device,
                            cap,
                            size_of::<GpuWorld3dInstance>(),
                        ) {
                            win32_com_release(pipe.get_mesh3d_inst_srv());
                            win32_com_release(pipe.get_mesh3d_inst_buf());
                            pipe.set_mesh3d_inst_buf(buf);
                            pipe.set_mesh3d_inst_srv(srv);
                            pipe.set_mesh3d_inst_cap(cap);
                        }
                    }
                    let ibytes: usize = ineed.saturating_mul(size_of::<GpuWorld3dInstance>());
                    if pipe.get_mesh3d_vert_srv() != 0
                        && pipe.get_mesh3d_inst_srv() != 0
                        && win32_d3d11_upload_dynamic_bytes(
                            context,
                            pipe.get_mesh3d_inst_buf(),
                            insts.as_ptr().cast::<u8>(),
                            ibytes,
                        )
                    {
                        uploaded_meshes = true;
                        om_set_ds(context, pipe.get_depth_on_state() as *mut c_void, 0);
                        vs_set_shader(context, pipe.get_mesh3d_vs() as *mut c_void, null(), 0);
                        ps_set_shader(context, pipe.get_mesh3d_ps() as *mut c_void, null(), 0);
                        let mesh_srvs: [*mut c_void; 2] = [
                            pipe.get_mesh3d_vert_srv() as *mut c_void,
                            pipe.get_mesh3d_inst_srv() as *mut c_void,
                        ];
                        vs_set_srvs(context, 0, 2, mesh_srvs.as_ptr());
                        for batch in world.get_draw_batches().iter() {
                            if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            uniforms.draw_offsets =
                                [batch.get_vertex_start(), batch.get_instance_start(), 0, 0];
                            update_subresource(
                                context,
                                pipe.get_world3d_cb() as *mut c_void,
                                0,
                                null(),
                                (&uniforms as *const D3d11World3dUniforms).cast::<c_void>(),
                                0,
                                0,
                            );
                            draw_instanced(
                                context,
                                batch.get_vertex_count(),
                                batch.get_instance_count(),
                                0,
                                0,
                            );
                        }
                    }
                }
                om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
                om_set_ds(context, pipe.get_depth_ro_state() as *mut c_void, 0);
                vs_set_shader(context, pipe.get_fs_vs() as *mut c_void, null(), 0);
                ps_set_shader(context, pipe.get_sky3d_ps() as *mut c_void, null(), 0);
                draw_fn(context, 3, 0);
                if uploaded_meshes {
                    let alpha_batches: &[GpuWorld3dMeshRange] =
                        world.get_alpha_draw_batches().as_slice();
                    if !alpha_batches.is_empty() {
                        om_set_blend(context, alpha_blend, &blend_factor, u32::MAX);
                        om_set_ds(context, pipe.get_depth_ro_state() as *mut c_void, 0);
                        vs_set_shader(context, pipe.get_mesh3d_vs() as *mut c_void, null(), 0);
                        ps_set_shader(context, pipe.get_mesh3d_ps() as *mut c_void, null(), 0);
                        let mesh_srvs: [*mut c_void; 2] = [
                            pipe.get_mesh3d_vert_srv() as *mut c_void,
                            pipe.get_mesh3d_inst_srv() as *mut c_void,
                        ];
                        vs_set_srvs(context, 0, 2, mesh_srvs.as_ptr());
                        for batch in alpha_batches.iter() {
                            if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            uniforms.draw_offsets =
                                [batch.get_vertex_start(), batch.get_instance_start(), 0, 0];
                            update_subresource(
                                context,
                                pipe.get_world3d_cb() as *mut c_void,
                                0,
                                null(),
                                (&uniforms as *const D3d11World3dUniforms).cast::<c_void>(),
                                0,
                                0,
                            );
                            draw_instanced(
                                context,
                                batch.get_vertex_count(),
                                batch.get_instance_count(),
                                0,
                                0,
                            );
                        }
                        om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
                    }
                }
                om_set_ds(context, pipe.get_depth_on_state() as *mut c_void, 0);
            }
            DirectGpuScenePass::PbrScene(pbr) => {
                om_set_rt(context, 1, rtvs.as_ptr(), dsv_ptr);
                let clear_col: [f32; 4] = [0.04, 0.05, 0.09, 1.0];
                clear_rtv(context, rtv_ptr, &clear_col);
                clear_dsv(context, dsv_ptr, D3D11_CLEAR_DEPTH, 1.0, 0);
                let depth_off_ptr: *mut c_void = pipe.get_depth_off_state() as *mut c_void;
                let depth_on_ptr: *mut c_void = pipe.get_depth_on_state() as *mut c_void;
                if win32_d3d11_ensure_pbr_resources(device, d3d_compile, &mut pipe.pbr)
                    && let Some(res) = pipe.pbr.as_mut()
                {
                    win32_d3d11_apply_pbr_mip_uploads(
                        device,
                        context,
                        res,
                        pbr.get_texture_uploads().as_slice(),
                    );
                    let base_u: PbrSceneUniformBlock =
                        build_pbr_scene_uniform_block(pbr, 0, 0, [0, 0, 0, 0]);
                    update_subresource(
                        context,
                        res.pbr_cb as *mut c_void,
                        0,
                        null(),
                        (&base_u as *const PbrSceneUniformBlock).cast::<c_void>(),
                        0,
                        0,
                    );
                    let cbs: [*mut c_void; 1] = [res.pbr_cb as *mut c_void];
                    vs_set_cb(context, 0, 1, cbs.as_ptr());
                    ps_set_cb(context, 0, 1, cbs.as_ptr());
                    om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
                    om_set_ds(context, depth_off_ptr, 0);
                    vs_set_shader(context, res.sky_vs as *mut c_void, null(), 0);
                    ps_set_shader(context, res.sky_ps as *mut c_void, null(), 0);
                    draw_fn(context, 3, 0);
                    let mesh_buf: &GpuPbrMeshBuffer = pbr.get_mesh_buffer();
                    let q_verts: &[QuantizedVertex3D] = mesh_buf.get_vertices().as_slice();
                    let q_indices: &[u32] = mesh_buf.get_indices().as_slice();
                    let insts: &[GpuPbrInstance3D] = pbr.get_instances().as_slice();
                    let batches: &[GpuPbrDrawBatch] = pbr.get_draw_batches().as_slice();
                    if !q_verts.is_empty()
                        && !q_indices.is_empty()
                        && !insts.is_empty()
                        && !batches.is_empty()
                    {
                        let rev: u64 = mesh_buf.get_revision();
                        if res.mesh_rev != rev || res.vert_srv == 0 || res.idx_srv == 0 {
                            let v_ok: bool = win32_d3d11_sync_structured_buffer(
                                device,
                                context,
                                (&mut res.vert_buf, &mut res.vert_srv, &mut res.vert_cap),
                                (
                                    q_verts.len(),
                                    size_of::<QuantizedVertex3D>(),
                                    q_verts.as_ptr().cast::<u8>(),
                                ),
                            );
                            let i_ok: bool = win32_d3d11_sync_structured_buffer(
                                device,
                                context,
                                (&mut res.idx_buf, &mut res.idx_srv, &mut res.idx_cap),
                                (
                                    q_indices.len(),
                                    size_of::<u32>(),
                                    q_indices.as_ptr().cast::<u8>(),
                                ),
                            );
                            let default_skin: [QuantizedSkinVertex3D; 1] =
                                [QuantizedSkinVertex3D::default()];
                            let skin_slice: &[QuantizedSkinVertex3D] =
                                if mesh_buf.get_skin_vertices().is_empty() {
                                    &default_skin
                                } else {
                                    mesh_buf.get_skin_vertices().as_slice()
                                };
                            let _: bool = win32_d3d11_sync_structured_buffer(
                                device,
                                context,
                                (&mut res.skin_buf, &mut res.skin_srv, &mut res.skin_cap),
                                (
                                    skin_slice.len(),
                                    size_of::<QuantizedSkinVertex3D>(),
                                    skin_slice.as_ptr().cast::<u8>(),
                                ),
                            );
                            let default_md: [[f32; 4]; 1] = [[0.0; 4]];
                            let md_slice: &[[f32; 4]] = if mesh_buf.get_morph_deltas().is_empty() {
                                &default_md
                            } else {
                                mesh_buf.get_morph_deltas().as_slice()
                            };
                            let _: bool = win32_d3d11_sync_structured_buffer(
                                device,
                                context,
                                (
                                    &mut res.morph_delta_buf,
                                    &mut res.morph_delta_srv,
                                    &mut res.morph_delta_cap,
                                ),
                                (
                                    md_slice.len(),
                                    size_of::<[f32; 4]>(),
                                    md_slice.as_ptr().cast::<u8>(),
                                ),
                            );
                            if v_ok && i_ok {
                                res.mesh_rev = rev;
                            }
                        }
                        let inst_ok: bool = win32_d3d11_sync_structured_buffer(
                            device,
                            context,
                            (&mut res.inst_buf, &mut res.inst_srv, &mut res.inst_cap),
                            (
                                insts.len(),
                                size_of::<GpuPbrInstance3D>(),
                                insts.as_ptr().cast::<u8>(),
                            ),
                        );
                        let default_mat: [GpuMaterialData3D; 1] = [GpuMaterialData3D::default()];
                        let mats_slice: &[GpuMaterialData3D] = if pbr.get_materials().is_empty() {
                            &default_mat
                        } else {
                            pbr.get_materials().as_slice()
                        };
                        let mat_ok: bool = win32_d3d11_sync_structured_buffer(
                            device,
                            context,
                            (&mut res.mat_buf, &mut res.mat_srv, &mut res.mat_cap),
                            (
                                mats_slice.len(),
                                size_of::<GpuMaterialData3D>(),
                                mats_slice.as_ptr().cast::<u8>(),
                            ),
                        );
                        let default_bone: [[f32; 16]; 1] = [Mat4::identity().get_elements()];
                        let bones_slice: &[[f32; 16]] = if pbr.get_bone_matrices().is_empty() {
                            &default_bone
                        } else {
                            pbr.get_bone_matrices().as_slice()
                        };
                        let _: bool = win32_d3d11_sync_structured_buffer(
                            device,
                            context,
                            (&mut res.bone_buf, &mut res.bone_srv, &mut res.bone_cap),
                            (
                                bones_slice.len().saturating_mul(4),
                                size_of::<[f32; 4]>(),
                                bones_slice.as_ptr().cast::<u8>(),
                            ),
                        );
                        let default_mw: [f32; 4] = [0.0; 4];
                        let mw_slice: &[f32] = if pbr.get_morph_weights().is_empty() {
                            &default_mw
                        } else {
                            pbr.get_morph_weights().as_slice()
                        };
                        let _: bool = win32_d3d11_sync_structured_buffer(
                            device,
                            context,
                            (
                                &mut res.morph_w_buf,
                                &mut res.morph_w_srv,
                                &mut res.morph_w_cap,
                            ),
                            (
                                mw_slice.len(),
                                size_of::<f32>(),
                                mw_slice.as_ptr().cast::<u8>(),
                            ),
                        );
                        let default_light: [GpuPackedLocalLight; 1] =
                            [GpuPackedLocalLight::default()];
                        let lights_slice: &[GpuPackedLocalLight] =
                            if pbr.get_local_lights().is_empty() {
                                &default_light
                            } else {
                                pbr.get_local_lights().as_slice()
                            };
                        let _: bool = win32_d3d11_sync_structured_buffer(
                            device,
                            context,
                            (&mut res.light_buf, &mut res.light_srv, &mut res.light_cap),
                            (
                                lights_slice.len().min(PBR_MAX_LOCAL_LIGHTS),
                                size_of::<GpuPackedLocalLight>(),
                                lights_slice.as_ptr().cast::<u8>(),
                            ),
                        );
                        if inst_ok && mat_ok && res.vert_srv != 0 && res.idx_srv != 0 {
                            let active_sampler: *mut c_void = if res.pbr_sampler != 0 {
                                res.pbr_sampler as *mut c_void
                            } else {
                                sampler_state
                            };
                            let samps: [*mut c_void; 1] = [active_sampler];
                            ps_set_samplers(context, 0, 1, samps.as_ptr());
                            vs_set_shader(context, res.scene_vs as *mut c_void, null(), 0);
                            ps_set_shader(context, res.scene_ps as *mut c_void, null(), 0);
                            let vs_srvs: [*mut c_void; 7] = [
                                res.vert_srv as *mut c_void,
                                res.idx_srv as *mut c_void,
                                res.inst_srv as *mut c_void,
                                res.skin_srv as *mut c_void,
                                res.bone_srv as *mut c_void,
                                res.morph_delta_srv as *mut c_void,
                                res.morph_w_srv as *mut c_void,
                            ];
                            vs_set_srvs(context, 0, 7, vs_srvs.as_ptr());
                            let morph_stride: u32 = if !mesh_buf.get_morph_deltas().is_empty() {
                                q_verts.len() as u32
                            } else {
                                0
                            };
                            let mut alpha_active: bool = false;
                            om_set_blend(context, opaque_blend, &blend_factor, u32::MAX);
                            om_set_ds(context, depth_on_ptr, 0);
                            for batch in batches.iter() {
                                if batch.get_index_count() == 0 || batch.get_instance_count() == 0 {
                                    continue;
                                }
                                let want_alpha: bool =
                                    batch.get_pso_variant() == PBR_PSO_VARIANT_ALPHA_BLEND;
                                if want_alpha != alpha_active {
                                    if want_alpha {
                                        om_set_blend(context, alpha_blend, &blend_factor, u32::MAX);
                                        if res.depth_ro_state != 0 {
                                            om_set_ds(
                                                context,
                                                res.depth_ro_state as *mut c_void,
                                                0,
                                            );
                                        }
                                    } else {
                                        om_set_blend(
                                            context,
                                            opaque_blend,
                                            &blend_factor,
                                            u32::MAX,
                                        );
                                        om_set_ds(context, depth_on_ptr, 0);
                                    }
                                    alpha_active = want_alpha;
                                }
                                let mat_idx: u32 = batch
                                    .get_material_index()
                                    .min(mats_slice.len().saturating_sub(1) as u32);
                                let mat_ref: &GpuMaterialData3D = &mats_slice[mat_idx as usize];
                                let tex_slots: [u32; 5] = [
                                    mat_ref.get_tex_indices_a()[0],
                                    mat_ref.get_tex_indices_a()[1],
                                    mat_ref.get_tex_indices_a()[2],
                                    mat_ref.get_tex_indices_a()[3],
                                    mat_ref.get_tex_indices_b()[0],
                                ];
                                let mut tex_mask: u32 = 0;
                                let mut mip_tier: u32 = 3;
                                let mut ps_srvs: [*mut c_void; 7] = [
                                    res.mat_srv as *mut c_void,
                                    res.light_srv as *mut c_void,
                                    res.dummy_srv as *mut c_void,
                                    res.dummy_srv as *mut c_void,
                                    res.dummy_srv as *mut c_void,
                                    res.dummy_srv as *mut c_void,
                                    res.dummy_srv as *mut c_void,
                                ];
                                for (unit, &slot_id) in tex_slots.iter().enumerate() {
                                    if slot_id != GPU_MATERIAL_NO_TEXTURE
                                        && let Some(res_tex) = res.textures.get(&slot_id)
                                        && res_tex.srv != 0
                                    {
                                        tex_mask |= 1u32 << unit;
                                        if unit == 0 {
                                            mip_tier = if res_tex.min_lod_clamp == 0 {
                                                0
                                            } else if res_tex.min_lod_clamp <= 2 {
                                                1
                                            } else {
                                                2
                                            };
                                        }
                                        ps_srvs[2 + unit] = res_tex.srv as *mut c_void;
                                    }
                                }
                                ps_set_srvs(context, 0, 7, ps_srvs.as_ptr());
                                let lod_mip_mask: u32 = u32::from(batch.get_lod_level() & 3)
                                    | ((mip_tier & 255) << 8)
                                    | ((tex_mask & 31) << 16);
                                let uniform: PbrSceneUniformBlock = build_pbr_scene_uniform_block(
                                    pbr,
                                    lod_mip_mask,
                                    mat_idx,
                                    [
                                        batch.get_base_vertex(),
                                        batch.get_instance_start(),
                                        morph_stride,
                                        batch.get_index_start(),
                                    ],
                                );
                                update_subresource(
                                    context,
                                    res.pbr_cb as *mut c_void,
                                    0,
                                    null(),
                                    (&uniform as *const PbrSceneUniformBlock).cast::<c_void>(),
                                    0,
                                    0,
                                );
                                draw_instanced(
                                    context,
                                    batch.get_index_count(),
                                    batch.get_instance_count(),
                                    0,
                                    0,
                                );
                            }
                            let null_srvs: [*mut c_void; 7] = [null_mut(); 7];
                            vs_set_srvs(context, 0, 7, null_srvs.as_ptr());
                            ps_set_srvs(context, 0, 7, null_srvs.as_ptr());
                        }
                    }
                }
            }
        }
        let null_rtv: [*mut c_void; 1] = [null_mut()];
        om_set_rt(context, 1, null_rtv.as_ptr(), null_mut());
        om_set_ds(context, pipe.get_depth_off_state() as *mut c_void, 0);
        let null_vs_srvs: [*mut c_void; 2] = [null_mut(), null_mut()];
        vs_set_srvs(context, 0, 2, null_vs_srvs.as_ptr());
        pipe.get_scene_color_srv()
    }
}

/// Uploads dirty atlas sub-rectangles onto a D3D11 2D texture via `UpdateSubresource` with `D3D11_BOX`.
///
/// # Arguments
///
/// - `*mut c_void` - Live `ID3D11DeviceContext*`.
/// - `*mut c_void` - Target `ID3D11Texture2D*`.
/// - `u32` - Bytes per texel (`1` for R8, `4` for RGBA8).
/// - `u32` - Backing texture width in texels.
/// - `u32` - Backing texture height in texels.
/// - `&[u8]` - Tightly packed backing texel payload.
/// - `&[PixelDirtyRect]` - Dirty sub-rectangles to update (full upload when empty).
unsafe fn win32_d3d11_upload_atlas_dirty_rects(
    context: *mut c_void,
    tex: *mut c_void,
    bpp: u32,
    atlas_w: u32,
    atlas_h: u32,
    pixels: &[u8],
    dirty_rects: &[PixelDirtyRect],
) {
    let row_pitch: u32 = atlas_w.saturating_mul(bpp);
    // SAFETY: `ID3D11DeviceContext::UpdateSubresource` occupies vtable slot 48; bounds are clamped to `(atlas_w, atlas_h)`.
    unsafe {
        let update_subresource: Win32D3d11UpdateSubresourceVtableFn =
            transmute(win32_com_vtable_slot(context, 48));
        if dirty_rects.is_empty() {
            update_subresource(
                context,
                tex,
                0,
                null(),
                pixels.as_ptr().cast::<c_void>(),
                row_pitch,
                0,
            );
            return;
        }
        for rect in dirty_rects.iter() {
            let rx: u32 = rect.get_x().min(atlas_w);
            let ry: u32 = rect.get_y().min(atlas_h);
            let rw: u32 = rect.get_width().min(atlas_w.saturating_sub(rx));
            let rh: u32 = rect.get_height().min(atlas_h.saturating_sub(ry));
            if rw == 0 || rh == 0 {
                continue;
            }
            let byte_off: usize = (ry as usize)
                .saturating_mul(row_pitch as usize)
                .saturating_add((rx as usize).saturating_mul(bpp as usize));
            if byte_off >= pixels.len() {
                continue;
            }
            let dst_box: D3d11Box = D3d11Box {
                left: rx,
                top: ry,
                front: 0,
                right: rx.saturating_add(rw),
                bottom: ry.saturating_add(rh),
                back: 1,
            };
            update_subresource(
                context,
                tex,
                0,
                (&dst_box as *const D3d11Box).cast::<c_void>(),
                pixels.as_ptr().add(byte_off).cast::<c_void>(),
                row_pitch,
                0,
            );
        }
    }
}

/// Uploads and renders a complete `GpuFrameSubmission` directly on D3D11/DXGI 1.6 including `DirectGpuScenePass` (`OceanFluid` + `World3d`), dirty-subrect atlas uploads, and uncapped tearing presentation.
///
/// # Arguments
///
/// - `&mut Win32D3d11SwapChain` - Active D3D11 + DXGI 1.6 swapchain presenter.
/// - `&GpuFrameSubmission` - Direct-GPU UI batches, optional `DirectGpuScenePass`, and incremental atlas updates.
///
/// # Returns
///
/// - `Result<(u64, u32, usize, usize), PlatformError>` - `(sync_qpc_time, present_count, draw_calls, uploaded_instances)`.
pub(crate) fn win32_d3d11_present_submission(
    swapchain: &mut Win32D3d11SwapChain,
    submission: &GpuFrameSubmission,
) -> Result<(u64, u32, usize, usize), PlatformError> {
    let device: *mut c_void = swapchain.get_device() as *mut c_void;
    let context: *mut c_void = swapchain.get_context() as *mut c_void;
    let sc: *mut c_void = swapchain.get_swap_chain() as *mut c_void;
    if device.is_null() || context.is_null() || sc.is_null() {
        return Err(PlatformError::SurfaceError(
            ERR_WIN32_D3D11_PRESENT.to_string(),
        ));
    }
    if submission.get_width() == 0 || submission.get_height() == 0 {
        return Ok((0, 0, 0, 0));
    }
    let vw: u32 = submission.get_width().clamp(1, WIN32_D3D11_MAX_TEXTURE_DIM);
    let vh: u32 = submission
        .get_height()
        .clamp(1, WIN32_D3D11_MAX_TEXTURE_DIM);
    // SAFETY: All COM vtable slots follow the canonical D3D11 / DXGI 1.6 Windows SDK ABI.
    unsafe {
        if vw != swapchain.get_width() || vh != swapchain.get_height() {
            let null_rtv: [*mut c_void; 1] = [null_mut()];
            let om_set_rt: Win32D3d11OmSetRenderTargetsVtableFn =
                transmute(win32_com_vtable_slot(context, 33));
            om_set_rt(context, 1, null_rtv.as_ptr(), null_mut());
            win32_com_release(swapchain.get_rtv());
            swapchain.set_rtv(0);
            let resize_fn: Win32DxgiResizeBuffersVtableFn =
                transmute(win32_com_vtable_slot(sc, 13));
            let rz_hr: i32 = resize_fn(
                sc,
                0,
                vw,
                vh,
                DXGI_FORMAT_R8G8B8A8_UNORM,
                swapchain.get_swap_chain_flags(),
            );
            if rz_hr < 0 {
                return Err(win32_d3d11_hr_error(rz_hr));
            }
            let new_rtv: usize = win32_d3d11_create_backbuffer_rtv(device, sc)
                .ok_or_else(|| PlatformError::SurfaceError(ERR_WIN32_D3D11_PRESENT.to_string()))?;
            swapchain.set_rtv(new_rtv);
            swapchain.set_width(vw);
            swapchain.set_height(vh);
        }
        if let Some(glyph_atlas) = submission.glyph_atlas_r8_ref() {
            let gw: u32 = glyph_atlas.get_width();
            let gh: u32 = glyph_atlas.get_height();
            let grev: u64 = glyph_atlas.get_revision();
            let dirty_rects: &[PixelDirtyRect] = submission.get_glyph_dirty_rects().as_slice();
            let pixels: &[u8] = &glyph_atlas.get_pixels()[..];
            if should_upload_atlas(
                swapchain.get_glyph_r8_rev(),
                swapchain.get_glyph_r8_w(),
                swapchain.get_glyph_r8_h(),
                grev,
                gw,
                gh,
                dirty_rects,
            ) && pixels.len() >= (gw as usize).saturating_mul(gh as usize)
            {
                if gw == swapchain.get_glyph_r8_w() && gh == swapchain.get_glyph_r8_h() {
                    win32_d3d11_upload_atlas_dirty_rects(
                        context,
                        swapchain.get_glyph_r8_tex() as *mut c_void,
                        1,
                        gw,
                        gh,
                        pixels,
                        dirty_rects,
                    );
                    swapchain.set_glyph_r8_rev(grev);
                } else if let Some((tex, srv)) = win32_d3d11_create_texture_with_srv(
                    device,
                    gw,
                    gh,
                    DXGI_FORMAT_R8_UNORM,
                    pixels,
                    gw,
                ) {
                    win32_com_release(swapchain.get_glyph_r8_srv());
                    win32_com_release(swapchain.get_glyph_r8_tex());
                    swapchain.set_glyph_r8_tex(tex);
                    swapchain.set_glyph_r8_srv(srv);
                    swapchain.set_glyph_r8_w(gw);
                    swapchain.set_glyph_r8_h(gh);
                    swapchain.set_glyph_r8_rev(grev);
                }
            }
        }
        if let Some(img_atlas) = submission.image_atlas_rgba8_ref() {
            let iw: u32 = img_atlas.get_width();
            let ih: u32 = img_atlas.get_height();
            let irev: u64 = img_atlas.get_revision();
            let pitch: u32 = iw.saturating_mul(4);
            let dirty_rects: &[PixelDirtyRect] = submission.get_image_dirty_rects().as_slice();
            let pixels: &[u8] = &img_atlas.get_pixels()[..];
            if should_upload_atlas(
                swapchain.get_image_rev(),
                swapchain.get_image_w(),
                swapchain.get_image_h(),
                irev,
                iw,
                ih,
                dirty_rects,
            ) && pixels.len() >= (iw as usize).saturating_mul(ih as usize).saturating_mul(4)
            {
                if iw == swapchain.get_image_w() && ih == swapchain.get_image_h() {
                    win32_d3d11_upload_atlas_dirty_rects(
                        context,
                        swapchain.get_image_tex() as *mut c_void,
                        4,
                        iw,
                        ih,
                        pixels,
                        dirty_rects,
                    );
                    swapchain.set_image_rev(irev);
                } else if let Some((tex, srv)) = win32_d3d11_create_texture_with_srv(
                    device,
                    iw,
                    ih,
                    DXGI_FORMAT_R8G8B8A8_UNORM,
                    pixels,
                    pitch,
                ) {
                    win32_com_release(swapchain.get_image_srv());
                    win32_com_release(swapchain.get_image_tex());
                    swapchain.set_image_tex(tex);
                    swapchain.set_image_srv(srv);
                    swapchain.set_image_w(iw);
                    swapchain.set_image_h(ih);
                    swapchain.set_image_rev(irev);
                }
            }
        }
        let active_ext_srv: usize = if let Some(pass) = submission.gpu_scene_pass_ref() {
            win32_d3d11_execute_scene_pass(swapchain, pass)
        } else {
            swapchain.get_external_srv()
        };
        let (prim_count, range_count, frame_has_blur): (usize, usize, bool) = {
            let Win32D3d11SwapChain {
                scratch_prims,
                scratch_ranges,
                ..
            } = swapchain;
            let has_any_blur: bool = flatten_gpu_batches_into(
                submission.get_batches().as_slice(),
                scratch_prims,
                scratch_ranges,
            );
            (scratch_prims.len(), scratch_ranges.len(), has_any_blur)
        };
        if prim_count > 0 && win32_d3d11_ensure_instance_buffer(swapchain, prim_count) {
            let byte_len: usize = prim_count.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
            let prims_ptr: *const u8 = {
                let Win32D3d11SwapChain { scratch_prims, .. } = swapchain;
                scratch_prims.as_ptr().cast::<u8>()
            };
            let _: bool = win32_d3d11_upload_dynamic_bytes(
                context,
                swapchain.get_instance_buffer(),
                prims_ptr,
                byte_len,
            );
        }
        let d3d_compile: usize = win32_d3d11_syms().get_d3d_compile();
        let use_blur_rt: bool = if frame_has_blur {
            let Win32D3d11SwapChain { blur, .. } = swapchain;
            win32_d3d11_ensure_blur_pipeline(device, d3d_compile, blur, vw, vh)
        } else {
            false
        };
        let backbuffer_rtv: *mut c_void = swapchain.get_rtv() as *mut c_void;
        let active_rtv: *mut c_void = if use_blur_rt {
            let Win32D3d11SwapChain { blur, .. } = swapchain;
            blur.as_ref()
                .map_or(backbuffer_rtv, |pipe: &Win32D3d11BlurPipeline| {
                    pipe.get_scene_rtv() as *mut c_void
                })
        } else {
            backbuffer_rtv
        };
        let rtvs: [*mut c_void; 1] = [active_rtv];
        let om_set_rt: Win32D3d11OmSetRenderTargetsVtableFn =
            transmute(win32_com_vtable_slot(context, 33));
        om_set_rt(context, 1, rtvs.as_ptr(), null_mut());
        let clear_color: [f32; 4] = submission.get_clear_color().to_f32_array();
        let clear_rtv: Win32D3d11ClearRenderTargetViewVtableFn =
            transmute(win32_com_vtable_slot(context, 50));
        clear_rtv(context, active_rtv, &clear_color);
        if prim_count > 0 && swapchain.get_instance_srv() != 0 {
            let vp: D3d11Viewport = D3d11Viewport {
                top_left_x: 0.0,
                top_left_y: 0.0,
                width: vw as f32,
                height: vh as f32,
                min_depth: 0.0,
                max_depth: 1.0,
            };
            let rs_set_vp: Win32D3d11RsSetViewportsVtableFn =
                transmute(win32_com_vtable_slot(context, 44));
            let rs_set_state: Win32D3d11RsSetRasterizerStateVtableFn =
                transmute(win32_com_vtable_slot(context, 43));
            let blend_factor: [f32; 4] = [0.0; 4];
            let om_set_blend: Win32D3d11OmSetBlendStateVtableFn =
                transmute(win32_com_vtable_slot(context, 35));
            let ia_set_topo: Win32D3d11IaSetPrimitiveTopologyVtableFn =
                transmute(win32_com_vtable_slot(context, 24));
            let vs_set_shader: Win32D3d11SetStageShaderVtableFn =
                transmute(win32_com_vtable_slot(context, 11));
            let ps_set_shader: Win32D3d11SetStageShaderVtableFn =
                transmute(win32_com_vtable_slot(context, 9));
            let vs_set_cb: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 7));
            let vs_set_srvs: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 25));
            let ps_set_srvs: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 8));
            let ps_set_samplers: Win32D3d11SetStageBindingsVtableFn =
                transmute(win32_com_vtable_slot(context, 10));
            let update_subresource: Win32D3d11UpdateSubresourceVtableFn =
                transmute(win32_com_vtable_slot(context, 48));
            let rs_set_scissor: Win32D3d11RsSetScissorRectsVtableFn =
                transmute(win32_com_vtable_slot(context, 45));
            let draw_instanced: Win32D3d11ContextDrawInstancedVtableFn =
                transmute(win32_com_vtable_slot(context, 21));
            let ui_vs: *mut c_void = swapchain.get_vertex_shader() as *mut c_void;
            let ui_ps: *mut c_void = swapchain.get_pixel_shader() as *mut c_void;
            let cb_ptr: *mut c_void = swapchain.get_constant_buffer() as *mut c_void;
            let inst_srv: *mut c_void = swapchain.get_instance_srv() as *mut c_void;
            let alpha_blend: *mut c_void = swapchain.get_blend_state() as *mut c_void;
            let opaque_blend: *mut c_void = swapchain.get_opaque_blend_state() as *mut c_void;
            let raster_state: *mut c_void = swapchain.get_rasterizer_state() as *mut c_void;
            let sampler_state: *mut c_void = swapchain.get_sampler_state() as *mut c_void;
            let glyph_r8_srv: *mut c_void = swapchain.get_glyph_r8_srv() as *mut c_void;
            let glyph_rgba8_srv: *mut c_void = swapchain.get_glyph_rgba8_srv() as *mut c_void;
            let image_srv: *mut c_void = swapchain.get_image_srv() as *mut c_void;
            let cbs: [*mut c_void; 1] = [cb_ptr];
            let vs_srvs: [*mut c_void; 1] = [inst_srv];
            let samplers: [*mut c_void; 1] = [sampler_state];
            let ps_srvs: [*mut c_void; 4] = [
                glyph_r8_srv,
                glyph_rgba8_srv,
                image_srv,
                active_ext_srv as *mut c_void,
            ];
            rs_set_vp(context, 1, &vp);
            rs_set_state(context, raster_state);
            om_set_blend(context, alpha_blend, &blend_factor, u32::MAX);
            ia_set_topo(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            vs_set_shader(context, ui_vs, null(), 0);
            ps_set_shader(context, ui_ps, null(), 0);
            vs_set_cb(context, 0, 1, cbs.as_ptr());
            vs_set_srvs(context, 0, 1, vs_srvs.as_ptr());
            ps_set_srvs(context, 1, 4, ps_srvs.as_ptr());
            ps_set_samplers(context, 0, 1, samplers.as_ptr());
            let Win32D3d11SwapChain {
                blur,
                scratch_prims,
                scratch_ranges,
                ..
            } = swapchain;
            for &(base, count, scissor_rect, scroll, has_blur) in scratch_ranges.iter() {
                if count == 0 || (base as usize) >= prim_count {
                    continue;
                }
                if scissor_rect.get_width() <= 0.0 || scissor_rect.get_height() <= 0.0 {
                    continue;
                }
                let sx: i32 = (scissor_rect.get_x().max(0.0).floor() as u32).min(vw) as i32;
                let sy: i32 = (scissor_rect.get_y().max(0.0).floor() as u32).min(vh) as i32;
                let sr: i32 = (scissor_rect.right().max(0.0).ceil() as u32).min(vw) as i32;
                let sb: i32 = (scissor_rect.bottom().max(0.0).ceil() as u32).min(vh) as i32;
                if sr <= sx || sb <= sy {
                    continue;
                }
                let draw_count: u32 = count.min((prim_count as u32).saturating_sub(base));
                let range_start: usize = base as usize;
                let range_end: usize = range_start.saturating_add(draw_count as usize);
                let mut did_blur: bool = false;
                if has_blur
                    && use_blur_rt
                    && let Some(blur_pipe) = blur.as_ref()
                    && let Some(blur_prim) = scratch_prims[range_start..range_end].iter().find(
                        |prim_item: &&GpuPrimitiveInstance| {
                            prim_item.prim_kind() == PrimKind::BackdropBlur
                        },
                    )
                {
                    win32_d3d11_run_blur_pass(
                        context,
                        blur_pipe,
                        blur_prim,
                        (opaque_blend, raster_state, sampler_state),
                        (vw, vh),
                    );
                    om_set_rt(context, 1, rtvs.as_ptr(), null_mut());
                    rs_set_vp(context, 1, &vp);
                    rs_set_state(context, raster_state);
                    om_set_blend(context, alpha_blend, &blend_factor, u32::MAX);
                    ia_set_topo(context, D3D11_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                    vs_set_shader(context, ui_vs, null(), 0);
                    ps_set_shader(context, ui_ps, null(), 0);
                    vs_set_cb(context, 0, 1, cbs.as_ptr());
                    vs_set_srvs(context, 0, 1, vs_srvs.as_ptr());
                    let blur_ps_srvs: [*mut c_void; 4] = [
                        glyph_r8_srv,
                        glyph_rgba8_srv,
                        image_srv,
                        blur_pipe.get_full_srv() as *mut c_void,
                    ];
                    ps_set_srvs(context, 1, 4, blur_ps_srvs.as_ptr());
                    ps_set_samplers(context, 0, 1, samplers.as_ptr());
                    did_blur = true;
                }
                let uniforms: D3d11LayerUniforms = D3d11LayerUniforms {
                    viewport_size: [vw as f32, vh as f32],
                    scroll_offset: scroll,
                };
                update_subresource(
                    context,
                    cb_ptr,
                    0,
                    null(),
                    (&uniforms as *const D3d11LayerUniforms).cast::<c_void>(),
                    0,
                    0,
                );
                let scissor: Win32Rect = Win32Rect {
                    left: sx,
                    top: sy,
                    right: sr,
                    bottom: sb,
                };
                rs_set_scissor(context, 1, &scissor);
                draw_instanced(context, 6, draw_count, 0, base);
                if did_blur {
                    let ext_srv_arr: [*mut c_void; 1] = [active_ext_srv as *mut c_void];
                    ps_set_srvs(context, 4, 1, ext_srv_arr.as_ptr());
                }
            }
            let null_t4: [*mut c_void; 1] = [null_mut()];
            ps_set_srvs(context, 4, 1, null_t4.as_ptr());
        }
        if use_blur_rt {
            let opaque_blend: *mut c_void = swapchain.get_opaque_blend_state() as *mut c_void;
            let raster_state: *mut c_void = swapchain.get_rasterizer_state() as *mut c_void;
            let sampler_state: *mut c_void = swapchain.get_sampler_state() as *mut c_void;
            let Win32D3d11SwapChain { blur, .. } = swapchain;
            if let Some(blur_pipe) = blur.as_ref() {
                win32_d3d11_copy_blur_scene_to_backbuffer(
                    context,
                    blur_pipe,
                    backbuffer_rtv,
                    (opaque_blend, raster_state, sampler_state),
                    (vw, vh),
                );
            }
        }
        let present_fn: Win32DxgiSwapChainPresentVtableFn = transmute(win32_com_vtable_slot(sc, 8));
        let pres_hr: i32 = match swapchain.get_present_mode() {
            PresentMode::VSync => present_fn(sc, 1, 0),
            PresentMode::Mailbox => {
                let first: i32 = present_fn(sc, 0, 0);
                if first < 0 {
                    present_fn(sc, 1, 0)
                } else {
                    first
                }
            }
            PresentMode::Immediate => {
                let pflags: u32 = swapchain.get_present_flags();
                let mut hr: i32 = present_fn(sc, 0, pflags);
                if hr < 0 && pflags != 0 {
                    hr = present_fn(sc, 0, 0);
                }
                if hr < 0 {
                    hr = present_fn(sc, 1, 0);
                }
                hr
            }
        };
        if pres_hr < 0 {
            return Err(win32_d3d11_hr_error(pres_hr));
        }
        if swapchain.get_present_mode() == PresentMode::Immediate {
            return Ok((0, 0, range_count.max(1), prim_count));
        }
        let mut stats: DxgiFrameStatistics = DxgiFrameStatistics::default();
        let get_stats: Win32DxgiGetFrameStatisticsVtableFn =
            transmute(win32_com_vtable_slot(sc, 16));
        if get_stats(sc, &mut stats) >= 0 {
            Ok((
                stats.sync_qpc_time.max(0) as u64,
                stats.present_count,
                range_count.max(1),
                prim_count,
            ))
        } else {
            Ok((0, 0, range_count.max(1), prim_count))
        }
    }
}

/// Dequeues all pending Win32 messages via `PeekMessageW` without calling `DispatchMessageW` yet so modal resize loops execute without `&mut PlatformBackend` aliasing.
///
/// # Arguments
///
/// - `&mut Vec<NativeModalToken>` - Sink receiving dequeued Win32 message tokens.
pub(crate) fn win32_dequeue_modal_tokens(out_tokens: &mut Vec<NativeModalToken>) {
    let mut msg: Win32Msg = Win32Msg::default();
    // SAFETY: Standard non-blocking Win32 message dequeue.
    unsafe {
        while PeekMessageW(&mut msg, 0, 0, 0, PM_REMOVE) != 0 {
            out_tokens.push(NativeModalToken::Win32Message {
                hwnd: msg.hwnd,
                message: msg.message,
                w_param: msg.w_param,
                l_param: msg.l_param,
                time: msg.time,
                pt_x: msg.pt_x,
                pt_y: msg.pt_y,
            });
        }
    }
}

/// Dispatches dequeued Win32 messages via `TranslateMessage` and `DispatchMessageW` outside `&mut PlatformBackend` borrows.
///
/// # Arguments
///
/// - `&[NativeModalToken]` - Dequeued Win32 modal tokens produced by `win32_dequeue_modal_tokens`.
pub(crate) fn win32_dispatch_modal_tokens(tokens: &[NativeModalToken]) {
    for &token in tokens.iter() {
        if let NativeModalToken::Win32Message {
            hwnd,
            message,
            w_param,
            l_param,
            time,
            pt_x,
            pt_y,
        } = token
        {
            let msg: Win32Msg = Win32Msg {
                hwnd,
                message,
                w_param,
                l_param,
                time,
                pt_x,
                pt_y,
            };
            // SAFETY: Standard Win32 message translation and dispatch on the window-owning thread.
            unsafe {
                let _: i32 = TranslateMessage(&msg);
                let _: isize = DispatchMessageW(&msg);
            }
        }
    }
}

/// Drains events previously captured by `win32_wnd_proc` into `events` and synchronizes cached `WindowsWindowRecord` state.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, WindowsWindowRecord>` - Active Win32 windows map.
/// - `&mut Vec<WindowEvent>` - Event sink receiving translated window events.
pub(crate) fn win32_drain_queued_events(
    windows: &mut HashMap<WindowId, WindowsWindowRecord>,
    events: &mut Vec<WindowEvent>,
) {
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
                let mut released_lock: bool = false;
                if let Some(rec) = windows.get_mut(&wid) {
                    rec.get_mut_state().set_focused(focused);
                    if !focused && rec.get_pointer_locked() {
                        rec.set_pointer_locked(false);
                        win32_set_pointer_lock(rec.get_hwnd(), false);
                        released_lock = true;
                    }
                }
                if released_lock {
                    events.push(WindowEvent::PointerLockChanged(wid, false));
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
                if !windows
                    .get(&wid)
                    .is_some_and(|rec: &WindowsWindowRecord| rec.get_pointer_locked())
                {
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
            }
            Win32EventPayload::RawPointerDelta(dx, dy, mods) => {
                if let Some(rec) = windows.get(&wid)
                    && rec.get_pointer_locked()
                {
                    let center: Point = Point::new(
                        rec.get_state().get_logical_width() * 0.5,
                        rec.get_state().get_logical_height() * 0.5,
                    );
                    let mut point_coords: PointerEvent = PointerEvent::new(
                        1,
                        PointerDevice::Mouse,
                        center,
                        PointerButton::Primary,
                        0.0,
                        mods,
                    );
                    point_coords
                        .set_raw_delta(Some(Point::new((dx as f32) / scale, (dy as f32) / scale)));
                    events.push(WindowEvent::PointerMove(wid, point_coords));
                }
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
            Win32EventPayload::ImeEnabled => {
                events.push(WindowEvent::Ime(wid, ImeEvent::Enabled));
            }
            Win32EventPayload::ImePreedit(text, cursor) => {
                events.push(WindowEvent::Ime(wid, ImeEvent::Preedit(text, cursor)));
            }
            Win32EventPayload::ImeCommit(text) => {
                events.push(WindowEvent::Ime(wid, ImeEvent::Commit(text)));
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
                let next_theme: ThemeMode = win32_system_theme();
                if let Some(rec) = windows.get_mut(&wid) {
                    rec.get_mut_state().set_system_theme(next_theme);
                }
                events.push(WindowEvent::ThemeChanged(wid, next_theme));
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
            Win32EventPayload::FileDropped(paths, px, py) => {
                let pos: Point = Point::new((px as f32) / scale, (py as f32) / scale);
                events.push(WindowEvent::FileDrop(
                    wid,
                    FileDropEvent::Dropped(paths, pos),
                ));
            }
            Win32EventPayload::Destroyed => {
                if let Some(rec) = windows.get_mut(&wid) {
                    rec.set_hwnd(0);
                }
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

/// Toggles Win32 window maximization (`SW_MAXIMIZE` / `SW_RESTORE`) without entering borderless fullscreen.
///
/// # Arguments
///
/// - `usize` - `HWND`.
pub(crate) fn win32_toggle_maximize(hwnd: usize) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Valid Win32 `IsZoomed` and `ShowWindow` calls.
    unsafe {
        let cmd: i32 = if IsZoomed(hwnd as isize) != 0 {
            SW_RESTORE
        } else {
            SW_MAXIMIZE
        };
        let _: i32 = ShowWindow(hwnd as isize, cmd);
    }
}

/// Converts an sRGB `Color` into a Win32 GDI/DWM `COLORREF` (`0x00BBGGRR`).
///
/// # Arguments
///
/// - `Color` - Source sRGB color.
///
/// # Returns
///
/// - `u32` - Win32 `COLORREF` packed as `0x00BBGGRR`.
#[must_use]
pub(crate) fn win32_color_to_colorref(color: Color) -> u32 {
    (u32::from(color.get_blue()) << 16)
        | (u32::from(color.get_green()) << 8)
        | u32::from(color.get_red())
}

/// Evaluates whether `color` has dark perceived luminance for Win32 immersive dark title bar selection.
///
/// # Arguments
///
/// - `Color` - Source sRGB color.
///
/// # Returns
///
/// - `bool` - `true` when perceived luminance is below the dark threshold.
#[must_use]
pub(crate) fn win32_color_is_dark(color: Color) -> bool {
    let luminance: u32 = u32::from(color.get_red()) * 299
        + u32::from(color.get_green()) * 587
        + u32::from(color.get_blue()) * 114;
    luminance < 128_000
}

/// Resolves the initial Win32 cold-start window background color from `config` and detected `system_theme`.
///
/// # Arguments
///
/// - `&WindowConfig` - Declarative window creation configuration.
/// - `ThemeMode` - Detected host Windows appearance mode.
///
/// # Returns
///
/// - `Color` - Opaque initial dark or light backing color eliminating white cold-start flashes.
#[must_use]
pub(crate) fn win32_initial_window_bg_color(
    config: &WindowConfig,
    system_theme: ThemeMode,
) -> Color {
    let is_dark: bool = match config.preferred_theme_value() {
        Some(ThemeMode::Dark) => true,
        Some(ThemeMode::Light) => false,
        None => system_theme == ThemeMode::Dark,
    };
    if is_dark {
        WIN32_INIT_BG_DARK
    } else {
        WIN32_INIT_BG_LIGHT
    }
}

/// Applies `color` to a Win32 window's DWM dark mode, Windows 11 caption color, and cached `WM_ERASEBKGND` solid brush.
///
/// # Arguments
///
/// - `isize` - Target Win32 `HWND`.
/// - `Color` - Effective opaque theme or root background color.
pub(crate) fn win32_apply_window_background_color(hwnd: isize, color: Color) {
    if hwnd == 0 {
        return;
    }
    let colorref: u32 = win32_color_to_colorref(color);
    let dark_flag: i32 = i32::from(win32_color_is_dark(color));
    let dwm_addr: usize = *WIN32_DWM_SET_ATTR_FN.get_or_init(|| -> usize {
        // SAFETY: Dynamically loads `dwmapi.dll` and resolves `DwmSetWindowAttribute` once per process.
        unsafe {
            let dwm_mod: *mut c_void = LoadLibraryA(WIN32_LIB_DWMAPI.as_ptr());
            if !dwm_mod.is_null() {
                GetProcAddress(dwm_mod, WIN32_SYM_DWM_SET_WINDOW_ATTRIBUTE.as_ptr()) as usize
            } else {
                0
            }
        }
    });
    if dwm_addr != 0 {
        // SAFETY: Resolved `dwmapi.dll!DwmSetWindowAttribute` matches `extern "system" fn(isize, u32, *const c_void, u32) -> i32`.
        unsafe {
            let set_attr: unsafe extern "system" fn(isize, u32, *const c_void, u32) -> i32 =
                transmute(dwm_addr as *const c_void);
            let hr_modern: i32 = set_attr(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark_flag as *const i32).cast::<c_void>(),
                size_of::<i32>() as u32,
            );
            if hr_modern < 0 {
                let _: i32 = set_attr(
                    hwnd,
                    DWMWA_USE_IMMERSIVE_DARK_MODE_LEGACY,
                    (&dark_flag as *const i32).cast::<c_void>(),
                    size_of::<i32>() as u32,
                );
            }
            let _: i32 = set_attr(
                hwnd,
                DWMWA_CAPTION_COLOR,
                (&colorref as *const u32).cast::<c_void>(),
                size_of::<u32>() as u32,
            );
        }
    }
    let already_cached: bool =
        WIN32_WINDOW_BG_BRUSHES.with(|cell: &RefCell<HashMap<isize, (u32, isize)>>| -> bool {
            cell.try_borrow()
                .ok()
                .and_then(|map: Ref<'_, HashMap<isize, (u32, isize)>>| map.get(&hwnd).copied())
                .is_some_and(|(cached_ref, hbrush): (u32, isize)| {
                    cached_ref == colorref && hbrush != 0
                })
        });
    if already_cached {
        return;
    }
    // SAFETY: Allocates a solid GDI brush owned by `WIN32_WINDOW_BG_BRUSHES` until replaced or released on destroy.
    let new_brush: isize = unsafe { CreateSolidBrush(colorref) };
    if new_brush == 0 {
        return;
    }
    let prev_brush: isize =
        WIN32_WINDOW_BG_BRUSHES.with(|cell: &RefCell<HashMap<isize, (u32, isize)>>| -> isize {
            if let Ok(mut map) = cell.try_borrow_mut() {
                map.insert(hwnd, (colorref, new_brush))
                    .map(|entry: (u32, isize)| entry.1)
                    .unwrap_or(0)
            } else {
                new_brush
            }
        });
    if prev_brush != 0 {
        // SAFETY: Releases the superseded or unstored owned GDI solid brush handle.
        unsafe {
            let _: i32 = DeleteObject(prev_brush as *mut c_void);
        }
    }
}

/// Releases and deletes the cached `WM_ERASEBKGND` GDI solid brush associated with `hwnd`, if any.
///
/// # Arguments
///
/// - `isize` - Win32 `HWND` being destroyed.
pub(crate) fn win32_release_window_background_brush(hwnd: isize) {
    if hwnd == 0 {
        return;
    }
    let removed_brush: isize =
        WIN32_WINDOW_BG_BRUSHES.with(|cell: &RefCell<HashMap<isize, (u32, isize)>>| -> isize {
            if let Ok(mut map) = cell.try_borrow_mut() {
                map.remove(&hwnd)
                    .map(|entry: (u32, isize)| entry.1)
                    .unwrap_or(0)
            } else {
                0
            }
        });
    if removed_brush != 0 {
        // SAFETY: Releases the owned GDI solid brush previously created by `CreateSolidBrush`.
        unsafe {
            let _: i32 = DeleteObject(removed_brush as *mut c_void);
        }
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
    win32_release_window_background_brush(hwnd as isize);
    // SAFETY: Valid Win32 `DestroyWindow` call.
    unsafe {
        let _: i32 = DestroyWindow(hwnd as isize);
    }
}

/// Queries the active Windows light/dark application appearance via `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`.
///
/// # Returns
///
/// - `ThemeMode` - Detected Windows appearance mode (`ThemeMode::Dark` when `AppsUseLightTheme == 0`).
#[must_use]
pub(crate) fn win32_system_theme() -> ThemeMode {
    let subkey_utf16: Vec<u16> = WIN32_THEME_PERSONALIZE_SUBKEY
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let value_utf16: Vec<u16> = WIN32_THEME_APPS_USE_LIGHT_VALUE
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut dword_val: u32 = 1;
    let mut byte_len: u32 = size_of::<u32>() as u32;
    // SAFETY: Null-terminated UTF-16 registry strings and stack-allocated `u32` output buffer with matching byte length.
    let status: i32 = unsafe {
        RegGetValueW(
            WIN32_THEME_HKEY_CURRENT_USER,
            subkey_utf16.as_ptr(),
            value_utf16.as_ptr(),
            WIN32_THEME_RRF_RT_REG_DWORD,
            null_mut(),
            (&mut dword_val as *mut u32).cast::<c_void>(),
            &mut byte_len,
        )
    };
    let parsed_dword: Option<u32> = if status == 0 && byte_len == size_of::<u32>() as u32 {
        Some(dword_val)
    } else {
        None
    };
    parse_windows_light_theme_registry(parsed_dword)
}

/// Queries live Windows accessibility preferences (`SPI_GETCLIENTAREAANIMATION`, `SPI_GETSCREENREADER`, High Contrast registry flag).
///
/// # Returns
///
/// - `A11yPreferences` - Active Windows accessibility preferences snapshot.
#[must_use]
pub(crate) fn win32_query_a11y_preferences() -> A11yPreferences {
    let mut anim_enabled: i32 = 1;
    // SAFETY: Stack-allocated `i32` output pointer matches `SPI_GETCLIENTAREAANIMATION` BOOL contract.
    let anim_ok: i32 = unsafe {
        SystemParametersInfoW(
            WIN32_SPI_GETCLIENTAREAANIMATION,
            0,
            (&mut anim_enabled as *mut i32).cast::<c_void>(),
            0,
        )
    };
    let reduced_motion: bool = anim_ok != 0 && anim_enabled == 0;
    let mut reader_active: i32 = 0;
    // SAFETY: Stack-allocated `i32` output pointer matches `SPI_GETSCREENREADER` BOOL contract.
    let reader_ok: i32 = unsafe {
        SystemParametersInfoW(
            WIN32_SPI_GETSCREENREADER,
            0,
            (&mut reader_active as *mut i32).cast::<c_void>(),
            0,
        )
    };
    let screen_reader: bool = reader_ok != 0 && reader_active != 0;
    let subkey_utf16: Vec<u16> = WIN32_A11Y_HIGH_CONTRAST_SUBKEY
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let value_utf16: Vec<u16> = WIN32_A11Y_HIGH_CONTRAST_FLAGS
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let mut flags_buf: [u16; 16] = [0u16; 16];
    let mut byte_len: u32 = (flags_buf.len() * size_of::<u16>()) as u32;
    // SAFETY: Null-terminated UTF-16 registry names and stack buffer with matching byte length.
    let status: i32 = unsafe {
        RegGetValueW(
            WIN32_THEME_HKEY_CURRENT_USER,
            subkey_utf16.as_ptr(),
            value_utf16.as_ptr(),
            0x0000_0002,
            null_mut(),
            flags_buf.as_mut_ptr().cast::<c_void>(),
            &mut byte_len,
        )
    };
    let high_contrast: bool = if status == 0 && byte_len >= 2 {
        let len_u16: usize = ((byte_len as usize) / 2)
            .saturating_sub(1)
            .min(flags_buf.len());
        let text: String = String::from_utf16_lossy(&flags_buf[..len_u16]);
        text.trim()
            .parse::<u32>()
            .map(|bits: u32| (bits & 1) != 0)
            .unwrap_or(false)
    } else {
        false
    };
    A11yPreferences::new(
        reduced_motion,
        high_contrast,
        screen_reader,
        A11Y_FONT_SCALE_DEFAULT,
    )
    .sanitized()
}

/// Emits a Win32 UIA/MSAA `NotifyWinEvent` notification for `hwnd`.
///
/// # Arguments
///
/// - `usize` - Target window `HWND` pointer value.
/// - `u32` - Win32 `EVENT_OBJECT_*` identifier.
pub(crate) fn win32_notify_a11y_event(hwnd: usize, event_id: u32) {
    if hwnd == 0 {
        return;
    }
    // SAFETY: Valid `HWND` and standard `OBJID_CLIENT` notification values for `NotifyWinEvent`.
    unsafe {
        NotifyWinEvent(event_id, hwnd as isize, WIN32_OBJID_CLIENT, 0);
    }
}
