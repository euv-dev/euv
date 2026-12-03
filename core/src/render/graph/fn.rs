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

/// Coalesces a sorted list of dirty byte spans separated by at most `max_gap_bytes` in place.
///
/// # Arguments
///
/// - `&mut Vec<DirtyBufferSpan>` - Dirty spans to merge in place.
/// - `usize` - Maximum gap in bytes between adjacent dirty spans that triggers merging.
pub fn coalesce_dirty_buffer_spans(spans: &mut Vec<DirtyBufferSpan>, max_gap_bytes: usize) {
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
