use super::*;

/// Cache key uniquely identifying a rasterized glyph bitmap.
#[derive(Clone, Copy, Debug, Default, Eq, Getter, New)]
pub struct GlyphKey {
    /// Unicode scalar value of the character.
    #[get(type(copy))]
    pub(crate) codepoint: char,
    /// Quantized pixel height in tenths of a pixel.
    #[get(type(copy))]
    pub(crate) size_tenths: u16,
    /// Whether bold stroke thickening is active.
    #[get(type(copy))]
    pub(crate) bold: bool,
    /// Typographic font family (`Sans`, `Serif`, or `Monospace`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) family: FontFamily,
    /// Whether an italic typeface is requested.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) italic: bool,
}

/// Rasterized alpha-coverage glyph bitmap ready for software blitting or GPU atlas upload.
#[derive(Clone, Debug, Default, Eq, Getter, New, PartialEq)]
pub struct RasterizedGlyph {
    /// Bitmap width in physical pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Bitmap height in physical pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Rounded integer horizontal advance in physical pixels.
    #[get(type(copy))]
    pub(crate) advance: u32,
    /// Alpha coverage values in row-major order (`0..=255`).
    pub(crate) coverage: Vec<u8>,
    /// Exact fractional horizontal advance encoded in Q28.4 fixed-point physical pixels (`0` falls back to `advance * 16`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) advance_q4: u32,
    /// Signed horizontal left-side bearing offset in physical pixels applied before blitting this bitmap.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) bearing_x: i16,
    /// Distance in physical pixels from the top of the bitmap to the typographic baseline (`0` triggers legacy vertical centering fallback when unset).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) baseline_y: u16,
}

/// Resolution-independent Euclidean signed-distance field for crisp gigantic-scale glyph reconstruction (`> 512px`).
#[derive(Clone, Debug, Default, Getter, New, PartialEq)]
pub struct SdfGlyphField {
    /// Field width in canonical texels (including SDF spread padding).
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Field height in canonical texels (including SDF spread padding).
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Canonical glyph raster size in pixels from which the SDF was extracted.
    #[get(type(copy))]
    pub(crate) canonical_size_px: f32,
    /// Signed-distance spread radius in canonical pixels.
    #[get(type(copy))]
    pub(crate) spread_px: f32,
    /// Horizontal advance ratio (`canonical_advance / canonical_size_px`).
    #[get(type(copy))]
    pub(crate) advance_ratio: f32,
    /// Signed Euclidean distances in canonical pixel units (negative inside glyph, positive outside).
    pub(crate) distances: Vec<f32>,
    /// Canonical typographic baseline position as a fraction of SDF bitmap height (`0.0` defaults to `CANONICAL_ASCENT_RATIO`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) baseline_ratio: f32,
}
