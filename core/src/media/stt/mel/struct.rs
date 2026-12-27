/// Configuration parameters used to build a [`CohereMelFrontend`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct CohereMelConfig {
    /// Expected audio sample rate in Hz (`16_000`).
    pub(crate) sample_rate: usize,
    /// Number of mel frequency bins (`128`).
    pub(crate) num_mels: usize,
    /// Radix-2 FFT size (`512`).
    pub(crate) n_fft: usize,
    /// Analysis window length (`400`).
    pub(crate) win_length: usize,
    /// STFT hop stride in samples (`160`).
    pub(crate) hop_length: usize,
    /// First-order pre-emphasis coefficient (`0.97`).
    pub(crate) pre_emphasis: f32,
}

/// Precomputed 128-bin Slaney log-mel spectrogram extractor.
#[derive(Clone, Debug)]
pub(crate) struct CohereMelFrontend {
    /// Number of mel frequency bins (`128`).
    pub(crate) num_mels: usize,
    /// Radix-2 FFT size (`512`).
    pub(crate) n_fft: usize,
    /// STFT hop size in samples (`160`).
    pub(crate) hop_length: usize,
    /// First-order high-pass pre-emphasis coefficient (`0.97`).
    pub(crate) pre_emphasis: f64,
    /// Symmetrically zero-padded `f64` analysis window of length `n_fft`.
    pub(crate) window_padded: Vec<f64>,
    /// Row-major mel filterbank `[num_mels, n_fft / 2 + 1]`.
    pub(crate) mel_fb: Vec<f32>,
    /// First non-zero FFT bin per mel row for sparse filterbank dot products.
    pub(crate) fb_lo: Vec<usize>,
    /// Exclusive upper non-zero FFT bin per mel row.
    pub(crate) fb_hi: Vec<usize>,
}
