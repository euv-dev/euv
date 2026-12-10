mod allocator;
mod bench;

use std::{
    any::Any,
    panic::{catch_unwind, panic_any},
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};

use super::*;
