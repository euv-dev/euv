/// Stress-matrix scenario name covering all core primitives, cards, display, surface, layout, layout_kit, fullscreen button, error boundary, and router widgets.
pub const STRESS_UI_CORE_PRIMITIVES_NAME: &str = "stress_ui_core_primitives_240hz";

/// Stress-matrix scenario name covering all form, input, picker, selector, validation, and shadcn form control widgets.
pub const STRESS_UI_FORMS_INPUTS_NAME: &str = "stress_ui_forms_inputs_240hz";

/// Stress-matrix scenario name covering all navigation, doc-kit, overlay, and shadcn overlay/feedback widgets.
pub const STRESS_UI_NAV_OVERLAYS_NAME: &str = "stress_ui_navigation_overlays_240hz";

/// Stress-matrix scenario name covering all data-kit, AI dev, file explorer, markdown, HTML preview, and streaming markdown widgets.
pub const STRESS_UI_DATA_AI_DEV_NAME: &str = "stress_ui_data_ai_dev_240hz";

/// Stress-matrix scenario name covering all chart, mermaid, media, 3D viewport, scene studio, and AI dynamic/OpenUI/VM widgets.
pub const STRESS_UI_VISUAL_MEDIA_DYN_NAME: &str = "stress_ui_visual_media_dynamic_240hz";

/// Stress-matrix scenario name exercising 2,500-line virtualized `EuvCodeBlock` scrolling and warm fullscreen modal toggling.
pub const STRESS_UI_CODEBLOCK_SCROLL_FS_NAME: &str = "stress_ui_codeblock_scroll_fullscreen_240hz";

/// Standard release benchmark ID measuring `EuvCodeBlock` virtual scrolling and warm fullscreen modal toggle latency.
pub const BENCH_UI_CODEBLOCK_SCROLL_FS_NAME: &str = "ui_codeblock_scroll_fullscreen";

pub(crate) const STRESS_UI_GROUP_DEFAULT_ITERS: usize = 48;
pub(crate) const STRESS_UI_CODEBLOCK_DEFAULT_ITERS: usize = 64;
pub(crate) const STRESS_UI_WARMUP_FRAMES: usize = 4;
pub(crate) const STRESS_CODEBLOCK_LINE_COUNT: usize = 2_500;
pub(crate) const STRESS_UI_SAMPLE_TITLE: &str = "Title";
pub(crate) const STRESS_UI_SAMPLE_HELLO: &str = "Hello";
pub(crate) const STRESS_UI_SAMPLE_HOME: &str = "Home";
pub(crate) const STRESS_UI_SAMPLE_RUST: &str = "rust";
pub(crate) const STRESS_UI_SAMPLE_MONTH: &str = "2026-01";
pub(crate) const STRESS_UI_SAMPLE_DOCS: &str = "Docs";
pub(crate) const STRESS_UI_SAMPLE_URL: &str = "https://example.com";
pub(crate) const STRESS_UI_SAMPLE_BODY: &str = "Body";
