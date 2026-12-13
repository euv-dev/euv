/// NDK `AAUDIO_ERROR_WOULD_BLOCK`: the device queue has no room yet.
pub(crate) const AAUDIO_ERROR_WOULD_BLOCK: i32 = -884;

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
