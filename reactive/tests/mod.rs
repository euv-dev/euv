mod host_hooks;
mod reactive;

#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};
use std::{
    any::Any,
    cell::{Cell, RefCell},
    panic::{AssertUnwindSafe, catch_unwind},
    rc::Rc,
    thread,
};

use super::*;
