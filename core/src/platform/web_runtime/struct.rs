use super::*;

/// Bounded non-reentrant FIFO queue buffering browser DOM events fired while the Web runtime is borrowed.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct WebDeferredEventQueue {
    /// Ordered buffered browser events awaiting non-reentrant drain at the next frame boundary.
    pub(crate) events: VecDeque<WebDeferredEvent>,
    /// Count of oldest events evicted when the queue exceeded its safety capacity cap.
    #[get(type(copy))]
    pub(crate) dropped_overflow: u64,
}

/// Bounded exponential retry backoff and recovery state for Web `requestAnimationFrame` step errors.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct WebFrameErrorTracker {
    /// Count of consecutive frame step errors observed since the last successful frame or wakeup reset.
    #[get(type(copy))]
    pub(crate) consecutive_errors: u32,
    /// Earliest monotonic browser timestamp in milliseconds permitted for the next retry attempt.
    #[get(type(copy))]
    pub(crate) next_retry_ms: f64,
}

/// Cross-platform namespace bridge exposing browser `SpeechRecognition` / `webkitSpeechRecognition` with explicit `onerror` forwarding.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WebSpeechBridge;

/// Active browser `SpeechRecognition` handle and retained `onresult`/`onerror` JS closures.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) struct WebSpeechSession {
    /// Underlying browser `SpeechRecognition` or `webkitSpeechRecognition` JS object.
    pub(crate) recognition: JsValue,
    /// Retained JS `onresult` closure kept alive for the session lifetime.
    pub(crate) on_result_closure: Closure<dyn FnMut(JsValue)>,
    /// Retained JS `onerror` closure kept alive for the session lifetime.
    pub(crate) on_error_closure: Closure<dyn FnMut(JsValue)>,
}
