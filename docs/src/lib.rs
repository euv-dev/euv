//! euv-docs
//!
//! Cross-platform documentation viewer, static HTML/SVG generator, and
//! multi-locale zero-JS/zero-CSS WebAssembly site builder powered by
//! euv and euv-ui.

mod codec;
mod command;
mod generator;
mod model;
mod parser;
mod viewer;

#[cfg(any(test, not(target_arch = "wasm32")))]
mod bundle;
#[cfg(test)]
#[path = "../tests/mod.rs"]
mod tests;

#[cfg(any(test, not(target_arch = "wasm32")))]
pub use bundle::*;
pub use {codec::*, command::*, generator::*, model::*, parser::*, viewer::*};

pub(crate) use parser::{
    deduplicate_slug, heading_level_num, load_doc_site_excluding, section_sort_rank,
    should_skip_dir, slugify,
};

#[cfg(target_arch = "wasm32")]
use std::collections::VecDeque;
#[cfg(any(target_arch = "wasm32", test))]
use std::str::SplitN;
use std::{
    borrow::Cow,
    cell::{Cell, Ref, RefCell, RefMut},
    cmp::{Ordering, Reverse},
    collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet},
    f32::consts::{FRAC_PI_2, PI, TAU},
    ffi::{OsStr, OsString},
    fmt::{self, Write},
    fs::{self, DirEntry},
    io::{self, Error, ErrorKind},
    iter::Peekable,
    mem::take,
    path::{self, Components, Path, PathBuf},
    rc::Rc,
    str::Chars,
};
#[cfg(any(test, not(target_arch = "wasm32")))]
use std::{
    env,
    process::{Command, ExitStatus},
};
#[cfg(test)]
use std::{
    process::{Output, id},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use {
    chrono::{DateTime, Utc},
    euv::*,
    euv_ui::*,
    lombok_macros::{Data, Getter, New},
    pulldown_cmark::{
        Alignment, BlockQuoteKind, CodeBlockKind, CowStr, HeadingLevel, Options, Parser, Tag,
        TagEnd,
    },
    serde::{Deserialize, Serialize},
    serde_json::{Value, to_string, to_string_pretty},
    serde_yaml::from_str,
};
#[cfg(target_arch = "wasm32")]
use {
    js_sys::{Function, Promise, Reflect},
    wasm_bindgen::{JsCast, JsValue, closure::Closure},
    wasm_bindgen_futures::{JsFuture, spawn_local},
    web_sys::{
        Document, History, HtmlCanvasElement, MediaQueryList, Performance, Storage, Window, window,
    },
};
