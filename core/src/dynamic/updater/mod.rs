mod r#const;
mod r#enum;
mod r#fn;
mod r#impl;
#[cfg(not(target_arch = "wasm32"))]
mod r#static;
mod r#struct;
mod r#type;

#[cfg(target_arch = "wasm32")]
pub use {r#const::*, r#enum::*, r#struct::*};
#[cfg(not(target_arch = "wasm32"))]
pub use {r#const::*, r#enum::*, r#struct::*, r#type::*};

pub(crate) use r#fn::*;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#static::*;
#[cfg(target_arch = "wasm32")]
pub(crate) use r#type::*;

use super::*;
