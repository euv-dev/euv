/// Target sample rate in Hz expected by the built-in local STT frontend.
pub(crate) const COHERE_SAMPLE_RATE: usize = 16_000;

/// Normalization divisor mapping signed 16-bit PCM samples into `[-1.0, 1.0]`.
pub(crate) const PCM_I16_SCALE: f32 = 32_768.0;

/// Natural-log zero guard epsilon (`2^-24`) matching NeMo / Cohere feature extraction.
pub(crate) const COHERE_LOG_ZERO_GUARD: f64 = 1.0 / 16_777_216.0;

/// Standard deviation stabilizer (`1e-5`) for per-feature mel normalization.
pub(crate) const COHERE_NORM_EPS: f64 = 1.0e-5;

/// WAV container header tag (`"RIFF"`).
pub(crate) const WAV_TAG_RIFF: &[u8; 4] = b"RIFF";

/// WAV format identifier (`"WAVE"`).
pub(crate) const WAV_TAG_WAVE: &[u8; 4] = b"WAVE";

/// WAV format chunk identifier (`"fmt "`).
pub(crate) const WAV_TAG_FMT: &[u8; 4] = b"fmt ";

/// WAV PCM data chunk identifier (`"data"`).
pub(crate) const WAV_TAG_DATA: &[u8; 4] = b"data";

/// WAV audio format tag for integer linear PCM.
pub(crate) const WAV_FMT_PCM: u16 = 1;

/// WAV audio format tag for IEEE-754 floating-point PCM.
pub(crate) const WAV_FMT_IEEE_FLOAT: u16 = 3;

/// Error returned when input audio is shorter than two mel hop frames (`< 320` samples at 16 kHz).
pub(crate) const ERR_MEL_AUDIO_TOO_SHORT: &str =
    "audio clip too short for local STT mel extraction";

/// Error returned when a WAV buffer has invalid headers or unsupported encoding.
pub(crate) const ERR_WAV_INVALID: &str = "invalid or unsupported WAV audio payload";
