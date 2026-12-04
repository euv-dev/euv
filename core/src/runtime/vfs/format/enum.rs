/// Typed asset payload category stored inside an `.euvpak` virtual filesystem archive.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum EuvPakEntryKind {
    /// Generic binary blob or metadata payload.
    #[default]
    RawBytes = 0,
    /// Baked `.euv3d` 3D mesh/scene package.
    MeshEuv3d = 1,
    /// Full-resolution or high-mip texture payload.
    TextureMip = 2,
    /// Contiguous low-resolution `16x16`/`32x32` texture mip-tail superblock entry.
    TextureMipTail = 3,
    /// Audio waveform or compressed sound bank.
    Audio = 4,
    /// Font binary payload.
    Font = 5,
    /// Precompiled shader binary or pipeline cache payload.
    ShaderCache = 6,
}
