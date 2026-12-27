use super::*;

/// Optional process-wide native OS capability bridge registered by Android/iOS/Desktop hosts.
pub(crate) static EXTERNAL_NATIVE_ACTION_BRIDGE: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Thread-safe record of the most recently validated external URL passed to `open_external_url`.
pub(crate) static LAST_EXTERNAL_URL: RwLock<Option<String>> = RwLock::const_new(None);

/// Thread-safe record of the most recently emitted progress notification payload.
pub(crate) static LAST_PROGRESS_NOTIFICATION: RwLock<Option<ProgressNotificationRecord>> =
    RwLock::const_new(None);

/// Thread-safe record of the most recently requested local installer package path.
pub(crate) static LAST_INSTALL_PACKAGE_PATH: RwLock<Option<String>> = RwLock::const_new(None);

/// Optional process-wide host bridge callback returning live OS clipboard text.
pub(crate) static EXTERNAL_CLIPBOARD_READ_BRIDGE: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Optional process-wide host bridge callback returning the live OS light/dark theme mode.
pub(crate) static EXTERNAL_THEME_QUERY_BRIDGE: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Optional process-wide host bridge callback presenting native OS file/directory pickers.
pub(crate) static EXTERNAL_FILE_DIALOG_BRIDGE: AtomicPtr<()> = AtomicPtr::new(null_mut());

/// Process-local fallback clipboard buffer synchronized on every `write_system_clipboard` call.
pub(crate) static NATIVE_CLIPBOARD_CACHE: RwLock<Option<String>> = RwLock::const_new(None);

/// Thread-safe FIFO queue of sanitized deep-link routes emitted by desktop OS notification clicks.
pub(crate) static PENDING_NOTIFICATION_ROUTES: RwLock<VecDeque<String>> =
    RwLock::const_new(VecDeque::new());

/// Lock-free fast-path flag indicating whether `PENDING_NOTIFICATION_ROUTES` holds queued notification clicks.
pub(crate) static PENDING_NOTIFICATION_ROUTES_NONEMPTY: AtomicBool = AtomicBool::new(false);

/// Process-wide singleton `EuvUserNotificationDelegate` Objective-C object address (`0` until installed).
#[cfg(target_os = "macos")]
pub(crate) static MACOS_UN_DELEGATE_INSTANCE: OnceLock<usize> = OnceLock::new();

/// Process-wide guard ensuring `UNUserNotificationCenter` authorization is requested once.
#[cfg(target_os = "macos")]
pub(crate) static MACOS_UN_AUTH_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Process-wide handle returned by `dlopen` for `UserNotifications.framework` (`0` when unavailable).
#[cfg(target_os = "macos")]
pub(crate) static MACOS_UN_FRAMEWORK_HANDLE: OnceLock<usize> = OnceLock::new();

/// Process-wide map from active freedesktop notification numeric IDs to sanitized click-to-jump target routes.
#[cfg(target_os = "linux")]
pub(crate) static LINUX_NOTIFICATION_ROUTES: OnceLock<RwLock<HashMap<u32, String>>> =
    OnceLock::new();

/// Process-wide map from logical notification identifiers to their latest freedesktop `replaces_id` value.
#[cfg(target_os = "linux")]
pub(crate) static LINUX_NOTIFICATION_REPLACE_IDS: OnceLock<RwLock<HashMap<String, u32>>> =
    OnceLock::new();

/// Guard ensuring only one background `gdbus monitor` listener thread runs concurrently per process.
#[cfg(target_os = "linux")]
pub(crate) static LINUX_GDBUS_MONITOR_STARTED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// UI-thread record of the most recently requested embedded WebView sheet `(url, title)` pair.
    pub(crate) static LAST_WEBVIEW_SHEET: RefCell<Option<(String, String)>> =
        const { RefCell::new(None) };
    /// UI-thread cache of the most recently observed embedded WebView viewport `(bounds, opacity)` frame.
    pub(crate) static LAST_WEBVIEW_FRAME: RefCell<Option<(Rect, f32)>> =
        const { RefCell::new(None) };
    /// Pending asynchronous `guest-wasm` clipboard read callbacks keyed by host `request_id`.
    pub(crate) static PENDING_GUEST_CLIPBOARD_CALLBACKS: RefCell<Vec<(u64, ClipboardReadCallback)>> =
        const { RefCell::new(Vec::new()) };
    /// UI-thread native WebView attach lifecycle and dispatch-deduplication state decoupled from Frame 0 sheet mount.
    pub(crate) static WEBVIEW_NATIVE_STATE: RefCell<WebViewNativeLifecycle> =
        const {
            RefCell::new(WebViewNativeLifecycle {
                pending_open: None,
                attached_target: None,
                last_native_frame: None,
                native_attached: false,
                native_open_count: 0,
                native_frame_count: 0,
                native_close_count: 0,
            })
        };
}
