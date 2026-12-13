use super::*;

/// Opaque OHAudio renderer instance declared by the official C API.
#[repr(C)]
pub(crate) struct OhAudioRenderer {
    _private: [u8; 0],
}

/// Opaque OHAudio stream builder declared by the official C API.
#[repr(C)]
pub(crate) struct OhAudioStreamBuilder {
    _private: [u8; 0],
}

/// Fixed-capacity SPSC queue shared by the audio worker and OHAudio callback.
#[derive(Debug)]
pub(crate) struct OhAudioCallbackQueue {
    /// Interleaved stereo samples stored as atomic IEEE-754 bit patterns.
    pub(crate) samples: Box<[AtomicU32]>,
    /// Monotonic producer cursor published after complete frame writes.
    pub(crate) write_frame: AtomicUsize,
    /// Monotonic consumer cursor published after complete callback reads.
    pub(crate) read_frame: AtomicUsize,
    /// Cleared before renderer release so late callbacks cannot consume frames.
    pub(crate) accepting: AtomicBool,
    /// First invalid callback contract observed by the worker.
    pub(crate) failure: AtomicI32,
}

/// Owning OHAudio renderer handle and its realtime-safe callback queue.
#[derive(Debug)]
pub(crate) struct NativePcmSink {
    /// Opaque renderer created by `OH_AudioStreamBuilder_GenerateRenderer`.
    pub(crate) renderer: *mut OhAudioRenderer,
    /// Boxed callback context kept alive until renderer release completes.
    pub(crate) queue: *mut OhAudioCallbackQueue,
    /// Whether the renderer has successfully started and still needs stopping.
    pub(crate) state: OhAudioRendererLifecycle,
}
