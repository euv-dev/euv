/// Default stereo PCM output sample rate in Hertz (`48 kHz`).
pub const DEFAULT_AUDIO_SAMPLE_RATE_HZ: u32 = 48_000;

/// Default output channel count (`2` = stereo interleaved L/R).
pub const DEFAULT_AUDIO_CHANNELS: u16 = 2;

/// Default stereo frame capacity of the PCM output ring buffer (`~85 ms` at `48 kHz`).
pub const DEFAULT_AUDIO_RING_FRAMES: usize = 4_096;

/// Default maximum simultaneously active synthesized voices before voice stealing triggers.
pub const DEFAULT_AUDIO_MAX_VOICES: usize = 32;

/// Minimum supported PCM sample rate in Hertz.
pub(crate) const MIN_AUDIO_SAMPLE_RATE_HZ: u32 = 8_000;

/// Maximum supported PCM sample rate in Hertz.
pub(crate) const MAX_AUDIO_SAMPLE_RATE_HZ: u32 = 192_000;

/// Soft-knee limiter onset threshold keeping stereo PCM smooth below full-scale clipping.
pub(crate) const AUDIO_SOFT_KNEE_THRESHOLD: f32 = 0.85;

/// Denormal flush epsilon zeroing near-silent floating-point tails.
pub(crate) const AUDIO_DENORMAL_EPSILON: f32 = 1e-12;

/// Diagnostic error message when no native OS audio output driver is available on the current target.
pub(crate) const AUDIO_ERR_DRIVER_UNAVAILABLE: &str = "native audio output driver unavailable";

/// Diagnostic error message when CoreAudio AUHAL component lookup or initialization fails.
pub(crate) const AUDIO_ERR_COREAUDIO_INIT: &str = "CoreAudio AUHAL initialization failed";

/// Diagnostic error message when CoreAudio `AudioOutputUnitStart` fails.
pub(crate) const AUDIO_ERR_COREAUDIO_START: &str = "CoreAudio AUHAL start failed";

/// CoreAudio FourCC for linear PCM format (`'lpcm'`).
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_FORMAT_LINEAR_PCM: u32 = 0x6C70_636D;

/// CoreAudio format flag denoting 32-bit floating-point PCM samples.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_FLAG_IS_FLOAT: u32 = 1 << 0;

/// CoreAudio format flag denoting tightly packed interleaved samples.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_FLAG_IS_PACKED: u32 = 1 << 3;

/// CoreAudio component type `'auou'` (`kAudioUnitType_Output`).
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_UNIT_TYPE_OUTPUT: u32 = 0x6175_6F75;

/// CoreAudio component subtype `'def '` (`kAudioUnitSubType_DefaultOutput`) on macOS.
#[cfg(target_os = "macos")]
pub(crate) const COREAUDIO_SUBTYPE_OUTPUT: u32 = 0x6465_6620;

/// CoreAudio component subtype `'rioc'` (`kAudioUnitSubType_RemoteIO`) on iOS.
#[cfg(target_os = "ios")]
pub(crate) const COREAUDIO_SUBTYPE_OUTPUT: u32 = 0x7269_6F63;

/// CoreAudio Apple manufacturer identifier `'appl'`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_MANUFACTURER_APPLE: u32 = 0x6170_706C;

/// CoreAudio property identifier `kAudioUnitProperty_StreamFormat` (`8`).
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_PROP_STREAM_FORMAT: u32 = 8;

/// CoreAudio property identifier `kAudioUnitProperty_SetRenderCallback` (`23`).
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_PROP_SET_RENDER_CALLBACK: u32 = 23;

/// CoreAudio input scope identifier `kAudioUnitScope_Input` (`1`).
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_SCOPE_INPUT: u32 = 1;

/// CoreAudio output scope identifier `kAudioUnitScope_Output` (`2`).
#[cfg(target_os = "ios")]
pub(crate) const COREAUDIO_SCOPE_OUTPUT: u32 = 2;

/// CoreAudio property identifier `kAudioOutputUnitProperty_EnableIO` (`2003`) for iOS RemoteIO.
#[cfg(target_os = "ios")]
pub(crate) const COREAUDIO_PROP_ENABLE_IO: u32 = 2003;

/// CoreAudio output bus index `0`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const COREAUDIO_BUS_OUTPUT: u32 = 0;

/// Environment variable disabling native hardware audio device startup in headless CI runs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const AUDIO_ENV_HEADLESS: &str = "EUV_HEADLESS_AUDIO";

/// Minimum WebAudio streaming chunk duration in stereo frames (~16ms at 48 kHz).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_MIN_CHUNK_FRAMES: usize = 512;

/// Maximum WebAudio streaming chunk duration in stereo frames (~64ms at 48 kHz).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_MAX_CHUNK_FRAMES: usize = 3_072;

/// Global JS property caching the shared Web Audio state object `{ ctx, gain, next, sources }`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_GLOBAL_KEY: &str = "__euvGameAudio";

/// Standard Web Audio constructor name on `globalThis`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_CTOR_STANDARD: &str = "AudioContext";

/// Legacy WebKit Web Audio constructor name on `globalThis`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_CTOR_WEBKIT: &str = "webkitAudioContext";

/// Global `Float32Array` typed-array constructor name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_CTOR_F32_ARRAY: &str = "Float32Array";

/// Global built-in `Boolean` function used as a zero-eval no-op promise rejection handler.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_NOOP_HANDLER: &str = "Boolean";

/// JS property key `ctx` on the shared Web Audio state object.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_CTX: &str = "ctx";

/// JS property key `gain` on the shared Web Audio state object and `GainNode`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_GAIN: &str = "gain";

/// JS property key `next` storing the next Web Audio schedule timestamp in seconds.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_NEXT: &str = "next";

/// JS property key `sources` storing active `AudioBufferSourceNode` records and their end timestamps.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_SOURCES: &str = "sources";

/// JS property key `state` on `AudioContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_STATE: &str = "state";

/// JS property value `closed` for `AudioContext.state`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_STATE_CLOSED: &str = "closed";

/// JS property value `running` for `AudioContext.state`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_STATE_RUNNING: &str = "running";

/// JS property key `value` on `AudioParam`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_VALUE: &str = "value";

/// JS property key `destination` on `AudioContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_DESTINATION: &str = "destination";

/// JS property key `currentTime` on `AudioContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_CURRENT_TIME: &str = "currentTime";

/// JS property key `buffer` on `AudioBufferSourceNode` and `Uint8Array`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_BUFFER: &str = "buffer";

/// JS property key `byteOffset` on `Uint8Array`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_BYTE_OFFSET: &str = "byteOffset";

/// JS property key `duration` on `AudioBuffer`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_DURATION: &str = "duration";

/// JS method name `createGain` on `AudioContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_CREATE_GAIN: &str = "createGain";

/// JS method name `connect` on `AudioNode`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_CONNECT: &str = "connect";

/// JS method name `resume` on `AudioContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_RESUME: &str = "resume";

/// JS method name `catch` on `Promise`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_CATCH: &str = "catch";

/// JS method name `createBuffer` on `AudioContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_CREATE_BUFFER: &str = "createBuffer";

/// JS method name `getChannelData` on `AudioBuffer`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_GET_CHANNEL_DATA: &str = "getChannelData";

/// JS method name `set` on `Float32Array`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_SET: &str = "set";

/// JS method name `createBufferSource` on `AudioContext`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_CREATE_BUFFER_SOURCE: &str = "createBufferSource";

/// JS method name `start` on `AudioBufferSourceNode`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_START: &str = "start";

/// JS method name `stop` on `AudioBufferSourceNode`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_STOP: &str = "stop";

/// JS method name `splice` on `Array`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_SPLICE: &str = "splice";

/// JS method name `cancelScheduledValues` on `AudioParam`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_METHOD_CANCEL_SCHEDULED: &str = "cancelScheduledValues";

/// JS property key `primed` tracking whether the 1-sample silent iOS WebKit unlock buffer has played.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_PRIMED: &str = "primed";

/// JS property key `enabled` tracking whether the master Web Audio output gate `GainNode` is open.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PROP_ENABLED: &str = "enabled";

/// Sample rate in Hertz used for the 1-sample silent iOS WebKit unlock `AudioBuffer`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_AUDIO_PRIME_RATE_HZ: f64 = 22_050.0;
