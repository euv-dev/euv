use super::*;

/// Custom explicit viewport inset anchor offsets for `EuvInspectorCorner::Custom`.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct CustomInspectorAnchor {
    /// Optional top inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) top: Option<f32>,
    /// Optional right inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) right: Option<f32>,
    /// Optional bottom inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) bottom: Option<f32>,
    /// Optional left inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) left: Option<f32>,
}

/// Point-in-time frame, scene, memory, and plugin telemetry rendered by `EuvDevInspectorHud`.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct EuvInspectorSnapshot {
    /// Measured frames per second.
    #[get(type(copy))]
    pub(crate) fps: f32,
    /// Most recent frame duration in milliseconds.
    #[get(type(copy))]
    pub(crate) frame_time_ms: f32,
    /// 95th percentile frame duration in milliseconds.
    #[get(type(copy))]
    pub(crate) p95_frame_ms: f32,
    /// Total live retained scene nodes.
    #[get(type(copy))]
    pub(crate) scene_nodes: usize,
    /// Dirty scene nodes updated during the last frame.
    #[get(type(copy))]
    pub(crate) dirty_nodes: usize,
    /// Estimated heap or resident memory usage in kilobytes.
    #[get(type(copy))]
    pub(crate) memory_kb: u64,
    /// Active enabled plugin count from `EuvPluginRegistry`.
    #[get(type(copy))]
    pub(crate) active_plugins: usize,
    /// Human-readable active theme and mode caption.
    #[new(skip)]
    pub(crate) theme_label: String,
}

/// High-contrast zero-blur developer telemetry HUD card displaying live frame pacing, retained scene pressure, memory, and active plugin counts.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvDevInspectorHud {
    /// Live frame, scene, and plugin telemetry snapshot to display.
    pub(crate) snapshot: EuvInspectorSnapshot,
    /// Active design token bundle governing surfaces, borders, and typography.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional custom HUD title (defaults to `"EUV Inspector"`).
    #[new(skip)]
    pub(crate) title: String,
    /// Viewport corner alignment hint exposed via metadata and accessibility hints.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) corner: EuvInspectorCorner,
    /// When `true`, renders a compact single-strip summary instead of the expanded metric grid.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) compact: bool,
    /// Optional style overrides merged onto the root inspector card.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
