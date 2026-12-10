#[cfg(not(target_arch = "wasm32"))]
mod r#const;
mod r#fn;

pub use r#fn::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use r#const::*;

use super::*;
