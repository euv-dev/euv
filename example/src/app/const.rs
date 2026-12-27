/// Default window title for the native showcase binary.
pub const SHOWCASE_WINDOW_TITLE: &str = "Euv Studio";
/// Default logical window width in pixels.
pub const SHOWCASE_WINDOW_WIDTH: u32 = 1200;
/// Default logical window height in pixels.
pub const SHOWCASE_WINDOW_HEIGHT: u32 = 800;
/// Command-line flag enabling deterministic headless execution.
pub const FLAG_HEADLESS: &str = "--headless";
/// Command-line flag selecting the software rasterizer.
pub const FLAG_SOFTWARE: &str = "--software";
/// Command-line flag selecting the hardware GPU pipeline.
pub const FLAG_HARDWARE: &str = "--hardware";
/// Command-line flag selecting the hybrid compositor pipeline.
pub const FLAG_HYBRID: &str = "--hybrid";
/// Command-line flag keeping the native window open in an interactive event loop.
pub const FLAG_INTERACTIVE: &str = "--interactive";
/// Command-line flag capturing raw RGBA screenshots of all showcase routes into the following directory.
pub const FLAG_CAPTURE_DIR: &str = "--capture-dir";
/// Devtools-only CLI flag printing the live AI Schema v1 runtime & layout snapshot JSON.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub const FLAG_AI_SCHEMA: &str = "--ai-schema";
/// Devtools-only CLI flag executing a single AI Schema v1 JSON request against the headless showcase.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub const FLAG_AI_QUERY: &str = "--ai-query";
/// Devtools-only CLI flag executing a single `euv://automation/...` protocol URI against the headless showcase.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
pub const FLAG_AI_URI: &str = "--ai-uri";
/// Environment variable overriding the devtools automation bridge bind address (defaults to `127.0.0.1:4174`).
pub const ENV_AI_INSPECTOR_ADDR: &str = "EUV_AI_INSPECTOR_ADDR";
/// CoreFoundation run-loop mode active exclusively during macOS modal window live-resize and tracking loops.
#[cfg(target_os = "macos")]
pub const MACOS_EVENT_TRACKING_RUN_LOOP_MODE: &str = "NSEventTrackingRunLoopMode";
/// UTF-8 encoding identifier (`kCFStringEncodingUTF8`) for CoreFoundation string construction on macOS.
#[cfg(target_os = "macos")]
pub const MACOS_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
/// Normalized `GuestHostInit` platform identifier for macOS.
pub(crate) const GUEST_PLATFORM_MACOS: &str = "macos";
/// Normalized `GuestHostInit` platform identifier for Windows.
pub(crate) const GUEST_PLATFORM_WINDOWS: &str = "windows";
/// Normalized `GuestHostInit` platform identifier for Linux.
pub(crate) const GUEST_PLATFORM_LINUX: &str = "linux";
/// Normalized `GuestHostInit` platform identifier for iOS.
pub(crate) const GUEST_PLATFORM_IOS: &str = "ios";
/// Normalized `GuestHostInit` platform identifier for iPadOS.
pub(crate) const GUEST_PLATFORM_IPADOS: &str = "ipados";
/// Normalized `GuestHostInit` platform identifier for Android.
pub(crate) const GUEST_PLATFORM_ANDROID: &str = "android";
/// Normalized `GuestHostInit` platform identifier for HarmonyOS.
pub(crate) const GUEST_PLATFORM_HARMONYOS: &str = "harmonyos";
/// Short normalized `GuestHostInit` platform identifier for OpenHarmony / HarmonyOS.
pub(crate) const GUEST_PLATFORM_OHOS: &str = "ohos";
/// Normalized `GuestHostInit` platform identifier for Web.
pub(crate) const GUEST_PLATFORM_WEB: &str = "web";
/// Short normalized `GuestHostInit` platform identifier for WebAssembly.
pub(crate) const GUEST_PLATFORM_WASM: &str = "wasm";
/// Normalized `GuestHostInit` platform identifier for MiniApp.
pub(crate) const GUEST_PLATFORM_MINIAPP: &str = "miniapp";
/// Normalized `GuestHostInit` platform identifier for QuickApp.
pub(crate) const GUEST_PLATFORM_QUICKAPP: &str = "quickapp";
/// Normalized `GuestHostInit` platform identifier for Wearable.
pub(crate) const GUEST_PLATFORM_WEARABLE: &str = "wearable";
/// Browser `window` property exposing the devtools-only JSON automation protocol entrypoint on Web/WebView.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    target_arch = "wasm32",
    not(feature = "guest-wasm")
))]
pub(crate) const WEB_PROP_EUV_AUTOMATION: &str = "__euv_automation";
/// Browser `window` property exposing the devtools-only `euv://automation/...` URI dispatcher on Web/WebView.
#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    target_arch = "wasm32",
    not(feature = "guest-wasm")
))]
pub(crate) const WEB_PROP_EUV_AUTOMATION_URI: &str = "__euv_automation_uri";
/// DOM KeyboardEvent key name for Enter.
pub(crate) const WEB_KEY_ENTER: &str = "Enter";
/// DOM KeyboardEvent key name for Backspace.
pub(crate) const WEB_KEY_BACKSPACE: &str = "Backspace";
/// DOM KeyboardEvent key name for Delete.
pub(crate) const WEB_KEY_DELETE: &str = "Delete";
/// DOM KeyboardEvent key name for Escape.
pub(crate) const WEB_KEY_ESCAPE: &str = "Escape";
/// DOM KeyboardEvent key name for Tab.
pub(crate) const WEB_KEY_TAB: &str = "Tab";
/// DOM KeyboardEvent key name for Spacebar.
pub(crate) const WEB_KEY_SPACE: &str = " ";
/// DOM KeyboardEvent key name for ArrowLeft.
pub(crate) const WEB_KEY_ARROW_LEFT: &str = "ArrowLeft";
/// DOM KeyboardEvent key name for ArrowRight.
pub(crate) const WEB_KEY_ARROW_RIGHT: &str = "ArrowRight";
/// DOM KeyboardEvent key name for ArrowUp.
pub(crate) const WEB_KEY_ARROW_UP: &str = "ArrowUp";
/// DOM KeyboardEvent key name for ArrowDown.
pub(crate) const WEB_KEY_ARROW_DOWN: &str = "ArrowDown";
/// DOM KeyboardEvent key name for Home.
pub(crate) const WEB_KEY_HOME: &str = "Home";
/// DOM KeyboardEvent key name for End.
pub(crate) const WEB_KEY_END: &str = "End";
/// DOM KeyboardEvent key name for PageUp.
pub(crate) const WEB_KEY_PAGE_UP: &str = "PageUp";
/// DOM KeyboardEvent key name for PageDown.
pub(crate) const WEB_KEY_PAGE_DOWN: &str = "PageDown";
/// DOM physical KeyboardEvent code for `W`.
pub(crate) const WEB_CODE_KEY_W: &str = "KeyW";
/// DOM physical KeyboardEvent code for `A`.
pub(crate) const WEB_CODE_KEY_A: &str = "KeyA";
/// DOM physical KeyboardEvent code for `S`.
pub(crate) const WEB_CODE_KEY_S: &str = "KeyS";
/// DOM physical KeyboardEvent code for `D`.
pub(crate) const WEB_CODE_KEY_D: &str = "KeyD";
/// DOM physical KeyboardEvent code for `E`.
pub(crate) const WEB_CODE_KEY_E: &str = "KeyE";
/// DOM physical KeyboardEvent code for `F`.
pub(crate) const WEB_CODE_KEY_F: &str = "KeyF";
/// DOM physical KeyboardEvent code for `Q`.
pub(crate) const WEB_CODE_KEY_Q: &str = "KeyQ";
/// DOM physical KeyboardEvent code for `R`.
pub(crate) const WEB_CODE_KEY_R: &str = "KeyR";
/// DOM physical KeyboardEvent code for `P`.
pub(crate) const WEB_CODE_KEY_P: &str = "KeyP";
/// DOM physical KeyboardEvent code for `J`.
pub(crate) const WEB_CODE_KEY_J: &str = "KeyJ";
/// DOM physical KeyboardEvent code for `C`.
pub(crate) const WEB_CODE_KEY_C: &str = "KeyC";
/// DOM physical KeyboardEvent code for `V`.
pub(crate) const WEB_CODE_KEY_V: &str = "KeyV";
/// DOM physical KeyboardEvent code for `X`.
pub(crate) const WEB_CODE_KEY_X: &str = "KeyX";
/// DOM physical KeyboardEvent code for `Z`.
pub(crate) const WEB_CODE_KEY_Z: &str = "KeyZ";
/// DOM physical KeyboardEvent code for `K`.
pub(crate) const WEB_CODE_KEY_K: &str = "KeyK";
/// DOM physical KeyboardEvent code for `T`.
pub(crate) const WEB_CODE_KEY_T: &str = "KeyT";
/// DOM physical KeyboardEvent code for `Y`.
pub(crate) const WEB_CODE_KEY_Y: &str = "KeyY";
/// DOM physical KeyboardEvent code for Space.
pub(crate) const WEB_CODE_SPACE: &str = "Space";
/// DOM physical KeyboardEvent code for left Shift modifier.
pub(crate) const WEB_CODE_SHIFT_LEFT: &str = "ShiftLeft";
/// DOM physical KeyboardEvent code for right Shift modifier.
pub(crate) const WEB_CODE_SHIFT_RIGHT: &str = "ShiftRight";
/// DOM physical KeyboardEvent code for left Alt modifier.
pub(crate) const WEB_CODE_ALT_LEFT: &str = "AltLeft";
/// DOM physical KeyboardEvent code for right Alt modifier.
pub(crate) const WEB_CODE_ALT_RIGHT: &str = "AltRight";
/// DOM physical KeyboardEvent code for left Control modifier.
pub(crate) const WEB_CODE_CONTROL_LEFT: &str = "ControlLeft";
/// DOM physical KeyboardEvent code for right Control modifier.
pub(crate) const WEB_CODE_CONTROL_RIGHT: &str = "ControlRight";
/// DOM physical KeyboardEvent code for left Meta modifier.
pub(crate) const WEB_CODE_META_LEFT: &str = "MetaLeft";
/// DOM physical KeyboardEvent code for right Meta modifier.
pub(crate) const WEB_CODE_META_RIGHT: &str = "MetaRight";
/// DOM physical KeyboardEvent code for CapsLock modifier.
pub(crate) const WEB_CODE_CAPS_LOCK: &str = "CapsLock";
/// DOM event name for pointer movement.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_MOVE: &str = "pointermove";
/// DOM event name for pointer press.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_DOWN: &str = "pointerdown";
/// DOM event name for pointer release.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_UP: &str = "pointerup";
/// DOM event name for pointer cancel.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_CANCEL: &str = "pointercancel";
/// DOM event name for pointer lock transitions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POINTER_LOCK_CHANGE: &str = "pointerlockchange";
/// DOM event name for touch start gesture unlock on mobile Safari/WebKit.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_TOUCH_START: &str = "touchstart";
/// DOM event name for touch end gesture unlock on mobile Safari/WebKit.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_TOUCH_END: &str = "touchend";
/// DOM event name for lost pointer capture.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_LOST_POINTER_CAPTURE: &str = "lostpointercapture";
/// DOM event name for window blur.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_BLUR: &str = "blur";
/// DOM event name for mouse/trackpad wheel scroll.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_WHEEL: &str = "wheel";
/// DOM event name for key down.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_KEY_DOWN: &str = "keydown";
/// DOM event name for key up.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_KEY_UP: &str = "keyup";
/// DOM event name for window resize.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_RESIZE: &str = "resize";
/// DOM `PointerEvent.pointerType` value for touch contacts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PTR_TYPE_TOUCH: &str = "touch";
/// DOM `PointerEvent.pointerType` value for pen/stylus contacts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PTR_TYPE_PEN: &str = "pen";
/// DOM CSS selector for the mounted canvas element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_SELECTOR_CANVAS: &str = "canvas";
/// DOM tag name for the hidden browser IME proxy input element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_INPUT_TAG: &str = "input";
/// DOM id attribute for the hidden browser IME proxy input element.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_INPUT_ID: &str = "euv-ime-proxy";
/// DOM attribute name for `id`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_ID: &str = "id";
/// DOM attribute name for `type`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_TYPE: &str = "type";
/// DOM `<input type="text">` attribute value.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_TEXT: &str = "text";
/// DOM attribute name for `autocomplete`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_AUTOCOMPLETE: &str = "autocomplete";
/// DOM attribute value disabling autocomplete/autocorrect/autocapitalize.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_OFF: &str = "off";
/// DOM attribute name for `autocorrect`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_AUTOCORRECT: &str = "autocorrect";
/// DOM attribute name for `autocapitalize`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_AUTOCAPITALIZE: &str = "autocapitalize";
/// DOM attribute name for `spellcheck`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_SPELLCHECK: &str = "spellcheck";
/// DOM attribute value `"false"`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_FALSE: &str = "false";
/// DOM attribute name for `aria-label`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_ARIA_LABEL: &str = "aria-label";
/// Accessible label applied to the hidden IME proxy input.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ARIA_LABEL: &str = "euv text input";
/// DOM attribute name for inline CSS `style`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ATTR_STYLE: &str = "style";
/// Inline CSS keeping the IME proxy input visually hidden without triggering iOS Safari auto-zoom or tap highlights.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_STYLE: &str = "position:fixed;left:0;top:0;width:1px;height:1px;opacity:0;pointer-events:none;border:0;padding:0;margin:0;z-index:-1;font-size:16px;outline:none;-webkit-tap-highlight-color:transparent;";
/// DOM event name for text input changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_INPUT: &str = "input";
/// DOM event name for IME composition start.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_COMPOSITION_START: &str = "compositionstart";
/// DOM event name for IME composition update.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_COMPOSITION_UPDATE: &str = "compositionupdate";
/// DOM event name for IME composition end.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_COMPOSITION_END: &str = "compositionend";
/// DOM JS property name for an input element's string value.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_VALUE: &str = "value";
/// DOM JS property name for `CompositionEvent.data` / `InputEvent.data`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_DATA: &str = "data";
/// DOM JS property name for `InputEvent.isComposing`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_IS_COMPOSING: &str = "isComposing";
/// DOM JS method name invoking element focus with an options object.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_FOCUS: &str = "focus";
/// DOM JS option key preventing viewport scrolling when focusing the hidden IME proxy.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_PREVENT_SCROLL: &str = "preventScroll";
/// DOM JS property name accessing an element's inline style object.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_STYLE: &str = "style";
/// Inline CSS property name setting the IME proxy's left viewport coordinate.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_LEFT: &str = "left";
/// Inline CSS property name setting the IME proxy's top viewport coordinate.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_TOP: &str = "top";
/// Inline CSS property name setting the IME proxy's width.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_WIDTH: &str = "width";
/// Inline CSS property name setting the IME proxy's height.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CSS_PROP_HEIGHT: &str = "height";
/// DOM `KeyboardEvent.key` value emitted by browsers while an IME is processing a keystroke.
pub(crate) const WEB_KEY_PROCESS: &str = "Process";
/// Legacy DOM `KeyboardEvent.keyCode` value (`229`) emitted while an IME is processing a keystroke.
pub(crate) const WEB_KEY_CODE_IME_PROCESS: u32 = 229;
/// Native action subcommand showing the browser soft keyboard / IME proxy.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ACTION_SHOW: &str = "show";
/// Native action subcommand hiding the browser soft keyboard / IME proxy.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IME_ACTION_HIDE: &str = "hide";
/// Native action subcommand requesting browser fullscreen entry.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FS_ACTION_ON: &str = "on";
/// Native action subcommand requesting browser fullscreen exit.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FS_ACTION_OFF: &str = "off";
/// DOM event name for page visibility changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_VISIBILITY_CHANGE: &str = "visibilitychange";
/// DOM event name for window focus gain.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_FOCUS: &str = "focus";
/// DOM event name for page show lifecycle notifications.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_PAGE_SHOW: &str = "pageshow";
/// DOM event name for page hide lifecycle notifications.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_PAGE_HIDE: &str = "pagehide";
/// DOM event name for page unload termination warnings.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_BEFORE_UNLOAD: &str = "beforeunload";
/// DOM event name for network online transitions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_ONLINE: &str = "online";
/// DOM event name for network offline transitions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_OFFLINE: &str = "offline";
/// DOM event name for media-query preference changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_CHANGE: &str = "change";
/// DOM event name for URL fragment hash navigation changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_HASH_CHANGE: &str = "hashchange";
/// DOM event name for browser history back/forward traversal.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_POP_STATE: &str = "popstate";
/// DOM event name for standard fullscreen state transitions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_FULLSCREEN_CHANGE: &str = "fullscreenchange";
/// DOM event name for WebKit-prefixed Safari fullscreen state transitions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE: &str = "webkitfullscreenchange";
/// DOM event name for mobile screen orientation changes.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_ORIENTATION_CHANGE: &str = "orientationchange";
/// DOM event name for clipboard paste delivery.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_PASTE: &str = "paste";
/// DOM event name for clipboard copy delivery of selected canvas text.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_COPY: &str = "copy";
/// DOM event name for clipboard cut delivery of selected canvas input text.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_CUT: &str = "cut";
/// HTML attribute marking `euv-core`'s offscreen copy proxy `<textarea>` so native `copy` events pass through.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ATTR_COPY_PROXY: &str = "data-euv-copy-proxy";
/// Attribute value identifying the offscreen copy proxy `<textarea>`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_COPY_PROXY_FLAG: &str = "1";
/// DOM `DataTransfer.setData` method name for writing plain text on `copy` events.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_SET_DATA: &str = "setData";
/// DOM event name for legacy touch cancellation.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_TOUCH_CANCEL: &str = "touchcancel";
/// DOM `ClipboardEvent.clipboardData` property key.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_CLIPBOARD_DATA: &str = "clipboardData";
/// DOM `DataTransfer.getData` method name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_GET_DATA: &str = "getData";
/// Plain-text MIME type passed to `DataTransfer.getData`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MIME_TEXT_PLAIN: &str = "text/plain";
/// WebKit-prefixed `document.webkitFullscreenElement` property key.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT: &str = "webkitFullscreenElement";
/// DOM `window.screen` property key.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_SCREEN: &str = "screen";
/// DOM `screen.orientation` property key.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_ORIENTATION: &str = "orientation";
/// CSS media query detecting browser dark color scheme preference.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_MEDIA_PREFERS_DARK: &str = "(prefers-color-scheme: dark)";
/// DOM window property exposing the mobile soft-keyboard `VisualViewport`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_VISUAL_VIEWPORT: &str = "visualViewport";
/// DOM `VisualViewport.width` property key.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_WIDTH: &str = "width";
/// DOM `VisualViewport.height` property key.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_HEIGHT: &str = "height";
/// DOM `VisualViewport.scale` property key guarding pinch-zoom from shrinking the layout canvas.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_SCALE: &str = "scale";
/// Minimum supported Web `devicePixelRatio` multiplier (`0.25x`, preserving sub-100% browser zoom cleanly).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_DPR_MIN: f32 = 0.25;
/// Maximum supported Web `devicePixelRatio` multiplier (`16.0x`, covering 4x Retina displays at up to 400% zoom).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_DPR_MAX: f32 = 16.0;
/// Minimum non-zero Web rAF simulation delta in seconds allowing uncapped 120Hz/240Hz/360Hz/480Hz/1000Hz+ displays without artificial floor clamping.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_RAF_MIN_DT_SECS: f32 = 1.0e-5;
/// Maximum Web simulation step in seconds guarding physics stability after tab-suspend resume pauses.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_RAF_MAX_STEP_SECS: f32 = 0.1;
/// Maximum real wall-clock rAF interval in seconds included in truthful browser FPS measurement (excludes multi-second suspend pauses).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_RAF_MAX_MEASURE_DT_SECS: f64 = 1.0;
/// Minimum sampling window duration in seconds before updating reported browser refresh cadence.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_RAF_SAMPLE_WINDOW_SECS: f64 = 0.35;
/// Static settle duration in milliseconds before the WebAssembly navbar FPS pill transitions to `Idle`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_IDLE_SETTLE_MS: f64 = 350.0;
/// Minimum frame sample count required before updating reported browser refresh cadence.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_RAF_MIN_SAMPLE_FRAMES: u32 = 4;
/// Threshold above `1.0` indicating browser pinch-zoom is active on `window.visualViewport`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PINCH_ZOOM_THRESHOLD: f64 = 1.01;
/// `window.open` target opening external URLs in a new tab.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_OPEN_TARGET_BLANK: &str = "_blank";
/// `window.open` security feature string preventing reverse tabnabbing.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_OPEN_FEATURES_SAFE: &str = "noopener,noreferrer";
/// DOM `EventTarget.addEventListener` method name for attaching non-passive listeners.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_ADD_EVENT_LISTENER: &str = "addEventListener";
/// DOM `Event.preventDefault` method name invoked on opaque `JsValue` DOM events.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_PREVENT_DEFAULT: &str = "preventDefault";
/// DOM `Event.target` property name read on opaque `JsValue` DOM events.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_TARGET: &str = "target";
/// DOM `AddEventListenerOptions.passive` option key.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_OPT_PASSIVE: &str = "passive";
/// Minimum logical pixel viewport contraction treated as an active browser soft keyboard.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_KEYBOARD_MIN_DELTA_PX: f32 = 80.0;
/// Maximum number of buffered re-entrant Web DOM events retained before dropping the oldest entry.
pub(crate) const WEB_DEFERRED_EVENT_CAP: usize = 256;
/// Global JS constructor name for `ResizeObserver`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_CTOR_RESIZE_OBSERVER: &str = "ResizeObserver";
/// DOM `ResizeObserver.observe` method name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_METHOD_OBSERVE: &str = "observe";
/// DOM `ResizeObserverEntry.devicePixelContentBoxSize` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_DEVICE_PIXEL_CONTENT_BOX: &str = "devicePixelContentBoxSize";
/// DOM `ResizeObserverSize.inlineSize` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_INLINE_SIZE: &str = "inlineSize";
/// DOM `ResizeObserverSize.blockSize` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_BLOCK_SIZE: &str = "blockSize";
/// DOM `ResizeObserverEntry.contentRect` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_CONTENT_RECT: &str = "contentRect";
/// DOM `ResizeObserverOptions.box` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_BOX: &str = "box";
/// DOM `ResizeObserverOptions.box` value requesting exact integer device-pixel dimensions.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_BOX_DEVICE_PIXEL_CONTENT: &str = "device-pixel-content-box";
/// DOM `Document.fonts` property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_FONTS: &str = "fonts";
/// DOM `FontFaceSet.ready` Promise property name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_PROP_READY: &str = "ready";
/// DOM `webglcontextlost` event name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_GL_CONTEXT_LOST: &str = "webglcontextlost";
/// DOM `webglcontextrestored` event name.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_EVENT_GL_CONTEXT_RESTORED: &str = "webglcontextrestored";
/// Global JS flag set by non-DOM MiniApp/QuickApp/Wearable shells to suppress browser DOM auto-boot.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_GLOBAL_MODE_KEY: &str = "__EUV_HOST_MODE";
/// Minimum logical viewport axis for compact wearable/host canvases in logical dp.
pub(crate) const HOST_MIN_VIEWPORT_DIM: u32 = 120;
/// JSON command kind for writing clipboard text on external JS hosts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_CMD_SET_CLIPBOARD: &str = "setClipboardData";
/// JSON command kind for toggling host IME soft keyboard.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_CMD_SHOW_KEYBOARD: &str = "showKeyboard";
/// JSON command kind for short tactile haptics on external JS hosts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_CMD_VIBRATE_SHORT: &str = "vibrateShort";
/// JSON command kind for opening an external URL on external JS hosts.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_CMD_OPEN_URL: &str = "openUrl";
/// JSON command kind for displaying a lightweight host toast.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_CMD_SHOW_TOAST: &str = "showToast";
/// JSON command kind for toggling fullscreen presentation.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_CMD_SET_FULLSCREEN: &str = "setFullscreen";
/// JSON command kind for popping the host navigation stack.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_CMD_NAVIGATE_BACK: &str = "navigateBack";
/// Network status label for Wi-Fi connectivity.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_NET_WIFI: &str = "wifi";
/// Network status label for cellular connectivity.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_NET_CELLULAR: &str = "cellular";
/// Network status label for offline state.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_NET_NONE: &str = "none";
/// Network status label for offline state alias.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_NET_OFFLINE: &str = "offline";
/// Default external host vendor label when caller omits a vendor string.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const HOST_DEFAULT_VENDOR: &str = "generic";
/// Maximum consecutive Web frame step errors logged before suppressing repetitive console error spam.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FRAME_ERROR_LOG_LIMIT: u32 = 8;
/// Maximum consecutive Web frame step errors before pausing automatic rAF retries until the next wakeup.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FRAME_ERROR_BACKOFF_CAP: u32 = 16;
/// Base exponential backoff delay in milliseconds after a Web frame step error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FRAME_ERROR_BACKOFF_BASE_MS: f64 = 100.0;
/// Maximum exponential backoff delay in milliseconds between Web frame step error retries.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_FRAME_ERROR_BACKOFF_MAX_MS: f64 = 4_000.0;
/// Context label logged when a periodic Web game/render frame step returns an error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_CTX_STEP_FRAME: &str = "web frame step";
/// Context label logged when the initial Web startup frame step returns an error.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) const WEB_ERR_CTX_INIT_FRAME: &str = "web initial frame";
