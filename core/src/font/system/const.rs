/// Display family name for the built-in deterministic bitmap font.
pub const FONT_FAMILY_DETERMINISTIC: &str = "euv-deterministic";
/// Display family name for Apple CoreText system UI font.
pub const FONT_FAMILY_APPLE_SYSTEM: &str = "SF Pro / PingFang SC";
/// Display family name for Windows GDI/DirectWrite system UI font.
pub const FONT_FAMILY_WINDOWS_SYSTEM: &str = "Segoe UI / Microsoft YaHei";
/// Display family name for Linux FreeType system UI font.
pub const FONT_FAMILY_LINUX_SYSTEM: &str = "DejaVu Sans / Noto Sans";
/// Display family name for HarmonyOS / OpenHarmony FreeType system UI font.
pub const FONT_FAMILY_HARMONY_SYSTEM: &str = "HarmonyOS Sans / HarmonyOS Sans SC";
/// Display family name for Android NDK FreeType/AFontMatcher system UI font.
pub const FONT_FAMILY_ANDROID_SYSTEM: &str = "Roboto / Noto Sans CJK";
/// Display family name for Web browser Canvas system font.
pub const FONT_FAMILY_WEB_SYSTEM: &str = "Inter, -apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, \"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", sans-serif";
/// Display family name for Web browser Canvas monospace code font.
pub const FONT_FAMILY_WEB_MONO: &str = "\"JetBrains Mono\", \"SF Mono\", Menlo, Monaco, Consolas, \"Apple Color Emoji\", \"Segoe UI Emoji\", \"Noto Color Emoji\", ui-monospace, monospace";
/// Display family name for Web browser Canvas serif font.
pub const FONT_FAMILY_WEB_SERIF: &str =
    "Georgia, \"Times New Roman\", \"Noto Serif\", \"Songti SC\", ui-serif, serif";
/// Maximum default strip width in pixels when packing batched missing Web glyphs.
pub const WEB_GLYPH_STRIP_MAX_WIDTH: u32 = 2048;
/// FreeType 1-bit monochrome bitmap pixel mode (`FT_PIXEL_MODE_MONO`).
pub const FT_PIXEL_MODE_MONO: u8 = 1;
/// FreeType 8-bit grayscale bitmap pixel mode (`FT_PIXEL_MODE_GRAY`).
pub const FT_PIXEL_MODE_GRAY: u8 = 2;
/// FreeType 2-bit grayscale bitmap pixel mode (`FT_PIXEL_MODE_GRAY2`).
pub const FT_PIXEL_MODE_GRAY2: u8 = 3;
/// FreeType 4-bit grayscale bitmap pixel mode (`FT_PIXEL_MODE_GRAY4`).
pub const FT_PIXEL_MODE_GRAY4: u8 = 4;
/// FreeType 32-bit premultiplied BGRA bitmap pixel mode (`FT_PIXEL_MODE_BGRA`).
pub const FT_PIXEL_MODE_BGRA: u8 = 7;

pub(crate) const CJK_UNIFIED_START: u32 = 0x4E00;
pub(crate) const CJK_UNIFIED_END: u32 = 0x9FFF;
pub(crate) const CJK_EXT_A_START: u32 = 0x3400;
pub(crate) const CJK_EXT_A_END: u32 = 0x4DBF;
pub(crate) const CJK_RADICALS_START: u32 = 0x2E80;
pub(crate) const CJK_RADICALS_END: u32 = 0x2EFF;
pub(crate) const CJK_PUNCT_START: u32 = 0x3000;
pub(crate) const CJK_COMPAT_EXT_END: u32 = 0x33FF;
pub(crate) const CJK_COMPAT_IDEO_START: u32 = 0xF900;
pub(crate) const CJK_COMPAT_IDEO_END: u32 = 0xFAFF;
pub(crate) const CJK_COMPAT_FORMS_START: u32 = 0xFE10;
pub(crate) const CJK_COMPAT_FORMS_END: u32 = 0xFE6F;
pub(crate) const LETTERLIKE_START: u32 = 0x2100;
pub(crate) const LETTERLIKE_END: u32 = 0x218F;
pub(crate) const FULLWIDTH_START: u32 = 0xFF00;
pub(crate) const FULLWIDTH_END: u32 = 0xFFEF;
pub(crate) const HANGUL_START: u32 = 0xAC00;
pub(crate) const HANGUL_END: u32 = 0xD7AF;
pub(crate) const NATIVE_ADVANCE_CACHE_SLOTS: usize = 16;
pub(crate) const NATIVE_NON_ASCII_CACHE_CAP: usize = 2048;
pub(crate) const NATIVE_NON_ASCII_CACHE_MASK: usize = NATIVE_NON_ASCII_CACHE_CAP - 1;
/// Power-of-two capacity of the direct-mapped O(1) native grapheme cluster advance table.
pub(crate) const NATIVE_CLUSTER_CACHE_CAP: usize = 256;

/// Bitmask indexing the direct-mapped native grapheme cluster advance table (`NATIVE_CLUSTER_CACHE_CAP - 1`).
pub(crate) const NATIVE_CLUSTER_CACHE_MASK: usize = NATIVE_CLUSTER_CACHE_CAP - 1;
pub(crate) const TEXT_METRICS_MODE_INHERIT: u8 = 0;
pub(crate) const TEXT_METRICS_MODE_DETERMINISTIC: u8 = 1;
pub(crate) const TEXT_METRICS_MODE_NATIVE: u8 = 2;
pub(crate) const TEXT_METRICS_MIN_SCALE: f32 = 0.5;
pub(crate) const TEXT_METRICS_MAX_SCALE: f32 = 4.0;
pub(crate) const ATLAS_DEFAULT_WIDTH: u32 = 512;
pub(crate) const WEB_FONT_CSS_CACHE_MAX: usize = 64;
pub(crate) const WEB_GLYPH_STRIP_PADDING: u32 = 1;
pub(crate) const WEB_FONT_STYLE_ITALIC: &str = "italic ";
pub(crate) const WEB_FONT_WEIGHT_BOLD: &str = "700";
pub(crate) const WEB_FONT_WEIGHT_NORMAL: &str = "400";

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_UI_FIXED_PITCH: u32 = 1;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_UI_SYSTEM: u32 = 2;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_UI_EMPHASIZED_SYSTEM: u32 = 3;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_TRAIT_ITALIC: u32 = 1 << 0;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_TRAIT_BOLD: u32 = 1 << 1;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_TRAIT_COLOR_GLYPHS: u32 = 1 << 13;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CG_IMAGE_ALPHA_PREMULTIPLIED_LAST: u32 = 1;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_ORIENTATION_DEFAULT: u32 = 0;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_OPTICAL_BASE_PT: f64 = 14.0;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CT_FONT_SERIF_NAME_UTF16: [u16; 7] = [
    b'G' as u16,
    b'e' as u16,
    b'o' as u16,
    b'r' as u16,
    b'g' as u16,
    b'i' as u16,
    b'a' as u16,
];
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CORETEXT_FONT_CACHE_SLOTS: usize = 32;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CORETEXT_FONT_INDEX_CAP: usize = 64;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CORETEXT_INDEX_EMPTY: u8 = u8::MAX;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CORETEXT_FALLBACK_SLOTS: usize = 16;
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) const CORETEXT_SCRATCH_INIT_DIM: usize = 128;

#[cfg(target_os = "windows")]
pub(crate) const WIN32_FONT_CACHE_SLOTS: usize = 32;
#[cfg(target_os = "windows")]
pub(crate) const WIN32_FONT_INDEX_CAP: usize = 64;
#[cfg(target_os = "windows")]
pub(crate) const WIN32_INDEX_EMPTY: u8 = u8::MAX;
#[cfg(target_os = "windows")]
pub(crate) const WIN_GGO_GRAY8_BITMAP: u32 = 6;
#[cfg(target_os = "windows")]
pub(crate) const WIN_FW_NORMAL: i32 = 400;
#[cfg(target_os = "windows")]
pub(crate) const WIN_FW_BOLD: i32 = 700;
#[cfg(target_os = "windows")]
pub(crate) const WIN_DEFAULT_CHARSET: u32 = 1;
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_FACTORY_TYPE_SHARED: u32 = 0;
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_DLL_NAME: &[u8] = b"dwrite.dll\0";
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_CREATE_FACTORY_SYM: &[u8] = b"DWriteCreateFactory\0";
#[cfg(target_os = "windows")]
pub(crate) const WIN_IID_IDWRITE_FACTORY: (u32, u16, u16, [u8; 8]) = (
    0xb859_ee5a,
    0xd838,
    0x4b5b,
    [0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48],
);
/// Windows COM `IID_IUnknown` identifier `{00000000-0000-0000-C000-000000000046}`.
#[cfg(target_os = "windows")]
pub(crate) const WIN_IID_IUNKNOWN: (u32, u16, u16, [u8; 8]) = (
    0x0000_0000,
    0x0000,
    0x0000,
    [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
);
/// Windows COM `IID_IDWriteFactory2` identifier `{0439FC60-CA44-4994-8DEE-3A9AF7B732EC}`.
#[cfg(target_os = "windows")]
pub(crate) const WIN_IID_IDWRITE_FACTORY2: (u32, u16, u16, [u8; 8]) = (
    0x0439_fc60,
    0xca44,
    0x4994,
    [0x8d, 0xee, 0x3a, 0x9a, 0xf7, 0xb7, 0x32, 0xec],
);
/// Windows COM `IID_IDWriteFactory4` identifier `{4B0B5BD3-0797-4549-8AC5-FE915CC53856}`.
#[cfg(target_os = "windows")]
pub(crate) const WIN_IID_IDWRITE_FACTORY4: (u32, u16, u16, [u8; 8]) = (
    0x4b0b_5bd3,
    0x0797,
    0x4549,
    [0x8a, 0xc5, 0xfe, 0x91, 0x5c, 0xc5, 0x38, 0x56],
);
/// Windows COM `IID_IDWritePixelSnapping` identifier `{EAF3A2DA-ECF4-4D24-B644-B34F6842024B}`.
#[cfg(target_os = "windows")]
pub(crate) const WIN_IID_IDWRITE_PIXEL_SNAPPING: (u32, u16, u16, [u8; 8]) = (
    0xeaf3_a2da,
    0xecf4,
    0x4d24,
    [0xb6, 0x44, 0xb3, 0x4f, 0x68, 0x42, 0x02, 0x4b],
);
/// Windows COM `IID_IDWriteTextRenderer` identifier `{EF8A8135-5CC6-45FE-8825-C5A0724EB819}`.
#[cfg(target_os = "windows")]
pub(crate) const WIN_IID_IDWRITE_TEXT_RENDERER: (u32, u16, u16, [u8; 8]) = (
    0xef8a_8135,
    0x5cc6,
    0x45fe,
    [0x88, 0x25, 0xc5, 0xa0, 0x72, 0x4e, 0xb8, 0x19],
);
/// Windows COM `E_NOINTERFACE` status code (`0x80004002`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_E_NOINTERFACE: i32 = 0x8000_4002_u32 as i32;
/// DirectWrite `DWRITE_E_NOCOLOR` status code (`0x8898500C`) returned when a run has no color glyph layers.
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_E_NOCOLOR: i32 = 0x8898_500C_u32 as i32;
/// DirectWrite normal font style (`DWRITE_FONT_STYLE_NORMAL`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_STYLE_NORMAL: u32 = 0;
/// DirectWrite italic font style (`DWRITE_FONT_STYLE_ITALIC`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_STYLE_ITALIC: u32 = 2;
/// DirectWrite normal font stretch (`DWRITE_FONT_STRETCH_NORMAL`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_STRETCH_NORMAL: u32 = 5;
/// DirectWrite no-wrap text format mode (`DWRITE_WORD_WRAPPING_NO_WRAP`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_WORD_WRAPPING_NO_WRAP: u32 = 1;
/// DirectWrite left-to-right reading direction (`DWRITE_READING_DIRECTION_LEFT_TO_RIGHT`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_READING_LTR: u32 = 0;
/// DirectWrite right-to-left reading direction (`DWRITE_READING_DIRECTION_RIGHT_TO_LEFT`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_READING_RTL: u32 = 1;
/// DirectWrite natural measuring mode (`DWRITE_MEASURING_MODE_NATURAL`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_MEASURING_NATURAL: u32 = 0;
/// DirectWrite symmetric natural rendering mode (`DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_RENDERING_NATURAL_SYMMETRIC: u32 = 5;
/// DirectWrite default grid-fit mode (`DWRITE_GRID_FIT_MODE_DEFAULT`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_GRID_FIT_DEFAULT: u32 = 0;
/// DirectWrite symmetric grayscale antialias mode (`DWRITE_TEXT_ANTIALIAS_MODE_GRAYSCALE`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_AA_GRAYSCALE: u32 = 1;
/// DirectWrite `IDWriteFactory4` glyph image format bitmask requesting TrueType, CFF, and COLR outline layers (`0x07`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_GLYPH_IMAGE_FORMATS_COLR_OUTLINE: u32 = 0x07;
/// Maximum rasterized glyph bitmap dimension on Windows DirectWrite (`1024px`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_MAX_RASTER_DIM: i32 = 1024;
/// DirectWrite aliased/grayscale 1x1 alpha texture type (`DWRITE_TEXTURE_ALIASED_1x1`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_TEXTURE_ALIASED_1X1: u32 = 0;
/// DirectWrite ClearType 3x1 alpha texture type (`DWRITE_TEXTURE_CLEARTYPE_3x1`).
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_TEXTURE_CLEARTYPE_3X1: u32 = 1;
/// Number of Clock-LRU cached `IDWriteTextFormat` slots inside `Win32FontCache`.
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_FORMAT_CACHE_SLOTS: usize = 16;
/// Null-terminated UTF-16 locale name `en-US` passed to `IDWriteFactory::CreateTextFormat`.
#[cfg(target_os = "windows")]
pub(crate) const WIN_DWRITE_LOCALE_EN_US_UTF16: [u16; 6] = [
    b'e' as u16,
    b'n' as u16,
    b'-' as u16,
    b'U' as u16,
    b'S' as u16,
    0,
];
#[cfg(target_os = "windows")]
pub(crate) const WIN_FONT_NAME_UTF16: [u16; 9] = [
    b'S' as u16,
    b'e' as u16,
    b'g' as u16,
    b'o' as u16,
    b'e' as u16,
    b' ' as u16,
    b'U' as u16,
    b'I' as u16,
    0,
];
#[cfg(target_os = "windows")]
pub(crate) const WIN_FONT_MONO_UTF16: [u16; 9] = [
    b'C' as u16,
    b'o' as u16,
    b'n' as u16,
    b's' as u16,
    b'o' as u16,
    b'l' as u16,
    b'a' as u16,
    b's' as u16,
    0,
];
#[cfg(target_os = "windows")]
pub(crate) const WIN_FONT_SERIF_UTF16: [u16; 8] = [
    b'G' as u16,
    b'e' as u16,
    b'o' as u16,
    b'r' as u16,
    b'g' as u16,
    b'i' as u16,
    b'a' as u16,
    0,
];
#[cfg(target_os = "windows")]
pub(crate) const WIN_FONT_CJK_UTF16: [u16; 16] = [
    b'M' as u16,
    b'i' as u16,
    b'c' as u16,
    b'r' as u16,
    b'o' as u16,
    b's' as u16,
    b'o' as u16,
    b'f' as u16,
    b't' as u16,
    b' ' as u16,
    b'Y' as u16,
    b'a' as u16,
    b'H' as u16,
    b'e' as u16,
    b'i' as u16,
    0,
];

#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LIB_FREETYPE_CANDIDATES: [&str; 2] = ["libfreetype.so.6", "libfreetype.so"];
/// Candidate shared-library names for dynamic Fontconfig loading on desktop Linux.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LIB_FONTCONFIG_CANDIDATES: [&str; 2] = ["libfontconfig.so.1", "libfontconfig.so"];
/// Candidate shared-library names for dynamic HarfBuzz loading on Linux and OpenHarmony.
#[cfg(target_os = "linux")]
pub(crate) const LIB_HARFBUZZ_CANDIDATES: [&str; 2] = ["libharfbuzz.so.0", "libharfbuzz.so"];
/// Number of Clock-LRU Fontconfig-resolved fallback FreeType face slots on desktop Linux.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_FALLBACK_CACHE_SLOTS: usize = 16;
/// Ordered Fontconfig C ABI symbol names resolved via `dlsym`.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_SYMBOL_NAMES: [&[u8]; 17] = [
    b"FcInitLoadConfigAndFonts\0",
    b"FcConfigDestroy\0",
    b"FcPatternCreate\0",
    b"FcPatternDestroy\0",
    b"FcPatternAddString\0",
    b"FcPatternAddInteger\0",
    b"FcPatternAddBool\0",
    b"FcPatternAddCharSet\0",
    b"FcPatternGetString\0",
    b"FcPatternGetInteger\0",
    b"FcPatternGetBool\0",
    b"FcCharSetCreate\0",
    b"FcCharSetDestroy\0",
    b"FcCharSetAddChar\0",
    b"FcConfigSubstitute\0",
    b"FcDefaultSubstitute\0",
    b"FcFontMatch\0",
];
/// Ordered HarfBuzz C ABI symbol names resolved via `dlsym`.
#[cfg(target_os = "linux")]
pub(crate) const HB_SYMBOL_NAMES: [&[u8]; 10] = [
    b"hb_ft_font_create_referenced\0",
    b"hb_ft_font_changed\0",
    b"hb_font_destroy\0",
    b"hb_buffer_create\0",
    b"hb_buffer_destroy\0",
    b"hb_buffer_add_utf8\0",
    b"hb_buffer_guess_segment_properties\0",
    b"hb_shape\0",
    b"hb_buffer_get_glyph_infos\0",
    b"hb_buffer_get_glyph_positions\0",
];
/// Null-terminated Fontconfig `FC_FAMILY` property key.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_PROP_FAMILY: &[u8] = b"family\0";
/// Null-terminated Fontconfig `FC_WEIGHT` property key.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_PROP_WEIGHT: &[u8] = b"weight\0";
/// Null-terminated Fontconfig `FC_SLANT` property key.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_PROP_SLANT: &[u8] = b"slant\0";
/// Null-terminated Fontconfig `FC_CHARSET` property key.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_PROP_CHARSET: &[u8] = b"charset\0";
/// Null-terminated Fontconfig `FC_COLOR` property key.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_PROP_COLOR: &[u8] = b"color\0";
/// Null-terminated Fontconfig `FC_FILE` property key.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_PROP_FILE: &[u8] = b"file\0";
/// Null-terminated Fontconfig `FC_INDEX` property key.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_PROP_INDEX: &[u8] = b"index\0";
/// Null-terminated Fontconfig generic sans-serif family name.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_FAMILY_SANS: &[u8] = b"sans-serif\0";
/// Null-terminated Fontconfig generic monospace family name.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_FAMILY_MONO: &[u8] = b"monospace\0";
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_FAMILY_SERIF: &[u8] = b"serif\0";
/// Fontconfig regular weight constant (`FC_WEIGHT_REGULAR`).
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_WEIGHT_REGULAR: i32 = 80;
/// Fontconfig bold weight constant (`FC_WEIGHT_BOLD`).
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_WEIGHT_BOLD: i32 = 200;
/// Fontconfig roman slant constant (`FC_SLANT_ROMAN`).
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_SLANT_ROMAN: i32 = 0;
/// Fontconfig italic slant constant (`FC_SLANT_ITALIC`).
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_SLANT_ITALIC: i32 = 100;
/// Fontconfig pattern substitution target (`FcMatchPattern`).
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_MATCH_PATTERN: i32 = 0;
/// Fontconfig successful property lookup status (`FcResultMatch`).
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const FC_RESULT_MATCH: i32 = 0;
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LIB_FREETYPE_CANDIDATES: [&str; 3] =
    ["libfreetype.so", "libfreetype.so.6", "libft2.so"];
#[cfg(target_os = "android")]
pub(crate) const LIB_FREETYPE_CANDIDATES: [&str; 3] =
    ["libfreetype.so", "libft2.so", "libfreetype.so.6"];
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_INIT: &str = "FT_Init_FreeType";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_DONE: &str = "FT_Done_FreeType";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_NEW_FACE: &str = "FT_New_Face";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_DONE_FACE: &str = "FT_Done_Face";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_SET_PIXEL_SIZES: &str = "FT_Set_Pixel_Sizes";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_SET_CHAR_SIZE: &str = "FT_Set_Char_Size";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_SELECT_SIZE: &str = "FT_Select_Size";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const FT_DPI_72: u32 = 72;
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_GET_CHAR_INDEX: &str = "FT_Get_Char_Index";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_LOAD_GLYPH: &str = "FT_Load_Glyph";
/// FreeType `FT_Set_Transform` symbol name used for synthetic oblique italic fallback when no italic face is installed.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_FT_SET_TRANSFORM: &str = "FT_Set_Transform";
/// FreeType `FT_LOAD_RENDER` flag requesting immediate glyph rasterization.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const FT_LOAD_RENDER: i32 = 4;
/// FreeType `FT_LOAD_TARGET_LIGHT` (`FT_RENDER_MODE_LIGHT << 16`) vertical-only hinting matching CoreText and DirectWrite grayscale stem weights.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const FT_LOAD_TARGET_LIGHT: i32 = 1 << 16;
/// FreeType `FT_LOAD_COLOR` flag enabling BGRA color emoji bitmap strikes.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const FT_LOAD_COLOR: i32 = 1 << 20;
/// FreeType 16.16 fixed-point unit scale (`1.0`).
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const FT_FIXED_ONE: isize = 0x1_0000;
/// FreeType 16.16 fixed-point horizontal shear factor (`tan(12 deg) ~= 0.2125`) for synthetic oblique italic fallback.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const FT_OBLIQUE_SHEAR_XY: isize = 0x3666;
/// Maximum composited FreeType cluster bitmap dimension (`1024px`).
#[cfg(target_os = "linux")]
pub(crate) const FT_MAX_CLUSTER_DIM: i32 = 1024;
/// Candidate italic sans-serif font file paths on desktop Linux.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_ITALIC_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/noto/NotoSans-Italic.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Italic.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Oblique.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Oblique.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Italic.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Italic.ttf",
];
/// Candidate italic sans-serif font file paths on OpenHarmony.
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_ITALIC_FONT_CANDIDATES: [&str; 4] = [
    "/system/fonts/HarmonyOS_Sans_Italic.ttf",
    "/system/fonts/Roboto-Italic.ttf",
    "/system/fonts/NotoSans-Italic.ttf",
    "/system/fonts/DroidSans-Italic.ttf",
];
/// Candidate bold-italic sans-serif font file paths on desktop Linux.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_BOLD_ITALIC_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/noto/NotoSans-BoldItalic.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-BoldItalic.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-BoldOblique.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-BoldOblique.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-BoldItalic.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-BoldItalic.ttf",
];
/// Candidate bold-italic sans-serif font file paths on OpenHarmony.
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_BOLD_ITALIC_FONT_CANDIDATES: [&str; 4] = [
    "/system/fonts/HarmonyOS_Sans_Bold_Italic.ttf",
    "/system/fonts/Roboto-BoldItalic.ttf",
    "/system/fonts/NotoSans-BoldItalic.ttf",
    "/system/fonts/HarmonyOS_Sans_Bold.ttf",
];
/// Candidate italic sans-serif font file paths on Android.
#[cfg(target_os = "android")]
pub(crate) const ANDROID_ITALIC_FONT_CANDIDATES: [&str; 3] = [
    "/system/fonts/Roboto-Italic.ttf",
    "/system/fonts/RobotoStatic-Italic.ttf",
    "/system/fonts/NotoSans-Italic.ttf",
];
/// Candidate bold-italic sans-serif font file paths on Android.
#[cfg(target_os = "android")]
pub(crate) const ANDROID_BOLD_ITALIC_FONT_CANDIDATES: [&str; 3] = [
    "/system/fonts/Roboto-BoldItalic.ttf",
    "/system/fonts/RobotoStatic-BoldItalic.ttf",
    "/system/fonts/NotoSans-BoldItalic.ttf",
];
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const RTLD_LAZY_FONT: i32 = 1;
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_FONT_CANDIDATES: [&str; 6] = [
    "/system/fonts/HarmonyOS_Sans_Regular.ttf",
    "/system/fonts/HarmonyOS_Sans.ttf",
    "/system/fonts/HarmonyOS_Sans_Naskh_Arabic.ttf",
    "/system/fonts/Roboto-Regular.ttf",
    "/system/fonts/NotoSans-Regular.ttf",
    "/system/fonts/DroidSans.ttf",
];
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_BOLD_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_BOLD_FONT_CANDIDATES: [&str; 6] = [
    "/system/fonts/HarmonyOS_Sans_Bold.ttf",
    "/system/fonts/HarmonyOS_Sans_Medium.ttf",
    "/system/fonts/HarmonyOS_Sans_Regular.ttf",
    "/system/fonts/Roboto-Bold.ttf",
    "/system/fonts/NotoSans-Bold.ttf",
    "/system/fonts/Roboto-Medium.ttf",
];
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_MONO_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationMono-Regular.ttf",
    "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_MONO_FONT_CANDIDATES: [&str; 6] = [
    "/system/fonts/HarmonyOS_Sans_Mono.ttf",
    "/system/fonts/DroidSansMono.ttf",
    "/system/fonts/NotoSansMono-Regular.ttf",
    "/system/fonts/HarmonyOS_Sans_Regular.ttf",
    "/system/fonts/Roboto-Regular.ttf",
    "/system/fonts/DroidSans.ttf",
];
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_MONO_BOLD_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationMono-Bold.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationMono-Bold.ttf",
    "/usr/share/fonts/noto/NotoSansMono-Bold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSansMono-Bold.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_MONO_BOLD_FONT_CANDIDATES: [&str; 6] = [
    "/system/fonts/HarmonyOS_Sans_Mono_Bold.ttf",
    "/system/fonts/HarmonyOS_Sans_Mono.ttf",
    "/system/fonts/DroidSansMono.ttf",
    "/system/fonts/HarmonyOS_Sans_Bold.ttf",
    "/system/fonts/Roboto-Bold.ttf",
    "/system/fonts/DroidSans.ttf",
];
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_SERIF_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
    "/usr/share/fonts/TTF/DejaVuSerif.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSerif-Regular.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSerif-Regular.ttf",
    "/usr/share/fonts/noto/NotoSerif-Regular.ttf",
    "/usr/share/fonts/truetype/noto/NotoSerif-Regular.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_SERIF_FONT_CANDIDATES: [&str; 4] = [
    "/system/fonts/NotoSerif-Regular.ttf",
    "/system/fonts/DroidSerif-Regular.ttf",
    "/system/fonts/HarmonyOS_Sans_Regular.ttf",
    "/system/fonts/Roboto-Regular.ttf",
];
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_SERIF_BOLD_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
    "/usr/share/fonts/TTF/DejaVuSerif-Bold.ttf",
    "/usr/share/fonts/truetype/liberation/LiberationSerif-Bold.ttf",
    "/usr/share/fonts/truetype/liberation2/LiberationSerif-Bold.ttf",
    "/usr/share/fonts/noto/NotoSerif-Bold.ttf",
    "/usr/share/fonts/truetype/noto/NotoSerif-Bold.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_SERIF_BOLD_FONT_CANDIDATES: [&str; 4] = [
    "/system/fonts/NotoSerif-Bold.ttf",
    "/system/fonts/DroidSerif-Bold.ttf",
    "/system/fonts/HarmonyOS_Sans_Bold.ttf",
    "/system/fonts/Roboto-Bold.ttf",
];
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_CJK_FONT_CANDIDATES: [&str; 4] = [
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
    "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_CJK_FONT_CANDIDATES: [&str; 4] = [
    "/system/fonts/HarmonyOS_Sans_SC_Regular.ttf",
    "/system/fonts/HarmonyOS_Sans_SC.ttf",
    "/system/fonts/HarmonyOS_Sans_TC_Regular.ttf",
    "/system/fonts/NotoSansCJK-Regular.ttc",
];
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) const LINUX_EMOJI_FONT_CANDIDATES: [&str; 6] = [
    "/usr/share/fonts/truetype/noto/NotoColorEmoji.ttf",
    "/usr/share/fonts/noto/NotoColorEmoji.ttf",
    "/usr/share/fonts/google-noto-emoji/NotoColorEmoji.ttf",
    "/usr/share/fonts/noto-emoji/NotoColorEmoji.ttf",
    "/usr/share/fonts/truetype/ancient-scripts/Symbola_hint.ttf",
    "/usr/share/fonts/truetype/noto/NotoEmoji-Regular.ttf",
];
#[cfg(all(target_os = "linux", target_env = "ohos"))]
pub(crate) const LINUX_EMOJI_FONT_CANDIDATES: [&str; 3] = [
    "/system/fonts/HMOSColorEmojiCompat.ttf",
    "/system/fonts/NotoColorEmoji.ttf",
    "/system/fonts/NotoColorEmojiFlags.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const LIB_ANDROID_SONAME: &str = "libandroid.so";
#[cfg(target_os = "android")]
pub(crate) const SYM_AFONT_MATCHER_CREATE: &str = "AFontMatcher_create";
#[cfg(target_os = "android")]
pub(crate) const SYM_AFONT_MATCHER_DESTROY: &str = "AFontMatcher_destroy";
#[cfg(target_os = "android")]
pub(crate) const SYM_AFONT_MATCHER_SET_STYLE: &str = "AFontMatcher_setStyle";
#[cfg(target_os = "android")]
pub(crate) const SYM_AFONT_MATCHER_MATCH: &str = "AFontMatcher_match";
#[cfg(target_os = "android")]
pub(crate) const SYM_AFONT_GET_FILE_PATH: &str = "AFont_getFontFilePath";
#[cfg(target_os = "android")]
pub(crate) const SYM_AFONT_GET_COLLECTION_INDEX: &str = "AFont_getCollectionIndex";
#[cfg(target_os = "android")]
pub(crate) const SYM_AFONT_CLOSE: &str = "AFont_close";
#[cfg(target_os = "android")]
pub(crate) const ANDROID_FAMILY_SANS: &str = "sans-serif";
#[cfg(target_os = "android")]
pub(crate) const ANDROID_FAMILY_MONO: &str = "monospace";
#[cfg(target_os = "android")]
pub(crate) const ANDROID_FAMILY_SERIF: &str = "serif";
#[cfg(target_os = "android")]
pub(crate) const ANDROID_FALLBACK_CACHE_SLOTS: usize = 8;
#[cfg(target_os = "android")]
pub(crate) const ANDROID_WEIGHT_NORMAL: u16 = 400;
#[cfg(target_os = "android")]
pub(crate) const ANDROID_WEIGHT_BOLD: u16 = 700;
#[cfg(target_os = "android")]
pub(crate) const ANDROID_FONT_CANDIDATES: [&str; 4] = [
    "/system/fonts/Roboto-Regular.ttf",
    "/system/fonts/RobotoStatic-Regular.ttf",
    "/system/fonts/NotoSans-Regular.ttf",
    "/system/fonts/DroidSans.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const ANDROID_BOLD_FONT_CANDIDATES: [&str; 3] = [
    "/system/fonts/Roboto-Bold.ttf",
    "/system/fonts/RobotoStatic-Bold.ttf",
    "/system/fonts/Roboto-Medium.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const ANDROID_MONO_FONT_CANDIDATES: [&str; 2] = [
    "/system/fonts/DroidSansMono.ttf",
    "/system/fonts/CutiveMono.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const ANDROID_MONO_BOLD_FONT_CANDIDATES: [&str; 2] = [
    "/system/fonts/DroidSansMono.ttf",
    "/system/fonts/Roboto-Bold.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const ANDROID_SERIF_FONT_CANDIDATES: [&str; 2] = [
    "/system/fonts/NotoSerif-Regular.ttf",
    "/system/fonts/DroidSerif-Regular.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const ANDROID_SERIF_BOLD_FONT_CANDIDATES: [&str; 2] = [
    "/system/fonts/NotoSerif-Bold.ttf",
    "/system/fonts/DroidSerif-Bold.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const ANDROID_CJK_FONT_CANDIDATES: [&str; 3] = [
    "/system/fonts/NotoSansCJK-Regular.ttc",
    "/system/fonts/NotoSansSC-Regular.otf",
    "/system/fonts/DroidSansFallback.ttf",
];
#[cfg(target_os = "android")]
pub(crate) const ANDROID_EMOJI_FONT_CANDIDATES: [&str; 3] = [
    "/system/fonts/NotoColorEmoji.ttf",
    "/system/fonts/NotoColorEmojiLegacy.ttf",
    "/system/fonts/NotoColorEmojiFlags.ttf",
];

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FONT_CANVAS_TAG: &str = "canvas";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FONT_CONTEXT_2D: &str = "2d";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FONT_WHITE: &str = "#ffffff";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FONT_WILL_READ_FREQUENTLY: &str = "willReadFrequently";
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FONT_SCRATCH_INIT_DIM: u32 = 128;
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FONT_OFFSCREEN_FACTORY: &str = "__euvCreateOffscreenCanvas";
