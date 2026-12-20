//! euv-example
//!
//! Cross-platform native showcase application built with euv and euv-ui,
//! demonstrating fine-grained reactivity, multi-mode rendering, window settings,
//! 17 design schemes, virtualized lists, and overlays.

#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod app;
mod guest;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod pages;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
mod state;

#[cfg(all(test, not(all(target_arch = "wasm32", feature = "guest-wasm"))))]
#[path = "../tests/mod.rs"]
mod tests;

pub use guest::*;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub use {app::*, pages::*, state::*};

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
use euv_automation::AI_SCHEMA_PROTOCOL_VERSION;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use euv_automation::VerifyProtocolReportV1;
#[cfg(all(test, not(all(target_arch = "wasm32", feature = "guest-wasm"))))]
use euv_automation::{
    AiAction, AiAnomalyKind, AiLayoutAnomaly, AiLayoutNode, AiRuntimeSnapshot, AiSchemaRequest,
    AiSchemaResponse, UiAnomalyAuditConfig, UiAnomalyAuditor, UiAnomalyFinding, UiAnomalyReport,
    UiAnomalySeverity, UiAutomator, UiSelector, UiTestReport, UiTestScript, UiTestStep,
};
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use euv_automation::{AiAppHooks, AiSchemaProtocol, Value};
use std::str::{Utf8Error, from_utf8};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use std::{cell::Ref, collections::BTreeMap, mem::take};
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use std::{
    cell::{Cell, RefCell, RefMut},
    collections::{BTreeSet, VecDeque},
    f32::consts::{FRAC_PI_6, PI},
    panic::panic_any,
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    ffi::OsStr,
    fs,
    io::{Error, Read, Write},
    net::{SocketAddr, TcpListener},
    thread::{Builder, JoinHandle, spawn},
    time::Instant,
};
#[cfg(all(test, not(target_arch = "wasm32")))]
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, yield_now},
    time::Duration,
};
#[cfg(all(test, not(target_arch = "wasm32")))]
use tokio::runtime;
use {
    euv::{PointerEvent, *},
    euv_ui::*,
    lombok_macros::Data,
};
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use {
    euv_automation::DevAutomationBridge,
    lombok_macros::Getter,
    tokio::sync::{RwLock, RwLockWriteGuard},
};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use {
    js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array, global},
    wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen},
    wasm_bindgen_futures::{JsFuture, spawn_local},
    web_sys::{
        self, Document, DomRect, Element, EventSource, EventTarget, HtmlCanvasElement, HtmlElement,
        KeyboardEvent, MediaQueryList, MessageEvent, Performance, RequestInit, RequestMode,
        Response, Storage, WheelEvent, Window, window,
    },
};
