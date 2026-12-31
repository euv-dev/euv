/// Built-in physical ray-tracing scenes supported by `EuvRaytraceViewport`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvRaytracePreset {
    /// Classic color-bleeding Cornell Box with soft area ceiling light and glossy/diffuse blocks.
    #[default]
    CornellBox,
    /// Refractive dielectric glass spheres, mirrors, and Beer-Lambert caustics gallery.
    GlassGallery,
    /// Sun-lit outdoor PBR stage with physical sky dome and reflective metallic spheres.
    LitOutdoor,
    /// Caller-defined procedural studio stage seeded by a custom numeric preset identifier.
    Custom(u16),
}
