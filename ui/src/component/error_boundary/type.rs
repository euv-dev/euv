use super::*;

/// Shared cloneable lazy content builder executed inside `EuvErrorBoundary`.
pub type EuvErrorBoundaryContentFn = Rc<RefCell<dyn FnMut() -> NodeId>>;

/// Shared cloneable custom fallback builder invoked when `EuvErrorBoundary` catches a panic.
pub type EuvErrorBoundaryFallbackFn = Rc<
    RefCell<dyn FnMut(&FaultRecord, ErrorBoundaryTelemetry, ErrorBoundaryRetryHandle) -> NodeId>,
>;
