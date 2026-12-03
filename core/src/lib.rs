//! euv-core
//!
//! Core cross-platform runtime for euv featuring arena-based fine-grained reactivity,
//! deterministic Flexbox/Grid layout, flat retained scene graph, multi-mode rendering
//! (Auto, Software, Hardware, Hybrid), unified window abstractions, and direct OS API
//! backends for Web, Android, iOS, iPadOS, macOS, Windows, and Linux.

mod app;
mod dynamic;
mod font;
mod game;
mod layout;
mod media;
mod platform;
mod reactive;
mod render;
mod runtime;
mod scene;
mod style;
mod system;
mod window;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    app::*, dynamic::*, font::*, game::*, layout::*, media::*, platform::*, reactive::*, render::*,
    runtime::*, scene::*, style::*, system::*, window::*,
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
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
use std::process::{Command, Stdio};
#[cfg(target_os = "android")]
use std::ptr::copy_nonoverlapping;
#[cfg(any(all(unix, not(target_os = "android")), windows))]
use std::ptr::null;
#[cfg(target_arch = "wasm32")]
use std::sync::{Arc, Mutex, MutexGuard};
use std::{
    any::{Any, TypeId},
    borrow::Cow,
    cell::{Cell, Ref, RefCell, RefMut},
    collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque},
    error::Error,
    f32::consts::{FRAC_PI_2, FRAC_PI_3, PI, SQRT_2, TAU},
    fmt::{self, Formatter},
    hash::{Hash, Hasher},
    marker::PhantomData,
    mem::{MaybeUninit, align_of, size_of, swap, take, transmute},
    ops::{Add, Mul, Sub},
    panic::{AssertUnwindSafe, catch_unwind},
    path::{Path, PathBuf},
    ptr::{drop_in_place, null_mut},
    rc::Rc,
    slice::from_raw_parts_mut,
    str::{Chars, from_utf8},
    sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering},
    thread::panicking,
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env, fs,
    hint::spin_loop,
    io::{self, BufRead, BufReader, ErrorKind, IsTerminal, Read, Write, stderr, stdout},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    slice::from_raw_parts,
    str::Lines,
    sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError},
    thread::{Builder, JoinHandle, available_parallelism, current, sleep},
    time::{Duration, Instant},
};
#[cfg(unix)]
use std::{mem::zeroed, sync::atomic::AtomicI32};
#[cfg(all(test, not(target_arch = "wasm32")))]
use std::{net::TcpListener, thread::spawn};

use {
    lombok_macros::{CustomDebug, Data, Getter, New},
    serde::{
        Deserialize, Serialize,
        ser::{SerializeStruct, Serializer},
    },
    serde_json::{Value, from_str, to_string, to_string_pretty},
};

#[cfg(target_arch = "wasm32")]
use {
    js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array, global},
    wasm_bindgen::{Clamped, JsCast, JsValue, closure::Closure},
    web_sys::{
        CanvasRenderingContext2d, Document, DomRect, Element, Event, HtmlCanvasElement,
        HtmlElement, ImageData, MediaQueryList, Navigator, Performance, TextMetrics,
        WebGl2RenderingContext, WebGlProgram, WebGlShader, WebGlUniformLocation, Window, window,
    },
};
