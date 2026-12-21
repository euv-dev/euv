mod r#const;
mod r#enum;
mod r#fn;
mod r#impl;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod r#static;
mod r#struct;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
mod r#type;

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub use r#fn::*;
pub use {r#const::*, r#enum::*, r#struct::*};

#[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
pub(crate) use r#fn::*;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) use {r#static::*, r#type::*};

use super::*;
