//! euv-reactive
//!
//! Standalone arena-based fine-grained reactive runtime for euv featuring SBO
//! signals, lazy push-pull memos, topological effects, ownership scopes,
//! selectors, async resources, and typed event bus with zero GUI dependencies.

mod effect;
mod event_bus;
mod id;
mod memo;
mod resource;
mod runtime;
mod scope;
mod selector;
mod signal;
mod slot;
mod state;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    effect::*, event_bus::*, id::*, memo::*, resource::*, runtime::*, scope::*, selector::*,
    signal::*, state::*,
};

pub(crate) use slot::*;

use std::{
    any::{Any, TypeId},
    cell::{Cell, Ref, RefCell, RefMut},
    collections::HashMap,
    hash::{Hash, Hasher},
    marker::PhantomData,
    mem::{MaybeUninit, align_of, replace, size_of, swap, take},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{from_ref, null_mut},
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicPtr, Ordering},
    },
};
use {
    lombok_macros::{CustomDebug, Data, Getter, New},
    raw_ptr_cast::RawPtr,
};
