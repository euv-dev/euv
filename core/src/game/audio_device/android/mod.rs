mod r#const;
mod r#fn;
#[cfg(target_os = "android")]
mod r#impl;
#[cfg(target_os = "android")]
mod r#struct;

#[cfg(target_os = "android")]
pub(crate) use r#struct::NativePcmSink;
pub(crate) use {r#const::*, r#fn::*};

use super::*;
