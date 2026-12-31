/// Maximum deferred browser DOM events retained while the Web runtime is mutably borrowed.
pub const WEB_DEFERRED_EVENT_CAP: usize = 256;

/// Maximum consecutive Web frame step errors logged before silencing repeat console diagnostics.
pub const WEB_FRAME_ERROR_LOG_LIMIT: u32 = 8;

/// Maximum consecutive Web frame step errors before pausing automatic rAF retries until a recovery wakeup.
pub const WEB_FRAME_ERROR_BACKOFF_CAP: u32 = 16;

/// Initial exponential retry delay in milliseconds after a Web frame step error.
pub const WEB_FRAME_ERROR_BACKOFF_BASE_MS: f64 = 100.0;

/// Ceiling exponential retry delay in milliseconds after repeated Web frame step errors.
pub const WEB_FRAME_ERROR_BACKOFF_MAX_MS: f64 = 4_000.0;

/// Standard browser Web Speech API constructor name on `window`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_CTOR_STD: &str = "SpeechRecognition";

/// WebKit-prefixed browser Web Speech API constructor name on `window`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_CTOR_WEBKIT: &str = "webkitSpeechRecognition";

/// `SpeechRecognition.continuous` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_CONTINUOUS: &str = "continuous";

/// `SpeechRecognition.interimResults` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_INTERIM_RESULTS: &str = "interimResults";

/// `SpeechRecognition.lang` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_LANG: &str = "lang";

/// `SpeechRecognition.onresult` callback property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_ONRESULT: &str = "onresult";

/// `SpeechRecognition.onerror` callback property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_ONERROR: &str = "onerror";

/// `SpeechRecognitionEvent.resultIndex` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_RESULT_INDEX: &str = "resultIndex";

/// `SpeechRecognitionEvent.results` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_RESULTS: &str = "results";

/// `SpeechRecognitionResultList.length` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_LENGTH: &str = "length";

/// `SpeechRecognitionResult.isFinal` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_IS_FINAL: &str = "isFinal";

/// `SpeechRecognitionAlternative.transcript` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_TRANSCRIPT: &str = "transcript";

/// `SpeechRecognitionErrorEvent.error` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_PROP_ERROR: &str = "error";

/// `SpeechRecognition.start` method name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_METHOD_START: &str = "start";

/// `SpeechRecognition.stop` method name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_METHOD_STOP: &str = "stop";

/// Error code reported when `SpeechRecognition` / `webkitSpeechRecognition` is unavailable on the host.
pub(crate) const WEB_SPEECH_ERR_UNAVAILABLE: &str = "speech_recognition_unavailable";

/// Error code reported when constructing a browser `SpeechRecognition` object fails.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_ERR_CONSTRUCT_FAILED: &str = "speech_recognition_construct_failed";

/// Error code reported when `SpeechRecognition.start()` throws an exception.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_ERR_START_FAILED: &str = "speech_recognition_start_failed";

/// Fallback error code reported when a browser `SpeechRecognitionErrorEvent` omits `error`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SPEECH_ERR_UNKNOWN: &str = "speech_recognition_error";
