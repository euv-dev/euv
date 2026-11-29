mod r#const;
mod r#fn;
mod r#impl;
#[cfg(target_arch = "wasm32")]
mod r#static;
mod r#struct;

pub use {r#const::*, r#fn::*, r#struct::*};

#[cfg(target_arch = "wasm32")]
pub(crate) use r#static::*;

use super::*;
