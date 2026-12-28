use super::*;

/// Mutable runtime ray-tracing session, orbit camera, and cached RGBA8 frame owned by `EuvRaytraceViewport`.
#[derive(Clone, Data, Debug)]
pub(crate) struct RaytraceViewportRuntime {
    /// Active progressive ray-tracing session owning persistent HDR/SVGF/RGBA8 buffers.
    pub(crate) session: RaytraceSession,
    /// Built ray-tracing scene with active orbit camera.
    pub(crate) scene: RaytraceScene,
    /// Active built-in scene preset.
    #[get(type(copy))]
    pub(crate) preset: EuvRaytracePreset,
    /// Current horizontal orbit yaw angle in radians.
    #[get(type(copy))]
    pub(crate) orbit_yaw: f32,
    /// Current vertical orbit pitch angle in radians.
    #[get(type(copy))]
    pub(crate) orbit_pitch: f32,
    /// Orbit distance from camera target in world meters.
    #[get(type(copy))]
    pub(crate) orbit_distance: f32,
    /// Whether the user is actively dragging to orbit the camera.
    #[get(type(copy))]
    pub(crate) dragging: bool,
    /// Previous logical pointer position recorded during orbit dragging.
    #[get(type(copy))]
    pub(crate) last_pointer: Point,
    /// Whether live viewport bounds and physical `scale_factor` dynamically resize the ray-tracing framebuffer.
    #[get(type(copy))]
    pub(crate) auto_resolution: bool,
    /// Most recent RGBA8 image buffer ready for `DrawCommand::Image` painting.
    #[get(skip)]
    pub(crate) cached_image: Option<ImageBuffer>,
}

/// Interactive progressive ray-tracing viewport powered by `euv-core`'s `RaytraceSession` and `RaytraceSceneBuilder` with orbit camera, keyboard presets (`1/2/3`, `M`, `D`, `R`, `F`/`Esc`), and single-button fullscreen framing via `EuvGameViewportFrame`.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvRaytraceViewport {
    /// Initial built-in scene preset (`CornellBox`, `GlassGallery`, or `LitOutdoor`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = EuvRaytracePreset::CornellBox)]
    pub(crate) preset: EuvRaytracePreset,
    /// Optional controlled reactive scene preset signal synchronized with keyboard `1/2/3`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) preset_sig: Option<Signal<EuvRaytracePreset>>,
    /// Optional controlled reactive integrator mode signal synchronized with keyboard `M`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) integrator_sig: Option<Signal<RtIntegratorMode>>,
    /// Optional controlled reactive SVGF denoiser enable signal synchronized with keyboard `D`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) denoiser_sig: Option<Signal<bool>>,
    /// Optional controlled fullscreen signal synchronized with `EuvGameViewportFrame` and keyboard `F`/`Esc`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) fullscreen_sig: Option<Signal<bool>>,
    /// Optional output telemetry signal updated after each progressive ray-tracing step.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) stats_sig: Option<Signal<RaytraceStats>>,
    /// Internal ray-tracing framebuffer width in pixels (`576` native / `512` wasm by default, auto-fitted to viewport HiDPI).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = RT_VP_DEFAULT_RENDER_W)]
    pub(crate) render_width: u32,
    /// Internal ray-tracing framebuffer height in pixels (`324` native / `288` wasm by default, auto-fitted to viewport HiDPI).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = RT_VP_DEFAULT_RENDER_H)]
    pub(crate) render_height: u32,
    /// Preferred viewport aspect ratio (`16:9` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = RT_VP_DEFAULT_ASPECT)]
    pub(crate) aspect_ratio: f32,
    /// Minimum inline stage height in logical pixels.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = RT_VP_DEFAULT_MIN_HEIGHT)]
    pub(crate) min_height: f32,
    /// Optional accessible viewport title (`"Raytrace Viewport"` when empty).
    #[new(skip)]
    pub(crate) title: String,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the outer viewport frame (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
