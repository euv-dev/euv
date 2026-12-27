use super::*;

/// Zero-sized namespace exposing native action bridge, clipboard, external URL, and WebView sheet capabilities.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SystemCapabilities;

/// Declarative content payload for iOS Dynamic Island, Live Activities, and cross-platform live status pills.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct LiveActivityContent {
    /// Expanded and Lock Screen primary title.
    pub(crate) title: String,
    /// Expanded and Lock Screen supporting status text.
    pub(crate) subtitle: String,
    /// Dynamic Island compact leading slot text or icon tag.
    #[new(skip)]
    pub(crate) compact_leading: String,
    /// Dynamic Island compact trailing slot metric or countdown text.
    #[new(skip)]
    pub(crate) compact_trailing: String,
    /// Dynamic Island minimal circular badge text.
    #[new(skip)]
    pub(crate) minimal_badge: String,
    /// Optional completion progress in `0..=100`.
    #[new(skip)]
    #[get(skip)]
    pub(crate) progress_percent: Option<u8>,
    /// Accent color RGB hex (`0xRRGGBB`) for tinting the island or progress ring.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) accent_hex: u32,
    /// Optional deep-link URI navigated when the user taps the live activity or status-bar banner.
    #[new(skip)]
    pub(crate) target_route: String,
}

/// Active handle tracking a running Dynamic Island / Live Activity session.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct LiveActivityHandle {
    /// Unique application-scoped activity identifier.
    pub(crate) activity_id: String,
    /// Platform hosting the live activity.
    #[get(type(copy))]
    pub(crate) platform: PlatformKind,
    /// Resolved native presentation surface (`Compact`, `LockScreen`, `FallbackStatusBar`, etc.).
    #[get(type(copy))]
    pub(crate) presentation: IslandPresentationMode,
    /// Current rendered live activity content.
    pub(crate) content: LiveActivityContent,
    /// Whether the live activity is currently active.
    #[get(type(copy))]
    pub(crate) active: bool,
}

/// Cross-platform native system notification payload.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct SystemNotification {
    /// Stable notification identifier for replacement or dismissal.
    pub(crate) id: String,
    /// Notification heading.
    pub(crate) title: String,
    /// Notification message body.
    pub(crate) body: String,
    /// Optional app icon badge count.
    #[new(skip)]
    #[get(skip)]
    pub(crate) badge_count: Option<u32>,
    /// Suppresses alert sound when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) silent: bool,
    /// Optional deep-link URI navigated when the user taps the OS notification.
    #[new(skip)]
    pub(crate) target_route: String,
}

/// Desktop system tray / macOS menu bar icon configuration.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct SystemTrayConfig {
    /// Hover tooltip text.
    pub(crate) tooltip: String,
    /// Optional inline title shown in macOS menu bar or Linux tray.
    #[new(skip)]
    pub(crate) title: String,
    /// Ordered context menu action labels.
    #[new(skip)]
    pub(crate) menu_items: Vec<String>,
}

/// Cross-platform native OS share sheet payload (`UIActivityViewController`, `NSSharingServicePicker`, Android `Intent`, Web Share).
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct SharePayload {
    /// Share dialog title.
    pub(crate) title: String,
    /// Body text to share.
    pub(crate) text: String,
    /// Optional URL to attach.
    #[new(skip)]
    pub(crate) url: String,
}

/// File extension filter entry passed to native OS open/save file pickers.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct FileDialogFilter {
    /// Human-readable filter label (for example `"Images"` or `"Rust Source"`).
    pub(crate) label: String,
    /// Lowercase file extensions without leading dots (for example `["png", "webp"]`).
    pub(crate) extensions: Vec<String>,
}

/// Cross-platform native OS file or directory picker request descriptor.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct FileDialogOptions {
    /// Picker operation mode (`OpenFile`, `OpenFiles`, `OpenDirectory`, `SaveFile`).
    #[get(type(copy))]
    pub(crate) mode: FileDialogMode,
    /// Dialog window title or prompt heading.
    pub(crate) title: String,
    /// Optional initial directory path.
    #[new(skip)]
    pub(crate) default_dir: String,
    /// Optional suggested filename for `SaveFile` dialogs.
    #[new(skip)]
    pub(crate) default_name: String,
    /// Ordered extension filter list.
    #[new(skip)]
    pub(crate) filters: Vec<FileDialogFilter>,
}

/// Structured outcome returned by a native OS file picker bridge.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct FileDialogResult {
    /// Selected local file/directory paths or platform document URIs (empty when cancelled).
    pub(crate) paths: Vec<String>,
    /// `true` when the user dismissed or cancelled the dialog.
    #[get(type(copy))]
    pub(crate) cancelled: bool,
    /// Canonical native API descriptor invoked for this platform.
    pub(crate) native_api: String,
}

/// Unified per-app hub coordinating permissions, protocols, Dynamic Island / Live Activities, haptics, tray, and A11y announcements.
#[derive(Clone, Data, Debug, Default, New)]
pub struct PlatformServiceHub {
    /// Active platform kind.
    #[get(type(copy))]
    pub(crate) platform: PlatformKind,
    /// Unified system permission manager.
    #[new(skip)]
    pub(crate) permissions: PermissionManager,
    /// Custom URL protocol & deep link registry.
    #[new(skip)]
    pub(crate) protocols: ProtocolRegistry,
    /// Running and ended Dynamic Island / Live Activities.
    #[new(skip)]
    pub(crate) live_activities: Vec<LiveActivityHandle>,
    /// Dispatched system notifications.
    #[new(skip)]
    pub(crate) notifications: Vec<SystemNotification>,
    /// Queued screen reader live announcements.
    #[new(skip)]
    pub(crate) announcements: Vec<A11yAnnouncement>,
    /// Active desktop system tray configuration, if installed.
    #[new(skip)]
    #[get(skip)]
    pub(crate) tray: Option<SystemTrayConfig>,
    /// Total haptic pulses emitted.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) haptic_count: u64,
}

/// Lifecycle and dispatch-deduplication state for the hosted native bottom-sheet WebView.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub(crate) struct WebViewNativeLifecycle {
    /// Target `(url, title)` staged by deferred open and awaiting slide-up settle.
    #[get(skip)]
    pub(crate) pending_open: Option<(String, String)>,
    /// Most recently opened native `(url, title)` target currently attached on the host.
    #[get(skip)]
    pub(crate) attached_target: Option<(String, String)>,
    /// Last `(bounds, opacity)` frame dispatched to the native host WebView.
    #[get(skip)]
    pub(crate) last_native_frame: Option<(Rect, f32)>,
    /// Whether the native OS WebView is currently attached for the active sheet session.
    #[get(type(copy))]
    pub(crate) native_attached: bool,
    /// Total native open/navigate dispatches emitted since the last history clear.
    #[get(type(copy))]
    pub(crate) native_open_count: u64,
    /// Total native frame synchronization dispatches emitted since the last history clear.
    #[get(type(copy))]
    pub(crate) native_frame_count: u64,
    /// Total native close dispatches emitted since the last history clear.
    #[get(type(copy))]
    pub(crate) native_close_count: u64,
}

/// Clang/Apple Objective-C block literal ABI header for invoking `UNUserNotificationCenterDelegate` completion blocks.
#[cfg(target_os = "macos")]
#[repr(C)]
pub(crate) struct MacOsObjCBlockLiteral {
    /// Objective-C block class pointer (`_NSConcreteStackBlock` / `_NSConcreteMallocBlock`).
    pub(crate) _isa: *mut c_void,
    /// Block ABI flags bitfield.
    pub(crate) _flags: i32,
    /// Reserved block ABI word.
    pub(crate) _reserved: i32,
    /// Function pointer invoked with `(block_ptr, ...)` to execute the completion handler.
    pub(crate) invoke: *const c_void,
    /// Block ABI descriptor pointer.
    pub(crate) _descriptor: *const c_void,
}
