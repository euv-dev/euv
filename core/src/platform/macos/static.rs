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
pub(crate) static MACOS_WEBVIEW_FRAME_CACHE: RwLock<Option<MacOsWebViewFrameCache>> =
    RwLock::const_new(None);

/// Process-wide cached Objective-C `Class` pointer for the dynamically registered `EuvWindowDelegate`.
pub(crate) static MACOS_WINDOW_DELEGATE_CLASS: OnceLock<usize> = OnceLock::new();

/// Process-wide cached Objective-C `Class` pointer for the dynamically registered `EuvNativeWindow` (`NSWindow` subclass).
pub(crate) static MACOS_NATIVE_WINDOW_CLASS: OnceLock<usize> = OnceLock::new();

/// Cached Objective-C `Class` pointer for the registered `EuvImeView` (`NSView` + `NSTextInputClient`) subclass.
pub(crate) static MACOS_IME_VIEW_CLASS: OnceLock<usize> = OnceLock::new();

/// Synchronized macOS `NSTextInputClient` composition state and pending IME event queue.
pub(crate) static MACOS_IME_STATE: RwLock<MacOsImeState> = RwLock::const_new(MacOsImeState {
    active: false,
    active_window_ptr: 0,
    active_view_ptr: 0,
    cursor_rect: Rect {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 18.0,
    },
    marked_text: String::new(),
    context_text: String::new(),
    selected_utf16_loc: 0,
    selected_utf16_len: 0,
    pending_delete_before: 0,
    pending_events: Vec::new(),
    consumed_keydown: false,
});

/// Retained `NSString*` cache for `NSDefaultRunLoopMode` avoiding per-tick Cocoa allocations.
pub(crate) static MACOS_DEFAULT_RUNLOOP_MODE_NS: OnceLock<usize> = OnceLock::new();

/// Retained `NSString*` cache for `kCAGravityTopLeft` avoiding per-present Cocoa allocations.
pub(crate) static MACOS_CA_GRAVITY_TOP_LEFT_NS: OnceLock<usize> = OnceLock::new();

/// Guard ensuring the CoreFoundation `AppleInterfaceThemeChangedNotification` distributed observer is installed once.
pub(crate) static MACOS_THEME_OBSERVER_INSTALLED: AtomicBool = AtomicBool::new(false);

/// Encoded active [`CursorIcon`] code re-applied from `-[EuvImeView cursorUpdate:]` so AppKit does not revert custom cursors.
pub(crate) static MACOS_ACTIVE_CURSOR_CODE: AtomicU8 = AtomicU8::new(0);

/// Raw `NSWindow*` pointers queued by `windowShouldClose:` / `windowWillClose:` for orderly close dispatch on the next poll tick.
pub(crate) static MACOS_PENDING_CLOSE_WINDOWS: RwLock<Vec<usize>> = RwLock::const_new(Vec::new());

/// Flag raised by the macOS distributed notification callback when OS light/dark appearance changes.
pub(crate) static MACOS_SYSTEM_THEME_DIRTY: AtomicBool = AtomicBool::new(false);

/// Queued `(ns_window_addr, FileDropEvent)` pairs emitted by `EuvImeView` `NSDraggingDestination` callbacks.
pub(crate) static MACOS_PENDING_FILE_DROPS: RwLock<Vec<(usize, FileDropEvent)>> =
    RwLock::const_new(Vec::new());
