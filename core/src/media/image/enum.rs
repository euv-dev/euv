/// Decoded container format produced by pure-Rust image codecs.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum DecodedImageFormat {
    /// Portable Network Graphics (`.png`).
    #[default]
    Png,
    /// Joint Photographic Experts Group (`.jpg` / `.jpeg`).
    Jpeg,
    /// Windows Bitmap (`.bmp`).
    Bmp,
    /// Radiance RGBE high dynamic range image (`.hdr`).
    RadianceHdr,
    /// OpenEXR high dynamic range image (`.exr`).
    OpenExr,
    /// Google WebP lossless/extended raster image (`.webp`).
    WebP,
}
