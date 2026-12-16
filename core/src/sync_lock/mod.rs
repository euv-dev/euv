#[cfg(not(target_arch = "wasm32"))]
mod r#const;
mod r#fn;
mod r#impl;
mod r#struct;

pub use r#struct::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#const::*;
pub(crate) use r#fn::*;

use super::*;
