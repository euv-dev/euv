#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

RENDER_MODE_ARG="${EUV_IOS_RENDER_MODE:-hardware}"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --render-mode)
      RENDER_MODE_ARG="${2:-hardware}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

case "${RENDER_MODE_ARG}" in
  hybrid)
    HOST_RENDER_MODE_EXPR="RenderMode::Hybrid"
    ;;
  auto)
    HOST_RENDER_MODE_EXPR="RenderMode::Auto"
    ;;
  software|cpu)
    HOST_RENDER_MODE_EXPR="RenderMode::Software"
    ;;
  *)
    HOST_RENDER_MODE_EXPR="RenderMode::Hardware"
    ;;
esac

SIM_UDID=""
if [ "${EUV_IOS_SKIP_LAUNCH:-0}" != "1" ]; then
  SIM_UDID="${EUV_IOS_SIM_UDID:-$(xcrun simctl list devices booted | grep -oE '[0-9A-F-]{36}' | head -n 1 || true)}"
  if [ -z "${SIM_UDID}" ]; then
    SIM_UDID="$(xcrun simctl list devices available | grep 'iPhone' | grep -oE '[0-9A-F-]{36}' | head -n 1)"
  fi
fi
BUILD_DIR="${REPO_ROOT}/target/mobile-hosts/ios-host"
APP_BUNDLE="${REPO_ROOT}/dist/ios/EuvShowcase.app"
SDK_PATH="$(xcrun --sdk iphonesimulator --show-sdk-path)"
CLANG="$(xcrun --sdk iphonesimulator --find clang)"

mkdir -p "${BUILD_DIR}/src"
cat > "${BUILD_DIR}/src/host_config.rs" <<EOF
use euv::RenderMode;

pub const HOST_RENDER_MODE: RenderMode = ${HOST_RENDER_MODE_EXPR};
EOF
cat > "${BUILD_DIR}/Cargo.toml" <<EOF
[workspace]

[package]
name = "euv-ios-host"
version = "0.49.3"
edition = "2024"

[lib]
crate-type = ["staticlib"]

[dependencies]
euv = { path = "${REPO_ROOT}" }
euv-example = { path = "${REPO_ROOT}/example" }

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
panic = "abort"
EOF

cat > "${BUILD_DIR}/src/lib.rs" <<'EOF'
mod host_config;

use std::ffi::{CStr, CString, c_char};
use euv::{
    AdaptiveUploadPlan, App, DamageRegion, DeviceMotionSample, DirectGpuBatchRange,
    DirectGpuFrameBatch, GpuPrimitiveInstance, ImeEvent, IosPresentTelemetry, KeyCode, KeyEvent,
    MAX_REFRESH_RATE_HZ, MIN_REFRESH_RATE_HZ, MSL_UI_SHADER, MemoryPressure,
    MobileFailoverAction, MobileFailoverController, MobilePresentPath, MobileSurfaceFault,
    MobileUploadStrategy, Modifiers, NativeSystemFont, NetworkStatus, PixelDirtyRect, PlatformKind,
    PointerEvent, RenderMode, SafeAreaInsets, SystemEvent, ThemeMode, WindowEvent, WindowId,
    compile_display_list_direct_gpu_batch, damage_region_to_pixel_dirty_rects,
    ios_is_simulator_target, register_native_action_bridge, reset_reactive_runtime,
    select_adaptive_upload_plan,
};
use euv_example::{ShowcaseState, create_showcase_app_for_platform};

unsafe extern "C" {
    fn euv_ios_invoke_native_action(
        kind: *const c_char,
        arg1: *const c_char,
        arg2: *const c_char,
    ) -> i32;
}

fn ios_native_action_bridge(kind: &str, arg1: &str, arg2: &str) -> bool {
    let Ok(c_kind) = CString::new(kind) else {
        return false;
    };
    let Ok(c_a1) = CString::new(arg1) else {
        return false;
    };
    let Ok(c_a2) = CString::new(arg2) else {
        return false;
    };
    unsafe { euv_ios_invoke_native_action(c_kind.as_ptr(), c_a1.as_ptr(), c_a2.as_ptr()) != 0 }
}

#[repr(C)]
pub struct EuvIosDirectFrameDesc {
    pub viewport_w: u32,
    pub viewport_h: u32,
    pub clear_rgba: [f32; 4],
    pub primitives_ptr: *const GpuPrimitiveInstance,
    pub primitives_len: usize,
    pub ranges_ptr: *const DirectGpuBatchRange,
    pub ranges_len: usize,
    pub glyph_r8_ptr: *const u8,
    pub glyph_r8_w: u32,
    pub glyph_r8_h: u32,
    pub glyph_r8_rev: u64,
    pub image_rgba8_ptr: *const u8,
    pub image_rgba8_w: u32,
    pub image_rgba8_h: u32,
    pub upload_bytes: u64,
}

pub struct EuvIosHandle {
    app: App,
    _state: ShowcaseState,
    wid: WindowId,
    width: u32,
    height: u32,
    direct_batch: DirectGpuFrameBatch,
    upload_plan: AdaptiveUploadPlan,
    uploaded_glyph_revision: u64,
    present_telemetry: IosPresentTelemetry,
    failover: MobileFailoverController,
    msl_ui_shader_cstr: CString,
}

#[unsafe(no_mangle)]
pub extern "C" fn euv_ios_create(
    phys_width: u32,
    phys_height: u32,
    scale: f32,
    is_ipad: i32,
    refresh_hz: f32,
    safe_top: f32,
    safe_right: f32,
    safe_bottom: f32,
    safe_left: f32,
) -> *mut EuvIosHandle {
    register_native_action_bridge(ios_native_action_bridge);
    reset_reactive_runtime();
    let platform: PlatformKind = if is_ipad != 0 {
        PlatformKind::IpadOs
    } else {
        PlatformKind::Ios
    };
    let Ok((mut app, state)) =
        create_showcase_app_for_platform(platform, host_config::HOST_RENDER_MODE)
    else {
        return std::ptr::null_mut();
    };
    app.get_mut_renderer()
        .get_mut_software()
        .set_font_provider(NativeSystemFont::system());
    let hz: f32 = refresh_hz.clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ);
    app.update_display_refresh_rate_hz(hz);
    let wid: WindowId = app.get_window_state().get_id();
    let pw: u32 = phys_width.max(200);
    let ph: u32 = phys_height.max(200);
    let s: f32 = scale.clamp(1.0, 4.5);
    app.set_exact_physical_viewport(pw, ph, s);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(
            safe_top.max(0.0),
            safe_right.max(0.0),
            safe_bottom.max(0.0),
            safe_left.max(0.0),
        ),
    ));
    let preferred_path: MobilePresentPath = if host_config::HOST_RENDER_MODE == RenderMode::Software {
        MobilePresentPath::Software
    } else {
        MobilePresentPath::GpuDirect
    };
    let is_sim: bool = ios_is_simulator_target();
    let msl_ui_shader_cstr: CString =
        CString::new(MSL_UI_SHADER).unwrap_or_else(|_| CString::new("").unwrap());
    let handle = Box::new(EuvIosHandle {
        app,
        _state: state,
        wid,
        width: 0,
        height: 0,
        direct_batch: DirectGpuFrameBatch::default(),
        upload_plan: AdaptiveUploadPlan::default(),
        uploaded_glyph_revision: 0,
        present_telemetry: IosPresentTelemetry::for_host(preferred_path, hz, is_sim),
        failover: MobileFailoverController::for_preferred(
            preferred_path,
            preferred_path == MobilePresentPath::GpuDirect,
            preferred_path != MobilePresentPath::Software,
        ),
        msl_ui_shader_cstr,
    });
    Box::into_raw(handle)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_destroy(handle: *mut EuvIosHandle) {
    if handle.is_null() {
        return;
    }
    let boxed: Box<EuvIosHandle> = unsafe { Box::from_raw(handle) };
    drop(boxed);
    reset_reactive_runtime();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_is_running(handle: *mut EuvIosHandle) -> i32 {
    if handle.is_null() {
        return 0;
    }
    let h: &EuvIosHandle = unsafe { &*handle };
    if h.app.get_running() { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_update_refresh_rate(handle: *mut EuvIosHandle, refresh_hz: f32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app
        .update_display_refresh_rate_hz(refresh_hz.clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_ime_disabled(handle: *mut EuvIosHandle) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app
        .dispatch_window_event(WindowEvent::Ime(h.wid, ImeEvent::Disabled));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_system_lifecycle(handle: *mut EuvIosHandle, tag: i32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let ev: SystemEvent = match tag {
        1 => SystemEvent::Appear,
        2 => SystemEvent::Disappear,
        3 => SystemEvent::Foreground,
        4 => SystemEvent::Inactive,
        5 => SystemEvent::Background,
        6 => SystemEvent::Terminate,
        _ => return,
    };
    h.app.dispatch_system_event(ev);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_focus(handle: *mut EuvIosHandle, focused: i32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app
        .dispatch_system_event(SystemEvent::FocusChanged(focused != 0));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_keyboard(handle: *mut EuvIosHandle, visible: i32, height: f32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app
        .dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
            visible: visible != 0,
            height: height.max(0.0),
        });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_theme(handle: *mut EuvIosHandle, is_dark: i32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let mode: ThemeMode = if is_dark != 0 {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    h.app.dispatch_system_event(SystemEvent::ThemeChanged(mode));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_memory_warning(handle: *mut EuvIosHandle) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app
        .dispatch_system_event(SystemEvent::MemoryWarning(MemoryPressure::Critical));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_low_power(handle: *mut EuvIosHandle, enabled: i32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app
        .dispatch_system_event(SystemEvent::LowPowerModeChanged(enabled != 0));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_locale(handle: *mut EuvIosHandle, locale: *const c_char) {
    if handle.is_null() || locale.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    if let Ok(s) = unsafe { CStr::from_ptr(locale) }.to_str()
        && !s.is_empty()
    {
        h.app
            .dispatch_system_event(SystemEvent::LocaleChanged(s.to_string()));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_deep_link(handle: *mut EuvIosHandle, uri: *const c_char) {
    if handle.is_null() || uri.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    if let Ok(s) = unsafe { CStr::from_ptr(uri) }.to_str()
        && !s.is_empty()
    {
        h.app
            .dispatch_system_event(SystemEvent::DeepLink(s.to_string()));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_clipboard_changed(handle: *mut EuvIosHandle) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app.dispatch_system_event(SystemEvent::ClipboardChanged);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_device_motion(
    handle: *mut EuvIosHandle,
    gx: f32,
    gy: f32,
    gz: f32,
    lx: f32,
    ly: f32,
    lz: f32,
    wx: f32,
    wy: f32,
    wz: f32,
    pitch: f32,
    roll: f32,
    yaw: f32,
    timestamp_ns: u64,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let sample: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [gx, gy, gz],
        [lx, ly, lz],
        [wx, wy, wz],
        [pitch, roll, yaw],
        timestamp_ns,
        true,
    );
    h.app
        .dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(sample)));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_network(handle: *mut EuvIosHandle, status_tag: i32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let status: NetworkStatus = match status_tag {
        0 => NetworkStatus::Offline,
        1 => NetworkStatus::Online,
        2 => NetworkStatus::Wifi,
        3 => NetworkStatus::Cellular,
        _ => NetworkStatus::Unknown,
    };
    h.app
        .dispatch_system_event(SystemEvent::NetworkStatusChanged(status));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_resize(
    handle: *mut EuvIosHandle,
    phys_width: u32,
    phys_height: u32,
    scale: f32,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let pw: u32 = phys_width.max(200);
    let ph: u32 = phys_height.max(200);
    let s: f32 = scale.clamp(1.0, 4.5);
    h.app.set_exact_physical_viewport(pw, ph, s);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_set_safe_area(
    handle: *mut EuvIosHandle,
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        h.wid,
        SafeAreaInsets::new(top.max(0.0), right.max(0.0), bottom.max(0.0), left.max(0.0)),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_touch_down(
    handle: *mut EuvIosHandle,
    pointer_id: u64,
    x: f32,
    y: f32,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app.dispatch_window_event(WindowEvent::PointerDown(
        h.wid,
        PointerEvent::touch(pointer_id.max(1), x, y),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_touch_move(
    handle: *mut EuvIosHandle,
    pointer_id: u64,
    x: f32,
    y: f32,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app.dispatch_window_event(WindowEvent::PointerMove(
        h.wid,
        PointerEvent::touch(pointer_id.max(1), x, y),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_touch_up(
    handle: *mut EuvIosHandle,
    pointer_id: u64,
    x: f32,
    y: f32,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app.dispatch_window_event(WindowEvent::PointerUp(
        h.wid,
        PointerEvent::touch(pointer_id.max(1), x, y),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_touch_cancel(handle: *mut EuvIosHandle, pointer_id: u64) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app
        .dispatch_window_event(WindowEvent::PointerCancel(h.wid, pointer_id));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_touch_sync(
    handle: *mut EuvIosHandle,
    ids: *const u64,
    count: usize,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let live: Vec<u64> = if ids.is_null() || count == 0 {
        Vec::new()
    } else {
        let slice: &[u64] = unsafe { std::slice::from_raw_parts(ids, count.min(32)) };
        slice.iter().map(|id: &u64| (*id).max(1)).collect()
    };
    h.app.reconcile_active_touch_ids(&live);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_text_input(handle: *mut EuvIosHandle, text: *const c_char) {
    if handle.is_null() || text.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    if let Ok(s) = unsafe { CStr::from_ptr(text) }.to_str()
        && !s.is_empty()
    {
        h.app
            .dispatch_window_event(WindowEvent::TextInput(h.wid, s.to_string()));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_key_down(handle: *mut EuvIosHandle, key_tag: i32) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let code: KeyCode = match key_tag {
        1 => KeyCode::Backspace,
        2 => KeyCode::Enter,
        3 => KeyCode::Tab,
        4 => KeyCode::Escape,
        _ => return,
    };
    h.app.dispatch_window_event(WindowEvent::KeyDown(
        h.wid,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_step(
    handle: *mut EuvIosHandle,
    dt: f32,
    out_ptr: *mut *const u8,
    out_w: *mut u32,
    out_h: *mut u32,
    out_dx: *mut u32,
    out_dy: *mut u32,
    out_dw: *mut u32,
    out_dh: *mut u32,
) -> i32 {
    if handle.is_null() {
        return 0;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let Ok(stats) = h
        .app
        .step_game_frame(dt.clamp(1.0 / MAX_REFRESH_RATE_HZ, 0.05))
    else {
        return 0;
    };
    let prev_w: u32 = h.width;
    let prev_h: u32 = h.height;
    let changed: bool = stats.get_pixels_shaded() > 0 || prev_w == 0;
    let mut dx: u32 = 0;
    let mut dy: u32 = 0;
    let mut dw: u32 = 0;
    let mut dh: u32 = 0;
    if let Some(fb) = h.app.get_renderer().framebuffer() {
        let w: u32 = fb.get_width();
        let ht: u32 = fb.get_height();
        h.width = w;
        h.height = ht;
        if !out_ptr.is_null() {
            unsafe { *out_ptr = fb.get_pixels().as_ptr() };
        }
        dw = w;
        dh = ht;
        if prev_w == w && prev_h == ht {
            let dmg = h.app.last_frame_damage();
            if !dmg.get_full_damage()
                && let Some(r) = dmg.resolve(w, ht)
            {
                let rx0: u32 = (r.get_x().floor().max(0.0) as u32).min(w);
                let ry0: u32 = (r.get_y().floor().max(0.0) as u32).min(ht);
                let rx1: u32 = (r.right().ceil().max(0.0) as u32).clamp(rx0, w);
                let ry1: u32 = (r.bottom().ceil().max(0.0) as u32).clamp(ry0, ht);
                if rx1 > rx0 && ry1 > ry0 {
                    dx = rx0;
                    dy = ry0;
                    dw = rx1 - rx0;
                    dh = ry1 - ry0;
                }
            }
        }
    } else if !out_ptr.is_null() {
        unsafe { *out_ptr = std::ptr::null() };
    }
    if !out_w.is_null() {
        unsafe { *out_w = h.width };
    }
    if !out_h.is_null() {
        unsafe { *out_h = h.height };
    }
    if !out_dx.is_null() {
        unsafe { *out_dx = dx };
    }
    if !out_dy.is_null() {
        unsafe { *out_dy = dy };
    }
    if !out_dw.is_null() {
        unsafe { *out_dw = dw };
    }
    if !out_dh.is_null() {
        unsafe { *out_dh = dh };
    }
    if changed { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_msl_ui_shader_source(handle: *mut EuvIosHandle) -> *const c_char {
    if handle.is_null() {
        return std::ptr::null();
    }
    let h: &EuvIosHandle = unsafe { &*handle };
    h.msl_ui_shader_cstr.as_ptr()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_configure_metal_capabilities(
    handle: *mut EuvIosHandle,
    direct_gpu_ready: i32,
    upload_ready: i32,
) -> i32 {
    if handle.is_null() {
        return MobilePresentPath::Software as i32;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let preferred: MobilePresentPath = if host_config::HOST_RENDER_MODE == RenderMode::Software {
        MobilePresentPath::Software
    } else {
        MobilePresentPath::GpuDirect
    };
    h.failover = MobileFailoverController::for_preferred(
        preferred,
        direct_gpu_ready != 0 && preferred == MobilePresentPath::GpuDirect,
        upload_ready != 0 && preferred != MobilePresentPath::Software,
    );
    h.failover.set_surface_valid(true);
    let active: MobilePresentPath = h.failover.get_active_path();
    let use_direct: bool = active == MobilePresentPath::GpuDirect;
    h.app.get_mut_renderer().set_direct_gpu_present(use_direct);
    h.present_telemetry.get_mut_base().set_active_path(active);
    h.present_telemetry
        .get_mut_base()
        .set_cpu_mirror_active(!use_direct);
    h.present_telemetry.get_mut_base().set_upload_strategy(if use_direct {
        MobileUploadStrategy::DirectGpu
    } else {
        MobileUploadStrategy::FullFrame
    });
    active as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_record_display_link(
    handle: *mut EuvIosHandle,
    timestamp_secs: f64,
    target_timestamp_secs: f64,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.present_telemetry
        .record_display_link_tick(timestamp_secs, target_timestamp_secs);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_record_metal_presented(
    handle: *mut EuvIosHandle,
    presented_time_secs: f64,
    gpu_exec_us: u64,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.present_telemetry.set_metal_gpu_exec_us(gpu_exec_us);
    h.present_telemetry
        .record_metal_presented_time(presented_time_secs);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_handle_metal_fault(
    handle: *mut EuvIosHandle,
    fault_tag: i32,
) -> i32 {
    if handle.is_null() {
        return MobilePresentPath::Software as i32;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    let fault: MobileSurfaceFault = match fault_tag {
        0 => MobileSurfaceFault::ContextLost,
        1 => MobileSurfaceFault::SurfaceLost,
        2 => MobileSurfaceFault::ShaderCompileFailed,
        _ => MobileSurfaceFault::SubmitFailed,
    };
    let action: MobileFailoverAction = h
        .present_telemetry
        .record_fault_with_failover(fault, &mut h.failover);
    if matches!(action, MobileFailoverAction::KeepLastFrameAndSwitch(_)) {
        let next_path: MobilePresentPath = h.failover.get_active_path();
        h.app
            .get_mut_renderer()
            .set_direct_gpu_present(next_path == MobilePresentPath::GpuDirect);
        if next_path != MobilePresentPath::GpuDirect {
            let _ = h
                .app
                .get_mut_renderer()
                .capture_reference_framebuffer(DamageRegion::full());
        }
    }
    h.failover.get_active_path() as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_active_present_path(handle: *mut EuvIosHandle) -> i32 {
    if handle.is_null() {
        return MobilePresentPath::Software as i32;
    }
    let h: &EuvIosHandle = unsafe { &*handle };
    h.failover.get_active_path() as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_cpu_mirror_active(handle: *mut EuvIosHandle) -> i32 {
    if handle.is_null() {
        return 1;
    }
    let h: &EuvIosHandle = unsafe { &*handle };
    if h.present_telemetry.get_base().get_cpu_mirror_active() { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_upload_strategy(handle: *mut EuvIosHandle) -> i32 {
    if handle.is_null() {
        return MobileUploadStrategy::None as i32;
    }
    let h: &EuvIosHandle = unsafe { &*handle };
    h.present_telemetry.get_base().get_upload_strategy() as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_last_upload_bytes(handle: *mut EuvIosHandle) -> u64 {
    if handle.is_null() {
        return 0;
    }
    let h: &EuvIosHandle = unsafe { &*handle };
    h.present_telemetry.get_base().get_upload_bytes_last_frame()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_timing_source(handle: *mut EuvIosHandle) -> i32 {
    if handle.is_null() {
        return 2;
    }
    let h: &EuvIosHandle = unsafe { &*handle };
    h.present_telemetry.get_base().get_timing_source() as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_step_direct_gpu(
    handle: *mut EuvIosHandle,
    dt: f32,
    force: i32,
    out_desc: *mut EuvIosDirectFrameDesc,
) -> i32 {
    if handle.is_null() || out_desc.is_null() {
        return 0;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    if h.failover.get_active_path() != MobilePresentPath::GpuDirect {
        return 0;
    }
    h.app.get_mut_renderer().set_direct_gpu_present(true);
    let Ok(stats) = h
        .app
        .step_game_frame(dt.clamp(1.0 / MAX_REFRESH_RATE_HZ, 0.05))
    else {
        return 0;
    };
    let changed: bool =
        stats.get_pixels_shaded() > 0 || stats.get_draw_commands() > 0 || h.width == 0 || force != 0;
    if !changed {
        return 0;
    }
    h.direct_batch = {
        let renderer = h.app.get_mut_renderer();
        let dl_clone = renderer.get_display_list().clone();
        let font_provider: NativeSystemFont =
            renderer.get_font_service().get_font_provider().clone();
        let glyph_atlas = renderer.get_mut_font_service().get_mut_glyph_atlas();
        compile_display_list_direct_gpu_batch(
            &dl_clone,
            Some(glyph_atlas),
            Some(&font_provider),
            h.uploaded_glyph_revision,
        )
    };
    h.width = h.direct_batch.get_viewport_width();
    h.height = h.direct_batch.get_viewport_height();
    let (glyph_ptr, glyph_w, glyph_h, glyph_rev): (*const u8, u32, u32, u64) =
        match h.direct_batch.glyph_r8_atlas_ref() {
            Some(a) if a.get_width() > 0 && a.get_height() > 0 => (
                a.get_pixels().as_ptr(),
                a.get_width(),
                a.get_height(),
                a.get_revision(),
            ),
            _ => (std::ptr::null(), 0, 0, h.uploaded_glyph_revision),
        };
    let (img_ptr, img_w, img_h): (*const u8, u32, u32) =
        match h.direct_batch.image_rgba8_atlas_ref() {
            Some(a) if a.get_width() > 0 && a.get_height() > 0 => {
                (a.get_pixels().as_ptr(), a.get_width(), a.get_height())
            }
            _ => (std::ptr::null(), 0, 0),
        };
    unsafe {
        *out_desc = EuvIosDirectFrameDesc {
            viewport_w: h.direct_batch.get_viewport_width(),
            viewport_h: h.direct_batch.get_viewport_height(),
            clear_rgba: h.direct_batch.get_clear_rgba(),
            primitives_ptr: h.direct_batch.get_primitives().as_ptr(),
            primitives_len: h.direct_batch.get_primitives().len(),
            ranges_ptr: h.direct_batch.get_draw_ranges().as_ptr(),
            ranges_len: h.direct_batch.get_draw_ranges().len(),
            glyph_r8_ptr: glyph_ptr,
            glyph_r8_w: glyph_w,
            glyph_r8_h: glyph_h,
            glyph_r8_rev: glyph_rev,
            image_rgba8_ptr: img_ptr,
            image_rgba8_w: img_w,
            image_rgba8_h: img_h,
            upload_bytes: h.direct_batch.get_instance_upload_bytes() as u64,
        };
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_commit_direct_gpu_present(
    handle: *mut EuvIosHandle,
    glyph_rev: u64,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    if glyph_rev > 0 {
        h.uploaded_glyph_revision = glyph_rev;
    }
    h.failover.mark_frame_presented();
    let gpu_exec_us: u64 = h.present_telemetry.get_metal_gpu_exec_us();
    let presented_ns: Option<u64> = h.present_telemetry.try_get_metal_presented_time_ns();
    h.present_telemetry
        .record_direct_metal_present(&h.direct_batch, gpu_exec_us, presented_ns);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_step_upload_plan(
    handle: *mut EuvIosHandle,
    dt: f32,
    force: i32,
    out_ptr: *mut *const u8,
    out_w: *mut u32,
    out_h: *mut u32,
    out_rects_ptr: *mut *const PixelDirtyRect,
    out_rects_len: *mut usize,
    out_strategy: *mut i32,
) -> i32 {
    if handle.is_null() {
        return 0;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.app.get_mut_renderer().set_direct_gpu_present(false);
    let Ok(stats) = h
        .app
        .step_game_frame(dt.clamp(1.0 / MAX_REFRESH_RATE_HZ, 0.05))
    else {
        return 0;
    };
    let prev_w: u32 = h.width;
    let prev_h: u32 = h.height;
    let changed: bool = stats.get_pixels_shaded() > 0 || prev_w == 0 || force != 0;
    if !changed {
        return 0;
    }
    if h.app.get_renderer().framebuffer().is_none() {
        let _ = h
            .app
            .get_mut_renderer()
            .capture_reference_framebuffer(DamageRegion::full());
    }
    let Some(fb) = h.app.get_renderer().framebuffer() else {
        return 0;
    };
    let w: u32 = fb.get_width();
    let ht: u32 = fb.get_height();
    h.width = w;
    h.height = ht;
    let dmg = h.app.last_frame_damage();
    let dirty_rects: Vec<PixelDirtyRect> = damage_region_to_pixel_dirty_rects(dmg, w, ht);
    let force_full: bool = force != 0 || prev_w != w || prev_h != ht || dmg.get_full_damage();
    h.upload_plan = select_adaptive_upload_plan(w, ht, &dirty_rects, force_full);
    if !out_ptr.is_null() {
        unsafe { *out_ptr = fb.get_pixels().as_ptr() };
    }
    if !out_w.is_null() {
        unsafe { *out_w = w };
    }
    if !out_h.is_null() {
        unsafe { *out_h = ht };
    }
    if !out_rects_ptr.is_null() {
        unsafe { *out_rects_ptr = h.upload_plan.get_rects().as_ptr() };
    }
    if !out_rects_len.is_null() {
        unsafe { *out_rects_len = h.upload_plan.get_rects().len() };
    }
    if !out_strategy.is_null() {
        unsafe { *out_strategy = h.upload_plan.get_strategy() as i32 };
    }
    1
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_ios_commit_fallback_present(
    handle: *mut EuvIosHandle,
    used_metal_upload: i32,
) {
    if handle.is_null() {
        return;
    }
    let h: &mut EuvIosHandle = unsafe { &mut *handle };
    h.failover.mark_frame_presented();
    if used_metal_upload != 0 {
        let presented_ns: Option<u64> = h.present_telemetry.try_get_metal_presented_time_ns();
        h.present_telemetry
            .record_metal_upload_present(&h.upload_plan, presented_ns);
    } else {
        h.present_telemetry
            .record_cg_software_present(&h.upload_plan);
    }
}
EOF

cat > "${BUILD_DIR}/main.m" <<'EOF'
#import <UIKit/UIKit.h>
#import <CoreGraphics/CoreGraphics.h>
#import <CoreMotion/CoreMotion.h>
#import <Metal/Metal.h>
#import <QuartzCore/QuartzCore.h>
#import <UserNotifications/UserNotifications.h>
#import <WebKit/WebKit.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

@class EuvViewController;

@interface EuvCanvasView : UIView <UIKeyInput, WKNavigationDelegate, WKUIDelegate>
@property (nonatomic, assign) BOOL keyboardVisible;
@property (nonatomic, assign) BOOL immersiveFullscreen;
- (void)setDisplayLinkPaused:(BOOL)paused;
- (void)startDeviceMotionUpdates;
- (void)stopDeviceMotionUpdates;
- (void)ensureLiveSession;
- (void)shutdownSession;
- (void)syncSafeArea;
- (void)syncThemeTrait;
- (void)syncViewportScaleAndBounds;
- (void)presentFrameWithDt:(float)dt force:(BOOL)force;
- (void)openEmbeddedWebViewUrl:(NSString *)urlString title:(NSString *)titleString;
- (void)updateEmbeddedWebViewFrameX:(CGFloat)x y:(CGFloat)y width:(CGFloat)w height:(CGFloat)h alpha:(CGFloat)alpha;
- (void)reloadEmbeddedWebViewFallbackUrl:(NSString *)fallbackUrl;
- (void)closeEmbeddedWebView;
@end

@interface EuvViewController : UIViewController
@property (nonatomic, strong) EuvCanvasView *canvasView;
@property (nonatomic, assign) BOOL immersiveFullscreen;
- (void)applyImmersiveFullscreen:(BOOL)enabled;
@end

static __weak EuvCanvasView *gEuvActiveCanvasView = nil;
static __weak EuvViewController *gEuvActiveViewController = nil;

int32_t euv_ios_invoke_native_action(const char *kind, const char *arg1, const char *arg2) {
    NSString *k = kind ? [NSString stringWithUTF8String:kind] : @"";
    NSString *a1 = arg1 ? [NSString stringWithUTF8String:arg1] : @"";
    NSString *a2 = arg2 ? [NSString stringWithUTF8String:arg2] : @"";
    BOOL isFrameSync = [k isEqualToString:@"webview"] && [a1 isEqualToString:@"frame"];
    if (!isFrameSync) {
        NSLog(@"[euv-native] ios action kind=%@ arg1=%@ arg2=%@", k, a1, a2);
    }
    dispatch_block_t runBlock = ^{
        if ([k isEqualToString:@"webview"]) {
            EuvCanvasView *v = gEuvActiveCanvasView;
            if (!v) return;
            if ([a1 isEqualToString:@"close"]) {
                [v closeEmbeddedWebView];
            } else if ([a1 isEqualToString:@"reload"]) {
                [v reloadEmbeddedWebViewFallbackUrl:a2];
            } else if ([a1 isEqualToString:@"frame"]) {
                float fx = 0.0f, fy = 0.0f, fw = 0.0f, fh = 0.0f, fa = 0.0f;
                if (sscanf(a2.UTF8String, "%f,%f,%f,%f,%f", &fx, &fy, &fw, &fh, &fa) == 5) {
                    [v updateEmbeddedWebViewFrameX:(CGFloat)fx y:(CGFloat)fy width:(CGFloat)fw height:(CGFloat)fh alpha:(CGFloat)fa];
                }
            } else if (a1.length > 0) {
                [v openEmbeddedWebViewUrl:a1 title:a2];
            }
        } else if ([k isEqualToString:@"ime"]) {
            EuvCanvasView *v = gEuvActiveCanvasView;
            if (v) {
                if ([a1 isEqualToString:@"show"]) {
                    if ([v isFirstResponder] && !v.keyboardVisible) {
                        [v resignFirstResponder];
                    }
                    [v becomeFirstResponder];
                } else {
                    [v resignFirstResponder];
                }
            }
        } else if ([k isEqualToString:@"fullscreen"]) {
            BOOL enableFs = [a1 isEqualToString:@"on"];
            EuvViewController *vc = gEuvActiveViewController;
            if (vc) {
                [vc applyImmersiveFullscreen:enableFs];
            } else if (gEuvActiveCanvasView) {
                gEuvActiveCanvasView.immersiveFullscreen = enableFs;
                [gEuvActiveCanvasView syncSafeArea];
            }
        } else if ([k isEqualToString:@"open_url"]) {
            NSURL *targetUrl = [NSURL URLWithString:a1];
            NSString *scheme = targetUrl.scheme.lowercaseString;
            if (targetUrl && ([scheme isEqualToString:@"https"] || [scheme isEqualToString:@"http"])) {
                [[UIApplication sharedApplication] openURL:targetUrl options:@{} completionHandler:nil];
            }
        } else if ([k isEqualToString:@"clipboard"]) {
            if (a2.length > 0) {
                [UIPasteboard generalPasteboard].string = a2;
            }
        } else if ([k isEqualToString:@"haptic"]) {
            UIImpactFeedbackGenerator *gen = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleMedium];
            [gen prepare];
            [gen impactOccurred];
        } else if ([k isEqualToString:@"notify"] || [k isEqualToString:@"island"]) {
            UNUserNotificationCenter *center = [UNUserNotificationCenter currentNotificationCenter];
            [center requestAuthorizationWithOptions:(UNAuthorizationOptionAlert | UNAuthorizationOptionSound | UNAuthorizationOptionBadge)
                                  completionHandler:^(BOOL granted, NSError * _Nullable err) {
                if (granted) {
                    UNMutableNotificationContent *content = [[UNMutableNotificationContent alloc] init];
                    content.title = a1.length > 0 ? a1 : @"Euv Studio";
                    content.body = a2.length > 0 ? a2 : @"Native iOS notification dispatched";
                    UNNotificationRequest *req = [UNNotificationRequest requestWithIdentifier:[[NSUUID UUID] UUIDString] content:content trigger:nil];
                    [center addNotificationRequest:req withCompletionHandler:nil];
                }
            }];
        }
    };
    if ([k isEqualToString:@"webview"] && [NSThread isMainThread]) {
        runBlock();
    } else {
        dispatch_async(dispatch_get_main_queue(), runBlock);
    }
    return 1;
}

typedef struct EuvIosHandle EuvIosHandle;
typedef struct {
    uint32_t x;
    uint32_t y;
    uint32_t width;
    uint32_t height;
} EuvIosDirtyRect;
typedef struct {
    uint32_t base_instance;
    uint32_t instance_count;
    uint32_t scissor_x;
    uint32_t scissor_y;
    uint32_t scissor_w;
    uint32_t scissor_h;
    float scroll_x;
    float scroll_y;
    uint8_t texture_slot;
    uint8_t layer_id;
    uint8_t pad[2];
} EuvIosBatchRange;
typedef struct {
    uint32_t viewport_w;
    uint32_t viewport_h;
    float clear_rgba[4];
    const void *primitives_ptr;
    size_t primitives_len;
    const EuvIosBatchRange *ranges_ptr;
    size_t ranges_len;
    const uint8_t *glyph_r8_ptr;
    uint32_t glyph_r8_w;
    uint32_t glyph_r8_h;
    uint64_t glyph_r8_rev;
    const uint8_t *image_rgba8_ptr;
    uint32_t image_rgba8_w;
    uint32_t image_rgba8_h;
    uint64_t upload_bytes;
} EuvIosDirectFrameDesc;
typedef struct {
    float viewport_w;
    float viewport_h;
    float scroll_x;
    float scroll_y;
} EuvIosLayerUniform;

extern EuvIosHandle *euv_ios_create(uint32_t phys_width, uint32_t phys_height, float scale, int32_t is_ipad, float refresh_hz, float safe_top, float safe_right, float safe_bottom, float safe_left);
extern void euv_ios_destroy(EuvIosHandle *handle);
extern int32_t euv_ios_is_running(EuvIosHandle *handle);
extern void euv_ios_update_refresh_rate(EuvIosHandle *handle, float refresh_hz);
extern void euv_ios_ime_disabled(EuvIosHandle *handle);
extern void euv_ios_system_lifecycle(EuvIosHandle *handle, int32_t tag);
extern void euv_ios_focus(EuvIosHandle *handle, int32_t focused);
extern void euv_ios_keyboard(EuvIosHandle *handle, int32_t visible, float height);
extern void euv_ios_theme(EuvIosHandle *handle, int32_t is_dark);
extern void euv_ios_memory_warning(EuvIosHandle *handle);
extern void euv_ios_low_power(EuvIosHandle *handle, int32_t enabled);
extern void euv_ios_locale(EuvIosHandle *handle, const char *locale);
extern void euv_ios_deep_link(EuvIosHandle *handle, const char *uri);
extern void euv_ios_clipboard_changed(EuvIosHandle *handle);
extern void euv_ios_device_motion(EuvIosHandle *handle, float gx, float gy, float gz, float lx, float ly, float lz, float wx, float wy, float wz, float pitch, float roll, float yaw, uint64_t timestamp_ns);
extern void euv_ios_network(EuvIosHandle *handle, int32_t status_tag);
extern void euv_ios_resize(EuvIosHandle *handle, uint32_t phys_width, uint32_t phys_height, float scale);
extern void euv_ios_set_safe_area(EuvIosHandle *handle, float top, float right, float bottom, float left);
extern void euv_ios_touch_down(EuvIosHandle *handle, uint64_t pointer_id, float x, float y);
extern void euv_ios_touch_move(EuvIosHandle *handle, uint64_t pointer_id, float x, float y);
extern void euv_ios_touch_up(EuvIosHandle *handle, uint64_t pointer_id, float x, float y);
extern void euv_ios_touch_cancel(EuvIosHandle *handle, uint64_t pointer_id);
extern void euv_ios_touch_sync(EuvIosHandle *handle, const uint64_t *ids, size_t count);
extern void euv_ios_text_input(EuvIosHandle *handle, const char *text);
extern void euv_ios_key_down(EuvIosHandle *handle, int32_t key_tag);
extern int32_t euv_ios_step(EuvIosHandle *handle, float dt, const uint8_t **out_ptr, uint32_t *out_w, uint32_t *out_h, uint32_t *out_dx, uint32_t *out_dy, uint32_t *out_dw, uint32_t *out_dh);
extern const char *euv_ios_msl_ui_shader_source(EuvIosHandle *handle);
extern int32_t euv_ios_configure_metal_capabilities(EuvIosHandle *handle, int32_t direct_gpu_ready, int32_t upload_ready);
extern void euv_ios_record_display_link(EuvIosHandle *handle, double timestamp_secs, double target_timestamp_secs);
extern void euv_ios_record_metal_presented(EuvIosHandle *handle, double presented_time_secs, uint64_t gpu_exec_us);
extern int32_t euv_ios_handle_metal_fault(EuvIosHandle *handle, int32_t fault_tag);
extern int32_t euv_ios_active_present_path(EuvIosHandle *handle);
extern int32_t euv_ios_cpu_mirror_active(EuvIosHandle *handle);
extern int32_t euv_ios_upload_strategy(EuvIosHandle *handle);
extern uint64_t euv_ios_last_upload_bytes(EuvIosHandle *handle);
extern int32_t euv_ios_timing_source(EuvIosHandle *handle);
extern int32_t euv_ios_step_direct_gpu(EuvIosHandle *handle, float dt, int32_t force, EuvIosDirectFrameDesc *out_desc);
extern void euv_ios_commit_direct_gpu_present(EuvIosHandle *handle, uint64_t glyph_rev);
extern int32_t euv_ios_step_upload_plan(EuvIosHandle *handle, float dt, int32_t force, const uint8_t **out_ptr, uint32_t *out_w, uint32_t *out_h, const EuvIosDirtyRect **out_rects_ptr, size_t *out_rects_len, int32_t *out_strategy);
extern void euv_ios_commit_fallback_present(EuvIosHandle *handle, int32_t used_metal_upload);

@interface EuvCanvasView ()
@property (nonatomic, assign) EuvIosHandle *handle;
@property (nonatomic, strong) CADisplayLink *displayLink;
@property (nonatomic, assign) CFTimeInterval lastTimestamp;
@property (nonatomic, assign) CGColorSpaceRef colorSpace;
@property (nonatomic, strong) id<MTLDevice> metalDevice;
@property (nonatomic, strong) id<MTLCommandQueue> metalQueue;
@property (nonatomic, strong) id<MTLRenderPipelineState> directUiPipeline;
@property (nonatomic, strong) id<MTLRenderPipelineState> blitPipeline;
@property (nonatomic, strong) id<MTLBuffer> directInstanceBuf0;
@property (nonatomic, strong) id<MTLBuffer> directInstanceBuf1;
@property (nonatomic, strong) id<MTLBuffer> directInstanceBuf2;
@property (nonatomic, strong) id<MTLTexture> glyphR8Tex;
@property (nonatomic, strong) id<MTLTexture> glyphRgba8Tex;
@property (nonatomic, strong) id<MTLTexture> imageTex;
@property (nonatomic, strong) id<MTLTexture> externalTex;
@property (nonatomic, strong) id<MTLTexture> uploadTex;
@property (nonatomic, assign) uint32_t stagingSlot;
@property (nonatomic, assign) uint32_t stagingW;
@property (nonatomic, assign) uint32_t stagingH;
@property (nonatomic, strong) dispatch_semaphore_t inFlightSemaphore;
@property (nonatomic, assign) BOOL hasPresentedFirstFrame;
@property (nonatomic, assign) uint32_t lastPhysW;
@property (nonatomic, assign) uint32_t lastPhysH;
@property (nonatomic, assign) CGFloat lastLogicalW;
@property (nonatomic, assign) CGFloat lastLogicalH;
@property (nonatomic, assign) CGFloat lastScale;
@property (nonatomic, assign) float targetRefreshHz;
@property (nonatomic, assign) UIEdgeInsets lastDispatchedSafeArea;
@property (nonatomic, assign) UIEdgeInsets cachedHardwareSafeArea;
@property (nonatomic, assign) CGSize cachedHardwareSafeSize;
@property (nonatomic, assign) uint64_t renderedFrames;
@property (nonatomic, assign) double accumRenderMs;
@property (nonatomic, assign) double maxRenderMs;
@property (nonatomic, assign) uint64_t droppedFrames;
@property (nonatomic, strong) CMMotionManager *motionManager;
@property (nonatomic, strong) UIView *webContainerView;
@property (nonatomic, strong) WKWebView *embeddedWebView;
@property (nonatomic, strong) UIProgressView *webProgressView;
@property (nonatomic, copy) NSString *activeWebUrl;
@property (nonatomic, assign) BOOL webSheetOpen;
@property (nonatomic, assign) NSUInteger webNavGeneration;
@end

@implementation EuvCanvasView

+ (Class)layerClass {
    return [CAMetalLayer class];
}

- (void)startDeviceMotionUpdates {
    if (!_motionManager) {
        _motionManager = [[CMMotionManager alloc] init];
    }
    if (!_motionManager.isDeviceMotionAvailable || _motionManager.isDeviceMotionActive) {
        return;
    }
    double maxHz = fmax((double)_targetRefreshHz, 60.0);
    _motionManager.deviceMotionUpdateInterval = 1.0 / maxHz;
    __weak EuvCanvasView *weakSelf = self;
    [_motionManager startDeviceMotionUpdatesToQueue:[NSOperationQueue mainQueue]
                                        withHandler:^(CMDeviceMotion *motion, NSError *error) {
        EuvCanvasView *strongSelf = weakSelf;
        if (!strongSelf || !strongSelf.handle || !motion || error) {
            return;
        }
        const float G = 9.80665f;
        float dx = (float)motion.gravity.x;
        float dy = (float)motion.gravity.y;
        float dz = (float)motion.gravity.z;
        float ux = (float)motion.userAcceleration.x;
        float uy = (float)motion.userAcceleration.y;
        float uz = (float)motion.userAcceleration.z;
        float rx = (float)motion.rotationRate.x;
        float ry = (float)motion.rotationRate.y;
        float rz = (float)motion.rotationRate.z;
        UIInterfaceOrientation orient = UIInterfaceOrientationPortrait;
        if (strongSelf.window && strongSelf.window.windowScene) {
            orient = strongSelf.window.windowScene.interfaceOrientation;
        }
        float sx = dx, sy = dy;
        float sux = ux, suy = uy;
        float srx = rx, sry = ry;
        if (orient == UIInterfaceOrientationLandscapeRight) {
            sx = -dy; sy = dx;
            sux = -uy; suy = ux;
            srx = -ry; sry = rx;
        } else if (orient == UIInterfaceOrientationLandscapeLeft) {
            sx = dy; sy = -dx;
            sux = uy; suy = -ux;
            srx = ry; sry = -rx;
        } else if (orient == UIInterfaceOrientationPortraitUpsideDown) {
            sx = -dx; sy = -dy;
            sux = -ux; suy = -uy;
            srx = -rx; sry = -ry;
        }
        float gx = sx * G;
        float gy = -sy * G;
        float gz = dz * G;
        float lx = sux * G;
        float ly = -suy * G;
        float lz = uz * G;
        float roll = atan2f(gx, gy);
        float pitch = atan2f(-gz, hypotf(gx, gy));
        float yaw = (float)motion.attitude.yaw;
        uint64_t tsNs = (uint64_t)(fmax(0.0, motion.timestamp) * 1e9);
        euv_ios_device_motion(strongSelf.handle, gx, gy, gz, lx, ly, lz, srx, sry, rz, pitch, roll, yaw, tsNs);
    }];
}

- (void)stopDeviceMotionUpdates {
    if (_motionManager && _motionManager.isDeviceMotionActive) {
        [_motionManager stopDeviceMotionUpdates];
    }
}

- (void)shutdownSession {
    [self closeEmbeddedWebView];
    if (_embeddedWebView) {
        _embeddedWebView.navigationDelegate = nil;
        _embeddedWebView.UIDelegate = nil;
        [_embeddedWebView removeFromSuperview];
        _embeddedWebView = nil;
    }
    if (_webContainerView) {
        [_webContainerView removeFromSuperview];
        _webContainerView = nil;
    }
    _webProgressView = nil;
    [self stopDeviceMotionUpdates];
    [[NSNotificationCenter defaultCenter] removeObserver:self];
    if (_displayLink) {
        [_displayLink invalidate];
        _displayLink = nil;
    }
    if (gEuvActiveCanvasView == self) {
        gEuvActiveCanvasView = nil;
    }
    if (_handle) {
        EuvIosHandle *closing = _handle;
        _handle = NULL;
        euv_ios_touch_cancel(closing, 0);
        euv_ios_system_lifecycle(closing, 6);
        euv_ios_destroy(closing);
    }
    _uploadTex = nil;
    _directInstanceBuf0 = nil;
    _directInstanceBuf1 = nil;
    _directInstanceBuf2 = nil;
    _stagingW = 0;
    _stagingH = 0;
    _hasPresentedFirstFrame = NO;
    _lastPhysW = 0;
    _lastPhysH = 0;
}

- (void)ensureLiveSession {
    if (_handle && euv_ios_is_running(_handle) != 0) {
        return;
    }
    if (_handle) {
        EuvIosHandle *stale = _handle;
        _handle = NULL;
        euv_ios_destroy(stale);
    }
    CGFloat rawScale = self.traitCollection.displayScale > 0
        ? self.traitCollection.displayScale
        : (self.window.screen.scale > 0 ? self.window.screen.scale : UIScreen.mainScreen.scale);
    CGFloat scale = fmin(4.5, rawScale);
    CGFloat w = self.bounds.size.width > 0 ? self.bounds.size.width : 393.0;
    CGFloat h = self.bounds.size.height > 0 ? self.bounds.size.height : 852.0;
    uint32_t physW = (uint32_t)llround(w * scale);
    uint32_t physH = (uint32_t)llround(h * scale);
    int32_t isIpad = (UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad) ? 1 : 0;
    UIEdgeInsets initSafe = [self resolveEffectiveSafeArea];
    _lastDispatchedSafeArea = initSafe;
    _handle = euv_ios_create(
        physW,
        physH,
        (float)scale,
        isIpad,
        _targetRefreshHz,
        (float)initSafe.top,
        (float)initSafe.right,
        (float)initSafe.bottom,
        (float)initSafe.left
    );
    if (_handle) {
        euv_ios_configure_metal_capabilities(
            _handle,
            (_directUiPipeline != nil && _metalQueue != nil) ? 1 : 0,
            (_blitPipeline != nil && _metalQueue != nil) ? 1 : 0
        );
    }
    [self syncThemeTrait];
    [self startDeviceMotionUpdates];
}

- (void)dealloc {
    [self shutdownSession];
    if (_colorSpace) {
        CGColorSpaceRelease(_colorSpace);
        _colorSpace = NULL;
    }
}

- (void)setDisplayLinkPaused:(BOOL)paused {
    if (_displayLink) {
        _displayLink.paused = paused;
        if (!paused) {
            _lastTimestamp = 0.0;
        }
    }
}

- (float)nominalFrameDt {
    float hz = _targetRefreshHz >= 24.0f ? _targetRefreshHz : 60.0f;
    return 1.0f / hz;
}

- (void)onStatusBarOrCaptureChanged:(NSNotification *)note {
    (void)note;
    [self syncSafeArea];
    [self presentFrameWithDt:[self nominalFrameDt] force:YES];
}

- (void)onKeyboardWillShow:(NSNotification *)note {
    _keyboardVisible = YES;
    CGFloat kbH = 0.0;
    NSValue *rectVal = note.userInfo[UIKeyboardFrameEndUserInfoKey];
    if (rectVal) {
        kbH = [rectVal CGRectValue].size.height;
    }
    if (_handle) {
        euv_ios_keyboard(_handle, 1, (float)kbH);
    }
}

- (void)onKeyboardDidHide:(NSNotification *)note {
    (void)note;
    _keyboardVisible = NO;
    if (_handle) {
        euv_ios_keyboard(_handle, 0, 0.0f);
        euv_ios_ime_disabled(_handle);
    }
}

- (void)onMemoryWarning:(NSNotification *)note {
    (void)note;
    if (_handle) {
        euv_ios_memory_warning(_handle);
    }
}

- (void)onPowerStateChanged:(NSNotification *)note {
    (void)note;
    if (_handle) {
        BOOL lowPower = [[NSProcessInfo processInfo] isLowPowerModeEnabled];
        euv_ios_low_power(_handle, lowPower ? 1 : 0);
    }
}

- (void)onPasteboardChanged:(NSNotification *)note {
    (void)note;
    if (_handle) {
        euv_ios_clipboard_changed(_handle);
    }
}

- (void)onLocaleChanged:(NSNotification *)note {
    (void)note;
    if (_handle) {
        NSString *loc = [[NSLocale currentLocale] localeIdentifier];
        if (loc.length > 0) {
            euv_ios_locale(_handle, [loc UTF8String]);
        }
    }
}

- (void)syncThemeTrait {
    if (!_handle) return;
    BOOL isDark = (self.traitCollection.userInterfaceStyle == UIUserInterfaceStyleDark);
    euv_ios_theme(_handle, isDark ? 1 : 0);
}

- (UIEdgeInsets)resolveEffectiveSafeArea {
    UIEdgeInsets insets = self.safeAreaInsets;
    if (self.window) {
        UIEdgeInsets winInsets = self.window.safeAreaInsets;
        if (winInsets.top > insets.top) insets.top = winInsets.top;
        if (winInsets.right > insets.right) insets.right = winInsets.right;
        if (winInsets.bottom > insets.bottom) insets.bottom = winInsets.bottom;
        if (winInsets.left > insets.left) insets.left = winInsets.left;
        if (self.window.windowScene && self.window.windowScene.statusBarManager) {
            CGRect sbFrame = self.window.windowScene.statusBarManager.statusBarFrame;
            CGSize winSize = self.window.bounds.size;
            if (sbFrame.size.width >= 8.0 && sbFrame.size.height >= 8.0) {
                if (sbFrame.size.width >= sbFrame.size.height) {
                    if (sbFrame.origin.y <= 10.0 && sbFrame.size.height > insets.top) {
                        insets.top = sbFrame.size.height;
                    } else if (sbFrame.origin.y + sbFrame.size.height >= winSize.height - 10.0
                               && sbFrame.size.height > insets.bottom) {
                        insets.bottom = sbFrame.size.height;
                    }
                } else {
                    if (sbFrame.origin.x <= 10.0 && sbFrame.size.width > insets.left) {
                        insets.left = sbFrame.size.width;
                    } else if (sbFrame.origin.x + sbFrame.size.width >= winSize.width - 10.0
                               && sbFrame.size.width > insets.right) {
                        insets.right = sbFrame.size.width;
                    }
                }
            }
        }
    }
    BOOL isIpad = (UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad);
    CGSize curSize = self.bounds.size;
    if (curSize.width < 1.0 && self.window) {
        curSize = self.window.bounds.size;
    }
    if (!_immersiveFullscreen) {
        if (insets.top >= 20.0 || insets.right >= 20.0 || insets.left >= 20.0) {
            _cachedHardwareSafeArea = insets;
            _cachedHardwareSafeSize = curSize;
        }
    } else if (_cachedHardwareSafeSize.width > 1.0 && _cachedHardwareSafeSize.height > 1.0) {
        BOOL sameSize = fabs(curSize.width - _cachedHardwareSafeSize.width) <= 2.0
            && fabs(curSize.height - _cachedHardwareSafeSize.height) <= 2.0;
        if (sameSize) {
            if (_cachedHardwareSafeArea.top > insets.top) insets.top = _cachedHardwareSafeArea.top;
            if (_cachedHardwareSafeArea.right > insets.right) insets.right = _cachedHardwareSafeArea.right;
            if (_cachedHardwareSafeArea.bottom > insets.bottom) insets.bottom = _cachedHardwareSafeArea.bottom;
            if (_cachedHardwareSafeArea.left > insets.left) insets.left = _cachedHardwareSafeArea.left;
        } else if (insets.top < 20.0 && insets.right < 20.0 && insets.left < 20.0) {
            CGFloat maxCutout = fmax(_cachedHardwareSafeArea.top, fmax(_cachedHardwareSafeArea.right, _cachedHardwareSafeArea.left));
            if (maxCutout >= 72.0) {
                if (curSize.width > curSize.height) {
                    insets.right = maxCutout;
                } else {
                    insets.top = maxCutout;
                }
            }
        }
    }
    BOOL hasSideOrBottomRail = (insets.left >= 20.0 || insets.right >= 20.0 || insets.bottom >= 44.0);
    if (isIpad) {
        if (insets.top < 1.0 && !hasSideOrBottomRail) {
            insets.top = 24.0;
        }
    } else if (insets.top < 20.0 && !hasSideOrBottomRail) {
        CGSize refBounds = (curSize.width > 1.0 && curSize.height > 1.0) ? curSize : UIScreen.mainScreen.bounds.size;
        CGFloat screenH = fmax(refBounds.width, refBounds.height);
        insets.top = (screenH >= 812.0) ? 47.0 : 20.0;
        if (insets.bottom < 1.0 && screenH >= 812.0) {
            insets.bottom = 34.0;
        }
    }
    return insets;
}

- (instancetype)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (self) {
        self.backgroundColor = [UIColor systemBackgroundColor];
        self.opaque = YES;
        self.multipleTouchEnabled = YES;
        gEuvActiveCanvasView = self;
        _keyboardVisible = NO;
        _immersiveFullscreen = NO;
        _lastDispatchedSafeArea = UIEdgeInsetsMake(-1, -1, -1, -1);
        _cachedHardwareSafeArea = UIEdgeInsetsZero;
        _cachedHardwareSafeSize = CGSizeZero;
        [[NSNotificationCenter defaultCenter] addObserver:self
                                                 selector:@selector(onKeyboardWillShow:)
                                                     name:UIKeyboardWillShowNotification
                                                   object:nil];
        [[NSNotificationCenter defaultCenter] addObserver:self
                                                 selector:@selector(onKeyboardDidHide:)
                                                     name:UIKeyboardDidHideNotification
                                                   object:nil];
        [[NSNotificationCenter defaultCenter] addObserver:self
                                                 selector:@selector(onMemoryWarning:)
                                                     name:UIApplicationDidReceiveMemoryWarningNotification
                                                   object:nil];
        [[NSNotificationCenter defaultCenter] addObserver:self
                                                 selector:@selector(onPowerStateChanged:)
                                                     name:NSProcessInfoPowerStateDidChangeNotification
                                                   object:nil];
        [[NSNotificationCenter defaultCenter] addObserver:self
                                                 selector:@selector(onPasteboardChanged:)
                                                     name:UIPasteboardChangedNotification
                                                   object:nil];
        [[NSNotificationCenter defaultCenter] addObserver:self
                                                 selector:@selector(onLocaleChanged:)
                                                     name:NSCurrentLocaleDidChangeNotification
                                                   object:nil];
        [[NSNotificationCenter defaultCenter] addObserver:self
                                                 selector:@selector(onStatusBarOrCaptureChanged:)
                                                     name:UIScreenCapturedDidChangeNotification
                                                   object:nil];
        _colorSpace = CGColorSpaceCreateDeviceRGB();
        CGFloat scale = fmin(4.5, UIScreen.mainScreen.scale);
        self.layer.contentsScale = scale;
        self.layer.magnificationFilter = kCAFilterNearest;
        self.layer.minificationFilter = kCAFilterLinear;
        if ([self.layer isKindOfClass:[CAMetalLayer class]]) {
            _metalDevice = MTLCreateSystemDefaultDevice();
            if (_metalDevice) {
                CAMetalLayer *ml = (CAMetalLayer *)self.layer;
                ml.device = _metalDevice;
                ml.pixelFormat = MTLPixelFormatBGRA8Unorm;
                ml.framebufferOnly = YES;
                ml.maximumDrawableCount = 3;
                ml.presentsWithTransaction = NO;
                ml.contentsScale = scale;
                _metalQueue = [_metalDevice newCommandQueue];
                _inFlightSemaphore = dispatch_semaphore_create(2);
                NSString *msl = @"#include <metal_stdlib>\nusing namespace metal;\nstruct VsOut{float4 pos [[position]];float2 uv;};\nvertex VsOut euv_ios_blit_vs(uint vid [[vertex_id]]){float2 p=float2((vid==1)?3.0:-1.0,(vid==2)?-3.0:1.0);VsOut o;o.pos=float4(p,0.0,1.0);o.uv=float2(p.x*0.5+0.5,0.5-p.y*0.5);return o;}\nfragment float4 euv_ios_blit_fs(VsOut in [[stage_in]],texture2d<float> tex [[texture(0)]]){constexpr sampler s(filter::nearest,address::clamp_to_edge);return tex.sample(s,in.uv);}\n";
                NSError *err = nil;
                id<MTLLibrary> lib = [_metalDevice newLibraryWithSource:msl options:nil error:&err];
                if (lib) {
                    MTLRenderPipelineDescriptor *pdesc = [[MTLRenderPipelineDescriptor alloc] init];
                    pdesc.vertexFunction = [lib newFunctionWithName:@"euv_ios_blit_vs"];
                    pdesc.fragmentFunction = [lib newFunctionWithName:@"euv_ios_blit_fs"];
                    pdesc.colorAttachments[0].pixelFormat = MTLPixelFormatBGRA8Unorm;
                    _blitPipeline = [_metalDevice newRenderPipelineStateWithDescriptor:pdesc error:&err];
                }
            }
        }
        NSInteger maxHz = UIScreen.mainScreen.maximumFramesPerSecond;
        if (maxHz < 60) maxHz = 120;
        _targetRefreshHz = (float)maxHz;
        CGFloat w = frame.size.width > 0 ? frame.size.width : 393.0;
        CGFloat h = frame.size.height > 0 ? frame.size.height : 852.0;
        uint32_t physW = (uint32_t)llround(w * scale);
        uint32_t physH = (uint32_t)llround(h * scale);
        int32_t isIpad = (UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad) ? 1 : 0;
        UIEdgeInsets initSafe = [self resolveEffectiveSafeArea];
        _lastDispatchedSafeArea = initSafe;
        _lastLogicalW = w;
        _lastLogicalH = h;
        _lastScale = scale;
        _lastPhysW = physW;
        _lastPhysH = physH;
        _hasPresentedFirstFrame = NO;
        _handle = euv_ios_create(
            physW,
            physH,
            (float)scale,
            isIpad,
            _targetRefreshHz,
            (float)initSafe.top,
            (float)initSafe.right,
            (float)initSafe.bottom,
            (float)initSafe.left
        );
        if (_metalDevice && _handle) {
            const char *directSrcC = euv_ios_msl_ui_shader_source(_handle);
            if (directSrcC && directSrcC[0] != '\0') {
                NSString *directMsl = [NSString stringWithUTF8String:directSrcC];
                NSError *dErr = nil;
                id<MTLLibrary> dLib = [_metalDevice newLibraryWithSource:directMsl options:nil error:&dErr];
                if (dLib) {
                    MTLRenderPipelineDescriptor *dpd = [[MTLRenderPipelineDescriptor alloc] init];
                    dpd.vertexFunction = [dLib newFunctionWithName:@"euv_ui_vertex"];
                    dpd.fragmentFunction = [dLib newFunctionWithName:@"euv_ui_fragment"];
                    MTLRenderPipelineColorAttachmentDescriptor *att = dpd.colorAttachments[0];
                    att.pixelFormat = MTLPixelFormatBGRA8Unorm;
                    att.blendingEnabled = YES;
                    att.rgbBlendOperation = MTLBlendOperationAdd;
                    att.alphaBlendOperation = MTLBlendOperationAdd;
                    att.sourceRGBBlendFactor = MTLBlendFactorSourceAlpha;
                    att.destinationRGBBlendFactor = MTLBlendFactorOneMinusSourceAlpha;
                    att.sourceAlphaBlendFactor = MTLBlendFactorOne;
                    att.destinationAlphaBlendFactor = MTLBlendFactorOneMinusSourceAlpha;
                    _directUiPipeline = [_metalDevice newRenderPipelineStateWithDescriptor:dpd error:&dErr];
                }
            }
            MTLTextureDescriptor *r8d = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatR8Unorm width:1 height:1 mipmapped:NO];
            r8d.usage = MTLTextureUsageShaderRead;
            r8d.storageMode = MTLStorageModeShared;
            _glyphR8Tex = [_metalDevice newTextureWithDescriptor:r8d];
            uint8_t oneR8 = 255;
            [_glyphR8Tex replaceRegion:MTLRegionMake2D(0, 0, 1, 1) mipmapLevel:0 withBytes:&oneR8 bytesPerRow:1];
            MTLTextureDescriptor *rgbaD = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm width:1 height:1 mipmapped:NO];
            rgbaD.usage = MTLTextureUsageShaderRead;
            rgbaD.storageMode = MTLStorageModeShared;
            uint8_t oneRgba[4] = {255, 255, 255, 255};
            _glyphRgba8Tex = [_metalDevice newTextureWithDescriptor:rgbaD];
            [_glyphRgba8Tex replaceRegion:MTLRegionMake2D(0, 0, 1, 1) mipmapLevel:0 withBytes:oneRgba bytesPerRow:4];
            _imageTex = [_metalDevice newTextureWithDescriptor:rgbaD];
            [_imageTex replaceRegion:MTLRegionMake2D(0, 0, 1, 1) mipmapLevel:0 withBytes:oneRgba bytesPerRow:4];
            _externalTex = [_metalDevice newTextureWithDescriptor:rgbaD];
            [_externalTex replaceRegion:MTLRegionMake2D(0, 0, 1, 1) mipmapLevel:0 withBytes:oneRgba bytesPerRow:4];
            euv_ios_configure_metal_capabilities(
                _handle,
                (_directUiPipeline != nil && _metalQueue != nil) ? 1 : 0,
                (_blitPipeline != nil && _metalQueue != nil) ? 1 : 0
            );
        } else if (_handle) {
            euv_ios_configure_metal_capabilities(_handle, 0, 0);
        }
        if (@available(iOS 17.0, *)) {
            [self registerForTraitChanges:@[UITraitDisplayScale.class] withTarget:self action:@selector(syncViewportScaleAndBounds)];
            [self registerForTraitChanges:@[UITraitUserInterfaceStyle.class] withTarget:self action:@selector(syncThemeTrait)];
        }
        [self syncThemeTrait];
        _displayLink = [CADisplayLink displayLinkWithTarget:self selector:@selector(onDisplayLink:)];
        if (@available(iOS 15.0, *)) {
            float maxRangeHz = fmaxf(_targetRefreshHz, 480.0f);
            _displayLink.preferredFrameRateRange = CAFrameRateRangeMake(60.0f, maxRangeHz, _targetRefreshHz);
        } else {
            _displayLink.preferredFramesPerSecond = (NSInteger)_targetRefreshHz;
        }
        [_displayLink addToRunLoop:[NSRunLoop mainRunLoop] forMode:NSRunLoopCommonModes];
    }
    return self;
}

- (void)syncSafeArea {
    if (!_handle) return;
    UIEdgeInsets insets = [self resolveEffectiveSafeArea];
    if (fabs(insets.top - _lastDispatchedSafeArea.top) < 0.25
        && fabs(insets.right - _lastDispatchedSafeArea.right) < 0.25
        && fabs(insets.bottom - _lastDispatchedSafeArea.bottom) < 0.25
        && fabs(insets.left - _lastDispatchedSafeArea.left) < 0.25) {
        return;
    }
    _lastDispatchedSafeArea = insets;
    UIEdgeInsets selfIn = self.safeAreaInsets;
    UIEdgeInsets winIn = self.window ? self.window.safeAreaInsets : UIEdgeInsetsZero;
    CGRect sbRect = (self.window && self.window.windowScene && self.window.windowScene.statusBarManager)
        ? self.window.windowScene.statusBarManager.statusBarFrame
        : CGRectZero;
    NSLog(@"[euv-safe-area] vp=%.1fx%.1f self=(%.1f,%.1f,%.1f,%.1f) win=(%.1f,%.1f,%.1f,%.1f) sb=(%.1f,%.1f,%.1f,%.1f) resolved=(%.1f,%.1f,%.1f,%.1f)",
          self.bounds.size.width, self.bounds.size.height,
          selfIn.top, selfIn.right, selfIn.bottom, selfIn.left,
          winIn.top, winIn.right, winIn.bottom, winIn.left,
          sbRect.origin.x, sbRect.origin.y, sbRect.size.width, sbRect.size.height,
          insets.top, insets.right, insets.bottom, insets.left);
    euv_ios_set_safe_area(_handle, (float)insets.top, (float)insets.right, (float)insets.bottom, (float)insets.left);
}

- (void)safeAreaInsetsDidChange {
    [super safeAreaInsetsDidChange];
    [self syncSafeArea];
    if (_hasPresentedFirstFrame) {
        [self presentFrameWithDt:[self nominalFrameDt] force:YES];
    }
}

- (void)didMoveToWindow {
    [super didMoveToWindow];
    if (!self.window && _handle) {
        euv_ios_touch_cancel(_handle, 0);
        return;
    }
    if (self.window.screen) {
        NSInteger maxHz = self.window.screen.maximumFramesPerSecond;
        if (maxHz >= 60 && fabs((float)maxHz - _targetRefreshHz) > 0.5f) {
            _targetRefreshHz = (float)maxHz;
            if (_handle) {
                euv_ios_update_refresh_rate(_handle, _targetRefreshHz);
            }
            if (_displayLink) {
                if (@available(iOS 15.0, *)) {
                    float maxRangeHz = fmaxf(_targetRefreshHz, 480.0f);
                    _displayLink.preferredFrameRateRange = CAFrameRateRangeMake(60.0f, maxRangeHz, _targetRefreshHz);
                } else {
                    _displayLink.preferredFramesPerSecond = (NSInteger)_targetRefreshHz;
                }
            }
        }
    }
    [self syncViewportScaleAndBounds];
}

- (void)syncViewportScaleAndBounds {
    if (!_handle) return;
    if (self.window) {
        CGRect wb = self.window.bounds;
        if (wb.size.width > 0 && wb.size.height > 0 && !CGRectEqualToRect(self.frame, wb)) {
            [super setFrame:wb];
        }
    }
    if (self.bounds.size.width <= 0 || self.bounds.size.height <= 0) return;
    CGFloat rawScale = self.traitCollection.displayScale > 0
        ? self.traitCollection.displayScale
        : (self.window.screen.scale > 0 ? self.window.screen.scale : UIScreen.mainScreen.scale);
    CGFloat scale = fmin(4.5, rawScale);
    uint32_t physW = (uint32_t)llround(self.bounds.size.width * scale);
    uint32_t physH = (uint32_t)llround(self.bounds.size.height * scale);
    BOOL geomChanged = (physW != _lastPhysW) || (physH != _lastPhysH) || (fabs(scale - _lastScale) > 0.01);
    if (!geomChanged && _hasPresentedFirstFrame) {
        [self syncSafeArea];
        return;
    }
    _lastLogicalW = self.bounds.size.width;
    _lastLogicalH = self.bounds.size.height;
    _lastScale = scale;
    _lastPhysW = physW;
    _lastPhysH = physH;
    self.layer.contentsScale = scale;
    if ([self.layer isKindOfClass:[CAMetalLayer class]]) {
        CAMetalLayer *ml = (CAMetalLayer *)self.layer;
        ml.contentsScale = scale;
        ml.drawableSize = CGSizeMake(physW, physH);
    }
    euv_ios_resize(_handle, physW, physH, (float)scale);
    [self syncSafeArea];
    if (_hasPresentedFirstFrame) {
        [self presentFrameWithDt:[self nominalFrameDt] force:YES];
    }
}

- (void)layoutSubviews {
    [super layoutSubviews];
    [self syncViewportScaleAndBounds];
    if (!_hasPresentedFirstFrame && self.window && self.bounds.size.width > 0 && self.bounds.size.height > 0) {
        _hasPresentedFirstFrame = YES;
        [self presentFrameWithDt:[self nominalFrameDt] force:YES];
    }
}

- (void)setBounds:(CGRect)bounds {
    [super setBounds:bounds];
    if (_hasPresentedFirstFrame) {
        [self syncViewportScaleAndBounds];
    }
}

- (void)setFrame:(CGRect)frame {
    [super setFrame:frame];
    if (_hasPresentedFirstFrame) {
        [self syncViewportScaleAndBounds];
    }
}

- (void)onDisplayLink:(CADisplayLink *)link {
    CFTimeInterval now = link.timestamp;
    if (_handle) {
        euv_ios_record_display_link(_handle, (double)now, (double)link.targetTimestamp);
    }
    float fallbackHz = _targetRefreshHz > 0.0f ? _targetRefreshHz : 60.0f;
    float dt = (_lastTimestamp > 0.0) ? (float)(now - _lastTimestamp) : (1.0f / fallbackHz);
    _lastTimestamp = now;
    CGFloat curW = self.window && self.window.bounds.size.width > 0 ? self.window.bounds.size.width : self.bounds.size.width;
    CGFloat curH = self.window && self.window.bounds.size.height > 0 ? self.window.bounds.size.height : self.bounds.size.height;
    CGFloat rawScale = self.traitCollection.displayScale > 0
        ? self.traitCollection.displayScale
        : (self.window.screen.scale > 0 ? self.window.screen.scale : UIScreen.mainScreen.scale);
    CGFloat curScale = fmin(4.5, rawScale);
    if (fabs(curW - _lastLogicalW) > 0.5 || fabs(curH - _lastLogicalH) > 0.5 || fabs(curScale - _lastScale) > 0.01) {
        [self syncViewportScaleAndBounds];
        return;
    }
    if (!_hasPresentedFirstFrame && self.window && curW > 0 && curH > 0) {
        _hasPresentedFirstFrame = YES;
        [self presentFrameWithDt:dt force:YES];
        return;
    }
    [self presentFrameWithDt:dt force:NO];
}

- (id<MTLBuffer>)acquireDirectInstanceBufferForBytes:(NSUInteger)neededBytes {
    NSUInteger allocBytes = neededBytes < 4096 ? 4096 : neededBytes;
    uint32_t slot = _stagingSlot % 3u;
    _stagingSlot += 1u;
    id<MTLBuffer> current = (slot == 0u) ? _directInstanceBuf0 : ((slot == 1u) ? _directInstanceBuf1 : _directInstanceBuf2);
    if (!current || current.length < allocBytes) {
        NSUInteger grow = allocBytes;
        if (current && current.length * 2 > grow) {
            grow = current.length * 2;
        }
        current = [_metalDevice newBufferWithLength:grow options:MTLResourceStorageModeShared];
        if (slot == 0u) {
            _directInstanceBuf0 = current;
        } else if (slot == 1u) {
            _directInstanceBuf1 = current;
        } else {
            _directInstanceBuf2 = current;
        }
    }
    return current;
}

- (BOOL)presentMetalDirectFrame:(const EuvIosDirectFrameDesc *)frame {
    if (!frame || !_metalDevice || !_metalQueue || !_directUiPipeline || ![self.layer isKindOfClass:[CAMetalLayer class]]) {
        return NO;
    }
    uint32_t w = frame->viewport_w;
    uint32_t h = frame->viewport_h;
    if (w == 0 || h == 0) {
        return NO;
    }
    CAMetalLayer *ml = (CAMetalLayer *)self.layer;
    if ((uint32_t)llround(ml.drawableSize.width) != w || (uint32_t)llround(ml.drawableSize.height) != h) {
        ml.drawableSize = CGSizeMake(w, h);
    }
    if (_inFlightSemaphore) {
        dispatch_semaphore_wait(_inFlightSemaphore, DISPATCH_TIME_FOREVER);
    }
    if (frame->glyph_r8_ptr && frame->glyph_r8_w > 0 && frame->glyph_r8_h > 0) {
        if (!_glyphR8Tex || _glyphR8Tex.width != frame->glyph_r8_w || _glyphR8Tex.height != frame->glyph_r8_h) {
            MTLTextureDescriptor *gd = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatR8Unorm
                                                                                          width:frame->glyph_r8_w
                                                                                         height:frame->glyph_r8_h
                                                                                      mipmapped:NO];
            gd.usage = MTLTextureUsageShaderRead;
            gd.storageMode = MTLStorageModeShared;
            _glyphR8Tex = [_metalDevice newTextureWithDescriptor:gd];
        }
        if (_glyphR8Tex) {
            [_glyphR8Tex replaceRegion:MTLRegionMake2D(0, 0, frame->glyph_r8_w, frame->glyph_r8_h)
                           mipmapLevel:0
                             withBytes:frame->glyph_r8_ptr
                           bytesPerRow:frame->glyph_r8_w];
        }
    }
    if (frame->image_rgba8_ptr && frame->image_rgba8_w > 0 && frame->image_rgba8_h > 0) {
        if (!_imageTex || _imageTex.width != frame->image_rgba8_w || _imageTex.height != frame->image_rgba8_h) {
            MTLTextureDescriptor *idsc = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm
                                                                                            width:frame->image_rgba8_w
                                                                                           height:frame->image_rgba8_h
                                                                                        mipmapped:NO];
            idsc.usage = MTLTextureUsageShaderRead;
            idsc.storageMode = MTLStorageModeShared;
            _imageTex = [_metalDevice newTextureWithDescriptor:idsc];
        }
        if (_imageTex) {
            [_imageTex replaceRegion:MTLRegionMake2D(0, 0, frame->image_rgba8_w, frame->image_rgba8_h)
                         mipmapLevel:0
                           withBytes:frame->image_rgba8_ptr
                         bytesPerRow:(NSUInteger)frame->image_rgba8_w * 4];
        }
    }
    NSUInteger primBytes = (NSUInteger)frame->primitives_len * 64u;
    id<MTLBuffer> instBuf = nil;
    if (primBytes > 0 && frame->primitives_ptr) {
        instBuf = [self acquireDirectInstanceBufferForBytes:primBytes];
        if (!instBuf || !instBuf.contents) {
            if (_inFlightSemaphore) dispatch_semaphore_signal(_inFlightSemaphore);
            return NO;
        }
        memcpy(instBuf.contents, frame->primitives_ptr, primBytes);
    }
    id<CAMetalDrawable> drawable = [ml nextDrawable];
    if (!drawable || !drawable.texture) {
        if (_inFlightSemaphore) dispatch_semaphore_signal(_inFlightSemaphore);
        return NO;
    }
    NSUInteger drawW = drawable.texture.width;
    NSUInteger drawH = drawable.texture.height;
    MTLRenderPassDescriptor *rpd = [MTLRenderPassDescriptor renderPassDescriptor];
    rpd.colorAttachments[0].texture = drawable.texture;
    rpd.colorAttachments[0].loadAction = MTLLoadActionClear;
    rpd.colorAttachments[0].storeAction = MTLStoreActionStore;
    rpd.colorAttachments[0].clearColor = MTLClearColorMake(
        frame->clear_rgba[0],
        frame->clear_rgba[1],
        frame->clear_rgba[2],
        frame->clear_rgba[3]
    );
    id<MTLCommandBuffer> cmd = [_metalQueue commandBuffer];
    if (!cmd) {
        if (_inFlightSemaphore) dispatch_semaphore_signal(_inFlightSemaphore);
        return NO;
    }
    id<MTLRenderCommandEncoder> enc = [cmd renderCommandEncoderWithDescriptor:rpd];
    if (enc && instBuf && frame->ranges_ptr && frame->ranges_len > 0) {
        [enc setRenderPipelineState:_directUiPipeline];
        [enc setVertexBuffer:instBuf offset:0 atIndex:0];
        if (_glyphR8Tex) [enc setFragmentTexture:_glyphR8Tex atIndex:0];
        if (_glyphRgba8Tex) [enc setFragmentTexture:_glyphRgba8Tex atIndex:1];
        if (_imageTex) [enc setFragmentTexture:_imageTex atIndex:2];
        if (_externalTex) [enc setFragmentTexture:_externalTex atIndex:3];
        for (size_t i = 0; i < frame->ranges_len; ++i) {
            EuvIosBatchRange r = frame->ranges_ptr[i];
            if (r.instance_count == 0) continue;
            EuvIosLayerUniform u = { (float)drawW, (float)drawH, r.scroll_x, r.scroll_y };
            [enc setVertexBytes:&u length:sizeof(EuvIosLayerUniform) atIndex:1];
            NSUInteger sx = r.scissor_x < drawW ? r.scissor_x : (drawW > 0 ? drawW - 1 : 0);
            NSUInteger sy = r.scissor_y < drawH ? r.scissor_y : (drawH > 0 ? drawH - 1 : 0);
            NSUInteger sw = r.scissor_w;
            if (sx + sw > drawW) sw = drawW - sx;
            if (sw == 0) sw = 1;
            NSUInteger sh = r.scissor_h;
            if (sy + sh > drawH) sh = drawH - sy;
            if (sh == 0) sh = 1;
            MTLScissorRect sc = { sx, sy, sw, sh };
            [enc setScissorRect:sc];
            [enc drawPrimitives:MTLPrimitiveTypeTriangle
                    vertexStart:0
                    vertexCount:6
                  instanceCount:r.instance_count
                   baseInstance:r.base_instance];
        }
    }
    [enc endEncoding];
    __weak EuvCanvasView *weakSelf = self;
#if !TARGET_OS_SIMULATOR
    if ([drawable respondsToSelector:@selector(addPresentedHandler:)]) {
        [(id<MTLDrawable>)drawable addPresentedHandler:^(id<MTLDrawable> _Nonnull presentedDrawable) {
            double presentedSec = (double)presentedDrawable.presentedTime;
            dispatch_async(dispatch_get_main_queue(), ^{
                EuvCanvasView *strongSelf = weakSelf;
                if (strongSelf && strongSelf.handle) {
                    euv_ios_record_metal_presented(strongSelf.handle, presentedSec, 0);
                }
            });
        }];
    }
#else
    dispatch_async(dispatch_get_main_queue(), ^{
        EuvCanvasView *strongSelf = weakSelf;
        if (strongSelf && strongSelf.handle) {
            euv_ios_record_metal_presented(strongSelf.handle, 0.0, 0);
        }
    });
#endif
    dispatch_semaphore_t sem = _inFlightSemaphore;
    [cmd addCompletedHandler:^(id<MTLCommandBuffer> _Nonnull buf) {
        uint64_t execUs = 0;
        if (buf.GPUEndTime > buf.GPUStartTime) {
            execUs = (uint64_t)((buf.GPUEndTime - buf.GPUStartTime) * 1000000.0);
        }
        BOOL gpuErr = (buf.status == MTLCommandBufferStatusError);
        if (sem) dispatch_semaphore_signal(sem);
        if (gpuErr || execUs > 0) {
            dispatch_async(dispatch_get_main_queue(), ^{
                EuvCanvasView *strongSelf = weakSelf;
                if (!strongSelf || !strongSelf.handle) return;
                if (gpuErr) {
                    euv_ios_handle_metal_fault(strongSelf.handle, 0);
                } else {
                    euv_ios_record_metal_presented(strongSelf.handle, 0.0, execUs);
                }
            });
        }
    }];
    [cmd presentDrawable:drawable];
    [cmd commit];
    return YES;
}

- (BOOL)presentMetalUploadPixels:(const uint8_t *)pixels
                           width:(uint32_t)w
                          height:(uint32_t)h
                           rects:(const EuvIosDirtyRect *)rects
                       rectCount:(size_t)rectCount
                        strategy:(int32_t)strategy {
    if (!_metalDevice || !_metalQueue || !_blitPipeline || ![self.layer isKindOfClass:[CAMetalLayer class]]) {
        return NO;
    }
    CAMetalLayer *ml = (CAMetalLayer *)self.layer;
    if ((uint32_t)llround(ml.drawableSize.width) != w || (uint32_t)llround(ml.drawableSize.height) != h) {
        ml.drawableSize = CGSizeMake(w, h);
    }
    if (_inFlightSemaphore) {
        dispatch_semaphore_wait(_inFlightSemaphore, DISPATCH_TIME_FOREVER);
    }
    BOOL resized = (!_uploadTex || _stagingW != w || _stagingH != h);
    if (resized) {
        MTLTextureDescriptor *desc = [MTLTextureDescriptor texture2DDescriptorWithPixelFormat:MTLPixelFormatRGBA8Unorm
                                                                                        width:w
                                                                                       height:h
                                                                                    mipmapped:NO];
        desc.usage = MTLTextureUsageShaderRead;
        desc.storageMode = MTLStorageModeShared;
        _uploadTex = [_metalDevice newTextureWithDescriptor:desc];
        _stagingW = w;
        _stagingH = h;
    }
    if (!_uploadTex) {
        if (_inFlightSemaphore) dispatch_semaphore_signal(_inFlightSemaphore);
        return NO;
    }
    NSUInteger rowBytes = (NSUInteger)w * 4;
    if (resized || strategy == 3 || !rects || rectCount == 0) {
        [_uploadTex replaceRegion:MTLRegionMake2D(0, 0, w, h)
                      mipmapLevel:0
                        withBytes:pixels
                      bytesPerRow:rowBytes];
    } else {
        for (size_t i = 0; i < rectCount; ++i) {
            EuvIosDirtyRect r = rects[i];
            if (r.width == 0 || r.height == 0 || r.x >= w || r.y >= h) continue;
            uint32_t cw = (r.x + r.width > w) ? (w - r.x) : r.width;
            uint32_t ch = (r.y + r.height > h) ? (h - r.y) : r.height;
            size_t byteOff = ((size_t)r.y * (size_t)w + (size_t)r.x) * 4u;
            [_uploadTex replaceRegion:MTLRegionMake2D(r.x, r.y, cw, ch)
                          mipmapLevel:0
                            withBytes:pixels + byteOff
                          bytesPerRow:rowBytes];
        }
    }
    id<CAMetalDrawable> drawable = [ml nextDrawable];
    if (!drawable || !drawable.texture || drawable.texture.width != w || drawable.texture.height != h) {
        if (_inFlightSemaphore) dispatch_semaphore_signal(_inFlightSemaphore);
        return NO;
    }
    MTLRenderPassDescriptor *rpd = [MTLRenderPassDescriptor renderPassDescriptor];
    rpd.colorAttachments[0].texture = drawable.texture;
    rpd.colorAttachments[0].loadAction = MTLLoadActionDontCare;
    rpd.colorAttachments[0].storeAction = MTLStoreActionStore;
    id<MTLCommandBuffer> cmd = [_metalQueue commandBuffer];
    if (!cmd) {
        if (_inFlightSemaphore) dispatch_semaphore_signal(_inFlightSemaphore);
        return NO;
    }
    id<MTLRenderCommandEncoder> enc = [cmd renderCommandEncoderWithDescriptor:rpd];
    if (!enc) {
        if (_inFlightSemaphore) dispatch_semaphore_signal(_inFlightSemaphore);
        return NO;
    }
    [enc setRenderPipelineState:_blitPipeline];
    [enc setFragmentTexture:_uploadTex atIndex:0];
    [enc drawPrimitives:MTLPrimitiveTypeTriangle vertexStart:0 vertexCount:3];
    [enc endEncoding];
    __weak EuvCanvasView *weakSelf = self;
#if !TARGET_OS_SIMULATOR
    if ([drawable respondsToSelector:@selector(addPresentedHandler:)]) {
        [(id<MTLDrawable>)drawable addPresentedHandler:^(id<MTLDrawable> _Nonnull presentedDrawable) {
            double presentedSec = (double)presentedDrawable.presentedTime;
            dispatch_async(dispatch_get_main_queue(), ^{
                EuvCanvasView *strongSelf = weakSelf;
                if (strongSelf && strongSelf.handle) {
                    euv_ios_record_metal_presented(strongSelf.handle, presentedSec, 0);
                }
            });
        }];
    }
#else
    dispatch_async(dispatch_get_main_queue(), ^{
        EuvCanvasView *strongSelf = weakSelf;
        if (strongSelf && strongSelf.handle) {
            euv_ios_record_metal_presented(strongSelf.handle, 0.0, 0);
        }
    });
#endif
    dispatch_semaphore_t sem = _inFlightSemaphore;
    if (sem) {
        [cmd addCompletedHandler:^(id<MTLCommandBuffer> _Nonnull buf) {
            (void)buf;
            dispatch_semaphore_signal(sem);
        }];
    }
    [cmd presentDrawable:drawable];
    [cmd commit];
    return YES;
}

- (void)presentFrameWithDt:(float)dt force:(BOOL)force {
    if (!_handle) return;
    CFTimeInterval t0 = CACurrentMediaTime();
    uint32_t w = 0, h = 0;
    BOOL presented = NO;
    int32_t activePath = euv_ios_active_present_path(_handle);
    if (activePath == 0) {
        EuvIosDirectFrameDesc frameDesc;
        memset(&frameDesc, 0, sizeof(frameDesc));
        int32_t hasDirect = euv_ios_step_direct_gpu(_handle, dt, force ? 1 : 0, &frameDesc);
        if (hasDirect && frameDesc.viewport_w > 0 && frameDesc.viewport_h > 0) {
            w = frameDesc.viewport_w;
            h = frameDesc.viewport_h;
            if ([self presentMetalDirectFrame:&frameDesc]) {
                euv_ios_commit_direct_gpu_present(_handle, frameDesc.glyph_r8_rev);
                presented = YES;
            } else {
                activePath = euv_ios_handle_metal_fault(_handle, 3);
            }
        }
    }
    if (!presented && activePath != 0) {
        const uint8_t *pixels = NULL;
        const EuvIosDirtyRect *rects = NULL;
        size_t rectCount = 0;
        int32_t strategy = 3;
        int32_t hasFallback = euv_ios_step_upload_plan(
            _handle,
            dt,
            force ? 1 : 0,
            &pixels,
            &w,
            &h,
            &rects,
            &rectCount,
            &strategy
        );
        if (hasFallback && pixels && w > 0 && h > 0) {
            BOOL metalOk = NO;
            if (activePath == 1) {
                metalOk = [self presentMetalUploadPixels:pixels
                                                   width:w
                                                  height:h
                                                   rects:rects
                                               rectCount:rectCount
                                                strategy:strategy];
                if (!metalOk) {
                    activePath = euv_ios_handle_metal_fault(_handle, 3);
                }
            }
            if (metalOk) {
                euv_ios_commit_fallback_present(_handle, 1);
                presented = YES;
            } else {
                size_t bytes = (size_t)w * (size_t)h * 4;
                NSData *copyData = [NSData dataWithBytes:pixels length:bytes];
                CGDataProviderRef provider = CGDataProviderCreateWithCFData((__bridge CFDataRef)copyData);
                if (provider) {
                    CGBitmapInfo info = kCGBitmapByteOrder32Big | kCGImageAlphaLast;
                    CGImageRef img = CGImageCreate(w, h, 8, 32, (size_t)w * 4, _colorSpace, info, provider, NULL, false, kCGRenderingIntentDefault);
                    if (img) {
                        self.layer.contents = (__bridge id)img;
                        self.layer.contentsGravity = kCAGravityResize;
                        CGImageRelease(img);
                        euv_ios_commit_fallback_present(_handle, 0);
                        presented = YES;
                    }
                    CGDataProviderRelease(provider);
                }
            }
        }
    }
    if (presented) {
        double renderMs = (CACurrentMediaTime() - t0) * 1000.0;
        _renderedFrames += 1;
        _accumRenderMs += renderMs;
        if (renderMs > _maxRenderMs) _maxRenderMs = renderMs;
        double budgetMs = 1000.0 / (_targetRefreshHz > 0.0f ? _targetRefreshHz : 60.0f);
        if (renderMs > budgetMs) _droppedFrames += 1;
        if (_renderedFrames % 60 == 0) {
            double avg = _accumRenderMs / 60.0;
            NSLog(@"[euv-fps] ios rendered=%llu path=%d cpu_mirror=%d upload_strategy=%d upload_bytes=%llu timing_src=%d avg=%.2fms max=%.2fms dropped=%llu target=%.0fHz res=%ux%u",
                _renderedFrames,
                euv_ios_active_present_path(_handle),
                euv_ios_cpu_mirror_active(_handle),
                euv_ios_upload_strategy(_handle),
                euv_ios_last_upload_bytes(_handle),
                euv_ios_timing_source(_handle),
                avg,
                _maxRenderMs,
                _droppedFrames,
                _targetRefreshHz,
                w,
                h);
            _accumRenderMs = 0.0;
            _maxRenderMs = 0.0;
        }
    }
}

- (void)syncLiveTouchesFromEvent:(UIEvent *)event forceInclude:(NSSet<UITouch *> *)forced {
    if (!_handle) return;
    uint64_t liveIds[32];
    size_t count = 0;
    if (event) {
        for (UITouch *t in event.allTouches) {
            UITouchPhase phase = t.phase;
            if ((phase == UITouchPhaseBegan || phase == UITouchPhaseMoved || phase == UITouchPhaseStationary) && count < 32) {
                liveIds[count++] = (uint64_t)(uintptr_t)t;
            }
        }
    }
    if (forced) {
        for (UITouch *t in forced) {
            uint64_t tid = (uint64_t)(uintptr_t)t;
            BOOL present = NO;
            for (size_t i = 0; i < count; i++) {
                if (liveIds[i] == tid) {
                    present = YES;
                    break;
                }
            }
            if (!present && count < 32) {
                liveIds[count++] = tid;
            }
        }
    }
    euv_ios_touch_sync(_handle, liveIds, count);
}

- (void)touchesBegan:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
    if (!_handle) return;
    for (UITouch *t in touches) {
        CGPoint p = [t locationInView:self];
        euv_ios_touch_down(_handle, (uint64_t)(uintptr_t)t, (float)p.x, (float)p.y);
    }
    [self syncLiveTouchesFromEvent:event forceInclude:touches];
}

- (void)touchesMoved:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
    if (!_handle) return;
    for (UITouch *t in touches) {
        CGPoint p = [t locationInView:self];
        euv_ios_touch_move(_handle, (uint64_t)(uintptr_t)t, (float)p.x, (float)p.y);
    }
    [self syncLiveTouchesFromEvent:event forceInclude:touches];
}

- (void)touchesEnded:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
    if (!_handle) return;
    for (UITouch *t in touches) {
        CGPoint p = [t locationInView:self];
        euv_ios_touch_up(_handle, (uint64_t)(uintptr_t)t, (float)p.x, (float)p.y);
    }
    [self syncLiveTouchesFromEvent:event forceInclude:nil];
}

- (void)touchesCancelled:(NSSet<UITouch *> *)touches withEvent:(UIEvent *)event {
    if (!_handle) return;
    for (UITouch *t in touches) {
        euv_ios_touch_cancel(_handle, (uint64_t)(uintptr_t)t);
    }
    [self syncLiveTouchesFromEvent:event forceInclude:nil];
    BOOL anyLive = NO;
    if (event) {
        for (UITouch *t in event.allTouches) {
            UITouchPhase phase = t.phase;
            if (phase == UITouchPhaseBegan || phase == UITouchPhaseMoved || phase == UITouchPhaseStationary) {
                anyLive = YES;
                break;
            }
        }
    }
    if (!anyLive) {
        euv_ios_touch_cancel(_handle, 0);
    }
}

- (BOOL)canBecomeFirstResponder {
    return YES;
}

- (BOOL)hasText {
    return YES;
}

- (void)insertText:(NSString *)text {
    if (!_handle || text.length == 0) return;
    if ([text isEqualToString:@"\n"]) {
        euv_ios_key_down(_handle, 2);
        return;
    }
    const char *utf8 = [text UTF8String];
    if (utf8) {
        euv_ios_text_input(_handle, utf8);
    }
}

- (void)deleteBackward {
    if (!_handle) return;
    euv_ios_key_down(_handle, 1);
}

- (void)ensureEmbeddedWebView {
    if (_webContainerView && _embeddedWebView) return;
    _webContainerView = [[UIView alloc] initWithFrame:CGRectZero];
    _webContainerView.backgroundColor = [UIColor clearColor];
    _webContainerView.clipsToBounds = YES;
    _webContainerView.hidden = YES;
    _webContainerView.alpha = 0.0;
    _webContainerView.userInteractionEnabled = NO;

    WKWebViewConfiguration *cfg = [[WKWebViewConfiguration alloc] init];
    cfg.allowsInlineMediaPlayback = YES;
    cfg.websiteDataStore = [WKWebsiteDataStore defaultDataStore];
    _embeddedWebView = [[WKWebView alloc] initWithFrame:CGRectZero configuration:cfg];
    _embeddedWebView.navigationDelegate = self;
    _embeddedWebView.UIDelegate = self;
    _embeddedWebView.allowsBackForwardNavigationGestures = YES;
    _embeddedWebView.opaque = NO;
    _embeddedWebView.backgroundColor = [UIColor clearColor];
    _embeddedWebView.scrollView.backgroundColor = [UIColor clearColor];
    _embeddedWebView.scrollView.contentInsetAdjustmentBehavior = UIScrollViewContentInsetAdjustmentAutomatic;
    [_webContainerView addSubview:_embeddedWebView];

    _webProgressView = [[UIProgressView alloc] initWithProgressViewStyle:UIProgressViewStyleBar];
    _webProgressView.trackTintColor = [UIColor clearColor];
    _webProgressView.progressTintColor = [UIColor systemBlueColor];
    _webProgressView.hidden = YES;
    _webProgressView.progress = 0.0f;
    [_webContainerView addSubview:_webProgressView];

    [self addSubview:_webContainerView];
}

- (void)openEmbeddedWebViewUrl:(NSString *)urlString title:(NSString *)titleString {
    (void)titleString;
    NSURL *targetUrl = [NSURL URLWithString:urlString];
    NSString *scheme = targetUrl.scheme.lowercaseString;
    if (!targetUrl || !([scheme isEqualToString:@"https"] || [scheme isEqualToString:@"http"])) {
        return;
    }
    [self ensureEmbeddedWebView];
    _webSheetOpen = YES;
    [self bringSubviewToFront:_webContainerView];
    if (![_activeWebUrl isEqualToString:urlString]) {
        _webNavGeneration += 1;
        _activeWebUrl = [urlString copy];
        _embeddedWebView.backgroundColor = [UIColor clearColor];
        _embeddedWebView.scrollView.backgroundColor = [UIColor clearColor];
        _webProgressView.hidden = NO;
        [_webProgressView setProgress:0.20f animated:NO];
        NSMutableURLRequest *req = [NSMutableURLRequest requestWithURL:targetUrl
                                                           cachePolicy:NSURLRequestUseProtocolCachePolicy
                                                       timeoutInterval:20.0];
        [_embeddedWebView loadRequest:req];
    }
}

- (void)updateEmbeddedWebViewFrameX:(CGFloat)x y:(CGFloat)y width:(CGFloat)w height:(CGFloat)h alpha:(CGFloat)alpha {
    if (!_webSheetOpen || !_webContainerView || !_embeddedWebView) return;
    [CATransaction begin];
    [CATransaction setDisableActions:YES];
    if (w < 1.0 || h < 1.0 || alpha <= 0.005) {
        _webContainerView.hidden = YES;
        _webContainerView.alpha = 0.0;
        _webContainerView.userInteractionEnabled = NO;
    } else {
        _webContainerView.hidden = NO;
        _webContainerView.frame = CGRectMake(x, y, w, h);
        _webContainerView.alpha = alpha;
        _webContainerView.userInteractionEnabled = (alpha >= 0.98);
        _embeddedWebView.frame = _webContainerView.bounds;
        _webProgressView.frame = CGRectMake(0.0, 0.0, w, 2.5);
    }
    [CATransaction commit];
}

- (void)reloadEmbeddedWebViewFallbackUrl:(NSString *)fallbackUrl {
    if (!_webSheetOpen || !_embeddedWebView) return;
    _webNavGeneration += 1;
    _webProgressView.hidden = NO;
    [_webProgressView setProgress:0.20f animated:NO];
    if (_embeddedWebView.URL && ![[_embeddedWebView.URL.absoluteString lowercaseString] isEqualToString:@"about:blank"]) {
        [_embeddedWebView reload];
    } else if (fallbackUrl.length > 0) {
        _activeWebUrl = nil;
        [self openEmbeddedWebViewUrl:fallbackUrl title:@""];
    }
}

- (void)closeEmbeddedWebView {
    _webSheetOpen = NO;
    _webNavGeneration += 1;
    _activeWebUrl = nil;
    if (_webProgressView) {
        _webProgressView.hidden = YES;
        _webProgressView.progress = 0.0f;
    }
    if (_embeddedWebView) {
        [_embeddedWebView stopLoading];
        [_embeddedWebView loadHTMLString:@"" baseURL:nil];
        _embeddedWebView.backgroundColor = [UIColor clearColor];
        _embeddedWebView.scrollView.backgroundColor = [UIColor clearColor];
    }
    if (_webContainerView) {
        [CATransaction begin];
        [CATransaction setDisableActions:YES];
        _webContainerView.hidden = YES;
        _webContainerView.alpha = 0.0;
        _webContainerView.userInteractionEnabled = NO;
        [CATransaction commit];
    }
}

- (void)webView:(WKWebView *)webView decidePolicyForNavigationAction:(WKNavigationAction *)navigationAction decisionHandler:(void (^)(WKNavigationActionPolicy))decisionHandler {
    (void)webView;
    NSURL *url = navigationAction.request.URL;
    NSString *scheme = url.scheme.lowercaseString;
    if (!url || [scheme isEqualToString:@"https"] || [scheme isEqualToString:@"http"] || [scheme isEqualToString:@"about"] || [scheme isEqualToString:@"data"]) {
        decisionHandler(WKNavigationActionPolicyAllow);
        return;
    }
    [[UIApplication sharedApplication] openURL:url options:@{} completionHandler:nil];
    decisionHandler(WKNavigationActionPolicyCancel);
}

- (WKWebView *)webView:(WKWebView *)webView createWebViewWithConfiguration:(WKWebViewConfiguration *)configuration forNavigationAction:(WKNavigationAction *)navigationAction windowFeatures:(WKWindowFeatures *)windowFeatures {
    (void)configuration;
    (void)windowFeatures;
    if (navigationAction.targetFrame == nil && navigationAction.request.URL) {
        [webView loadRequest:navigationAction.request];
    }
    return nil;
}

- (void)webView:(WKWebView *)webView didStartProvisionalNavigation:(WKNavigation *)navigation {
    (void)navigation;
    if (!_webSheetOpen) return;
    if (webView.URL && [[webView.URL.absoluteString lowercaseString] isEqualToString:@"about:blank"]) return;
    if (_webProgressView) {
        _webProgressView.hidden = NO;
        [_webProgressView setProgress:0.35f animated:YES];
    }
}

- (void)webView:(WKWebView *)webView didCommitNavigation:(WKNavigation *)navigation {
    (void)navigation;
    if (!_webSheetOpen) return;
    if (webView.URL && [[webView.URL.absoluteString lowercaseString] isEqualToString:@"about:blank"]) return;
    webView.backgroundColor = [UIColor systemBackgroundColor];
    webView.scrollView.backgroundColor = [UIColor systemBackgroundColor];
    if (_webProgressView) {
        [_webProgressView setProgress:0.75f animated:YES];
    }
}

- (void)webView:(WKWebView *)webView didFinishNavigation:(WKNavigation *)navigation {
    (void)navigation;
    if (!_webSheetOpen) return;
    if (webView.URL && [[webView.URL.absoluteString lowercaseString] isEqualToString:@"about:blank"]) return;
    if (_webProgressView) {
        NSUInteger finishedGen = _webNavGeneration;
        [_webProgressView setProgress:1.0f animated:YES];
        __weak EuvCanvasView *weakSelf = self;
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(0.18 * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
            EuvCanvasView *strongSelf = weakSelf;
            if (strongSelf && strongSelf.webProgressView && strongSelf.webNavGeneration == finishedGen) {
                strongSelf.webProgressView.hidden = YES;
                strongSelf.webProgressView.progress = 0.0f;
            }
        });
    }
}

- (void)presentWebViewError:(NSError *)error inWebView:(WKWebView *)webView {
    if (!error || error.code == NSURLErrorCancelled) {
        return;
    }
    if (_webProgressView) {
        _webProgressView.hidden = YES;
        _webProgressView.progress = 0.0f;
    }
    if (!_webSheetOpen) return;
    webView.backgroundColor = [UIColor systemBackgroundColor];
    webView.scrollView.backgroundColor = [UIColor systemBackgroundColor];
    NSString *failedUrl = _activeWebUrl ?: @"";
    NSString *escUrl = [[failedUrl stringByReplacingOccurrencesOfString:@"&" withString:@"&amp;"]
        stringByReplacingOccurrencesOfString:@"<" withString:@"&lt;"];
    NSString *escMsg = [[error.localizedDescription ?: @"Unable to load webpage." stringByReplacingOccurrencesOfString:@"&" withString:@"&amp;"]
        stringByReplacingOccurrencesOfString:@"<" withString:@"&lt;"];
    NSString *jsUrl = [failedUrl stringByReplacingOccurrencesOfString:@"'" withString:@"\\'"];
    NSString *html = [NSString stringWithFormat:
        @"<!doctype html><html><head><meta name='viewport' content='width=device-width,initial-scale=1'>"
         "<style>:root{color-scheme:light dark}body{margin:0;padding:24px;font-family:-apple-system,sans-serif;background:Canvas;color:CanvasText}"
         ".card{border:1px solid rgba(127,127,127,.25);border-radius:12px;padding:18px;max-width:480px}"
         "h3{margin:0 0 8px;font-size:16px}p{margin:0 0 12px;font-size:13px;opacity:.78;word-break:break-all}"
         "button{border:0;border-radius:8px;padding:9px 16px;font-size:13px;font-weight:600;background:#2563eb;color:#fff}</style>"
         "</head><body><div class='card'><h3>Page Load Failed</h3><p>%@</p><p>%@</p>"
         "<button onclick=\"window.location.href='%@'\">Retry</button></div></body></html>",
        escMsg, escUrl, jsUrl];
    [webView loadHTMLString:html baseURL:nil];
}

- (void)webView:(WKWebView *)webView didFailProvisionalNavigation:(WKNavigation *)navigation withError:(NSError *)error {
    (void)navigation;
    [self presentWebViewError:error inWebView:webView];
}

- (void)webView:(WKWebView *)webView didFailNavigation:(WKNavigation *)navigation withError:(NSError *)error {
    (void)navigation;
    [self presentWebViewError:error inWebView:webView];
}

- (void)webViewWebContentProcessDidTerminate:(WKWebView *)webView {
    if (_webSheetOpen && _activeWebUrl.length > 0) {
        [webView reload];
    }
}

@end

@implementation EuvViewController

- (void)loadView {
    gEuvActiveViewController = self;
    CGRect initialFrame = UIScreen.mainScreen.bounds;
    self.canvasView = [[EuvCanvasView alloc] initWithFrame:initialFrame];
    self.canvasView.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    self.view = self.canvasView;
}

- (void)applyImmersiveFullscreen:(BOOL)enabled {
    self.immersiveFullscreen = enabled;
    self.canvasView.immersiveFullscreen = enabled;
    [self setNeedsStatusBarAppearanceUpdate];
    [self setNeedsUpdateOfHomeIndicatorAutoHidden];
    [self setNeedsUpdateOfScreenEdgesDeferringSystemGestures];
    [self.canvasView syncSafeArea];
    [self.canvasView presentFrameWithDt:(1.0f / (self.canvasView.targetRefreshHz > 0.0f ? self.canvasView.targetRefreshHz : 60.0f)) force:YES];
}

- (BOOL)prefersStatusBarHidden {
    return self.immersiveFullscreen;
}

- (BOOL)prefersHomeIndicatorAutoHidden {
    return self.immersiveFullscreen;
}

- (UIRectEdge)preferredScreenEdgesDeferringSystemGestures {
    return UIRectEdgeAll;
}

- (UIStatusBarAnimation)preferredStatusBarUpdateAnimation {
    return UIStatusBarAnimationFade;
}

- (void)viewSafeAreaInsetsDidChange {
    [super viewSafeAreaInsetsDidChange];
    [self.canvasView syncSafeArea];
}

- (void)viewDidAppear:(BOOL)animated {
    [super viewDidAppear:animated];
    [self setNeedsUpdateOfScreenEdgesDeferringSystemGestures];
    [self.canvasView syncViewportScaleAndBounds];
}

- (void)viewDidLayoutSubviews {
    [super viewDidLayoutSubviews];
    [self.canvasView syncViewportScaleAndBounds];
}

- (void)viewWillTransitionToSize:(CGSize)size withTransitionCoordinator:(id<UIViewControllerTransitionCoordinator>)coordinator {
    [super viewWillTransitionToSize:size withTransitionCoordinator:coordinator];
    [coordinator animateAlongsideTransition:^(id<UIViewControllerTransitionCoordinatorContext> ctx) {
        [self.canvasView syncViewportScaleAndBounds];
    } completion:^(id<UIViewControllerTransitionCoordinatorContext> ctx) {
        [self setNeedsUpdateOfScreenEdgesDeferringSystemGestures];
        [self.canvasView syncViewportScaleAndBounds];
    }];
}

@end

@interface EuvSceneDelegate : UIResponder <UIWindowSceneDelegate>
@property (nonatomic, strong) UIWindow *window;
@end

@implementation EuvSceneDelegate

- (void)syncWindowGeometry:(UIWindowScene *)windowScene {
    (void)windowScene;
    if (!self.window) return;
    [self.window layoutIfNeeded];
    if ([self.window.rootViewController isKindOfClass:[EuvViewController class]]) {
        EuvViewController *vc = (EuvViewController *)self.window.rootViewController;
        [vc setNeedsUpdateOfScreenEdgesDeferringSystemGestures];
        [vc.canvasView syncViewportScaleAndBounds];
    }
}

static void euvSyncHotUpdateEnvKey(const char *envKey, NSString *defaultsKey) {
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    const char *cur = getenv(envKey);
    if (cur != NULL && cur[0] != '\0') {
        NSString *val = [NSString stringWithUTF8String:cur];
        if (val.length > 0) {
            [defaults setObject:val forKey:defaultsKey];
        }
    } else {
        NSString *saved = [defaults stringForKey:defaultsKey];
        if (saved.length > 0) {
            setenv(envKey, [saved UTF8String], 1);
        }
    }
}

static void euvApplyHotUpdateBootstrapConfig(void) {
    NSArray<NSString *> *caches = NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES);
    NSString *baseCache = caches.firstObject ?: NSTemporaryDirectory();
    NSString *otaDir = [baseCache stringByAppendingPathComponent:@"euv-ota"];
    [[NSFileManager defaultManager] createDirectoryAtPath:otaDir
                              withIntermediateDirectories:YES
                                               attributes:nil
                                                    error:nil];
    setenv("EUV_UPDATE_CACHE_DIR", [otaDir UTF8String], 0);
    euvSyncHotUpdateEnvKey("EUV_UPDATE_URL", @"euv_ota_server_url");
    euvSyncHotUpdateEnvKey("EUV_PROXY_URL", @"euv_ota_proxy_url");
    euvSyncHotUpdateEnvKey("EUV_UPDATE_CHANNEL", @"euv_ota_channel");
}

static void euvPersistHotUpdateDeepLinkConfig(NSURL *url) {
    if (!url) return;
    if (![[url.scheme lowercaseString] isEqualToString:@"euv"]) return;
    if (![[url.host lowercaseString] isEqualToString:@"hot-update"]) return;
    NSURLComponents *comps = [NSURLComponents componentsWithURL:url resolvingAgainstBaseURL:NO];
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    for (NSURLQueryItem *item in comps.queryItems) {
        NSString *name = [item.name lowercaseString];
        NSString *val = item.value ?: @"";
        if ([name isEqualToString:@"server"]) {
            if (val.length > 0) {
                [defaults setObject:val forKey:@"euv_ota_server_url"];
                setenv("EUV_UPDATE_URL", [val UTF8String], 1);
            } else {
                [defaults removeObjectForKey:@"euv_ota_server_url"];
                unsetenv("EUV_UPDATE_URL");
            }
        } else if ([name isEqualToString:@"proxy"]) {
            if (val.length > 0) {
                [defaults setObject:val forKey:@"euv_ota_proxy_url"];
                setenv("EUV_PROXY_URL", [val UTF8String], 1);
            } else {
                [defaults removeObjectForKey:@"euv_ota_proxy_url"];
                unsetenv("EUV_PROXY_URL");
            }
        } else if ([name isEqualToString:@"channel"] && val.length > 0) {
            [defaults setObject:val forKey:@"euv_ota_channel"];
            setenv("EUV_UPDATE_CHANNEL", [val UTF8String], 1);
        }
    }
    [defaults synchronize];
}

- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session options:(UISceneConnectionOptions *)connectionOptions {
    if (![scene isKindOfClass:[UIWindowScene class]]) return;
    euvApplyHotUpdateBootstrapConfig();
    if (connectionOptions && connectionOptions.URLContexts.count > 0) {
        for (UIOpenURLContext *ctx in connectionOptions.URLContexts) {
            euvPersistHotUpdateDeepLinkConfig(ctx.URL);
        }
    }
    UIWindowScene *windowScene = (UIWindowScene *)scene;
    if (UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad && windowScene.sizeRestrictions != nil) {
        windowScene.sizeRestrictions.minimumSize = CGSizeMake(320.0, 320.0);
        windowScene.sizeRestrictions.maximumSize = CGSizeMake(CGFLOAT_MAX, CGFLOAT_MAX);
    }
    self.window = [[UIWindow alloc] initWithWindowScene:windowScene];
    self.window.backgroundColor = [UIColor systemBackgroundColor];
    self.window.rootViewController = [[EuvViewController alloc] init];
    [self.window makeKeyAndVisible];
    [self syncWindowGeometry:windowScene];
    if (connectionOptions && connectionOptions.URLContexts.count > 0) {
        [self scene:scene openURLContexts:connectionOptions.URLContexts];
    }
}

- (void)sceneWillEnterForeground:(UIScene *)scene {
    (void)scene;
    if (self.window && [self.window.rootViewController isKindOfClass:[EuvViewController class]]) {
        EuvViewController *vc = (EuvViewController *)self.window.rootViewController;
        if (vc.canvasView) {
            [vc.canvasView ensureLiveSession];
            if (vc.canvasView.handle) {
                [vc.canvasView setDisplayLinkPaused:NO];
                euv_ios_system_lifecycle(vc.canvasView.handle, 1);
                euv_ios_system_lifecycle(vc.canvasView.handle, 3);
                [vc.canvasView syncViewportScaleAndBounds];
                [vc.canvasView syncSafeArea];
                [vc.canvasView syncThemeTrait];
            }
        }
    }
}

- (void)sceneDidBecomeActive:(UIScene *)scene {
    if ([scene isKindOfClass:[UIWindowScene class]]) {
        [self syncWindowGeometry:(UIWindowScene *)scene];
    }
    if (self.window && [self.window.rootViewController isKindOfClass:[EuvViewController class]]) {
        EuvViewController *vc = (EuvViewController *)self.window.rootViewController;
        if (vc.canvasView) {
            [vc.canvasView ensureLiveSession];
            if (vc.canvasView.handle) {
                [vc.canvasView setDisplayLinkPaused:NO];
                [vc.canvasView startDeviceMotionUpdates];
                euv_ios_system_lifecycle(vc.canvasView.handle, 3);
                euv_ios_focus(vc.canvasView.handle, 1);
                [vc.canvasView syncSafeArea];
            }
        }
    }
}

- (void)sceneDidDisconnect:(UIScene *)scene {
    (void)scene;
    if (self.window && [self.window.rootViewController isKindOfClass:[EuvViewController class]]) {
        EuvViewController *vc = (EuvViewController *)self.window.rootViewController;
        if (vc.canvasView) {
            [vc.canvasView shutdownSession];
        }
        if (gEuvActiveViewController == vc) {
            gEuvActiveViewController = nil;
        }
    }
    self.window = nil;
}

- (void)sceneWillResignActive:(UIScene *)scene {
    (void)scene;
    if (self.window && [self.window.rootViewController isKindOfClass:[EuvViewController class]]) {
        EuvViewController *vc = (EuvViewController *)self.window.rootViewController;
        if (vc.canvasView && vc.canvasView.handle) {
            euv_ios_touch_cancel(vc.canvasView.handle, 0);
            euv_ios_focus(vc.canvasView.handle, 0);
            euv_ios_system_lifecycle(vc.canvasView.handle, 4);
        }
    }
}

- (void)sceneDidEnterBackground:(UIScene *)scene {
    (void)scene;
    if (self.window && [self.window.rootViewController isKindOfClass:[EuvViewController class]]) {
        EuvViewController *vc = (EuvViewController *)self.window.rootViewController;
        if (vc.canvasView && vc.canvasView.handle) {
            euv_ios_touch_cancel(vc.canvasView.handle, 0);
            [vc.canvasView stopDeviceMotionUpdates];
            [vc.canvasView setDisplayLinkPaused:YES];
            euv_ios_system_lifecycle(vc.canvasView.handle, 5);
        }
    }
}

- (void)scene:(UIScene *)scene openURLContexts:(NSSet<UIOpenURLContext *> *)URLContexts {
    (void)scene;
    if (!self.window || ![self.window.rootViewController isKindOfClass:[EuvViewController class]]) return;
    EuvViewController *vc = (EuvViewController *)self.window.rootViewController;
    if (!vc.canvasView || !vc.canvasView.handle) return;
    for (UIOpenURLContext *ctx in URLContexts) {
        euvPersistHotUpdateDeepLinkConfig(ctx.URL);
        NSString *urlStr = ctx.URL.absoluteString;
        if (urlStr.length > 0) {
            euv_ios_deep_link(vc.canvasView.handle, [urlStr UTF8String]);
        }
    }
}

- (void)windowScene:(UIWindowScene *)windowScene didUpdateEffectiveGeometry:(UIWindowSceneGeometry *)previousEffectiveGeometry {
    [self syncWindowGeometry:windowScene];
}

@end

@interface EuvAppDelegate : UIResponder <UIApplicationDelegate>
@end

@implementation EuvAppDelegate

- (UISceneConfiguration *)application:(UIApplication *)application
    configurationForConnectingSceneSession:(UISceneSession *)connectingSceneSession
    options:(UISceneConnectionOptions *)options {
    UISceneConfiguration *cfg = [[UISceneConfiguration alloc] initWithName:@"Default Configuration"
                                                              sessionRole:connectingSceneSession.role];
    cfg.delegateClass = [EuvSceneDelegate class];
    return cfg;
}

- (void)applicationWillTerminate:(UIApplication *)application {
    (void)application;
    EuvCanvasView *v = gEuvActiveCanvasView;
    if (v && v.handle) {
        euv_ios_system_lifecycle(v.handle, 6);
    }
}

@end

int main(int argc, char *argv[]) {
    @autoreleasepool {
        return UIApplicationMain(argc, argv, nil, NSStringFromClass([EuvAppDelegate class]));
    }
}
EOF

cat > "${BUILD_DIR}/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleDisplayName</key><string>Euv Studio</string>
    <key>CFBundleExecutable</key><string>EuvShowcase</string>
    <key>CFBundleIconFiles</key>
    <array>
        <string>AppIcon60x60@2x.png</string>
        <string>AppIcon60x60@3x.png</string>
        <string>AppIcon.png</string>
    </array>
    <key>CFBundleIcons</key>
    <dict>
        <key>CFBundlePrimaryIcon</key>
        <dict>
            <key>CFBundleIconFiles</key>
            <array>
                <string>AppIcon60x60</string>
            </array>
        </dict>
    </dict>
    <key>CFBundleIdentifier</key><string>vip.ltpp.euv.showcase</string>
    <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
    <key>CFBundleName</key><string>Euv Studio</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>0.49.3</string>
    <key>CFBundleVersion</key><string>13</string>
    <key>CFBundleURLTypes</key>
    <array>
        <dict>
            <key>CFBundleURLName</key><string>vip.ltpp.euv.showcase</string>
            <key>CFBundleURLSchemes</key>
            <array>
                <string>euv</string>
            </array>
        </dict>
    </array>
    <key>CADisableMinimumFrameDurationOnPhone</key><true/>
    <key>LSRequiresIPhoneOS</key><true/>
    <key>NSAppTransportSecurity</key>
    <dict>
        <key>NSAllowsArbitraryLoads</key><true/>
        <key>NSAllowsLocalNetworking</key><true/>
    </dict>
    <key>UIApplicationSceneManifest</key>
    <dict>
        <key>UIApplicationSupportsMultipleScenes</key><true/>
        <key>UISceneConfigurations</key>
        <dict>
            <key>UIWindowSceneSessionRoleApplication</key>
            <array>
                <dict>
                    <key>UISceneConfigurationName</key><string>Default Configuration</string>
                    <key>UISceneDelegateClassName</key><string>EuvSceneDelegate</string>
                </dict>
            </array>
        </dict>
    </dict>
    <key>UIApplicationSupportsIndirectInputEvents</key><true/>
    <key>NSMotionUsageDescription</key><string>Motion sensors drive physically accurate liquid water gravity and sloshing simulation.</string>
    <key>UIDeviceFamily</key>
    <array>
        <integer>1</integer>
        <integer>2</integer>
    </array>
    <key>UIRequiresFullScreen</key><false/>
    <key>UILaunchScreen</key><dict/>
    <key>UISupportedInterfaceOrientations</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
    <key>UISupportedInterfaceOrientations~ipad</key>
    <array>
        <string>UIInterfaceOrientationPortrait</string>
        <string>UIInterfaceOrientationPortraitUpsideDown</string>
        <string>UIInterfaceOrientationLandscapeLeft</string>
        <string>UIInterfaceOrientationLandscapeRight</string>
    </array>
</dict>
</plist>
EOF

cd "${BUILD_DIR}"
log_info "Compiling Release aarch64-apple-ios-sim staticlib..."
cargo build --release --target aarch64-apple-ios-sim
STATIC_LIB="${BUILD_DIR}/target/aarch64-apple-ios-sim/release/libeuv_ios_host.a"

rm -rf "${APP_BUNDLE}" && mkdir -p "${APP_BUNDLE}"
cp "${BUILD_DIR}/Info.plist" "${APP_BUNDLE}/Info.plist"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${APP_BUNDLE}/AppIcon60x60@2x.png" 120 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${APP_BUNDLE}/AppIcon60x60@3x.png" 180 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${APP_BUNDLE}/AppIcon.png" 1024 "${EUV_APP_ICON:-}"
"${CLANG}" -arch arm64 -isysroot "${SDK_PATH}" -mios-simulator-version-min=17.0 -fobjc-arc \
  "${BUILD_DIR}/main.m" "${STATIC_LIB}" \
  -framework UIKit -framework WebKit -framework UserNotifications -framework CoreMotion -framework Metal -framework CoreGraphics -framework QuartzCore -framework CoreText -framework CoreFoundation -framework Foundation \
  -o "${APP_BUNDLE}/EuvShowcase"
strip -x "${APP_BUNDLE}/EuvShowcase"
codesign --force --sign - "${APP_BUNDLE}"

if [ "${EUV_IOS_SKIP_LAUNCH:-0}" != "1" ]; then
  xcrun simctl boot "${SIM_UDID}" 2>/dev/null || true
  xcrun simctl terminate "${SIM_UDID}" vip.ltpp.euv.showcase 2>/dev/null || true
  xcrun simctl install "${SIM_UDID}" "${APP_BUNDLE}"
  LAUNCH_ENV_ARGS=()
  if [ -n "${EUV_UPDATE_URL:-}" ]; then
    LAUNCH_ENV_ARGS+=("SIMCTL_CHILD_EUV_UPDATE_URL=${EUV_UPDATE_URL}")
  fi
  if [ -n "${EUV_PROXY_URL:-}" ]; then
    LAUNCH_ENV_ARGS+=("SIMCTL_CHILD_EUV_PROXY_URL=${EUV_PROXY_URL}")
  fi
  if [ -n "${EUV_UPDATE_CHANNEL:-}" ]; then
    LAUNCH_ENV_ARGS+=("SIMCTL_CHILD_EUV_UPDATE_CHANNEL=${EUV_UPDATE_CHANNEL}")
  fi
  if [ "${#LAUNCH_ENV_ARGS[@]}" -gt 0 ]; then
    env "${LAUNCH_ENV_ARGS[@]}" xcrun simctl launch "${SIM_UDID}" vip.ltpp.euv.showcase
  else
    xcrun simctl launch "${SIM_UDID}" vip.ltpp.euv.showcase
  fi
  log_info "Installed and launched immersive @3x EuvShowcase.app on Simulator ${SIM_UDID}."
else
  log_info "Signed iOS Simulator bundle ready: ${APP_BUNDLE}"
fi
