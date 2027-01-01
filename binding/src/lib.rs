//! euv-binding
//!
//! Strict one-directional reactive binding bridge connecting `euv-reactive`
//! and pure imperative `euv-core` for retained scene updates, context state
//! propagation, error boundaries, dynamic updates, fluid sensor binding,
//! suspense, and declarative reactive UI bindings.

mod app;
mod bridge;
mod context;
mod dynamic;
mod fluid;
mod macro_rt;
mod scene;
mod suspense;
mod system;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    app::{ReactiveAppExt, ReactiveRouterExt},
    bridge::ReactiveBridge,
    context::{ReactiveContextExt, ReactiveErrorBoundaryConfigExt},
    dynamic::{ReactiveDynamicHubExt, ReactiveDynamicPageOutletExt, ReactiveWasmDynamicExt},
    fluid::ReactiveFluidExt,
    macro_rt::{ReactiveBinding, ReactiveTextContent},
    scene::{ReactiveSceneExt, ReactiveSceneHandleExt},
    suspense::ReactiveSuspenseExt,
    system::ReactiveSystemEventExt,
};

pub(crate) use context::touch_context_signal_for_field;

use std::{
    any::Any,
    borrow::Cow,
    cell::{Cell, Ref, RefCell, RefMut},
    collections::HashMap,
    hash::{BuildHasherDefault, Hash, Hasher},
    mem::{swap, take},
    rc::{Rc, Weak},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use euv_core::*;
use euv_reactive::*;
