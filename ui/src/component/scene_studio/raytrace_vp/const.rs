/// Default aspect ratio for `EuvRaytraceViewport`.
pub(crate) const RT_VP_DEFAULT_ASPECT: f32 = 16.0 / 9.0;
/// Default render target width in pixels on release targets across Native and WASM for lossless HiDPI ray tracing.
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_DEFAULT_RENDER_W: u32 = 1280;
/// Default render target height in pixels on release targets across Native and WASM for lossless HiDPI ray tracing.
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_DEFAULT_RENDER_H: u32 = 720;
/// Default render target width in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_DEFAULT_RENDER_W: u32 = 960;
/// Default render target height in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_DEFAULT_RENDER_H: u32 = 540;
/// Minimum dynamic auto-fitted width in pixels on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_AUTO_MIN_W: u32 = 640;
/// Minimum dynamic auto-fitted height in pixels on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_AUTO_MIN_H: u32 = 360;
/// Maximum dynamic auto-fitted inline width in pixels on release targets (Full HD lossless).
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_AUTO_MAX_INLINE_W: u32 = 1920;
/// Maximum dynamic auto-fitted inline height in pixels on release targets (Full HD lossless).
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_AUTO_MAX_INLINE_H: u32 = 1080;
/// Maximum dynamic auto-fitted fullscreen width in pixels on release targets (HD interactive CPU budget).
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_AUTO_MAX_FS_W: u32 = 1280;
/// Maximum dynamic auto-fitted fullscreen height in pixels on release targets (HD interactive CPU budget).
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_AUTO_MAX_FS_H: u32 = 720;
/// Initial anti-aliased multi-sample pass count for crisp denoised Frame 0 on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_INITIAL_SAMPLES: u32 = 4;
/// Progressive refinement increment in samples per manual refinement step on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_REFINE_STEP_SAMPLES: u32 = 4;
/// Maximum accumulated samples per pixel before progressive convergence settles on release targets across Native and WASM.
#[cfg(not(debug_assertions))]
pub(crate) const RT_VP_MAX_SPP: u32 = 32;
/// Minimum dynamic auto-fitted width in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_AUTO_MIN_W: u32 = 512;
/// Minimum dynamic auto-fitted height in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_AUTO_MIN_H: u32 = 288;
/// Maximum dynamic auto-fitted inline width in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_AUTO_MAX_INLINE_W: u32 = 1280;
/// Maximum dynamic auto-fitted inline height in pixels on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_AUTO_MAX_INLINE_H: u32 = 720;
/// Maximum dynamic auto-fitted fullscreen width in pixels on debug targets (HD interactive CPU budget).
#[cfg(debug_assertions)]
pub(crate) const RT_VP_AUTO_MAX_FS_W: u32 = 1280;
/// Maximum dynamic auto-fitted fullscreen height in pixels on debug targets (HD interactive CPU budget).
#[cfg(debug_assertions)]
pub(crate) const RT_VP_AUTO_MAX_FS_H: u32 = 720;
/// Initial anti-aliased multi-sample pass count on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_INITIAL_SAMPLES: u32 = 2;
/// Progressive refinement increment on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_REFINE_STEP_SAMPLES: u32 = 2;
/// Maximum accumulated samples per pixel on debug targets across Native and WASM.
#[cfg(debug_assertions)]
pub(crate) const RT_VP_MAX_SPP: u32 = 16;
/// Minimum explicitly overridden framebuffer width in pixels.
pub(crate) const RT_VP_MIN_CUSTOM_W: u32 = 48;
/// Minimum explicitly overridden framebuffer height in pixels.
pub(crate) const RT_VP_MIN_CUSTOM_H: u32 = 32;
/// Maximum explicitly overridden framebuffer width in pixels (4K UHD lossless).
pub(crate) const RT_VP_MAX_CUSTOM_W: u32 = 3840;
/// Maximum explicitly overridden framebuffer height in pixels (4K UHD lossless).
pub(crate) const RT_VP_MAX_CUSTOM_H: u32 = 2160;
/// Fast interactive SVGF À-Trous iteration count during active camera orbit drags.
pub(crate) const RT_VP_INTERACTIVE_SVGF_ITERS: u32 = 2;
/// Settled high-quality SVGF À-Trous iteration count for converged frames.
pub(crate) const RT_VP_SETTLED_SVGF_ITERS: u32 = 4;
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
/// Short scene preset display name for `EuvRaytracePreset::Custom`.
pub(crate) const RT_VP_PRESET_CUSTOM: &str = "Custom";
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
    "Drag: Orbit · 1/2/3: Scene · M: Mode · D: SVGF · Space: Refine · R: Reset · F: Fullscreen";
