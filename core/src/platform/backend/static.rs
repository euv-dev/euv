use super::*;

thread_local! {
    /// Thread-local synchronous live-resize callback invoked by native window delegates (`NSWindowDelegate` / `WndProc`) during modal event dispatch.
    pub(crate) static LIVE_RESIZE_TRAMPOLINE: Cell<Option<LiveResizeTrampolineEntry>> = const { Cell::new(None) };

    /// Thread-local re-entrancy guard preventing nested recursive live-resize renders on the same thread.
    pub(crate) static LIVE_RESIZE_IN_PROGRESS: Cell<bool> = const { Cell::new(false) };
}
