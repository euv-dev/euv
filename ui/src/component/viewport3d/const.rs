use super::*;

/// Default inline viewport height in logical pixels when no explicit `style` height override is provided.
pub const VIEWPORT3D_DEFAULT_HEIGHT: f32 = 380.0;

/// Default collapsible Blender Studio inspector rail width in logical pixels.
pub const VIEWPORT3D_INSPECTOR_WIDTH: f32 = 288.0;

/// Default Blender Live-Link SSE endpoint displayed in the Studio Live-Link inspector tab (port `9877`).
pub const VIEWPORT3D_DEFAULT_LIVE_LINK_URL: &str = "http://127.0.0.1:9877/blender/events";

/// Default vertical field of view in degrees for `EuvViewport3DCameraState`.
pub const VIEWPORT3D_DEFAULT_FOV_DEG: f32 = 50.0;

/// Default orbit distance in meters for `EuvViewport3DCameraState`.
pub const VIEWPORT3D_DEFAULT_DISTANCE: f32 = 6.5;

/// Default orbit horizontal yaw angle in radians.
pub const VIEWPORT3D_DEFAULT_YAW_RAD: f32 = FRAC_PI_4;

/// Default orbit vertical pitch angle in radians (slightly elevated studio angle).
pub const VIEWPORT3D_DEFAULT_PITCH_RAD: f32 = -0.42;

/// Maximum pointer travel distance in logical pixels classified as a click-to-pick tap rather than an orbit drag.
pub(crate) const VIEWPORT3D_PICK_TAP_MAX_PX: f32 = 6.0;

/// Minimum clamped pitch angle in radians preventing gimbal-flip past zenith/nadir.
pub(crate) const VIEWPORT3D_PITCH_MIN: f32 = -1.42;

/// Maximum clamped pitch angle in radians preventing gimbal-flip past zenith/nadir.
pub(crate) const VIEWPORT3D_PITCH_MAX: f32 = 1.42;

/// Minimum allowed camera orbit distance in meters.
pub(crate) const VIEWPORT3D_DIST_MIN: f32 = 0.6;

/// Maximum allowed camera orbit distance in meters.
pub(crate) const VIEWPORT3D_DIST_MAX: f32 = 240.0;

/// Default orbit angular sensitivity in radians per logical pixel dragged.
pub(crate) const VIEWPORT3D_DEFAULT_ORBIT_SENS: f32 = 0.0085;

/// Default pan translation sensitivity multiplier scaled by current orbit distance.
pub(crate) const VIEWPORT3D_DEFAULT_PAN_SENS: f32 = 0.0018;

/// Default scroll zoom sensitivity factor per wheel delta unit.
pub(crate) const VIEWPORT3D_DEFAULT_ZOOM_SENS: f32 = 0.0016;

/// Default keyboard WASD/Arrow movement step in meters per key press.
pub(crate) const VIEWPORT3D_DEFAULT_MOVE_SPEED: f32 = 0.45;

/// Default camera near clipping plane in meters.
pub(crate) const VIEWPORT3D_DEFAULT_NEAR: f32 = 0.1;

/// Default camera far clipping plane in meters.
pub(crate) const VIEWPORT3D_DEFAULT_FAR: f32 = 600.0;

/// Floating icon-only fullscreen toggle button size in logical pixels (`32x32`).
pub(crate) const VIEWPORT3D_FS_BTN_SIZE: f32 = 32.0;

/// Vector icon glyph size inside viewport chrome buttons.
pub(crate) const VIEWPORT3D_ICON_SIZE: f32 = 14.0;

/// Half-extent in meters of the fallback studio reference ground grid.
pub(crate) const VIEWPORT3D_GRID_HALF_LINES: i32 = 6;

/// World-space spacing in meters between fallback studio reference ground grid lines.
pub(crate) const VIEWPORT3D_GRID_STEP: f32 = 1.0;

/// Maximum hardware PBR render target width in physical pixels.
pub(crate) const VIEWPORT3D_GPU_MAX_WIDTH: u32 = 3840;

/// Maximum hardware PBR render target height in physical pixels.
pub(crate) const VIEWPORT3D_GPU_MAX_HEIGHT: u32 = 2160;

/// Maximum CPU fallback render target width in logical pixels.
pub(crate) const VIEWPORT3D_CPU_MAX_WIDTH: u32 = 1920;

/// Maximum CPU fallback render target height in logical pixels.
pub(crate) const VIEWPORT3D_CPU_MAX_HEIGHT: u32 = 1080;

/// Overlay stack identifier for `EuvViewport3D` fullscreen portals.
pub(crate) const VIEWPORT3D_OVERLAY_NAME: &str = "euv_viewport3d_fullscreen";

/// Accessible label for entering 3D viewport fullscreen mode.
pub(crate) const VIEWPORT3D_A11Y_ENTER_FS: &str = "Enter fullscreen 3D viewport";

/// Accessible label for exiting 3D viewport fullscreen mode.
pub(crate) const VIEWPORT3D_A11Y_EXIT_FS: &str = "Exit fullscreen 3D viewport";

/// Accessible label for toggling the collapsible Studio inspector rail.
pub(crate) const VIEWPORT3D_A11Y_TOGGLE_INSPECTOR: &str = "Toggle 3D studio inspector";

/// Default accessible title for an `EuvViewport3D` canvas.
pub(crate) const VIEWPORT3D_DEFAULT_TITLE: &str = "3D Viewport";

/// Test ID attached to the interactive 3D viewport canvas surface.
pub(crate) const VIEWPORT3D_TEST_ID_CANVAS: &str = "euv-viewport3d-canvas";

/// Test ID attached to the single floating fullscreen toggle button.
pub(crate) const VIEWPORT3D_TEST_ID_FS_BTN: &str = "euv-viewport3d-fullscreen-btn";

/// Test ID attached to the collapsible Studio inspector rail.
pub(crate) const VIEWPORT3D_TEST_ID_INSPECTOR: &str = "euv-viewport3d-inspector";

/// Tab label for the Scene hierarchy inspector pane.
pub(crate) const VIEWPORT3D_TAB_SCENE: &str = "Scene";

/// Tab label for the Animation, Skinning & Morph inspector pane.
pub(crate) const VIEWPORT3D_TAB_ANIM: &str = "Anim";

/// Tab label for the Principled BSDF Materials inspector pane.
pub(crate) const VIEWPORT3D_TAB_MATERIALS: &str = "Mat";

/// Tab label for the Camera & Shading inspector pane.
pub(crate) const VIEWPORT3D_TAB_CAMERA: &str = "Cam";

/// Tab label for the Blender Live-Link inspector pane.
pub(crate) const VIEWPORT3D_TAB_LIVE_LINK: &str = "Link";

/// Studio inspector rail heading text.
pub(crate) const VIEWPORT3D_INSPECTOR_HEADING: &str = "Studio Inspector";

/// Studio inspector collapse button label.
pub(crate) const VIEWPORT3D_BTN_HIDE: &str = "Hide";

/// Studio inspector expand button label.
pub(crate) const VIEWPORT3D_BTN_INSPECT: &str = "Inspector";

/// Camera preset button label resetting to default three-quarter studio view.
pub(crate) const VIEWPORT3D_CAM_RESET: &str = "Reset";

/// Camera preset button label aligning to top-down view.
pub(crate) const VIEWPORT3D_CAM_TOP: &str = "Top";

/// Camera preset button label aligning to front elevation view.
pub(crate) const VIEWPORT3D_CAM_FRONT: &str = "Front";

/// Camera preset button label aligning to side elevation view.
pub(crate) const VIEWPORT3D_CAM_SIDE: &str = "Side";

/// Camera switcher label returning to free studio orbit navigation.
pub(crate) const VIEWPORT3D_CAM_ORBIT: &str = "Studio Orbit";

/// Navigation mode button label for Orbit mode.
pub(crate) const VIEWPORT3D_NAV_ORBIT: &str = "Orbit";

/// Navigation mode button label for Pan mode.
pub(crate) const VIEWPORT3D_NAV_PAN: &str = "Pan";

/// Debug view mode label for `LitPbr`.
pub(crate) const VIEWPORT3D_DEBUG_LIT: &str = "Lit PBR";

/// Debug view mode label for `Meshlets`.
pub(crate) const VIEWPORT3D_DEBUG_MESHLETS: &str = "Meshlets";

/// Debug view mode label for `LodHeatmap`.
pub(crate) const VIEWPORT3D_DEBUG_LOD: &str = "LOD Heatmap";

/// Debug view mode label for `MipResidency`.
pub(crate) const VIEWPORT3D_DEBUG_MIP: &str = "Mip Residency";

/// Animation playback button label when paused.
pub(crate) const VIEWPORT3D_ANIM_PLAY: &str = "Play";

/// Animation playback button label when playing.
pub(crate) const VIEWPORT3D_ANIM_PAUSE: &str = "Pause";

/// Animation timeline scrub step-back button label.
pub(crate) const VIEWPORT3D_ANIM_STEP_BACK: &str = "-0.25s";

/// Animation timeline scrub step-forward button label.
pub(crate) const VIEWPORT3D_ANIM_STEP_FWD: &str = "+0.25s";

/// Skinning solver toggle button label for Linear Blend Skinning.
pub(crate) const VIEWPORT3D_SKIN_LBS: &str = "LBS";

/// Skinning solver toggle button label for Dual Quaternion Skinning.
pub(crate) const VIEWPORT3D_SKIN_DQS: &str = "DQS";

/// Shape Key morph slider heading text.
pub(crate) const VIEWPORT3D_MORPH_HEADING: &str = "Shape Key Weight";

/// Section heading for Blender Collections visibility toggles.
pub(crate) const VIEWPORT3D_COLLECTIONS_HEADING: &str = "Collections";

/// Section heading for Debug Shading mode switcher.
pub(crate) const VIEWPORT3D_DEBUG_HEADING: &str = "Debug Shading";

/// Section heading for Scene Cameras switcher.
pub(crate) const VIEWPORT3D_CAMERAS_HEADING: &str = "Cameras";

/// Section heading for NLA Clips switcher.
pub(crate) const VIEWPORT3D_CLIPS_HEADING: &str = "NLA Clips";

/// Empty-state text shown when no raycast object is currently picked.
pub(crate) const VIEWPORT3D_PICK_NONE: &str = "Picked: None (click viewport)";

/// Live-Link action label when currently disconnected.
pub(crate) const VIEWPORT3D_LINK_CONNECT: &str = "Connect Live-Link";

/// Live-Link action label when currently connected or syncing.
pub(crate) const VIEWPORT3D_LINK_DISCONNECT: &str = "Disconnect Live-Link";

/// Live-Link action button label triggering an immediate SSE reload request.
pub(crate) const VIEWPORT3D_LINK_RELOAD: &str = "Trigger SSE Reload";

/// Material adjustment button label decreasing roughness.
pub(crate) const VIEWPORT3D_MAT_ROUGH_DEC: &str = "Rough -";

/// Material adjustment button label increasing roughness.
pub(crate) const VIEWPORT3D_MAT_ROUGH_INC: &str = "Rough +";

/// Material adjustment button label decreasing metallic factor.
pub(crate) const VIEWPORT3D_MAT_METAL_DEC: &str = "Metal -";

/// Material adjustment button label increasing metallic factor.
pub(crate) const VIEWPORT3D_MAT_METAL_INC: &str = "Metal +";

/// Material adjustment button label cycling Base Color tint presets.
pub(crate) const VIEWPORT3D_MAT_BASE_CYCLE: &str = "Tint";

/// Material adjustment button label increasing clearcoat factor.
pub(crate) const VIEWPORT3D_MAT_COAT_INC: &str = "Coat +";

/// Material adjustment button label cycling emissive strength.
pub(crate) const VIEWPORT3D_MAT_EMISSIVE_INC: &str = "Glow +";

/// Empty-state message shown in the Scene tab when no scene summary is attached.
pub(crate) const VIEWPORT3D_EMPTY_SCENE: &str = "No Blender or glTF scene attached yet.";

/// Empty-state message shown in the Materials tab when no Principled BSDF materials exist.
pub(crate) const VIEWPORT3D_EMPTY_MATERIALS: &str = "No Principled BSDF materials loaded.";

/// Live-Link status label for `Disconnected`.
pub(crate) const VIEWPORT3D_STATUS_DISCONNECTED: &str = "Disconnected";

/// Live-Link status label for `Connecting`.
pub(crate) const VIEWPORT3D_STATUS_CONNECTING: &str = "Connecting";

/// Live-Link status label for `Connected`.
pub(crate) const VIEWPORT3D_STATUS_CONNECTED: &str = "Connected";

/// Live-Link status label for `Syncing`.
pub(crate) const VIEWPORT3D_STATUS_SYNCING: &str = "Syncing";

/// Live-Link status label for `Error`.
pub(crate) const VIEWPORT3D_STATUS_ERROR: &str = "Error";

/// Status note recorded on manual Live-Link SSE reload trigger.
pub(crate) const VIEWPORT3D_STATUS_RELOAD_MSG: &str = "Manual SSE reload dispatched";

/// Default animation clip label when a scene has no named clips yet.
pub(crate) const VIEWPORT3D_DEFAULT_CLIP_NAME: &str = "IdlePose";

/// Palette of deterministic linear RGB base-color presets cycled by the studio Material inspector.
pub(crate) const VIEWPORT3D_BASE_COLOR_PRESETS: [[f32; 4]; 5] = [
    [0.92, 0.72, 0.24, 1.0],
    [0.20, 0.68, 0.94, 1.0],
    [0.88, 0.30, 0.36, 1.0],
    [0.24, 0.80, 0.56, 1.0],
    [0.86, 0.88, 0.92, 1.0],
];
