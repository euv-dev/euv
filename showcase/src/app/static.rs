use super::*;

thread_local! {
    /// Persistent live WebAssembly showcase `(App, ShowcaseState)` receiving interactive DOM canvas events.
    pub(crate) static WEB_SHOWCASE_RUNTIME: RefCell<Option<(App, ShowcaseState)>> = const { RefCell::new(None) };
    /// Coalesced dirty flag set by high-frequency DOM input listeners and flushed once per `requestAnimationFrame`.
    pub(crate) static WEB_NEEDS_FRAME: Cell<bool> = const { Cell::new(true) };
    /// Hidden DOM `<input>` element bridging browser soft keyboards and CJK/IME composition.
    pub(crate) static WEB_IME_ELEMENT: RefCell<Option<HtmlElement>> = const { RefCell::new(None) };
    /// Tracks whether a browser IME composition session is currently in progress.
    pub(crate) static WEB_IME_COMPOSING: Cell<bool> = const { Cell::new(false) };
    /// Tracks whether the hidden browser IME proxy input is currently focused.
    pub(crate) static WEB_IME_ACTIVE: Cell<bool> = const { Cell::new(false) };
    /// Retained browser `requestAnimationFrame` callback cancelled on background and restarted on foreground.
    pub(crate) static WEB_RAF_CALLBACK: WebRafCallback = const { RefCell::new(None) };
    /// Active browser `requestAnimationFrame` handle (`None` while idle or background-frozen so 0 frames fire).
    pub(crate) static WEB_RAF_ID: Cell<Option<i32>> = const { Cell::new(None) };
    /// Retained one-shot browser `setTimeout` callback transitioning the FPS pill to `Idle` once the scene settles.
    pub(crate) static WEB_IDLE_SETTLE_CALLBACK: RefCell<Option<Closure<dyn FnMut()>>> = const { RefCell::new(None) };
    /// Active one-shot browser `setTimeout` handle (`None` once settled or while actively animating).
    pub(crate) static WEB_IDLE_SETTLE_TIMER_ID: Cell<Option<i32>> = const { Cell::new(None) };
    /// Browser `performance.now()` timestamp in milliseconds of the most recent active (non-idle-badge) frame presentation.
    pub(crate) static WEB_LAST_ACTIVE_PRESENT_MS: Cell<f64> = const { Cell::new(0.0) };
    /// Last browser rAF timestamp in milliseconds (`0.0` on boot or foreground resume to prevent dt spikes).
    pub(crate) static WEB_RAF_LAST_TS: Cell<f64> = const { Cell::new(0.0) };
    /// Accumulated seconds for host display refresh-rate detection in the browser rAF loop.
    pub(crate) static WEB_RAF_ACCUM_SECS: Cell<f64> = const { Cell::new(0.0) };
    /// Accumulated frame counter for host display refresh-rate detection in the browser rAF loop.
    pub(crate) static WEB_RAF_ACCUM_FRAMES: Cell<u32> = const { Cell::new(0) };
    /// Most recently measured live browser display cadence in Hertz (used for smooth wake-from-idle `dt` on high-Hz/ProMotion displays).
    pub(crate) static WEB_RAF_MEASURED_HZ: Cell<f32> = const { Cell::new(60.0) };
    /// Set once initial browser display refresh rate has been measured so idle pages can park rAF completely.
    pub(crate) static WEB_RAF_CALIBRATED: Cell<bool> = const { Cell::new(false) };
    /// Cached canvas geometry `(left, top, css_w, css_h, dpr)` maintained by `ResizeObserver` and DPR listeners to avoid per-rAF layout reflows.
    pub(crate) static WEB_CACHED_VIEWPORT: Cell<(f64, f64, f64, f64, f32)> = const { Cell::new((0.0, 0.0, 1200.0, 800.0, 1.0)) };
    /// Exact integer physical canvas size `(phys_w, phys_h)` reported by `ResizeObserver` `devicePixelContentBoxSize` (`(0, 0)` when unavailable).
    pub(crate) static WEB_OBSERVED_PHYS_SIZE: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
    /// Dirty flag raised by `ResizeObserver`, `resize`, or DPR listeners when `WEB_CACHED_VIEWPORT` must be applied to `App`.
    pub(crate) static WEB_VIEWPORT_DIRTY: Cell<bool> = const { Cell::new(false) };
    /// Coalesced flag set by DOM resize/visualViewport/ResizeObserver/DPR events and drained once per rAF.
    pub(crate) static WEB_PENDING_RESIZE: Cell<bool> = const { Cell::new(false) };
    /// Set once `ResizeObserver` supplies exact CSS `contentRect` dimensions so resize ticks avoid `getBoundingClientRect`.
    pub(crate) static WEB_OBSERVER_HAS_RECT: Cell<bool> = const { Cell::new(false) };
    /// Single rAF-drained pending pointer-move slot coalescing 120–1000Hz raw DOM pointer streams.
    pub(crate) static WEB_PENDING_POINTER_MOVE: Cell<Option<PointerEvent>> = const { Cell::new(None) };
    /// Single rAF-drained accumulated wheel scroll slot `(pos_x, pos_y, sum_dx, sum_dy)`.
    pub(crate) static WEB_PENDING_SCROLL: Cell<Option<(f32, f32, f32, f32)>> = const { Cell::new(None) };
    /// Last adaptive telemetry key synced into `ShowcaseState` so unchanged frames allocate zero strings.
    pub(crate) static WEB_ADAPTIVE_SYNC_KEY: Cell<Option<ShowcaseAdaptiveSyncKey>> = const { Cell::new(None) };
    /// Reusable scratch vector checking active game viewports per rAF with zero heap allocations.
    pub(crate) static WEB_GAME_BOUNDS_SCRATCH: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
    /// Lock-free mirror of `App::should_pump_frames()` readable without borrowing `WEB_SHOWCASE_RUNTIME` during re-entrant wakeups.
    pub(crate) static WEB_SHOULD_PUMP: Cell<bool> = const { Cell::new(true) };
    /// Re-entrancy guard suppressing outbound `location.set_hash` writes while syncing route state from browser `popstate`/`hashchange`.
    pub(crate) static WEB_SYNCING_FROM_HISTORY: Cell<bool> = const { Cell::new(false) };
    /// Dual-canvas independent presentation coordinator tracking active/standby `<canvas>` handoffs and `SubmissionProxy` rAF telemetry.
    pub(crate) static WEB_DUAL_CANVAS_COORDINATOR: RefCell<ShowcaseWebDualCanvasCoordinator> = RefCell::new(ShowcaseWebDualCanvasCoordinator::default());
    /// DOM event timestamp in milliseconds of the latest touch contact used to ignore synthetic post-touch mouse hover events.
    pub(crate) static WEB_LAST_TOUCH_TS_MS: Cell<f64> = const { Cell::new(-10_000.0) };
    /// Persistent zero-DOM canvas host runtime for Mini-Program, QuickApp, and WASM Wearable shells.
    pub(crate) static HOST_CANVAS_RUNTIME: RefCell<Option<HostCanvasRuntime>> = const { RefCell::new(None) };
    /// Outbound JSON host command queue drained by Mini-Program, QuickApp, and WASM Wearable JS bridges.
    pub(crate) static HOST_OUTBOUND_COMMANDS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// Bounded non-reentrant FIFO queue preserving DOM events fired while `WEB_SHOWCASE_RUNTIME` is borrowed.
    pub(crate) static WEB_DEFERRED_EVENTS: RefCell<WebDeferredEventQueue> = RefCell::new(WebDeferredEventQueue::default());
    /// Retained browser `ResizeObserver` object watching the showcase canvas without `new Function` / `eval`.
    pub(crate) static WEB_RESIZE_OBSERVER: RefCell<Option<JsValue>> = const { RefCell::new(None) };
    /// Retained active DPR `MediaQueryList` + change listener replaced atomically on DPR transitions.
    pub(crate) static WEB_DPR_WATCHER: WebDprWatcher = const { RefCell::new(None) };
    /// Reusable no-op Promise rejection handler preventing unhandled rejection logs under strict CSP.
    pub(crate) static WEB_NOOP_PROMISE_CATCH: Closure<dyn FnMut(JsValue)> = Closure::wrap(Box::new(|_: JsValue| {}) as Box<dyn FnMut(JsValue)>);
    /// Last `(swap_generation, GuestUpdaterSyncState)` pushed from the Web/Host runtime into an active hot-swapped guest WASM app.
    pub(crate) static WEB_LAST_GUEST_UPDATER_SYNC: RefCell<Option<(u64, GuestUpdaterSyncState)>> = const { RefCell::new(None) };
    /// Count of consecutive Web frame step failures used for bounded console logging and retry backoff.
    pub(crate) static WEB_CONSECUTIVE_FRAME_ERRORS: Cell<u32> = const { Cell::new(0) };
    /// Earliest monotonic browser timestamp in milliseconds permitted for the next Web frame retry after an error.
    pub(crate) static WEB_FRAME_ERROR_NEXT_RETRY_MS: Cell<f64> = const { Cell::new(0.0) };
}
