use super::*;

thread_local! {
    /// Reusable no-op rejection callback attached to browser Fullscreen API Promises so denied gestures never emit unhandled rejections.
    pub(crate) static WEB_PROMISE_NOOP_REJECT: Closure<dyn FnMut(JsValue)> =
        Closure::wrap(Box::new(|_: JsValue| {}) as Box<dyn FnMut(JsValue)>);
    /// Thread-local browser sensor state bridging `devicemotion` and `deviceorientation` into `WebPlatform::poll_events`.
    pub(crate) static WEB_DEVICE_MOTION_STATE: RefCell<WebDeviceMotionState> =
        RefCell::new(WebDeviceMotionState {
            listeners_attached: false,
            has_motion_event: false,
            orient_gravity_dev: None,
            last_yaw_rad: 0.0,
            filtered_gravity_dev: None,
            gravity_sign: -1.0,
            has_pending_sample: false,
            pending_sample: DeviceMotionSample::default(),
        });
    /// Reusable contiguous RGBA8 staging buffer for partial dirty-rectangle `CanvasRenderingContext2d::putImageData` blits.
    pub(crate) static WEB_SUBRECT_SCRATCH: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Cached frame geometry, opacity, and visibility snapshot deduplicating DOM style writes for the pooled WebView `<iframe>`.
    pub(crate) static WEB_WEBVIEW_FRAME_CACHE: Cell<Option<WebWebViewFrameCache>> =
        const { Cell::new(None) };
    /// Guard ensuring the live `matchMedia("(prefers-color-scheme: dark)")` `change` listener is registered once per page.
    pub(crate) static WEB_DARK_MEDIA_LISTENER_ATTACHED: Cell<bool> = const { Cell::new(false) };
    /// Guard ensuring browser `orientationchange`, `resize`, and `visualViewport` (`resize`/`scroll`) listeners are registered once per page.
    pub(crate) static WEB_VIEWPORT_LISTENER_ATTACHED: Cell<bool> = const { Cell::new(false) };
    /// Guard ensuring browser `visibilitychange`, `online`, `offline`, and `languagechange` listeners are registered once per page.
    pub(crate) static WEB_SYSTEM_STATE_LISTENERS_ATTACHED: Cell<bool> = const { Cell::new(false) };
    /// Guard ensuring capture-phase Web Audio gesture-unlock listeners (`pointerdown`/`mousedown`/`touchstart`/`keydown`) are registered once per page.
    pub(crate) static WEB_AUDIO_UNLOCK_LISTENERS_ATTACHED: Cell<bool> = const { Cell::new(false) };
    /// Event-updated cache of `document.hidden` avoiding per-frame JS interop in `WebPlatform::poll_events`.
    pub(crate) static WEB_CACHED_HIDDEN: Cell<Option<bool>> = const { Cell::new(None) };
    /// Event-updated cache of `navigator.onLine` avoiding per-frame JS interop in `WebPlatform::poll_events`.
    pub(crate) static WEB_CACHED_ONLINE: Cell<Option<bool>> = const { Cell::new(None) };
    /// Event-updated cache of `matchMedia("(prefers-color-scheme: dark)")` avoiding per-frame `MediaQueryList` allocations.
    pub(crate) static WEB_CACHED_THEME: Cell<Option<ThemeMode>> = const { Cell::new(None) };
    /// Event-updated cache of `navigator.language` avoiding per-frame WASM-JS string allocations.
    pub(crate) static WEB_CACHED_LOCALE: RefCell<Option<String>> = const { RefCell::new(None) };
    /// Viewport-invalidated cache of CSS `env(safe-area-inset-*)` avoiding repeated `getComputedStyle` layout reads.
    pub(crate) static WEB_CACHED_SAFE_AREA: Cell<Option<SafeAreaInsets>> = const { Cell::new(None) };
    /// Dirty flag raised by browser viewport/orientation listeners so `WebPlatform::poll_events` re-syncs safe-area insets with zero steady-state JS calls.
    pub(crate) static WEB_SAFE_AREA_DIRTY: Cell<bool> = const { Cell::new(false) };
    /// Guard ensuring delegated ARIA action listeners (`click`, `focusin`, `keydown`) are attached once to `#euv-a11y-root`.
    pub(crate) static WEB_A11Y_LISTENERS_ATTACHED: Cell<bool> = const { Cell::new(false) };
    /// FIFO queue of assistive-technology actions triggered on `#euv-a11y-root` DOM mirror nodes and drained by `WebPlatform::poll_accessibility_actions`.
    pub(crate) static WEB_A11Y_ACTION_QUEUE: RefCell<Vec<A11yActionRequest>> =
        const { RefCell::new(Vec::new()) };
    /// Persistent mounted `#euv-a11y-root` DOM elements keyed by `NodeId` for incremental focus-preserving updates.
    pub(crate) static WEB_A11Y_NODE_ELEMENTS: RefCell<HashMap<NodeId, Element>> =
        RefCell::new(HashMap::new());
    /// Cached HTML tag category for each mounted ARIA DOM element to detect role-driven tag replacements.
    pub(crate) static WEB_A11Y_NODE_TAGS: RefCell<HashMap<NodeId, A11yDomTag>> =
        RefCell::new(HashMap::new());
    /// Whether `#euv-a11y-root` has completed its initial full DOM synchronization.
    pub(crate) static WEB_A11Y_INITIALIZED: Cell<bool> = const { Cell::new(false) };
    /// Guard ensuring `pointerlockchange` and `pointerlockerror` listeners are attached once to `document`.
    pub(crate) static WEB_POINTER_LOCK_LISTENER_ATTACHED: Cell<bool> = const { Cell::new(false) };
    /// Dirty flag raised whenever `document.pointerLockElement` transitions so `WebPlatform::poll_events` emits `WindowEvent::PointerLockChanged`.
    pub(crate) static WEB_POINTER_LOCK_DIRTY: Cell<bool> = const { Cell::new(false) };
    /// Latest browser pointer-lock state recorded by `pointerlockchange` / `pointerlockerror`.
    pub(crate) static WEB_POINTER_LOCK_ACTIVE: Cell<bool> = const { Cell::new(false) };
}
