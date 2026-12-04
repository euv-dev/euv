/// Embedded compact deterministic Blender 4.2 `.blend` fixture parsed purely in Rust (zero external Blender process).
pub const BLENDER_FIXTURE_BLEND_BYTES: &[u8] =
    include_bytes!("../../../assets/blender/studio_sample.blend");

/// Embedded compact deterministic GLB v2 fixture containing rigged/morphed PBR geometry, cameras, collections, and NLA animations.
pub const BLENDER_FIXTURE_GLB_BYTES: &[u8] =
    include_bytes!("../../../assets/blender/pbr_showcase.glb");

/// Total procedural PBR textures packed into the Massive-Asset Streaming Stress Lab `.euvpak` archive.
pub const BLENDER_STRESS_TEXTURE_COUNT: usize = 1_024;

/// Total rigged/animated LOD0..3 PBR meshes packed into the Massive-Asset Streaming Stress Lab `.euvpak` archive.
pub const BLENDER_STRESS_MESH_COUNT: usize = 256;

/// Page header title for the `/blender` Blender 3D Studio & Massive-Asset Streaming Stress Lab route.
pub(crate) const BLENDER_PAGE_TITLE: &str = "Blender 3D Studio & Streaming Lab";

/// Page header subtitle describing hardware PBR rendering, pure-Rust `.blend`/`.glb`/`.euv3d` loading, and `.euvpak` streaming.
pub(crate) const BLENDER_PAGE_SUBTITLE: &str = "Native GPU Principled PBR viewport, pure-Rust .blend/.glb/.euv3d v2 pipeline, and 1,024-tex + 256-mesh .euvpak streaming lab.";

/// Top-level tab label for Tab 1 (Blender 3D Studio).
pub(crate) const BLENDER_TAB_STUDIO: &str = "Blender 3D Studio";

/// Top-level tab label for Tab 2 (Massive-Asset Streaming Stress Lab).
pub(crate) const BLENDER_TAB_STRESS: &str = "Streaming Stress Lab";

/// Tab 1 primary viewport card title.
pub(crate) const BLENDER_STUDIO_CARD_TITLE: &str = "Hardware GPU PBR Viewport";

/// Tab 1 primary viewport card subtitle.
pub(crate) const BLENDER_STUDIO_CARD_SUB: &str = "DirectGpuScenePass::PbrScene with automatic CPU fallback, raycast click-to-pick, orbit/pan/zoom, and fullscreen.";

/// Tab 1 inspector rail card title.
pub(crate) const BLENDER_INSPECTOR_TITLE: &str = "Scene & Material Inspector";

/// Tab 1 inspector rail card subtitle.
pub(crate) const BLENDER_INSPECTOR_SUB: &str =
    "Live collections, cameras, NLA/skinning/morphs, Principled BSDF, and debug shading.";

/// Tab 2 primary viewport card title.
pub(crate) const BLENDER_STRESS_CARD_TITLE: &str = "Massive-Asset .euvpak Streaming Viewport";

/// Tab 2 primary viewport card subtitle.
pub(crate) const BLENDER_STRESS_CARD_SUB: &str = "Streams 1,024 PBR mip-tail/mid/full textures + 256 rigged LOD0..3 meshes under strict <= 4 MB / <= 1.5 ms upload caps.";

/// Tab 2 controls card title.
pub(crate) const BLENDER_STRESS_CTRL_TITLE: &str = "Burst, Fly-Through & Budget Controls";

/// Tab 2 controls card subtitle.
pub(crate) const BLENDER_STRESS_CTRL_SUB: &str = "Trigger full 1,280-asset burst, toggle velocity-predicted spatial prefetch fly-through, and test strict VRAM caps.";

/// Tab 2 telemetry card title.
pub(crate) const BLENDER_TELEMETRY_TITLE: &str = "Live Streaming & GPU Telemetry HUD";

/// Tab 2 telemetry card subtitle.
pub(crate) const BLENDER_TELEMETRY_SUB: &str = "Real-time StreamingTelemetrySnapshot, GpuUploadBelt compliance, mip residency tiers, and meshlet/LOD cull ratios.";

/// Studio viewport canvas accessible title.
pub(crate) const BLENDER_VP_STUDIO_TITLE: &str = "Blender 3D Studio Viewport";

/// Stress lab viewport canvas accessible title.
pub(crate) const BLENDER_VP_STRESS_TITLE: &str = "Massive-Asset Streaming Viewport";

/// Scene preset label 0 (Rigged Character / Mech).
pub(crate) const BLENDER_PRESET_MECH: &str = "Rigged Mech";

/// Scene preset label 1 (Principled PBR Showcase).
pub(crate) const BLENDER_PRESET_PBR: &str = "PBR Materials";

/// Scene preset label 2 (Multi-Camera Architectural).
pub(crate) const BLENDER_PRESET_ARCH: &str = "Arch Multi-Cam";

/// Debug shading segmented option 0.
pub(crate) const BLENDER_DBG_LIT: &str = "Lit";

/// Debug shading segmented option 1.
pub(crate) const BLENDER_DBG_MESHLETS: &str = "Meshlets";

/// Debug shading segmented option 2.
pub(crate) const BLENDER_DBG_LOD: &str = "LOD";

/// Debug shading segmented option 3.
pub(crate) const BLENDER_DBG_MIPS: &str = "Mip Res";

/// VRAM budget segmented option 0 (64 MB Strict Mobile).
pub(crate) const BLENDER_VRAM_MOBILE: &str = "64 MB Mobile";

/// VRAM budget segmented option 1 (256 MB Standard).
pub(crate) const BLENDER_VRAM_STANDARD: &str = "256 MB Std";

/// VRAM budget segmented option 2 (512 MB Desktop).
pub(crate) const BLENDER_VRAM_DESKTOP: &str = "512 MB Desk";

/// Section heading for Scene Preset switcher.
pub(crate) const BLENDER_SEC_PRESET: &str = "Scene Preset";

/// Section heading for Debug Shading switcher.
pub(crate) const BLENDER_SEC_DEBUG: &str = "Debug Shading View";

/// Section heading for Camera Switcher.
pub(crate) const BLENDER_SEC_CAMERAS: &str = "Cameras & View";

/// Section heading for Collections Visibility Tree.
pub(crate) const BLENDER_SEC_COLLECTIONS: &str = "Blender Collections";

/// Section heading for NLA Animation, Skinning & Shape Keys.
pub(crate) const BLENDER_SEC_ANIM: &str = "NLA Animation, Skinning & Morph";

/// Section heading for Principled BSDF Material Inspector.
pub(crate) const BLENDER_SEC_MATERIAL: &str = "Principled BSDF Material";

/// Section heading for VRAM budget selector.
pub(crate) const BLENDER_SEC_VRAM: &str = "VRAM Budget Mode";

/// Button label triggering the 1,024-texture + 256-mesh live streaming burst.
pub(crate) const BLENDER_BTN_TRIGGER_BURST: &str = "Trigger 1,024-Tex + 256-Mesh Burst";

/// Button label opening fullscreen 3D viewport mode.
pub(crate) const BLENDER_BTN_FULLSCREEN: &str = "Fullscreen";

/// Button label returning camera to Studio Orbit.
pub(crate) const BLENDER_BTN_CAM_ORBIT: &str = "Orbit";

/// Button label switching to scene camera 0 (`HeroCam`).
pub(crate) const BLENDER_BTN_CAM_HERO: &str = "HeroCam";

/// Button label switching to scene camera 1 (`WideCam`).
pub(crate) const BLENDER_BTN_CAM_WIDE: &str = "WideCam";

/// Button label resetting orbit camera view.
pub(crate) const BLENDER_BTN_CAM_RESET: &str = "Reset View";

/// Button label toggling NLA Play/Pause.
pub(crate) const BLENDER_BTN_PLAY_PAUSE: &str = "Play / Pause";

/// Button label stepping timeline backward.
pub(crate) const BLENDER_BTN_SCRUB_BACK: &str = "-0.25s";

/// Button label stepping timeline forward.
pub(crate) const BLENDER_BTN_SCRUB_FWD: &str = "+0.25s";

/// Button label switching to next NLA clip.
pub(crate) const BLENDER_BTN_NEXT_CLIP: &str = "Next Clip";

/// Button label cycling Principled BSDF Base Color swatch.
pub(crate) const BLENDER_BTN_CYCLE_TINT: &str = "Cycle Base Color";

/// Switch label toggling Dual Quaternion Skinning (`DQS`) vs Linear Blend (`LBS`).
pub(crate) const BLENDER_SWITCH_DQS: &str = "Dual Quaternion Skinning (DQS)";

/// Switch label toggling `HeroRig` collection visibility.
pub(crate) const BLENDER_SWITCH_COL_HERO: &str = "Collection: HeroRig";

/// Switch label toggling `StudioProps` collection visibility.
pub(crate) const BLENDER_SWITCH_COL_PROPS: &str = "Collection: StudioProps";

/// Switch label toggling continuous camera fly-through prefetcher in Stress Lab.
pub(crate) const BLENDER_SWITCH_FLY: &str = "Camera Fly-Through (Spatial Prefetch)";

/// Label for Shape Key morph weight slider.
pub(crate) const BLENDER_LBL_MORPH: &str = "Shape Key Weight (Inflate)";

/// Label for Principled Metallic slider.
pub(crate) const BLENDER_LBL_METALLIC: &str = "Metallic";

/// Label for Principled Roughness slider.
pub(crate) const BLENDER_LBL_ROUGHNESS: &str = "Roughness";

/// Label for Principled Clearcoat slider.
pub(crate) const BLENDER_LBL_CLEARCOAT: &str = "Clearcoat";

/// Label for Principled Emissive strength slider.
pub(crate) const BLENDER_LBL_EMISSIVE: &str = "Emissive Strength";

/// Default pick readout when no object has been raycast-picked yet.
pub(crate) const BLENDER_PICK_IDLE: &str = "Raycast Pick: click any 3D object in the viewport";

/// Controls help strip displayed beneath the Studio viewport.
pub(crate) const BLENDER_STUDIO_CONTROLS_HINT: &str = "Drag: Orbit · Scroll / Pinch: Zoom · Click: Raycast Pick · WASD / R: Move / Reset · F: Fullscreen";

/// Collection name 0 used across embedded Blender fixtures.
pub(crate) const BLENDER_COL_HERO: &str = "HeroRig";

/// Collection name 1 used across embedded Blender fixtures.
pub(crate) const BLENDER_COL_PROPS: &str = "StudioProps";

/// Telemetry card label for FPS & frame percentiles.
pub(crate) const BLENDER_STAT_FPS: &str = "Frame Rate";

/// Telemetry card label for GPU upload belt per-frame budget.
pub(crate) const BLENDER_STAT_UPLOAD: &str = "GPU Upload Belt";

/// Telemetry card label for VRAM budget residency.
pub(crate) const BLENDER_STAT_VRAM: &str = "VRAM Residency";

/// Telemetry card label for RAM decode pool residency.
pub(crate) const BLENDER_STAT_RAM: &str = "RAM Pool";

/// Telemetry card label for progressive texture mip residency counts.
pub(crate) const BLENDER_STAT_MIPS: &str = "Texture Mip Tiers";

/// Telemetry card label for meshlet culling & GPU draw calls.
pub(crate) const BLENDER_STAT_MESHLETS: &str = "Meshlet Cull & Draws";

/// Telemetry card label for LOD0..LOD3 instance distribution.
pub(crate) const BLENDER_STAT_LODS: &str = "LOD0..LOD3 Instances";

/// Telemetry card label for async VFS coalescing, cancellation, and syscalls saved.
pub(crate) const BLENDER_STAT_VFS: &str = "VFS & Scheduler";

/// Progress bar label for VRAM budget usage.
pub(crate) const BLENDER_BAR_VRAM_LABEL: &str = "VRAM Budget Utilization";

/// Progress bar label for RAM budget usage.
pub(crate) const BLENDER_BAR_RAM_LABEL: &str = "RAM Budget Utilization";

/// Progress bar label for GPU upload belt frame byte budget.
pub(crate) const BLENDER_BAR_UPLOAD_LABEL: &str = "Upload Belt Cap (<= 4.0 MB / 1.5 ms)";

/// Badge text indicating strict upload belt and VRAM compliance.
pub(crate) const BLENDER_BADGE_COMPLIANT: &str = "Budget Compliant";

/// Badge text indicating active streaming burst in progress.
pub(crate) const BLENDER_BADGE_STREAMING: &str = "Burst Streaming";

/// Default status string before first scene load.
pub(crate) const BLENDER_DEFAULT_STATUS: &str = "Pure-Rust .blend + .glb + .euv3d v2 ready";

/// Strict mobile VRAM budget (`64 MiB`).
pub(crate) const BLENDER_VRAM_BUDGET_MOBILE: usize = 64 * 1024 * 1024;

/// Standard VRAM budget (`256 MiB`).
pub(crate) const BLENDER_VRAM_BUDGET_STANDARD: usize = 256 * 1024 * 1024;

/// Desktop VRAM budget (`512 MiB`).
pub(crate) const BLENDER_VRAM_BUDGET_DESKTOP: usize = 512 * 1024 * 1024;

/// RAM budget paired with mobile mode (`128 MiB`).
pub(crate) const BLENDER_RAM_BUDGET_MOBILE: usize = 128 * 1024 * 1024;

/// RAM budget paired with standard mode (`384 MiB`).
pub(crate) const BLENDER_RAM_BUDGET_STANDARD: usize = 384 * 1024 * 1024;

/// RAM budget paired with desktop mode (`768 MiB`).
pub(crate) const BLENDER_RAM_BUDGET_DESKTOP: usize = 768 * 1024 * 1024;

/// Simulated resident VRAM footprint for a single `32x32` mip-tail texture (`5 KiB`).
pub(crate) const BLENDER_TEX_MIP_TAIL_BYTES: usize = 5 * 1024;

/// Simulated resident VRAM footprint for a single mid-mip texture (`64 KiB`).
pub(crate) const BLENDER_TEX_MID_MIP_BYTES: usize = 64 * 1024;

/// Simulated resident VRAM footprint for a single full-res PBR texture (`512 KiB`).
pub(crate) const BLENDER_TEX_FULL_RES_BYTES: usize = 512 * 1024;

/// Simulated decoded RAM overhead per resident rigged LOD0..3 mesh (`96 KiB`).
pub(crate) const BLENDER_MESH_RESIDENT_BYTES: usize = 96 * 1024;

/// Base color presets cycled by the Principled BSDF Material inspector on `/blender`.
pub(crate) const BLENDER_BASE_COLOR_SWATCHES: [([f32; 4], &str); 5] = [
    ([0.94, 0.74, 0.24, 1.0], "Studio Gold"),
    ([0.16, 0.72, 0.94, 1.0], "Clearcoat Cyan"),
    ([0.88, 0.30, 0.36, 1.0], "Crimson Anodized"),
    ([0.24, 0.80, 0.56, 1.0], "Emerald Ceramic"),
    ([0.86, 0.88, 0.92, 1.0], "Brushed Titanium"),
];

/// Preset camera name for architectural atrium hero camera.
pub(crate) const BLENDER_ARCH_CAM_ATRIUM: &str = "AtriumHero";

/// Preset camera name for architectural top plan camera.
pub(crate) const BLENDER_ARCH_CAM_TOP: &str = "TopPlan";

/// Preset mesh name for PBR sphere showcase orb.
pub(crate) const BLENDER_MESH_PBR_ORB: &str = "PbrSphere";

/// Preset mesh name for architectural column.
pub(crate) const BLENDER_MESH_ARCH_COL: &str = "ArchColumn";

/// Preset mesh name for architectural plinth.
pub(crate) const BLENDER_MESH_ARCH_PLINTH: &str = "AtriumPlinth";

/// Stress lab instanced mesh prefix.
pub(crate) const BLENDER_STRESS_MESH_NAME: &str = "RiggedLodUnit";

/// Fallback Blender version string when inspection header is unavailable.
pub(crate) const BLENDER_FALLBACK_VER: &str = "4.02";

/// NLA animation state label when playing.
pub(crate) const BLENDER_ANIM_PLAYING: &str = "Playing";

/// NLA animation state label when paused.
pub(crate) const BLENDER_ANIM_PAUSED: &str = "Paused";

/// Budget compliance status token when within hard caps.
pub(crate) const BLENDER_CAP_PASS: &str = "PASS";

/// Budget compliance status token when approaching or exceeding caps.
pub(crate) const BLENDER_CAP_WARN: &str = "WARN";
