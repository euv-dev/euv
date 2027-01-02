use super::*;

/// Process-wide mutable registry backing `PlatformAudioBridge` hooks, route state, and fallback capture queue.
#[derive(Default)]
pub(crate) struct PlatformAudioBridgeState {
    /// Last applied or observed output route when no live OS query hook is registered.
    pub(crate) route: AudioRouteKind,
    /// Whether a microphone capture session is currently active.
    pub(crate) capturing: bool,
    /// Active sanitized microphone capture configuration when capturing.
    pub(crate) active_config: Option<AudioInputConfig>,
    /// Optional OS/platform route query hook.
    pub(crate) route_query_hook: Option<AudioRouteQueryHook>,
    /// Optional OS/platform route switch hook.
    pub(crate) route_set_hook: Option<AudioRouteSetHook>,
    /// Optional OS/platform capture start hook.
    pub(crate) capture_start_hook: Option<AudioCaptureStartHook>,
    /// Optional OS/platform capture PCM read hook.
    pub(crate) capture_read_hook: Option<AudioCaptureReadHook>,
    /// Optional OS/platform capture stop hook.
    pub(crate) capture_stop_hook: Option<AudioCaptureStopHook>,
    /// Bounded in-memory PCM queue used by headless/test hosts or software loopback bridges.
    pub(crate) fallback_queue: VecDeque<AudioCaptureFrame>,
    /// Explicit opt-in enabling synthetic fallback loopback capture when no real OS capture hook is registered.
    pub(crate) fallback_loopback_enabled: bool,
    /// Pending capture error reported by the OS backend to be surfaced on the next PCM read.
    pub(crate) pending_capture_error: Option<AudioCaptureError>,
}

/// Unified cross-platform audio routing and microphone PCM capture facade requiring zero target-specific `#[cfg]` code from apps.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PlatformAudioBridge;

/// Cross-platform microphone PCM capture configuration shared identically across all targets.
#[derive(Clone, Copy, Data, Debug, Deserialize, Eq, Hash, New, PartialEq, Serialize)]
pub struct AudioInputConfig {
    /// Target PCM sample rate in Hertz (`8_000..=192_000`, default `16_000`).
    #[get(type(copy))]
    pub(crate) sample_rate_hz: u32,
    /// Target channel count (`1` mono or `2` stereo, default `1`).
    #[get(type(copy))]
    pub(crate) channels: u16,
    /// Target frame chunk duration in milliseconds (`5..=200`, default `20`).
    #[get(type(copy))]
    pub(crate) frame_ms: u32,
    /// Whether OS acoustic echo cancellation / noise suppression should be requested when available.
    #[get(type(copy))]
    pub(crate) prefer_voice_processing: bool,
}

/// Captured linear 16-bit signed PCM audio frame delivered by `PlatformAudioBridge::audio_capture_read_pcm`.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct AudioCaptureFrame {
    /// Sample rate in Hertz of `samples_i16`.
    #[get(type(copy))]
    pub(crate) sample_rate_hz: u32,
    /// Interleaved channel count of `samples_i16`.
    #[get(type(copy))]
    pub(crate) channels: u16,
    /// Interleaved signed 16-bit PCM sample buffer.
    pub(crate) samples_i16: Vec<i16>,
    /// Capture timestamp in Unix epoch milliseconds (`0` when unprovided).
    #[get(type(copy))]
    pub(crate) timestamp_ms: u64,
}
