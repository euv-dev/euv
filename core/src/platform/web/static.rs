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
    /// Guard ensuring browser `orientationchange`, `resize`, and `visualViewport.resize` listeners are registered once per page.
    pub(crate) static WEB_VIEWPORT_LISTENER_ATTACHED: Cell<bool> = const { Cell::new(false) };
}
