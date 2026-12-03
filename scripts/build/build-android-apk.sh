#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

TARGET_KIND="${EUV_ANDROID_TARGET:-phone}"
RENDER_MODE_ARG="${EUV_ANDROID_RENDER_MODE:-auto}"
INSTALL_APK=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --install)
      INSTALL_APK=1
      shift
      ;;
    --wearos)
      TARGET_KIND="wearos"
      shift
      ;;
    --target)
      TARGET_KIND="${2:-phone}"
      shift 2
      ;;
    --render-mode)
      RENDER_MODE_ARG="${2:-auto}"
      shift 2
      ;;
    *)
      shift
      ;;
  esac
done

IS_WEAROS=0
if [ "${TARGET_KIND}" = "wearos" ] || [ "${TARGET_KIND}" = "watch" ]; then
  IS_WEAROS=1
fi

case "${RENDER_MODE_ARG}" in
  hardware|gpu)
    HOST_RENDER_MODE_EXPR="RenderMode::Hardware"
    ;;
  hybrid)
    HOST_RENDER_MODE_EXPR="RenderMode::Hybrid"
    ;;
  software|cpu)
    HOST_RENDER_MODE_EXPR="RenderMode::Software"
    ;;
  *)
    HOST_RENDER_MODE_EXPR="RenderMode::Auto"
    ;;
esac

if [ -z "${ANDROID_HOME:-}" ] || [ ! -x "${ANDROID_HOME}/platform-tools/adb" ]; then
  log_info "Android environment missing; running scripts/env/setup-android.sh..."
  "${REPO_ROOT}/scripts/env/setup-android.sh"
  load_local_env
fi

API_LEVEL="${ANDROID_API_LEVEL:-35}"
BUILD_TOOLS="${ANDROID_BUILD_TOOLS:-35.0.0}"
if [ "${IS_WEAROS}" -eq 1 ]; then
  AVD_NAME="${ANDROID_WEAR_AVD_NAME:-euv_wearos_watch}"
  BUILD_DIR="${REPO_ROOT}/target/mobile-hosts/wearos-host"
  OUT_DIR="${REPO_ROOT}/dist/wearos"
  APK_OUT="${OUT_DIR}/EuvShowcaseWearOS.apk"
  HOST_PLATFORM_EXPR="PlatformKind::Wearable"
  APP_LABEL="Euv Watch"
else
  AVD_NAME="${ANDROID_AVD_NAME:-euv_android_phone}"
  BUILD_DIR="${REPO_ROOT}/target/mobile-hosts/android-host"
  OUT_DIR="${REPO_ROOT}/dist/android"
  APK_OUT="${OUT_DIR}/EuvShowcase.apk"
  HOST_PLATFORM_EXPR="PlatformKind::Android"
  APP_LABEL="Euv Studio"
fi
ANDROID_JAR="${ANDROID_HOME}/platforms/android-${API_LEVEL}/android.jar"
BT_DIR="${ANDROID_HOME}/build-tools/${BUILD_TOOLS}"
AAPT2="${BT_DIR}/aapt2"
D8="${BT_DIR}/d8"
ZIPALIGN="${BT_DIR}/zipalign"
APKSIGNER="${BT_DIR}/apksigner"

mkdir -p "${BUILD_DIR}/rust/src" "${BUILD_DIR}/java/vip/ltpp/euv/showcase" "${BUILD_DIR}/stage/lib/arm64-v8a" "${OUT_DIR}"

cat > "${BUILD_DIR}/rust/src/host_config.rs" <<EOF
use euv::{PlatformKind, RenderMode};

pub const HOST_PLATFORM_KIND: PlatformKind = ${HOST_PLATFORM_EXPR};
pub const HOST_RENDER_MODE: RenderMode = ${HOST_RENDER_MODE_EXPR};
pub const HOST_IS_WEAROS: bool = $([ "${IS_WEAROS}" -eq 1 ] && echo "true" || echo "false");
EOF

cat > "${BUILD_DIR}/rust/Cargo.toml" <<EOF
[workspace]

[package]
name = "euv-android-host"
version = "0.49.4"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
euv = { path = "${REPO_ROOT}" }
euv-example = { path = "${REPO_ROOT}/example" }

[profile.release]
opt-level = 3
lto = "thin"
codegen-units = 1
panic = "abort"
strip = "symbols"
EOF

cat > "${BUILD_DIR}/rust/src/lib.rs" <<'EOF'
mod host_config;

use std::cell::Cell;
use std::ffi::{CString, c_char, c_void};
use std::sync::Mutex;
use std::sync::atomic::{AtomicPtr, Ordering};
use euv::{
    AdaptiveUploadPlan, AndroidPresentTelemetry, App, DamageRegion, DeviceMotionSample,
    DirectGpuFrameBatch, GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER,
    GLSL_ES3_BACKDROP_BLUR_VERTEX_SHADER, GLSL_ES3_UI_FRAGMENT_SHADER, GLSL_ES3_UI_VERTEX_SHADER,
    GPU_PRIMITIVE_INSTANCE_BYTES, GlyphKey, GpuPrimitiveInstance, ImeEvent, KeyCode, KeyEvent,
    MAX_REFRESH_RATE_HZ, MIN_REFRESH_RATE_HZ, MemoryPressure, MobileFailoverAction,
    MobileFailoverController, MobilePresentPath, MobileSurfaceFault, MobileUploadStrategy,
    Modifiers, NativeSystemFont, NetworkStatus, PixelDirtyRect, Point, PointerEvent,
    RasterizedGlyph, RenderMode, SafeAreaInsets, SystemEvent, ThemeMode, WindowEvent, WindowId,
    compile_display_list_direct_gpu_batch, damage_region_to_pixel_dirty_rects,
    gles3_scissor_from_top_down, gles3_ui_instance_attribs, register_external_glyph_rasterizer,
    register_native_action_bridge, reset_reactive_runtime, select_adaptive_upload_plan,
};
use euv_example::{ShowcaseState, create_showcase_app_for_platform};

pub type JniEnv = *mut *const JniNativeInterface;
pub type JObject = *mut c_void;
pub type JClass = *mut c_void;
pub type JMethodId = *mut c_void;
pub type JIntArray = *mut c_void;
pub type JByteArray = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub union JValue {
    pub z: u8,
    pub i: i32,
    pub f: f32,
    pub j: i64,
    pub l: JObject,
}

#[repr(C)]
pub struct JniNativeInterface {
    _pad0: [*const c_void; 21],
    new_global_ref: unsafe extern "C" fn(JniEnv, JObject) -> JObject,
    _pad1: *const c_void,
    delete_local_ref: unsafe extern "C" fn(JniEnv, JObject),
    _pad2: [*const c_void; 89],
    get_static_method_id:
        unsafe extern "C" fn(JniEnv, JClass, *const c_char, *const c_char) -> JMethodId,
    _pad3: [*const c_void; 2],
    call_static_object_method_a:
        unsafe extern "C" fn(JniEnv, JClass, JMethodId, *const JValue) -> JObject,
    _pad3b: [*const c_void; 2],
    call_static_boolean_method_a:
        unsafe extern "C" fn(JniEnv, JClass, JMethodId, *const JValue) -> u8,
    _pad4a: [*const c_void; 47],
    new_string_utf: unsafe extern "C" fn(JniEnv, *const c_char) -> JObject,
    _pad4b: [*const c_void; 3],
    get_array_length: unsafe extern "C" fn(JniEnv, JObject) -> i32,
    _pad5: [*const c_void; 28],
    get_byte_array_region: unsafe extern "C" fn(JniEnv, JByteArray, i32, i32, *mut i8),
    _pad6: [*const c_void; 10],
    set_int_array_region: unsafe extern "C" fn(JniEnv, JIntArray, i32, i32, *const i32),
    _pad7: [*const c_void; 18],
    get_direct_buffer_address: unsafe extern "C" fn(JniEnv, JObject) -> *mut c_void,
    get_direct_buffer_capacity: unsafe extern "C" fn(JniEnv, JObject) -> i64,
}

thread_local! {
    static ACTIVE_JNI_ENV: Cell<*mut c_void> = const { Cell::new(std::ptr::null_mut()) };
}
static BRIDGE_INIT_LOCK: Mutex<()> = Mutex::new(());
static BRIDGE_CLASS_REF: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static ACTION_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static GLYPH_METHOD: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

struct JniEnvGuard(*mut c_void);

impl JniEnvGuard {
    fn enter(env: JniEnv) -> Self {
        let prev: *mut c_void = ACTIVE_JNI_ENV.with(|cell: &Cell<*mut c_void>| cell.replace(env.cast()));
        Self(prev)
    }
}

impl Drop for JniEnvGuard {
    fn drop(&mut self) {
        ACTIVE_JNI_ENV.with(|cell: &Cell<*mut c_void>| cell.set(self.0));
    }
}

fn android_native_action_bridge(kind: &str, arg1: &str, arg2: &str) -> bool {
    let env_ptr: *mut c_void = ACTIVE_JNI_ENV.with(Cell::get);
    let cls_ptr: JClass = BRIDGE_CLASS_REF.load(Ordering::Acquire);
    let mid_ptr: JMethodId = ACTION_METHOD.load(Ordering::Acquire);
    if env_ptr.is_null() || cls_ptr.is_null() || mid_ptr.is_null() {
        return false;
    }
    let Ok(c_kind) = CString::new(kind) else {
        return false;
    };
    let Ok(c_a1) = CString::new(arg1) else {
        return false;
    };
    let Ok(c_a2) = CString::new(arg2) else {
        return false;
    };
    let env: JniEnv = env_ptr.cast();
    unsafe {
        let table: &JniNativeInterface = &*(*env);
        let j_kind: JObject = (table.new_string_utf)(env, c_kind.as_ptr());
        let j_a1: JObject = (table.new_string_utf)(env, c_a1.as_ptr());
        let j_a2: JObject = (table.new_string_utf)(env, c_a2.as_ptr());
        let args: [JValue; 3] = [
            JValue { l: j_kind },
            JValue { l: j_a1 },
            JValue { l: j_a2 },
        ];
        let ok: u8 = (table.call_static_boolean_method_a)(env, cls_ptr, mid_ptr, args.as_ptr());
        if !j_kind.is_null() {
            (table.delete_local_ref)(env, j_kind);
        }
        if !j_a1.is_null() {
            (table.delete_local_ref)(env, j_a1);
        }
        if !j_a2.is_null() {
            (table.delete_local_ref)(env, j_a2);
        }
        ok != 0
    }
}

fn android_jni_rasterize_glyph(key: GlyphKey) -> Option<RasterizedGlyph> {
    let env_ptr: *mut c_void = ACTIVE_JNI_ENV.with(Cell::get);
    let cls_ptr: JClass = BRIDGE_CLASS_REF.load(Ordering::Acquire);
    let mid_ptr: JMethodId = GLYPH_METHOD.load(Ordering::Acquire);
    if env_ptr.is_null() || cls_ptr.is_null() || mid_ptr.is_null() {
        return None;
    }
    let size_px: f32 = ((key.get_size_tenths() as f32) * 0.1).clamp(6.0, 256.0);
    let style_flags: i32 = (if key.get_bold() { 1 } else { 0 })
        | (if key.get_italic() { 2 } else { 0 })
        | (if key.get_monospace() { 4 } else { 0 });
    let args: [JValue; 3] = [
        JValue { i: key.get_codepoint() as u32 as i32 },
        JValue { f: size_px },
        JValue { i: style_flags },
    ];
    let env: JniEnv = env_ptr.cast();
    unsafe {
        let table: &JniNativeInterface = &*(*env);
        let arr: JByteArray = (table.call_static_object_method_a)(env, cls_ptr, mid_ptr, args.as_ptr());
        if arr.is_null() {
            return None;
        }
        let len_i32: i32 = (table.get_array_length)(env, arr);
        if len_i32 < 12 {
            (table.delete_local_ref)(env, arr);
            return None;
        }
        let total_len: usize = len_i32 as usize;
        let mut raw: Vec<u8> = vec![0u8; total_len];
        (table.get_byte_array_region)(env, arr, 0, len_i32, raw.as_mut_ptr().cast::<i8>());
        (table.delete_local_ref)(env, arr);
        let out_w: u32 = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        let out_h: u32 = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]);
        let advance: u32 = u32::from_le_bytes([raw[8], raw[9], raw[10], raw[11]]);
        let needed: usize = (out_w as usize).saturating_mul(out_h as usize);
        if out_w == 0 || out_h == 0 || total_len < 12 + needed {
            return None;
        }
        let coverage: Vec<u8> = raw[12..12 + needed].to_vec();
        Some(RasterizedGlyph::new(out_w, out_h, advance.max(1), coverage))
    }
}

pub struct EglPresenter {
    display: *mut c_void,
    context: *mut c_void,
    surface: *mut c_void,
    program: u32,
    texture: u32,
    vao: u32,
    view_loc: i32,
    direct_program: u32,
    direct_vao: u32,
    quad_vbo: u32,
    instance_vbo: u32,
    instance_vbo_cap: usize,
    direct_viewport_loc: i32,
    direct_scroll_loc: i32,
    glyph_r8_tex: u32,
    glyph_rgba8_tex: u32,
    image_tex: u32,
    external_tex: u32,
    blur_program: u32,
    blur_fbo: u32,
    blur_tex_a: u32,
    blur_tex_b: u32,
    blur_w: u32,
    blur_h: u32,
    blur_texel_loc: i32,
    blur_offset_loc: i32,
    blur_mode_loc: i32,
    tex_w: u32,
    tex_h: u32,
    surface_w: u32,
    surface_h: u32,
    context_bound: bool,
    last_sync: *mut c_void,
    egl_create_sync_khr: Option<unsafe extern "C" fn(*mut c_void, u32, *const i32) -> *mut c_void>,
    egl_client_wait_sync_khr: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, i32, u64) -> i32>,
    egl_destroy_sync_khr: Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32>,
    egl_swap_with_damage_khr: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, *const i32, i32) -> u32>,
    egl_presentation_time_android: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, i64) -> u32>,
}

const EGL_NO_DISPLAY: *mut c_void = std::ptr::null_mut();
const EGL_NO_CONTEXT: *mut c_void = std::ptr::null_mut();
const EGL_NO_SURFACE: *mut c_void = std::ptr::null_mut();
const EGL_NO_SYNC_KHR: *mut c_void = std::ptr::null_mut();
const EGL_DEFAULT_DISPLAY: *mut c_void = std::ptr::null_mut();
const EGL_SURFACE_TYPE: i32 = 0x3033;
const EGL_WINDOW_BIT: i32 = 0x0004;
const EGL_RENDERABLE_TYPE: i32 = 0x3040;
const EGL_OPENGL_ES3_BIT: i32 = 0x0040;
const EGL_RED_SIZE: i32 = 0x3024;
const EGL_GREEN_SIZE: i32 = 0x3023;
const EGL_BLUE_SIZE: i32 = 0x3022;
const EGL_ALPHA_SIZE: i32 = 0x3021;
const EGL_NONE: i32 = 0x3038;
const EGL_CONTEXT_CLIENT_VERSION: i32 = 0x3098;
const EGL_CONTEXT_LOST: i32 = 0x300E;
const EGL_SYNC_FENCE_KHR: u32 = 0x30F9;
const EGL_SYNC_FLUSH_COMMANDS_BIT_KHR: i32 = 0x0001;
const EGL_SYNC_WAIT_TIMEOUT_NS: u64 = 16_000_000;
const EGL_MAX_CONTEXT_RECOVERIES: u32 = 2;
const CLOCK_MONOTONIC: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct PosixTimespec {
    tv_sec: i64,
    tv_nsec: i64,
}

unsafe extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut PosixTimespec) -> i32;
}

fn monotonic_time_ns() -> i64 {
    let mut ts: PosixTimespec = PosixTimespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        if clock_gettime(CLOCK_MONOTONIC, &mut ts) == 0 {
            ts.tv_sec.saturating_mul(1_000_000_000).saturating_add(ts.tv_nsec)
        } else {
            0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EglPresentStatus {
    Presented,
    ContextLost,
    Failed,
}

const GL_VERTEX_SHADER: u32 = 0x8B31;
const GL_FRAGMENT_SHADER: u32 = 0x8B30;
const GL_COMPILE_STATUS: u32 = 0x8B81;
const GL_LINK_STATUS: u32 = 0x8B82;
const GL_TEXTURE_2D: u32 = 0x0DE1;
const GL_TEXTURE_MIN_FILTER: u32 = 0x2801;
const GL_TEXTURE_MAG_FILTER: u32 = 0x2800;
const GL_TEXTURE_WRAP_S: u32 = 0x2802;
const GL_TEXTURE_WRAP_T: u32 = 0x2803;
const GL_LINEAR: i32 = 0x2601;
const GL_CLAMP_TO_EDGE: i32 = 0x812F;
const GL_RGBA8: i32 = 0x8058;
const GL_R8: i32 = 0x8229;
const GL_RED: u32 = 0x1903;
const GL_RGBA: u32 = 0x1908;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_UNSIGNED_INT: u32 = 0x1405;
const GL_FLOAT: u32 = 0x1406;
const GL_UNPACK_ALIGNMENT: u32 = 0x0CF5;
const GL_UNPACK_ROW_LENGTH: u32 = 0x0CF2;
const GL_UNPACK_SKIP_ROWS: u32 = 0x0CF3;
const GL_UNPACK_SKIP_PIXELS: u32 = 0x0CF4;
const GL_TEXTURE0: u32 = 0x84C0;
const GL_TEXTURE1: u32 = 0x84C1;
const GL_TEXTURE2: u32 = 0x84C2;
const GL_TEXTURE3: u32 = 0x84C3;
const GL_TRIANGLES: u32 = 0x0004;
const GL_ARRAY_BUFFER: u32 = 0x8892;
const GL_STATIC_DRAW: u32 = 0x88E4;
const GL_STREAM_DRAW: u32 = 0x88E0;
const GL_BLEND: u32 = 0x0BE2;
const GL_SCISSOR_TEST: u32 = 0x0C11;
const GL_SRC_ALPHA: u32 = 0x0302;
const GL_ONE: u32 = 1;
const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
const GL_FRAMEBUFFER: u32 = 0x8D40;
const GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;
const GL_FALSE: u8 = 0;

#[link(name = "EGL")]
unsafe extern "C" {
    fn eglGetError() -> i32;
    fn eglGetProcAddress(procname: *const c_char) -> *const c_void;
    fn eglGetDisplay(display_id: *mut c_void) -> *mut c_void;
    fn eglInitialize(dpy: *mut c_void, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(
        dpy: *mut c_void,
        attrib_list: *const i32,
        configs: *mut *mut c_void,
        config_size: i32,
        num_config: *mut i32,
    ) -> u32;
    fn eglCreateContext(
        dpy: *mut c_void,
        config: *mut c_void,
        share_context: *mut c_void,
        attrib_list: *const i32,
    ) -> *mut c_void;
    fn eglCreateWindowSurface(
        dpy: *mut c_void,
        config: *mut c_void,
        win: *mut ANativeWindow,
        attrib_list: *const i32,
    ) -> *mut c_void;
    fn eglMakeCurrent(
        dpy: *mut c_void,
        draw: *mut c_void,
        read: *mut c_void,
        ctx: *mut c_void,
    ) -> u32;
    fn eglSwapInterval(dpy: *mut c_void, interval: i32) -> u32;
    fn eglSwapBuffers(dpy: *mut c_void, surface: *mut c_void) -> u32;
    fn eglDestroySurface(dpy: *mut c_void, surface: *mut c_void) -> u32;
    fn eglDestroyContext(dpy: *mut c_void, ctx: *mut c_void) -> u32;
}

#[link(name = "GLESv3")]
unsafe extern "C" {
    fn glCreateShader(shader_type: u32) -> u32;
    fn glShaderSource(shader: u32, count: i32, string: *const *const c_char, length: *const i32);
    fn glCompileShader(shader: u32);
    fn glGetShaderiv(shader: u32, pname: u32, params: *mut i32);
    fn glDeleteShader(shader: u32);
    fn glCreateProgram() -> u32;
    fn glAttachShader(program: u32, shader: u32);
    fn glLinkProgram(program: u32);
    fn glGetProgramiv(program: u32, pname: u32, params: *mut i32);
    fn glDeleteProgram(program: u32);
    fn glUseProgram(program: u32);
    fn glGetUniformLocation(program: u32, name: *const c_char) -> i32;
    fn glUniform1i(location: i32, v0: i32);
    fn glUniform1f(location: i32, v0: f32);
    fn glUniform2f(location: i32, v0: f32, v1: f32);
    fn glGenVertexArrays(n: i32, arrays: *mut u32);
    fn glBindVertexArray(array: u32);
    fn glDeleteVertexArrays(n: i32, arrays: *const u32);
    fn glGenBuffers(n: i32, buffers: *mut u32);
    fn glBindBuffer(target: u32, buffer: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glBufferSubData(target: u32, offset: isize, size: isize, data: *const c_void);
    fn glDeleteBuffers(n: i32, buffers: *const u32);
    fn glEnableVertexAttribArray(index: u32);
    fn glVertexAttribPointer(
        index: u32,
        size: i32,
        ty: u32,
        normalized: u8,
        stride: i32,
        pointer: *const c_void,
    );
    fn glVertexAttribIPointer(
        index: u32,
        size: i32,
        ty: u32,
        stride: i32,
        pointer: *const c_void,
    );
    fn glVertexAttribDivisor(index: u32, divisor: u32);
    fn glGenTextures(n: i32, textures: *mut u32);
    fn glActiveTexture(texture: u32);
    fn glBindTexture(target: u32, texture: u32);
    fn glDeleteTextures(n: i32, textures: *const u32);
    fn glTexParameteri(target: u32, pname: u32, param: i32);
    fn glPixelStorei(pname: u32, param: i32);
    fn glTexImage2D(
        target: u32,
        level: i32,
        internalformat: i32,
        width: i32,
        height: i32,
        border: i32,
        format: u32,
        ty: u32,
        pixels: *const c_void,
    );
    fn glTexSubImage2D(
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        width: i32,
        height: i32,
        format: u32,
        ty: u32,
        pixels: *const c_void,
    );
    fn glCopyTexSubImage2D(
        target: u32,
        level: i32,
        xoffset: i32,
        yoffset: i32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    );
    fn glGenFramebuffers(n: i32, framebuffers: *mut u32);
    fn glBindFramebuffer(target: u32, framebuffer: u32);
    fn glFramebufferTexture2D(
        target: u32,
        attachment: u32,
        textarget: u32,
        texture: u32,
        level: i32,
    );
    fn glDeleteFramebuffers(n: i32, framebuffers: *const u32);
    fn glEnable(cap: u32);
    fn glDisable(cap: u32);
    fn glBlendFuncSeparate(src_rgb: u32, dst_rgb: u32, src_alpha: u32, dst_alpha: u32);
    fn glScissor(x: i32, y: i32, width: i32, height: i32);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glClear(mask: u32);
    fn glViewport(x: i32, y: i32, width: i32, height: i32);
    fn glDrawArrays(mode: u32, first: i32, count: i32);
    fn glDrawArraysInstanced(mode: u32, first: i32, count: i32, instancecount: i32);
}

impl EglPresenter {
    fn compile_shader(ty: u32, src: &std::ffi::CStr) -> Option<u32> {
        unsafe {
            let sh: u32 = glCreateShader(ty);
            if sh == 0 {
                return None;
            }
            let ptr: *const c_char = src.as_ptr();
            glShaderSource(sh, 1, &ptr, std::ptr::null());
            glCompileShader(sh);
            let mut ok: i32 = 0;
            glGetShaderiv(sh, GL_COMPILE_STATUS, &mut ok);
            if ok == 0 {
                glDeleteShader(sh);
                return None;
            }
            Some(sh)
        }
    }

    fn link_program(vs_src: &std::ffi::CStr, fs_src: &std::ffi::CStr) -> Option<u32> {
        unsafe {
            let vs: u32 = Self::compile_shader(GL_VERTEX_SHADER, vs_src)?;
            let Some(fs) = Self::compile_shader(GL_FRAGMENT_SHADER, fs_src) else {
                glDeleteShader(vs);
                return None;
            };
            let program: u32 = glCreateProgram();
            glAttachShader(program, vs);
            glAttachShader(program, fs);
            glLinkProgram(program);
            glDeleteShader(vs);
            glDeleteShader(fs);
            let mut linked: i32 = 0;
            glGetProgramiv(program, GL_LINK_STATUS, &mut linked);
            if linked == 0 {
                glDeleteProgram(program);
                return None;
            }
            Some(program)
        }
    }

    fn init_dummy_texture(internalformat: i32, format: u32) -> u32 {
        unsafe {
            let mut tex: u32 = 0;
            glGenTextures(1, &mut tex);
            glBindTexture(GL_TEXTURE_2D, tex);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
            let white: [u8; 4] = [255, 255, 255, 255];
            glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
            glTexImage2D(
                GL_TEXTURE_2D,
                0,
                internalformat,
                1,
                1,
                0,
                format,
                GL_UNSIGNED_BYTE,
                white.as_ptr().cast::<c_void>(),
            );
            tex
        }
    }

    fn bind_instance_attribs_at(instance_vbo: u32, base_byte_offset: usize) {
        unsafe {
            glBindBuffer(GL_ARRAY_BUFFER, instance_vbo);
            for spec in gles3_ui_instance_attribs().iter() {
                let offset_ptr: *const c_void =
                    base_byte_offset.saturating_add(spec.get_byte_offset()) as *const c_void;
                glEnableVertexAttribArray(spec.get_location());
                if spec.get_is_integer() {
                    glVertexAttribIPointer(
                        spec.get_location(),
                        spec.get_components(),
                        GL_UNSIGNED_INT,
                        spec.get_stride(),
                        offset_ptr,
                    );
                } else {
                    glVertexAttribPointer(
                        spec.get_location(),
                        spec.get_components(),
                        GL_FLOAT,
                        GL_FALSE,
                        spec.get_stride(),
                        offset_ptr,
                    );
                }
                glVertexAttribDivisor(spec.get_location(), 1);
            }
        }
    }

    fn has_direct_pipeline(&self) -> bool {
        self.direct_program != 0 && self.direct_vao != 0 && self.instance_vbo != 0
    }

    fn create(win: *mut ANativeWindow, surface_w: u32, surface_h: u32) -> Option<Self> {
        if win.is_null() {
            return None;
        }
        unsafe {
            let display: *mut c_void = eglGetDisplay(EGL_DEFAULT_DISPLAY);
            if display == EGL_NO_DISPLAY {
                return None;
            }
            let mut maj: i32 = 0;
            let mut min: i32 = 0;
            if eglInitialize(display, &mut maj, &mut min) == 0 {
                return None;
            }
            let cfg_attribs: [i32; 13] = [
                EGL_SURFACE_TYPE,
                EGL_WINDOW_BIT,
                EGL_RENDERABLE_TYPE,
                EGL_OPENGL_ES3_BIT,
                EGL_RED_SIZE,
                8,
                EGL_GREEN_SIZE,
                8,
                EGL_BLUE_SIZE,
                8,
                EGL_ALPHA_SIZE,
                8,
                EGL_NONE,
            ];
            let mut config: *mut c_void = std::ptr::null_mut();
            let mut num_cfg: i32 = 0;
            if eglChooseConfig(display, cfg_attribs.as_ptr(), &mut config, 1, &mut num_cfg) == 0
                || num_cfg <= 0
                || config.is_null()
            {
                return None;
            }
            let ctx_attribs: [i32; 3] = [EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE];
            let context: *mut c_void =
                eglCreateContext(display, config, EGL_NO_CONTEXT, ctx_attribs.as_ptr());
            if context == EGL_NO_CONTEXT {
                return None;
            }
            let surface: *mut c_void =
                eglCreateWindowSurface(display, config, win, std::ptr::null());
            if surface == EGL_NO_SURFACE {
                eglDestroyContext(display, context);
                return None;
            }
            if eglMakeCurrent(display, surface, surface, context) == 0 {
                eglDestroySurface(display, surface);
                eglDestroyContext(display, context);
                return None;
            }
            let _ = eglSwapInterval(display, 0);
            let vs_src = c"#version 300 es\nprecision highp float;\nprecision highp int;\nvoid main() {\n    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n    gl_Position = vec4(pos, 0.0, 1.0);\n}\n";
            let fs_src = c"#version 300 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\nuniform highp sampler2D u_tex;\nuniform highp vec2 u_view;\nout highp vec4 frag_color;\nvoid main() {\n    ivec2 tex_size = textureSize(u_tex, 0);\n    highp vec2 view = max(u_view, vec2(1.0));\n    ivec2 view_size = ivec2(view + vec2(0.5));\n    if (tex_size == view_size) {\n        ivec2 texel = ivec2(int(gl_FragCoord.x), tex_size.y - 1 - int(gl_FragCoord.y));\n        frag_color = texelFetch(u_tex, clamp(texel, ivec2(0), tex_size - ivec2(1)), 0);\n    } else {\n        highp vec2 uv = vec2(gl_FragCoord.x, view.y - gl_FragCoord.y) / view;\n        frag_color = texture(u_tex, uv);\n    }\n}\n";
            let Some(program) = Self::link_program(vs_src, fs_src) else {
                eglMakeCurrent(display, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT);
                eglDestroySurface(display, surface);
                eglDestroyContext(display, context);
                return None;
            };
            let mut vao: u32 = 0;
            glGenVertexArrays(1, &mut vao);
            let mut texture: u32 = 0;
            glGenTextures(1, &mut texture);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D, texture);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
            glUseProgram(program);
            let loc: i32 = glGetUniformLocation(program, c"u_tex".as_ptr());
            if loc >= 0 {
                glUniform1i(loc, 0);
            }
            let view_loc: i32 = glGetUniformLocation(program, c"u_view".as_ptr());
            let mut direct_program: u32 = 0;
            let mut direct_vao: u32 = 0;
            let mut quad_vbo: u32 = 0;
            let mut instance_vbo: u32 = 0;
            let mut direct_viewport_loc: i32 = -1;
            let mut direct_scroll_loc: i32 = -1;
            let mut glyph_r8_tex: u32 = 0;
            let mut glyph_rgba8_tex: u32 = 0;
            let mut image_tex: u32 = 0;
            let mut external_tex: u32 = 0;
            if let (Ok(d_vs), Ok(d_fs)) = (
                CString::new(GLSL_ES3_UI_VERTEX_SHADER),
                CString::new(GLSL_ES3_UI_FRAGMENT_SHADER),
            ) && let Some(dp) = Self::link_program(&d_vs, &d_fs)
            {
                direct_program = dp;
                glUseProgram(direct_program);
                direct_viewport_loc = glGetUniformLocation(direct_program, c"u_viewport".as_ptr());
                direct_scroll_loc = glGetUniformLocation(direct_program, c"u_scroll_offset".as_ptr());
                let g_r8_loc: i32 = glGetUniformLocation(direct_program, c"u_glyph_r8".as_ptr());
                if g_r8_loc >= 0 {
                    glUniform1i(g_r8_loc, 0);
                }
                let g_rgba_loc: i32 = glGetUniformLocation(direct_program, c"u_glyph_rgba8".as_ptr());
                if g_rgba_loc >= 0 {
                    glUniform1i(g_rgba_loc, 1);
                }
                let img_loc: i32 = glGetUniformLocation(direct_program, c"u_image_tex".as_ptr());
                if img_loc >= 0 {
                    glUniform1i(img_loc, 2);
                }
                let ext_loc: i32 = glGetUniformLocation(direct_program, c"u_external_tex".as_ptr());
                if ext_loc >= 0 {
                    glUniform1i(ext_loc, 3);
                }
                glGenVertexArrays(1, &mut direct_vao);
                glBindVertexArray(direct_vao);
                glGenBuffers(1, &mut quad_vbo);
                let corners: [f32; 12] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
                glBindBuffer(GL_ARRAY_BUFFER, quad_vbo);
                glBufferData(
                    GL_ARRAY_BUFFER,
                    std::mem::size_of_val(&corners) as isize,
                    corners.as_ptr().cast::<c_void>(),
                    GL_STATIC_DRAW,
                );
                glEnableVertexAttribArray(0);
                glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 8, std::ptr::null());
                glVertexAttribDivisor(0, 0);
                glGenBuffers(1, &mut instance_vbo);
                Self::bind_instance_attribs_at(instance_vbo, 0);
                glyph_r8_tex = Self::init_dummy_texture(GL_R8, GL_RED);
                glyph_rgba8_tex = Self::init_dummy_texture(GL_RGBA8, GL_RGBA);
                image_tex = Self::init_dummy_texture(GL_RGBA8, GL_RGBA);
                external_tex = Self::init_dummy_texture(GL_RGBA8, GL_RGBA);
            }
            let mut blur_program: u32 = 0;
            let mut blur_fbo: u32 = 0;
            let mut blur_tex_a: u32 = 0;
            let mut blur_tex_b: u32 = 0;
            let mut blur_texel_loc: i32 = -1;
            let mut blur_offset_loc: i32 = -1;
            let mut blur_mode_loc: i32 = -1;
            if let (Ok(b_vs), Ok(b_fs)) = (
                CString::new(GLSL_ES3_BACKDROP_BLUR_VERTEX_SHADER),
                CString::new(GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER),
            ) && let Some(bp) = Self::link_program(&b_vs, &b_fs)
            {
                blur_program = bp;
                glUseProgram(blur_program);
                let bt_loc: i32 = glGetUniformLocation(blur_program, c"u_blur_tex".as_ptr());
                if bt_loc >= 0 {
                    glUniform1i(bt_loc, 0);
                }
                blur_texel_loc = glGetUniformLocation(blur_program, c"u_texel_size".as_ptr());
                blur_offset_loc = glGetUniformLocation(blur_program, c"u_blur_offset".as_ptr());
                blur_mode_loc = glGetUniformLocation(blur_program, c"u_blur_pass_mode".as_ptr());
                glGenFramebuffers(1, &mut blur_fbo);
                blur_tex_a = Self::init_dummy_texture(GL_RGBA8, GL_RGBA);
                blur_tex_b = Self::init_dummy_texture(GL_RGBA8, GL_RGBA);
            }
            let create_sync_ptr: *const c_void = eglGetProcAddress(c"eglCreateSyncKHR".as_ptr());
            let wait_sync_ptr: *const c_void = eglGetProcAddress(c"eglClientWaitSyncKHR".as_ptr());
            let destroy_sync_ptr: *const c_void = eglGetProcAddress(c"eglDestroySyncKHR".as_ptr());
            let swap_dmg_ptr: *const c_void =
                eglGetProcAddress(c"eglSwapBuffersWithDamageKHR".as_ptr());
            let pres_time_ptr: *const c_void =
                eglGetProcAddress(c"eglPresentationTimeANDROID".as_ptr());
            Some(Self {
                display,
                context,
                surface,
                program,
                texture,
                vao,
                view_loc,
                direct_program,
                direct_vao,
                quad_vbo,
                instance_vbo,
                instance_vbo_cap: 0,
                direct_viewport_loc,
                direct_scroll_loc,
                glyph_r8_tex,
                glyph_rgba8_tex,
                image_tex,
                external_tex,
                blur_program,
                blur_fbo,
                blur_tex_a,
                blur_tex_b,
                blur_w: 0,
                blur_h: 0,
                blur_texel_loc,
                blur_offset_loc,
                blur_mode_loc,
                tex_w: 0,
                tex_h: 0,
                surface_w,
                surface_h,
                context_bound: true,
                last_sync: EGL_NO_SYNC_KHR,
                egl_create_sync_khr: if create_sync_ptr.is_null() {
                    None
                } else {
                    Some(std::mem::transmute(create_sync_ptr))
                },
                egl_client_wait_sync_khr: if wait_sync_ptr.is_null() {
                    None
                } else {
                    Some(std::mem::transmute(wait_sync_ptr))
                },
                egl_destroy_sync_khr: if destroy_sync_ptr.is_null() {
                    None
                } else {
                    Some(std::mem::transmute(destroy_sync_ptr))
                },
                egl_swap_with_damage_khr: if swap_dmg_ptr.is_null() {
                    None
                } else {
                    Some(std::mem::transmute(swap_dmg_ptr))
                },
                egl_presentation_time_android: if pres_time_ptr.is_null() {
                    None
                } else {
                    Some(std::mem::transmute(pres_time_ptr))
                },
            })
        }
    }

    fn ensure_current_and_wait_sync(&mut self) -> Result<(), EglPresentStatus> {
        unsafe {
            if !self.context_bound {
                if eglMakeCurrent(self.display, self.surface, self.surface, self.context) == 0 {
                    return Err(if eglGetError() == EGL_CONTEXT_LOST {
                        EglPresentStatus::ContextLost
                    } else {
                        EglPresentStatus::Failed
                    });
                }
                self.context_bound = true;
            }
            if self.last_sync != EGL_NO_SYNC_KHR {
                if let Some(wait_fn) = self.egl_client_wait_sync_khr {
                    let _: i32 = wait_fn(
                        self.display,
                        self.last_sync,
                        EGL_SYNC_FLUSH_COMMANDS_BIT_KHR,
                        EGL_SYNC_WAIT_TIMEOUT_NS,
                    );
                }
                if let Some(destroy_fn) = self.egl_destroy_sync_khr {
                    let _: u32 = destroy_fn(self.display, self.last_sync);
                }
                self.last_sync = EGL_NO_SYNC_KHR;
            }
            Ok(())
        }
    }

    fn finish_and_swap(
        &mut self,
        damage_rects: &[[i32; 4]],
    ) -> (EglPresentStatus, Option<u64>) {
        unsafe {
            if let Some(create_fn) = self.egl_create_sync_khr {
                self.last_sync = create_fn(self.display, EGL_SYNC_FENCE_KHR, std::ptr::null());
            }
            let ts_ns: i64 = monotonic_time_ns();
            let mut reported_ts: Option<u64> = None;
            if let Some(pres_fn) = self.egl_presentation_time_android
                && ts_ns > 0
            {
                if pres_fn(self.display, self.surface, ts_ns) != 0 {
                    reported_ts = Some(ts_ns as u64);
                }
            }
            let swapped: u32 = if let Some(dmg_fn) = self.egl_swap_with_damage_khr
                && !damage_rects.is_empty()
            {
                dmg_fn(
                    self.display,
                    self.surface,
                    damage_rects.as_ptr().cast::<i32>(),
                    damage_rects.len() as i32,
                )
            } else {
                eglSwapBuffers(self.display, self.surface)
            };
            if swapped != 0 {
                if reported_ts.is_none() && ts_ns > 0 {
                    reported_ts = Some(ts_ns as u64);
                }
                (EglPresentStatus::Presented, reported_ts)
            } else {
                self.context_bound = false;
                let st: EglPresentStatus = if eglGetError() == EGL_CONTEXT_LOST {
                    EglPresentStatus::ContextLost
                } else {
                    EglPresentStatus::Failed
                };
                (st, None)
            }
        }
    }

    fn present_direct_gpu(
        &mut self,
        batch: &DirectGpuFrameBatch,
    ) -> (EglPresentStatus, Option<u64>) {
        if !self.has_direct_pipeline() {
            return (EglPresentStatus::Failed, None);
        }
        if let Err(st) = self.ensure_current_and_wait_sync() {
            return (st, None);
        }
        let vw: u32 = self.surface_w.max(batch.get_viewport_width()).max(1);
        let vh: u32 = self.surface_h.max(batch.get_viewport_height()).max(1);
        unsafe {
            if let Some(glyph_atlas) = batch.glyph_r8_atlas_ref()
                && glyph_atlas.get_width() > 0
                && glyph_atlas.get_height() > 0
            {
                glActiveTexture(GL_TEXTURE0);
                glBindTexture(GL_TEXTURE_2D, self.glyph_r8_tex);
                glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
                glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
                glPixelStorei(GL_UNPACK_SKIP_ROWS, 0);
                glPixelStorei(GL_UNPACK_SKIP_PIXELS, 0);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    GL_R8,
                    glyph_atlas.get_width() as i32,
                    glyph_atlas.get_height() as i32,
                    0,
                    GL_RED,
                    GL_UNSIGNED_BYTE,
                    glyph_atlas.get_pixels().as_ptr().cast::<c_void>(),
                );
            }
            if let Some(img_atlas) = batch.image_rgba8_atlas_ref()
                && img_atlas.get_width() > 0
                && img_atlas.get_height() > 0
            {
                glActiveTexture(GL_TEXTURE2);
                glBindTexture(GL_TEXTURE_2D, self.image_tex);
                glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
                glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
                glPixelStorei(GL_UNPACK_SKIP_ROWS, 0);
                glPixelStorei(GL_UNPACK_SKIP_PIXELS, 0);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    GL_RGBA8,
                    img_atlas.get_width() as i32,
                    img_atlas.get_height() as i32,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    img_atlas.get_pixels().as_ptr().cast::<c_void>(),
                );
            }
            let prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
            let total_prims: usize = prims.len();
            let byte_len: usize = total_prims.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
            glBindFramebuffer(GL_FRAMEBUFFER, 0);
            glViewport(0, 0, vw as i32, vh as i32);
            glDisable(GL_SCISSOR_TEST);
            let clear: [f32; 4] = batch.get_clear_rgba();
            glClearColor(clear[0], clear[1], clear[2], clear[3]);
            glClear(GL_COLOR_BUFFER_BIT);
            if byte_len > 0 {
                glBindBuffer(GL_ARRAY_BUFFER, self.instance_vbo);
                if byte_len > self.instance_vbo_cap {
                    let alloc: usize = byte_len.max(4096).next_power_of_two();
                    glBufferData(GL_ARRAY_BUFFER, alloc as isize, std::ptr::null(), GL_STREAM_DRAW);
                    self.instance_vbo_cap = alloc;
                }
                glBufferSubData(
                    GL_ARRAY_BUFFER,
                    0,
                    byte_len as isize,
                    prims.as_ptr().cast::<c_void>(),
                );
            }
            let draw_ranges_slice = |egl_self: &EglPresenter, start_idx: usize, end_idx: usize| {
                if byte_len == 0 || start_idx >= end_idx {
                    return;
                }
                glBindFramebuffer(GL_FRAMEBUFFER, 0);
                glViewport(0, 0, vw as i32, vh as i32);
                glEnable(GL_BLEND);
                glBlendFuncSeparate(
                    GL_SRC_ALPHA,
                    GL_ONE_MINUS_SRC_ALPHA,
                    GL_ONE,
                    GL_ONE_MINUS_SRC_ALPHA,
                );
                glEnable(GL_SCISSOR_TEST);
                glUseProgram(egl_self.direct_program);
                if egl_self.direct_viewport_loc >= 0 {
                    glUniform2f(egl_self.direct_viewport_loc, vw as f32, vh as f32);
                }
                glActiveTexture(GL_TEXTURE0);
                glBindTexture(GL_TEXTURE_2D, egl_self.glyph_r8_tex);
                glActiveTexture(GL_TEXTURE1);
                glBindTexture(GL_TEXTURE_2D, egl_self.glyph_rgba8_tex);
                glActiveTexture(GL_TEXTURE2);
                glBindTexture(GL_TEXTURE_2D, egl_self.image_tex);
                glActiveTexture(GL_TEXTURE3);
                glBindTexture(GL_TEXTURE_2D, egl_self.external_tex);
                glBindVertexArray(egl_self.direct_vao);
                for range in batch.get_draw_ranges()[start_idx..end_idx].iter() {
                    let base_inst: usize = range.get_base_instance() as usize;
                    let count: usize = range.get_instance_count() as usize;
                    if count == 0 || base_inst >= total_prims {
                        continue;
                    }
                    let draw_count: usize = count.min(total_prims - base_inst);
                    let sc: [i32; 4] = gles3_scissor_from_top_down(
                        vh,
                        range.get_scissor_x(),
                        range.get_scissor_y(),
                        range.get_scissor_w(),
                        range.get_scissor_h(),
                    );
                    glScissor(sc[0], sc[1], sc[2], sc[3]);
                    if egl_self.direct_scroll_loc >= 0 {
                        glUniform2f(
                            egl_self.direct_scroll_loc,
                            range.get_scroll_x(),
                            range.get_scroll_y(),
                        );
                    }
                    let base_bytes: usize =
                        base_inst.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
                    Self::bind_instance_attribs_at(egl_self.instance_vbo, base_bytes);
                    glDrawArraysInstanced(GL_TRIANGLES, 0, 6, draw_count as i32);
                }
                glDisable(GL_SCISSOR_TEST);
            };
            let total_ranges: usize = batch.get_draw_ranges().len();
            let can_blur: bool =
                !batch.get_backdrop_blurs().is_empty() && self.blur_program != 0 && self.blur_fbo != 0;
            if !can_blur {
                draw_ranges_slice(self, 0, total_ranges);
            } else {
                if self.blur_w != vw || self.blur_h != vh {
                    for &bt in [self.blur_tex_a, self.blur_tex_b].iter() {
                        glActiveTexture(GL_TEXTURE0);
                        glBindTexture(GL_TEXTURE_2D, bt);
                        glTexImage2D(
                            GL_TEXTURE_2D,
                            0,
                            GL_RGBA8,
                            vw as i32,
                            vh as i32,
                            0,
                            GL_RGBA,
                            GL_UNSIGNED_BYTE,
                            std::ptr::null(),
                        );
                    }
                    self.blur_w = vw;
                    self.blur_h = vh;
                }
                let mut range_cursor: usize = 0;
                for pass in batch.get_backdrop_blurs().iter() {
                    let target_layer: u8 = pass.get_layer_id();
                    let mut next_cursor: usize = range_cursor;
                    while next_cursor < total_ranges
                        && batch.get_draw_ranges()[next_cursor].get_layer_id() <= target_layer
                    {
                        next_cursor += 1;
                    }
                    if next_cursor > range_cursor {
                        draw_ranges_slice(self, range_cursor, next_cursor);
                        range_cursor = next_cursor;
                    }
                    glDisable(GL_BLEND);
                    glDisable(GL_SCISSOR_TEST);
                    glActiveTexture(GL_TEXTURE0);
                    glBindTexture(GL_TEXTURE_2D, self.blur_tex_a);
                    glCopyTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 0, 0, vw as i32, vh as i32);
                    glBindFramebuffer(GL_FRAMEBUFFER, self.blur_fbo);
                    glFramebufferTexture2D(
                        GL_FRAMEBUFFER,
                        GL_COLOR_ATTACHMENT0,
                        GL_TEXTURE_2D,
                        self.blur_tex_b,
                        0,
                    );
                    glUseProgram(self.blur_program);
                    glBindVertexArray(self.vao);
                    if self.blur_texel_loc >= 0 {
                        glUniform2f(self.blur_texel_loc, 1.0 / (vw as f32), 1.0 / (vh as f32));
                    }
                    if self.blur_offset_loc >= 0 {
                        glUniform1f(self.blur_offset_loc, 1.5);
                    }
                    if self.blur_mode_loc >= 0 {
                        glUniform1i(self.blur_mode_loc, 0);
                    }
                    glDrawArrays(GL_TRIANGLES, 0, 3);
                    glBindFramebuffer(GL_FRAMEBUFFER, 0);
                    glBindTexture(GL_TEXTURE_2D, self.blur_tex_b);
                    if self.blur_mode_loc >= 0 {
                        glUniform1i(self.blur_mode_loc, 1);
                    }
                    glEnable(GL_SCISSOR_TEST);
                    let b = pass.get_bounds();
                    let sc: [i32; 4] = gles3_scissor_from_top_down(
                        vh,
                        b.get_x().max(0.0) as u32,
                        b.get_y().max(0.0) as u32,
                        b.get_width().max(1.0) as u32,
                        b.get_height().max(1.0) as u32,
                    );
                    glScissor(sc[0], sc[1], sc[2], sc[3]);
                    glDrawArrays(GL_TRIANGLES, 0, 3);
                    glDisable(GL_SCISSOR_TEST);
                }
                if range_cursor < total_ranges {
                    draw_ranges_slice(self, range_cursor, total_ranges);
                }
            }
            glDisable(GL_BLEND);
        }
        self.finish_and_swap(&[])
    }

    fn present_upload_plan(
        &mut self,
        pixels: &[u8],
        fb_w: u32,
        fb_h: u32,
        plan: &AdaptiveUploadPlan,
    ) -> (EglPresentStatus, Option<u64>) {
        let needed: usize = (fb_w as usize).saturating_mul(fb_h as usize).saturating_mul(4);
        if fb_w == 0 || fb_h == 0 || pixels.len() < needed {
            return (EglPresentStatus::Failed, None);
        }
        if plan.get_strategy() == MobileUploadStrategy::None {
            return (EglPresentStatus::Presented, None);
        }
        if let Err(st) = self.ensure_current_and_wait_sync() {
            return (st, None);
        }
        unsafe {
            glBindFramebuffer(GL_FRAMEBUFFER, 0);
            glDisable(GL_BLEND);
            glDisable(GL_SCISSOR_TEST);
            glActiveTexture(GL_TEXTURE0);
            glBindTexture(GL_TEXTURE_2D, self.texture);
            glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
            let mut damage_rects: Vec<[i32; 4]> = Vec::with_capacity(plan.get_rects().len());
            if self.tex_w != fb_w || self.tex_h != fb_h {
                glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    GL_RGBA8,
                    fb_w as i32,
                    fb_h as i32,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    pixels.as_ptr().cast::<c_void>(),
                );
                self.tex_w = fb_w;
                self.tex_h = fb_h;
            } else if plan.get_strategy() == MobileUploadStrategy::FullFrame
                || plan.get_rects().is_empty()
            {
                glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
                glTexSubImage2D(
                    GL_TEXTURE_2D,
                    0,
                    0,
                    0,
                    fb_w as i32,
                    fb_h as i32,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    pixels.as_ptr().cast::<c_void>(),
                );
            } else {
                glPixelStorei(GL_UNPACK_ROW_LENGTH, fb_w as i32);
                for rect in plan.get_rects().iter() {
                    let Some(clamped) = rect.clamp_to(fb_w, fb_h) else {
                        continue;
                    };
                    let rx: u32 = clamped.get_x();
                    let ry: u32 = clamped.get_y();
                    let rw: u32 = clamped.get_width();
                    let rh: u32 = clamped.get_height();
                    let byte_off: usize = ((ry as usize)
                        .saturating_mul(fb_w as usize)
                        .saturating_add(rx as usize))
                    .saturating_mul(4);
                    glTexSubImage2D(
                        GL_TEXTURE_2D,
                        0,
                        rx as i32,
                        ry as i32,
                        rw as i32,
                        rh as i32,
                        GL_RGBA,
                        GL_UNSIGNED_BYTE,
                        pixels.as_ptr().add(byte_off).cast::<c_void>(),
                    );
                    damage_rects.push(gles3_scissor_from_top_down(self.surface_h, rx, ry, rw, rh));
                }
                glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
            }
            glViewport(0, 0, self.surface_w as i32, self.surface_h as i32);
            glUseProgram(self.program);
            if self.view_loc >= 0 {
                glUniform2f(self.view_loc, self.surface_w as f32, self.surface_h as f32);
            }
            glBindVertexArray(self.vao);
            glDrawArrays(GL_TRIANGLES, 0, 3);
            self.finish_and_swap(&damage_rects)
        }
    }

    fn destroy(&mut self) {
        unsafe {
            if self.display != EGL_NO_DISPLAY {
                if self.last_sync != EGL_NO_SYNC_KHR {
                    if let Some(destroy_fn) = self.egl_destroy_sync_khr {
                        let _: u32 = destroy_fn(self.display, self.last_sync);
                    }
                    self.last_sync = EGL_NO_SYNC_KHR;
                }
                let _ = eglMakeCurrent(self.display, self.surface, self.surface, self.context);
                self.context_bound = false;
                for tex in [
                    &mut self.texture,
                    &mut self.glyph_r8_tex,
                    &mut self.glyph_rgba8_tex,
                    &mut self.image_tex,
                    &mut self.external_tex,
                    &mut self.blur_tex_a,
                    &mut self.blur_tex_b,
                ] {
                    if *tex != 0 {
                        glDeleteTextures(1, tex);
                        *tex = 0;
                    }
                }
                for buf in [&mut self.quad_vbo, &mut self.instance_vbo] {
                    if *buf != 0 {
                        glDeleteBuffers(1, buf);
                        *buf = 0;
                    }
                }
                for v in [&mut self.vao, &mut self.direct_vao] {
                    if *v != 0 {
                        glDeleteVertexArrays(1, v);
                        *v = 0;
                    }
                }
                if self.blur_fbo != 0 {
                    glDeleteFramebuffers(1, &self.blur_fbo);
                    self.blur_fbo = 0;
                }
                for prog in [&mut self.program, &mut self.direct_program, &mut self.blur_program] {
                    if *prog != 0 {
                        glDeleteProgram(*prog);
                        *prog = 0;
                    }
                }
                let _ = eglMakeCurrent(
                    self.display,
                    EGL_NO_SURFACE,
                    EGL_NO_SURFACE,
                    EGL_NO_CONTEXT,
                );
                if self.surface != EGL_NO_SURFACE {
                    let _ = eglDestroySurface(self.display, self.surface);
                    self.surface = EGL_NO_SURFACE;
                }
                if self.context != EGL_NO_CONTEXT {
                    let _ = eglDestroyContext(self.display, self.context);
                    self.context = EGL_NO_CONTEXT;
                }
                self.display = EGL_NO_DISPLAY;
            }
        }
    }
}

pub struct EuvAndroidHandle {
    app: App,
    _state: ShowcaseState,
    wid: WindowId,
    native_window: *mut ANativeWindow,
    egl: Option<EglPresenter>,
    surface_generation: u64,
    pending_retry_present: bool,
    pending_retry_surface_gen: u64,
    egl_recovery_attempts: u32,
    egl_fallback_software: bool,
    submit_failure_count: u64,
    target_refresh_hz: f32,
    surface_w: u32,
    surface_h: u32,
    argb: Vec<i32>,
    width: u32,
    height: u32,
    last_step_us: u64,
    last_blit_us: u64,
    uploaded_glyph_revision: u64,
    present_telemetry: AndroidPresentTelemetry,
    failover: MobileFailoverController,
}

#[repr(C)]
pub struct ANativeWindow {
    _private: [u8; 0],
}

#[repr(C)]
pub struct ANativeWindowBuffer {
    pub width: i32,
    pub height: i32,
    pub stride: i32,
    pub format: i32,
    pub bits: *mut c_void,
    pub reserved: [u32; 6],
}

#[repr(C)]
pub struct ARect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

const WINDOW_FORMAT_RGBA_8888: i32 = 1;

#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: JniEnv, surface: JObject) -> *mut ANativeWindow;
    fn ANativeWindow_release(window: *mut ANativeWindow);
    fn ANativeWindow_setBuffersGeometry(
        window: *mut ANativeWindow,
        width: i32,
        height: i32,
        format: i32,
    ) -> i32;
    fn ANativeWindow_lock(
        window: *mut ANativeWindow,
        out_buffer: *mut ANativeWindowBuffer,
        in_out_dirty_bounds: *mut ARect,
    ) -> i32;
    fn ANativeWindow_unlockAndPost(window: *mut ANativeWindow) -> i32;
}

impl Drop for EuvAndroidHandle {
    fn drop(&mut self) {
        if let Some(mut egl) = self.egl.take() {
            egl.destroy();
        }
        if !self.native_window.is_null() {
            unsafe { ANativeWindow_release(self.native_window) };
            self.native_window = std::ptr::null_mut();
        }
    }
}

fn copy_rgba_rect_to_native_window(
    src: &[u8],
    w: usize,
    h: usize,
    buf: &ANativeWindowBuffer,
    dirty: Option<ARect>,
) {
    if buf.bits.is_null() || buf.width <= 0 || buf.height <= 0 || buf.stride <= 0 {
        return;
    }
    let copy_w: usize = w.min(buf.width as usize);
    let copy_h: usize = h.min(buf.height as usize);
    let src_stride: usize = w * 4;
    let dst_stride: usize = (buf.stride as usize) * 4;
    if copy_w == 0 || copy_h == 0 || src.len() < copy_h * src_stride {
        return;
    }
    let (x0, y0, x1, y1): (usize, usize, usize, usize) = match dirty {
        Some(r) => (
            (r.left.max(0) as usize).min(copy_w),
            (r.top.max(0) as usize).min(copy_h),
            (r.right.max(0) as usize).min(copy_w),
            (r.bottom.max(0) as usize).min(copy_h),
        ),
        None => (0, 0, copy_w, copy_h),
    };
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let dst_ptr: *mut u8 = buf.bits.cast::<u8>();
    let row_bytes: usize = (x1 - x0) * 4;
    if x0 == 0 && x1 == copy_w && src_stride == dst_stride && copy_w == w {
        let start_off: usize = y0 * src_stride;
        let total_bytes: usize = (y1 - y0) * row_bytes;
        unsafe {
            std::ptr::copy_nonoverlapping(
                src.as_ptr().add(start_off),
                dst_ptr.add(start_off),
                total_bytes,
            );
        }
        return;
    }
    let x_byte: usize = x0 * 4;
    for y in y0..y1 {
        unsafe {
            std::ptr::copy_nonoverlapping(
                src.as_ptr().add(y * src_stride + x_byte),
                dst_ptr.add(y * dst_stride + x_byte),
                row_bytes,
            );
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeCreate(
    env: JniEnv,
    cls: JClass,
    phys_width: i32,
    phys_height: i32,
    scale: f32,
    refresh_hz: f32,
    safe_top: f32,
    safe_right: f32,
    safe_bottom: f32,
    safe_left: f32,
) -> i64 {
    if !env.is_null() && !cls.is_null() {
        let _init_guard = BRIDGE_INIT_LOCK.lock().ok();
        unsafe {
            let table: &JniNativeInterface = &*(*env);
            if BRIDGE_CLASS_REF.load(Ordering::Acquire).is_null() {
                let global_cls: JClass = (table.new_global_ref)(env, cls);
                let act_mid: JMethodId = (table.get_static_method_id)(
                    env,
                    global_cls,
                    c"invokeNativeAction".as_ptr(),
                    c"(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Z".as_ptr(),
                );
                let glyph_mid: JMethodId = (table.get_static_method_id)(
                    env,
                    global_cls,
                    c"rasterizeGlyph".as_ptr(),
                    c"(IFI)[B".as_ptr(),
                );
                if !global_cls.is_null() {
                    BRIDGE_CLASS_REF.store(global_cls, Ordering::Release);
                    if !act_mid.is_null() {
                        ACTION_METHOD.store(act_mid, Ordering::Release);
                        register_native_action_bridge(android_native_action_bridge);
                    }
                    if !glyph_mid.is_null() {
                        GLYPH_METHOD.store(glyph_mid, Ordering::Release);
                        register_external_glyph_rasterizer(android_jni_rasterize_glyph);
                    }
                }
            }
        }
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    reset_reactive_runtime();
    let Ok((mut app, state)) = create_showcase_app_for_platform(
        host_config::HOST_PLATFORM_KIND,
        host_config::HOST_RENDER_MODE,
    ) else {
        return 0;
    };
    app.get_mut_renderer()
        .get_mut_software()
        .set_font_provider(NativeSystemFont::system());
    let hz: f32 = refresh_hz.clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ);
    app.update_display_refresh_rate_hz(hz);
    let wid: WindowId = app.get_window_state().get_id();
    let pw: u32 = phys_width.max(200) as u32;
    let ph: u32 = phys_height.max(200) as u32;
    let s: f32 = scale.clamp(1.0, 6.0);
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
    let handle = Box::new(EuvAndroidHandle {
        app,
        _state: state,
        wid,
        native_window: std::ptr::null_mut(),
        egl: None,
        surface_generation: 0,
        pending_retry_present: false,
        pending_retry_surface_gen: 0,
        egl_recovery_attempts: 0,
        egl_fallback_software: host_config::HOST_RENDER_MODE == RenderMode::Software,
        submit_failure_count: 0,
        target_refresh_hz: hz,
        surface_w: 0,
        surface_h: 0,
        argb: Vec::new(),
        width: 0,
        height: 0,
        last_step_us: 0,
        last_blit_us: 0,
        uploaded_glyph_revision: 0,
        present_telemetry: AndroidPresentTelemetry::for_path(preferred_path, hz),
        failover: MobileFailoverController::for_preferred(
            preferred_path,
            preferred_path == MobilePresentPath::GpuDirect,
            preferred_path != MobilePresentPath::Software,
        ),
    });
    Box::into_raw(handle) as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeDestroy(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let handle: Box<EuvAndroidHandle> = unsafe { Box::from_raw(ptr as *mut EuvAndroidHandle) };
    drop(handle);
    reset_reactive_runtime();
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeIsRunning(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    if h.app.get_running() { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeUpdateRefreshRate(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    refresh_hz: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let hz: f32 = refresh_hz.clamp(MIN_REFRESH_RATE_HZ, MAX_REFRESH_RATE_HZ);
    h.target_refresh_hz = hz;
    h.app.update_display_refresh_rate_hz(hz);
    if !h.native_window.is_null() {
        let _: bool = euv::android_set_native_window_frame_rate(h.native_window as usize, hz);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeSetSurface(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    surface: JObject,
    phys_width: i32,
    phys_height: i32,
    scale: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.surface_generation = h.surface_generation.wrapping_add(1);
    h.pending_retry_present = false;
    h.pending_retry_surface_gen = h.surface_generation;
    h.egl_recovery_attempts = 0;
    if let Some(mut egl) = h.egl.take() {
        egl.destroy();
    }
    if !h.native_window.is_null() {
        unsafe { ANativeWindow_release(h.native_window) };
        h.native_window = std::ptr::null_mut();
        h.surface_w = 0;
        h.surface_h = 0;
        h.failover.set_surface_valid(false);
    }
    if !surface.is_null() && phys_width > 0 && phys_height > 0 {
        let win: *mut ANativeWindow = unsafe { ANativeWindow_fromSurface(env, surface) };
        if !win.is_null() {
            let pw: u32 = phys_width.max(200) as u32;
            let ph: u32 = phys_height.max(200) as u32;
            let s: f32 = scale.clamp(1.0, 4.5);
            let _: bool = euv::android_set_native_window_frame_rate(win as usize, h.target_refresh_hz);
            let sw_only: bool = host_config::HOST_RENDER_MODE == RenderMode::Software;
            h.egl_fallback_software = sw_only;
            h.uploaded_glyph_revision = 0;
            if !sw_only {
                h.egl = EglPresenter::create(win, pw, ph);
            }
            let direct_ok: bool = h.egl.as_ref().map(EglPresenter::has_direct_pipeline).unwrap_or(false);
            let upload_ok: bool = h.egl.is_some();
            if let Some(egl) = h.egl.as_ref() {
                h.present_telemetry
                    .set_egl_extension_present_time(egl.egl_presentation_time_android.is_some());
                h.present_telemetry
                    .set_egl_extension_swap_damage(egl.egl_swap_with_damage_khr.is_some());
            }
            let preferred_path: MobilePresentPath = if sw_only {
                MobilePresentPath::Software
            } else {
                MobilePresentPath::GpuDirect
            };
            h.failover = MobileFailoverController::for_preferred(preferred_path, direct_ok, upload_ok);
            h.failover.set_surface_valid(true);
            let use_direct_gpu: bool = h.failover.get_active_path() == MobilePresentPath::GpuDirect;
            h.app.get_mut_renderer().set_direct_gpu_present(use_direct_gpu);
            if !upload_ok {
                unsafe {
                    let _ = ANativeWindow_setBuffersGeometry(
                        win,
                        pw as i32,
                        ph as i32,
                        WINDOW_FORMAT_RGBA_8888,
                    );
                }
            }
            h.native_window = win;
            h.surface_w = pw;
            h.surface_h = ph;
            h.app.set_exact_physical_viewport(pw, ph, s);
        }
    }
}

fn present_android_software_fallback(
    h: &mut EuvAndroidHandle,
    pixels: &[u8],
    w: u32,
    ht: u32,
    plan: &AdaptiveUploadPlan,
) -> bool {
    if h.native_window.is_null() || w == 0 || ht == 0 {
        return false;
    }
    if h.surface_w != w || h.surface_h != ht {
        unsafe {
            let _ = ANativeWindow_setBuffersGeometry(
                h.native_window,
                w as i32,
                ht as i32,
                WINDOW_FORMAT_RGBA_8888,
            );
        }
        h.surface_w = w;
        h.surface_h = ht;
    }
    let mut buf: ANativeWindowBuffer = ANativeWindowBuffer {
        width: 0,
        height: 0,
        stride: 0,
        format: 0,
        bits: std::ptr::null_mut(),
        reserved: [0; 6],
    };
    let lock_rc: i32 = unsafe {
        ANativeWindow_lock(h.native_window, &mut buf, std::ptr::null_mut())
    };
    if lock_rc != 0 || buf.bits.is_null() {
        return false;
    }
    if plan.get_strategy() == MobileUploadStrategy::FullFrame || plan.get_rects().is_empty() {
        copy_rgba_rect_to_native_window(pixels, w as usize, ht as usize, &buf, None);
    } else {
        for r in plan.get_rects().iter() {
            let dirty: ARect = ARect {
                left: r.get_x() as i32,
                top: r.get_y() as i32,
                right: r.right() as i32,
                bottom: r.bottom() as i32,
            };
            copy_rgba_rect_to_native_window(pixels, w as usize, ht as usize, &buf, Some(dirty));
        }
    }
    let post_rc: i32 = unsafe { ANativeWindow_unlockAndPost(h.native_window) };
    post_rc == 0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeStepSurfaceWithTimestamp(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    dt: f32,
    force_present: i32,
    choreographer_frame_time_ns: i64,
) -> i32 {
    if ptr == 0 {
        return 0;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    if choreographer_frame_time_ns > 0 {
        h.present_telemetry
            .record_choreographer_frame(choreographer_frame_time_ns as u64, h.target_refresh_hz);
    }
    let t_step = std::time::Instant::now();
    let step_res = h.app.step_game_frame(dt.clamp(1.0 / MAX_REFRESH_RATE_HZ, 0.05));
    h.last_step_us = t_step.elapsed().as_micros() as u64;
    let Ok(stats) = step_res else {
        return 0;
    };
    let retry_needed: bool =
        h.pending_retry_present && h.pending_retry_surface_gen == h.surface_generation;
    let changed: bool = stats.get_pixels_shaded() > 0
        || stats.get_draw_commands() > 0
        || h.width == 0
        || force_present != 0
        || retry_needed;
    if !changed || h.native_window.is_null() {
        h.last_blit_us = 0;
        return 0;
    }
    let t_blit = std::time::Instant::now();
    let mut submitted: bool = false;
    if h.failover.get_active_path() == MobilePresentPath::GpuDirect && h.egl.is_some() {
        let direct_batch: DirectGpuFrameBatch = {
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
        h.width = direct_batch.get_viewport_width();
        h.height = direct_batch.get_viewport_height();
        let (egl_status, egl_ts) = if let Some(egl) = h.egl.as_mut() {
            egl.present_direct_gpu(&direct_batch)
        } else {
            (EglPresentStatus::Failed, None)
        };
        if egl_status == EglPresentStatus::Presented {
            if let Some(atlas) = direct_batch.glyph_r8_atlas_ref() {
                h.uploaded_glyph_revision = atlas.get_revision();
            }
            let blit_us: u64 = t_blit.elapsed().as_micros() as u64;
            h.failover.mark_frame_presented();
            h.present_telemetry
                .record_direct_gpu_present(&direct_batch, egl_ts, blit_us);
            submitted = true;
        } else {
            let fault: MobileSurfaceFault = if egl_status == EglPresentStatus::ContextLost {
                MobileSurfaceFault::ContextLost
            } else {
                MobileSurfaceFault::SubmitFailed
            };
            let action: MobileFailoverAction = h
                .present_telemetry
                .record_fault_with_failover(fault, &mut h.failover);
            if fault == MobileSurfaceFault::ContextLost {
                if let Some(mut stale) = h.egl.take() {
                    stale.destroy();
                }
                h.egl_fallback_software = true;
            }
            if matches!(action, MobileFailoverAction::KeepLastFrameAndSwitch(_)) {
                h.app.get_mut_renderer().set_direct_gpu_present(false);
                let _ = h
                    .app
                    .get_mut_renderer()
                    .capture_reference_framebuffer(DamageRegion::full());
            }
        }
    }
    if !submitted && h.failover.get_active_path() != MobilePresentPath::GpuDirect {
        h.app.get_mut_renderer().set_direct_gpu_present(false);
        if h.app.get_renderer().framebuffer().is_none() {
            let _ = h
                .app
                .get_mut_renderer()
                .capture_reference_framebuffer(DamageRegion::full());
        }
        if let Some(fb) = h.app.get_renderer().framebuffer() {
            let w: u32 = fb.get_width();
            let ht: u32 = fb.get_height();
            let pixels: Vec<u8> = fb.get_pixels().to_vec();
            h.width = w;
            h.height = ht;
            if w > 0 && ht > 0 {
                let dmg = h.app.last_frame_damage();
                let dirty_rects: Vec<PixelDirtyRect> =
                    damage_region_to_pixel_dirty_rects(dmg, w, ht);
                let force_full: bool = force_present != 0 || retry_needed || dmg.get_full_damage();
                let plan: AdaptiveUploadPlan =
                    select_adaptive_upload_plan(w, ht, &dirty_rects, force_full);
                if h.failover.get_active_path() == MobilePresentPath::GpuUpload
                    && !h.egl_fallback_software
                {
                    let (egl_status, egl_ts) = if let Some(egl) = h.egl.as_mut() {
                        egl.present_upload_plan(&pixels, w, ht, &plan)
                    } else {
                        (EglPresentStatus::Failed, None)
                    };
                    if egl_status == EglPresentStatus::Presented {
                        let blit_us: u64 = t_blit.elapsed().as_micros() as u64;
                        h.failover.mark_frame_presented();
                        h.present_telemetry
                            .record_gpu_upload_present(&plan, egl_ts, blit_us);
                        submitted = true;
                    } else {
                        let fault: MobileSurfaceFault =
                            if egl_status == EglPresentStatus::ContextLost {
                                MobileSurfaceFault::ContextLost
                            } else {
                                MobileSurfaceFault::SubmitFailed
                            };
                        let _: MobileFailoverAction = h
                            .present_telemetry
                            .record_fault_with_failover(fault, &mut h.failover);
                        if fault == MobileSurfaceFault::ContextLost {
                            if let Some(mut stale) = h.egl.take() {
                                stale.destroy();
                            }
                            h.egl_fallback_software = true;
                        }
                    }
                }
                if !submitted {
                    if present_android_software_fallback(h, &pixels, w, ht, &plan) {
                        let copy_us: u64 = t_blit.elapsed().as_micros() as u64;
                        h.failover.mark_frame_presented();
                        h.present_telemetry.record_software_present(&plan, copy_us);
                        submitted = true;
                    }
                }
            }
        }
    }
    h.last_blit_us = t_blit.elapsed().as_micros() as u64;
    if submitted {
        h.pending_retry_present = false;
        1
    } else {
        h.pending_retry_present = true;
        h.pending_retry_surface_gen = h.surface_generation;
        h.submit_failure_count = h.submit_failure_count.saturating_add(1);
        -1
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeStepSurface(
    env: JniEnv,
    cls: JObject,
    ptr: i64,
    dt: f32,
    force_present: i32,
) -> i32 {
    unsafe {
        Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeStepSurfaceWithTimestamp(
            env,
            cls,
            ptr,
            dt,
            force_present,
            0,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeRotaryScroll(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    dx: f32,
    dy: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let clean_x: f32 = if dx.is_finite() { dx } else { 0.0 };
    let clean_y: f32 = if dy.is_finite() { dy } else { 0.0 };
    h.app
        .dispatch_window_event(WindowEvent::Scroll(h.wid, Point::new(clean_x, clean_y)));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeAmbientModeChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    ambient: i32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let is_ambient: bool = ambient != 0;
    h.app
        .dispatch_system_event(SystemEvent::LowPowerModeChanged(is_ambient));
    if is_ambient {
        h.app.dispatch_system_event(SystemEvent::Inactive);
    } else {
        h.app.dispatch_system_event(SystemEvent::Foreground);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetLastStepUs(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i64 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.last_step_us as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetLastBlitUs(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i64 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.last_blit_us as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetCpuMirrorActive(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    if ptr == 0 {
        return 1;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    if h.present_telemetry.get_base().get_cpu_mirror_active() { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetActivePresentPath(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    if ptr == 0 {
        return MobilePresentPath::Software as i32;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.present_telemetry.get_base().get_active_path() as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetUploadStrategy(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    if ptr == 0 {
        return MobileUploadStrategy::None as i32;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.present_telemetry.get_base().get_upload_strategy() as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetLastUploadBytes(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i64 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.present_telemetry.get_base().get_upload_bytes_last_frame() as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetSubmitFailures(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i64 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.present_telemetry.get_base().get_submit_failures() as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetPresentFailures(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i64 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.present_telemetry.get_base().get_present_failures() as i64
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetLastPresentTimestampNs(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i64 {
    if ptr == 0 {
        return -1;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    match h.present_telemetry.try_get_egl_presentation_time_ns() {
        Some(ts) => ts as i64,
        None => -1,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeResize(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    phys_width: i32,
    phys_height: i32,
    scale: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let pw: u32 = phys_width.max(200) as u32;
    let ph: u32 = phys_height.max(200) as u32;
    let s: f32 = scale.clamp(1.0, 4.5);
    h.app.set_exact_physical_viewport(pw, ph, s);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeSetSafeArea(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        h.wid,
        SafeAreaInsets::new(top.max(0.0), right.max(0.0), bottom.max(0.0), left.max(0.0)),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeTouchDown(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    pointer_id: i32,
    x: f32,
    y: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_window_event(WindowEvent::PointerDown(
        h.wid,
        PointerEvent::touch((pointer_id as u64).saturating_add(1), x, y),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeTouchMove(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    pointer_id: i32,
    x: f32,
    y: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_window_event(WindowEvent::PointerMove(
        h.wid,
        PointerEvent::touch((pointer_id as u64).saturating_add(1), x, y),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeTouchUp(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    pointer_id: i32,
    x: f32,
    y: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_window_event(WindowEvent::PointerUp(
        h.wid,
        PointerEvent::touch((pointer_id as u64).saturating_add(1), x, y),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeTouchCancel(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    pointer_id: i32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let mapped_id: u64 = if pointer_id < 0 {
        0
    } else {
        (pointer_id as u64).saturating_add(1)
    };
    h.app
        .dispatch_window_event(WindowEvent::PointerCancel(h.wid, mapped_id));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeFlushTouchBatch(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    direct_buf: JObject,
    count: i32,
    active_mask: i64,
) {
    if ptr == 0 || env.is_null() || direct_buf.is_null() {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let rec_count: usize = count.max(0) as usize;
    let byte_len: usize = rec_count.saturating_mul(euv::ANDROID_TOUCH_BATCH_RECORD_BYTES);
    if byte_len > 0 {
        unsafe {
            let table: &JniNativeInterface = &*(*env);
            let raw_ptr: *mut c_void = (table.get_direct_buffer_address)(env, direct_buf);
            let cap: i64 = (table.get_direct_buffer_capacity)(env, direct_buf);
            if !raw_ptr.is_null() && cap >= byte_len as i64 {
                let bytes: &[u8] = std::slice::from_raw_parts(raw_ptr.cast::<u8>(), byte_len);
                let entries: Vec<euv::AndroidTouchBatchEntry> =
                    euv::android_decode_touch_batch(bytes);
                for entry in entries.into_iter() {
                    let pid: u64 = (entry.get_pointer_id().max(0) as u64).saturating_add(1);
                    let x: f32 = entry.get_x();
                    let y: f32 = entry.get_y();
                    match entry.get_action() {
                        0 | 5 => {
                            h.app.dispatch_window_event(WindowEvent::PointerDown(
                                h.wid,
                                PointerEvent::touch(pid, x, y),
                            ));
                        }
                        2 => {
                            h.app.dispatch_window_event(WindowEvent::PointerMove(
                                h.wid,
                                PointerEvent::touch(pid, x, y),
                            ));
                        }
                        1 | 6 => {
                            h.app.dispatch_window_event(WindowEvent::PointerUp(
                                h.wid,
                                PointerEvent::touch(pid, x, y),
                            ));
                        }
                        3 => {
                            let cancel_id: u64 = if entry.get_pointer_id() < 0 { 0 } else { pid };
                            h.app.dispatch_window_event(WindowEvent::PointerCancel(
                                h.wid,
                                cancel_id,
                            ));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    let bits: u64 = active_mask as u64;
    let mut live_ids: Vec<u64> = Vec::with_capacity(bits.count_ones() as usize);
    for bit in 0_u64..63_u64 {
        if (bits & (1_u64 << bit)) != 0 {
            live_ids.push(bit + 1);
        }
    }
    h.app.reconcile_active_touch_ids(&live_ids);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeTouchSyncMask(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    active_mask: i64,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let bits: u64 = active_mask as u64;
    let mut live_ids: Vec<u64> = Vec::with_capacity(bits.count_ones() as usize);
    for bit in 0_u64..63_u64 {
        if (bits & (1_u64 << bit)) != 0 {
            live_ids.push(bit + 1);
        }
    }
    h.app.reconcile_active_touch_ids(&live_ids);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeImeDisabled(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app
        .dispatch_window_event(WindowEvent::Ime(h.wid, ImeEvent::Disabled));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeSystemBack(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_window_event(WindowEvent::KeyDown(
        h.wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
}

fn read_jni_utf8(env: JniEnv, utf8_bytes: JByteArray) -> Option<String> {
    if env.is_null() || utf8_bytes.is_null() {
        return None;
    }
    unsafe {
        let table: &JniNativeInterface = &*(*env);
        let len: i32 = (table.get_array_length)(env, utf8_bytes);
        if len > 0 {
            let mut buf: Vec<u8> = vec![0; len as usize];
            (table.get_byte_array_region)(env, utf8_bytes, 0, len, buf.as_mut_ptr().cast::<i8>());
            String::from_utf8(buf).ok()
        } else {
            None
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeSystemLifecycle(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    tag: i32,
) {
    if ptr == 0 {
        return;
    }
    let ev: SystemEvent = match tag {
        1 => SystemEvent::Appear,
        2 => SystemEvent::Disappear,
        3 => SystemEvent::Foreground,
        4 => SystemEvent::Inactive,
        5 => SystemEvent::Background,
        6 => SystemEvent::Terminate,
        _ => return,
    };
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_system_event(ev);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeFocusChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    focused: i32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app
        .dispatch_system_event(SystemEvent::FocusChanged(focused != 0));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeKeyboardChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    visible: i32,
    height: f32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app
        .dispatch_system_event(SystemEvent::KeyboardVisibilityChanged {
            visible: visible != 0,
            height: height.max(0.0),
        });
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeThemeChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    is_dark: i32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let mode: ThemeMode = if is_dark != 0 {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    h.app.dispatch_system_event(SystemEvent::ThemeChanged(mode));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeMemoryWarning(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    level: i32,
) {
    if ptr == 0 {
        return;
    }
    let pressure: MemoryPressure = if level >= 2 {
        MemoryPressure::Critical
    } else {
        MemoryPressure::Warning
    };
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app
        .dispatch_system_event(SystemEvent::MemoryWarning(pressure));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeLowPowerChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    enabled: i32,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app
        .dispatch_system_event(SystemEvent::LowPowerModeChanged(enabled != 0));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeNetworkChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    status_tag: i32,
) {
    if ptr == 0 {
        return;
    }
    let status: NetworkStatus = match status_tag {
        0 => NetworkStatus::Offline,
        1 => NetworkStatus::Online,
        2 => NetworkStatus::Wifi,
        3 => NetworkStatus::Cellular,
        _ => NetworkStatus::Unknown,
    };
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app
        .dispatch_system_event(SystemEvent::NetworkStatusChanged(status));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeLocaleChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    utf8_bytes: JByteArray,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    if let Some(locale) = read_jni_utf8(env, utf8_bytes)
        && !locale.is_empty()
    {
        h.app
            .dispatch_system_event(SystemEvent::LocaleChanged(locale));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeDeepLink(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    utf8_bytes: JByteArray,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    if let Some(uri) = read_jni_utf8(env, utf8_bytes)
        && !uri.is_empty()
    {
        h.app.dispatch_system_event(SystemEvent::DeepLink(uri));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeClipboardChanged(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_system_event(SystemEvent::ClipboardChanged);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeDeviceMotion(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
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
    timestamp_ns: i64,
) {
    if ptr == 0 {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let sample: DeviceMotionSample = DeviceMotionSample::from_vectors(
        [gx, gy, gz],
        [lx, ly, lz],
        [wx, wy, wz],
        [pitch, roll, yaw],
        timestamp_ns.max(0) as u64,
        true,
    );
    h.app
        .dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(sample)));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeTextInput(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    utf8_bytes: JByteArray,
) {
    if ptr == 0 || env.is_null() || utf8_bytes.is_null() {
        return;
    }
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let text_opt: Option<String> = unsafe {
        let table: &JniNativeInterface = &*(*env);
        let len: i32 = (table.get_array_length)(env, utf8_bytes);
        if len > 0 {
            let mut buf: Vec<u8> = vec![0; len as usize];
            (table.get_byte_array_region)(env, utf8_bytes, 0, len, buf.as_mut_ptr().cast::<i8>());
            String::from_utf8(buf).ok()
        } else {
            None
        }
    };
    if let Some(text) = text_opt
        && !text.is_empty()
    {
        h.app
            .dispatch_window_event(WindowEvent::TextInput(h.wid, text));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeKeyDown(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    key_tag: i32,
) {
    if ptr == 0 {
        return;
    }
    let code: KeyCode = match key_tag {
        1 => KeyCode::Backspace,
        2 => KeyCode::Enter,
        3 => KeyCode::Tab,
        4 => KeyCode::Escape,
        _ => return,
    };
    let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    h.app.dispatch_window_event(WindowEvent::KeyDown(
        h.wid,
        KeyEvent::new(code, Modifiers::default(), false),
    ));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeCopyFramebufferDirect(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    out_rgba: JObject,
    max_bytes: i32,
) -> i32 {
    if ptr == 0 || env.is_null() || out_rgba.is_null() || max_bytes <= 0 {
        return 0;
    }
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    if let Some(fb) = h.app.get_renderer().framebuffer() {
        let w: u32 = fb.get_width();
        let ht: u32 = fb.get_height();
        let src: &[u8] = fb.get_pixels().as_slice();
        let byte_count: usize = (w as usize) * (ht as usize) * 4;
        h.width = w;
        h.height = ht;
        unsafe {
            let table: &JniNativeInterface = &*(*env);
            let dst_ptr: *mut c_void = (table.get_direct_buffer_address)(env, out_rgba);
            let cap: i64 = (table.get_direct_buffer_capacity)(env, out_rgba);
            if !dst_ptr.is_null() && cap >= byte_count as i64 && (max_bytes as usize) >= byte_count && src.len() >= byte_count {
                std::ptr::copy_nonoverlapping(src.as_ptr(), dst_ptr.cast::<u8>(), byte_count);
                return 1;
            }
        }
    }
    0
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeStepFrameDirect(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    dt: f32,
    out_rgba: JObject,
    max_bytes: i32,
) -> i32 {
    if ptr == 0 || env.is_null() || out_rgba.is_null() || max_bytes <= 0 {
        return 0;
    }
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let step_res = {
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        h.app.step_game_frame(dt.clamp(1.0 / MAX_REFRESH_RATE_HZ, 0.05))
    };
    let Ok(stats) = step_res else {
        return 0;
    };
    let changed: bool = stats.get_pixels_shaded() > 0 || h.width == 0;
    if changed && let Some(fb) = h.app.get_renderer().framebuffer() {
        let w: u32 = fb.get_width();
        let ht: u32 = fb.get_height();
        let src: &[u8] = fb.get_pixels().as_slice();
        let byte_count: usize = (w as usize) * (ht as usize) * 4;
        h.width = w;
        h.height = ht;
        unsafe {
            let table: &JniNativeInterface = &*(*env);
            let dst_ptr: *mut c_void = (table.get_direct_buffer_address)(env, out_rgba);
            let cap: i64 = (table.get_direct_buffer_capacity)(env, out_rgba);
            if !dst_ptr.is_null() && cap > 0 {
                let copy_len: usize = byte_count
                    .min(src.len())
                    .min(max_bytes as usize)
                    .min(cap as usize);
                if copy_len > 0 {
                    std::ptr::copy_nonoverlapping(src.as_ptr(), dst_ptr.cast::<u8>(), copy_len);
                }
            }
        }
    }
    if changed { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeStepFrame(
    env: JniEnv,
    _cls: JObject,
    ptr: i64,
    dt: f32,
    out_pixels: JIntArray,
    max_len: i32,
) -> i32 {
    if ptr == 0 || env.is_null() || out_pixels.is_null() {
        return 0;
    }
    let h: &mut EuvAndroidHandle = unsafe { &mut *(ptr as *mut EuvAndroidHandle) };
    let step_res = {
        let _jni_guard: JniEnvGuard = JniEnvGuard::enter(env);
        h.app.step_game_frame(dt.clamp(1.0 / MAX_REFRESH_RATE_HZ, 0.05))
    };
    let Ok(stats) = step_res else {
        return 0;
    };
    let changed: bool = stats.get_pixels_shaded() > 0 || h.argb.is_empty();
    if changed && let Some(fb) = h.app.get_renderer().framebuffer() {
        let w: u32 = fb.get_width();
        let ht: u32 = fb.get_height();
        let src: &[u8] = fb.get_pixels().as_slice();
        let pixel_count: usize = (w as usize) * (ht as usize);
        h.width = w;
        h.height = ht;
        h.argb.resize(pixel_count, 0);
        for (idx, chunk) in src.chunks_exact(4).take(pixel_count).enumerate() {
            let r: u32 = chunk[0] as u32;
            let g: u32 = chunk[1] as u32;
            let b: u32 = chunk[2] as u32;
            let a: u32 = chunk[3] as u32;
            h.argb[idx] = ((a << 24) | (r << 16) | (g << 8) | b) as i32;
        }
        let copy_len: i32 = (pixel_count as i32).min(max_len);
        if copy_len > 0 {
            unsafe {
                let table: &JniNativeInterface = &*(*env);
                (table.set_int_array_region)(env, out_pixels, 0, copy_len, h.argb.as_ptr());
            }
        }
    }
    if changed { 1 } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetWidth(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.width as i32
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn Java_vip_ltpp_euv_showcase_EuvNativeBridge_nativeGetHeight(
    _env: JniEnv,
    _cls: JObject,
    ptr: i64,
) -> i32 {
    if ptr == 0 {
        return 0;
    }
    let h: &EuvAndroidHandle = unsafe { &*(ptr as *const EuvAndroidHandle) };
    h.height as i32
}
EOF

cat > "${BUILD_DIR}/java/vip/ltpp/euv/showcase/EuvNativeBridge.java" <<'EOF'
package vip.ltpp.euv.showcase;

import android.app.Activity;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Build;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.util.Log;
import android.view.Surface;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.widget.Toast;
import java.lang.ref.WeakReference;
import java.nio.ByteBuffer;

public final class EuvNativeBridge {
    private static final String CHANNEL_ID = "euv_native_alerts";
    private static final Object HOST_LOCK = new Object();
    private static final Object NATIVE_LOAD_LOCK = new Object();
    private static final Object GLYPH_LOCK = new Object();
    private static final Paint GLYPH_PAINT = new Paint(Paint.ANTI_ALIAS_FLAG | Paint.SUBPIXEL_TEXT_FLAG | Paint.LINEAR_TEXT_FLAG);
    private static final Rect GLYPH_BOUNDS = new Rect();
    private static Bitmap glyphBitmap = null;
    private static Canvas glyphCanvas = null;
    private static int[] glyphPixels = new int[0];
    private static final Typeface[] GLYPH_TYPEFACES = new Typeface[8];

    private static Typeface resolveTypeface(int styleFlags) {
        int idx = styleFlags & 7;
        Typeface cached = GLYPH_TYPEFACES[idx];
        if (cached != null) return cached;
        boolean bold = (idx & 1) != 0;
        boolean italic = (idx & 2) != 0;
        boolean mono = (idx & 4) != 0;
        Typeface base = mono ? Typeface.MONOSPACE : Typeface.SANS_SERIF;
        Typeface created;
        if (Build.VERSION.SDK_INT >= 28) {
            created = Typeface.create(base, bold ? 700 : 400, italic);
        } else {
            int tfStyle = (bold ? Typeface.BOLD : 0) | (italic ? Typeface.ITALIC : 0);
            created = Typeface.create(base, tfStyle);
        }
        GLYPH_TYPEFACES[idx] = created;
        return created;
    }

    public static byte[] rasterizeGlyph(int codepoint, float sizePx, int styleFlags) {
        if (codepoint <= 0 || !Float.isFinite(sizePx) || sizePx < 1.0f) {
            return null;
        }
        synchronized (GLYPH_LOCK) {
            float clampedSize = Math.max(6.0f, Math.min(256.0f, sizePx));
            GLYPH_PAINT.setTypeface(resolveTypeface(styleFlags));
            GLYPH_PAINT.setTextSize(clampedSize);
            GLYPH_PAINT.setColor(0xFFFFFFFF);
            GLYPH_PAINT.setAntiAlias(true);
            GLYPH_PAINT.setSubpixelText(true);
            GLYPH_PAINT.setLinearText(true);
            String text = new String(Character.toChars(codepoint));
            Paint.FontMetricsInt fm = GLYPH_PAINT.getFontMetricsInt();
            int ascent = Math.max(-fm.ascent, (int) Math.ceil(clampedSize * 0.80f));
            int descent = Math.max(fm.descent, (int) Math.ceil(clampedSize * 0.24f));
            int outH = Math.min(512, Math.max(8, ascent + descent) + 2);
            float rawAdv = GLYPH_PAINT.measureText(text);
            int advPx = Math.max(2, Math.round(rawAdv));
            GLYPH_PAINT.getTextBounds(text, 0, text.length(), GLYPH_BOUNDS);
            int padLeft = GLYPH_BOUNDS.left < 0 ? -GLYPH_BOUNDS.left : 0;
            int contentRight = Math.max(advPx, padLeft + Math.max(0, GLYPH_BOUNDS.right));
            int outW = Math.min(512, Math.max(4, contentRight + 3));
            if (glyphBitmap == null || glyphBitmap.getWidth() < outW || glyphBitmap.getHeight() < outH) {
                int bw = Math.max(outW, glyphBitmap != null ? glyphBitmap.getWidth() : 128);
                int bh = Math.max(outH, glyphBitmap != null ? glyphBitmap.getHeight() : 128);
                glyphBitmap = Bitmap.createBitmap(bw, bh, Bitmap.Config.ARGB_8888);
                glyphCanvas = new Canvas(glyphBitmap);
            }
            glyphBitmap.eraseColor(0);
            glyphCanvas.drawText(text, padLeft + 1.0f, ascent + 1.0f, GLYPH_PAINT);
            int count = outW * outH;
            if (glyphPixels.length < count) {
                glyphPixels = new int[count];
            }
            glyphBitmap.getPixels(glyphPixels, 0, outW, 0, 0, outW, outH);
            byte[] out = new byte[12 + count];
            out[0] = (byte) (outW & 0xFF);
            out[1] = (byte) ((outW >>> 8) & 0xFF);
            out[2] = (byte) ((outW >>> 16) & 0xFF);
            out[3] = (byte) ((outW >>> 24) & 0xFF);
            out[4] = (byte) (outH & 0xFF);
            out[5] = (byte) ((outH >>> 8) & 0xFF);
            out[6] = (byte) ((outH >>> 16) & 0xFF);
            out[7] = (byte) ((outH >>> 24) & 0xFF);
            out[8] = (byte) (advPx & 0xFF);
            out[9] = (byte) ((advPx >>> 8) & 0xFF);
            out[10] = (byte) ((advPx >>> 16) & 0xFF);
            out[11] = (byte) ((advPx >>> 24) & 0xFF);
            for (int i = 0; i < count; i++) {
                out[12 + i] = (byte) ((glyphPixels[i] >>> 24) & 0xFF);
            }
            return out;
        }
    }
    private static volatile boolean nativeLibLoaded = false;
    private static WeakReference<Activity> hostActivity = new WeakReference<>(null);
    private static long activeSessionGen = 0L;
    private static int notifSeq = 100;

    public static void ensureNativeLibraryLoaded() {
        if (nativeLibLoaded) return;
        synchronized (NATIVE_LOAD_LOCK) {
            if (!nativeLibLoaded) {
                System.loadLibrary("euv_android_host");
                nativeLibLoaded = true;
            }
        }
    }

    public static long registerHostActivity(Activity activity) {
        synchronized (HOST_LOCK) {
            activeSessionGen += 1L;
            hostActivity = new WeakReference<>(activity);
            return activeSessionGen;
        }
    }

    public static void activateHostActivity(Activity activity, long sessionGen) {
        if (activity == null || activity.isFinishing() || activity.isDestroyed()) {
            return;
        }
        synchronized (HOST_LOCK) {
            Activity current = hostActivity.get();
            if (sessionGen >= activeSessionGen || current == null || current.isFinishing() || current.isDestroyed()) {
                if (sessionGen > activeSessionGen) {
                    activeSessionGen = sessionGen;
                }
                hostActivity = new WeakReference<>(activity);
            }
        }
    }

    public static void clearHostActivity(Activity activity, long sessionGen) {
        synchronized (HOST_LOCK) {
            if (hostActivity.get() == activity && sessionGen == activeSessionGen) {
                hostActivity = new WeakReference<>(null);
            }
        }
    }

    public static void setHostActivity(Activity activity) {
        synchronized (HOST_LOCK) {
            if (activity != null) {
                activeSessionGen += 1L;
            }
            hostActivity = new WeakReference<>(activity);
        }
    }

    private static Activity currentHostActivity() {
        synchronized (HOST_LOCK) {
            return hostActivity.get();
        }
    }

    public static boolean invokeNativeAction(String kind, String arg1, String arg2) {
        Activity act = currentHostActivity();
        if (act == null || act.isFinishing() || act.isDestroyed()) {
            return false;
        }
        String k = (kind != null) ? kind : "";
        String a1 = (arg1 != null) ? arg1 : "";
        String a2 = (arg2 != null) ? arg2 : "";
        Log.i("euv-native", "invokeNativeAction kind=" + k + " arg1=" + a1 + " arg2=" + a2);
        act.runOnUiThread(() -> {
            if (act.isDestroyed()) {
                return;
            }
            try {
                switch (k) {
                    case "ime": {
                        if (act instanceof EuvActivity) {
                            ((EuvActivity) act).setSoftKeyboardVisible("show".equals(a1));
                        }
                        break;
                    }
                    case "clipboard": {
                        ClipboardManager cm = (ClipboardManager) act.getSystemService(Context.CLIPBOARD_SERVICE);
                        if (cm != null) {
                            cm.setPrimaryClip(ClipData.newPlainText("euv", a2));
                        }
                        break;
                    }
                    case "haptic": {
                        Vibrator vib = (Vibrator) act.getSystemService(Context.VIBRATOR_SERVICE);
                        if (vib != null && vib.hasVibrator()) {
                            vib.vibrate(VibrationEffect.createOneShot(45, VibrationEffect.DEFAULT_AMPLITUDE));
                        }
                        Toast.makeText(act, "Native Haptic + A11y Dispatched", Toast.LENGTH_SHORT).show();
                        break;
                    }
                    case "notify":
                    case "island": {
                        NotificationManager nm = (NotificationManager) act.getSystemService(Context.NOTIFICATION_SERVICE);
                        if ("island".equals(k) && "stop".equals(a1)) {
                            if (nm != null) {
                                nm.cancel(99);
                            }
                            Toast.makeText(act, "Dynamic Island Live Activity Stopped", Toast.LENGTH_SHORT).show();
                            break;
                        }
                        if (Build.VERSION.SDK_INT >= 33
                            && act.checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) {
                            act.requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"}, 201);
                        }
                        if (nm != null) {
                            NotificationChannel ch = new NotificationChannel(
                                CHANNEL_ID,
                                "Euv Native Alerts",
                                NotificationManager.IMPORTANCE_HIGH
                            );
                            nm.createNotificationChannel(ch);
                            Notification.Builder b = new Notification.Builder(act, CHANNEL_ID)
                                .setSmallIcon(android.R.drawable.ic_dialog_info)
                                .setContentTitle(a1.isEmpty() ? "Euv Studio" : a1)
                                .setContentText(a2.isEmpty() ? "Native notification dispatched" : a2)
                                .setAutoCancel(!"island".equals(k))
                                .setOngoing("island".equals(k));
                            int nid = "island".equals(k) ? 99 : (++notifSeq);
                            nm.notify(nid, b.build());
                        }
                        Toast.makeText(act, (a1.isEmpty() ? "Notification" : a1) + ": " + a2, Toast.LENGTH_SHORT).show();
                        break;
                    }
                    case "permission": {
                        if (a1.startsWith("android.permission.")) {
                            if (act.checkSelfPermission(a1) == PackageManager.PERMISSION_GRANTED) {
                                Toast.makeText(act, "Already Granted: " + a1, Toast.LENGTH_SHORT).show();
                            } else {
                                act.requestPermissions(new String[]{a1}, 202);
                            }
                        } else {
                            Toast.makeText(act, "Native Entitlement Checked: " + a1, Toast.LENGTH_SHORT).show();
                        }
                        break;
                    }
                    case "fullscreen": {
                        boolean enableFs = "on".equals(a1);
                        if (act instanceof EuvActivity) {
                            ((EuvActivity) act).setImmersiveFullscreen(enableFs);
                        } else {
                            WindowInsetsController ctrl = act.getWindow().getInsetsController();
                            if (ctrl != null) {
                                if (enableFs) {
                                    ctrl.hide(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars());
                                    ctrl.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                                } else {
                                    ctrl.show(WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars());
                                }
                            }
                        }
                        break;
                    }
                    case "open_url": {
                        if (a1.startsWith("https://") || a1.startsWith("http://")) {
                            Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(a1));
                            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                            act.startActivity(intent);
                        }
                        break;
                    }
                    case "webview": {
                        if (act instanceof EuvActivity) {
                            EuvActivity host = (EuvActivity) act;
                            if ("close".equals(a1)) {
                                host.closeEmbeddedWebView();
                            } else if ("reload".equals(a1)) {
                                host.reloadEmbeddedWebView(a2);
                            } else if ("frame".equals(a1)) {
                                String[] parts = a2.split(",");
                                if (parts.length == 5) {
                                    float fx = Float.parseFloat(parts[0]);
                                    float fy = Float.parseFloat(parts[1]);
                                    float fw = Float.parseFloat(parts[2]);
                                    float fh = Float.parseFloat(parts[3]);
                                    float fa = Float.parseFloat(parts[4]);
                                    host.updateEmbeddedWebViewFrame(fx, fy, fw, fh, fa);
                                }
                            } else if (a1.startsWith("https://") || a1.startsWith("http://")) {
                                host.openEmbeddedWebView(a1);
                            }
                        }
                        break;
                    }
                    case "protocol": {
                        Toast.makeText(act, "DeepLink Scheme Ready: " + a1 + ":// (" + a2 + ")", Toast.LENGTH_SHORT).show();
                        break;
                    }
                    case "toast": {
                        String msg = a1.isEmpty() ? "Press back again to exit" : a1;
                        Toast.makeText(act, msg, Toast.LENGTH_SHORT).show();
                        break;
                    }
                    case "exit": {
                        if (!act.isFinishing() && !act.isDestroyed()) {
                            act.finish();
                        }
                        break;
                    }
                    default: {
                        Toast.makeText(act, "Native Action: " + k + " " + a1, Toast.LENGTH_SHORT).show();
                        break;
                    }
                }
            } catch (Throwable t) {
                Log.w("euv-native", "Action failed: " + t.getMessage());
            }
        });
        return true;
    }

    public static native long nativeCreate(
        int physWidth,
        int physHeight,
        float scale,
        float refreshHz,
        float safeTop,
        float safeRight,
        float safeBottom,
        float safeLeft
    );
    public static native void nativeDestroy(long handle);
    public static native int nativeIsRunning(long handle);
    public static native void nativeUpdateRefreshRate(long handle, float refreshHz);
    public static native void nativeImeDisabled(long handle);
    public static native void nativeSystemLifecycle(long handle, int tag);
    public static native void nativeFocusChanged(long handle, int focused);
    public static native void nativeKeyboardChanged(long handle, int visible, float height);
    public static native void nativeThemeChanged(long handle, int isDark);
    public static native void nativeMemoryWarning(long handle, int level);
    public static native void nativeLowPowerChanged(long handle, int enabled);
    public static native void nativeNetworkChanged(long handle, int statusTag);
    public static native void nativeLocaleChanged(long handle, byte[] utf8Bytes);
    public static native void nativeDeepLink(long handle, byte[] utf8Bytes);
    public static native void nativeClipboardChanged(long handle);
    public static native void nativeDeviceMotion(
        long handle,
        float gx,
        float gy,
        float gz,
        float lx,
        float ly,
        float lz,
        float wx,
        float wy,
        float wz,
        float pitch,
        float roll,
        float yaw,
        long timestampNs
    );
    public static native void nativeResize(long handle, int physWidth, int physHeight, float scale);
    public static native void nativeSetSurface(long handle, Surface surface, int physWidth, int physHeight, float scale);
    public static native int nativeStepSurface(long handle, float dt, int forcePresent);
    public static native int nativeStepSurfaceWithTimestamp(long handle, float dt, int forcePresent, long choreographerFrameTimeNanos);
    public static native long nativeGetLastStepUs(long handle);
    public static native long nativeGetLastBlitUs(long handle);
    public static native int nativeGetCpuMirrorActive(long handle);
    public static native int nativeGetActivePresentPath(long handle);
    public static native int nativeGetUploadStrategy(long handle);
    public static native long nativeGetLastUploadBytes(long handle);
    public static native long nativeGetSubmitFailures(long handle);
    public static native long nativeGetPresentFailures(long handle);
    public static native long nativeGetLastPresentTimestampNs(long handle);
    public static native void nativeSetSafeArea(long handle, float top, float right, float bottom, float left);
    public static native void nativeTouchDown(long handle, int pointerId, float x, float y);
    public static native void nativeTouchMove(long handle, int pointerId, float x, float y);
    public static native void nativeTouchUp(long handle, int pointerId, float x, float y);
    public static native void nativeTouchCancel(long handle, int pointerId);
    public static native void nativeFlushTouchBatch(long handle, ByteBuffer directBuf, int count, long activeMask);
    public static native void nativeTouchSyncMask(long handle, long activeMask);
    public static native void nativeRotaryScroll(long handle, float dx, float dy);
    public static native void nativeAmbientModeChanged(long handle, int ambient);
    public static native void nativeSystemBack(long handle);
    public static native void nativeTextInput(long handle, byte[] utf8Bytes);
    public static native void nativeKeyDown(long handle, int keyTag);
    public static native int nativeCopyFramebufferDirect(long handle, ByteBuffer outRgba, int maxBytes);
    public static native int nativeStepFrameDirect(long handle, float dt, ByteBuffer outRgba, int maxBytes);
    public static native int nativeStepFrame(long handle, float dt, int[] outPixels, int maxLen);
    public static native int nativeGetWidth(long handle);
    public static native int nativeGetHeight(long handle);
}
EOF

cat > "${BUILD_DIR}/java/vip/ltpp/euv/showcase/EuvActivity.java" <<'EOF'
package vip.ltpp.euv.showcase;

import android.app.Activity;
import android.content.ClipboardManager;
import android.content.Context;
import android.content.Intent;
import android.content.res.Configuration;
import android.graphics.Color;
import android.graphics.Insets;
import android.graphics.PixelFormat;
import android.graphics.Rect;
import android.hardware.Sensor;
import android.hardware.SensorEvent;
import android.hardware.SensorEventListener;
import android.hardware.SensorManager;
import android.hardware.display.DisplayManager;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.HandlerThread;
import android.os.PowerManager;
import android.os.Process;
import android.text.InputType;
import android.util.Log;
import android.view.Choreographer;
import android.view.Display;
import android.view.DisplayCutout;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewConfiguration;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import java.lang.reflect.Method;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;

public final class EuvActivity extends Activity {
    private static final int LAUNCH_BG_LIGHT = 0xFFFAFAFA;
    private static final int LAUNCH_BG_DARK = 0xFF09090B;
    private static final long LAUNCH_HOLD_TIMEOUT_MS = 1200L;
    private FrameLayout rootContainer;
    private View launchCoverView;
    private EuvCanvasView canvasView;
    private WebView embeddedWebView;
    private String activeWebUrl = null;
    private boolean webSheetOpen = false;
    private long sessionGen = 0L;
    private volatile boolean activityDestroyed = false;
    private Object backInvokedCallback = null;
    private float targetRefreshHz = 60.0f;
    private int appliedDisplayModeId = 0;
    private boolean immersiveFullscreen = false;
    private volatile boolean firstFramePresented = false;
    private ClipboardManager clipboardManager;
    private DisplayManager displayManager;
    private SensorManager sensorManager;
    private boolean motionSensorsRegistered = false;
    private boolean usingGravitySensor = false;
    private final float[] rawGravityDev = new float[] {0.0f, 9.80665f, 0.0f};
    private final float[] rawLinearDev = new float[] {0.0f, 0.0f, 0.0f};
    private final float[] rawGyroDev = new float[] {0.0f, 0.0f, 0.0f};
    private final SensorEventListener motionSensorListener = new SensorEventListener() {
        @Override
        public void onSensorChanged(SensorEvent event) {
            if (activityDestroyed || isDestroyed() || canvasView == null || event == null || event.values == null || event.values.length < 3) {
                return;
            }
            int type = event.sensor.getType();
            if (type == Sensor.TYPE_GRAVITY) {
                rawGravityDev[0] = event.values[0];
                rawGravityDev[1] = event.values[1];
                rawGravityDev[2] = event.values[2];
            } else if (type == Sensor.TYPE_ACCELEROMETER && !usingGravitySensor) {
                float a = 0.22f;
                rawGravityDev[0] = rawGravityDev[0] * (1.0f - a) + event.values[0] * a;
                rawGravityDev[1] = rawGravityDev[1] * (1.0f - a) + event.values[1] * a;
                rawGravityDev[2] = rawGravityDev[2] * (1.0f - a) + event.values[2] * a;
                rawLinearDev[0] = event.values[0] - rawGravityDev[0];
                rawLinearDev[1] = event.values[1] - rawGravityDev[1];
                rawLinearDev[2] = event.values[2] - rawGravityDev[2];
            } else if (type == Sensor.TYPE_LINEAR_ACCELERATION) {
                rawLinearDev[0] = event.values[0];
                rawLinearDev[1] = event.values[1];
                rawLinearDev[2] = event.values[2];
            } else if (type == Sensor.TYPE_GYROSCOPE) {
                rawGyroDev[0] = event.values[0];
                rawGyroDev[1] = event.values[1];
                rawGyroDev[2] = event.values[2];
            } else {
                return;
            }
            int rot = Surface.ROTATION_0;
            Display d = resolveActiveDisplay();
            if (d != null) {
                rot = d.getRotation();
            }
            float rGx = rawGravityDev[0], rGy = rawGravityDev[1], rGz = rawGravityDev[2];
            float rLx = rawLinearDev[0], rLy = rawLinearDev[1], rLz = rawLinearDev[2];
            float rWx = rawGyroDev[0], rWy = rawGyroDev[1], rWz = rawGyroDev[2];
            float sGx = rGx, sGy = rGy;
            float sLx = rLx, sLy = rLy;
            float sWx = rWx, sWy = rWy;
            if (rot == Surface.ROTATION_90) {
                sGx = -rGy; sGy = rGx;
                sLx = -rLy; sLy = rLx;
                sWx = -rWy; sWy = rWx;
            } else if (rot == Surface.ROTATION_180) {
                sGx = -rGx; sGy = -rGy;
                sLx = -rLx; sLy = -rLy;
                sWx = -rWx; sWy = -rWy;
            } else if (rot == Surface.ROTATION_270) {
                sGx = rGy; sGy = -rGx;
                sLx = rLy; sLy = -rLx;
                sWx = rWy; sWy = -rWx;
            }
            float gx = -sGx;
            float gy = sGy;
            float gz = -rGz;
            float lx = sLx;
            float ly = -sLy;
            float lz = rLz;
            float roll = (float) Math.atan2(gx, gy);
            float pitch = (float) Math.atan2(-gz, Math.hypot(gx, gy));
            canvasView.dispatchDeviceMotion(gx, gy, gz, lx, ly, lz, sWx, sWy, rWz, pitch, roll, 0.0f, event.timestamp);
        }

        @Override
        public void onAccuracyChanged(Sensor sensor, int accuracy) {}
    };

    private void registerMotionSensors() {
        if (motionSensorsRegistered) return;
        try {
            if (sensorManager == null) {
                sensorManager = (SensorManager) getSystemService(Context.SENSOR_SERVICE);
            }
            if (sensorManager == null) return;
            Sensor gravity = sensorManager.getDefaultSensor(Sensor.TYPE_GRAVITY);
            if (gravity != null) {
                usingGravitySensor = true;
                sensorManager.registerListener(motionSensorListener, gravity, SensorManager.SENSOR_DELAY_GAME);
            } else {
                usingGravitySensor = false;
                Sensor accel = sensorManager.getDefaultSensor(Sensor.TYPE_ACCELEROMETER);
                if (accel != null) {
                    sensorManager.registerListener(motionSensorListener, accel, SensorManager.SENSOR_DELAY_GAME);
                }
            }
            Sensor linear = sensorManager.getDefaultSensor(Sensor.TYPE_LINEAR_ACCELERATION);
            if (linear != null) {
                sensorManager.registerListener(motionSensorListener, linear, SensorManager.SENSOR_DELAY_GAME);
            }
            Sensor gyro = sensorManager.getDefaultSensor(Sensor.TYPE_GYROSCOPE);
            if (gyro != null) {
                sensorManager.registerListener(motionSensorListener, gyro, SensorManager.SENSOR_DELAY_GAME);
            }
            motionSensorsRegistered = true;
        } catch (Throwable ignored) {
        }
    }

    private void unregisterMotionSensors() {
        if (!motionSensorsRegistered) return;
        motionSensorsRegistered = false;
        try {
            if (sensorManager != null) {
                sensorManager.unregisterListener(motionSensorListener);
            }
        } catch (Throwable ignored) {
        }
    }
    private final DisplayManager.DisplayListener displayListener = new DisplayManager.DisplayListener() {
        @Override
        public void onDisplayAdded(int displayId) {}

        @Override
        public void onDisplayRemoved(int displayId) {}

        @Override
        public void onDisplayChanged(int displayId) {
            if (activityDestroyed || isDestroyed()) return;
            selectHighestRefreshMode(getWindow());
            if (canvasView != null) {
                canvasView.updateTargetRefreshRate(targetRefreshHz);
                canvasView.requestSafeAreaRefresh();
            }
        }
    };
    private final ClipboardManager.OnPrimaryClipChangedListener clipListener = () -> {
        if (activityDestroyed || isDestroyed()) return;
        if (canvasView != null) {
            canvasView.dispatchClipboardChanged();
        }
    };

    private Display resolveActiveDisplay() {
        try {
            Display d = getDisplay();
            if (d != null) return d;
        } catch (Throwable ignored) {
        }
        try {
            DisplayManager dm = (DisplayManager) getSystemService(Context.DISPLAY_SERVICE);
            if (dm != null) {
                Display d = dm.getDisplay(Display.DEFAULT_DISPLAY);
                if (d != null) return d;
            }
        } catch (Throwable ignored) {
        }
        try {
            WindowManager wm = getWindowManager();
            if (wm != null) {
                @SuppressWarnings("deprecation")
                Display d = wm.getDefaultDisplay();
                return d;
            }
        } catch (Throwable ignored) {
        }
        return null;
    }

    private void syncSystemConfig(Configuration cfg) {
        if (canvasView == null || cfg == null) return;
        boolean isDark = (cfg.uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
        canvasView.dispatchThemeChanged(isDark);
        Window win = getWindow();
        if (win != null) {
            WindowInsetsController ctrl = win.getInsetsController();
            if (ctrl != null) {
                int appearance = isDark
                    ? 0
                    : (WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS);
                ctrl.setSystemBarsAppearance(
                    appearance,
                    WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                );
            }
        }
        String localeTag = Locale.getDefault().toLanguageTag();
        if (localeTag != null && !localeTag.isEmpty()) {
            canvasView.dispatchLocaleChanged(localeTag);
        }
        PowerManager pm = (PowerManager) getSystemService(Context.POWER_SERVICE);
        if (pm != null) {
            canvasView.dispatchLowPowerChanged(pm.isPowerSaveMode());
        }
    }

    private void applyHotUpdateIntentExtras(Intent intent) {
        if (intent == null) return;
        try {
            android.content.SharedPreferences prefs =
                getSharedPreferences("euv_hot_update_prefs", Context.MODE_PRIVATE);
            String updateUrl = intent.getStringExtra("euv_update_url");
            String proxyUrl = intent.getStringExtra("euv_proxy_url");
            android.content.SharedPreferences.Editor ed = prefs.edit();
            boolean changed = false;
            if (updateUrl != null && !updateUrl.trim().isEmpty()) {
                ed.putString("euv_update_url", updateUrl.trim());
                android.system.Os.setenv("EUV_UPDATE_URL", updateUrl.trim(), true);
                changed = true;
            } else {
                String savedUpdate = prefs.getString("euv_update_url", "");
                if (savedUpdate != null && !savedUpdate.isEmpty()) {
                    android.system.Os.setenv("EUV_UPDATE_URL", savedUpdate, true);
                }
            }
            if (proxyUrl != null) {
                String trimmedProxy = proxyUrl.trim();
                ed.putString("euv_proxy_url", trimmedProxy);
                if (!trimmedProxy.isEmpty()) {
                    android.system.Os.setenv("EUV_PROXY_URL", trimmedProxy, true);
                } else {
                    android.system.Os.unsetenv("EUV_PROXY_URL");
                }
                changed = true;
            } else {
                String savedProxy = prefs.getString("euv_proxy_url", "");
                if (savedProxy != null && !savedProxy.isEmpty()) {
                    android.system.Os.setenv("EUV_PROXY_URL", savedProxy, true);
                }
            }
            if (changed) {
                ed.apply();
            }
        } catch (Throwable ignored) {}
    }

    private void forwardIntentDeepLink(Intent intent) {
        if (intent == null || canvasView == null) return;
        applyHotUpdateIntentExtras(intent);
        String uri = intent.getDataString();
        if (uri != null && !uri.isEmpty()) {
            canvasView.dispatchDeepLink(uri);
        } else {
            String updateUrl = intent.getStringExtra("euv_update_url");
            if (updateUrl != null && !updateUrl.trim().isEmpty()) {
                canvasView.dispatchDeepLink("euv://dynamic");
            }
        }
    }

    private void selectHighestRefreshMode(Window win) {
        try {
            Display display = resolveActiveDisplay();
            if (display == null) return;
            Display.Mode current = display.getMode();
            Display.Mode best = current;
            float bestHz = current.getRefreshRate();
            for (Display.Mode m : display.getSupportedModes()) {
                if (m.getPhysicalWidth() == current.getPhysicalWidth()
                    && m.getPhysicalHeight() == current.getPhysicalHeight()) {
                    float modeMaxHz = m.getRefreshRate();
                    if (Build.VERSION.SDK_INT >= 31) {
                        float[] alts = m.getAlternativeRefreshRates();
                        if (alts != null) {
                            for (float altHz : alts) {
                                if (altHz > modeMaxHz) {
                                    modeMaxHz = altHz;
                                }
                            }
                        }
                    }
                    if (modeMaxHz > bestHz) {
                        best = m;
                        bestHz = modeMaxHz;
                    }
                }
            }
            targetRefreshHz = Math.max(60.0f, bestHz);
            int bestModeId = best.getModeId();
            if (appliedDisplayModeId != bestModeId) {
                WindowManager.LayoutParams lp = win.getAttributes();
                lp.preferredDisplayModeId = bestModeId;
                lp.preferredRefreshRate = targetRefreshHz;
                win.setAttributes(lp);
                appliedDisplayModeId = bestModeId;
            }
            if (Build.VERSION.SDK_INT >= 34) {
                try {
                    Method boost = Window.class.getMethod("setFrameRateBoostOnTouchEnabled", boolean.class);
                    boost.invoke(win, Boolean.TRUE);
                } catch (Throwable ignored) {
                }
            }
            if (canvasView != null) {
                canvasView.updateTargetRefreshRate(targetRefreshHz);
            }
        } catch (Throwable t) {
            Log.w("euv-fps", "refresh mode hint skipped: " + t.getMessage());
        }
    }

    public void setImmersiveFullscreen(boolean enabled) {
        if (immersiveFullscreen == enabled && canvasView != null) {
            canvasView.setImmersiveFullscreen(enabled);
            return;
        }
        immersiveFullscreen = enabled;
        Window win = getWindow();
        if (win != null) {
            if (Build.VERSION.SDK_INT >= 29) {
                win.setStatusBarContrastEnforced(false);
                win.setNavigationBarContrastEnforced(false);
            }
            WindowInsetsController ctrl = win.getInsetsController();
            if (ctrl != null) {
                int barTypes = WindowInsets.Type.statusBars() | WindowInsets.Type.navigationBars();
                if (enabled) {
                    ctrl.hide(barTypes);
                    ctrl.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                } else {
                    ctrl.show(barTypes);
                }
            }
        }
        if (canvasView != null) {
            canvasView.setImmersiveFullscreen(enabled);
            canvasView.requestSafeAreaRefresh();
        }
    }

    private void attachDecorInsetsListener(Window win) {
        if (win == null) return;
        View decor = win.getDecorView();
        if (decor == null) return;
        decor.setOnApplyWindowInsetsListener((v, insets) -> {
            if (canvasView != null) {
                canvasView.applyWindowInsets(insets);
            }
            return v.onApplyWindowInsets(insets);
        });
    }

    private void dismissLaunchCoverOnFirstFrame() {
        if (firstFramePresented) return;
        firstFramePresented = true;
        if (activityDestroyed || isDestroyed()) return;
        runOnUiThread(() -> {
            if (activityDestroyed || isDestroyed()) return;
            if (launchCoverView != null) {
                ViewGroup parent = (ViewGroup) launchCoverView.getParent();
                if (parent != null) {
                    parent.removeView(launchCoverView);
                }
                launchCoverView = null;
            }
        });
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        applyHotUpdateIntentExtras(getIntent());
        activityDestroyed = false;
        sessionGen = EuvNativeBridge.registerHostActivity(this);
        Window win = getWindow();
        win.setDecorFitsSystemWindows(false);
        win.setStatusBarColor(Color.TRANSPARENT);
        win.setNavigationBarColor(Color.TRANSPARENT);
        if (Build.VERSION.SDK_INT >= 29) {
            win.setStatusBarContrastEnforced(false);
            win.setNavigationBarContrastEnforced(false);
        }
        Configuration cfg = getResources().getConfiguration();
        boolean isNight = (cfg.uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
        int launchBg = isNight ? LAUNCH_BG_DARK : LAUNCH_BG_LIGHT;
        WindowManager.LayoutParams lp = win.getAttributes();
        if (Build.VERSION.SDK_INT >= 30) {
            lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
        } else {
            lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        win.setAttributes(lp);
        selectHighestRefreshMode(win);
        rootContainer = new FrameLayout(this);
        rootContainer.setBackgroundColor(launchBg);
        canvasView = new EuvCanvasView(this, win, targetRefreshHz, this::dismissLaunchCoverOnFirstFrame);
        rootContainer.addView(
            canvasView,
            new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        );
        launchCoverView = new View(this);
        launchCoverView.setBackgroundColor(launchBg);
        launchCoverView.setClickable(false);
        launchCoverView.setFocusable(false);
        rootContainer.addView(
            launchCoverView,
            new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
            )
        );
        setContentView(rootContainer);
        attachDecorInsetsListener(win);
        displayManager = (DisplayManager) getSystemService(Context.DISPLAY_SERVICE);
        if (displayManager != null) {
            displayManager.registerDisplayListener(displayListener, new Handler(getMainLooper()));
        }
        clipboardManager = (ClipboardManager) getSystemService(Context.CLIPBOARD_SERVICE);
        if (clipboardManager != null) {
            clipboardManager.addPrimaryClipChangedListener(clipListener);
        }
        forwardIntentDeepLink(getIntent());
        if (Build.VERSION.SDK_INT >= 33) {
            android.window.OnBackInvokedCallback cb = () -> {
                if (!activityDestroyed && canvasView != null) {
                    canvasView.dispatchSystemBack();
                }
            };
            backInvokedCallback = cb;
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                cb
            );
        }
        View decor = win.getDecorView();
        decor.post(() -> {
            if (activityDestroyed || isDestroyed()) return;
            selectHighestRefreshMode(win);
            WindowInsetsController ctrl = win.getInsetsController();
            if (ctrl != null) {
                int appearance = isNight
                    ? 0
                    : (WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS);
                ctrl.setSystemBarsAppearance(
                    appearance,
                    WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                );
            }
            if (canvasView != null) {
                canvasView.requestSafeAreaRefresh();
            }
        });
        decor.postDelayed(() -> {
            if (!activityDestroyed && !isDestroyed() && canvasView != null) {
                canvasView.requestSafeAreaRefresh();
            }
        }, 150L);
        decor.postDelayed(() -> {
            if (!activityDestroyed && !isDestroyed() && canvasView != null) {
                canvasView.requestSafeAreaRefresh();
            }
        }, 400L);
        decor.postDelayed(this::dismissLaunchCoverOnFirstFrame, LAUNCH_HOLD_TIMEOUT_MS);
    }

    @Override
    public void onAttachedToWindow() {
        super.onAttachedToWindow();
        selectHighestRefreshMode(getWindow());
        if (canvasView != null) {
            canvasView.requestSafeAreaRefresh();
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        forwardIntentDeepLink(intent);
    }

    @Override
    protected void onStart() {
        super.onStart();
        if (canvasView != null) {
            canvasView.dispatchSystemLifecycle(1);
        }
    }

    @Override
    protected void onStop() {
        if (canvasView != null) {
            canvasView.cancelAllTouches();
            canvasView.dispatchSystemLifecycle(5);
        }
        super.onStop();
    }

    public void openEmbeddedWebView(String url) {
        if (activityDestroyed || isDestroyed() || rootContainer == null || url == null || url.isEmpty()) {
            return;
        }
        if (embeddedWebView == null) {
            WebView wv = new WebView(this);
            WebSettings ws = wv.getSettings();
            ws.setJavaScriptEnabled(true);
            ws.setDomStorageEnabled(true);
            ws.setLoadWithOverviewMode(true);
            ws.setUseWideViewPort(true);
            ws.setMixedContentMode(WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE);
            wv.setBackgroundColor(Color.TRANSPARENT);
            wv.setVisibility(View.GONE);
            wv.setAlpha(0.0f);
            wv.setWebViewClient(new WebViewClient() {
                @Override
                public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                    if (request == null || request.getUrl() == null) return false;
                    String scheme = request.getUrl().getScheme();
                    return !("http".equalsIgnoreCase(scheme) || "https".equalsIgnoreCase(scheme));
                }

                @Override
                public void onPageCommitVisible(WebView view, String committedUrl) {
                    view.setBackgroundColor(Color.WHITE);
                }
            });
            rootContainer.addView(wv, new FrameLayout.LayoutParams(1, 1));
            embeddedWebView = wv;
        }
        webSheetOpen = true;
        embeddedWebView.bringToFront();
        if (!url.equals(activeWebUrl)) {
            activeWebUrl = url;
            embeddedWebView.setBackgroundColor(Color.TRANSPARENT);
            embeddedWebView.loadUrl(url);
        }
    }

    public void updateEmbeddedWebViewFrame(float xDp, float yDp, float wDp, float hDp, float alpha) {
        if (activityDestroyed || isDestroyed() || !webSheetOpen || embeddedWebView == null) {
            return;
        }
        if (wDp < 1.0f || hDp < 1.0f || alpha <= 0.005f) {
            embeddedWebView.setVisibility(View.GONE);
            embeddedWebView.setAlpha(0.0f);
            return;
        }
        float density = getResources().getDisplayMetrics().density;
        int wPx = Math.max(1, Math.round(wDp * density));
        int hPx = Math.max(1, Math.round(hDp * density));
        ViewGroup.LayoutParams lp = embeddedWebView.getLayoutParams();
        if (lp == null || lp.width != wPx || lp.height != hPx) {
            embeddedWebView.setLayoutParams(new FrameLayout.LayoutParams(wPx, hPx));
        }
        embeddedWebView.setTranslationX(xDp * density);
        embeddedWebView.setTranslationY(yDp * density);
        embeddedWebView.setAlpha(alpha);
        embeddedWebView.setVisibility(View.VISIBLE);
    }

    public void reloadEmbeddedWebView(String fallbackUrl) {
        if (activityDestroyed || isDestroyed() || !webSheetOpen || embeddedWebView == null) {
            return;
        }
        String current = embeddedWebView.getUrl();
        if (current != null && !current.isEmpty() && !"about:blank".equalsIgnoreCase(current)) {
            embeddedWebView.reload();
        } else if (fallbackUrl != null && !fallbackUrl.isEmpty()) {
            activeWebUrl = null;
            openEmbeddedWebView(fallbackUrl);
        }
    }

    public void closeEmbeddedWebView() {
        webSheetOpen = false;
        activeWebUrl = null;
        if (embeddedWebView != null) {
            embeddedWebView.stopLoading();
            embeddedWebView.loadUrl("about:blank");
            embeddedWebView.setBackgroundColor(Color.TRANSPARENT);
            embeddedWebView.setAlpha(0.0f);
            embeddedWebView.setVisibility(View.GONE);
        }
    }

    @Override
    protected void onDestroy() {
        activityDestroyed = true;
        if (embeddedWebView != null) {
            try {
                embeddedWebView.stopLoading();
                ViewGroup parent = (ViewGroup) embeddedWebView.getParent();
                if (parent != null) {
                    parent.removeView(embeddedWebView);
                }
                embeddedWebView.destroy();
            } catch (Throwable ignored) {
            }
            embeddedWebView = null;
        }
        if (Build.VERSION.SDK_INT >= 33 && backInvokedCallback instanceof android.window.OnBackInvokedCallback) {
            try {
                getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback(
                    (android.window.OnBackInvokedCallback) backInvokedCallback
                );
            } catch (Throwable ignored) {
            }
            backInvokedCallback = null;
        }
        if (displayManager != null) {
            displayManager.unregisterDisplayListener(displayListener);
            displayManager = null;
        }
        if (clipboardManager != null) {
            clipboardManager.removePrimaryClipChangedListener(clipListener);
            clipboardManager = null;
        }
        EuvNativeBridge.clearHostActivity(this, sessionGen);
        if (canvasView != null) {
            canvasView.shutdown();
            canvasView = null;
        }
        super.onDestroy();
    }

    @Override
    public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (canvasView == null) return;
        if (level >= TRIM_MEMORY_RUNNING_CRITICAL || level >= TRIM_MEMORY_COMPLETE) {
            canvasView.dispatchMemoryWarning(2);
        } else if (level >= TRIM_MEMORY_RUNNING_MODERATE) {
            canvasView.dispatchMemoryWarning(1);
        }
    }

    @Override
    public void onLowMemory() {
        super.onLowMemory();
        if (canvasView != null) {
            canvasView.dispatchMemoryWarning(2);
        }
    }

    public void setSoftKeyboardVisible(boolean show) {
        if (canvasView != null) {
            canvasView.setSoftKeyboardVisible(show);
        }
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (canvasView != null && canvasView.dispatchSystemBack()) {
            return;
        }
        super.onBackPressed();
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        selectHighestRefreshMode(getWindow());
        if (canvasView != null) {
            canvasView.syncDisplayScaleAndResize();
            canvasView.requestSafeAreaRefresh();
            syncSystemConfig(newConfig);
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        EuvNativeBridge.activateHostActivity(this, sessionGen);
        selectHighestRefreshMode(getWindow());
        registerMotionSensors();
        if (canvasView != null) {
            canvasView.onActivityResumed();
            syncSystemConfig(getResources().getConfiguration());
            canvasView.requestSafeAreaRefresh();
            getWindow().getDecorView().post(() -> {
                if (!activityDestroyed && !isDestroyed() && canvasView != null) {
                    canvasView.requestSafeAreaRefresh();
                }
            });
        }
    }

    @Override
    protected void onPause() {
        super.onPause();
        unregisterMotionSensors();
        if (canvasView != null) {
            canvasView.onActivityPaused();
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (canvasView != null) {
            if (!hasFocus) {
                canvasView.cancelAllTouches();
            } else {
                selectHighestRefreshMode(getWindow());
                canvasView.requestSafeAreaRefresh();
                canvasView.requestFocus();
            }
            canvasView.dispatchFocusChanged(hasFocus);
        }
    }

    private static final class EuvCanvasView extends SurfaceView implements SurfaceHolder.Callback {
        private final Window hostWindow;
        private final Runnable onFirstFramePresented;
        private final HandlerThread renderThread;
        private final Handler renderHandler;
        private final Object moveLock = new Object();
        private final Object safeLock = new Object();
        private static final int TOUCH_BATCH_CAP = 32;
        private static final int TOUCH_RECORD_BYTES = 20;
        private boolean hasPendingMove = false;
        private int pendingMoveCount = 0;
        private final ByteBuffer touchRingStaging = ByteBuffer.allocateDirect(TOUCH_BATCH_CAP * TOUCH_RECORD_BYTES).order(ByteOrder.nativeOrder());
        private final ByteBuffer touchRingFlush = ByteBuffer.allocateDirect(TOUCH_BATCH_CAP * TOUCH_RECORD_BYTES).order(ByteOrder.nativeOrder());
        private long pendingMoveMask = 0L;
        private long handle = 0;
        private volatile boolean destroyed = false;
        private volatile boolean activityResumed = false;
        private long activeLoopGen = 0L;
        private volatile float displayDensity = 2.0f;
        private volatile float renderScale = 2.0f;
        private volatile float targetFps = 60.0f;
        private volatile boolean immersiveFullscreen = false;
        private boolean firstPresentNotified = false;
        private float cachedSafeTop = 28.0f;
        private float cachedSafeRight = 0.0f;
        private float cachedSafeBottom = 24.0f;
        private float cachedSafeLeft = 0.0f;
        private boolean surfaceReady = false;
        private int surfaceW = 0;
        private int surfaceH = 0;
        private long lastNanos = 0;
        private boolean running = false;
        private boolean pendingForcePresent = false;
        private long submitRetries = 0;
        private boolean imeWasVisible = false;
        private long renderedFrames = 0;
        private double accumTotalMs = 0.0;
        private double accumStepMs = 0.0;
        private double accumBlitMs = 0.0;
        private double maxRenderMs = 0.0;
        private long droppedFrames = 0;
        private final Choreographer.FrameCallback renderFrameCallback = new Choreographer.FrameCallback() {
            @Override
            public void doFrame(long frameTimeNanos) {
                if (!running || destroyed) return;
                long gen = activeLoopGen;
                Choreographer.getInstance().postFrameCallback(this);
                float hz = targetFps > 24.0f ? targetFps : 60.0f;
                float rawDt = (lastNanos > 0)
                    ? ((frameTimeNanos - lastNanos) / 1_000_000_000.0f)
                    : (1.0f / hz);
                float dt = Math.max(1.0f / 1000.0f, Math.min(0.05f, rawDt));
                lastNanos = frameTimeNanos;
                flushPendingMovesOnRenderThread();
                if (!running || destroyed || activeLoopGen != gen) return;
                boolean forceNow = pendingForcePresent;
                pendingForcePresent = false;
                stepAndPresentOnRenderThread(dt, forceNow, frameTimeNanos);
            }
        };

        private void scheduleNextFrameOnRenderThread(boolean forcePresent) {
            if (forcePresent) {
                pendingForcePresent = true;
            }
            if (activityResumed && surfaceReady && !running && !destroyed) {
                startLoopOnRenderThread();
            }
        }

        private float computeRoundWatchSafeInsetDp(Context ctx) {
            if (ctx == null || immersiveFullscreen) return 0.0f;
            Configuration cfg = ctx.getResources().getConfiguration();
            if (!cfg.isScreenRound()) return 0.0f;
            int wPx = ctx.getResources().getDisplayMetrics().widthPixels;
            int hPx = ctx.getResources().getDisplayMetrics().heightPixels;
            int diameterPx = Math.min(wPx, hPx);
            if (diameterPx <= 0) return 0.0f;
            float insetPx = diameterPx * (1.0f - 0.70710678f) * 0.5f;
            return insetPx / Math.max(1.0f, displayDensity);
        }

        EuvCanvasView(Context ctx, Window window, float preferredHz, Runnable firstFrameCallback) {
            super(ctx);
            hostWindow = window;
            onFirstFramePresented = firstFrameCallback;
            targetFps = Math.max(60.0f, preferredHz);
            refreshDensity(ctx);
            seedInitialSafeArea(ctx);
            renderThread = new HandlerThread("euv-render", Process.THREAD_PRIORITY_DISPLAY);
            renderThread.start();
            renderHandler = new Handler(renderThread.getLooper());
            renderHandler.post(EuvNativeBridge::ensureNativeLibraryLoaded);
            getHolder().setFormat(PixelFormat.RGBA_8888);
            getHolder().addCallback(this);
            setFocusable(true);
            setFocusableInTouchMode(true);
            applyViewRequestedFrameRate(targetFps);
            setOnApplyWindowInsetsListener((v, insets) -> {
                applyWindowInsets(insets);
                return insets;
            });
        }

        private void applyViewRequestedFrameRate(float hz) {
            if (Build.VERSION.SDK_INT >= 35) {
                try {
                    Method setReq = View.class.getMethod("setRequestedFrameRate", float.class);
                    setReq.invoke(this, hz);
                } catch (Throwable ignored) {
                }
            }
        }

        private int queryFallbackStatusBarHeightPx(Context ctx) {
            int fallbackPx = 0;
            try {
                int resId = ctx.getResources().getIdentifier("status_bar_height", "dimen", "android");
                if (resId > 0) {
                    fallbackPx = Math.max(fallbackPx, ctx.getResources().getDimensionPixelSize(resId));
                }
            } catch (Throwable ignored) {
            }
            try {
                Display d = ctx.getDisplay();
                if (d == null) {
                    DisplayManager dm = (DisplayManager) ctx.getSystemService(Context.DISPLAY_SERVICE);
                    if (dm != null) {
                        d = dm.getDisplay(Display.DEFAULT_DISPLAY);
                    }
                }
                if (d != null) {
                    DisplayCutout cutout = d.getCutout();
                    fallbackPx = Math.max(fallbackPx, extractCutoutTopPx(cutout, ctx));
                }
            } catch (Throwable ignored) {
            }
            return fallbackPx;
        }

        private int extractCutoutTopPx(DisplayCutout cutout, Context ctx) {
            if (cutout == null) return 0;
            int topPx = Math.max(0, cutout.getSafeInsetTop());
            int screenH = ctx.getResources().getDisplayMetrics().heightPixels;
            int maxTopBand = screenH > 0 ? (screenH / 3) : 600;
            List<Rect> rects = cutout.getBoundingRects();
            if (rects != null) {
                for (Rect r : rects) {
                    if (r != null && r.top <= topPx + 32 && r.bottom > topPx && r.bottom <= maxTopBand) {
                        topPx = Math.max(topPx, r.bottom);
                    }
                }
            }
            return topPx;
        }

        private void seedInitialSafeArea(Context ctx) {
            WindowInsets rootInsets = (hostWindow != null && hostWindow.getDecorView() != null)
                ? hostWindow.getDecorView().getRootWindowInsets()
                : null;
            if (rootInsets != null) {
                applyWindowInsets(rootInsets);
                return;
            }
            float d = displayDensity;
            int topPx = queryFallbackStatusBarHeightPx(ctx);
            int navPx = 0;
            try {
                int navId = ctx.getResources().getIdentifier("navigation_bar_height", "dimen", "android");
                if (navId > 0) {
                    navPx = Math.min(ctx.getResources().getDimensionPixelSize(navId), Math.round(32.0f * d));
                }
            } catch (Throwable ignored) {
            }
            float roundInset = computeRoundWatchSafeInsetDp(ctx);
            float fallbackTop = topPx > 0 ? (topPx / d) : 24.0f;
            synchronized (safeLock) {
                cachedSafeTop = Math.max(roundInset, fallbackTop);
                cachedSafeRight = Math.max(roundInset, 0.0f);
                cachedSafeBottom = Math.max(roundInset, Math.max(0.0f, navPx / d));
                cachedSafeLeft = Math.max(roundInset, 0.0f);
            }
        }

        void setImmersiveFullscreen(boolean enabled) {
            immersiveFullscreen = enabled;
            if (enabled) {
                synchronized (safeLock) {
                    cachedSafeTop = 0.0f;
                    cachedSafeRight = 0.0f;
                    cachedSafeBottom = 0.0f;
                    cachedSafeLeft = 0.0f;
                }
                renderHandler.post(() -> {
                    if (handle != 0) {
                        EuvNativeBridge.nativeSetSafeArea(handle, 0.0f, 0.0f, 0.0f, 0.0f);
                        scheduleNextFrameOnRenderThread(true);
                    }
                });
            }
        }

        void requestSafeAreaRefresh() {
            if (hostWindow != null && hostWindow.getDecorView() != null) {
                View decor = hostWindow.getDecorView();
                WindowInsets live = decor.getRootWindowInsets();
                if (live != null) {
                    applyWindowInsets(live);
                }
                decor.requestApplyInsets();
            }
            requestApplyInsets();
        }

        void applyWindowInsets(WindowInsets insets) {
            if (insets == null) return;
            Context ctx = getContext();
            refreshDensity(ctx);
            int topTypes = WindowInsets.Type.statusBars()
                | WindowInsets.Type.displayCutout();
            int edgeTypes = WindowInsets.Type.navigationBars()
                | WindowInsets.Type.displayCutout();
            Insets visibleTop = insets.getInsets(topTypes);
            Insets ignoringTop = insets.getInsetsIgnoringVisibility(topTypes);
            Insets visibleEdges = insets.getInsets(edgeTypes);
            Insets ignoringEdges = insets.getInsetsIgnoringVisibility(edgeTypes);
            Insets ime = insets.getInsets(WindowInsets.Type.ime());
            boolean imeVisible = ime.bottom > 0;
            boolean imeHiddenNow = imeWasVisible && !imeVisible;
            imeWasVisible = imeVisible;
            float d = displayDensity;
            float top;
            float right;
            float bottom;
            float left;
            if (immersiveFullscreen) {
                top = 0.0f;
                right = 0.0f;
                bottom = imeVisible ? (ime.bottom / d) : 0.0f;
                left = 0.0f;
            } else {
                int cutoutTopPx = extractCutoutTopPx(insets.getDisplayCutout(), ctx);
                int fallbackTopPx = queryFallbackStatusBarHeightPx(ctx);
                int topPx = Math.max(
                    Math.max(visibleTop.top, ignoringTop.top),
                    Math.max(cutoutTopPx, fallbackTopPx)
                );
                int rightPx = Math.max(visibleEdges.right, ignoringEdges.right);
                int bottomPx = Math.max(Math.max(visibleEdges.bottom, ignoringEdges.bottom), ime.bottom);
                int leftPx = Math.max(visibleEdges.left, ignoringEdges.left);
                float roundInset = computeRoundWatchSafeInsetDp(ctx);
                top = Math.max(roundInset, topPx / d);
                right = Math.max(roundInset, rightPx / d);
                bottom = Math.max(roundInset, bottomPx / d);
                left = Math.max(roundInset, leftPx / d);
            }
            float imeHeight = ime.bottom / d;
            boolean changed;
            synchronized (safeLock) {
                changed = Math.abs(top - cachedSafeTop) > 0.25f
                    || Math.abs(right - cachedSafeRight) > 0.25f
                    || Math.abs(bottom - cachedSafeBottom) > 0.25f
                    || Math.abs(left - cachedSafeLeft) > 0.25f;
                cachedSafeTop = top;
                cachedSafeRight = right;
                cachedSafeBottom = bottom;
                cachedSafeLeft = left;
            }
            final boolean shouldRedraw = changed;
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeKeyboardChanged(handle, imeVisible ? 1 : 0, imeHeight);
                    if (imeHiddenNow) {
                        EuvNativeBridge.nativeImeDisabled(handle);
                    }
                    EuvNativeBridge.nativeSetSafeArea(handle, top, right, bottom, left);
                    if (shouldRedraw && surfaceReady) {
                        scheduleNextFrameOnRenderThread(true);
                    }
                }
            });
        }

        private void refreshDensity(Context ctx) {
            displayDensity = Math.max(1.0f, ctx.getResources().getDisplayMetrics().density);
            renderScale = Math.max(1.0f, Math.min(6.0f, displayDensity));
        }

        void updateTargetRefreshRate(float hz) {
            float clamped = Math.max(60.0f, Math.min(1000.0f, hz));
            targetFps = clamped;
            applyViewRequestedFrameRate(clamped);
            SurfaceHolder holder = getHolder();
            if (holder != null && holder.getSurface() != null && holder.getSurface().isValid()) {
                applySurfaceFrameRate(holder.getSurface());
            }
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeUpdateRefreshRate(handle, clamped);
                }
            });
        }

        private void applySurfaceFrameRate(Surface surface) {
            if (surface != null && Build.VERSION.SDK_INT >= 31) {
                try {
                    surface.setFrameRate(
                        targetFps,
                        Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE,
                        Surface.CHANGE_FRAME_RATE_ALWAYS
                    );
                } catch (Throwable ignored) {
                }
            } else if (surface != null && Build.VERSION.SDK_INT >= 30) {
                try {
                    surface.setFrameRate(targetFps, Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE);
                } catch (Throwable ignored) {
                }
            }
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return true;
        }

        @Override
        public InputConnection onCreateInputConnection(EditorInfo outAttrs) {
            outAttrs.inputType = InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
            outAttrs.imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_ACTION_DONE;
            return new BaseInputConnection(this, false) {
                @Override
                public boolean commitText(CharSequence text, int newCursorPosition) {
                    if (text != null && text.length() > 0) {
                        dispatchTextInput(text.toString());
                    }
                    return true;
                }

                @Override
                public boolean deleteSurroundingText(int beforeLength, int afterLength) {
                    int count = Math.max(1, Math.min(32, beforeLength));
                    for (int i = 0; i < count; i++) {
                        dispatchKeyTag(1);
                    }
                    return true;
                }

                @Override
                public boolean sendKeyEvent(KeyEvent event) {
                    if (event != null && event.getAction() == KeyEvent.ACTION_DOWN) {
                        if (handleHardwareKeyDown(event.getKeyCode(), event)) {
                            return true;
                        }
                    }
                    return super.sendKeyEvent(event);
                }
            };
        }

        @Override
        public boolean onKeyDown(int keyCode, KeyEvent event) {
            if (handleHardwareKeyDown(keyCode, event)) {
                return true;
            }
            return super.onKeyDown(keyCode, event);
        }

        private boolean handleHardwareKeyDown(int keyCode, KeyEvent event) {
            if (keyCode == KeyEvent.KEYCODE_BACK) {
                return dispatchSystemBack();
            }
            if (keyCode == KeyEvent.KEYCODE_DEL) {
                dispatchKeyTag(1);
                return true;
            }
            if (keyCode == KeyEvent.KEYCODE_ENTER || keyCode == KeyEvent.KEYCODE_NUMPAD_ENTER) {
                dispatchKeyTag(2);
                return true;
            }
            if (keyCode == KeyEvent.KEYCODE_TAB) {
                dispatchKeyTag(3);
                return true;
            }
            if (keyCode == KeyEvent.KEYCODE_ESCAPE) {
                dispatchKeyTag(4);
                return true;
            }
            if (event != null) {
                int uni = event.getUnicodeChar();
                if (uni >= 32) {
                    dispatchTextInput(new String(Character.toChars(uni)));
                    return true;
                }
            }
            return false;
        }

        void setSoftKeyboardVisible(boolean show) {
            InputMethodManager imm = (InputMethodManager) getContext().getSystemService(Context.INPUT_METHOD_SERVICE);
            if (imm == null) return;
            if (show) {
                requestFocus();
                imm.restartInput(this);
                boolean shown = imm.showSoftInput(this, InputMethodManager.SHOW_IMPLICIT);
                if (Build.VERSION.SDK_INT >= 30) {
                    WindowInsetsController ctrl = getWindowInsetsController();
                    if (ctrl != null) {
                        ctrl.show(WindowInsets.Type.ime());
                    }
                }
                if (!shown) {
                    postDelayed(() -> {
                        requestFocus();
                        imm.restartInput(this);
                        imm.showSoftInput(this, InputMethodManager.SHOW_IMPLICIT);
                        if (Build.VERSION.SDK_INT >= 30) {
                            WindowInsetsController ctrl = getWindowInsetsController();
                            if (ctrl != null) {
                                ctrl.show(WindowInsets.Type.ime());
                            }
                        }
                    }, 40L);
                }
            } else {
                if (Build.VERSION.SDK_INT >= 30) {
                    WindowInsetsController ctrl = getWindowInsetsController();
                    if (ctrl != null) {
                        ctrl.hide(WindowInsets.Type.ime());
                    }
                }
                imm.hideSoftInputFromWindow(getWindowToken(), 0);
            }
        }

        private void dispatchTextInput(String text) {
            byte[] utf8 = text.getBytes(StandardCharsets.UTF_8);
            if (utf8.length == 0) return;
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeTextInput(handle, utf8);
                    scheduleNextFrameOnRenderThread(false);
                }
            });
        }

        private void dispatchKeyTag(int keyTag) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeKeyDown(handle, keyTag);
                    scheduleNextFrameOnRenderThread(false);
                }
            });
        }

        @Override
        public void surfaceCreated(SurfaceHolder holder) {
            Surface surface = holder.getSurface();
            applySurfaceFrameRate(surface);
            int w = getWidth();
            int h = getHeight();
            if (w > 0 && h > 0 && surface != null && surface.isValid()) {
                initializeSurfaceAndPresent(surface, w, h);
            } else {
                post(this::requestSafeAreaRefresh);
            }
        }

        private void ensureLiveHandleOnRenderThread(int width, int height, float scale) {
            if (destroyed) return;
            EuvNativeBridge.ensureNativeLibraryLoaded();
            final float initTop;
            final float initRight;
            final float initBottom;
            final float initLeft;
            synchronized (safeLock) {
                initTop = cachedSafeTop;
                initRight = cachedSafeRight;
                initBottom = cachedSafeBottom;
                initLeft = cachedSafeLeft;
            }
            if (handle != 0 && EuvNativeBridge.nativeIsRunning(handle) == 0) {
                long stale = handle;
                handle = 0;
                EuvNativeBridge.nativeSetSurface(stale, null, 0, 0, scale);
                EuvNativeBridge.nativeDestroy(stale);
            }
            if (handle == 0) {
                handle = EuvNativeBridge.nativeCreate(
                    Math.max(200, width),
                    Math.max(200, height),
                    scale,
                    targetFps,
                    initTop,
                    initRight,
                    initBottom,
                    initLeft
                );
            } else {
                EuvNativeBridge.nativeUpdateRefreshRate(handle, targetFps);
                EuvNativeBridge.nativeSetSafeArea(handle, initTop, initRight, initBottom, initLeft);
            }
        }

        private void initializeSurfaceAndPresent(Surface surface, int width, int height) {
            if (destroyed) return;
            refreshDensity(getContext());
            surfaceW = width;
            surfaceH = height;
            applySurfaceFrameRate(surface);
            float scale = renderScale;
            renderHandler.post(() -> {
                if (destroyed) return;
                ensureLiveHandleOnRenderThread(width, height, scale);
                if (handle == 0) return;
                EuvNativeBridge.nativeSetSurface(handle, surface, width, height, scale);
                surfaceReady = true;
                float initDt = 1.0f / Math.max(60.0f, targetFps);
                stepAndPresentOnRenderThread(initDt, true);
                scheduleNextFrameOnRenderThread(false);
                post(this::requestSafeAreaRefresh);
            });
        }

        @Override
        public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
            if (destroyed || width <= 0 || height <= 0) return;
            if (surfaceReady && surfaceW == width && surfaceH == height && handle != 0) {
                applySurfaceFrameRate(holder.getSurface());
                post(this::requestSafeAreaRefresh);
                return;
            }
            initializeSurfaceAndPresent(holder.getSurface(), width, height);
        }

        @Override
        public void surfaceDestroyed(SurfaceHolder holder) {
            if (destroyed) return;
            synchronized (moveLock) {
                hasPendingMove = false;
                pendingMoveCount = 0;
            }
            CountDownLatch latch = new CountDownLatch(1);
            float scale = renderScale;
            boolean posted = renderHandler.post(() -> {
                surfaceReady = false;
                if (handle != 0) {
                    EuvNativeBridge.nativeTouchCancel(handle, -1);
                    EuvNativeBridge.nativeSetSurface(handle, null, 0, 0, scale);
                }
                latch.countDown();
            });
            if (!posted) return;
            try {
                latch.await(500L, TimeUnit.MILLISECONDS);
            } catch (InterruptedException ignored) {
                Thread.currentThread().interrupt();
            }
        }

        void syncDisplayScaleAndResize() {
            refreshDensity(getContext());
            int w = surfaceW > 0 ? surfaceW : getWidth();
            int h = surfaceH > 0 ? surfaceH : getHeight();
            Surface surface = getHolder().getSurface();
            float scale = renderScale;
            if (w > 0 && h > 0 && surface != null) {
                renderHandler.post(() -> {
                    if (handle != 0 && surfaceReady) {
                        EuvNativeBridge.nativeSetSurface(handle, surface, w, h, scale);
                        post(this::requestApplyInsets);
                        scheduleNextFrameOnRenderThread(true);
                    }
                });
            }
        }

        boolean dispatchSystemBack() {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeSystemBack(handle);
                    scheduleNextFrameOnRenderThread(true);
                }
            });
            return true;
        }

        void dispatchAmbientMode(boolean ambient) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeAmbientModeChanged(handle, ambient ? 1 : 0);
                    scheduleNextFrameOnRenderThread(true);
                }
            });
        }

        void dispatchSystemLifecycle(int tag) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeSystemLifecycle(handle, tag);
                }
            });
        }

        void dispatchSystemLifecycleSync(int tag) {
            CountDownLatch latch = new CountDownLatch(1);
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeSystemLifecycle(handle, tag);
                }
                latch.countDown();
            });
            try {
                latch.await(250L, TimeUnit.MILLISECONDS);
            } catch (InterruptedException ignored) {
                Thread.currentThread().interrupt();
            }
        }

        void dispatchFocusChanged(boolean focused) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeFocusChanged(handle, focused ? 1 : 0);
                }
            });
        }

        void dispatchThemeChanged(boolean isDark) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeThemeChanged(handle, isDark ? 1 : 0);
                }
            });
        }

        void dispatchMemoryWarning(int level) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeMemoryWarning(handle, level);
                }
            });
        }

        void dispatchLowPowerChanged(boolean enabled) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeLowPowerChanged(handle, enabled ? 1 : 0);
                }
            });
        }

        void dispatchLocaleChanged(String localeTag) {
            byte[] utf8 = localeTag.getBytes(StandardCharsets.UTF_8);
            if (utf8.length == 0) return;
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeLocaleChanged(handle, utf8);
                }
            });
        }

        void dispatchDeepLink(String uri) {
            byte[] utf8 = uri.getBytes(StandardCharsets.UTF_8);
            if (utf8.length == 0) return;
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeDeepLink(handle, utf8);
                }
            });
        }

        void dispatchClipboardChanged() {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeClipboardChanged(handle);
                }
            });
        }

        void dispatchDeviceMotion(
            float gx,
            float gy,
            float gz,
            float lx,
            float ly,
            float lz,
            float wx,
            float wy,
            float wz,
            float pitch,
            float roll,
            float yaw,
            long timestampNs
        ) {
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeDeviceMotion(handle, gx, gy, gz, lx, ly, lz, wx, wy, wz, pitch, roll, yaw, timestampNs);
                }
            });
        }

        private void startLoopOnRenderThread() {
            if (destroyed) return;
            activeLoopGen += 1L;
            running = true;
            lastNanos = 0;
            Choreographer ch = Choreographer.getInstance();
            ch.removeFrameCallback(renderFrameCallback);
            ch.postFrameCallback(renderFrameCallback);
        }

        private void stopLoopOnRenderThread() {
            activeLoopGen += 1L;
            running = false;
            Choreographer.getInstance().removeFrameCallback(renderFrameCallback);
        }

        void onActivityResumed() {
            if (destroyed) return;
            activityResumed = true;
            SurfaceHolder holder = getHolder();
            Surface liveSurface = (holder != null) ? holder.getSurface() : null;
            int curW = surfaceW > 0 ? surfaceW : getWidth();
            int curH = surfaceH > 0 ? surfaceH : getHeight();
            float scale = renderScale;
            renderHandler.post(() -> {
                if (destroyed) return;
                if (handle != 0 && EuvNativeBridge.nativeIsRunning(handle) == 0) {
                    ensureLiveHandleOnRenderThread(curW, curH, scale);
                    if (handle != 0 && liveSurface != null && liveSurface.isValid() && curW > 0 && curH > 0) {
                        EuvNativeBridge.nativeSetSurface(handle, liveSurface, curW, curH, scale);
                        surfaceReady = true;
                    }
                }
                if (handle != 0) {
                    EuvNativeBridge.nativeSystemLifecycle(handle, 3);
                }
                startLoopOnRenderThread();
                if (handle != 0 && surfaceReady) {
                    scheduleNextFrameOnRenderThread(true);
                }
            });
        }

        void onActivityPaused() {
            activityResumed = false;
            if (destroyed) return;
            synchronized (moveLock) {
                hasPendingMove = false;
                pendingMoveCount = 0;
                pendingMoveMask = 0L;
            }
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeTouchCancel(handle, -1);
                    EuvNativeBridge.nativeSystemLifecycle(handle, 4);
                }
                stopLoopOnRenderThread();
            });
        }

        void startLoop() {
            if (destroyed) return;
            renderHandler.post(this::startLoopOnRenderThread);
        }

        void stopLoop() {
            if (destroyed) return;
            renderHandler.post(this::stopLoopOnRenderThread);
        }

        void shutdown() {
            if (destroyed) return;
            destroyed = true;
            activityResumed = false;
            synchronized (moveLock) {
                hasPendingMove = false;
                pendingMoveCount = 0;
            }
            float scale = renderScale;
            CountDownLatch latch = new CountDownLatch(1);
            boolean posted = renderHandler.post(() -> {
                stopLoopOnRenderThread();
                surfaceReady = false;
                if (handle != 0) {
                    long closing = handle;
                    handle = 0;
                    EuvNativeBridge.nativeTouchCancel(closing, -1);
                    EuvNativeBridge.nativeSystemLifecycle(closing, 6);
                    EuvNativeBridge.nativeSetSurface(closing, null, 0, 0, scale);
                    EuvNativeBridge.nativeDestroy(closing);
                }
                latch.countDown();
            });
            if (posted) {
                try {
                    latch.await(1000L, TimeUnit.MILLISECONDS);
                } catch (InterruptedException ignored) {
                    Thread.currentThread().interrupt();
                }
            }
            renderThread.quitSafely();
        }

        private void flushPendingMovesOnRenderThread() {
            int count;
            long mask;
            synchronized (moveLock) {
                if (!hasPendingMove) return;
                hasPendingMove = false;
                count = pendingMoveCount;
                pendingMoveCount = 0;
                mask = pendingMoveMask;
                if (count > 0) {
                    int byteLen = count * TOUCH_RECORD_BYTES;
                    touchRingStaging.position(0);
                    touchRingStaging.limit(byteLen);
                    touchRingFlush.clear();
                    touchRingFlush.put(touchRingStaging);
                    touchRingFlush.flip();
                    touchRingStaging.clear();
                }
            }
            if (handle == 0 || count <= 0) return;
            EuvNativeBridge.nativeFlushTouchBatch(handle, touchRingFlush, count, mask);
        }

        private void stepAndPresentOnRenderThread(float dt, boolean force) {
            stepAndPresentOnRenderThread(dt, force, System.nanoTime());
        }

        private void stepAndPresentOnRenderThread(float dt, boolean force, long choreographerFrameTimeNanos) {
            if (handle == 0 || !surfaceReady) return;
            long t0 = System.nanoTime();
            int presented = EuvNativeBridge.nativeStepSurfaceWithTimestamp(handle, dt, force ? 1 : 0, choreographerFrameTimeNanos);
            if (presented < 0) {
                pendingForcePresent = true;
                submitRetries += 1;
                if (submitRetries <= 5 || submitRetries % 60 == 0) {
                    Log.w("euv-fps", "android surface submit failed; retrying pending frame on next VSync (retries=" + submitRetries + ")");
                }
                return;
            }
            if (presented > 0) {
                if (!firstPresentNotified) {
                    firstPresentNotified = true;
                    if (onFirstFramePresented != null) {
                        onFirstFramePresented.run();
                    }
                }
                double totalMs = (System.nanoTime() - t0) / 1_000_000.0;
                double stepMs = EuvNativeBridge.nativeGetLastStepUs(handle) / 1000.0;
                double blitMs = EuvNativeBridge.nativeGetLastBlitUs(handle) / 1000.0;
                renderedFrames += 1;
                accumTotalMs += totalMs;
                accumStepMs += stepMs;
                accumBlitMs += blitMs;
                if (totalMs > maxRenderMs) maxRenderMs = totalMs;
                double budgetMs = 1000.0 / targetFps;
                if (totalMs > budgetMs) droppedFrames += 1;
                if (renderedFrames % 60 == 0) {
                    int bw = EuvNativeBridge.nativeGetWidth(handle);
                    int bh = EuvNativeBridge.nativeGetHeight(handle);
                    int pathId = EuvNativeBridge.nativeGetActivePresentPath(handle);
                    int mirror = EuvNativeBridge.nativeGetCpuMirrorActive(handle);
                    int stratId = EuvNativeBridge.nativeGetUploadStrategy(handle);
                    long uploadBytes = EuvNativeBridge.nativeGetLastUploadBytes(handle);
                    Log.i("euv-fps", String.format(
                        "android rendered=%d path=%d cpu_mirror=%d upload_strategy=%d upload_bytes=%d avg=%.2fms (step=%.2fms blit=%.2fms) max=%.2fms dropped=%d retries=%d target=%.0fHz res=%dx%d",
                        renderedFrames,
                        pathId,
                        mirror,
                        stratId,
                        uploadBytes,
                        accumTotalMs / 60.0,
                        accumStepMs / 60.0,
                        accumBlitMs / 60.0,
                        maxRenderMs,
                        droppedFrames,
                        submitRetries,
                        targetFps,
                        bw,
                        bh
                    ));
                    accumTotalMs = 0.0;
                    accumStepMs = 0.0;
                    accumBlitMs = 0.0;
                    maxRenderMs = 0.0;
                }
            }
        }

        @Override
        public boolean onGenericMotionEvent(MotionEvent event) {
            if (destroyed || event == null) return super.onGenericMotionEvent(event);
            if (event.getAction() == MotionEvent.ACTION_SCROLL
                && (event.isFromSource(InputDevice.SOURCE_ROTARY_ENCODER)
                    || event.isFromSource(InputDevice.SOURCE_MOUSE))) {
                boolean isMouse = event.isFromSource(InputDevice.SOURCE_MOUSE);
                float vAxis = isMouse
                    ? event.getAxisValue(MotionEvent.AXIS_VSCROLL)
                    : event.getAxisValue(MotionEvent.AXIS_SCROLL);
                float hAxis = isMouse
                    ? event.getAxisValue(MotionEvent.AXIS_HSCROLL)
                    : 0.0f;
                if (vAxis != 0.0f || hAxis != 0.0f) {
                    float vFactor = ViewConfiguration.get(getContext()).getScaledVerticalScrollFactor();
                    if (vFactor <= 0.0f) vFactor = 48.0f;
                    float hFactor = ViewConfiguration.get(getContext()).getScaledHorizontalScrollFactor();
                    if (hFactor <= 0.0f) hFactor = vFactor;
                    float dx = hAxis * hFactor / Math.max(1.0f, renderScale);
                    float dy = -vAxis * vFactor / Math.max(1.0f, renderScale);
                    renderHandler.post(() -> {
                        if (destroyed || handle == 0) return;
                        EuvNativeBridge.nativeRotaryScroll(handle, dx, dy);
                        scheduleNextFrameOnRenderThread(false);
                    });
                    return true;
                }
            }
            return super.onGenericMotionEvent(event);
        }

        void cancelAllTouches() {
            synchronized (moveLock) {
                hasPendingMove = false;
                pendingMoveCount = 0;
            }
            renderHandler.post(() -> {
                if (handle != 0) {
                    EuvNativeBridge.nativeTouchCancel(handle, -1);
                }
            });
        }

        private long buildActiveTouchMask(MotionEvent event, int excludeIndex) {
            long mask = 0L;
            int count = event.getPointerCount();
            for (int i = 0; i < count; i++) {
                if (i == excludeIndex) continue;
                int pid = event.getPointerId(i);
                if (pid >= 0 && pid < 63) {
                    mask |= (1L << pid);
                }
            }
            return mask;
        }

        @Override
        public boolean onTouchEvent(MotionEvent event) {
            if (destroyed) return false;
            int action = event.getActionMasked();
            int actionIdx = event.getActionIndex();
            float d = renderScale;
            switch (action) {
                case MotionEvent.ACTION_DOWN: {
                    int pid = event.getPointerId(actionIdx);
                    float x = event.getX(actionIdx) / d;
                    float y = event.getY(actionIdx) / d;
                    synchronized (moveLock) {
                        hasPendingMove = false;
                        pendingMoveCount = 0;
                    }
                    renderHandler.post(() -> {
                        if (destroyed || handle == 0) return;
                        if (activityResumed && !running) {
                            startLoopOnRenderThread();
                        }
                        EuvNativeBridge.nativeTouchSyncMask(handle, 0L);
                        EuvNativeBridge.nativeTouchDown(handle, pid, x, y);
                    });
                    return true;
                }
                case MotionEvent.ACTION_POINTER_DOWN: {
                    int pid = event.getPointerId(actionIdx);
                    float x = event.getX(actionIdx) / d;
                    float y = event.getY(actionIdx) / d;
                    long mask = buildActiveTouchMask(event, -1);
                    renderHandler.post(() -> {
                        if (destroyed) return;
                        flushPendingMovesOnRenderThread();
                        if (handle == 0) return;
                        EuvNativeBridge.nativeTouchDown(handle, pid, x, y);
                        EuvNativeBridge.nativeTouchSyncMask(handle, mask);
                    });
                    return true;
                }
                case MotionEvent.ACTION_MOVE: {
                    int count = Math.min(TOUCH_BATCH_CAP, event.getPointerCount());
                    long mask = buildActiveTouchMask(event, -1);
                    synchronized (moveLock) {
                        touchRingStaging.clear();
                        for (int i = 0; i < count; i++) {
                            touchRingStaging.putInt(MotionEvent.ACTION_MOVE);
                            touchRingStaging.putInt(i);
                            touchRingStaging.putInt(event.getPointerId(i));
                            touchRingStaging.putFloat(event.getX(i) / d);
                            touchRingStaging.putFloat(event.getY(i) / d);
                        }
                        pendingMoveCount = count;
                        pendingMoveMask = mask;
                        hasPendingMove = true;
                    }
                    return true;
                }
                case MotionEvent.ACTION_POINTER_UP: {
                    int pid = event.getPointerId(actionIdx);
                    float x = event.getX(actionIdx) / d;
                    float y = event.getY(actionIdx) / d;
                    long mask = buildActiveTouchMask(event, actionIdx);
                    renderHandler.post(() -> {
                        if (destroyed) return;
                        flushPendingMovesOnRenderThread();
                        if (handle == 0) return;
                        EuvNativeBridge.nativeTouchUp(handle, pid, x, y);
                        EuvNativeBridge.nativeTouchSyncMask(handle, mask);
                    });
                    return true;
                }
                case MotionEvent.ACTION_UP: {
                    int pid = event.getPointerId(actionIdx);
                    float x = event.getX(actionIdx) / d;
                    float y = event.getY(actionIdx) / d;
                    renderHandler.post(() -> {
                        if (destroyed) return;
                        flushPendingMovesOnRenderThread();
                        if (handle == 0) return;
                        EuvNativeBridge.nativeTouchUp(handle, pid, x, y);
                        EuvNativeBridge.nativeTouchSyncMask(handle, 0L);
                    });
                    return true;
                }
                case MotionEvent.ACTION_CANCEL: {
                    cancelAllTouches();
                    return true;
                }
                default:
                    return super.onTouchEvent(event);
            }
        }
    }
}
EOF

WEAROS_FEATURE_XML=""
WEAROS_META_XML=""
if [ "${IS_WEAROS}" -eq 1 ]; then
  WEAROS_FEATURE_XML='    <uses-feature android:name="android.hardware.type.watch" />'
  WEAROS_META_XML='        <meta-data android:name="com.google.android.wearable.standalone" android:value="true" />'
fi

cat > "${BUILD_DIR}/AndroidManifest.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="vip.ltpp.euv.showcase"
    android:versionCode="15"
    android:versionName="0.49.4">
    <uses-sdk android:minSdkVersion="30" android:targetSdkVersion="35" />
${WEAROS_FEATURE_XML}
    <uses-permission android:name="android.permission.VIBRATE" />
    <uses-permission android:name="android.permission.POST_NOTIFICATIONS" />
    <uses-permission android:name="android.permission.INTERNET" />
    <uses-permission android:name="android.permission.CAMERA" />
    <uses-permission android:name="android.permission.RECORD_AUDIO" />
    <uses-permission android:name="android.permission.ACCESS_FINE_LOCATION" />
    <uses-permission android:name="android.permission.READ_CONTACTS" />
    <uses-permission android:name="android.permission.READ_CALENDAR" />
    <uses-permission android:name="android.permission.READ_MEDIA_IMAGES" />
    <uses-permission android:name="android.permission.BLUETOOTH_CONNECT" />
    <uses-permission android:name="android.permission.USE_BIOMETRIC" />
    <uses-permission android:name="android.permission.BODY_SENSORS" />
    <uses-permission android:name="android.permission.NEARBY_WIFI_DEVICES" />
    <application
        android:label="${APP_LABEL}"
        android:usesCleartextTraffic="true"
        android:icon="@mipmap/ic_launcher"
        android:roundIcon="@mipmap/ic_launcher"
        android:theme="@style/EuvLaunchTheme"
        android:hardwareAccelerated="true">
${WEAROS_META_XML}
        <activity
            android:name=".EuvActivity"
            android:exported="true"
            android:windowSoftInputMode="adjustResize|stateHidden"
            android:configChanges="orientation|screenSize|screenLayout|smallestScreenSize|density|fontScale|uiMode|locale|keyboard|keyboardHidden|navigation">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
            <intent-filter>
                <action android:name="android.intent.action.VIEW" />
                <category android:name="android.intent.category.DEFAULT" />
                <category android:name="android.intent.category.BROWSABLE" />
                <data android:scheme="euv" />
            </intent-filter>
        </activity>
    </application>
</manifest>
EOF

log_info "Building Release aarch64-linux-android native shared library..."
(
  cd "${BUILD_DIR}/rust"
  cargo build --release --target aarch64-linux-android
)
SO_PATH="${BUILD_DIR}/rust/target/aarch64-linux-android/release/libeuv_android_host.so"
ANDROID_SCHEMA="$(strings "${SO_PATH}" | grep -c "euv.ai.schema.v1" || true)"
log_info "Built ${SO_PATH} ($(du -h "${SO_PATH}" | cut -f1)), release ai-schema matches=${ANDROID_SCHEMA}"
[ "${ANDROID_SCHEMA}" -eq 0 ]

log_info "Compiling Android Java host & DEX..."
rm -rf "${BUILD_DIR}/classes" "${BUILD_DIR}/dex"
mkdir -p "${BUILD_DIR}/classes" "${BUILD_DIR}/dex"
javac -source 11 -target 11 -classpath "${ANDROID_JAR}" -d "${BUILD_DIR}/classes" \
  "${BUILD_DIR}/java/vip/ltpp/euv/showcase/EuvNativeBridge.java" \
  "${BUILD_DIR}/java/vip/ltpp/euv/showcase/EuvActivity.java"
"${D8}" --min-api 30 --lib "${ANDROID_JAR}" --output "${BUILD_DIR}/dex" \
  "${BUILD_DIR}/classes/vip/ltpp/euv/showcase/"*.class

log_info "Generating app icon resources and packaging EuvShowcase.apk..."
RES_DIR="${BUILD_DIR}/res"
RES_ZIP="${BUILD_DIR}/res.zip"
rm -rf "${RES_DIR}" "${RES_ZIP}"
mkdir -p "${RES_DIR}/mipmap-mdpi" "${RES_DIR}/mipmap-hdpi" "${RES_DIR}/mipmap-xhdpi" "${RES_DIR}/mipmap-xxhdpi" "${RES_DIR}/mipmap-xxxhdpi" \
  "${RES_DIR}/values" "${RES_DIR}/values-night" "${RES_DIR}/values-v31" "${RES_DIR}/values-night-v31"
cat > "${RES_DIR}/values/styles.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_launch_bg">#FAFAFA</color>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
EOF
cat > "${RES_DIR}/values-night/styles.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="euv_launch_bg">#09090B</color>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
EOF
cat > "${RES_DIR}/values-v31/styles.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.Light.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:windowSplashScreenBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
EOF
cat > "${RES_DIR}/values-night-v31/styles.xml" <<'EOF'
<?xml version="1.0" encoding="utf-8"?>
<resources>
    <style name="EuvLaunchTheme" parent="@android:style/Theme.DeviceDefault.NoActionBar">
        <item name="android:windowBackground">@color/euv_launch_bg</item>
        <item name="android:windowSplashScreenBackground">@color/euv_launch_bg</item>
        <item name="android:statusBarColor">@android:color/transparent</item>
        <item name="android:navigationBarColor">@android:color/transparent</item>
        <item name="android:enforceStatusBarContrast">false</item>
        <item name="android:enforceNavigationBarContrast">false</item>
    </style>
</resources>
EOF
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${RES_DIR}/mipmap-mdpi/ic_launcher.png" 48 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${RES_DIR}/mipmap-hdpi/ic_launcher.png" 72 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${RES_DIR}/mipmap-xhdpi/ic_launcher.png" 96 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${RES_DIR}/mipmap-xxhdpi/ic_launcher.png" 144 "${EUV_APP_ICON:-}"
python3 "${REPO_ROOT}/scripts/env/generate-icon.py" "${RES_DIR}/mipmap-xxxhdpi/ic_launcher.png" 192 "${EUV_APP_ICON:-}"
"${AAPT2}" compile --dir "${RES_DIR}" -o "${RES_ZIP}"

UNALIGNED_APK="${BUILD_DIR}/unaligned.apk"
ALIGNED_APK="${BUILD_DIR}/aligned.apk"
rm -f "${UNALIGNED_APK}" "${ALIGNED_APK}" "${APK_OUT}"
"${AAPT2}" link \
  -I "${ANDROID_JAR}" \
  --manifest "${BUILD_DIR}/AndroidManifest.xml" \
  --auto-add-overlay \
  -R "${RES_ZIP}" \
  -o "${UNALIGNED_APK}"

rm -rf "${BUILD_DIR}/stage" && mkdir -p "${BUILD_DIR}/stage/lib/arm64-v8a"
cp "${BUILD_DIR}/dex/classes.dex" "${BUILD_DIR}/stage/classes.dex"
cp "${SO_PATH}" "${BUILD_DIR}/stage/lib/arm64-v8a/libeuv_android_host.so"
(
  cd "${BUILD_DIR}/stage"
  zip -q -0 -r "${UNALIGNED_APK}" classes.dex lib/arm64-v8a/libeuv_android_host.so
)
"${ZIPALIGN}" -f -P 16 4 "${UNALIGNED_APK}" "${ALIGNED_APK}"

KEYSTORE="${HOME}/.android/debug.keystore"
if [ ! -f "${KEYSTORE}" ]; then
  mkdir -p "${HOME}/.android"
  keytool -genkeypair -v -keystore "${KEYSTORE}" -storepass android -alias androiddebugkey \
    -keypass android -keyalg RSA -keysize 2048 -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US" >/dev/null 2>&1
fi
"${APKSIGNER}" sign --ks "${KEYSTORE}" --ks-pass pass:android --key-pass pass:android --out "${APK_OUT}" "${ALIGNED_APK}"
"${APKSIGNER}" verify "${APK_OUT}"
log_info "Signed APK ready: ${APK_OUT} ($(du -h "${APK_OUT}" | cut -f1))"

if [ "${INSTALL_APK}" -eq 1 ]; then
  adb start-server >/dev/null 2>&1 || true
  DEV_COUNT="$(adb devices | awk 'NR>1 && $2=="device" {print $1}' | wc -l | tr -d ' ')"
  if [ "${DEV_COUNT}" -eq 0 ]; then
    log_info "No online ADB device detected; booting AVD '${AVD_NAME}'..."
    nohup "${ANDROID_HOME}/emulator/emulator" -avd "${AVD_NAME}" -no-boot-anim -gpu auto >/tmp/euv_android_emulator.log 2>&1 &
    adb wait-for-device
    for _ in $(seq 1 90); do
      if [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = "1" ]; then
        break
      fi
      sleep 2
    done
    sleep 3
  fi
  log_info "Installing ${APK_OUT} via adb..."
  adb devices -l
  ONLINE_SERIALS="$(adb devices | awk 'NR>1 && $2=="device" {print $1}')"
  for SERIAL in ${ONLINE_SERIALS}; do
    log_info "Deploying to Android target ${SERIAL}..."
    adb -s "${SERIAL}" install -r "${APK_OUT}"
    adb -s "${SERIAL}" shell am start -n vip.ltpp.euv.showcase/.EuvActivity
  done
  log_info "Launched vip.ltpp.euv.showcase/.EuvActivity on all online Android targets."
fi
