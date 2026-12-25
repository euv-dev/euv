/// NDK `AAUDIO_ERROR_WOULD_BLOCK`: the device queue has no room yet.
pub(crate) const AAUDIO_ERROR_WOULD_BLOCK: i32 = -884;

/// Dynamic library name loaded on demand for Android 8.0+ (API 26+) AAudio output.
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_LIBRARY: &str = "libaaudio.so";

/// POSIX `RTLD_NOW` flag passed to `dlopen` when resolving `libaaudio.so`.
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_RTLD_NOW: i32 = 2;

/// Symbol name for `AAudio_createStreamBuilder` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_CREATE_BUILDER: &str = "AAudio_createStreamBuilder";

/// Symbol name for `AAudioStreamBuilder_delete` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_DELETE_BUILDER: &str = "AAudioStreamBuilder_delete";

/// Symbol name for `AAudioStreamBuilder_openStream` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_OPEN_STREAM: &str = "AAudioStreamBuilder_openStream";

/// Symbol name for `AAudioStreamBuilder_setSampleRate` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_SET_SAMPLE_RATE: &str = "AAudioStreamBuilder_setSampleRate";

/// Symbol name for `AAudioStreamBuilder_setChannelCount` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_SET_CHANNEL_COUNT: &str = "AAudioStreamBuilder_setChannelCount";

/// Optional symbol name for `AAudioStreamBuilder_setUsage` (API 28+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_SET_USAGE: &str = "AAudioStreamBuilder_setUsage";

/// Optional symbol name for `AAudioStreamBuilder_setContentType` (API 28+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_SET_CONTENT_TYPE: &str = "AAudioStreamBuilder_setContentType";

/// Symbol name for `AAudioStreamBuilder_setPerformanceMode` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_SET_PERFORMANCE_MODE: &str = "AAudioStreamBuilder_setPerformanceMode";

/// Symbol name for `AAudioStreamBuilder_setFormat` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_SET_FORMAT: &str = "AAudioStreamBuilder_setFormat";

/// Symbol name for `AAudioStream_requestStart` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_REQUEST_START: &str = "AAudioStream_requestStart";

/// Symbol name for `AAudioStream_requestStop` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_REQUEST_STOP: &str = "AAudioStream_requestStop";

/// Symbol name for `AAudioStream_close` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_CLOSE: &str = "AAudioStream_close";

/// Symbol name for `AAudioStream_write` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_WRITE: &str = "AAudioStream_write";

/// Symbol name for `AAudioStream_getFramesPerBurst` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_GET_FRAMES_PER_BURST: &str = "AAudioStream_getFramesPerBurst";

/// Symbol name for `AAudioStream_setBufferSizeInFrames` (API 26+).
#[cfg(target_os = "android")]
pub(crate) const AAUDIO_SYM_SET_BUFFER_SIZE: &str = "AAudioStream_setBufferSizeInFrames";

/// NDK `AAUDIO_FORMAT_PCM_FLOAT`, interleaved normalized stereo.
#[cfg(target_os = "android")]
pub(crate) const PCM_FLOAT: i32 = 2;

/// NDK `AAUDIO_USAGE_GAME`, routed as game media rather than notifications.
#[cfg(target_os = "android")]
pub(crate) const USAGE_GAME: i32 = 14;

/// NDK `AAUDIO_CONTENT_TYPE_SONIFICATION` for interactive effects.
#[cfg(target_os = "android")]
pub(crate) const CONTENT_EFFECTS: i32 = 4;

/// NDK `AAUDIO_PERFORMANCE_MODE_LOW_LATENCY` hint for interactive sound effects.
#[cfg(target_os = "android")]
pub(crate) const LOW_LATENCY: i32 = 12;
