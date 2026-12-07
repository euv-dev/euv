//! euv-ui
//!
//! Cross-platform UI component library and 17-scheme design system for euv,
//! rendering pixel-consistently across Web, Android, iOS, iPadOS, macOS,
//! Windows, and Linux with zero CSS runtime overhead.

mod brand;
mod chrome_policy;
mod component;
mod hook;
mod overlay_stack;
mod router;
mod theme;

#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

pub use {
    brand::*, chrome_policy::*, component::*, euv::TextSelectMode, hook::*, overlay_stack::*,
    router::*, theme::*,
};

use std::{
    cell::{Cell, Ref, RefCell, RefMut},
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap, VecDeque},
    f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU},
    hash::Hash,
    mem::{replace, take},
    rc::Rc,
    str::Chars,
    sync::OnceLock,
};

use {
    euv::*,
    lombok_macros::{CustomDebug, Data, Getter, New},
};
