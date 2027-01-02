#[cfg(target_os = "android")]
mod android;
mod audio;
mod backend;
mod harmony;
mod headless;
mod info;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod miniapp;
mod quickapp;
mod terminal;
pub mod viewport;
mod wearable;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod web;
mod web_runtime;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(any(test, target_os = "linux"))]
mod xdnd;

#[cfg(target_os = "android")]
pub use android::*;
#[cfg(target_os = "ios")]
pub use ios::*;
#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(target_os = "macos")]
pub use macos::*;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub use web::*;
#[cfg(target_os = "windows")]
pub use windows::*;
pub use {
    audio::*, backend::*, harmony::*, headless::*, info::*, miniapp::*, quickapp::*, terminal::*,
    viewport::*, wearable::*, web_runtime::*,
};

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) use backend::pack_bgra_subrect;
#[cfg(all(test, target_os = "linux"))]
pub(crate) use linux::{
    LINUX_ACTIVE_WAKE_WRITE_FD, LINUX_INIT_BG_DARK, LINUX_INIT_BG_LIGHT, LinuxEglGlesSurface,
    LinuxEglGlesSyms, LinuxX11Syms, X11_CLIENT_MESSAGE, X11_DESTROY_NOTIFY, X11_SELECTION_NOTIFY,
    X11ClientMessageEvent, X11EventRaw, X11KeyOrButtonEvent, X11SelectionEvent,
    linux_drain_wayland_xdg_events, linux_egl_create_surface, linux_egl_failure_error,
    linux_egl_gles_syms, linux_egl_sync_surface_size, linux_initial_window_bg_color,
    linux_wake_active_event_loop, linux_wayland_destroy_xdg_proxies, linux_wayland_set_title,
    linux_wayland_surface_ready, linux_wayland_syms_usable, linux_x11_color_to_pixel,
    linux_x11_cursor_shape, linux_x11_flush_if_present, linux_x11_init_xdnd,
    linux_x11_nonfatal_error_handler, linux_x11_process_raw_event_with_syms,
    linux_x11_raise_window_with_syms, linux_x11_read_property_bytes, linux_x11_set_cursor,
    linux_x11_set_cursor_with_syms, linux_x11_set_window_background,
    linux_x11_set_window_background_with_syms, linux_x11_syms, linux_xdg_surface_configure,
    linux_xdg_toplevel_close, linux_xdg_toplevel_configure, linux_xdg_wm_base_ping,
};
#[cfg(all(test, target_os = "macos"))]
pub(crate) use macos::{
    CgPoint, CgSize, MACOS_IME_STATE, MACOS_PASTEBOARD_TYPE_FILE_URL,
    MACOS_PASTEBOARD_TYPE_FILENAMES, NS_DRAG_OPERATION_COPY, NS_DRAG_OPERATION_NONE,
    OBJC_CLS_NS_ARRAY, OBJC_CLS_NS_OBJECT, OBJC_CLS_NS_PASTEBOARD, OBJC_SEL_ALLOC,
    OBJC_SEL_ARRAY_WITH_OBJECT, OBJC_SEL_CLEAR_CONTENTS, OBJC_SEL_COLUMN_RESIZE_CURSOR,
    OBJC_SEL_DRAGGING_ENTERED, OBJC_SEL_DRAGGING_EXITED, OBJC_SEL_DRAGGING_LOCATION,
    OBJC_SEL_DRAGGING_PASTEBOARD, OBJC_SEL_DRAGGING_UPDATED, OBJC_SEL_INIT,
    OBJC_SEL_PERFORM_DRAG_OPERATION, OBJC_SEL_PREPARE_FOR_DRAG_OPERATION, OBJC_SEL_RELEASE,
    OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR, OBJC_SEL_SET_FRAME_SIZE, OBJC_SEL_SET_STRING_FOR_TYPE,
    OBJC_SEL_WANTS_PERIODIC_DRAGGING_UPDATES, class_addMethod, macos_cursor_selectors,
    macos_decode_cursor, macos_delegate_window_should_close, macos_delegate_window_will_close,
    macos_display_refresh_rate_hz, macos_drag_logical_point, macos_drain_pending_close_windows,
    macos_drain_pending_file_drops, macos_drain_pending_ime_events, macos_encode_cursor,
    macos_extract_drag_file_paths, macos_ime_view_class, macos_low_power_mode, macos_ns_string,
    macos_query_a11y_preferences, macos_record_pending_close_window,
    macos_record_pending_file_drop, macos_register_view_for_file_drop, macos_system_theme,
    macos_view_dragging_entered, macos_view_dragging_exited, macos_view_dragging_updated,
    macos_view_perform_drag_operation, macos_view_prepare_for_drag_operation,
    macos_view_wants_periodic_dragging_updates, macos_window_refresh_rate_hz,
    objc_allocateClassPair, objc_class, objc_registerClassPair, objc_responds_to, objc_sel,
    objc_send_bool2, objc_send_isize0, objc_send_ptr_usize, objc_send_ptr0, objc_send_ptr1,
    objc_send_void_size,
};
#[cfg(all(test, target_os = "windows"))]
pub(crate) use windows::{
    WIN32_IDC_ARROW, WIN32_IDC_SIZENS, WIN32_IDC_SIZEWE, WIN32_INIT_BG_DARK, WIN32_INIT_BG_LIGHT,
    win32_apply_window_background_color, win32_color_is_dark, win32_color_to_colorref,
    win32_cursor_resource_id, win32_dpi_for_window, win32_initial_window_bg_color,
    win32_release_window_background_brush,
};
#[cfg(any(test, target_os = "linux"))]
pub(crate) use xdnd::*;

use super::*;
