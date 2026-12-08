use super::*;

/// Unified 8-variant primitive kind encoded in `GpuPrimitiveInstance::kind_flags` bits `[0..4]`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PrimKind {
    /// Solid or bordered rounded rectangle with analytic per-corner SDF anti-aliasing.
    #[default]
    RoundedRect = 0,
    /// Two-stop linear gradient quad with arbitrary angle and rounded corner clip.
    LinearGradientRect = 1,
    /// Analytic Erf/Gaussian rounded-rect shadow SDF with interleaved gradient noise dither.
    Shadow = 2,
    /// Monochrome R8 coverage glyph atlas quad with premultiplied text tint.
    GlyphAlpha8 = 3,
    /// Full-color RGBA8 emoji or color-font glyph atlas quad.
    GlyphColorRgba8 = 4,
    /// Direct GPU image or sprite-sheet region texture quad with optional rounded corners.
    ImageTexture = 5,
    /// Analytic SDF anti-aliased vector shape (`Circle`, `Line`, or `Triangle`).
    VectorShape = 6,
    /// Shared-device external GPU surface (3D game render target or hardware video texture).
    ExternalGpuSurface = 7,
    /// Dual-Kawase GPU frosted-glass backdrop blur composite quad.
    BackdropBlur = 8,
}

/// Analytic vector shape sub-kind encoded in `GpuPrimitiveInstance::kind_flags` bits `[4..6]` for `PrimKind::VectorShape`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum VectorSubKind {
    /// Analytic SDF anti-aliased filled circle.
    #[default]
    Circle = 0,
    /// Analytic SDF anti-aliased capsule line segment.
    Line = 1,
    /// Analytic SDF anti-aliased filled triangle.
    Triangle = 2,
}

/// Primitive kind discriminant encoded inside each `GpuQuadInstance`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum GpuPrimitiveKind {
    /// Solid or bordered rounded rectangle.
    #[default]
    RoundedRect = 0,
    /// Two-stop linear gradient quad.
    Gradient = 1,
    /// Analytical SDF box shadow quad.
    Shadow = 2,
    /// Textured glyph atlas quad.
    Glyph = 3,
    /// Textured RGBA image or hybrid tile quad.
    TexturedQuad = 4,
    /// Filled SDF circle quad.
    Circle = 5,
    /// Anti-aliased line segment quad.
    Line = 6,
    /// Filled triangle primitive quad.
    Triangle = 7,
    /// Backdrop blur sampling region quad.
    BackdropBlur = 8,
    /// External GPU render-target surface (3D or fluid shader pass).
    ExternalSurface = 9,
}

/// Per-cluster GPU atlas placement resolved during `HardwareRenderer` `TextRun` expansion.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LineGlyphSlot {
    /// Whitespace advance with no quad emission.
    Space,
    /// Monochrome alpha8 glyph packed into `IncrementalGpuGlyphAtlas`.
    Alpha(GpuGlyphPlacement),
    /// Full-color RGBA8 emoji glyph packed into `IncrementalGpuImageAtlas`.
    ColorImage(GpuImagePlacement),
    /// Monochrome multi-codepoint cluster expanded to white+alpha RGBA8 in `IncrementalGpuImageAtlas`.
    TintedImage(GpuImagePlacement),
}
