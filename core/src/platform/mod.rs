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
#[cfg(target_os = "windows")]
mod windows;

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
    viewport::*, wearable::*,
};

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) use backend::pack_bgra_subrect;
#[cfg(all(test, target_os = "linux"))]
pub(crate) use linux::{
    LINUX_ACTIVE_WAKE_WRITE_FD, LINUX_INIT_BG_DARK, LINUX_INIT_BG_LIGHT, LinuxEglGlesSurface,
    LinuxEglGlesSyms, LinuxX11Syms, linux_drain_wayland_xdg_events, linux_egl_create_surface,
    linux_egl_failure_error, linux_egl_gles_syms, linux_egl_sync_surface_size,
    linux_initial_window_bg_color, linux_wake_active_event_loop, linux_wayland_destroy_xdg_proxies,
    linux_wayland_set_title, linux_wayland_surface_ready, linux_wayland_syms_usable,
    linux_x11_color_to_pixel, linux_x11_cursor_shape, linux_x11_nonfatal_error_handler,
    linux_x11_raise_window_with_syms, linux_x11_set_cursor, linux_x11_set_cursor_with_syms,
    linux_x11_set_window_background, linux_x11_set_window_background_with_syms, linux_x11_syms,
    linux_xdg_surface_configure, linux_xdg_toplevel_close, linux_xdg_toplevel_configure,
    linux_xdg_wm_base_ping,
};
#[cfg(all(test, target_os = "macos"))]
pub(crate) use macos::{
    MACOS_IME_STATE, OBJC_SEL_COLUMN_RESIZE_CURSOR, OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR,
    macos_cursor_selectors, macos_decode_cursor, macos_delegate_window_should_close,
    macos_delegate_window_will_close, macos_display_refresh_rate_hz,
    macos_drain_pending_close_windows, macos_drain_pending_ime_events, macos_encode_cursor,
    macos_low_power_mode, macos_query_a11y_preferences, macos_record_pending_close_window,
    macos_system_theme, macos_window_refresh_rate_hz, objc_responds_to,
};
#[cfg(all(test, target_os = "windows"))]
pub(crate) use windows::{
    WIN32_IDC_ARROW, WIN32_IDC_SIZENS, WIN32_IDC_SIZEWE, WIN32_INIT_BG_DARK, WIN32_INIT_BG_LIGHT,
    win32_apply_window_background_color, win32_color_is_dark, win32_color_to_colorref,
    win32_cursor_resource_id, win32_dpi_for_window, win32_initial_window_bg_color,
    win32_release_window_background_brush,
};

use super::*;
