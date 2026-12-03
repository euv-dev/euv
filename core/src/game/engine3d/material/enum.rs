/// Alpha compositing mode aligned 1:1 with glTF 2.0 and Blender Principled BSDF alpha settings.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum AlphaMode3D {
    /// Fully opaque surface ignoring alpha channel.
    #[default]
    Opaque,
    /// Binary alpha-test cutout discarding fragments with `alpha < alpha_cutoff`.
    Mask,
    /// Depth-sorted alpha-blended transparency.
    Blend,
}
