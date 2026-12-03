use super::*;

/// Optional process-wide native OS capability bridge registered by Android/iOS/Desktop hosts.
pub(crate) static EXTERNAL_NATIVE_ACTION_BRIDGE: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Thread-safe record of the most recently validated external URL passed to `open_external_url`.
pub(crate) static LAST_EXTERNAL_URL: Mutex<Option<String>> = Mutex::new(None);

/// Thread-safe record of the most recently opened embedded WebView sheet `(url, title)` pair.
pub(crate) static LAST_WEBVIEW_SHEET: Mutex<Option<(String, String)>> = Mutex::new(None);

/// Thread-safe cache of the most recently dispatched embedded WebView viewport `(bounds, opacity)` frame.
pub(crate) static LAST_WEBVIEW_FRAME: Mutex<Option<(Rect, f32)>> = Mutex::new(None);
