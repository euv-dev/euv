/// OHAudio callback result indicating that no complete buffer was filled.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OhAudioDataCallbackResult {
    /// Discard the callback buffer and request data again.
    Invalid = -1,
    /// Play the fully filled callback buffer.
    Valid = 0,
}

/// Official OHAudio encoding values used by the sink.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OhAudioEncodingType {
    /// Uncompressed PCM.
    Raw = 0,
}

/// Official OHAudio latency modes used by the sink.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OhAudioLatencyMode {
    /// Normal-latency playback suitable for bounded game audio buffering.
    Normal = 0,
}

/// Official OHAudio sample formats used by the sink.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OhAudioSampleFormat {
    /// Signed 16-bit little-endian PCM.
    S16Le = 1,
}

/// Official OHAudio stream types used by the sink.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OhAudioStreamType {
    /// Audio output renderer.
    Renderer = 1,
}

/// Renderer lifecycle states tracked locally by the owning sink.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OhAudioRendererLifecycle {
    /// Renderer generated but never successfully started.
    Created,
    /// Renderer returned success from its start request.
    Running,
}

/// Official OHAudio renderer usages used by the sink.
#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum OhAudioStreamUsage {
    /// Game audio usage.
    Game = 11,
}
