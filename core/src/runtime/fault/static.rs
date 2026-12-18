use super::*;

thread_local! {
    /// Stack of currently enclosing scene error boundary trippers during mount, effect, or event execution.
    pub(crate) static ACTIVE_ERROR_BOUNDARY_STACK: RefCell<Vec<Rc<ErrorBoundaryTripper>>> =
        const { RefCell::new(Vec::new()) };

    /// Fast-path flag indicating whether `ACTIVE_ERROR_BOUNDARY_STACK` is non-empty (avoids `RefCell` touch when unused).
    pub(crate) static HAS_ACTIVE_ERROR_BOUNDARY: Cell<bool> = const { Cell::new(false) };

    /// Deferred canvas paint faults captured while `SceneTree` is immutably borrowed during `PaintPass`.
    pub(crate) static PENDING_PAINT_FAULTS: RefCell<Vec<(Rc<ErrorBoundaryTripper>, String)>> =
        const { RefCell::new(Vec::new()) };

    /// Fast-path flag indicating at least one deferred paint fault awaits post-render boundary tripping.
    pub(crate) static HAS_PENDING_PAINT_FAULTS: Cell<bool> = const { Cell::new(false) };
}
