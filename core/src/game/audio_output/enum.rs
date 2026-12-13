/// Active execution driver backing `AudioOutputBackend`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AudioDriverKind {
    /// Deterministic cross-platform pull-mode software PCM mixer (headless, tests, or missing hardware).
    #[default]
    PullMixer,
    /// Native macOS CoreAudio AUHAL (`AudioToolbox`) hardware output driver.
    CoreAudioAuhal,
    /// Native iOS CoreAudio RemoteIO (`AudioToolbox`) hardware output driver.
    CoreAudioRemoteIo,
    /// WebAssembly browser Web Audio API gesture-unlocked streaming driver.
    WebAudio,
    /// Android shared game media stream via the NDK AAudio API.
    AndroidAAudio,
    /// Linux stereo playback through the host ALSA default device.
    LinuxAlsa,
    /// Windows shared playback through the default waveform output device.
    WindowsWaveOut,
    /// OpenHarmony native OHAudio renderer.
    OpenHarmonyAudio,
}

/// Lifecycle state of an `AudioOutputBackend` instance.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AudioOutputState {
    /// Output backend is initialized but stopped.
    #[default]
    Stopped,
    /// Output backend is actively mixing or streaming audio frames.
    Running,
    /// Output backend is paused without dropping active voices.
    Paused,
}

/// Error returned when initializing or starting a native OS audio output driver.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AudioOutputError {
    /// No native OS audio output driver is implemented or available for this host target.
    DriverUnavailable,
    /// Native audio component lookup, format configuration, or initialization failed with an OS status code.
    InitializationFailed(i32),
    /// Native audio output unit failed to start streaming with an OS status code.
    StartFailed(i32),
}
