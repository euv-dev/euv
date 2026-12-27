use super::*;

/// Performs an in-place Cooley-Tukey radix-2 forward FFT on interleaved `(re, im)` `f64` complex samples.
///
/// # Arguments
///
/// - `&mut [f64]` - Interleaved complex buffer of length `2 * n`.
/// - `usize` - Power-of-two FFT length `n`.
pub(crate) fn fft_radix2_f64(data: &mut [f64], n: usize) {
    let mut j: usize = 0;
    for i in 1..n {
        let mut bit: usize = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            data.swap(i * 2, j * 2);
            data.swap(i * 2 + 1, j * 2 + 1);
        }
    }
    let mut len: usize = 2;
    while len <= n {
        let ang: f64 = -2.0 * consts::PI / (len as f64);
        let wlen_re: f64 = ang.cos();
        let wlen_im: f64 = ang.sin();
        let half: usize = len / 2;
        let mut i: usize = 0;
        while i < n {
            let mut w_re: f64 = 1.0;
            let mut w_im: f64 = 0.0;
            for k in 0..half {
                let a: usize = (i + k) * 2;
                let b: usize = (i + k + half) * 2;
                let u_re: f64 = data[a];
                let u_im: f64 = data[a + 1];
                let v_re: f64 = data[b] * w_re - data[b + 1] * w_im;
                let v_im: f64 = data[b] * w_im + data[b + 1] * w_re;
                data[a] = u_re + v_re;
                data[a + 1] = u_im + v_im;
                data[b] = u_re - v_re;
                data[b + 1] = u_im - v_im;
                let next_re: f64 = w_re * wlen_re - w_im * wlen_im;
                let next_im: f64 = w_re * wlen_im + w_im * wlen_re;
                w_re = next_re;
                w_im = next_im;
            }
            i += len;
        }
        len <<= 1;
    }
}

/// Decodes a standard RIFF/WAVE payload (PCM 16/24/32-bit or IEEE float32, any channel count or rate) into 16 kHz mono `f32` samples in `[-1.0, 1.0]`.
///
/// # Arguments
///
/// - `&[u8]` - Complete WAV file bytes.
///
/// # Returns
///
/// - `Result<Vec<f32>, String>` - Mono 16 kHz `f32` PCM buffer or parse error.
pub(crate) fn decode_wav_to_16k_mono_f32(wav_bytes: &[u8]) -> Result<Vec<f32>, String> {
    if wav_bytes.len() < 12 || &wav_bytes[0..4] != WAV_TAG_RIFF || &wav_bytes[8..12] != WAV_TAG_WAVE
    {
        return Err(ERR_WAV_INVALID.to_string());
    }
    let mut pos: usize = 12;
    let mut audio_format: u16 = 0;
    let mut channels: u16 = 0;
    let mut sample_rate: u32 = 0;
    let mut bits_per_sample: u16 = 0;
    let mut data_slice: Option<&[u8]> = None;
    while pos + 8 <= wav_bytes.len() {
        let tag: &[u8] = &wav_bytes[pos..pos + 4];
        let chunk_sz: usize = u32::from_le_bytes([
            wav_bytes[pos + 4],
            wav_bytes[pos + 5],
            wav_bytes[pos + 6],
            wav_bytes[pos + 7],
        ]) as usize;
        pos += 8;
        let end: usize = pos.saturating_add(chunk_sz).min(wav_bytes.len());
        if tag == WAV_TAG_FMT && end - pos >= 16 {
            audio_format = u16::from_le_bytes([wav_bytes[pos], wav_bytes[pos + 1]]);
            channels = u16::from_le_bytes([wav_bytes[pos + 2], wav_bytes[pos + 3]]);
            sample_rate = u32::from_le_bytes([
                wav_bytes[pos + 4],
                wav_bytes[pos + 5],
                wav_bytes[pos + 6],
                wav_bytes[pos + 7],
            ]);
            bits_per_sample = u16::from_le_bytes([wav_bytes[pos + 14], wav_bytes[pos + 15]]);
        } else if tag == WAV_TAG_DATA {
            data_slice = Some(&wav_bytes[pos..end]);
            break;
        }
        pos = end + (chunk_sz & 1);
    }
    let raw: &[u8] = data_slice.ok_or_else(|| ERR_WAV_INVALID.to_string())?;
    if channels == 0 || sample_rate == 0 {
        return Err(ERR_WAV_INVALID.to_string());
    }
    let ch_n: usize = usize::from(channels);
    let mono: Vec<f32> = match (audio_format, bits_per_sample) {
        (WAV_FMT_PCM, 16) => {
            let frame_bytes: usize = ch_n * 2;
            let n_frames: usize = raw.len() / frame_bytes;
            let mut out: Vec<f32> = Vec::with_capacity(n_frames);
            let inv_ch: f32 = 1.0 / (ch_n as f32 * PCM_I16_SCALE);
            for f in 0..n_frames {
                let mut acc: f32 = 0.0;
                for c in 0..ch_n {
                    let o: usize = f * frame_bytes + c * 2;
                    acc += f32::from(i16::from_le_bytes([raw[o], raw[o + 1]]));
                }
                out.push(acc * inv_ch);
            }
            out
        }
        (WAV_FMT_PCM, 24) => {
            let frame_bytes: usize = ch_n * 3;
            let n_frames: usize = raw.len() / frame_bytes;
            let mut out: Vec<f32> = Vec::with_capacity(n_frames);
            let inv_ch: f32 = 1.0 / (ch_n as f32 * 8_388_608.0);
            for f in 0..n_frames {
                let mut acc: f32 = 0.0;
                for c in 0..ch_n {
                    let o: usize = f * frame_bytes + c * 3;
                    let sign_ext: u8 = if (raw[o + 2] & 0x80) != 0 { 0xFF } else { 0x00 };
                    let sample: i32 =
                        i32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], sign_ext]);
                    acc += sample as f32;
                }
                out.push(acc * inv_ch);
            }
            out
        }
        (WAV_FMT_PCM, 32) => {
            let frame_bytes: usize = ch_n * 4;
            let n_frames: usize = raw.len() / frame_bytes;
            let mut out: Vec<f32> = Vec::with_capacity(n_frames);
            let inv_ch: f32 = 1.0 / (ch_n as f32 * 2_147_483_648.0);
            for f in 0..n_frames {
                let mut acc: f32 = 0.0;
                for c in 0..ch_n {
                    let o: usize = f * frame_bytes + c * 4;
                    let sample: i32 =
                        i32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]);
                    acc += sample as f32;
                }
                out.push(acc * inv_ch);
            }
            out
        }
        (WAV_FMT_IEEE_FLOAT, 32) => {
            let frame_bytes: usize = ch_n * 4;
            let n_frames: usize = raw.len() / frame_bytes;
            let mut out: Vec<f32> = Vec::with_capacity(n_frames);
            let inv_ch: f32 = 1.0 / (ch_n as f32);
            for f in 0..n_frames {
                let mut acc: f32 = 0.0;
                for c in 0..ch_n {
                    let o: usize = f * frame_bytes + c * 4;
                    acc += f32::from_le_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]);
                }
                out.push(acc * inv_ch);
            }
            out
        }
        _ => {
            return Err(format!(
                "{ERR_WAV_INVALID}: fmt={audio_format} bits={bits_per_sample}"
            ));
        }
    };
    if sample_rate as usize == COHERE_SAMPLE_RATE {
        return Ok(mono);
    }
    Ok(resample_mono_linear(
        &mono,
        sample_rate as usize,
        COHERE_SAMPLE_RATE,
    ))
}

/// Converts a sequence of captured interleaved `i16` [`AudioCaptureFrame`] chunks into normalized 16 kHz mono `f32` PCM samples.
///
/// Multi-channel frames are averaged evenly to mono, and contiguous same-rate spans differing from 16 kHz are resampled smoothly via linear interpolation.
///
/// # Arguments
///
/// - `&[AudioCaptureFrame]` - Ordered captured PCM frames delivered by `PlatformAudioBridge`.
///
/// # Returns
///
/// - `Vec<f32>` - Normalized 16 kHz mono `f32` PCM samples in `[-1.0, 1.0]`.
#[must_use]
pub(crate) fn audio_frames_to_16k_mono_f32(frames: &[AudioCaptureFrame]) -> Vec<f32> {
    let mut out: Vec<f32> = Vec::new();
    let mut batch_rate: usize = 0;
    let mut batch_mono: Vec<f32> = Vec::new();
    let flush_batch: fn(&mut Vec<f32>, &mut Vec<f32>, usize) =
        |dst: &mut Vec<f32>, mono: &mut Vec<f32>, rate: usize| {
            if mono.is_empty() {
                return;
            }
            if rate == 0 || rate == COHERE_SAMPLE_RATE {
                dst.extend_from_slice(mono);
            } else {
                let resampled: Vec<f32> = resample_mono_linear(mono, rate, COHERE_SAMPLE_RATE);
                dst.extend_from_slice(&resampled);
            }
            mono.clear();
        };
    for frame in frames {
        let samples: &[i16] = frame.get_samples_i16().as_slice();
        if samples.is_empty() {
            continue;
        }
        let raw_rate: u32 = frame.get_sample_rate_hz();
        let rate: usize = if raw_rate == 0 {
            COHERE_SAMPLE_RATE
        } else {
            raw_rate as usize
        };
        if batch_rate != 0 && batch_rate != rate {
            flush_batch(&mut out, &mut batch_mono, batch_rate);
        }
        batch_rate = rate;
        let ch: usize = usize::from(frame.get_channels()).max(1);
        let n_frames: usize = samples.len() / ch;
        let inv_scale: f32 = 1.0 / (ch as f32 * PCM_I16_SCALE);
        batch_mono.reserve(n_frames);
        for f in 0..n_frames {
            let mut acc: f32 = 0.0;
            for c in 0..ch {
                acc += f32::from(samples[f * ch + c]);
            }
            batch_mono.push(acc * inv_scale);
        }
    }
    flush_batch(&mut out, &mut batch_mono, batch_rate);
    out
}

/// Resamples mono `f32` PCM audio from `src_rate` to `dst_rate` using linear interpolation.
///
/// # Arguments
///
/// - `&[f32]` - Input mono PCM samples.
/// - `usize` - Input sample rate in Hz.
/// - `usize` - Target sample rate in Hz.
///
/// # Returns
///
/// - `Vec<f32>` - Resampled mono PCM buffer.
#[must_use]
pub(crate) fn resample_mono_linear(samples: &[f32], src_rate: usize, dst_rate: usize) -> Vec<f32> {
    if samples.is_empty() || src_rate == 0 || dst_rate == 0 || src_rate == dst_rate {
        return samples.to_vec();
    }
    let ratio: f64 = (src_rate as f64) / (dst_rate as f64);
    let out_len: usize = ((samples.len() as f64) / ratio).round().max(1.0) as usize;
    let last_idx: usize = samples.len() - 1;
    let mut out: Vec<f32> = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src_pos: f64 = (i as f64) * ratio;
        let idx0: usize = (src_pos.floor() as usize).min(last_idx);
        let idx1: usize = (idx0 + 1).min(last_idx);
        let frac: f32 = (src_pos - (idx0 as f64)) as f32;
        out.push(samples[idx0] * (1.0 - frac) + samples[idx1] * frac);
    }
    out
}

/// Finds the quietest RMS energy window inside `pcm[start_idx..end_idx]` matching Cohere's reference splitter.
///
/// # Arguments
///
/// - `&[f32]` - Full 16 kHz mono audio signal.
/// - `usize` - Inclusive search start sample index.
/// - `usize` - Exclusive search end sample index.
/// - `usize` - RMS evaluation window size in samples (`1600`).
///
/// # Returns
///
/// - `usize` - Quietest split sample index.
#[must_use]
fn find_split_point_energy(pcm: &[f32], start_idx: usize, end_idx: usize, window: usize) -> usize {
    let seg_len: usize = end_idx.saturating_sub(start_idx);
    if seg_len <= window || window == 0 {
        return (start_idx + end_idx) / 2;
    }
    let mut min_energy: f32 = f32::INFINITY;
    let mut quietest: usize = start_idx;
    let upper: usize = seg_len - window;
    let mut i: usize = 0;
    while i < upper {
        let mut acc: f64 = 0.0;
        let slice: &[f32] = &pcm[start_idx + i..start_idx + i + window];
        for s in slice {
            acc += f64::from((*s) * (*s));
        }
        let energy: f32 = ((acc / (window as f64)) as f32).sqrt();
        if energy < min_energy {
            min_energy = energy;
            quietest = start_idx + i;
        }
        i += window;
    }
    quietest
}

/// Splits long audio (`> max_clip_s - overlap_s`) into energy-aligned chunks matching Cohere Transcribe 2.0.
///
/// # Arguments
///
/// - `&[f32]` - Full mono PCM audio buffer.
/// - `usize` - Audio sample rate in Hz (`16_000`).
/// - `f32` - Maximum single chunk duration in seconds (`35.0`).
/// - `f32` - Quiet-point search tail overlap in seconds (`5.0`).
/// - `usize` - RMS energy window size in samples (`1600`).
///
/// # Returns
///
/// - `Vec<(usize, usize)>` - Half-open sample ranges `(start, end)` covering the utterance.
#[must_use]
pub(crate) fn split_audio_chunks_energy(
    pcm: &[f32],
    sample_rate: usize,
    max_clip_s: f32,
    overlap_s: f32,
    energy_window: usize,
) -> Vec<(usize, usize)> {
    let total: usize = pcm.len();
    if total == 0 || sample_rate == 0 {
        return Vec::new();
    }
    let duration_s: f64 = (total as f64) / (sample_rate as f64);
    let threshold_s: f64 = (f64::from(max_clip_s) - f64::from(overlap_s)).max(0.0);
    if duration_s <= threshold_s {
        return vec![(0, total)];
    }
    let chunk_size: usize =
        ((f64::from(max_clip_s) * (sample_rate as f64)).round() as usize).max(1);
    let context: usize = ((f64::from(overlap_s) * (sample_rate as f64)).round() as usize).max(1);
    let window: usize = energy_window.max(1);
    if total <= chunk_size {
        return vec![(0, total)];
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut idx: usize = 0;
    while idx < total {
        if idx + chunk_size >= total {
            out.push((idx, total));
            break;
        }
        let search_start: usize = if chunk_size > context {
            idx + chunk_size - context
        } else {
            idx
        };
        let search_end: usize = (idx + chunk_size).min(total);
        let raw_split: usize = if search_end <= search_start {
            idx + chunk_size
        } else {
            find_split_point_energy(pcm, search_start, search_end, window)
        };
        let split: usize = raw_split.min(total).max(idx + 1);
        out.push((idx, split));
        idx = split;
    }
    out
}
