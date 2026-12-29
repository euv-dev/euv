use super::*;

pub(crate) const WINDOW_TITLE: &str = "Window, Viewport & Hardware";
pub(crate) const WINDOW_SUBTITLE: &str = "Live viewport, DPR, SafeArea insets, clipboard, cached hardware probe, card-scoped FPS pacing, and OS services.";
pub(crate) const WINDOW_VIEWPORT_CARD_TITLE: &str = "Viewport, SafeArea & Clipboard";
pub(crate) const WINDOW_VIEWPORT_CARD_SUB: &str = "Live logical bounds, DPR scale, SafeArea insets, immersive fullscreen, and system clipboard bridge.";
pub(crate) const WINDOW_HARDWARE_CARD_TITLE: &str = "Cached Hardware & Display Probe";
pub(crate) const WINDOW_HARDWARE_CARD_SUB: &str =
    "System font backend, GPU adapter shader probe, and WindowConfig setup.";
pub(crate) const WINDOW_CARD_TITLE: &str = "OS Services & Native Capabilities";
pub(crate) const WINDOW_CARD_SUB: &str =
    "Interactive Dynamic Island, euv:// protocol registration, permissions, A11y, and haptics.";
pub(crate) const SWITCH_FULLSCREEN: &str = "Request Fullscreen Mode";
pub(crate) const CODE_WINDOW_SNIPPET: &str = "let mut w: WindowConfig = WindowConfig::default();\nw.set_title(\"euv\".into()).set_size(1280, 800);\nw.set_render(RenderConfig::default());";
pub(crate) const FPS_DEMO_CARD_TITLE: &str = "Frame Rate Pacing Preview (Card-Scoped)";
pub(crate) const FPS_DEMO_CARD_SUB: &str = "Component-scoped pacing preview up to 360Hz+; Global App remains uncapped at native display refresh rate.";
pub(crate) const FPS_OPT_NATIVE: &str = "Native Auto";
pub(crate) const FPS_OPT_30: &str = "30 FPS";
pub(crate) const FPS_OPT_60: &str = "60 FPS";
pub(crate) const FPS_OPT_120: &str = "120 FPS";
pub(crate) const FPS_OPT_144: &str = "144 FPS";
pub(crate) const FPS_OPT_240: &str = "240 FPS";
pub(crate) const FPS_OPT_360: &str = "360 FPS";
pub(crate) const WINDOW_A11Y_TELEMETRY: &str = "Platform Telemetry";
pub(crate) const WINDOW_READY_FEEDBACK: &str =
    "Ready — tap any OS capability below to trigger native platform feedback";
pub(crate) const WINDOW_CLIPBOARD_DEFAULT: &str = "euv://showcase/window?native=1";
pub(crate) const WINDOW_CLIPBOARD_PLACEHOLDER: &str = "Text to copy to system clipboard...";
pub(crate) const WINDOW_BTN_COPY_CLIPBOARD: &str = "Copy to Clipboard";
pub(crate) const WINDOW_CLIPBOARD_READY: &str = "Clipboard idle — click Copy to test bridge";
pub(crate) const WINDOW_CLIPBOARD_COPIED: &str = "Native OS bridge accepted";
pub(crate) const WINDOW_CLIPBOARD_SIMULATED: &str = "Headless/sandbox buffer verified";
pub(crate) const WINDOW_BTN_TOGGLE_ISLAND: &str = "Toggle Dynamic Island";
pub(crate) const WINDOW_BTN_REGISTER_PROTO: &str = "Register euv:// Protocol";
pub(crate) const WINDOW_BTN_REQUEST_CAMERA: &str = "Request Camera Permission";
pub(crate) const WINDOW_BTN_A11Y_HAPTIC: &str = "Announce A11y + Haptic";
pub(crate) const WINDOW_ISLAND_TITLE: &str = "Euv Live Activity";
pub(crate) const WINDOW_ISLAND_ID: &str = "euv-showcase-island";
pub(crate) const WINDOW_ISLAND_STOP_CMD: &str = "stop";
pub(crate) const WINDOW_ISLAND_STOP_MSG: &str = "Dynamic Island paused";
pub(crate) const WINDOW_ISLAND_ENDED: &str = "Dynamic Island session ended";
pub(crate) const WINDOW_PROTO_APP_NAME: &str = "euv Native Showcase";
pub(crate) const WINDOW_PROTO_TAG_BRIDGED: &str = "OS Bridged";
pub(crate) const WINDOW_PROTO_TAG_VERIFIED: &str = "Verified";
pub(crate) const WINDOW_CAMERA_REASON: &str = "Native camera preview";
pub(crate) const WINDOW_A11Y_PULSE_MSG: &str = "euv native accessibility pulse";
pub(crate) const WINDOW_ISLAND_CARD_TITLE: &str = "Cross-Platform Dynamic Island & Notifications";
pub(crate) const WINDOW_ISLAND_CARD_SUB: &str =
    "Test Live Activities across all target platforms and dispatch native OS notifications.";
pub(crate) const WINDOW_PLAT_IOS: &str = "iOS";
pub(crate) const WINDOW_PLAT_IPADOS: &str = "iPadOS";
pub(crate) const WINDOW_PLAT_WINDOWS: &str = "Windows";
pub(crate) const WINDOW_PLAT_LINUX: &str = "Linux";
pub(crate) const WINDOW_PLAT_WEB: &str = "Web";
pub(crate) const WINDOW_MODE_COMPACT: &str = "Compact";
pub(crate) const WINDOW_MODE_MINIMAL: &str = "Minimal";
pub(crate) const WINDOW_MODE_EXPANDED: &str = "Expanded";
pub(crate) const WINDOW_MODE_LOCKSCREEN: &str = "LockScreen";
pub(crate) const WINDOW_MODE_FALLBACK: &str = "FallbackNotif";
pub(crate) const WINDOW_MODE_STATUSBAR: &str = "StatusBar";
pub(crate) const WINDOW_ISLAND_STATE_LIVE: &str = "LIVE";
pub(crate) const WINDOW_ISLAND_STATE_IDLE: &str = "IDLE";
pub(crate) const WINDOW_BTN_ALERT_NOTIF: &str = "Trigger Alert Notification";
pub(crate) const WINDOW_BTN_SILENT_NOTIF: &str = "Trigger Silent + Badge(3)";
pub(crate) const WINDOW_BTN_CLEAR_NOTIFS: &str = "Clear Notifications";
pub(crate) const WINDOW_NOTIF_ALERT_ID: &str = "euv-alert";
pub(crate) const WINDOW_NOTIF_ALERT_BODY: &str = "High-priority native OS alert dispatched cleanly";
pub(crate) const WINDOW_NOTIF_SYNC_ID: &str = "euv-sync";
pub(crate) const WINDOW_NOTIF_SYNC_BODY: &str = "Background OTA sync completed silently";
pub(crate) const WINDOW_PERMS_CARD_TITLE: &str = "Complete 14-Category OS Permissions Matrix";
pub(crate) const WINDOW_PERMS_CARD_SUB: &str =
    "Inspect per-platform native entitlement keys and test Grant / Deny flows.";
pub(crate) const WINDOW_BTN_PERM_REQUEST: &str = "Request";
pub(crate) const WINDOW_BTN_PERM_DENY: &str = "Deny";
pub(crate) const WINDOW_PERM_INFO_PENDING: &str =
    "Not requested yet — click Request to inspect acquired capability info.";
pub(crate) const WINDOW_ALL_PLATFORMS: [PlatformKind; 7] = [
    PlatformKind::Ios,
    PlatformKind::IpadOs,
    PlatformKind::Android,
    PlatformKind::MacOs,
    PlatformKind::Windows,
    PlatformKind::Linux,
    PlatformKind::Web,
];
pub(crate) const WINDOW_ALL_ISLAND_MODES: [IslandPresentationMode; 6] = [
    IslandPresentationMode::Compact,
    IslandPresentationMode::Minimal,
    IslandPresentationMode::Expanded,
    IslandPresentationMode::LockScreen,
    IslandPresentationMode::FallbackNotification,
    IslandPresentationMode::FallbackStatusBar,
];
pub(crate) const WINDOW_ALL_PERMS: [SystemPermission; 14] = [
    SystemPermission::Camera,
    SystemPermission::Microphone,
    SystemPermission::LocationWhenInUse,
    SystemPermission::LocationAlways,
    SystemPermission::Notifications,
    SystemPermission::Photos,
    SystemPermission::Contacts,
    SystemPermission::Calendar,
    SystemPermission::Bluetooth,
    SystemPermission::Biometrics,
    SystemPermission::FileStorage,
    SystemPermission::ClipboardRead,
    SystemPermission::MotionSensors,
    SystemPermission::LocalNetwork,
];
