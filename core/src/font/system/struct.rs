use super::*;

/// Metadata describing the active native or deterministic font rasterization provider.
#[derive(Clone, Debug, Eq, Getter, New, PartialEq)]
pub struct SystemFontInfo {
    /// Active font backend discriminant.
    #[get(type(copy))]
    pub(crate) backend: FontRenderBackend,
    /// Resolved human-readable system font family name.
    pub(crate) family_name: String,
    /// Whether full Unicode / CJK glyph shaping is supported.
    #[get(type(copy))]
    pub(crate) supports_unicode: bool,
    /// Whether smooth subpixel/alpha anti-aliasing is enabled.
    #[get(type(copy))]
    pub(crate) supports_antialiasing: bool,
}

/// Cross-platform native system font provider backed by direct OS font APIs.
#[derive(Clone, Debug, Getter)]
pub struct NativeSystemFont {
    /// Probed system font capability descriptor.
    pub(crate) info: SystemFontInfo,
    /// When `true`, bypasses OS font engines for bit-identical deterministic output.
    #[get(type(copy))]
    pub(crate) deterministic_only: bool,
}

/// Shelf-packed alpha8/RGBA8 glyph texture atlas ready for GPU texture upload.
#[derive(Clone, Debug, Getter, New)]
pub struct PackedGlyphAtlas {
    /// Texture width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Texture height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Shared packed RGBA8 pixel data (white RGB with glyph alpha coverage).
    pub(crate) pixels: Arc<Vec<u8>>,
    /// Shared atlas UV rectangles `(x, y, w, h)` per cached `GlyphKey`.
    pub(crate) regions: Arc<HashMap<GlyphKey, (u32, u32, u32, u32)>>,
    /// Revision number matching the source `GlyphAtlas`.
    #[get(type(copy))]
    pub(crate) revision: u64,
}

/// Packed placement of one rasterized glyph inside a batched Web strip canvas surface.
#[derive(Clone, Copy, Debug, Default, Eq, Getter, New, PartialEq)]
pub struct GlyphStripPlacement {
    /// Quantized glyph key placed at `(x, y)`.
    #[get(type(copy))]
    pub(crate) key: GlyphKey,
    /// Horizontal pixel offset inside the strip surface.
    #[get(type(copy))]
    pub(crate) x: u32,
    /// Vertical pixel offset inside the strip surface.
    #[get(type(copy))]
    pub(crate) y: u32,
    /// Glyph cell width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Glyph cell height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Horizontal advance in pixels.
    #[get(type(copy))]
    pub(crate) advance: u32,
    /// Exact fractional horizontal advance encoded in Q28.4 fixed-point pixels.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) advance_q4: u32,
    /// Signed horizontal left-side bearing shift in physical pixels.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) bearing_x: i16,
    /// Physical-pixel distance from cell top to the typographic baseline.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) baseline_y: u16,
}

/// Batched strip layout and readback telemetry produced for Web missing-glyph rasterization.
#[derive(Clone, Debug, Default, Eq, Getter, New, PartialEq)]
pub struct WebGlyphStripBatch {
    /// Tight packed strip surface width in pixels.
    #[get(type(copy))]
    pub(crate) strip_width: u32,
    /// Tight packed strip surface height in pixels.
    #[get(type(copy))]
    pub(crate) strip_height: u32,
    /// Per-glyph strip rectangles aligned with the input batch.
    pub(crate) placements: Vec<GlyphStripPlacement>,
    /// Number of `getImageData` readbacks executed (`0` for direct WebGL2/WebGPU canvas upload, `<= 1` for software fallback).
    #[get(type(copy))]
    pub(crate) readbacks_performed: u32,
}

/// Bounded pre-cached CSS `font` string table eliminating per-glyph `format!` allocations on Web.
#[derive(Clone, Debug, Default, Getter)]
pub struct WebCssFontCache {
    /// Cached `(style_sig, css_font_decl)` entries bounded by `WEB_FONT_CSS_CACHE_MAX`.
    #[get(skip)]
    pub(crate) entries: Vec<(u32, String)>,
    /// Clock eviction cursor cycling through `entries` once full.
    #[get(skip)]
    pub(crate) evict_cursor: usize,
    /// Cumulative CSS cache hits served without formatting.
    #[get(type(copy))]
    pub(crate) hits: u64,
    /// Cumulative CSS cache misses requiring string construction.
    #[get(type(copy))]
    pub(crate) misses: u64,
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct CtRange {
    pub(crate) location: isize,
    pub(crate) length: isize,
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct CtPoint {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct CtSize {
    pub(crate) width: f64,
    pub(crate) height: f64,
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct CtRect {
    pub(crate) origin: CtPoint,
    pub(crate) size: CtSize,
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct CtAffineTransform {
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) c: f64,
    pub(crate) d: f64,
    pub(crate) tx: f64,
    pub(crate) ty: f64,
}

/// Cached Apple CoreText `CTFontRef` handle paired with pre-queried vertical metrics, Clock-LRU bit, and lazy cascaded fallbacks.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[derive(Clone, Copy)]
pub(crate) struct CoreTextFontCacheEntry {
    /// Packed `(size_tenths | bold<<16 | monospace<<17 | italic<<18)` style signature (`0` when empty).
    pub(crate) style_sig: u32,
    /// Second-chance Clock-LRU reference bit stamped on every cache hit.
    pub(crate) referenced: bool,
    /// Retained CoreText `CTFontRef` handle released on eviction or thread exit.
    pub(crate) font: *mut c_void,
    /// Lazily retained unscaled true-`size_px` CoreText `CTFontRef` used to select native `sbix` color emoji strikes without affine upscaling.
    pub(crate) color_font: *mut c_void,
    /// Pre-queried clamped typographic ascent in points.
    pub(crate) ascent: f64,
    /// Pre-queried clamped typographic descent in points.
    pub(crate) descent: f64,
    /// Lazily populated cascaded fallback `CTFontRef` slots (e.g. CJK / symbol fonts), null until a glyph misses `font`.
    pub(crate) fallback_fonts: [*mut c_void; CORETEXT_FALLBACK_SLOTS],
}

/// Thread-local fixed O(1) Clock-LRU cache of Apple CoreText `CTFontRef` handles, singleton grayscale `CGColorSpaceRef`, and persistent bitmap context.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) struct CoreTextFontCache {
    /// Singleton device-gray `CGColorSpaceRef` reused across all glyph rasterizations on this thread.
    pub(crate) gray_space: *mut c_void,
    /// Singleton device-RGB `CGColorSpaceRef` lazily created for color emoji and shaped grapheme cluster rasterization.
    pub(crate) rgb_space: *mut c_void,
    /// Persistent scratch `CGBitmapContextRef` backed by `scratch_buf`, eliminating per-glyph context creation FFI calls.
    pub(crate) scratch_ctx: *mut c_void,
    /// Backing alpha8 pixel storage for `scratch_ctx`.
    pub(crate) scratch_buf: Vec<u8>,
    /// Current pixel width of `scratch_ctx`.
    pub(crate) scratch_w: usize,
    /// Current pixel height of `scratch_ctx`.
    pub(crate) scratch_h: usize,
    /// Persistent RGBA8 scratch `CGBitmapContextRef` backed by `rgba_scratch_buf` for color emoji and `CTLine` clusters.
    pub(crate) rgba_scratch_ctx: *mut c_void,
    /// Backing premultiplied RGBA8 pixel storage for `rgba_scratch_ctx`.
    pub(crate) rgba_scratch_buf: Vec<u8>,
    /// Current pixel width of `rgba_scratch_ctx`.
    pub(crate) rgba_scratch_w: usize,
    /// Current pixel height of `rgba_scratch_ctx`.
    pub(crate) rgba_scratch_h: usize,
    /// Number of occupied slots in `slots` (`0..=CORETEXT_FONT_CACHE_SLOTS`).
    pub(crate) count: usize,
    /// Clock-LRU hand sweeping `slots` for O(1) amortized eviction without `Vec::remove(0)` shifts.
    pub(crate) clock_hand: usize,
    /// Open-addressed 64-entry direct index mapping `hash(style_sig) & 63` to slot index (`CORETEXT_INDEX_EMPTY` when vacant).
    pub(crate) index: [u8; CORETEXT_FONT_INDEX_CAP],
    /// Fixed stack-inline table of cached base `CTFontRef` handles (`CORETEXT_FONT_CACHE_SLOTS`).
    pub(crate) slots: [CoreTextFontCacheEntry; CORETEXT_FONT_CACHE_SLOTS],
}

/// Standard 128-bit Windows COM `GUID` structure for lazy `DWriteCreateFactory` binding.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WinGuid {
    pub(crate) data1: u32,
    pub(crate) data2: u16,
    pub(crate) data3: u16,
    pub(crate) data4: [u8; 8],
}

/// Process-wide lazily loaded Windows DirectWrite (`dwrite.dll`) entry point handle.
#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
pub(crate) struct DirectWriteLib {
    /// Resolved `DWriteCreateFactory` function pointer.
    pub(crate) create_factory: WinDWriteCreateFactoryFn,
}

/// Cached Windows Win32 `HFONT` handle paired with pre-queried font metrics and Clock-LRU reference bit.
#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
pub(crate) struct Win32FontCacheEntry {
    /// Packed `(size_px | bold<<16 | italic<<17 | face_kind<<18)` style signature (`0` when empty).
    pub(crate) style_sig: u32,
    /// Second-chance Clock-LRU reference bit stamped on every cache hit.
    pub(crate) referenced: bool,
    /// Retained Win32 `HFONT` handle deleted on eviction or thread exit.
    pub(crate) hfont: *mut c_void,
    /// Pre-queried clamped typographic ascent in pixels.
    pub(crate) ascent: i32,
    /// Pre-queried clamped typographic descent in pixels.
    pub(crate) descent: i32,
}

/// Cached DirectWrite `IDWriteTextFormat` COM slot keyed by quantized `style_sig`.
#[cfg(target_os = "windows")]
#[derive(Clone, Copy)]
pub(crate) struct WinDWriteFormatSlot {
    /// Packed `(size_tenths | bold<<16 | monospace<<17 | italic<<18)` style signature (`0` when empty).
    pub(crate) style_sig: u32,
    /// Second-chance Clock-LRU reference bit stamped on hit.
    pub(crate) referenced: bool,
    /// Retained COM `IDWriteTextFormat` pointer released via `IUnknown::Release`.
    pub(crate) format: *mut c_void,
}

/// Thread-local fixed O(1) Clock-LRU cache of Windows Win32 memory `HDC`, `HFONT` handles, lazy `IDWriteFactory`/`IDWriteFactory2`/`IDWriteFactory4`, cached `IDWriteTextFormat` handles, and outline scratch storage.
#[cfg(target_os = "windows")]
pub(crate) struct Win32FontCache {
    /// Persistent compatible memory device context reused across glyph misses.
    pub(crate) hdc: *mut c_void,
    /// Whether lazy DirectWrite factory initialization has been attempted on first glyph miss.
    pub(crate) dwrite_attempted: bool,
    /// Lazily initialized COM `IDWriteFactory` interface pointer released via `IUnknown::Release` on `Drop`.
    pub(crate) dwrite_factory: *mut c_void,
    /// Lazily queried COM `IDWriteFactory2` interface pointer supporting `TranslateColorGlyphRun` and `CreateGlyphRunAnalysis`.
    pub(crate) dwrite_factory2: *mut c_void,
    /// Optional lazily queried COM `IDWriteFactory4` interface pointer on Windows 10+.
    pub(crate) dwrite_factory4: *mut c_void,
    /// Bounded 16-slot Clock-LRU table of cached `IDWriteTextFormat` COM pointers keyed by `style_sig`.
    pub(crate) dwrite_formats: [WinDWriteFormatSlot; WIN_DWRITE_FORMAT_CACHE_SLOTS],
    /// Clock eviction cursor for `dwrite_formats`.
    pub(crate) dwrite_format_hand: usize,
    /// Number of occupied slots in `slots` (`0..=WIN32_FONT_CACHE_SLOTS`).
    pub(crate) count: usize,
    /// Clock-LRU hand sweeping `slots` for O(1) amortized eviction without `Vec::remove(0)` shifts.
    pub(crate) clock_hand: usize,
    /// Open-addressed 64-entry direct index mapping `hash(style_sig) & 63` to slot index (`WIN32_INDEX_EMPTY` when vacant).
    pub(crate) index: [u8; WIN32_FONT_INDEX_CAP],
    /// Fixed stack-inline table of cached `HFONT` handles (`WIN32_FONT_CACHE_SLOTS`).
    pub(crate) slots: [Win32FontCacheEntry; WIN32_FONT_CACHE_SLOTS],
    /// Reusable `GetGlyphOutlineW` byte scratch buffer eliminating per-glyph allocations.
    pub(crate) raw_buf: Vec<u8>,
}

/// Win32 `RECT` C ABI layout returned by `IDWriteGlyphRunAnalysis::GetAlphaTextureBounds`.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct WinRect {
    /// Inclusive left edge in pixels.
    pub(crate) left: i32,
    /// Inclusive top edge in pixels.
    pub(crate) top: i32,
    /// Exclusive right edge in pixels.
    pub(crate) right: i32,
    /// Exclusive bottom edge in pixels.
    pub(crate) bottom: i32,
}

/// DirectWrite `DWRITE_MATRIX` 2D affine transform C ABI layout.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct DWriteMatrix {
    /// Horizontal scale component.
    pub(crate) m11: f32,
    /// Vertical shear component.
    pub(crate) m12: f32,
    /// Horizontal shear component.
    pub(crate) m21: f32,
    /// Vertical scale component.
    pub(crate) m22: f32,
    /// Horizontal translation component.
    pub(crate) dx: f32,
    /// Vertical translation component.
    pub(crate) dy: f32,
}

/// DirectWrite `DWRITE_COLOR_F` linear RGBA color C ABI layout for `COLRv0/CPAL` layers.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct DWriteColorF {
    /// Red channel in `[0.0, 1.0]`.
    pub(crate) r: f32,
    /// Green channel in `[0.0, 1.0]`.
    pub(crate) g: f32,
    /// Blue channel in `[0.0, 1.0]`.
    pub(crate) b: f32,
    /// Alpha channel in `[0.0, 1.0]`.
    pub(crate) a: f32,
}

/// DirectWrite `DWRITE_GLYPH_RUN` C ABI layout supplied to `IDWriteTextRenderer::DrawGlyphRun`.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct DWriteGlyphRun {
    /// Target `IDWriteFontFace` COM pointer.
    pub(crate) font_face: *mut c_void,
    /// Font em size in DIPs.
    pub(crate) font_em_size: f32,
    /// Number of glyphs in this run.
    pub(crate) glyph_count: u32,
    /// Pointer to `glyph_count` glyph indices.
    pub(crate) glyph_indices: *const u16,
    /// Optional pointer to `glyph_count` glyph advances.
    pub(crate) glyph_advances: *const f32,
    /// Optional pointer to `glyph_count` glyph offsets.
    pub(crate) glyph_offsets: *const c_void,
    /// Non-zero when glyphs are rotated sideways.
    pub(crate) is_sideways: i32,
    /// Resolved UAX #9 BiDi level of this run.
    pub(crate) bidi_level: u32,
}

/// DirectWrite `DWRITE_COLOR_GLYPH_RUN` C ABI layout returned by `IDWriteColorGlyphRunEnumerator::GetCurrentRun`.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct DWriteColorGlyphRun {
    /// Underlying glyph run for this color layer.
    pub(crate) glyph_run: DWriteGlyphRun,
    /// Optional glyph run description pointer.
    pub(crate) glyph_run_description: *const c_void,
    /// Layer baseline X origin.
    pub(crate) baseline_origin_x: f32,
    /// Layer baseline Y origin.
    pub(crate) baseline_origin_y: f32,
    /// Layer RGBA color from the font `CPAL` palette.
    pub(crate) run_color: DWriteColorF,
    /// Palette entry index (`0xFFFF` indicates foreground text color).
    pub(crate) palette_index: u16,
}

/// DirectWrite `D2D1_POINT_2F` C ABI point passed by value to `IDWriteFactory4::TranslateColorGlyphRun`.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct DWritePoint2F {
    /// Horizontal baseline origin coordinate in pixels.
    pub(crate) x: f32,
    /// Vertical baseline origin coordinate in pixels.
    pub(crate) y: f32,
}

/// DirectWrite `DWRITE_COLOR_GLYPH_RUN1` C ABI layout returned by `IDWriteColorGlyphRunEnumerator1::GetCurrentRun`.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct DWriteColorGlyphRun1 {
    /// Base `DWRITE_COLOR_GLYPH_RUN` prefix.
    pub(crate) base: DWriteColorGlyphRun,
    /// Active `DWRITE_GLYPH_IMAGE_FORMATS` discriminant for this layer.
    pub(crate) glyph_image_format: u32,
    /// Active `DWRITE_MEASURING_MODE` for this layer.
    pub(crate) measuring_mode: u32,
}

/// DirectWrite `DWRITE_TEXT_METRICS` C ABI layout returned by `IDWriteTextLayout::GetMetrics`.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct DWriteTextMetrics {
    /// Leftmost ink origin relative to layout box.
    pub(crate) left: f32,
    /// Topmost ink origin relative to layout box.
    pub(crate) top: f32,
    /// Formatted text width excluding trailing whitespace.
    pub(crate) width: f32,
    /// Formatted text width including trailing whitespace.
    pub(crate) width_including_trailing_whitespace: f32,
    /// Formatted total text height.
    pub(crate) height: f32,
    /// Initial layout width constraint.
    pub(crate) layout_width: f32,
    /// Initial layout height constraint.
    pub(crate) layout_height: f32,
    /// Maximum BiDi reordering depth.
    pub(crate) max_bidi_reordering_depth: u32,
    /// Total formatted line count.
    pub(crate) line_count: u32,
}

/// DirectWrite `DWRITE_CLUSTER_METRICS` C ABI layout returned by `IDWriteTextLayout::GetClusterMetrics`.
#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct DWriteClusterMetrics {
    /// Total horizontal advance width of this cluster in DIPs.
    pub(crate) width: f32,
    /// Number of UTF-16 code units belonging to this cluster.
    pub(crate) length: u16,
    /// Packed DirectWrite cluster bitflags.
    pub(crate) flags: u16,
}

/// Single rasterized DirectWrite glyph layer captured by the stack `IDWriteTextRenderer`.
#[cfg(target_os = "windows")]
pub(crate) struct DWriteLayerBitmap {
    /// Pixel bounding rectangle in layout coordinates.
    pub(crate) bounds: WinRect,
    /// 8-bit antialiased alpha mask aligned to `(bounds.right - bounds.left) * (bounds.bottom - bounds.top)`.
    pub(crate) alpha: Vec<u8>,
    /// Straight RGBA8 tint color for this layer (`[255, 255, 255, 255]` for monochrome text).
    pub(crate) color_rgba: [u8; 4],
}

/// Mutable capture buffer referenced by the stack-allocated `IDWriteTextRenderer` COM object.
#[cfg(target_os = "windows")]
pub(crate) struct DWriteRendererState {
    /// Borrowed `IDWriteFactory` pointer.
    pub(crate) factory: *mut c_void,
    /// Optional borrowed `IDWriteFactory2` pointer for grayscale analysis and `COLRv0/CPAL` fallback translation.
    pub(crate) factory2: *mut c_void,
    /// Optional borrowed `IDWriteFactory4` pointer for `COLR` color glyph layer translation.
    pub(crate) factory4: *mut c_void,
    /// First captured DirectWrite line baseline Y coordinate in layout coordinates.
    pub(crate) baseline_origin_y: Option<f32>,
    /// Whether any glyph run produced color layers via `TranslateColorGlyphRun`.
    pub(crate) has_color: bool,
    /// Captured alpha masks and palette colors in back-to-front draw order.
    pub(crate) layers: Vec<DWriteLayerBitmap>,
}

/// COM vtable layout implementing `IDWriteTextRenderer` (`IUnknown` + `IDWritePixelSnapping` + `IDWriteTextRenderer`).
#[cfg(target_os = "windows")]
#[repr(C)]
pub(crate) struct DWriteTextRendererVtbl {
    /// `IUnknown::QueryInterface`.
    pub(crate) query_interface: WinComQueryInterfaceFn,
    /// `IUnknown::AddRef`.
    pub(crate) add_ref: WinComAddRefMethodFn,
    /// `IUnknown::Release`.
    pub(crate) release: WinComReleaseMethodFn,
    /// `IDWritePixelSnapping::IsPixelSnappingDisabled`.
    pub(crate) is_pixel_snapping_disabled: WinDWriteRendererSnapFn,
    /// `IDWritePixelSnapping::GetCurrentTransform`.
    pub(crate) get_current_transform: WinDWriteRendererTransformFn,
    /// `IDWritePixelSnapping::GetPixelsPerDip`.
    pub(crate) get_pixels_per_dip: WinDWriteRendererPpdFn,
    /// `IDWriteTextRenderer::DrawGlyphRun`.
    pub(crate) draw_glyph_run: WinDWriteRendererDrawGlyphRunFn,
    /// `IDWriteTextRenderer::DrawUnderline`.
    pub(crate) draw_underline: WinDWriteRendererDrawLineFn,
    /// `IDWriteTextRenderer::DrawStrikethrough`.
    pub(crate) draw_strikethrough: WinDWriteRendererDrawLineFn,
    /// `IDWriteTextRenderer::DrawInlineObject`.
    pub(crate) draw_inline_object: WinDWriteRendererDrawInlineFn,
}

/// Stack-allocated COM object implementing `IDWriteTextRenderer` without heap allocation.
#[cfg(target_os = "windows")]
#[repr(C)]
pub(crate) struct DWriteTextRendererObj {
    /// Pointer to the `IDWriteTextRenderer` COM vtable.
    pub(crate) vtbl: *const DWriteTextRendererVtbl,
    /// Pointer to caller-owned stack `DWriteRendererState`.
    pub(crate) state: *mut DWriteRendererState,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct WinFixed {
    pub(crate) fract: u16,
    pub(crate) value: i16,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct WinMat2 {
    pub(crate) em11: WinFixed,
    pub(crate) em12: WinFixed,
    pub(crate) em21: WinFixed,
    pub(crate) em22: WinFixed,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct WinGlyphMetrics {
    pub(crate) black_box_x: u32,
    pub(crate) black_box_y: u32,
    pub(crate) glyph_origin_x: i32,
    pub(crate) glyph_origin_y: i32,
    pub(crate) cell_inc_x: i16,
    pub(crate) cell_inc_y: i16,
}

#[cfg(target_os = "windows")]
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct WinTextMetricW {
    pub(crate) tm_height: i32,
    pub(crate) tm_ascent: i32,
    pub(crate) tm_descent: i32,
    pub(crate) tm_internal_leading: i32,
    pub(crate) tm_external_leading: i32,
    pub(crate) tm_ave_char_width: i32,
    pub(crate) tm_max_char_width: i32,
    pub(crate) tm_weight: i32,
    pub(crate) tm_overhang: i32,
    pub(crate) tm_digitized_aspect_x: i32,
    pub(crate) tm_digitized_aspect_y: i32,
    pub(crate) tm_first_char: u16,
    pub(crate) tm_last_char: u16,
    pub(crate) tm_default_char: u16,
    pub(crate) tm_break_char: u16,
    pub(crate) tm_italic: u8,
    pub(crate) tm_underlined: u8,
    pub(crate) tm_struck_out: u8,
    pub(crate) tm_pitch_and_family: u8,
    pub(crate) tm_char_set: u8,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtBitmap {
    pub(crate) rows: u32,
    pub(crate) width: u32,
    pub(crate) pitch: i32,
    pub(crate) buffer: *const u8,
    pub(crate) num_grays: u16,
    pub(crate) pixel_mode: u8,
    pub(crate) palette_mode: u8,
    pub(crate) palette: *mut c_void,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtVector {
    pub(crate) x: isize,
    pub(crate) y: isize,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtGeneric {
    pub(crate) data: *mut c_void,
    pub(crate) finalizer: *mut c_void,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtBBox {
    pub(crate) x_min: isize,
    pub(crate) y_min: isize,
    pub(crate) x_max: isize,
    pub(crate) y_max: isize,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtGlyphMetrics {
    pub(crate) width: isize,
    pub(crate) height: isize,
    pub(crate) hori_bearing_x: isize,
    pub(crate) hori_bearing_y: isize,
    pub(crate) hori_advance: isize,
    pub(crate) vert_bearing_x: isize,
    pub(crate) vert_bearing_y: isize,
    pub(crate) vert_advance: isize,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtSizeMetrics {
    pub(crate) x_ppem: u16,
    pub(crate) y_ppem: u16,
    pub(crate) x_scale: isize,
    pub(crate) y_scale: isize,
    pub(crate) ascender: isize,
    pub(crate) descender: isize,
    pub(crate) height: isize,
    pub(crate) max_advance: isize,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtSizeRec {
    pub(crate) face: *mut c_void,
    pub(crate) generic: FtGeneric,
    pub(crate) metrics: FtSizeMetrics,
    pub(crate) internal: *mut c_void,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtGlyphSlotRec {
    pub(crate) library: *mut c_void,
    pub(crate) face: *mut c_void,
    pub(crate) next: *mut c_void,
    pub(crate) glyph_index: u32,
    pub(crate) generic: FtGeneric,
    pub(crate) metrics: FtGlyphMetrics,
    pub(crate) linear_hori_advance: isize,
    pub(crate) linear_vert_advance: isize,
    pub(crate) advance: FtVector,
    pub(crate) format: u32,
    pub(crate) bitmap: FtBitmap,
    pub(crate) bitmap_left: i32,
    pub(crate) bitmap_top: i32,
}

#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtFaceRec {
    pub(crate) num_faces: isize,
    pub(crate) face_index: isize,
    pub(crate) face_flags: isize,
    pub(crate) style_flags: isize,
    pub(crate) num_glyphs: isize,
    pub(crate) family_name: *const c_char,
    pub(crate) style_name: *const c_char,
    pub(crate) num_fixed_sizes: i32,
    pub(crate) available_sizes: *mut c_void,
    pub(crate) num_charmaps: i32,
    pub(crate) charmaps: *mut c_void,
    pub(crate) generic: FtGeneric,
    pub(crate) bbox: FtBBox,
    pub(crate) units_per_em: u16,
    pub(crate) ascender: i16,
    pub(crate) descender: i16,
    pub(crate) height: i16,
    pub(crate) max_advance_width: i16,
    pub(crate) max_advance_height: i16,
    pub(crate) underline_position: i16,
    pub(crate) underline_thickness: i16,
    pub(crate) glyph: *const FtGlyphSlotRec,
    pub(crate) size: *const FtSizeRec,
}

/// Process-wide single persistent `OnceLock` FreeType 2 library symbol table eliminating double-`dlopen`.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[derive(Clone, Copy)]
pub(crate) struct FreeTypeLib {
    /// Non-zero `dlopen` handle address retained for process lifetime.
    pub(crate) handle_addr: usize,
    /// Resolved `FT_Init_FreeType` function pointer.
    pub(crate) init: FtInitFreeTypeFn,
    /// Resolved `FT_Done_FreeType` function pointer.
    pub(crate) done: FtDoneFreeTypeFn,
    /// Resolved `FT_New_Face` function pointer.
    pub(crate) new_face: FtNewFaceFn,
    /// Optional resolved `FT_Done_Face` function pointer for clean face release on `Drop`.
    pub(crate) done_face: Option<FtDoneFaceFn>,
    /// Resolved `FT_Set_Pixel_Sizes` function pointer.
    pub(crate) set_pixel_sizes: FtSetPixelSizesFn,
    /// Optional resolved `FT_Set_Char_Size` function pointer for exact sub-pixel fractional font sizing.
    pub(crate) set_char_size: Option<FtSetCharSizeFn>,
    /// Optional resolved `FT_Select_Size` function pointer for fixed-strike CBDT/CBLC color emoji fonts.
    pub(crate) select_size: Option<FtSelectSizeFn>,
    /// Resolved `FT_Get_Char_Index` function pointer.
    pub(crate) get_char_index: FtGetCharIndexFn,
    /// Resolved `FT_Load_Glyph` function pointer.
    pub(crate) load_glyph: FtLoadGlyphFn,
    /// Optional resolved `FT_Set_Transform` function pointer for synthetic oblique italic fallback.
    pub(crate) set_transform: Option<FtSetTransformFn>,
}

/// FreeType `FT_Matrix` 2x2 16.16 fixed-point transformation matrix passed to `FT_Set_Transform`.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct FtMatrix {
    /// Horizontal X scale component in 16.16 fixed-point.
    pub(crate) xx: isize,
    /// Horizontal oblique shear component in 16.16 fixed-point.
    pub(crate) xy: isize,
    /// Vertical shear component in 16.16 fixed-point.
    pub(crate) yx: isize,
    /// Vertical Y scale component in 16.16 fixed-point.
    pub(crate) yy: isize,
}

/// Process-wide single persistent Android NDK `libandroid.so` `AFontMatcher` symbol table (API 29+).
#[cfg(target_os = "android")]
#[derive(Clone, Copy)]
pub(crate) struct AndroidFontMatcherLib {
    /// Non-zero `dlopen` handle address for `libandroid.so`.
    pub(crate) handle_addr: usize,
    /// Resolved `AFontMatcher_create` function pointer.
    pub(crate) create: AFontMatcherCreateFn,
    /// Resolved `AFontMatcher_destroy` function pointer.
    pub(crate) destroy: AFontMatcherDestroyFn,
    /// Resolved `AFontMatcher_setStyle` function pointer.
    pub(crate) set_style: AFontMatcherSetStyleFn,
    /// Resolved `AFontMatcher_match` function pointer.
    pub(crate) match_font: AFontMatcherMatchFn,
    /// Resolved `AFont_getFontFilePath` function pointer.
    pub(crate) font_file_path: AFontGetFilePathFn,
    /// Resolved `AFont_getCollectionIndex` function pointer.
    pub(crate) collection_index: AFontGetCollectionIndexFn,
    /// Resolved `AFont_close` function pointer.
    pub(crate) font_close: AFontCloseFn,
}

/// Cached Android NDK `AFontMatcher`-resolved FreeType fallback face slot keyed by `(path_hash, collection_index)`.
#[cfg(target_os = "android")]
#[derive(Clone, Copy)]
pub(crate) struct FtAndroidFallbackFace {
    /// 64-bit FNV-1a hash of the matched font file path (`0` when empty).
    pub(crate) path_hash: u64,
    /// TTC collection face index returned by `AFont_getCollectionIndex`.
    pub(crate) collection_index: u32,
    /// Second-chance Clock-LRU reference bit.
    pub(crate) referenced: bool,
    /// Opened FreeType face and last applied pixel size.
    pub(crate) slot: FtLazyFace,
}

/// Lazily loaded FreeType face slot tracking probe state and most recently applied pixel size.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[derive(Clone, Copy)]
pub(crate) struct FtLazyFace {
    /// Whether candidate font path probing has already been attempted for this slot.
    pub(crate) probed: bool,
    /// Opened FreeType face pointer, or null when unprobed or unavailable.
    pub(crate) face: *mut FtFaceRec,
    /// Most recently applied quantized pixel size in tenths (`px * 10`) on `face` to skip redundant FreeType size updates.
    pub(crate) last_size_tenths: u32,
    /// Lazily created HarfBuzz `hb_font_t` bound to `face`, always destroyed before `FT_Done_Face`.
    #[cfg(target_os = "linux")]
    pub(crate) hb_font: *mut c_void,
}

/// HarfBuzz `hb_glyph_info_t` C ABI layout returned by `hb_buffer_get_glyph_infos`.
#[cfg(target_os = "linux")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct HbGlyphInfo {
    /// Shaped glyph index inside the active font face.
    pub(crate) codepoint: u32,
    /// Internal HarfBuzz feature mask.
    pub(crate) mask: u32,
    /// UTF-8 byte cluster offset inside the shaped input string.
    pub(crate) cluster: u32,
    /// Private HarfBuzz storage word 1.
    pub(crate) var1: u32,
    /// Private HarfBuzz storage word 2.
    pub(crate) var2: u32,
}

/// HarfBuzz `hb_glyph_position_t` C ABI layout returned by `hb_buffer_get_glyph_positions`.
#[cfg(target_os = "linux")]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct HbGlyphPosition {
    /// Horizontal advance in 26.6 fixed-point pixels.
    pub(crate) x_advance: i32,
    /// Vertical advance in 26.6 fixed-point pixels.
    pub(crate) y_advance: i32,
    /// Horizontal offset relative to the current pen position in 26.6 fixed-point pixels.
    pub(crate) x_offset: i32,
    /// Vertical offset relative to the current pen position in 26.6 fixed-point pixels (Y-up).
    pub(crate) y_offset: i32,
    /// Private HarfBuzz storage word.
    pub(crate) var: u32,
}

/// Process-wide persistent `OnceLock` Fontconfig symbol table resolved dynamically via `dlopen`.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
#[derive(Clone, Copy)]
pub(crate) struct FontconfigLib {
    /// Resolved `FcInitLoadConfigAndFonts` function pointer.
    pub(crate) init_load: FcInitLoadConfigAndFontsFn,
    /// Resolved `FcConfigDestroy` function pointer.
    pub(crate) config_destroy: FcConfigDestroyFn,
    /// Resolved `FcPatternCreate` function pointer.
    pub(crate) pattern_create: FcPatternCreateFn,
    /// Resolved `FcPatternDestroy` function pointer.
    pub(crate) pattern_destroy: FcPatternDestroyFn,
    /// Resolved `FcPatternAddString` function pointer.
    pub(crate) pattern_add_string: FcPatternAddStringFn,
    /// Resolved `FcPatternAddInteger` function pointer.
    pub(crate) pattern_add_integer: FcPatternAddIntegerFn,
    /// Resolved `FcPatternAddBool` function pointer.
    pub(crate) pattern_add_bool: FcPatternAddBoolFn,
    /// Resolved `FcPatternAddCharSet` function pointer.
    pub(crate) pattern_add_charset: FcPatternAddCharSetFn,
    /// Resolved `FcPatternGetString` function pointer.
    pub(crate) pattern_get_string: FcPatternGetStringFn,
    /// Resolved `FcPatternGetInteger` function pointer.
    pub(crate) pattern_get_integer: FcPatternGetIntegerFn,
    /// Resolved `FcPatternGetBool` function pointer.
    pub(crate) pattern_get_bool: FcPatternGetBoolFn,
    /// Resolved `FcCharSetCreate` function pointer.
    pub(crate) charset_create: FcCharSetCreateFn,
    /// Resolved `FcCharSetDestroy` function pointer.
    pub(crate) charset_destroy: FcCharSetDestroyFn,
    /// Resolved `FcCharSetAddChar` function pointer.
    pub(crate) charset_add_char: FcCharSetAddCharFn,
    /// Resolved `FcConfigSubstitute` function pointer.
    pub(crate) config_substitute: FcConfigSubstituteFn,
    /// Resolved `FcDefaultSubstitute` function pointer.
    pub(crate) default_substitute: FcDefaultSubstituteFn,
    /// Resolved `FcFontMatch` function pointer.
    pub(crate) font_match: FcFontMatchFn,
}

/// Process-wide persistent `OnceLock` HarfBuzz symbol table resolved dynamically via `dlopen`.
#[cfg(target_os = "linux")]
#[derive(Clone, Copy)]
pub(crate) struct HarfBuzzLib {
    /// Resolved `hb_ft_font_create_referenced` function pointer.
    pub(crate) ft_font_create_ref: HbFtFontCreateRefFn,
    /// Resolved `hb_ft_font_changed` function pointer.
    pub(crate) ft_font_changed: HbFtFontChangedFn,
    /// Resolved `hb_font_destroy` function pointer.
    pub(crate) font_destroy: HbFontDestroyFn,
    /// Resolved `hb_buffer_create` function pointer.
    pub(crate) buffer_create: HbBufferCreateFn,
    /// Resolved `hb_buffer_destroy` function pointer.
    pub(crate) buffer_destroy: HbBufferDestroyFn,
    /// Resolved `hb_buffer_add_utf8` function pointer.
    pub(crate) buffer_add_utf8: HbBufferAddUtf8Fn,
    /// Resolved `hb_buffer_guess_segment_properties` function pointer.
    pub(crate) buffer_guess_props: HbBufferGuessPropsFn,
    /// Resolved `hb_shape` function pointer.
    pub(crate) shape: HbShapeFn,
    /// Resolved `hb_buffer_get_glyph_infos` function pointer.
    pub(crate) buffer_get_infos: HbBufferGetInfosFn,
    /// Resolved `hb_buffer_get_glyph_positions` function pointer.
    pub(crate) buffer_get_pos: HbBufferGetPosFn,
}

/// Cached desktop Linux Fontconfig-resolved FreeType fallback face slot keyed by `(path_hash, collection_index)`.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
#[derive(Clone, Copy)]
pub(crate) struct FtLinuxFallbackFace {
    /// 64-bit FNV-1a hash of the matched font file path (`0` when empty).
    pub(crate) path_hash: u64,
    /// Font collection face index returned by `FcPatternGetInteger(FC_INDEX)`.
    pub(crate) collection_index: i32,
    /// Second-chance Clock-LRU reference bit.
    pub(crate) referenced: bool,
    /// Opened FreeType face, last applied pixel size, and optional cached HarfBuzz font.
    pub(crate) slot: FtLazyFace,
}

/// Per-thread FreeType 2 runtime borrowing the persistent `OnceLock` library and lazily opening faces on demand.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) struct FreeTypeRuntime {
    /// Initialized `FT_Library` handle retained for on-demand `FT_New_Face` calls.
    pub(crate) library: *mut c_void,
    /// Resolved `FT_Done_FreeType` function pointer invoked on `Drop`.
    pub(crate) done: FtDoneFreeTypeFn,
    /// Resolved `FT_New_Face` function pointer for lazy style and CJK fallback face opening.
    pub(crate) new_face: FtNewFaceFn,
    /// Optional resolved `FT_Done_Face` function pointer invoked on eviction and `Drop`.
    pub(crate) done_face: Option<FtDoneFaceFn>,
    /// Lazily opened primary regular UI sans face (bound on first glyph miss, never on startup).
    pub(crate) regular: FtLazyFace,
    /// Lazily opened bold sans face (opened only on first bold glyph).
    pub(crate) bold: FtLazyFace,
    /// Lazily opened italic sans face (opened only on first italic glyph).
    pub(crate) italic: FtLazyFace,
    /// Lazily opened bold-italic sans face (opened only on first bold-italic glyph).
    pub(crate) bold_italic: FtLazyFace,
    /// Lazily opened monospace face (opened only on first monospace glyph).
    pub(crate) mono: FtLazyFace,
    /// Lazily opened bold monospace face (opened only on first bold monospace glyph).
    pub(crate) mono_bold: FtLazyFace,
    /// Lazily opened serif face (opened only on first serif glyph).
    pub(crate) serif: FtLazyFace,
    /// Lazily opened bold serif face (opened only on first bold serif glyph).
    pub(crate) serif_bold: FtLazyFace,
    /// Lazily opened CJK / Unicode fallback face (opened only when primary face misses a codepoint).
    pub(crate) cjk: FtLazyFace,
    /// Lazily opened color emoji fallback face (opened only for color emoji pictographs).
    pub(crate) emoji: FtLazyFace,
    /// Resolved `FT_Set_Pixel_Sizes` function pointer.
    pub(crate) set_pixel_sizes: FtSetPixelSizesFn,
    /// Optional resolved `FT_Set_Char_Size` function pointer for exact sub-pixel fractional font sizing.
    pub(crate) set_char_size: Option<FtSetCharSizeFn>,
    /// Optional resolved `FT_Select_Size` function pointer for fixed-strike CBDT/CBLC color emoji fonts.
    pub(crate) select_size: Option<FtSelectSizeFn>,
    /// Resolved `FT_Get_Char_Index` function pointer.
    pub(crate) get_char_index: FtGetCharIndexFn,
    /// Resolved `FT_Load_Glyph` function pointer.
    pub(crate) load_glyph: FtLoadGlyphFn,
    /// Optional resolved `FT_Set_Transform` function pointer for synthetic oblique italic fallback.
    pub(crate) set_transform: Option<FtSetTransformFn>,
    /// Lazily created Android NDK `AFontMatcher` handle (null on API < 29).
    #[cfg(target_os = "android")]
    pub(crate) matcher: *mut c_void,
    /// Bounded Clock-LRU table of Android `AFontMatcher`-resolved fallback FreeType faces.
    #[cfg(target_os = "android")]
    pub(crate) android_fallbacks: [FtAndroidFallbackFace; ANDROID_FALLBACK_CACHE_SLOTS],
    /// Clock eviction cursor for `android_fallbacks`.
    #[cfg(target_os = "android")]
    pub(crate) android_fallback_hand: usize,
    /// Whether Fontconfig configuration initialization has already been attempted for this thread.
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    pub(crate) fc_probed: bool,
    /// Lazily initialized Fontconfig `FcConfig` handle released via `FcConfigDestroy` on `Drop`.
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    pub(crate) fc_config: *mut c_void,
    /// Bounded 16-slot Clock-LRU table of Fontconfig-resolved fallback FreeType faces.
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    pub(crate) linux_fallbacks: [FtLinuxFallbackFace; LINUX_FALLBACK_CACHE_SLOTS],
    /// Clock eviction cursor for `linux_fallbacks`.
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    pub(crate) linux_fallback_hand: usize,
}

/// Thread-local reusable offscreen `<canvas>` surfaces and pre-cached CSS font strings for zero-churn Web glyph rasterization.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) struct WebFontScratch {
    /// Persistent CPU-backed (`willReadFrequently: true`) strip `<canvas>` for `<= 1` readback/frame software fallback.
    pub(crate) readback_canvas: Option<HtmlCanvasElement>,
    /// Cached 2D context bound to `readback_canvas`.
    pub(crate) readback_ctx2d: Option<CanvasRenderingContext2d>,
    /// Current allocated pixel width of `readback_canvas`.
    pub(crate) readback_width: u32,
    /// Current allocated pixel height of `readback_canvas`.
    pub(crate) readback_height: u32,
    /// Most recently applied packed `style_sig` on `readback_ctx2d` (`u32::MAX` when unset).
    pub(crate) readback_last_sig: u32,
    /// Persistent GPU-resident strip `<canvas>` for zero-readback WebGL2 `texSubImage2D` / WebGPU `copyExternalImageToTexture`.
    pub(crate) gpu_canvas: Option<HtmlCanvasElement>,
    /// Cached 2D context bound to `gpu_canvas`.
    pub(crate) gpu_ctx2d: Option<CanvasRenderingContext2d>,
    /// Current allocated pixel width of `gpu_canvas`.
    pub(crate) gpu_width: u32,
    /// Current allocated pixel height of `gpu_canvas`.
    pub(crate) gpu_height: u32,
    /// Most recently applied packed `style_sig` on `gpu_ctx2d` (`u32::MAX` when unset).
    pub(crate) gpu_last_sig: u32,
    /// Pre-cached CSS `font` strings keyed by `style_sig`, eliminating per-glyph `format!` allocations.
    pub(crate) css_cache: WebCssFontCache,
    /// Cumulative `getImageData` readbacks executed on the software fallback path.
    pub(crate) total_readbacks: u64,
    /// Cumulative zero-readback GPU strip batches prepared for WebGL2/WebGPU upload.
    pub(crate) total_gpu_strip_batches: u64,
}

/// One cached style face slot inside the thread-local native glyph advance cache.
pub(crate) struct NativeAdvanceFaceSlot {
    /// Packed `(size_tenths | bold<<16 | monospace<<17 | italic<<18)` signature (`0` when vacant).
    pub(crate) style_sig: u32,
    /// Active DPI scale factor bits (`f32::to_bits`) for which `ascii_adv` and `non_ascii` were measured.
    pub(crate) scale_bits: u32,
    /// Second-chance Clock-LRU reference bit stamped on every lookup hit.
    pub(crate) referenced: bool,
    /// Whether printable ASCII advances (`0x20..=0x7E`) have been populated into `ascii_adv`.
    pub(crate) ascii_ready: bool,
    /// Exact logical advances in pixels (without `letter_spacing`) for ASCII bytes `0..128` (`< 0.0` when unmeasured).
    pub(crate) ascii_adv: [f32; 128],
    /// Direct-mapped 256-entry cache of `(codepoint, logical_advance_px)` for non-ASCII scalars (`codepoint == 0` when vacant).
    pub(crate) non_ascii: [(u32, f32); NATIVE_NON_ASCII_CACHE_CAP],
}

/// One cached multi-codepoint grapheme cluster logical advance entry.
pub(crate) struct NativeClusterAdvanceEntry {
    /// Packed `(style_sig, scale_bits)` key matching the owning face slot.
    pub(crate) face_key: u64,
    /// Cluster UTF-8 string.
    pub(crate) cluster: String,
    /// Exact logical advance in pixels (without `letter_spacing`).
    pub(crate) logical_adv: f32,
}

/// Thread-local O(1) cache of exact native OS glyph advances shared by layout, wrapping, and rendering.
pub(crate) struct NativeAdvanceCache {
    /// Number of initialized face slots (`0..=NATIVE_ADVANCE_CACHE_SLOTS`).
    pub(crate) count: usize,
    /// Clock eviction cursor cycling through `slots`.
    pub(crate) clock_hand: usize,
    /// Last hit slot index for O(1) repeat-style fast path.
    pub(crate) last_slot: usize,
    /// Fixed table of cached face advance tables.
    pub(crate) slots: Vec<NativeAdvanceFaceSlot>,
    /// Lazily initialized 256-slot direct-mapped O(1) table of multi-codepoint cluster advances (ZWJ emoji, flags, combining sequences).
    pub(crate) clusters: Vec<Option<NativeClusterAdvanceEntry>>,
}

/// Unwind-safe RAII guard restoring the previous thread-local text metrics mode and DPI scale on drop.
pub(crate) struct NativeTextMetricsGuard {
    /// Previous thread-local mode override (`TEXT_METRICS_MODE_*`).
    pub(crate) prev_mode: u8,
    /// Previous thread-local scale bits (`0` when inheriting global scale).
    pub(crate) prev_scale_bits: u32,
}
