//! euv-example
//!
//! Cross-platform native showcase application built with euv and euv-ui,
//! demonstrating fine-grained reactivity, multi-mode rendering, window settings,
//! 17 design schemes, virtualized lists, and overlays.

mod app;
mod pages;
mod state;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {app::*, pages::*, state::*};

#[cfg(any(debug_assertions, feature = "devtools"))]
use euv_automation::AI_SCHEMA_PROTOCOL_VERSION;
#[cfg(target_arch = "wasm32")]
use euv_automation::VerifyProtocolReportV1;
#[cfg(test)]
use euv_automation::{
    AiAction, AiAnomalyKind, AiLayoutAnomaly, AiLayoutNode, AiRuntimeSnapshot, AiSchemaRequest,
    AiSchemaResponse, UiAnomalyAuditConfig, UiAnomalyAuditor, UiAnomalyFinding, UiAnomalyReport,
    UiAnomalySeverity, UiAutomator, UiSelector, UiTestReport, UiTestScript, UiTestStep,
};
use euv_automation::{AiAppHooks, AiSchemaProtocol, Value};
use std::{
    cell::{Cell, RefCell},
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
#[cfg(target_arch = "wasm32")]
use std::{
    cell::{Ref, RefMut},
    collections::BTreeMap,
    mem::take,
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
    euv_automation::DevAutomationBridge,
    euv_ui::*,
    lombok_macros::{Data, Getter},
    tokio::sync::{RwLock, RwLockWriteGuard},
};
#[cfg(target_arch = "wasm32")]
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
