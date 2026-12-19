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

/// Fontconfig `FcInitLoadConfigAndFonts` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcInitLoadConfigAndFontsFn = unsafe extern "C" fn() -> *mut c_void;

/// Fontconfig `FcConfigDestroy` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcConfigDestroyFn = unsafe extern "C" fn(*mut c_void);

/// Fontconfig `FcPatternCreate` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternCreateFn = unsafe extern "C" fn() -> *mut c_void;

/// Fontconfig `FcPatternDestroy` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternDestroyFn = unsafe extern "C" fn(*mut c_void);

/// Fontconfig `FcPatternAddString` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternAddStringFn =
    unsafe extern "C" fn(*mut c_void, *const c_char, *const u8) -> i32;

/// Fontconfig `FcPatternAddInteger` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternAddIntegerFn =
    unsafe extern "C" fn(*mut c_void, *const c_char, i32) -> i32;

/// Fontconfig `FcPatternAddBool` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternAddBoolFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32) -> i32;

/// Fontconfig `FcPatternAddCharSet` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternAddCharSetFn =
    unsafe extern "C" fn(*mut c_void, *const c_char, *const c_void) -> i32;

/// Fontconfig `FcPatternGetString` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternGetStringFn =
    unsafe extern "C" fn(*const c_void, *const c_char, i32, *mut *mut u8) -> i32;

/// Fontconfig `FcPatternGetInteger` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternGetIntegerFn =
    unsafe extern "C" fn(*const c_void, *const c_char, i32, *mut i32) -> i32;

/// Fontconfig `FcPatternGetBool` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcPatternGetBoolFn =
    unsafe extern "C" fn(*const c_void, *const c_char, i32, *mut i32) -> i32;

/// Fontconfig `FcCharSetCreate` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcCharSetCreateFn = unsafe extern "C" fn() -> *mut c_void;

/// Fontconfig `FcCharSetDestroy` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcCharSetDestroyFn = unsafe extern "C" fn(*mut c_void);

/// Fontconfig `FcCharSetAddChar` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcCharSetAddCharFn = unsafe extern "C" fn(*mut c_void, u32) -> i32;

/// Fontconfig `FcConfigSubstitute` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcConfigSubstituteFn = unsafe extern "C" fn(*mut c_void, *mut c_void, i32) -> i32;

/// Fontconfig `FcDefaultSubstitute` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcDefaultSubstituteFn = unsafe extern "C" fn(*mut c_void);

/// Fontconfig `FcFontMatch` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type FcFontMatchFn =
    unsafe extern "C" fn(*mut c_void, *mut c_void, *mut i32) -> *mut c_void;

/// HarfBuzz `hb_ft_font_create_referenced` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbFtFontCreateRefFn = unsafe extern "C" fn(*mut FtFaceRec) -> *mut c_void;

/// HarfBuzz `hb_ft_font_changed` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbFtFontChangedFn = unsafe extern "C" fn(*mut c_void);

/// HarfBuzz `hb_font_destroy` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbFontDestroyFn = unsafe extern "C" fn(*mut c_void);

/// HarfBuzz `hb_buffer_create` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbBufferCreateFn = unsafe extern "C" fn() -> *mut c_void;

/// HarfBuzz `hb_buffer_destroy` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbBufferDestroyFn = unsafe extern "C" fn(*mut c_void);

/// HarfBuzz `hb_buffer_add_utf8` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbBufferAddUtf8Fn = unsafe extern "C" fn(*mut c_void, *const c_char, i32, u32, i32);

/// HarfBuzz `hb_buffer_guess_segment_properties` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbBufferGuessPropsFn = unsafe extern "C" fn(*mut c_void);

/// HarfBuzz `hb_shape` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbShapeFn = unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_void, u32);

/// HarfBuzz `hb_buffer_get_glyph_infos` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbBufferGetInfosFn =
    unsafe extern "C" fn(*mut c_void, *mut u32) -> *const HbGlyphInfo;

/// HarfBuzz `hb_buffer_get_glyph_positions` C ABI function pointer type.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type HbBufferGetPosFn =
    unsafe extern "C" fn(*mut c_void, *mut u32) -> *const HbGlyphPosition;

/// Positioned shaped FreeType glyph bitmap `(x, y, width, height, is_rgba, pixels)` for cluster compositing.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) type ShapedClusterBitmap = (i32, i32, u32, u32, bool, Vec<u8>);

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
