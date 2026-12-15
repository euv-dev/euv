#[cfg(target_os = "android")]
mod android;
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
#[cfg(target_arch = "wasm32")]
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
#[cfg(target_arch = "wasm32")]
pub use web::*;
#[cfg(target_os = "windows")]
pub use windows::*;
pub use {
    backend::*, harmony::*, headless::*, info::*, miniapp::*, quickapp::*, terminal::*,
    viewport::*, wearable::*,
};

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) use backend::pack_bgra_subrect;
#[cfg(all(test, target_os = "linux"))]
pub(crate) use linux::{
    LinuxEglGlesSurface, LinuxEglGlesSyms, linux_drain_wayland_xdg_events,
    linux_egl_create_surface, linux_egl_failure_error, linux_egl_gles_syms,
    linux_egl_sync_surface_size, linux_wayland_destroy_xdg_proxies, linux_wayland_set_title,
    linux_x11_nonfatal_error_handler, linux_x11_syms, linux_xdg_surface_configure,
    linux_xdg_toplevel_close, linux_xdg_toplevel_configure, linux_xdg_wm_base_ping,
};
#[cfg(all(test, target_os = "macos"))]
pub(crate) use macos::{MACOS_IME_STATE, macos_drain_pending_ime_events};

use super::*;
