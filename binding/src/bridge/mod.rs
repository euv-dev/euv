mod r#fn;
mod r#impl;
mod r#static;
mod r#struct;

pub use r#struct::ReactiveBridge;

pub(crate) use {
    r#fn::install_bridge_slow,
    r#static::{BRIDGE_INSTALLED, CORE_HOOKS_SLOT, REACTIVE_HOOKS_SLOT},
};

use super::*;
