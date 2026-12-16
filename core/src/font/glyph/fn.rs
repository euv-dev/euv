use super::*;

/// Builds the 128-entry compile-time proportional advance ratio lookup table for ASCII bytes `0..128`.
///
/// # Returns
///
/// - `[f32; 128]` - Proportional width ratio relative to font size for every ASCII codepoint.
#[must_use]
pub(crate) const fn build_ascii_advance_lut() -> [f32; 128] {
    let mut table: [f32; 128] = [PROPORTIONAL_ADVANCE_RATIO; 128];
    let mut g_idx: usize = 0;
    while g_idx < ASCII_ADVANCE_GROUPS.len() {
        let (bytes, ratio): (&[u8], f32) = ASCII_ADVANCE_GROUPS[g_idx];
        let mut idx: usize = 0;
        while idx < bytes.len() {
            table[bytes[idx] as usize] = ratio;
            idx += 1;
        }
        g_idx += 1;
    }
    table
}

/// Resolves the deterministic proportional bold width multiplier matching native glyph rasterization.
///
/// # Arguments
///
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `f32` - Width multiplier (`1.0` for monospace or non-bold weights, `BOLD_PROPORTIONAL_FACTOR` for bold proportional weights).
#[inline(always)]
#[must_use]
pub(crate) fn text_bold_advance_factor(style: TextStyle) -> f32 {
    if style.get_family() == FontFamily::Monospace {
        1.0
    } else if style.get_weight().is_bold() {
        BOLD_PROPORTIONAL_FACTOR
    } else {
        1.0
    }
}

/// Looks up the raw 5x7 bitmap rows for a Unicode character.
///
/// # Arguments
///
/// - `char` - Character to query.
///
/// # Returns
///
/// - `[u8; BITMAP_GLYPH_HEIGHT]` - Seven 5-bit row bitmasks.
#[inline(always)]
#[must_use]
pub(crate) fn glyph_bitmap_rows(ch: char) -> [u8; BITMAP_GLYPH_HEIGHT] {
    let code: u32 = ch as u32;
    if (ASCII_FIRST_PRINTABLE..=ASCII_LAST_PRINTABLE).contains(&code) {
        ASCII_FONT_5X7[(code - ASCII_FIRST_PRINTABLE) as usize]
    } else {
        FALLBACK_GLYPH_ROWS
    }
}

/// Returns `true` when `ch` is a Unicode Regional Indicator symbol (`U+1F1E6..=U+1F1FF`) used to form two-letter flag emoji.
///
/// # Arguments
///
/// - `char` - Unicode scalar value to inspect.
///
/// # Returns
///
/// - `bool` - `true` when `ch` is a Regional Indicator code point.
#[inline(always)]
#[must_use]
pub(crate) fn is_regional_indicator(ch: char) -> bool {
    let cp: u32 = ch as u32;
    (0x1F1E6..=0x1F1FF).contains(&cp)
}

/// Returns `true` when `ch` is an Emoji Fitzpatrick skin-tone modifier (`U+1F3FB..=U+1F3FF`).
///
/// # Arguments
///
/// - `char` - Unicode scalar value to inspect.
///
/// # Returns
///
/// - `bool` - `true` when `ch` is a skin-tone modifier.
#[inline(always)]
#[must_use]
pub(crate) fn is_emoji_modifier(ch: char) -> bool {
    let cp: u32 = ch as u32;
    (0x1F3FB..=0x1F3FF).contains(&cp)
}

/// Returns `true` when `ch` is a zero-width formatting control, variation selector, tag character, skin-tone modifier, or Unicode combining mark that extends the preceding grapheme cluster without adding horizontal advance.
///
/// # Arguments
///
/// - `char` - Unicode scalar value to classify.
///
/// # Returns
///
/// - `bool` - `true` when `ch` is zero-width or combining.
#[inline(always)]
#[must_use]
pub(crate) fn is_zero_width_or_combining(ch: char) -> bool {
    let cp: u32 = ch as u32;
    if cp < 0x0300 {
        return false;
    }
    ZERO_WIDTH_CODEPOINTS.contains(&cp)
        || cp == 0x20E3
        || (0x1F3FB..=0x1F3FF).contains(&cp)
        || (0xE0020..=0xE007F).contains(&cp)
        || (0x0300..=0x036F).contains(&cp)
        || (0x0483..=0x0489).contains(&cp)
        || (0x0591..=0x05BD).contains(&cp)
        || cp == 0x05BF
        || cp == 0x05C1
        || cp == 0x05C2
        || cp == 0x05C4
        || cp == 0x05C5
        || cp == 0x05C7
        || (0x0610..=0x061A).contains(&cp)
        || (0x064B..=0x065F).contains(&cp)
        || cp == 0x0670
        || (0x06D6..=0x06DC).contains(&cp)
        || (0x06DF..=0x06E4).contains(&cp)
        || cp == 0x06E7
        || cp == 0x06E8
        || (0x06EA..=0x06ED).contains(&cp)
        || (0x0900..=0x0903).contains(&cp)
        || (0x093A..=0x094F).contains(&cp)
        || (0x0951..=0x0957).contains(&cp)
        || cp == 0x0962
        || cp == 0x0963
        || cp == 0x0E31
        || (0x0E34..=0x0E3A).contains(&cp)
        || (0x0E47..=0x0E4E).contains(&cp)
        || (0x1AB0..=0x1AFF).contains(&cp)
        || (0x1DC0..=0x1DFF).contains(&cp)
        || (0x20D0..=0x20FF).contains(&cp)
        || (0x302A..=0x302F).contains(&cp)
        || cp == 0x3099
        || cp == 0x309A
        || (0xFE20..=0xFE2F).contains(&cp)
}

/// Returns `true` when `ch` extends a preceding grapheme cluster (combining mark, variation selector, keycap enclosing mark, emoji skin-tone modifier, or tag sequence byte).
///
/// # Arguments
///
/// - `char` - Candidate trailing scalar value.
///
/// # Returns
///
/// - `bool` - `true` when `ch` attaches to the preceding base scalar without breaking the cluster.
#[inline(always)]
#[must_use]
fn is_grapheme_extend_char(ch: char) -> bool {
    let cp: u32 = ch as u32;
    cp != 0x200B && cp != 0x200C && cp != 0x200D && is_zero_width_or_combining(ch)
}

/// Returns `true` when `cluster` should render with color emoji presentation rather than monochrome text presentation.
///
/// # Arguments
///
/// - `&str` - Single extended grapheme cluster slice.
///
/// # Returns
///
/// - `bool` - `true` when `cluster` is an emoji pictograph, flag, keycap, skin-tone, ZWJ, or VS16 emoji sequence.
#[must_use]
pub(crate) fn is_emoji_presentation_cluster(cluster: &str) -> bool {
    if cluster.is_empty() || cluster.is_ascii() {
        return false;
    }
    let mut has_emoji: bool = false;
    let mut has_vs15: bool = false;
    let mut has_vs16: bool = false;
    let mut has_zwj: bool = false;
    let mut has_keycap: bool = false;
    let mut has_skin_mod: bool = false;
    let mut ri_count: usize = 0;
    for ch in cluster.chars() {
        let cp: u32 = ch as u32;
        if cp == 0xFE0E {
            has_vs15 = true;
        } else if cp == 0xFE0F {
            has_vs16 = true;
        } else if cp == 0x200D {
            has_zwj = true;
        } else if cp == 0x20E3 {
            has_keycap = true;
        } else if is_emoji_modifier(ch) {
            has_skin_mod = true;
        } else if is_regional_indicator(ch) {
            ri_count += 1;
        } else if is_emoji_unicode(ch) {
            has_emoji = true;
        }
    }
    if has_vs15 && !has_vs16 && !has_zwj && !has_skin_mod && !has_keycap && ri_count < 2 {
        return false;
    }
    let has_join_or_vs: bool = has_vs16 || has_zwj;
    let has_key_or_skin: bool = has_keycap || has_skin_mod;
    let has_flag_or_base: bool = has_emoji || ri_count >= 2;
    let has_ext: bool = has_join_or_vs || has_key_or_skin;
    has_flag_or_base || has_ext
}

/// Advances `byte_pos` to the exact UTF-8 byte boundary immediately following the extended grapheme cluster starting at `byte_pos`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Starting byte offset inside `text`.
///
/// # Returns
///
/// - `usize` - Exclusive ending byte offset of the grapheme cluster (`<= text.len()`).
#[must_use]
pub(crate) fn next_grapheme_boundary(text: &str, byte_pos: usize) -> usize {
    let mut start: usize = byte_pos.min(text.len());
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    if start >= text.len() {
        return text.len();
    }
    let bytes: &[u8] = text.as_bytes();
    let first_byte: u8 = bytes[start];
    if first_byte < 0x80 {
        if first_byte == b'\r' && start + 1 < bytes.len() && bytes[start + 1] == b'\n' {
            return start + 2;
        }
        let next_pos: usize = start + 1;
        if next_pos >= bytes.len() || bytes[next_pos] < 0x80 {
            return next_pos;
        }
    }
    let Some((_, first_ch)) = text[start..].char_indices().next() else {
        return text.len();
    };
    let mut end: usize = start + first_ch.len_utf8();
    if is_regional_indicator(first_ch) {
        if let Some((_, second_ch)) = text[end..].char_indices().next()
            && is_regional_indicator(second_ch)
        {
            end += second_ch.len_utf8();
        }
        return end;
    }
    while let Some((_, next_ch)) = text[end..].char_indices().next() {
        if is_grapheme_extend_char(next_ch) {
            end += next_ch.len_utf8();
            continue;
        }
        if next_ch == '\u{200D}' {
            let after_zwj: usize = end + next_ch.len_utf8();
            if let Some((_, joined_ch)) = text[after_zwj..].char_indices().next()
                && !joined_ch.is_control()
                && !joined_ch.is_whitespace()
            {
                end = after_zwj + joined_ch.len_utf8();
                continue;
            }
            end = after_zwj;
            break;
        }
        break;
    }
    end
}

/// Returns the exact UTF-8 byte boundary of the extended grapheme cluster strictly preceding `byte_pos` (or `0` when at start).
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Current byte offset inside `text`.
///
/// # Returns
///
/// - `usize` - Starting byte offset of the immediately preceding grapheme cluster.
#[must_use]
pub(crate) fn prev_grapheme_boundary(text: &str, byte_pos: usize) -> usize {
    let mut target: usize = byte_pos.min(text.len());
    while target > 0 && !text.is_char_boundary(target) {
        target -= 1;
    }
    if target == 0 {
        return 0;
    }
    let line_anchor: usize = text[..target]
        .rfind('\n')
        .map(|nl_idx: usize| {
            if nl_idx + 1 < target {
                nl_idx + 1
            } else {
                nl_idx
            }
        })
        .unwrap_or(0);
    let mut cursor: usize = line_anchor;
    let mut prev: usize = line_anchor;
    while cursor < target {
        prev = cursor;
        let next: usize = next_grapheme_boundary(text, cursor);
        if next <= cursor {
            break;
        }
        cursor = next;
    }
    prev
}

/// Snaps an arbitrary byte offset `byte_pos` to the nearest enclosing extended grapheme cluster start boundary in `text`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 text string.
/// - `usize` - Candidate byte offset.
///
/// # Returns
///
/// - `usize` - Valid extended grapheme cluster boundary `<= text.len()`.
#[must_use]
pub(crate) fn snap_grapheme_boundary(text: &str, byte_pos: usize) -> usize {
    let mut clamped: usize = byte_pos.min(text.len());
    while clamped > 0 && !text.is_char_boundary(clamped) {
        clamped -= 1;
    }
    if clamped == 0 || clamped == text.len() {
        return clamped;
    }
    let line_anchor: usize = text[..clamped]
        .rfind('\n')
        .map(|nl_idx: usize| nl_idx + 1)
        .unwrap_or(0);
    let mut cursor: usize = line_anchor;
    while cursor < clamped {
        let next: usize = next_grapheme_boundary(text, cursor);
        if next <= cursor {
            break;
        }
        if next > clamped {
            return cursor;
        }
        cursor = next;
    }
    cursor
}

/// Computes deterministic logical advance width for one extended grapheme cluster under `style`.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster slice.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `f32` - Advance width in logical pixels (`0.0` for invisible zero-width formatters).
#[must_use]
pub(crate) fn measure_grapheme_advance(cluster: &str, style: TextStyle) -> f32 {
    if cluster.is_empty() {
        return 0.0;
    }
    if cluster.len() == 1 {
        let ch: char = cluster.as_bytes()[0] as char;
        return measure_char_advance(ch, style);
    }
    if is_emoji_presentation_cluster(cluster) {
        return style.get_font_size() * WIDE_EMOJI_ADVANCE_RATIO + style.get_letter_spacing();
    }
    for ch in cluster.chars() {
        if !is_zero_width_or_combining(ch) {
            return measure_char_advance(ch, style);
        }
    }
    0.0
}

/// Computes deterministic logical advance width for a character under `style`.
///
/// # Arguments
///
/// - `char` - Character to measure.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `f32` - Advance width in logical pixels.
#[inline(always)]
#[must_use]
pub(crate) fn measure_char_advance(ch: char, style: TextStyle) -> f32 {
    let code: u32 = ch as u32;
    if is_zero_width_or_combining(ch) {
        return 0.0;
    }
    let is_mono: bool = style.get_family() == FontFamily::Monospace;
    let bold_factor: f32 = text_bold_advance_factor(style);
    if code < 128 {
        let ratio: f32 = if is_mono {
            MONOSPACE_ADVANCE_RATIO
        } else {
            ASCII_ADVANCE_LUT[code as usize]
        };
        return style.get_font_size() * ratio * bold_factor + style.get_letter_spacing();
    }
    if is_wide_unicode(ch) {
        let wide_ratio: f32 = if is_emoji_unicode(ch) {
            WIDE_EMOJI_ADVANCE_RATIO
        } else {
            WIDE_CJK_ADVANCE_RATIO
        };
        return style.get_font_size() * wide_ratio + style.get_letter_spacing();
    }
    let ratio: f32 = if is_mono {
        MONOSPACE_ADVANCE_RATIO
    } else {
        NON_ASCII_ADVANCE_RATIO
    };
    style.get_font_size() * ratio * bold_factor + style.get_letter_spacing()
}

/// Applies optional horizontal bold stroke dilation to a 5-bit glyph bitmap row mask.
///
/// # Arguments
///
/// - `u8` - Source 5-bit row mask (`bit 4` is column 0, `bit 0` is column 4).
/// - `bool` - Whether bold stroke thickening is active.
///
/// # Returns
///
/// - `u8` - Effective 5-bit row mask encoding `hit || bold_hit` for every column.
#[inline(always)]
#[must_use]
fn dilate_row_mask(row_bits: u8, bold: bool) -> u8 {
    if bold {
        row_bits | ((row_bits >> 1) & 0x0F)
    } else {
        row_bits
    }
}

/// Computes the exact 1D squared Euclidean distance transform in `O(n)` via the Felzenszwalb-Huttenlocher lower envelope.
///
/// # Arguments
///
/// - `&[f32]` - Input 1D squared-distance seed values.
/// - `&mut [f32]` - Output 1D squared Euclidean distances.
/// - `&mut [usize]` - Scratch parabola index stack of length `>= input.len()`.
/// - `&mut [f32]` - Scratch boundary coordinate stack of length `>= input.len() + 1`.
fn compute_edt_1d(
    input: &[f32],
    output: &mut [f32],
    parabola_idx: &mut [usize],
    boundary_pos: &mut [f32],
) {
    let count: usize = input.len();
    if count == 0 {
        return;
    }
    let mut top: usize = 0;
    parabola_idx[0] = 0;
    boundary_pos[0] = f32::NEG_INFINITY;
    boundary_pos[1] = f32::INFINITY;
    for q_idx in 1..count {
        let fq: f32 = input[q_idx];
        let qf: f32 = q_idx as f32;
        loop {
            let p_idx: usize = parabola_idx[top];
            let pf: f32 = p_idx as f32;
            let fp: f32 = input[p_idx];
            let intersection: f32 = ((fq + qf * qf) - (fp + pf * pf)) / (2.0 * (qf - pf));
            if intersection <= boundary_pos[top] {
                if top == 0 {
                    parabola_idx[0] = q_idx;
                    boundary_pos[1] = f32::INFINITY;
                    break;
                }
                top -= 1;
            } else {
                top += 1;
                parabola_idx[top] = q_idx;
                boundary_pos[top] = intersection;
                boundary_pos[top + 1] = f32::INFINITY;
                break;
            }
        }
    }
    let mut cursor: usize = 0;
    for (q_idx, dst) in output.iter_mut().enumerate().take(count) {
        let qf: f32 = q_idx as f32;
        while boundary_pos[cursor + 1] < qf {
            cursor += 1;
        }
        let p_idx: usize = parabola_idx[cursor];
        let delta: f32 = qf - (p_idx as f32);
        *dst = delta * delta + input[p_idx];
    }
}

/// Computes the exact 2D Euclidean distance transform over a `width x height` binary grid.
///
/// # Arguments
///
/// - `&mut [f32]` - In-place grid initialized to `0.0` for feature pixels and `GLYPH_EDT_INF` otherwise.
/// - `usize` - Grid width in pixels.
/// - `usize` - Grid height in pixels.
fn compute_edt_2d(grid: &mut [f32], width: usize, height: usize) {
    let max_dim: usize = width.max(height);
    if max_dim == 0 {
        return;
    }
    let mut line_in: Vec<f32> = vec![0.0; max_dim];
    let mut line_out: Vec<f32> = vec![0.0; max_dim];
    let mut parabola_idx: Vec<usize> = vec![0; max_dim];
    let mut boundary_pos: Vec<f32> = vec![0.0; max_dim + 1];
    for col in 0..width {
        for row in 0..height {
            line_in[row] = grid[row * width + col];
        }
        compute_edt_1d(
            &line_in[..height],
            &mut line_out[..height],
            &mut parabola_idx[..height],
            &mut boundary_pos[..=height],
        );
        for row in 0..height {
            grid[row * width + col] = line_out[row];
        }
    }
    for row in 0..height {
        let row_start: usize = row * width;
        line_in[..width].copy_from_slice(&grid[row_start..row_start + width]);
        compute_edt_1d(
            &line_in[..width],
            &mut line_out[..width],
            &mut parabola_idx[..width],
            &mut boundary_pos[..=width],
        );
        grid[row_start..row_start + width].copy_from_slice(&line_out[..width]);
    }
    for val in grid.iter_mut() {
        *val = val.max(0.0).sqrt();
    }
}

/// Builds an exact Euclidean signed-distance field (`SdfGlyphField`) from a canonical rasterized glyph for resolution-independent gigantic scaling.
///
/// # Arguments
///
/// - `&RasterizedGlyph` - Canonical source glyph rasterized at `canonical_size_px`.
/// - `f32` - Canonical raster size in pixels (`> 0.0`).
/// - `f32` - Signed-distance spread radius in canonical pixels.
///
/// # Returns
///
/// - `SdfGlyphField` - Resolution-independent signed-distance field ready for smooth analytic reconstruction.
#[must_use]
pub(crate) fn build_glyph_sdf_field(
    source: &RasterizedGlyph,
    canonical_size_px: f32,
    spread_px: f32,
) -> SdfGlyphField {
    let src_w: usize = source.get_width() as usize;
    let src_h: usize = source.get_height() as usize;
    let safe_canonical: f32 = if canonical_size_px.is_finite() {
        canonical_size_px.max(GLYPH_MIN_PHYSICAL_PX)
    } else {
        GLYPH_MIN_PHYSICAL_PX
    };
    let safe_spread: f32 = if spread_px.is_finite() {
        spread_px.clamp(1.0, 32.0)
    } else {
        GLYPH_SDF_DEFAULT_SPREAD_PX
    };
    let advance_ratio: f32 = (source.get_advance() as f32) / safe_canonical;
    if src_w == 0 || src_h == 0 {
        return SdfGlyphField::new(0, 0, safe_canonical, safe_spread, advance_ratio, Vec::new());
    }
    let total: usize = src_w.saturating_mul(src_h);
    let cov: &[u8] = source.get_coverage().as_slice();
    let mut outside_dist: Vec<f32> = vec![GLYPH_EDT_INF; total];
    let mut inside_dist: Vec<f32> = vec![GLYPH_EDT_INF; total];
    let mut any_inside: bool = false;
    for (idx, &alpha) in cov.iter().enumerate().take(total) {
        if alpha >= 128 {
            outside_dist[idx] = 0.0;
            any_inside = true;
        } else {
            inside_dist[idx] = 0.0;
        }
    }
    if !any_inside {
        let distances: Vec<f32> = vec![safe_spread; total];
        return SdfGlyphField::new(
            src_w as u32,
            src_h as u32,
            safe_canonical,
            safe_spread,
            advance_ratio,
            distances,
        );
    }
    compute_edt_2d(&mut outside_dist, src_w, src_h);
    compute_edt_2d(&mut inside_dist, src_w, src_h);
    let mut distances: Vec<f32> = Vec::with_capacity(total);
    for idx in 0..total {
        let alpha_frac: f32 = (cov.get(idx).copied().unwrap_or(0) as f32) / 255.0;
        let subpixel_bias: f32 = 0.5 - alpha_frac;
        let signed: f32 =
            (outside_dist[idx] - inside_dist[idx] + subpixel_bias).clamp(-safe_spread, safe_spread);
        distances.push(signed);
    }
    SdfGlyphField::new(
        src_w as u32,
        src_h as u32,
        safe_canonical,
        safe_spread,
        advance_ratio,
        distances,
    )
}

/// Evaluates a `SdfGlyphField` analytically at arbitrary target physical size with smooth 1px sub-pixel anti-aliasing.
///
/// # Arguments
///
/// - `&SdfGlyphField` - Precomputed canonical glyph signed-distance field.
/// - `f32` - Desired target physical font size in pixels.
///
/// # Returns
///
/// - `RasterizedGlyph` - Crisp analytically anti-aliased glyph bitmap at `target_size_px`.
#[must_use]
pub(crate) fn evaluate_glyph_sdf(field: &SdfGlyphField, target_size_px: f32) -> RasterizedGlyph {
    let finite_target: f32 = if target_size_px.is_finite() {
        target_size_px
    } else {
        GLYPH_MIN_PHYSICAL_PX
    };
    let safe_target: f32 =
        finite_target.clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_ANALYTIC_MAX_PHYSICAL_PX);
    let raw_canonical: f32 = field.get_canonical_size_px();
    let canonical: f32 = if raw_canonical.is_finite() {
        raw_canonical.max(GLYPH_MIN_PHYSICAL_PX)
    } else {
        GLYPH_MIN_PHYSICAL_PX
    };
    let scale_ratio: f32 = safe_target / canonical;
    let raw_adv_ratio: f32 = field.get_advance_ratio();
    let safe_adv_ratio: f32 = if raw_adv_ratio.is_finite() && raw_adv_ratio > 0.0 {
        raw_adv_ratio
    } else {
        0.5
    };
    let advance: u32 = (safe_adv_ratio * safe_target).ceil().max(4.0) as u32;
    let src_w: u32 = field.get_width();
    let src_h: u32 = field.get_height();
    let distances: &[f32] = field.get_distances().as_slice();
    let required_len: usize = (src_w as usize).saturating_mul(src_h as usize);
    if src_w == 0 || src_h == 0 || distances.len() < required_len {
        let out_h: u32 = (safe_target * 0.86).round().max(7.0) as u32;
        let out_w: u32 = (advance as f32 * 0.86).round().max(3.0) as u32;
        return RasterizedGlyph::new(
            out_w,
            out_h,
            advance,
            vec![0; (out_w as usize).saturating_mul(out_h as usize)],
        );
    }
    let out_w: u32 = ((src_w as f32) * scale_ratio).round().max(1.0) as u32;
    let out_h: u32 = ((src_h as f32) * scale_ratio).round().max(1.0) as u32;
    let out_w_usize: usize = out_w as usize;
    let src_w_usize: usize = src_w as usize;
    let max_sx: f32 = (src_w - 1) as f32;
    let max_sy: f32 = (src_h - 1) as f32;
    let inv_scale_x: f32 = (src_w as f32) / (out_w as f32);
    let inv_scale_y: f32 = (src_h as f32) / (out_h as f32);
    let aa_half_canonical: f32 = (0.5 / scale_ratio).max(0.05);
    let mut coverage: Vec<u8> = vec![0; out_w_usize.saturating_mul(out_h as usize)];
    for py in 0..out_h {
        let sy: f32 = (((py as f32) + 0.5) * inv_scale_y - 0.5).clamp(0.0, max_sy);
        let y0: usize = sy.floor() as usize;
        let y1: usize = (y0 + 1).min((src_h - 1) as usize);
        let fy: f32 = sy - (y0 as f32);
        let row0: usize = y0 * src_w_usize;
        let row1: usize = y1 * src_w_usize;
        let dst_row_start: usize = (py as usize) * out_w_usize;
        let dst_row: &mut [u8] = &mut coverage[dst_row_start..dst_row_start + out_w_usize];
        for (px, dst_px) in dst_row.iter_mut().enumerate() {
            let sx: f32 = (((px as f32) + 0.5) * inv_scale_x - 0.5).clamp(0.0, max_sx);
            let x0: usize = sx.floor() as usize;
            let x1: usize = (x0 + 1).min((src_w - 1) as usize);
            let fx: f32 = sx - (x0 as f32);
            let d00: f32 = distances[row0 + x0];
            let d10: f32 = distances[row0 + x1];
            let d01: f32 = distances[row1 + x0];
            let d11: f32 = distances[row1 + x1];
            let top_d: f32 = d00 + (d10 - d00) * fx;
            let bot_d: f32 = d01 + (d11 - d01) * fx;
            let dist: f32 = top_d + (bot_d - top_d) * fy;
            let linear_cov: f32 =
                ((aa_half_canonical - dist) / (2.0 * aa_half_canonical)).clamp(0.0, 1.0);
            let smooth_cov: f32 = linear_cov * linear_cov * (3.0 - 2.0 * linear_cov);
            *dst_px = (smooth_cov * 255.0 + 0.5) as u8;
        }
    }
    RasterizedGlyph::new(out_w, out_h, advance, coverage)
}

/// Rasterizes a glyph into a smooth alpha-coverage bitmap at the requested key size, using exact analytic SDF reconstruction above `512px`.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `RasterizedGlyph` - Coverage bitmap and pixel metrics.
#[must_use]
pub(crate) fn rasterize_glyph(key: GlyphKey) -> RasterizedGlyph {
    if key.uses_analytic_sdf_fallback() {
        let canonical_key: GlyphKey = key.with_physical_size(GLYPH_SDF_CANONICAL_PX);
        let canonical_glyph: RasterizedGlyph = rasterize_glyph(canonical_key);
        let field: SdfGlyphField = build_glyph_sdf_field(
            &canonical_glyph,
            GLYPH_SDF_CANONICAL_PX,
            GLYPH_SDF_DEFAULT_SPREAD_PX,
        );
        return evaluate_glyph_sdf(&field, key.physical_size_px());
    }
    let code: u32 = key.get_codepoint() as u32;
    if is_zero_width_or_combining(key.get_codepoint()) {
        return RasterizedGlyph::new(0, 0, 0, Vec::new());
    }
    if code > ASCII_LAST_PRINTABLE {
        return rasterize_unicode_deterministic(key);
    }
    let size_px: f32 = (key.get_size_tenths() as f32) * 0.1;
    let mut prop_style: TextStyle = TextStyle::default();
    prop_style
        .set_font_size(size_px)
        .set_family(if key.get_monospace() {
            FontFamily::Monospace
        } else {
            FontFamily::Sans
        })
        .set_weight(if key.get_bold() {
            FontWeight::Bold
        } else {
            FontWeight::Normal
        });
    let target_adv: f32 = measure_char_advance(key.get_codepoint(), prop_style);
    let out_h: u32 = (size_px * 0.86).round().max(7.0) as u32;
    let advance: u32 = target_adv.round().max(3.0) as u32;
    let out_w: u32 = (target_adv * 0.86).round().max(3.0).min(advance as f32) as u32;
    let rows: [u8; BITMAP_GLYPH_HEIGHT] = glyph_bitmap_rows(key.get_codepoint());
    let out_w_usize: usize = out_w as usize;
    let total_pixels: usize = out_w_usize * (out_h as usize);
    let mut coverage: Vec<u8> = vec![0; total_pixels];
    if rows == [0; BITMAP_GLYPH_HEIGHT] {
        return RasterizedGlyph::new(out_w, out_h, advance, coverage)
            .with_subpixel_metrics(target_adv, 0);
    }
    let bold: bool = key.get_bold();
    let italic: bool = key.get_italic();
    let src_w: f32 = BITMAP_GLYPH_WIDTH as f32;
    let src_h: f32 = BITMAP_GLYPH_HEIGHT as f32;
    let dst_w: f32 = out_w as f32;
    let dst_h: f32 = out_h as f32;
    let max_sx: f32 = src_w - 0.01;
    let max_row: usize = BITMAP_GLYPH_HEIGHT - 1;
    let max_col: usize = BITMAP_GLYPH_WIDTH - 1;
    let scale_x: f32 = src_w / dst_w;
    let scale_y: f32 = src_h / dst_h;
    if !italic && out_w_usize <= GLYPH_STACK_COL_CACHE {
        let mut shift_l_buf: [u8; GLYPH_STACK_COL_CACHE] = [0; GLYPH_STACK_COL_CACHE];
        let mut shift_r_buf: [u8; GLYPH_STACK_COL_CACHE] = [0; GLYPH_STACK_COL_CACHE];
        for px in 0..out_w_usize {
            let pxf: f32 = px as f32;
            let sx_l: f32 = ((pxf + 0.25) * scale_x).clamp(0.0, max_sx);
            let sx_r: f32 = ((pxf + 0.75) * scale_x).clamp(0.0, max_sx);
            let col_l: usize = (sx_l.floor() as usize).min(max_col);
            let col_r: usize = (sx_r.floor() as usize).min(max_col);
            shift_l_buf[px] = (max_col - col_l) as u8;
            shift_r_buf[px] = (max_col - col_r) as u8;
        }
        for py in 0..out_h {
            let pyf: f32 = py as f32;
            let row_top_idx: usize = (((pyf + 0.25) * scale_y).floor() as usize).min(max_row);
            let row_bot_idx: usize = (((pyf + 0.75) * scale_y).floor() as usize).min(max_row);
            let eff_top: u8 = dilate_row_mask(rows[row_top_idx], bold);
            let eff_bot: u8 = dilate_row_mask(rows[row_bot_idx], bold);
            if eff_top == 0 && eff_bot == 0 {
                continue;
            }
            let row_off: usize = (py as usize) * out_w_usize;
            let row_dst: &mut [u8] = &mut coverage[row_off..row_off + out_w_usize];
            for (px, dst_px) in row_dst.iter_mut().enumerate() {
                let sl: u8 = shift_l_buf[px];
                let sr: u8 = shift_r_buf[px];
                let hits: u8 = ((eff_top >> sl) & 1)
                    + ((eff_top >> sr) & 1)
                    + ((eff_bot >> sl) & 1)
                    + ((eff_bot >> sr) & 1);
                if hits > 0 {
                    *dst_px = SUBPIXEL_ALPHA_LUT[hits as usize];
                }
            }
        }
        return RasterizedGlyph::new(out_w, out_h, advance, coverage)
            .with_subpixel_metrics(target_adv, 0);
    }
    let inv_dst_h_italic: f32 = 1.0 / dst_h.max(1.0);
    for py in 0..out_h {
        let pyf: f32 = py as f32;
        let row_top_idx: usize = (((pyf + 0.25) * src_h / dst_h).floor() as usize).min(max_row);
        let row_bot_idx: usize = (((pyf + 0.75) * src_h / dst_h).floor() as usize).min(max_row);
        let eff_top: u8 = dilate_row_mask(rows[row_top_idx], bold);
        let eff_bot: u8 = dilate_row_mask(rows[row_bot_idx], bold);
        if eff_top == 0 && eff_bot == 0 {
            continue;
        }
        let italic_shift: f32 = if italic {
            (0.5 - pyf * inv_dst_h_italic) * 0.85
        } else {
            0.0
        };
        let row_off: usize = (py as usize) * out_w_usize;
        let row_dst: &mut [u8] = &mut coverage[row_off..row_off + out_w_usize];
        for (px, dst_px) in row_dst.iter_mut().enumerate() {
            let pxf: f32 = px as f32;
            let sx_l: f32 = ((pxf + 0.25) * src_w / dst_w - italic_shift).clamp(0.0, max_sx);
            let sx_r: f32 = ((pxf + 0.75) * src_w / dst_w - italic_shift).clamp(0.0, max_sx);
            let sl: u8 = (max_col - (sx_l.floor() as usize).min(max_col)) as u8;
            let sr: u8 = (max_col - (sx_r.floor() as usize).min(max_col)) as u8;
            let hits: u8 = ((eff_top >> sl) & 1)
                + ((eff_top >> sr) & 1)
                + ((eff_bot >> sl) & 1)
                + ((eff_bot >> sr) & 1);
            if hits > 0 {
                *dst_px = SUBPIXEL_ALPHA_LUT[hits as usize];
            }
        }
    }
    RasterizedGlyph::new(out_w, out_h, advance, coverage).with_subpixel_metrics(target_adv, 0)
}
