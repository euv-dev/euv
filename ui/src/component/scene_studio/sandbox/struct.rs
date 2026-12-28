use super::*;

/// Declarative complex-scene studio shell composing `EuvPageScaffold`, `EuvToolbar`, optional `EuvGameViewportFrame`, `EuvPropertyInspector`, and `EuvDescriptions` so developers can assemble rich 3D, raytracing, fluid, lighting, and algorithm studios with zero raw `style!` boilerplate.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvSceneStudio {
    /// Primary page title rendered by `EuvPageScaffold`.
    pub(crate) title: String,
    /// Optional muted page subtitle rendered beneath the title.
    #[new(skip)]
    pub(crate) subtitle: String,
    /// Optional uppercase eyebrow category caption above the title.
    #[new(skip)]
    pub(crate) eyebrow: String,
    /// Optional badge text rendered beside the page title.
    #[new(skip)]
    pub(crate) badge: String,
    /// Primary mounted viewport node (such as `EuvRaytraceViewport`, `EuvFluidViewport`, or a raw canvas).
    #[get(type(copy))]
    pub(crate) viewport: NodeId,
    /// Wraps `viewport` inside `EuvGameViewportFrame` when `true` (set `false` when `viewport` already embeds `EuvGameViewportFrame`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) wrap_viewport_frame: bool,
    /// Optional controlled fullscreen signal forwarded to `EuvGameViewportFrame` when `wrap_viewport_frame` is `true`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) fullscreen_sig: Option<Signal<bool>>,
    /// Minimum inline stage height in logical pixels when wrapped in `EuvGameViewportFrame`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = SCENE_STUDIO_DEFAULT_MIN_HEIGHT)]
    pub(crate) min_stage_height: f32,
    /// Optional left-aligned toolbar item nodes rendered inside `EuvToolbar`.
    #[new(skip)]
    pub(crate) toolbar_left: Vec<NodeId>,
    /// Optional center-aligned toolbar item nodes rendered inside `EuvToolbar`.
    #[new(skip)]
    pub(crate) toolbar_center: Vec<NodeId>,
    /// Optional right-aligned toolbar item nodes rendered inside `EuvToolbar`.
    #[new(skip)]
    pub(crate) toolbar_right: Vec<NodeId>,
    /// Optional inspector heading (`"Scene Inspector"` when empty).
    #[new(skip)]
    pub(crate) inspector_title: String,
    /// Ordered collapsible property groups rendered inside `EuvPropertyInspector`.
    #[new(skip)]
    pub(crate) inspector_groups: Vec<EuvPropertyGroup>,
    /// Optional telemetry heading (`"Engine Telemetry"` when empty).
    #[new(skip)]
    pub(crate) telemetry_title: String,
    /// Ordered key-value telemetry items rendered inside `EuvDescriptions`.
    #[new(skip)]
    pub(crate) telemetry_items: Vec<EuvDescriptionItem>,
    /// Optional extra section nodes rendered beneath the main stage + inspector workspace.
    #[new(skip)]
    pub(crate) extra_sections: Vec<NodeId>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root scaffold (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
