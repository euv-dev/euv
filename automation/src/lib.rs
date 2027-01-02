//! euv-automation
//!
//! Dev-only UI automation testing driver, AI Schema v1/v2 (`euv.ai.schema.v1` /
//! `euv.ai.schema.v2`) same-frame runtime/layout introspection protocol,
//! non-blocking async `DevAutomationBridge`, versioned `euv.ui-e2e.v1`
//! recorder/replayer/verdict engine, and deterministic `EuvVerifyProtocol v1`
//! 5-channel verification and observability engine. All live dev bridge hooks
//! compile to zero-cost no-ops under default release builds.

mod anomaly;
mod dev_gate;
mod driver;
mod e2e;
mod fixture;
mod schema;
mod selector;
mod verify_protocol;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    anomaly::*, dev_gate::*, driver::*, e2e::*, fixture::*, schema::*, selector::*,
    serde_json::Value, verify_protocol::*,
};

#[cfg(not(target_arch = "wasm32"))]
use std::thread::Builder;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::{BorrowMutError, Cell, RefCell, RefMut},
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    env::consts::{ARCH, OS},
    fmt::{self, Formatter},
    rc::Rc,
    str::from_utf8,
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env::temp_dir,
    fs,
    path::{Path, PathBuf},
};
#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(debug_assertions, feature = "devtools"))]
use std::{
    ffi::{CStr, CString, NulError, c_char},
    io::{self, ErrorKind, Read, Write},
    mem::take,
    net::{SocketAddr, TcpListener, TcpStream},
    ptr::null_mut,
    slice::from_raw_parts,
    str::{Lines, SplitWhitespace},
    sync::mpsc::{Receiver, SyncSender, TryRecvError, TrySendError, sync_channel},
    thread::{self, JoinHandle, sleep},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[cfg(not(target_arch = "wasm32"))]
#[cfg(any(debug_assertions, feature = "devtools"))]
use tokio::sync::{RwLock, RwLockWriteGuard};

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[cfg(any(debug_assertions, feature = "devtools"))]
use euv::{
    js_sys::{Object, Reflect},
    wasm_bindgen::{JsValue, closure::Closure},
    web_sys::window,
};
#[cfg(any(test, debug_assertions, feature = "devtools"))]
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
use serde_json::from_value;
#[cfg(test)]
use serde_json::json;
use {
    euv::*,
    euv_ui::*,
    lombok_macros::{CustomDebug, Data, New},
    serde::{Deserialize, Serialize},
    serde_json::{Error, Map, from_str, to_string, to_string_pretty, to_value},
};
