/// Official OHAudio success status.
pub(crate) const OHAUDIO_SUCCESS: i32 = 0;
/// Official OHAudio invalid-parameter status.
pub(crate) const OHAUDIO_ERROR_INVALID_PARAM: i32 = 1;
/// Official stereo channel count.
pub(crate) const OHAUDIO_CHANNELS: i32 = 2;
/// Requested callback size in stereo frames (`20 ms` at `48 kHz`).
pub(crate) const OHAUDIO_CALLBACK_FRAMES: i32 = 960;
/// Minimum sample rate accepted by the shared audio worker.
pub(crate) const OHAUDIO_MIN_RATE_HZ: u32 = 8_000;
/// Maximum sample rate accepted by the shared audio worker.
pub(crate) const OHAUDIO_MAX_RATE_HZ: u32 = 192_000;
/// Bounded callback queue capacity in stereo frames.
pub(crate) const OHAUDIO_QUEUE_FRAMES: usize = 4_096;
/// Byte size of one interleaved stereo S16 frame.
pub(crate) const OHAUDIO_FRAME_BYTES: usize = 4;
/// Byte size of one S16 sample.
pub(crate) const OHAUDIO_SAMPLE_BYTES: usize = 2;
/// Positive full-scale magnitude for signed 16-bit PCM conversion.
pub(crate) const OHAUDIO_PCM_FULL_SCALE: f32 = 32_767.0;
