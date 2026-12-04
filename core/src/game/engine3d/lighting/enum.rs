/// Emitter aperture geometry for a physically based Blender `AreaLight3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum AreaLightShape3D {
    /// Rectangular emitter quad (`width x height`).
    #[default]
    Rectangle,
    /// Circular/elliptical disk emitter (`width` x `height` diameter).
    Disk,
}
