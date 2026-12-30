use super::*;

#[cfg(target_arch = "wasm32")]
thread_local! {
    pub(crate) static WEB_DOCS_RUNTIME: RefCell<Option<(App, DocsViewerState)>> =
        const { RefCell::new(None) };
    pub(crate) static WEB_DOCS_SYNCING_FROM_HISTORY: Cell<bool> = const { Cell::new(false) };
    pub(crate) static WEB_DOCS_LISTENERS_ATTACHED: Cell<bool> = const { Cell::new(false) };
    /// Owned browser DOM event listener handles retained until replaced or dropped.
    pub(crate) static WEB_DOCS_LISTENERS: RefCell<Vec<WebDocsListener>> =
        const { RefCell::new(Vec::new()) };
    pub(crate) static WEB_DOCS_NEEDS_FRAME: Cell<bool> = const { Cell::new(false) };
    pub(crate) static WEB_DOCS_PENDING_MOVE: Cell<Option<WebDocsPendingMove>> =
        const { Cell::new(None) };
    pub(crate) static WEB_DOCS_PENDING_SCROLL: Cell<Option<(f32, f32, f32, f32)>> =
        const { Cell::new(None) };
    pub(crate) static WEB_DOCS_PENDING_RESIZE: Cell<Option<(u32, u32, f32)>> =
        const { Cell::new(None) };
    /// Accumulated wall-clock seconds across consecutive active browser rAF ticks in the docs viewer.
    pub(crate) static WEB_DOCS_RAF_ACCUM_SECS: Cell<f64> = const { Cell::new(0.0) };
    /// Accumulated active browser rAF frame count in the docs viewer.
    pub(crate) static WEB_DOCS_RAF_ACCUM_FRAMES: Cell<u32> = const { Cell::new(0) };
    /// Monotonic browser timestamp (`performance.now()` ms) of the last non-idle presented frame in the docs viewer.
    pub(crate) static WEB_DOCS_LAST_ACTIVE_PRESENT_MS: Cell<f64> = const { Cell::new(0.0) };
    /// Non-reentrant bounded FIFO queue preserving DOM events that arrive while `WEB_DOCS_RUNTIME` is borrowed.
    pub(crate) static WEB_DOCS_DEFERRED_EVENTS: RefCell<VecDeque<WebDocsDeferredEvent>> =
        const { RefCell::new(VecDeque::new()) };
    /// Latest `"x,y,w,h"` logical caret rectangle reported via `NATIVE_ACTION_IME` for positioning the hidden browser IME proxy.
    pub(crate) static WEB_DOCS_IME_RECT: RefCell<String> = const { RefCell::new(String::new()) };
    /// Active browser `PointerEvent.pointerId` list tracked for complete cancellation on `blur` or `touchcancel`.
    pub(crate) static WEB_DOCS_ACTIVE_POINTERS: RefCell<Vec<u32>> =
        const { RefCell::new(Vec::new()) };
}
