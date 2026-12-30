//! euv-showcase
//!
//! Cross-platform native showcase application built with euv and euv-ui,
//! demonstrating fine-grained reactivity, multi-mode rendering, window settings,
//! 17 design schemes, virtualized lists, and overlays.

mod app;
mod guest;
mod pages;
mod state;

#[cfg(all(test, not(all(target_arch = "wasm32", feature = "guest-wasm"))))]
#[path = "../tests/mod.rs"]
mod tests;

pub use {app::*, guest::*, pages::*, state::*};

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(all(target_arch = "wasm32", feature = "guest-wasm"))
))]
use euv_automation::AI_SCHEMA_PROTOCOL_VERSION;
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use euv_automation::DevAutomationBridge;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use euv_automation::VerifyProtocolReportV1;
#[cfg(all(test, not(all(target_arch = "wasm32", feature = "guest-wasm"))))]
use euv_automation::{
    AiA11yNode, AiAction, AiAnomalyKind, AiLayoutAnomaly, AiLayoutNode, AiRuntimeSnapshot,
    AiSchemaRequest, AiSchemaResponse, ClickAuditResult, UiAnomalyAuditConfig, UiAnomalyAuditor,
    UiAnomalyFinding, UiAnomalyReport, UiAnomalyRule, UiAnomalySeverity, UiAutomator, UiSelector,
    UiTestReport, UiTestScript, UiTestStep,
};
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use euv_automation::{AiAppHooks, AiSchemaProtocol, Value};
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
use std::{cell::Ref, collections::BTreeMap, mem::take};
use std::{
    cell::{Cell, RefCell, RefMut},
    collections::{BTreeSet, VecDeque},
    f32::consts::{FRAC_PI_6, PI},
    panic::panic_any,
    path::{Path, PathBuf},
    rc::Rc,
    str::{Utf8Error, from_utf8},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicUsize, Ordering},
    },
};
#[cfg(all(test, not(target_arch = "wasm32")))]
use std::{
    collections::HashSet,
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, yield_now},
    time::{Duration, Instant},
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env, fs,
    io::{Error, Read, Write},
    net::{SocketAddr, TcpListener},
    thread::{Builder, JoinHandle, spawn},
};
#[cfg(all(test, not(target_arch = "wasm32")))]
use tokio::runtime;
use {
    euv::{PointerEvent, *},
    euv_ui::*,
    lombok_macros::{Data, Getter},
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
        Response, WheelEvent, Window, window,
    },
};
