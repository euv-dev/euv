pub(crate) const SETTINGS_TITLE: &str = "Settings";
pub(crate) const SETTINGS_SUBTITLE: &str = "Unified preferences for design schemes, navigation chrome, motion accessibility, and native runtime diagnostics.";
pub(crate) const SETTINGS_APPEARANCE_TITLE: &str = "Appearance & Theme";
pub(crate) const SETTINGS_APPEARANCE_SUB: &str = "17 color-only design schemes sharing canonical geometry with WCAG 3-layer contrast compliance.";
pub(crate) const SETTINGS_MODE_HEADING: &str = "Theme Mode";
pub(crate) const SETTINGS_MODE_SUB: &str =
    "Select light, dark, or automatically follow your operating system preferences.";
pub(crate) const SETTINGS_SCHEME_HEADING: &str = "Design Scheme Palette";
pub(crate) const SETTINGS_SCHEME_SUB: &str = "Choose any of the 17 compiled zero-CSS themes. Geometry, spacing, and typography remain strictly identical.";
pub(crate) const SETTINGS_SCHEME_SELECT_A11Y: &str = "Select design scheme";
pub(crate) const SETTINGS_SCHEME_MENU_MAX_H: f32 = 260.0;
pub(crate) const SETTINGS_CONTRAST_TITLE: &str = "Semantic Contrast & Surface Preview";
pub(crate) const SETTINGS_CONTRAST_SUB: &str =
    "Real-time contrast validation ensuring AAA/AA compliance across surface roles and inks.";
pub(crate) const SETTINGS_CONTRAST_SAMPLE_HEAD: &str = "Surface Role Contrast";
pub(crate) const SETTINGS_CONTRAST_SAMPLE_BODY: &str =
    "Background and card surfaces pair with ink tokens for guaranteed readability.";
pub(crate) const SETTINGS_BADGE_PREVIEW_PRIMARY: &str = "Primary Tone";
pub(crate) const SETTINGS_BADGE_PREVIEW_SUCCESS: &str = "Success Tone";
pub(crate) const SETTINGS_BADGE_PREVIEW_WARNING: &str = "Warning Tone";
pub(crate) const SETTINGS_BADGE_PREVIEW_DANGER: &str = "Destructive Tone";
pub(crate) const SETTINGS_BTN_PREVIEW_PRI: &str = "Primary Button";
pub(crate) const SETTINGS_BTN_PREVIEW_SEC: &str = "Secondary Button";
pub(crate) const SETTINGS_BTN_PREVIEW_OUT: &str = "Outline Button";
pub(crate) const SETTINGS_NAV_TITLE: &str = "Navigation & Chrome";
pub(crate) const SETTINGS_NAV_SUB: &str =
    "Configure auto-hiding toolbars, live telemetry pills, and swipe route transitions.";
pub(crate) const SETTINGS_AUTO_HIDE_LABEL: &str = "Auto-hide Navigation on Scroll";
pub(crate) const SETTINGS_AUTO_HIDE_DESC: &str = "Smoothly slide top and bottom navigation bars out of view during scroll, restoring them on scroll reversal.";
pub(crate) const SETTINGS_SHOW_FPS_LABEL: &str = "Show Live FPS HUD Badge";
pub(crate) const SETTINGS_SHOW_FPS_DESC: &str = "Display real-time uncapped frame rate, frame latency, and VSync telemetry pill in the shell topbar.";
pub(crate) const SETTINGS_SWIPE_ROUTING_LABEL: &str = "Horizontal Swipe Route Navigation";
pub(crate) const SETTINGS_SWIPE_ROUTING_DESC: &str = "Allow horizontal pan gestures to transition between adjacent showcase pages with zero overshoot.";
pub(crate) const SETTINGS_MOTION_TITLE: &str = "Motion & Accessibility";
pub(crate) const SETTINGS_MOTION_SUB: &str =
    "Global animation timing rhythm and reduced motion preferences for accessibility.";
pub(crate) const SETTINGS_REDUCED_MOTION_LABEL: &str = "Reduced Motion";
pub(crate) const SETTINGS_REDUCED_MOTION_DESC: &str = "Minimize non-essential transform and opacity transitions for users sensitive to motion effects.";
pub(crate) const SETTINGS_MOTION_RHYTHM_TITLE: &str = "Unified Global Motion Rhythm";
pub(crate) const SETTINGS_MOTION_MICRO_TITLE: &str = "Micro (220ms)";
pub(crate) const SETTINGS_MOTION_MICRO_DESC: &str =
    "Tooltips, button taps, toggle switches, and immediate state feedback.";
pub(crate) const SETTINGS_MOTION_STD_TITLE: &str = "Standard (300ms)";
pub(crate) const SETTINGS_MOTION_STD_DESC: &str =
    "Dropdowns, popovers, accordion expansions, and segmented pill selections.";
pub(crate) const SETTINGS_MOTION_EMPH_TITLE: &str = "Emphasized (360ms)";
pub(crate) const SETTINGS_MOTION_EMPH_DESC: &str =
    "Modal dialogs, slide drawers, bottom sheets, and route page transitions.";
pub(crate) const SETTINGS_MOTION_EASING_NOTE: &str =
    "Strictly monotonic EaseOutCubic & EaseOutQuint curves (zero spring overshoot).";
pub(crate) const SETTINGS_RUNTIME_TITLE: &str = "Runtime, Project & Defaults";
pub(crate) const SETTINGS_RUNTIME_SUB: &str =
    "Active host platform metrics, viewport resolution, open-source repository link, and reset.";
pub(crate) const SETTINGS_KPI_PLATFORM: &str = "Target Platform";
pub(crate) const SETTINGS_KPI_RENDERER: &str = "Render Pipeline";
pub(crate) const SETTINGS_KPI_RENDERER_VAL: &str = "Hardware Uber-Shader";
pub(crate) const SETTINGS_KPI_VIEWPORT: &str = "Live Viewport & DPR";
pub(crate) const SETTINGS_KPI_SAFE_AREA: &str = "SafeArea Insets";
pub(crate) const SETTINGS_BTN_GITHUB: &str = "Open GitHub (euv-dev/euv)";
pub(crate) const SETTINGS_BTN_RESET: &str = "Reset All Preferences to Defaults";
pub(crate) const SETTINGS_ACTION_LOG_READY: &str =
    "Ready: All preferences synced to live reactive state.";
pub(crate) const SETTINGS_ACTION_LOG_RESET: &str = "Reset all preferences to showcase defaults.";
pub(crate) const SETTINGS_ACTION_LOG_GITHUB: &str =
    "Opening https://github.com/euv-dev/euv in browser...";
pub(crate) const MODE_LIGHT_STR: &str = "Light";
pub(crate) const MODE_DARK_STR: &str = "Dark";
pub(crate) const MODE_SYSTEM_STR: &str = "System";
pub(crate) const SETTINGS_MOTION_EASING_KEY: &str = "Easing Curve";
pub(crate) const SETTINGS_ADAPTIVE_TITLE: &str = "Adaptive Rendering";
pub(crate) const SETTINGS_ADAPTIVE_SUB: &str = "GPU-first routing diagnostics, honest presentation timing, and visual-equivalence handoff controls.";
pub(crate) const SETTINGS_ADAPTIVE_MODE_HEADING: &str = "Backend Switch Policy";
pub(crate) const SETTINGS_ADAPTIVE_MODE_SUB: &str =
    "Choose Recommend Only for non-invasive telemetry or Auto Switch for frame-boundary handoffs.";
pub(crate) const SETTINGS_ADAPTIVE_OPT_RECOMMEND: &str = "Recommend Only";
pub(crate) const SETTINGS_ADAPTIVE_OPT_AUTO: &str = "Auto Switch";
pub(crate) const SETTINGS_ADAPTIVE_KPI_SWITCH_MODE: &str = "Switch Mode";
pub(crate) const SETTINGS_ADAPTIVE_KPI_ACTIVE_BACKEND: &str = "Active Backend";
pub(crate) const SETTINGS_ADAPTIVE_KPI_RECOMMENDED_BACKEND: &str = "Recommended Backend";
pub(crate) const SETTINGS_ADAPTIVE_KPI_CPU_MIRROR: &str = "CPU Mirror Active";
pub(crate) const SETTINGS_ADAPTIVE_KPI_TIMING_SOURCE: &str = "Present Timing Source";
pub(crate) const SETTINGS_ADAPTIVE_KPI_UPLOAD_STRATEGY: &str = "Upload Strategy";
pub(crate) const SETTINGS_ADAPTIVE_KPI_HANDOFFS: &str = "Handoff Attempts / Successes / Aborts";
pub(crate) const SETTINGS_ADAPTIVE_KPI_EQUIVALENCE: &str = "Visual Equivalence";
pub(crate) const SETTINGS_ADAPTIVE_EQUIVALENCE_VAL: &str = "Enforced (Zero Readback)";
pub(crate) const SETTINGS_ADAPTIVE_MIRROR_YES: &str = "Yes (CPU Mirror)";
pub(crate) const SETTINGS_ADAPTIVE_MIRROR_NO: &str = "No (Direct GPU)";
/// Title for the App Updates & Hot Update settings summary card.
pub(crate) const SETTINGS_HOT_UPDATE_TITLE: &str = "App Updates & Hot Update";
/// Subtitle for the App Updates & Hot Update settings summary card.
pub(crate) const SETTINGS_HOT_UPDATE_SUB: &str = "Check GitHub Releases for dynamic .wasm hot updates or matching native platform installers with live OS notification progress.";
/// Button label jumping from Settings into the Dynamic Hot Update studio.
pub(crate) const SETTINGS_BTN_OPEN_HOT_UPDATE: &str = "Open Hot Update Studio";
/// Description key for the currently installed showcase version.
pub(crate) const SETTINGS_UPD_CUR_KEY: &str = "Current Version";
/// Description key for the target OS and CPU architecture.
pub(crate) const SETTINGS_UPD_TARGET_KEY: &str = "Platform Target";
/// Description key for the latest discovered GitHub release version.
pub(crate) const SETTINGS_UPD_LATEST_KEY: &str = "Latest Release";
/// Description key for the currently mounted dynamic WASM release patch.
pub(crate) const SETTINGS_UPD_WASM_KEY: &str = "Dynamic WASM";
/// Fallback label shown before an update check runs.
pub(crate) const SETTINGS_UPD_NOT_CHECKED: &str = "Not checked";
/// Fallback label shown when no release WASM patch is mounted.
pub(crate) const SETTINGS_UPD_BUILTIN: &str = "Built-in";
/// Button label text while querying GitHub Releases.
pub(crate) const SETTINGS_UPD_PHASE_CHECKING: &str = "Checking...";
/// Button label text when already running the latest release.
pub(crate) const SETTINGS_UPD_PHASE_UP_TO_DATE: &str = "Up to date";
/// Button label prefix while streaming a release asset.
pub(crate) const SETTINGS_UPD_PHASE_DOWNLOADING: &str = "Downloading";
/// Button label text while verifying SHA-256 integrity.
pub(crate) const SETTINGS_UPD_PHASE_VERIFYING: &str = "Verifying";
/// Inline verification text displayed when `SHA256SUMS.txt` verification passed.
pub(crate) const SETTINGS_UPD_SHA256_OK: &str = "SHA-256 Verified";
/// Primary button label checking GitHub Releases.
pub(crate) const SETTINGS_UPD_BTN_CHECK: &str = "Check for Updates";
/// Button label shown while retrying a failed update check.
pub(crate) const SETTINGS_UPD_BTN_RETRY: &str = "Retry Check";
/// Button label shown while downloading and applying a dynamic `.wasm` patch.
pub(crate) const SETTINGS_UPD_BTN_WASM: &str = "Download & Apply WASM Update";
/// Button label shown while downloading and installing the matched native installer.
pub(crate) const SETTINGS_UPD_BTN_INSTALLER: &str = "Download & Install";
/// Button label launching an already-downloaded native installer.
pub(crate) const SETTINGS_UPD_BTN_INSTALL_NOW: &str = "Install Now";
/// Button label cancelling an active check or download.
pub(crate) const SETTINGS_UPD_BTN_CANCEL: &str = "Cancel";
/// Button label unmounting a dynamic WASM patch to restore built-in content.
pub(crate) const SETTINGS_UPD_BTN_RESTORE: &str = "Restore Built-in";
/// Button label rolling back an active Full-App Dynamic WASM update to the previous LKG bundle.
pub(crate) const SETTINGS_UPD_BTN_ROLLBACK_LKG: &str = "Rollback to LKG";
/// Badge label displayed when a Full-App Dynamic WASM ABI v2 hot update is actively running.
pub(crate) const SETTINGS_UPD_FULL_APP_ACTIVE: &str = "Full-App Hot Update Active";
/// Button label opening the GitHub release page in the browser.
pub(crate) const SETTINGS_UPD_BTN_OPEN_RELEASE: &str = "Open Release Page";
/// Note indicating progress is also published to the OS notification bar.
pub(crate) const SETTINGS_UPD_NOTIFY_NOTE: &str =
    "Verifying SHA-256 checksum... Progress is mirrored to the system notification bar.";
/// Segmented source tab label for GitHub Releases downloads.
pub(crate) const SETTINGS_UPD_SRC_GITHUB: &str = "GitHub Releases";
/// Segmented source tab label for Proxy / Hot-Update Server downloads.
pub(crate) const SETTINGS_UPD_SRC_PROXY: &str = "Proxy / Server";
/// Placeholder for the hot-update server URL input field.
pub(crate) const SETTINGS_UPD_SERVER_PLACEHOLDER: &str = "http://127.0.0.1:8787";
/// Placeholder for the optional HTTP proxy URL input field.
pub(crate) const SETTINGS_UPD_PROXY_PLACEHOLDER: &str =
    "Optional HTTP proxy (e.g. http://127.0.0.1:7890)";
/// Inline trailing button label connecting to the hot-update server.
pub(crate) const SETTINGS_UPD_BTN_CONNECT: &str = "Connect";
/// Inline trailing button label disconnecting from the hot-update server.
pub(crate) const SETTINGS_UPD_BTN_DISCONNECT: &str = "Disconnect";
/// Button label forcing an immediate manifest pull from the connected server.
pub(crate) const SETTINGS_UPD_BTN_PULL: &str = "Pull Now";
/// Status badge text when connected to the proxy / hot-update server.
pub(crate) const SETTINGS_UPD_PROXY_CONNECTED: &str = "Proxy Connected";
/// Status badge text when disconnected from the proxy / hot-update server.
pub(crate) const SETTINGS_UPD_PROXY_IDLE: &str = "Not Connected";
/// Heading for the unified installed version history and manual rollback list.
pub(crate) const SETTINGS_UPD_HISTORY_TITLE: &str = "Version History & Rollback";
/// Subtitle explaining manual version switching without automatic rollback.
pub(crate) const SETTINGS_UPD_HISTORY_SUB: &str = "Installed updates from GitHub Releases and Proxy servers stay pinned until you switch or restore manually.";
/// Badge label identifying the currently active version in the history list.
pub(crate) const SETTINGS_UPD_BADGE_ACTIVE: &str = "Active";
/// Badge label for versions installed from GitHub Releases.
pub(crate) const SETTINGS_UPD_BADGE_GITHUB: &str = "GitHub";
/// Badge label for versions installed from a Proxy / Hot-Update server.
pub(crate) const SETTINGS_UPD_BADGE_PROXY: &str = "Proxy";
/// Badge label for locally loaded versions.
pub(crate) const SETTINGS_UPD_BADGE_LOCAL: &str = "Local";
/// Button label switching / rolling back to a historical version row.
pub(crate) const SETTINGS_UPD_BTN_SWITCH: &str = "Rollback";
/// Subtitle label for the built-in baseline row in the version history list.
pub(crate) const SETTINGS_UPD_BUILTIN_DESC: &str = "Compiled-in native shell baseline";
