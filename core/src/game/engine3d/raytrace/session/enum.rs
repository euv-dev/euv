/// Display tone-mapping view transform converting linear HDR radiance to sRGB RGBA8.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum RtTonemapMode {
    /// Blender 4.x/5.x AgX filmic view transform with wide-gamut highlight desaturation.
    #[default]
    Agx,
    /// Narkowicz ACES Filmic tone-mapping curve.
    Aces,
    /// Direct `[0.0, 1.0]` linear clamp followed by IEC 61966-2-1 sRGB encoding.
    Linear,
}
