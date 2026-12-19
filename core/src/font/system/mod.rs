mod r#const;
mod r#enum;
mod r#fn;
mod r#impl;
mod r#static;
mod r#struct;
mod r#trait;
mod r#type;

pub use {r#const::*, r#enum::*, r#struct::*, r#trait::*, r#type::ExternalClusterRasterizerFn};

#[cfg(target_os = "android")]
pub(crate) use r#type::{
    AFontCloseFn, AFontGetCollectionIndexFn, AFontGetFilePathFn, AFontMatcherCreateFn,
    AFontMatcherDestroyFn, AFontMatcherMatchFn, AFontMatcherSetStyleFn,
};
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) use r#type::{
    FcCharSetAddCharFn, FcCharSetCreateFn, FcCharSetDestroyFn, FcConfigDestroyFn,
    FcConfigSubstituteFn, FcDefaultSubstituteFn, FcFontMatchFn, FcInitLoadConfigAndFontsFn,
    FcPatternAddBoolFn, FcPatternAddCharSetFn, FcPatternAddIntegerFn, FcPatternAddStringFn,
    FcPatternCreateFn, FcPatternDestroyFn, FcPatternGetBoolFn, FcPatternGetIntegerFn,
    FcPatternGetStringFn, HbBufferAddUtf8Fn, HbBufferCreateFn, HbBufferDestroyFn,
    HbBufferGetInfosFn, HbBufferGetPosFn, HbBufferGuessPropsFn, HbFontDestroyFn, HbFtFontChangedFn,
    HbFtFontCreateRefFn, HbShapeFn, ShapedClusterBitmap,
};
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) use r#type::{
    FtDoneFaceFn, FtDoneFreeTypeFn, FtGetCharIndexFn, FtInitFreeTypeFn, FtLoadGlyphFn, FtNewFaceFn,
    FtSelectSizeFn, FtSetCharSizeFn, FtSetPixelSizesFn,
};
#[cfg(target_os = "windows")]
pub(crate) use r#type::{
    WinComAddRefMethodFn, WinComQueryInterfaceFn, WinComReleaseFn, WinComReleaseMethodFn,
    WinDWriteAnalysisCreateTextureFn, WinDWriteAnalysisGetBoundsFn,
    WinDWriteColorEnumGetCurrentRunFn, WinDWriteColorEnumMoveNextFn, WinDWriteCreateFactoryFn,
    WinDWriteCreateGlyphRunAnalysis2Fn, WinDWriteCreateGlyphRunAnalysisFn,
    WinDWriteCreateTextFormatFn, WinDWriteCreateTextLayoutFn, WinDWriteLayoutDrawFn,
    WinDWriteLayoutGetClusterMetricsFn, WinDWriteLayoutGetMetricsFn,
    WinDWriteRendererDrawGlyphRunFn, WinDWriteRendererDrawInlineFn, WinDWriteRendererDrawLineFn,
    WinDWriteRendererPpdFn, WinDWriteRendererSnapFn, WinDWriteRendererTransformFn,
    WinDWriteSetU32PropertyFn, WinDWriteTranslateColorGlyphRunFn,
};
pub(crate) use {r#fn::*, r#static::*};

use super::*;
