use super::*;

/// Computes the logistic sigmoid `1 / (1 + exp(-x))`.
///
/// # Arguments
///
/// - `f32` - Input scalar value.
///
/// # Returns
///
/// - `f32` - Sigmoid activation value in `(0, 1)`.
#[must_use]
fn sigmoid_f32(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// Computes the SiLU / Swish activation `x / (1 + exp(-x))`.
///
/// # Arguments
///
/// - `f32` - Input scalar value.
///
/// # Returns
///
/// - `f32` - SiLU activation value.
#[must_use]
fn silu_f32(x: f32) -> f32 {
    x / (1.0 + (-x).exp())
}

/// Computes Conv2D output length `(len + 2*pad - kernel) / stride + 1` matching PyTorch floor semantics.
///
/// # Arguments
///
/// - `usize` - Input spatial or temporal extent.
/// - `usize` - Convolution kernel width.
/// - `usize` - Convolution stride.
///
/// # Returns
///
/// - `usize` - Output extent after one subsampling stage.
#[must_use]
pub(crate) fn cohere_subsample_stage_len(len: usize, kernel: usize, stride: usize) -> usize {
    if len == 0 || stride == 0 {
        return 0;
    }
    let pad: usize = (kernel - 1) / 2;
    let num: isize = (len as isize) + 2 * (pad as isize) - (kernel as isize);
    let q: isize = if num >= 0 {
        num / (stride as isize)
    } else {
        -((-num + (stride as isize) - 1) / (stride as isize))
    };
    (q + 1).max(0) as usize
}

/// Computes NeoX rotary cosine and sine lookup tables `[n_pos, head_dim]` matching PyTorch `CohereAsrV2RotaryEmbedding`.
///
/// # Arguments
///
/// - `f32` - RoPE base frequency (`10000.0`).
/// - `usize` - Even per-head dimension (`96` or `128`).
/// - `usize` - Starting position index (`pos0`).
/// - `usize` - Number of positions to tabulate.
///
/// # Returns
///
/// - `(Vec<f32>, Vec<f32>)` - Tuple `(cos_table, sin_table)` each of length `n_pos * head_dim`.
#[must_use]
pub(crate) fn build_rope_tables(
    theta: f32,
    head_dim: usize,
    pos0: usize,
    n_pos: usize,
) -> (Vec<f32>, Vec<f32>) {
    let half: usize = head_dim / 2;
    let mut inv_freq: Vec<f32> = Vec::with_capacity(half);
    for i in 0..half {
        let exp: f64 = f64::from((2 * i) as f32 / (head_dim as f32));
        let p: f32 = f64::from(theta).powf(exp) as f32;
        inv_freq.push(1.0 / p);
    }
    let mut cos_out: Vec<f32> = vec![0.0; n_pos * head_dim];
    let mut sin_out: Vec<f32> = vec![0.0; n_pos * head_dim];
    for t in 0..n_pos {
        let pos: f32 = (pos0 + t) as f32;
        let base: usize = t * head_dim;
        for i in 0..half {
            let freq: f64 = f64::from(pos * inv_freq[i]);
            let cv: f32 = freq.cos() as f32;
            let sv: f32 = freq.sin() as f32;
            cos_out[base + i] = cv;
            cos_out[base + i + half] = cv;
            sin_out[base + i] = sv;
            sin_out[base + i + half] = sv;
        }
    }
    (cos_out, sin_out)
}

/// Applies NeoX `rotate_half` rotary embedding in-place to a single head vector `vec` of length `head_dim`.
///
/// # Arguments
///
/// - `&mut [f32]` - Head query or key vector of length `head_dim`.
/// - `&[f32]` - Cosine slice for this position of length `head_dim`.
/// - `&[f32]` - Sine slice for this position of length `head_dim`.
pub(crate) fn apply_rope_neox_head(vec: &mut [f32], cos: &[f32], sin: &[f32]) {
    let half: usize = vec.len() / 2;
    for i in 0..half {
        let x1: f32 = vec[i];
        let x2: f32 = vec[i + half];
        let c: f32 = cos[i];
        let s: f32 = sin[i];
        vec[i] = x1 * c - x2 * s;
        vec[i + half] = x2 * c + x1 * s;
    }
}

/// Applies RMSNorm `x * rsqrt(mean(x^2) + eps) * weight` row-wise over `[seq_len, dim]` into `out`.
///
/// # Arguments
///
/// - `&[f32]` - Input tensor `[seq_len, dim]`.
/// - `&[f32]` - Scale weight vector `[dim]`.
/// - `f32` - RMSNorm stabilizer epsilon.
/// - `usize` - Number of rows (`seq_len`).
/// - `&mut [f32]` - Output buffer `[seq_len, dim]`.
pub(crate) fn rms_norm_rows(
    input: &[f32],
    weight: &[f32],
    eps: f32,
    seq_len: usize,
    out: &mut [f32],
) {
    let dim: usize = weight.len();
    let inv_dim: f64 = 1.0 / (dim as f64);
    let eps_f64: f64 = f64::from(eps);
    for t in 0..seq_len {
        let base: usize = t * dim;
        let src: &[f32] = &input[base..base + dim];
        let dst: &mut [f32] = &mut out[base..base + dim];
        let mut sum_sq: f64 = 0.0;
        for v in src {
            let vf: f64 = f64::from(*v);
            sum_sq += vf * vf;
        }
        let inv_rms: f32 = (1.0 / (sum_sq * inv_dim + eps_f64).sqrt()) as f32;
        for i in 0..dim {
            dst[i] = src[i] * inv_rms * weight[i];
        }
    }
}

/// Applies per-head RMSNorm in-place across `[seq_len, n_heads * head_dim]`.
///
/// # Arguments
///
/// - `&mut [f32]` - Flattened multi-head tensor `[seq_len, n_heads * head_dim]`.
/// - `&[f32]` - Shared per-head RMSNorm scale vector `[head_dim]`.
/// - `f32` - RMSNorm epsilon.
/// - `usize` - Number of sequence frames (`seq_len`).
/// - `usize` - Number of heads (`n_heads`).
pub(crate) fn rms_norm_heads_inplace(
    data: &mut [f32],
    weight: &[f32],
    eps: f32,
    seq_len: usize,
    n_heads: usize,
) {
    let hd: usize = weight.len();
    let inv_hd: f64 = 1.0 / (hd as f64);
    let eps_f64: f64 = f64::from(eps);
    for t in 0..seq_len {
        for h in 0..n_heads {
            let base: usize = (t * n_heads + h) * hd;
            let slice: &mut [f32] = &mut data[base..base + hd];
            let mut sum_sq: f64 = 0.0;
            for v in slice.iter() {
                let vf: f64 = f64::from(*v);
                sum_sq += vf * vf;
            }
            let inv_rms: f32 = (1.0 / (sum_sq * inv_hd + eps_f64).sqrt()) as f32;
            for i in 0..hd {
                slice[i] = slice[i] * inv_rms * weight[i];
            }
        }
    }
}

/// Computes in-place numerically stable softmax over `scores`.
///
/// # Arguments
///
/// - `&mut [f32]` - Attention logits replaced with normalized probabilities summing to `1.0`.
pub(crate) fn softmax_inplace(scores: &mut [f32]) {
    if scores.is_empty() {
        return;
    }
    let mut max_v: f32 = f32::NEG_INFINITY;
    for s in scores.iter() {
        if *s > max_v {
            max_v = *s;
        }
    }
    let mut sum: f32 = 0.0;
    for s in scores.iter_mut() {
        let e: f32 = (*s - max_v).exp();
        *s = e;
        sum += e;
    }
    let inv: f32 = if sum > 0.0 { 1.0 / sum } else { 0.0 };
    for s in scores.iter_mut() {
        *s *= inv;
    }
}

/// Parses a SentencePiece hex byte-fallback token (`"<0xHH>"` or `"<0x+H>"`) into its byte value.
///
/// # Arguments
///
/// - `&str` - Candidate token string.
///
/// # Returns
///
/// - `Option<u8>` - Decoded byte value when the token matches `<0xHH>`.
#[must_use]
fn parse_byte_token(tok: &str) -> Option<u8> {
    let bytes: &[u8] = tok.as_bytes();
    if bytes.len() != 6 || !tok.starts_with(COHERE_BYTE_TOKEN_PREFIX) || bytes[5] != b'>' {
        return None;
    }
    let hex_val: fn(u8) -> Option<u8> = |b: u8| -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    };
    if bytes[3] == b'+' {
        return hex_val(bytes[4]);
    }
    let hi: u8 = hex_val(bytes[3])?;
    let lo: u8 = hex_val(bytes[4])?;
    Some((hi << 4) | lo)
}

/// Detokenizes generated token IDs into clean UTF-8 text (skipping special tokens, replacing `▁` with space, reconstructing `<0xHH>` byte runs, and trimming).
///
/// # Arguments
///
/// - `&[i32]` - Generated token ID sequence excluding prompt and EOS.
/// - `&[String]` - Model vocabulary token strings.
/// - `&[i32]` - Model vocabulary token type tags (`2` unknown, `3` control).
///
/// # Returns
///
/// - `String` - Clean decoded transcript text.
#[must_use]
pub(crate) fn detokenize_cohere_ids(
    ids: &[i32],
    vocab_tokens: &[String],
    vocab_types: &[i32],
) -> String {
    let mut fused: String = String::new();
    let mut pending_bytes: Vec<u8> = Vec::new();
    let flush_bytes: fn(&mut String, &mut Vec<u8>) = |dst: &mut String, buf: &mut Vec<u8>| {
        if buf.is_empty() {
            return;
        }
        if let Ok(valid) = from_utf8(buf.as_slice()) {
            dst.push_str(valid);
        } else {
            for _ in 0..buf.len() {
                dst.push('\u{FFFD}');
            }
        }
        buf.clear();
    };
    for &id in ids {
        if id < 0 {
            continue;
        }
        let idx: usize = id as usize;
        if idx >= vocab_tokens.len() {
            continue;
        }
        let ttype: i32 = vocab_types.get(idx).copied().unwrap_or(1);
        if ttype == COHERE_TOKEN_TYPE_CONTROL || ttype == COHERE_TOKEN_TYPE_UNKNOWN {
            continue;
        }
        let replaced: String = vocab_tokens[idx].replace(COHERE_SPM_SPACE_CHAR, " ");
        if let Some(byte_val) = parse_byte_token(&replaced) {
            pending_bytes.push(byte_val);
            continue;
        }
        flush_bytes(&mut fused, &mut pending_bytes);
        fused.push_str(&replaced);
    }
    flush_bytes(&mut fused, &mut pending_bytes);
    let stripped: &str = fused.strip_prefix(' ').unwrap_or(fused.as_str());
    stripped.trim().to_string()
}

/// Normalizes a BCP-47 or ISO language hint (`"zh-CN"`, `"en-US"`, `"auto"`, `""`) into a supported 2-letter prompt language code.
///
/// # Arguments
///
/// - `&str` - Caller-provided language hint.
/// - `&[String]` - Supported 2-letter language codes from model metadata.
///
/// # Returns
///
/// - `Option<String>` - Matched 2-letter language code, or `None` to trigger automatic `<|unklang|>` detection.
#[must_use]
pub(crate) fn normalize_cohere_language(hint: &str, supported: &[String]) -> Option<String> {
    let trimmed: &str = hint.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case(COHERE_LANG_AUTO) {
        return None;
    }
    let primary: String = trimmed
        .split(['-', '_'])
        .next()
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    let mapped: &str = match primary.as_str() {
        "cmn" | "yue" | "zho" => "zh",
        "eng" => "en",
        "jpn" => "ja",
        "kor" => "ko",
        "deu" | "ger" => "de",
        "fra" | "fre" => "fr",
        "spa" => "es",
        "ita" => "it",
        "por" => "pt",
        "nld" | "dut" => "nl",
        "pol" => "pl",
        "vie" => "vi",
        "ara" => "ar",
        "ell" | "gre" => "el",
        other => other,
    };
    if supported.iter().any(|s: &String| s.as_str() == mapped) {
        Some(mapped.to_string())
    } else {
        None
    }
}

/// Returns `true` when `text` is predominantly Chinese or Japanese script (used when joining auto-detected long-form chunks).
///
/// # Arguments
///
/// - `&str` - Combined transcript text.
///
/// # Returns
///
/// - `bool` - `true` when more than half of letters are CJK/Kana.
#[must_use]
pub(crate) fn is_cjk_or_kana_dominant(text: &str) -> bool {
    let mut letters: usize = 0;
    let mut cjk: usize = 0;
    for ch in text.chars() {
        if !ch.is_alphabetic() {
            continue;
        }
        letters += 1;
        let cp: u32 = ch as u32;
        if (0x3040..=0x30FF).contains(&cp)
            || (0x3400..=0x4DBF).contains(&cp)
            || (0x4E00..=0x9FFF).contains(&cp)
            || (0xF900..=0xFAFF).contains(&cp)
        {
            cjk += 1;
        }
    }
    cjk.saturating_mul(2) > letters
}

/// Runs the 2D convolution stage-0 (`1 -> C`, `k=3`, `s=2`, `p=1`) + bias + time mask + SiLU.
///
/// # Arguments
///
/// - `&[f32]` - Normalized mel input `[n_mels, T_mel]`.
/// - `usize` - Number of mel frequency bins (`128`).
/// - `usize` - Full mel frame count (`T_mel`).
/// - `usize` - Valid mel frame count (`L`).
/// - `&CoherePreEncodeWeights` - Pre-encoder weights containing `conv0_w` and `conv0_b`.
/// - `&CohereHParams` - Model subsampling hyperparameters.
///
/// # Returns
///
/// - `(Vec<f32>, usize, usize, usize)` - Tuple `(out_buf [C, T1, F1], T1, T1_valid, F1)`.
fn run_pre_encode_conv0(
    mel: &[f32],
    n_mels: usize,
    t_mel: usize,
    t_valid_in: usize,
    pre: &CoherePreEncodeWeights,
    hp: &CohereHParams,
) -> (Vec<f32>, usize, usize, usize) {
    let c_out: usize = hp.sub_channels;
    let k: usize = hp.sub_kernel;
    let s: usize = hp.sub_stride;
    let pad: isize = ((k - 1) / 2) as isize;
    let t_out: usize = cohere_subsample_stage_len(t_mel, k, s);
    let t_valid: usize = cohere_subsample_stage_len(t_valid_in, k, s);
    let f_out: usize = cohere_subsample_stage_len(n_mels, k, s);
    let mut out: Vec<f32> = vec![0.0; c_out * t_out * f_out];
    for oc in 0..c_out {
        let bias: f32 = pre.conv0_b[oc];
        let w_base: usize = oc * k * k;
        for ot in 0..t_valid.min(t_out) {
            let it_base: isize = (ot * s) as isize - pad;
            for of in 0..f_out {
                let if_base: isize = (of * s) as isize - pad;
                let mut acc: f32 = bias;
                for kh in 0..k {
                    let it: isize = it_base + (kh as isize);
                    if it < 0 || (it as usize) >= t_mel {
                        continue;
                    }
                    let it_u: usize = it as usize;
                    for kw in 0..k {
                        let inf: isize = if_base + (kw as isize);
                        if inf < 0 || (inf as usize) >= n_mels {
                            continue;
                        }
                        let mel_val: f32 = mel[(inf as usize) * t_mel + it_u];
                        acc += mel_val * pre.conv0_w[w_base + kh * k + kw];
                    }
                }
                out[(oc * t_out + ot) * f_out + of] = silu_f32(acc);
            }
        }
    }
    (out, t_out, t_valid, f_out)
}

/// Runs one depthwise-separable Conv2D subsampling stage (`dw 3x3 s=2 p=1 -> mask -> pw 1x1 -> mask -> SiLU`).
///
/// # Arguments
///
/// - `&[f32]` - Input feature map `[C, T_in, F_in]`.
/// - `usize` - Input time length `T_in`.
/// - `usize` - Input valid time length `T_valid_in`.
/// - `usize` - Input frequency length `F_in`.
/// - `&CohereSubsampleStage` - Depthwise and pointwise convolution parameters.
/// - `&CohereHParams` - Model subsampling hyperparameters.
///
/// # Returns
///
/// - `(Vec<f32>, usize, usize, usize)` - Tuple `(out_buf [C, T_out, F_out], T_out, T_valid_out, F_out)`.
fn run_pre_encode_dw_pw_stage(
    input: &[f32],
    t_in: usize,
    t_valid_in: usize,
    f_in: usize,
    stage: &CohereSubsampleStage,
    hp: &CohereHParams,
) -> (Vec<f32>, usize, usize, usize) {
    let ch: usize = hp.sub_channels;
    let k: usize = hp.sub_kernel;
    let s: usize = hp.sub_stride;
    let pad: isize = ((k - 1) / 2) as isize;
    let t_out: usize = cohere_subsample_stage_len(t_in, k, s);
    let t_valid: usize = cohere_subsample_stage_len(t_valid_in, k, s);
    let f_out: usize = cohere_subsample_stage_len(f_in, k, s);
    let mut dw_out: Vec<f32> = vec![0.0; ch * t_out * f_out];
    for c in 0..ch {
        let bias: f32 = stage.dw_b[c];
        let w_base: usize = c * k * k;
        let in_c_base: usize = c * t_in * f_in;
        let out_c_base: usize = c * t_out * f_out;
        for ot in 0..t_valid.min(t_out) {
            let it_base: isize = (ot * s) as isize - pad;
            for of in 0..f_out {
                let if_base: isize = (of * s) as isize - pad;
                let mut acc: f32 = bias;
                for kh in 0..k {
                    let it: isize = it_base + (kh as isize);
                    if it < 0 || (it as usize) >= t_in {
                        continue;
                    }
                    let it_off: usize = in_c_base + (it as usize) * f_in;
                    for kw in 0..k {
                        let inf: isize = if_base + (kw as isize);
                        if inf < 0 || (inf as usize) >= f_in {
                            continue;
                        }
                        acc += input[it_off + (inf as usize)] * stage.dw_w[w_base + kh * k + kw];
                    }
                }
                dw_out[out_c_base + ot * f_out + of] = acc;
            }
        }
    }
    let tf: usize = t_out * f_out;
    let valid_t: usize = t_valid.min(t_out);
    let mut pw_in_t: Vec<f32> = vec![0.0; valid_t * f_out * ch];
    for ot in 0..valid_t {
        for of in 0..f_out {
            let dst_base: usize = (ot * f_out + of) * ch;
            let spatial_off: usize = ot * f_out + of;
            for ic in 0..ch {
                pw_in_t[dst_base + ic] = dw_out[ic * tf + spatial_off];
            }
        }
    }
    let mut pw_out: Vec<f32> = vec![0.0; ch * t_out * f_out];
    for oc in 0..ch {
        let w_row: &[f32] = &stage.pw_w[oc * ch..(oc + 1) * ch];
        let bias: f32 = stage.pw_b[oc];
        let out_c_base: usize = oc * tf;
        for ot in 0..valid_t {
            for of in 0..f_out {
                let spatial_off: usize = ot * f_out + of;
                let x_vec: &[f32] = &pw_in_t[spatial_off * ch..(spatial_off + 1) * ch];
                pw_out[out_c_base + spatial_off] = silu_f32(dot_f32_fast(w_row, x_vec) + bias);
            }
        }
    }
    (pw_out, t_out, t_valid, f_out)
}

/// Runs the complete Conformer pre-encoder subsampler + linear projection producing `[T_full, d_model]`.
///
/// # Arguments
///
/// - `&[f32]` - Normalized mel spectrogram `[n_mels, T_mel]`.
/// - `usize` - Full mel frame count `T_mel`.
/// - `usize` - Valid mel frame count `L`.
/// - `&CoherePreEncodeWeights` - Subsampler weights.
/// - `&CohereHParams` - Model hyperparameters.
/// - `usize` - CPU worker thread count.
///
/// # Returns
///
/// - `(Vec<f32>, usize, usize)` - Tuple `(encoder_input [T_full, d_model], T_full, T_valid)`.
pub(crate) fn run_cohere_pre_encode(
    mel: &[f32],
    t_mel: usize,
    t_mel_valid: usize,
    pre: &CoherePreEncodeWeights,
    hp: &CohereHParams,
    n_threads: usize,
) -> (Vec<f32>, usize, usize) {
    let (mut feat, mut t_cur, mut t_val, mut f_cur): (Vec<f32>, usize, usize, usize) =
        run_pre_encode_conv0(mel, hp.n_mels, t_mel, t_mel_valid, pre, hp);
    for stage in &pre.stages {
        let next: (Vec<f32>, usize, usize, usize) =
            run_pre_encode_dw_pw_stage(&feat, t_cur, t_val, f_cur, stage, hp);
        feat = next.0;
        t_cur = next.1;
        t_val = next.2;
        f_cur = next.3;
    }
    let ch: usize = hp.sub_channels;
    let flat_dim: usize = ch * f_cur;
    let mut flat: Vec<f32> = vec![0.0; t_cur * flat_dim];
    for t in 0..t_cur {
        let dst_t: usize = t * flat_dim;
        for c in 0..ch {
            let src_off: usize = (c * t_cur + t) * f_cur;
            flat[dst_t + c * f_cur..dst_t + (c + 1) * f_cur]
                .copy_from_slice(&feat[src_off..src_off + f_cur]);
        }
    }
    let mut proj_out: Vec<f32> = vec![0.0; t_cur * hp.enc_d_model];
    linear_quant(
        &pre.out_w,
        Some(pre.out_b.as_slice()),
        &flat,
        t_cur,
        &mut proj_out,
        n_threads,
    );
    (proj_out, t_cur, t_val)
}

/// Runs one SwiGLU FFN sub-layer (`down(silu(gate(h)) * up(h))`) adding `residual_scale * out` into `x`.
///
/// # Arguments
///
/// - `&mut [f32]` - Residual hidden state `[seq_len, dim]` updated in-place.
/// - `&[f32]` - RMSNormed input `[seq_len, dim]`.
/// - `(&QuantTensor, Option<&[f32]>)` - Gate weight and optional bias.
/// - `(&QuantTensor, Option<&[f32]>)` - Up weight and optional bias.
/// - `(&QuantTensor, Option<&[f32]>)` - Down weight and optional bias.
/// - `(f32, usize, usize)` - Tuple `(residual_scale, seq_len, n_threads)`.
pub(crate) fn run_swiglu_residual(
    x: &mut [f32],
    h: &[f32],
    gate: (&QuantTensor, Option<&[f32]>),
    up: (&QuantTensor, Option<&[f32]>),
    down: (&QuantTensor, Option<&[f32]>),
    cfg: (f32, usize, usize),
) {
    let (residual_scale, seq_len, n_threads): (f32, usize, usize) = cfg;
    let d_ff: usize = gate.0.n_rows();
    let d_out: usize = down.0.n_rows();
    let mut g_buf: Vec<f32> = vec![0.0; seq_len * d_ff];
    let mut u_buf: Vec<f32> = vec![0.0; seq_len * d_ff];
    linear_quant(gate.0, gate.1, h, seq_len, &mut g_buf, n_threads);
    linear_quant(up.0, up.1, h, seq_len, &mut u_buf, n_threads);
    for i in 0..g_buf.len() {
        g_buf[i] = silu_f32(g_buf[i]) * u_buf[i];
    }
    let mut f_out: Vec<f32> = vec![0.0; seq_len * d_out];
    linear_quant(down.0, down.1, &g_buf, seq_len, &mut f_out, n_threads);
    for i in 0..x.len() {
        x[i] += residual_scale * f_out[i];
    }
}

/// Runs the Conformer encoder self-attention sub-layer with QK-RMSNorm, NeoX RoPE, and key-padding mask.
///
/// # Arguments
///
/// - `&mut [f32]` - Residual hidden state `[t_full, d_model]` updated in-place.
/// - `&[f32]` - RMSNormed input `[t_full, d_model]`.
/// - `&CohereEncoderBlock` - Block attention weights and Q/K norms.
/// - `&CohereHParams` - Model dimensions.
/// - `(&[f32], &[f32])` - Precomputed RoPE `(cos, sin)` tables `[t_full, head_dim]`.
/// - `(usize, usize)` - Frame counts `(t_full, t_valid)`.
/// - `usize` - CPU worker thread count.
pub(crate) fn run_encoder_self_attn(
    x: &mut [f32],
    h: &[f32],
    block: &CohereEncoderBlock,
    hp: &CohereHParams,
    rope: (&[f32], &[f32]),
    lengths: (usize, usize),
    n_threads: usize,
) {
    let (t_full, t_valid): (usize, usize) = lengths;
    let d: usize = hp.enc_d_model;
    let nh: usize = hp.enc_n_heads;
    let hd: usize = hp.enc_head_dim;
    let mut q: Vec<f32> = vec![0.0; t_full * d];
    let mut k: Vec<f32> = vec![0.0; t_full * d];
    let mut v: Vec<f32> = vec![0.0; t_full * d];
    linear_quant(&block.attn_q_w, None, h, t_full, &mut q, n_threads);
    linear_quant(&block.attn_k_w, None, h, t_full, &mut k, n_threads);
    linear_quant(&block.attn_v_w, None, h, t_full, &mut v, n_threads);
    rms_norm_heads_inplace(&mut q, &block.attn_q_norm, hp.enc_rms_eps, t_full, nh);
    rms_norm_heads_inplace(&mut k, &block.attn_k_norm, hp.enc_rms_eps, t_full, nh);
    for t in 0..t_full {
        let cos_t: &[f32] = &rope.0[t * hd..(t + 1) * hd];
        let sin_t: &[f32] = &rope.1[t * hd..(t + 1) * hd];
        for hi in 0..nh {
            let off: usize = (t * nh + hi) * hd;
            apply_rope_neox_head(&mut q[off..off + hd], cos_t, sin_t);
            apply_rope_neox_head(&mut k[off..off + hd], cos_t, sin_t);
        }
    }
    let scale: f32 = (f64::from(hd as u32).powf(-0.5)) as f32;
    let k_lim: usize = t_valid.min(t_full);
    let mut attn_cat: Vec<f32> = vec![0.0; t_full * d];
    let mut scores: Vec<f32> = vec![0.0; k_lim];
    for hi in 0..nh {
        for tq in 0..t_full {
            let q_vec: &[f32] = &q[(tq * nh + hi) * hd..(tq * nh + hi + 1) * hd];
            for tk in 0..k_lim {
                let k_vec: &[f32] = &k[(tk * nh + hi) * hd..(tk * nh + hi + 1) * hd];
                scores[tk] = dot_f32_fast(q_vec, k_vec) * scale;
            }
            softmax_inplace(&mut scores);
            let out_slice: &mut [f32] = &mut attn_cat[(tq * nh + hi) * hd..(tq * nh + hi + 1) * hd];
            for tk in 0..k_lim {
                let w: f32 = scores[tk];
                let v_vec: &[f32] = &v[(tk * nh + hi) * hd..(tk * nh + hi + 1) * hd];
                for j in 0..hd {
                    out_slice[j] += w * v_vec[j];
                }
            }
        }
    }
    let mut out_proj: Vec<f32> = vec![0.0; t_full * d];
    linear_quant(
        &block.attn_out_w,
        Some(block.attn_out_b.as_slice()),
        &attn_cat,
        t_full,
        &mut out_proj,
        n_threads,
    );
    for i in 0..x.len() {
        x[i] += out_proj[i];
    }
}

/// Runs the Conformer encoder convolution sub-layer (`pw1 -> GLU -> mask -> dw conv1d -> BN -> SiLU -> pw2`).
///
/// # Arguments
///
/// - `&mut [f32]` - Residual hidden state `[t_full, d_model]` updated in-place.
/// - `&[f32]` - RMSNormed input `[t_full, d_model]`.
/// - `&CohereEncoderBlock` - Block convolution and BatchNorm weights.
/// - `&CohereHParams` - Model dimensions.
/// - `(usize, usize)` - Frame counts `(t_full, t_valid)`.
/// - `usize` - CPU worker thread count.
pub(crate) fn run_encoder_conv_module(
    x: &mut [f32],
    h: &[f32],
    block: &CohereEncoderBlock,
    hp: &CohereHParams,
    lengths: (usize, usize),
    n_threads: usize,
) {
    let (t_full, t_valid): (usize, usize) = lengths;
    let d: usize = hp.enc_d_model;
    let mut pw1: Vec<f32> = vec![0.0; t_full * d * 2];
    linear_quant(
        &block.conv_pw1_w,
        Some(block.conv_pw1_b.as_slice()),
        h,
        t_full,
        &mut pw1,
        n_threads,
    );
    let mut glu: Vec<f32> = vec![0.0; t_full * d];
    for t in 0..t_valid.min(t_full) {
        let src_base: usize = t * d * 2;
        let dst_base: usize = t * d;
        for c in 0..d {
            glu[dst_base + c] = pw1[src_base + c] * sigmoid_f32(pw1[src_base + d + c]);
        }
    }
    let k: usize = hp.enc_conv_kernel;
    let pad: isize = ((k - 1) / 2) as isize;
    let mut conv_act: Vec<f32> = vec![0.0; t_full * d];
    for t in 0..t_full {
        let dst_base: usize = t * d;
        for c in 0..d {
            let mut acc: f32 = block.conv_dw_b[c];
            let w_off: usize = c * k;
            for j in 0..k {
                let st: isize = (t as isize) + (j as isize) - pad;
                if st >= 0 && (st as usize) < t_full {
                    acc += glu[(st as usize) * d + c] * block.conv_dw_w[w_off + j];
                }
            }
            let bn_val: f32 = acc * block.conv_bn_alpha[c] + block.conv_bn_beta[c];
            conv_act[dst_base + c] = silu_f32(bn_val);
        }
    }
    let mut pw2: Vec<f32> = vec![0.0; t_full * d];
    linear_quant(
        &block.conv_pw2_w,
        Some(block.conv_pw2_b.as_slice()),
        &conv_act,
        t_full,
        &mut pw2,
        n_threads,
    );
    for i in 0..x.len() {
        x[i] += pw2[i];
    }
}

/// Computes optimal bounded CPU thread count for pure-Rust local STT matrix multiplications.
///
/// # Returns
///
/// - `usize` - Worker thread count (`1` on `wasm32`, `1..=8` on native targets).
#[must_use]
pub(crate) fn cohere_worker_threads() -> usize {
    #[cfg(not(target_arch = "wasm32"))]
    {
        available_parallelism()
            .map(|n: NonZeroUsize| n.get().clamp(1, 8))
            .unwrap_or(4)
    }
    #[cfg(target_arch = "wasm32")]
    {
        1
    }
}

/// Loads or reuses a cached [`LocalSttModel`] from `model_path` on native targets, invalidating automatically if file size or mtime changed.
///
/// # Arguments
///
/// - `&Path` - Local path to a `cohere_v2` GGUF checkpoint file.
///
/// # Returns
///
/// - `Result<Arc<LocalSttModel>, String>` - Shared loaded model ready for inference.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_or_get_cached_path_stt_model(
    model_path: &Path,
) -> Result<Arc<LocalSttModel>, String> {
    let meta: Metadata = fs::metadata(model_path).map_err(|err: io::Error| {
        format!(
            "cannot stat local STT GGUF model `{}`: {err}",
            model_path.display()
        )
    })?;
    let file_len: u64 = meta.len();
    let mtime_nanos: u128 = meta
        .modified()
        .ok()
        .and_then(|t: SystemTime| t.duration_since(UNIX_EPOCH).ok())
        .map(|d: Duration| d.as_nanos())
        .unwrap_or(0);
    let canonical: PathBuf =
        fs::canonicalize(model_path).unwrap_or_else(|_| model_path.to_path_buf());
    let lock: &RwLock<Option<CachedPathSttEntry>> =
        STT_PATH_MODEL_CACHE.get_or_init(|| RwLock::new(None));
    if let Some(guard) = safe_rwlock_read(lock)
        && let Some(entry) = guard.as_ref()
        && entry.path == canonical
        && entry.file_len == file_len
        && entry.mtime_nanos == mtime_nanos
    {
        return Ok(Arc::clone(&entry.model));
    }
    let loaded: Arc<LocalSttModel> = Arc::new(LocalSttModel::from_gguf_path(model_path)?);
    if let Some(mut guard) = safe_rwlock_write(lock) {
        *guard = Some(CachedPathSttEntry {
            path: canonical,
            file_len,
            mtime_nanos,
            model: Arc::clone(&loaded),
        });
    }
    Ok(loaded)
}

/// Stores an in-memory-loaded [`LocalSttModel`] inside the unified cross-platform bytes cache.
///
/// # Arguments
///
/// - `String` - Model identifier associated with the loaded GGUF weights.
/// - `Arc<LocalSttModel>` - Loaded immutable model handle.
pub(crate) fn set_cached_bytes_stt_model(model_id: String, model: Arc<LocalSttModel>) {
    let lock: &RwLock<Option<CachedBytesSttEntry>> =
        STT_BYTES_MODEL_CACHE.get_or_init(|| RwLock::new(None));
    if let Some(mut guard) = safe_rwlock_write(lock) {
        *guard = Some(CachedBytesSttEntry { model_id, model });
    }
}

/// Returns the cached [`LocalSttModel`] from the unified bytes cache or (on native targets) the path cache.
///
/// # Returns
///
/// - `Option<Arc<LocalSttModel>>` - Cached model handle when ready.
#[must_use]
pub(crate) fn get_cached_stt_model() -> Option<Arc<LocalSttModel>> {
    let bytes_lock: &RwLock<Option<CachedBytesSttEntry>> =
        STT_BYTES_MODEL_CACHE.get_or_init(|| RwLock::new(None));
    if let Some(guard) = safe_rwlock_read(bytes_lock)
        && let Some(entry) = guard.as_ref()
    {
        return Some(Arc::clone(&entry.model));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path_lock: &RwLock<Option<CachedPathSttEntry>> =
            STT_PATH_MODEL_CACHE.get_or_init(|| RwLock::new(None));
        if let Some(guard) = safe_rwlock_read(path_lock)
            && let Some(entry) = guard.as_ref()
        {
            return Some(Arc::clone(&entry.model));
        }
    }
    None
}

/// Returns the identifier of the currently cached [`LocalSttModel`] (bytes `model_id`, or canonical path on native targets).
///
/// # Returns
///
/// - `Option<String>` - Loaded model identifier when cached.
#[must_use]
pub(crate) fn get_cached_stt_model_id() -> Option<String> {
    let bytes_lock: &RwLock<Option<CachedBytesSttEntry>> =
        STT_BYTES_MODEL_CACHE.get_or_init(|| RwLock::new(None));
    if let Some(guard) = safe_rwlock_read(bytes_lock)
        && let Some(entry) = guard.as_ref()
    {
        return Some(entry.model_id.clone());
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path_lock: &RwLock<Option<CachedPathSttEntry>> =
            STT_PATH_MODEL_CACHE.get_or_init(|| RwLock::new(None));
        if let Some(guard) = safe_rwlock_read(path_lock)
            && let Some(entry) = guard.as_ref()
        {
            return Some(entry.path.display().to_string());
        }
    }
    None
}

/// Clears all process-wide cached [`LocalSttModel`] instances on the active target.
pub(crate) fn clear_cached_stt_models() {
    let bytes_lock: &RwLock<Option<CachedBytesSttEntry>> =
        STT_BYTES_MODEL_CACHE.get_or_init(|| RwLock::new(None));
    if let Some(mut guard) = safe_rwlock_write(bytes_lock) {
        *guard = None;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path_lock: &RwLock<Option<CachedPathSttEntry>> =
            STT_PATH_MODEL_CACHE.get_or_init(|| RwLock::new(None));
        if let Some(mut guard) = safe_rwlock_write(path_lock) {
            *guard = None;
        }
    }
}
