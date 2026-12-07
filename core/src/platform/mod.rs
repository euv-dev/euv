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
#[cfg(any(target_os = "android", target_os = "linux", target_arch = "wasm32"))]
pub(crate) use backend::{
    GLSL_ES3_SCENE_3D_MESH_FRAG, GLSL_ES3_SCENE_3D_MESH_VERT, GLSL_ES3_SCENE_3D_SKY_FRAG,
    GLSL_ES3_SCENE_BOAT_FRAG, GLSL_ES3_SCENE_BOAT_VERT, GLSL_ES3_SCENE_FULLSCREEN_VERT,
    GLSL_ES3_SCENE_OCEAN_FRAG,
};
#[cfg(all(test, target_os = "linux"))]
pub(crate) use linux::{
    linux_drain_wayland_xdg_events, linux_wayland_destroy_xdg_proxies, linux_wayland_set_title,
    linux_xdg_surface_configure, linux_xdg_toplevel_close, linux_xdg_toplevel_configure,
    linux_xdg_wm_base_ping,
};

use super::*;
