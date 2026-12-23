//! euv-performance
//!
//! Reproducible CPU, reactive propagation, retained layout cache,
//! cold-start TTFF, steady-state allocation, and multi-mode rendering benchmark suite
//! for the cross-platform euv runtime.

mod allocator;
mod hotspot_stress;
mod observability;
mod parallel_ab;
mod stress;
mod suite;
mod ttff;
mod ui_stress;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    allocator::*, hotspot_stress::*, observability::*, parallel_ab::*, stress::*, suite::*,
    ttff::*, ui_stress::*,
};

use std::{
    alloc::{GlobalAlloc, Layout, System},
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    env::consts::OS,
    fmt::{self, Write},
    hint::spin_loop,
    mem::{size_of, size_of_val},
    ptr::null,
    rc::Rc,
    slice::from_raw_parts,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering, fence},
    },
    thread::sleep,
    time::{Duration, Instant},
};

#[cfg(test)]
use std::{
    env::{temp_dir, var_os},
    fs::{remove_file, write},
    io::Error,
    path::PathBuf,
    process::{Command, Output},
};

use {
    euv::*,
    euv_ui::*,
    lombok_macros::{Data, Getter, New},
    serde::{Deserialize, Serialize},
    serde_json::to_string_pretty,
};
