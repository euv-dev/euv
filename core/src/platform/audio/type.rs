use super::*;

/// Pluggable host callback returning the currently active OS audio output route.
pub type AudioRouteQueryHook = Arc<dyn Fn() -> AudioRouteKind + Send + Sync>;

/// Pluggable host callback requesting an OS audio output route switch (returns `true` on acceptance).
pub type AudioRouteSetHook = Arc<dyn Fn(AudioRouteKind) -> bool + Send + Sync>;

/// Pluggable host callback starting native or browser microphone PCM capture.
pub type AudioCaptureStartHook = Arc<dyn Fn(&AudioInputConfig) -> bool + Send + Sync>;

/// Pluggable host callback reading up to `max_samples` captured PCM samples from the active microphone stream.
pub type AudioCaptureReadHook = Arc<dyn Fn(usize) -> Option<AudioCaptureFrame> + Send + Sync>;

/// Pluggable host callback stopping the active native or browser microphone PCM capture session.
pub type AudioCaptureStopHook = Arc<dyn Fn() + Send + Sync>;
