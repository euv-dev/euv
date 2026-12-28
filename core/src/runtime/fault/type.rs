use super::*;

/// Notification callback invoked whenever a scene `ErrorBoundary` intercepts a fault.
pub type ErrorBoundaryNoticeFn = Rc<dyn Fn(&FaultRecord, ErrorBoundaryTelemetry)>;

/// Lazy subtree builder executed inside a scene `ErrorBoundary` isolation domain.
pub type ErrorBoundaryContentFn = Box<dyn FnMut() -> NodeId>;

/// Fallback subtree builder receiving the latest `FaultRecord`, boundary telemetry, and recovery handle.
pub type ErrorBoundaryFallbackFn =
    Box<dyn FnMut(&FaultRecord, ErrorBoundaryTelemetry, ErrorBoundaryRetryHandle) -> NodeId>;

/// Internal trip callback invoked by reactive effects, events, or canvas paint hooks upon panic.
pub type ErrorBoundaryTripFn = Rc<dyn Fn(FaultOrigin, String)>;

/// Recovery callback invoked by `ErrorBoundaryRetryHandle::retry` (`false`) or `reset_all` (`true`).
pub type ErrorBoundaryRecoverFn = Rc<dyn Fn(bool)>;
