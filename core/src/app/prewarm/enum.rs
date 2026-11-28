/// Category of bounded speculative pre-warming work prepared ahead of route entry.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PrewarmWorkKind {
    /// Pre-shape critical headline and body text runs for the target route.
    #[default]
    TextShaping = 0,
    /// Pre-rasterize critical glyphs into the font atlas for the active DPR and AA mode.
    GlyphRaster = 1,
    /// Pre-decode hero images/thumbnails for the target route within bounded memory limits.
    ImageDecode = 2,
    /// Pre-warm graphics shader pipeline state objects for the target route.
    PipelineWarmup = 3,
}
