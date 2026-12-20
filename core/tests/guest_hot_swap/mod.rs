mod r#fn;
#[cfg(not(target_arch = "wasm32"))]
mod r#impl;
#[cfg(not(target_arch = "wasm32"))]
mod r#struct;

#[cfg(not(target_arch = "wasm32"))]
use r#struct::*;

use super::*;
