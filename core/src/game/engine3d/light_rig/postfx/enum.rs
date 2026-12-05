/// Selectable HDR-to-display tone-mapping view transform used by `PostFxPipeline3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ToneMapOperator3D {
    /// Blender 4.0+/5.x AgX filmic view transform preserving highlight desaturation and hue stability.
    #[default]
    AgX,
    /// Narkowicz ACES Filmic curve with punchy contrast.
    AcesFilmic,
    /// Luminance-preserving extended Reinhard curve.
    Reinhard,
}
