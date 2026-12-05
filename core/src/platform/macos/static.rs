use super::*;

/// Monotonic hardware VSync tick counter incremented by macOS `CVDisplayLink` callbacks.
pub(crate) static MACOS_CV_DISPLAY_LINK_TICKS: AtomicU64 = AtomicU64::new(0);

/// Latest measured macOS `CVDisplayLink` display refresh rate stored as `f32::to_bits() as u64`.
pub(crate) static MACOS_CV_DISPLAY_LINK_HZ_BITS: AtomicU64 = AtomicU64::new(0);

/// Raw `NSView*` content view pointer of the primary macOS host window for embedded `WKWebView` overlays.
pub(crate) static MACOS_PRIMARY_CONTENT_VIEW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

/// Retained `WKWebView*` instance pooled inside `MACOS_PRIMARY_CONTENT_VIEW` across sheet open/close cycles.
pub(crate) static MACOS_ACTIVE_WEBVIEW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

/// Raw `NSView*` superview pointer currently hosting `MACOS_ACTIVE_WEBVIEW` to guard against cross-window reuse.
pub(crate) static MACOS_WEBVIEW_HOST_VIEW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

/// Cached frame geometry, host height, opacity, and visibility snapshot for `MACOS_ACTIVE_WEBVIEW`.
pub(crate) static MACOS_WEBVIEW_FRAME_CACHE: Mutex<Option<MacOsWebViewFrameCache>> =
    Mutex::new(None);

/// Synchronized `CVDisplayLink` -> `CFRunLoopSource` wake bridge shared between CoreVideo and the main thread.
pub(crate) static MACOS_VSYNC_BRIDGE: Mutex<MacOsVsyncBridge> = Mutex::new(MacOsVsyncBridge {
    source_addr: 0,
    run_loop_addr: 0,
    active: false,
});
