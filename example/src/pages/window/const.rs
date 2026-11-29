pub(crate) const WINDOW_TITLE: &str = "Window & Platform Inspector";
pub(crate) const WINDOW_SUBTITLE: &str =
    "Unified window configuration, DPI scale, and safe area insets.";
pub(crate) const WINDOW_CARD_TITLE: &str = "Runtime Platform Telemetry";
pub(crate) const WINDOW_CARD_SUB: &str =
    "Identical API surface across desktop, tablet, mobile, and browser.";
pub(crate) const SWITCH_FULLSCREEN: &str = "Request Fullscreen Mode";
pub(crate) const SYS_EVENTS_CARD_TITLE: &str = "System Events & Lifecycle Monitor";
pub(crate) const SYS_EVENTS_CARD_SUB: &str = "Live normalized AppState, OS theme, network, keyboard, safe area, and Appear/Disappear hooks across all 7 targets.";
pub(crate) const CODE_WINDOW_SNIPPET: &str = "let mut w: WindowConfig = WindowConfig::default();\nw.set_title(\"euv\".into()).set_size(1280, 800);\nw.set_render(RenderConfig::default());";
/// Status label displayed in the System Events Monitor when background freeze is active.
pub(crate) const BG_FREEZE_STATUS_FROZEN: &str = "FROZEN (0% CPU/GPU)";
/// Status label displayed in the System Events Monitor when foreground execution is active.
pub(crate) const BG_FREEZE_STATUS_ACTIVE: &str = "ACTIVE";
/// Title of the component-scoped FPS pacing demo card on `/window`.
pub(crate) const FPS_DEMO_CARD_TITLE: &str = "Frame Rate Pacing Preview (Card-Scoped)";
/// Subtitle explaining that the FPS selector on `/window` is isolated from global App pacing.
pub(crate) const FPS_DEMO_CARD_SUB: &str = "Component-scoped pacing preview up to 360Hz+; Global App remains uncapped at native display refresh rate.";
/// Segmented option labels for the card-scoped FPS pacing demo.
pub(crate) const FPS_OPT_NATIVE: &str = "Native Auto";
pub(crate) const FPS_OPT_30: &str = "30 FPS";
pub(crate) const FPS_OPT_60: &str = "60 FPS";
pub(crate) const FPS_OPT_120: &str = "120 FPS";
pub(crate) const FPS_OPT_144: &str = "144 FPS";
pub(crate) const FPS_OPT_240: &str = "240 FPS";
pub(crate) const FPS_OPT_360: &str = "360 FPS";
