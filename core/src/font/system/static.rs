use super::*;

/// Optional process-wide native glyph rasterizer hook registered by mobile/OS host bridges.
pub(crate) static EXTERNAL_GLYPH_RASTERIZER: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Optional process-wide native grapheme cluster rasterizer hook registered by mobile/OS host bridges.
pub(crate) static EXTERNAL_CLUSTER_RASTERIZER: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Process-wide toggle enabling native OS glyph advance metrics across layout, wrapping, and rendering.
pub(crate) static NATIVE_TEXT_METRICS_ENABLED: AtomicBool = AtomicBool::new(false);

/// Process-wide active DPI scale factor (`f32::to_bits`, defaults to `1.0`) for native text metric queries.
pub(crate) static NATIVE_TEXT_METRICS_SCALE_BITS: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

/// Process-wide single persistent `OnceLock` FreeType 2 dynamic library handle initialized lazily on first glyph miss.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) static FREETYPE_LIB: OnceLock<Option<FreeTypeLib>> = OnceLock::new();

/// Process-wide persistent `OnceLock` Fontconfig dynamic library handle initialized lazily on desktop Linux.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) static FONTCONFIG_LIB: OnceLock<Option<FontconfigLib>> = OnceLock::new();

/// Process-wide persistent `OnceLock` HarfBuzz dynamic library handle initialized lazily on Linux and OpenHarmony.
#[cfg(target_os = "linux")]
pub(crate) static HARFBUZZ_LIB: OnceLock<Option<HarfBuzzLib>> = OnceLock::new();

/// Process-wide single persistent `OnceLock` Android NDK `AFontMatcher` library handle initialized lazily on first glyph miss.
#[cfg(target_os = "android")]
pub(crate) static ANDROID_FONT_MATCHER_LIB: OnceLock<Option<AndroidFontMatcherLib>> =
    OnceLock::new();

/// Process-wide single persistent `OnceLock` Windows DirectWrite (`dwrite.dll`) library handle initialized lazily on first glyph miss.
#[cfg(target_os = "windows")]
pub(crate) static DWRITE_LIB: OnceLock<Option<DirectWriteLib>> = OnceLock::new();

thread_local! {
    /// Per-thread count of lazy primary OS font face binds for zero-sync-probe cold-start telemetry and testing.
    pub(crate) static THREAD_PRIMARY_FONT_BINDS: Cell<usize> = const { Cell::new(0) };
    /// Per-thread count of lazy native fallback font loads (CJK / symbol cascades) for telemetry and testing.
    pub(crate) static THREAD_FALLBACK_FONT_LOADS: Cell<usize> = const { Cell::new(0) };
    /// Per-thread override for native text metrics mode (`0` = inherit global, `1` = force deterministic, `2` = force native).
    pub(crate) static THREAD_TEXT_METRICS_MODE: Cell<u8> = const { Cell::new(TEXT_METRICS_MODE_INHERIT) };
    /// Per-thread override for active DPI scale bits (`0` = inherit global scale).
    pub(crate) static THREAD_TEXT_METRICS_SCALE_BITS: Cell<u32> = const { Cell::new(0) };
    /// Per-thread O(1) native glyph advance cache eliminating repeated OS FFI queries during layout and wrapping.
    pub(crate) static NATIVE_ADVANCE_CACHE: RefCell<NativeAdvanceCache> = const { RefCell::new(NativeAdvanceCache::new()) };
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
thread_local! {
    /// Per-thread fixed O(1) Clock-LRU cache of Apple CoreText `CTFontRef` handles, grayscale `CGColorSpaceRef`, and scratch bitmap context.
    pub(crate) static CORETEXT_FONT_CACHE: RefCell<CoreTextFontCache> = const { RefCell::new(CoreTextFontCache::new()) };
}

#[cfg(all(
    any(target_os = "macos", target_os = "ios", target_os = "watchos"),
    test
))]
thread_local! {
    /// Per-thread count of cached non-color CoreText fallback font hits bypassing `CTFontCreateForString`.
    pub(crate) static THREAD_CORETEXT_FALLBACK_CACHE_HITS: Cell<usize> = const { Cell::new(0) };
    /// Per-thread count of `CTFontCreateForString` cascade calls executed on fallback misses.
    pub(crate) static THREAD_CORETEXT_CASCADE_CALLS: Cell<usize> = const { Cell::new(0) };
}

#[cfg(target_os = "windows")]
thread_local! {
    /// Per-thread fixed O(1) Clock-LRU cache of Windows Win32 `HDC`, `HFONT` handles, lazy `IDWriteFactory`, and outline scratch storage.
    pub(crate) static WIN32_FONT_CACHE: RefCell<Win32FontCache> = const { RefCell::new(Win32FontCache::new()) };
}

#[cfg(any(target_os = "linux", target_os = "android"))]
thread_local! {
    /// Cached per-thread FreeType library and lazily loaded system font faces (`None` = uninitialized, `Some(None)` = unavailable).
    pub(crate) static FREETYPE_RUNTIME_CACHE: RefCell<Option<Option<FreeTypeRuntime>>> = const { RefCell::new(None) };
}

#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
thread_local! {
    /// Reusable offscreen `<canvas>` surfaces and pre-cached CSS font strings for zero-churn Web glyph rasterization.
    pub(crate) static WEB_FONT_SCRATCH: RefCell<WebFontScratch> = const { RefCell::new(WebFontScratch::new()) };
}
