pub(crate) const OVERVIEW_TITLE: &str = "Overview";
pub(crate) const OVERVIEW_SUBTITLE: &str =
    "Pure Rust native UI showcase — modular, uncoupled, and responsive from 360px to 4K.";
/// Prefix rendered before the live crate version in the overview Hero badge.
pub(crate) const HERO_BADGE_VER_PREFIX: &str = "Euv";
pub(crate) const HERO_BADGE_ZERO_WV: &str = "Zero WebView";
pub(crate) const HERO_BADGE_TARGETS: &str = "13 Targets";
pub(crate) const HERO_BADGE_FREEZE: &str = "Freeze Router";
pub(crate) const HERO_HEADLINE: &str = "Native Rust UI, Graphics & Content Showcase";
pub(crate) const HERO_DESCRIPTION: &str = "Explore focused, zero-coupling domains covering UI components, rich visualization, core engine internals, and high-refresh 2D/3D engines.";
pub(crate) const BTN_OPEN_MARKDOWN: &str = "Markdown Studio";
pub(crate) const BTN_OPEN_3D_RT: &str = "3D Engine (RT)";
pub(crate) const BTN_OPEN_WATER: &str = "Gyro Liquid Water";
pub(crate) const BTN_OPEN_STRESS_LAB: &str = "Stress Lab";
pub(crate) const BTN_OPEN_THEMES: &str = "Design System";
/// Primary GitHub repository action button label shown in the home page Hero.
pub(crate) const BTN_OPEN_GITHUB: &str = "GitHub · euv-dev/euv";
/// Accessible link label for the clickable GitHub repository address on the home page.
pub(crate) const OVERVIEW_GITHUB_LINK_A11Y: &str = "Open Euv GitHub repository in browser";
/// Compact label prefix displayed beside the clickable GitHub repository URL.
pub(crate) const OVERVIEW_GITHUB_BADGE: &str = "GitHub";
pub(crate) const KPI_THEME_LABEL: &str = "Active Theme";
pub(crate) const KPI_THEME_CAP: &str = "17 schemes x Light / Dark (color-only switch)";
pub(crate) const KPI_RENDER_LABEL: &str = "Render Pipeline";
pub(crate) const KPI_RENDER_VAL: &str = "Hardware-First Auto";
pub(crate) const KPI_RENDER_CAP: &str = "Uncapped 240/360/480Hz+ VSync & dirty rects";
pub(crate) const KPI_MODULES_LABEL: &str = "Focused Modules";
pub(crate) const KPI_MODULES_CAP: &str = "PageRetention::Freeze · zero cross-page coupling";
pub(crate) const KPI_TARGETS_LABEL: &str = "Platform Reach";
pub(crate) const KPI_TARGETS_VAL: &str = "13 Native Targets";
pub(crate) const KPI_TARGETS_CAP: &str = "Web, Mobile, Desktop, HarmonyOS, Wearables, TUI";
pub(crate) const HOME_DIR_SUBTITLE: &str =
    "Every domain owns a single clear responsibility — click any card to jump directly.";
pub(crate) const HOME_DIR_ARROW: &str = ">";
pub(crate) const HIGHLIGHTS_TITLE: &str = "Framework Highlights";
pub(crate) const HIGHLIGHTS_SUBTITLE: &str =
    "Architectural pillars shared across every page in this showcase.";
pub(crate) const HIGHLIGHT_TITLES: [&str; 3] = [
    "Zero-WebView Native GPU",
    "O(1) Fine-Grained Reactivity",
    "Canonical Design System",
];
pub(crate) const HIGHLIGHT_BODIES: [&str; 3] = [
    "Single 64B GPU uber-shader across WGSL, MSL, GLES and HLSL with bit-identical software fallback and partial-damage updates.",
    "24B SBO reactive arena, single-word declarative macros (view!, style!, state!, computed!) and lazy PageRetention::Freeze routing.",
    "17 Light & Dark color schemes sharing one canonical geometry, spacing and WCAG contrast-paired token contract.",
];
pub(crate) const OVERVIEW_LOGO_SIZE: f32 = 56.0;
pub(crate) const OVERVIEW_LOGO_MOBILE_SIZE: f32 = 44.0;
pub(crate) const OVERVIEW_TAG_BADGE_SIZE: f32 = 34.0;
pub(crate) const OVERVIEW_PILL_RADIUS: f32 = 999.0;
/// Uniform expanded desktop column count for overview KPI and quick-launch card grids.
pub(crate) const OVERVIEW_DESKTOP_GRID_COLS: u16 = 4;
/// Uniform expanded desktop column count for the 3-card overview highlights row.
pub(crate) const OVERVIEW_HIGHLIGHTS_DESKTOP_COLS: u16 = 3;
/// Uniform medium-viewport column count for overview card grids.
pub(crate) const OVERVIEW_MEDIUM_GRID_COLS: u16 = 2;
/// Uniform compact-viewport column count for overview card grids.
pub(crate) const OVERVIEW_COMPACT_GRID_COLS: u16 = 1;
/// Accessible group label applied to uniform-column overview card grids.
pub(crate) const OVERVIEW_UNIFORM_GRID_A11Y: &str = "Overview Card Grid";
