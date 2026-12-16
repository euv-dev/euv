mod r#const;
mod r#fn;
#[cfg(target_arch = "wasm32")]
mod r#type;

pub(crate) use r#const::*;
#[cfg(target_arch = "wasm32")]
pub(crate) use r#type::*;

pub(crate) use r#fn::*;

use super::*;
