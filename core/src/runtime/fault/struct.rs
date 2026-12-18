use super::*;

/// Structured diagnostic snapshot of one panic intercepted by an `ErrorBoundary`.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct FaultRecord {
    /// Monotonic boundary-local fault sequence number.
    #[get(type(copy))]
    pub(crate) sequence: u64,
    /// Execution category where the panic occurred.
    #[get(type(copy))]
    pub(crate) origin: FaultOrigin,
    /// Human-readable scope or widget identifier.
    pub(crate) scope: String,
    /// Extracted panic payload message.
    pub(crate) message: String,
    /// Caller-supplied monotonic timestamp in milliseconds.
    #[get(type(copy))]
    pub(crate) timestamp_ms: u64,
}

/// Aggregated fault-isolation telemetry snapshot exported by an `ErrorBoundary`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct ErrorBoundaryTelemetry {
    /// Current health state (`Healthy`, `Degraded`, or `Tripped`).
    #[get(type(copy))]
    pub(crate) state: ErrorBoundaryState,
    /// Cumulative number of caught panics across the boundary lifetime.
    #[get(type(copy))]
    pub(crate) total_faults: u64,
    /// Number of consecutive panics since the last success or recovery.
    #[get(type(copy))]
    pub(crate) consecutive_faults: u32,
    /// Number of explicit recoveries from `Degraded` or `Tripped` back to `Healthy`.
    #[get(type(copy))]
    pub(crate) recoveries: u64,
    /// Cumulative number of guarded invocations that completed without panicking.
    #[get(type(copy))]
    pub(crate) successful_invocations: u64,
    /// Number of recent fault records currently retained in history.
    #[get(type(copy))]
    pub(crate) history_len: usize,
}

/// Panic-isolating fault boundary protecting callbacks, reactive effects, and render hooks.
#[derive(Clone, Data, Debug)]
pub struct ErrorBoundary {
    /// Logical boundary identifier for diagnostics and telemetry attribution.
    pub(crate) name: String,
    /// Current boundary health and circuit-breaker state.
    #[get(type(copy))]
    pub(crate) state: ErrorBoundaryState,
    /// Maximum consecutive panics tolerated before transitioning to `Tripped`.
    #[get(type(copy))]
    pub(crate) max_consecutive_faults: u32,
    /// Maximum recent fault records kept in the ring history.
    #[get(type(copy))]
    pub(crate) history_limit: usize,
    /// Total panics intercepted over the lifetime of this boundary.
    #[get(type(copy))]
    pub(crate) total_faults: u64,
    /// Consecutive panics since the last successful call or recovery.
    #[get(type(copy))]
    pub(crate) consecutive_faults: u32,
    /// Number of explicit recoveries performed.
    #[get(type(copy))]
    pub(crate) recoveries: u64,
    /// Total guarded invocations that completed normally.
    #[get(type(copy))]
    pub(crate) successful_invocations: u64,
    /// Next monotonic sequence number assigned to intercepted faults.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) next_sequence: u64,
    /// Bounded FIFO history of recent intercepted faults.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) history: VecDeque<FaultRecord>,
}

/// Configuration for mounting a scene-tree panic-isolating error boundary via `Context::mount_error_boundary`.
#[derive(Clone, CustomDebug, Data)]
pub struct SceneErrorBoundaryConfig {
    /// Logical boundary identifier used for diagnostics and telemetry attribution.
    pub(crate) name: String,
    /// Maximum consecutive panics tolerated before entering `ErrorBoundaryState::Tripped`.
    #[get(type(copy))]
    pub(crate) max_consecutive_faults: u32,
    /// Maximum recent `FaultRecord` items retained in ring history.
    #[get(type(copy))]
    pub(crate) history_limit: usize,
    /// Optional style overrides applied to the boundary host container.
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional external reactive key whose changes automatically recover a faulted boundary.
    #[get(type(copy))]
    pub(crate) reset_key: Option<Signal<u64>>,
    /// Optional callback notified (inside panic isolation) whenever a fault is intercepted.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) on_error: Option<ErrorBoundaryNoticeFn>,
}

/// Recovery and telemetry handle passed into scene error boundary fallback builders.
#[derive(Clone, CustomDebug)]
pub struct ErrorBoundaryRetryHandle {
    /// Shared underlying `ErrorBoundary` state machine.
    pub(crate) boundary: Rc<RefCell<ErrorBoundary>>,
    /// Reactive fault signal (`None` when healthy, `Some(record)` when faulted).
    pub(crate) fault_signal: Signal<Option<FaultRecord>>,
    /// Monotonic remount attempt counter bumped on explicit retry or reset.
    pub(crate) attempt_signal: Signal<u64>,
    /// Shared flag set to `true` once the boundary host node is disposed.
    pub(crate) disposed: Rc<Cell<bool>>,
}

/// Lightweight handle linking effects, events, and canvas painters to their enclosing scene error boundary.
#[derive(Clone, CustomDebug)]
pub(crate) struct ErrorBoundaryTripper {
    /// Shared flag preventing trips after the boundary host has been disposed.
    pub(crate) disposed: Rc<Cell<bool>>,
    /// Shared underlying `ErrorBoundary` state machine for read-only fault diagnostics.
    pub(crate) boundary: Rc<RefCell<ErrorBoundary>>,
    /// Isolated fault-reporting callback that transitions the boundary into fallback state.
    #[debug(skip)]
    pub(crate) trip_fn: ErrorBoundaryTripFn,
}

/// Panic-safe RAII guard maintaining `ACTIVE_ERROR_BOUNDARY_STACK` and its fast-path flag across unwinds.
#[derive(Debug)]
pub(crate) struct ErrorBoundaryScopeGuard {
    /// Whether this guard pushed an entry onto `ACTIVE_ERROR_BOUNDARY_STACK`.
    pub(crate) pushed: bool,
}
