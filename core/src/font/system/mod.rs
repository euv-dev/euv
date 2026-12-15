mod r#const;
mod r#enum;
mod r#fn;
mod r#impl;
mod r#static;
mod r#struct;
mod r#trait;
mod r#type;

pub use {
    r#const::*, r#enum::*, r#fn::*, r#struct::*, r#trait::*, r#type::ExternalClusterRasterizerFn,
};

pub(crate) use r#static::*;
#[cfg(target_os = "android")]
pub(crate) use r#type::{
    AFontCloseFn, AFontGetCollectionIndexFn, AFontGetFilePathFn, AFontMatcherCreateFn,
    AFontMatcherDestroyFn, AFontMatcherMatchFn, AFontMatcherSetStyleFn,
};
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) use r#type::{
    FtDoneFaceFn, FtDoneFreeTypeFn, FtGetCharIndexFn, FtInitFreeTypeFn, FtLoadGlyphFn, FtNewFaceFn,
    FtSelectSizeFn, FtSetCharSizeFn, FtSetPixelSizesFn,
};
#[cfg(target_os = "windows")]
pub(crate) use r#type::{WinComReleaseFn, WinDWriteCreateFactoryFn};

use super::*;
