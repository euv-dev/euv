/// Default heading rendered at the top of `EuvDevInspectorHud`.
pub const DEV_INSPECTOR_DEFAULT_TITLE: &str = "EUV Inspector";

/// Frame rate threshold in FPS above which the HUD classifies rendering as ultra-smooth.
pub const DEV_INSPECTOR_FPS_HIGH: f32 = 115.0;

/// Frame rate threshold in FPS above which the HUD classifies rendering as smooth.
pub const DEV_INSPECTOR_FPS_GOOD: f32 = 55.0;

/// Frame rate threshold in FPS above which the HUD classifies rendering as fair.
pub const DEV_INSPECTOR_FPS_WARN: f32 = 30.0;

/// Metric cell caption for instantaneous frame rate.
pub(crate) const DEV_INSPECTOR_LABEL_FPS: &str = "FPS";

/// Metric cell caption for current frame duration in milliseconds.
pub(crate) const DEV_INSPECTOR_LABEL_FRAME: &str = "Frame";

/// Metric cell caption for p95 frame duration in milliseconds.
pub(crate) const DEV_INSPECTOR_LABEL_P95: &str = "P95";

/// Metric cell caption for active retained scene node count.
pub(crate) const DEV_INSPECTOR_LABEL_NODES: &str = "Nodes";

/// Metric cell caption for dirty scene nodes processed on the last frame.
pub(crate) const DEV_INSPECTOR_LABEL_DIRTY: &str = "Dirty";

/// Metric cell caption for resident memory footprint in kilobytes.
pub(crate) const DEV_INSPECTOR_LABEL_MEM: &str = "Memory";

/// Metric cell caption for active registered plugin count.
pub(crate) const DEV_INSPECTOR_LABEL_PLUGINS: &str = "Plugins";

/// Metric cell caption for active design theme label.
pub(crate) const DEV_INSPECTOR_LABEL_THEME: &str = "Theme";

/// Status badge label for high-refresh rendering (`>= 115 FPS`).
pub(crate) const DEV_INSPECTOR_STATUS_ULTRA: &str = "120+ Hz";

/// Status badge label for smooth 60 Hz rendering (`>= 55 FPS`).
pub(crate) const DEV_INSPECTOR_STATUS_SMOOTH: &str = "Smooth";

/// Status badge label for fair frame pacing (`>= 30 FPS`).
pub(crate) const DEV_INSPECTOR_STATUS_FAIR: &str = "Fair";

/// Status badge label for degraded frame pacing (`< 30 FPS`).
pub(crate) const DEV_INSPECTOR_STATUS_SLOW: &str = "Slow";

/// Minimum logical width in pixels for the expanded developer inspector HUD card.
pub(crate) const DEV_INSPECTOR_MIN_WIDTH_PX: f32 = 248.0;

/// Minimum logical width in pixels for the compact single-strip developer inspector HUD.
pub(crate) const DEV_INSPECTOR_COMPACT_MIN_WIDTH_PX: f32 = 196.0;

/// Minimum logical width in pixels for an individual telemetry metric cell.
pub(crate) const DEV_INSPECTOR_CELL_MIN_WIDTH_PX: f32 = 72.0;

/// Corner token identifying top-left overlay anchoring.
pub(crate) const DEV_INSPECTOR_CORNER_TOP_LEFT: &str = "top-left";

/// Corner token identifying top-right overlay anchoring.
pub(crate) const DEV_INSPECTOR_CORNER_TOP_RIGHT: &str = "top-right";

/// Corner token identifying bottom-left overlay anchoring.
pub(crate) const DEV_INSPECTOR_CORNER_BOTTOM_LEFT: &str = "bottom-left";

/// Corner token identifying bottom-right overlay anchoring.
pub(crate) const DEV_INSPECTOR_CORNER_BOTTOM_RIGHT: &str = "bottom-right";

/// Corner token identifying custom explicit offset anchoring.
pub(crate) const DEV_INSPECTOR_CORNER_CUSTOM: &str = "custom";

/// Default theme label shown when `EuvInspectorSnapshot::theme_label` is empty.
pub(crate) const DEV_INSPECTOR_DEFAULT_THEME_LABEL: &str = "Shadcn Light";
