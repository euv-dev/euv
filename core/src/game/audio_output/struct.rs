use super::*;

/// Configuration parameters for `AudioOutputBackend` stereo PCM mixing and ring buffering.
#[derive(Clone, Copy, Data, Debug, New, PartialEq)]
pub struct AudioOutputConfig {
    /// Output PCM sample rate in Hertz (clamped to `[8_000, 192_000]`).
    #[get(type(copy))]
    pub(crate) sample_rate_hz: u32,
    /// Output channel count (stereo mixer outputs `2` interleaved L/R channels).
    #[get(type(copy))]
    pub(crate) channels: u16,
    /// Stereo frame capacity of the internal PCM ring buffer.
    #[get(type(copy))]
    pub(crate) ring_frames: usize,
    /// Maximum number of concurrent synthesized voices.
    #[get(type(copy))]
    pub(crate) max_voices: usize,
    /// Master output linear gain clamped to `[0.0, 2.0]`.
    #[get(type(copy))]
    pub(crate) master_gain: f32,
}

/// Real-time telemetry snapshot exported by `AudioOutputBackend`.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct AudioOutputMetrics {
    /// Configured mixer or platform output driver.
    #[get(type(copy))]
    pub(crate) driver_kind: AudioDriverKind,
    /// Current backend lifecycle state.
    #[get(type(copy))]
    pub(crate) state: AudioOutputState,
    /// Number of currently sounding voices.
    #[get(type(copy))]
    pub(crate) active_voices: usize,
    /// Cumulative stereo frames synthesized by the mixer.
    #[get(type(copy))]
    pub(crate) frames_mixed: u64,
    /// Cumulative `AudioCommand` items ingested from `AudioBus` or direct enqueue calls.
    #[get(type(copy))]
    pub(crate) commands_ingested: u64,
    /// Number of stereo frames currently buffered in the PCM ring buffer.
    #[get(type(copy))]
    pub(crate) ring_buffered_frames: usize,
    /// Cumulative ring buffer underruns when pull requests exceeded buffered frames.
    #[get(type(copy))]
    pub(crate) ring_underruns: u64,
    /// Cumulative ring buffer frame overwrites when producer outpaced consumer.
    #[get(type(copy))]
    pub(crate) ring_overruns: u64,
    /// Cumulative samples attenuated by the soft-knee anti-clipping limiter.
    #[get(type(copy))]
    pub(crate) clipped_samples: u64,
    /// Peak post-limiter absolute sample amplitude observed (`<= 1.0`).
    #[get(type(copy))]
    pub(crate) peak_amplitude: f32,
    /// Active system audio output route reported by `PlatformAudioBridge`.
    #[get(type(copy))]
    pub(crate) active_route: AudioRouteKind,
}

/// Active synthesized stereo voice generated from one `AudioCommand`.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct AudioSynthVoice {
    /// Sound cue waveform preset.
    #[get(type(copy))]
    pub(crate) cue: SoundCue,
    /// Left channel linear gain after equal-power stereo panning.
    #[get(type(copy))]
    pub(crate) left_gain: f32,
    /// Right channel linear gain after equal-power stereo panning.
    #[get(type(copy))]
    pub(crate) right_gain: f32,
    /// Playback pitch multiplier.
    #[get(type(copy))]
    pub(crate) pitch: f32,
    /// Oscillator phase accumulator in radians.
    #[get(type(copy))]
    pub(crate) phase: f32,
    /// Elapsed frames synthesized for this voice.
    #[get(type(copy))]
    pub(crate) elapsed_frames: u32,
    /// Total envelope duration in frames.
    #[get(type(copy))]
    pub(crate) duration_frames: u32,
    /// Deterministic PRNG state for noise-based cues (`Explosion`, `Dash`).
    #[get(type(copy))]
    pub(crate) noise_state: u32,
    /// Monotonic age sequence used for oldest-voice stealing.
    #[get(type(copy))]
    pub(crate) birth_order: u64,
}

/// Bounded interleaved stereo `f32` ring buffer transferring mixed frames to pull or hardware callbacks.
#[derive(Clone, Data, Debug)]
pub(crate) struct StereoPcmRingBuffer {
    /// Interleaved stereo storage (`capacity_frames * 2` floats).
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) samples: Vec<f32>,
    /// Ring buffer capacity in stereo frames.
    #[get(type(copy))]
    pub(crate) capacity_frames: usize,
    /// Next read frame index modulo `capacity_frames`.
    #[get(type(copy))]
    pub(crate) read_frame: usize,
    /// Next write frame index modulo `capacity_frames`.
    #[get(type(copy))]
    pub(crate) write_frame: usize,
    /// Number of valid unread stereo frames currently stored.
    #[get(type(copy))]
    pub(crate) buffered_frames: usize,
    /// Cumulative dropped frames due to write overrun.
    #[get(type(copy))]
    pub(crate) overruns: u64,
    /// Cumulative silent frames substituted due to read underrun.
    #[get(type(copy))]
    pub(crate) underruns: u64,
}

/// Continuous procedural DSP oscillator and filter state mixed inside `AudioMixerCore` with zero allocations.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct AudioContinuousSynthState {
    /// Target continuous soundscape parameters updated from the active game scene.
    #[get(type(copy))]
    pub(crate) target_bed: ContinuousAudioBed,
    /// One-pole smoothed normalized engine RPM.
    #[get(type(copy))]
    pub(crate) smooth_rpm: f32,
    /// One-pole smoothed engine throttle load.
    #[get(type(copy))]
    pub(crate) smooth_throttle: f32,
    /// One-pole smoothed engine presence envelope (`0.0` off, `1.0` active).
    #[get(type(copy))]
    pub(crate) smooth_engine_env: f32,
    /// One-pole smoothed turbo/nitrous boost spool.
    #[get(type(copy))]
    pub(crate) smooth_boost: f32,
    /// One-pole smoothed tire drift slip level.
    #[get(type(copy))]
    pub(crate) smooth_tire_slip: f32,
    /// One-pole smoothed aerodynamic wind intensity.
    #[get(type(copy))]
    pub(crate) smooth_wind: f32,
    /// One-pole smoothed ambient water level.
    #[get(type(copy))]
    pub(crate) smooth_water_ambient: f32,
    /// One-pole smoothed dynamic water slosh turbulence.
    #[get(type(copy))]
    pub(crate) smooth_water_slosh: f32,
    /// Primary combustion firing oscillator phase in radians.
    #[get(type(copy))]
    pub(crate) engine_phase: f32,
    /// High-frequency turbocharger compressor whine phase in radians.
    #[get(type(copy))]
    pub(crate) turbo_phase: f32,
    /// Slow left-channel coastal wave LFO phase in radians.
    #[get(type(copy))]
    pub(crate) wave_lfo_left: f32,
    /// Slow right-channel coastal wave LFO phase in radians.
    #[get(type(copy))]
    pub(crate) wave_lfo_right: f32,
    /// Bandpass state variable low-pass memory for tire screech resonance.
    #[get(type(copy))]
    pub(crate) tire_bp_low: f32,
    /// Bandpass state variable band-pass memory for tire screech resonance.
    #[get(type(copy))]
    pub(crate) tire_bp_band: f32,
    /// Left-channel one-pole low-pass filter state for aerodynamic wind rush.
    #[get(type(copy))]
    pub(crate) wind_lp_left: f32,
    /// Right-channel one-pole low-pass filter state for aerodynamic wind rush.
    #[get(type(copy))]
    pub(crate) wind_lp_right: f32,
    /// Left-channel low-pass filter state for ambient coastal/vessel water.
    #[get(type(copy))]
    pub(crate) water_lp_left: f32,
    /// Right-channel low-pass filter state for ambient coastal/vessel water.
    #[get(type(copy))]
    pub(crate) water_lp_right: f32,
    /// Bandpass filter low-pass state for dynamic liquid slosh swirl.
    #[get(type(copy))]
    pub(crate) slosh_bp_low: f32,
    /// Bandpass filter band-pass state for dynamic liquid slosh swirl.
    #[get(type(copy))]
    pub(crate) slosh_bp_band: f32,
    /// Deterministic LCG PRNG state for stereo procedural noise generators.
    #[get(type(copy))]
    pub(crate) noise_state: u32,
}

/// Shared synchronized mixer state accessed by both game-thread producers and audio-thread consumers.
#[derive(Data, Debug)]
pub(crate) struct AudioMixerCore {
    /// Sanitized audio mixer configuration.
    #[get(type(copy))]
    pub(crate) config: AudioOutputConfig,
    /// Active polyphonic synthesized voices.
    pub(crate) voices: Vec<AudioSynthVoice>,
    /// Continuous procedural soundscape DSP state (engine, drift, wind, water).
    pub(crate) continuous: AudioContinuousSynthState,
    /// Interleaved stereo f32 PCM output ring buffer.
    pub(crate) ring: StereoPcmRingBuffer,
    /// Global output mute toggle.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Monotonic voice creation sequence counter.
    #[get(type(copy))]
    pub(crate) next_birth_order: u64,
    /// Cumulative stereo frames synthesized.
    #[get(type(copy))]
    pub(crate) frames_mixed: u64,
    /// Cumulative `AudioCommand` items ingested.
    #[get(type(copy))]
    pub(crate) commands_ingested: u64,
    /// Cumulative samples limited by the anti-clipping stage.
    #[get(type(copy))]
    pub(crate) clipped_samples: u64,
    /// Peak post-limiter amplitude observed (`<= 1.0`).
    #[get(type(copy))]
    pub(crate) peak_amplitude: f32,
    /// Monotonic counter incremented on every sample-rate change so workers detect rapid rate round-trips.
    #[get(type(copy))]
    pub(crate) rate_epoch: u64,
}

/// Native Apple CoreAudio (`AudioToolbox` AUHAL on macOS, RemoteIO on iOS) handle with RAII teardown.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Data, Debug)]
pub(crate) struct CoreAudioAuhalHandle {
    /// Retained `AudioUnit` (`AudioComponentInstance`) raw pointer.
    #[get(type(copy))]
    pub(crate) audio_unit: *mut c_void,
    /// Boxed `Arc<RwLock<AudioMixerCore>>` raw pointer owned until after `AudioComponentInstanceDispose`.
    #[get(type(copy))]
    pub(crate) callback_context: *mut c_void,
    /// Whether `AudioOutputUnitStart` is currently active.
    #[get(type(copy))]
    pub(crate) running: bool,
}

/// Cross-platform wrapper holding an optional native Apple CoreAudio handle.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Data, Default)]
pub(crate) struct NativeAudioDriverSlot {
    /// Active CoreAudio AUHAL/RemoteIO driver handle when started natively.
    #[get(skip)]
    pub(crate) coreaudio: Option<CoreAudioAuhalHandle>,
}

/// Native worker slot for streaming backends which own the device outside the UI thread.
#[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
#[derive(Data, Default)]
pub(crate) struct NativeAudioDriverSlot {
    /// Single device owner, absent when running in deterministic pull mode.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) output: Option<PcmOutputWorker>,
}

/// Cross-platform placeholder slot on targets using WebAudio streaming or deterministic software pull mixing.
#[cfg(not(any(target_os = "macos", target_os = "ios")))]
#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
#[derive(Data, Default)]
pub(crate) struct NativeAudioDriverSlot {
    /// Whether the WebAudio gesture-unlocked bridge or pull driver is active.
    #[get(type(copy))]
    pub(crate) active: bool,
}

/// CoreAudio `AudioComponentDescription` C ABI layout.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct AudioComponentDescriptionC {
    /// Component type FourCC (`kAudioUnitType_Output`).
    pub(crate) component_type: u32,
    /// Component subtype FourCC (`kAudioUnitSubType_DefaultOutput` or `kAudioUnitSubType_RemoteIO`).
    pub(crate) component_sub_type: u32,
    /// Component manufacturer FourCC (`kAudioUnitManufacturer_Apple`).
    pub(crate) component_manufacturer: u32,
    /// Component flags (`0`).
    pub(crate) component_flags: u32,
    /// Component flags mask (`0`).
    pub(crate) component_flags_mask: u32,
}

/// CoreAudio `AudioStreamBasicDescription` C ABI layout.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct AudioStreamBasicDescriptionC {
    /// Nominal sample rate in Hz.
    pub(crate) sample_rate: f64,
    /// Stream format FourCC (`'lpcm'`).
    pub(crate) format_id: u32,
    /// Format bitmask (`kAudioFormatFlagIsFloat | kAudioFormatFlagIsPacked`).
    pub(crate) format_flags: u32,
    /// Byte stride per packet.
    pub(crate) bytes_per_packet: u32,
    /// Frame count per packet (`1` for uncompressed PCM).
    pub(crate) frames_per_packet: u32,
    /// Byte stride per stereo frame.
    pub(crate) bytes_per_frame: u32,
    /// Channels per frame (`2` for stereo).
    pub(crate) channels_per_frame: u32,
    /// Bit depth per channel (`32` for `f32`).
    pub(crate) bits_per_channel: u32,
    /// Reserved C struct padding (`0`).
    pub(crate) reserved: u32,
}

/// CoreAudio `AURenderCallbackStruct` C ABI layout.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct AuRenderCallbackStructC {
    /// Real-time render callback entry point invoked by CoreAudio.
    pub(crate) input_proc: unsafe extern "C" fn(
        *mut c_void,
        *mut u32,
        *const c_void,
        u32,
        u32,
        *mut AudioBufferListC,
    ) -> i32,
    /// Opaque pointer to the boxed `Arc<RwLock<AudioMixerCore>>`.
    pub(crate) input_proc_ref_con: *mut c_void,
}

/// CoreAudio `AudioBuffer` C ABI layout.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct AudioBufferC {
    /// Interleaved channel count stored in `data`.
    pub(crate) number_channels: u32,
    /// Buffer byte length.
    pub(crate) data_byte_size: u32,
    /// Raw pointer to destination PCM sample buffer.
    pub(crate) data: *mut c_void,
}

/// CoreAudio `AudioBufferList` C ABI layout.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct AudioBufferListC {
    /// Count of `AudioBuffer` descriptors present in the variable-length tail.
    pub(crate) number_buffers: u32,
    /// First `AudioBuffer` descriptor.
    pub(crate) buffers: [AudioBufferC; 1],
}

/// Production stereo `f32` PCM audio mixer draining `AudioBus` with native CoreAudio/WebAudio output and deterministic pull mode.
#[derive(Data)]
pub struct AudioOutputBackend {
    /// Active mixer configuration.
    #[get(type(copy))]
    #[set(skip)]
    pub(crate) config: AudioOutputConfig,
    /// Shared mixer core and stereo PCM ring buffer.
    #[get(pub(crate))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) core: Arc<RwLock<AudioMixerCore>>,
    /// Configured audio output implementation.
    #[get(type(copy))]
    pub(crate) driver_kind: AudioDriverKind,
    /// Current backend lifecycle state.
    #[get(type(copy))]
    pub(crate) state: AudioOutputState,
    /// Optional native OS hardware output handle.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) native_slot: NativeAudioDriverSlot,
    /// Reusable stereo PCM scratch buffer for zero-allocation WebAudio frame pumping.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) pump_scratch: Vec<f32>,
}

/// Internal state backing a shared `GameAudioSession`.
#[derive(Debug)]
pub(crate) struct GameAudioSessionInner {
    /// Lazily initialized cross-platform audio output backend.
    pub(crate) backend: Option<AudioOutputBackend>,
    /// Global user mute toggle synchronized across all game scenes.
    pub(crate) muted: bool,
    /// Last ingested bus mute, independent of the user's global preference.
    pub(crate) bus_muted: bool,
    /// Master output volume in `[0.0, 1.0]`.
    pub(crate) master_gain: f32,
    /// Whether `start_best_effort` should skip native OS speaker startup (headless / CI).
    pub(crate) headless: bool,
    /// Whether the Web Audio context has been unlocked by a user gesture.
    pub(crate) gesture_unlocked: bool,
}

/// Cloneable shared game audio controller coordinating procedural synthesis, native/WebAudio playback, muting, and route-leave silence across all game scenes.
#[derive(Clone, Debug)]
pub struct GameAudioSession {
    /// Reference-counted non-reentrant cell owning the lazy audio backend and mute state.
    pub(crate) inner: Rc<RefCell<GameAudioSessionInner>>,
}
