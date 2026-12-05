/// Default aspect ratio for `EuvRaytraceViewport`.
pub(crate) const RT_VP_DEFAULT_ASPECT: f32 = 16.0 / 9.0;
/// Default render target width in pixels for responsive interactive ray tracing.
pub(crate) const RT_VP_DEFAULT_RENDER_W: u32 = 160;
/// Default render target height in pixels for responsive interactive ray tracing.
pub(crate) const RT_VP_DEFAULT_RENDER_H: u32 = 90;
/// Default minimum inline viewport height in logical pixels.
pub(crate) const RT_VP_DEFAULT_MIN_HEIGHT: f32 = 340.0;
/// Default progressive tile size in pixels for interactive preview updates.
pub(crate) const RT_VP_TILE_SIZE: u32 = 32;
/// Orbit camera yaw sensitivity in radians per dragged logical pixel.
pub(crate) const RT_VP_ORBIT_YAW_RAD_PER_PX: f32 = 0.008;
/// Orbit camera pitch sensitivity in radians per dragged logical pixel.
pub(crate) const RT_VP_ORBIT_PITCH_RAD_PER_PX: f32 = 0.006;
/// Minimum clamped orbit elevation pitch angle in radians.
pub(crate) const RT_VP_ORBIT_MIN_PITCH: f32 = -0.35;
/// Maximum clamped orbit elevation pitch angle in radians.
pub(crate) const RT_VP_ORBIT_MAX_PITCH: f32 = 1.10;
/// HUD overlay text font size in logical pixels.
pub(crate) const RT_VP_HUD_FONT_SIZE: f32 = 11.0;
/// Default accessible stage title for `EuvRaytraceViewport`.
pub(crate) const RT_VP_DEFAULT_TITLE: &str = "Raytrace Viewport";
/// Accessible canvas label for interactive orbit and keyboard ray tracing.
pub(crate) const RT_VP_CANVAS_A11Y: &str = "Interactive Raytrace Canvas";
/// Short scene preset display name for `EuvRaytracePreset::CornellBox`.
pub(crate) const RT_VP_PRESET_CORNELL: &str = "Cornell Box";
/// Short scene preset display name for `EuvRaytracePreset::GlassGallery`.
pub(crate) const RT_VP_PRESET_GALLERY: &str = "Glass Gallery";
/// Short scene preset display name for `EuvRaytracePreset::LitOutdoor`.
pub(crate) const RT_VP_PRESET_OUTDOOR: &str = "Lit Outdoor";
/// Short mode label for `RtIntegratorMode::PathTrace`.
pub(crate) const RT_VP_MODE_PATH_TRACE: &str = "PathTrace";
/// Short mode label for `RtIntegratorMode::Whitted`.
pub(crate) const RT_VP_MODE_WHITTED: &str = "Whitted";
/// Short mode label for `RtIntegratorMode::Rtao`.
pub(crate) const RT_VP_MODE_RTAO: &str = "RTAO";
/// Short mode label for `RtIntegratorMode::HybridPreview`.
pub(crate) const RT_VP_MODE_HYBRID: &str = "Hybrid";
/// SVGF denoiser enabled indicator text.
pub(crate) const RT_VP_DENOISE_ON: &str = "SVGF On";
/// SVGF denoiser disabled indicator text.
pub(crate) const RT_VP_DENOISE_OFF: &str = "SVGF Off";
/// On-canvas keyboard shortcut legend for the raytrace viewport.
pub(crate) const RT_VP_KEYS_HINT: &str =
    "Drag: Orbit · 1/2/3: Scene · M: Mode · D: SVGF · R: Reset · F: Fullscreen";
