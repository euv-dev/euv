mod r#impl;
#[cfg(target_arch = "x86_64")]
mod r#static;
mod r#struct;

pub use r#struct::*;

#[cfg(target_arch = "x86_64")]
pub(crate) use r#static::*;

use super::*;
