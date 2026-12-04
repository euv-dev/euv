use super::*;

/// Execution model driving asynchronous asset I/O and decoding inside `AssetStreamCoordinator`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum StreamExecutionMode {
    /// Dedicated background worker thread pool decoupled from the frame render thread.
    #[default]
    AsyncWorkers = 0,
    /// Single-threaded cooperative chunked time-slicing strictly capped at `max_decode_us` per frame.
    CooperativeTimeSliced = 1,
}

/// Typed decoded payload produced by native worker threads or the cooperative time-sliced decoder.
#[derive(Clone, Debug)]
pub(crate) enum DecodedAssetPayload {
    /// Decoded progressive texture mip payload ready for residency admission and GPU upload.
    Texture {
        /// Full-resolution or decoded mip width in texels.
        width: u32,
        /// Full-resolution or decoded mip height in texels.
        height: u32,
        /// Total mipmap levels allocated for this texture.
        total_mip_levels: u8,
        /// True when texels are sRGB-encoded.
        is_srgb: bool,
        /// Target progressive residency tier for this decode.
        tier: TextureResidencyTier,
        /// Estimated VRAM footprint at `MipTail`.
        mip_tail_bytes: usize,
        /// Estimated VRAM footprint at `MidMip`.
        mid_mip_bytes: usize,
        /// Estimated VRAM footprint at `FullRes`.
        full_res_bytes: usize,
        /// Decoded RGBA8 pixel bytes.
        rgba8: Vec<u8>,
    },
    /// Decoded `.euv3d` mesh or geometry buffer payload.
    Mesh {
        /// Estimated GPU vertex/index VRAM footprint in bytes.
        vram_bytes: usize,
        /// Decoded or verified mesh payload bytes retained in RAM cache.
        raw_bytes: Vec<u8>,
    },
    /// Decoded non-texture, non-mesh asset payload (`Audio`, `Font`, `ShaderCache`, `RawBytes`).
    Raw {
        /// Residency pool asset category.
        kind: ResidencyAssetKind,
        /// Decoded asset bytes.
        bytes: Vec<u8>,
    },
}
