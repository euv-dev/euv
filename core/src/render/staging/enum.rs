/// Resource category queued through the frame-budgeted `GpuUploadBelt`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum GpuUploadKind {
    /// Quantized vertex or triangle index geometry buffer upload.
    #[default]
    MeshGeometry = 0,
    /// Progressive texture mipmap level upload.
    TextureMip = 1,
    /// Contiguous skeletal bone matrix palette upload.
    BonePalette = 2,
    /// Principled BSDF std140 material table upload.
    MaterialTable = 3,
    /// Morph target vertex delta upload.
    MorphDeltas = 4,
}
