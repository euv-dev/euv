mod r#const;
mod r#enum;
mod r#fn;
mod r#impl;
#[cfg(target_arch = "wasm32")]
mod r#static;
mod r#struct;
#[cfg(target_arch = "wasm32")]
mod r#type;

pub use {r#const::*, r#enum::*, r#fn::*, r#struct::*};

#[cfg(target_arch = "wasm32")]
pub(crate) use {r#static::*, r#type::*};

use super::*;
