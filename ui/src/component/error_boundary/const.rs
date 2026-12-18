/// Default error boundary fallback card title when a recoverable fault is caught.
pub const ERROR_BOUNDARY_TITLE_ISOLATED: &str = "Component isolated after runtime fault";

/// Error boundary fallback card title when the consecutive-fault circuit breaker is tripped.
pub const ERROR_BOUNDARY_TITLE_TRIPPED: &str = "Circuit breaker tripped";

/// Default retry action label shown on recoverable fallback cards.
pub const ERROR_BOUNDARY_ACTION_RETRY: &str = "Try Again";

/// Reset action label shown when the boundary circuit breaker is tripped.
pub const ERROR_BOUNDARY_ACTION_RESET: &str = "Force Reset";

/// Collapsible technical details toggle label when collapsed.
pub const ERROR_BOUNDARY_DETAILS_SHOW: &str = "Show Details";

/// Collapsible technical details toggle label when expanded.
pub const ERROR_BOUNDARY_DETAILS_HIDE: &str = "Hide Details";

pub(crate) const ERROR_BOUNDARY_ORIGIN_MOUNT: &str = "Mount Fault";
pub(crate) const ERROR_BOUNDARY_ORIGIN_EFFECT: &str = "Reactive Effect Fault";
pub(crate) const ERROR_BOUNDARY_ORIGIN_EVENT: &str = "Event Handler Fault";
pub(crate) const ERROR_BOUNDARY_ORIGIN_PAINT: &str = "Canvas Paint Fault";
pub(crate) const ERROR_BOUNDARY_ORIGIN_DISPATCHER: &str = "Dispatcher Task Fault";
pub(crate) const ERROR_BOUNDARY_ORIGIN_ASSET: &str = "Asset Loader Fault";
pub(crate) const ERROR_BOUNDARY_EMPTY_CONTENT: &str = "Error boundary has no content builder";
pub(crate) const ERROR_BOUNDARY_SUBTITLE_ISOLATED: &str =
    "Surrounding UI remains responsive. Retry mounts a clean instance of this subtree.";
pub(crate) const ERROR_BOUNDARY_SUBTITLE_TRIPPED: &str =
    "Consecutive faults reached the safety threshold. Reset clears the circuit breaker.";
pub(crate) const ERROR_BOUNDARY_A11Y_PREFIX: &str = "Error boundary alert: ";
pub(crate) const ERROR_BOUNDARY_ACCENT_BAR_WIDTH: f32 = 3.0;
pub(crate) const ERROR_BOUNDARY_CARD_GAP: f32 = 10.0;
pub(crate) const ERROR_BOUNDARY_HEADER_GAP: f32 = 8.0;
pub(crate) const ERROR_BOUNDARY_MSG_PADDING: f32 = 10.0;
pub(crate) const ERROR_BOUNDARY_FONT_TITLE: f32 = 14.0;
pub(crate) const ERROR_BOUNDARY_FONT_BODY: f32 = 12.5;
pub(crate) const ERROR_BOUNDARY_FONT_MONO: f32 = 11.5;
