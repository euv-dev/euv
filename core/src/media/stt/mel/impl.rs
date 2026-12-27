use super::*;

/// Inherent implementation of [`CohereMelFrontend`].
impl CohereMelFrontend {
    /// Constructs a [`CohereMelFrontend`] from `config` and checkpoint-provided `frontend.mel_filterbank` and `frontend.window` tensors.
    ///
    /// # Arguments
    ///
    /// - `CohereMelConfig` - Frontend sample rate, FFT, window, hop, and pre-emphasis settings.
    /// - `Vec<f32>` - Row-major mel filterbank `[num_mels, n_fft / 2 + 1]`.
    /// - `&[f32]` - Analysis window coefficients of length `win_length`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Initialized frontend or dimension mismatch diagnostic.
    pub(crate) fn new(
        config: CohereMelConfig,
        mel_fb: Vec<f32>,
        window: &[f32],
    ) -> Result<Self, String> {
        let CohereMelConfig {
            sample_rate,
            num_mels,
            n_fft,
            win_length,
            hop_length,
            pre_emphasis,
        } = config;
        let n_freq: usize = n_fft / 2 + 1;
        if sample_rate == 0
            || n_fft == 0
            || !n_fft.is_power_of_two()
            || win_length == 0
            || win_length > n_fft
            || hop_length == 0
            || mel_fb.len() != num_mels.saturating_mul(n_freq)
            || window.len() != win_length
        {
            return Err(format!(
                "invalid local STT mel frontend dimensions: n_fft={n_fft}, win={win_length}, mels={num_mels}, fb={}",
                mel_fb.len()
            ));
        }
        let mut window_padded: Vec<f64> = vec![0.0; n_fft];
        let left_pad: usize = (n_fft - win_length) / 2;
        for (idx, val) in window.iter().enumerate() {
            window_padded[left_pad + idx] = f64::from(*val);
        }
        let mut fb_lo: Vec<usize> = vec![0; num_mels];
        let mut fb_hi: Vec<usize> = vec![0; num_mels];
        for m in 0..num_mels {
            let row: &[f32] = &mel_fb[m * n_freq..(m + 1) * n_freq];
            let mut lo: usize = n_freq;
            let mut hi: usize = 0;
            for (k, v) in row.iter().enumerate() {
                if *v != 0.0 {
                    if k < lo {
                        lo = k;
                    }
                    hi = k + 1;
                }
            }
            if lo < hi {
                fb_lo[m] = lo;
                fb_hi[m] = hi;
            }
        }
        Ok(Self {
            num_mels,
            n_fft,
            hop_length,
            pre_emphasis: f64::from(pre_emphasis),
            window_padded,
            mel_fb,
            fb_lo,
            fb_hi,
        })
    }

    /// Computes normalized log-mel features `[num_mels, n_frames]` (with trailing padding frame zeroed).
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Mono 16 kHz PCM samples in `[-1.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Result<(Vec<f32>, usize, usize), String>` - Tuple `(mel_row_major, n_frames, n_valid)`.
    pub(crate) fn compute(&self, pcm: &[f32]) -> Result<(Vec<f32>, usize, usize), String> {
        let Self {
            num_mels,
            n_fft,
            hop_length,
            pre_emphasis,
            window_padded,
            mel_fb,
            fb_lo,
            fb_hi,
            ..
        } = self;
        let n_samples: usize = pcm.len();
        if n_samples < hop_length.saturating_mul(2) {
            return Err(ERR_MEL_AUDIO_TOO_SHORT.to_string());
        }
        let n_valid: usize = n_samples / *hop_length;
        let n_frames: usize = n_valid + 1;
        let pad: usize = *n_fft / 2;
        let n_freq: usize = *n_fft / 2 + 1;
        let mut padded: Vec<f64> = vec![0.0; n_samples + pad * 2];
        if *pre_emphasis != 0.0 {
            padded[pad] = f64::from(pcm[0]);
            for i in 1..n_samples {
                padded[pad + i] = f64::from(pcm[i]) - *pre_emphasis * f64::from(pcm[i - 1]);
            }
        } else {
            for i in 0..n_samples {
                padded[pad + i] = f64::from(pcm[i]);
            }
        }
        let mut log_mel: Vec<f32> = vec![0.0; (*num_mels) * n_frames];
        let mut fft_buf: Vec<f64> = vec![0.0; (*n_fft) * 2];
        let mut power: Vec<f32> = vec![0.0; n_freq];
        for t in 0..n_frames {
            let start: usize = t * (*hop_length);
            for k in 0..*n_fft {
                fft_buf[k * 2] = padded[start + k] * window_padded[k];
                fft_buf[k * 2 + 1] = 0.0;
            }
            fft_radix2_f64(&mut fft_buf, *n_fft);
            for k in 0..n_freq {
                let re: f64 = fft_buf[k * 2];
                let im: f64 = fft_buf[k * 2 + 1];
                power[k] = (re * re + im * im) as f32;
            }
            for m in 0..*num_mels {
                let lo: usize = fb_lo[m];
                let hi: usize = fb_hi[m];
                let fb_row: &[f32] = &mel_fb[m * n_freq..(m + 1) * n_freq];
                let mut sum: f64 = 0.0;
                for k in lo..hi {
                    sum += f64::from(fb_row[k]) * f64::from(power[k]);
                }
                log_mel[m * n_frames + t] = (sum + COHERE_LOG_ZERO_GUARD).ln() as f32;
            }
        }
        let mut out_mel: Vec<f32> = vec![0.0; (*num_mels) * n_frames];
        let denom_mean: f64 = n_valid as f64;
        let denom_var: f64 = (n_valid - 1) as f64;
        for m in 0..*num_mels {
            let src: &[f32] = &log_mel[m * n_frames..(m + 1) * n_frames];
            let dst: &mut [f32] = &mut out_mel[m * n_frames..(m + 1) * n_frames];
            let mut sum: f64 = 0.0;
            for val in src.iter().take(n_valid) {
                sum += f64::from(*val);
            }
            let mean: f64 = sum / denom_mean;
            let mut sumsq: f64 = 0.0;
            for val in src.iter().take(n_valid) {
                let diff: f64 = f64::from(*val) - mean;
                sumsq += diff * diff;
            }
            let stddev: f64 = (sumsq / denom_var).sqrt();
            let inv: f64 = 1.0 / (stddev + COHERE_NORM_EPS);
            for t in 0..n_valid {
                dst[t] = ((f64::from(src[t]) - mean) * inv) as f32;
            }
            dst[n_valid] = 0.0;
        }
        Ok((out_mel, n_frames, n_valid))
    }
}
