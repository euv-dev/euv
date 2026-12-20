use super::*;

pub(crate) const TOPBAR_CONTROL_SIZE: f32 = SHELL_TOPBAR_CONTROL_HEIGHT;
pub(crate) const TOPBAR_ICON_SIZE: f32 = 17.0;
pub(crate) const TOPBAR_HOT_UPDATE_SUFFIX: &str = "Hot";
pub(crate) const SCHEME_DROPDOWN_WIDTH: f32 = 224.0;
pub(crate) const SCHEME_DROPDOWN_ITEM_HEIGHT: f32 = 32.0;
pub(crate) const SCHEME_DROPDOWN_MAX_HEIGHT: f32 = 340.0;
pub(crate) const SCHEME_DROPDOWN_EDGE_MARGIN: f32 = 8.0;
pub(crate) const SCHEME_DROPDOWN_Z_INDEX: i32 = Z_INDEX_DRAWER + 50;
pub(crate) const SCHEME_DROPDOWN_OVERLAY_NAME: &str = "ExampleSchemeDropdown";
pub(crate) const DEEP_LINK_SCHEME_PREFIX: &str = "euv://";
pub(crate) const DEEP_LINK_HOT_UPDATE_HOST: &str = "hot-update";
pub(crate) const DEEP_LINK_PARAM_SERVER: &str = "server";
pub(crate) const DEEP_LINK_PARAM_PROXY: &str = "proxy";
pub(crate) const DEEP_LINK_PARAM_CHANNEL: &str = "channel";
pub(crate) const DEEP_LINK_PARAM_OPEN: &str = "open";
pub(crate) const DEEP_LINK_TRUE_VALUE: &str = "true";
pub(crate) const SYS_EVENTS_LOG_LIMIT: usize = 8;
pub(crate) const CMD_ITEM_TOGGLE_MODE: &str = "Toggle Dark / Light Mode";
pub(crate) const CMD_PLACEHOLDER: &str = "Type a route or action...";
pub(crate) const BNAV_HOME_ICON: &str = "H";
pub(crate) const BNAV_DOCS_ICON: &str = "M";
pub(crate) const BNAV_CASES_ICON: &str = "L";
pub(crate) const BNAV_STRESS_ICON: &str = "S";
pub(crate) const BNAV_3D_LABEL: &str = "3D";
pub(crate) const BNAV_3D_ICON: &str = "3D";
pub(crate) const ROUTE_TAG_OVERVIEW: &str = "HM";
pub(crate) const ROUTE_SUMMARY_OVERVIEW: &str = "Executive hero, runtime KPIs & quick launch";
pub(crate) const ROUTE_TAG_THEMES: &str = "TH";
pub(crate) const ROUTE_SUMMARY_THEMES: &str = "17 schemes, palettes, radius, type & spacing";
pub(crate) const ROUTE_TAG_SETTINGS: &str = "SE";
pub(crate) const ROUTE_SUMMARY_SETTINGS: &str =
    "Appearance, navigation chrome, motion & runtime readouts";
pub(crate) const ROUTE_TAG_FORMS: &str = "FM";
pub(crate) const ROUTE_SUMMARY_FORMS: &str = "Inputs, toggles, pickers & validation";
pub(crate) const ROUTE_TAG_CONTROLS: &str = "BT";
pub(crate) const ROUTE_SUMMARY_CONTROLS: &str = "Buttons, tabs, breadcrumbs & pagination";
pub(crate) const ROUTE_TAG_DATA: &str = "DT";
pub(crate) const ROUTE_SUMMARY_DATA: &str = "Tables, data grids & 100k virtual rows";
pub(crate) const ROUTE_TAG_DISPLAY: &str = "CD";
pub(crate) const ROUTE_SUMMARY_DISPLAY: &str = "Cards, badges, timelines & carousels";
pub(crate) const ROUTE_TAG_OVERLAYS: &str = "OV";
pub(crate) const ROUTE_SUMMARY_OVERLAYS: &str = "Modal, drawer, sheet, popover & toast";
pub(crate) const ROUTE_TAG_LAB: &str = "AR";
pub(crate) const ROUTE_SUMMARY_LAB: &str = "Architecture tabs & composition recipes";
pub(crate) const ROUTE_TAG_MARKDOWN: &str = "MD";
pub(crate) const ROUTE_SUMMARY_MARKDOWN: &str = "GFM prose & Eva Bold code blocks";
pub(crate) const ROUTE_TAG_MERMAID: &str = "MM";
pub(crate) const ROUTE_SUMMARY_MERMAID: &str = "11 vector diagram families";
pub(crate) const ROUTE_TAG_CHARTS: &str = "EC";
pub(crate) const ROUTE_SUMMARY_CHARTS: &str = "20+ ECharts series & fullscreen";
pub(crate) const ROUTE_TAG_MEDIA: &str = "ME";
pub(crate) const ROUTE_SUMMARY_MEDIA: &str = "GIF, MP4, SVG, audio & PDF";
pub(crate) const ROUTE_TAG_REACTIVE: &str = "RX";
pub(crate) const ROUTE_SUMMARY_REACTIVE: &str = "Signals, stores & single-word macros";
pub(crate) const ROUTE_TAG_RENDER: &str = "RN";
pub(crate) const ROUTE_SUMMARY_RENDER: &str = "Widget-scoped pipelines & GPU effects";
pub(crate) const ROUTE_TAG_WINDOW: &str = "WN";
pub(crate) const ROUTE_SUMMARY_WINDOW: &str = "Viewport, DPR, safe area & hardware";
pub(crate) const ROUTE_TAG_SYSTEM: &str = "SY";
pub(crate) const ROUTE_SUMMARY_SYSTEM: &str = "OS events, lifecycle & input telemetry";
pub(crate) const ROUTE_TAG_DYNAMIC: &str = "OT";
pub(crate) const ROUTE_SUMMARY_DYNAMIC: &str = "Signed OTA hot-update & rollback";
pub(crate) const ROUTE_TAG_AUTOMATION: &str = "AI";
pub(crate) const ROUTE_SUMMARY_AUTOMATION: &str = "AI Schema v2, DevBridge & E2E";
pub(crate) const ROUTE_TAG_GAME: &str = "2D";
pub(crate) const ROUTE_SUMMARY_GAME: &str = "2D physics arena & sprites";
pub(crate) const ROUTE_TAG_GAME_3D: &str = "3D";
pub(crate) const ROUTE_SUMMARY_GAME_3D: &str = "BVH path-traced open world";
pub(crate) const ROUTE_TAG_BLENDER: &str = "BL";
pub(crate) const ROUTE_SUMMARY_BLENDER: &str =
    "Pure-Rust .blend/.glb PBR & 1,024-tex .euvpak streaming";
pub(crate) const ROUTE_TAG_WATER: &str = "H2";
pub(crate) const ROUTE_SUMMARY_WATER: &str = "SI PBF liquid water, 6-DOF gyro & fullscreen";
pub(crate) const ROUTE_TAG_STRESS: &str = "ST";
pub(crate) const ROUTE_SUMMARY_STRESS: &str = "240/360/480Hz stress benchmarks";
pub(crate) const ROUTE_TAG_AI_STUDIO: &str = "SM";
pub(crate) const ROUTE_SUMMARY_AI_STUDIO: &str =
    "O(Delta) streaming Markdown, AI chat, diff, JSON & 10k virtual logs";
pub(crate) const ROUTE_TAG_KIT_GALLERY: &str = "KG";
pub(crate) const ROUTE_SUMMARY_KIT_GALLERY: &str =
    "25 enterprise forms, pickers, layout, DataGrid, Kanban & inspector widgets";
pub(crate) const ROUTE_TAG_ERROR_BOUNDARY: &str = "EB";
pub(crate) const ROUTE_SUMMARY_ERROR_BOUNDARY: &str =
    "Zero-cost scene panic boundaries for mount, effect, event & canvas paint";
pub(crate) const SHOWCASE_ROUTES: [ShowcaseRouteSpec; 27] = [
    ShowcaseRouteSpec {
        path: ROUTE_OVERVIEW,
        label: NAV_LABEL_OVERVIEW,
        title: NAV_TITLE_HOME,
        section: NAV_SEC_START,
        tag: ROUTE_TAG_OVERVIEW,
        summary: ROUTE_SUMMARY_OVERVIEW,
        mount: mount_overview_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_THEMES,
        label: NAV_LABEL_THEMES,
        title: NAV_TITLE_THEMES,
        section: NAV_SEC_START,
        tag: ROUTE_TAG_THEMES,
        summary: ROUTE_SUMMARY_THEMES,
        mount: mount_themes_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_SETTINGS,
        label: NAV_LABEL_SETTINGS,
        title: NAV_TITLE_SETTINGS,
        section: NAV_SEC_START,
        tag: ROUTE_TAG_SETTINGS,
        summary: ROUTE_SUMMARY_SETTINGS,
        mount: mount_settings_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_FORMS,
        label: NAV_LABEL_FORMS,
        title: NAV_TITLE_FORMS,
        section: NAV_SEC_COMPONENTS,
        tag: ROUTE_TAG_FORMS,
        summary: ROUTE_SUMMARY_FORMS,
        mount: mount_forms_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_CONTROLS,
        label: NAV_LABEL_CONTROLS,
        title: NAV_TITLE_CONTROLS,
        section: NAV_SEC_COMPONENTS,
        tag: ROUTE_TAG_CONTROLS,
        summary: ROUTE_SUMMARY_CONTROLS,
        mount: mount_controls_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_DATA,
        label: NAV_LABEL_DATA,
        title: NAV_TITLE_DATA,
        section: NAV_SEC_COMPONENTS,
        tag: ROUTE_TAG_DATA,
        summary: ROUTE_SUMMARY_DATA,
        mount: mount_data_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_DISPLAY,
        label: NAV_LABEL_DISPLAY,
        title: NAV_TITLE_DISPLAY,
        section: NAV_SEC_COMPONENTS,
        tag: ROUTE_TAG_DISPLAY,
        summary: ROUTE_SUMMARY_DISPLAY,
        mount: mount_display_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_OVERLAYS,
        label: NAV_LABEL_OVERLAYS,
        title: NAV_TITLE_OVERLAYS,
        section: NAV_SEC_COMPONENTS,
        tag: ROUTE_TAG_OVERLAYS,
        summary: ROUTE_SUMMARY_OVERLAYS,
        mount: mount_overlays_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_LAB,
        label: NAV_LABEL_LAB,
        title: NAV_TITLE_LAB,
        section: NAV_SEC_COMPONENTS,
        tag: ROUTE_TAG_LAB,
        summary: ROUTE_SUMMARY_LAB,
        mount: mount_lab_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_KIT_GALLERY,
        label: NAV_LABEL_KIT_GALLERY,
        title: NAV_TITLE_KIT_GALLERY,
        section: NAV_SEC_COMPONENTS,
        tag: ROUTE_TAG_KIT_GALLERY,
        summary: ROUTE_SUMMARY_KIT_GALLERY,
        mount: mount_kit_gallery_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_MARKDOWN,
        label: NAV_LABEL_MARKDOWN,
        title: NAV_TITLE_MARKDOWN,
        section: NAV_SEC_CONTENT,
        tag: ROUTE_TAG_MARKDOWN,
        summary: ROUTE_SUMMARY_MARKDOWN,
        mount: mount_markdown_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_AI_STUDIO,
        label: NAV_LABEL_AI_STUDIO,
        title: NAV_TITLE_AI_STUDIO,
        section: NAV_SEC_CONTENT,
        tag: ROUTE_TAG_AI_STUDIO,
        summary: ROUTE_SUMMARY_AI_STUDIO,
        mount: mount_ai_studio_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_MERMAID,
        label: NAV_LABEL_MERMAID,
        title: NAV_TITLE_MERMAID,
        section: NAV_SEC_CONTENT,
        tag: ROUTE_TAG_MERMAID,
        summary: ROUTE_SUMMARY_MERMAID,
        mount: mount_mermaid_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_CHARTS,
        label: NAV_LABEL_CHARTS,
        title: NAV_TITLE_CHARTS,
        section: NAV_SEC_CONTENT,
        tag: ROUTE_TAG_CHARTS,
        summary: ROUTE_SUMMARY_CHARTS,
        mount: mount_charts_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_MEDIA,
        label: NAV_LABEL_MEDIA,
        title: NAV_TITLE_MEDIA,
        section: NAV_SEC_CONTENT,
        tag: ROUTE_TAG_MEDIA,
        summary: ROUTE_SUMMARY_MEDIA,
        mount: mount_media_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_REACTIVE,
        label: NAV_LABEL_REACTIVE,
        title: NAV_TITLE_REACTIVE,
        section: NAV_SEC_PLATFORM,
        tag: ROUTE_TAG_REACTIVE,
        summary: ROUTE_SUMMARY_REACTIVE,
        mount: mount_reactive_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_ERROR_BOUNDARY,
        label: NAV_LABEL_ERROR_BOUNDARY,
        title: NAV_TITLE_ERROR_BOUNDARY,
        section: NAV_SEC_PLATFORM,
        tag: ROUTE_TAG_ERROR_BOUNDARY,
        summary: ROUTE_SUMMARY_ERROR_BOUNDARY,
        mount: mount_error_boundary_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_RENDER,
        label: NAV_LABEL_RENDER,
        title: NAV_TITLE_RENDER,
        section: NAV_SEC_PLATFORM,
        tag: ROUTE_TAG_RENDER,
        summary: ROUTE_SUMMARY_RENDER,
        mount: mount_render_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_WINDOW,
        label: NAV_LABEL_WINDOW,
        title: NAV_TITLE_WINDOW,
        section: NAV_SEC_PLATFORM,
        tag: ROUTE_TAG_WINDOW,
        summary: ROUTE_SUMMARY_WINDOW,
        mount: mount_window_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_SYSTEM,
        label: NAV_LABEL_SYSTEM,
        title: NAV_TITLE_SYSTEM,
        section: NAV_SEC_PLATFORM,
        tag: ROUTE_TAG_SYSTEM,
        summary: ROUTE_SUMMARY_SYSTEM,
        mount: mount_system_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_DYNAMIC,
        label: NAV_LABEL_DYNAMIC,
        title: NAV_TITLE_DYNAMIC,
        section: NAV_SEC_PLATFORM,
        tag: ROUTE_TAG_DYNAMIC,
        summary: ROUTE_SUMMARY_DYNAMIC,
        mount: mount_dynamic_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_AUTOMATION,
        label: NAV_LABEL_AUTOMATION,
        title: NAV_TITLE_AUTOMATION,
        section: NAV_SEC_PLATFORM,
        tag: ROUTE_TAG_AUTOMATION,
        summary: ROUTE_SUMMARY_AUTOMATION,
        mount: mount_automation_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_GAME,
        label: NAV_LABEL_GAME,
        title: NAV_TITLE_GAME,
        section: NAV_SEC_ENGINES,
        tag: ROUTE_TAG_GAME,
        summary: ROUTE_SUMMARY_GAME,
        mount: mount_game_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_GAME_3D,
        label: NAV_LABEL_GAME_3D,
        title: NAV_TITLE_GAME_3D,
        section: NAV_SEC_ENGINES,
        tag: ROUTE_TAG_GAME_3D,
        summary: ROUTE_SUMMARY_GAME_3D,
        mount: mount_game3d_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_BLENDER,
        label: NAV_LABEL_BLENDER,
        title: NAV_TITLE_BLENDER,
        section: NAV_SEC_ENGINES,
        tag: ROUTE_TAG_BLENDER,
        summary: ROUTE_SUMMARY_BLENDER,
        mount: mount_blender_studio_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_WATER,
        label: NAV_LABEL_WATER,
        title: NAV_TITLE_WATER,
        section: NAV_SEC_ENGINES,
        tag: ROUTE_TAG_WATER,
        summary: ROUTE_SUMMARY_WATER,
        mount: mount_water_page,
    },
    ShowcaseRouteSpec {
        path: ROUTE_STRESS,
        label: NAV_LABEL_STRESS,
        title: NAV_TITLE_STRESS,
        section: NAV_SEC_ENGINES,
        tag: ROUTE_TAG_STRESS,
        summary: ROUTE_SUMMARY_STRESS,
        mount: mount_stress_page,
    },
];
pub(crate) const BOTTOM_NAV_ROUTES: [&str; 5] = [
    ROUTE_OVERVIEW,
    ROUTE_MARKDOWN,
    ROUTE_LAB,
    ROUTE_STRESS,
    ROUTE_GAME_3D,
];
/// Canonical height of the mobile bottom navigation tab bar in logical pixels.
pub(crate) const MOBILE_BOTTOM_DOCK_HEIGHT: f32 = 60.0;
/// Bottom offset above the hardware home-indicator safe area on compact mobile viewports.
pub(crate) const MOBILE_BOTTOM_DOCK_FLOAT_COMPACT: f32 = 10.0;
/// Bottom offset above the hardware home-indicator safe area on medium/tablet viewports.
pub(crate) const MOBILE_BOTTOM_DOCK_FLOAT_WIDE: f32 = 14.0;
/// Top overhang in logical pixels above the bottom tab capsule so the flush opaque dock frames it cleanly.
pub(crate) const MOBILE_BOTTOM_DOCK_TOP_BLEED: f32 = 8.0;
/// Maximum logical width classified as compact for bottom dock float clearance.
pub(crate) const MOBILE_BOTTOM_DOCK_COMPACT_MAX_W: f32 = 600.0;
/// Maximum logical viewport height where landscape mobile switches to a side-rail dock.
pub(crate) const MOBILE_BOTTOM_DOCK_LANDSCAPE_RAIL_MAX_H: f32 = 520.0;
/// Accessible label assigned to the flush opaque mobile bottom navigation dock backing surface.
pub(crate) const MOBILE_BOTTOM_DOCK_A11Y: &str = "Mobile Bottom Navigation Dock";
