#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
# shellcheck source=wasm-host-common.sh
source "${REPO_ROOT}/scripts/build/wasm-host-common.sh"
load_local_env

VENDOR="${EUV_WEARABLE_VENDOR:-all}"
SHELL_ONLY=0
INSTALL_PKG=0
RELEASE_MODE=1
OUT_BASE="${REPO_ROOT}/dist/wearable"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --vendor)
      VENDOR="${2:-all}"
      shift 2
      ;;
    --shell-only)
      SHELL_ONLY=1
      shift
      ;;
    --install)
      INSTALL_PKG=1
      shift
      ;;
    --release)
      RELEASE_MODE=1
      shift
      ;;
    --debug)
      RELEASE_MODE=0
      shift
      ;;
    --out-dir)
      OUT_BASE="${2:-${REPO_ROOT}/dist/wearable}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

ALL_VENDORS=(wearos watchos harmony-watch vela vivo-watch oppo-watch garmin zeppos)
VENDOR_LOWER="$(printf '%s' "${VENDOR}" | tr '[:upper:]' '[:lower:]')"
TARGETS=()
case "${VENDOR_LOWER}" in
  all|wearable|generic|generic-wearable)
    TARGETS=("${ALL_VENDORS[@]}")
    ;;
  samsung-watch|galaxy-watch|pixel-watch)
    TARGETS=("wearos")
    ;;
  apple-watch)
    TARGETS=("watchos")
    ;;
  vivo|vivo-watch|blueos|blueos-watch|vivo-blueos)
    TARGETS=("vivo-watch")
    ;;
  oppo|oppo-watch|coloros-watch)
    TARGETS=("oppo-watch")
    ;;
  harmony-watch|harmony-wearable|huawei-watch)
    TARGETS=("harmony-watch")
    ;;
  vela|hyperos-vela|mi-watch)
    TARGETS=("vela")
    ;;
  zeppos|amazfit)
    TARGETS=("zeppos")
    ;;
  *)
    TARGETS=("${VENDOR_LOWER}")
    ;;
esac

emit_wearable_wasm_bridge_js() {
  local out_file="$1"
  local vendor_id="$2"
  local shape="$3"
  local default_w="$4"
  local default_h="$5"
  local default_dpr="$6"
  local wasm_path="$7"
  local module_fmt="$8"

  cat > "${out_file}" <<EOF
const WEARABLE_VENDOR = '${vendor_id}';
const WEARABLE_SHAPE = '${shape}';
const DEFAULT_PHYS_W = ${default_w};
const DEFAULT_PHYS_H = ${default_h};
const DEFAULT_DPR = ${default_dpr};
const DEFAULT_WASM_PATH = '${wasm_path}';

function computeSafeArea(shape, lw, lh) {
  if (shape === 'round') {
    const d = Math.min(lw, lh);
    const margin = Math.max(0, d * (1 - Math.SQRT1_2) * 0.5);
    return { top: margin, right: margin, bottom: margin, left: margin };
  }
  if (shape === 'squircle') {
    const r = Math.min(lw, lh) * 0.11;
    return { top: r, right: r * 0.6, bottom: r, left: r * 0.6 };
  }
  return { top: 16, right: 6, bottom: 10, left: 6 };
}

function createWearableBridge(services, wasmGlue) {
  const state = {
    canvas: null,
    ctx: null,
    imgData: null,
    imgW: 0,
    imgH: 0,
    wasmApi: null,
    wasmMemory: null,
    running: false,
    ambient: false,
    timerId: 0,
    logicalW: Math.round(DEFAULT_PHYS_W / DEFAULT_DPR),
    logicalH: Math.round(DEFAULT_PHYS_H / DEFAULT_DPR),
    dpr: DEFAULT_DPR,
    shape: WEARABLE_SHAPE
  };

  function installOffscreenFontFactory() {
    const g = typeof globalThis !== 'undefined' ? globalThis : null;
    if (!g) return;
    g.__EUV_HOST_MODE = 'wearable';
    if (typeof g.__euvCreateOffscreenCanvas !== 'function') {
      g.__euvCreateOffscreenCanvas = function (width, height) {
        const w = Math.max(1, Math.round(width || 128));
        const h = Math.max(1, Math.round(height || 128));
        if (typeof OffscreenCanvas !== 'undefined') {
          try {
            return new OffscreenCanvas(w, h);
          } catch (_e) {}
        }
        if (typeof document !== 'undefined' && typeof document.createElement === 'function') {
          const c = document.createElement('canvas');
          c.width = w;
          c.height = h;
          return c;
        }
        return null;
      };
    }
  }

  function executeHostCommand(cmd) {
    if (!cmd) return;
    const s = services || {};
    switch (cmd.kind) {
      case 'vibrateShort':
        if (s.vibrator && typeof s.vibrator.vibrate === 'function') s.vibrator.vibrate({ mode: 'short' });
        break;
      case 'setStorageSync':
        if (s.storage && typeof s.storage.set === 'function') s.storage.set({ key: cmd.key, value: cmd.value });
        break;
      case 'navigateTo':
        if (s.router && typeof s.router.push === 'function') s.router.push({ uri: cmd.url || '' });
        break;
      case 'navigateBack':
        if (s.router && typeof s.router.back === 'function') s.router.back();
        break;
      default:
        break;
    }
  }

  function drainCommands() {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_drain_commands_json !== 'function') return [];
    const raw = state.wasmApi.euv_host_drain_commands_json();
    if (!raw || raw === '[]') return [];
    try {
      const list = JSON.parse(raw);
      if (Array.isArray(list)) {
        for (let i = 0; i < list.length; i += 1) executeHostCommand(list[i]);
        return list;
      }
    } catch (_e) {}
    return [];
  }

  function ensureImageData(pw, ph) {
    if (state.imgData && state.imgW === pw && state.imgH === ph) return state.imgData;
    if (state.ctx && typeof state.ctx.createImageData === 'function') {
      state.imgData = state.ctx.createImageData(pw, ph);
    } else if (typeof ImageData !== 'undefined') {
      state.imgData = new ImageData(pw, ph);
    } else {
      state.imgData = { width: pw, height: ph, data: new Uint8ClampedArray(pw * ph * 4) };
    }
    state.imgW = pw;
    state.imgH = ph;
    return state.imgData;
  }

  function blitFrame(forceFull) {
    if (!state.wasmApi || !state.wasmMemory || !state.ctx || !state.canvas) return false;
    const ptr = state.wasmApi.euv_host_framebuffer_ptr();
    const len = state.wasmApi.euv_host_framebuffer_len();
    const pw = state.wasmApi.euv_host_framebuffer_width();
    const ph = state.wasmApi.euv_host_framebuffer_height();
    if (!ptr || !len || !pw || !ph) return false;
    if (state.canvas.width !== pw) state.canvas.width = pw;
    if (state.canvas.height !== ph) state.canvas.height = ph;
    const dx = forceFull ? 0 : state.wasmApi.euv_host_dirty_x();
    const dy = forceFull ? 0 : state.wasmApi.euv_host_dirty_y();
    const dw = forceFull ? pw : state.wasmApi.euv_host_dirty_w();
    const dh = forceFull ? ph : state.wasmApi.euv_host_dirty_h();
    if (!dw || !dh) return false;
    const rgba = new Uint8ClampedArray(state.wasmMemory.buffer, ptr, len);
    const imgData = ensureImageData(pw, ph);
    if (dx === 0 && dy === 0 && dw === pw && dh === ph) {
      imgData.data.set(rgba);
      state.ctx.putImageData(imgData, 0, 0);
    } else {
      const dst = imgData.data;
      const stride = pw * 4;
      const rowBytes = dw * 4;
      for (let row = 0; row < dh; row += 1) {
        const off = (dy + row) * stride + dx * 4;
        dst.set(rgba.subarray(off, off + rowBytes), off);
      }
      state.ctx.putImageData(imgData, 0, 0, dx, dy, dw, dh);
    }
    return true;
  }

  function stepNow(dtSecs, forceRender) {
    if (!state.wasmApi) return false;
    const rendered = state.wasmApi.euv_host_step(dtSecs, Boolean(forceRender));
    drainCommands();
    if (rendered) return blitFrame(Boolean(forceRender));
    return false;
  }

  function startLoop() {
    if (state.running || !state.canvas) return;
    state.running = true;
    const intervalMs = state.ambient ? 1000 : 16;
    state.timerId = setInterval(() => {
      if (!state.running) return;
      stepNow(state.ambient ? 1.0 : (1 / 60), state.ambient);
    }, intervalMs);
  }

  function stopLoop() {
    state.running = false;
    if (state.timerId) {
      clearInterval(state.timerId);
      state.timerId = 0;
    }
  }

  async function mount(canvas, profile) {
    state.canvas = canvas;
    state.ctx = canvas && typeof canvas.getContext === 'function' ? canvas.getContext('2d') : null;
    if (profile) {
      state.dpr = Math.max(1.0, Number(profile.dpr || DEFAULT_DPR));
      state.logicalW = Math.max(120, Math.round(Number(profile.width || DEFAULT_PHYS_W) / state.dpr));
      state.logicalH = Math.max(120, Math.round(Number(profile.height || DEFAULT_PHYS_H) / state.dpr));
      if (profile.shape) state.shape = profile.shape;
    }
    const safe = computeSafeArea(state.shape, state.logicalW, state.logicalH);
    installOffscreenFontFactory();
    const glue = wasmGlue || (typeof globalThis !== 'undefined' && globalThis.__euvWasmBindgen) || null;
    if (!glue || typeof glue.__euvInitHost !== 'function') return false;
    const wasmSource = (typeof globalThis !== 'undefined' && globalThis.__EUV_WASM_SOURCE) || DEFAULT_WASM_PATH;
    const initialized = await glue.__euvInitHost(wasmSource);
    state.wasmApi = initialized.api;
    state.wasmMemory = initialized.memory;
    state.wasmApi.euv_host_init(3, WEARABLE_VENDOR, state.logicalW, state.logicalH, state.dpr, safe.top, safe.bottom);
    state.wasmApi.euv_host_safe_area(safe.top, safe.right, safe.bottom, safe.left);
    state.wasmApi.euv_host_theme(true);
    state.wasmApi.euv_host_step(1 / 60, true);
    blitFrame(true);
    drainCommands();
    startLoop();
    return true;
  }

  function dispatchTouch(phase, event) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_touch !== 'function') return;
    const touches = (event && (event.changedTouches || event.touches)) || [];
    const scaleX = state.logicalW / Math.max(1, state.canvas ? state.canvas.width : DEFAULT_PHYS_W);
    const scaleY = state.logicalH / Math.max(1, state.canvas ? state.canvas.height : DEFAULT_PHYS_H);
    for (let i = 0; i < touches.length; i += 1) {
      const t = touches[i];
      const rx = Number(typeof t.clientX === 'number' ? t.clientX : (t.x || 0));
      const ry = Number(typeof t.clientY === 'number' ? t.clientY : (t.y || 0));
      const lx = rx > state.logicalW ? rx * scaleX : rx;
      const ly = ry > state.logicalH ? ry * scaleY : ry;
      state.wasmApi.euv_host_touch(phase, Number(t.identifier || 0), lx, ly);
    }
    stepNow(1 / 60, false);
  }

  function dispatchCrown(delta, mode) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_crown !== 'function') return;
    state.wasmApi.euv_host_crown(Number(delta || 0), Number(mode || 0));
    const s = services || {};
    if (delta !== 0 && s.vibrator && typeof s.vibrator.vibrate === 'function') {
      s.vibrator.vibrate({ mode: 'short' });
    }
    stepNow(1 / 60, false);
  }

  function setAmbient(isAmbient) {
    state.ambient = Boolean(isAmbient);
    if (state.wasmApi && typeof state.wasmApi.euv_host_ambient === 'function') {
      state.wasmApi.euv_host_ambient(state.ambient);
      stepNow(1.0, true);
    }
    if (state.running) {
      stopLoop();
      startLoop();
    }
  }

  function dispatchGesture(tag) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_hardware_gesture !== 'function') return;
    state.wasmApi.euv_host_hardware_gesture(Number(tag));
    stepNow(1 / 60, true);
  }

  function dispatchLifecycle(tag) {
    if (tag === 3 || tag === 4) stopLoop();
    else if (tag === 2 && state.canvas && state.wasmApi) startLoop();
    if (state.wasmApi && typeof state.wasmApi.euv_host_lifecycle === 'function') {
      state.wasmApi.euv_host_lifecycle(tag, '');
      if (tag === 2) stepNow(1 / 60, true);
    }
  }

  function navigate(route) {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_navigate !== 'function') return 0;
    const hash = state.wasmApi.euv_host_navigate(String(route || '/'));
    blitFrame(true);
    return hash;
  }

  function getStats() {
    if (!state.wasmApi || typeof state.wasmApi.euv_host_stats_json !== 'function') return null;
    try {
      return JSON.parse(state.wasmApi.euv_host_stats_json());
    } catch (_e) {
      return null;
    }
  }

  function destroy() {
    stopLoop();
    if (state.wasmApi && typeof state.wasmApi.euv_host_destroy === 'function') {
      state.wasmApi.euv_host_destroy();
    }
    state.canvas = null;
    state.ctx = null;
  }

  return {
    WEARABLE_VENDOR,
    WEARABLE_SHAPE,
    mount,
    stepNow,
    drainCommands,
    dispatchTouch,
    dispatchCrown,
    setAmbient,
    dispatchGesture,
    dispatchLifecycle,
    navigate,
    getStats,
    destroy
  };
}
EOF

  if [ "${module_fmt}" = "esm" ]; then
    cat >> "${out_file}" <<'EOF'

export { WEARABLE_VENDOR, WEARABLE_SHAPE, computeSafeArea, createWearableBridge };
export default createWearableBridge;
EOF
  else
    cat >> "${out_file}" <<'EOF'

if (typeof module !== 'undefined' && module.exports) {
  module.exports = { WEARABLE_VENDOR, WEARABLE_SHAPE, computeSafeArea, createWearableBridge };
}
EOF
  fi
}

emit_watchos_shell() {
  local out_dir="${OUT_BASE}/watchos"
  local build_dir="${REPO_ROOT}/target/mobile-hosts/watchos-host"
  mkdir -p "${out_dir}/EuvWatchApp" "${out_dir}/libs" "${build_dir}/src"

  cat > "${build_dir}/Cargo.toml" <<EOF
[package]
name = "euv-watchos-host"
version = "0.48.10"
edition = "2024"

[workspace]

[lib]
crate-type = ["staticlib"]

[dependencies]
euv = { path = "${REPO_ROOT}" }
euv-example = { path = "${REPO_ROOT}/example" }

[profile.release]
opt-level = "s"
lto = "thin"
codegen-units = 1
panic = "abort"
EOF

  cat > "${build_dir}/src/lib.rs" <<'EOF'
use std::ptr::null;

use euv::{
    ANDROID_ACTION_CANCEL, ANDROID_ACTION_DOWN, ANDROID_ACTION_MOVE, ANDROID_ACTION_UP, App,
    DeviceMotionSample, FrameStats, Framebuffer, KeyCode, KeyEvent, Modifiers, NativeSystemFont,
    PlatformKind, PointerEvent, Point, RenderMode, SafeAreaInsets, SystemEvent,
    TouchPointerTracker, WEARABLE_CROWN_PIXELS_PER_DETENT, WindowEvent, WindowId,
    compute_wearable_safe_area, WearableShape,
};
use euv_example::{ShowcaseState, create_showcase_app_for_platform_with_viewport};

pub struct EuvWatchOsHost {
    app: App,
    _state: ShowcaseState,
    touch_tracker: TouchPointerTracker,
    logical_w: u32,
    logical_h: u32,
    scale: f32,
    paused: bool,
    ambient: bool,
    dirty: bool,
}

#[unsafe(no_mangle)]
pub extern "C" fn euv_watchos_create(
    logical_w: u32,
    logical_h: u32,
    scale: f32,
) -> *mut EuvWatchOsHost {
    let w: u32 = logical_w.max(120);
    let h: u32 = logical_h.max(120);
    let dpr: f32 = if scale.is_finite() && scale > 0.0 {
        scale.clamp(1.0, 3.0)
    } else {
        2.0
    };
    let safe: SafeAreaInsets =
        compute_wearable_safe_area(WearableShape::Squircle, w as f32, h as f32, 0.0);
    let Ok((mut app, state)) = create_showcase_app_for_platform_with_viewport(
        PlatformKind::Wearable,
        RenderMode::Software,
        w,
        h,
        dpr,
        safe,
    ) else {
        return std::ptr::null_mut();
    };
    app.get_mut_renderer()
        .get_mut_software()
        .set_font_provider(NativeSystemFont::system());
    let _: bool = state
        .get_theme()
        .get_mode()
        .set_if_changed(euv::ThemeMode::Dark);
    let _: Result<FrameStats, _> = app.step_frame();
    Box::into_raw(Box::new(EuvWatchOsHost {
        app,
        _state: state,
        touch_tracker: TouchPointerTracker::default(),
        logical_w: w,
        logical_h: h,
        scale: dpr,
        paused: false,
        ambient: false,
        dirty: true,
    }))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_destroy(ptr: *mut EuvWatchOsHost) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_resize(
    ptr: *mut EuvWatchOsHost,
    logical_w: u32,
    logical_h: u32,
    scale: f32,
) {
    let Some(host) = (unsafe { ptr.as_mut() }) else {
        return;
    };
    let w: u32 = logical_w.max(120);
    let h: u32 = logical_h.max(120);
    let dpr: f32 = if scale.is_finite() && scale > 0.0 {
        scale.clamp(1.0, 3.0)
    } else {
        host.scale
    };
    if w == host.logical_w && h == host.logical_h && (dpr - host.scale).abs() < 0.01 {
        return;
    }
    host.logical_w = w;
    host.logical_h = h;
    host.scale = dpr;
    let pw: u32 = ((w as f32) * dpr).round().max(1.0) as u32;
    let ph: u32 = ((h as f32) * dpr).round().max(1.0) as u32;
    host.app.set_exact_physical_viewport(pw, ph, dpr);
    let safe: SafeAreaInsets =
        compute_wearable_safe_area(WearableShape::Squircle, w as f32, h as f32, 0.0);
    let wid: WindowId = host.app.get_window_state().get_id();
    host.app
        .dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
    host.dirty = true;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_step(
    ptr: *mut EuvWatchOsHost,
    dt_secs: f32,
    force: i32,
) -> i32 {
    let Some(host) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    if host.paused && force == 0 {
        return 0;
    }
    let animating: bool = host.app.has_active_animations();
    if !host.dirty && !animating && force == 0 {
        return 0;
    }
    let dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
        dt_secs.clamp(0.001, 1.0)
    } else {
        1.0 / 60.0
    };
    let res = if animating {
        host.app.step_game_frame(dt)
    } else {
        host.app.step_frame()
    };
    if res.is_ok() {
        host.dirty = false;
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_framebuffer_ptr(ptr: *const EuvWatchOsHost) -> *const u8 {
    let Some(host) = (unsafe { ptr.as_ref() }) else {
        return null();
    };
    host.app
        .get_renderer()
        .framebuffer()
        .map(|fb: &Framebuffer| fb.get_pixels().as_ptr())
        .unwrap_or(null())
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_framebuffer_width(ptr: *const EuvWatchOsHost) -> u32 {
    let Some(host) = (unsafe { ptr.as_ref() }) else {
        return 0;
    };
    host.app
        .get_renderer()
        .framebuffer()
        .map(Framebuffer::get_width)
        .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_framebuffer_height(ptr: *const EuvWatchOsHost) -> u32 {
    let Some(host) = (unsafe { ptr.as_ref() }) else {
        return 0;
    };
    host.app
        .get_renderer()
        .framebuffer()
        .map(Framebuffer::get_height)
        .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_touch(
    ptr: *mut EuvWatchOsHost,
    phase: i32,
    pointer_id: i32,
    logical_x: f32,
    logical_y: f32,
) {
    let Some(host) = (unsafe { ptr.as_mut() }) else {
        return;
    };
    let wid: WindowId = host.app.get_window_state().get_id();
    let action: i32 = match phase {
        0 => ANDROID_ACTION_DOWN,
        1 => ANDROID_ACTION_MOVE,
        2 => ANDROID_ACTION_UP,
        _ => ANDROID_ACTION_CANCEL,
    };
    let evs: Vec<WindowEvent> = host.touch_tracker.handle_android_motion(
        wid,
        action,
        0,
        &[(pointer_id, logical_x, logical_y)],
    );
    for ev in evs {
        host.app.dispatch_window_event(ev);
    }
    host.dirty = true;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_crown(ptr: *mut EuvWatchOsHost, detents: f32) {
    let Some(host) = (unsafe { ptr.as_mut() }) else {
        return;
    };
    if !detents.is_finite() || detents.abs() < 1e-4 {
        return;
    }
    let wid: WindowId = host.app.get_window_state().get_id();
    let cx: f32 = (host.logical_w as f32) * 0.5;
    let cy: f32 = (host.logical_h as f32) * 0.5;
    host.app
        .dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
    host.app.dispatch_window_event(WindowEvent::Scroll(
        wid,
        Point::new(0.0, detents * WEARABLE_CROWN_PIXELS_PER_DETENT),
    ));
    host.dirty = true;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_ambient(ptr: *mut EuvWatchOsHost, is_ambient: i32) {
    let Some(host) = (unsafe { ptr.as_mut() }) else {
        return;
    };
    host.ambient = is_ambient != 0;
    host.app
        .dispatch_window_event(WindowEvent::System(SystemEvent::LowPowerModeChanged(
            host.ambient,
        )));
    host.dirty = true;
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_lifecycle(ptr: *mut EuvWatchOsHost, tag: i32) {
    let Some(host) = (unsafe { ptr.as_mut() }) else {
        return;
    };
    let wid: WindowId = host.app.get_window_state().get_id();
    match tag {
        1 => {
            host.paused = false;
            host.app
                .dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
            host.dirty = true;
        }
        2 => {
            host.paused = true;
            for ev in host.touch_tracker.cancel_all_on_focus_loss(wid) {
                host.app.dispatch_window_event(ev);
            }
            host.app
                .dispatch_window_event(WindowEvent::System(SystemEvent::Disappear));
        }
        3 => {
            host.paused = true;
            for ev in host.touch_tracker.cancel_all_on_focus_loss(wid) {
                host.app.dispatch_window_event(ev);
            }
            host.app
                .dispatch_window_event(WindowEvent::System(SystemEvent::Background));
        }
        4 => {
            host.app.dispatch_window_event(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
            ));
            host.app
                .dispatch_window_event(WindowEvent::System(SystemEvent::BackPressed));
            host.dirty = true;
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn euv_watchos_device_motion(
    ptr: *mut EuvWatchOsHost,
    ax: f32,
    ay: f32,
    az: f32,
    gx: f32,
    gy: f32,
    gz: f32,
) {
    let Some(host) = (unsafe { ptr.as_mut() }) else {
        return;
    };
    let sample: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [ax, ay, az],
        [0.0, 0.0, 0.0],
        [gx, gy, gz],
        [0.0, 0.0, 0.0],
        0,
        true,
    );
    host.app
        .dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(sample)));
    host.dirty = true;
}
EOF

  cat > "${out_dir}/EuvWatchApp/EuvWatchBridge.h" <<'EOF'
#ifndef EUV_WATCH_BRIDGE_H
#define EUV_WATCH_BRIDGE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct EuvWatchOsHost EuvWatchOsHost;

EuvWatchOsHost *euv_watchos_create(uint32_t logical_w, uint32_t logical_h, float scale);
void euv_watchos_destroy(EuvWatchOsHost *ptr);
void euv_watchos_resize(EuvWatchOsHost *ptr, uint32_t logical_w, uint32_t logical_h, float scale);
int32_t euv_watchos_step(EuvWatchOsHost *ptr, float dt_secs, int32_t force);
const uint8_t *euv_watchos_framebuffer_ptr(const EuvWatchOsHost *ptr);
uint32_t euv_watchos_framebuffer_width(const EuvWatchOsHost *ptr);
uint32_t euv_watchos_framebuffer_height(const EuvWatchOsHost *ptr);
void euv_watchos_touch(EuvWatchOsHost *ptr, int32_t phase, int32_t pointer_id, float logical_x, float logical_y);
void euv_watchos_crown(EuvWatchOsHost *ptr, float detents);
void euv_watchos_ambient(EuvWatchOsHost *ptr, int32_t is_ambient);
void euv_watchos_lifecycle(EuvWatchOsHost *ptr, int32_t tag);
void euv_watchos_device_motion(EuvWatchOsHost *ptr, float ax, float ay, float az, float gx, float gy, float gz);

#ifdef __cplusplus
}
#endif

#endif
EOF

  cat > "${out_dir}/EuvWatchApp/EuvWatchApp.swift" <<'EOF'
import CoreGraphics
import CoreMotion
import SwiftUI
import WatchKit

@main
struct EuvWatchApp: App {
    @Environment(\.scenePhase) private var scenePhase
    @Environment(\.isLuminanceReduced) private var isLuminanceReduced
    @StateObject private var bridge = EuvWatchBridgeController()
    @State private var crownValue: Double = 0.0
    @State private var lastCrownValue: Double = 0.0

    var body: some Scene {
        WindowGroup {
            EuvWatchCanvasHostView(
                bridge: bridge,
                isAmbient: isLuminanceReduced
            )
            .focusable(true)
            .digitalCrownRotation(
                $crownValue,
                from: -10000.0,
                through: 10000.0,
                by: 1.0,
                sensitivity: .medium,
                isContinuous: true,
                isHapticFeedbackEnabled: true
            )
            .onChange(of: crownValue) { _, newValue in
                let delta = Float(newValue - lastCrownValue)
                lastCrownValue = newValue
                if abs(delta) > 0.001 {
                    bridge.dispatchCrown(detents: delta)
                    WKInterfaceDevice.current().play(.click)
                }
            }
            .ignoresSafeArea()
            .onChange(of: scenePhase) { _, phase in
                switch phase {
                case .active:
                    bridge.onLifecycle(tag: 1)
                case .inactive:
                    bridge.onLifecycle(tag: 2)
                case .background:
                    bridge.onLifecycle(tag: 3)
                @unknown default:
                    break
                }
            }
            .onChange(of: isLuminanceReduced) { _, ambient in
                bridge.onAmbientChanged(ambient: ambient)
            }
        }
    }
}

struct EuvWatchCanvasHostView: View {
    @ObservedObject var bridge: EuvWatchBridgeController
    let isAmbient: Bool

    var body: some View {
        TimelineView(.periodic(from: .now, by: isAmbient ? 1.0 : (1.0 / 60.0))) { timeline in
            Canvas { context, size in
                let _ = timeline.date
                if let image = bridge.renderFrame(size: size, isAmbient: isAmbient) {
                    context.draw(Image(decorative: image, scale: bridge.screenScale), in: CGRect(origin: .zero, size: size))
                }
            }
            .gesture(
                DragGesture(minimumDistance: 0)
                    .onChanged { value in
                        bridge.dispatchTouch(
                            phase: bridge.isTouchDown ? 1 : 0,
                            x: Float(value.location.x),
                            y: Float(value.location.y)
                        )
                    }
                    .onEnded { value in
                        bridge.dispatchTouch(
                            phase: 2,
                            x: Float(value.location.x),
                            y: Float(value.location.y)
                        )
                    }
            )
        }
    }
}

final class EuvWatchBridgeController: ObservableObject {
    private var handle: OpaquePointer?
    private let motionManager = CMMotionManager()
    private let colorSpace = CGColorSpaceCreateDeviceRGB()
    private var lastFrame: CGImage?
    private var lastTickTime: CFAbsoluteTime = CFAbsoluteTimeGetCurrent()
    var isTouchDown: Bool = false
    let screenScale: CGFloat = max(1.0, WKInterfaceDevice.current().screenScale)

    init() {
        let bounds = WKInterfaceDevice.current().screenBounds
        let w = UInt32(max(120.0, bounds.width.rounded()))
        let h = UInt32(max(120.0, bounds.height.rounded()))
        handle = euv_watchos_create(w, h, Float(screenScale))
        startMotionUpdates()
    }

    deinit {
        motionManager.stopDeviceMotionUpdates()
        if let ptr = handle {
            euv_watchos_destroy(ptr)
            handle = nil
        }
    }

    private func startMotionUpdates() {
        guard motionManager.isDeviceMotionAvailable else { return }
        motionManager.deviceMotionUpdateInterval = 1.0 / 30.0
        motionManager.startDeviceMotionUpdates(to: .main) { [weak self] motion, _ in
            guard let self, let ptr = self.handle, let m = motion else { return }
            euv_watchos_device_motion(
                ptr,
                Float(m.gravity.x * 9.80665),
                Float(-m.gravity.y * 9.80665),
                Float(m.gravity.z * 9.80665),
                Float(m.rotationRate.x),
                Float(m.rotationRate.y),
                Float(m.rotationRate.z)
            )
        }
    }

    func onLifecycle(tag: Int32) {
        guard let ptr = handle else { return }
        euv_watchos_lifecycle(ptr, tag)
    }

    func onAmbientChanged(ambient: Bool) {
        guard let ptr = handle else { return }
        euv_watchos_ambient(ptr, ambient ? 1 : 0)
    }

    func dispatchCrown(detents: Float) {
        guard let ptr = handle else { return }
        euv_watchos_crown(ptr, detents)
    }

    func dispatchTouch(phase: Int32, x: Float, y: Float) {
        guard let ptr = handle else { return }
        isTouchDown = (phase == 0 || phase == 1)
        euv_watchos_touch(ptr, phase, 0, x, y)
    }

    func renderFrame(size: CGSize, isAmbient: Bool) -> CGImage? {
        guard let ptr = handle, size.width >= 1.0, size.height >= 1.0 else { return lastFrame }
        euv_watchos_resize(ptr, UInt32(size.width.rounded()), UInt32(size.height.rounded()), Float(screenScale))
        let now = CFAbsoluteTimeGetCurrent()
        let dt = Float(min(1.0, max(0.002, now - lastTickTime)))
        lastTickTime = now
        let updated = euv_watchos_step(ptr, isAmbient ? 1.0 : dt, lastFrame == nil ? 1 : 0)
        if updated != 0 || lastFrame == nil {
            let pw = Int(euv_watchos_framebuffer_width(ptr))
            let ph = Int(euv_watchos_framebuffer_height(ptr))
            if pw > 0, ph > 0, let rawPtr = euv_watchos_framebuffer_ptr(ptr) {
                let byteLen = pw * ph * 4
                let data = Data(bytes: rawPtr, count: byteLen) as CFData
                if let provider = CGDataProvider(data: data) {
                    let bitmapInfo = CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue)
                    lastFrame = CGImage(
                        width: pw,
                        height: ph,
                        bitsPerComponent: 8,
                        bitsPerPixel: 32,
                        bytesPerRow: pw * 4,
                        space: colorSpace,
                        bitmapInfo: bitmapInfo,
                        provider: provider,
                        decode: nil,
                        shouldInterpolate: false,
                        intent: .defaultIntent
                    )
                }
            }
        }
        return lastFrame
    }
}
EOF

  cat > "${out_dir}/EuvWatchApp/Info.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key>
  <string>EuvWatch</string>
  <key>CFBundleIdentifier</key>
  <string>vip.ltpp.euv.showcase.watchkitapp</string>
  <key>CFBundleDisplayName</key>
  <string>Euv Watch</string>
  <key>CFBundleShortVersionString</key>
  <string>0.48.10</string>
  <key>CFBundleVersion</key>
  <string>4809</string>
  <key>WKApplication</key>
  <true/>
  <key>WKRunsIndependentlyOfCompanionApp</key>
  <true/>
</dict>
</plist>
EOF

  mkdir -p "${out_dir}/EuvWatchApp/Assets.xcassets/AppIcon.appiconset"
  cat > "${out_dir}/EuvWatchApp/Assets.xcassets/AppIcon.appiconset/Contents.json" <<'EOF'
{
  "images": [
    { "filename": "AppIcon.png", "idiom": "watch", "scale": "1x", "size": "1024x1024" }
  ],
  "info": { "author": "euv", "version": 1 }
}
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/EuvWatchApp/Assets.xcassets/AppIcon.appiconset/AppIcon.png" 1024 "${EUV_APP_ICON:-}" || true
  fi

  if [ "${SHELL_ONLY}" -eq 0 ] && [ "$(uname -s)" = "Darwin" ] && rustup target list --installed 2>/dev/null | grep -q "^aarch64-apple-watchos-sim$"; then
    local watch_sdk
    watch_sdk="$(xcrun --sdk watchsimulator --show-sdk-path 2>/dev/null || true)"
    if [ -n "${watch_sdk}" ]; then
      log_info "Building Apple watchOS simulator staticlib (aarch64-apple-watchos-sim)..."
      (
        cd "${build_dir}"
        SDKROOT="${watch_sdk}" cargo build --release --target aarch64-apple-watchos-sim
      )
      local static_lib="${build_dir}/target/aarch64-apple-watchos-sim/release/libeuv_watchos_host.a"
      if [ -f "${static_lib}" ]; then
        mkdir -p "${out_dir}/libs/aarch64-apple-watchos-sim" "${out_dir}/EuvWatch.app"
        cp "${static_lib}" "${out_dir}/libs/aarch64-apple-watchos-sim/libeuv_watchos_host.a"
        cp "${out_dir}/EuvWatchApp/Info.plist" "${out_dir}/EuvWatch.app/Info.plist"
        log_info "Compiling & linking SwiftUI EuvWatch.app binary against libeuv_watchos_host.a..."
        xcrun --sdk watchsimulator swiftc \
          -parse-as-library \
          -target arm64-apple-watchos10.0-simulator \
          -sdk "${watch_sdk}" \
          -O \
          -import-objc-header "${out_dir}/EuvWatchApp/EuvWatchBridge.h" \
          "${out_dir}/EuvWatchApp/EuvWatchApp.swift" \
          "${static_lib}" \
          -framework SwiftUI -framework WatchKit -framework CoreGraphics -framework CoreText -framework CoreFoundation -framework CoreMotion -framework Foundation \
          -o "${out_dir}/EuvWatch.app/EuvWatch"
        local watch_schema
        watch_schema="$(strings "${out_dir}/EuvWatch.app/EuvWatch" | grep -c "euv.ai.schema.v1" || true)"
        log_info "Packaged ${out_dir}/EuvWatch.app/EuvWatch ($(du -h "${out_dir}/EuvWatch.app/EuvWatch" | cut -f1)), release ai-schema=${watch_schema}"
        [ "${watch_schema}" -eq 0 ]
      fi
    fi
  else
    log_info "Generated Apple watchOS SwiftUI + CoreGraphics + Digital Crown + Always-On project in ${out_dir}"
  fi
}

emit_vela_shell() {
  local out_dir="${OUT_BASE}/vela"
  mkdir -p "${out_dir}/src/pages/index" "${out_dir}/src/common"
  cat > "${out_dir}/src/manifest.json" <<'EOF'
{
  "package": "vip.ltpp.euv.vela.watch",
  "name": "Euv Watch",
  "versionName": "0.48.10",
  "versionCode": 4809,
  "minPlatformVersion": 1000,
  "icon": "/common/logo.png",
  "config": {
    "designWidth": 466
  },
  "deviceTypeList": ["watch"],
  "features": [
    { "name": "system.vibrator" },
    { "name": "system.storage" },
    { "name": "system.router" },
    { "name": "system.sensor" }
  ],
  "router": {
    "entry": "pages/index",
    "pages": {
      "pages/index": {
        "component": "index"
      }
    }
  }
}
EOF

  emit_wearable_wasm_bridge_js "${out_dir}/src/common/euv-bridge.js" "hyperos-vela" "round" 466 466 2.0 "/common/euv_app.wasm" "esm"

  cat > "${out_dir}/src/app.ux" <<'EOF'
<script>
export default {
  onCreate() {},
  onDestroy() {}
};
</script>
EOF

  cat > "${out_dir}/src/pages/index/index.ux" <<'EOF'
<template>
  <div class="watch-root">
    <canvas
      id="euv-watch-canvas"
      class="watch-canvas"
      ontouchstart="onTouchStart"
      ontouchmove="onTouchMove"
      ontouchend="onTouchEnd"
      ontouchcancel="onTouchCancel"
    ></canvas>
  </div>
</template>
<style>
  .watch-root {
    width: 466px;
    height: 466px;
    background-color: #09090b;
  }
  .watch-canvas {
    width: 466px;
    height: 466px;
  }
</style>
<script>
import vibrator from '@system.vibrator';
import storage from '@system.storage';
import router from '@system.router';
import euvWasmGlue from '../../common/euv_wasm_glue.js';
import createWearableBridge from '../../common/euv-bridge.js';

export default {
  private: {
    bridge: null
  },
  onReady() {
    const canvas = this.$element('euv-watch-canvas');
    this.bridge = createWearableBridge({ vibrator, storage, router }, euvWasmGlue);
    this.bridge.mount(canvas, { shape: 'round', width: 466, height: 466, dpr: 2.0 });
  },
  onShow() {
    if (this.bridge) this.bridge.dispatchLifecycle(2);
  },
  onHide() {
    if (this.bridge) this.bridge.dispatchLifecycle(3);
  },
  onDestroy() {
    if (this.bridge) {
      this.bridge.dispatchLifecycle(4);
      this.bridge.destroy();
      this.bridge = null;
    }
  },
  onBackPress() {
    if (this.bridge) this.bridge.dispatchGesture(4);
    return false;
  },
  onTouchStart(e) {
    if (this.bridge) this.bridge.dispatchTouch(0, e);
  },
  onTouchMove(e) {
    if (this.bridge) this.bridge.dispatchTouch(1, e);
  },
  onTouchEnd(e) {
    if (this.bridge) this.bridge.dispatchTouch(2, e);
  },
  onTouchCancel(e) {
    if (this.bridge) this.bridge.dispatchTouch(3, e);
  }
};
</script>
EOF

  if [ "${SHELL_ONLY}" -eq 0 ]; then
    build_shared_wasm_host "${RELEASE_MODE}"
    if [ "${HAS_WASM_HOST}" -eq 1 ]; then
      cp "${WASM_HOST_BIN}" "${out_dir}/src/common/euv_app.wasm"
      cp "${WASM_HOST_GLUE_ESM}" "${out_dir}/src/common/euv_wasm_glue.js"
      cp "${WASM_HOST_GLUE_CJS}" "${out_dir}/src/common/euv_wasm_glue.cjs.js"
    fi
  fi
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/common/logo.png" 192 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated Xiaomi HyperOS / Vela Watch host (WASM+Canvas2D, wasm=${HAS_WASM_HOST}) in ${out_dir}"
}

emit_vivo_blueos_shell() {
  local out_dir="${OUT_BASE}/vivo-watch"
  mkdir -p "${out_dir}/src/pages/index" "${out_dir}/src/common"

  cat > "${out_dir}/blueos.config.json" <<'EOF'
{
  "appId": "vip.ltpp.euv.blueos.watch",
  "projectName": "euv-vivo-blueos-watch",
  "appType": "watch",
  "versionName": "0.48.10",
  "versionCode": 4809,
  "minBlueOsVersion": "1.0.0",
  "designWidth": 466,
  "profiles": [
    { "name": "vivo-watch-round", "shape": "round", "width": 466, "height": 466, "dpr": 2.0 },
    { "name": "vivo-watch-gt", "shape": "squircle", "width": 390, "height": 450, "dpr": 2.0 }
  ],
  "wasmRuntime": {
    "module": "src/common/euv_app.wasm",
    "glue": "src/common/euv_wasm_glue.js",
    "bridge": "src/common/euv-bridge.js",
    "entry": "euv_host_init"
  }
}
EOF

  cat > "${out_dir}/src/manifest.json" <<'EOF'
{
  "package": "vip.ltpp.euv.blueos.watch",
  "name": "Euv Watch",
  "versionName": "0.48.10",
  "versionCode": 4809,
  "minPlatformVersion": 1100,
  "icon": "/common/logo.png",
  "deviceTypeList": ["watch"],
  "config": {
    "logLevel": "off",
    "designWidth": 466
  },
  "features": [
    { "name": "blueos.rotary" },
    { "name": "blueos.vibrator" },
    { "name": "blueos.display" },
    { "name": "system.storage" },
    { "name": "system.router" }
  ],
  "router": {
    "entry": "pages/index",
    "pages": {
      "pages/index": {
        "component": "index"
      }
    }
  },
  "display": {
    "titleBar": false,
    "fullScreen": true,
    "backgroundColor": "#09090B"
  }
}
EOF

  emit_wearable_wasm_bridge_js "${out_dir}/src/common/euv-bridge.js" "vivo-watch" "round" 466 466 2.0 "/common/euv_app.wasm" "esm"

  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/common/logo.png" 192 "${EUV_APP_ICON:-}" || true
  fi

  cat > "${out_dir}/src/app.ux" <<'EOF'
<script>
import display from '@blueos.display';
import storage from '@system.storage';

export default {
  euvBlueOsState: {
    ambient: false,
    active: false,
    displayInfo: null
  },
  onCreate() {
    this.euvBlueOsState.active = true;
    if (display && typeof display.getInfo === 'function') {
      display.getInfo({
        success: (info) => {
          this.euvBlueOsState.displayInfo = info;
        }
      });
    }
    if (storage && typeof storage.get === 'function') {
      storage.get({ key: 'euv_theme', success: () => {} });
    }
  },
  onDestroy() {
    this.euvBlueOsState.active = false;
  }
};
</script>
EOF

  cat > "${out_dir}/src/pages/index/index.ux" <<'EOF'
<template>
  <div class="watch-root">
    <canvas
      id="euv-blueos-canvas"
      class="watch-canvas"
      ontouchstart="onTouchStart"
      ontouchmove="onTouchMove"
      ontouchend="onTouchEnd"
      ontouchcancel="onTouchCancel"
    ></canvas>
  </div>
</template>

<style>
  .watch-root {
    width: 466px;
    height: 466px;
    background-color: #09090b;
  }
  .watch-canvas {
    width: 466px;
    height: 466px;
  }
</style>

<script>
import rotary from '@blueos.rotary';
import vibrator from '@blueos.vibrator';
import display from '@blueos.display';
import storage from '@system.storage';
import router from '@system.router';
import euvWasmGlue from '../../common/euv_wasm_glue.js';
import createWearableBridge from '../../common/euv-bridge.js';

export default {
  private: {
    bridge: null
  },
  onReady() {
    const canvas = this.$element('euv-blueos-canvas');
    this.bridge = createWearableBridge({ vibrator, storage, router }, euvWasmGlue);
    const boot = (info) => {
      const w = Number((info && info.width) || 466);
      const h = Number((info && info.height) || 466);
      const shape = w === h ? 'round' : 'squircle';
      this.bridge.mount(canvas, { shape, width: w, height: h, dpr: 2.0 });
    };
    if (display && typeof display.getInfo === 'function') {
      display.getInfo({ success: boot, fail: () => boot(null) });
    } else {
      boot(null);
    }
    if (rotary && typeof rotary.subscribe === 'function') {
      rotary.subscribe({
        callback: (ev) => {
          const delta = Number((ev && (ev.delta || ev.step)) || 0);
          if (this.bridge && delta !== 0) this.bridge.dispatchCrown(delta, 0);
        }
      });
    }
    if (display && typeof display.onAmbientModeChange === 'function') {
      display.onAmbientModeChange({
        callback: (ev) => {
          if (this.bridge) this.bridge.setAmbient(Boolean(ev && ev.ambient));
        }
      });
    }
  },
  onShow() {
    if (this.bridge) this.bridge.dispatchLifecycle(2);
  },
  onHide() {
    if (this.bridge) this.bridge.dispatchLifecycle(3);
  },
  onDestroy() {
    if (rotary && typeof rotary.unsubscribe === 'function') rotary.unsubscribe();
    if (this.bridge) {
      this.bridge.dispatchLifecycle(4);
      this.bridge.destroy();
      this.bridge = null;
    }
  },
  onTouchStart(e) {
    if (this.bridge) this.bridge.dispatchTouch(0, e);
  },
  onTouchMove(e) {
    if (this.bridge) this.bridge.dispatchTouch(1, e);
  },
  onTouchEnd(e) {
    if (this.bridge) this.bridge.dispatchTouch(2, e);
  },
  onTouchCancel(e) {
    if (this.bridge) this.bridge.dispatchTouch(3, e);
  }
};
</script>
EOF

  if [ "${SHELL_ONLY}" -eq 0 ]; then
    build_shared_wasm_host "${RELEASE_MODE}"
    if [ "${HAS_WASM_HOST}" -eq 1 ]; then
      cp "${WASM_HOST_BIN}" "${out_dir}/src/common/euv_app.wasm"
      cp "${WASM_HOST_GLUE_ESM}" "${out_dir}/src/common/euv_wasm_glue.js"
      cp "${WASM_HOST_GLUE_CJS}" "${out_dir}/src/common/euv_wasm_glue.cjs.js"
    fi
  fi
  log_info "Generated vivo BlueOS Watch Studio project (466x466 round + GT squircle, wasm=${HAS_WASM_HOST}) in ${out_dir}"
}

emit_oppo_watch_shell() {
  local out_dir="${OUT_BASE}/oppo-watch"
  mkdir -p "${out_dir}/src/main/java/vip/ltpp/euv/oppowatch" "${out_dir}/src/main/res/mipmap-xxhdpi" "${out_dir}/src/main/res/mipmap-xxxhdpi"

  cat > "${out_dir}/oppo-watch.config.json" <<'EOF'
{
  "vendor": "oppo-watch",
  "ecosystem": "OPPO ColorOS Watch / Wear OS Hybrid",
  "versionName": "0.48.10",
  "versionCode": 4809,
  "display": {
    "shape": "squircle",
    "width": 402,
    "height": 476,
    "dpr": 2.0,
    "hasRotaryCrown": true,
    "supportsAod": true
  },
  "wearOsApkScript": "scripts/build/build-android-apk.sh --wearos"
}
EOF

  cat > "${out_dir}/AndroidManifest.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="vip.ltpp.euv.oppowatch"
    android:versionCode="4809"
    android:versionName="0.48.10">
  <uses-sdk android:minSdkVersion="30" android:targetSdkVersion="35" />
  <uses-feature android:name="android.hardware.type.watch" />
  <uses-permission android:name="android.permission.WAKE_LOCK" />
  <uses-permission android:name="android.permission.VIBRATE" />
  <application
      android:icon="@mipmap/ic_launcher"
      android:label="Euv Watch (OPPO)"
      android:theme="@android:style/Theme.DeviceDefault.NoActionBar">
    <meta-data android:name="com.google.android.wearable.standalone" android:value="true" />
    <activity
        android:name=".EuvOppoWatchActivity"
        android:exported="true"
        android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|uiMode"
        android:launchMode="singleTask">
      <intent-filter>
        <action android:name="android.intent.action.MAIN" />
        <category android:name="android.intent.category.LAUNCHER" />
      </intent-filter>
    </activity>
  </application>
</manifest>
EOF

  cat > "${out_dir}/src/main/java/vip/ltpp/euv/oppowatch/EuvOppoWatchActivity.java" <<'EOF'
package vip.ltpp.euv.oppowatch;

import android.app.Activity;
import android.os.Bundle;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.Choreographer;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.WindowManager;

public final class EuvOppoWatchActivity extends Activity
        implements SurfaceHolder.Callback, Choreographer.FrameCallback {
    static {
        try {
            System.loadLibrary("euv_android_host");
        } catch (UnsatisfiedLinkError ignored) {
        }
    }

    private static native long nativeCreate(int width, int height, float density, boolean isWatch);
    private static native void nativeDestroy(long handle);
    private static native void nativeAttachSurface(long handle, Surface surface, int width, int height);
    private static native void nativeDetachSurface(long handle);
    private static native void nativeStepFrame(long handle, float dtSecs);
    private static native void nativeTouch(long handle, int action, int pointerId, float x, float y);
    private static native void nativeCrown(long handle, float delta);
    private static native void nativeLifecycle(long handle, int tag);

    private long nativeHandle = 0L;
    private SurfaceView surfaceView;
    private boolean ambientMode = false;
    private boolean framePumpActive = false;
    private long lastFrameNanos = 0L;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        float density = Math.max(1.0f, getResources().getDisplayMetrics().density);
        int w = Math.max(120, Math.round(getResources().getDisplayMetrics().widthPixels / density));
        int h = Math.max(120, Math.round(getResources().getDisplayMetrics().heightPixels / density));
        try {
            nativeHandle = nativeCreate(w, h, density, true);
        } catch (UnsatisfiedLinkError ignored) {
            nativeHandle = 0L;
        }
        surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);
        surfaceView.setFocusable(true);
        surfaceView.setFocusableInTouchMode(true);
        setContentView(surfaceView);
    }

    @Override
    protected void onResume() {
        super.onResume();
        ambientMode = false;
        if (nativeHandle != 0L) nativeLifecycle(nativeHandle, 1);
        startFramePump();
    }

    @Override
    protected void onPause() {
        super.onPause();
        ambientMode = true;
        stopFramePump();
        if (nativeHandle != 0L) nativeLifecycle(nativeHandle, 2);
    }

    @Override
    protected void onDestroy() {
        stopFramePump();
        if (nativeHandle != 0L) {
            nativeDestroy(nativeHandle);
            nativeHandle = 0L;
        }
        super.onDestroy();
    }

    private void startFramePump() {
        if (framePumpActive) return;
        framePumpActive = true;
        lastFrameNanos = 0L;
        Choreographer.getInstance().postFrameCallback(this);
    }

    private void stopFramePump() {
        framePumpActive = false;
        Choreographer.getInstance().removeFrameCallback(this);
    }

    @Override
    public void doFrame(long frameTimeNanos) {
        if (!framePumpActive) return;
        float dt = lastFrameNanos > 0L
                ? Math.min(0.05f, Math.max(0.002f, (frameTimeNanos - lastFrameNanos) / 1_000_000_000.0f))
                : (1.0f / 60.0f);
        lastFrameNanos = frameTimeNanos;
        if (nativeHandle != 0L && !ambientMode) {
            nativeStepFrame(nativeHandle, dt);
        }
        Choreographer.getInstance().postFrameCallback(this);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        if (nativeHandle != 0L && holder != null) {
            nativeAttachSurface(nativeHandle, holder.getSurface(), surfaceView.getWidth(), surfaceView.getHeight());
        }
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        if (nativeHandle != 0L && holder != null) {
            nativeAttachSurface(nativeHandle, holder.getSurface(), width, height);
        }
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        if (nativeHandle != 0L) nativeDetachSurface(nativeHandle);
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        if (event != null && nativeHandle != 0L) {
            float density = Math.max(1.0f, getResources().getDisplayMetrics().density);
            int idx = event.getActionIndex();
            nativeTouch(
                    nativeHandle,
                    event.getActionMasked(),
                    event.getPointerId(idx),
                    event.getX(idx) / density,
                    event.getY(idx) / density
            );
            return true;
        }
        return super.onTouchEvent(event);
    }

    @Override
    public boolean onGenericMotionEvent(MotionEvent event) {
        if (event != null
                && event.getAction() == MotionEvent.ACTION_SCROLL
                && event.isFromSource(InputDevice.SOURCE_ROTARY_ENCODER)) {
            float delta = -event.getAxisValue(MotionEvent.AXIS_SCROLL);
            if (delta != 0.0f) {
                if (nativeHandle != 0L) nativeCrown(nativeHandle, delta);
                Vibrator vib = getSystemService(Vibrator.class);
                if (vib != null) {
                    vib.vibrate(VibrationEffect.createPredefined(VibrationEffect.EFFECT_TICK));
                }
                return true;
            }
        }
        return super.onGenericMotionEvent(event);
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_BACK && nativeHandle != 0L) {
            nativeLifecycle(nativeHandle, 4);
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }
}
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/main/res/mipmap-xxhdpi/ic_launcher.png" 144 "${EUV_APP_ICON:-}" || true
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/src/main/res/mipmap-xxxhdpi/ic_launcher.png" 192 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated OPPO ColorOS Watch / Wear OS SurfaceView + Rotary Crown host in ${out_dir}"
}

emit_garmin_shell() {
  local out_dir="${OUT_BASE}/garmin"
  mkdir -p "${out_dir}/source" "${out_dir}/resources/strings" "${out_dir}/resources/drawables"

  cat > "${out_dir}/manifest.xml" <<'EOF'
<?xml version="1.0"?>
<iq:manifest xmlns:iq="http://www.garmin.com/xml/connectiq" version="3">
  <iq:application
      entry="EuvWatchApp"
      id="euv-garmin-connectiq-watch"
      minSdkVersion="4.2.0"
      name="@Strings.AppName"
      launcherIcon="@Drawables.LauncherIcon"
      type="watch-app"
      version="0.48.10">
    <iq:products>
      <iq:product id="fenix7" />
      <iq:product id="epix2" />
      <iq:product id="venu3" />
      <iq:product id="forerunner965" />
    </iq:products>
    <iq:permissions />
    <iq:languages>
      <iq:language>eng</iq:language>
    </iq:languages>
  </iq:application>
</iq:manifest>
EOF

  cat > "${out_dir}/monkey.jungle" <<'EOF'
project.manifest = manifest.xml
EOF

  cat > "${out_dir}/resources/strings/strings.xml" <<'EOF'
<strings>
  <string id="AppName">Euv Watch</string>
</strings>
EOF

  cat > "${out_dir}/resources/drawables/drawables.xml" <<'EOF'
<drawables>
  <bitmap id="LauncherIcon" filename="launcher_icon.png" />
</drawables>
EOF

  cat > "${out_dir}/source/EuvWatchApp.mc" <<'EOF'
import Toybox.Application;
import Toybox.Application.Storage;
import Toybox.Attention;
import Toybox.Graphics;
import Toybox.Lang;
import Toybox.System;
import Toybox.WatchUi;

class EuvWatchView extends WatchUi.View {
    private var mIsAmbient as Boolean = false;
    private var mRouteIndex as Number = 0;
    private var mRoutes as Array<String> = ["Overview", "Reactive", "Charts", "Settings"];

    function initialize() {
        View.initialize();
        var saved = Storage.getValue("euv_route_idx");
        if (saved instanceof Number) {
            mRouteIndex = (saved as Number) % mRoutes.size();
        }
    }

    function stepRoute(delta as Number) as Void {
        var count = mRoutes.size();
        mRouteIndex = (mRouteIndex + delta + count) % count;
        Storage.setValue("euv_route_idx", mRouteIndex);
        if (Attention has :vibrate) {
            Attention.vibrate([new Attention.VibeProfile(40, 25)]);
        }
        WatchUi.requestUpdate();
    }

    function onUpdate(dc as Dc) as Void {
        var w = dc.getWidth();
        var h = dc.getHeight();
        var cx = w / 2;
        var cy = h / 2;
        dc.setColor(Graphics.COLOR_WHITE, Graphics.COLOR_BLACK);
        dc.clear();
        if (mIsAmbient) {
            dc.setColor(Graphics.COLOR_LT_GRAY, Graphics.COLOR_TRANSPARENT);
            dc.drawText(cx, cy - 12, Graphics.FONT_SMALL, "Euv AOD 1Hz", Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER);
            dc.drawText(cx, cy + 16, Graphics.FONT_XTINY, mRoutes[mRouteIndex], Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER);
            return;
        }
        dc.setColor(Graphics.COLOR_BLUE, Graphics.COLOR_TRANSPARENT);
        dc.drawCircle(cx, cy, (w < h ? w : h) / 2 - 4);
        dc.setColor(Graphics.COLOR_WHITE, Graphics.COLOR_TRANSPARENT);
        dc.drawText(cx, cy - 26, Graphics.FONT_SMALL, "Euv Studio", Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER);
        dc.setColor(Graphics.COLOR_GREEN, Graphics.COLOR_TRANSPARENT);
        dc.drawText(cx, cy + 4, Graphics.FONT_MEDIUM, mRoutes[mRouteIndex], Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER);
        var stats = System.getSystemStats();
        dc.setColor(Graphics.COLOR_LT_GRAY, Graphics.COLOR_TRANSPARENT);
        dc.drawText(cx, cy + 36, Graphics.FONT_XTINY, "BAT " + stats.battery.format("%d") + "%", Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER);
    }

    function onEnterSleep() as Void {
        mIsAmbient = true;
        WatchUi.requestUpdate();
    }

    function onExitSleep() as Void {
        mIsAmbient = false;
        WatchUi.requestUpdate();
    }
}

class EuvWatchDelegate extends WatchUi.BehaviorDelegate {
    private var mView as EuvWatchView;

    function initialize(view as EuvWatchView) {
        BehaviorDelegate.initialize();
        mView = view;
    }

    function onNextPage() as Boolean {
        mView.stepRoute(1);
        return true;
    }

    function onPreviousPage() as Boolean {
        mView.stepRoute(-1);
        return true;
    }

    function onSelect() as Boolean {
        mView.stepRoute(1);
        return true;
    }

    function onBack() as Boolean {
        return false;
    }
}

class EuvWatchApp extends Application.AppBase {
    function initialize() {
        AppBase.initialize();
    }

    function getInitialView() as [Views] or [Views, InputDelegates] {
        var view = new EuvWatchView();
        return [view, new EuvWatchDelegate(view)];
    }
}
EOF
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/resources/drawables/launcher_icon.png" 64 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated Garmin Connect IQ (Monkey C + resources + AOD + buttons/storage) in ${out_dir}"
}

emit_zeppos_shell() {
  local out_dir="${OUT_BASE}/zeppos"
  mkdir -p "${out_dir}/page" "${out_dir}/utils" "${out_dir}/assets"
  cat > "${out_dir}/app.json" <<'EOF'
{
  "configVersion": "v3",
  "app": {
    "appId": 45000,
    "appName": "Euv Watch",
    "appType": "app",
    "icon": "icon.png",
    "version": { "code": 4810, "name": "0.48.10" },
    "vender": "ltpp",
    "description": "Euv Native Rust UI Zepp OS Wearable Host"
  },
  "permissions": ["device:os.local_storage"],
  "runtime": {
    "apiVersion": { "compatible": "3.0.0", "target": "3.0.0", "minVersion": "3.0.0" }
  },
  "targets": {
    "round-480": {
      "module": {
        "page": { "pages": ["page/index"] }
      },
      "platforms": [{ "st": "r" }],
      "designWidth": 480
    },
    "squircle-390": {
      "module": {
        "page": { "pages": ["page/index"] }
      },
      "platforms": [{ "st": "s" }],
      "designWidth": 390
    }
  }
}
EOF

  cat > "${out_dir}/app.js" <<'EOF'
App({
  globalData: {
    active: false
  },
  onCreate() {
    this.globalData.active = true;
  },
  onDestroy() {
    this.globalData.active = false;
  }
});
EOF

  emit_wearable_wasm_bridge_js "${out_dir}/utils/euv-bridge.js" "zeppos" "round" 480 480 2.0 "/assets/euv_app.wasm" "cjs"

  cat > "${out_dir}/page/index.js" <<'EOF'
const bridgeMod = require('../utils/euv-bridge');
let wasmGlue = null;
try {
  wasmGlue = require('../utils/euv_wasm_glue');
} catch (_e) {}

Page({
  state: {
    bridge: null,
    canvas: null
  },
  build() {
    const devInfo = (typeof hmSetting !== 'undefined' && hmSetting.getDeviceInfo) ? hmSetting.getDeviceInfo() : {};
    const w = Number(devInfo.width || 480);
    const h = Number(devInfo.height || 480);
    const shape = devInfo.screenShape === 0 ? 'squircle' : 'round';
    if (typeof hmUI !== 'undefined' && hmUI.createWidget) {
      this.state.canvas = hmUI.createWidget(hmUI.widget.CANVAS, { x: 0, y: 0, w, h });
    }
    this.state.bridge = bridgeMod.createWearableBridge({}, wasmGlue);
    if (this.state.canvas) {
      this.state.bridge.mount(this.state.canvas, { shape, width: w, height: h, dpr: 2.0 });
    }
    if (typeof hmApp !== 'undefined' && hmApp.registerSpinEvent) {
      hmApp.registerSpinEvent((_key, degree) => {
        if (this.state.bridge && degree) {
          this.state.bridge.dispatchCrown(degree / 30.0, 0);
        }
        return true;
      });
    }
    if (typeof hmApp !== 'undefined' && hmApp.registerKeyEvent) {
      hmApp.registerKeyEvent((key, action) => {
        if (action === 1 && this.state.bridge) {
          this.state.bridge.dispatchGesture(4);
        }
        return false;
      });
    }
  },
  onDestroy() {
    if (this.state.bridge) {
      this.state.bridge.dispatchLifecycle(4);
      this.state.bridge.destroy();
      this.state.bridge = null;
    }
  }
});
EOF

  if [ "${SHELL_ONLY}" -eq 0 ]; then
    build_shared_wasm_host "${RELEASE_MODE}"
    if [ "${HAS_WASM_HOST}" -eq 1 ]; then
      cp "${WASM_HOST_BIN}" "${out_dir}/assets/euv_app.wasm"
      cp "${WASM_HOST_GLUE_CJS}" "${out_dir}/utils/euv_wasm_glue.js"
    fi
  fi
  if [ -f "${REPO_ROOT}/scripts/env/generate-icon.py" ]; then
    python3 "${REPO_ROOT}/scripts/env/generate-icon.py" \
      "${out_dir}/assets/icon.png" 100 "${EUV_APP_ICON:-}" || true
  fi
  log_info "Generated Amazfit Zepp OS v3 Wearable host (round-480 + squircle-390, wasm=${HAS_WASM_HOST}) in ${out_dir}"
}

for target in "${TARGETS[@]}"; do
  case "${target}" in
    wearos)
      if [ "${SHELL_ONLY}" -eq 1 ]; then
        mkdir -p "${OUT_BASE}/wearos"
        cat > "${OUT_BASE}/wearos/README.txt" <<'EOF'
Wear OS APK target delegates directly to:
  scripts/build/build-android-apk.sh --wearos [--install]
Output APK: dist/wearos/EuvShowcaseWearOS.apk (AVD: euv_wearos_watch)
EOF
        log_info "Wear OS target configured via scripts/build/build-android-apk.sh --wearos"
      else
        if [ "${INSTALL_PKG}" -eq 1 ]; then
          "${REPO_ROOT}/scripts/build/build-android-apk.sh" --wearos --install
        else
          "${REPO_ROOT}/scripts/build/build-android-apk.sh" --wearos
        fi
      fi
      ;;
    watchos)
      emit_watchos_shell
      ;;
    harmony-watch)
      if [ "${SHELL_ONLY}" -eq 1 ]; then
        "${REPO_ROOT}/scripts/build/build-harmony.sh" --device wearable --shell-only --out-dir "${OUT_BASE}/harmony-watch"
      else
        "${REPO_ROOT}/scripts/build/build-harmony.sh" --device wearable --out-dir "${OUT_BASE}/harmony-watch"
      fi
      ;;
    vela)
      emit_vela_shell
      ;;
    vivo-watch)
      emit_vivo_blueos_shell
      ;;
    oppo-watch)
      emit_oppo_watch_shell
      ;;
    garmin)
      emit_garmin_shell
      ;;
    zeppos)
      emit_zeppos_shell
      ;;
    *)
      log_error "Unsupported Wearable vendor: ${target} (expected wearos|watchos|harmony-watch|vela|vivo-watch|oppo-watch|garmin|zeppos|all)"
      exit 1
      ;;
  esac
done
