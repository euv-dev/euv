mod r#const;
mod r#fn;
mod r#impl;
#[cfg(target_arch = "wasm32")]
mod r#static;
mod r#struct;
mod r#type;

#[cfg(any(target_arch = "wasm32", test))]
mod r#enum;

pub use {r#const::*, r#struct::*};

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) use r#enum::*;
#[cfg(target_arch = "wasm32")]
pub(crate) use r#static::*;
pub(crate) use {r#fn::*, r#type::*};

use super::*;
