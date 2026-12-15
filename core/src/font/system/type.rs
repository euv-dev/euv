use super::*;

/// External platform-host native grapheme cluster rasterizer function pointer signature.
pub type ExternalClusterRasterizerFn = fn(&str, f32, TextStyle) -> Option<RasterizedGlyph>;

/// Windows DirectWrite `DWriteCreateFactory` ABI function pointer type.
#[cfg(target_os = "windows")]
pub(crate) type WinDWriteCreateFactoryFn =
    unsafe extern "system" fn(u32, *const WinGuid, *mut *mut c_void) -> i32;

/// Windows COM `IUnknown::Release` ABI function pointer type.
#[cfg(target_os = "windows")]
pub(crate) type WinComReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;

/// FreeType `FT_Init_FreeType` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtInitFreeTypeFn = unsafe extern "C" fn(*mut *mut c_void) -> i32;

/// FreeType `FT_Done_FreeType` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtDoneFreeTypeFn = unsafe extern "C" fn(*mut c_void) -> i32;

/// FreeType `FT_New_Face` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtNewFaceFn =
    unsafe extern "C" fn(*mut c_void, *const c_char, isize, *mut *mut FtFaceRec) -> i32;

/// FreeType `FT_Done_Face` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtDoneFaceFn = unsafe extern "C" fn(*mut FtFaceRec) -> i32;

/// FreeType `FT_Set_Pixel_Sizes` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtSetPixelSizesFn = unsafe extern "C" fn(*mut FtFaceRec, u32, u32) -> i32;

/// FreeType `FT_Set_Char_Size` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtSetCharSizeFn =
    unsafe extern "C" fn(*mut FtFaceRec, isize, isize, u32, u32) -> i32;

/// FreeType `FT_Select_Size` C ABI function pointer type for fixed-strike CBDT/CBLC color emoji fonts.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtSelectSizeFn = unsafe extern "C" fn(*mut FtFaceRec, i32) -> i32;

/// FreeType `FT_Get_Char_Index` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtGetCharIndexFn = unsafe extern "C" fn(*mut FtFaceRec, usize) -> u32;

/// FreeType `FT_Load_Glyph` C ABI function pointer type.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) type FtLoadGlyphFn = unsafe extern "C" fn(*mut FtFaceRec, u32, i32) -> i32;

/// Android NDK `AFontMatcher_create` C ABI function pointer type (API 29+).
#[cfg(target_os = "android")]
pub(crate) type AFontMatcherCreateFn = unsafe extern "C" fn() -> *mut c_void;

/// Android NDK `AFontMatcher_destroy` C ABI function pointer type (API 29+).
#[cfg(target_os = "android")]
pub(crate) type AFontMatcherDestroyFn = unsafe extern "C" fn(*mut c_void);

/// Android NDK `AFontMatcher_setStyle` C ABI function pointer type (API 29+).
#[cfg(target_os = "android")]
pub(crate) type AFontMatcherSetStyleFn = unsafe extern "C" fn(*mut c_void, u16, bool);

/// Android NDK `AFontMatcher_match` C ABI function pointer type (API 29+).
#[cfg(target_os = "android")]
pub(crate) type AFontMatcherMatchFn =
    unsafe extern "C" fn(*const c_void, *const c_char, *const u16, u32, *mut u32) -> *mut c_void;

/// Android NDK `AFont_getFontFilePath` C ABI function pointer type (API 29+).
#[cfg(target_os = "android")]
pub(crate) type AFontGetFilePathFn = unsafe extern "C" fn(*const c_void) -> *const c_char;

/// Android NDK `AFont_getCollectionIndex` C ABI function pointer type (API 29+).
#[cfg(target_os = "android")]
pub(crate) type AFontGetCollectionIndexFn = unsafe extern "C" fn(*const c_void) -> u32;

/// Android NDK `AFont_close` C ABI function pointer type (API 29+).
#[cfg(target_os = "android")]
pub(crate) type AFontCloseFn = unsafe extern "C" fn(*mut c_void);
