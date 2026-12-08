use super::*;

/// Process-wide lock serializing atomic read-modify-write updates to the JSON preferences file.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static PREFS_FILE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

/// Monotonic suffix counter generating unique sibling temporary filenames for atomic preference writes.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static PREFS_TMP_COUNTER: AtomicU64 = AtomicU64::new(1);

thread_local! {
    /// Thread-local synchronous live-resize callback invoked by native window delegates (`NSWindowDelegate` / `WndProc`) during modal event dispatch.
    pub(crate) static LIVE_RESIZE_TRAMPOLINE: Cell<Option<LiveResizeTrampolineEntry>> = const { Cell::new(None) };

    /// Thread-local re-entrancy guard preventing nested recursive live-resize renders on the same thread.
    pub(crate) static LIVE_RESIZE_IN_PROGRESS: Cell<bool> = const { Cell::new(false) };
}
