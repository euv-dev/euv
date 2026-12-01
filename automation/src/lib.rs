//! euv-automation
//!
//! Dev-only UI automation testing driver, AI Schema v1/v2 (`euv.ai.schema.v1` /
//! `euv.ai.schema.v2`) same-frame runtime/layout introspection protocol,
//! non-blocking async `DevAutomationBridge`, and versioned `euv.ui-e2e.v1`
//! recorder/replayer/verdict engine. All live dev bridge hooks compile to
//! zero-cost no-ops under release builds (`#[cfg(not(debug_assertions))]`).

mod anomaly;
mod dev_gate;
mod driver;
mod e2e;
mod fixture;
mod schema;
mod selector;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    anomaly::*, dev_gate::*, driver::*, e2e::*, fixture::*, schema::*, selector::*,
    serde_json::Value,
};

#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
use std::{
    cell::{BorrowMutError, RefCell, RefMut},
    collections::{BTreeMap, HashMap, HashSet},
    fmt::{self, Formatter},
    rc::Rc,
    str::from_utf8,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
#[cfg(all(debug_assertions, not(target_arch = "wasm32")))]
use std::{
    io::{self, ErrorKind, Read, Write},
    mem::take,
    net::{SocketAddr, TcpListener, TcpStream},
    str::{Lines, SplitWhitespace},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicUsize},
        mpsc::{Receiver, SyncSender, TryRecvError, TrySendError, sync_channel},
    },
    thread::{self, Builder, JoinHandle, sleep},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

#[cfg(any(test, all(debug_assertions, not(target_arch = "wasm32"))))]
use serde_json::from_value;
#[cfg(test)]
use serde_json::json;
use {
    euv::*,
    lombok_macros::{CustomDebug, Data, New},
    serde::{Deserialize, Serialize},
    serde_json::{Error, Map, from_str, to_string, to_string_pretty, to_value},
};
