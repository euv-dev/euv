use super::*;

/// Converts an IEEE-754 binary16 (`f16`) bit pattern to `f32`.
///
/// # Arguments
///
/// - `u16` - Little-endian half-precision bit pattern.
///
/// # Returns
///
/// - `f32` - Exact equivalent 32-bit floating-point value.
#[must_use]
pub(crate) fn f16_to_f32(bits: u16) -> f32 {
    let sign: u32 = u32::from(bits & 0x8000) << 16;
    let exp: u32 = u32::from((bits >> 10) & 0x1F);
    let mant: u32 = u32::from(bits & 0x03FF);
    if exp == 0 {
        if mant == 0 {
            return f32::from_bits(sign);
        }
        let mut m: u32 = mant;
        let mut e: u32 = 127 - 14;
        while (m & 0x0400) == 0 {
            m <<= 1;
            e -= 1;
        }
        m &= 0x03FF;
        return f32::from_bits(sign | (e << 23) | (m << 13));
    }
    if exp == 31 {
        let f_mant: u32 = if mant != 0 {
            (mant << 13) | 0x0040_0000
        } else {
            0
        };
        let inf_bits: u32 = sign | 0x7F80_0000;
        return f32::from_bits(inf_bits | f_mant);
    }
    let f_exp: u32 = exp + (127 - 15);
    f32::from_bits(sign | (f_exp << 23) | (mant << 13))
}

/// Converts a `bf16` bit pattern to `f32`.
///
/// # Arguments
///
/// - `u16` - Little-endian bfloat16 bit pattern.
///
/// # Returns
///
/// - `f32` - Exact promoted 32-bit float.
#[must_use]
pub(crate) fn bf16_to_f32(bits: u16) -> f32 {
    f32::from_bits(u32::from(bits) << 16)
}

/// Reads a little-endian `u16` at byte offset `off` inside `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `u16` - Decoded unsigned 16-bit integer.
#[must_use]
fn le_u16(bytes: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([bytes[off], bytes[off + 1]])
}

/// Reads a little-endian `u32` at byte offset `off` inside `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `u32` - Decoded unsigned 32-bit integer.
#[must_use]
fn le_u32(bytes: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]])
}

/// Unpacks a 6-bit scale and 6-bit min index for sub-block `j` (`0..8`) of GGML `Q4_K` / `Q5_K`.
///
/// # Arguments
///
/// - `usize` - Sub-block index (`0..8`).
/// - `&[u8]` - 12-byte packed `scales` array from the super-block.
///
/// # Returns
///
/// - `(u8, u8)` - Tuple `(scale, min)` in `0..=63`.
#[must_use]
pub(crate) fn get_scale_min_k4(j: usize, scales: &[u8]) -> (u8, u8) {
    if j < 4 {
        (scales[j] & 63, scales[j + 4] & 63)
    } else {
        let d: u8 = (scales[j + 4] & 0x0F) | ((scales[j - 4] >> 6) << 4);
        let m: u8 = (scales[j + 4] >> 4) | ((scales[j] >> 6) << 4);
        (d, m)
    }
}

/// Dequantizes a single contiguous row of GGML bytes into `out`.
///
/// # Arguments
///
/// - `GgmlQuantType` - Quantization format of `row_bytes`.
/// - `&[u8]` - Raw encoded row bytes.
/// - `&mut [f32]` - Destination `f32` row buffer.
///
/// # Returns
///
/// - `Result<(), String>` - Completion status or alignment/length mismatch error.
pub(crate) fn dequantize_row(
    quant: GgmlQuantType,
    row_bytes: &[u8],
    out: &mut [f32],
) -> Result<(), String> {
    let expected: usize = quant.row_bytes(out.len())?;
    if row_bytes.len() != expected {
        return Err(format!(
            "GGML row byte mismatch: got {}, expected {expected}",
            row_bytes.len()
        ));
    }
    match quant {
        GgmlQuantType::F32 => {
            for (idx, chunk) in row_bytes.as_chunks::<4>().0.iter().enumerate() {
                out[idx] = f32::from_le_bytes(*chunk);
            }
        }
        GgmlQuantType::F16 => {
            for (idx, chunk) in row_bytes.as_chunks::<2>().0.iter().enumerate() {
                out[idx] = f16_to_f32(u16::from_le_bytes(*chunk));
            }
        }
        GgmlQuantType::Bf16 => {
            for (idx, chunk) in row_bytes.as_chunks::<2>().0.iter().enumerate() {
                out[idx] = bf16_to_f32(u16::from_le_bytes(*chunk));
            }
        }
        GgmlQuantType::Q4_0 => dequantize_row_q4_0(row_bytes, out),
        GgmlQuantType::Q8_0 => dequantize_row_q8_0(row_bytes, out),
        GgmlQuantType::Q2K => dequantize_row_q2_k(row_bytes, out),
        GgmlQuantType::Q3K => dequantize_row_q3_k(row_bytes, out),
        GgmlQuantType::Q4K => dequantize_row_q4_k(row_bytes, out),
        GgmlQuantType::Q5K => dequantize_row_q5_k(row_bytes, out),
        GgmlQuantType::Q6K => dequantize_row_q6_k(row_bytes, out),
    }
    Ok(())
}

/// Dequantizes a row of GGML `Q4_0` blocks into `out`.
///
/// # Arguments
///
/// - `&[u8]` - Packed `block_q4_0` bytes.
/// - `&mut [f32]` - Output `f32` buffer.
fn dequantize_row_q4_0(row_bytes: &[u8], out: &mut [f32]) {
    for (bi, blk) in row_bytes
        .as_chunks::<GGML_BYTES_Q4_0>()
        .0
        .iter()
        .enumerate()
    {
        let d: f32 = f16_to_f32(le_u16(blk, 0));
        let qs: &[u8] = &blk[2..18];
        let base: usize = bi * GGML_QK32;
        for j in 0..16 {
            let x0: f32 = f32::from((qs[j] & 0x0F) as i8 - 8);
            let x1: f32 = f32::from((qs[j] >> 4) as i8 - 8);
            out[base + j] = x0 * d;
            out[base + j + 16] = x1 * d;
        }
    }
}

/// Dequantizes a row of GGML `Q8_0` blocks into `out`.
///
/// # Arguments
///
/// - `&[u8]` - Packed `block_q8_0` bytes.
/// - `&mut [f32]` - Output `f32` buffer.
fn dequantize_row_q8_0(row_bytes: &[u8], out: &mut [f32]) {
    for (bi, blk) in row_bytes
        .as_chunks::<GGML_BYTES_Q8_0>()
        .0
        .iter()
        .enumerate()
    {
        let d: f32 = f16_to_f32(le_u16(blk, 0));
        let qs: &[u8] = &blk[2..34];
        let dst: &mut [f32] = &mut out[bi * GGML_QK32..(bi + 1) * GGML_QK32];
        for j in 0..GGML_QK32 {
            dst[j] = f32::from(qs[j] as i8) * d;
        }
    }
}

/// Dequantizes a row of GGML `Q2_K` super-blocks into `out`.
///
/// # Arguments
///
/// - `&[u8]` - Packed `block_q2_K` bytes.
/// - `&mut [f32]` - Output `f32` buffer.
fn dequantize_row_q2_k(row_bytes: &[u8], out: &mut [f32]) {
    for (bi, blk) in row_bytes
        .as_chunks::<GGML_BYTES_Q2_K>()
        .0
        .iter()
        .enumerate()
    {
        let scales: &[u8] = &blk[0..16];
        let qs: &[u8] = &blk[16..80];
        let d: f32 = f16_to_f32(le_u16(blk, 80));
        let dmin: f32 = f16_to_f32(le_u16(blk, 82));
        let mut y_idx: usize = bi * GGML_QK_K;
        let mut is_idx: usize = 0;
        let mut q_off: usize = 0;
        for _ in 0..2 {
            let mut shift: u32 = 0;
            for _ in 0..4 {
                let sc1: u8 = scales[is_idx];
                is_idx += 1;
                let dl1: f32 = d * f32::from(sc1 & 0x0F);
                let ml1: f32 = dmin * f32::from(sc1 >> 4);
                for l in 0..16 {
                    out[y_idx] = dl1 * f32::from((qs[q_off + l] >> shift) & 3) - ml1;
                    y_idx += 1;
                }
                let sc2: u8 = scales[is_idx];
                is_idx += 1;
                let dl2: f32 = d * f32::from(sc2 & 0x0F);
                let ml2: f32 = dmin * f32::from(sc2 >> 4);
                for l in 0..16 {
                    out[y_idx] = dl2 * f32::from((qs[q_off + l + 16] >> shift) & 3) - ml2;
                    y_idx += 1;
                }
                shift += 2;
            }
            q_off += 32;
        }
    }
}

/// Dequantizes a row of GGML `Q3_K` super-blocks into `out`.
///
/// # Arguments
///
/// - `&[u8]` - Packed `block_q3_K` bytes.
/// - `&mut [f32]` - Output `f32` buffer.
fn dequantize_row_q3_k(row_bytes: &[u8], out: &mut [f32]) {
    let kmask1: u32 = 0x0303_0303;
    let kmask2: u32 = 0x0F0F_0F0F;
    for (bi, blk) in row_bytes
        .as_chunks::<GGML_BYTES_Q3_K>()
        .0
        .iter()
        .enumerate()
    {
        let hm: &[u8] = &blk[0..32];
        let qs: &[u8] = &blk[32..96];
        let sc_raw: &[u8] = &blk[96..108];
        let d_all: f32 = f16_to_f32(le_u16(blk, 108));
        let a0: u32 = le_u32(sc_raw, 0);
        let a1: u32 = le_u32(sc_raw, 4);
        let tmp: u32 = le_u32(sc_raw, 8);
        let aux: [u32; 4] = [
            (a0 & kmask2) | ((tmp & kmask1) << 4),
            (a1 & kmask2) | (((tmp >> 2) & kmask1) << 4),
            ((a0 >> 4) & kmask2) | (((tmp >> 4) & kmask1) << 4),
            ((a1 >> 4) & kmask2) | (((tmp >> 6) & kmask1) << 4),
        ];
        let mut scales: [i8; 16] = [0; 16];
        for (wi, word) in aux.iter().enumerate() {
            let bytes: [u8; 4] = word.to_le_bytes();
            for bi_sub in 0..4 {
                scales[wi * 4 + bi_sub] = bytes[bi_sub] as i8;
            }
        }
        let mut y_idx: usize = bi * GGML_QK_K;
        let mut is_idx: usize = 0;
        let mut q_off: usize = 0;
        let mut m: u8 = 1;
        for _ in 0..2 {
            let mut shift: u32 = 0;
            for _ in 0..4 {
                let dl1: f32 = d_all * f32::from(scales[is_idx] - 32);
                is_idx += 1;
                for l in 0..16 {
                    let qv: i8 =
                        ((qs[q_off + l] >> shift) & 3) as i8 - if (hm[l] & m) != 0 { 0 } else { 4 };
                    out[y_idx] = dl1 * f32::from(qv);
                    y_idx += 1;
                }
                let dl2: f32 = d_all * f32::from(scales[is_idx] - 32);
                is_idx += 1;
                for l in 0..16 {
                    let qv: i8 = ((qs[q_off + l + 16] >> shift) & 3) as i8
                        - if (hm[l + 16] & m) != 0 { 0 } else { 4 };
                    out[y_idx] = dl2 * f32::from(qv);
                    y_idx += 1;
                }
                shift += 2;
                m = m.wrapping_shl(1);
            }
            q_off += 32;
        }
    }
}

/// Dequantizes a row of GGML `Q4_K` super-blocks into `out`.
///
/// # Arguments
///
/// - `&[u8]` - Packed `block_q4_K` bytes.
/// - `&mut [f32]` - Output `f32` buffer.
fn dequantize_row_q4_k(row_bytes: &[u8], out: &mut [f32]) {
    for (bi, blk) in row_bytes
        .as_chunks::<GGML_BYTES_Q4_K>()
        .0
        .iter()
        .enumerate()
    {
        let d: f32 = f16_to_f32(le_u16(blk, 0));
        let dmin: f32 = f16_to_f32(le_u16(blk, 2));
        let scales: &[u8] = &blk[4..16];
        let qs: &[u8] = &blk[16..144];
        let base: usize = bi * GGML_QK_K;
        for g in 0..4 {
            let (sc1, m1_u8): (u8, u8) = get_scale_min_k4(g * 2, scales);
            let (sc2, m2_u8): (u8, u8) = get_scale_min_k4(g * 2 + 1, scales);
            let d1: f32 = d * f32::from(sc1);
            let m1: f32 = dmin * f32::from(m1_u8);
            let d2: f32 = d * f32::from(sc2);
            let m2: f32 = dmin * f32::from(m2_u8);
            let qg: &[u8] = &qs[g * 32..g * 32 + 32];
            let dst1: &mut [f32] = &mut out[base + g * 64..base + g * 64 + 32];
            for l in 0..32 {
                dst1[l] = d1 * f32::from(qg[l] & 0x0F) - m1;
            }
            let dst2: &mut [f32] = &mut out[base + g * 64 + 32..base + g * 64 + 64];
            for l in 0..32 {
                dst2[l] = d2 * f32::from(qg[l] >> 4) - m2;
            }
        }
    }
}

/// Dequantizes a row of GGML `Q5_K` super-blocks into `out`.
///
/// # Arguments
///
/// - `&[u8]` - Packed `block_q5_K` bytes.
/// - `&mut [f32]` - Output `f32` buffer.
fn dequantize_row_q5_k(row_bytes: &[u8], out: &mut [f32]) {
    for (bi, blk) in row_bytes
        .as_chunks::<GGML_BYTES_Q5_K>()
        .0
        .iter()
        .enumerate()
    {
        let d: f32 = f16_to_f32(le_u16(blk, 0));
        let dmin: f32 = f16_to_f32(le_u16(blk, 2));
        let scales: &[u8] = &blk[4..16];
        let qh: &[u8] = &blk[16..48];
        let ql: &[u8] = &blk[48..176];
        let base: usize = bi * GGML_QK_K;
        let mut u1: u8 = 1;
        let mut u2: u8 = 2;
        for g in 0..4 {
            let (sc1, m1_u8): (u8, u8) = get_scale_min_k4(g * 2, scales);
            let (sc2, m2_u8): (u8, u8) = get_scale_min_k4(g * 2 + 1, scales);
            let d1: f32 = d * f32::from(sc1);
            let m1: f32 = dmin * f32::from(m1_u8);
            let d2: f32 = d * f32::from(sc2);
            let m2: f32 = dmin * f32::from(m2_u8);
            let qg: &[u8] = &ql[g * 32..g * 32 + 32];
            let dst1: &mut [f32] = &mut out[base + g * 64..base + g * 64 + 32];
            for l in 0..32 {
                let hi: u8 = if (qh[l] & u1) != 0 { 16 } else { 0 };
                dst1[l] = d1 * f32::from((qg[l] & 0x0F) + hi) - m1;
            }
            let dst2: &mut [f32] = &mut out[base + g * 64 + 32..base + g * 64 + 64];
            for l in 0..32 {
                let hi: u8 = if (qh[l] & u2) != 0 { 16 } else { 0 };
                dst2[l] = d2 * f32::from((qg[l] >> 4) + hi) - m2;
            }
            u1 = u1.wrapping_shl(2);
            u2 = u2.wrapping_shl(2);
        }
    }
}

/// Dequantizes a row of GGML `Q6_K` super-blocks into `out`.
///
/// # Arguments
///
/// - `&[u8]` - Packed `block_q6_K` bytes.
/// - `&mut [f32]` - Output `f32` buffer.
fn dequantize_row_q6_k(row_bytes: &[u8], out: &mut [f32]) {
    for (bi, blk) in row_bytes
        .as_chunks::<GGML_BYTES_Q6_K>()
        .0
        .iter()
        .enumerate()
    {
        let ql_all: &[u8] = &blk[0..128];
        let qh_all: &[u8] = &blk[128..192];
        let sc_all: &[u8] = &blk[192..208];
        let d: f32 = f16_to_f32(le_u16(blk, 208));
        let base: usize = bi * GGML_QK_K;
        for half in 0..2 {
            let ql: &[u8] = &ql_all[half * 64..half * 64 + 64];
            let qh: &[u8] = &qh_all[half * 32..half * 32 + 32];
            let sc: &[u8] = &sc_all[half * 8..half * 8 + 8];
            let y: &mut [f32] = &mut out[base + half * 128..base + half * 128 + 128];
            for l in 0..32 {
                let is_off: usize = l / 16;
                let q1: i8 = ((ql[l] & 0x0F) | ((qh[l] & 3) << 4)) as i8 - 32;
                let q2: i8 = ((ql[l + 32] & 0x0F) | (((qh[l] >> 2) & 3) << 4)) as i8 - 32;
                let q3: i8 = ((ql[l] >> 4) | (((qh[l] >> 4) & 3) << 4)) as i8 - 32;
                let q4: i8 = ((ql[l + 32] >> 4) | (((qh[l] >> 6) & 3) << 4)) as i8 - 32;
                y[l] = d * f32::from(sc[is_off] as i8) * f32::from(q1);
                y[l + 32] = d * f32::from(sc[is_off + 2] as i8) * f32::from(q2);
                y[l + 64] = d * f32::from(sc[is_off + 4] as i8) * f32::from(q3);
                y[l + 96] = d * f32::from(sc[is_off + 6] as i8) * f32::from(q4);
            }
        }
    }
}

/// Computes an 8-way unrolled SIMD-friendly dot product of two equal-length `f32` slices.
///
/// # Arguments
///
/// - `&[f32]` - First vector slice.
/// - `&[f32]` - Second vector slice (must match length of first).
///
/// # Returns
///
/// - `f32` - Inner product sum.
#[must_use]
pub(crate) fn dot_f32_fast(a: &[f32], b: &[f32]) -> f32 {
    let n: usize = a.len().min(b.len());
    let chunks: usize = n / 8;
    let mut s0: f32 = 0.0;
    let mut s1: f32 = 0.0;
    let mut s2: f32 = 0.0;
    let mut s3: f32 = 0.0;
    let mut s4: f32 = 0.0;
    let mut s5: f32 = 0.0;
    let mut s6: f32 = 0.0;
    let mut s7: f32 = 0.0;
    for c in 0..chunks {
        let i: usize = c * 8;
        s0 += a[i] * b[i];
        s1 += a[i + 1] * b[i + 1];
        s2 += a[i + 2] * b[i + 2];
        s3 += a[i + 3] * b[i + 3];
        s4 += a[i + 4] * b[i + 4];
        s5 += a[i + 5] * b[i + 5];
        s6 += a[i + 6] * b[i + 6];
        s7 += a[i + 7] * b[i + 7];
    }
    let mut tail: f32 = (s0 + s1) + (s2 + s3) + (s4 + s5) + (s6 + s7);
    for i in (chunks * 8)..n {
        tail += a[i] * b[i];
    }
    tail
}

/// Computes a 4-row tiled dot product `([w0, w1, w2, w3] @ x)` in a single pass over `x` so `x` stays in registers.
///
/// # Arguments
///
/// - `&[f32]` - First weight row of length `k`.
/// - `&[f32]` - Second weight row of length `k`.
/// - `&[f32]` - Third weight row of length `k`.
/// - `&[f32]` - Fourth weight row of length `k`.
/// - `&[f32]` - Input activation vector of length `k`.
///
/// # Returns
///
/// - `[f32; 4]` - Four inner products corresponding to the four weight rows.
#[must_use]
fn dot_f32_x4(w0: &[f32], w1: &[f32], w2: &[f32], w3: &[f32], x: &[f32]) -> [f32; 4] {
    let n: usize = x.len();
    let chunks: usize = n / 4;
    let mut a0: f32 = 0.0;
    let mut a1: f32 = 0.0;
    let mut a2: f32 = 0.0;
    let mut a3: f32 = 0.0;
    let mut b0: f32 = 0.0;
    let mut b1: f32 = 0.0;
    let mut b2: f32 = 0.0;
    let mut b3: f32 = 0.0;
    let mut c0: f32 = 0.0;
    let mut c1: f32 = 0.0;
    let mut c2: f32 = 0.0;
    let mut c3: f32 = 0.0;
    let mut d0: f32 = 0.0;
    let mut d1: f32 = 0.0;
    let mut d2: f32 = 0.0;
    let mut d3: f32 = 0.0;
    for c in 0..chunks {
        let i: usize = c * 4;
        let x0: f32 = x[i];
        let x1: f32 = x[i + 1];
        let x2: f32 = x[i + 2];
        let x3: f32 = x[i + 3];
        a0 += w0[i] * x0;
        a1 += w0[i + 1] * x1;
        a2 += w0[i + 2] * x2;
        a3 += w0[i + 3] * x3;
        b0 += w1[i] * x0;
        b1 += w1[i + 1] * x1;
        b2 += w1[i + 2] * x2;
        b3 += w1[i + 3] * x3;
        c0 += w2[i] * x0;
        c1 += w2[i + 1] * x1;
        c2 += w2[i + 2] * x2;
        c3 += w2[i + 3] * x3;
        d0 += w3[i] * x0;
        d1 += w3[i + 1] * x1;
        d2 += w3[i + 2] * x2;
        d3 += w3[i + 3] * x3;
    }
    let mut r0: f32 = (a0 + a1) + (a2 + a3);
    let mut r1: f32 = (b0 + b1) + (b2 + b3);
    let mut r2: f32 = (c0 + c1) + (c2 + c3);
    let mut r3: f32 = (d0 + d1) + (d2 + d3);
    for i in (chunks * 4)..n {
        let xv: f32 = x[i];
        r0 += w0[i] * xv;
        r1 += w1[i] * xv;
        r2 += w2[i] * xv;
        r3 += w3[i] * xv;
    }
    [r0, r1, r2, r3]
}

/// Computes a 4x4 register-tiled matrix inner product (`[w0..w3] @ [x0..x3]^T`) reading each weight row once across four frames.
///
/// # Arguments
///
/// - `[&[f32]; 4]` - Four weight rows of length `k`.
/// - `[&[f32]; 4]` - Four input frame vectors of length `k`.
///
/// # Returns
///
/// - `[[f32; 4]; 4]` - Output `[frame_idx][row_idx]` dot products.
#[must_use]
fn dot_f32_4x4(w: [&[f32]; 4], x: [&[f32]; 4]) -> [[f32; 4]; 4] {
    let n: usize = x[0].len();
    let mut acc: [[f32; 4]; 4] = [[0.0; 4]; 4];
    for i in 0..n {
        let w0: f32 = w[0][i];
        let w1: f32 = w[1][i];
        let w2: f32 = w[2][i];
        let w3: f32 = w[3][i];
        let xv0: f32 = x[0][i];
        acc[0][0] += w0 * xv0;
        acc[0][1] += w1 * xv0;
        acc[0][2] += w2 * xv0;
        acc[0][3] += w3 * xv0;
        let xv1: f32 = x[1][i];
        acc[1][0] += w0 * xv1;
        acc[1][1] += w1 * xv1;
        acc[1][2] += w2 * xv1;
        acc[1][3] += w3 * xv1;
        let xv2: f32 = x[2][i];
        acc[2][0] += w0 * xv2;
        acc[2][1] += w1 * xv2;
        acc[2][2] += w2 * xv2;
        acc[2][3] += w3 * xv2;
        let xv3: f32 = x[3][i];
        acc[3][0] += w0 * xv3;
        acc[3][1] += w1 * xv3;
        acc[3][2] += w2 * xv3;
        acc[3][3] += w3 * xv3;
    }
    acc
}

/// Computes a contiguous row band `[row_start..row_end)` of `Y = X @ W^T + bias` into `band_out` (`[seq_len, band_rows]`).
///
/// # Arguments
///
/// - `&QuantTensor` - Weight matrix `[in_dim, out_dim]` in GGML layout.
/// - `Option<&[f32]>` - Optional bias slice of length `out_dim`.
/// - `&[f32]` - Input matrix `[seq_len, in_dim]` row-major by frame.
/// - `usize` - Number of sequence frames (`seq_len`).
/// - `usize` - Inclusive start output row index.
/// - `usize` - Exclusive end output row index.
/// - `&mut [f32]` - Output buffer of length `seq_len * (row_end - row_start)`.
fn matmul_quant_band(
    weight: &QuantTensor,
    bias: Option<&[f32]>,
    input: &[f32],
    seq_len: usize,
    row_start: usize,
    row_end: usize,
    band_out: &mut [f32],
) {
    let in_dim: usize = weight.ne0();
    let band_rows: usize = row_end - row_start;
    let Ok(rb) = weight.quant.row_bytes(in_dim) else {
        return;
    };
    let mut w_buf0: Vec<f32> = vec![0.0; in_dim];
    let mut w_buf1: Vec<f32> = vec![0.0; in_dim];
    let mut w_buf2: Vec<f32> = vec![0.0; in_dim];
    let mut w_buf3: Vec<f32> = vec![0.0; in_dim];
    let mut r: usize = row_start;
    while r + 4 <= row_end {
        let lr: usize = r - row_start;
        let _: Result<(), String> = dequantize_row(
            weight.quant,
            &weight.data[r * rb..(r + 1) * rb],
            &mut w_buf0,
        );
        let _: Result<(), String> = dequantize_row(
            weight.quant,
            &weight.data[(r + 1) * rb..(r + 2) * rb],
            &mut w_buf1,
        );
        let _: Result<(), String> = dequantize_row(
            weight.quant,
            &weight.data[(r + 2) * rb..(r + 3) * rb],
            &mut w_buf2,
        );
        let _: Result<(), String> = dequantize_row(
            weight.quant,
            &weight.data[(r + 3) * rb..(r + 4) * rb],
            &mut w_buf3,
        );
        let (b0, b1, b2, b3): (f32, f32, f32, f32) = match bias {
            Some(bv) => (bv[r], bv[r + 1], bv[r + 2], bv[r + 3]),
            None => (0.0, 0.0, 0.0, 0.0),
        };
        let mut t: usize = 0;
        while t + 4 <= seq_len {
            let x0: &[f32] = &input[t * in_dim..(t + 1) * in_dim];
            let x1: &[f32] = &input[(t + 1) * in_dim..(t + 2) * in_dim];
            let x2: &[f32] = &input[(t + 2) * in_dim..(t + 3) * in_dim];
            let x3: &[f32] = &input[(t + 3) * in_dim..(t + 4) * in_dim];
            let tile: [[f32; 4]; 4] =
                dot_f32_4x4([&w_buf0, &w_buf1, &w_buf2, &w_buf3], [x0, x1, x2, x3]);
            for (dt, row_vals) in tile.iter().enumerate() {
                let dst_base: usize = (t + dt) * band_rows + lr;
                band_out[dst_base] = row_vals[0] + b0;
                band_out[dst_base + 1] = row_vals[1] + b1;
                band_out[dst_base + 2] = row_vals[2] + b2;
                band_out[dst_base + 3] = row_vals[3] + b3;
            }
            t += 4;
        }
        while t < seq_len {
            let x_t: &[f32] = &input[t * in_dim..(t + 1) * in_dim];
            let dots: [f32; 4] = dot_f32_x4(&w_buf0, &w_buf1, &w_buf2, &w_buf3, x_t);
            let dst_base: usize = t * band_rows + lr;
            band_out[dst_base] = dots[0] + b0;
            band_out[dst_base + 1] = dots[1] + b1;
            band_out[dst_base + 2] = dots[2] + b2;
            band_out[dst_base + 3] = dots[3] + b3;
            t += 1;
        }
        r += 4;
    }
    while r < row_end {
        let lr: usize = r - row_start;
        let _: Result<(), String> = dequantize_row(
            weight.quant,
            &weight.data[r * rb..(r + 1) * rb],
            &mut w_buf0,
        );
        let bv: f32 = bias.map(|b: &[f32]| b[r]).unwrap_or(0.0);
        for t in 0..seq_len {
            let x_t: &[f32] = &input[t * in_dim..(t + 1) * in_dim];
            band_out[t * band_rows + lr] = dot_f32_fast(&w_buf0, x_t) + bv;
        }
        r += 1;
    }
}

/// Computes `out = input @ weight^T + bias` for quantized weight `[in_dim, out_dim]` and row-major `input [seq_len, in_dim]`, parallelizing across output row bands on native platforms.
///
/// # Arguments
///
/// - `&QuantTensor` - Quantized weight tensor `[in_dim, out_dim]`.
/// - `Option<&[f32]>` - Optional bias vector of length `out_dim`.
/// - `&[f32]` - Flattened activation matrix `[seq_len, in_dim]`.
/// - `usize` - Sequence length (`seq_len`).
/// - `&mut [f32]` - Output buffer `[seq_len, out_dim]`.
/// - `usize` - Maximum CPU worker threads (`>= 1`).
pub(crate) fn linear_quant(
    weight: &QuantTensor,
    bias: Option<&[f32]>,
    input: &[f32],
    seq_len: usize,
    out: &mut [f32],
    n_threads: usize,
) {
    let out_dim: usize = weight.n_rows();
    if seq_len == 0 || out_dim == 0 {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let workers: usize = n_threads.max(1).min(out_dim / 16).max(1);
        if workers > 1 && out_dim >= GGUF_MATMUL_PARALLEL_MIN_ROWS {
            if seq_len == 1 {
                let rows_per: usize = out_dim.div_ceil(workers);
                scope(|sc: &thread::Scope<'_, '_>| {
                    for (wi, chunk) in out.chunks_mut(rows_per).enumerate() {
                        let r_start: usize = wi * rows_per;
                        let r_end: usize = r_start + chunk.len();
                        let _: ScopedJoinHandle<'_, ()> = sc.spawn(move || {
                            matmul_quant_band(weight, bias, input, 1, r_start, r_end, chunk);
                        });
                    }
                });
                return;
            }
            let rows_per: usize = out_dim.div_ceil(workers);
            let mut bands: Vec<(usize, usize, Vec<f32>)> = Vec::with_capacity(workers);
            let mut cursor: usize = 0;
            while cursor < out_dim {
                let end: usize = (cursor + rows_per).min(out_dim);
                bands.push((cursor, end, vec![0.0; seq_len * (end - cursor)]));
                cursor = end;
            }
            scope(|sc: &thread::Scope<'_, '_>| {
                for (r_start, r_end, band_buf) in bands.iter_mut() {
                    let rs: usize = *r_start;
                    let re: usize = *r_end;
                    let _: ScopedJoinHandle<'_, ()> = sc.spawn(move || {
                        matmul_quant_band(weight, bias, input, seq_len, rs, re, band_buf);
                    });
                }
            });
            for (r_start, r_end, band_buf) in bands.iter() {
                let band_w: usize = r_end - r_start;
                for t in 0..seq_len {
                    let src: &[f32] = &band_buf[t * band_w..(t + 1) * band_w];
                    let dst: &mut [f32] = &mut out[t * out_dim + *r_start..t * out_dim + *r_end];
                    dst.copy_from_slice(src);
                }
            }
            return;
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _: usize = n_threads;
    matmul_quant_band(weight, bias, input, seq_len, 0, out_dim, out);
}

/// Reads exact byte slice `buf` from `reader`, returning `ERR_GGUF_TRUNCATED` on short reads.
///
/// # Arguments
///
/// - `&mut R` - Input byte stream.
/// - `&mut [u8]` - Destination buffer.
///
/// # Returns
///
/// - `Result<(), String>` - Success or truncation error.
fn read_exact_bytes<R>(reader: &mut R, buf: &mut [u8]) -> Result<(), String>
where
    R: Read,
{
    reader
        .read_exact(buf)
        .map_err(|err: io::Error| format!("{ERR_GGUF_TRUNCATED}: {err}"))
}

/// Reads a single `u8` from `reader`.
///
/// # Arguments
///
/// - `&mut R` - Input byte stream.
///
/// # Returns
///
/// - `Result<u8, String>` - Decoded byte or EOF error.
fn read_u8_stream<R>(reader: &mut R) -> Result<u8, String>
where
    R: Read,
{
    let mut b: [u8; 1] = [0u8; 1];
    read_exact_bytes(reader, &mut b)?;
    Ok(b[0])
}

/// Reads a little-endian `u16` from `reader`.
///
/// # Arguments
///
/// - `&mut R` - Input byte stream.
///
/// # Returns
///
/// - `Result<u16, String>` - Decoded integer or EOF error.
fn read_u16_stream<R>(reader: &mut R) -> Result<u16, String>
where
    R: Read,
{
    let mut b: [u8; 2] = [0u8; 2];
    read_exact_bytes(reader, &mut b)?;
    Ok(u16::from_le_bytes(b))
}

/// Reads a little-endian `u32` from `reader`.
///
/// # Arguments
///
/// - `&mut R` - Input byte stream.
///
/// # Returns
///
/// - `Result<u32, String>` - Decoded integer or EOF error.
fn read_u32_stream<R>(reader: &mut R) -> Result<u32, String>
where
    R: Read,
{
    let mut b: [u8; 4] = [0u8; 4];
    read_exact_bytes(reader, &mut b)?;
    Ok(u32::from_le_bytes(b))
}

/// Reads a little-endian `u64` from `reader`.
///
/// # Arguments
///
/// - `&mut R` - Input byte stream.
///
/// # Returns
///
/// - `Result<u64, String>` - Decoded integer or EOF error.
fn read_u64_stream<R>(reader: &mut R) -> Result<u64, String>
where
    R: Read,
{
    let mut b: [u8; 8] = [0u8; 8];
    read_exact_bytes(reader, &mut b)?;
    Ok(u64::from_le_bytes(b))
}

/// Reads a GGUF length-prefixed UTF-8 string (`u64` length + bytes).
///
/// # Arguments
///
/// - `&mut R` - Input byte stream.
///
/// # Returns
///
/// - `Result<String, String>` - Decoded string or limit/EOF error.
fn read_gguf_string<R>(reader: &mut R) -> Result<String, String>
where
    R: Read,
{
    let len_u64: u64 = read_u64_stream(reader)?;
    if len_u64 > GGUF_MAX_STRING_BYTES {
        return Err(format!("{ERR_GGUF_HEADER_LIMIT}: string length {len_u64}"));
    }
    let len: usize = usize::try_from(len_u64).map_err(|_| ERR_GGUF_HEADER_LIMIT.to_string())?;
    let mut bytes: Vec<u8> = vec![0u8; len];
    read_exact_bytes(reader, &mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Skips `byte_len` bytes forward in `reader` using `Seek`.
///
/// # Arguments
///
/// - `&mut R` - Seekable byte stream.
/// - `u64` - Number of bytes to advance.
///
/// # Returns
///
/// - `Result<(), String>` - Completion status or I/O error.
fn skip_stream_bytes<R>(reader: &mut R, byte_len: u64) -> Result<(), String>
where
    R: Seek,
{
    let delta: i64 = i64::try_from(byte_len).map_err(|_| ERR_GGUF_HEADER_LIMIT.to_string())?;
    let _: u64 = reader
        .seek(SeekFrom::Current(delta))
        .map_err(|err: io::Error| format!("{ERR_GGUF_TRUNCATED}: {err}"))?;
    Ok(())
}

/// Returns fixed scalar byte width for a primitive GGUF metadata type (`None` for string/array).
///
/// # Arguments
///
/// - `u32` - GGUF value type discriminant.
///
/// # Returns
///
/// - `Option<u64>` - Fixed byte size or `None`.
#[must_use]
fn gguf_scalar_byte_size(vtype: u32) -> Option<u64> {
    match vtype {
        GGUF_VAL_UINT8 | GGUF_VAL_INT8 | GGUF_VAL_BOOL => Some(1),
        GGUF_VAL_UINT16 | GGUF_VAL_INT16 => Some(2),
        GGUF_VAL_UINT32 | GGUF_VAL_INT32 | GGUF_VAL_FLOAT32 => Some(4),
        GGUF_VAL_UINT64 | GGUF_VAL_INT64 | GGUF_VAL_FLOAT64 => Some(8),
        _ => None,
    }
}

/// Returns `true` when an array metadata key should be retained in memory for local STT inference.
///
/// # Arguments
///
/// - `&str` - Metadata key name.
///
/// # Returns
///
/// - `bool` - `true` when array elements must be stored instead of skipped.
#[must_use]
fn should_retain_gguf_array(key: &str) -> bool {
    key.starts_with(GGUF_PREFIX_COHERE_V2)
        || key == GGUF_KEY_TOKENIZER_TOKENS
        || key == GGUF_KEY_TOKENIZER_TOKEN_TYPE
        || key == GGUF_KEY_GENERAL_LANGUAGES
}

/// Parses or skips a single GGUF metadata value according to its type discriminant.
///
/// # Arguments
///
/// - `&mut R` - Seekable input stream positioned at the value payload.
/// - `&str` - Metadata key name (used to decide whether large arrays are retained).
/// - `u32` - GGUF value type discriminant.
///
/// # Returns
///
/// - `Result<GgufValue, String>` - Decoded or skipped metadata value.
fn read_gguf_value<R>(reader: &mut R, key: &str, vtype: u32) -> Result<GgufValue, String>
where
    R: Read + Seek,
{
    match vtype {
        GGUF_VAL_UINT8 => Ok(GgufValue::U8(read_u8_stream(reader)?)),
        GGUF_VAL_INT8 => Ok(GgufValue::I8(read_u8_stream(reader)? as i8)),
        GGUF_VAL_UINT16 => Ok(GgufValue::U16(read_u16_stream(reader)?)),
        GGUF_VAL_INT16 => Ok(GgufValue::I16(read_u16_stream(reader)? as i16)),
        GGUF_VAL_UINT32 => Ok(GgufValue::U32(read_u32_stream(reader)?)),
        GGUF_VAL_INT32 => Ok(GgufValue::I32(read_u32_stream(reader)? as i32)),
        GGUF_VAL_FLOAT32 => Ok(GgufValue::F32(f32::from_bits(read_u32_stream(reader)?))),
        GGUF_VAL_BOOL => Ok(GgufValue::Bool(read_u8_stream(reader)? != 0)),
        GGUF_VAL_STRING => Ok(GgufValue::Str(read_gguf_string(reader)?)),
        GGUF_VAL_UINT64 => Ok(GgufValue::U64(read_u64_stream(reader)?)),
        GGUF_VAL_INT64 => Ok(GgufValue::I64(read_u64_stream(reader)? as i64)),
        GGUF_VAL_FLOAT64 => Ok(GgufValue::F64(f64::from_bits(read_u64_stream(reader)?))),
        GGUF_VAL_ARRAY => read_gguf_array_value(reader, key),
        other => Err(format!("unsupported GGUF metadata value type {other}")),
    }
}

/// Parses or skips a GGUF homogeneous metadata array.
///
/// # Arguments
///
/// - `&mut R` - Seekable input stream positioned at the array header.
/// - `&str` - Metadata key name.
///
/// # Returns
///
/// - `Result<GgufValue, String>` - Retained typed array or `GgufValue::Ignored`.
fn read_gguf_array_value<R>(reader: &mut R, key: &str) -> Result<GgufValue, String>
where
    R: Read + Seek,
{
    let elem_type: u32 = read_u32_stream(reader)?;
    let count_u64: u64 = read_u64_stream(reader)?;
    let retain: bool = should_retain_gguf_array(key);
    if !retain {
        if let Some(elem_sz) = gguf_scalar_byte_size(elem_type) {
            let total_skip: u64 = count_u64
                .checked_mul(elem_sz)
                .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())?;
            skip_stream_bytes(reader, total_skip)?;
            return Ok(GgufValue::Ignored);
        }
        for _ in 0..count_u64 {
            let _: GgufValue = read_gguf_value(reader, "", elem_type)?;
        }
        return Ok(GgufValue::Ignored);
    }
    let count: usize = usize::try_from(count_u64).map_err(|_| ERR_GGUF_HEADER_LIMIT.to_string())?;
    match elem_type {
        GGUF_VAL_STRING => {
            let mut items: Vec<String> = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(read_gguf_string(reader)?);
            }
            Ok(GgufValue::StrArray(items))
        }
        GGUF_VAL_INT32 => {
            let mut items: Vec<i32> = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(read_u32_stream(reader)? as i32);
            }
            Ok(GgufValue::I32Array(items))
        }
        GGUF_VAL_UINT32 => {
            let mut items: Vec<u32> = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(read_u32_stream(reader)?);
            }
            Ok(GgufValue::U32Array(items))
        }
        other => {
            if let Some(elem_sz) = gguf_scalar_byte_size(other) {
                let total_skip: u64 = count_u64
                    .checked_mul(elem_sz)
                    .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())?;
                skip_stream_bytes(reader, total_skip)?;
                Ok(GgufValue::Ignored)
            } else {
                Err(format!(
                    "unsupported retained GGUF array elem type {other} for `{key}`"
                ))
            }
        }
    }
}

/// Parses a GGUF v2/v3 file header, metadata KV table, and tensor directory from any seekable reader.
///
/// # Arguments
///
/// - `&mut R` - Seekable binary stream positioned at offset 0.
///
/// # Returns
///
/// - `Result<GgufParsedHeader, String>` - Parsed metadata and tensor offsets, or format error.
pub(crate) fn parse_gguf_header<R>(reader: &mut R) -> Result<GgufParsedHeader, String>
where
    R: Read + Seek,
{
    let mut magic: [u8; 4] = [0u8; 4];
    read_exact_bytes(reader, &mut magic)?;
    if &magic != GGUF_MAGIC {
        return Err(ERR_GGUF_INVALID_MAGIC.to_string());
    }
    let version: u32 = read_u32_stream(reader)?;
    if !(GGUF_MIN_VERSION..=GGUF_MAX_VERSION).contains(&version) {
        return Err(format!("{ERR_GGUF_UNSUPPORTED_VERSION}: {version}"));
    }
    let n_tensors: u64 = read_u64_stream(reader)?;
    let n_kv: u64 = read_u64_stream(reader)?;
    if n_tensors > GGUF_MAX_TENSOR_COUNT || n_kv > GGUF_MAX_KV_COUNT {
        return Err(ERR_GGUF_HEADER_LIMIT.to_string());
    }
    let mut kv: HashMap<String, GgufValue> = HashMap::with_capacity(n_kv as usize);
    let mut alignment: u64 = GGUF_DEFAULT_ALIGNMENT;
    for _ in 0..n_kv {
        let key: String = read_gguf_string(reader)?;
        let vtype: u32 = read_u32_stream(reader)?;
        let val: GgufValue = read_gguf_value(reader, &key, vtype)?;
        if key == GGUF_KEY_GENERAL_ALIGNMENT {
            if let GgufValue::U32(a) = val
                && a > 0
            {
                alignment = u64::from(a);
            } else if let GgufValue::U64(a) = val
                && a > 0
            {
                alignment = a;
            }
        }
        if !matches!(val, GgufValue::Ignored) {
            let _: Option<GgufValue> = kv.insert(key, val);
        }
    }
    let mut tensors: HashMap<String, GgufTensorMeta> = HashMap::with_capacity(n_tensors as usize);
    for _ in 0..n_tensors {
        let name: String = read_gguf_string(reader)?;
        let n_dims: u32 = read_u32_stream(reader)?;
        if n_dims == 0 || n_dims > GGUF_MAX_TENSOR_DIMS {
            return Err(format!(
                "{ERR_GGUF_HEADER_LIMIT}: tensor `{name}` dims {n_dims}"
            ));
        }
        let mut dims: Vec<usize> = Vec::with_capacity(n_dims as usize);
        for _ in 0..n_dims {
            let d_u64: u64 = read_u64_stream(reader)?;
            let d: usize = usize::try_from(d_u64).map_err(|_| ERR_GGUF_HEADER_LIMIT.to_string())?;
            dims.push(d);
        }
        let type_code: u32 = read_u32_stream(reader)?;
        let quant: GgmlQuantType = GgmlQuantType::from_gguf_code(type_code)?;
        let byte_offset: u64 = read_u64_stream(reader)?;
        let rb: usize = quant.row_bytes(dims[0])?;
        let n_rows: usize = dims[1..].iter().copied().product::<usize>().max(1);
        let byte_len: usize = rb
            .checked_mul(n_rows)
            .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())?;
        let _: Option<GgufTensorMeta> = tensors.insert(
            name.clone(),
            GgufTensorMeta {
                name,
                dims,
                quant,
                byte_offset,
                byte_len,
            },
        );
    }
    let header_end: u64 = reader
        .stream_position()
        .map_err(|err: io::Error| format!("{ERR_GGUF_TRUNCATED}: {err}"))?;
    let data_offset: u64 = header_end.div_ceil(alignment) * alignment;
    Ok(GgufParsedHeader {
        data_offset,
        kv,
        tensors,
    })
}

/// Loads all GGUF tensors whose names satisfy `keep` by seeking directly to each tensor payload.
///
/// # Arguments
///
/// - `&mut R` - Seekable GGUF binary stream.
/// - `&GgufParsedHeader` - Previously parsed GGUF header and tensor directory.
/// - `F` - Predicate selecting tensor names to read into memory.
///
/// # Returns
///
/// - `Result<HashMap<String, QuantTensor>, String>` - Loaded tensor map or I/O error.
pub(crate) fn load_gguf_tensors_filtered<R, F>(
    reader: &mut R,
    header: &GgufParsedHeader,
    keep: F,
) -> Result<HashMap<String, QuantTensor>, String>
where
    R: Read + Seek,
    F: Fn(&str) -> bool,
{
    let mut selected: Vec<&GgufTensorMeta> = header
        .tensors
        .values()
        .filter(|meta: &&GgufTensorMeta| keep(meta.name.as_str()))
        .collect();
    selected.sort_by_key(|meta: &&GgufTensorMeta| meta.byte_offset);
    let mut loaded: HashMap<String, QuantTensor> = HashMap::with_capacity(selected.len());
    for meta in selected {
        let abs_off: u64 = header
            .data_offset
            .checked_add(meta.byte_offset)
            .ok_or_else(|| ERR_GGUF_HEADER_LIMIT.to_string())?;
        let _: u64 = reader
            .seek(SeekFrom::Start(abs_off))
            .map_err(|err: io::Error| format!("seek tensor `{}` failed: {err}", meta.name))?;
        let mut data: Vec<u8> = vec![0u8; meta.byte_len];
        read_exact_bytes(reader, &mut data)?;
        let _: Option<QuantTensor> = loaded.insert(
            meta.name.clone(),
            QuantTensor {
                dims: meta.dims.clone(),
                quant: meta.quant,
                data,
            },
        );
    }
    Ok(loaded)
}
