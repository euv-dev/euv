use super::*;

/// Decodes a standard or URL-safe Base64 ASCII string into raw bytes.
///
/// # Arguments
///
/// - `&str` - Base64-encoded ASCII text (whitespace ignored).
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decoded byte vector or validation error.
pub(crate) fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
    let mut cleaned: Vec<u8> = Vec::with_capacity(input.len());
    for byte_val in input.bytes() {
        if !byte_val.is_ascii_whitespace() {
            cleaned.push(byte_val);
        }
    }
    if cleaned.is_empty() {
        return Ok(Vec::new());
    }
    if !cleaned.len().is_multiple_of(4) {
        return Err(ERR_BASE64_INVALID.to_string());
    }
    let mut out: Vec<u8> = Vec::with_capacity((cleaned.len() / 4) * 3);
    for quad in cleaned.as_chunks::<4>().0 {
        let v0: u8 = decode_base64_sextet(quad[0])?;
        let v1: u8 = decode_base64_sextet(quad[1])?;
        let pad2: bool = quad[2] == b'=';
        let pad3: bool = quad[3] == b'=';
        if pad2 && !pad3 {
            return Err(ERR_BASE64_INVALID.to_string());
        }
        let v2: u8 = if pad2 {
            0
        } else {
            decode_base64_sextet(quad[2])?
        };
        let v3: u8 = if pad3 {
            0
        } else {
            decode_base64_sextet(quad[3])?
        };
        let mut triple: u32 = u32::from(v0) << 18;
        triple |= u32::from(v1) << 12;
        triple |= u32::from(v2) << 6;
        triple |= u32::from(v3);
        out.push(((triple >> 16) & 0xFF) as u8);
        if !pad2 {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if !pad3 {
            out.push((triple & 0xFF) as u8);
        }
    }
    Ok(out)
}

/// Maps a single Base64 ASCII character to its 6-bit value (`0..=63`).
///
/// # Arguments
///
/// - `u8` - Input ASCII byte.
///
/// # Returns
///
/// - `Result<u8, String>` - Sextet value or error on invalid character.
fn decode_base64_sextet(byte_val: u8) -> Result<u8, String> {
    match byte_val {
        b'A'..=b'Z' => Ok(byte_val - b'A'),
        b'a'..=b'z' => Ok(byte_val - b'a' + 26),
        b'0'..=b'9' => Ok(byte_val - b'0' + 52),
        b'+' | b'-' => Ok(62),
        b'/' | b'_' => Ok(63),
        _ => Err(ERR_BASE64_INVALID.to_string()),
    }
}

/// Computes the IEEE 802.3 CRC-32 checksum used by PNG chunks and gzip trailers.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice.
///
/// # Returns
///
/// - `u32` - Computed CRC-32 digest.
#[must_use]
pub(crate) fn compute_crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte_val in data.iter() {
        crc ^= u32::from(byte_val);
        for _ in 0..8 {
            let mask: u32 = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Evaluates the 3-lobe Lanczos windowed sinc reconstruction kernel at normalized offset `offset`.
///
/// # Arguments
///
/// - `f64` - Distance from filter center in source pixel units.
///
/// # Returns
///
/// - `f64` - Lanczos-3 kernel weight.
#[must_use]
fn lanczos3_weight(offset: f64) -> f64 {
    let abs_x: f64 = offset.abs();
    if abs_x < LANCZOS3_EPSILON {
        return 1.0;
    }
    if abs_x >= LANCZOS3_RADIUS {
        return 0.0;
    }
    let pi_x: f64 = LANCZOS3_PI * abs_x;
    let pi_x_over_a: f64 = pi_x / LANCZOS3_RADIUS;
    (pi_x.sin() / pi_x) * (pi_x_over_a.sin() / pi_x_over_a)
}

/// Precomputes normalized 1D Lanczos-3 resampling taps mapping `src_dim` pixels to `dst_dim` pixels.
///
/// # Arguments
///
/// - `usize` - Source axis length (`>= 1`).
/// - `usize` - Target axis length (`>= 1`).
///
/// # Returns
///
/// - `Vec<(usize, Vec<f64>)>` - Per-output-coordinate `(start_index, normalized_weights)` table.
#[must_use]
fn build_lanczos3_taps(src_dim: usize, dst_dim: usize) -> Vec<(usize, Vec<f64>)> {
    let ratio: f64 = (src_dim as f64) / (dst_dim as f64);
    let filter_scale: f64 = ratio.max(1.0);
    let support: f64 = LANCZOS3_RADIUS * filter_scale;
    let max_idx: isize = (src_dim.saturating_sub(1)) as isize;
    let mut taps: Vec<(usize, Vec<f64>)> = Vec::with_capacity(dst_dim);
    for dst_idx in 0..dst_dim {
        let center: f64 = ((dst_idx as f64) + 0.5) * ratio - 0.5;
        let start_u: usize = ((center - support).floor() as isize).clamp(0, max_idx) as usize;
        let end_u: usize = ((center + support).ceil() as isize).clamp(0, max_idx) as usize;
        let mut weights: Vec<f64> = Vec::with_capacity(end_u - start_u + 1);
        let mut weight_sum: f64 = 0.0;
        for src_idx in start_u..=end_u {
            let wt: f64 = lanczos3_weight(((src_idx as f64) - center) / filter_scale);
            weights.push(wt);
            weight_sum += wt;
        }
        if weight_sum.abs() > LANCZOS3_EPSILON {
            let inv_sum: f64 = 1.0 / weight_sum;
            for wt in weights.iter_mut() {
                *wt *= inv_sum;
            }
        }
        taps.push((start_u, weights));
    }
    taps
}

/// Builds a 256-entry IEC 61966-2-1 sRGB-to-linear lookup table for gamma-correct image resampling.
///
/// # Returns
///
/// - `[f64; 256]` - Linear-light intensity table for all 8-bit sRGB channel values.
#[must_use]
pub(crate) fn build_srgb_to_linear_lut() -> [f64; 256] {
    let mut lut: [f64; 256] = [0.0; 256];
    for (idx, slot) in lut.iter_mut().enumerate() {
        let s: f64 = (idx as f64) / 255.0;
        *slot = if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        };
    }
    lut
}

/// Encodes a linear-light channel value in `[0.0, 1.0]` back into an 8-bit IEC 61966-2-1 sRGB byte.
///
/// # Arguments
///
/// - `f64` - Linear-light intensity value.
///
/// # Returns
///
/// - `u8` - Quantized sRGB channel byte in `0..=255`.
#[must_use]
pub(crate) fn linear_f64_to_srgb_u8(linear: f64) -> u8 {
    let clamped: f64 = linear.clamp(0.0, 1.0);
    let srgb: f64 = if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Resizes an RGBA8 pixel buffer using separable 2-pass linear-light premultiplied Lanczos-3 resampling.
///
/// # Arguments
///
/// - `&[u8]` - Source RGBA8 pixel bytes (`src_w * src_h * 4`).
/// - `u32` - Source image width in pixels.
/// - `u32` - Source image height in pixels.
/// - `u32` - Target image width in pixels.
/// - `u32` - Target image height in pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Resampled RGBA8 pixel buffer (`dst_w * dst_h * 4`).
#[must_use]
pub(crate) fn resize_rgba_lanczos3(
    src_pixels: &[u8],
    src_w: u32,
    src_h: u32,
    dst_w: u32,
    dst_h: u32,
) -> Vec<u8> {
    let sw: usize = src_w as usize;
    let sh: usize = src_h as usize;
    let dw: usize = dst_w as usize;
    let dh: usize = dst_h as usize;
    let expected_src: usize = sw.saturating_mul(sh).saturating_mul(4);
    let expected_dst: usize = dw.saturating_mul(dh).saturating_mul(4);
    if sw == 0 || sh == 0 || dw == 0 || dh == 0 || src_pixels.len() < expected_src {
        return vec![0; expected_dst];
    }
    if sw == dw && sh == dh {
        return src_pixels[..expected_src].to_vec();
    }
    let srgb_lut: [f64; 256] = build_srgb_to_linear_lut();
    let x_taps: Vec<(usize, Vec<f64>)> = build_lanczos3_taps(sw, dw);
    let y_taps: Vec<(usize, Vec<f64>)> = if sw == sh && dw == dh {
        x_taps.clone()
    } else {
        build_lanczos3_taps(sh, dh)
    };
    let mut inter: Vec<[f64; 4]> = vec![[0.0; 4]; dw.saturating_mul(sh)];
    let mut row_linear: Vec<[f64; 4]> = vec![[0.0; 4]; sw];
    for sy in 0..sh {
        let row_base: usize = sy * sw * 4;
        for (sx, dst_slot) in row_linear.iter_mut().enumerate().take(sw) {
            let off: usize = row_base + sx * 4;
            let alpha: f64 = f64::from(src_pixels[off + 3]) / 255.0;
            if alpha > 0.0 {
                *dst_slot = [
                    srgb_lut[usize::from(src_pixels[off])] * alpha,
                    srgb_lut[usize::from(src_pixels[off + 1])] * alpha,
                    srgb_lut[usize::from(src_pixels[off + 2])] * alpha,
                    alpha,
                ];
            } else {
                *dst_slot = [0.0; 4];
            }
        }
        let dst_row_off: usize = sy * dw;
        for (dx, (tap_start, weights)) in x_taps.iter().enumerate() {
            let mut acc: [f64; 4] = [0.0; 4];
            for (k, &wt) in weights.iter().enumerate() {
                let px: [f64; 4] = row_linear[*tap_start + k];
                acc[0] += px[0] * wt;
                acc[1] += px[1] * wt;
                acc[2] += px[2] * wt;
                acc[3] += px[3] * wt;
            }
            inter[dst_row_off + dx] = acc;
        }
    }
    let mut dst_pixels: Vec<u8> = vec![0; expected_dst];
    for (dy, (tap_start, weights)) in y_taps.iter().enumerate() {
        let out_row_base: usize = dy * dw * 4;
        for dx in 0..dw {
            let mut acc: [f64; 4] = [0.0; 4];
            for (k, &wt) in weights.iter().enumerate() {
                let px: [f64; 4] = inter[(*tap_start + k) * dw + dx];
                acc[0] += px[0] * wt;
                acc[1] += px[1] * wt;
                acc[2] += px[2] * wt;
                acc[3] += px[3] * wt;
            }
            let alpha_out: f64 = acc[3].clamp(0.0, 1.0);
            if alpha_out > LANCZOS3_ALPHA_CUTOFF {
                let inv_a: f64 = 1.0 / alpha_out;
                let dst_off: usize = out_row_base + dx * 4;
                dst_pixels[dst_off] = linear_f64_to_srgb_u8((acc[0] * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 1] = linear_f64_to_srgb_u8((acc[1] * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 2] = linear_f64_to_srgb_u8((acc[2] * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 3] = (alpha_out * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    dst_pixels
}

/// Computes the Adler-32 checksum used by RFC 1950 zlib streams.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice.
///
/// # Returns
///
/// - `u32` - Computed Adler-32 digest.
#[must_use]
pub(crate) fn compute_adler32(data: &[u8]) -> u32 {
    let mut sum_a: u32 = 1;
    let mut sum_b: u32 = 0;
    for &byte_val in data.iter() {
        sum_a = (sum_a + u32::from(byte_val)) % 65_521;
        sum_b = (sum_b + sum_a) % 65_521;
    }
    (sum_b << 16) | sum_a
}

/// Builds the RFC 1951 fixed literal/length and distance Huffman tables.
///
/// # Returns
///
/// - `Result<(DeflateHuffmanTable, DeflateHuffmanTable), String>` - Pair of fixed Huffman tables.
fn build_fixed_deflate_tables() -> Result<(DeflateHuffmanTable, DeflateHuffmanTable), String> {
    let mut lit_lengths: [u8; 288] = [0u8; 288];
    lit_lengths[0..144].fill(8);
    lit_lengths[144..256].fill(9);
    lit_lengths[256..280].fill(7);
    lit_lengths[280..288].fill(8);
    let dist_lengths: [u8; 32] = [5u8; 32];
    let lit_table: DeflateHuffmanTable = DeflateHuffmanTable::from_code_lengths(&lit_lengths)?;
    let dist_table: DeflateHuffmanTable = DeflateHuffmanTable::from_code_lengths(&dist_lengths)?;
    Ok((lit_table, dist_table))
}

/// Decodes dynamic Huffman code tables for an RFC 1951 BTYPE=2 block.
///
/// # Arguments
///
/// - `&mut DeflateBitReader<'_>` - Active DEFLATE bit reader.
///
/// # Returns
///
/// - `Result<(DeflateHuffmanTable, DeflateHuffmanTable), String>` - Dynamic literal/length and distance tables.
fn decode_dynamic_deflate_tables(
    reader: &mut DeflateBitReader<'_>,
) -> Result<(DeflateHuffmanTable, DeflateHuffmanTable), String> {
    let hlit: usize = (reader.read_bits(5)? as usize) + 257;
    let hdist: usize = (reader.read_bits(5)? as usize) + 1;
    let hclen: usize = (reader.read_bits(4)? as usize) + 4;
    if hlit > 286 || hdist > 30 {
        return Err(ERR_DEFLATE_HUFFMAN.to_string());
    }
    let mut code_len_lens: [u8; 19] = [0u8; 19];
    for idx in 0..hclen {
        code_len_lens[DEFLATE_CODE_LENGTH_ORDER[idx]] = reader.read_bits(3)? as u8;
    }
    let code_len_table: DeflateHuffmanTable =
        DeflateHuffmanTable::from_code_lengths(&code_len_lens)?;
    let total_lens: usize = hlit + hdist;
    let mut all_lens: Vec<u8> = Vec::with_capacity(total_lens);
    while all_lens.len() < total_lens {
        let sym: u16 = code_len_table.decode(reader)?;
        match sym {
            0..=15 => {
                all_lens.push(sym as u8);
            }
            16 => {
                let prev: u8 = all_lens
                    .last()
                    .copied()
                    .ok_or_else(|| ERR_DEFLATE_HUFFMAN.to_string())?;
                let repeat: usize = (reader.read_bits(2)? as usize) + 3;
                if all_lens.len() + repeat > total_lens {
                    return Err(ERR_DEFLATE_HUFFMAN.to_string());
                }
                for _ in 0..repeat {
                    all_lens.push(prev);
                }
            }
            17 => {
                let repeat: usize = (reader.read_bits(3)? as usize) + 3;
                if all_lens.len() + repeat > total_lens {
                    return Err(ERR_DEFLATE_HUFFMAN.to_string());
                }
                all_lens.resize(all_lens.len() + repeat, 0);
            }
            18 => {
                let repeat: usize = (reader.read_bits(7)? as usize) + 11;
                if all_lens.len() + repeat > total_lens {
                    return Err(ERR_DEFLATE_HUFFMAN.to_string());
                }
                all_lens.resize(all_lens.len() + repeat, 0);
            }
            _ => return Err(ERR_DEFLATE_HUFFMAN.to_string()),
        }
    }
    let lit_table: DeflateHuffmanTable = DeflateHuffmanTable::from_code_lengths(&all_lens[..hlit])?;
    let dist_table: DeflateHuffmanTable =
        DeflateHuffmanTable::from_code_lengths(&all_lens[hlit..])?;
    Ok((lit_table, dist_table))
}

/// Decompresses a raw RFC 1951 DEFLATE stream returning output bytes and consumed byte count.
///
/// # Arguments
///
/// - `&[u8]` - Raw DEFLATE stream bytes.
///
/// # Returns
///
/// - `Result<(Vec<u8>, usize), String>` - Decompressed bytes and input bytes consumed.
fn inflate_deflate_with_consumed(input: &[u8]) -> Result<(Vec<u8>, usize), String> {
    let mut reader: DeflateBitReader<'_> = DeflateBitReader::new(input);
    let mut output: Vec<u8> = Vec::with_capacity(input.len().saturating_mul(2));
    loop {
        let is_final: u32 = reader.read_bits(1)?;
        let block_type: u32 = reader.read_bits(2)?;
        match block_type {
            0 => {
                reader.align_to_byte();
                let len_lo: u16 = u16::from(reader.read_aligned_byte()?);
                let len_hi: u16 = u16::from(reader.read_aligned_byte()?);
                let nlen_lo: u16 = u16::from(reader.read_aligned_byte()?);
                let nlen_hi: u16 = u16::from(reader.read_aligned_byte()?);
                let block_len: u16 = len_lo | (len_hi << 8);
                let block_nlen: u16 = nlen_lo | (nlen_hi << 8);
                if block_len != !block_nlen {
                    return Err(ERR_DEFLATE_INVALID.to_string());
                }
                let copy_len: usize = usize::from(block_len);
                if output.len().saturating_add(copy_len) > IMAGE_MAX_DECOMPRESSED_BYTES {
                    return Err(ERR_DEFLATE_OVERFLOW.to_string());
                }
                for _ in 0..copy_len {
                    output.push(reader.read_aligned_byte()?);
                }
            }
            1 | 2 => {
                let (lit_table, dist_table): (DeflateHuffmanTable, DeflateHuffmanTable) =
                    if block_type == 1 {
                        build_fixed_deflate_tables()?
                    } else {
                        decode_dynamic_deflate_tables(&mut reader)?
                    };
                loop {
                    let symbol: u16 = lit_table.decode(&mut reader)?;
                    if symbol < 256 {
                        if output.len() >= IMAGE_MAX_DECOMPRESSED_BYTES {
                            return Err(ERR_DEFLATE_OVERFLOW.to_string());
                        }
                        output.push(symbol as u8);
                    } else if symbol == 256 {
                        break;
                    } else if symbol <= 285 {
                        let len_slot: usize = (symbol - 257) as usize;
                        let extra_len: usize =
                            reader.read_bits(DEFLATE_LENGTH_EXTRA[len_slot])? as usize;
                        let match_len: usize = DEFLATE_LENGTH_BASE[len_slot] + extra_len;
                        let dist_sym: u16 = dist_table.decode(&mut reader)?;
                        if dist_sym >= 30 {
                            return Err(ERR_DEFLATE_DISTANCE.to_string());
                        }
                        let dist_slot: usize = dist_sym as usize;
                        let extra_dist: usize =
                            reader.read_bits(DEFLATE_DIST_EXTRA[dist_slot])? as usize;
                        let distance: usize = DEFLATE_DIST_BASE[dist_slot] + extra_dist;
                        if distance == 0 || distance > output.len() {
                            return Err(ERR_DEFLATE_DISTANCE.to_string());
                        }
                        if output.len().saturating_add(match_len) > IMAGE_MAX_DECOMPRESSED_BYTES {
                            return Err(ERR_DEFLATE_OVERFLOW.to_string());
                        }
                        for _ in 0..match_len {
                            let src_byte: u8 = output[output.len() - distance];
                            output.push(src_byte);
                        }
                    } else {
                        return Err(ERR_DEFLATE_INVALID.to_string());
                    }
                }
            }
            _ => return Err(ERR_DEFLATE_INVALID.to_string()),
        }
        if is_final != 0 {
            break;
        }
    }
    let consumed: usize = reader.consumed_bytes();
    Ok((output, consumed))
}

/// Decompresses a raw RFC 1951 DEFLATE byte stream.
///
/// # Arguments
///
/// - `&[u8]` - Raw DEFLATE bitstream.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decompressed bytes or error.
pub(crate) fn inflate_deflate_raw(input: &[u8]) -> Result<Vec<u8>, String> {
    let (out, _): (Vec<u8>, usize) = inflate_deflate_with_consumed(input)?;
    Ok(out)
}

/// Decompresses an RFC 1950 zlib stream and validates its header and Adler-32 checksum.
///
/// # Arguments
///
/// - `&[u8]` - Zlib-wrapped compressed bytes.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decompressed bytes or container/checksum error.
pub(crate) fn inflate_zlib(input: &[u8]) -> Result<Vec<u8>, String> {
    if input.len() < 6 {
        return Err(ERR_ZLIB_INVALID.to_string());
    }
    let cmf: u8 = input[0];
    let flg: u8 = input[1];
    let method: u8 = cmf & 0x0F;
    let check_sum: u16 = (u16::from(cmf) << 8) | u16::from(flg);
    if method != 8 || !check_sum.is_multiple_of(31) {
        return Err(ERR_ZLIB_INVALID.to_string());
    }
    let has_dict: bool = (flg & 0x20) != 0;
    let payload_start: usize = if has_dict { 6 } else { 2 };
    if input.len() < payload_start + 4 {
        return Err(ERR_ZLIB_INVALID.to_string());
    }
    let (decoded, consumed): (Vec<u8>, usize) =
        inflate_deflate_with_consumed(&input[payload_start..])?;
    let adler_offset: usize = payload_start.saturating_add(consumed);
    if adler_offset + 4 <= input.len() {
        let expected: u32 = u32::from_be_bytes([
            input[adler_offset],
            input[adler_offset + 1],
            input[adler_offset + 2],
            input[adler_offset + 3],
        ]);
        let actual: u32 = compute_adler32(&decoded);
        if expected != actual {
            return Err(ERR_ZLIB_INVALID.to_string());
        }
    }
    Ok(decoded)
}

/// Decompresses an RFC 1952 gzip byte stream and verifies its CRC-32 trailer.
///
/// # Arguments
///
/// - `&[u8]` - Gzip-compressed byte stream.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decompressed bytes or error.
pub(crate) fn inflate_gzip(input: &[u8]) -> Result<Vec<u8>, String> {
    if input.len() < 18 || input[0..2] != GZIP_SIGNATURE || input[2] != 8 {
        return Err(ERR_GZIP_INVALID.to_string());
    }
    let flags: u8 = input[3];
    let mut pos: usize = 10;
    if (flags & 0x04) != 0 {
        if pos + 2 > input.len() {
            return Err(ERR_GZIP_INVALID.to_string());
        }
        let extra_len: usize = usize::from(u16::from_le_bytes([input[pos], input[pos + 1]]));
        pos = pos.saturating_add(2).saturating_add(extra_len);
    }
    if (flags & 0x08) != 0 {
        while pos < input.len() && input[pos] != 0 {
            pos += 1;
        }
        pos = pos.saturating_add(1);
    }
    if (flags & 0x10) != 0 {
        while pos < input.len() && input[pos] != 0 {
            pos += 1;
        }
        pos = pos.saturating_add(1);
    }
    if (flags & 0x02) != 0 {
        pos = pos.saturating_add(2);
    }
    if pos + 8 > input.len() {
        return Err(ERR_GZIP_INVALID.to_string());
    }
    let (decoded, consumed): (Vec<u8>, usize) = inflate_deflate_with_consumed(&input[pos..])?;
    let trailer_pos: usize = pos.saturating_add(consumed);
    if trailer_pos + 8 <= input.len() {
        let expected_crc: u32 = u32::from_le_bytes([
            input[trailer_pos],
            input[trailer_pos + 1],
            input[trailer_pos + 2],
            input[trailer_pos + 3],
        ]);
        let expected_isize: u32 = u32::from_le_bytes([
            input[trailer_pos + 4],
            input[trailer_pos + 5],
            input[trailer_pos + 6],
            input[trailer_pos + 7],
        ]);
        if compute_crc32(&decoded) != expected_crc || (decoded.len() as u32) != expected_isize {
            return Err(ERR_GZIP_INVALID.to_string());
        }
    }
    Ok(decoded)
}

/// Evaluates the PNG Paeth predictor byte from left, above, and upper-left neighbors.
///
/// # Arguments
///
/// - `u8` - Left reconstructed byte.
/// - `u8` - Above reconstructed byte.
/// - `u8` - Upper-left reconstructed byte.
///
/// # Returns
///
/// - `u8` - Predicted byte value.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
fn png_paeth_predictor(left: u8, above: u8, upper_left: u8) -> u8 {
    let left_i: i32 = i32::from(left);
    let above_i: i32 = i32::from(above);
    let upper_i: i32 = i32::from(upper_left);
    let est: i32 = left_i + above_i - upper_i;
    let dist_left: i32 = (est - left_i).abs();
    let dist_above: i32 = (est - above_i).abs();
    let dist_upper: i32 = (est - upper_i).abs();
    if dist_left <= dist_above && dist_left <= dist_upper {
        left
    } else if dist_above <= dist_upper {
        above
    } else {
        upper_left
    }
}

/// Reverses one PNG scanline filter in place into `recon`.
///
/// # Arguments
///
/// - `u8` - PNG filter method (`0..=4`).
/// - `&[u8]` - Filtered scanline bytes (without filter type byte).
/// - `&[u8]` - Previous reconstructed scanline bytes (empty for first row).
/// - `usize` - Filter byte stride (`max(1, bits_per_pixel / 8)`).
/// - `&mut [u8]` - Destination reconstructed scanline buffer.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` or invalid filter error.
fn png_unfilter_row(
    filter_type: u8,
    raw: &[u8],
    prev: &[u8],
    stride: usize,
    recon: &mut [u8],
) -> Result<(), String> {
    match filter_type {
        0 => {
            recon.copy_from_slice(raw);
        }
        1 => {
            for idx in 0..raw.len() {
                let left: u8 = if idx >= stride {
                    recon[idx - stride]
                } else {
                    0
                };
                recon[idx] = raw[idx].wrapping_add(left);
            }
        }
        2 => {
            for idx in 0..raw.len() {
                let above: u8 = prev.get(idx).copied().unwrap_or(0);
                recon[idx] = raw[idx].wrapping_add(above);
            }
        }
        3 => {
            for idx in 0..raw.len() {
                let left: u16 = if idx >= stride {
                    u16::from(recon[idx - stride])
                } else {
                    0
                };
                let above: u16 = u16::from(prev.get(idx).copied().unwrap_or(0));
                let avg: u8 = ((left + above) >> 1) as u8;
                recon[idx] = raw[idx].wrapping_add(avg);
            }
        }
        4 => {
            for idx in 0..raw.len() {
                let left: u8 = if idx >= stride {
                    recon[idx - stride]
                } else {
                    0
                };
                let above: u8 = prev.get(idx).copied().unwrap_or(0);
                let upper_left: u8 = if idx >= stride {
                    prev.get(idx - stride).copied().unwrap_or(0)
                } else {
                    0
                };
                recon[idx] = raw[idx].wrapping_add(png_paeth_predictor(left, above, upper_left));
            }
        }
        _ => return Err(ERR_PNG_FILTER.to_string()),
    }
    Ok(())
}

/// Scales a sub-byte PNG sample (`1`, `2`, or `4` bit) linearly to `0..=255`.
///
/// # Arguments
///
/// - `u8` - Raw bit sample.
/// - `u8` - Source bit depth (`1`, `2`, `4`, or `8`).
///
/// # Returns
///
/// - `u8` - Expanded 8-bit intensity value.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
fn png_scale_sample(sample: u8, bit_depth: u8) -> u8 {
    match bit_depth {
        1 => {
            if sample != 0 {
                255
            } else {
                0
            }
        }
        2 => sample * 85,
        4 => sample * 17,
        _ => sample,
    }
}

/// Extracts a sub-byte or 8-bit sample at `index` from a reconstructed PNG scanline.
///
/// # Arguments
///
/// - `&[u8]` - Reconstructed scanline bytes.
/// - `usize` - Sample index along the scanline.
/// - `u8` - Bit depth (`1`, `2`, `4`, or `8`).
///
/// # Returns
///
/// - `u8` - Extracted sample value.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
fn png_read_subbyte(row: &[u8], index: usize, bit_depth: u8) -> u8 {
    match bit_depth {
        1 => {
            let byte_val: u8 = row[index >> 3];
            (byte_val >> (7 - (index & 7))) & 1
        }
        2 => {
            let byte_val: u8 = row[index >> 2];
            (byte_val >> (6 - ((index & 3) * 2))) & 3
        }
        4 => {
            let byte_val: u8 = row[index >> 1];
            if (index & 1) == 0 {
                (byte_val >> 4) & 0x0F
            } else {
                byte_val & 0x0F
            }
        }
        _ => row[index],
    }
}

/// Converts a single reconstructed PNG scanline pixel at `col` into RGBA8.
///
/// # Arguments
///
/// - `&[u8]` - Reconstructed scanline bytes.
/// - `usize` - Pixel column inside the scanline.
/// - `u8` - PNG color type (`0`, `2`, `3`, `4`, `6`).
/// - `u8` - PNG bit depth (`1`, `2`, `4`, `8`, `16`).
/// - `&[[u8; 3]]` - Optional PLTE RGB palette entries.
/// - `&[u8]` - Optional raw tRNS chunk payload.
///
/// # Returns
///
/// - `[u8; 4]` - Decoded RGBA8 pixel.
#[must_use]
fn png_pixel_to_rgba(
    row: &[u8],
    col: usize,
    color_type: u8,
    bit_depth: u8,
    palette: &[[u8; 3]],
    trns: &[u8],
) -> [u8; 4] {
    match color_type {
        0 => {
            if bit_depth == 16 {
                let offset: usize = col * 2;
                let raw16: u16 = u16::from_be_bytes([row[offset], row[offset + 1]]);
                let gray: u8 = (raw16 >> 8) as u8;
                let transparent: bool =
                    trns.len() >= 2 && u16::from_be_bytes([trns[0], trns[1]]) == raw16;
                [gray, gray, gray, if transparent { 0 } else { 255 }]
            } else {
                let sample: u8 = png_read_subbyte(row, col, bit_depth);
                let gray: u8 = png_scale_sample(sample, bit_depth);
                let transparent: bool =
                    trns.len() >= 2 && u16::from_be_bytes([trns[0], trns[1]]) == u16::from(sample);
                [gray, gray, gray, if transparent { 0 } else { 255 }]
            }
        }
        2 => {
            if bit_depth == 16 {
                let offset: usize = col * 6;
                let red16: u16 = u16::from_be_bytes([row[offset], row[offset + 1]]);
                let green16: u16 = u16::from_be_bytes([row[offset + 2], row[offset + 3]]);
                let blue16: u16 = u16::from_be_bytes([row[offset + 4], row[offset + 5]]);
                let transparent: bool = trns.len() >= 6
                    && u16::from_be_bytes([trns[0], trns[1]]) == red16
                    && u16::from_be_bytes([trns[2], trns[3]]) == green16
                    && u16::from_be_bytes([trns[4], trns[5]]) == blue16;
                [
                    (red16 >> 8) as u8,
                    (green16 >> 8) as u8,
                    (blue16 >> 8) as u8,
                    if transparent { 0 } else { 255 },
                ]
            } else {
                let offset: usize = col * 3;
                let red: u8 = row[offset];
                let green: u8 = row[offset + 1];
                let blue: u8 = row[offset + 2];
                let transparent: bool = trns.len() >= 6
                    && u16::from_be_bytes([trns[0], trns[1]]) == u16::from(red)
                    && u16::from_be_bytes([trns[2], trns[3]]) == u16::from(green)
                    && u16::from_be_bytes([trns[4], trns[5]]) == u16::from(blue);
                [red, green, blue, if transparent { 0 } else { 255 }]
            }
        }
        3 => {
            let idx: usize = usize::from(png_read_subbyte(row, col, bit_depth));
            let rgb: [u8; 3] = palette.get(idx).copied().unwrap_or([0, 0, 0]);
            let alpha: u8 = trns.get(idx).copied().unwrap_or(255);
            [rgb[0], rgb[1], rgb[2], alpha]
        }
        4 => {
            if bit_depth == 16 {
                let offset: usize = col * 4;
                let gray: u8 = row[offset];
                let alpha: u8 = row[offset + 2];
                [gray, gray, gray, alpha]
            } else {
                let offset: usize = col * 2;
                let gray: u8 = row[offset];
                let alpha: u8 = row[offset + 1];
                [gray, gray, gray, alpha]
            }
        }
        6 => {
            if bit_depth == 16 {
                let offset: usize = col * 8;
                [
                    row[offset],
                    row[offset + 2],
                    row[offset + 4],
                    row[offset + 6],
                ]
            } else {
                let offset: usize = col * 4;
                [
                    row[offset],
                    row[offset + 1],
                    row[offset + 2],
                    row[offset + 3],
                ]
            }
        }
        _ => [0, 0, 0, 255],
    }
}

/// Decodes a complete PNG byte stream (IHDR/PLTE/tRNS/IDAT/IEND, filters 0..4, 1/2/4/8/16-bit, Adam7) into RGBA8.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.png` file bytes.
///
/// # Returns
///
/// - `Result<DecodedRgbaImage, String>` - Decoded RGBA8 image or parse/decompression error.
pub(crate) fn decode_png_rgba(bytes: &[u8]) -> Result<DecodedRgbaImage, String> {
    if bytes.len() < 33 || bytes[0..8] != PNG_SIGNATURE {
        return Err(ERR_PNG_INVALID.to_string());
    }
    let mut cursor: usize = 8;
    let mut width: u32 = 0;
    let mut height: u32 = 0;
    let mut bit_depth: u8 = 0;
    let mut color_type: u8 = 0;
    let mut interlace: u8 = 0;
    let mut saw_ihdr: bool = false;
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut idat: Vec<u8> = Vec::new();
    while cursor + 12 <= bytes.len() {
        let chunk_len: usize = u32::from_be_bytes([
            bytes[cursor],
            bytes[cursor + 1],
            bytes[cursor + 2],
            bytes[cursor + 3],
        ]) as usize;
        let chunk_type: [u8; 4] = [
            bytes[cursor + 4],
            bytes[cursor + 5],
            bytes[cursor + 6],
            bytes[cursor + 7],
        ];
        let data_start: usize = cursor + 8;
        let data_end: usize = data_start.saturating_add(chunk_len);
        if data_end.saturating_add(4) > bytes.len() {
            return Err(ERR_PNG_INVALID.to_string());
        }
        let payload: &[u8] = &bytes[data_start..data_end];
        if chunk_type == PNG_CHUNK_IHDR {
            if chunk_len != 13 {
                return Err(ERR_PNG_INVALID.to_string());
            }
            width = u32::from_be_bytes([payload[0], payload[1], payload[2], payload[3]]);
            height = u32::from_be_bytes([payload[4], payload[5], payload[6], payload[7]]);
            bit_depth = payload[8];
            color_type = payload[9];
            let compression: u8 = payload[10];
            let filter_method: u8 = payload[11];
            interlace = payload[12];
            if width == 0
                || height == 0
                || width > IMAGE_MAX_DIMENSION
                || height > IMAGE_MAX_DIMENSION
                || compression != 0
                || filter_method != 0
                || interlace > 1
            {
                return Err(ERR_PNG_INVALID.to_string());
            }
            saw_ihdr = true;
        } else if chunk_type == PNG_CHUNK_PLTE {
            if !chunk_len.is_multiple_of(3) {
                return Err(ERR_PNG_INVALID.to_string());
            }
            palette.clear();
            for entry in payload.as_chunks::<3>().0 {
                palette.push(*entry);
            }
        } else if chunk_type == PNG_CHUNK_TRNS {
            trns.clear();
            trns.extend_from_slice(payload);
        } else if chunk_type == PNG_CHUNK_IDAT {
            idat.extend_from_slice(payload);
        } else if chunk_type == PNG_CHUNK_IEND {
            break;
        }
        cursor = data_end + 4;
    }
    if !saw_ihdr || idat.is_empty() {
        return Err(ERR_PNG_INVALID.to_string());
    }
    let samples_per_pixel: usize = match (color_type, bit_depth) {
        (0, 1 | 2 | 4 | 8 | 16) => 1,
        (2, 8 | 16) => 3,
        (3, 1 | 2 | 4 | 8) => 1,
        (4, 8 | 16) => 2,
        (6, 8 | 16) => 4,
        _ => return Err(ERR_PNG_UNSUPPORTED.to_string()),
    };
    let bits_per_pixel: usize = samples_per_pixel * usize::from(bit_depth);
    let filter_stride: usize = (bits_per_pixel / 8).max(1);
    let inflated: Vec<u8> = inflate_zlib(&idat)?;
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let mut rgba: Vec<u8> = vec![0u8; w_usize.saturating_mul(h_usize).saturating_mul(4)];
    if interlace == 0 {
        let row_bytes: usize = w_usize.saturating_mul(bits_per_pixel).div_ceil(8);
        let expected_len: usize = h_usize.saturating_mul(row_bytes + 1);
        if inflated.len() < expected_len {
            return Err(ERR_PNG_INVALID.to_string());
        }
        let mut prev_row: Vec<u8> = vec![0u8; row_bytes];
        let mut cur_row: Vec<u8> = vec![0u8; row_bytes];
        for row_idx in 0..h_usize {
            let src_start: usize = row_idx * (row_bytes + 1);
            let filter_type: u8 = inflated[src_start];
            let raw_slice: &[u8] = &inflated[(src_start + 1)..(src_start + 1 + row_bytes)];
            let prev_slice: &[u8] = if row_idx == 0 { &[] } else { &prev_row };
            png_unfilter_row(
                filter_type,
                raw_slice,
                prev_slice,
                filter_stride,
                &mut cur_row,
            )?;
            let dst_row_off: usize = row_idx * w_usize * 4;
            for col_idx in 0..w_usize {
                let px: [u8; 4] =
                    png_pixel_to_rgba(&cur_row, col_idx, color_type, bit_depth, &palette, &trns);
                let dst: usize = dst_row_off + col_idx * 4;
                rgba[dst..dst + 4].copy_from_slice(&px);
            }
            swap(&mut prev_row, &mut cur_row);
        }
    } else {
        let mut src_cursor: usize = 0;
        for pass_idx in 0..7usize {
            let start_x: usize = PNG_ADAM7_START_X[pass_idx];
            let start_y: usize = PNG_ADAM7_START_Y[pass_idx];
            let step_x: usize = PNG_ADAM7_STEP_X[pass_idx];
            let step_y: usize = PNG_ADAM7_STEP_Y[pass_idx];
            if start_x >= w_usize || start_y >= h_usize {
                continue;
            }
            let pass_w: usize = (w_usize - start_x).div_ceil(step_x);
            let pass_h: usize = (h_usize - start_y).div_ceil(step_y);
            let row_bytes: usize = pass_w.saturating_mul(bits_per_pixel).div_ceil(8);
            let mut prev_row: Vec<u8> = vec![0u8; row_bytes];
            let mut cur_row: Vec<u8> = vec![0u8; row_bytes];
            for pass_y in 0..pass_h {
                if src_cursor + 1 + row_bytes > inflated.len() {
                    return Err(ERR_PNG_INVALID.to_string());
                }
                let filter_type: u8 = inflated[src_cursor];
                let raw_slice: &[u8] = &inflated[(src_cursor + 1)..(src_cursor + 1 + row_bytes)];
                src_cursor += 1 + row_bytes;
                let prev_slice: &[u8] = if pass_y == 0 { &[] } else { &prev_row };
                png_unfilter_row(
                    filter_type,
                    raw_slice,
                    prev_slice,
                    filter_stride,
                    &mut cur_row,
                )?;
                let dst_y: usize = start_y + pass_y * step_y;
                for pass_x in 0..pass_w {
                    let dst_x: usize = start_x + pass_x * step_x;
                    let px: [u8; 4] =
                        png_pixel_to_rgba(&cur_row, pass_x, color_type, bit_depth, &palette, &trns);
                    let dst: usize = (dst_y * w_usize + dst_x) * 4;
                    rgba[dst..dst + 4].copy_from_slice(&px);
                }
                swap(&mut prev_row, &mut cur_row);
            }
        }
    }
    Ok(DecodedRgbaImage {
        width,
        height,
        pixels: rgba,
        format: DecodedImageFormat::Png,
    })
}

/// Appends a framed PNG chunk (`length`, `chunk_type`, `payload`, `crc32`) into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination PNG output byte vector.
/// - `[u8; 4]` - Four-byte ASCII chunk tag.
/// - `&[u8]` - Chunk payload bytes.
fn append_png_chunk(out: &mut Vec<u8>, chunk_type: [u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let crc_start: usize = out.len();
    out.extend_from_slice(&chunk_type);
    out.extend_from_slice(payload);
    let crc: u32 = compute_crc32(&out[crc_start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

/// Encodes an RGBA8 image into a spec-compliant PNG byte vector using uncompressed zlib blocks.
///
/// # Arguments
///
/// - `u32` - Image width in pixels.
/// - `u32` - Image height in pixels.
/// - `&[u8]` - Packed RGBA8 pixels (`width * height * 4` bytes).
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Encoded PNG bytes or validation error.
pub(crate) fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let expected: usize = w_usize.saturating_mul(h_usize).saturating_mul(4);
    if width == 0 || height == 0 || rgba.len() != expected {
        return Err(ERR_PNG_ENCODE_ARGS.to_string());
    }
    let row_bytes: usize = w_usize * 4;
    let mut raw_scanlines: Vec<u8> = Vec::with_capacity(h_usize * (row_bytes + 1));
    for row_idx in 0..h_usize {
        raw_scanlines.push(0);
        let row_start: usize = row_idx * row_bytes;
        raw_scanlines.extend_from_slice(&rgba[row_start..(row_start + row_bytes)]);
    }
    let mut zlib_stream: Vec<u8> = Vec::with_capacity(raw_scanlines.len() + 64);
    zlib_stream.push(0x78);
    zlib_stream.push(0x01);
    let max_block: usize = 65_535;
    let mut offset: usize = 0;
    while offset < raw_scanlines.len() {
        let end: usize = (offset + max_block).min(raw_scanlines.len());
        let is_last: u8 = u8::from(end == raw_scanlines.len());
        let block_len: u16 = (end - offset) as u16;
        let block_nlen: u16 = !block_len;
        zlib_stream.push(is_last);
        zlib_stream.extend_from_slice(&block_len.to_le_bytes());
        zlib_stream.extend_from_slice(&block_nlen.to_le_bytes());
        zlib_stream.extend_from_slice(&raw_scanlines[offset..end]);
        offset = end;
    }
    let adler: u32 = compute_adler32(&raw_scanlines);
    zlib_stream.extend_from_slice(&adler.to_be_bytes());
    let mut out: Vec<u8> = Vec::with_capacity(zlib_stream.len() + 64);
    out.extend_from_slice(&PNG_SIGNATURE);
    let mut ihdr: [u8; 13] = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = 6;
    append_png_chunk(&mut out, PNG_CHUNK_IHDR, &ihdr);
    append_png_chunk(&mut out, PNG_CHUNK_IDAT, &zlib_stream);
    append_png_chunk(&mut out, PNG_CHUNK_IEND, &[]);
    Ok(out)
}

/// Evaluates the separable 2D 8x8 inverse DCT producing level-shifted pixel values in `[0, 255]`.
///
/// # Arguments
///
/// - `&[f32; 64]` - Dequantized natural-order frequency coefficients.
///
/// # Returns
///
/// - `[u8; 64]` - Reconstructed 8x8 spatial pixel block.
#[must_use]
fn jpeg_idct_8x8(coeffs: &[f32; 64]) -> [u8; 64] {
    let mut temp: [f32; 64] = [0.0; 64];
    for row in 0..8usize {
        for col in 0..8usize {
            let mut sum: f32 = 0.0;
            for freq_u in 0..8usize {
                sum += coeffs[row * 8 + freq_u] * JPEG_DCT_BASIS[freq_u][col];
            }
            temp[row * 8 + col] = sum;
        }
    }
    let mut out: [u8; 64] = [0u8; 64];
    for row in 0..8usize {
        for col in 0..8usize {
            let mut sum: f32 = 0.0;
            for freq_v in 0..8usize {
                sum += temp[freq_v * 8 + col] * JPEG_DCT_BASIS[freq_v][row];
            }
            out[row * 8 + col] = (sum + 128.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// Evaluates the separable 2D 8x8 forward DCT on level-shifted pixel values in `[-128.0, 127.0]`.
///
/// # Arguments
///
/// - `&[f32; 64]` - Level-shifted 8x8 spatial pixel samples.
///
/// # Returns
///
/// - `[f32; 64]` - Natural-order 8x8 DCT frequency coefficients.
#[must_use]
fn jpeg_fdct_8x8(spatial: &[f32; 64]) -> [f32; 64] {
    let mut temp: [f32; 64] = [0.0; 64];
    for row in 0..8usize {
        for freq_u in 0..8usize {
            let mut sum: f32 = 0.0;
            for col in 0..8usize {
                sum += spatial[row * 8 + col] * JPEG_DCT_BASIS[freq_u][col];
            }
            temp[row * 8 + freq_u] = sum;
        }
    }
    let mut coeffs: [f32; 64] = [0.0; 64];
    for freq_v in 0..8usize {
        for freq_u in 0..8usize {
            let mut sum: f32 = 0.0;
            for row in 0..8usize {
                sum += temp[row * 8 + freq_u] * JPEG_DCT_BASIS[freq_v][row];
            }
            coeffs[freq_v * 8 + freq_u] = sum;
        }
    }
    coeffs
}

/// Decodes a single 8x8 Huffman-coded JPEG block into spatial samples.
///
/// # Arguments
///
/// - `&mut JpegBitReader<'_>` - Active JPEG entropy reader.
/// - `&JpegHuffmanTable` - DC Huffman table.
/// - `&JpegHuffmanTable` - AC Huffman table.
/// - `&[u16; 64]` - Quantization table in zigzag order.
/// - `&mut i32` - Component running DC predictor.
///
/// # Returns
///
/// - `Result<[u8; 64], String>` - Decoded 8x8 spatial samples.
fn jpeg_decode_block(
    reader: &mut JpegBitReader<'_>,
    dc_table: &JpegHuffmanTable,
    ac_table: &JpegHuffmanTable,
    quant_zz: &[u16; 64],
    dc_pred: &mut i32,
) -> Result<[u8; 64], String> {
    let mut coeffs: [f32; 64] = [0.0; 64];
    let dc_cat: u8 = dc_table.decode(reader)?;
    let dc_diff: i32 = reader.receive_extend(dc_cat)?;
    *dc_pred += dc_diff;
    coeffs[0] = (*dc_pred as f32) * f32::from(quant_zz[0]);
    let mut zz_idx: usize = 1;
    while zz_idx < 64 {
        let rs: u8 = ac_table.decode(reader)?;
        if rs == 0 {
            break;
        }
        let run: usize = usize::from(rs >> 4);
        let cat: u8 = rs & 0x0F;
        if cat == 0 {
            if run == 15 {
                zz_idx += 16;
                continue;
            }
            break;
        }
        zz_idx += run;
        if zz_idx >= 64 {
            return Err(ERR_JPEG_INVALID.to_string());
        }
        let ac_val: i32 = reader.receive_extend(cat)?;
        let nat_idx: usize = JPEG_ZIGZAG_TO_NATURAL[zz_idx];
        coeffs[nat_idx] = (ac_val as f32) * f32::from(quant_zz[zz_idx]);
        zz_idx += 1;
    }
    Ok(jpeg_idct_8x8(&coeffs))
}

/// Decodes a Baseline Sequential JPEG (`SOF0`) byte stream into packed RGBA8 pixels.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.jpg` / `.jpeg` file bytes.
///
/// # Returns
///
/// - `Result<DecodedRgbaImage, String>` - Decoded RGBA8 image or parse error.
pub(crate) fn decode_jpeg_rgba(bytes: &[u8]) -> Result<DecodedRgbaImage, String> {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return Err(ERR_JPEG_INVALID.to_string());
    }
    let mut quant_tables: [[u16; 64]; 4] = [[1u16; 64]; 4];
    let mut dc_tables: [JpegHuffmanTable; 4] = [
        JpegHuffmanTable::default(),
        JpegHuffmanTable::default(),
        JpegHuffmanTable::default(),
        JpegHuffmanTable::default(),
    ];
    let mut ac_tables: [JpegHuffmanTable; 4] = [
        JpegHuffmanTable::default(),
        JpegHuffmanTable::default(),
        JpegHuffmanTable::default(),
        JpegHuffmanTable::default(),
    ];
    let mut components: Vec<JpegComponentSpec> = Vec::new();
    let mut width: u32 = 0;
    let mut height: u32 = 0;
    let mut restart_interval: u16 = 0;
    let mut pos: usize = 2;
    let mut scan_start: Option<usize> = None;
    while pos + 1 < bytes.len() {
        while pos < bytes.len() && bytes[pos] != 0xFF {
            pos += 1;
        }
        while pos < bytes.len() && bytes[pos] == 0xFF {
            pos += 1;
        }
        if pos >= bytes.len() {
            break;
        }
        let marker: u8 = bytes[pos];
        pos += 1;
        if marker == 0xD9 {
            break;
        }
        if marker == 0x00 || (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            continue;
        }
        if pos + 2 > bytes.len() {
            return Err(ERR_JPEG_INVALID.to_string());
        }
        let seg_len: usize = usize::from(u16::from_be_bytes([bytes[pos], bytes[pos + 1]]));
        if seg_len < 2 || pos + seg_len > bytes.len() {
            return Err(ERR_JPEG_INVALID.to_string());
        }
        let seg: &[u8] = &bytes[(pos + 2)..(pos + seg_len)];
        match marker {
            0xDB => {
                let mut cur: usize = 0;
                while cur < seg.len() {
                    let info: u8 = seg[cur];
                    cur += 1;
                    let precision: u8 = info >> 4;
                    let table_id: usize = usize::from(info & 0x0F);
                    if table_id >= 4 {
                        return Err(ERR_JPEG_INVALID.to_string());
                    }
                    if precision == 0 {
                        if cur + 64 > seg.len() {
                            return Err(ERR_JPEG_INVALID.to_string());
                        }
                        for idx in 0..64usize {
                            quant_tables[table_id][idx] = u16::from(seg[cur + idx]);
                        }
                        cur += 64;
                    } else {
                        if cur + 128 > seg.len() {
                            return Err(ERR_JPEG_INVALID.to_string());
                        }
                        for idx in 0..64usize {
                            quant_tables[table_id][idx] =
                                u16::from_be_bytes([seg[cur + idx * 2], seg[cur + idx * 2 + 1]]);
                        }
                        cur += 128;
                    }
                }
            }
            0xC0 | 0xC1 => {
                if seg.len() < 6 {
                    return Err(ERR_JPEG_INVALID.to_string());
                }
                let sample_bits: u8 = seg[0];
                if sample_bits != 8 {
                    return Err(ERR_JPEG_UNSUPPORTED.to_string());
                }
                height = u32::from(u16::from_be_bytes([seg[1], seg[2]]));
                width = u32::from(u16::from_be_bytes([seg[3], seg[4]]));
                let num_comp: usize = usize::from(seg[5]);
                if width == 0
                    || height == 0
                    || width > IMAGE_MAX_DIMENSION
                    || height > IMAGE_MAX_DIMENSION
                    || (num_comp != 1 && num_comp != 3)
                    || seg.len() < 6 + num_comp * 3
                {
                    return Err(ERR_JPEG_UNSUPPORTED.to_string());
                }
                components.clear();
                for idx in 0..num_comp {
                    let base: usize = 6 + idx * 3;
                    let comp_id: u8 = seg[base];
                    let samp: u8 = seg[base + 1];
                    let h_samp: u8 = samp >> 4;
                    let v_samp: u8 = samp & 0x0F;
                    let quant_id: u8 = seg[base + 2];
                    let h_invalid: bool = h_samp == 0 || h_samp > 4;
                    let v_invalid: bool = v_samp == 0 || v_samp > 4;
                    let samp_invalid: bool = h_invalid || v_invalid;
                    if samp_invalid || quant_id >= 4 {
                        return Err(ERR_JPEG_INVALID.to_string());
                    }
                    components.push(JpegComponentSpec {
                        id: comp_id,
                        h_samp,
                        v_samp,
                        quant_id,
                        dc_table_id: 0,
                        ac_table_id: 0,
                        dc_pred: 0,
                    });
                }
            }
            0xC2 => return Err(ERR_JPEG_UNSUPPORTED.to_string()),
            0xC4 => {
                let mut cur: usize = 0;
                while cur < seg.len() {
                    if cur + 17 > seg.len() {
                        return Err(ERR_JPEG_INVALID.to_string());
                    }
                    let info: u8 = seg[cur];
                    cur += 1;
                    let table_class: u8 = info >> 4;
                    let table_id: usize = usize::from(info & 0x0F);
                    if table_id >= 4 {
                        return Err(ERR_JPEG_INVALID.to_string());
                    }
                    let mut counts: [u8; 16] = [0u8; 16];
                    let mut total_vals: usize = 0;
                    for idx in 0..16usize {
                        counts[idx] = seg[cur + idx];
                        total_vals += usize::from(counts[idx]);
                    }
                    cur += 16;
                    if cur + total_vals > seg.len() {
                        return Err(ERR_JPEG_INVALID.to_string());
                    }
                    let values: Vec<u8> = seg[cur..(cur + total_vals)].to_vec();
                    cur += total_vals;
                    let built: JpegHuffmanTable = JpegHuffmanTable::from_dht(counts, values);
                    if table_class == 0 {
                        dc_tables[table_id] = built;
                    } else {
                        ac_tables[table_id] = built;
                    }
                }
            }
            0xDD => {
                if seg.len() >= 2 {
                    restart_interval = u16::from_be_bytes([seg[0], seg[1]]);
                }
            }
            0xDA => {
                if seg.is_empty() {
                    return Err(ERR_JPEG_INVALID.to_string());
                }
                let scan_comp_count: usize = usize::from(seg[0]);
                if seg.len() < 1 + scan_comp_count * 2 + 3 {
                    return Err(ERR_JPEG_INVALID.to_string());
                }
                for idx in 0..scan_comp_count {
                    let comp_id: u8 = seg[1 + idx * 2];
                    let td_ta: u8 = seg[2 + idx * 2];
                    let dc_id: u8 = td_ta >> 4;
                    let ac_id: u8 = td_ta & 0x0F;
                    if dc_id >= 4 || ac_id >= 4 {
                        return Err(ERR_JPEG_INVALID.to_string());
                    }
                    for comp in components.iter_mut() {
                        if comp.id == comp_id {
                            comp.dc_table_id = dc_id;
                            comp.ac_table_id = ac_id;
                        }
                    }
                }
                scan_start = Some(pos + seg_len);
                break;
            }
            _ => {}
        }
        pos += seg_len;
    }
    let Some(entropy_offset) = scan_start else {
        return Err(ERR_JPEG_INVALID.to_string());
    };
    if components.is_empty() || width == 0 || height == 0 {
        return Err(ERR_JPEG_INVALID.to_string());
    }
    let max_h: usize = components
        .iter()
        .map(|comp: &JpegComponentSpec| usize::from(comp.h_samp))
        .max()
        .unwrap_or(1);
    let max_v: usize = components
        .iter()
        .map(|comp: &JpegComponentSpec| usize::from(comp.v_samp))
        .max()
        .unwrap_or(1);
    let mcu_w: usize = max_h * 8;
    let mcu_h: usize = max_v * 8;
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let mcus_x: usize = w_usize.div_ceil(mcu_w);
    let mcus_y: usize = h_usize.div_ceil(mcu_h);
    let mut reader: JpegBitReader<'_> = JpegBitReader::new(bytes, entropy_offset);
    let mut rgba: Vec<u8> = vec![255u8; w_usize.saturating_mul(h_usize).saturating_mul(4)];
    let mut mcu_counter: u32 = 0;
    let mut comp_buffers: Vec<Vec<u8>> = components
        .iter()
        .map(|comp: &JpegComponentSpec| {
            vec![0u8; usize::from(comp.h_samp) * 8 * usize::from(comp.v_samp) * 8]
        })
        .collect();
    for mcu_y in 0..mcus_y {
        for mcu_x in 0..mcus_x {
            if restart_interval > 0
                && mcu_counter > 0
                && mcu_counter.is_multiple_of(u32::from(restart_interval))
            {
                reader.consume_restart_marker();
                for comp in components.iter_mut() {
                    comp.dc_pred = 0;
                }
            }
            for (comp_idx, comp) in components.iter_mut().enumerate() {
                let comp_h: usize = usize::from(comp.h_samp);
                let comp_v: usize = usize::from(comp.v_samp);
                let comp_stride: usize = comp_h * 8;
                let dc_tbl: &JpegHuffmanTable = &dc_tables[usize::from(comp.dc_table_id)];
                let ac_tbl: &JpegHuffmanTable = &ac_tables[usize::from(comp.ac_table_id)];
                let quant_tbl: &[u16; 64] = &quant_tables[usize::from(comp.quant_id)];
                let buf: &mut [u8] = &mut comp_buffers[comp_idx];
                for by in 0..comp_v {
                    for bx in 0..comp_h {
                        let block: [u8; 64] = jpeg_decode_block(
                            &mut reader,
                            dc_tbl,
                            ac_tbl,
                            quant_tbl,
                            &mut comp.dc_pred,
                        )?;
                        for row in 0..8usize {
                            let dst_off: usize = (by * 8 + row) * comp_stride + bx * 8;
                            buf[dst_off..(dst_off + 8)]
                                .copy_from_slice(&block[(row * 8)..(row * 8 + 8)]);
                        }
                    }
                }
            }
            let base_x: usize = mcu_x * mcu_w;
            let base_y: usize = mcu_y * mcu_h;
            let lim_y: usize = (base_y + mcu_h).min(h_usize);
            let lim_x: usize = (base_x + mcu_w).min(w_usize);
            for py in base_y..lim_y {
                let ly: usize = py - base_y;
                for px in base_x..lim_x {
                    let lx: usize = px - base_x;
                    let dst: usize = (py * w_usize + px) * 4;
                    if components.len() == 1 {
                        let c0: &JpegComponentSpec = &components[0];
                        let sy: usize = ly * usize::from(c0.v_samp) / max_v;
                        let sx: usize = lx * usize::from(c0.h_samp) / max_h;
                        let y_val: u8 = comp_buffers[0][sy * usize::from(c0.h_samp) * 8 + sx];
                        rgba[dst] = y_val;
                        rgba[dst + 1] = y_val;
                        rgba[dst + 2] = y_val;
                        rgba[dst + 3] = 255;
                    } else {
                        let cy: &JpegComponentSpec = &components[0];
                        let ccb: &JpegComponentSpec = &components[1];
                        let ccr: &JpegComponentSpec = &components[2];
                        let y_sy: usize = ly * usize::from(cy.v_samp) / max_v;
                        let y_sx: usize = lx * usize::from(cy.h_samp) / max_h;
                        let cb_sy: usize = ly * usize::from(ccb.v_samp) / max_v;
                        let cb_sx: usize = lx * usize::from(ccb.h_samp) / max_h;
                        let cr_sy: usize = ly * usize::from(ccr.v_samp) / max_v;
                        let cr_sx: usize = lx * usize::from(ccr.h_samp) / max_h;
                        let y_f: f32 =
                            f32::from(comp_buffers[0][y_sy * usize::from(cy.h_samp) * 8 + y_sx]);
                        let cb_f: f32 =
                            f32::from(comp_buffers[1][cb_sy * usize::from(ccb.h_samp) * 8 + cb_sx])
                                - 128.0;
                        let cr_f: f32 =
                            f32::from(comp_buffers[2][cr_sy * usize::from(ccr.h_samp) * 8 + cr_sx])
                                - 128.0;
                        rgba[dst] = (y_f + 1.402 * cr_f).round().clamp(0.0, 255.0) as u8;
                        rgba[dst + 1] = (y_f - 0.344_136 * cb_f - 0.714_136 * cr_f)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        rgba[dst + 2] = (y_f + 1.772 * cb_f).round().clamp(0.0, 255.0) as u8;
                        rgba[dst + 3] = 255;
                    }
                }
            }
            mcu_counter += 1;
        }
    }
    Ok(DecodedRgbaImage {
        width,
        height,
        pixels: rgba,
        format: DecodedImageFormat::Jpeg,
    })
}

/// Computes JPEG Huffman magnitude category (`0..=11`) and bit representation for a signed coefficient.
///
/// # Arguments
///
/// - `i32` - Signed quantized DCT coefficient.
///
/// # Returns
///
/// - `(u8, u32)` - Tuple `(bit_length, encoded_bits)`.
#[must_use]
fn jpeg_encode_magnitude(value: i32) -> (u8, u32) {
    if value == 0 {
        return (0, 0);
    }
    let abs_val: u32 = value.unsigned_abs();
    let bits: u8 = (32 - abs_val.leading_zeros()) as u8;
    let code: u32 = if value > 0 {
        abs_val
    } else {
        ((1u32 << bits) - 1) - abs_val
    };
    (bits, code)
}

/// Encodes one 8x8 spatial block into the JPEG entropy writer.
///
/// # Arguments
///
/// - `&mut JpegBitWriter` - Destination entropy writer.
/// - `&[f32; 64]` - Level-shifted 8x8 spatial samples.
/// - `&[u8; 64]` - Quantization table in natural order.
/// - `&JpegHuffmanEncodeTable` - DC Huffman encode table.
/// - `&JpegHuffmanEncodeTable` - AC Huffman encode table.
/// - `&mut i32` - Running DC predictor.
fn jpeg_encode_block(
    writer: &mut JpegBitWriter,
    spatial: &[f32; 64],
    quant_nat: &[u8; 64],
    dc_tbl: &JpegHuffmanEncodeTable,
    ac_tbl: &JpegHuffmanEncodeTable,
    dc_pred: &mut i32,
) {
    let dct: [f32; 64] = jpeg_fdct_8x8(spatial);
    let mut zz: [i32; 64] = [0i32; 64];
    for zz_idx in 0..64usize {
        let nat_idx: usize = JPEG_ZIGZAG_TO_NATURAL[zz_idx];
        let q: f32 = f32::from(quant_nat[nat_idx]).max(1.0);
        zz[zz_idx] = (dct[nat_idx] / q).round() as i32;
    }
    let dc_diff: i32 = zz[0] - *dc_pred;
    *dc_pred = zz[0];
    let (dc_bits, dc_code): (u8, u32) = jpeg_encode_magnitude(dc_diff);
    let dc_sym: usize = usize::from(dc_bits);
    writer.write_bits(u32::from(dc_tbl.codes[dc_sym]), dc_tbl.lengths[dc_sym]);
    writer.write_bits(dc_code, dc_bits);
    let mut zero_run: u8 = 0;
    for &coeff in zz.iter().skip(1) {
        if coeff == 0 {
            zero_run += 1;
        } else {
            while zero_run >= 16 {
                writer.write_bits(u32::from(ac_tbl.codes[0xF0]), ac_tbl.lengths[0xF0]);
                zero_run -= 16;
            }
            let (ac_bits, ac_code): (u8, u32) = jpeg_encode_magnitude(coeff);
            let ac_sym: usize = usize::from((zero_run << 4) | ac_bits);
            writer.write_bits(u32::from(ac_tbl.codes[ac_sym]), ac_tbl.lengths[ac_sym]);
            writer.write_bits(ac_code, ac_bits);
            zero_run = 0;
        }
    }
    if zero_run > 0 {
        writer.write_bits(u32::from(ac_tbl.codes[0x00]), ac_tbl.lengths[0x00]);
    }
}

/// Scales a standard quantization table by JPEG quality (`1..=100`).
///
/// # Arguments
///
/// - `&[u8; 64]` - Base Annex K quantization table.
/// - `u8` - Quality level (`1..=100`).
///
/// # Returns
///
/// - `[u8; 64]` - Quality-scaled quantization table.
#[must_use]
fn jpeg_scale_quant_table(base: &[u8; 64], quality: u8) -> [u8; 64] {
    let q_clamped: u32 = u32::from(quality.clamp(1, 100));
    let scale: u32 = if q_clamped < 50 {
        5000 / q_clamped
    } else {
        200 - q_clamped * 2
    };
    let mut out: [u8; 64] = [1u8; 64];
    for idx in 0..64usize {
        let val: u32 = (u32::from(base[idx]) * scale + 50) / 100;
        out[idx] = val.clamp(1, 255) as u8;
    }
    out
}

/// Appends a JPEG DHT segment into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination JPEG byte vector.
/// - `u8` - Class/slot byte (`(class << 4) | table_id`).
/// - `&[u8; 16]` - Code count array.
/// - `&[u8]` - Symbol array.
fn append_jpeg_dht(out: &mut Vec<u8>, tc_th: u8, bits: &[u8; 16], values: &[u8]) {
    let seg_len: u16 = (2 + 1 + 16 + values.len()) as u16;
    out.push(0xFF);
    out.push(0xC4);
    out.extend_from_slice(&seg_len.to_be_bytes());
    out.push(tc_th);
    out.extend_from_slice(bits);
    out.extend_from_slice(values);
}

/// Encodes an RGBA8 image into a spec-compliant 4:4:4 Baseline Sequential JPEG (`SOF0`) byte vector.
///
/// # Arguments
///
/// - `u32` - Image width in pixels.
/// - `u32` - Image height in pixels.
/// - `&[u8]` - Packed RGBA8 pixels (`width * height * 4` bytes).
/// - `u8` - Quality level (`1..=100`, e.g. `90`).
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Encoded JPEG bytes or validation error.
pub(crate) fn encode_jpeg_rgba(
    width: u32,
    height: u32,
    rgba: &[u8],
    quality: u8,
) -> Result<Vec<u8>, String> {
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let expected: usize = w_usize.saturating_mul(h_usize).saturating_mul(4);
    let w_invalid: bool = width == 0 || width > 65_535;
    let h_invalid: bool = height == 0 || height > 65_535;
    let dims_invalid: bool = w_invalid || h_invalid;
    if dims_invalid || rgba.len() != expected {
        return Err(ERR_JPEG_ENCODE_ARGS.to_string());
    }
    let q_luma: [u8; 64] = jpeg_scale_quant_table(&JPEG_STD_LUMA_QUANT, quality);
    let q_chroma: [u8; 64] = jpeg_scale_quant_table(&JPEG_STD_CHROMA_QUANT, quality);
    let dc_luma: JpegHuffmanEncodeTable =
        JpegHuffmanEncodeTable::from_spec(&JPEG_STD_DC_LUMA_BITS, &JPEG_STD_DC_LUMA_VALS);
    let dc_chroma: JpegHuffmanEncodeTable =
        JpegHuffmanEncodeTable::from_spec(&JPEG_STD_DC_CHROMA_BITS, &JPEG_STD_DC_CHROMA_VALS);
    let ac_luma: JpegHuffmanEncodeTable =
        JpegHuffmanEncodeTable::from_spec(&JPEG_STD_AC_LUMA_BITS, &JPEG_STD_AC_LUMA_VALS);
    let ac_chroma: JpegHuffmanEncodeTable =
        JpegHuffmanEncodeTable::from_spec(&JPEG_STD_AC_CHROMA_BITS, &JPEG_STD_AC_CHROMA_VALS);
    let mut out: Vec<u8> = Vec::with_capacity(expected / 2 + 512);
    out.extend_from_slice(&[0xFF, 0xD8]);
    for (slot, table) in [(0u8, &q_luma), (1u8, &q_chroma)] {
        out.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, slot]);
        for &nat_idx in JPEG_ZIGZAG_TO_NATURAL.iter() {
            out.push(table[nat_idx]);
        }
    }
    out.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
    out.extend_from_slice(&(height as u16).to_be_bytes());
    out.extend_from_slice(&(width as u16).to_be_bytes());
    out.extend_from_slice(&[3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1]);
    append_jpeg_dht(
        &mut out,
        0x00,
        &JPEG_STD_DC_LUMA_BITS,
        &JPEG_STD_DC_LUMA_VALS,
    );
    append_jpeg_dht(
        &mut out,
        0x01,
        &JPEG_STD_DC_CHROMA_BITS,
        &JPEG_STD_DC_CHROMA_VALS,
    );
    append_jpeg_dht(
        &mut out,
        0x10,
        &JPEG_STD_AC_LUMA_BITS,
        &JPEG_STD_AC_LUMA_VALS,
    );
    append_jpeg_dht(
        &mut out,
        0x11,
        &JPEG_STD_AC_CHROMA_BITS,
        &JPEG_STD_AC_CHROMA_VALS,
    );
    out.extend_from_slice(&[
        0xFF, 0xDA, 0x00, 0x0C, 3, 1, 0x00, 2, 0x11, 3, 0x11, 0x00, 0x3F, 0x00,
    ]);
    let mut writer: JpegBitWriter = JpegBitWriter::default();
    let mut dc_y: i32 = 0;
    let mut dc_cb: i32 = 0;
    let mut dc_cr: i32 = 0;
    let mcus_x: usize = w_usize.div_ceil(8);
    let mcus_y: usize = h_usize.div_ceil(8);
    for mcu_y in 0..mcus_y {
        for mcu_x in 0..mcus_x {
            let mut blk_y: [f32; 64] = [0.0; 64];
            let mut blk_cb: [f32; 64] = [0.0; 64];
            let mut blk_cr: [f32; 64] = [0.0; 64];
            for row in 0..8usize {
                let sy: usize = (mcu_y * 8 + row).min(h_usize - 1);
                for col in 0..8usize {
                    let sx: usize = (mcu_x * 8 + col).min(w_usize - 1);
                    let src: usize = (sy * w_usize + sx) * 4;
                    let r_f: f32 = f32::from(rgba[src]);
                    let g_f: f32 = f32::from(rgba[src + 1]);
                    let b_f: f32 = f32::from(rgba[src + 2]);
                    let idx: usize = row * 8 + col;
                    blk_y[idx] = 0.299 * r_f + 0.587 * g_f + 0.114 * b_f - 128.0;
                    blk_cb[idx] = -0.168_736 * r_f - 0.331_264 * g_f + 0.5 * b_f;
                    blk_cr[idx] = 0.5 * r_f - 0.418_688 * g_f - 0.081_312 * b_f;
                }
            }
            jpeg_encode_block(&mut writer, &blk_y, &q_luma, &dc_luma, &ac_luma, &mut dc_y);
            jpeg_encode_block(
                &mut writer,
                &blk_cb,
                &q_chroma,
                &dc_chroma,
                &ac_chroma,
                &mut dc_cb,
            );
            jpeg_encode_block(
                &mut writer,
                &blk_cr,
                &q_chroma,
                &dc_chroma,
                &ac_chroma,
                &mut dc_cr,
            );
        }
    }
    writer.flush_ones();
    out.extend_from_slice(&writer.out);
    out.extend_from_slice(&[0xFF, 0xD9]);
    Ok(out)
}

/// Converts an IEEE 754 binary16 half-float bit pattern into `f32`.
///
/// # Arguments
///
/// - `u16` - Raw 16-bit half-float bit pattern.
///
/// # Returns
///
/// - `f32` - Equivalent single-precision floating-point value.
#[must_use]
pub(crate) fn f16_bits_to_f32(half_bits: u16) -> f32 {
    let sign: u32 = u32::from(half_bits & 0x8000) << 16;
    let exp: u32 = u32::from((half_bits >> 10) & 0x1F);
    let mant: u32 = u32::from(half_bits & 0x03FF);
    let bits32: u32 = if exp == 0 {
        if mant == 0 {
            sign
        } else {
            let mut shift: u32 = 0;
            let mut sub: u32 = mant;
            while (sub & 0x0400) == 0 {
                sub <<= 1;
                shift += 1;
            }
            let exp32: u32 = 127 - 15 - shift;
            let mant32: u32 = (sub & 0x03FF) << 13;
            sign | (exp32 << 23) | mant32
        }
    } else if exp == 31 {
        let base: u32 = sign | 0x7F80_0000;
        base | (mant << 13)
    } else {
        let exp32: u32 = exp + (127 - 15);
        let base: u32 = sign | (exp32 << 23);
        base | (mant << 13)
    };
    f32::from_bits(bits32)
}

/// Converts a single-precision `f32` into an IEEE 754 binary16 half-float bit pattern.
///
/// # Arguments
///
/// - `f32` - Source single-precision value.
///
/// # Returns
///
/// - `u16` - Rounded 16-bit half-float bit pattern.
#[must_use]
pub(crate) fn f32_to_f16_bits(value: f32) -> u16 {
    let bits: u32 = value.to_bits();
    let sign: u16 = ((bits >> 16) & 0x8000) as u16;
    let exp: i32 = ((bits >> 23) & 0xFF) as i32;
    let mant: u32 = bits & 0x007F_FFFF;
    if exp == 255 {
        let inf_bits: u16 = sign | 0x7C00;
        let nan_bit: u16 = if mant != 0 { 0x0200 } else { 0 };
        return inf_bits | nan_bit;
    }
    let exp16: i32 = exp - 127 + 15;
    if exp16 >= 31 {
        return sign | 0x7C00;
    }
    if exp16 <= 0 {
        if exp16 < -10 {
            return sign;
        }
        let full_mant: u32 = mant | 0x0080_0000;
        let shift: u32 = (14 - exp16) as u32;
        return sign | ((full_mant >> shift) as u16);
    }
    sign | ((exp16 as u16) << 10) | ((mant >> 13) as u16)
}

/// Converts a Radiance RGBE quad into linear floating-point RGB radiance.
///
/// # Arguments
///
/// - `[u8; 4]` - Encoded RGBE pixel `[r, g, b, exponent]`.
///
/// # Returns
///
/// - `[f32; 3]` - Linear RGB floating-point color.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
fn rgbe_to_linear(rgbe: [u8; 4]) -> [f32; 3] {
    if rgbe[3] == 0 {
        return [0.0, 0.0, 0.0];
    }
    let exp_val: i32 = i32::from(rgbe[3]) - 128 - 8;
    let scale: f32 = 2.0f32.powi(exp_val);
    [
        (f32::from(rgbe[0]) + 0.5) * scale,
        (f32::from(rgbe[1]) + 0.5) * scale,
        (f32::from(rgbe[2]) + 0.5) * scale,
    ]
}

/// Decodes a Radiance `.hdr` (RGBE + adaptive RLE) file into linear RGBA32F floats.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.hdr` file bytes.
///
/// # Returns
///
/// - `Result<DecodedHdrImage, String>` - Decoded linear HDR image or parse error.
pub(crate) fn decode_radiance_hdr(bytes: &[u8]) -> Result<DecodedHdrImage, String> {
    let valid_magic: bool =
        bytes.starts_with(HDR_MAGIC_RADIANCE) || bytes.starts_with(HDR_MAGIC_RGBE);
    if !valid_magic {
        return Err(ERR_HDR_INVALID.to_string());
    }
    let mut pos: usize = 0;
    while pos < bytes.len() {
        let line_start: usize = pos;
        while pos < bytes.len() && bytes[pos] != b'\n' {
            pos += 1;
        }
        let line_end: usize = pos;
        if pos < bytes.len() {
            pos += 1;
        }
        let line: &[u8] = &bytes[line_start..line_end];
        let trimmed: &[u8] = if line.ends_with(b"\r") {
            &line[..line.len() - 1]
        } else {
            line
        };
        if trimmed.is_empty() {
            break;
        }
    }
    let res_start: usize = pos;
    while pos < bytes.len() && bytes[pos] != b'\n' {
        pos += 1;
    }
    let res_line_bytes: &[u8] = &bytes[res_start..pos];
    if pos < bytes.len() {
        pos += 1;
    }
    let res_str: &str = from_utf8(res_line_bytes)
        .ok()
        .ok_or_else(|| ERR_HDR_INVALID.to_string())?;
    let tokens: Vec<&str> = res_str.split_whitespace().collect();
    if tokens.len() < 4 {
        return Err(ERR_HDR_INVALID.to_string());
    }
    let height: u32 = tokens[1]
        .parse::<u32>()
        .ok()
        .ok_or_else(|| ERR_HDR_INVALID.to_string())?;
    let width: u32 = tokens[3]
        .parse::<u32>()
        .ok()
        .ok_or_else(|| ERR_HDR_INVALID.to_string())?;
    let w_bad: bool = width == 0 || width > IMAGE_MAX_DIMENSION;
    let h_bad: bool = height == 0 || height > IMAGE_MAX_DIMENSION;
    if w_bad || h_bad {
        return Err(ERR_HDR_INVALID.to_string());
    }
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let mut pixels: Vec<f32> =
        Vec::with_capacity(w_usize.saturating_mul(h_usize).saturating_mul(4));
    let mut scanline: Vec<[u8; 4]> = vec![[0u8; 4]; w_usize];
    for _ in 0..h_usize {
        if pos + 4 > bytes.len() {
            return Err(ERR_HDR_INVALID.to_string());
        }
        let is_new_rle: bool = bytes[pos] == 2
            && bytes[pos + 1] == 2
            && ((usize::from(bytes[pos + 2]) << 8) | usize::from(bytes[pos + 3])) == w_usize;
        if is_new_rle && (8..=32_767).contains(&w_usize) {
            pos += 4;
            for ch in 0..4usize {
                let mut col: usize = 0;
                while col < w_usize {
                    if pos >= bytes.len() {
                        return Err(ERR_HDR_INVALID.to_string());
                    }
                    let count_byte: u8 = bytes[pos];
                    pos += 1;
                    if count_byte > 128 {
                        let run_len: usize = usize::from(count_byte - 128);
                        if pos >= bytes.len() || col + run_len > w_usize {
                            return Err(ERR_HDR_INVALID.to_string());
                        }
                        let val: u8 = bytes[pos];
                        pos += 1;
                        for step in 0..run_len {
                            scanline[col + step][ch] = val;
                        }
                        col += run_len;
                    } else {
                        let lit_len: usize = usize::from(count_byte);
                        if lit_len == 0 || pos + lit_len > bytes.len() || col + lit_len > w_usize {
                            return Err(ERR_HDR_INVALID.to_string());
                        }
                        for step in 0..lit_len {
                            scanline[col + step][ch] = bytes[pos + step];
                        }
                        pos += lit_len;
                        col += lit_len;
                    }
                }
            }
        } else {
            let need: usize = w_usize * 4;
            if pos + need > bytes.len() {
                return Err(ERR_HDR_INVALID.to_string());
            }
            for (col, chunk) in bytes[pos..(pos + need)]
                .as_chunks::<4>()
                .0
                .iter()
                .enumerate()
            {
                scanline[col] = *chunk;
            }
            pos += need;
        }
        for &rgbe in scanline.iter() {
            let rgb: [f32; 3] = rgbe_to_linear(rgbe);
            pixels.push(rgb[0]);
            pixels.push(rgb[1]);
            pixels.push(rgb[2]);
            pixels.push(1.0);
        }
    }
    Ok(DecodedHdrImage {
        width,
        height,
        pixels,
        format: DecodedImageFormat::RadianceHdr,
    })
}

/// Reads a null-terminated ASCII string from `bytes` starting at `*pos`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `&mut usize` - Mutable cursor advanced past the terminating null byte.
///
/// # Returns
///
/// - `Result<String, String>` - Decoded ASCII string or bounds error.
fn read_cstr_at(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    let start: usize = *pos;
    while *pos < bytes.len() && bytes[*pos] != 0 {
        *pos += 1;
    }
    if *pos >= bytes.len() {
        return Err(ERR_EXR_INVALID.to_string());
    }
    let text: String = from_utf8(&bytes[start..*pos])
        .ok()
        .ok_or_else(|| ERR_EXR_INVALID.to_string())?
        .to_string();
    *pos += 1;
    Ok(text)
}

/// Undoes OpenEXR horizontal byte prediction and even/odd planar interleaving.
///
/// # Arguments
///
/// - `&mut [u8]` - Decompressed planar predictor bytes.
///
/// # Returns
///
/// - `Vec<u8>` - Restored raw scanline bytes.
#[must_use]
fn exr_undo_predictor_and_interleave(data: &mut [u8]) -> Vec<u8> {
    for idx in 1..data.len() {
        let sum: i32 = i32::from(data[idx - 1]) + i32::from(data[idx]) - 128;
        data[idx] = (sum & 0xFF) as u8;
    }
    let len: usize = data.len();
    let mut out: Vec<u8> = vec![0u8; len];
    let half: usize = len.div_ceil(2);
    let mut t1: usize = 0;
    let mut t2: usize = half;
    let mut dst: usize = 0;
    while dst < len {
        if t1 < half {
            out[dst] = data[t1];
            t1 += 1;
            dst += 1;
        }
        if dst < len && t2 < len {
            out[dst] = data[t2];
            t2 += 1;
            dst += 1;
        }
    }
    out
}

/// Decompresses an OpenEXR RLE-encoded byte buffer.
///
/// # Arguments
///
/// - `&[u8]` - RLE-compressed OpenEXR chunk payload.
/// - `usize` - Expected unpacked byte size.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Unpacked bytes or error.
fn exr_decompress_rle(input: &[u8], expected_len: usize) -> Result<Vec<u8>, String> {
    let mut out: Vec<u8> = Vec::with_capacity(expected_len);
    let mut pos: usize = 0;
    while pos < input.len() && out.len() < expected_len {
        let count: i8 = input[pos] as i8;
        pos += 1;
        if count < 0 {
            let lit_len: usize = usize::from(count.unsigned_abs());
            if pos + lit_len > input.len() {
                return Err(ERR_EXR_INVALID.to_string());
            }
            out.extend_from_slice(&input[pos..(pos + lit_len)]);
            pos += lit_len;
        } else {
            let run_len: usize = usize::from(count as u8) + 1;
            if pos >= input.len() {
                return Err(ERR_EXR_INVALID.to_string());
            }
            let val: u8 = input[pos];
            pos += 1;
            for _ in 0..run_len {
                out.push(val);
            }
        }
    }
    if out.len() != expected_len {
        return Err(ERR_EXR_INVALID.to_string());
    }
    Ok(exr_undo_predictor_and_interleave(&mut out))
}

/// Decodes a single-part scanline OpenEXR `.exr` image (NO_COMPRESSION, RLE, ZIPS, ZIP; HALF/FLOAT) into linear RGBA32F.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.exr` file bytes.
///
/// # Returns
///
/// - `Result<DecodedHdrImage, String>` - Decoded linear HDR image or parse error.
pub(crate) fn decode_openexr_hdr(bytes: &[u8]) -> Result<DecodedHdrImage, String> {
    if bytes.len() < 16 || bytes[0..4] != OPENEXR_SIGNATURE {
        return Err(ERR_EXR_INVALID.to_string());
    }
    let version_field: u32 = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    if (version_field & 0xFF) != 2 || (version_field & 0x0E00) != 0 {
        return Err(ERR_EXR_INVALID.to_string());
    }
    let mut pos: usize = 8;
    let mut channels: Vec<ExrChannelDesc> = Vec::new();
    let mut compression: u8 = 0;
    let mut data_window: Option<[i32; 4]> = None;
    loop {
        if pos >= bytes.len() {
            return Err(ERR_EXR_INVALID.to_string());
        }
        if bytes[pos] == 0 {
            pos += 1;
            break;
        }
        let attr_name: String = read_cstr_at(bytes, &mut pos)?;
        let _attr_type: String = read_cstr_at(bytes, &mut pos)?;
        if pos + 4 > bytes.len() {
            return Err(ERR_EXR_INVALID.to_string());
        }
        let attr_size: usize =
            u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]])
                as usize;
        pos += 4;
        let Some(attr_end) = pos.checked_add(attr_size) else {
            return Err(ERR_EXR_INVALID.to_string());
        };
        if attr_end > bytes.len() {
            return Err(ERR_EXR_INVALID.to_string());
        }
        let payload: &[u8] = &bytes[pos..attr_end];
        if attr_name == EXR_ATTR_CHANNELS {
            let mut cpos: usize = 0;
            while cpos < payload.len() && payload[cpos] != 0 {
                let ch_name: String = read_cstr_at(payload, &mut cpos)?;
                if cpos + 16 > payload.len() {
                    return Err(ERR_EXR_INVALID.to_string());
                }
                let pixel_type: i32 = i32::from_le_bytes([
                    payload[cpos],
                    payload[cpos + 1],
                    payload[cpos + 2],
                    payload[cpos + 3],
                ]);
                cpos += 16;
                channels.push(ExrChannelDesc {
                    name: ch_name,
                    pixel_type,
                });
            }
        } else if attr_name == EXR_ATTR_COMPRESSION && !payload.is_empty() {
            compression = payload[0];
        } else if attr_name == EXR_ATTR_DATA_WINDOW && payload.len() >= 16 {
            let x_min: i32 = i32::from_le_bytes([payload[0], payload[1], payload[2], payload[3]]);
            let y_min: i32 = i32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            let x_max: i32 = i32::from_le_bytes([payload[8], payload[9], payload[10], payload[11]]);
            let y_max: i32 =
                i32::from_le_bytes([payload[12], payload[13], payload[14], payload[15]]);
            data_window = Some([x_min, y_min, x_max, y_max]);
        }
        pos += attr_size;
    }
    let Some(win) = data_window else {
        return Err(ERR_EXR_INVALID.to_string());
    };
    let win_bad: bool = win[2] < win[0] || win[3] < win[1];
    let header_bad: bool = channels.is_empty() || win_bad;
    if header_bad || compression > 3 {
        return Err(ERR_EXR_INVALID.to_string());
    }
    let width_i64: i64 = (win[2] as i64) - (win[0] as i64) + 1;
    let height_i64: i64 = (win[3] as i64) - (win[1] as i64) + 1;
    let max_dim_i64: i64 = IMAGE_MAX_DIMENSION as i64;
    if width_i64 > max_dim_i64 || height_i64 > max_dim_i64 {
        return Err(ERR_EXR_INVALID.to_string());
    }
    let width: u32 = width_i64 as u32;
    let height: u32 = height_i64 as u32;
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let lines_per_block: usize = if compression == 3 { 16 } else { 1 };
    let block_count: usize = h_usize.div_ceil(lines_per_block);
    let Some(table_end) = block_count
        .checked_mul(8)
        .and_then(|n: usize| pos.checked_add(n))
    else {
        return Err(ERR_EXR_INVALID.to_string());
    };
    if table_end > bytes.len() {
        return Err(ERR_EXR_INVALID.to_string());
    }
    let mut offsets: Vec<usize> = Vec::with_capacity(block_count);
    for idx in 0..block_count {
        let base: usize = pos + idx * 8;
        let off: u64 = u64::from_le_bytes([
            bytes[base],
            bytes[base + 1],
            bytes[base + 2],
            bytes[base + 3],
            bytes[base + 4],
            bytes[base + 5],
            bytes[base + 6],
            bytes[base + 7],
        ]);
        let Ok(off_usize) = usize::try_from(off) else {
            return Err(ERR_EXR_INVALID.to_string());
        };
        offsets.push(off_usize);
    }
    let mut bytes_per_pixel_line: usize = 0;
    for ch in channels.iter() {
        let elem_size: usize = match ch.pixel_type {
            1 => 2,
            0 | 2 => 4,
            _ => return Err(ERR_EXR_INVALID.to_string()),
        };
        bytes_per_pixel_line = bytes_per_pixel_line.saturating_add(elem_size * w_usize);
    }
    let mut pixels: Vec<f32> = vec![0.0; w_usize.saturating_mul(h_usize).saturating_mul(4)];
    for px_idx in 0..(w_usize * h_usize) {
        pixels[px_idx * 4 + 3] = 1.0;
    }
    for &chunk_off in offsets.iter() {
        let Some(payload_start) = chunk_off.checked_add(8) else {
            return Err(ERR_EXR_INVALID.to_string());
        };
        if payload_start > bytes.len() {
            return Err(ERR_EXR_INVALID.to_string());
        }
        let y_coord: i32 = i32::from_le_bytes([
            bytes[chunk_off],
            bytes[chunk_off + 1],
            bytes[chunk_off + 2],
            bytes[chunk_off + 3],
        ]);
        let packed_size: usize = u32::from_le_bytes([
            bytes[chunk_off + 4],
            bytes[chunk_off + 5],
            bytes[chunk_off + 6],
            bytes[chunk_off + 7],
        ]) as usize;
        let Some(payload_end) = payload_start.checked_add(packed_size) else {
            return Err(ERR_EXR_INVALID.to_string());
        };
        if payload_end > bytes.len() {
            return Err(ERR_EXR_INVALID.to_string());
        }
        let row_start: usize = ((y_coord as i64) - (win[1] as i64)).max(0) as usize;
        let block_lines: usize = lines_per_block.min(h_usize.saturating_sub(row_start));
        let expected_raw: usize = block_lines.saturating_mul(bytes_per_pixel_line);
        let packed: &[u8] = &bytes[payload_start..(payload_start + packed_size)];
        let unpacked: Vec<u8> = if compression == 0 || packed_size == expected_raw {
            packed.to_vec()
        } else if compression == 1 {
            exr_decompress_rle(packed, expected_raw)?
        } else {
            let mut raw_zlib: Vec<u8> = inflate_zlib(packed)?;
            if raw_zlib.len() != expected_raw {
                return Err(ERR_EXR_INVALID.to_string());
            }
            exr_undo_predictor_and_interleave(&mut raw_zlib)
        };
        let mut cursor: usize = 0;
        for line_offset in 0..block_lines {
            let dst_y: usize = row_start + line_offset;
            for ch in channels.iter() {
                let target_slot: Option<usize> = match ch.name.as_str() {
                    "R" => Some(0),
                    "G" => Some(1),
                    "B" => Some(2),
                    "A" => Some(3),
                    _ => None,
                };
                let elem_size: usize = if ch.pixel_type == 1 { 2 } else { 4 };
                if cursor + elem_size * w_usize > unpacked.len() {
                    return Err(ERR_EXR_INVALID.to_string());
                }
                if let Some(slot) = target_slot {
                    for col in 0..w_usize {
                        let src_off: usize = cursor + col * elem_size;
                        let val: f32 = if ch.pixel_type == 1 {
                            f16_bits_to_f32(u16::from_le_bytes([
                                unpacked[src_off],
                                unpacked[src_off + 1],
                            ]))
                        } else if ch.pixel_type == 2 {
                            f32::from_le_bytes([
                                unpacked[src_off],
                                unpacked[src_off + 1],
                                unpacked[src_off + 2],
                                unpacked[src_off + 3],
                            ])
                        } else {
                            u32::from_le_bytes([
                                unpacked[src_off],
                                unpacked[src_off + 1],
                                unpacked[src_off + 2],
                                unpacked[src_off + 3],
                            ]) as f32
                        };
                        pixels[(dst_y * w_usize + col) * 4 + slot] = val;
                    }
                }
                cursor += elem_size * w_usize;
            }
        }
    }
    Ok(DecodedHdrImage {
        width,
        height,
        pixels,
        format: DecodedImageFormat::OpenExr,
    })
}

/// Automatically detects and decodes a PNG, JPEG, BMP, Radiance HDR, or OpenEXR byte slice into RGBA8.
///
/// # Arguments
///
/// - `&[u8]` - Raw encoded image file bytes.
///
/// # Returns
///
/// - `Result<DecodedRgbaImage, String>` - Decoded RGBA8 raster image or format error.
pub(crate) fn decode_raster_image_rgba(bytes: &[u8]) -> Result<DecodedRgbaImage, String> {
    if bytes.len() >= 8 && bytes[0..8] == PNG_SIGNATURE {
        return decode_png_rgba(bytes);
    }
    if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
        return decode_jpeg_rgba(bytes);
    }
    if bytes.len() >= 2 && &bytes[0..2] == MAGIC_BMP {
        let asset: ImageAsset = MediaCodecRegistry::decode_bmp(bytes, IMAGE_LABEL_PNG)?;
        let buf: &ImageBuffer = asset.get_buffer();
        return Ok(DecodedRgbaImage {
            width: buf.get_width(),
            height: buf.get_height(),
            pixels: buf.get_pixels().to_vec(),
            format: DecodedImageFormat::Bmp,
        });
    }
    if bytes.starts_with(HDR_MAGIC_RADIANCE) || bytes.starts_with(HDR_MAGIC_RGBE) {
        let hdr: DecodedHdrImage = decode_radiance_hdr(bytes)?;
        return Ok(hdr.to_tonemapped_rgba8(1.0));
    }
    if bytes.len() >= 12 && bytes[0..4] == WEBP_MAGIC_RIFF && bytes[8..12] == WEBP_MAGIC_WEBP {
        return decode_webp_rgba(bytes);
    }
    if bytes.len() >= 4 && bytes[0..4] == OPENEXR_SIGNATURE {
        let hdr: DecodedHdrImage = decode_openexr_hdr(bytes)?;
        return Ok(hdr.to_tonemapped_rgba8(1.0));
    }
    Err(ERR_IMAGE_UNSUPPORTED.to_string())
}

/// Reads `count` LSB-first bits from a byte slice cursor (`byte_pos`, `bit_buf`, `bit_len`).
///
/// # Arguments
///
/// - `&[u8]` - Source bitstream slice.
/// - `&mut usize` - Next unread byte cursor.
/// - `&mut u64` - Buffered LSB-first bits.
/// - `&mut u32` - Number of valid bits currently in the buffer.
/// - `u32` - Bit count to consume (`0..=24`).
///
/// # Returns
///
/// - `Result<u32, String>` - Consumed unsigned bit value or EOF error.
fn vp8l_read_bits(
    data: &[u8],
    pos: &mut usize,
    bit_buf: &mut u64,
    bit_len: &mut u32,
    count: u32,
) -> Result<u32, String> {
    if count == 0 {
        return Ok(0);
    }
    while *bit_len < count {
        if *pos >= data.len() {
            return Err(ERR_WEBP_INVALID.to_string());
        }
        *bit_buf |= (data[*pos] as u64) << *bit_len;
        *pos += 1;
        *bit_len += 8;
    }
    let mask: u64 = (1_u64 << count) - 1;
    let out: u32 = (*bit_buf & mask) as u32;
    *bit_buf >>= count;
    *bit_len -= count;
    Ok(out)
}

/// Builds a bit-reversed canonical Huffman decode table (`(code, len) -> symbol`) from VP8L code lengths.
///
/// # Arguments
///
/// - `&[u8]` - Per-symbol bit lengths (`0` = unused).
///
/// # Returns
///
/// - `Result<Vp8lHuffmanTable, String>` - Flat canonical `(rev_code, bit_len, symbol)` lookup entries and max bit length.
fn vp8l_build_huffman(code_lengths: &[u8]) -> Result<Vp8lHuffmanTable, String> {
    let mut bl_count: [u32; 16] = [0; 16];
    let mut max_bits: u8 = 0;
    for &len in code_lengths {
        if len > 15 {
            return Err(ERR_WEBP_INVALID.to_string());
        }
        if len > 0 {
            bl_count[len as usize] += 1;
            max_bits = max_bits.max(len);
        }
    }
    if max_bits == 0 {
        return Ok((vec![(0, 0, 0)], 0));
    }
    let mut next_code: [u32; 16] = [0; 16];
    let mut code: u32 = 0;
    for bits in 1..=15usize {
        code = (code + bl_count[bits - 1]) << 1;
        next_code[bits] = code;
    }
    let mut entries: Vec<(u16, u8, u16)> = Vec::new();
    for (sym, &len) in code_lengths.iter().enumerate() {
        if len > 0 {
            let c: u32 = next_code[len as usize];
            next_code[len as usize] += 1;
            let rev: u16 = (c as u16).reverse_bits() >> (16 - len);
            entries.push((rev, len, sym as u16));
        }
    }
    Ok((entries, max_bits))
}

/// Decodes one symbol from a VP8L canonical Huffman table.
///
/// # Arguments
///
/// - `&[u8]` - Bitstream bytes.
/// - `&mut usize` - Byte cursor.
/// - `&mut u64` - Bit buffer.
/// - `&mut u32` - Buffered bit count.
/// - `&[(u16, u8, u16)]` - Canonical `(rev_code, len, symbol)` entries.
/// - `u8` - Maximum code bit length.
///
/// # Returns
///
/// - `Result<u16, String>` - Decoded symbol or error.
fn vp8l_read_symbol(
    data: &[u8],
    pos: &mut usize,
    bit_buf: &mut u64,
    bit_len: &mut u32,
    table: &[(u16, u8, u16)],
    max_bits: u8,
) -> Result<u16, String> {
    if max_bits == 0 {
        return Ok(table.first().map_or(0, |e: &(u16, u8, u16)| e.2));
    }
    while *bit_len < (max_bits as u32) && *pos < data.len() {
        *bit_buf |= (data[*pos] as u64) << *bit_len;
        *pos += 1;
        *bit_len += 8;
    }
    for &(rev_code, len, sym) in table {
        let len_u32: u32 = len as u32;
        if len_u32 <= *bit_len {
            let mask: u64 = (1_u64 << len_u32) - 1;
            if (*bit_buf & mask) as u16 == rev_code {
                *bit_buf >>= len_u32;
                *bit_len -= len_u32;
                return Ok(sym);
            }
        }
    }
    Err(ERR_WEBP_INVALID.to_string())
}

/// Reads a VP8L prefix code tree (simple 1-/2-symbol or canonical Huffman) for `alphabet_size`.
///
/// # Arguments
///
/// - `&[u8]` - Bitstream bytes.
/// - `&mut usize` - Byte cursor.
/// - `&mut u64` - Bit buffer.
/// - `&mut u32` - Buffered bit count.
/// - `usize` - Alphabet size for this tree.
///
/// # Returns
///
/// - `Result<Vp8lHuffmanTable, String>` - Built canonical Huffman decode table and max bit length.
fn vp8l_read_prefix_code(
    data: &[u8],
    pos: &mut usize,
    bit_buf: &mut u64,
    bit_len: &mut u32,
    alphabet_size: usize,
) -> Result<Vp8lHuffmanTable, String> {
    let is_simple: u32 = vp8l_read_bits(data, pos, bit_buf, bit_len, 1)?;
    if is_simple == 1 {
        let num_sym_minus_1: u32 = vp8l_read_bits(data, pos, bit_buf, bit_len, 1)?;
        let is_first_8bits: u32 = vp8l_read_bits(data, pos, bit_buf, bit_len, 1)?;
        let first_bits: u32 = if is_first_8bits == 1 { 8 } else { 1 };
        let sym0: u16 = vp8l_read_bits(data, pos, bit_buf, bit_len, first_bits)? as u16;
        if num_sym_minus_1 == 0 {
            return Ok((vec![(0, 0, sym0)], 0));
        }
        let sym1: u16 = vp8l_read_bits(data, pos, bit_buf, bit_len, 8)? as u16;
        return Ok((vec![(0, 1, sym0), (1, 1, sym1)], 1));
    }
    let num_code_lengths: usize =
        (vp8l_read_bits(data, pos, bit_buf, bit_len, 4)? as usize + 4).min(19);
    let mut cl_lengths: [u8; 19] = [0; 19];
    for &order_idx in VP8L_CODE_LENGTH_ORDER.iter().take(num_code_lengths) {
        cl_lengths[order_idx] = vp8l_read_bits(data, pos, bit_buf, bit_len, 3)? as u8;
    }
    let (cl_table, cl_max): (Vec<(u16, u8, u16)>, u8) = vp8l_build_huffman(&cl_lengths)?;
    let use_max_sym: u32 = vp8l_read_bits(data, pos, bit_buf, bit_len, 1)?;
    let mut max_symbol: usize = alphabet_size;
    if use_max_sym == 1 {
        let len_nbits: u32 = 2 + 2 * vp8l_read_bits(data, pos, bit_buf, bit_len, 3)?;
        max_symbol = (2 + vp8l_read_bits(data, pos, bit_buf, bit_len, len_nbits)? as usize)
            .min(alphabet_size);
    }
    let mut lengths: Vec<u8> = vec![0; alphabet_size];
    let mut prev_nonzero: u8 = 8;
    let mut sym: usize = 0;
    let mut remaining_limit: usize = max_symbol;
    while sym < alphabet_size && remaining_limit > 0 {
        remaining_limit -= 1;
        let code_sym: u16 = vp8l_read_symbol(data, pos, bit_buf, bit_len, &cl_table, cl_max)?;
        if code_sym < 16 {
            let l: u8 = code_sym as u8;
            lengths[sym] = l;
            if l != 0 {
                prev_nonzero = l;
            }
            sym += 1;
        } else if code_sym == 16 {
            let repeat: usize = 3 + vp8l_read_bits(data, pos, bit_buf, bit_len, 2)? as usize;
            let end: usize = (sym + repeat).min(alphabet_size);
            for slot in &mut lengths[sym..end] {
                *slot = prev_nonzero;
            }
            sym = end;
        } else if code_sym == 17 {
            let repeat: usize = 3 + vp8l_read_bits(data, pos, bit_buf, bit_len, 3)? as usize;
            sym = (sym + repeat).min(alphabet_size);
        } else if code_sym == 18 {
            let repeat: usize = 11 + vp8l_read_bits(data, pos, bit_buf, bit_len, 7)? as usize;
            sym = (sym + repeat).min(alphabet_size);
        } else {
            return Err(ERR_WEBP_INVALID.to_string());
        }
    }
    vp8l_build_huffman(&lengths)
}

/// Decodes a VP8L LZ77 prefix code (`0..24` for length, `0..40` for distance) into a positive scalar.
///
/// # Arguments
///
/// - `&[u8]` - Bitstream bytes.
/// - `&mut usize` - Byte cursor.
/// - `&mut u64` - Bit buffer.
/// - `&mut u32` - Buffered bit count.
/// - `u16` - Prefix symbol code.
///
/// # Returns
///
/// - `Result<usize, String>` - Decoded positive length or distance code.
fn vp8l_read_lz77_prefix(
    data: &[u8],
    pos: &mut usize,
    bit_buf: &mut u64,
    bit_len: &mut u32,
    prefix: u16,
) -> Result<usize, String> {
    if prefix < 4 {
        return Ok((prefix as usize) + 1);
    }
    let extra_bits: u32 = ((prefix - 2) >> 1) as u32;
    let offset: usize = (2 + ((prefix & 1) as usize)) << extra_bits;
    let extra: usize = vp8l_read_bits(data, pos, bit_buf, bit_len, extra_bits)? as usize;
    Ok(offset + extra + 1)
}

/// Decodes a Google WebP Lossless (`RIFF`/`WEBP`/`VP8L`) byte stream into packed RGBA8 pixels.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.webp` file bytes.
///
/// # Returns
///
/// - `Result<DecodedRgbaImage, String>` - Decoded RGBA8 image or parse error.
pub(crate) fn decode_webp_rgba(bytes: &[u8]) -> Result<DecodedRgbaImage, String> {
    if bytes.len() < 21 || bytes[0..4] != WEBP_MAGIC_RIFF || bytes[8..12] != WEBP_MAGIC_WEBP {
        return Err(ERR_WEBP_INVALID.to_string());
    }
    let mut cursor: usize = 12;
    let mut vp8l_payload: Option<&[u8]> = None;
    while cursor + 8 <= bytes.len() {
        let tag: &[u8] = &bytes[cursor..cursor + 4];
        let size: usize = u32::from_le_bytes([
            bytes[cursor + 4],
            bytes[cursor + 5],
            bytes[cursor + 6],
            bytes[cursor + 7],
        ]) as usize;
        let body_start: usize = cursor + 8;
        let body_end: usize = body_start.saturating_add(size).min(bytes.len());
        if tag == WEBP_CHUNK_VP8L {
            vp8l_payload = Some(&bytes[body_start..body_end]);
            break;
        }
        cursor = body_start.saturating_add(size + (size & 1));
    }
    let payload: &[u8] = vp8l_payload.ok_or_else(|| ERR_WEBP_INVALID.to_string())?;
    if payload.len() < 5 || payload[0] != VP8L_SIGNATURE {
        return Err(ERR_WEBP_INVALID.to_string());
    }
    let header_bits: u32 = u32::from_le_bytes([payload[1], payload[2], payload[3], payload[4]]);
    let width: u32 = (header_bits & 0x3FFF) + 1;
    let height: u32 = ((header_bits >> 14) & 0x3FFF) + 1;
    let version: u32 = (header_bits >> 29) & 0x7;
    if version != 0 || width.max(height) > IMAGE_MAX_DIMENSION {
        return Err(ERR_WEBP_INVALID.to_string());
    }
    let total_pixels: usize = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| ERR_WEBP_INVALID.to_string())?;
    if total_pixels.saturating_mul(4) > IMAGE_MAX_DECOMPRESSED_BYTES {
        return Err(ERR_DEFLATE_OVERFLOW.to_string());
    }
    let mut pos: usize = 5;
    let mut bit_buf: u64 = 0;
    let mut bit_len: u32 = 0;
    let mut has_subtract_green: bool = false;
    while vp8l_read_bits(payload, &mut pos, &mut bit_buf, &mut bit_len, 1)? == 1 {
        let tx_type: u32 = vp8l_read_bits(payload, &mut pos, &mut bit_buf, &mut bit_len, 2)?;
        if tx_type == 2 {
            has_subtract_green = true;
        } else {
            return Err(ERR_WEBP_INVALID.to_string());
        }
    }
    let use_color_cache: u32 = vp8l_read_bits(payload, &mut pos, &mut bit_buf, &mut bit_len, 1)?;
    let cache_bits: u32 = if use_color_cache == 1 {
        let cb: u32 = vp8l_read_bits(payload, &mut pos, &mut bit_buf, &mut bit_len, 4)?;
        if cb == 0 || cb > 11 {
            return Err(ERR_WEBP_INVALID.to_string());
        }
        cb
    } else {
        0
    };
    let cache_size: usize = if cache_bits > 0 {
        1usize << cache_bits
    } else {
        0
    };
    let mut color_cache: Vec<u32> = vec![0; cache_size];
    let use_meta: u32 = vp8l_read_bits(payload, &mut pos, &mut bit_buf, &mut bit_len, 1)?;
    if use_meta != 0 {
        return Err(ERR_WEBP_INVALID.to_string());
    }
    let (g_tbl, g_max): (Vec<(u16, u8, u16)>, u8) = vp8l_read_prefix_code(
        payload,
        &mut pos,
        &mut bit_buf,
        &mut bit_len,
        256 + 24 + cache_size,
    )?;
    let (r_tbl, r_max): (Vec<(u16, u8, u16)>, u8) =
        vp8l_read_prefix_code(payload, &mut pos, &mut bit_buf, &mut bit_len, 256)?;
    let (b_tbl, b_max): (Vec<(u16, u8, u16)>, u8) =
        vp8l_read_prefix_code(payload, &mut pos, &mut bit_buf, &mut bit_len, 256)?;
    let (a_tbl, a_max): (Vec<(u16, u8, u16)>, u8) =
        vp8l_read_prefix_code(payload, &mut pos, &mut bit_buf, &mut bit_len, 256)?;
    let (d_tbl, d_max): (Vec<(u16, u8, u16)>, u8) =
        vp8l_read_prefix_code(payload, &mut pos, &mut bit_buf, &mut bit_len, 40)?;
    let mut argb: Vec<u32> = Vec::with_capacity(total_pixels);
    let w_i32: i32 = width as i32;
    while argb.len() < total_pixels {
        let g_sym: u16 =
            vp8l_read_symbol(payload, &mut pos, &mut bit_buf, &mut bit_len, &g_tbl, g_max)?;
        if g_sym < 256 {
            let r_sym: u16 =
                vp8l_read_symbol(payload, &mut pos, &mut bit_buf, &mut bit_len, &r_tbl, r_max)?;
            let b_sym: u16 =
                vp8l_read_symbol(payload, &mut pos, &mut bit_buf, &mut bit_len, &b_tbl, b_max)?;
            let a_sym: u16 =
                vp8l_read_symbol(payload, &mut pos, &mut bit_buf, &mut bit_len, &a_tbl, a_max)?;
            let px: u32 = ((a_sym as u32) << 24)
                | ((r_sym as u32) << 16)
                | ((g_sym as u32) << 8)
                | (b_sym as u32);
            argb.push(px);
            if cache_bits > 0 {
                let h_idx: usize = (px.wrapping_mul(0x1e35_a7bd) >> (32 - cache_bits)) as usize;
                color_cache[h_idx] = px;
            }
        } else if g_sym < 280 {
            let copy_len: usize =
                vp8l_read_lz77_prefix(payload, &mut pos, &mut bit_buf, &mut bit_len, g_sym - 256)?;
            let d_sym: u16 =
                vp8l_read_symbol(payload, &mut pos, &mut bit_buf, &mut bit_len, &d_tbl, d_max)?;
            let dist_code: usize =
                vp8l_read_lz77_prefix(payload, &mut pos, &mut bit_buf, &mut bit_len, d_sym)?;
            let dist: usize = if dist_code <= 120 {
                let (dx, dy): (i32, i32) = VP8L_DISTANCE_MAP[dist_code - 1];
                let d: i32 = dy * w_i32 + dx;
                if d < 1 { 1 } else { d as usize }
            } else {
                dist_code - 120
            };
            if dist == 0 || dist > argb.len() {
                return Err(ERR_WEBP_INVALID.to_string());
            }
            for _ in 0..copy_len {
                if argb.len() >= total_pixels {
                    break;
                }
                let px: u32 = argb[argb.len() - dist];
                argb.push(px);
                if cache_bits > 0 {
                    let h_idx: usize = (px.wrapping_mul(0x1e35_a7bd) >> (32 - cache_bits)) as usize;
                    color_cache[h_idx] = px;
                }
            }
        } else {
            let c_idx: usize = (g_sym - 280) as usize;
            let px: u32 = *color_cache
                .get(c_idx)
                .ok_or_else(|| ERR_WEBP_INVALID.to_string())?;
            argb.push(px);
        }
    }
    let mut pixels: Vec<u8> = Vec::with_capacity(total_pixels * 4);
    for px in argb {
        let a: u8 = ((px >> 24) & 0xFF) as u8;
        let g: u8 = ((px >> 8) & 0xFF) as u8;
        let raw_r: u8 = ((px >> 16) & 0xFF) as u8;
        let raw_b: u8 = (px & 0xFF) as u8;
        let (r, b): (u8, u8) = if has_subtract_green {
            (raw_r.wrapping_add(g), raw_b.wrapping_add(g))
        } else {
            (raw_r, raw_b)
        };
        pixels.push(r);
        pixels.push(g);
        pixels.push(b);
        pixels.push(a);
    }
    Ok(DecodedRgbaImage {
        width,
        height,
        pixels,
        format: DecodedImageFormat::WebP,
    })
}

/// Writes `count` LSB-first bits into a growing WebP VP8L output buffer.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination byte buffer.
/// - `&mut u64` - Pending LSB-first bit accumulator.
/// - `&mut u32` - Count of pending bits.
/// - `u32` - Bit payload value.
/// - `u32` - Number of bits to emit (`0..=24`).
fn vp8l_write_bits(
    out: &mut Vec<u8>,
    bit_buf: &mut u64,
    bit_len: &mut u32,
    value: u32,
    count: u32,
) {
    if count == 0 {
        return;
    }
    let mask: u64 = (1_u64 << count) - 1;
    *bit_buf |= ((value as u64) & mask) << *bit_len;
    *bit_len += count;
    while *bit_len >= 8 {
        out.push((*bit_buf & 0xFF) as u8);
        *bit_buf >>= 8;
        *bit_len -= 8;
    }
}

/// Writes a VP8L prefix tree header for an 8-bit channel (1-symbol simple, 2-symbol simple, or flat 8-bit canonical).
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination byte buffer.
/// - `&mut u64` - Pending bit accumulator.
/// - `&mut u32` - Pending bit count.
/// - `&[u8]` - Unique sorted channel values observed in the image (up to 3 entries needed).
/// - `usize` - Total VP8L alphabet size (`280` for green, `256` for red/blue/alpha, `40` for distance).
fn vp8l_write_channel_tree(
    out: &mut Vec<u8>,
    bit_buf: &mut u64,
    bit_len: &mut u32,
    unique: &[u8],
    alphabet_size: usize,
) {
    if unique.len() <= 1 {
        let sym0: u32 = unique.first().copied().unwrap_or(0) as u32;
        vp8l_write_bits(out, bit_buf, bit_len, 1, 1);
        vp8l_write_bits(out, bit_buf, bit_len, 0, 1);
        vp8l_write_bits(out, bit_buf, bit_len, 1, 1);
        vp8l_write_bits(out, bit_buf, bit_len, sym0, 8);
    } else if unique.len() == 2 {
        vp8l_write_bits(out, bit_buf, bit_len, 1, 1);
        vp8l_write_bits(out, bit_buf, bit_len, 1, 1);
        vp8l_write_bits(out, bit_buf, bit_len, 1, 1);
        vp8l_write_bits(out, bit_buf, bit_len, unique[0] as u32, 8);
        vp8l_write_bits(out, bit_buf, bit_len, unique[1] as u32, 8);
    } else {
        vp8l_write_bits(out, bit_buf, bit_len, 0, 1);
        vp8l_write_bits(out, bit_buf, bit_len, 11, 4);
        for &order_idx in VP8L_CODE_LENGTH_ORDER.iter().take(15) {
            let cl_len: u32 = if order_idx == 16 {
                1
            } else if order_idx == 8 || order_idx == 18 {
                2
            } else {
                0
            };
            vp8l_write_bits(out, bit_buf, bit_len, cl_len, 3);
        }
        vp8l_write_bits(out, bit_buf, bit_len, 0, 1);
        vp8l_write_bits(out, bit_buf, bit_len, 1, 2);
        let mut emitted: usize = 1;
        while emitted < 256 {
            let rem: usize = 256 - emitted;
            if rem >= 3 {
                let rep: usize = rem.min(6);
                vp8l_write_bits(out, bit_buf, bit_len, 0, 1);
                vp8l_write_bits(out, bit_buf, bit_len, (rep - 3) as u32, 2);
                emitted += rep;
            } else {
                vp8l_write_bits(out, bit_buf, bit_len, 1, 2);
                emitted += 1;
            }
        }
        let mut zero_rem: usize = alphabet_size.saturating_sub(256);
        while zero_rem >= 11 {
            let run: usize = zero_rem.min(138);
            vp8l_write_bits(out, bit_buf, bit_len, 3, 2);
            vp8l_write_bits(out, bit_buf, bit_len, (run - 11) as u32, 7);
            zero_rem -= run;
        }
    }
}

/// Encodes an RGBA8 image into a spec-compliant WebP Lossless (`RIFF`/`WEBP`/`VP8L`) byte vector.
///
/// # Arguments
///
/// - `u32` - Image width in pixels (`1..=16384`).
/// - `u32` - Image height in pixels (`1..=16384`).
/// - `&[u8]` - Packed RGBA8 pixels (`width * height * 4` bytes).
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Encoded WebP file bytes or validation error.
pub(crate) fn encode_webp_lossless_rgba(
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<Vec<u8>, String> {
    let expected: usize = (width as usize)
        .checked_mul(height as usize)
        .and_then(|px: usize| px.checked_mul(4))
        .ok_or_else(|| ERR_WEBP_ENCODE_ARGS.to_string())?;
    if width == 0
        || height == 0
        || width > IMAGE_MAX_DIMENSION
        || height > IMAGE_MAX_DIMENSION
        || rgba.len() != expected
    {
        return Err(ERR_WEBP_ENCODE_ARGS.to_string());
    }
    let px_count: usize = (width as usize) * (height as usize);
    let mut g_vals: Vec<u8> = Vec::with_capacity(px_count);
    let mut r_vals: Vec<u8> = Vec::with_capacity(px_count);
    let mut b_vals: Vec<u8> = Vec::with_capacity(px_count);
    let mut a_vals: Vec<u8> = Vec::with_capacity(px_count);
    let mut g_uniq: Vec<u8> = Vec::new();
    let mut r_uniq: Vec<u8> = Vec::new();
    let mut b_uniq: Vec<u8> = Vec::new();
    let mut a_uniq: Vec<u8> = Vec::new();
    let mut has_alpha: bool = false;
    for chunk in rgba.as_chunks::<4>().0 {
        let g: u8 = chunk[1];
        let r_sub: u8 = chunk[0].wrapping_sub(g);
        let b_sub: u8 = chunk[2].wrapping_sub(g);
        let a: u8 = chunk[3];
        if a != 255 {
            has_alpha = true;
        }
        g_vals.push(g);
        r_vals.push(r_sub);
        b_vals.push(b_sub);
        a_vals.push(a);
        if g_uniq.len() < 3 && !g_uniq.contains(&g) {
            g_uniq.push(g);
        }
        if r_uniq.len() < 3 && !r_uniq.contains(&r_sub) {
            r_uniq.push(r_sub);
        }
        if b_uniq.len() < 3 && !b_uniq.contains(&b_sub) {
            b_uniq.push(b_sub);
        }
        if a_uniq.len() < 3 && !a_uniq.contains(&a) {
            a_uniq.push(a);
        }
    }
    let mut vp8l: Vec<u8> = Vec::with_capacity(px_count * 4 + 64);
    vp8l.push(VP8L_SIGNATURE);
    let header_bits: u32 =
        ((width - 1) & 0x3FFF) | (((height - 1) & 0x3FFF) << 14) | ((u32::from(has_alpha)) << 28);
    vp8l.extend_from_slice(&header_bits.to_le_bytes());
    let mut bit_buf: u64 = 0;
    let mut bit_len: u32 = 0;
    vp8l_write_bits(&mut vp8l, &mut bit_buf, &mut bit_len, 1, 1);
    vp8l_write_bits(&mut vp8l, &mut bit_buf, &mut bit_len, 2, 2);
    vp8l_write_bits(&mut vp8l, &mut bit_buf, &mut bit_len, 0, 1);
    vp8l_write_bits(&mut vp8l, &mut bit_buf, &mut bit_len, 0, 1);
    vp8l_write_bits(&mut vp8l, &mut bit_buf, &mut bit_len, 0, 1);
    vp8l_write_channel_tree(&mut vp8l, &mut bit_buf, &mut bit_len, &g_uniq, 280);
    vp8l_write_channel_tree(&mut vp8l, &mut bit_buf, &mut bit_len, &r_uniq, 256);
    vp8l_write_channel_tree(&mut vp8l, &mut bit_buf, &mut bit_len, &b_uniq, 256);
    vp8l_write_channel_tree(&mut vp8l, &mut bit_buf, &mut bit_len, &a_uniq, 256);
    vp8l_write_channel_tree(&mut vp8l, &mut bit_buf, &mut bit_len, &[0], 40);
    for idx in 0..px_count {
        for (val, uniq) in [
            (g_vals[idx], &g_uniq),
            (r_vals[idx], &r_uniq),
            (b_vals[idx], &b_uniq),
            (a_vals[idx], &a_uniq),
        ] {
            if uniq.len() <= 1 {
                continue;
            } else if uniq.len() == 2 {
                let bit: u32 = u32::from(val == uniq[1]);
                vp8l_write_bits(&mut vp8l, &mut bit_buf, &mut bit_len, bit, 1);
            } else {
                let rev: u32 = val.reverse_bits() as u32;
                vp8l_write_bits(&mut vp8l, &mut bit_buf, &mut bit_len, rev, 8);
            }
        }
    }
    if bit_len > 0 {
        vp8l.push((bit_buf & 0xFF) as u8);
    }
    let chunk_len: u32 = vp8l.len() as u32;
    let padded_len: u32 = chunk_len + (chunk_len & 1);
    let riff_size: u32 = 4 + 8 + padded_len;
    let mut out: Vec<u8> = Vec::with_capacity((riff_size + 8) as usize);
    out.extend_from_slice(&WEBP_MAGIC_RIFF);
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(&WEBP_MAGIC_WEBP);
    out.extend_from_slice(&WEBP_CHUNK_VP8L);
    out.extend_from_slice(&chunk_len.to_le_bytes());
    out.extend_from_slice(&vp8l);
    if (chunk_len & 1) == 1 {
        out.push(0);
    }
    Ok(out)
}
