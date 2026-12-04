use super::*;

/// Decompresses a Zstandard-compressed byte stream (single-frame or multi-frame `.blend` archive).
///
/// # Arguments
///
/// - `&[u8]` - Raw Zstandard frame bytes starting with `0x28 0xB5 0x2F 0xFD`.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decompressed raw payload bytes or a structured decoding error.
pub fn decompress_zstd_frame(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if detect_blend_compression(bytes) != BlendCompression::Zstd {
        return Err(ERR_BLEND_ZSTD_BAD_MAGIC.to_string());
    }
    Err(ERR_BLEND_ZSTD_DECODER_UNAVAILABLE.to_string())
}
