//! euv-core
//!
//! Pure imperative cross-platform GUI runtime for euv featuring deterministic
//! Flexbox/Grid layout, flat retained scene graph, multi-mode rendering (Auto,
//! Software, Hardware, Hybrid), unified window abstractions, and direct OS API
//! backends for Web, Android, iOS, iPadOS, macOS, Windows, and Linux.

mod app;
mod concurrency;
mod dynamic;
mod font;
mod game;
mod layout;
mod media;
mod panic_forensics;
mod parallel;
mod platform;
mod render;
mod resource;
mod runtime;
mod scene;
mod storage;
mod style;
mod sync_lock;
mod system;
mod time;
mod window;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    app::*, concurrency::*, dynamic::*, font::*, game::*, layout::*, media::*, panic_forensics::*,
    parallel::*, platform::*, render::*, resource::*, runtime::*, scene::*, storage::*, style::*,
    sync_lock::*, system::*, time::*, window::*,
};

#[cfg(all(test, target_os = "linux"))]
use platform::{
    linux_drain_wayland_xdg_events, linux_wayland_destroy_xdg_proxies, linux_wayland_set_title,
    linux_xdg_surface_configure, linux_xdg_toplevel_close, linux_xdg_toplevel_configure,
    linux_xdg_wm_base_ping,
};
#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::{
    float32x4_t, uint32x4_t, vaddq_f32, vaddvq_f32, vaddvq_u32, vandq_u32, vcgeq_f32, vcleq_f32,
    vcvtq_u32_f32, vdupq_n_f32, vdupq_n_u32, vld1q_f32, vld1q_u32, vmaxq_f32, vminq_f32, vmlaq_f32,
    vmulq_f32, vorrq_u32, vreinterpretq_u8_u32, vrndmq_f32, vshlq_n_u32, vst1q_f32, vst1q_u8,
    vsubq_f32,
};
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use std::arch::wasm32::{
    f32x4, f32x4_add, f32x4_extract_lane, f32x4_ge, f32x4_le, f32x4_mul, f32x4_splat, i8x16,
    i32x4_bitmask, u8x16_narrow_i16x8, u8x16_splat, u8x16_sub, u8x16_swizzle, u16x8_add,
    u16x8_extend_high_u8x16, u16x8_extend_low_u8x16, u16x8_mul, u16x8_shr, u16x8_splat,
    u32x4_splat, v128, v128_load, v128_or, v128_store,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128, _mm_add_ps, _mm_cmpge_ps, _mm_cmple_ps, _mm_loadu_ps, _mm_movemask_ps, _mm_mul_ps,
    _mm_or_ps, _mm_set1_ps, _mm_storeu_ps,
};
#[cfg(all(unix, not(target_os = "watchos")))]
use std::ffi::CStr;
#[cfg(all(unix, not(target_os = "watchos")))]
use std::ffi::CString;
#[cfg(all(unix, not(target_os = "watchos")))]
use std::ffi::c_char;
#[cfg(any(unix, windows))]
use std::ffi::c_void;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use std::mem::size_of_val;
#[cfg(all(test, not(target_arch = "wasm32")))]
use std::net::{Shutdown, TcpListener};
#[cfg(windows)]
use std::os::windows::io::AsRawHandle;
#[cfg(target_os = "linux")]
use std::process::ChildStdout;
#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
use std::process::Output;
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Child, Command, ExitStatus, Output, Stdio};
#[cfg(target_os = "android")]
use std::ptr::copy_nonoverlapping;
#[cfg(any(all(unix, not(target_os = "android")), windows))]
use std::ptr::null;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, SendError, Sender, TryRecvError, channel};
#[cfg(any(test, windows, target_os = "android", target_os = "linux"))]
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{RecvTimeoutError, SyncSender, sync_channel};
#[cfg(target_arch = "wasm32")]
use std::sync::{Arc, OnceLock};
use std::{
    any::{Any, TypeId},
    borrow::Cow,
    cell::{Cell, Ref, RefCell, RefMut, UnsafeCell},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    error::Error,
    f32::consts::{FRAC_PI_2, FRAC_PI_3, PI, SQRT_2, TAU},
    f64::consts,
    fmt::{self, Formatter},
    hash::{Hash, Hasher},
    io::{self, Cursor, ErrorKind, Read, Seek, SeekFrom, Write},
    marker::PhantomData,
    mem::{MaybeUninit, replace, size_of, swap, take, transmute},
    ops::{Add, Mul, Sub},
    panic::{AssertUnwindSafe, PanicHookInfo, catch_unwind, set_hook, take_hook},
    path::{Path, PathBuf},
    ptr::{NonNull, from_ref, null_mut},
    rc::{Rc, Weak},
    slice::{from_raw_parts, from_raw_parts_mut},
    str::{Chars, Utf8Error, from_utf8},
    sync::atomic::{AtomicBool, AtomicPtr, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering},
    thread::panicking,
    time::Duration,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    backtrace::Backtrace,
    env,
    ffi::OsStr,
    fs::{self, File, Metadata},
    hint::spin_loop,
    io::{BufRead, BufReader, IsTerminal, stderr, stdout},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    num::NonZeroUsize,
    panic::resume_unwind,
    str::Lines,
    sync::{Arc, OnceLock},
    thread::{
        self, Builder, JoinHandle, ScopedJoinHandle, Thread, available_parallelism, current, park,
        park_timeout, scope, sleep, spawn, yield_now,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};
#[cfg(unix)]
use std::{mem::zeroed, os::unix::io::AsRawFd, sync::atomic::AtomicI32};
#[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
use storage::{
    KV_GUEST_STORAGE_OP_CLEAR, KV_GUEST_STORAGE_OP_GET, KV_GUEST_STORAGE_OP_REMOVE,
    KV_GUEST_STORAGE_OP_SET, encode_guest_storage_op,
};
#[cfg(all(test, not(target_arch = "wasm32")))]
use system::{
    HttpFetchResult, authority_with_default_http_port, build_curl_https_args,
    decode_http_fetch_chunked_body, normalize_http_fetch_method, parse_curl_https_output,
    parse_http_fetch_url, sanitize_http_header_token, schedule_native_http_fetch_poll,
};
#[cfg(any(test, windows, target_os = "android", target_os = "linux"))]
#[cfg(not(target_arch = "wasm32"))]
use tokio::sync::{Semaphore, SemaphorePermit};
#[cfg(not(target_arch = "wasm32"))]
use tokio::{
    runtime::{Handle, RuntimeFlavor},
    sync::{Mutex, MutexGuard},
    task::block_in_place,
};
use {
    compare_version::{CompareVersion, VersionLevel},
    lombok_macros::{CustomDebug, Data, Getter, New},
    raw_ptr_cast::{RawAddr, RawPtr, StackBuf},
    serde::{
        Deserialize, Serialize,
        de::DeserializeOwned,
        ser::{SerializeStruct, Serializer},
    },
    serde_json::{Value, from_str, to_string, to_string_pretty},
    tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard, oneshot},
};

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use {
    js_sys::{
        Array, ArrayBuffer, Date, Function, Object, Promise, Reflect, Uint8Array, WebAssembly,
        global,
    },
    wasm_bindgen::{Clamped, JsCast, JsValue, closure::Closure},
    web_sys::{
        self, CanvasRenderingContext2d, Document, DomRect, Element, HtmlCanvasElement, HtmlElement,
        ImageData, MediaQueryList, Navigator, Node, Performance, RequestInit, RequestMode,
        Response, Storage, WebGl2RenderingContext, WebGlBuffer, WebGlFramebuffer, WebGlProgram,
        WebGlRenderbuffer, WebGlShader, WebGlTexture, WebGlUniformLocation, WebGlVertexArrayObject,
        Window, console, window,
    },
};
