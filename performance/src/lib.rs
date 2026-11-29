//! euv-performance
//!
//! Reproducible CPU, reactive propagation, retained layout cache, and
//! multi-mode rendering benchmark suite for the cross-platform euv runtime.

mod observability;
mod stress;
mod suite;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {observability::*, stress::*, suite::*};

use std::{
    collections::{HashMap, HashSet},
    env::consts::OS,
    rc::Rc,
    time::{Duration, Instant},
};

#[cfg(test)]
use std::{
    env::temp_dir,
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
