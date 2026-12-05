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
pub(crate) const SETTINGS_HOT_SERVER_KEY: &str = "OTA Server";
pub(crate) const SETTINGS_HOT_PROXY_KEY: &str = "HTTP Proxy";
pub(crate) const SETTINGS_HOT_CHANNEL_KEY: &str = "Release Channel";
pub(crate) const SETTINGS_HOT_DIRECT_PROXY: &str = "Direct (no proxy)";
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
/// Title for the Hot Update & Proxy settings summary card.
pub(crate) const SETTINGS_HOT_UPDATE_TITLE: &str = "Hot Update & Proxy";
/// Subtitle for the Hot Update & Proxy settings summary card.
pub(crate) const SETTINGS_HOT_UPDATE_SUB: &str = "Resolved on-device OTA server and HTTP proxy endpoints from environment or device launch extras.";
/// Button label jumping from Settings into the Dynamic Hot Update studio.
pub(crate) const SETTINGS_BTN_OPEN_HOT_UPDATE: &str = "Open Hot Update Studio";
