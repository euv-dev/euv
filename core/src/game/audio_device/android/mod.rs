mod r#const;
mod r#fn;
#[cfg(target_os = "android")]
mod r#impl;
#[cfg(target_os = "android")]
mod r#struct;
#[cfg(target_os = "android")]
mod r#type;

pub(crate) use {r#const::*, r#fn::*};
#[cfg(target_os = "android")]
pub(crate) use {r#struct::*, r#type::*};

use super::*;
