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

#[cfg(test)]
use component::build_flowchart_commands;
use std::{
    borrow::Cow,
    cell::{Cell, Ref, RefCell, RefMut},
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque},
    error,
    f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4, PI, TAU},
    ffi::OsStr,
    fmt,
    hash::Hash,
    io::Read,
    mem::{replace, swap, take},
    path::{Path, PathBuf},
    rc::{Rc, Weak},
    str::{Chars, from_utf8},
    sync::{Arc, OnceLock, RwLock, RwLockReadGuard},
};
#[cfg(not(target_arch = "wasm32"))]
use std::{
    env,
    fs::{self, DirEntry},
};

use {
    euv::*,
    flate2::read::ZlibDecoder,
    lombok_macros::{CustomDebug, Data, Getter, New},
    resvg::{
        render,
        tiny_skia::{Pixmap, Transform},
        usvg::{Options, Resolvers, Tree},
    },
    serde::{Deserialize, Serialize},
    serde_json::{Error, Map, Number, Value, from_str, from_value, json},
};
