use super::*;

/// Encodes normalized `[u0, v0, u1, v1]` coordinates inside an `(atlas_w, atlas_h)` texture into `[u16; 4]`.
///
/// # Arguments
///
/// - `u32` - Placement X origin in texels.
/// - `u32` - Placement Y origin in texels.
/// - `u32` - Placement width in texels.
/// - `u32` - Placement height in texels.
/// - `u32` - Backing atlas width in texels.
/// - `u32` - Backing atlas height in texels.
///
/// # Returns
///
/// - `[u16; 4]` - Quantized normalized UV rectangle `[u0, v0, u1, v1]` in `[0..=65535]`.
#[must_use]
pub(crate) fn encode_glyph_atlas_uv(
    pos_x: u32,
    pos_y: u32,
    width: u32,
    height: u32,
    atlas_w: u32,
    atlas_h: u32,
) -> [u16; 4] {
    let inv_w: f32 = 1.0 / (atlas_w.max(1) as f32);
    let inv_h: f32 = 1.0 / (atlas_h.max(1) as f32);
    let u0: u16 = ((pos_x as f32) * inv_w * 65535.0)
        .round()
        .clamp(0.0, 65535.0) as u16;
    let v0: u16 = ((pos_y as f32) * inv_h * 65535.0)
        .round()
        .clamp(0.0, 65535.0) as u16;
    let u1: u16 = (((pos_x.saturating_add(width)) as f32) * inv_w * 65535.0)
        .round()
        .clamp(0.0, 65535.0) as u16;
    let v1: u16 = (((pos_y.saturating_add(height)) as f32) * inv_h * 65535.0)
        .round()
        .clamp(0.0, 65535.0) as u16;
    [u0, v0, u1, v1]
}

/// Computes a deterministic 128-bit full-buffer content hash over an RGBA8 pixel slice and its dimensions using 8-byte chunks.
///
/// # Arguments
///
/// - `u32` - Source image width in pixels.
/// - `u32` - Source image height in pixels.
/// - `&[u8]` - Tightly packed RGBA8 pixel slice.
///
/// # Returns
///
/// - `(u64, u64)` - Pair of independent 64-bit hashes covering every byte of `pixels`.
#[must_use]
pub(crate) fn hash_rgba8_image_content_pair(width: u32, height: u32, pixels: &[u8]) -> (u64, u64) {
    let mut h0: u64 = 0xcbf2_9ce4_8422_2325_u64;
    let mut h1: u64 = 0x8422_2325_cbf2_9ce4_u64;
    let p0: u64 = 0x0000_0100_0000_01b3_u64;
    let p1: u64 = 0x9e37_79b9_7f4a_7c15_u64;
    let dim_word: u64 = (u64::from(width) << 32) | u64::from(height);
    let len_word: u64 = pixels.len() as u64;
    h0 = (h0 ^ dim_word).wrapping_mul(p0);
    h0 = (h0 ^ len_word).wrapping_mul(p0);
    h1 = (h1 ^ dim_word.rotate_left(19)).wrapping_mul(p1);
    h1 = (h1 ^ len_word.rotate_left(7)).wrapping_mul(p1);
    let (chunks, rem): (&[[u8; 8]], &[u8]) = pixels.as_chunks::<8>();
    for chunk in chunks.iter() {
        let word: u64 = u64::from_le_bytes(*chunk);
        h0 = (h0 ^ word).wrapping_mul(p0);
        h1 = (h1.rotate_left(11) ^ word).wrapping_mul(p1);
    }
    for &byte_val in rem.iter() {
        h0 = (h0 ^ u64::from(byte_val)).wrapping_mul(p0);
        h1 = (h1.rotate_left(5) ^ u64::from(byte_val)).wrapping_mul(p1);
    }
    (h0, h1)
}

/// Builds a collision-resistant 128-bit explicit atlas cache key for a rasterized color glyph or shaped grapheme cluster.
///
/// # Arguments
///
/// - `u32` - CPU `GlyphAtlas` arena slot index.
/// - `u32` - Packed style signature `(size_tenths, bold, monospace, italic)`.
/// - `bool` - `true` for color RGBA8 glyphs, `false` for alpha8 clusters expanded to white-RGB.
/// - `(u32, u32)` - Bitmap `(width, height)` in pixels.
/// - `&str` - Source grapheme cluster UTF-8 slice.
///
/// # Returns
///
/// - `(u64, u64)` - Explicit 128-bit key independent of transient staging buffer pointers.
#[must_use]
pub(crate) fn glyph_image_atlas_cache_key(
    slot: u32,
    style_sig: u32,
    is_color: bool,
    dims: (u32, u32),
    cluster: &str,
) -> (u64, u64) {
    let mut h0: u64 = 0xcbf2_9ce4_8422_2325_u64;
    let mut h1: u64 = 0x8422_2325_cbf2_9ce4_u64;
    let p0: u64 = 0x0000_0100_0000_01b3_u64;
    let p1: u64 = 0x9e37_79b9_7f4a_7c15_u64;
    let color_bit: u32 = if is_color { 1 << 31 } else { 0 };
    let meta: u64 = (u64::from(style_sig) << 32) | u64::from((slot & 0x7FFF_FFFF) | color_bit);
    let dim_word: u64 = (u64::from(dims.0) << 32) | u64::from(dims.1);
    h0 = (h0 ^ meta).wrapping_mul(p0);
    h0 = (h0 ^ dim_word).wrapping_mul(p0);
    h1 = (h1 ^ meta.rotate_left(23)).wrapping_mul(p1);
    h1 = (h1 ^ dim_word.rotate_left(17)).wrapping_mul(p1);
    h1 = (h1 ^ (cluster.len() as u64)).wrapping_mul(p1);
    for &byte_val in cluster.as_bytes() {
        h0 = (h0 ^ u64::from(byte_val)).wrapping_mul(p0);
        h1 = (h1.rotate_left(5) ^ u64::from(byte_val)).wrapping_mul(p1);
    }
    (h0, h1)
}

/// Computes a fast deterministic 64-bit full-buffer content signature over an RGBA8 pixel slice and its dimensions.
///
/// # Arguments
///
/// - `u32` - Source image width in pixels.
/// - `u32` - Source image height in pixels.
/// - `&[u8]` - Tightly packed RGBA8 pixel slice.
///
/// # Returns
///
/// - `u64` - Fast deterministic content hash for GPU image atlas caching.
#[must_use]
pub(crate) fn hash_rgba8_image_content(width: u32, height: u32, pixels: &[u8]) -> u64 {
    hash_rgba8_image_content_pair(width, height, pixels).0
}

/// Coalesces a sorted list of dirty byte spans separated by at most `max_gap_bytes` in place.
///
/// # Arguments
///
/// - `&mut Vec<DirtyBufferSpan>` - Dirty spans to merge in place.
/// - `usize` - Maximum gap in bytes between adjacent dirty spans that triggers merging.
pub(crate) fn coalesce_dirty_buffer_spans(spans: &mut Vec<DirtyBufferSpan>, max_gap_bytes: usize) {
    if spans.len() <= 1 {
        return;
    }
    spans.sort_by_key(|span: &DirtyBufferSpan| span.get_byte_offset());
    let mut write_idx: usize = 0;
    for read_idx in 1..spans.len() {
        let cur: DirtyBufferSpan = spans[write_idx];
        let next: DirtyBufferSpan = spans[read_idx];
        let cur_end: usize = cur.get_byte_offset().saturating_add(cur.get_byte_len());
        if next.get_byte_offset() <= cur_end.saturating_add(max_gap_bytes) {
            let next_end: usize = next.get_byte_offset().saturating_add(next.get_byte_len());
            let merged_end: usize = cur_end.max(next_end);
            spans[write_idx] = DirtyBufferSpan::new(
                cur.get_byte_offset(),
                merged_end.saturating_sub(cur.get_byte_offset()),
            );
        } else {
            write_idx += 1;
            spans[write_idx] = next;
        }
    }
    spans.truncate(write_idx + 1);
}
